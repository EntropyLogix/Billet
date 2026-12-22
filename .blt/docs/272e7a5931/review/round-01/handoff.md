# Handoff: B266, round 01

## Summary

Added the `session one` role list (`design`, `arch`, `dev`, `audit`, `gate`, `close`) and the hand-start `{{LOOP}} flow` rule to `loop/roles/navigator.md` without copying the `flow` table. Defined `SessionRole` as the single source of truth in `src/loop/session.rs`, updated `tests/cli.rs` and unit tests to enforce exact parity between `blt-loop navigate` and `blt-loop session one`, and updated the two affected navigate snapshots.

## Changes

- `loop/roles/navigator.md:238-241`: added ``(ROLE: `design`, `arch`, `dev`, `audit`, `gate`, `close`)`` to the `session one` bullet (keeping 2 lines) and added the bullet telling the navigator to read `{{LOOP}} flow` when the person starts roles by hand and give the exact command.
- `src/loop/navigate.rs:27`: changed `ROLE` visibility to `pub(crate) const ROLE`.
- `src/loop/session.rs:909-975,1161`: replaced string role dispatch in `role_checks` with `SessionRole` (`ALL`, `name`, `parse`, `unknown_message`) and exhaustive matching.
- `src/loop/session.rs:2978-3059`: added `role_tests::navigator_lists_exact_session_one_roles` comparing `crate::navigate::ROLE` against `SessionRole::ALL` and testing 4 mutations (missing role, extra role, renamed role, missing clause).
- `tests/cli.rs:57250-57343`: extended `loop_navigator_role_text_and_docs` to check both texts in `loop/roles/navigator.md` and in `blt-loop navigate` stdout, verify no `flow` table lines are copied, match role names against `blt-loop session one ID bogus` error output, and verify `session one` accepts all 6 role names.
- `tests/snapshots/loop/navigate/place/expected.json:49` and `tests/snapshots/loop/navigate/start/expected.json`: updated all 1 + 5 embedded copies of the navigator role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `session one` item gives `design`, `arch`, `dev`, `audit`, `gate`, `close` | `loop/roles/navigator.md:238-239`; `tests/cli.rs:57250-57253`; `src/loop/session.rs:3030-3034` |
| New sentence for starting roles by hand (`{{LOOP}} flow` steps, agent start form, exact command) | `loop/roles/navigator.md:240-241`; `tests/cli.rs:57254-57266` |
| `flow` table not copied into role text | `tests/cli.rs:57267-57268,57286` assert `!role.contains("\| Step \|")`, `!role.contains("/blt-loop dev ID")`, and `!nav_out.contains("\| Step \|")` |
| Both texts in `blt-loop navigate` output | `tests/cli.rs:57270-57286` runs `blt-loop navigate` and asserts both rendered texts in `stdout` |
| Test fails when role names differ from `session one` (and proves pre-fix failure) | Pre-fix runs in `/config/workspace/Billet-b266`: `cargo test --locked --bin blt-loop session::role_tests::navigator_lists_exact_session_one_roles -- --exact` exited 101 (`src/loop/session.rs:3031:66`, `"missing (ROLE: ...) in session one bullet"`); `cargo test --locked --test cli loop_navigator_role_text_and_docs -- --exact` exited 101 (`tests/cli.rs:57251:5`); `src/loop/session.rs:3036-3056` rejects missing/extra/renamed/absent role mutants; `tests/cli.rs:57287-57342` asserts parity between `blt-loop navigate` and `blt-loop session one` |
| Snapshots updated | `tests/snapshots/loop/navigate/place/expected.json` (1 copy) and `tests/snapshots/loop/navigate/start/expected.json` (5 copies); `cargo test --locked --quiet` passed 23/23 in `tests/loop_prompts.rs` |
| README gates pass | `cargo fmt --all -- --check`, `cargo clippy` (Linux and `x86_64-pc-windows-msvc`), and full `cargo test --locked --quiet` exited 0 |

## Contract notes

None.

## Checks run

- Before editing `loop/roles/navigator.md` in `/config/workspace/Billet-b266`:
  - `cargo test --locked --bin blt-loop session::role_tests::navigator_lists_exact_session_one_roles -- --exact`: exit 101, failed at `src/loop/session.rs:3031:66` (`0 passed; 1 failed`).
  - `cargo test --locked --test cli loop_navigator_role_text_and_docs -- --exact`: exit 101, failed at `tests/cli.rs:57251:5` (`0 passed; 1 failed`).
- After final edit in `/config/workspace/Billet-b266`:
  - `cargo fmt --all -- --check && cargo clippy --locked --all-targets --quiet -- -D warnings && cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings && cargo test --locked --quiet && git diff --check && git status --short && blt-loop fingerprint`: exit 0 (`Duration: 2m3s`).
    - `blt` lib unit tests: 14 passed, 0 failed (`0.13s`).
    - `blt` bin unit tests: 0 passed, 0 failed (`0.00s`).
    - `blt-loop` bin unit tests: 93 passed, 0 failed (`0.26s`).
    - `tests/cli.rs`: 970 passed, 0 failed, 1 ignored (`87.16s`).
    - `tests/loop_prompts.rs`: 23 passed, 0 failed (`31.75s`).
    - Total: 1100 passed, 0 failed, 1 ignored.
  - `git diff --check`: exit 0.
  - `git status --short`: 6 modified files (`loop/roles/navigator.md`, `src/loop/navigate.rs`, `src/loop/session.rs`, `tests/cli.rs`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`), no untracked files.
  - `blt-loop fingerprint`: exit 0, no untracked warnings.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b266
Branch: b266-tell-the-navigator-the-role-names-and-the-steps-by-hand
Fingerprint: HEAD b59f435513ce699762fcd202385312bf0ac616bb diff 7679e2b2f34c untracked e69de29bb2d1
Change: 655d79894cc6184089386b2964d9270468be74a5
Change base: b59f435513ce699762fcd202385312bf0ac616bb
Change tree: 96e118a4c63a172ff706126ffcc5ea8d60b3094f
