> **Note:** This README was written by an AI agent. Apologies for any lingering rough edges or over-explaining.

# bonsai

A local-first, append-only knowledge store built on a content-addressed blob store (CAS) and a hash-chained event log. State is never mutated in place; the current view is a deterministic, model-free fold over the log (`view = fold(log)`).

The implementation is **Rust** (`rust/`). The original Python reference is archived at tag `python-final`.

## Vision

Bonsai is a substrate for personal knowledge work — research, note taking, and
system building — designed for a "ricebuddy"-style setup: an AI agent that
helps manage and customize a Linux installation. A per-Trunk policy decides
which agent writes land directly, which queue for human approval, and which
are refused ([docs/policy.md](docs/policy.md)); when approval is required, the
human is the approver for now (multi-user is a later, separate question). The near-term
focus is approval friction first, then general UX, working toward a public beta.

It is meant to replace scattered notes and agent context with a structured
tree of topics and knowledge — Obsidian-graph-like in feel, but a tree, not a
cloud of disconnected nodes. What it refuses to be
is equally deliberate: local-first with no server or sync service; no models on
the read path (folds, search and recall are deterministic and offline);
tamper-evidence rather than authentication (author labels are self-declared and
`verify` detects tampering, not identity).

Today the app expresses part of this: the viewer's read-only graph/rail/detail
explorer already shows the structured-tree idea, while approval is still
CLI-only with no approval UI in the viewer — which is why approval friction is
the first priority.

Success for the beta looks like a sleek, usable app with a satisfying graph
view, easy installation, and a coherent niche — a structured store rather than
a cloud of disconnected notes — meant for release to other people once it is
fully working and tested.

## Core Model

- **Content-addressed identity:** Artifacts and beliefs are identified by `sha256(bytes)`, never by file path. Citations target byte spans (`{hash, offset, length}`). Topic IDs are the only non-content identifiers (opaque and permanent).
- **Append-only log, disposable fold:** Events are never edited or deleted. Corrections are new events (`withdraw`, `fact-replaced`, `supersedes`). Refused writes are recorded as `rejected-claim` events.
- **Artifacts, beliefs, and facts:**
  - **Artifacts** carry an optional kind: `source` (primary material), `note` (commentary), `decision` (recorded choice + rationale), or `schema` (guidance for a topic or Trunk). Versions link via `supersedes`.
  - **Beliefs** are prose claims. Standing (*substantiated*, *hypothesis*, *unsubstantiated*) is derived from live `supports`/`contradicts` links, never stored. Refuting a belief (`withdraw --reason false`) leaves a permanent scar that blocks plain re-assertion unless explicitly rescinded (`--rescinds`).
  - **Facts** are a keyed registry (`value`, `choice`, `membership`, `name`, `track`) where the latest write wins per `(kind, claim)`. `value` facts require a citation; `choice` facts require a `--reason`.
- **Topics:** Memory is organized as a topic DAG (`subtopic`, `see-also`), not folders. Items are filed into topics via `link`.
- **No models on the read path:** `fold`, `search`, `recall` (BM25F), and `check` are deterministic and offline.

## Install

One command, with Nix installed:

```sh
nix profile add github:ineptalchemist/BONSAI
```

This installs `bonsai`, `bonsai-viewer`, `bonsai-watch`, and `bonsai-mcp`. See
[`docs/install.md`](docs/install.md) for the clean-machine walkthrough and
[`docs/user-guide.md`](docs/user-guide.md) for a guided tour. You can also run
it without installing: `nix run github:ineptalchemist/BONSAI -- --help`.

## Quickstart

Data writes require an explicit `--author human|agent|root` before the
subcommand (there is no default; `plant` and `climb` are registry commands and
take none). Digests below come from `fold --full` or `view --full` (they print 12-char
prefixes by default): `cite` needs the full 64-hex digest of both its claim and
its target. For a step-by-step tour, see
[`docs/user-guide.md`](docs/user-guide.md); for the agent workflow and
rejection codes, see `docs/agent-guide.md`, or run `bonsai --help`.

