# Audit: B116, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `e801d386934dd53973c670ea1e064a3b7e2cc282`,
diff `b9d3c662bcee`, untracked `e69de29bb2d1`. The worktree status did
not change after the probes.

## Findings

### lead-1 (P1) The saved yes can cover a different conflict

- Where: `loop/bin/loop:2222-2248`, `loop/roles/closer-branch.md:31-38`.
- Problem: The first rebase stops and the closer aborts. The approval
  command retries on the current target tip, not on the tip that
  produced the conflict the person saw. It saves the yes for any
  conflict on that retry. The role tells the closer to fix the first
  conflict on the retry once it sees `Conflict: approval saved`.
- Reproduce: In a copy, run step 2 and see an unmerged `code.txt`.
  Abort. Before the approval command, commit on `main`: restore
  `code.txt` to its base text and add a different `new.txt` from the
  one on the issue branch. Run `close B1 --approve-conflict` to record
  a yes for the first conflict. `git diff --name-only --diff-filter=U`
  now shows only `new.txt`, but the command prints
  `Conflict: approval saved` and creates the approval file. The probe
  test `loop_closer_probe_main_changes_first_conflict` checked all
  three results.
- Expected: A yes for the old conflict does not cover a changed
  conflict on the retry. Show the new conflict and stop. Do not save an
  approval for it or fix it before a new yes.

## Verified claims

- No yes: `tests/cli.rs:14893` runs the first rebase, finds unmerged
  paths, aborts, and checks that finish leaves no approval or report
  and keeps the issue in review. Removing the no-approval guard failed
  the test at the refusal text.
- Yes, gates, merge and report: `tests/cli.rs:14937` checks that finish
  refuses before the pass and before the merge. It checks both patch
  ranges, the delta, the report in the registry commit, the removal
  of the worktree and branch, and the closed issue. It also retries
  after a worktree lock and a later main commit. Using the old patch as
  the merged patch failed the delta check.
- Failed gate and old tip: `tests/cli.rs:15093` checks that a failed
  gate leaves no pass and finish refuses. Removing the pass check
  failed the test. Dropping the tip from the gate token check changed
  the refusal text; the rebase check still refused the old token.
- Round 02 D1: `tests/cli.rs:15325` aborts and rebases on the same base
  without a new yes. Both gate commands refuse, the approval file is
  unchanged, and even after a fast-forward finish refuses and leaves
  no report. Removing the rebase check let this test save a gate
  check. `tests/cli.rs:15372` checks that a fresh yes on the same base
  gets a new mark and can finish. Removing the old approval cleanup
  failed its refusal check.
- Round 02 D2 and round 01 D2: `tests/cli.rs:15216` trains two saved
  fixes and checks the index and conflict marks at all stops. It checks
  that a gate check refuses during the rebase and leaves the approval
  in place, then finishes after both fixes. Both gate commands use the
  same active rebase check in `loop/bin/loop:2638-2642`. Three mutants
  removed `rerere.enabled=false` in turn: the first failed the check
  of the printed command, the second let Git stage a saved fix on
  retry, and the third let it stage a saved fix at the next stop.
- Round 01 D1: `tests/cli.rs:15162` shows that a side merge can make
  `git merge --ff-only` say `Already up to date.` Finish still refuses
  and writes no report. Removing the first-parent check let it finish
  in this test.
- The ten mutants above ran in a copy. The changed conflict was checked
  by a probe, not a mutant. The handoff has no contract notes to check.
- `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check` and
  `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
  `cargo test --locked --quiet --test cli loop_closer` passed all 70
  tests. `cargo +1.89 test --locked --quiet` and the second
  `cargo test --locked --quiet` passed all 351 tests each. The first
  stable run failed at `tests/cli.rs:13900`: the contract auditor
  process was gone without a saved exit code. The failure did not
  repeat on either full run.

## Not verified

- A live reply from a person. The tests and probe call the command
  that records a yes; they do not run a live closer session.
