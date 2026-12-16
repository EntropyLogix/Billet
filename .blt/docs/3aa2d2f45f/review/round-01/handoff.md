# Handoff: B118, round 01

## Summary

`blt-loop receive` with no number lists the open pull requests from forks
to the base branch: number, author, title, and the issue key from its
`.blt/` paths, or `no issue`. It takes nothing. Each line can be taken with
`blt-loop receive N`.

## Changes

- `src/loop/receive.rs`: route `receive` with no arguments to the list
  path and install the common signal and temporary directory handling.
- `src/loop/receive/list.rs`: read origin and the default branch with
  `git`, check `gh` login, list open pulls targeting the base branch, keep
  only forks to this repository, read each pull request's changed files,
  and print one line per pull request.
- `src/loop/receive/preflight.rs`: make `path_issue_key` reusable for the
  changed `.blt/` paths.
- `tests/cli.rs`: add `repos/*/pulls/*/files` to the fake `gh`, give fake
  pull requests a `user.login`, add `write_pr_files`, and add tests for a
  list with an issue pull request and one without an issue, filters, taking
  nothing, and an empty list. Update the receive usage and skill test text.
- `tests/snapshots/usage.json`: update the `receive` usage line and text.
- `src/loop/text.rs`, `loop/SKILL.md`, `loop/README.md`, `README.md`:
  document the no-number list form and the `[N]` syntax.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| List open fork pull requests to the base branch with number, author, title and issue | `src/loop/receive/list.rs:237-296` lists `repos/{repo}/pulls` with `state=open`, `base={base}`, filters with `list_is_base` and `list_is_fork` (`:167-212`), reads changed files (`:214-235`), and prints `number author title issue`. `tests/cli.rs:41465-41531` writes an issue pull request and a no-issue pull request in the fake `gh`, and asserts the exact lines `7 alice Add fork feature <key>` and `8 bob Fix notes no issue` at `:41512-41513`. |
| Issue from `.blt/` paths, or `no issue` | `src/loop/receive/list.rs:214-235` uses `path_issue_key` on `filename` and `previous_filename`; empty keys become `no issue` at `:285-289`. `tests/cli.rs:41474` sets `.blt/open/{key}.md` and `:41512-41513` checks the key and `no issue`. |
| Filters: only open forks to the base branch | `tests/cli.rs:41486-41497` adds a same-repository pull request, a pull request to another base, and a closed pull request; `:41510-41513` asserts only the two valid pull requests are printed. |
| Reviews and takes nothing | `tests/cli.rs:41514-41530` checks `f.state()` unchanged, no receive worktree, no lock, no comment or merge call, no agent calls, `gh` log has no `pr checkout`, `pr merge` or `pr comment`, and `blt.log` holds only `--version`. `src/loop/receive/list.rs:29-165` does not hold numbers, lock, or create a worktree. |
| Empty list | `tests/cli.rs:41535-41556` checks exit 0, empty stdout and stderr, unchanged state, no worktree, no lock, the pulls API call, and no merge call. |
| Fake `gh` supports files | `tests/cli.rs:36389-36394` serves `files-N.json` for `repos/*/pulls/*/files`; `write_pr_files` is at `:36953-36963`. |
| Usage and docs | `src/loop/text.rs:22-27`; `tests/cli.rs:41412` and `tests/snapshots/usage.json` check the usage line. `loop/SKILL.md:3-4,58-64`, `loop/README.md:545-548`, `README.md:744-747` describe the list form. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed (14, 0, 57, 618 with 1 ignored, 23, 0, 0).
- `cargo +1.89 test --locked --quiet`: passed (14, 0, 57, 618 with 1 ignored, 23, 0, 0).
- `git diff --check`: passed. `git status --short` shows only B118 work. The new `src/loop/receive/list.rs` is part of the handoff.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b118
Branch: b118-list-open-fork-pull-requests-with-blt-loop-receive
Fingerprint: HEAD 3756530bb5198c92f5c4c8a227bebe884d82629f diff e68c1e37fc4c untracked 582d239788ae
