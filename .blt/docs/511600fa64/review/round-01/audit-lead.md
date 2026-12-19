# Audit: B203, round 01 (lead)

## Verdict

accepted. All contract points work. No findings.

## Code state

`Code:` matches the handoff: HEAD `5da351b54972363f1abcac7cc167505b627922a2`, diff `93b3ce8a199a`, untracked `e69de29bb2d1`. `blt-loop status B203` prints the same line. I read the work as `git diff` against base `5da351b` (the merge base with `main`) in `/config/workspace/Billet-b203`: `src/loop/sync/contribute.rs` and `tests/cli.rs`. The changes are not committed. The contract has no `Contract notes:` IDs; the handoff says `none`. Round 01 is a first round.

## Findings

None.

## Verified claims

- Reports used: `handoff.md` only. The header says no other auditor reports. `blt-loop status B203` showed only the lead report in progress (mine). No report is in progress.
- Contract point "Done when the test does not depend on rename detection":
  - Read `Contribution::files` at `src/loop/sync/contribute.rs:1037-1103`. The git call at `:1039-1048` is `git -c core.quotePath=false diff --name-status --no-renames upstream/main HEAD`.
  - `cargo test --locked --test cli loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream` passed (1 passed). The Files check at `tests/cli.rs:39049` asserts `3 changed against upstream/main`, `D .blt/open/{key}.md` and `A .blt/closed/{key}.md`.
  - Probe at git level: `--no-renames` gave `D`/`A` for an identical-content move, an empty-file move, a changed-content move and a case-only move. `-M` and the default (Git 2.43 `diff.renames=true`) gave `R100` for the identical-content and empty-file moves. With `-c diff.renames=true` and `-c diff.renames=copies`, `--no-renames` still gave `D`/`A`.
- Handoff claims checked:
  - "Same cause, same path": `rg -n 'b"-M"' src/loop` has no matches (ran it). All `--name-status` calls in `src/loop` pass `--no-renames`. One other call, `src/loop/sync/contribute/receive_tip.rs:337`, passes `--find-renames` to `git log` for receive path bases. It is a different path and does not build the Files list.
  - "Secret check still covers renamed paths": `cargo test --locked --test cli loop_contribute_marks_every_secret_pattern_without_rename_detection` passed (1 passed). Probe (copy of the worktree, end-to-end `blt-loop contribute`): moved `config.txt` to `config.pem`, `old.pem` to `old.txt`, `notes.txt` to `notes-moved.txt`, `empty.txt` to `empty-moved.txt`, `CaseName.txt` to `casename.txt`; removed `gone.key`; added `.env.local`. Output: `Files: 13 changed`, `A config.pem (looks like a secret)`, `D config.txt`, `A .env.local (looks like a secret)`, `D old.pem`, `A old.txt`, `D gone.key`, and no `R` line. The error names `config.pem` and `.env.local` only. A non-secret move `code.txt` to `moved.txt` succeeded with `Files: 3 changed`, `D code.txt`, `A moved.txt`.
  - Gates run by me in the worktree: `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets -- -D warnings` exit 0. `cargo test --locked` exit 0: 14, 0, 83, 801 (1 ignored), 23 and two empty suites passed = 921 passed, 0 failed. `cargo +1.89 test --locked` exit 0 with the same counts. `git status --short` lists only the two handoff files.
- Mutants (copy of the worktree in a temporary directory; each changed only product code and ran only the tests for its point; all caught):
  - M1 restore `-M`, and M2 drop `--no-renames`: both failed `loop_contribute_marks_every_secret_pattern_without_rename_detection` (exit 101). In the same runs `loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream` passed, because Git did not detect a rename for that issue file content (the old flake). The secret test fails every run because its moved file has the same content.
  - M3 skip the secret check for `A` (`letter != b'A'`): `loop_contribute_marks_every_secret_pattern_without_rename_detection` and `loop_contribute_lists_the_files_and_stops_for_secrets` failed (exit 101).
  - Points without mutants and why: the test name, test expectation and handoff text are text points; they need none.
- First-round cases:
  - files (missing, unreadable, not made by the tool, empty): checked by probes. The mixed-move probe lists an empty-file move, a removed file and files not made by blt (`notes.txt`, `code.txt`). `files()` runs `git diff upstream/main HEAD` on commits in the temporary worktree, so a missing or unreadable working-tree file does not change the list (read `src/loop/sync/contribute.rs:1037-1050`). A probe with a gitlink and a 100-character path listed both names.
  - a tool or command failing in the middle of a change (all or nothing): checked by a probe. A git wrapper failed `diff --name-status` in step 3. `files()` printed `Files: 0 changed against upstream/main`, wrote nothing, and contribute went on to gates, push and pull request. This is the existing fallback `unwrap_or_default()` at `src/loop/sync/contribute.rs:1049`, unchanged by this diff.
  - parallel work (other loops, other issues changing main): not used here, because the diff compares the fixed `upstream/main` and branch `HEAD` trees and this change adds no shared state. The full suite passed `loop_contribute_leaves_out_the_files_of_other_issues_and_a_missing_code_commit`.
  - the repository (submodules, nested checkouts, renames, long histories): checked by probes. At git level a gitlink change gave `A submod` and a modification gave `M`; a long path printed in full; a 60-commit history gave the same `D`/`A` list between the endpoint trees. `git diff` compares the two endpoint trees, not the history.
  - the system (another OS, another git version, long paths, a file system that ignores letter case): checked by a probe for long paths and a case-only rename (`CaseName.txt` to `casename.txt`) on Linux with Git 2.43.0. Not used here for another OS, another git version and a file system that ignores letter case, because only Linux with Git 2.43.0 is available. The repo already passes `--no-renames` to git in many places (`rg`).
  - a run started again or stopped in the middle: checked by probes and tests. A second `contribute` on the moved-file issue printed the same `Files: 3 changed` `D`/`A` list. `loop_contribute_stops_at_a_failed_step_and_the_next_run_works` and `loop_contribute_ends_on_term_and_the_next_run_works` passed in the full suite.

## Not verified

- The original flake root cause (file content varies between runs) was not reproduced. The issue says it is not proven. It is not needed for the done-when point: the Files list no longer calls rename detection.
- A file system that ignores letter case, another OS and another Git version: only Linux with Git 2.43.0 was probed. CI on macOS and Windows would confirm them.
