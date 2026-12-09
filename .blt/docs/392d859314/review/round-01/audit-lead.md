# Audit: B127, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `fe34819a43681cf31cc05ce08e43a6f9dbe69348`, diff `6dc6a50c2a69`, untracked `e69de29bb2d1`. The worktree was unchanged after each probe.

## Findings

### lead-1 (P1) A known issue can ask for consent

- Where: `loop/bin/loop:4547-4550`, `src/issue.rs:676-686`.
- Problem: `blt` trims space from the status key. `receive` only matches ASCII space and tab. It asks for consent on a valid open issue in the base and stops with exit 2 when there is no input.
- Reproduce: In a copy, use the first case in `tests/cli.rs:26833`. In the owner's base issue, put U+00A0 between `status` and `:`. Check that `blt show --json` says `open` and `blt check` passes, then commit and push to the local test remote. Close the issue in the fork with a plain `status: closed` line and run the case with no input. The test saw `Take this issue as the contract? Type yes.` and exit 2 in place of exit 0.
- Expected: No question. The known open issue goes on to audit and merge, as it does with a plain status key.

## Verified claims

- New issue with `yes`: `tests/cli.rs:26631-26655` checks the title, both body lines, the question, audit reports and merge. A mutant that showed only the title failed the preview assertion.
- New issue with no answer: `tests/cli.rs:27243-27265` checks the stop, `Next:`, no audit or report, the same fork tip, and no CI approval or merge. A mutant that treated end of input as `yes` failed: the command merged.
- Known issue: `tests/cli.rs:26856-26885` checks that an open issue in the base and a request with no issue both merge without the question. A mutant that did not count `open` as known failed. This test uses a plain status key; see lead-1 for the extra probe.
- Proposed issue in the base: `tests/cli.rs:26923-26940` checks that a fork's approval does not skip the question and that `no` stops the audit. A mutant that counted `proposed` as known failed.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`, and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed. `cargo test --locked --quiet --test cli loop_receive_` passed 9 tests. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed 13 library and 323 CLI tests.
- `loop/README.md:504-505` describes the question. `loop/bin/loop:4601-4612` keeps the separate question for a comment; `loop_receive_repairs_and_comments` passed. No mutants for text or for that unchanged path.
- `blt show B127` gives no contract notes. The handoff lists none.

## Not verified

- Live GitHub: the tests and probe use local remotes and a fake `gh`.
