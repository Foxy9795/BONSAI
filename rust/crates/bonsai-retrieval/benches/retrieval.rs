//! Criterion benchmarks for deterministic `search` and BM25F `recall` over a
//! synthetic 1,000-artifact corpus.
//!
//! The corpus keeps one in-memory blob per artifact; each iteration walks and
//! tokenizes all 1,000 records, which is the linear cost search/recall pay.

use std::collections::HashMap;
use std::hint::black_box;

use bonsai_projection::fold::{Artifact, Fold};
use bonsai_retrieval::recall::recall;
use bonsai_retrieval::search::search;
use bonsai_substrate::events::ArtifactKind;
use bonsai_substrate::identity::sha256_hex;
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use serde_json::json;

const ARTIFACTS: usize = 1_000;
const QUERY: &str = "retrieval quality";

fn build_corpus() -> (Fold, HashMap<String, Vec<u8>>) {
    let words = [
        "memory",
        "evidence",
        "topic",
        "corpus",
        "ranking",
        "offset",
        "notes",
        "belief",
        "artifact",
        "schema",
        "provenance",
        "tokens",
        "index",
        "query",
        "summary",
        "source",
    ];
    let mut artifacts: HashMap<String, Artifact> = HashMap::new();
    let mut blobs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;

    for i in 0..ARTIFACTS {
        let mut body = String::with_capacity(1200);
        for j in 0..140 {
            if i % 4 == 0 && j == 30 {
                body.push_str("retrieval quality ");
            }
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let word = words[((state >> 24) as usize) % words.len()];
            body.push_str(word);
            body.push(' ');
        }
        body.push_str(&format!("note-{i:04}"));

        let digest = sha256_hex(body.as_bytes());
        let size = body.len();
        let uri = format!("notes/note-{i:04}.md");
        let kind = match i % 4 {
            0 => ArtifactKind::Source,
            1 => ArtifactKind::Note,
            2 => ArtifactKind::Decision,
            _ => ArtifactKind::Note,
        };
        blobs.insert(digest.clone(), body.into_bytes());
        artifacts.insert(
            digest.clone(),
            Artifact {
                digest,
                size: Some(json!(size)),
                mime: Some("text/markdown".to_string()),
                source_uri: Some(uri),
                kind: Some(kind),
                author: "human".to_string(),
                seq: (i + 1) as u64,
                supersedes: None,
                current: true,
            },
        );
    }

    (
        Fold {
            seq: ARTIFACTS as u64,
            artifacts,
            ..Default::default()
        },
        blobs,
    )
}

fn bench_retrieval(c: &mut Criterion) {
    let (folded, blobs) = build_corpus();
    let resolve = |digest: &str| blobs.get(digest).cloned();

    // Warm the paths and make sure the query actually matches the corpus.
    assert!(
        !search(&folded, &resolve, QUERY, None, None, None, None, "terms", true, false).is_empty()
    );
    let recalled = recall(&folded, &resolve, QUERY, None, None, false);
    assert_eq!(
        recalled.len(),
        ARTIFACTS / 4,
        "expected every fourth artifact"
    );

    let mut group = c.benchmark_group("retrieval");
    group.throughput(Throughput::Elements(ARTIFACTS as u64));
    group.bench_function("search_1k_artifacts", |b| {
        b.iter(|| {
            black_box(search(
                black_box(&folded),
                &resolve,
                black_box(QUERY),
                None,
                None,
                None,
                None,
                "terms",
                true,
                false,
            ))
        });
    });
    group.bench_function("recall_1k_artifacts", |b| {
        b.iter(|| {
            black_box(recall(
                black_box(&folded),
                &resolve,
                black_box(QUERY),
                None,
                None,
                false,
            ))
        });
    });
    group.finish();
}

criterion_group!(benches, bench_retrieval);
criterion_main!(benches);
