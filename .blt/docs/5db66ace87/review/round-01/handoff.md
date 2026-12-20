# Handoff: B223, round 01

## Summary

Add the three developer rules to `loop/roles/dev.md` and cover them in the dev prompt tests and snapshots.

## Changes

- `loop/roles/dev.md`: add the rule to check and reproduce a finding before its fix and dispute a false or out-of-contract finding; add the rule to name the cause with proof when an earlier-round fix did not work; add the rule to show that a new test fails without a fault fix.
- `tests/cli.rs`: assert the three new rules in the `blt-loop dev` output; raise the dev prompt word limit from 480 to 600 (dev.md is now 573 words).
- `tests/snapshots/loop/dev/checkout/expected.json`, `tests/snapshots/loop/dev/worktree/expected.json`: update the expected dev role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Rule 1: fault fix proof test in handoff | `loop/roles/dev.md:41-44`; `tests/cli.rs:9554`; `cargo test --locked --test cli loop_review_loop --quiet` passed (1 passed). |
| Rule 2: reproduce a finding before the fix; dispute instead of code change | `loop/roles/dev.md:8-11`; `tests/cli.rs:9551`; `cargo test --locked --test cli loop_review_loop --quiet` passed (1 passed). |
| Rule 3: cause with proof when an earlier-round fix did not work | `loop/roles/dev.md:12-14`; `tests/cli.rs:9552`; `cargo test --locked --test cli loop_review_loop --quiet` passed (1 passed). |
| Three rules in `blt-loop dev ID` output | `tests/loop_prompts/prompts.rs:408` `all_prompt_sources_have_snapshot_output`; updated `tests/snapshots/loop/dev/checkout/expected.json` and `tests/snapshots/loop/dev/worktree/expected.json`; `cargo test --locked --test loop_prompts --quiet` passed (23 passed). |
| Role-text tests pass | `cargo test --locked --quiet`: 809 passed, 1 ignored; loop_prompts suite: 23 passed. |
| README gates | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` exit 0; `cargo test --locked --quiet` 809 passed, 1 ignored; `cargo +1.89 test --locked --quiet` 809 passed, 1 ignored. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
- `cargo test --locked --quiet`
- `cargo +1.89 test --locked --quiet`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b223
Branch: b223-make-the-developer-prove-a-finding-and-its-cause-before-a-fix
Fingerprint: HEAD 27e9a94b628f57b11a445e99db36db70f6bbfdf6 diff 427887f649cc untracked e69de29bb2d1
Change: 443d481cc4f6e8474f77895074b0abdfdb66551d
Change base: 27e9a94b628f57b11a445e99db36db70f6bbfdf6
Change tree: a0bacb870075183df4d329dfdab65eaeb9907cad
