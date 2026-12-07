# Handoff: B120, round 01

## Summary

`receive` accepts a pull request opened before the base branch moved on
origin. The person chose to go ahead without a designer review.

## Changes

- Use the fetched origin tip as the Git base without matching it to the
  pull request's `base.sha`.
- When checking the pull request again, compare its `base.sha` with the
  value from the first read. Still check the origin tip on its own.
- Open the fake pull request before moving origin in the receive repair test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Accept an older `base.sha` and rebase on the origin tip | `tests/cli.rs:26346-26362` opens the fake pull request before moving `origin/main` and checks that `receive` succeeds. Before the fix, the test stopped with `is not the tip of main on origin`. After the fix, `tests/cli.rs:26400-26404` checks that the new tip is an ancestor of the candidate. |
| Check the target and base before push, CI approval and merge | The Git base comes from `loop/bin/loop:3699-3704`. The target repo and ref checks at `loop/bin/loop:3717-3731` stay in place. The live check at `loop/bin/loop:3796-3806` checks the origin tip and the first pull request base. It still runs before push (`5278`), approval (`4934`), and merge (`5299-5301`). |
| Keep the other steps | `tests/cli.rs:26370-26393` checks that audit, push, CI approval and merge run in order for the rebased head. `tests/cli.rs:26770-26798` checks that a move on origin still stops CI approval or merge. |
| README gates | Format, Clippy, stable tests, and the full Rust 1.89 suite passed. |

## Contract notes

None.

## Checks run

- `cargo test --locked --quiet --test cli loop_receive_repairs_and_comments -- --exact`: failed for the expected reason before the fix; passed after it.
- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: passed.
- `cargo test --locked --quiet --lib --test cli`: 13 unit and 304 CLI tests passed.
- `cargo +1.89 test --locked --quiet`: 13 unit and 304 CLI tests passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b120
Branch: b120-let-receive-take-a-pull-request-opened-before-main-moved
Fingerprint: HEAD 07127288a032adc3f8a16a1197ef93b6528d9571 diff 5db8ef101b98 untracked e69de29bb2d1
Change: 1cbcd6f74153c4c343ca6397f85e4fe1b4f4b102
