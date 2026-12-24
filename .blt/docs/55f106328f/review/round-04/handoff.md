# Handoff: B298, round 04

## Summary

Round 03 points D1 to D5 are done. D1 uses the short way from the navigator note: a path with a tab or a newline is refused.

## Changes

- D1: `src/loop/write_dirs.rs` (`resolve`): an entry whose real path has a tab or a newline is refused with `refused, the path has a tab or a newline`. It shows in `config --show` and stops role starts. `loop/README.md` lists it.
- D2: new test `loop_write_dirs_refused_entry_stops_session_start_and_calls_no_agent`.
- D3: `src/loop/navigate.rs`: the warning now says `no role starts for this project until "write" is fixed`. Test text changed.
- D4: new test `loop_write_dirs_show_in_audit_and_close_headers`.
- D5: new case in `loop_write_dirs_warn_about_the_git_directory_of_a_linked_worktree` (`git init --separate-git-dir`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `loop_write_dirs_refuse_a_path_with_a_tab_or_a_newline` (links to dirs named `a<TAB>b` and `c<NL>d`): `dev` refused with the reason, `config --show` lists the good dir and the refused entry, no agent call. Mutant (check removed): test FAILED. |
| D2 | `loop_write_dirs_refused_entry_stops_session_start_and_calls_no_agent`: `session start ID dev` and `design` give `blt-loop:` message and `Next: fix "write" ...`, `calls()` empty. Mutant (both `refuse` calls in session.rs replaced): test FAILED. |
| D3 | `loop_write_dirs_refused_entry_only_warns_the_navigator` asserts the new text. |
| D4 | `loop_write_dirs_show_in_audit_and_close_headers`: `audit ID` has `Extra: DIR (read)`, `close ID` has `Extra: DIR (write)`. Mutant `header(true)` in review_role.rs: FAILED. Mutant with the close.rs header line removed: FAILED. |
| D5 | Git warning test: a separate-git-dir repo gives no `Git warning`. Mutant (`common == own` removed): FAILED. |
| Gates | `cargo fmt --check` ok, `cargo clippy --all-targets -- -D warnings` clean, `cargo test` all pass (1103 passed, 1 ignored in the cli suite). |

## Contract notes

None.

## Checks run

Mutant command: `cargo test -q --test cli loop_write_dirs`; each mutant gave `1 failed`, the named test.

## Disputed

None. The round 02 navigator note was rejected by the lead; point 3 of the description is unchanged and D3 follows it.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b298
Branch: b298-let-a-project-give-its-roles-more-directories-to-write-to
Fingerprint: HEAD fa38d30e8fbeeacb4229839f18f33db5f24c458b diff 5b5f73bc9f61 untracked cfd11eaad4f3
Change: b2feac3eef77cde80ad2fcc277a1b01568b71485
Change base: fa38d30e8fbeeacb4229839f18f33db5f24c458b
Change tree: 0da019f630ddb3587ffaa51b22ef470d1ebced90
