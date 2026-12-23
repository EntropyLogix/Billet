# Handoff: B285, round 03

## Summary

D1 done. New cruise test: gate `changes needed`, no decision, lead runs 4 s. No product code change.

## Changes

- `tests/cli.rs:69048`: `loop_cruise_extra_auditor_never_starts_while_the_lead_runs_after_the_gate_changes_needed`. Env: `CRUISE_GATE_VERDICT_R01=changes needed`, `CRUISE_GATE_NO_DECISION=1`, `CRUISE_SLEEP=lead:4`. Waits for the gate line `changes needed, no decision` and the lead line; asserts no `audit-2` line in round 01 and no `already has the audit report`.

## Evidence

| Item | Evidence |
| --- | --- |
| D1 test passes 30 of 30 | 30 runs of `cargo test -q --test cli loop_cruise_extra_auditor_never_starts_while_the_lead_runs`: 30 `test result: ok`, 0 failed |
| Fails with M5 (`start_due_extras` calls `gate_ended` in place of `extras_may_start`) | same command: `panicked at tests/cli.rs:69066`, output has `Step: audit-2 B1, agent claude, round 01, started`; FAILED |
| Fails with M2 (`extras_may_start` returns `gate_ended` only) | same command: panicked at `tests/cli.rs:69066`, `Step: audit-2 ... started` and `no findings`; FAILED |
| Code restored after mutants | `git diff --stat -- src`: 33 insertions, 13 deletions, as before |

## Contract notes

none

## Checks run

- `cargo fmt`: clean.
- `cargo clippy -D warnings` (lib and `--all-targets`): no output.
- `cargo test -q`: all ok; cli 1023 passed, 1 ignored (ignored before too).

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b285
Branch: b285-start-the-extra-auditors-only-after-the-gate-auditor-has-ended
Fingerprint: HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff 76b325a87095 untracked e69de29bb2d1
Change: 256c5f414c2f95af6195b40054da82d6d0766025
Change base: 8fd4aff378390c62092afa0aaba31b2fad8c700c
Change tree: fa3c71863de2ae33f5a9096b0d93ff3f22a9c2f9
