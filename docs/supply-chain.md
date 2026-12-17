# Supply-chain and dependency policy

Bonsai stores other people's notes and history, so the dependency graph is part
of what users have to trust. This page covers the Rust dependency policy
(`cargo deny`), how to update dependencies, and how Nix flake inputs (including
private inputs) are handled.

## What CI checks

`.github/workflows/ci.yml` runs `cargo deny check` on every push and PR, in
addition to the test, clippy, and fmt checks. Locally, from `rust/`:

```sh
nix develop -c cargo deny check
```

`cargo-deny` is part of the Nix dev shell, so no global install is needed. The
configuration is [`rust/deny.toml`](../rust/deny.toml) and covers four checks:

| Check | Policy |
| --- | --- |
| `advisories` | RustSec advisories fail the build. Vulnerable or yanked crates must be upgraded. An ignore is allowed only with a concrete reason in `deny.toml` (currently one: `chrono`, pulled transitively by `rmcp`/`schemars`, not used by bonsai directly). |
| `licenses` | Permissive licenses only: `MIT`, `Apache-2.0`, `ISC`, `Zlib`, `BSL-1.0`, `Unlicense`, `CC0-1.0`, `Unicode-3.0` (plus `MIT OR Apache-2.0` for workspace crates, which matches the repo license). `BSL-1.0` (Boost Software License 1.0) is accepted for `xxhash-rust`, a transitive dependency of `notify` 9. New licenses require an explicit decision here and a note in this file. Copyleft licenses are not allowed. |
| `bans` | Duplicate major versions fail the build; the current transitive exception (`syn` 2) is listed with a reason and must be revisited when its parent is upgraded. Wildcards are allowed only because workspace path dependencies are `publish = false`. |
| `sources` | Only crates.io is allowed. Git dependencies must be added to `allow-git` with a justification, and registry sources other than crates.io are denied. |

The graph is checked for the two Linux targets the flake builds
(`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`). If a new target is
added to `flake.nix`, add it to `[graph] targets` in `deny.toml` too.

## Updating Rust dependencies

Dependencies are pinned by `rust/Cargo.lock`. Prefer targeted updates so the
diff stays reviewable:

```sh
cd rust
nix develop -c cargo update -p <crate>          # or --precise <version>
nix develop -c cargo deny check                 # must stay green
nix develop -c cargo test
nix develop -c cargo fmt --check
```

If `cargo deny check advisories` reports a vulnerability, upgrade to at least
the fixed version named in the advisory. If no fixed version exists, record an
ignore in `rust/deny.toml` with the advisory ID and a reason that explains why
the crate is not reachable or when the ignore must be revisited; do not leave
an unannotated ignore in the config.

The MCP crate pins `rmcp`, `tokio`, `serde`, and `serde_json` exactly; when
bumping one, change the pin in `rust/crates/bonsai-mcp/Cargo.toml` and let
`cargo update` refresh `Cargo.lock` in the same change. `cargo deny check`
should be run after any dependency change, and CI will also run it.

License or ban policy changes belong in the same commit as the dependency
change that motivated them, and should be mentioned in the commit message.

## Nix flake inputs

Flake inputs (`nixpkgs`, `crane`, `flake-utils` in `flake.nix`) are pinned by
`flake.lock`. The lock file records the resolved revision and `narHash`; the
`flake.nix` `url` is only the input selector, not the pinned version.

Update inputs deliberately and commit the lock file with the change:

```sh
# Update every input to its latest selected revision:
nix flake update

# Or one input at a time:
nix flake update nixpkgs
nix flake update crane

# Verify before committing (remember to `git add -A` new tracked files first;
# flake evaluation reads the tracked tree):
nix flake check -L
nix develop -c cargo test
nix develop -c cargo deny check
```

Review the `flake.lock` diff like any other dependency bump: check the
`rev`/`lastModified` changes and run the full checks. The CI Nix store cache is
keyed on `flake.lock` and `rust/Cargo.lock`, so a lock change starts a fresh
cache; that is expected.

### Private inputs and tokens

The current inputs are all public (`github:nixos/nixpkgs`, `github:ipetkov/crane`,
`github:numtide/flake-utils`) and need no credentials. If a private input is
added later, keep credentials out of the repository:

- Do **not** put a token in a `flake.nix` URL, in `flake.lock`, in this
  repository's files, or in a commit message. `flake.lock` only stores the
  resolved revision and hash, so it never needs a secret; the token is needed
  only when Nix fetches that revision.
- Locally, authenticate through Nix's own credential mechanisms rather than a
  URL: e.g. `access-tokens = github.com=<token>` in `~/.config/nix/nix.conf`
  (mode `0600`), or an SSH key/agent with a `git+ssh://` input, or Nix's
  GitHub App/credential helper. Keep the private input's URL token-free.
- In CI, inject the token from a repository secret into the Nix configuration
  for the job (for example via a `NIX_CONFIG` environment value or a protected
  `nix.conf` step) and never echo it. Grant the token read-only access to the
  private input repository only.
- When updating a private input, run `nix flake update <input>` with the
  credential available in the environment, then commit only the resulting
  `flake.lock` change. A reviewer without access to the private repo can still
  review the lock diff and the checks that ran in CI.

Rotate or revoke the token if it is ever exposed; no token is stored in the
Nix store output or in `flake.lock`.
