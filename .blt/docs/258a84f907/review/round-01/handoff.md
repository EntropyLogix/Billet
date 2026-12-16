# Handoff: B177, round 01

## Summary

Reports and decisions with no `## Verdict` heading now show the state `missing Verdict section`. `blt-loop status` shows it, `Next:` names the role that must repair the file, and `close` and `accept` refuse it with the file path and missing heading. The audit and lead roles check their verdict in `blt-loop status` before handover.

## Changes

- `src/loop/issue.rs`: add `missing Verdict section` in `verdict()` for an existing file with no `## Verdict` heading; keep `in progress` for an untouched template; show the state plain in `summary()`.
- `src/loop/status.rs`: show `missing Verdict section` in round detail; `Next:` names the lead, extra auditor, or contract auditor who must repair the file.
- `src/loop/close.rs` and `src/loop/accept.rs`: refuse a decision without `## Verdict` and name its path and the missing heading.
- `loop/roles/audit.md` and `loop/roles/lead.md`: add the final check step with `blt-loop status ID`.
- `loop/README.md`: describe the new state and refusal.
- Tests: extend `tests/cli.rs`; add the `LOOP` field to the audit snapshot witness in `tests/loop_prompts/prompts.rs`; update the two audit prompt snapshots.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Decision with plain `Verdict: accepted.` and no `## Verdict` heading shows `missing Verdict section`, not `in progress`; `Next:` names the lead; `close` refuses with the file path and `## Verdict` | `tests/cli.rs:9421-9462` (also checks `accept` refusal) |
| Audit report with no `## Verdict` heading shows `missing Verdict section`, not `in progress`; `Next:` names the repairing auditor or lead | `tests/cli.rs:9464-9504` |
| Untouched template still shows `in progress` | `tests/cli.rs:9060-9061`, `tests/cli.rs:9104-9111`, `tests/cli.rs:9154`, `tests/cli.rs:9299` |
| `Next:` names the role that must repair the file | `tests/cli.rs:9431-9434`, `tests/cli.rs:9474-9477`, `tests/cli.rs:9498-9501`; `src/loop/status.rs:972-997` |
| Commands that need a verdict refuse the file with its path and missing heading | `tests/cli.rs:9444-9461`; `src/loop/close.rs:383-395`; `src/loop/accept.rs:366-374` |
| Audit and lead roles end with the status verdict check in Basic English | `loop/roles/audit.md:11-13`; `loop/roles/lead.md:38-40`; `tests/cli.rs:9052-9058`; `tests/cli.rs:9229-9236`; snapshots `tests/snapshots/loop/audit/review-checkout/expected.json` and `tests/snapshots/loop/audit/review-worktree/expected.json` |
| Full gates | `cargo fmt --all -- --check` pass; `cargo clippy --locked -- -D warnings` pass; `cargo test --locked --quiet` 657 passed, 1 ignored |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked -- -D warnings`
- `cargo test --locked --quiet`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b177
Branch: b177-show-a-report-or-decision-with-no-verdict-section-as-broken
Fingerprint: HEAD 90679978492693e58416a1a5a975b1290a3fee88 diff c2ea85d68c37 untracked e69de29bb2d1
Change: 3e9d2dc79cc5907e8d11d317563ccfe05b4e4a1e
Change base: 90679978492693e58416a1a5a975b1290a3fee88
Change tree: f473a88e6429aa9feccb9e9dde24cae73a46528e
