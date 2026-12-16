# Changelog

All notable changes to bonsai are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
with the usual 0.x caveat: while the major version is 0, minor releases may
contain breaking changes. Releases are tagged `vMAJOR.MINOR.PATCH`; dates are
ISO 8601 (UTC). See [docs/releasing.md](docs/releasing.md) for the process.

## [Unreleased]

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
  locking.
- Agent workflow: policy gate (`forbidden` / `suggestions` / `first-party`),
  queued proposals, and human `approve` / `decline` / `review`.
- CLI and library facade (`bonsai`), MCP server (`bonsai-mcp`), event-driven
  note-mirror watcher (`bonsai-watch`), and read-only local web viewer
  (`bonsai-viewer`).
- Nix flake packaging with binary packages and test/clippy checks.
- Systemd user units for `bonsai refresh` and `bonsai-watch`.
- Conformance vectors carried over from the Python reference and replayed by the
  Rust test suite.

### Security

- Tamper-evident hash chain verified by `bonsai verify`; stores are created
  owner-only (`0700`/`0600`).

[Unreleased]: https://github.com/ineptalchemist/BONSAI/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ineptalchemist/BONSAI/releases/tag/v0.1.0
