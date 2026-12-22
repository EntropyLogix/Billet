# Decision: B247, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep unread foreign records unread when the project says something

- Change: In `navigate say` (`src/loop/navigate/channel.rs:295-344`, cursor write at line 340), do not move this project's cursor over foreign records it has not read. After `say`, every foreign record that was unread before it stays unread, and the next reader (`inbox`, `inbox --wait`, start, load, cruise) prints it once. The sender never sees its own new record. Move the cursor past the new record only when no unread foreign record is before it. Add CLI tests: (1) A says, then B says without reading, then B's `inbox` prints A's record and a second `inbox` prints nothing; (2) after parallel `say` from two projects, each project's `inbox` prints every record of the other project once and none of its own.
- Where: `src/loop/navigate/channel.rs:340`; `tests/cli.rs` (channel test near lines 76487-76550, or a new test).
- Done when: The probe from lead-1 (A says, B says, B `inbox`) prints `from A`; after 6+6 parallel `say`, A's `inbox` prints all 6 records of B and B's prints all 6 of A. The new tests pass, and fail when line 340 is put back to `read_cursor(&cursor).max(message.seq)`. All README gates pass.

### D2 (P3) Add tests for four contract points that have none today

- Change: Add assertions (no product change needed) so each of these fails when its point breaks: (a) `navigate shared` refuses overlap with project notes placed outside Git by `navigate place DIR`: the same path, a path inside the notes, and a symlink into the notes, with the message `shared notes overlap the project, loop file or project notes.`; (b) with no `talk` key, `navigate say TEXT` refuses with `talk is set to ask.`; (c) with `navigator_commit: on`, a shared edit prints no `Not committed:` or commit line; (d) a refused `navigate shared DIR` (for example DIR with a foreign file) leaves the loop file without `shared` for the project.
- Where: `tests/cli.rs` (setup test `loop_navigator_shared_setup_refusal_config_and_compatibility`, channel test `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`).
- Done when: Each test fails with its mutant from lead-2 (`L1`, `L11`, `L12`, `L20`) and passes on the fixed code.

## Rejected points

| Point | Reason |
| --- | --- |
| Gate survived mutants `Ch9`, `R16`, `Ch13`, `C21` | Rare cases beyond the listed tests (`Ch9`, `R16`), timing only (`Ch13`), or no CLI path (`C21`); proposals, not work for this round (navigator note 2026-12-21 19:14:18). |

## Decided by the person

None. No contract point changes.

## Sources

- Contract: `cd /config/workspace/Billet && blt show B247` (hash `c7b8a9606781c996`).
- Architecture: `.blt/docs/97838e214c/architecture.md`.
- Contract audit: `.blt/docs/97838e214c/contract-audit.md`.
- Handoff: `.blt/docs/97838e214c/review/round-05/handoff.md`.
- Previous decision: `.blt/docs/97838e214c/review/round-04/decision.md`.
- Reports: `.blt/docs/97838e214c/review/round-05/audit-gate.md` (no findings), `.blt/docs/97838e214c/review/round-05/audit-lead.md` (lead-1 P1, lead-2 P3).
