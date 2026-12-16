//! Criterion benchmark for `fold` over a synthetic 10,000-event log.
//!
//! The log is built once through the real write gate (CAS blobs + hash-chained
//! events) so the benchmark measures the production read path: SQLite read,
//! event decoding, and the model-free fold. The mix exercises topics, subtopic
//! edges, artifact lineages, beliefs, value/choice/membership/name facts,
//! links, withdrawals/scars, and a sensitivity mark.

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bonsai_projection::fold::{fold, membership_key};
use bonsai_substrate::cas::Cas;
use bonsai_substrate::log::{AppendResult, Log};
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use serde_json::{json, Value};

const EVENTS: usize = 10_000;

fn must_append(log: &mut Log, event: Value) -> String {
    match log.append(&event, "human") {
        AppendResult::Accept(a) => a.event.hash,
        AppendResult::Reject(r) => {
            panic!("synthetic event rejected: {:?} {:?}", r.reason, r.detail)
        }
    }
}

fn unique_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut p = std::env::temp_dir();
    p.push(format!("bonsai-bench-fold-{}-{nanos}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn build_log(dir: &Path) -> Log {
    let cas = Cas::local(dir.join("cas"));
    let mut log = Log::new(dir.join("log.db"), cas.clone());
    let mut events = 0usize;

    let mut append = |log: &mut Log, event: Value| {
        events += 1;
        must_append(log, event)
    };

    // 40 topics and a subtopic tree (39 edges).
    let topic_ids: Vec<String> = (0..40).map(|i| format!("topic-{i:02}")).collect();
    for (i, id) in topic_ids.iter().enumerate() {
        append(
            &mut log,
            json!({"type": "topic-create", "payload": {"id": id, "name": format!("Topic {i:02}")}}),
        );
    }
    for i in 1..40 {
        let parent = &topic_ids[(i - 1) / 2];
        append(
            &mut log,
            json!({"type": "edge", "payload": {"from": parent, "to": &topic_ids[i], "relation": "subtopic"}}),
        );
    }

    // 4,000 artifacts; 200 of them supersede a predecessor (200 lineages).
    let mut artifacts: Vec<(String, usize, String)> = Vec::with_capacity(4000);
    for i in 0..4000 {
        let text = format!(
            "artifact {i:04} synthetic markdown body for the fold benchmark with several words of prose"
        );
        let digest = cas.put(text.as_bytes());
        let kind = match i % 4 {
            0 => "source",
            1 => "note",
            2 => "decision",
            _ => "source",
        };
        let mut payload = json!({
            "sha256": digest,
            "size": text.len(),
            "mime": "text/markdown",
            "source_uri": format!("notes/artifact-{i:04}.md"),
            "kind": kind,
        });
        if (1..400).contains(&i) && i % 2 == 1 {
            payload["supersedes"] = json!(artifacts[i - 1].0);
        }
        let hash = append(
            &mut log,
            json!({"type": "artifact-arrived", "payload": payload}),
        );
        artifacts.push((digest, text.len(), hash));
    }

    // 2,500 beliefs; some supersede a predecessor.
    let mut beliefs: Vec<(String, String)> = Vec::with_capacity(2500);
    for i in 0..2500 {
        let text =
            format!("belief {i:04}: synthetic claim held as a hypothesis for the fold benchmark");
        let digest = cas.put(text.as_bytes());
        let mut payload = json!({"sha256": digest});
        if (2..200).contains(&i) && i % 2 == 0 {
            payload["supersedes"] = json!(beliefs[i - 1].0);
        }
        let hash = append(
            &mut log,
            json!({"type": "belief-added", "payload": payload}),
        );
        beliefs.push((digest, hash));
    }

    // 1,500 value facts, each citing a current artifact by digest.
    let mut fact_hashes: Vec<String> = Vec::new();
    for i in 0..1500 {
        let (digest, len, _) = &artifacts[400 + (i % 3600)];
        let claim = format!("setting.value-{i:04}");
        let hash = append(
            &mut log,
            json!({"type": "fact-added", "payload": {
                "kind": "value",
                "claim": claim,
                "value": (i % 1000) as i64,
                "cites": [{"hash": digest, "offset": 0, "length": (*len).min(8)}],
            }}),
        );
        fact_hashes.push(hash);
    }
    // 1,000 choice facts with reasons.
    for i in 0..1000 {
        let hash = append(
            &mut log,
            json!({"type": "fact-added", "payload": {
                "kind": "choice",
                "claim": format!("choice-{i:04}"),
                "value": format!("option-{}", i % 5),
                "reasonText": "synthetic rationale for the benchmark",
            }}),
        );
        fact_hashes.push(hash);
    }
    // 400 membership facts filing artifacts under topics.
    for i in 0..400 {
        let topic = &topic_ids[i % 40];
        let (digest, _, _) = &artifacts[400 + (i % 3600)];
        let claim = membership_key(topic, digest);
        append(
            &mut log,
            json!({"type": "fact-added", "payload": {
                "kind": "membership",
                "claim": claim,
                "value": digest,
            }}),
        );
    }
    // 40 name facts (one per topic).
    for (i, topic) in topic_ids.iter().enumerate() {
        append(
            &mut log,
            json!({"type": "fact-added", "payload": {
                "kind": "name",
                "claim": format!("topic-name-{i:02}"),
                "value": topic,
            }}),
        );
    }

    // 440 links: beliefs referencing current artifacts.
    for i in 0..440 {
        let claim = &beliefs[i % 2500].0;
        let (digest, len, _) = &artifacts[400 + (i % 3600)];
        let relation = if i % 3 == 0 {
            "contradicts"
        } else {
            "supports"
        };
        append(
            &mut log,
            json!({"type": "link", "payload": {
                "claim": claim,
                "target": {"hash": digest, "offset": 0, "length": (*len).min(8)},
                "relation": relation,
            }}),
        );
    }

    // One sensitivity mark.
    let (first_digest, _, _) = &artifacts[0];
    append(
        &mut log,
        json!({"type": "sensitivity-mark", "payload": {"target": first_digest, "level": "private"}}),
    );

    // 40 withdrawals: 15 artifacts, 10 beliefs (reason=false → scar), 15 facts.
    for artifact in artifacts.iter().take(15) {
        append(
            &mut log,
            json!({"type": "withdraw", "payload": {
                "target": artifact.2,
                "reason": "replaced",
            }}),
        );
    }
    for belief in beliefs.iter().skip(200).take(10) {
        append(
            &mut log,
            json!({"type": "withdraw", "payload": {
                "target": belief.1,
                "reason": "false",
            }}),
        );
    }
    for hash in fact_hashes.iter().take(15) {
        append(
            &mut log,
            json!({"type": "withdraw", "payload": {
                "target": hash,
                "reason": "replaced",
            }}),
        );
    }

    assert_eq!(events, EVENTS, "synthetic log event count");
    assert_eq!(log.events().len(), EVENTS, "stored log event count");
    log
}

fn bench_fold(c: &mut Criterion) {
    let dir = unique_dir();
    let log = build_log(&dir);
    let folded = fold(&log, None);
    assert_eq!(folded.seq, EVENTS as u64);

    let mut group = c.benchmark_group("fold");
    group.throughput(Throughput::Elements(EVENTS as u64));
    group.bench_function("10k_events", |b| {
        b.iter(|| black_box(fold(black_box(&log), None)));
    });
    group.finish();

    let _ = std::fs::remove_dir_all(&dir);
}

criterion_group!(benches, bench_fold);
criterion_main!(benches);
