# Changelog

All notable changes to bonsai are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
with the usual 0.x caveat: while the major version is 0, minor releases may
contain breaking changes. Releases are tagged `vMAJOR.MINOR.PATCH`; dates are
ISO 8601 (UTC). See [docs/releasing.md](docs/releasing.md) for the process.

## [Unreleased]

### Changed

- Upgrade the watcher's `notify` dependency to 9.0.0, raising the minimum
  supported Rust version to 1.91.0 and allowing the `BSL-1.0` license for its
  `xxhash-rust` dependency.
- In a `first-party` Trunk, agents can now write `choice` and `name` facts
  directly and run `sync`, `link --under`, and an initial `track` as `agent`;
  `suggestions` still queues `choice` and forbids `name`.

### Fixed

- `choice-uncited` in `conventions check` accepts a choice fact's inline
  `cites` as grounding, not only `link` events.

## [0.1.0] - 2026-12-16

First release of the Rust implementation. The original Python reference remains
archived at tag `python-final`.

### Added

- Local-first, append-only knowledge store built on a content-addressed blob
  store (CAS) and a hash-chained event log (`view = fold(log)`).
- Immutable artifacts (`source`, `note`, `decision`, `schema`), prose beliefs
  with derived standing, and a keyed fact registry (`value`, `choice`,
  `membership`, `name`, `track`).
- Topic DAGs (`subtopic`, `see-also`) with filing via membership facts.
- Deterministic, offline retrieval: tokenizer, filter `search`, and BM25F
  `recall`.
- Trunks: fully isolated stores with per-Trunk policy and cross-process file
  locking; `--shared` keeps a store group-writable (`02770`/`0660`) under a
  setgid parent.
- Agent workflow: policy gate (`forbidden` / `suggestions` / `first-party`),
  queued proposals, and human `approve` / `decline` / `review`.
- CLI and library facade (`bonsai`), MCP server (`bonsai-mcp`), event-driven
  note-mirror watcher (`bonsai-watch`), and read-only local web viewer
  (`bonsai-viewer`): a layered whole-Trunk topic DAG (vendored dagre), a Trunk
  rail with number-key switching, dot-and-label nodes and styled edges, and a
  topic detail panel with digests and excerpts.
- One-command install from the flake, and an install guide.
- Nix flake packaging with binary packages and test/clippy checks; a GitHub
  Actions CI workflow (tests, clippy, fmt, cargo-deny) and Dependabot config.
- Criterion benchmarks for fold, search and recall (baseline in
  `docs/performance.md`); fold property tests, a fuzz target, and a test
  strategy guide.
- Documentation: `docs/policy.md` (presets and the auto-land vs queue table),
  `docs/supply-chain.md` + `rust/deny.toml`, `SECURITY.md` +
  `docs/data-safety.md`, `CHANGELOG.md` + `docs/releasing.md`, the architecture
  and agent guide.
- Declared MSRV (`rust-version = 1.89.0`) and a pinned dev toolchain
  (`rust-toolchain.toml`, 1.95.0).
- Conformance vectors carried over from the Python reference and replayed by the
  Rust test suite.

### Changed

- Dual license: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
- The `_root` schema at `<trunk>/_root.md` scopes a Trunk without a separate
  filing.
- The log write path factored into pure gate and chain helpers.
- Workspace formatted with `cargo fmt`; `cargo clippy --all-targets` runs with
  `-D warnings` in the flake check.

### Fixed

- Shared stores under a setgid parent are repaired to `02770`/`0660` on open
  (including existing CAS blobs) instead of silently staying private.

### Security

- Tamper-evident hash chain verified by `bonsai verify`; stores are created
  owner-only (`0700`/`0600`), shared mode only on request or under a setgid
  parent.

[Unreleased]: https://github.com/ineptalchemist/BONSAI/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ineptalchemist/BONSAI/releases/tag/v0.1.0
