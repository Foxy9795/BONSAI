# Write policy and presets

The write gate answers one question per event: may `(actor, event type, discriminator)`
write it? The answer comes from the Trunk's policy map in
`rust/crates/bonsai-substrate/src/authority.rs`.

Actors sit on a ladder (`root > human > agent`), with `system` as a mechanical
side-channel outside the ladder. A policy row is keyed by the actor, the event
type, and — for edges and facts — a discriminator (the edge `relation` or the
fact `kind`). The verdict is one of:

- **lands** (`allow`) — accepted and chained immediately.
- **queues** (`require-approval`) — refused `approval-required` and recorded as
  a `rejected-claim` proposal. Nothing lands until a human or root approves it
  (`approve`), which commits the proposal's embedded event.
- **forbidden** (no row) — refused `forbidden` and recorded as a
  `rejected-claim` refusal. It is not an approvable proposal, and retrying under
  another author is not a workaround.

A specific discriminator row wins; otherwise the gate falls back to a generic
`(actor, event)` row. Agents have no generic `edge` or `fact-*` row, so a
missing or unknown discriminator is forbidden. Structural validation runs
first: an unknown type, bad payload, or retired `decision` fact is rejected
before the policy question is asked.

Presets only move **agent** rows. `root`, `human`, and `system` rows are pinned
and identical in all three presets.

## The three presets

The default is `suggestions` (no `policy-set` event yet). A human or root sets
the preset per Trunk with `bonsai --author human policy --set <preset>`, and
`bonsai policy` prints the current one. The latest `policy-set` event wins; an
untrusted or malformed one is treated as `forbidden`.

| Preset | Effect on agent rows |
|---|---|
| `forbidden` | Removes all 17 relaxable rows. No agent write can land. |
| `suggestions` | The baseline (default): only `topic-create` lands directly; the other proposable rows queue; everything else is forbidden. |
| `first-party` | Lifts all 17 relaxable rows to `allow` (direct agent writes); pinned rows stay as they are. |

## Exact agent table

| Agent row | `forbidden` | `suggestions` (default) | `first-party` | Typical write |
|---|---|---|---|---|
| `artifact-arrived` | forbidden | queues | lands | `arrive`, `rekind`, `sync --propose` |
| `belief-added` | forbidden | queues | lands | `believe` |
| `link` | forbidden | queues | lands | `cite` |
| `topic-create` | forbidden | **lands** | **lands** | `topic` |
| `edge` / `see-also` | forbidden | queues | lands | `see-also` |
| `edge` / `subtopic` | forbidden | forbidden | lands | `subtopic` |
| `fact-added` / `membership` | forbidden | queues | lands | `link <topic> <item>` |
| `fact-replaced` / `membership` | forbidden | queues | lands | replacement membership fact |
| `fact-added` / `track` | forbidden | queues | lands | `track` |
| `fact-replaced` / `track` | forbidden | queues | lands | replacement track fact |
| `fact-added` / `value` | forbidden | queues | lands | `fact <claim> value <v> --cite …` |
| `fact-replaced` / `value` | forbidden | queues | lands | replacement value fact |
| `fact-added` / `choice` | forbidden | queues | lands | `fact <claim> choice <v> --reason …` |
| `fact-replaced` / `choice` | forbidden | queues | lands | replacement choice fact |
| `withdraw` | forbidden | forbidden | lands | `withdraw`, `unlink` |
| `policy-set` | queues (pinned) | queues (pinned) | queues (pinned) | `policy --set` |
| `fact-added` / `name` | forbidden | forbidden | lands | `fact <claim> name <v>` |
| `fact-replaced` / `name` | forbidden | forbidden | lands | replacement name fact |
| `approval` | forbidden | forbidden | forbidden | `approve` (CLI also refuses agents) |
| `proposal-declined` | forbidden | forbidden | forbidden | `decline` (CLI also refuses agents) |
| `sensitivity-mark` | forbidden | forbidden | forbidden | `mark` |

### Relaxable rows

`RELAXABLE_KEYS` has 17 rows. They are the rows a preset may move:

- `artifact-arrived`, `belief-added`, `link`, `topic-create`
- `edge` / `see-also`, `edge` / `subtopic`
- `fact-added` and `fact-replaced` for `membership`, `track`, `value`, `choice`, and `name`
- `withdraw`

Under `suggestions` each row keeps its baseline verdict (`topic-create` is
`allow`; `subtopic` and `withdraw` are `forbidden`; the rest require approval);
under `first-party` they are all `allow`; under `forbidden` they are removed.
There are no proposal-only rows: `choice` and `name` facts are relaxable like
the other content facts.

### Pinned rows

`policy-set` is present for agents as `require-approval` and is not in
`RELAXABLE_KEYS`, so it queues in all three presets — including `forbidden`.
The other agent rows (`approval`, `proposal-declined`, `sensitivity-mark`) have
no agent key at all: they are forbidden in every preset.

## Other actors

- **`root` and `human`** are `allow` for every non-internal event type:
  `artifact-arrived`, `belief-added`, `fact-added`, `fact-replaced`, `link`,
  `edge`, `withdraw`, `approval`, `proposal-declined`, `sensitivity-mark`,
  `topic-create`, and `policy-set`. No preset changes this.
- **`system`** is outside the ladder. Its rows are pinned across presets:
  `artifact-arrived` is `allow`, and `fact-added` / `track` is `allow`; every
  other type is forbidden. In `log.rs` the `system` branch additionally admits
  only `artifact-arrived`, with payload-conditional mirror checks; the watcher
  records new track facts as `human`.

## What the policy does not decide

The policy tier is authority only. Once a write is allowed, the gate's stateful
checks still apply in every preset. Examples: an agent may supersede or
withdraw only agent-authored content (`target-not-owned`); cites and link
subjects must resolve; `value` facts require cites; `choice` facts require a
reason.

Bulk operations are CLI-level checks for agents, not policy rows: outside
`first-party`, `sync` without `--propose`, `link --under`, and an initial
`track` with no live arrival are human/root only; under `first-party` agents
may run them directly. `sync --propose` remains the `suggestions` path and
queues one `artifact-arrived` proposal per changed file.
