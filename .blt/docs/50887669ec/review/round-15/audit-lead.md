# Audit: B129, round 15 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `975fc7341d53ccd5bd31b3aad537f54fc541306f`,
diff `2bd4d218f39d`, untracked `1e93cb121d4f` (`blt-loop status B129`
before and after the audit). HEAD is the stage 2 commit; `git diff HEAD`
and the new files are the stage 3 diff. I read the round 15 change in
`src/loop/navigate/batch.rs` (whole file) and the `Scope` and `recover`
calls in `src/loop/navigate.rs` (`navigate`, `place`, `write_failed`,
`recovery_failed`). `git status --short` of the worktree did not change
during the audit.

## Findings

### lead-1 (P1) Navigator refuses when TMPDIR is missing or read-only

- Kind: normal use
- Where: `src/loop/navigate/batch.rs:270-314` (`coord_path`,
  `Scope::open`); `src/loop/navigate.rs:1961-1969` (`navigate` opens the
  scope before it reads the arguments).
- Problem: round 14 lead-1 moved from HOME to the temp directory. Every
  navigator command now makes, checks and locks
  `$TMPDIR/blt-loop-navigator-<uid>` before it does anything else.
  `v1.5.0` does not use TMPDIR in the navigator: `nav_write` (line 10639
  of the 1.5.0 script) and `move` (lines 11064-11066) make their temp
  files in the notes folder. When TMPDIR does not exist or cannot be
  written, all navigator commands refuse, also `show` and the start.
  This is a new refusal, not one of E1-E6.
- Reproduce: probe script, in a new repository after `blt init` and
  `navigate make`, run once with the `v1.5.0` script (`git archive v1.5.0
  loop`) and once with `target/debug/blt-loop`:
  - `TMPDIR=<missing dir> blt-loop navigate topic one`: `v1.5.0` exit 0,
    `Topic one added`, `topics/one.md` made. Rust exit 2,
    `blt-loop: cannot lock navigator notes at <missing dir>/blt-loop-navigator-1001: No such file or directory (os error 2).`
  - `TMPDIR=<dir with mode 0555> blt-loop navigate topic one`: `v1.5.0`
    exit 0, `Topic one added`. Rust exit 2, `... Permission denied (os
    error 13).`; no topic.
- Expected: with a missing or read-only TMPDIR (and HOME, as in round 14
  D1), each navigator command gives the same exit code, output and files
  as `v1.5.0`. The round 13 and 14 guarantees stay (overlap, stopped
  call, undo, named path). A golden or test covers both TMPDIR cases.

