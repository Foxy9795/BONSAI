# Performance baseline

`view = fold(log)` runs on every read, and `search`/`recall` scan the whole
corpus, so both get a criterion benchmark that can flag a regression.

## Running the benchmarks

From `rust/`:

```sh
nix develop -c cargo bench
```

The workspace has two bench targets:

| Benches | Target | Workload |
|---|---|---|
| `bonsai-projection` (`benches/fold.rs`) | `fold/10k_events` | `fold(&log, None)` over a synthetic 10,000-event log built through the real write gate (40 topics + 39 subtopic edges, 4,000 artifacts with 200 supersedes chains, 2,500 beliefs, 1,500 value / 1,000 choice / 400 membership / 40 name facts, 440 links, 40 withdrawals including 10 false-reason scars, 1 sensitivity mark). |
| `bonsai-retrieval` (`benches/retrieval.rs`) | `retrieval/search_1k_artifacts`, `retrieval/recall_1k_artifacts` | deterministic `search` and BM25F `recall` over 1,000 in-memory artifacts (~140 words each); query `"retrieval quality"` matches 250 artifacts. Both walk/tokenize every record each call. |

The fold setup is built once before measurement; the timed loop is only the
read path (`Log::events()` decode + fold). The retrieval timed loops include
corpus walking, tokenization, ranking/snippets, and blob resolution from the
in-memory map.

## Committed baseline

Measured 2026-12-15 on Linux x86_64, `rustc 1.95.0`, release bench profile,
Intel i7-1360P (16 logical CPUs):

| Benchmark | Median time | Throughput (median) |
|---|---:|---:|
| `fold/10k_events` | **55.9 ms** (55.8–56.2 ms range) | 178.7 Kelem/s |
| `retrieval/search_1k_artifacts` | **14.7 ms** (14.6–14.7 ms range) | 68.2 Kelem/s |
| `retrieval/recall_1k_artifacts` | **18.3 ms** (18.2–18.3 ms range) | 54.8 Kelem/s |

These are reference numbers for spotting order-of-magnitude regressions, not
SLOs: absolute timings depend on the machine, and criterion's `[low median
high]` estimate varies run to run. Re-run `cargo bench` after touching
`fold`, the corpus walker, the tokenizer, or ranking, and compare against the
numbers above.
