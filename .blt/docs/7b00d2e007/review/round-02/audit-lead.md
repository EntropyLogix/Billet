# Audit: B123, round 02 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff: HEAD `9ffffde2d4e8f310b26a725b2aa2909024677dea`,
diff `8c324874433d`, untracked `e69de29bb2d1`. Git status did not change
after the probe and mutants.

## Findings

None.

## Verified claims

- `git grep -n -F '.base.sha' -- loop` found no match. A probe of
  `receive_check_live` with a fixed origin tip accepted both a missing
  and an invalid pull request base SHA.
- The same probe stopped with exit 2 when the target repository name,
  branch, or ID changed. Both CI lookup paths still check the target
  branch and repository ID (`loop/bin/loop:5093-5097`, `5150-5155`).
  No mutant for target identity: the live checks have probe evidence,
  and the CI target checks did not change.
- Round 01 D1 is done. The two repair tests check the new or old base SHA,
  the pushed head, and the order of push, CI approval and merge
  (`tests/cli.rs:27177-27233`, `27273-27294`). In a copy, a check that
  needs the pinned origin SHA when GitHub first shows the pushed head
  made `cargo test --locked --quiet --test cli loop_receive_repairs`
  exit 101. The stale-base test stopped after `Pushed:` at the new
  check; the updated-base test passed.
- Both CI lookup paths accept an old base SHA. Adding a SHA check to
  the direct CI link made both repair tests fail at `tests/cli.rs:27197`
  after the CI wait timed out. Adding one to the fallback pull request
  list made `cargo test --locked --quiet --test cli loop_receive_ci_and_merge_gates`
  fail at `tests/cli.rs:27701` with no CI run for the head. Both mutant
  runs exited 101.
- `loop_receive_ci_and_merge_gates` stops an early move on `origin/main`
  before approval, and a late move before merge or a local `main` update
  (`tests/cli.rs:27633-27664`). Removing the live origin tip check in a
  copy made this test exit 101 at the no-approval check (`27639`).
  The final fetch still checks the pinned tip (`loop/bin/loop:5366-5383`).
- `git diff --check`, `sh -n loop/bin/loop`, and
  `cargo fmt --all -- --check` passed. With `CARGO_NET_OFFLINE=true`,
  `cargo clippy --locked --quiet --all-targets -- -D warnings`,
  `cargo test --locked --quiet --lib --test cli`, and
  `cargo +1.89 test --locked --quiet` passed. Each suite passed 13 library
  and 322 CLI tests. No mutants for gates or the check of contract notes.
- The issue has no `Contract notes:` IDs. The handoff lists none.

## Not verified

No live GitHub run. The receive tests use a local fake `gh`.
