# Handoff: B132, round 03

## Summary

`receive` keeps the newest commit status for each context, even when its
name changes case outside ASCII.

## Changes

- Match context names in `jq` without regard to Unicode case. Match the whole
  name and treat regex marks as text. Keep the first status in API order.
- Test both orders of success and failure for `r\u00e9vision` and
  `R\u00c9VISION`. Keep the ASCII cases and test `review[1]` as a name.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract: read head checks through `gh api`, not `gh pr checks` | `loop/bin/loop:5390-5405` uses the head SHA for both API calls. `git grep -n -F 'gh pr checks' -- loop/bin/loop` found no match. |
| Contract: merge with a `gh` that has no `pr checks --json` | `tests/cli.rs:26101-26104` rejects that flag. `tests/cli.rs:26895-26910` checks both API calls, no `pr checks` call, and a merge pinned to the head SHA. |
| Contract: check `gh` at start | `tests/cli.rs:25182-25192,27663-27681` checks the version and update hint for `contribute` and `receive`, before live calls. |
| Contract: README gates | Both Rust test runs passed 13 lib tests and 323 CLI tests. Format and Clippy passed. See Checks run. |
| Round 02 D1 and round 01 D2: newest status wins for Unicode and ASCII | `tests/cli.rs:27968-27997,28016-28025` stops before merge on a newer failure and merges on a newer success, with no check runs for the Unicode cases. With round 02 code, the new test got exit `2` instead of `0` at line 28021: `pull request 8 has a check that is not green.` Both full runs passed with the fix. |
| Round 01 D1: stop with no results; keep the check-run and workflow gates | `tests/cli.rs:27932-27945` stops with `Next:` even though the workflow passed. `tests/cli.rs:26754-26774` merges with only check runs; `tests/cli.rs:27976-28025` merges with only statuses. |
| Round 01 D3: read the next page | The fake needs `--paginate` to return page two (`tests/cli.rs:26147-26156`). The test stops on a canceled check on page two and on a missing page (`tests/cli.rs:27946-27962`). The round 02 lead audit checked that the test fails without `--paginate`; not run again. |

## Contract notes

None.

## Checks run

- Before the fix: `cargo test --offline --quiet --locked --test cli loop_receive_ci_and_merge_gates -- --exact` failed at the new merge case, as expected.
- Passed: `cargo fmt --all -- --check`, `cargo clippy --offline --quiet --locked --all-targets -- -D warnings`.
- Passed: `cargo test --offline --quiet --locked --lib --test cli`, `cargo +1.89 test --offline --quiet --locked`.
- Passed: `sh -n loop/bin/loop`, `git diff --check`.
- Not checked: live GitHub calls or merge. The tests use a fake `gh`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b132
Branch: b132-read-ci-state-in-receive-without-gh-pr-checks
Fingerprint: HEAD 20c7dbd54f1362074fca069cccec6b905f2fdd5b diff 67548519211a untracked e69de29bb2d1
Change: 04242d7c614c1aca098889da86d0b58ef8ff40d9
