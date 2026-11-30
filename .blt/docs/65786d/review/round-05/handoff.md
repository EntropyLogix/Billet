# Handoff: B19, round 05

## Summary

D1 and D2 from the round-04 decision are done. Two engine cases now cover a single-value option and its value placed before the ID positional; they pass on the real code and fail under mutant M10. The test change is folded into the single B19 commit, now `1c8db00 Add shell completion for blt` (was `d8992ed`), on top of `main` `85142e9`. `src/completion.rs` is unchanged.

## Changes

- D1: `tests/cli.rs`, table of `completion_offers_ids_only_for_id_arguments`: added `(&["note", "--by", "dev", ""], ids)` at line 7608 and `(&["update", "--title", "X", ""], ids)` at line 7610. No change to `src/completion.rs`.
- D2: `git commit --amend --no-edit` on `d8992ed` (subject kept), then `git rebase main` in `/config/workspace/Billet-b19` ("Current branch b19-shell-completion is up to date", `main` is still `85142e9`). New commit: `1c8db005f96cfcdae7cbef2beefd6db0beda862b`. No merge into `main`, no push, main checkout not touched.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 cases pass | `cargo test --locked --test cli completion_offers_ids_only_for_id_arguments`: `test result: ok. 1 passed`. Cases at `tests/cli.rs:7608` and `tests/cli.rs:7610`, asserted by the `assert_eq!` at `tests/cli.rs:7620`. |
| D1 fails for M10 | Removed `continue;` from the `Arity::One` arm (`src/completion.rs:158-161`), ran the same test: `panicked at tests/cli.rs:7620:9: assertion left == right failed: ["note", "--by", "dev", ""]  left: []  right: ["B1", "B1.1", "B2"]`. The table stops at the first failure, so the `update` case was checked separately with the mutant binary in a scratch registry: `blt __complete 3 update --title X ""` and `blt __complete 3 note --by dev ""` both printed nothing. Mutant reverted afterwards; `git diff --stat` before the amend showed only `tests/cli.rs \| 2 ++`. |
| D2 clean worktree | `git -C /config/workspace/Billet-b19 status --short`: empty. |
| D2 one commit | `git log --oneline main..b19-shell-completion`: `1c8db00 Add shell completion for blt` (one line). Commit touches only B19 files: `README.md`, `SPEC.md`, `install.sh`, `src/commands.rs`, `src/completion.rs`, `src/lib.rs`, `tests/cli.rs`. |
| D2 on main | `git merge-base --is-ancestor main b19-shell-completion`: exit 0. |
| D2 gates after amend and rebase | See "Checks run". |

## Checks run

All in `/config/workspace/Billet-b19`, after the amend and the rebase, with `bash`, `zsh`, `fish` (`/usr/bin`) and `pwsh` (`/config/.local/bin/pwsh`) installed:

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --locked -- --nocapture`: exit 0; `11 passed`, `55 passed`, no failures; `grep skipping` on the output found no skip message from the zsh, fish or PowerShell probes.

The same gates also passed before the amend.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b19
Branch: b19-shell-completion
Fingerprint: HEAD 1c8db005f96cfcdae7cbef2beefd6db0beda862b diff e69de29bb2d1 untracked e69de29bb2d1
