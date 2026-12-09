# Handoff: B135, round 07

## Summary

Round 06 had four points (D1 to D4). All four are fixed in `loop/bin/loop`, each with a test. The contract did not change.

## Changes

- D1: `receive_recheck` (`loop/bin/loop:4388`) now checks origin and the remote base (new `receive_check_remote`, `:4357`) before it reads the live PR. The head check follows that read. The comment path already reads the fork first. `receive_check_live` is the same as before. A timeout in the origin check now says "did not answer in time" and not "origin changed" (`receive_origin_unchanged`).
- D2: new `receive_prune_reflog_clear` (`:5631`). A worktree is kept when its HEAD reflog has a commit that is neither an ancestor of the old head nor inside any ref. Old reports are still cleared.
- D3: `receive_extract_findings` marks each `Finding:` line (outside code blocks) that is not three nonempty strings. `receive_changes_needed` (`:5789`) then stops, names the first bad finding, keeps the report path, and shows no comment and no prompt.
- D4: `receive_run_agent` (`:5430`) deletes its scratch directory (with the Codex `last-message.txt`) right after the agent ends. The report in the round directory stays.
- `loop/README.md`: one sentence about the D3 stop.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:31727` `loop_receive_reads_the_head_after_the_remote_base_for_the_comment`. The git stub (`:27717`) moves the PR head during the origin base read of the last recheck and keeps the base the same. With `yes`: no `comments.log`, no `comment-count`, error "moved during the run". After the head is restored, `yes` gives one comment (`comment-count` is 1). Negative control: with the old order the test fails. |
| D2 | `tests/cli.rs:31798` `loop_receive_keeps_a_worktree_whose_reflog_holds_local_commits`. Commit on detached HEAD, then `checkout --detach` to the old head, clean status. The next receive (PR closed) removes `audit-lead.md` and `decision.md`, keeps the worktree (`.git` file), and `reflog show HEAD` still lists the local commit. Report-only worktree removal: still tested by `loop_receive_changes_needed_comment_and_reports` (the old report worktree is gone after the next receive of PR 7). Negative control: without the check the test fails. |
| D3 | `tests/cli.rs:31764` `loop_receive_refuses_a_comment_with_a_bad_finding`: one good and one bad line, `yes` as input. No `Comment:`, no `Post this comment?`, no comment file. Error names `src/b.rs:20`. `audit-lead.md` keeps both lines. Good-only reports give one note per finding (the same test, second run, and `loop_receive_changes_needed_comment_and_reports`). `tests/cli.rs:29200` (`loop_receive_stops_for_safety`) now expects the new refusal for `Finding: ` and a non-string part, and "gave no findings" for `No findings.`. |
| D4 | `tests/cli.rs:31832` `loop_receive_leaves_no_copy_of_a_codex_reply`. The Codex stub ran (`agent-calls/*-codex.args`) and wrote to `--output-last-message`. After the first run `audit-lead.md` is in the report path and no `last-message.txt` is in the workspace. After the next receive of PR 7 the whole workspace is gone. PR 8 reports stay (`loop_receive_changes_needed_comment_and_reports`). Negative control: without the delete the test fails. |
| Gates | `cargo fmt --check` ok. `cargo clippy --locked --all-targets -- -D warnings` ok. `cargo test -q`: 358 passed (and 13 unit tests), 0 failed. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (all pass).
- Negative control: old recheck order, no reflog check, no scratch delete: the three new tests fail, the rest pass. The files were restored after it.

## Disputed

- D2: "local commit" means a reflog commit that is not an ancestor of the old head and not in any ref. A rebase or cherry-pick that the tool aborted leaves such commits in the reflog, so that worktree is kept, not removed. This is the safe side. No test for this case.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b135
Branch: b135-give-the-contributor-the-findings-when-receive-asks-for-changes
Fingerprint: HEAD 934482a0e5b0f982bd1813bd0dfad208e6a7fe4e diff c52771bf8f21 untracked e69de29bb2d1
