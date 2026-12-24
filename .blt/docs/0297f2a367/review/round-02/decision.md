# Decision: B301, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Keep `load --list` read-only for registration

- Change: Keep `Choice::List` out of registration.
- Place: `src/loop/navigate/load.rs`.
- Proof: `loop_navigator_session_stays_the_navigator_of_its_first_project` passes.

### D2 (P2) Keep one-project ownership for new sessions

- Change: Keep the foreign-project line and no-registration behavior for `navigate`, `navigate load` and `--list`, including linked worktrees and a removed project.
- Place: `src/loop/navigate/load.rs` and `src/loop/navigate.rs`.
- Proof: `loop_navigator_session_stays_the_navigator_of_its_first_project` passes.

### D3 (P2) Put the read line first and last

- Change: Keep the talk part before notes and repeat the final `Read` line at the end when notes are shown.
- Place: `src/loop/navigate/load.rs`.
- Proof: `loop_navigator_load_puts_the_read_line_first_and_last_in_a_long_output` passes.

### D4 (P2) Warn on long navigator output

- Change: Keep the 25,000-character first-line warning for `navigate` and `navigate load`.
- Place: `src/loop/navigate.rs`.
- Proof: the long-output focused test passes.

### D5 (P2) Select hook days at the 60 KB boundary

- Change: Keep `--days 1` for 60 KB or more and `--days 2` below it, with no hook file writes.
- Place: `src/loop/navigate/hook.rs` and `src/loop/navigate/load.rs`.
- Proof: `loop_hook_compact_asks_for_one_day_when_the_newest_day_is_large` passes.

### D6 (P2) Preserve image parts

- Change: Keep `[image]` as a separate person part for Claude and Codex image blocks.
- Place: `src/loop/navigate/talk.rs`.
- Proof: `loop_navigator_load_shows_an_image_of_the_person` passes.

### D7 (P2) Recognize legacy registrations without `root`

- Change: Keep a foreign session owned by its live project when `root` is absent, using transcript `cwd`, and show the unknown-owner line when no project path is found.
- Place: `src/loop/navigate/load.rs` and `src/loop/navigate/transcripts.rs`.
- Proof: the old-registration test passes. Its D7 mutant fails the test.

### D8 (P1) Make registration all or nothing, including `started`

- Change: Include the `started` write in the registration transaction. If writing `root`, `sessions` or `started` fails, restore every previous registration file, report the failure in the first line, and do not continue as if the session joined.
- Place: `src/loop/navigate.rs:2337-2341`, `src/loop/navigate/transcripts.rs:255-263`, and the registration path in `src/loop/navigate/load.rs`.
- Proof: not done. A forced `started` directory makes `navigate` add `claude:s2` to `sessions` without a failure line, while `started` remains unwritable. Lead finding `lead-1`.

## Rejected points

None. D1 through D8 are contract points. D8 needs the additional `started` rollback before acceptance.

## Sources

- `blt show B301`
- `.blt/docs/0297f2a367/review/round-02/handoff.md`
- `.blt/docs/0297f2a367/review/round-01/decision.md`
- `.blt/docs/0297f2a367/review/round-02/audit-lead.md`
- Focused navigator tests, registration unit tests, and all repository gates named in the handoff
