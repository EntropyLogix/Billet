# Handoff: B242, round 01

## Summary

Added `.githooks/commit-msg` (mode `0755`) to strip AI attribution lines and trailing empty lines from commit messages using only POSIX `sh`, `grep`, and `sed`, added the matching rule to `AGENTS.md`, and marked `.githooks/** text eol=lf` in `.gitattributes` so the hook keeps LF line endings on Git for Windows. Did not rewrite old commits.

## Changes

- Added `.githooks/commit-msg` (`-rwxr-xr-x`, POSIX `sh` with `LC_ALL=C`, `grep -iEv`, `sed`, `cat`, `rm`, `trap`):
  - Removes lines matching `^[[:space:]]*(co-authored-by|claude-session):` (any case, leading whitespace allowed).
  - Removes lines matching `^[[:space:]]*([^[:alnum:][:punct:][:space:]]+[[:space:]]*)*generated[[:space:]]+with[[:space:]]+(.*[^a-z0-9])?(claude|codex|gemini|devin)([^a-z0-9]|$)` (any case, optional leading whitespace or non-ASCII prefix such as `🤖`, word boundary around the four tool names).
  - Handles `grep` exit code `1` (all lines removed) and fails only on exit code `> 1`.
  - Removes trailing empty and whitespace-only lines with `LC_ALL=C sed -e :a -e '/^[[:space:]]*$/{$d;N;ba' -e '}'` and preserves internal blank lines.
  - Cleans up its two temporary files via `trap` and preserves the target file inode/permissions by writing back with `cat "$trimmed" > "$msg"`.
