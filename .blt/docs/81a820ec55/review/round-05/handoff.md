# Handoff: B135, round 05

## Summary

`receive` checks the PR head after the fork check, clears only its own
old reports, and keeps the expected result in the long note cases.

## Changes

- Check the live PR head just before the comment call, after consent
  and the fork check.
- Record each report path and hash when it is written. Clear only
  unchanged reports not in the Git index. Remove a worktree only at
  its old detached head and with no other work. Keep files Git status
  can miss when the index marks them as unchanged or skipped.
- Fit long findings with extra semicolons in one note. Keep both ends
  of the problem if part of the expected result may be in its tail.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: head moves during fork check | `tests/cli.rs:27717-27730,31438-31447`: the Git stub moves the PR head after the second fork read. The prompt was shown, but `yes` did not post. `:31297-31310`: the unchanged head posts once. |
| D2: keep local work | `tests/cli.rs:31345-31369,31448-31452,31489-31515`: a report-only worktree is removed. A closed PR loses its old report files, not the draft or manual report. A changed file marked `assume-unchanged` stays after its report goes. Other PRs and unmarked worktrees stay. |
| D3: semicolons in long notes | `tests/cli.rs:31371-31432`: real `blt` takes the notes. The long notes keep the place, problem and result if a semicolon is in the problem or the result. Each fits in 500 characters. The two short notes and the long single-separator note still pass. |
| Findings, preview and consent | `tests/cli.rs:31216-31251,31297-31344`: the preview comes before the prompt, has one note per finding, and keeps command order. No input or `no` posts nothing. `yes` posts once. |
| Issue after sync | `tests/cli.rs:30993-31019,31055-31076`: after B2 moves to B3 the commands reopen B3 and add its notes without changing B2. An open issue gets the notes without a reopen. |
| Workflow changes | `tests/cli.rs:31115-31169`: preview and consent still work, with no comment in audit-only mode or on a moved head. No push, CI approval, or merge. |
| Empty finding and partial reports | `tests/cli.rs:29169-29194`: a bare `Finding:` gives no preview or post. The path to a kept extra report is printed once even if the lead gives no clean verdict. |

No live comment was posted. Tests use a local `gh` stub. The final
head read and the comment call are two calls.

## Contract notes

None listed.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- The named `loop_receive_changes_needed_comment_and_reports`,
  `loop_receive_stops_for_safety` and
  `loop_receive_workflow_changes_needed_comment` tests passed.
- `cargo +1.89 test --locked --quiet` passed on the final code:
  13 lib tests and 353 CLI tests. The stable
  `cargo test --locked --lib --test cli --quiet` also passed before the
  last two guards. Runs that picked up another checkout's test binary
  were not used as evidence.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b135
Branch: b135-give-the-contributor-the-findings-when-receive-asks-for-changes
Fingerprint: HEAD 71e631060d983e406afc7ffa989f42bf181fb969 diff 26c601d7abd1 untracked e69de29bb2d1
