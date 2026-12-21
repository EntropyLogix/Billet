# Archive: B223

## Work

Added three developer rules to `loop/roles/dev.md`:
- For a fault fix, show in the handoff that the new test fails without the fix (command and failure, or why no test is possible).
- Before fixing a finding, reproduce it on the code; if it is false or against the contract, make no code change and list it under `Disputed` with proof.
- When an earlier-round fix did not work, name the cause with proof before changing code, and propose a simpler approach if the approach is the cause.

Updated `tests/cli.rs` to assert the three rules and raise the dev prompt word limit from 480 to 600 (573 words). Updated `tests/snapshots/loop/dev/checkout/expected.json` and `tests/snapshots/loop/dev/worktree/expected.json`.

## Decisions

None.

## Rejected points

None.

## Commits

6ed9ccf Make the developer prove a finding and its cause before a fix

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/5db66ace87/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/5db66ace87/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/5db66ace87/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/5db66ace87/sessions.jsonl'
