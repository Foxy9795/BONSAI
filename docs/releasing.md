# Releasing bonsai

## Release model

bonsai follows **Semantic Versioning 0.x** (`MAJOR.MINOR.PATCH`, starting at
`0.1.0`). It is not date-based: the date in a changelog entry records when a
version shipped, not how it is named.

While the major version is 0:

- **MINOR** (`0.X.0`) — a new release with new capabilities, or any breaking
  change to the CLI, on-disk format, MCP surface, or public library API.
- **PATCH** (`0.X.Y`) — backward-compatible bug fixes, documentation, and
  internal changes only. No breaking changes.
- **MAJOR** (`X.0.0`) — reserved for the 1.0 stability commitment; stay on 0.x
  until the on-disk format and CLI have settled.

Every release is an annotated tag named `vMAJOR.MINOR.PATCH` (for example
`v0.1.0`). The legacy Python implementation is archived at `python-final`; the
Rust line starts at `v0.1.0`.

## Where the version lives

The version is declared once in `rust/Cargo.toml` under
`[workspace.package]`; every crate inherits it via `version.workspace = true`.
The same version is mirrored in two generated/pinned files:

- `rust/Cargo.lock` — each workspace package entry (Cargo refreshes this).
- `flake.nix` — the `version` attributes for packages and checks.

All three must change together, or `cargo --locked` and Nix builds will
disagree with the source tree.

## Changelog

`CHANGELOG.md` follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and is edited by hand:

- Add user-visible changes to the `[Unreleased]` section in the same commit as
  the change. Use the standard groups (`Added`, `Changed`, `Deprecated`,
  `Removed`, `Fixed`, `Security`) and include only the groups that apply.
- Write entries for users, in the imperative ("add", "fix"), and say what
  changed rather than which files were touched.
- Never rewrite a released section. Corrections to a shipped release belong in
  a new PATCH entry.

## Release checklist

1. Start from a clean `main` with the CI-equivalent checks passing:

   ```sh
   cd rust
   cargo test
   cargo fmt --check
   cargo clippy --all-targets
   ```

2. Bump the version in `rust/Cargo.toml` (`[workspace.package]`), refresh
   `rust/Cargo.lock` (for example with `cargo check` in `rust/`), and update
   the `version` attributes in `flake.nix` to the same value.

3. In `CHANGELOG.md`, move the `[Unreleased]` entries under a new
   `## [X.Y.Z] - YYYY-MM-DD` heading dated in UTC, leave a fresh empty
   `## [Unreleased]` above it, and update the comparison links at the bottom.

4. Commit the result with a Conventional Commit title:

   ```sh
   jj describe -m "chore(release): vX.Y.Z"
   ```

5. A human creates and pushes the tag. Agents in this repository never create
   tags or push:

   ```sh
   git tag -a vX.Y.Z -m "bonsai vX.Y.Z"
   git push origin main vX.Y.Z
   ```

6. Optionally verify the flake from the tracked tree (remember to `git add -A`
   new files first):

   ```sh
   nix flake check
   nix build
   ```

## Hotfixes

Fix on `main`, add the entry under `Unreleased`, and release a new PATCH
version by the same checklist. Do not move or delete an existing tag.
