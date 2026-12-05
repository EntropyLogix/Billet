# Handoff: B91, round 02

## Summary

Fixes D1 and D2 of round 01. `issues left:` again names every given issue not archived, in the given order, also not-closed issues. With no ID left, `Next:` names only the issues and their status.

## Changes

- `loop/bin/loop`: new list `archive_order` (every checked ID, not-closed ones too, in the given order); `archive_left` reads it in place of `archive_ids`. A not-closed issue is added to `archive_order` and to `archive_open_ids`, and the run goes on to the next ID. `archive_refuse_open` no longer sets `archive_rest` (the IDs are in `archive_order`; with both, they were named twice). With no ID left, `archive_hint` is only `X is open, Y is claimed`.
- `tests/cli.rs` `loop_archive_next_names_command_without_issues_not_closed`: whole-line asserts for `Next: {y} is claimed`, `Next: {x} is open, {y} is claimed`, `issues left: {x} {y}`, and for `archive --finish X A` with A edited: `issues left: {x} {a}`.
- `loop/README.md`: paragraph says that with no ID left `Next:` names only the issues and their status (example `Next: B90 is open`); agrees with the code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `issues left:` names not-closed issues before another cause | `tests/cli.rs:17463` asserts `No issues were archived in this run; issues left: {x} {a}` for `archive --finish X A`, A edited; `tests/cli.rs:17454` asserts the old `Next: a person fixes the cause, ... again` line. Mutant (removed the `archive_order` append for not-closed IDs, `loop/bin/loop:2188-2189`): test fails with `issues left:` empty; file restored, fingerprint unchanged. Probe in a temp repo: `archive B1 B999` (B1 open) gives `issues left: B1 B999`; `archive B999 B1` gives `issues left: B999 B1`; both keep the old `Next:` line. |
| D2: no ID left, `Next:` names only issues and status | `tests/cli.rs:17434` asserts `Next: {y} is claimed`; `tests/cli.rs:17436-17440` asserts `Next: {x} is open, {y} is claimed`; both for `archive` and `archive --finish`. Code: `loop/bin/loop:2005` (`archive_hint=$archive_open_text`). README paragraph has the same rule. |
| Point 1, one and some not closed (command kept) | `tests/cli.rs` same test: `Next: blt-loop {command} {a} {b} ({x} is open; archive it after it is closed)` and `({x} is open, {y} is claimed; archive them after they are closed)`; repeated X gives one entry. |
| Point 2, `--finish` | Same asserts in the loop over `["archive", "archive --finish"]`; snapshot and `summary.md` unchanged. |
| Point 3, other causes | `tests/cli.rs:17454` (edited A) and the probe with B999 above. |
| Point 4, tests and Basic English | Tests cover one, some and all IDs not closed. New text: "X is open", "archive it after it is closed", "archive them after they are closed". |
| Duplicate in `issues left` (found in this round) | `tests/cli.rs:17441-17445` asserts `issues left: {x} {y}`; before the fix the line was `issues left: B3 B4 B3 B4` (test failed); after the fix it passes. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0.
- `cargo test -q`: all pass (cli: 214 passed, 0 failed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b91
Branch: b91-name-the-archive-command-without-the-issues-that-are-not-closed
Fingerprint: HEAD d737c68607265551ea34715e620eb138a3b718dd diff edbc110731e6 untracked e69de29bb2d1
Change: edd3c68618b536cb8088c98d2ee9509e0a110b12
