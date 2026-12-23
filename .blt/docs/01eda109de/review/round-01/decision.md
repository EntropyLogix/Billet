# Decision: B282, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Do point 4 (lead-1)

- Change: in the point on `cruise` in `loop/roles/navigator.md`, before `` `--role` takes those names for a role`` is described, say once: `` `--profile` gives the agents of all roles; `--role` changes only the roles it names.`` Remove `` `--role` keeps the other roles`` further on. The rest of that point keeps its meaning.
- Where: `loop/roles/navigator.md:185-199`
- Done when: the text is as in contract point 4; the handoff table has a row for it; `tests/cli.rs` (`loop_navigator_role_text_and_docs`) and the navigator snapshots read the new text and pass.

### D2 (P2) Use the words of the docs in place of `notebook` (lead-2)

- Change: the refusals `cannot rename chapter across notebooks`, `cannot move decision across notebooks`, `cannot move thread across notebooks`, `cannot move with cross-notebook decision chain` and `cannot move with cross-notebook thread link` name the two places as the docs do (project notes, shared notes), in simple words, with the same meaning (what cannot move, and that it links to or goes to the other notes).
- Where: `src/loop/navigate.rs:306`, `:351`, `:365`; `src/loop/navigate/edits.rs:147`, `:154`, `:172`, `:1852`, `:1861`, `:2104`, `:2116`
- Done when: `grep -rn notebook src/ | grep '"'` finds no message text; the asserts at `tests/cli.rs:82261-82271`, `:82530`, `:82544`, `:82556`, `:82564`, `:82744` read the new texts and pass; the handoff table lists each text.

### D3 (P3) A true text for `seq` 0 (lead-3)

- Change: a channel record with `seq` 0 gets a text that is true also on the first line; `seq is not greater than the last` shows only when there is a last record. Exit code 2, `bad record (...)` and the `Next:` line stay.
- Where: `src/loop/navigate/channel.rs:169-174`
- Done when: a test writes a channel file whose only line has `seq` 0, runs `navigate inbox`, and asserts the new text; the existing test for a repeated `seq` still asserts `seq is not greater than the last`.

### D4 (P3) `talk is set to ask.` also when `talk` is not set (lead-4)

- Change: the refusal of `navigate say TEXT` without `--allow` says a thing that is true when `talk` is not in the loop file, in the same words as the role text (``When `talk` is `ask` ``). `Next:` stays.
- Where: `src/loop/navigate.rs:1797-1799`
- Done when: a test with no `talk` in the loop file asserts the new refusal line; the handoff table lists it.

All rounds: rebase on the current `main` (0a558de and 546a519 change `tests/cli.rs` in other hunks), then pass `cargo fmt`, `cargo clippy -D warnings` and the full test suite.

## Rejected points

| Point | Reason |
| --- | --- |
| Navigator: is `waits for the next step` true in `engine.rs`? | Yes. It shows only after a timeout with no stop, no live session and no external wait; a dead driver is started again in the loop. The engine is between steps, and `cruise.rs:366` uses the same text for that state (audit-lead, Verified claims). |
| Navigator: `does not match the old decision` in `review_write.rs` | Kept. Only `decision.md` takes this path, the journal field is `old_decision`, and the text is true. |
| Navigator: `mkdir_p` messages in `edits.rs` | Kept. The path named is the one the command needs; when a parent fails, the text is still true, and it has the same form as `edits.rs:402`, `brainstorm.rs:758`, `navigate.rs:2014`. Earlier checks refuse first in my probes. |
| Other rows of the handoff table | Kept: each keeps its meaning and follows the rule (audit-lead, Verified claims). |

## Decided by the person

No contract point changed in this round. Point 4 was added to the contract by the person before this audit (navigator note 2026-12-23 06:01:08); D1 does it.

## Sources

- `.blt/docs/01eda109de/review/round-01/handoff.md`
- `.blt/docs/01eda109de/review/round-01/audit-lead.md` (the only report of this round)
