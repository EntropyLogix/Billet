# Audit: B250, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`, diff `cfdda5762272`, untracked `e69de29bb2d1`. `blt-loop audit B250` and `blt-loop fingerprint` agree. The diff from `git merge-base HEAD main` has only the role text, its test, and two snapshots.

## Findings

### lead-1 (P2) The new text takes four lines

- Kind: normal use
- Where: `loop/roles/navigator.md:222-225`, `tests/cli.rs:54586-54598`
- Problem: The new `## Issues` bullet takes four source lines, but B250 asks for one or two. The test checks the words after joining whitespace, so extra line breaks pass.
- Reproduce: In the B250 worktree, run `nl -ba loop/roles/navigator.md | sed -n '222,225p'`. The command, its effect, and when to use it take four lines.
- Expected: The bullet takes at most two source lines and still gives the full command, says it runs one role of an issue and stops, and says when to use it instead of cruise.

## Verified claims

- `loop/roles/navigator.md:222-225` is in `## Issues`. It gives the required syntax and says when to use it, in Basic English. `src/loop/navigate.rs:26,1440` shows that the tool uses this text. `src/loop/session.rs:1742-1775` and `tests/cli.rs:19781-19793` confirm the command syntax and existing one-role stop.
- `tests/cli.rs:54586-54598` checks the command and both sentences under `## Issues`. The line count is not checked (`lead-1`).
- A JSON probe checked one new copy of the bullet in `tests/snapshots/loop/navigate/place/expected.json` and five in `tests/snapshots/loop/navigate/start/expected.json`. Removing those copies gives the same JSON as the base.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and `cargo test --locked --quiet` all exited 0. Tests: 14 + 80 + 888 + 23 passed, 1 ignored, none failed. This includes the navigator text and prompt snapshot tests. `git diff --check` passed, and `git status --short` showed only the four expected files after the checks.
- No contract note IDs were listed in the audit header.
- Files: not used here, because the role text is built into the tool and this change reads no new files at run time.
- A tool failing in the middle of a change: not used here, because this change adds no writes.
- Parallel work: not used here, because this change does not touch shared state or change how runs start.
- Repository cases: not used here, because this change does not read Git or find repositories.
- System cases: not used here, because this change adds only fixed text and does not change system calls or paths.
- Restart or stop in the middle: not used here, because this change does not change run state or control.
- Mutants: none. The command syntax, use, and length are text points; there is no behavior change to mutate.

## Not verified

None in scope.
