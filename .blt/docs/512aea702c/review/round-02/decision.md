# Decision: B257, round 02 (lead)

## Verdict

accepted

## Changes

- D1, contract shared default: the named 540-second constant remains in
  `src/loop/engine.rs:17` and all three wait paths use it. The source read,
  `rg` probe and full tests prove this is done.
- D2, contract environment controls: `README.md:758-761` documents both
  environment variables, their scopes and their 540-second default. The
  README read proves this is done.
- D3, contract unchanged behavior and gates: the fallback helpers retain
  the previous parsing and override behavior. The formatter, Clippy, full
  tests and diff check passed.
- R1, the person's round-01 decision: focused default tests were added for
  cruise waits, close waits and an omitted session timeout. The 541 mutant
  fails all three tests, so `lead-1` is resolved.

## Rejected points

None.

## Findings requiring change

None.
