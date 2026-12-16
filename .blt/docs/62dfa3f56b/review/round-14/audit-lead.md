# Audit: B159, round 14 (lead)

## Verdict

changes needed

## Code state

Matches the round 14 handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `0ab95c5f550b`, untracked `5cb30ebff89b`. I read the diff from the
branch base and the relevant new files. The probes ran in scratch dirs
and did not change the issue worktree.

## Findings

### lead-1 (P1) A stop can leave a new note file outside the journal

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:515-528,1383-1392,1402-1408,1438-1443`;
  `tests/cli.rs:41712-41729`.
- Problem: The batch creates a file at its final path before it
  records the file in the active journal. A stop in this gap leaves an
  empty file that undo does not remove. The current stop tests pause
  before the create call, not after it succeeds.
- Reproduce: In fresh 1.5.x notes, run `remove thread zed.T10` with a
  done thread `zed.T9` still in `open.md`. On Linux GNU, wrap `open64`
  with `LD_PRELOAD`: call the real function, then send `SIGKILL` if
  `O_CREAT | O_EXCL` succeeded for `history.md` or `.state.json`.
  Run `show chapter general` twice. In each case both reads leave the
  old tree plus the empty file, with no journal left. An empty
  `history.md` blocks `show zed.api --history`; an empty `.state.json`
  blocks even `show chapter general`. Trying the remove again exits 2
  with `was not made by blt-loop` in both cases. A second probe stopped
  just before `record_made` replaced the active journal, after it wrote
  a new slot that named the file. Recovery dropped that slot and still
  left the empty history file. No other program wrote in the notes.
- Expected: A stop before commit restores the exact old tree and
  leaves no journal or stage files. Undo must still keep a foreign file
  that arrived at a path the batch did not create.

## Verified claims

- Round 13 D2: `batch.rs:1375-1392` uses create-new at the final path.
  No `hard_link`, `linkat`, `renameat2` or `rename_exclusive` call
  remains in the navigator code. The Linux GNU shim at
  `tests/cli/loop_navigator_fault.c:95-217` can refuse links and
  `renameat2` without refusing ordinary rename.
- Fresh 1.5.x: `tests/cli.rs:41845-41923` checks `decide`, `pause` and
  `remove thread` with both refusals. It checks the old decision and
  done thread IDs, text and dates, the new files and no leftovers.
  A probe confirmed all three edits and a read that kept the tree.
- `tests/cli.rs:41670-41776` checks late files at both new paths, a
  failure after history is made, and a stop before either create call.
  A probe kept even an empty late file at each path, undid a forced
  error at `.state.json`, and undid a stop before `.state.json` after
  history was made. These cases do not cover the gap in `lead-1`.
- `batch.rs:591-637` reads both old new-file forms and the old
  five- and seven-field forms. `tests/cli.rs:41730-41755` checks an
  old hard-link journal; `:41781-41840` checks the old marked form.
  A probe replayed the marked form twice: it kept the foreign state
  file, removed the batch's history file, and left no journal or stage.
  The older recovery tests at `:39858,39962,43197` also passed.
- Round 13 D1 was later rejected by the person. A swap of an existing
  rewrite target is not in scope. The removal identity and absent-path
  checks at `tests/cli.rs:41510,41560,41609` still pass.
- Contract regression checks: close, reopen, summaries, search and
  replacement (`tests/cli.rs:40916,41216,41377`); remove output, Git
  lookup and foreign files (`:41420,41927,42028,42064,42161`);
  move, rename, pause and number limits (`:38791,42246,42396,42907,43338`);
  older notes and interrupted rename and remove (`:42520,43023,43197`).
  `src/loop/navigate.rs:1534` uses `issue::locate`; the diff leaves
  `src/loop/issue.rs` and `src/store.rs` unchanged. I read the changes
  to usage, the role and the guide.
- `cargo fmt --all -- --check`, `git diff --check` and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  exited 0. `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet` each passed 600 tests
  with one ignored. `cargo check --offline --locked --quiet` passed
  with each target: `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`.
- No contract note IDs were listed. No mutants: the probes checked
  the points with new or changed tests (first legacy edits, late files,
  late failure, interrupted creation and marked journal recovery).

## Not verified

- Windows was not linked or run. macOS and Linux musl were not checked.
  The file call limits were forced on Linux GNU, not tested on a
  second file system.
