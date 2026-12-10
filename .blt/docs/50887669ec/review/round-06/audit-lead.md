# Audit: B129, round 06 (lead)

## Verdict

changes needed

## Code state

`Code: matches the handoff (HEAD 83fccf3bc395b2179770d9be413e01f8696f44ad diff 4ab11c796a9a untracked 2da07917b473)`. Read the stage 1 diff from the stage 0 commit `83fccf3`, with the new files. Probes used `git archive v1.5.0 loop` in new scratch folders. After cleanup, `git status --short` showed no change in either checkout. Nothing was installed from the branch.

## Findings

### lead-1 (P1) A relative PATH can change the fingerprint

- Kind: normal use
- Where: `src/loop/fingerprint.rs:50-73`, `src/loop/main.rs:63-75` (A3); compare `loop/bin/loop:883-898` at `v1.5.0`.
- Problem: The port finds `git` in the starting folder and keeps that path after it finds the top folder. The shell uses the top folder for later `git` lookups.
- Reproduce: In a scratch repo, commit `file` with `before` and change it to `after` (each with a last line break). Put a `tools/git` wrapper in the repo and one in `nested/`. Ignore `tools/`. Both wrappers run the real Git, but the top one adds `-c diff.noprefix=true`. From `nested/` run both commands with `PATH=tools:/usr/bin:/bin`, `BLT_LOOP_INTERNAL=1` and `LC_ALL=C`. Both exit 0 with the same `HEAD` and `untracked` fields and empty stderr. 1.5.0 prints `diff 7fb014b44578`; Rust prints `diff fedf546d5d3c`. With the absolute path to the top `tools` first, both print `diff 7fb014b44578`.
- Expected: `fingerprint` uses the caller's `PATH` from the same folders as 1.5.0 and gives the same bytes.

### lead-2 (P2) The goldens do not cover E2 and the built-in version in E6

- Kind: forced failure
- Where: `tests/golden/loop/flow/forms/recipe.json`, `tests/golden/loop/usage/version-warning/recipe.json`, `tests/loop_golden.rs:778-805` (G1, G5, E2, E6).
- Problem: The goldens for these commands use an existing README and a skill version that matches the build. The separate native test checks both exceptions, but its recipe and results are in the test, not in the golden cases.
- Reproduce: List the recipes in `tests/golden/loop/flow` and `tests/golden/loop/usage`. None tests `flow` with no README or checks that the built-in version wins when `VERSION` has a different value. In a scratch copy of the 1.5.0 skill, remove `README.md`: 1.5.0 exits 2 and Rust prints the loop text and exits 0. `rust_flow_uses_embedded_readme_and_builtin_version` checks that result and a `VERSION` of `0.0.0`, but does not use a golden for those inputs.
- Expected: Both exceptions have golden cases as G5 requires. Mark hand-written results `written` and give the reason in the handoff.

## Verified claims

- Round 05 D1: `Cargo.toml:3` sets `default-run = "blt"`. The CI command at `.github/workflows/ci.yml:27` is unchanged. `cargo run --locked --quiet -- check` exited 0: `registry is clean`. No mutant for Cargo configuration.
- D2: `tests/loop_golden.rs:955-980` checks exit 37, exact stdout and empty stderr with a bare local file, with and without another file of the same name on `PATH`. At lines 926-950 the test checks that `status` stays in the shell and the hand-off prints the warning once. A probe with missing and non-executable entries matched the 1.5.0 shell fallback. The mutant that drops the arguments after the first failed at line 977: the stub refused the arguments instead of exiting 37.
- D3: `tests/loop_golden.rs:809-866` checks the full warning at modes `0750`, `0644`, `0650` and with `SOURCE`. On this non-root run (UID 1001), the owner's `0650` file needs `sh `, as checked with `test -x`. The mutant that always adds `sh ` for an installer file failed at line 839 on `0750`.
- D4: `tests/loop_golden.rs:985-1023` compares exit code, stdout and stderr for unset `PATH` and a set `PATH` with no Git. Both passed. The mutant that always uses the default path failed at line 1020: it exited 0 instead of 2 with a missing path. A probe also matched 1.5.0 with an empty `PATH`. The relative path case is separate (lead-1).
- Stage 1: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, the CI check, `git diff --check` and `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden` all passed. Each suite passed 462 tests, including 430 CLI and 18 golden harness tests. The golden copy helper is unchanged from round 05; the 40-run check was not repeated. The only `written` golden is still `fingerprint/unix-top-path-line-break`, allowed by E4 in the contract.
- Contract notes: no `Contract notes:` IDs in the role header. The Linux B153 golden and CLI test passed. The handoff lists B105/B138 for stages 2 and 13, B115 for stage 3 and B147 for stage 2; those stages are not due now.
- First-round cases (QA): missing and non-executable entries and a missing or unreadable README were checked by probes. The empty native installer and a `SOURCE` file were checked by the warning test. The stage commands do not write project files, so no partial project write can be tested here. Failed version lookup is checked by `rust_version_warning_skips_failed_and_internal_checks`. Repeated and parallel calls, a submodule, a renamed repo and file, a linked worktree, a repo with 32 more commits, and a path over 1,000 bytes matched 1.5.0 in probes. A stopped run has no saved state here. Other systems, Git versions and case rules were not checked.
- No mutants for lead-1 or the E2 result: these were checked by probes. No mutant for missing golden files: this is a coverage check. The three mutants above ran in a scratch copy and failed their assertions, not their builds.

## Not verified

- macOS and Windows runtime, including B153 on macOS. The Windows check only compiles.
- This Linux shell lists more folders in its unset `PATH` than `_CS_PATH`. No test here placed Git in a folder unique to one list.
- Stages 2-14 and the final install and release checks are not part of stage 1.
