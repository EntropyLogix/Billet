# Audit: B131, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `737c947012bf4ca65037064010bdabe434bd6231`,
diff `f5605a0d9c25`, untracked `e69de29bb2d1`. The worktree still has
only the five handoff file changes.

## Findings

### lead-1 (P2) A renumber from the old receive stays on the branch

- Where: `loop/bin/loop:4975-5010`, `tests/cli.rs:28604-28649,28741-28760`.
- Problem: The search starts only when new local markers exist. A
  renumber pushed by the old receive has no such marker. The new run
  leaves that commit in place and adds another.
- Reproduce: In a copy of `receive_renumber_after_author_edit(false)`,
  run the first push with `loop/bin/loop` from `737c947` and red CI.
  Check that it pushes and leaves no `.git/blt-loop-receive` directory.
  Let the author change the title, then move main so another number
  is needed. With green CI, the B131 run merges with both
  `Renumber Send a feature` and `Renumber Send a better feature`.
- Expected: Replace the old receive renumber and keep the author's
  commits, even after an update from the old tool. Do not use the
  commit title alone as proof.

### lead-2 (P2) A clean rebase of an accepted renumber starts a new audit

- Where: `loop/bin/loop:4924-4935,5038-5041,5073-5094`.
- Problem: When only the base moves, receive rebuilds the renumber
  with a new time stamp instead of taking the accepted change through
  the clean rebase. This makes the patch look new.
- Reproduce: In a copy of `loop_receive_reuses_accepted_renumber_candidate`,
  take the first `--audit-only` acceptance. Keep the fork head and
  contract, add an unrelated file to main, and leave the target number
  the same. Use `git rebase --onto NEW_BASE OLD_BASE` on the accepted
  candidate in a scratch worktree. Its `git patch-id --verbatim` from
  the new base equals the old patch ID. Wait a second and run
  `--audit-only` again on the unchanged PR. Receive makes a different
  patch ID and starts three more audit sessions.
- Expected: Reuse the local acceptance and print the earlier date when
  the accepted patch cleanly rebases unchanged. Audit a real patch,
  author head, or contract change again.

### lead-3 (P2) No test catches a skipped CI wait in no-audit mode

- Where: `loop/bin/loop:6181`, `tests/cli.rs:28408-28409,28524-28589,28812-28914`.
- Problem: All three `no_audit` tests pass if only `--no-audit` skips
  `receive_wait_ci`. They do not test the wait and approval of CI
  on a pushed head that has no green run yet.
- Reproduce: In a copy, skip the call to `receive_wait_ci` only for
  `--no-audit`. Run `cargo test --quiet --locked --test cli no_audit`:
  all three tests pass. In the first `loop_receive_no_audit_keeps_merge_gates`
  case, move main before the take. Set run 554 green on the old head
  and run 555 to `action_required` on the branch that receive will
  push. The real script approves 555 and merges without audit. The
  mutant stops with `pull request 7 has checks that still run.`
- Expected: A test proves that `--no-audit` waits for and approves CI
  for the pushed head before merge, without starting an audit.

## Verified claims

- Round 02 D1: `tests/cli.rs:28487-28519` checks the same candidate SHA
  after the clock moves, past acceptance, no audit calls, and red CI
  on the pushed head despite green CI on the old head. Removing
  accepted renumber reuse fails the candidate assertion. The contract,
  registry, head and CI checks stay at `loop/bin/loop:6092-6103,6162-6188`.
- Round 02 D2: `tests/cli.rs:28402-28469,28524-28587` checks both push
  modes, a clean rebase, and the four reasons to audit again.
  Mutants that remove patch reuse, allow any patch, or drop the
  no-audit push record fail these tests.
- `--audit-only`: `tests/cli.rs:28192-28243,28265-28306` checks findings,
  verdicts, no GitHub writes, and same-SHA reuse. Removing the saved
  acceptance or the no-comment stop fails a test. `tests/cli.rs:28330-28396`
  checks a new author head, title, body, and a rejected audit. Removing
  the author head or contract check fails that test.
- Renumber: `tests/cli.rs:28630-28808` covers two renumbers with markers,
  including an author rebase and preserved title, files and commits.
  Removing the patch marker check fails the replay case. See lead-1
  and lead-2 for cases checked by probes, not mutants.
- `--no-audit`: `tests/cli.rs:28826-28899` checks no audit sessions, the
  merge record, and stops on red CI, protected files, a workflow change,
  and a failed `blt check`. Skipping the workflow stop or registry
  check fails the test. Skipping the CI wait survives (lead-3).
  `loop/SKILL.md:55-60` needs the person's request in this session (text).
- CI wait: `tests/cli.rs:28918-29007` checks invalid values, 1800 by
  default, and 900 as `900`, `900.0`, or `9e2`. A fixed 1800 fails a test.
- `tests/cli.rs:26784-26836,28156-28167` checks that a report in the PR
  does not count (an old test), and both `Main:` lines (output text).
- All 20 receive tests passed. `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --quiet --locked --all-targets -- -D warnings` passed.
  `cargo test --quiet --locked --lib --test cli` and
  `cargo +1.89 test --quiet --locked` each passed 13 lib and 334 CLI tests.
  The round 02 changes and all five round 01 changes passed their
  existing cases. There were no contract note IDs.

## Not verified

No live GitHub run. The tests and probes use local stubs only.
