# Handoff: B42, round 01

## Summary

Added the archivist command. It archives closed issue documents, keeps a short summary, and commits only those document changes.

## Changes

- Added `archive ID...` and `archive --release NAME`.
- Refused open issues, dirty documents, and document commits missing from upstream.
- Added summary generation, document removal, one archive commit, and archived status output.
- Updated the crew usage, flow, README, skill, template, and CLI tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Closed issue archive | `cargo test --test cli crew_archives_closed_issue_documents -- --nocapture` passed. Assertions cover the single `summary.md`, full-document commands, archived status, and the no-op repeat. |
| Release archive | The same test runs `archive --release R1` and passes. |
| Open and dirty issue refusal | `cargo test --test cli crew_archive_refuses_open_and_dirty_documents -- --nocapture` passed. |
| Only document paths are committed | The archive test checks the archive commit and the document tree. `git show --stat` in the fixture lists only `.blt/docs/...` paths. |
| Summary sources | The archive test checks `Full documents commit:` and `git show` commands in `summary.md`. |
| Archived status | The archive test checks `Archived: yes` and `summary.md` under `Read:`. |
| Usage and flow text | `cargo test --test cli crew_shows_people_only_the_usage_forms -- --nocapture` passed. |

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `cargo test --all-targets` passed after the README wording fix.
- `blt check` passed with `registry is clean`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD 0c71dbe9bd26ed1c473aba5166307f50c4ea72e4 diff 4f2b047c215a untracked 625834dc505e
