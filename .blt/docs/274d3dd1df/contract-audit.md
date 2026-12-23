# Contract audit: B268

## Verdict

changes needed

## Findings

### CA1 (P2) The first read has no defined starting mark

- Where: issue item 2 and architecture D5
- Problem: The contract does not define the value of a missing `read[W]` entry when a writer first appears in an existing channel. The required result is therefore not verifiable. A new writer could treat all existing messages as unread, or start at the current end and show none.
- Reproduce: Put valid messages in `W1.jsonl`, create a second writer in the same channel without a `W2.json` read entry, then run its first `start` or `inbox`.
- Expected: State the rule explicitly. The simple rule should be a missing mark of zero, so every valid existing message is shown once and the resulting mark is saved after it is shown.

### CA2 (P2) Own `person-through` messages conflict with the read rule

- Where: issue item 9 and architecture D5 and D7
- Problem: D7 says a terminal `person` message is unread for the navigator of its own project. It also defines `person-through` as a person form, but D5 excludes only messages whose `by` is `person` when selecting messages from the reader's own file. The contract does not say whether `person-through` is unread for that navigator.
- Reproduce: Run `navigate say --person TEXT` through a navigator whose writer is the same project, then run that navigator's next `start` or `inbox`.
- Expected: Define both person forms in one rule. A `person-through` message should be unread for the navigator of that project, just like `person`, and both should advance that writer's read mark when shown.

### CA3 (P2) Two waits in one writer have undefined consumption

- Where: issue item 4 and architecture D5 and D8
- Problem: `inbox --wait` and `cruise --wait` use one writer and one read map. D8 permits both waits to hold the shared listen lock at the same time, but the contract does not define which wait receives a new message or whether one must refuse. One process can mark a message read while the other remains waiting indefinitely.
- Reproduce: Start `inbox --wait` and `cruise --wait` for the same project and channel, then send one message from another writer.
- Expected: Specify one deterministic behavior and its output. Either reject a second wait for the same writer, or define how both commands coordinate and terminate without losing the message or leaving one wait with no stated next step.

### CA4 (P2) Concurrent first use can create different machine IDs

- Where: issue item 1 and architecture D2
- Problem: The contract requires one machine ID for all projects but gives no atomic create-or-lock rule for the shared `STATE/blt-loop/machine-id`. Two first commands can both observe a missing file, generate different IDs, and then overwrite or use different values.
- Reproduce: Remove `STATE/blt-loop/machine-id`, then start `navigate say` or another channel command concurrently from two projects on the same machine.
- Expected: Define an atomic initialization rule. Exactly one generated ID must win, and every concurrent caller must read that same value before creating its writer ID.

## Sources

- `.blt/docs/274d3dd1df/architecture.md`, decisions D2, D5, D7, D8
- `blt show B268`, issue items 1, 2 and 9
- `src/loop/navigate/channel.rs`, current cursor and wait implementation that the contract replaces
- `.blt/docs/274d3dd1df/questions/01-architect.md`, the person's decisions for D7

## Not verified

- The implementation is not changed yet. These findings are contract gaps that must be resolved before development.
