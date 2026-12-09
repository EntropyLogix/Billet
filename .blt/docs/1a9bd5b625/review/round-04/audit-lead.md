# Audit: B131, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `64968eb482fe673c811e1dbe49c1fd7ef1c38482`,
diff `c97042da2f5d`, untracked `e69de29bb2d1`. `git status --short`
still shows only the five handoff file changes after the probes.

## Findings

### lead-1 (P2) The audit-only retry can take the pull request

- Where: `loop/bin/loop:4687-4688,4763-4767,6202-6206`.
- Problem: A stop in `--audit-only` tells the person to run `receive N`
  again without the flag. That command can push, approve CI and merge.
  The person asked to audit only, not to take the pull request.
- Reproduce: In the local `Fork` fixture, set the lead to
  `Verdict: changes needed` on a plain code change. Run
  `receive 7 --audit-only`. The probe gets findings and no merge, but
  reads `Next: the author fixes the findings, then run ... receive 7 again`.
- Expected: A retry of an audit-only stop keeps `--audit-only`.
  After acceptance, `Next:` can still show the separate take command.

### lead-2 (P2) A CI stop hides the accepted audit on a repeat

- Where: `loop/bin/loop:6158-6176,6204-6220`.
- Problem: Once the candidate and contract are known, the early CI
  check can stop before receive matches and prints an earlier local
  acceptance. The person sees a CI stop but cannot tell that the same
  change already passed audit.
- Reproduce: Accept a plain code change with `receive 7 --audit-only`
  in the local `Fork` fixture, with no CI run. Run `receive 7` without
  any change to the base, head or contract. The probe sees
  `there is no ci run for the head of pull request 7`, no new audit
  and no merge. It does not see `Audit: accepted in an earlier run (DATE)`.
- Expected: Print the earlier acceptance when it matches the candidate
  and contract, even if CI stops the take. Do not run a new audit or
  change the missing or failed CI stop.

### lead-3 (P3) The renumber tests depend on a fixed sleep

- Where: `tests/cli.rs:28511`, `TESTING.md:77-78,98`.
- Problem: Both renumber reuse tests wait 1100 ms for the host clock
  to move. The test rules say not to use fixed sleeps.
- Reproduce: Read the shared helper for
  `loop_receive_reuses_accepted_renumber_candidate` and
  `loop_receive_reuses_rebased_renumber_candidate`. Both call
  `std::thread::sleep(Duration::from_millis(1100))` before the repeat.
- Expected: Make the time change in the test data, not by waiting.
  Keep both checks able to catch a rebuilt renumber.

## Verified claims

- Round 03 D1: `tests/cli.rs:28700-28709,28808-28865` clears the local
  marks and checks the old reflog, one receive renumber, the author's
  title, files and commit author. `loop/bin/loop:4860-4914` checks the
  local worktree and the change in the issue file. A mutant that skips
  the old reflog search fails the old renumber count.
- Round 03 D2: `tests/cli.rs:28511-28545` checks the new base, equal
  `git patch-id --verbatim`, past acceptance, no new audit and no push.
  A mutant that skips the reapply step starts a new audit and fails.
- Round 03 D3: `tests/cli.rs:28882-28910` sets green CI on the old head
  and CI that needs approval on the pushed head. It checks push,
  approval, merge and no audit. Skipping the wait in `--no-audit`
  fails because the pushed head still has checks that run.
- Audit reuse: `tests/cli.rs:28218-28231,28433-28469,28548-28566` checks
  the same SHAs, an equal patch after rebase and the two push modes.
  Mutants that skip reuse on take, reject the equal patch, or fail to
  record the push fail these tests. `tests/cli.rs:28330-28396,28571-28635`
  checks changed heads, contracts and patches, and that a skip or
  a rejected audit does not count. Mutants that ignore the author
  head, ignore the contract or accept any stored patch fail.
- Audit only: `tests/cli.rs:28192-28217,28265-28306` checks the findings,
  verdict and no GitHub writes. A mutant that continues past the
  audit-only exit fails `audit-only never merges`. The no-edit case
  checks no comment. `tests/cli.rs:26804-26836` checks that a decision
  from the PR does not count; this is an unchanged test, so no mutant.
- No audit: `tests/cli.rs:28893-28983` checks no audit session, the
  merge record, red CI, a protected path, workflow changes and failed
  `blt check`. Mutants that start an audit, skip the CI wait, ignore
  the protected path, ignore the workflow stop or skip `blt check`
  fail. The text rule in `loop/SKILL.md:55-60` needs no mutant.
- CI wait and local main: `tests/cli.rs:28988-29078` checks the 1800
  default and the value from the loop file. `tests/cli.rs:26791,28160`
  checks the fast-forward SHA and the reason when it cannot move.
  These config and output checks need no mutants.
- Gates: `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --quiet --locked --all-targets -- -D warnings` pass.
  `cargo test --quiet --locked --test cli loop_receive_` passes (22).
  `cargo test --quiet --locked --lib --test cli` and
  `cargo +1.89 test --quiet --locked` pass (13 lib, 336 CLI each).
  The first stable run failed once at `tests/cli.rs:11880` in
  `loop_sessions_run_agy`: the process was gone before an exit code
  was read. That test passed on its own and in the full repeat.

## Not verified

- No live GitHub pull request or macOS run. The receive checks use
  local Git and GitHub stubs.
- The cause of the one `agy` test failure was not checked. It did not
  repeat on its own or in the full stable repeat.
