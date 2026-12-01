# Handoff: B38, round 06

## Summary

Implemented the round-05 decision: the B38 code is in its own worktree and branch, and the contract rules that were not tested now have tests.

## Changes

- D1: The B38 code moved to `/config/workspace/Billet-b38`, branch `b38-let-crew-roles-act-on-contract-decisions`, fast-forwarded to `main` 3e0a77f. Its old uncommitted changes were dropped (a copy is in `/config/workspace/Billet/tmp/b38-move/old-b38-worktree.patch`). The main checkout has no changes in `crew/` or `tests/`; `.blt/` there was not touched. No commit.
- D2: `tests/cli.rs` checks "Without yes, do not update; record the decision in the handoff" in the dev prompt and "Without yes, do not update; keep the decision in" in the lead prompt.
- D3: `tests/cli.rs` checks that the architect or designer first steps end with "`blt-crew status ID`, then stop."
- D4: The README checks have the two sentences of contract points 5 and 6.
- D5: The dev prompt check has the common rule "Approving, revising, closing, reopening and releasing are for people; your role names the only exceptions."
- Round-05 evidence for item 2 is now in this table with the real lines.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `git worktree list`: `/config/workspace/Billet-b38 3e0a77f [b38-let-crew-roles-act-on-contract-decisions]`. `git diff main --stat` in Billet-b38: `crew/README.md`, `crew/bin/crew`, `crew/roles/common.md`, `crew/roles/dev.md`, `tests/cli.rs` only. `git -C /config/workspace/Billet diff HEAD --stat -- crew tests`: empty. `blt-crew dev B38` run in Billet-b38 recorded the worktree and branch below. |
| D2 | `tests/cli.rs:7614` (dev), `tests/cli.rs:7868` (lead). Mutants: deleting `crew/roles/dev.md:20` fails `cargo test --test cli crew`; deleting `crew/roles/lead.md:20` fails it. |
| D3 | `tests/cli.rs:7635`. Mutant "`{{CREW}} status {{ID}}`, then stop. If" to "`{{CREW}} status {{ID}}`. If" in `crew/roles/dev.md` fails `cargo test --test cli crew`. |
| D4 | `tests/cli.rs:7351`, `tests/cli.rs:7352`. Mutants deleting either sentence part from `crew/README.md` each fail `cargo test --test cli crew`. |
| D5 | `tests/cli.rs:7615`. Mutant "people; your role names the only exceptions." to "people." in `crew/roles/common.md` fails `cargo test --test cli crew`. |

## Checks run

All in /config/workspace/Billet-b38:

- `cargo fmt --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `cargo test --all-targets --all-features` passed: 123 + 11 tests, 0 failures.
- `git diff --check` passed.
- The six mutants above each failed `cargo test --test cli crew`; every file was restored after its mutant.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b38
Branch: b38-let-crew-roles-act-on-contract-decisions
Fingerprint: HEAD 3e0a77f947fc6c83727359aac275410a0dc51d2c diff 860a62c9e93c untracked e69de29bb2d1