- Edited `AGENTS.md`: added one bullet right after the commit rule forbidding AI attribution in commits and pull requests (`Co-authored-by`, `Claude-Session`, or "Generated with" lines), stating that who did what is in `blt-loop stats` and issue documents, that `.githooks/commit-msg` removes these lines from commit messages, and that each clone runs `git config core.hooksPath .githooks` once. Kept the final `blt` tracking line unchanged.
- Edited `.gitattributes`: added `.githooks/** text eol=lf` (matching `loop/** text eol=lf`) so Git for Windows does not convert the hook to CRLF on checkout.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `.githooks/commit-msg` strips `Co-authored-by:`, `Claude-Session:`, and `Generated with ...` (Claude, Codex, Gemini, Devin), any case, leading space allowed, then removes trailing empty lines; POSIX `sh`/`grep`/`sed` only | `sh -n .githooks/commit-msg` exited 0; `dash -n .githooks/commit-msg` printed `dash -n ok`; `ls -l .githooks/commit-msg` showed `-rwxr-xr-x`; `sed --posix` trimmed `Keep\n\n   \n\t\n\n` to `Keep\n`. Probe repository in `tmp/probe-b242` (deleted after test) with `git config core.hooksPath .githooks` passed all cases below. |
| Probe: mixed strip/keep + trailing blanks | `git commit -q --allow-empty -F msg1.txt` stripped `Co-authored-by:`, `  co-authored-by:`, `\tCO-AUTHORED-BY:`, `Claude-Session:`, `   claude-session:`, `Generated with Claude`, `Generated with [Claude Code](...)`, `🤖 Generated with [Claude Code](...)`, `  ✨ generated with codex cli`, `Generated with Gemini`, `Generated with [Gemini](...)`, `Generated with Devin`, `🤖Generated with Devin`, and trailing empty/space/tab lines; kept subject, blank lines between paragraphs, `Mention Co-authored-by: in docs.`, `Mention Claude-Session: in docs.`, `Remove Generated with Claude lines.`, `This commit was generated with Gemini.`, `Generated with cargo and rustc.`, `Generated with Claudette.`, `Generated with DevInfo.`, `Generated with Codexer.`, and `- Generated with Claude`. |
| Probe: subject + `Claude-Session:` + trailing blank | `git commit -q --allow-empty -F msg2.txt` saved `Approve proposals`. |
| Probe: trailing blanks only and exact commit object bytes | `git commit -q --allow-empty -F msg3.txt --cleanup=verbatim` saved `Only trailing blanks\n\nBody line`; `git cat-file commit HEAD \| sed '1,/^$/d'` after committing `Keep\n\nBody\n\nCo-authored-by: Claude <noreply@anthropic.com>\n\n` with `--cleanup=verbatim` matched `Keep\n\nBody\n` byte-for-byte. |
| Probe: all lines stripped | `git commit -q --allow-empty -F msg4.txt` exited non-zero with `Aborting commit due to empty commit message.` |
| Probe: CRLF, editor comments, edge cases, temp cleanup | Direct runs via `dash .githooks/commit-msg` passed CRLF byte check (`CRLF subject\r\n\r\nKeep line\r\n`), exact LF bytes (`Subject\n\nBody line\n`), empty file, blanks-only file, internal multi-blank preservation, no trailing newline on attribution line, attribution line in middle leaving other lines verbatim, and `Generated with Claude` with preceding blank line. Interactive editor run (`GIT_EDITOR=...`) with `#` comment lines saved `Editor subject`. `find .git -name '*.tmp.*' -o -name '*.trim.*'` was empty. |
| 2. `AGENTS.md` rule | `git diff AGENTS.md` shows the single added bullet covering no AI attribution in commits or pull requests, the three line types, `blt-loop stats` and issue documents, `.githooks/commit-msg`, and `git config core.hooksPath .githooks`. |
| 3. Do not rewrite old commits | `HEAD` is unchanged at `471a77c90e41176902c49bbeb3ff9fbf22e893e9`; no commit or history rewrite was run. |
| Done when: README gates pass | See `Checks run` below. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (`GATE fmt: PASS`).
- `cargo clippy --locked --all-targets -q -- -D warnings`: passed (`GATE clippy: PASS`).
- `cargo +1.89 test --locked -q`: passed (14, 0, 80, 888 passed / 1 ignored, 23, 0, 0).
- `cargo test --locked -q`:
  - First run failed in `loop_cruise_peak_hours_close_wait_releases_the_close_lock` at `tests/cli.rs:15335:5` (`B1  waits for a free place` instead of `B1  waits until 2026-12-21 04:00 UTC (codex)`); 887 passed, 1 failed, 1 ignored.
  - Rerun passed (14, 0, 80, 888 passed / 1 ignored, 23, 0, 0).
- `sh -n .githooks/commit-msg` and `dash -n .githooks/commit-msg`: passed.
- Probe repository tests in `/config/workspace/Billet-b242/tmp/probe-b242`: passed; temporary folder deleted afterwards.

## Disputed

- `.gitattributes` was not listed in Change item 2, but `.githooks/** text eol=lf` was added (1 line, same pattern as `loop/** text eol=lf`) so the hook stays LF and runs on Git for Windows when `core.autocrlf=true`.
- Change item 1 names `(Claude, Codex, Gemini, Devin)` for `Generated with ...`; `Problem` also mentions DeepSeek, so the hook matches only the four names listed in Change item 1.

## Unrelated problems recorded

- `B244` (proposed): `Fix flaky loop_cruise_peak_hours_close_wait_releases_the_close_lock test` — failed once under `cargo test --locked` at `tests/cli.rs:15335:5` during B242 checks and passed on `cargo +1.89 test --locked` and rerun.

Worktree: /config/workspace/Billet-b242
Branch: b242-strip-ai-attribution-lines-from-commit-messages
Fingerprint: HEAD 471a77c90e41176902c49bbeb3ff9fbf22e893e9 diff 63c0dd7a186c untracked 793607ce916e
Change: cbcc41e1469b70dd0ac49436bb3bb591cde840de
Change base: 471a77c90e41176902c49bbeb3ff9fbf22e893e9
Change tree: 0bb2368901c50b0a3043a05e2f582443a548f3f7
