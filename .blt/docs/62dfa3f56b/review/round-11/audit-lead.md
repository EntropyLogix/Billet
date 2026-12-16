# Audit: B159, round 11 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD
`ca248cf8ca0a6019b5754e08d66aa1587e8d72da`, diff `b666b87ef2c7`,
untracked `5cb30ebff89b`. I read the diff from the branch base, including
the new navigator files, and ran the checks in the B159 worktree. Probes
used fresh directories in `tmp/`; Git status stayed the same.

## Findings

### lead-1 (P1) A new write can replace or delete a file that was not there at read time

- Kind: forced failure
- Where: `src/loop/navigate.rs:669-695`;
  `src/loop/navigate/batch.rs:1175-1177,1279-1287,1307-1319`.
- Problem: `write_new` checks for an occupied path when it plans the
  batch. The final rename does not keep that rule. Undo also deletes
  the path even if the batch did not put a file there.
- Reproduce: Use a chapter with no `history.md` and a 1.5.x `open.md`
  with one done thread and one open thread, `zed.T10`. Run
  `navigate remove thread zed.T10` with
  `tests/cli/loop_navigator_fault.c` and `BLT_TEST_NAV_PAUSE_AT` set to
  `zed/history.md`. At `nav-paused`, put foreign bytes at that path and
  resume. Exit is 0 and history replaces the bytes. In a fresh run, also
  set `BLT_TEST_NAV_FAIL_AT` and `BLT_TEST_NAV_FAIL_AFTER` to that path.
  Exit is 2 with no success text, but undo deletes the file. In a third
  run, stop the child at the pause after adding the file. The next
  `find` restores the old thread and deletes the foreign file. I also
  saw a new `.state.json` replace foreign bytes at the same pause.
- Expected: Do not replace a file that was absent at read time. Refuse
  when the new write needs an occupied path, with no success text and
  no change to the other notes. Keep the foreign file on write failure
  and on recovery as well.

## Verified claims

- Round 10 D1: `tests/cli.rs:41560` checks a file with different bytes
  and a new file with the same bytes. The removals refuse and compare
  all files and the journal. I also swapped `open.md` for a copy with
  the same bytes after the read; chapter removal refused and all bytes
  stayed. The new-path and recovery tests passed.
- Round 10 D2: `tests/cli.rs:41609` checks topic and thread removal
  when foreign history arrives during the read. I probed the thread
  cases: the file stayed when history was not needed, and the legacy
  case refused with no changes when it was added before planning.
  It still fails after planning; see `lead-1`.
- Both new tests passed on the handoff and failed in a scratch copy
  with the old behavior restored. The D1 test got exit 0 instead of 2
  at `tests/cli.rs:41592`. The D2 test saw changed bytes at
  `tests/cli.rs:41663`. No mutants were needed: the new D1 and D2
  checks also had independent probes; the other behavior tests were
  not changed in this round.
- Contract 1 and 2: `tests/cli.rs:40916,41216,41377,42609,43190`
  check the four kinds, state in views, close refusals, stable IDs,
  search, summaries, replacement and chain checks under closed parents
  after a link is removed.
- Contract 3: `tests/cli.rs:41420,41510,41560,41609,41670,41771,41807,41904,43003`
  check the four remove forms, closed rows, output, foreign files, both
  note stores and Git indexes, a Git call log, `BLT_DIR`, and removal
  outside Git. `src/loop/navigate.rs:1534` uses `issue::locate`; the
  branch diff has no change to `src/loop/issue.rs` or `src/store.rs`.
  The publish and recovery gap is `lead-1`.
- Contract 4 and 5: `tests/cli.rs:38791,41989,42139,42766,43081,43151`
  check retained note data, names, whole-topic moves and old links,
  the current chapter, pause across calls, and which calls can write.
- Contract 6 and 8: `tests/cli.rs:41420,42263,42429,42519,42559,42650,43081,43190,43220,43278,43371`
  check number limits, old dates and text, stable numbers on the
  first edit, old moved and done rows, stale indexes and reads with
  no writes.
- Contract 7: `tests/cli.rs:42766,42940` check all files after a
  late failure, interrupted rename or removal, and cleanup after
  commit. These checks pass; the added file case is `lead-1`.
- Contract 9: `tests/cli.rs:19739,39489` and the navigator prompt
  snapshots check usage, the guide, the role and the views.
  `loop/README.md:708-717` keeps the shared lookup and exact footer rule.
- Contract 10: `cargo fmt --all -- --check`, `git diff --check` and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  passed. The removal suite passed (9 tests). Both full suites,
  `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet`, passed
  (597 passed and 1 ignored each).
- `cargo check --offline --locked --quiet --target x86_64-pc-windows-msvc`
  passed. No `Contract notes:` IDs were listed in the role header.

## Not verified

No Windows link or run. I did not run on other systems.
