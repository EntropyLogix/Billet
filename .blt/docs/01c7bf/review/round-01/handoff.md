# Handoff: B118, round 01

## Summary

The test now makes the case-alias commit hold the path `.BLT/open/0abcde.md` on every file system. Receive refuses it with "files outside" on case-insensitive and case-sensitive file systems. Only the test changed; the check in `src` did not change.

## Changes

- `tests/cli.rs`, case `case-alias` in `loop_receive_stops_for_contract_problems`: after the file is written, the test puts the path `.BLT/open/0abcde.md` into the git index with `git hash-object -w` and `git update-index --add --cacheinfo`. Before, `git add -A` on macOS took the case of the existing directory and recorded `.blt/open/0abcde.md`, a second issue key. With the path in the index, `git add -A` in `pr_branch` keeps it, because the file on disk is there under that name (on a case-insensitive file system, git with `core.ignorecase` matches it to the index entry).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Fails before the change on macOS | `cargo test -q --test cli loop_receive_stops_for_contract_problems` on the unchanged worktree: panicked at tests/cli.rs:26218, `case-alias: ... more than one issue key` |
| Same result on a case-insensitive file system | Same command after the change, default `TMPDIR` (APFS, case-insensitive): `1 passed`; assertion `err.contains("files outside")` at tests/cli.rs:26221 |
| Same result on a case-sensitive file system | Probe: case-sensitive APFS sparse image in a temporary directory outside the repository, `TMPDIR` on it (`ls tmp/a` after `touch tmp/A` failed, so the volume is case-sensitive), same command: `1 passed`. Image detached and deleted after the probe |
| No change to the check | `git status --short`: only `tests/cli.rs` changed |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: ok
- `cargo clippy -q --all-targets -- -D warnings`: exit 0, no output
- `cargo test -q`: all suites ok (13, 293 and two empty suites passed, 0 failed)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /Users/adam/Source/Billet-b118
Branch: b118-make-the-case-alias-receive-test-pass-on-a-case-insensitive-file-system
Fingerprint: HEAD 35657b68a079e35597d2f444638c2a7afc4eee04 diff e910de6ffeb6 untracked e69de29bb2d1
Change: 56922656ce8c5f59a0e5e55e242458668bad9f7e
