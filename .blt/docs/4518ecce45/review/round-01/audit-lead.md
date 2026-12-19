# Audit lead: B218, round 01

Code: matches the handoff. No other auditor reports.

## Verdict

changes needed

## Findings

### lead-1 (P1, normal use): a build made from this checkout is refused when another build profile exists in `target/`

Place: `loop/install.sh`, `checkout_built` and `artifact_matches`.
Cause: the pair is accepted only if its `blt-loop` is byte-equal to a build in `target/{release,debug}`. `found_artifact=yes` as soon as one such file exists, so a debug build left by `cargo test` makes every other build fail.
Reproduce: `CARGO_TARGET_DIR=<tmp>/rel cargo build --release --locked`; copy `blt` and `blt-loop` to `<tmp>/bin`; `HOME=<tmp>/home PATH=<tmp>/bin:/usr/bin:/bin sh loop/install.sh` in the worktree (it has `target/debug/blt-loop` from tests). Result: exit 1, "was not built from this checkout". `cargo install --path . --locked` makes the same kind of binary (a release build, 6.7 MB; `cmp` against `target/debug/blt-loop` differs at byte 25).
Expected: a blt-loop built from this checkout is installed, whatever other builds are in `target/`.
Cases of the group: cargo install after `cargo test`; any release build with a debug build present; `CARGO_TARGET_DIR` set to another place.

### lead-2 (P2, missing test): the source-path check is not tested

Place: `tests/cli.rs:33491` `loop_install_refuses_an_old_blt_loop_from_a_checkout`.
Mutant: in a copy, `[ "$reported" = "$checkout_root" ] || return 1` in `checkout_built` replaced by `true`. The test still passes (1 passed), because the older pair delegates `__source` to the checkout binary and the artifact comparison alone catches it.
Expected: a test where `__source` reports another path (or no target artifact exists) and the install refuses.

## Verified claims

- `cargo test --locked --quiet --test cli loop_install`: 14 passed (ran).
- Refusal text, `Next:` line and README text: read in the diff; they agree with the contract. An old installed `blt-loop` (`/config/.cargo/bin`, no `__source`) is refused with the file named, `Next:` printed (ran).
- Mutants: one point with behavior (the refusal of a not-built-from-checkout pair). Mutant above, survived: lead-2. Text points (README): no mutants, text only.
- Files missing/unreadable/empty: checked by a probe (old binary without `__source`, refused). Not made by the tool: same probe.
- Failing in the middle: not used here, because the script only reads before it installs; the install step is unchanged.
- Parallel work: not used here, because the script keeps no shared state.
- Submodules, renames, long histories: not used here, because nothing reads git.
- Other OS, case-insensitive file system, long paths: not verified (Windows `.exe` and `\` paths are code-read only).
- Run again: checked by a probe (two runs of the refusal, same result, nothing written to HOME).

## Not verified

- Windows (Git Bash) behavior of `__source` path and `cmp`. A run on Windows would confirm.
- The full gates (clippy, whole test suite): not rerun; the handoff claims exit 0.

## Contract notes

The handoff lists none; the contract has none.

## Cleanup

My copy `tmp/mut.IVWn` in the main checkout could not be deleted (blocked by the safety check). A person should delete it.
