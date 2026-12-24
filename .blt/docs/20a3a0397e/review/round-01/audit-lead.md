# Audit lead: B294, round 01

Code: matches the handoff (HEAD dae8306, diff f6e974b32aa9).
Reports used: lead only (no other auditor).
Contract notes: handoff says `None`; the issue has no `Contract notes:` ID. Nothing missing.

## Findings

### lead-2 (P3, normal use): the "agent has a session limit" condition has no test
- Place: `src/loop/cruise.rs` `agent_wait_reasons`, line `if agent.is_empty() || limits.limit(&agent).is_none()`.
- The handoff names this as a counting condition. No test breaks if it is dropped.
- Reproduce: in a copy, change the line to `if agent.is_empty()`; run `cargo test --locked --test cli loop_cruise_wait`: 30 passed.
- Expected: a test where a `waiting-agent-ROLE-NN=AGENT` line exists, the agent has no `sessions` limit, and `cruise --wait` gives no agent reason.

(lead-1 is not used; numbering starts at the first confirmed finding.)

## Verified claims

- Gates: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet`: 14 + 164 + 1080 (1 ignored) + 23 passed, 0 failed.
- New CLI tests at `tests/cli.rs:87888`, `:87921`, `:87955` read and run in the full suite; they assert `Reason:` first line and no `Stop: `.
- No stop written: read `return_reasons`/`wait_return`: reasons only, no write to stops.

Edge cases:
- files missing/unreadable/empty (sessions path is a file): checked by a test (`tests/cli.rs:87888`, uncountable).
- tool failing in the middle of a change: not used here, because the change only reads state.
- parallel work: not used here, because the scan reads other issues' state read-only; the race is under "Not verified".
- repository (submodules, renames, long history): not used here, because the code reads only loop state dirs, not the repository.
- system (OS, git, long paths, case): not used here, because it uses `read_dir` and file names the loop already used.
- run started again or stopped: not checked by a probe; see "Not verified".

Mutants (in a temp copy, deleted copy left, see below):
- `scan.matching > 0` -> `scan.count > 0` in `agent_sessions`: killed by `agent_sessions_marks_unknown_agent_sessions_uncountable`.
- drop the session-limit condition in `agent_wait_reasons`: survived (lead-2).
- Points about text and docs: no mutants needed.

## Not verified
- Re-entry: `wait_for_reason` checks agent reasons at round 1, so a navigator that starts `--wait` again while the condition lasts gets the same reason at once. Would be confirmed by a CLI run that calls `cruise --wait` twice on a stuck wait and times both. Then the docs line "stop the issue if it cannot move" is the only way out.
- Race: when the busy session ends and the engine has not yet started the waiting role, the wait may return `no running session` once, though nothing is wrong. Would be confirmed by a run with a short session.
- Leftover: `/tmp/tmp.Ax7t9UVinr/mut` (my mutant copy) could not be deleted (the safety check refused `rm -rf`). A person may delete it.

## Verdict

changes needed
