# Audit: B97, round 01 (lead)

## Verdict

changes needed: one P3 finding (a test gap shown by a mutant). The behavior, SPEC, README and gates are correct.

## Code state

`blt-loop audit B97`: `Code: matches the handoff (HEAD 8d81bb8 diff 184109010daa untracked e69de29bb2d1)`. Diff read with `git diff` in `/config/workspace/Billet-b97` (files `README.md`, `SPEC.md`, `src/commands.rs`, `tests/cli.rs`). `git diff --check`: no output.

## Findings

### lead-1 (P3) No test guards `review` rows with an open blocker

- Where: `src/commands.rs:2443` (`matches!(status, Status::Proposed | Status::Claimed)`); `tests/cli.rs` `grouped_list_shows_reasons_of_proposed_and_claimed_issues`.
- Problem: the handoff says "`review` and `open` rows are as before", and the contract says only `proposed` and `claimed` rows get the reason. No test has a `review` issue with an open blocker. Mutant M4 (add `Status::Review` to the `matches!`) gives `REVIEW` rows a reason, and the full suite still passes (13 and 221 pass).
- Reproduce: in a copy of the worktree, change the `matches!` line to `matches!(status, Status::Proposed | Status::Claimed | Status::Review)`; run `cargo test --quiet`; all pass.
- Expected: a test has a `review` issue with a blocker that is not closed, and asserts its grouped row exactly, with no reason in parentheses. Mutant M4 then fails.

## Verified claims

- Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets --quiet -- -D warnings` no output, exit 0; `cargo test --quiet` 13 and 221 pass, 0 fail.
- Proposed and claimed rows with an open blocker end with `(blocked by BN)`; closed blocker gives no reason; deferred gives `(deferred until LATER)`: new test asserts exact lines (`tests/cli.rs`, loop at the `for expected in [...]` and the `missing {expected:?}` assert). Probe with the built `target/debug/blt`: `B5 proposed P2 - proposed in review blocker (blocked by B2)` (a `review` blocker counts), `B4 claimed P2 x claimed both (deferred until 2099-01-01; blocked by B1)` (two reasons joined with `; `, same as `BLOCKED` rows), `B3 proposed P2 - proposed deferred (deferred until 2099-01-01)`.
- The status is not a reason: code sets `waiting.status = None` before `ready()` and `reason_text`; test asserts no `status proposed` / `status claimed`.
- Groups unchanged: group filter code not changed; test asserts headers `PROPOSED (2)`, `CLAIMED (3)`, `OPEN (1)`, `BLOCKED (1)`; `BLOCKED` row code not changed.
- Flat lists and JSON unchanged: the flat and JSON branches are not in the diff. Probe: `blt list --status all` rows have no reason; `blt list --markdown` output has no reason. Test checks `--status proposed|claimed` rows and JSON `readiness.blockers`.
- SPEC (Grouped lists) and README (list text) say the new rule: read in the diff. `blt help list` does not describe groups, so no change is needed there.
- Contract notes: the handoff says "None in the header"; `blt-loop` header has no `Contract notes:` line. No finding.
- Mutants (copy in a temporary directory, `cargo test --test cli -- grouped`, then full suite for M4):
  - M1 keep `status` in the reason: caught (`tests/cli.rs:7513`).
  - M2 only `Proposed` gets reasons: caught (`tests/cli.rs:7513`).
  - M3 only blockers count (`!waiting.blockers.is_empty()`): caught (`tests/cli.rs:7513`).
  - M4 `Review` rows get reasons too: not caught (lead-1).
- No mutant for SPEC/README text: text points.

## Not verified

- The `unresolved ...` reason on a `proposed` or `claimed` row: by reading, it goes through the same `reason_text` as `BLOCKED` rows. A probe could not make an unresolved reference: `blt` skipped the hand-edited file ("invalid dependency key"). A registry with a dependency on a valid key of a missing issue would confirm it.
