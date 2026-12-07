# Audit: B123, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `9ffffde2d4e8f310b26a725b2aa2909024677dea`,
diff `12e80c2b4bea`, untracked `e69de29bb2d1`.

## Findings

### lead-1 (P2) No test keeps the old pull request base after the push

- Where: `tests/cli.rs:27178-27219`, `loop/bin/loop:5348-5354`.
- Problem: The test shows the new base as soon as the pull request shows the
  pushed head. It does not catch a check that needs the pull request base SHA
  to match `origin/main` after the push.
- Reproduce: In a copy, make `receive_wait_own_pushed_head` stop when it sees
  the pushed head but `.base.sha` differs from `RECEIVE_BASE`. Run
  `cargo test --locked --quiet --test cli loop_receive_`. All seven tests pass.
  Then keep the old pull request base in `loop_receive_repairs_and_comments`.
  That case merges with the current code and stops after the push with the mutant.
- Expected: Keep the test where GitHub updates the base SHA. Also test that
  the pushed head can get CI approval and merge while the pull request still
  shows the old base SHA and `origin/main` has not moved during the run.

## Verified claims

- The diff and `git grep` show no read or comparison of pull request `base.sha`
  in `loop/`. A probe of `receive_check_live` accepted a missing or invalid
  base SHA. The mutant that requires the origin tip after the push survived
  the current tests; see `lead-1`.
- `loop_receive_repairs_and_comments` checks that the base SHA changes and
  that the push, CI approval, and merge take place in that order
  (`tests/cli.rs:27178-27227`). With the old script in a copy, it stopped
  after the push with `the base of pull request 7 moved during the run`.
  The CI link and the pull request list both use an old SHA in the passing
  tests (`tests/cli.rs:27187-27219`, `tests/cli.rs:27656-27683`). These cases
  support the same no-comparison point as the mutant in `lead-1`.
- The live probe stopped on a change to the base repository name, branch,
  or repository ID. Both CI lookup paths still check branch and repository
  ID (`loop/bin/loop:5081-5099`, `loop/bin/loop:5135-5157`). No mutant for
  target identity: the live checks have probe evidence and the CI checks
  are unchanged.
- `loop_receive_ci_and_merge_gates` stops a move on `origin/main` before
  approval, and a later move after the push before merge or a local `main`
  move (`tests/cli.rs:27611-27641`). Dropping the live origin tip comparison
  made the no-approval check fail at `tests/cli.rs:27617`. The final fetch
  and tip check are still present (`loop/bin/loop:5366-5383`).
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`,
  `cargo clippy --locked --quiet --all-targets -- -D warnings`,
  `cargo test --locked --quiet --lib --test cli`, and
  `cargo +1.89 test --locked --quiet` passed. Each test run passed 13 library
  and 321 CLI tests. No mutant for the gates.
- The issue has no `Contract notes:` IDs. The handoff lists none.

## Not verified

No live GitHub run. The receive tests used the local fake `gh`.
