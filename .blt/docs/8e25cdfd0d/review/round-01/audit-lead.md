# Audit: B166, round 01 (lead)

## Verdict

accepted. All contract points work. One P3 finding, advice: reject it.

## Code state

Code matches the handoff (HEAD 8c59caa, diff f7404b3fe38f, untracked e69de29bb2d1). No other auditor reports; this is the only one. The `Contract notes` section says `None.`; the issue has no contract note IDs.

## Findings

### lead-1 (P3) No test keeps the "failed test keeps its directory" rule

- Kind: normal use
- Where: `tests/cli.rs:34-40` (`TestDir::drop`), `tests/loop_prompts/sandbox.rs:65-73`, `src/store.rs` `Scratch::drop`
- Problem: the rule is only in the `!std::thread::panicking()` condition. A mutant that removes the condition (always remove) passes every test I ran. Nothing checks it.
- Reproduce: in a copy, make `TestDir::drop` remove always, add a test that panics after `dir("x")`: the directory is gone after the run. With the real code it stays (marker file found).
- Expected: either a test for it, or the person accepts the gap. A test needs a child process or `catch_unwind` and is out of the contract text ("Done when" names no test). Advice: reject.

## Verified claims

Gates, run by me in the worktree: `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked --quiet` (first run): 14, 48 passed, `cli` 576 passed 1 failed, see Not verified.

Contract points:
- After a full passing run no new directory in `billet-tests`: checked by a probe. I ran the `cli` test binary directly (own PID 2637256): `577 passed; 0 failed; 1 ignored`, exit 0; `ls /tmp/billet-tests | grep -- "-2637256-"` empty. Other sessions run tests at the same time, so I used the PID, not a count.
- Same for `billet-loop-golden`: `loop_prompts` binary, `23 passed`, exit 0, no entry with its PID. `billet-loop-skill-tests` stayed at 0 entries.
- A failed test keeps its directory: checked by a probe (copy of the worktree in `tmp/audit-b166-mut`): a test `dir("zzprobe")` + marker + `panic!` leaves `run-N/scratch/zzprobe-N-1/marker`.
- Mutants: the changes are only in test code and test helpers (no product code), so mutants of product code do not apply. The one useful mutant (always remove) is lead-1. A second one (a helper leaks its directory) is what the leak probe above checks; it is not a test.
- Gates: read the diff of `tests/cli.rs`, `tests/loop_prompts/sandbox.rs`, `src/store.rs`, `src/loop/issue.rs`, `src/loop/skill.rs` (`git diff HEAD`). No `mem::forget` is left. `mode_project` and `Navigator` set `d.0 = main` but cleanup uses `.1` (root), so the whole run directory goes. `Navigator` rename of `n.main.0` stays inside the root.

First-round cases:
- files missing or unreadable: not used here, because the change only deletes test directories made by the tests; `let _ = remove_dir_all` ignores errors.
- a tool failing in the middle: checked by a probe (the panic probe above): all kept on failure.
- parallel work: checked by a probe. Other sessions ran tests with old code at the same time; PIDs name each run, no cross effect. Shared dirs (`looppath`, `loopblt`, `forktools`) are per process (name has the PID).
- repository (submodules, renames, long histories): not used here, because no repository code changed.
- system (other OS, case-blind file system): not used here, because the `atexit` code is `cfg(unix)` and Linux only is available. On non-unix the shared helpers do not exist.
- a run started again or stopped in the middle: not used here, because a killed run (SIGKILL, timeout) skips `atexit` and the shared directories stay; this is the same as before and is not in the contract.

## Not verified

- In my first full `cargo test` run (with other sessions running tests at the same time) `loop_archive_uses_the_built_in_summary_template` failed at `tests/cli.rs:22263` (`output.status.success()`). It passed alone, in the filter `loop_receive loop_archive`, and in the direct full `cli` run. The code of that test is not changed by this diff. I think it is a load flake, maybe text file busy after `fs::copy` of the binary. Would be confirmed by running that test many times under load on `main`.
