# Audit: B129, round 17 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff: HEAD `975fc7341d53ccd5bd31b3aad537f54fc541306f`,
diff `b3611ee403fa`, untracked `c238a003e829` (`blt-loop status B129`
before and after the audit). The untracked hash is the same as in round
16, so no new or untracked product file changed. Of the changed files,
only `tests/cli.rs` has a change time after the round 16 handoff
(`find ... -newermt 2026-12-10T23:37:44Z`). This agrees with the
handoff: one new test, no product code change. The `git status --short`
of the worktree was the same before and after the audit (15 paths).

## Findings

None.

## Verified claims

- Previous decision, D1 (test recovery from a journal in a fallback
  folder): `tests/cli.rs:37592`
  (`loop_navigator_recovers_a_journal_under_a_read_only_notes_root`,
  Linux only, next to `:37575`). Read: it makes chapter `v2` and topic
  `v2.api`, sets the notes root to `0555` (`nav_locked`), stops
  `topic v2.db` with the fault library at the rename of the chapter
  `index.md` and kills it (`SIGKILL`). It checks one active
  `.blt-nav-notes-*.tmp.active` journal below the chapter (a fallback
  folder, not the notes root). The next call (`show v2.api`) runs while
  the root is still read-only. It checks exit 0 (`:37631`), no journal,
  no `*.tmp.*`/`*.bak.*`/`*.append.*`/`move.log.*` file, and that the
  notes tree is the old tree or the full new tree, byte for byte
  (`:37641`). This is the Done when of round 16 D1.
- D1, mutant M6 (`slot_dirs` gives only the locked folder: line 340 of
  `src/loop/navigate/batch.rs` changed to `if true {`), in a copy of the
  worktree in a temporary folder:
  `cargo test --locked -q --test cli loop_navigator_recovers_a_journal_under_a_read_only_notes_root`
  fails at `tests/cli.rs:37631`. Caught. With the line put back (same
  bytes as the worktree, `diff -q`), the two read-only root tests pass 8
  runs of 8: not flaky.
- Handoff line references `tests/cli.rs:36495`, `:36552`, `:36659`,
  `:36701`, `:37306` and `:37590-37647` point at the named tests.
- Gates (worktree): `cargo fmt --all -- --check`,
  `cargo clippy --locked -q --all-targets -- -D warnings`,
  `cargo test --locked -q` (13 + 23 + 440 + 18 tests, exit 0),
  `cargo +1.89 test --locked -q` (same counts, exit 0),
  `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  and `git diff --check HEAD` all pass. The 18 golden tests include the
  shell and the Rust hand-off replays of all stage 0-3 goldens.
- Stage 3 as a whole: the first-round checks (file cases, failures in
  the middle of a change, parallel calls, line breaks in paths, a call
  stopped in the middle, missing HOME and TMPDIR) and the mutants M1-M6
  of every navigator behavior point are in the reports of rounds 13-16.
  The product code did not change after round 16, where they were
  verified; M6 was the only mutant not caught, and it is caught now.
- Mutants: only M6 this round (the only point with a new test). No other
  point has new or changed evidence.
- Contract notes: the contract has no `Contract notes:` IDs. No new
  written goldens. The limits in the handoff (one lock per real notes
  path or loop file; `place` needs a writable loop file; no macOS or
  Windows run) are as in `v1.5.0` or need CI, which night mode leaves
  out.
- CI: not checked, as the night mode note of 2026-12-10 21:13:50 says.
- Reports used: only this one; no other auditor report is in the round.

## Not verified

- macOS and Windows runs of the stage 3 goldens and tests (night mode,
  no CI). A green CI run of the stage 3 tree on Linux, macOS and Windows
  confirms them; the night mode note says the person checks CI later.
- The round 16 "Not verified" points stay: `flock` on a folder on a
  file system that does not support it; a loop file lock on `/` when
  HOME and XDG_CONFIG_HOME are missing. Each needs such a system to
  probe.
