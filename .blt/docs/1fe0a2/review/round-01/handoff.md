# Handoff: B97, round 01

## Summary

In grouped `blt list`, a `proposed` or `claimed` row that is not eligible for a reason other than its status ends with the reason in parentheses, as a `BLOCKED` row does. Groups, flat lists and JSON do not change.

## Changes

- `src/commands.rs` (grouped list): for `Proposed` and `Claimed` rows, copy the readiness, clear `status`, and when it is not ready add ` (reason_text)`. `review` and `open` rows are as before.
- `SPEC.md` (Grouped lists) and `README.md` (list text): say the new rule.
- `tests/cli.rs`: new test `grouped_list_shows_reasons_of_proposed_and_claimed_issues`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Proposed with open blocker ends with `(blocked by BN)` | new test, row `proposed blocked` asserted by exact line |
| Claimed with open blocker ends with `(blocked by BN)` | new test, row `claimed blocked` asserted by exact line |
| Closed blocker: no reason | new test, rows `proposed clear` and `claimed clear` asserted by exact line |
| Other reasons work the same (deferred) | new test, row `claimed deferred` ends with `(deferred until LATER)`; no row has `status proposed` or `status claimed` |
| Groups unchanged, `BLOCKED` group unchanged | new test: headers are `PROPOSED (2)`, `CLAIMED (3)`, `OPEN (1)`, `BLOCKED (1)`; row `open blocked` has its reason; `grouped_and_flat_lists` still passes |
| `--status` flat lists unchanged | new test: flat rows of proposed and claimed blocked issues do not end with `)` |
| JSON unchanged | new test: `readiness.blockers` of the proposed issue is the blocker |
| SPEC and README say the rule | diff of `SPEC.md` and `README.md` |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: pass
- `cargo clippy --all-targets -- -D warnings`: no output
- `cargo test --quiet`: 13 and 221 tests pass, 0 fail

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b97
Branch: b97-show-blockers-of-proposed-and-claimed-issues-in-blt-list
Fingerprint: HEAD 8d81bb8eeebd872788407caa0f75df98d5bbeb71 diff 184109010daa untracked e69de29bb2d1
