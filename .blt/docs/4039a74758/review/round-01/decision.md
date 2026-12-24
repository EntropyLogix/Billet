# Decision: B295, round 01 (gate)

## Verdict

changes needed

## Changes

### gate-1 (P2) Do not print the notes start again after `navigate`

- Place: `src/loop/navigate.rs:2244`, `src/loop/navigate/load.rs:259`.
- Exact change: make `navigate` and `navigate load` share the notes-seen
  record of the session since its last compaction. After `navigate` prints
  the notes start in a session, `navigate load` in that session prints the
  lists, `Total` and the last line without the notes start. Keep the current
  reset on a higher compaction count.
- Proof it is done: a test runs `navigate` then `navigate load` in one
  registered session with a transcript and asserts that the second output
  has no `Role:` line and still has `Loaded now:`, `Total:` and the last
  line. The test fails on the current code.

### gate-2 (P2) Remove the paused step from the brainstorm role text

- Place: `loop/roles/brainstorm.md:17-18`,
  `tests/snapshots/loop/navigate/start/expected.json:87`.
- Exact change: remove the step about a `Paused:` line and
  `navigate resume` from the brainstorm role text; renumber the steps if
  needed. Update the start snapshot so it matches the new role text. Make the
  role text test cover all role files for `Paused:` and removed commands.
- Proof it is done: `blt-loop navigate brainstorm TOPIC` prints no `Paused:`
  or `navigate resume`; `cargo test --test cli loop_navigator_role_text_and_docs`
  and the role snapshot tests pass.

### gate-3 (P2) Add the test for the last report of the day file

- Place: `src/loop/navigate/talk.rs:1141-1143`, tests in `talk.rs`.
- Exact change: add a reduced-form or load test with a day file where reports
  come after the last person part and no later person part follows. The load
  file must include the last report text and one summary line for the earlier
  reports and work lines.
- Proof it is done: the new test fails when the final
  `if let Some(report) = last_report { kept[report] = true; }` block is
  removed, and passes with the code as it is now.

### gate-4 (P2) Pin the hook limit to 9,000 characters in the tests

- Place: `src/loop/navigate/hook.rs:9`, `hook.rs:192`, `tests/cli.rs:59810`.
- Exact change: make the hook size tests assert against the literal 9,000,
  not the product constant `LIMIT`, in both the generated size and the line
  length checks. Keep the multi-byte, long-part and escaped-control
  character cases.
- Proof it is done: changing `LIMIT` from 9,000 to 9,001 makes the hook tests
  fail; `cargo test --bin blt-loop hook::tests` and
  `cargo test --test cli loop_hook_compact_speaks_only_in_a_navigator_session`
  pass with the code as it is now.
