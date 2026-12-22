# Handoff: B251, round 01

## Summary

Accept now works on a round whose decision is `changes needed`, from the
`changes needed` stop or from `blt-loop accept ID`. It writes the reason and
the changes not done in the decision, ends the dev claim, and lets the closer
go on. The stop lists the accept command next to `rework` and `stop`.

## Changes

- `src/loop/accept.rs`: allow a claimed issue with a last-round `changes needed`
  decision; rewrite the decision verdict to `accepted`; add the reason and the
  list of changes not done under `Decided by the person` or
  `Decided by the navigator`; set the issue status to `review`; clear a
  `changes needed` stop after a saved acceptance.
- `src/loop/engine.rs`: add `blt-loop accept ID --reason TEXT` to the commands
  of a `changes needed` stop.
- `src/store/review_write.rs`: allow the acceptance journal to move an issue
  from `claimed` to `review` and replace the existing `decision.md` during
  recovery.
- `loop/README.md`, `loop/SKILL.md`, flow snapshot: describe accept on a
  `changes needed` round and the new stop option.
- `tests/cli.rs`: add stop and command tests for accept on a `changes needed`
  round and keep the no-review-round refusal covered.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| The `changes needed` stop offers `accept` | `tests/cli.rs:14471` (`loop_cruise_accepts_a_changes_needed_stop`) checks the stop block lists `blt-loop accept B1 --reason TEXT` with `rework` and `stop`; `tests/cli.rs:14356` checks the existing cruise stop flow. |
| Accept from the stop, by the navigator, writes reason and changes not done, ends the claim, goes to closer | `tests/cli.rs:14471` runs `accept ... --by navigator` from the cruise stop, checks `status` is `review`, decision verdict `accepted`, reason text, `Changes not done` with `D1 (P1) Fix the check` and `D2 (P2) Add a test`, then the closer closes the issue (`Step: closer ... closed`). |
| `blt-loop accept ID` works on a `changes needed` round outside cruise | `tests/cli.rs:58755` (`loop_accept_changes_needed_round_without_cruise`) writes a `changes needed` decision with D1/D2, runs `blt rework` so the issue is `claimed`, runs `accept`, checks `review`, the reason and both changes not done in `decision.md`, status `Next: blt-loop close B1`, and runs the closer to closed. |
| Refusal stays for an issue with no review round | `tests/cli.rs:58755` claims an issue with no review round and checks `B2 is claimed: there is no review round to accept.`; `tests/cli.rs:58286` (`loop_accept_refusals_leave_files_unchanged`) checks the open issue refusal unchanged. |
| Full test suite passes | `cargo test --locked --quiet`: 14, 80, 890 (1 ignored), 23 and other targets passed, 0 failed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked --quiet` passed (all targets; 0 failed).
- `blt-loop fingerprint` in the worktree passed with no untracked warnings.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b251
Branch: b251-let-accept-answer-a-changes-needed-stop
Fingerprint: HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff 08f537884df8 untracked e69de29bb2d1
