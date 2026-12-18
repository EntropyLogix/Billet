# Audit: B196, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (HEAD 8e794c4b67d57ebc4c2d01cc761b067083445643 diff 8346e0f00e41 untracked e69de29bb2d1).

## Findings

### lead-1 (P1) Report counts a different Pi session at a reused path

- Kind: normal use
- Where: `src/loop/report.rs:348-359,938-950`; `src/loop/report/transcript.rs:468-490,598-612`.
- Problem: The supervisor row has both an ID and a file path. `report` accepts the file at that path without checking the ID in its Pi header. If that path is used for a new session, `report` counts the new session as part of the old run. Pi supports a fixed path with `--session PATH`; Pi 1.10.0 `dist/core/session-manager.js:687-725` creates a new ID at that same path when the old file has been removed.
- Reproduce: In a local repo, record supervisor ID `sup` with path `custom.jsonl`, and give its run a finished role. Put input `42` in the explicit file with header ID `sup`, and input `7` in the session search file for `sup`. Add a second Pi supervisor session, `other`, with input `13` in its search file. With timestamps inside the run window, `blt-loop report B1` shows combined input `55`. Replace `custom.jsonl` with a Pi file with header ID `replacement` and input `99` in the same window. `report` now shows `112`. Removing that file makes it show `20`.
- Expected: Use a recorded file only for its matching Pi session. With a different ID in the file, keep the search for the recorded ID. The report should show `20` whether the replacement is present or not.

## Verified claims

- Report 2 was complete and had no findings. Its checks cover the matching file and a missing file, not a path used for another session. No contract note IDs were listed; the handoff says `None`.
- Round 05 D1: `src/loop/work.rs:147-170` records the Pi ID and non-empty file path. `src/loop/report.rs:330-359,938-950` takes the last non-empty path in the supervisor group and passes it only to the supervisor lookup. `src/loop/report/transcript.rs:598-628` prefers the given file and keeps the search if it cannot read it. The parser treats any JSON object as enough to use the file; it does not check the session ID. The matching-session requirement is not met in lead-1.
- `cargo test --locked --quiet loop_report_reads_pi` passed all four tests. `tests/cli.rs:36751,36787-36811` checks the saved path, all four counts (`42, 4, 5, 6`) with no Pi session variables in the report shell, and input `7` after removal. The other three tests check session setting lookup, project and environment order, and a UTF-8 BOM. The local probe also checked two separate IDs and fallback when a recorded path is a directory.
- `cargo test --locked --quiet loop_sessions_run_pi`, `cargo test --locked --quiet loop_pi_agent_dir`, and `cargo test --locked --quiet --test loop_prompts` passed. `tests/cli.rs:18529-18712` checks Pi start, resume, counts, and retry. The install tests check home and relative Pi skill paths. `README.md:707-719` names Pi and gives its skill call.
- README gates passed: `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet`. `git diff --check` and `sh -n loop/install.sh` passed.
- Mutant in a scratch copy: ignore the recorded path when a supervisor has a run window. The new test caught it at `tests/cli.rs:36787`: all four counts became `n/a`. The wrong-ID and directory cases were checked by a probe and need no mutant. No other behavior test changed in this round.

## Not verified

- No live Pi model call or Windows run. The issue records a prior live Pi trial; the audit used local files and tests.
