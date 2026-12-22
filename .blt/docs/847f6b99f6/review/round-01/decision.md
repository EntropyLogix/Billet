# Decision: B259, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Built `blt` for the `blt-loop` runs in `loop_install_and_uninstall`

- Change: the commands at `tests/cli.rs:37949` (`skill.join("bin/loop")`, 6 skills) and `tests/cli.rs:38076` (`other.join("blt-loop") flow`) run with a `PATH` that has the built `blt` first, so `blt-loop` does not use the `blt` on the outer `PATH`. Check the full suite for more cases with the same probe, not only by reading. From lead-1.
- Where: `tests/cli.rs`, `loop_install_and_uninstall` (`tests/cli.rs:37845`).
- Done when: with a fake `blt` first on the outer `PATH` (prints `blt 1.5.2` for `--version` and logs each call), `cargo test --locked --quiet` passes and the fake logs no call; the handoff gives this probe and its result; the README gates pass on Linux.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None. No contract point changed; D1 is inside the contract ("any other test that runs `blt` or `blt-loop`").

## Sources

- `.blt/docs/847f6b99f6/review/round-01/handoff.md`
- `.blt/docs/847f6b99f6/review/round-01/audit-lead.md` (lead-1: D1)
- No other auditor reports (navigator: lead only).
