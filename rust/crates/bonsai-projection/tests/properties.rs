//! Property tests for the fold's core invariants: appending then folding never
//! loses an accepted event, and folding is deterministic over any permutation
//! of the same event slice.
//!
//! Each property case gets its own temp store; the log is real (SQLite + CAS)
//! so gate acceptance and CAS-backed scar lookups are exercised.

use std::sync::atomic::{AtomicU64, Ordering};

use bonsai_projection::fold::{fold, fold_events};
use bonsai_substrate::cas::Cas;
use bonsai_substrate::events::ArtifactKind;
use bonsai_substrate::identity::canonical_json;
use bonsai_substrate::log::{AppendResult, Log};
use proptest::prelude::*;
use serde_json::json;

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn open(tag: &str) -> (Log, Cas) {
    let n = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let mut p = std::env::temp_dir();
    p.push(format!("bonsai-rs-props-{}-{tag}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("create temp store");
    let cas = Cas::local(p.join("cas"));
    let log = Log::new(p.join("log.db"), cas.clone());
    (log, cas)
}

fn accept(result: AppendResult, what: &str) -> String {
    match result {
        AppendResult::Accept(accepted) => accepted.event.hash,
        AppendResult::Reject(rejected) => panic!(
            "expected accept for {what}, got {:?}: {:?}",
            rejected.reason, rejected.detail
        ),
    }
}

/// Build a log with enough variety to exercise order-sensitive fold state:
/// topics and edges, artifact lineage, belief lineage and a false-withdrawal
/// scar, a link, facts with cites, and a sensitivity mark.
fn seed_diverse_log(tag: &str, body_a: &str, body_b: &str) -> Log {
    let (mut log, cas) = open(tag);

    accept(
        log.append(
            &json!({"type": "topic-create", "payload": {"id": "root"}}),
            "human",
        ),
        "topic-create root",
    );
    accept(
        log.append(
            &json!({"type": "topic-create", "payload": {"id": "child"}}),
            "human",
        ),
        "topic-create child",
    );
    accept(
        log.append(
            &json!({"type": "edge", "payload": {"from": "root", "to": "child", "relation": "subtopic"}}),
            "human",
        ),
        "subtopic edge",
    );
    accept(
        log.append(
            &json!({"type": "edge", "payload": {"from": "root", "to": "child", "relation": "see-also"}}),
            "human",
        ),
        "see-also edge",
    );

    let a0_text = format!("a0:{body_a}");
    let a0 = cas.put(a0_text.as_bytes());
    accept(
        log.append(
            &json!({
                "type": "artifact-arrived",
                "payload": {"sha256": a0, "size": a0_text.len(), "kind": "note", "source_uri": "vault/a.md"},
            }),
            "human",
        ),
        "artifact a0",
    );
    let a1_text = format!("a1:{body_b}");
    let a1 = cas.put(a1_text.as_bytes());
    accept(
        log.append(
            &json!({
                "type": "artifact-arrived",
                "payload": {
                    "sha256": a1,
                    "size": a1_text.len(),
                    "kind": "decision",
                    "source_uri": "vault/a.md",
                    "supersedes": a0,
                },
            }),
            "human",
        ),
        "artifact a1",
    );

    let b0_text = format!("b0:{body_a}");
    let b0 = cas.put(b0_text.as_bytes());
    let b0_event = accept(
        log.append(
            &json!({"type": "belief-added", "payload": {"sha256": b0}}),
            "human",
        ),
        "belief b0",
    );
    let b1_text = format!("b1:{body_b}");
    let b1 = cas.put(b1_text.as_bytes());
    accept(
        log.append(
            &json!({"type": "belief-added", "payload": {"sha256": b1, "supersedes": b0}}),
            "human",
        ),
        "belief b1",
    );
    accept(
        log.append(
            &json!({"type": "link", "payload": {
                "claim": b1,
                "target": {"hash": a1, "offset": 0, "length": a1_text.len()},
                "relation": "supports",
            }}),
            "human",
        ),
        "link b1 -> a1",
    );
    accept(
        log.append(
            &json!({"type": "fact-added", "payload": {
                "kind": "value",
                "claim": "store.version",
                "value": 1,
                "cites": [{"hash": a1, "offset": 0, "length": a1_text.len()}],
            }}),
            "human",
        ),
        "value fact",
    );
    let membership_claim =
        String::from_utf8(canonical_json(&json!(["root", a1])).unwrap()).unwrap();
    accept(
        log.append(
            &json!({"type": "fact-added", "payload": {
                "kind": "membership",
                "claim": membership_claim,
                "value": a1,
            }}),
            "human",
        ),
        "membership fact",
    );
    accept(
        log.append(
            &json!({"type": "sensitivity-mark", "payload": {"target": a1, "level": "private"}}),
            "human",
        ),
        "sensitivity mark",
    );
    // A false withdrawal creates a scar and reads the claim key from the CAS.
    accept(
        log.append(
            &json!({"type": "withdraw", "payload": {"target": b0_event, "reason": "false"}}),
            "human",
        ),
        "withdraw b0",
    );

    log
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn append_then_fold_retains_every_accepted_event(
        topic_keys in prop::collection::btree_set(0u32..10_000, 1..=4),
        artifact_bodies in prop::collection::vec("[ -~]{1,24}", 1..=4),
        belief_bodies in prop::collection::vec("[ -~]{1,24}", 1..=4),
        edge_relations in prop::collection::vec(prop_oneof![Just("subtopic"), Just("see-also")], 4),
    ) {
        let (mut log, cas) = open("retain");
        let topics: Vec<String> = topic_keys.iter().map(|k| format!("topic-{k}")).collect();
        let mut accepted_artifacts: Vec<(String, usize, ArtifactKind)> = Vec::new();
        let mut accepted_beliefs: Vec<String> = Vec::new();

        for topic in &topics {
            accept(
                log.append(
                    &json!({"type": "topic-create", "payload": {"id": topic}}),
                    "human",
                ),
                "topic-create",
            );
        }

        for (i, body) in artifact_bodies.iter().enumerate() {
            let text = format!("artifact-{i}:{body}");
            let digest = cas.put(text.as_bytes());
            let kind = if i % 2 == 0 {
                ArtifactKind::Note
            } else {
                ArtifactKind::Source
            };
            accept(
                log.append(
                    &json!({
                        "type": "artifact-arrived",
                        "payload": {"sha256": digest, "size": text.len(), "kind": kind.as_str()},
                    }),
                    "human",
                ),
                "artifact-arrived",
            );
            accepted_artifacts.push((digest, text.len(), kind));
        }

        for (i, body) in belief_bodies.iter().enumerate() {
            let text = format!("belief-{i}:{body}");
            let digest = cas.put(text.as_bytes());
            accept(
                log.append(
                    &json!({"type": "belief-added", "payload": {"sha256": digest}}),
                    "human",
                ),
                "belief-added",
            );
            accepted_beliefs.push(digest);
        }

        // Linear chain: acyclic for both subtopic and see-also edges.
        for (i, pair) in topics.windows(2).enumerate() {
            let relation = edge_relations[i % edge_relations.len()];
            accept(
                log.append(
                    &json!({
                        "type": "edge",
                        "payload": {"from": pair[0], "to": pair[1], "relation": relation},
                    }),
                    "human",
                ),
                "edge",
            );
        }

        if let Some((digest, _, _)) = accepted_artifacts.first() {
            accept(
                log.append(
                    &json!({"type": "sensitivity-mark", "payload": {"target": digest, "level": "private"}}),
                    "human",
                ),
                "sensitivity-mark",
            );
        }

        let folded = fold(&log, None);
        let head = log.head().expect("the log has accepted events");
        prop_assert_eq!(folded.seq, head.seq);
        prop_assert_eq!(folded.seq, log.events().len() as u64);

        for topic in &topics {
            prop_assert!(
                folded.topics.contains_key(topic),
                "fold lost accepted topic {}",
                topic
            );
        }
        for (digest, len, kind) in &accepted_artifacts {
            let artifact = folded
                .artifacts
                .get(digest)
                .expect("fold lost an accepted artifact");
            prop_assert_eq!(artifact.author.as_str(), "human");
            prop_assert_eq!(artifact.kind, Some(*kind));
            prop_assert_eq!(artifact.size.as_ref().and_then(|v| v.as_u64()), Some(*len as u64));
        }
        for digest in &accepted_beliefs {
            let belief = folded
                .beliefs
                .get(digest)
                .expect("fold lost an accepted belief");
            prop_assert_eq!(belief.author.as_str(), "human");
        }
        for (i, pair) in topics.windows(2).enumerate() {
            let parent = folded.topics.get(&pair[0]).unwrap();
            match edge_relations[i % edge_relations.len()] {
                "subtopic" => prop_assert!(parent.subtopics.contains(&pair[1])),
                _ => prop_assert!(parent.see_also.contains(&pair[1])),
            }
        }
        if let Some((digest, _, _)) = accepted_artifacts.first() {
            prop_assert_eq!(
                folded.sensitivity.get(digest),
                Some(&Some("private".to_string()))
            );
        }
    }

    #[test]
    fn fold_is_deterministic_over_a_shuffled_log(
        body_a in "[ -~]{1,24}",
        body_b in "[ -~]{1,24}",
        swaps in prop::collection::vec((0usize..32, 0usize..32), 1..=24),
    ) {
        let log = seed_diverse_log("shuffle", &body_a, &body_b);
        let ordered = log.events();
        prop_assert!(!ordered.is_empty());

        let mut shuffled = ordered.clone();
        for &(i, j) in &swaps {
            let a = i % shuffled.len();
            let b = j % shuffled.len();
            shuffled.swap(a, b);
        }

        let baseline = fold(&log, None);
        prop_assert_eq!(fold_events(&log, &shuffled, None), baseline.clone());

        for seq in 0..=ordered.len() as u64 {
            prop_assert_eq!(
                fold_events(&log, &shuffled, Some(seq)),
                fold(&log, Some(seq)),
                "prefix fold through seq {} differed under a shuffled event slice",
                seq
            );
        }
    }
}
