# Audit: B132, round 03 (lead)

## Verdict

accepted

## Code state

The code matches the handoff: HEAD `1fa99b62da7b7dbde1a8cfbeed50eec8a7f90d75`, diff `67548519211a`. The diff from `main` contains only `loop/bin/loop` and `tests/cli.rs`. `git status --short` showed the same two files after the probes.

## Findings

None.

## Verified claims

- `receive` reads check runs and statuses through `gh api`, using the candidate SHA for both (`loop/bin/loop:5390-5405`). `git grep -n -F 'gh pr checks' -- loop/bin/loop` found no call. The fake rejects the old flag (`tests/cli.rs:26101-26104`); the merge test checks both paths, no `pr checks` call, and a merge with that SHA (`tests/cli.rs:26895-26910`). These checks need no mutant for the removed call. Using the old SHA made the stale-base repair test fail at `tests/cli.rs:27433`.
- The early `gh` checks cover the commands and flags that `receive` and `contribute` use (`loop/bin/loop:4007-4013,7431-7435`). Local help probes passed on `gh` 2.45.0 and 2.106.1, and refused an unknown flag and command. `gh` 2.45.0 refused `pr checks --json` with `unknown flag: --json`. Both tests check the version, `Next:`, and no live `gh` call (`tests/cli.rs:25182-25192,27663-27681`). Removing the merge probe or the PR list probe made its test fail.
- Round 02 D1 and round 01 D2 pass. With only commit statuses for `r\u00e9vision` and `R\u00c9VISION`, the newer status wins, whether it is a success or a failure. The ASCII cases still pass (`tests/cli.rs:27968-27997,28016-28025`). A local probe checked both Unicode orders and checked that a partial name or a different literal name does not match. Reversing API order or leaving regex marks unescaped made the CI test fail.
- Round 01 D1 and D3 pass. A green workflow with no check results stops with `Next:`; green results from either source alone can pass (`tests/cli.rs:26754-26774,27932-27945,27976-28025`). A canceled check on page two stops; a missing check-run page stops too (`tests/cli.rs:26147-26156,27946-27962`). Accepting no checks or dropping `--paginate` made the CI test fail. Local probes also refused a wrong SHA, a missing status response, an in-progress run, and a failed status on page two.
- Both Cargo test commands in the handoff passed: 13 lib tests and 323 CLI tests each, offline and locked. `cargo fmt --all -- --check`, `cargo clippy --offline --quiet --locked --all-targets -- -D warnings`, `sh -n loop/bin/loop`, and `git diff --check` passed. No mutants for these gates.
- No contract note IDs in `blt show B132`. The handoff lists no contract notes or disputed points.

## Not verified

No live GitHub login, API call, or merge ran. The tests and CI probes used local data.
