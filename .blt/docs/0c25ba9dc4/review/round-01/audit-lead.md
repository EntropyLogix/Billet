# Audit: B185, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff (HEAD 2a5a185, diff ec1cd29fccb4). Other reports: none.

## Findings

### lead-1 (P3) Main test passes also with a guard that does nothing

- Kind: normal use
- Where: `tests/cli.rs:21792` `loop_closer_session_waits_and_commits_on_end`, checks at lines 21860-21871
- Problem: the cleanup checks pass also when the guard does nothing, because the session ends by itself. Only `loop_closer_session_gate_stops_processes_on_failure` proves the guard.
- Reproduce: make `Drop for SessionGuard` do nothing; the main test still passes.
- Expected: acceptable as is; the failure test is the proof. No change needed.

## Verified claims

- Guard, `stop_process_group`, `processes_in_dir`: read in the diff against HEAD.
- `cargo test --locked`: all passed (cli 603 passed, 1 ignored). After it, `ps` filtered for `session _run` and `billet-tests` showed no process.
- `cargo fmt --check`, `cargo clippy --locked --all-targets -D warnings`: passed.
- Mutant (copy in tmp): `Drop for SessionGuard` does nothing. Result: `loop_closer_session_gate_stops_processes_on_failure` fails ("process group ... still runs"). Caught. Contract point "stop at the end, also on failure": covered.
- Contract point "a test checks this": covered by the same mutant.
- Point "no process after cargo test": checked by the full run and `ps`, not by a mutant (a system state, not one code path).
- Files missing/unreadable/empty: not used here, the test makes its own dir. Failing mid-change: the panic path is the failure test. Parallel work: the dir name is unique per test; `processes_in_dir` matches that dir only. Repository/submodules/renames: not used here, test only. System: `/proc` and `ps` branches exist; the `ps` branch was not run (Linux only here). Run again or stopped: the guard stops the group on any panic.

## Not verified

- macOS branch of `processes_in_dir` (`ps` path): needs a macOS host.
- Leftover temp dir `tmp/mut.0nsQ` of my mutant copy: removal was blocked by the safety check; a person must delete it.
