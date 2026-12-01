# Handoff: B42, round 09

## Summary

Three changes from decision round-08: a test for staged-only document changes (D1), a test for the 3072-byte boundary (D2), and a role line that tells the archivist to pass size warnings to the person (D3). No product code changed.

## Changes

- D1: new test `crew_archive_refuses_staged_only_document_changes` in `tests/cli.rs`. It runs `archive ID` and `archive --finish ID` (with a valid `summary.md`) on a closed issue whose `old.md` differs from HEAD only in the index (`MM`).
- D2: new test `crew_archive_warns_only_above_3072_bytes` in `tests/cli.rs`. It archives one summary of exactly 3072 bytes and one of exactly 3073 bytes.
- D3: the last paragraph of `crew/roles/archivist.md` now tells the agent to give the person each `blt-crew: warning:` line that `Finish:` printed, with its summary path. `crew_archives_closed_issue_documents` checks that this line is in the role output.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:13180` checks `git status` shows `MM`; `tests/cli.rs:13196` checks both refusals (exit 2, message); the next lines check that HEAD, the index bytes, the status, the files and the staged blob do not change. `cargo test --locked --test cli crew_archive_refuses_staged_only_document_changes`: ok. Mutant: `[ -z "$dirty" ] \|\| archive_refuse "$changed"` in `archive_check_documents` replaced with `true`: the same command gives FAILED. Script restored (`cmp` same as the saved copy). |
| D2 | `tests/cli.rs:13296` checks the sizes 3072 and 3073; `tests/cli.rs:13314` checks exactly one warning line, for the 3073-byte summary, and both issues archive with exit 0. `cargo test --locked --test cli crew_archive_warns_only_above_3072_bytes`: ok. Mutant: `-le 3072` replaced with `-lt 3072` in `role_archive`: the same command gives FAILED. Script restored. |
| D3 | `crew/roles/archivist.md` last paragraph; `tests/cli.rs:11936` checks the line in the role output. `cargo test --locked --test cli crew_archives_closed_issue_documents`: ok. |

## Checks run

- `cargo fmt --all -- --check`: ok
- `cargo clippy --locked --all-targets -- -D warnings`: ok
- `cargo test --locked`: 11 unit tests and 152 cli tests passed, 0 failed
- Mutant runs as listed in Evidence; `crew/bin/crew` was restored and compared with the saved copy after both.

- `blt-crew fingerprint` run in the main checkout shows no diff, so it was run with `/config/workspace/Billet-b42` as the current directory.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b42
Branch: b42-add-archivist
Fingerprint: HEAD 33a8d7949462c67ce9a4754c5c8fcfe005dae3f9 diff 453c1b96b8c4 untracked 464fdac47eba
