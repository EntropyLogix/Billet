# Audit: B25, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff fingerprint: `HEAD 575263d48ba0d1085bb15ada5d272c81790498ac diff 0a72bebdf545 untracked e69de29bb2d1`.

## Findings

### lead-1 (P2) Ready output does not verify priority values

- Where: `tests/cli.rs:1110-1115`, with the renderer in `src/commands.rs:1659-1663`.
- Problem: The ready-output assertion checks only that the second token starts with `P`. It does not verify that the numeric label matches the issue priority. In an isolated copy, replacing the ready renderer's `i.priority` with the constant `0` leaves `cargo test --test cli list_sort_by_creation_date` passing.
- Reproduce: Apply that constant-priority mutation in a temporary copy and run `cargo test --test cli list_sort_by_creation_date`.
- Expected: The test asserts the exact `P0`–`P4` value for ready rows with varied priorities and fails when the renderer uses a constant.

## Verified claims

- The grouped view has the required `REVIEW`, `PROPOSED`, `CLAIMED`, `OPEN`, `BLOCKED` order. The `OPEN` group contains ready open issues, and `BLOCKED` contains deferred, blocker-dependent, and subtask-waiting open issues. `cargo test --all` passed, including `every_command_contract` and `grouped_and_flat_lists`.
- Blocked rows carry readiness reasons in the expected wording for blockers, deferrals, and waiting subtasks. A mutant replacing the reason with an empty string failed `every_command_contract`.
- `--status open` keeps blocked issues under `open`, while `list --json` and `ready --json` include numeric priorities and readiness objects. A mutant replacing list readiness with the default readiness object failed `every_command_contract`.
- Flat list and tree text rows assert actual `P` values. A mutant swapping the group order failed `every_command_contract`.
- `README.md`, `SPEC.md`, and the list help describe blocked grouping, readiness reasons, readiness JSON, and `P0`–`P4` row labels.
- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --all` passed on the handoff code.

## Not verified

- No other auditor reports were present when `blt-crew status B25` was run, so there were no additional reports to reconcile.
