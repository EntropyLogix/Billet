# Audit: B196, round 07 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `8e794c4b67d57ebc4c2d01cc761b067083445643`, diff `6b55d08f74e6`, untracked `e69de29bb2d1`. I read the diff from its base in `/config/workspace/Billet-b196`. No contract notes were listed.

## Findings

### lead-1 (P1) The Pi session search counts the file the header check rejected

- Kind: forced failure
- Where: `src/loop/report/transcript.rs:426-433,617-638`.
- Problem: If the recorded file is in a session directory that `report` searches, the search can read it again after the recorded-file check rejects it. The search checks the file name but not the header ID. It adds the other session's counts to the right counts.
- Reproduce: In a scratch copy, run `loop_report_reads_pi_supervisor_tokens_from_recorded_session_file` after moving its recorded `2026-12-05T10-00-01-000Z_sup.jsonl` into `home/.pi/agent/sessions/` and moving its good search file one level down into `home/.pi/agent/sessions/--p--/`. Keep the header and count changes from the test. The report after the replacement shows `106, 106, 106, 106` instead of `7, 8, 9, 10`.
- Expected: For a Pi supervisor, take counts only from files with the recorded header ID, even during search. Show `7, 8, 9, 10` in this case. If no matching file can be read, show no counts rather than counts from a different session.

## Verified claims

- Round 06 D1 works when the recorded file is outside the search path. `cargo test --locked --quiet loop_report_reads_pi` passed all four tests. The test in `tests/cli.rs:36729-36848` shows `42, 4, 5, 6` for the matching recorded file, then `7, 8, 9, 10` both after replacement and after removal. A scratch probe put a directory at the removed path to force the read to fail; the report still showed the search counts. A second probe put the rejected file in the search path and found lead-1.
- Mutant in a scratch copy: accept any nonempty header ID in the recorded file. The unchanged report test caught it: the second check got `99, 98, 97, 96`, not `7, 8, 9, 10`. No separate mutant for the search path or the read failure; the probes checked those cases. The scratch copy was removed and the worktree status did not change.
- `cargo test --locked --quiet loop_sessions_run_pi` passed. It checks Pi start and resume, the role's four token counts from an event log with no session header (`tests/cli.rs:18529-18645`), and failed-role handling. The round did not change the role test, so no mutant was needed for that point. `cargo test --locked --quiet loop_pi_agent_dir` passed both tests.
- `README.md:709-722` names Pi. `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `git diff --check`, and `sh -n loop/install.sh` passed. Each full test suite passed 912 tests with one ignored.

## Not verified

No live Pi model run. The contract accepts the person's Pi 1.10.0 trial; the role test uses a stand-in for Pi.
