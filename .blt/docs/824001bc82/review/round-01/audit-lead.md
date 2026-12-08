# Audit: B134, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `af03984758576b0a87bb9485471e83d6d47db9d2`,
diff `6076b6f0a79b`, untracked `e69de29bb2d1`.

## Findings

### lead-1 (P1) Receive takes the PR during a local merge

- Where: `loop/bin/loop:4189-4191` and `loop/bin/loop:6112-6116`.
- Problem: The local status check lets through a pending merge if it
  stages only files of another issue. Receive takes the PR on GitHub.
  The local update fails with `MERGE_HEAD exists`, and the suggested
  pull cannot run until the local merge is finished or stopped.
- Reproduce: In a test clone, commit a note on another issue on a local
  branch. On `main`, run `git merge --no-ff --no-commit` with that branch.
  Status shows only the staged issue file. Receive a PR for a different
  issue with the GitHub mock. The mock merges the PR; local `main` stays.
  The same probe on the base refuses before it calls the mock merge.
- Expected: Refuse before the GitHub merge if the local merge is already
  in progress. Tell the person how to finish or stop the local merge.

### lead-2 (P2) A document with no issue passes the local check

- Where: `loop/bin/loop:4091-4106`.
- Problem: A key in the path is enough to pass. The check does not test
  whether the file belongs to an issue.
- Reproduce: Add an untracked `.blt/docs/1abcab/handoff.md` in a test
  clone with no issue for `1abcab`. `blt check` says `no issue with id
  1abcab exists`. Receive a PR for another key with the GitHub mock.
  It merges and fast-forwards. The same probe on the base refuses.
- Expected: Refuse before taking the PR when a changed document has no
  issue. Still allow changed documents of other local issues.

## Verified claims

- `tests/cli.rs:28693-28718`: Another issue's live linked session does
  not stop the fast-forward. The staged claim, unstaged note, and
  untracked document stay. Switching to `--untracked-files=normal`
  broke the success check. Using the owner's `merge.autoStash` changed
  status from `MM` to ` M` and broke the status check.
- `tests/cli.rs:28743-28765`: An edit to the PR issue file and a new
  document of that issue both stop before the merge. Removing the
  same-key check let the document case take the PR; the test failed.
- `tests/cli.rs:28788-28812`: A late edit to the PR issue file leaves
  only origin updated and gives `Verdict: merged` and `Next:`. With
  the late check removed, Git alone refused and the test failed on the
  wrong reason. A separate probe with a late new document (no path
  overlap) blocked the update for the PR issue, but kept the document
  and fast-forwarded for another issue.
- `tests/cli.rs:28529-28531`: An untracked file outside `.blt/` still
  stops receive. Allowing a path with no issue key broke this test.
- A session in `main`, a linked session for the PR issue, and a session
  with a missing worktree all stopped before the merge in a probe.
  No mutant: the probe checked these three cases.
- All 25 receive tests passed. Both full runs passed (360 tests each).
  `cargo fmt --all -- --check`, `cargo clippy --offline --locked
  --all-targets --quiet -- -D warnings`, `sh -n loop/bin/loop`, and
  `git diff --check` passed. No mutants for gates, the README text,
  or points checked by a probe.
- The handoff lists no contract notes, and there are none to check.

## Not verified

No live GitHub merge was run. B139 and B126 track number clashes
separately; this audit did not test those cases.
