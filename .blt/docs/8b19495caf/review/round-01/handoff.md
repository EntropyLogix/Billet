# Handoff: B151, round 01

## Summary

The closer now accepts a clean rebase of the accepted change, also when git draws the diff in other hunks. It compares trees after applying the accepted change to the new base. A different change still refuses.

## Changes

- `loop/bin/loop`: the handoff gets a `Change tree:` line (the tree of the accepted code, without `.blt`), written with `Change:` and `Change base:`. New `same_change BASE TIP`: true when the `Change:` hash is equal (as before), or when the accepted change (Change base to Change tree), applied to BASE with `git apply --3way --cached`, gives the tree of TIP, and the change BASE to TIP, applied to the Change base tree, gives the accepted tree (both ways, so a shorter range that holds only part of the change does not match). `.blt` is left out of all trees. Used in `check_code`, `accepted_on_main`, `main_gate_history`, `code_commits`. A handoff without `Change tree:` works as before.
- `loop/README.md`: describes `Change tree:` and the rule.
- `tests/cli.rs`: `Closer::new_with_text`; the state snapshot ignores `Change tree:`; two new tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| A rebase where main changed the same file near the change, with repeated lines, goes on | `loop_closer_accepts_a_clean_rebase_that_draws_the_diff_differently` (tests/cli.rs): passes; with `loop/bin/loop` of HEAD it fails with "the commits of b1 are not the accepted change of round 01." (run and checked). Lines found by a fuzz probe where the `-U0` diff text differs before and after the rebase. |
| A commit that adds or drops one line still refuses | `loop_closer_refuses_a_rebase_that_adds_or_drops_a_line`: after the same rebase, a commit adding a line to new.txt refuses; a commit dropping an `esac` line from code.txt refuses |
| Gates from the README | `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (404 tests in the cli test) |

## Contract notes

## Checks run

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`: all exit 0.
- Not run: `cargo +1.89 test --locked`.
- `git apply --3way --cached` was tried on git 2.43 only. Not verified on older git. If the tree object is gone (gc) or the apply fails, the check falls back to the hash and refuses as before.

## Disputed

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b151
Branch: b151-stop-the-closer-refusing-a-clean-rebase-of-the-accepted-change
Fingerprint: HEAD 007678106522ab08af505a9d81697e20ad2ea626 diff a150ed316799 untracked e69de29bb2d1
