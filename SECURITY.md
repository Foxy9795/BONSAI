# Security policy

Bonsai is a local-first, append-only knowledge store. It holds your notes,
citations, and history in plaintext on your machine, so we take reports about
data loss, corruption, access-control bypasses, and unintended disclosure
seriously.

## Reporting a vulnerability privately

**Do not open a public issue for a suspected security vulnerability.** Public
issues can expose other users before a fix exists.

Report it through GitHub's private vulnerability reporting:

<https://github.com/ineptalchemist/BONSAI/security/advisories/new>

That opens a private advisory visible only to you and the maintainers. If
private reporting is not available on the repository, open a minimal issue
saying that you have a security report to share privately, without technical
details or exploit steps, and a maintainer will follow up with a private
channel.

Please include:

- a short summary of the issue and its impact;
- the affected component (crate, CLI command, MCP server, watcher, viewer, or
  storage format), and the commit or version you tested;
- reproduction steps or a proof of concept, using synthetic data rather than
  real notes or credentials;
- any suggested fix or mitigation you have in mind;
- whether you plan to disclose publicly, and on what timeline.

We will confirm receipt, ask for details if needed, and coordinate disclosure
after a fix or mitigation is available. This is a small project, so timelines
are best-effort rather than contractual.

## Security model and known boundaries

The design is documented in [README.md](README.md) and
[docs/data-safety.md](docs/data-safety.md). In brief:

- **Tamper-evident, not authenticated.** Events are hash-chained, and
  `bonsai verify` detects edits, reordering, interior deletions, and truncation
  below the `log.db.head` anchor. `--author` is self-declared and there are no
  signatures or trusted keys. Someone who can rewrite the whole store and
  recompute every hash can produce a valid-looking replacement history.
- **Local and unencrypted at rest.** Stores default to owner-only permissions
  (`0700` directories, `0600` files), but the log and CAS are plaintext. Shared
  mode (`02770`/`0660`) is opt-in via a setgid parent or `--shared` and exposes
  the store to the owning group.
  `bonsai mark` sensitivity levels are advisory labels, not encryption, redaction,
  or access control. Backups are plaintext copies unless you encrypt them.
- **No built-in replication or backup.** Losing `log.db` loses the event history
  and the folded view; the CAS alone cannot reconstruct names, links, beliefs,
  facts, or history. See [docs/data-safety.md](docs/data-safety.md) for backup
  and recovery guidance.
- **Agent policy is not a security boundary against the OS user.** The
  `forbidden` / `suggestions` / `first-party` presets constrain what the CLI
  accepts from `--author agent`; they do not protect the files from another
  process or user with write access to the store directory.
- **Credential scanning is best-effort.** `sync`, `track`, the watcher, and
  `refresh` skip files matching high-confidence credential shapes and report
  them. `arrive` is an explicit ingest and does not apply that gate, and pattern
  matching is not a guarantee; never rely on it as your only protection against
  committing a secret.
- **The viewer has no authentication.** `bonsai-viewer` binds loopback
  (`127.0.0.1`) by default and refuses non-loopback binds unless
  `--allow-remote` is passed; anyone who can reach a remotely bound port can read
  the store. `bonsai-mcp` uses stdio and inherits the privileges and access of
  the host process that launches it.

## In scope

Examples of reports we want:

- bypassing the write gate, approval flow, or policy presets;
- reading or writing files outside a store directory or registered root
  (path traversal, symlink escapes, unsafe restore/export paths);
- corrupting the log, CAS, or checkpoint in a way `bonsai verify` fails to
  detect;
- unintended disclosure through the viewer, MCP server, export, or error
  output;
- code execution or injection caused by processing a malicious note, filename,
  URI, or imported file;
- flaws in the documented backup/restore or redaction behavior.

## Out of scope

- `--author` being self-declared, absence of encryption at rest, or absence of
  replication/automatic backups — these are documented limitations, not
  vulnerabilities. Reports showing that the documented guarantees are *weaker
  than described* are in scope.
- An attacker who already controls your OS account, your filesystem, or your
  `$HOME` can read and modify the store directly.
- Denial of service against your own local CLI or viewer.
- Vulnerabilities in third-party dependencies with no bonsai-specific impact
  (report those upstream; a bonsai-specific exploit path is welcome here).

## Supported versions

Bonsai is pre-release (`0.0.0`) and developed on `main`. Security fixes target
`main`; no older release line is maintained yet.
