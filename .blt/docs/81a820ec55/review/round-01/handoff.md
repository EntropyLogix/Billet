# Handoff: B135, round 01

## Summary

When the lead of `receive` returns `Verdict: changes needed`, `receive` prints `Verdict: changes needed`, the findings, and the comment it would post, then posts that comment once only after `yes` and a live head check; previous kept report worktrees for the same pull request are removed on the next `receive N` run.

## Changes

- `loop/roles/receive-audit.md`: tells the lead to write one `Finding: <where>: <what is wrong>; <what is expected>` line per finding in Basic English, under 500 characters, outside code blocks.
- `loop/bin/loop`: added `receive_prune_old_reports`, `receive_extract_findings`, `receive_build_changes_comment`, and `receive_changes_needed`, wired into `role_receive`.
- `loop/README.md`: documented the `Verdict: changes needed` comment prompt and per-PR report retention.
- `tests/cli.rs`: updated `RECEIVE_GH` to record `comment-count` and `comment-<i>.body`, and added `loop_receive_changes_needed_comment_and_reports`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| After `Verdict: changes needed`, print findings and comment | `tests/cli.rs:30948-30986` (`Reports:` < `Verdict: changes needed` < `Findings:` < `Comment:` < `Post this comment? Type yes.`) |
| Post only after `yes` and same PR head | `tests/cli.rs:30941-30989` (no `yes` posts nothing), `tests/cli.rs:31125-31137` (moved head stops and posts nothing) |
| Ready ordered command list with one `blt note` per finding under 500 chars and runnable as-is | `tests/cli.rs:31034-31120` (order `sync`, `reopen`, 3 `note` cmds, `/blt-loop work`, `/blt-loop contribute`; executed `blt` lines in fork; `blt show` confirms open + 3 `owner:` notes; PR without issue at `tests/cli.rs:31144-31157`) |
| Reports kept until next `receive N` for same PR, path printed | `tests/cli.rs:30991-31020` and `tests/cli.rs:31070-31083` (`Reports:` kept on disk, PR #8 leaves PR #7 reports intact, next `receive 7` removes old PR #7 reports) |
| Test: no yes posts nothing; yes posts once | `tests/cli.rs:30946-30947` and `tests/cli.rs:31028-31033` (`comment-count` == `1`) |
| README gates | All 4 gates passed after final edit (see Checks run) |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0)
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0)
- `cargo test --locked --lib --test cli -q`: passed (13 lib, 350 cli; 0 failed, 0 ignored)
- `cargo +1.89 test --locked -q`: passed (13 lib, 350 cli; 0 failed, 0 ignored)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b135
Branch: b135-give-the-contributor-the-findings-when-receive-asks-for-changes
Fingerprint: HEAD 71e631060d983e406afc7ffa989f42bf181fb969 diff 0c2a6202998c untracked e69de29bb2d1
