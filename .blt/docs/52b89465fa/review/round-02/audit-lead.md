# Audit: B132, round 02 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff. Base and HEAD: `1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75`. Diff: `b3f78bb17ef4`. Only `loop/bin/loop` and `tests/cli.rs` changed. No untracked code files.

## Findings

### lead-1 (P1) An old status can still block a green head

- Where: `loop/bin/loop:5410-5412`; `tests/cli.rs:27968-27984`.
- Problem: D2 says names that differ only in case are one context. The [GitHub status API](https://docs.github.com/en/rest/commits/statuses#create-a-commit-status) also says the context is case-insensitive. `ascii_downcase` leaves non-ASCII letters unchanged, so an old failure can still block a newer success.
- Reproduce: In a shell probe with the current `receive_pr_checks` and page helpers, give `check-runs` as `{"total_count":0,"check_runs":[]}` and `statuses` as `[{"context":"r\u00e9vision","state":"success"},{"context":"R\u00c9VISION","state":"failure"}]`, newest first. The gate exits `2` with `a check that is not green`. With `ci` and `CI` in the same order it exits `0`.
- Expected: The latest status decides for a context, also when its name changes case outside ASCII. The gate passes for the newer success and stops if the newer status is a failure.

## Verified claims

- The fake rejects `pr checks --json` (`tests/cli.rs:26100-26104`); the fresh issue test reads both API paths and pins the merge to the head (`tests/cli.rs:26894-26909`). `git grep -n -F 'gh pr checks' -- loop/bin/loop` found no match. No mutant for the removed call: the fake and the call log check it directly. Using the old head in the new API paths made `loop_receive_repairs_with_stale_pr_base` fail at `tests/cli.rs:27433`; the real test checks the pushed SHA at `tests/cli.rs:27462-27472`.
- Both early stops report the version and an update hint before any live call (`tests/cli.rs:25182-25192,27664-27681`). Removing the `pr list` or `pr merge` probe made its test fail. All ten help probes passed on local `gh` 2.45.0 and 2.106.1. Both versions rejected an unknown flag and command. `gh` 2.45.0 gave `unknown flag: --json` for `pr checks --json bucket,state --help`.
- D1 passes. Both lists empty stops a green workflow (`tests/cli.rs:27933-27945`); making no checks green made the CI test fail. The fresh issue test merges with only check runs, and the CI test merges with only statuses (`tests/cli.rs:26754-26774,27977-28013`). A shell probe also confirmed the empty-list stop and refused a run with the wrong head SHA.
- D2 passes for ASCII in both orders (`tests/cli.rs:27968-28013`). Removing `ascii_downcase` made the CI test fail at `tests/cli.rs:28009`. The non-ASCII probe found lead-1.
- D3 passes. The fake serves a canceled second page only with `--paginate` (`tests/cli.rs:26147-26154,27946-27962`). Removing `--paginate` made the CI test fail at `tests/cli.rs:27957` with `unexpected check run data`. A shell probe also stopped on a failed status present only on page two. Treating only queued check runs as pending made the CI test fail at `tests/cli.rs:27893`.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`, `cargo clippy --offline --quiet --locked --all-targets -- -D warnings`, `cargo test --offline --quiet --locked --lib --test cli`, and `cargo +1.89 test --offline --quiet --locked` passed. Each test run passed 336 tests. No mutants for gates.
- No `Contract notes:` IDs in the issue and no disputed points in the handoff.

## Not verified

No live GitHub login, API call, or merge ran. The probes used local data.
