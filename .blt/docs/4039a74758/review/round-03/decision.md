# Decision: B295, round 03 (gate)

## Verdict

changes needed

## Changes

### gate-1 (P2) Classify queued command notices and turns

- Place: `src/loop/navigate/talk.rs:614-624` (`claude` attachment branch),
  `talk.rs:594-604` (`notice_turn`), tests.
- Exact change: queued command prompts must use the same notice rules as
  other user text. A prompt made only of `<channel ...>` blocks is a
  channel notice: no part, and it does not change who started the turn. A
  prompt made only of `<task-notification>` blocks is a task notice: no
  part, and it does not change a running turn. A queued command with
  `commandMode: "task-notification"` starts a `task` turn when no person
  turn is running (decision 4), and does not change a running person turn
  (N1). Normal queued person text stays person text. Add tests for the
  queued channel, queued task text and queued `task-notification` cases in
  the day file, the load file and the hook reader.
- Proof it is done: the new tests fail on the current code: a queued
  channel prompt has no `person` part and no raw `<channel ...>` words;
  following assistant text in a task turn stays `navigator, turn: task`;
  a queued `task-notification` at the start or after a person turn gives
  `navigator, turn: task`; the hook context omits those reports.

### gate-2 (P2) Do not duplicate words from an old day file with a heading line

- Place: `src/loop/navigate/talk.rs:346`, `talk.rs:984-1030`
  (`with_old_words`), `talk.rs:1066-1155` (`parse`), tests.
- Exact change: when a readable transcript refreshes an old no-header day
  file whose person or navigator text has a line in heading form, write
  the file again with the header and only the transcript parts (one part
  with `, lines: N` and the whole text). Do not add the split prefix of
  the old file as a second `person` or `navigator` part. Add a test with
  an old no-header day file, a heading-form line in its person text, and a
  readable transcript; assert the exact day-file text and the load file.
- Proof it is done: the new test passes with one whole part and no extra
  `## HH:MM person` duplicate; on the current code it fails with the
  duplicate part from the probe in gate-2.

### gate-3 (P2) Add the test for old numbered state files

- Place: `tests/cli.rs` (navigator load/removed-commands tests).
- Exact change: add a test that writes an old numbered state file (for
  example `1.txt` with marker words) in the navigator state directory,
  runs `blt-loop navigate`, `navigate load` and `navigate load --list`,
  asserts the marker is not in the output or load file, and asserts the
  state file is still there byte for byte.
- Proof it is done: the test fails on the old code that reads saved
  states and passes now; a mutant that deletes old `.txt` state files in
  `read_talk` must fail the test.

## Sources

- `.blt/docs/4039a74758/review/round-03/handoff.md`
- `.blt/docs/4039a74758/review/round-03/audit-gate.md`
- `.blt/docs/4039a74758/review/round-02/decision.md`
- `.blt/docs/4039a74758/architecture.md`
- `.blt/docs/4039a74758/navigator-points.md`
