# Audit: B135, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `934482a0e5b0f982bd1813bd0dfad208e6a7fe4e`,
diff `0c2a6202998c`, untracked `e69de29bb2d1`.

## Findings

### lead-1 (P1) Commands can target a different issue after sync

- Where: `loop/bin/loop:5647-5663`; `loop/README.md:502-509`.
- Problem: The comment fixes the issue number before the first command,
  `blt-loop sync`, can change it. The old number can name another issue.
- Reproduce: In the local fork probe, send local B2, post the comment
  with the fake `gh`, then add a different B2 upstream and run sync in
  the fork. Sync moves the local issue to B3. Run the printed
  `blt reopen B2 --reason 'Pull request #7 needs changes'`: it stops
  with `blt: issue B2 is already open` because B2 is the upstream issue.
- Expected: Without any edit by the author, all commands after sync use
  the same issue even if it has a new number.

### lead-2 (P1) A workflow change hides the lead findings

- Where: `loop/bin/loop:6461-6471`.
- Problem: The workflow stop runs before the changes-needed path. The
  lead can ask for changes, but the author still gets no findings.
- Reproduce: In the local PR probe, change `.github/workflows/ci.yml` and
  give the lead one `Finding:` and `Verdict: changes needed`. Run
  `receive 7` with `yes`. `decision.md` says `Verdict: changes needed`,
  but the command ends with `Verdict: not merged`, shows no `Findings:`
  or `Comment:`, and does not call `gh pr comment`.
- Expected: Normal `receive` shows the findings and comment and posts
  only after a fresh `yes` and a head check. Keep the stop on push, CI
  approval and merge for workflow changes. `--audit-only` posts nothing.

### lead-3 (P2) A closed PR keeps reports past the next run

- Where: `loop/bin/loop:4244-4247,6420`.
- Problem: Report removal runs after the PR check. Once the PR is closed,
  another run for that PR cannot reach report removal.
- Reproduce: In the local PR probe, run `receive 7` to get `Reports:`,
  close PR 7 in the fake `gh`, then run `receive 7` again. It says the PR
  is not open, and the old `audit-lead.md` is still there.
- Expected: The next run for PR 7 clears its old reports even if the PR
  is closed. Reports from other PRs stay.

## Verified claims

- `loop_receive_changes_needed_comment_and_reports` passed. The asserts
  at `tests/cli.rs:30941-30989,31016-31120,31125-31157` cover the
  prompt order, one post on `yes`, no post without `yes` or on a moved
  head, one note per finding, note quoting and length, report paths and
  normal report expiry, no post in audit-only mode, and a PR with no issue.
- In a scratch copy, the same test caught three mutants: skip the `yes`
  check (`tests/cli.rs:30946`); skip the head check (`31136`); skip old
  report removal (`31070`). The extra cases in the findings were checked
  with local PR probes, so they need no mutants. Command text and layout
  were read and checked by the test; no text mutant was needed.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`,
  `cargo test --locked --lib --test cli -q`, and
  `cargo +1.89 test --locked -q` passed. `git diff --check` passed.
- No contract note IDs were listed. The three probes used a scratch copy
  and a fake `gh`. The copy was removed. Git status in both checkouts
  was the same after the probes as before.

## Not verified

- No live GitHub comment was posted. The local `gh` stub recorded calls
  and comment bodies.
