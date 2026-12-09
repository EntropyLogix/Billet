# Audit: B131, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `64968eb482fe673c811e1dbe49c1fd7ef1c38482`,
diff `7af8f1c4e3b0`, untracked `e69de29bb2d1`. I read the diff from that
merge base. Only the lead report was in progress. There were no contract
note IDs or prior decisions to check.

## Findings

### lead-1 (P1) A later title edit blocks the second renumber

- Where: `loop/bin/loop:4856-4862`.
- Problem: To drop its old commit, receive first replays the later
  commits on the issue with its old number. A title edit next to the
  number can conflict even when the branch rebases on main without a
  conflict.
- Reproduce: In a local Git probe, create an issue, run `blt update
  KEY --number 2`, commit it, and record that commit as receive-made.
  Next run `blt update KEY --title "Send a better feature"` and commit
  the edit. Advance main in an unrelated file and set the next number
  to 3. The normal Git rebase is clean. `receive_prepare_candidate`
  stops with `the rebase that drops the earlier renumber stopped at a
  conflict`.
- Expected: Keep the title edit and the author's work. Prepare a
  candidate with number 3 and one receive-made renumber.

### lead-2 (P1) A valid CI wait can stop the command

- Where: `loop/bin/loop:3376-3382`, `3497`, `5968`.
- Problem: The file check accepts a whole number, but jq 1.7 can pass
  its original decimal or exponent form to shell arithmetic.
- Reproduce: Run `read_loop_file` and the deadline line in `sh`, with
  `{"receive":{"ci_wait_seconds":900.0}}` or
  `{"receive":{"ci_wait_seconds":9e2}}`. The file check gives no
  problems. The deadline line exits 2 with `Illegal number: 900.0`
  or `Illegal number: 9E+2`. Plain `900` works.
- Expected: All three forms give a wait of 900 seconds and do not stop
  the command.

### lead-3 (P2) An author rebase can leave two receive renumbers

- Where: `loop/bin/loop:4807-4828`, `4898-4929`.
- Problem: Receive only finds an earlier renumber by its exact commit
  SHA. An author can rebase that commit without changing its patch.
  Receive then adds a second renumber.
- Reproduce: In a local Git probe, record receive's renumber from 1 to
  2. Rebase the PR on main after an unrelated file change there. Git
  gives the old and replayed renumber equal `git patch-id --verbatim`
  results, but different commit SHAs. With target 3,
  `receive_prepare_candidate` leaves two `Renumber Send a feature`
  commits.
- Expected: Replace the unchanged replay of receive's renumber, keep
  the author's work, and audit the new author head. A commit title
  alone is not proof that receive made it.

### lead-4 (P2) Audit-only hides the lead verdict on workflow changes

- Where: `loop/bin/loop:5933-5946`.
- Problem: Receive prints the findings, then the workflow stop hides
  the verdict even though the audit is done.
- Reproduce: Run the audit-only output block with
  `RECEIVE_WORKFLOW_CHANGED=yes` and a lead report. For `accepted`
  and `changes needed`, the probe printed `Findings:` and the same
  `Verdict: not merged`, with no audit verdict.
- Expected: Print the lead's verdict as well as the findings. Keep
  the workflow stop and make no change on GitHub.

### lead-5 (P2) The skip-audit test does not guard `blt check`

- Where: `loop/bin/loop:5894`; `tests/cli.rs:28496`.
- Problem: The new test checks the protected file and CI stops, but
  it does not show that a failed `blt check` also stops `--no-audit`.
- Reproduce: In a copy, make the call at line 5894 run only outside
  `--no-audit`. `loop_receive_no_audit_keeps_merge_gates` still passes.
- Expected: The test fails with that change. A failed `blt check`
  stops `--no-audit` before it pushes, approves CI, or merges.

## Verified claims

- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`,
  `cargo clippy --quiet --locked --all-targets -- -D warnings`, and both
  test commands in the README passed. Each test run passed 13 lib
  tests and 329 CLI tests.
- `tests/cli.rs:28192-28231`: audit-only prints findings and an accepted
  verdict, makes no GitHub change, and lets the next run reuse the
  decision. Removing the audit-only exit failed the test at 28194.
  A separate probe of `receive_audit_store` and `receive_audit_recall`
  reused exact SHAs with no patch ID, but did not reuse a different
  candidate with no patch ID.
- `tests/cli.rs:28286-28329`, `28359-28386`, `28426-28428`: a clean
  rebase and a head pushed by receive can reuse a decision. A new
  author head, contract, or patch audits again. A rejected audit is
  not reused. Mutants that removed patch matching, the author-head
  check, or the contract check failed their tests.
- `tests/cli.rs:26822` and `loop/bin/loop:4194-4207,5145-5185`: the
  test leaves the PR's own report alone and runs a fresh audit. The
  cache reads only the record in the local Git directory, not a report
  in the checkout. This last point was checked by reading the two
  paths, not by a mutant.
- `tests/cli.rs:28463-28491`: the tested renumber path keeps the
  author's commit and the right number. A mutant that kept the prior
  renumber failed at 28470. The two extra Git probes found lead-1 and
  lead-3.
- `tests/cli.rs:28510-28556`: `--no-audit` merges on green CI without
  agent calls, prints and records the skip, and stops on red CI, a
  protected file, and a workflow change. Reading `loop/SKILL.md:55-60`
  confirmed the rule about the person's request. The registry-check
  mutant survived (lead-5).
- `tests/cli.rs:26791,28160`: the output names the exact main SHA
  after the fast-forward and gives the reason when main is dirty.
  These are output checks. `tests/cli.rs:28631,28640`: the test
  checks 900 from the file and 1800 by default. A fixed 1800 mutant
  failed at 28631. A jq 1.7 probe found lead-2.

## Not verified

- No live PR was used. GitHub behavior was checked with the local
  test stub.
