# Handoff: B131, round 03

## Summary

Fixed D1 and D2 from round 02. The contract did not change.

## Changes

- Keep a locally accepted renumber candidate when the base, incoming head,
  and contract match. Check the candidate again before push.
- Record a successful receive push in both modes. The record proves the
  head came from receive; it does not accept the change.
- Use an earlier acceptance only for the same contract and the same base
  and candidate SHAs, or the same patch after a clean rebase.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: keep an accepted renumber | `tests/cli.rs:28474-28519` waits for the clock to change, then checks the same candidate SHA, earlier acceptance, and no new audit. Green CI on the old head does not pass; green CI on the pushed head allows the merge. `loop/bin/loop:6092-6095,6162-6188` keeps the contract, registry, fork, and CI checks. |
| D2: record either push | `tests/cli.rs:28402-28469` checks reuse after a clean rebase and after both kinds of push. Red CI stops the push run; green CI lets the next normal run merge without a new audit. |
| D2: do not turn a skip into acceptance | `tests/cli.rs:28524-28587` checks a fresh audit after a `--no-audit` push when there is no acceptance or the author head, contract, or patch changed. |
| CI wait | `tests/cli.rs:28918-29007` checks the default of 1800 seconds, invalid values, and a 900-second wait from the loop file. |
| Audit only and same SHA reuse | `tests/cli.rs:28192-28231` checks the findings, verdict, no push, approval, merge, or comment, and reuse on the same SHAs. `28265-28306` checks both verdicts and the workflow stop. |
| Reports from the PR | `tests/cli.rs:26804-26830` checks that a report in the PR does not count as an audit. |
| One renumber | `tests/cli.rs:28593-28808` checks one receive renumber after two, including after the author rebases, and checks that the author's title, files, and commits stay. |
| Skip audit and keep the gates | `tests/cli.rs:28812-28914` checks the skip in the output and merge record, green CI, no audit sessions, and stops on red CI, protected files, workflow changes, and failed `blt check`. `loop/SKILL.md:55-60` requires the person's request. |
| Local main | `tests/cli.rs:26791,28160` checks the fast-forward SHA and the reason when local main is dirty after merge. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo test --quiet --locked --test cli loop_receive_`: 20 passed.
- `cargo test --quiet --locked --lib --test cli`: 13 lib and 334 CLI tests passed.
- `cargo +1.89 test --quiet --locked`: passed on the full rerun.
  The first run failed in `loop_sessions_run_agy` with `process gone without
  exit code`. That test passed alone and in the full rerun.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- The receive tests use local GitHub stubs. No live PR was used.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b131
Branch: b131-make-a-second-receive-run-cheap-and-clear
Fingerprint: HEAD 64968eb482fe673c811e1dbe49c1fd7ef1c38482 diff f5605a0d9c25 untracked e69de29bb2d1
