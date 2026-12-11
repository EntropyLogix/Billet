# Audit: B129, round 16 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `975fc7341d53ccd5bd31b3aad537f54fc541306f`,
diff `ce53bf443587`, untracked `c238a003e829` (`blt-loop status B129`
before and after the audit). HEAD is the stage 2 commit; `git diff HEAD`
and the new files are the stage 3 diff. I read the whole of
`src/loop/navigate/batch.rs` (the round 16 change) and the scope and
recovery calls in `src/loop/navigate.rs` (`navigate`, `place`). The
`git status --short` of the worktree was the same before and after the
audit.

## Findings

### lead-1 (P2) No test covers recovery from a journal in a fallback folder

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:338-365` (`slot_dirs`: the
  `topics` and `chapters/*` folders that recovery reads),
  `:884-931` (`prepare` puts the journal in a folder from `alternates`
  when the notes root is read-only); `tests/cli.rs:37575`
  (`loop_navigator_writes_under_a_read_only_notes_root` does not stop a
  call).
- Problem: when the notes root cannot be written, the journal goes in a
  write folder, for example `chapters/v2/topics`. Only `slot_dirs` lets
  the next call find it there. No test stops a call in this case. Mutant
  M6 (`slot_dirs` gives only the locked folder; `if true` at line 340)
  passes all 30 `loop_navigator` tests in `tests/cli.rs` and all 18
  tests of `tests/loop_golden.rs`. With M6, a stopped call leaves the
  chapter with no `index.md`, and the next call refuses with a wrong
  message (`the file .../chapters/v2/index.md was not made by blt-loop.`),
  not the leftover path. This breaks round 15 D2 (next call sees the old
  state or the full change, or names the real leftover path) without
  any test failing. The code of this round is correct (probe below);
  the test is missing.
- Reproduce: probe script, in a new repository after `blt init`,
  `navigate make`, `navigate chapter v2 Second`, `navigate topic
  v2.api`, `chmod 555 .navigator`: run `navigate topic v2.db` with
  `LD_PRELOAD` of the built `tests/loop_navigator_fault.c` and
  `BLT_TEST_NAV_PAUSE_AT=<repo>/.navigator/chapters/v2/index.md`, and
  kill it with `SIGKILL` at `nav-paused`. The journal
  `chapters/v2/topics/.blt-nav-notes-<hash>.tmp.active` stays. Then run
  `navigate topic v2.other`:
  - worktree binary: exit 0, `Topic v2.other added`; chapter index has
    `api` and `other`, no `db`; no `*tmp*` files stay;
  - same binary with M6 (built in a copy): exit 2 with the message
    above; `index.md` of the chapter is missing; the journal, the staged
    file and the `.old` file stay.
- Expected: a Linux test stops a write whose journal is in a fallback
  folder (read-only notes root, chapter write), then runs the next call.
  It checks the chapter index has the old or the full rows, no journal
  or temp file stays, and the call exits 0 or names the real leftover
  path. The test fails with M6.

## Verified claims

- Previous decision, D1 (TMPDIR): recorded golden
  `navigate/unix-tmpdir-not-writable` runs `topic one` with a missing
  TMPDIR and `topic two` with TMPDIR mode `555` (`recipe.json`,
  `"source": "recorded"`). In a clone of the worktree with tag `v1.5.0`,
  `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens`
  passed, and `diff -r` with the worktree's `tests/golden` showed no
  change: the case and all earlier golden bytes come from the release.
- D1, more commands: probe, the same 14 navigator calls (`make`,
  `topic`, `open`, `decide`, `chapter`, `move`, `done`, `show`, `use`,
  start, `place`) with a missing HOME and a missing TMPDIR, once with the
  `v1.5.0` script (`git archive v1.5.0 loop`) and once with the
  worktree's `loop/bin/loop` and `BLT_LOOP_RUST`. Exit codes and stdout
  are the same; the file trees and bytes are the same (`diff -r`). The
  only stderr difference is the 1.5.0 skill version warning of the
  archive copy, which has no `VERSION` file (not a stage 3 point).
- D1, HOME golden `navigate/unix-home-not-writable` passes (full suite).
- D2: `tests/cli.rs:37266` (`loop_navigator_recovers_after_the_caller_stops`)
  stops `topic new` at the index rename, removes TMPDIR A, sets TMPDIR B
  and a missing HOME, and checks `api` and `other` without `new`, no
  leftovers, no journals, and a new `topic new`. This is the Done when
  of round 15 D2.
- Probe, stop in `make`: kill at the `index.md` rename of `navigate
  make`. The journal is in the repository root. The next start, with
  another TMPDIR and a missing HOME, rolls back (no `.navigator`, no
  journal) and prints "does not exist"; `make` then works.
- Probe, stop under a read-only root: see lead-1; the worktree binary
  recovers.
- Probe, symlinked chapter under a read-only root: `v1.5.0` and Rust
  both exit 2 with the same "was not made by blt-loop" message and
  change nothing.
- Mutants (in the clone, each with only its tests):
  - M1 no `file.lock()` in `DirLock::acquire`: `:37156` and `:37211`
    fail. Caught.
  - M2 no rollback in `Batch::commit`: `:37592` and `:36552` fail
    (`:36701` passes: its index failure comes before the commit, in
    `plan`). Caught.
  - M3 `recover_notes` does not replay journals: `:37266` fails. Caught.
  - M4 journal in `std::env::temp_dir()` again: `:37266` and
    `loop_goldens` fail. Caught.
  - M5 `select` does not look for journals above the notes: `:37370`,
    `:37416` and `:37470` fail. Caught.
  - M6 `slot_dirs` gives only the locked folder: not caught (lead-1).
- Handoff line references `tests/cli.rs:36495`, `:36552`, `:36659`,
  `:36701`, `:37156`, `:37211`, `:37266`, `:37306`, `:37370`, `:37416`,
  `:37470`, `:37523`, `:37575`, `:37592` and `tests/loop_golden.rs:1191`
  point at the named tests.
- Gates (worktree): `cargo fmt --check`,
  `cargo clippy --locked -q --all-targets -- -D warnings`,
  `cargo test --locked -q` (13 + 23 + 439 + 18 = 493),
  `cargo +1.89 test --locked -q` (same counts) and
  `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  all exit 0.
- Round 15 "Not verified" points: two calls with different TMPDIR
  values now share the lock (`:37156` runs `beta` with a missing TMPDIR
  and sees `nav-blocked`). The lock and journal are no longer in a
  shared `/tmp`.
- CI: not checked, as the night mode note of 2026-12-10 21:13:50 says.
- Contract notes: the contract has no `Contract notes:` IDs. No new
  written goldens (seven written navigator cases are from earlier
  rounds). The limits in the handoff (same real path or loop file to
  share a lock; `place` needs a writable loop file; no macOS or Windows
  run) are as in `v1.5.0` or need CI, which night mode leaves out.
- Only this report is used; no other auditor report is in the round.

## Not verified

- A file system where `flock` on a folder fails (some network or FUSE
  file systems): every navigator call would refuse with "cannot lock",
  where `v1.5.0` takes no lock. Needs such a mount to probe.
- When HOME and XDG_CONFIG_HOME point to missing folders, the loop file
  lock is on the nearest existing parent, which can be `/`. Calls of all
  users with such a HOME then wait on one lock for a short time. Read in
  the code (`Scope::select`), not probed with two users.
- Windows: the lock is a `Local\` named mutex on the notes path; not run.
- macOS: no run (night mode).
