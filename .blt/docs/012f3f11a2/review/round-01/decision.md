# Decision: B171, round 01

Verdict: rework

Answer: the navigator agreed with the lead's advice for the person (who is asleep). No contract point changed.

## Changes

- lead-1 — `src/loop/session.rs`, `session_answer`, `needs_sid`. Add a test: `session answer` on an opencode session with no `sessionID` in its log is refused, as for codex and agy. Proof: the test fails when `"opencode"` is removed from `needs_sid`.
- lead-2 — `src/loop/config.rs`, `skill_file`, arm `"opencode"`. Add a test for the order: own path, then `~/.claude`, then `~/.agents`, then own path as fallback. Proof: the test fails when the fallback or the order changes.
- lead-3 — `src/loop/report/transcript.rs`, `tokens_from`, opencode branch. Count valid `step_finish` lines when the first `{` line is not JSON. Add a test with a non-JSON `{` line before valid lines. Proof: `report` shows the tokens of the valid lines.

## Rejected

None. The `"step_finish"` alias mutant was not a finding: `step-finish` is the real name.
