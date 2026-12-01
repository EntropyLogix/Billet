# Audit: B35, round 01 (lead)

## Verdict

changes needed

## Code state

The fingerprint matches the handoff. The audited worktree is
`/config/workspace/Billet-b35` at the recorded code state.

## Findings

### lead-1 (P2) A completed role can be started twice in one round

- Where: `/config/workspace/Billet-b35/crew/bin/crew:1747-1751`, `session start`
- Problem: the duplicate check only refuses a session while its process is
  running. After a session ends, another session with the same role, round,
  and auditor number is allowed. The contract requires a second start of the
  same role and round to be refused.
- Reproduce: in a temporary Git project with a fake `claude` that exits 0,
  run `blt-crew work B1`, then `blt-crew session start B1 dev`, wait for
  `01-dev: ended, exit code 0`, and run `blt-crew session start B1 dev` again.
  The second command starts another `01-dev` session and creates
  `questions/02-dev.md`.
- Expected: the second command refuses with the existing-session message and
  starts no new session or question file.

### lead-2 (P2) The required README supervisor row is not protected by a test

- Where: `tests/cli.rs:7218-7249`, `crew/README.md` The loop table
- Problem: the handoff claims the README has the `work` row, but the flow
  test does not assert that row. A mutant that removes the row passes
  `crew_review_loop`, so this contract point has no test protection.
- Reproduce: in an isolated copy, replace the `| all | or: `/blt-crew work
  ID` ... |` row with any other row and run
  `cargo test --locked --test cli crew_review_loop -- --exact`.
- Expected: the test fails because the person-facing loop must include the
  `blt-crew work ID` supervisor entry.

## Verified claims

- Code state: `blt-crew status B35` reports that the fingerprint matches the
  handoff.
- The full gates pass in `/config/workspace/Billet-b35`: `cargo fmt --check`,
  `cargo clippy --locked --all-targets -q -- -D warnings`, and
  `cargo test --locked -q` (11 + 118 tests passed).
- The handoff's profile validation, selected-profile agent checks, no-file
  supervisor detection, session command lines, question and answer resume,
  process-group stop, extra auditor numbering, run attachment and round
  limit, status attribution, configurator probes, and usage forms pass the
  named tests in `tests/cli.rs`.
- Mutants for fixed permissions, Codex launch flags, extra auditor count,
  round counting, status attribution, auditor numbering, answer resume, and
  process-group stop were killed by the relevant tests. The README-row mutant
  survived and is recorded as `lead-2`.
- The handoff's Codex finding is reproduced. Codex 0.172.0 rejects
  `-s workspace-write --approve-for-me`, while `--approve-for-me` alone
  selects the workspace-write sandbox with automatic review.

## Not verified

- No other auditor report had started when this audit was completed. Crew
  cannot see a report from an auditor who has not started.
