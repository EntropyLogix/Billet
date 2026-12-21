# Handoff: B245, round 01

## Summary

Removed the external-constraint exception from `AGENTS.md` and removed all 4 comments in `*.rs` files (the 3 named in B245 plus `tests/cli.rs:2985`, added in `8bdf66e`). Kept each reason in a helper name and changed no behavior. All README gates passed on stable and Rust 1.89.

## Changes

- `AGENTS.md:23`: replaced `- No comments in code, except for an external constraint the code cannot express.` with `- No comments in code. Names and tests say why.`
- `src/loop/navigate/batch.rs:1685`: removed the comment `// A marked stage is consumed only by a successful exclusive rename.` in `undo_publish`.
- `tests/cli.rs:58-70`: moved the `.git` setup into `stop_git_at_broken_gitfile_because_git_skips_empty_git_dir(root, scratch)` and removed the comment above it.
- `tests/cli.rs:2979-2994` and `tests/cli.rs:23749`: added `#[cfg(unix)] fn broken_pipe_fd_shutdown_for_macos_fork_without_sock_cloexec() -> std::os::unix::io::OwnedFd`, replaced both `UnixStream::pair()` + `shutdown(Write)` + `drop` blocks and their comments, and removed the now-unused `OwnedFd` and `UnixStream` imports in `broken_pipe_stdout_exits_zero`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Change 1: `AGENTS.md` rule without exception, Basic English | `AGENTS.md:23` now reads `- No comments in code. Names and tests say why.` |
| Change 2: remove the 3 named comments and keep reasons in names | `src/loop/navigate/batch.rs:1685` removed; `tests/cli.rs:58` `stop_git_at_broken_gitfile_because_git_skips_empty_git_dir`; `tests/cli.rs:2980` `broken_pipe_fd_shutdown_for_macos_fork_without_sock_cloexec` used at `tests/cli.rs:2994` and `tests/cli.rs:23749` (also covers the 4th comment at old `tests/cli.rs:2985` added in `8bdf66e`). |
| Change 3: no behavior change | `git diff` only updates `AGENTS.md`, deletes one comment line in `src/loop/navigate/batch.rs`, and extracts two identical-behavior test helpers in `tests/cli.rs`. |
| Done when: `git grep -nE '^\s*(//|/\*)' -- '*.rs'` finds no comment | Ran in `/config/workspace/Billet-b245`: no output, exit code 1. Also checked non-string `//` and `/*` matches across `*.rs`: none are comments. |
| Done when: README gates pass | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 + 80 + 888 + 23 passed, 1 ignored, 0 failed); `cargo +1.89 test --locked --quiet` exit 0 (14 + 80 + 888 + 23 passed, 1 ignored, 0 failed). |

## Contract notes

None.

## Checks run

- `git grep -nE '^\s*(//|/\*)' -- '*.rs'` -> exit 1 (no matches)
- `cargo fmt --all -- --check` -> exit 0
- `cargo clippy --locked --all-targets -- -D warnings` -> exit 0
- `cargo test --locked --quiet` -> exit 0 (`14 passed`, `0 passed`, `80 passed`, `888 passed; 1 ignored`, `23 passed`, `0 passed`, `0 passed`)
- `cargo +1.89 test --locked --quiet` -> exit 0 (`14 passed`, `0 passed`, `80 passed`, `888 passed; 1 ignored`, `23 passed`, `0 passed`, `0 passed`)

## Disputed

None.

## Unrelated problems recorded

- `B246` (proposed): `install.ps1:46-47` has two PowerShell comments explaining why `HttpWebRequest` and `AllowAutoRedirect = $false` are used. Left out of B245 because its `Done when` check covers only `*.rs`.

Worktree: /config/workspace/Billet-b245
Branch: b245-remove-all-comments-from-code
Fingerprint: HEAD 3e037eda020aef5794c12fd2d791c797cbd73de9 diff 7c187afc900b untracked e69de29bb2d1
Change: 482891fbea4591f52cf980290f7855bfc5d29459
Change base: 3e037eda020aef5794c12fd2d791c797cbd73de9
Change tree: 3b2a3f4bc47a180665c41bdb43bc2ed1585f2f1d
