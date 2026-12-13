# Handoff: B129, round 43

## Summary

D1: A CI timeout can leave unused `gh` replies. The timeout now runs in its own golden case, so the merge cannot read those replies.

## Changes

- Move call 11 (counting from zero) and its 19 `gh` replies from `receive/ci-gates` to `receive/ci-gates-timeout`. Keep the other 12 calls, including the merge, and their replies in order.
- Record both cases on Linux with `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=receive/ci-gates cargo test --locked --quiet --test loop_golden loop_goldens`. The recorder used `git archive v1.5.0 loop`. No hand edits to `expected.json`.
- No product or harness change. Stage 12 stays uncommitted. No push, CI run, or install.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: keep all results | The 12 entries in `tests/golden/loop/receive/ci-gates/expected.json` equal the old entries with index 11 removed. The last entry still checks the merge and the fast-forward to `<commit:pr_head>` (line 101). The timeout keeps its exit code, stdout, and stderr in `tests/golden/loop/receive/ci-gates-timeout/expected.json:18`; it now records the four new directories of a first call. |
| D1: slow host | In a temporary copy under `tmp/`, run `PATH="$shim:$PATH" cargo test --locked --quiet --test loop_golden loop_goldens` with only `usage/no-args` and `receive/ci-gates` before the fix, and also `receive/ci-gates-timeout` after it. The first `date` on `PATH` runs `sleep 0.6` then `exec /usr/bin/date "$@"`. Before: exit 101, `[shell] call 12 normalize[1]: rule commit anchor not found`, with `receive cannot confirm the merge` on stderr. After: exit 0, 1 passed. The copy and shim were removed; `git status --short` shows no stray files. |
| D1: scope | With the old recipe and expected bytes put back in the fingerprint input in memory, the fingerprint equals the round 42 handoff. Only the two recipe and expected pairs changed. |
| D1 and Done when 2, 4, 10 | The release recorder and the checks below passed. No new written golden. The round 42 Git maintenance fix stays in place. |
| D1: other platforms | Windows target Clippy passed. The navigator still needs three full macOS runs and a Windows run on this handoff fingerprint. Items for later stages were not checked. |

## Contract notes

No contract change.

## Checks run

- `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and `git diff --check`: exit 0.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: each had 13 library, 45 loop unit, 488 CLI, and 31 golden tests pass.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet --test cli` with `PATH=/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin` (no `blt` or `blt-loop`): 488 passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD fd0a9f0476ec2781a778c64b6adb77674b9d8c77 diff d582b391ebaa untracked 71c1030855af
