# Decision: B129, round 40

## Verdict

changes needed

## Changes

### D1 (P2) Fix the state-directory path boundary

- Contract point: Stage 12 workspace safety and no new behavior.
- Place: `src/loop/receive/preflight.rs:1281-1283`.
- Change: Replace the lexical `starts_with(&self.main)` test with a component-aware check equivalent to the v1.5.0 `case "$rw_real/" in "$RECEIVE_MAIN"/*)` logic, while retaining the equality check.
- Proof required: A test with checkout `/work/repo` and state path `/work/repo-state` must proceed past the safety check, while a path inside `/work/repo` must still refuse. Rerun all Stage 12 goldens and gates.

## Rejected points

None.

## Scope advice

No contract text needs changing. The stage remains Stage 12 and its Rust receive architecture is coherent after this portability fix.

## Person decisions

None recorded in this round.
