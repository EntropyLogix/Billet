# Handoff: B135, round 04

## Summary

`receive` keeps the place, problem, and expected result in a long note,
does not offer a comment for an empty finding, and prints the path to
saved reports even when the lead audit fails.

## Changes

- Fit the parts of a long finding in the note limit. Keep the end of
  an unmarked long line as well as its start.
- Drop empty `Finding:` lines without treating them as plain text.
- Print `Reports:` once, after the first report is saved.
- Tell the author to use the comment in the fork's main checkout and
  reopen only a closed issue.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: long finding | `tests/cli.rs:31185-31188,31338-31370`: real `blt` takes the note. It keeps the file and line, the problem, and `Reject the bad data.` within 500 characters. Both short notes stay the same. |
| D2: empty finding | `tests/cli.rs:29168-29179`: a bare `Finding:` and the changes-needed verdict give a refusal with no comment preview, prompt, or post, even on `yes`. |
| D3: partial reports | `tests/cli.rs:29154-29167,29180`: a bad lead verdict still gives one `Reports:` path. It holds `audit-2.md` but no lead report. The next run for that PR removes it. |
| D4: contributor guide | `CONTRIBUTING.md:44-48` gives the same steps as `loop/README.md:502-506`. |
| Findings, order, and consent | `tests/cli.rs:31193-31241,31269-31321,31383-31388`: findings and preview come before consent; there is one note per finding in the right place; no input, `no`, and a moved head post nothing; `yes` posts once. |
| Issue key after sync | `tests/cli.rs:30980-31005,31041-31062`: closed B3 reopens and gets the notes after a number change, B2 stays the same, and an open issue gets the notes without a reopen. |
| Report paths and expiry | `tests/cli.rs:31244-31273,31323-31336,31390-31433`: reports stay at the printed path until the next run for their PR. Reports of other PRs and an unmarked worktree stay. |
| Workflow changes | `tests/cli.rs:31067-31158`: normal receive shows the findings and posts once with consent; no answer, a moved head, and audit-only post nothing. No push, CI approval, or merge. |

No live GitHub comment was posted. Tests use a local `gh` stub.

## Contract notes

None listed.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  and `git diff --check` passed.
- `cargo test --locked --test cli loop_receive_stops_for_safety --quiet`
  passed (1 test).
- `cargo test --locked --test cli loop_receive_changes --quiet` passed
  (3 tests).
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --lib --test cli --quiet` and
  `cargo +1.89 test --locked --quiet` each passed 13 lib and 353 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b135
Branch: b135-give-the-contributor-the-findings-when-receive-asks-for-changes
Fingerprint: HEAD 934482a0e5b0f982bd1813bd0dfad208e6a7fe4e diff 6682c705cf36 untracked e69de29bb2d1
