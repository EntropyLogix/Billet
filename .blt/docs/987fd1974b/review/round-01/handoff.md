# Handoff: B148, round 01

## Summary

blt-loop prints `Round kind: first round (...)` or `Round kind: later round` in the start output of the auditor and the lead. The first round is the first review round and the first one after each `blt reopen`. Role text and README say "the first round".

## Changes

- `loop/bin/loop`: `round_kind` (ROUNDS minus REOPEN_ROUNDS is 1), `Round kind:` line in `header`, called in the auditor and lead starts.
- `loop/roles/auditing.md`: "First round (`Round kind:` in the header)" in place of "Round 01".
- `loop/README.md`: defines the first round and the `Round kind:` line.
- `tests/cli.rs`: new test `loop_audit_names_the_first_round_of_each_run`; the pins of the old "Round 01" text in `loop_review_loop` follow the new text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 01 is a first round | `loop_audit_names_the_first_round_of_each_run`: round 01 lead and auditor print `Round: 01` then the first-round line, and not the later-round line |
| First round after `blt reopen` is a first round | same test: round 04 (after the first reopen) and round 06 (after the second) print the first-round line |
| A later round of the same run is not | same test: rounds 02, 03 and 05 print `Round kind: later round` |
| Start output tells the kind; role text counts no rounds | `loop/roles/auditing.md` says "First round (`Round kind:` in the header)"; `loop_review_loop` pins the new text for the auditor and the lead |
| `auditing.md` and README say "the first round" | `git diff loop/roles/auditing.md loop/README.md` in the worktree |
| Mutant: kind uses only `ROUNDS -eq 1` | the new test fails (`test result: FAILED`); restored after |

## Contract notes

## Checks run

- `cargo fmt`; `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test`: 402 passed in `tests/cli.rs`, 13 in the unit tests, 0 failed.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b148
Branch: b148-give-the-full-first-round-audit-to-the-first-round-after-a-reopen
Fingerprint: HEAD 7eafcc14c668667db552becaac0533f6d9c4fea1 diff f0da23dba4f8 untracked e69de29bb2d1
