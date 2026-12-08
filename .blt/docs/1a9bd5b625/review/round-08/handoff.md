# Handoff: B131, round 08

## Summary

The B136 test now expects one receive renumber after two receives.
It still checks that contribute accepts the replaced candidate.

## Changes

- After rebase on `90f21c6495ffe0cc8c1f7f747986a32c69bf892b`,
  change one assertion in `tests/cli.rs`. No product code changed
  in this round. The contract stays the same.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Rebase gate failure | `tests/cli.rs:26059-26104` used to expect two renumber commits after two receives. The closer test run got one. The same test now checks zero when there is no renumber, and one after each receive that renumbers. It checks that each push has a new SHA. |
| Contribute accepts the replaced candidate | `tests/cli.rs:26148-26189` still checks that false tips are refused and restores the true tip. `tests/cli.rs:26251-26273` still checks that contribute replaces the branch, updates the PR, keeps the work, and does not move upstream main. The named test passed with local stubs. |
| One renumber, with author work kept | `tests/cli.rs:29532-29546,29692-29761` checks the old renumber is gone, one new renumber stays, and the author title, files, commits, and identity stay. |
| CI wait and round 06 decisions | `tests/cli.rs:29882-29905` checks that a bad file stops with the cause, verdict, and next step before CI wait or merge. `tests/cli.rs:29942-29988` checks a 900-second setting, 1800 by default, and merge with green CI. |
| Audit only | `tests/cli.rs:29023-29068,29135-29195` checks findings and verdicts with no push, CI approval, merge, or comment. `tests/cli.rs:28421-28479` checks safe retries. |
| Saved audit | `tests/cli.rs:29069-29108,29299-29458` checks the same SHAs and clean rebase with the same patch. `tests/cli.rs:29202-29284,29463-29528` checks a new author head, contract or patch, and that a skip or refusal does not count. `tests/cli.rs:27575-27607` checks that a PR-supplied report does not count. |
| No audit | `tests/cli.rs:29767-29863` checks the skip in output and the merge record, green CI on the pushed head, no audit session, and stops for red CI, a protected path, a changed workflow, or failed `blt check`. `loop/SKILL.md:55-60` requires the person's request in this session. |
| Local main | `tests/cli.rs:27562,28990` checks the fast-forward SHA and the reason main did not move. |

## Contract notes

None.

## Checks run

- `cargo test --quiet --locked --test cli loop_contribute_again_accepts_a_candidate_pushed_by_receive -- --exact`: passed.
- `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`,
  and `git diff --check`: passed.
- `cargo test --quiet --locked`: passed 357 tests (13 lib, 344 CLI).
  Cargo ran offline. No live GitHub or macOS run.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b131
Branch: b131-make-a-second-receive-run-cheap-and-clear
Fingerprint: HEAD c5f5563253a14694dbba5b43b39bc445346317fc diff bbd28c370b9f untracked e69de29bb2d1
Change: d5fd2f64729e5e44195edb97a6f169167fc4d8fe
