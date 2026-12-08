# Handoff: B102, round 01

## Summary

The refusals of `session start` that a supervisor can meet now end with `Next: $(next_step)`: the same function that gives the `Next:` line of `blt-loop status`. The role is still not started again.

## Changes

- `loop/bin/loop`, `session_start`: `a session of KEY in round NN of ID already exists; ...` and `REPORT already exists; blt-loop does not start a second auditor N.` end with `Next: $(next_step)`.
- `loop/bin/loop`, `role_checks` (used by `session start` and `session one`): `unknown role "ROLE"; ...` and `the run of ID has no extra auditor N: ...` end with `Next: $(next_step)`.
- `loop/bin/loop`, `session_one`: the same second auditor refusal gets the same `Next:` line, so the message is the same in both commands.
- `tests/cli.rs`: new helpers `Supervised::status_next` (the `Next:` line of `blt-loop status ID`) and `Supervised::refused_next` (the refusal is exactly `blt-loop: MESSAGE\n` + that line). Existing tests of these refusals use them.

`status` prints `next_step` through `status_next`, the same function (`loop/bin/loop:319`). It prints no line only for `none`, and `next_step` does not give `none` for open, claimed or review, the only states where these refusals happen (the role checks refuse other states before them).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Session-exists refusal has a `Next:` line equal to the status, contract audit case | `loop_session_starts_the_contract_auditor`: the `exists` closure (tests/cli.rs:12845) checks the whole stderr is the refusal plus the status `Next:` line, for every refused role; at tests/cli.rs:12964 a designer refusal gives `Next: blt-loop audit ID (the contract auditor continues)` |
| Same refusal, developer case | `loop_session_starts_a_failed_role_again` tests/cli.rs:11989 and `loop_session_does_not_start_a_gone_role_again` tests/cli.rs:12599: `Next: blt-loop dev ID` |
| Second auditor refusal has a `Next:` line equal to the status | `session start`: tests/cli.rs:12031, `Next: blt-loop audit ID (the lead; reports: 2)`; `session one`: tests/cli.rs:12410, 12535 |
| Other refusals of `session start` checked | unknown role: tests/cli.rs:11997; no extra auditor N: tests/cli.rs:12415, 12420, 12540. Refusals that already had a `Next:` line are not changed. Not changed, no `Next:` line: usage errors before the issue is loaded (the usage line is the fix), `cannot make a temporary directory` (machine problem), the `contract_gate` branch for an unknown status (`next_step` gives none). `could not prepare the developer session` shows the output of `dev`, which has its own `Next:` line |
| `session wait` checked | its only refusals are usage errors; no change |
| Role still not started again | `refused_next` asserts exit code 2 and empty stdout (`loop_checked_refused`); `loop_session_starts_a_failed_role_again` still asserts 2 dev sessions in sessions.jsonl |
| Architect again | tests/cli.rs:23069, with `refused_next` |

## Contract notes

## Checks run

- `cargo fmt --check`: no output.
- `cargo clippy -q --all-targets -- -D warnings`: no output.
- `cargo test -q`: 292 passed, 1 failed: `loop_receive_stops_for_contract_problems`, case `case-alias`. It fails the same way on `main` b3037fb (run in a temporary worktree): on the case-insensitive file system of macOS `.BLT/open` is `.blt/open`, so receive says `more than one issue key`. Not from this change; recorded as B114 (proposed).
- `cargo test -q --test cli loop_session`: 10 passed.

## Disputed

- "Tests cover both refusals ... in a case where the status gives the contract audit and in a case where it gives the developer": the second auditor refusal happens only in review, where the status never gives the contract audit or the developer. Its tests cover the review case (the lead). The session-exists refusal covers both named cases.

## Unrelated problems recorded

- B114: make the case-alias receive test pass on a case-insensitive file system.

Worktree: /Users/adam/Source/Billet-b102
Branch: b102-give-a-next-line-when-blt-loop-refuses-to-start-a-role-again
Fingerprint: HEAD b3037fb83e383b0ef195aea678e97f97fc7f702d diff 3e69db70005f untracked e69de29bb2d1
Change: ec31d9a8604da12c6296b8a636115caf71cf4612
