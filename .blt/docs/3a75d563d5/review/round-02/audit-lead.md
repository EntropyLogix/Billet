# Audit: B204, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B204` reports a match with the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `a667221212da`, untracked `e69de29bb2d1`. I read the diff from the merge base in `/config/workspace/Billet-b204`. Only `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs` changed. No code comments were added. `git diff --check` passed.

## Findings

### lead-1 (P2) The cache can keep the hash of a Git store that was replaced

- Kind: rare system
- Where: `src/loop/session_state.rs:159-176`
- Problem: The cache uses only the canonical path. If a Git store at that path is replaced by one with another object format, a process that already used the path keeps the old hash. The old code gets the new hash. The contract allows a shared cache only if it gives the same value. The hash selects the session and cruise state paths (`src/loop/session_state.rs:337-341`, `src/loop/engine.rs:46-50`).
- Reproduce: In one Linux Rust probe, use `root_hash` and `root_hash_uncached` from the diff with real Git 2.43.0. In an empty test directory, run `git init -q --object-format sha1` and call `root_hash`. Move `.git` out of the directory and run `git init -q --object-format sha256` at the same path. Call both functions in the same process. The second `root_hash` returned `dc175198e1914cfd`; `root_hash_uncached` returned `da942301e2e33c4c`. The exact values depend on the path.
- Expected: After the Git store changes, `root_hash` gives the same value as a fresh `git hash-object --stdin` on the canonical path. A process with a cache and a fresh process agree.

## Verified claims

- D1 from round 01: the full macOS logs `tmp/remote/billet-mac-20261218-221230.log` and `tmp/remote/billet-mac-20261218-222056.log` are for `cargo test --locked` on `c80d774 + worktree changes`. I checked all seven suite summaries in each log and matched each of the 18 failed test names from `201513.log` against passing names in both runs. Both have 765 CLI passes, one ignored and zero failures. Run 2 began about six seconds after run 1 ended. The script prints the exit code outside the log; both logs show successful completion of all suites.
- D2: `tests/cli.rs:66029-66077` checks the live test PID, starts `/usr/bin/true`, waits for `p_stat == 5`, checks that `pid_running` returns false, then reaps the child. `src/hold.rs:33-65` checks the macOS process state through `sysctl` before the `kill(pid, 0)` fallback. The targeted log `220631` and both full logs show the test passes. The recorded mutant (remove the `SZOMB` return) is caught in `220641`: the test reaches line 66075 and fails the assertion for the zombie, not the wait for it. The test is not built on Linux.
- D3: all four commands in `README.md:792-797` are in the handoff. I ran them on Linux in the worktree: `cargo fmt --all -- --check`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet` and `cargo clippy --quiet --locked --all-targets -- -D warnings`. All passed. Both test runs had 14 unit, 74 loop, 801 CLI (one ignored) and 23 prompt passes.
- Startup: `src/loop/cruise.rs:231-242,268-303` can show `waits for a free place` when the wait ends before the issue starts, even with no running session. The macOS test wait is scaled at `tests/cli.rs:12888-12920`; two changed tests wait for the state they check. Both final macOS logs pass the original failing tests. A Linux probe with a Git wrapper ran `loop_engine_session_limit_waits_then_starts` and counted 35 `hash-object --stdin` calls. This confirms the count in report 2, not the cost of each call on macOS.
- Scope: the Linux and Windows `pid_running` branches are unchanged; `cargo check --quiet --locked --tests --target x86_64-pc-windows-msvc` passed. The Linux root hash probe agreed with the old calculation for unchanged SHA-1 and SHA-256 roots and for a path alias. It did not agree after a new Git store took the same path (lead-1).
- Mutants: the new macOS liveness test catches the missing zombie check in the recorded macOS mutant run. I did not run a second mutant on macOS. The cache has no new test this round and I used a direct probe for value and call count. The platform scope, commands and handoff text need no mutant.
- Report 2 has no numbered findings. I agree with its checks of D1, D2 and D3 and with the call count for an unchanged worktree. I do not agree that the cache always gives the same value; the replacement probe is new evidence.

## Not verified

- I did not send code to `billet-mac` or rerun the macOS suite or mutant. The macOS evidence is from the local logs named above. The time due to Git calls, test waits and process startup was not measured separately on macOS.
- I ran a Windows compile check, not a Windows runtime test. I measured the hash difference in isolation; I did not replace a Git store during a live cruise run.
