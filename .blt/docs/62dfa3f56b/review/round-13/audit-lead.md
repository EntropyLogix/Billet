# Audit: B159, round 13 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `b3547e5b4b56`, untracked `5cb30ebff89b`. I read the diff from the
branch base and the new files. The probes wrote only in new dirs under
`tmp/`. The worktree status did not change.

## Findings

### lead-1 (P1) Remove loses a file that took the place of a note

- Kind: forced failure
- Where: `src/loop/navigate/edits.rs:809-867`,
  `src/loop/navigate.rs:685-698`, `src/loop/navigate/batch.rs:1339-1363`.
- Problem: The batch checks file identity for a file removed by path,
  but not for a file rewritten to remove a row. It backs up the file at
  that path and deletes the backup on commit, even when it is not the
  file the tool read.
- Reproduce: Make `zed.api` with decision 1 and open thread `zed.T1`.
  In fresh runs, pause `remove decision zed.api 1` while reading
  `topics/api.md`, and `remove thread zed.T1` and `remove topic zed.api`
  while reading `open.md`. Use `BLT_TEST_NAV_READ_PAUSE_AT` with
  `tests/cli/loop_navigator_fault.c`. After `nav-read-paused`, move the
  file out and write `foreign file` at its old path. Resume. All three
  runs exit 0, print success and lose the foreign bytes.
- Expected: Refuse if the file that would be replaced is not the one
  that was read. Keep the foreign file and the rest of the notes as
  they were at resume. Print no success line.

### lead-2 (P1) First legacy edits require a no-replace rename

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:1358-1365,1483-1514`,
  `src/loop/navigate.rs:671-698`.
- Problem: New note files no longer need hard links, but they now need
  a rename that refuses an existing target. A file store can allow
  ordinary create, rename and delete, but refuse this form. On that
  store a 1.5.x edit cannot make `.state.json` or `history.md`. The
  1.5.1 batch used an ordinary rename for new files.
- Reproduce: Use fresh 1.5.x notes with one decision, a done thread
  `T9` and an open thread `T10`. On Linux GNU, use `LD_PRELOAD` to make
  only `renameat2` return `EOPNOTSUPP`. `decide zed.api "New choice"`
  and `pause` exit 2 at `.state.json`; `remove thread zed.T10` exits 2
  at `history.md`. The tree stays unchanged and there is no success
  text. The same edits succeed without the shim.
- Expected: The edits work when the path is free even on a store that
  lacks this form of rename. Keep the rule against replacing a late
  file, and undo only the batch's changes on failure or restart.


## Verified claims

- Round 12 D1: `tests/cli.rs:41785-41861` checks all three fresh legacy
  edits with hard links refused, including a read with no writes,
  old IDs and dates, new files and no files left by the batch. My
  independent probe confirmed these three edits work with that
  fault. `lead-2` covers the new file store limit.
- Round 11 D1: `tests/cli.rs:41670-41781` checks refusal, late write
  failure and restart with and without foreign bytes. The
  `.state.json` cases check that `history.md` was put in place first.
  The old hard-link journal case keeps the foreign file and undoes
  the batch's link. Probes kept late files at both new paths. Another
  stopped during undo just after moving the new history file back
  to its stage. Two reads then gave the old tree with no leftovers.
- Round 10 D1 and D2: `tests/cli.rs:41510,41560,41609` check a new
  foreign file, a replacement with equal or different bytes, and a
  history file absent at read time. `loop/README.md:708-719` keeps the
  shared lookup and fixed notice. `lead-1` covers unchecked writes to
  files already present at read time.
- Contract 1: `tests/cli.rs:40916,43385` check the close and reopen
  forms, closed parents, views, `general`, and read-only views with
  a stale index.
- Contract 2: `tests/cli.rs:41216,41377` check summaries, stable IDs,
  matching rows, no matches, literal `--replaces`, and chain refusal
  after removing a middle link and closing the other decision's
  parents.
- Contract 3: `tests/cli.rs:41420,41865,41966,42002,42099,43198`
  check removal forms and views, the fixed notice, committed and
  uncommitted notes, and Git and non-Git cases. The linked checkout
  test compares the exact Git calls with `find` and checks both
  note stores, Git indexes and `BLT_DIR`. `src/loop/navigate.rs:1534`
  uses `issue::locate`. The diff leaves `src/loop/issue.rs` and
  `src/store.rs` unchanged.
- Contracts 4 to 6: `tests/cli.rs:38791,42184,43276,42961` check moves
  and renames, refusals, old thread links and the current chapter.
  `:42334,43346` check pause across calls, allowed reads and removes,
  and refusal before target checks. `:41420,42714,42754,42845,43276,43566`
  check number limits after close, remove, move and rename.
- Contracts 7 and 8: `tests/cli.rs:42961,43135` check late failure,
  stopped rename and remove, and recovery after commit. `:39858,39962`
  exercise the five-field journal, `:43135` the seven-field removal
  journal and `:41670` both eight-field forms. `:41785,42458,42624,43385,43415,43473`
  check legacy notes, stable IDs and dates, stale indexes and old
  done and moved rows.
- Contracts 9 and 10: Read the role, guide and help diff. The usage
  and role tests at `tests/cli.rs:19739,39489` and the snapshots were
  included in the full runs. `cargo fmt --all -- --check`,
  `git diff --check` and `cargo clippy --offline --locked --quiet
  --all-targets -- -D warnings` exited 0. The full stable and Rust
  1.89 suites each passed 599 tests, with one ignored. Both Windows
  targets in the handoff passed `cargo check`.
- No contract note IDs were listed in the role header. No mutants:
  probes checked the changed points, including new writes without
  links, late files and restart during undo. The other cited points
  have no new test in this round.

## Not verified

- Windows was not linked or run. macOS and Linux musl were not tested
  here. The file store limits were checked by forcing a system call
  result, not by mounting a second file system.
