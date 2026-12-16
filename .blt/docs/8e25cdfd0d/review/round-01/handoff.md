# Handoff: B166, round 01

## Summary

Test helpers now keep a guard that removes their test directory when the test passes. A failed test keeps its directory. Shared helper directories are removed when the test process exits.

## Changes

- `tests/cli.rs`: removed `dir_path()`. `mode_project`, `Supervised` and `Navigator` keep a `TestDir` guard. Local shim helpers use `dir()`. Shared `looppath`, `loopblt` and `forktools` directories use `OnceLock<TestDir>` and an `atexit` cleanup.
- `tests/loop_prompts/sandbox.rs`: `Temp` keeps its directory when a test panics.
- `src/store.rs`: `scratch` returns a guard that removes its directory on pass and keeps it on panic.
- `src/loop/issue.rs`, `src/loop/skill.rs`: test `TestDir` guards keep their directory on panic.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Helpers keep a guard and remove the directory after a pass | `tests/cli.rs:34-40` `TestDir` Drop; `tests/cli.rs:11296` `mode_project` returns `TestDir`; `tests/cli.rs:11916` `Supervised` keeps `main: TestDir`; `tests/cli.rs:40605` `Navigator` keeps `main: TestDir`; `tests/cli.rs:8180-8220` and `tests/cli.rs:30952` shared dirs use `TestDir` with process-exit cleanup |
| No new `billet-tests` directory after the full passing `cli` suite | direct `cli` test binary run: `577 passed; 0 failed; 1 ignored`; `find /tmp/billet-tests -maxdepth 1 -mindepth 1 -name "*-1507608-*"` returned 0 |
| No new `billet-loop-golden` directory after the full passing `loop_prompts` suite | direct `loop_prompts` test binary run: `23 passed; 0 failed`; `find /tmp/billet-loop-golden -maxdepth 1 -mindepth 1 -name "*-1658577-*"` returned 0 |
| A failed test keeps its directory | `tests/cli.rs:34-40` and `tests/loop_prompts/sandbox.rs:65-73` remove only when `!std::thread::panicking()`; `src/store.rs:1258-1265`, `src/loop/issue.rs:673-679`, `src/loop/skill.rs:1806-1812` do the same |
| Full test suite passes | `cargo test --locked --quiet`: 662 passed, 1 ignored, 0 failed (14 + 0 + 48 + 578 + 23) |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass
- `cargo clippy --locked --all-targets -- -D warnings`: pass
- `cargo test --locked --quiet`: pass, 662 passed, 1 ignored, 0 failed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b166
Branch: b166-remove-test-directories-after-each-test
Fingerprint: HEAD 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e diff f7404b3fe38f untracked e69de29bb2d1
Change: 7a89bf66babca56d68bf62d5bbfd239a24037019
Change base: 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e
Change tree: cb05a32d38f5cfc6331955c66cf30129480e6299