```sh
# Trunks (independent stores)
bonsai plant work                                  # create & switch to a Trunk
bonsai climb                                       # list Trunks (* marks current)
bonsai climb work                                  # switch Trunks (or pass --trunk work)

# Topics: a DAG, so create the parent before the child
bonsai --author human topic retrieval --name "Retrieval"
bonsai --author human topic memory --name "Memory"
bonsai --author human subtopic memory retrieval

# Artifacts, beliefs, and citations
mkdir -p notes && printf "Interleaving beats massed practice.\n" > notes/interleaving.md
bonsai --author human arrive notes/interleaving.md --kind note
bonsai --author human believe "mixing tasks hurts retrieval"
bonsai fold --full                                 # full 64-hex digests for link/cite
bonsai --author human link retrieval <belief-digest>          # file the belief
bonsai --author human cite <belief-digest> <artifact-digest> \
  --offset 0 --length 36                                      # claim must be full 64-hex

# Facts (keyed registry, latest write wins)
bonsai --author human fact boot.loader choice systemd-boot --reason "UEFI-only"

# Inspect and search
bonsai fold                                        # summary of current state (--json for machines)
bonsai view Retrieval                              # inspect a topic, digest, URI, or fact
bonsai search "retrieval quality"                  # deterministic token filter (--match phrase for literal)
bonsai recall "retrieval quality"                  # BM25F-ranked candidates
bonsai graph                                       # topic DAG as Mermaid (also --format dot|tree)

# Agent proposals and review
bonsai policy                                      # show Trunk policy (forbidden | suggestions | first-party)
bonsai --author human policy --set suggestions     # queue agent writes for approval (default)
bonsai queue                                       # list pending agent proposals
bonsai --author human approve <proposal>           # accept proposal (supports --edit, --batch, --last)
bonsai --author human decline <proposal> --text "out of scope"
bonsai --author human review                       # interactive queue review

# Sync, watch, and health checks
bonsai --author human sync notes --kind note        # arrive changed *.md files
bonsai --author human roots add notes "$PWD/notes"  # register a sync root (absolute path required)
bonsai --author human track notes/interleaving.md   # mark a source URI as watched
bonsai --author system refresh                     # mirror changes for tracked URIs
bonsai verify                                      # verify hash chain and all stored blobs
bonsai check                                       # audit schema conventions and lineage

bonsai-viewer --trunk work --open                  # local read-only web UI
```

## Viewer

`bonsai-viewer --trunk work --open` serves a local, read-only web UI over one
Trunk: a landing page of Trunk cards, a rail with each Trunk's purpose and
number-key switching, a layered topic graph with a radial local view around a
focused node (topic rings, dashed `see-also` edges), a detail panel for
topics/facts/artifacts/beliefs, and a label filter. It binds loopback only by
default, accepts `GET` only, and has no write, proposal, or approval UI — the
approval queue stays in the CLI (see `docs/user-guide.md`).

## Authority & Storage

- **Trunks** are fully isolated stores (own CAS + log). Searches never cross Trunks.
- **Agent policy** is per-Trunk: `forbidden` rejects agent writes; `suggestions` (default) queues them as `rejected-claim` proposals for human `approve`/`decline`; `first-party` lets agent content writes land directly, including `choice` and `name` facts and the bulk `sync`/`link --under`/`track` helpers. The exact per-command outcome for each preset is [`docs/policy.md`](docs/policy.md).
- **Tamper-evidence, not authentication:** `--author` is self-declared. `verify` checks the hash chain against `<store>/log.db.head` and re-hashes stored blobs.
- **Storage:** A planted Trunk lives at `$XDG_DATA_HOME/bonsai/<name>` (typically `~/.local/share/bonsai/<name>`) and is registered in `~/.config/bonsai/trunks.json`. A command resolves its store as `--root <path>` (that exact path) → `--trunk <name>` → `$BONSAI_ROOT` (that exact path) → `$BONSAI_TRUNK` → the registry's current Trunk → `~/.bonsai/` as a last-resort default. Stores are created owner-only (`0700`/`0600`); under a `setgid` parent directory (or with `bonsai plant --shared` / `bonsai init --shared`) they use shared group modes (`02770`/`0660`).

## Data safety & security