### lead-2 (P2) A stopped write leaves the notes without index.md for a call with another TMPDIR

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:186-195` (`apply` renames the old
  target to a backup before the new file goes in),
  `:270-277` (journal in TMPDIR), `:387-432` (`recover` reads only that
  folder).
- Problem: the only record of a stopped write is the journal in the
  caller's TMPDIR. TMPDIR often changes between calls: 1.5.0 itself runs
  each supervised session with its own TMPDIR and removes it after the
  session (script lines 7736 and 7763), and agent programs set their own.
  A call with another TMPDIR does not see the journal, so the notes stay
  half changed. Between the two renames of `apply` the target file does
  not exist; `v1.5.0` `nav_write` (`mv` over the target) never leaves a
  target missing. So a stop at that point is worse than in `v1.5.0`, and
  it breaks the all-or-nothing point (Done when 3, second item) for every
  call that does not share the first TMPDIR.
- Reproduce: build `tests/loop_navigator_fault.c`. In a new repository
  after `blt init` and `navigate make`, run
  `TMPDIR=A LD_PRELOAD=fault.so BLT_TEST_NAV_PAUSE_AT=<repo>/.navigator/index.md blt-loop navigate topic new`
  and kill it with `SIGKILL` at `nav-paused`. The notes folder has
  `index.md.tmp.<x>`, `index.md.tmp.<x>.old`, `open.md`, `topics/new.md`
  and no `index.md`; `A/blt-loop-navigator-1001/txn.tmp.<y>.active`
  stays. Then `TMPDIR=B blt-loop navigate topic other` exits 2 with
  `blt-loop: the file <repo>/.navigator/open.md was not made by blt-loop.`
  and changes nothing; `index.md` is still missing. The same call with
  `TMPDIR=A` rolls back and exits 0 (so the journal works only in A). If
  A is removed, no call can repair the notes.
- Expected: after a stopped navigator call, the next call on the same
  notes, with any TMPDIR and HOME, sees the old state or the full change,
  or refuses and names the real leftover path, as round 14 D2 asks. A
  file that existed before the call is never missing where only state
  outside the notes can put it back. A test stops a call with one TMPDIR
  and checks the next call with another TMPDIR.

## Verified claims

- Previous decision, D1 (HOME): recorded golden
  `navigate/unix-home-not-writable` runs `topic one` with a missing HOME
  and `topic two` with HOME mode `555` (`recipe.json`, `"source":
  "recorded"`). In a copy of the worktree,
  `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens`
  with tag `v1.5.0` passed, and `diff -r` with the worktree's
  `tests/golden` showed no change: the case is from the release. HOME
  itself is fixed; lead-1 is the same fault through TMPDIR.
- D1 (overlap, stop, undo): mutants in the copy, each with only its
  tests:
  - M1 no `file.lock()`: `loop_navigator_serializes_calls_on_one_home`
    (`tests/cli.rs:37146`) and
    `loop_navigator_lock_covers_two_projects_sharing_one_home` (`:37200`)
    fail.
  - M4 no rollback in `Batch::commit`:
    `loop_navigator_late_write_failure_keeps_the_old_inode` (`:37395`)
    fails.
  - M7 lock folder in HOME again: `loop_goldens` fails.
- D2 (failed undo, other notes): `:37286`
  (`loop_navigator_reports_a_failed_undo_without_blocking_other_notes`).
  - M2 recover acts on every journal: this test fails.
  - M3 recover acts on no journal: `:37255`, `:37286` and `:37350`
    fail.
  - M5 no loop file recovery before the read in `navigate`: `:37350`
    fails.
  - M6 refusal without the path: `:37286` fails.
- All seven mutants were caught. Points with no new test in this round
  need no mutant; text points need none.
- Snapshot: `tests/loop_golden.rs:1191` (`snapshot_reports_what_changed`)
  hides an empty `tmp/blt-loop-navigator-123` and shows it with a file
  in it.
- Handoff line references `tests/cli.rs:37146`, `:37200`, `:37255`,
  `:37286`, `:37350`, `:37395` and `tests/loop_golden.rs:1191` point at
  the named tests.
- Gates (worktree): `cargo fmt --check`,
  `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo test --locked` (13 + 23 + 435 + 18), `cargo +1.89 test
  --locked` (same counts) and `cargo clippy --locked --target
  x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D
  warnings` all exit 0.
- CI: not checked, as the night mode note of 2026-12-10 21:13:50 says.
- Contract notes: the contract has no `Contract notes:` IDs. No new
  written goldens. The handoff names the TMPDIR and journal-loss limits;
  lead-1 and lead-2 show that these limits are new behavior against
  `v1.5.0`, so a stated limit does not close them.
- Only this report is used; no other auditor report is in the round.

## Not verified

- Two overlapping calls on one set of notes with different TMPDIR values
  are not locked against each other (by the code: the lock is a file in
  TMPDIR). Not probed; a test like `:37146` with two TMPDIR values would
  confirm a lost change.
- A journal that cannot be parsed (for example an empty `.active` after
  power loss; the rename at `batch.rs:370` has no sync) makes `recover`
  refuse for every project, because it fails before `matches`. Read in
  the code, not probed.
- On a shared `/tmp`, another user who makes
  `/tmp/blt-loop-navigator-<my uid>` first makes every navigator call
  refuse (`check_coord`). Needs a second user to probe.
- Windows: the lock is a `Local\` named mutex and the journal is in
  `%TEMP%`; not run.
