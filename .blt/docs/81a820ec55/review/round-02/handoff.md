# Handoff: B135, round 02

## Summary

`receive` shows the lead findings and the comment for the author when
the lead asks for changes. The comment needs `yes` and the same PR head.

## Changes

- Use the issue key for every command after sync, so a number change
  does not send work or notes to another issue.
- Show the findings and comment for workflow changes in normal receive.
  Receive still never pushes, approves CI, or merges these requests.
- Remove the old reports when the next run for the same PR ends. This
  works if the PR is closed and leaves reports from other PRs in place.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract: findings, comment, and consent | `tests/cli.rs:31116-31241,31287-31292`: the verdict, findings, and comment come before the prompt. No answer, `no`, or a moved head posts nothing. `yes` posts once. |
| Contract: commands and one note per finding | `tests/cli.rs:31205-31241,31257-31272`: the comment has the commands in order and three notes for three findings. The real `blt` accepts the quoted notes and the long note cut to fit. |
| D1: same issue after sync | `tests/cli.rs:30935-30985`: sync moves local B2 to B3. The printed commands reopen and note B3. B2 is the same as upstream. `work` and `contribute` use the key now at B3. |
| D2: workflow changes | `tests/cli.rs:30989-31079`: normal receive shows the verdict, findings and comment. It posts once with `yes` and the same head. No answer, a moved head and audit-only post nothing. The fork ref stays the same; no CI approval or merge is called. |
| Contract and D3: keep and remove reports | `tests/cli.rs:31163-31192,31242-31256,31294-31320`: `Reports:` names files that stay after the run. PR 8 keeps the PR 7 reports. The next run for closed PR 7 refuses and clears its old reports, but keeps the PR 8 report. |
| D3: no change to old number recovery | `cargo test --locked --test cli loop_receive_replaces_old_renumber --quiet` passed. Old reports stay in place until cleanup so receive can still read the old worktree log. |
| Contract: README gates | All checks in `Checks run` passed. |

No live GitHub comment was posted. Tests use a local `gh` stub.

## Contract notes

None listed.

## Checks run

- `sh -n loop/bin/loop` passed.
- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo +1.89 test --locked --quiet` passed (13 lib and 352 CLI tests).
- `cargo test --locked --lib --test cli --quiet` passed (13 lib and 352 CLI tests).
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b135
Branch: b135-give-the-contributor-the-findings-when-receive-asks-for-changes
Fingerprint: HEAD 934482a0e5b0f982bd1813bd0dfad208e6a7fe4e diff e288b034d2be untracked e69de29bb2d1
