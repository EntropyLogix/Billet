# Decision: B187, round 01

Verdict: changes needed (rework).

The person's answers (via the navigator): take the lead's advice on lead-1 and lead-2. No contract point changed.

## Changes

- lead-1 (P2): `src/hold.rs` `acquire` keeps the stop on a left-behind hold. Add a test in `tests/cli.rs` that calls `hold::acquire` on a hold file with `pid: 999999999` and expects `a number hold is left behind: <command> since <started> (process 999999999)`, and that the hold file stays. Add one line to `loop/README.md` (hold paragraph, near line 556): sync, receive and contribute stop on a left-behind hold, with the same message. Proof: the new test passes; a mutant that ignores the left-behind case fails it; gates pass.

## Rejected points

- lead-2 (P3): accepted, no code change. Noted in the issue: hold needs a file system with hard links.
