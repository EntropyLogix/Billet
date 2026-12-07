# Audit: B120, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `07127288a032adc3f8a16a1197ef93b6528d9571`,
diff `5db8ef101b98`, untracked `e69de29bb2d1`.

## Findings

None.

## Verified claims

- `loop/bin/loop:3699-3704,5231-5238,4348-4361`: Git gives the origin
  tip and merge base. Receive rebases onto that tip, not `base.sha`.
  `loop_receive_repairs_and_comments` passed. `tests/cli.rs:26346-26361`
  puts an older `base.sha` in the fake PR and checks exit 0;
  `:26400-26404` checks that the new tip is an ancestor of the pushed
  head. With the old script, the test failed with `is not the tip of main
  on origin`. Mutant M1 used the PR SHA as the rebase target. The same
  test caught it with `the rebase did not put the candidate on main`.
  Both runs used a temp copy.
- `tests/cli.rs:26370-26392` checks that audit acceptance, push, CI
  approval and merge run in order. The CI query and merge use the pushed
  head. M1 also stopped this path before any of these steps. No separate
  mutant for these unchanged checks.
- `loop/bin/loop:3720-3733,3781-3806,3820-3823` still checks the target
  repo and branch. Later reads compare the origin tip and the PR base
  with their own start values. A probe ran these functions with a local
  Git origin and fake PR data. A steady, older PR SHA passed. A wrong
  repo or branch, a change of branch, repo ID or PR SHA, and a move on
  origin with the PR SHA still old each stopped the run. No mutant for
  these probed checks.
- The base checks still run before push (`loop/bin/loop:5278-5287`),
  CI approval (`:4934-4937`) and merge (`:5299-5301`).
  `loop_receive_ci_and_merge_gates` passed. Its checks at
  `tests/cli.rs:26770-26798` show that a move on origin stops approval
  or merge. This test did not change.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`
  and `cargo clippy --locked --all-targets --quiet -- -D warnings`
  passed. `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and 304 CLI
  tests. No mutant for the gates.
- `blt show B120` and the audit header listed no contract notes.

## Not verified

No live GitHub call. The contract asks for a test with fake `gh`.
