# Audit: B137, round 01 (lead)

## Verdict

changes needed (one P2)

## Code state

Matches the handoff (HEAD b40e8b5, diff 484e02ac6324, untracked ba4dcd8ef96c). The branch is behind main; I read the diff against the merge base b40e8b5.

## Findings

### lead-1 (P2) No test for the "not running" condition of the waiting list

- Kind: normal use
- Where: src/loop/session_state.rs, `waiting_questions` (`if session_running(&dir) || !question_pending(root, &dir)`)
- Problem: the contract says the list holds loops that wait for the person. The code skips a session that still runs. No test covers this: a mutant that drops `session_running(&dir) ||` passes `loop_status_lists_the_loops_that_wait_for_the_person`.
- Reproduce: in a copy, remove `session_running(&dir) ||`, run `cargo test --locked --test cli loop_status_lists`. Result: 1 passed.
- Expected: a test with a running session that has an unanswered question; `blt-loop status` must not list it. The same mutant must then fail.

### lead-2 (P3) The test for the list does not show the root scope or the sort order by number

- Kind: normal use
- Where: tests/cli.rs:18161
- Problem: `waiting_questions` keeps only sessions of the current root and sorts IDs by number (`id_order`). The test uses two issues in order (e.g. B1, B2), so a wrong sort or a missing root scope is not caught. Not mutated, so this is a doubt: see "Not verified".
- Expected: optional test with IDs such as B2 and B10 (B2 first) and a session of another root that is not listed.

## Verified claims

- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` all pass (14, 60, 630 + 1 ignored, 23).
- Contract note IDs: handoff says `None`; nothing missing.
- Signal on `session wait` (mutant, copy in tmp): drop the `signal::question` call: `loop_session_wait_signals_a_question` fails (tests/cli.rs:18248). Drop the bell write: fails at the same test. Caught.
- Waiting list (mutant): drop the `session_running` condition: NOT caught (lead-1).
- Docs/usage: text.rs usage, snapshots and README/SKILL updated; gates pass with the snapshots.
- Round-1 cases: files (missing question file → `question_pending` false, read in code; no empty-list crash, tested for no state dir); failure in the middle (the signal runs after stdout flush and reported-mark write; a failing notifier is ignored by `let _`, read in code); parallel loops (list reads the state of all sessions of the root; read in code); another OS (macOS path `osascript` compiled only on macOS; not run here); started again (the `reported` mark makes a second `session wait` silent: `session_report` returns None; read in code). Not probed: another OS, case-blind file system, long paths, submodules: not used here, because the change reads state files only and builds no new paths.

## Not verified

- macOS notification (`osascript`, `applescript_quote`): no macOS here; the unit test and the CLI test run only there.
- lead-2: sort by number and root scope; a mutant on `id_order` or on the root hash would confirm.
- Designer was not run (handoff "Disputed"); wording of list lines and notification is the developer's assumption.
