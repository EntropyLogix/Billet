# Audit: B159, round 15 (lead)

## Verdict

changes needed

## Code state

Matches the round 15 handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `5b7d8abc00e1`, untracked `5cb30ebff89b`. I read the diff from
round 14 and checked the changed files (`src/loop/navigate/batch.rs`,
`tests/cli/loop_navigator_fault.c`, `tests/cli.rs`). The probes and mutant
ran in a temporary directory under `tmp/` that was deleted after the run,
without changing the issue worktree.

## Findings

### lead-1 (P1) Interrupted rollback of a sealed batch removes a foreign file

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:1423-1435,1448-1453,1484-1486`;
  `tests/cli.rs:41670-41777,41886-41930`.
- Problem: Under `NewFiles::Sealed`, `rollback` removes a new target file
  whenever its `.tmp.` stage file is absent (`:1449-1451`), and then
  deletes every stage file (`:1485`) before `recover_one` removes the
  active journal (`:1430`). If a late foreign file sits at `history.md`
  or `.state.json` before the write-time check (`:1397`), a stop or error
  after `rollback` unlinks that target's stage file and before it removes
  `.tmp.active` leaves a `"sealed"` active journal with no stage file.
  The next read replays `rollback` and removes the foreign file (or fails
  with `Is a directory` and leaves `.tmp.active` stuck if the foreign path
  is a directory).
- Reproduce: In fresh 1.5.x notes (`general` plus `zed` with done `T9` and
  open `T10`), run `blt-loop navigate remove thread zed.T10` with an
  `LD_PRELOAD` shim that refuses `link`/`linkat` and `renameat2` and
  pauses at `statx` after the second `.tmp.active` rename on
  `chapters/zed/history.md` or `.state.json`. Write a foreign file there
  (tested both `foreign bytes\n` and empty `""`), then send `SIGKILL`
  just after `unlink`/`unlinkat` removes `<target>.tmp.*` in two ways:
  (1) during the failing `remove` command's own rollback, and (2) during
  the first `blt-loop navigate show chapter general` recovery read after
  killing `remove` at the pause. Then run a plain
  `blt-loop navigate show chapter general`. In all six runs, `show`
  exited 0, deleted the foreign file, and left no journal or stage files.
  When a foreign directory was placed at either target before the inline
  rollback stop, `show` exited 2 with `Is a directory (os error 21)` and
  left `.tmp.active` on disk.
- Expected: Recovery of a batch with new note files stays safe if rollback
  or recovery stops or fails at any step. A later read keeps any late
  foreign file (empty or non-empty) at `history.md` or `.state.json`,
  restores the rest of the old tree, leaves no journal or stage files,
  and does not wedge when a foreign directory sits at a new target path.

### lead-2 (P2) Tests do not catch dropping the staged journal phase

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:97-100,1447`;
  `tests/cli.rs:41860-41884`.
- Problem: `manifest_bytes` writes `"staged"` before sealing and `"sealed"`
  after staging, and `rollback` skips new targets for `NewFiles::Staged`
  (`:1447`). `loop_navigator_recovers_stops_around_new_note_files` stops
  before the first and second active-slot renames with no foreign file at
  the new paths, so no test checks recovery of a `"staged"` journal with
  a foreign file at a new target.
- Reproduce: In a temporary copy of the worktree, change `manifest_bytes`
  (`batch.rs:97-100`) to always write `"sealed"` and run
  `cargo test --offline --locked --quiet --test cli loop_navigator_`: all
  64 tests pass (exit 0). Then run `blt-loop navigate remove thread zed.T10`
  on fresh 1.5.x notes with `LD_PRELOAD` refusing links and `renameat2`,
  pausing just after the first `.tmp.new` to `.tmp.active` rename (before
  `history.md.tmp.*` is created). Write `foreign bytes\n` to
  `chapters/zed/history.md`, kill `remove` with `SIGKILL`, and run
  `blt-loop navigate show chapter general` twice. Unmutated `blt-loop`
  writes phase `"staged"` and keeps `history.md`; the mutant writes phase
  `"sealed"` and deletes the foreign `history.md`.
- Expected: A test stops a batch while its active journal is `"staged"`
  (before stage creation or sealing) with a foreign file at a new target
  path, checks that recovery keeps the foreign file and restores the tree
  with no leftovers, and fails if the initial phase becomes `"sealed"`.

## Verified claims

- Round 14 D1 (`tests/cli.rs:41797-41930`, `batch.rs:1384-1453`): probes
  in fresh 1.5.x notes with `link`/`linkat` and `renameat2` refused
  confirmed:
  - Stopping right after `rename(staged, target)` for `history.md` or
    `.state.json` left two plain `show chapter general` reads restoring
    the exact old tree with exit 0 and no leftovers, after which
    `remove thread zed.T10` exited 0 and created both files.
  - Stopping before active-slot rename 1 or 2 left two plain reads
    restoring the exact old tree with exit 0 and no leftovers, and the
    same `remove` then exited 0.
  - Stopping before create with an empty foreign file at `history.md` or
    `.state.json` kept the foreign file and restored the rest of the old
    tree with no leftovers when recovery ran without interruption.
  - `tests/cli.rs:41998-42076` runs `decide`, `pause` and `remove thread`
    with `BLT_TEST_NAV_NO_LINKS` and `BLT_TEST_NAV_NO_NOREPLACE`; all 64
    `loop_navigator_*` tests in `tests/cli.rs` passed.
- Old journal recovery (`batch.rs:600-669,1454-1466`): `tests/cli.rs:41670`
  (`Linked`) and `:41934` (`Marked`) passed, and a probe replaying a
  `Created` (`round 14`) active journal kept a foreign `.state.json`,
  removed the batch's `history.md` and left no journal or stage files.
- Regression checks: `tests/cli.rs:41560,41609,41670,43350` passed as
  part of the full test suite.
- README gates in `/config/workspace/Billet-b159`:
  `cargo fmt --all -- --check`, `git diff --check`, and
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`
  exited 0. `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet` each exited 0 with 13, 44,
  522 (1 ignored) and 22 tests passed (601 passed, 0 failed, 1 ignored).
  `cargo check --offline --locked --quiet` exited 0 for
  `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`.
- Mutants: ran one mutant (`manifest_bytes` `"staged"` to `"sealed"`,
  uncaught -> `lead-2`). Stop after rename, stop before active-slot
  renames, stop with empty foreign file, old `Created` journal recovery
  and interrupted rollback (`lead-1`) were checked by probes, so those
  points used probes instead of mutants. Doc, text and snapshot points
  need no mutants.
- No `Contract notes:` IDs were listed in the role header.

## Not verified

- Windows was not linked or run (checked only with `cargo check` for
  `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`). macOS and
  Linux musl were not checked. File call refusals were forced on Linux
  GNU, not tested on another file system.
