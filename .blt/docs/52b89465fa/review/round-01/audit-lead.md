# Audit: B132, round 01 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff. Base and HEAD: `20c7dbd54f1362074fca069cccec6b905f2fdd5b`. Diff: `3b19d3129773`. No untracked code files. Only `loop/bin/loop` and `tests/cli.rs` changed.

## Findings

### lead-1 (P1) No check results count as green

- Where: `loop/bin/loop:5412-5420`.
- Problem: If both API lists are empty, both `all` tests pass and `receive` can merge. The old gate stopped: GitHub CLI [returns an error for no checks](https://github.com/cli/cli/blob/v2.106.1/pkg/cmd/pr/checks/checks.go#L301-L303) before it writes JSON, and the base script stops on that error. A successful `ci` workflow run does not prove that the separate check and status reads have any results.
- Reproduce: In a copy, set `total_count` to `0` and `check_runs` to `[]` in `loop_receive_merges_a_fresh_issue_pull_request`. Leave the successful workflow run and the fake's default `[]` statuses. The test still passes (exit `0`), including its merge assertions.
- Expected: Stop before merge with a clear reason and `Next:` when neither API reports a result for the head. An empty list from just one API is valid.

### lead-2 (P1) An older commit status can block a green head

- Where: `loop/bin/loop:5410-5411`.
- Problem: The latest-status map uses context names as written. GitHub's [commit status API](https://docs.github.com/en/rest/commits/statuses#create-a-commit-status) says that `context` is case-insensitive. An old failure under `CI` can still block the latest success under `ci`.
- Reproduce: In a copy, change just the older failure's context to `CI` at `tests/cli.rs:27958`, leaving the latest success at `ci`. `loop_receive_ci_and_merge_gates` fails at the merge assertion on line 27984: `receive` exits `2` with `a check that is not green`.
- Expected: Treat names that differ only in case as one context. The newest status decides. An older failure does not block a newer success, and an older success does not hide a newer failure.

### lead-3 (P2) The second-page test does not check the API request

- Where: `tests/cli.rs:26141-26156,27924-27934`.
- Problem: The fake returns both pages even when the request has no `--paginate`. The test checks how the script reads two pages, but not that it asks for them.
- Reproduce: In a copy, remove `--paginate` from `receive_gh_api_paginate` at `loop/bin/loop:3817`. `loop_receive_ci_and_merge_gates` still passes (exit `0`).
- Expected: The fake returns the second page only when asked for it. The test passes on the real code and fails if `--paginate` is removed.

## Verified claims

- The merge test checks both API paths for the head SHA and no `pr checks` call (`tests/cli.rs:26885-26899`). The fake rejects `pr checks` (`tests/cli.rs:26101-26105`). `git grep -n -F 'gh pr checks' -- loop/bin/loop` found no match. A local `pr checks --json bucket,state --help` probe on `gh` 2.45.0 also gave `unknown flag: --json`. No mutant: these are direct checks.
- The repair test pins the check query to the pushed head (`tests/cli.rs:27451-27463`). A mutant that uses the old head failed `loop_receive_repairs_with_stale_pr_base` at line 27456.
- The CI test covers pending, canceled, short, skipped and successful results, and both orders of success and failure for one context (`tests/cli.rs:27877-27886,27924-27987`). Ignoring pending check runs and keeping the oldest status each made it fail. Removing `--paginate` did not; see lead-3. The no-result and case probes found lead-1 and lead-2.
- The two preflight tests check the version, retry hint, and that no live `gh` call ran (`tests/cli.rs:25182-25192,27654-27671`). The `contribute` test checks that sync did not fetch. Removing the `pr merge` probe or the `pr list` probe made its test fail. All ten real help probes passed on `gh` 2.45.0 and 2.106.1; an unknown command and an unknown flag were both refused.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`, `cargo clippy --offline --quiet --locked --all-targets -- -D warnings`, `cargo test --offline --quiet --locked --lib --test cli` (336 tests), and `cargo +1.89 test --offline --quiet --locked` passed on the handoff diff. No mutants for gates.
- The contract has no `Contract notes:` IDs. The handoff has no disputed points.

## Not verified

No live GitHub login, API call, or merge was run. The tests and probes used local data.
