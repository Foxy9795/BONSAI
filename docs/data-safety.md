# Data safety, backups, and recovery

Bonsai is local-first: a Trunk lives in one directory on your machine. There is
no server, no sync service, and no automatic backup. This page explains what the
on-disk format does and does not guarantee, how to back up a Trunk, what
`bonsai verify` checks, and how to recover from disk failure.

## What a Trunk is on disk

A Trunk is a self-contained directory. By default, a planted Trunk lives at
`~/.local/share/bonsai/<name>` (or `$XDG_DATA_HOME/bonsai/<name>`); the Trunk
registry is `~/.config/bonsai/trunks.json` (or
`$XDG_CONFIG_HOME/bonsai/trunks.json`). Run `bonsai climb` to see the exact path
of each named Trunk, or `bonsai climb --json` for machine-readable output. A
store opened with `--root` may live anywhere.

```
<store>/
  log.db            SQLite event log — the durable source of truth
  log.db.head       anchor: {"seq": N, "hash": "<event hash>"}
  cas/ab/cdef...    content-addressed blobs: cas/<sha256[0..2]>/<sha256[2..]>
  log.db.lock       advisory write-lock file (not data)
```

SQLite may also leave `log.db-journal` (or `log.db-wal` / `log.db-shm`)
alongside the database; copy them if present. The `.head` anchor is replaced
atomically with a temporary file plus rename after each event is inserted.

Permissions default to owner-only: directories `0700`, files `0600`. In a
`setgid` shared directory the store uses `02770` / `0660` so a group can share
it; that is a deliberate opt-in and means every group member can read the notes.
`bonsai init --shared` and `bonsai plant <name> --shared` opt a store in
explicitly even when its parent directory is not setgid, and the store
directory keeps its setgid bit so later opens stay shared. If a private store
is moved under a setgid parent, the next non-read-only open warns and repairs
the store (including existing CAS blobs) to the shared modes instead of
leaving it silently private.

## What the log guarantees

- **Append-only through the API.** Events are never edited or deleted in
  place. Corrections are new events (`withdraw`, `fact-replaced`, `supersedes`);
  refused writes are recorded as `rejected-claim` events rather than dropped.
  History stays inspectable (`bonsai log`, `bonsai history`).
- **Hash chain.** Each event's `hash` is SHA-256 over a canonical encoding of
  `{seq, type, payload, prev_hash, author}`, and `prev_hash` names the previous
  event's hash. `seq` is contiguous from 1. Changing a stored payload, author,
  type, or link; deleting an interior row; inserting or reordering rows breaks
  the chain.
- **Head anchor.** `log.db.head` records the latest `seq` and `hash`. If
  `log.db` is truncated or rolled back below the anchor, verification fails. A
  crash between inserting an event and updating the anchor leaves an older
  anchor that still names an existing event; the next write catches it up.
- **Content-addressed blobs.** An artifact or belief body is stored under
  `sha256(bytes)` of the content itself, in `cas/<first two hex>/<rest>`. Blob
  writes go to a temporary file and are renamed into place, so a reader does
  not observe a half-written blob. The digest is both the address and the
  integrity check.
- **Deterministic view.** `view = fold(log)`: the current state is recomputed
  from the log with no model and no mutable index. Anything derived (topics,
  standing, graphs, search) can be rebuilt from `log.db` plus the blobs it
  references.

Bonsai does not fsync blobs or the anchor itself and has no repair command: it
relies on SQLite for `log.db` durability and on atomic rename for blob and
anchor writes, and leaves power-loss durability to your OS, filesystem, and
SQLite settings. Keep backups instead of trusting a single disk.

## What `bonsai verify` checks

`bonsai verify` runs two checks and exits `0` only if both pass:

1. **Hash chain.** It reads every row in `log.db` and checks that `seq` starts
   at 1 and is contiguous, that every `prev_hash` matches the preceding row's
   `hash`, and that recomputing the hash from the stored fields equals the
   stored `hash`. If `log.db.head` is present, it also checks that the log has
   not become shorter than the anchored `seq` and that the anchored hash exists
   at that sequence.
2. **Referenced blobs.** For every `artifact-arrived` and `belief-added` event,
   it reads the `sha256` from the payload and checks that the blob exists in
   `cas/` and that re-hashing its bytes equals the digest. Missing or modified
   blobs fail this check.

On success it prints:

```
chain ok: <N> events, head <12 hex>
content ok: every artifact and belief blob hashes to its digest
```

On failure it prints either `CHAIN BROKEN: verify() failed` (chain or anchor
problem) or `chain ok: ...` followed by
`CONTENT BROKEN: a stored blob does not hash to its digest`, and exits `1`.

### What `verify` does not detect

- **Forged history.** There are no signatures and `--author` is self-declared.
  `verify` is tamper-evident against corruption and partial edits, not
  tamper-proof: someone who rewrites the entire log consistently and recomputes
  every hash (and the anchor) can make a different history verify cleanly. For
  that reason, keep backups on media the store's writer cannot rewrite.
- **A missing anchor.** If `log.db.head` is absent, the chain check skips the
  truncation/rollback check and can still pass. Back it up and restore it with
  `log.db`.
- **Unreferenced blobs.** Only digests referenced by `artifact-arrived` and
  `belief-added` events are checked. Extra or orphaned files in `cas/` are not
  examined.
- **General database/disk health.** `verify` does not run `PRAGMA
  integrity_check` or repair SQLite pages. A badly damaged `log.db` may cause a
  command to error instead of printing a clean verdict.
- **Vault files and config.** Original files in your synced directories, the
  Trunk registry, and `trunks.json` are outside the store's verification.

## How to back up a Trunk

