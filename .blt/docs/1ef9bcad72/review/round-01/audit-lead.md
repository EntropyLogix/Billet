# Lead audit: B187, round 01

Code: matches the handoff (HEAD 473ed1d, diff 19bc3ac55a2a). No other auditor reports.

## Findings

### lead-1 (P2, normal use)
Place: `src/hold.rs:148-208` (`acquire`), `loop/README.md:550-556`.
A hold left behind (process gone) was replaced by the old `acquire`. Now `acquire` fails with "a number hold is left behind". The contract asks only for an atomic create. The change is not in the contract, no test calls `acquire` on a left-behind hold, and the README does not say that sync, receive and contribute now stop.
Reproduce: write `.blt/.hold.tmp-hold` with `pid: 999999999`, call `hold::acquire` (probe in a copy): `Err("a number hold is left behind: x since s (process 999999999)")`. On `main` it returned a guard.
Expected: the person decides (keep or restore replace). Either way a test covers it, and the README says it.

### lead-2 (P3, rare system)
Place: `src/hold.rs:179` (`fs::hard_link`).
A file system with no hard links makes every acquire fail with `link ...: error`. The old code worked there. Not reproduced; see Not verified.
Expected: the person decides if this is accepted.

## Verified claims

- Atomic create, one refuses: `cargo test --locked --test cli number_hold_refuses...` passes; assertion at `tests/cli.rs:3252-3268`.
- Temp file removed in all paths: probe (copy) after acquire and drop: `.blt` has no `.hold.tmp-hold.tmp-*` file. Checked by a probe.
- Gates: `cargo fmt --check` pass, `cargo clippy --locked --all-targets -D warnings` pass, `cargo test --locked`: 621 cli, 23 loop_prompts, all pass.
- Mutant 1 (check then copy, not atomic): the new test fails. Caught.
- Mutant 2 (temp file not removed): `number_hold` tests fail (1). Caught.
- Mutant 3 (left-behind ignored in the link-failure path): the hold tests pass. Not caught: see lead-1.
- First-round cases:
  - missing/unreadable/empty file: empty hold file read gives pid "" = left behind; not used further, the same path as lead-1.
  - tool failing in the middle: the temp file removal in each path is read in the diff; a kill between create and remove leaves a `.hold.tmp-hold.tmp-PID-N` file (not probed, see Not verified).
  - parallel work: checked by a probe (16 rounds, two threads).
  - submodules, renames, long histories, another OS, case-blind file system: not used here, because the change touches only one file in `.blt`.
  - run started again or stopped: not used here, because the hold file is complete on publish (hard link of a synced file).

## Not verified

- No-hard-link file system: confirm with a mount that has none (FAT, some network shares).
- A kill between temp create and remove leaves a temp file in `.blt`: confirm with `kill -9` at that point; then see if `blt check` reports it.
