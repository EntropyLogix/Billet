# Decision: B173, round 01

Verdict: changes needed

Answer: the navigator, for Adam (asleep), agreed with the lead's advice: fix lead-1 and lead-2. No contract text changes.

## Changes

- lead-1 (P2): `src/loop/navigate/save.rs`, `find_claude` and `find_codex`. When the agent gives a session ID and no transcript matches it, return none, so `save` refuses with "the current session transcript was not found." and a `Next:` line. Keep the guess (only file, folder match, newest) only when no ID is given. Proof: a test for Claude Code and for Codex: ID set, one other transcript present, `save` refused, nothing saved.
- lead-2 (P3): `save_state`. When no exchange was read from the transcript, refuse with a message and a `Next:` line, and save nothing. Proof: a test with an empty transcript for Claude Code: refused, `load` lists no saved text.

## Rejected points

None.

## Contract points changed

None.
