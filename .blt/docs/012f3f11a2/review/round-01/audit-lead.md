# Audit lead: B171, round 01

Code: matches the handoff (HEAD 4f99d41, diff 0e73ff649610). Other reports: none.
Contract notes: the handoff has "None"; the issue has no `Contract notes:` IDs.

## Findings

### lead-1 (P3, normal use) no test for resume without a session id
Place: `src/loop/session.rs` `session_answer`, `needs_sid` list.
Mutant: remove `"opencode"` from `matches!(agent, "codex" | "agy" | "opencode")`. All 3 opencode tests still pass.
Expected: a test that `session answer` on an opencode session with no `sessionID` in its log is refused, as for codex and agy.

### lead-2 (P3, normal use) no test for the opencode skill lookup order
Place: `src/loop/config.rs` `skill_file`, arm `"opencode"` (own path, then `~/.claude`, then `~/.agents`).
Mutant: return the `~/.claude` path where `own` is returned at the end. The opencode tests pass.
Expected: a test for the order and the fallback.

### lead-3 (P3, normal use) a log whose first `{` line is not JSON gives no tokens
Place: `src/loop/report/transcript.rs` `tokens_from`, opencode branch (checks only the first `{` line).
Read, not run. Expected: `report` counts the valid `step_finish` lines. See Not verified.

## Verified claims

- Tests `opencode`, `loop_install`: ran, pass. `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `git diff --check`: all exit 0.
- Mutants (copy of the repo in tmp, deleted after). Caught: effort `#` separator, `--session` flag, `sessionID` key, reasoning tokens in output, cache write cell, probe agent list, installer shared-skill test (both directions), profile agent list.
  - Not caught: lead-1, lead-2. `"step_finish"` alias dropped: not caught; `step-finish` is the real name in opencode JSON, so the other name is a spare (no finding).
- Probes, first-round cases:
  - missing/empty/not made by the tool: log missing, empty or non-JSON gives `None` (cell `-`) by reading `tokens_from`; not run (see lead-3).
  - failing in the middle: not used here, because the session log is append-only and the code writes no state of its own beyond `sid` via `set_value`, which the other agents already use.
  - parallel work, submodules, renames, long histories: not used here, because the change adds no git or main-branch access.
  - system (case, long paths): not used here; paths use the same helpers as claude/codex/agy.
  - run again or stopped: the resume path is tested in `loop_sessions_run_opencode` (two parts, one session row, tokens summed).
- Contract points: profile agent (test + mutant), start/wait/fail (test + mutants), probe (test + mutant), report tokens (test + mutants), installer (tests + mutants). README text: not mutated (text).

## Not verified

- lead-3: confirm by a log with a non-JSON line starting with `{` before valid lines, then `blt-loop report`.
- Behavior with the real `opencode` binary: only the shim was used; JSON field names follow the shim and the code's alternatives.
