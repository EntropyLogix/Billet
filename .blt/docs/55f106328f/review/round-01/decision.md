# Decision: B298, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Refuse invalid write directories before the navigator role header

- Change: make the navigator start path call the shared write-directory refusal before it prints `Role: navigator`.
- Where: `src/loop/navigate.rs`, in the project-specific navigator start path.
- Done when: a refused global `write` entry stops `blt-loop navigate` with a `blt-loop:` message naming the entry and a `Next:` line, and a regression test covers the navigator command.

### D2 (P2) Keep `Write dirs:` visible in invalid global configuration output

- Change: print the shared `Write dirs:` lines in `config --show` before returning through the invalid-settings path, while retaining the loop-file problem lines.
- Where: `src/loop/config.rs`, `settings_block`.
- Done when: `blt-loop config --show` with `{"write":[]}` prints `Write dirs: none (not set)` and `write: not a JSON object`, and valid and refused entries retain their current output.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other scope or contract point was rejected. |

## Decided by the person

None.

## Sources

- `.blt/docs/55f106328f/architecture.md`
- `.blt/docs/55f106328f/review/round-01/handoff.md`
- `blt show B298`
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
