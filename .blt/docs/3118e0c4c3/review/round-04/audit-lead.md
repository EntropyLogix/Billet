# Audit: B192, round 04 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff df56cf15acbc untracked e69de29bb2d1). `blt-loop fingerprint` gives the same value after the probes. Probes and mutants ran in copies in the ignored `tmp/` of the worktree (AGENTS.md: temporary files go to the project's `tmp/`); the copies are deleted.

## Findings

None.

## Verified claims

- No product code change in this round: the diff without the three new tests has the hash `d94580a1187b`, the same as the round 03 fingerprint.
- Round 03 D1: done. Read `tests/cli.rs:57855`, `tests/cli.rs:57931`, `used_prefix`, `used_entries`, `pick_role_setting` and `process_answer`; both tests pass.
- Round 03 D2: done. Read `tests/cli.rs:58000` and the close step in `src/loop/engine/driver.rs`; the test passes.
- Mutants (each ran the three new tests; only the named test failed):
  - used mark with no round: caught at `tests/cli.rs:57899`;
  - `again` does not clear the used marks: caught at `tests/cli.rs:57978`;
  - `again` clears the used marks only after `failed`, not after `no agent left`: caught at `tests/cli.rs:57978`;
  - no release of the close lock on `Ok(false)`: caught at `tests/cli.rs:58028`.
- Points with no mutant: all other contract points; their code and tests did not change in this round and rounds 01-03 checked them.
- The new tests are stable: each passed 8 of 8 runs alone and 64 of 64 runs with 16 tests at the same time.
- Gates in the worktree, default `TMPDIR`, first run: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0: unit tests 14 and 63, `tests/cli.rs` 755 passed and 1 ignored, doc tests 23.
- Contract notes: the header gives no `Contract notes:` IDs; none missing.

## Not verified

- The one failure of `loop_modes_same_steps_and_stops` in the handoff. I could not get it: 96 of 96 runs passed on the base commit and 96 of 96 on this code, side by side, 20 at the same time. The B190 audit (round 07) also has a report of one failure of this test, before B192. A failing run with its event file kept would show the cause.
- `loop_engine_session_limit_again_clears_used_marks` ends its loop after the second start of `codex`, but then needs the second `codex` usage limit line. On a very slow machine the test could fail between the two. It did not happen in the runs above. A failure at the last assertion would confirm it.
- Windows was not run.