The backup is the **entire store directory** from one consistent point in time:
`cas/` plus `log.db` plus `log.db.head`. Nothing else is required.

### 1. Quiesce writers

Stop anything that can append while you copy: `bonsai-watch`, any running
`bonsai-mcp` server, and long-running shell jobs. The viewer is read-only, but
stopping it too is simplest. Taking an atomic filesystem snapshot (ZFS, btrfs,
LVM, APFS) of the directory is an alternative to stopping processes.

Do not copy `log.db` and `cas/` from different moments while a writer is active:
`log.db` can begin referencing a blob that your copy has not picked up yet, or
`log.db.head` can advance past a copy of `log.db`.

### 2. Verify the source

```sh
bonsai --trunk work verify
```

Fix or document any failure before archiving that state.

### 3. Copy the directory

```sh
STORE="$HOME/.local/share/bonsai/work"          # path from `bonsai climb`
DEST="$HOME/backups/bonsai/work-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$DEST"
cp -a "$STORE"/. "$DEST"/
```

`cp -a` keeps permissions and timestamps; keep the copied directory owner-only
(`chmod 700 "$DEST"` if needed). A tarball works the same way:

```sh
tar -czf "$HOME/backups/bonsai/work-$(date +%Y%m%d-%H%M%S).tar.gz" \
  -C "$(dirname "$STORE")" "$(basename "$STORE")"
```

Include dotfiles and any SQLite sidecar files — copying the whole directory with
`cp -a "$STORE"/.` or `tar -C` does that.

### 4. Verify the copy

```sh
bonsai --root "$DEST" verify
```

A backup that has never been restored and verified is only a hope. Periodically
extract one into a temporary directory, run `verify`, and check a few notes with
`bonsai --root <copy> fold`.

### 5. Keep copies off the machine, and encrypt them

The store and its backups are plaintext. Use an encrypted, versioned backup
tool (for example restic, borg, or age/gpg around the archive) and push it to a
different disk or host. Aim for at least three copies, on two kinds of media,
with one off-site. Back up `~/.config/bonsai/trunks.json` too if you want to
remember the registry paths and roots; it is configuration, not note data.

A simple cron/systemd timer can run the steps above after stopping and
restarting the watcher. Retain several generations rather than overwriting the
only copy — a corrupted or mistakenly deleted note will be in the older
generations.

## Restoring

Restore the whole directory from one backup. `cas/` blobs are additive and
immutable, so a mixture of a newer `cas/` with an older `log.db` is harmless
(extra blobs are ignored), but never mix a newer `log.db` with an older `cas/`
that lacks blobs it references. Keep `log.db` and `log.db.head` from the same
backup.

```sh
mkdir -p "$HOME/restored"
tar -xzf "$HOME/backups/bonsai/work-YYYYMMDD-HHMMSS.tar.gz" -C "$HOME/restored"
chmod 700 "$HOME/restored/work"
bonsai --root "$HOME/restored/work" verify
```

To make the restored directory the named Trunk again, unregister the old path
without deleting it and re-plant at the restored path:

```sh
bonsai chop work                          # unregister only; the old directory stays
bonsai plant work --path "$HOME/restored/work"
```

`chop --delete` really deletes the directory; do not use it until the restored
copy verifies.

### Recovering one damaged blob

If only a blob is damaged (for example `verify` reports `CONTENT BROKEN` and you
know which note), copy that one file back from a good backup:
`cas/<first two hex>/<remaining hex>`. Then run `verify` again. Do not delete
`log.db` or `.head` while troubleshooting.

### When `log.db` is lost or corrupt

This is the serious case. `cas/` alone is a pool of blobs keyed by hash; it does
not record which blob is which note, its URI, version lineage, beliefs, facts,
citations, topics, or withdrawn history. **If `log.db` is gone and you have no
backup, the store's state cannot be reconstructed from `cas/`.** Restore
`log.db` (and `log.db.head`) plus `cas/` from a backup; if you only lost the
database, restoring `log.db` and `log.db.head` from the same backup is enough,
because existing blobs are content-addressed and unchanged.

## `bonsai export` is not a backup

`bonsai export --out DIR` renders the read-only Obsidian mirror: `MOC.md`, topic
pages, schema documents, and the current versions of `note`-kind artifacts that
have a `source_uri`. It deliberately omits source/decision artifacts, beliefs,
facts, links, citations, history, withdrawn items, and rejected claims. It
regenerates its `topics/`, `notes/`, and `schemas/` Markdown files and removes
any `.md` file in those directories that it did not generate. It is a disposable
display of the fold, not a backup of the store. For data-loss protection, back
up the raw `cas/` + `log.db` + `log.db.head` directory; you may add an `export`
for convenient browsing, but never rely on it as your only copy.

## Security notes for stored notes

- **Plaintext at rest.** Bonsai does not encrypt `log.db`, `cas/`, or backups.
  Anyone with read access to the store directory (or a backup) can read every
  note and its history. Rely on OS permissions, disk encryption, and encrypted
  backups.
- **Sensitivity marks are labels.** `bonsai mark` records an advisory level; it
  does not redact content, hide it from search/export/viewer, or restrict access.
- **Secret scanning is partial.** `sync`, `track`, the watcher, and `refresh`
  skip files that match high-confidence credential shapes and report them;
  `arrive` stores exactly what you give it. A credential that slips through
  remains in `log.db`/`cas/` history even after you withdraw the event, so
  rotate the secret and restore from a pre-exposure backup if needed.
- **The viewer is local-only by default.** It binds `127.0.0.1` and refuses
  non-loopback binds unless `--allow-remote` is explicit; there is no
  authentication, so do not expose it to an untrusted network.

For vulnerability reporting, see [SECURITY.md](../SECURITY.md).
