# Testing strategy

Bonsai's load-bearing contracts are the append-only log, the hash chain, the
write gate, the determinism of `view = fold(log)`, and content-addressed
identity. Tests are layered so each contract is pinned at the cheapest level
that can fail it, with language-neutral golden vectors from the archived Python
reference as the compatibility backstop.

## What runs on every change

From `rust/`:

```sh
cargo test                 # unit + integration + conformance + property tests
cargo clippy --all-targets
cargo fmt --check
```

Under Nix the same loop is `nix develop -c cargo test`, or `nix flake check`,
whose `bonsai-test` check runs the whole workspace's `cargo test` (all targets,
including the property tests below) and whose `bonsai-clippy` check reports
lints. CI runs that workspace test suite on every push and pull request, so a
new property test in `rust/crates/*/tests/` is picked up without extra wiring.
The fuzz harness is a separate workspace and is not built or run by
`cargo test`; see [Fuzz target](#fuzz-target).

## Unit tests

White-box tests live in `#[cfg(test)] mod tests` beside the code they cover and
pin small pure functions:

| Crate | Unit coverage |
| --- | --- |
| `bonsai-substrate` | canonical JSON and identity, event payload validation, claim text/key, CAS, trunk registry |
| `bonsai-projection` | schema convention checks, activity, knowledge graph |
| `bonsai-retrieval` | deterministic tokenizer/search and BM25F recall |
| `bonsai` | facade helpers, CLI formatting/read helpers, viewer and watcher entry points |

Unit tests must stay offline and deterministic: no network, no models, no wall
clock assertions, and no shared on-disk state.

## Feature and integration suites

Integration tests in `rust/crates/*/tests/` use temporary stores to pin
end-to-end behavior that spans the gate, log, fold, and CLI:

- `bonsai-substrate/tests/`: `currency.rs` (evidence-currency gate rules),
  `concurrency.rs` (multi-writer lock keeps one intact chain), `staleness.rs`
  (long-lived `Log` sees another process's writes), `decline_reasons.rs` and
  `empty_content.rs` (gate refusals outside the golden corpus).
- `bonsai-projection/tests/`: `currency_fold.rs` (fold currency agrees with the
  gate), `schema_root.rs` (root schema scoping), and `properties.rs` (fold
  properties; below).
- `bonsai/tests/`: `review.rs` (approval/decline CLI flow), `rewind.rs`
  (refresh rollback/fork detection), `watch_export.rs` (mirror and export
  behavior).
- `bonsai-mcp/tests/stdio.rs`: MCP JSON-RPC over stdio against a real store.

Every suite that touches disk builds its own directory under the system temp
directory (named with the process id and a per-test suffix) so tests can run in
parallel and do not leak state to one another.

## Conformance suite

`rust/conformance/` holds **frozen golden vectors** emitted by the original
Python reference: 14 scripted scenarios with event sequences, refusals,
prefix folds, queries, and derived views, plus the expected golden JSON. They
are replayed against a fresh Rust store by three gates, one per layer:

- `bonsai-substrate/tests/conformance.rs` — event chain, refusals, head,
  `verify`;
- `bonsai-projection/tests/conformance.rs` — fold, checkpoints, prefix folds,
  forks/check/graph views;
- `bonsai-retrieval/tests/conformance.rs` — search and recall queries.

A golden is a fixture, not a test expectation to update when code changes:
never edit `conformance/goldens/` to make a red test green. Fix the
implementation, or change the scenario intentionally and regenerate/review the
expected bytes with the same care as a protocol change. `conformance/README.md`
records the known coverage gaps (`proposal-declined`, `content-empty`, and the
decline/verdict reject reasons are covered by Rust-only tests instead).

## Currency suite (D102)

Evidence currency is the rule that a citation/`supersedes`/`link` target must
name a current head of its lineage, with an explicit historical escape hatch.
It is tested on both sides of the contract and the two must agree:

- `bonsai-substrate/tests/currency.rs` pins the write-gate refusals: stale cite
  targets, lineage cycles, same-URI forks, middle-of-chain withdrawals, and
  approval drift.
- `bonsai-projection/tests/currency_fold.rs` pins the fold's derived
  `Artifact.current`/`Belief.current` flags and superseded-by lineage against
  the same rules.
- Conformance scenarios such as `artifacts-lineage.json`, `scars.json`, and
  `beliefs-links.json` exercise the same behavior through golden replay.

When changing a currency rule, update the gate tests and the fold tests
together (and the conformance scenario only if the rule itself changes).

## Property tests

`rust/crates/bonsai-projection/tests/properties.rs` adds [proptest](https://proptest-rs.github.io/proptest/)
coverage for the fold instead of relying only on examples. Each generated case
builds a real log in a temporary store and checks two invariants:

1. **Append-then-fold never loses an accepted event.** For generated topics,
   artifacts, beliefs, edges, and sensitivity marks, every `append` must be
   accepted, and every accepted topic/artifact/belief/edge/mark must appear in
   `fold(log, None)` with its expected author and metadata. `fold.seq` matches
   the log head and the number of accepted events.
2. **Fold is deterministic over a shuffled log.** A seeded log (topics, edges,
   artifact lineage, belief scar/withdrawal, link, cites, sensitivity) is
   folded from its events in their natural order and from randomly shuffled
   copies passed to `fold_events(&log, &shuffled, seq)`. Both the full fold and
   every `seq` prefix must be identical. `fold` sorts events by `seq` before
   folding; this test guards that ordering assumption.

Proptest shrinks failures to a minimal case. Re-run a failure with its printed
seed, or raise/lower case counts with `PROPTEST_CASES`:

```sh
cargo test -p bonsai-projection --test properties
PROPTEST_CASES=256 cargo test -p bonsai-projection --test properties
```

## Fuzz target

`rust/fuzz/` is a cargo-fuzz workspace with one target:

- `fuzz_targets/event_payload.rs` — treats arbitrary bytes as JSON and runs
  `validate_event` over every event type (or the `{"type", "payload"}` wrapper
  shape). It checks the validator is total/no-panic over arbitrary payloads and
  that any payload it accepts is canonicalizable and has a `content_id`.

It depends on `bonsai-substrate` directly (the fuzz harness sits outside the
layering workspace) and has its own `Cargo.lock`; it is excluded from
`cargo test` so normal builds do not need libFuzzer. Run it with cargo-fuzz:

```sh
cd rust
cargo install cargo-fuzz           # or: nix shell nixpkgs#cargo-fuzz
cargo fuzz run event_payload
```

`cargo check --manifest-path fuzz/Cargo.toml` is the cheap compile check for
the target. Keep fuzz-found panic inputs as corpus seeds if they represent
interesting shapes; fix the validator before relying on a clean fuzz run.

## Adding tests

- Put pure-function checks in the nearest `#[cfg(test)]` module; put
  cross-crate or on-disk behavior in `tests/` with a unique temp directory.
- Add a regression test for every bug fix, named for the invariant or refusal
  it protects, and prefer asserting the public result (`AppendResult`, fold
  output, exit status) over private internals.
- Do not weaken a conformance golden, skip a property case, or depend on
  ordering of a `HashMap`/`HashSet` in an assertion.
- Tests must not require a network, model, API key, or a human in the loop.
