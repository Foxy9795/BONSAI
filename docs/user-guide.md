# Using bonsai — user guide

For a person using bonsai day to day. It walks through installing (see
[`install.md`](install.md) for detail), creating a Trunk, filing and finding
knowledge, exploring it in the viewer, and reviewing what an agent proposes.
For what bonsai is and why, see the [README](../README.md#vision); for agent
rules, see [`agent-guide.md`](agent-guide.md).

Everything below is local: there is no server, no account, and no sync. A
**Trunk** is one independent store (its own content store + event log); `search`
never crosses Trunks, so keep one subject per Trunk.

## First Trunk

```sh
bonsai plant work        # create and switch to a Trunk
bonsai climb             # list Trunks; `*` marks the current one
bonsai climb other       # switch Trunks (or pass --trunk other everywhere)
```

A planted Trunk lives under `$XDG_DATA_HOME/bonsai/<name>` (typically
`~/.local/share/bonsai/<name>`), registered in `~/.config/bonsai/trunks.json`.
A command resolves its store as: `--root <path>` (that exact path) →
`--trunk <name>` → `$BONSAI_ROOT` (that exact path) → `$BONSAI_TRUNK` → the
registry's current Trunk → `~/.bonsai/` as a last-resort default.

## A first working session

Every *data write* names its author before the subcommand — `--author human`,
`agent`, or `root`, with no default. `plant` and `climb` are registry commands
and take no author. This session was verified command by command on a fresh
Trunk:

```sh
# Topics: a DAG, so create the parent before the child
bonsai --author human topic retrieval --name "Retrieval"
bonsai --author human topic memory --name "Memory"
bonsai --author human subtopic memory retrieval

# Arrive a document, assert a belief, file the belief under the topic
mkdir -p notes && printf "Interleaving beats massed practice.\n" > notes/interleaving.md
bonsai --author human arrive notes/interleaving.md --kind note
bonsai --author human believe "mixing tasks hurts retrieval"
bonsai --author human link retrieval <belief-digest>     # from fold/view, below

# Facts are a keyed registry, latest write wins per (kind, claim)
bonsai --author human fact boot.loader choice systemd-boot --reason "UEFI-only"
```

Writes print `accepted: seq N <hash>` — that is the **event** hash, not the
content id, and later commands want the content id (a 64-hex `digest` for
artifacts and beliefs, a `claim id` for facts). Get it from a read command; add
`--full` (or `--json`) when you need the whole 64-hex digest — without it, ids
print as 12-character prefixes:

```sh
bonsai fold --full                # whole current state with full digests
bonsai view Retrieval --full      # one topic, digest, source URI, or fact
bonsai view <digest>              # or resolve an id directly
bonsai search "retrieval"         # deterministic token filter (--match phrase for literal)
bonsai recall "retrieval quality" # BM25F-ranked candidates
bonsai graph                      # topic DAG as Mermaid (also --format dot|tree)
```

Cite the evidence behind a claim — `cite` needs the **full** 64-hex digest of
both the claim and the artifact:

```sh
bonsai --author human cite <belief-digest> <artifact-digest> --offset 0 --length 36
bonsai --author human cite <claim-id> <artifact-digest>      # whole-document cite: no offset/length
```

Corrections are new events, never edits: `withdraw` a false belief (it leaves a
permanent scar), `arrive` a new version of a document to supersede the old one
(keep the exact same `--uri`), or replace a fact by writing it again. Health
checks are read-only:

```sh
bonsai verify    # hash chain + every stored blob
bonsai check     # schema conventions and lineage audit
```

## The viewer

```sh
bonsai-viewer --trunk work --open
```

It prints `bonsai-viewer listening on http://127.0.0.1:4321/` and stays in the
foreground; without `--open`, visit the URL yourself. What you get:

- **Landing page:** one card per Trunk with its topic/artifact/belief/fact
  counts, policy, purpose, and current mark.
- **Rail:** the Trunks on the left, each with its purpose line; switch by
  clicking or by number key.
- **Graph:** a layered topic graph; click a node to focus a radial local
  neighborhood around it. Topics render as rings, items as dots, `see-also`
  edges dashed.
- **Detail panel:** a topic's subtopics and members, a fact's claim and value,
  an artifact's or belief's body with kind/standing badges and its digest,
  source URI, author, and event number.
- **Filter:** narrows nodes by label (it is not full-text search — use
  `bonsai search`/`recall` for that).

The viewer is strictly read-only: loopback-only by default (`--allow-remote`
lifts the loopback check; it serves your store without authentication), `GET`
only, and no write, proposal, or approval UI.

## Working with an agent

Agents write through the CLI or the MCP server; the per-Trunk **policy** decides
what happens ([`policy.md`](policy.md) has the full table):

```sh
bonsai policy                                     # show the preset (default: suggestions)
bonsai --author human policy --set first-party    # let agent writes land directly
bonsai queue                                      # pending agent proposals
bonsai --author human approve <proposal>          # accept (also --edit, --batch, --last)
bonsai --author human decline <proposal> --text "out of scope"
bonsai --author human review                      # interactive queue review
```

Under the default `suggestions` preset, most agent writes are refused and
recorded as proposals for you to approve or decline. The agent never approves
its own work — `approve`/`decline` refuse `--author agent`. Approval commits the
proposal as-is, or with `--edit` your amended version (recorded as
co-authored). The viewer has no approval UI, so review happens in the CLI (or
with the optional OpenCode plugin; see [`../opencode/README.md`](../opencode/README.md)).

## Where to go next

- [`policy.md`](policy.md) — write gate and agent presets in full.
- [`data-safety.md`](data-safety.md) — backups, what `verify` detects and misses, recovery.
- [`agent-guide.md`](agent-guide.md) — if an agent will drive the CLI, this is its rulebook.
- [`SECURITY.md`](../SECURITY.md) — security model and private vulnerability reporting.
