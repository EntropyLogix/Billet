# Audit lead: B137, round 02

Code: matches the handoff (HEAD b40e8b5, diff 8e23b0555cfa, untracked ba4dcd8ef96c). Product code is unchanged from round 01; only `tests/cli.rs` changed.

## Previous decision

- D1 (P2): done. `tests/cli.rs:18240` `loop_status_does_not_list_a_running_session_with_a_question` exists. Mutant (copy): `session_running(&dir) ||` removed from `src/loop/session_state.rs:549`; the test failed (left has the B1 line, right is "No loop waits for the person.").
- D2 (P3): done. `loop_status_lists_the_loops_that_wait_for_the_person` uses B2 and B10, and a waiting session of another root. Mutant (copy): sort by text id; the test failed with B10 before B2.

## Verified claims

- `cargo test --locked --test cli loop_status_`: 7 passed. `loop_session_wait_signals`: passed.
- `cargo fmt --all -- --check`: passed. `cargo clippy --locked --all-targets -- -D warnings`: no output, passed.
- I did not re-run the full suite or the 1.89 toolchain; I rely on the handoff for those.
- Mutants: running-session (caught), sort order (caught). Root scope: my mutant (`hash.is_empty() || true`) broke the test with a different failure ("No loop waits..."), so I did not reproduce the handoff's exact "scan all roots" mutant. The test asserts the main root's status lacks the other root's line. Low risk.
- Contract notes: none claimed, none missing.

## Findings

None.

## Not verified

- Exact root-scope mutant of the handoff; full suite and Rust 1.89 run.
