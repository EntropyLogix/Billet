# Decision: B25, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Assert ready priority values

- Change: Add coverage for the numeric priority in text rows from `ready`, using issues with varied priorities.
- Where: `tests/cli.rs` near `list_sort_by_creation_date`.
- Done when: The test asserts each ready row's exact `P0`–`P4` value and fails against a renderer mutant that substitutes a constant priority. The full formatting, clippy, and test gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other findings were raised. |

## Decided by the person

None. No point required a contract or scope decision.

## Sources

- `blt show B25`
- `.blt/docs/5a58f5/review/round-01/handoff.md`
- `src/commands.rs`
- `tests/cli.rs`
- `README.md`
- `SPEC.md`