A Trunk is just a directory (`cas/` + `log.db` + `log.db.head`); there is no
automatic backup or replication. See [docs/data-safety.md](docs/data-safety.md)
for what the log guarantees, what `bonsai verify` detects (and misses), and how
to back up and restore a Trunk. For private vulnerability reporting and the
security model, see [SECURITY.md](SECURITY.md).

## Repository Layout

The Rust workspace in `rust/` follows a strict one-way dependency stack (`substrate <- projection <- retrieval <- bonsai`):

| Path | Purpose |
|---|---|
| `rust/crates/bonsai-substrate/` | Content-addressed storage, hash-chained log, write gate, events, authority, Trunks |
| `rust/crates/bonsai-projection/` | `fold(log)`, checkpoints, schema resolution, convention audit (`check`), graphs, forks |
| `rust/crates/bonsai-retrieval/` | Tokenizer, deterministic `search`, BM25F `recall` |
| `rust/crates/bonsai/` | Public library facade and `bonsai` CLI |
| `rust/crates/bonsai-mcp/` | MCP server (`bonsai-mcp`) |
| `rust/crates/bonsai-watch/` | Event-driven note-mirror watcher (`bonsai-watch`) |
| `rust/crates/bonsai-viewer/` | Read-only local web viewer (`bonsai-viewer`) |
| `rust/conformance/` | Golden test vectors from the Python reference, replayed by Rust tests |
| `docs/user-guide.md` | End-user guide: first Trunk, viewer, approval workflow |
| `docs/agent-guide.md` | Agent-facing CLI rules and recipes |
| `docs/data-safety.md` | Backups, verification, failure modes, and recovery |
| `docs/supply-chain.md` | Dependency, license, advisory, and flake-input policy |
| `rust/deny.toml` | `cargo deny` configuration (advisories, licenses, bans, sources) |
| `docs/testing.md` | Test layers: unit, integration, conformance, currency, property tests, and fuzzing |
| `docs/performance.md` | Criterion benchmarks and the committed fold/search/recall baseline |
| `SECURITY.md` | Private vulnerability reporting and security model |
| `docs/releasing.md` | Release model and release checklist |
| `CHANGELOG.md` | Release history (Keep a Changelog format) |
| `opencode/` | Optional OpenCode TUI plugin for reviewing the approval queue |
| `contrib/systemd/` | Example systemd units for `bonsai-refresh` and `bonsai-watch` |

## Releases

Releases follow Semantic Versioning 0.x and are tagged `vMAJOR.MINOR.PATCH`;
until 1.0, minor releases may contain breaking changes. See
[CHANGELOG.md](CHANGELOG.md) for what changed and
[docs/releasing.md](docs/releasing.md) for the release process.

## Development

The minimum supported Rust version (MSRV) is **1.91.0**, declared as
`rust-version` in `rust/Cargo.toml` and inherited by every crate. It is set by
the dependency graph (`notify 9.0.0` requires 1.91.0; `rusqlite 0.44` and
`uuid 1.29` require 1.89.0); 1.90 refuses to build the locked dependencies.
Development is pinned to Rust 1.95.0 in `rust-toolchain.toml` (matching the Nix
shell) so formatting does not drift between toolchains.

```sh
cd rust
cargo build --release       # binary at rust/target/release/bonsai
cargo test                  # unit tests + conformance gates
cargo clippy --all-targets
cargo +1.91.0 build --locked   # verify the MSRV build with rustup
cargo deny check            # advisories, licenses, duplicate bans, sources
cargo bench                 # criterion: fold + search/recall
```

With Nix, `nix develop -c cargo test` uses the flake's toolchain.

Dependency, license, and supply-chain policy (including how flake inputs are
updated) is documented in [docs/supply-chain.md](docs/supply-chain.md). The
`deny.toml` configuration lives in `rust/` and runs in CI on every push and PR.

Baseline (Intel i7-1360P, `rustc 1.95.0`): **55.9 ms** to fold a synthetic
10k-event log, **14.7 ms** for `search` and **18.3 ms** for `recall` over a
1k-artifact corpus. See [docs/performance.md](docs/performance.md) for the
workloads and full numbers.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option (`MIT OR Apache-2.0`).
