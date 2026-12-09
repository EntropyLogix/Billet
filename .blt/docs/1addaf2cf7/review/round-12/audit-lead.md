# Audit: B116, round 12 (lead)

## Verdict

accepted

## Code state

Matches the handoff: `HEAD e801d386934dd53973c670ea1e064a3b7e2cc282
diff 6e46f4284f28 untracked e69de29bb2d1`. I read the diff from
`git merge-base main HEAD` in `/config/workspace/Billet-b116`.
The probes and mutants ran in a new copy under `tmp/`. After
cleanup, `git status --short` showed the same five code paths.

## Findings

None. No `Contract notes:` IDs to check.

## Verified claims

- Round 11 D1: `loop/roles/closer-branch.md:36-42` tells the closer
  to run `--check-base` before editing at a gitlink stop.
  `loop/bin/loop:2834-2848,2894-2897` saves the stop and checks it
  after the rebase. `tests/cli.rs:15244-15362,14926-14944` runs
  the role's command, then ends the rebase by hand. Neither net
  diff moves the gitlink. Both gate commands refuse without a
  gate record. After a fast-forward, both finish forms give the
  case to the person. The report is absent, the branch and worktree
  stay, and the issue stays in review. The test caught a mutant
  that did not check the saved stop after the rebase.
- Save error: a probe made `mv` fail only for the gitlink stop.
  `--check-base` told the closer to fix the save error and run it
  again. The index and approval did not change. The retry saved
  the stop and gave the case to the person. No mutant for this probe.
- Gitlink scope: `tests/cli.rs:15160-15240,15366-15473` checks
  the first gitlink stop, a gitlink in the accepted change, and a
  gitlink added in the fix. Both finish forms refuse. These cases
  use the same stop rule as D1; no separate mutant for each case.
- No yes: `tests/cli.rs:14948-14993` checks the restored tip and
  clean index, no saved yes or report, and no finish. It caught a
  mutant that saved a yes at the first stop. The same-session yes
  and the rule to keep both sides where possible are in
  `loop/roles/closer.md:16-29` and
  `loop/roles/closer-branch.md:31-51`. No mutant for role text.
- Yes and pass: `tests/cli.rs:14997-15156` checks a saved yes, a
  fresh gate pass, a fast-forward, both sides of the text fix, the
  patch difference on main, worktree and branch removal, and the
  closed issue. It caught a mutant that used the merged patch in
  place of the accepted patch in the report.
- Failed or stale gate: `tests/cli.rs:15477-15539` checks no pass
  after a failure, no pass for an old tip, and no finish. It
  caught a mutant that took a pending check for a pass. A probe
  also ran both finish forms after a failed gate and a manual
  fast-forward. Both refused; the status, branch and worktree
  stayed, and no report was written.
- Ignored paths: `tests/cli.rs:15836-16129` checks the first
  checkout and retry, replay commits, moved paths, and paths not
  at risk. The replay test caught a mutant that checked the
  checkout paths but not the replay paths.
- Checks: `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings`
  passed. `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and
  352 CLI tests. No mutants for the gates.

## Not verified

No live closer session with a person. The tests call
`--approve-conflict` in place of the person's yes. A live run
would check that the closer asks before it calls that command.
