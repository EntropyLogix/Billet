# Audit: B193, round 01 (lead)

## Verdict

accepted

## Code state

`Code:` from `blt-loop audit B193`: matches the handoff (HEAD 10abcc7f1cf7617aa4369992b352c6a35d5fe394 diff 610d055aba5d untracked e69de29bb2d1). Read as `git diff` against base 10abcc7 in `/config/workspace/Billet-b193`: only `tests/cli.rs`, 1 insertion and 2 deletions. The issue has no `Contract notes:` IDs; the handoff lists none.

This is round 01, so this audit is a first-round audit.

## Findings

None.

## Verified claims

- Diff: read `git diff` against base 10abcc7. `#[cfg(unix)]` is removed from `tree_bytes_b23` (`tests/cli.rs:1083`), and the `FAKE_ENV_LOG` assertion moves from before `s.wait_for` to after it (`tests/cli.rs:14170`). Product code, tests other than this test file, and documents are unchanged.
- Windows test build: `tree_bytes_b23` uses only portable `std` file APIs (`read_dir`, `is_dir`, `read`, `sort`). The PowerShell test at `tests/cli.rs:30456` calls it. `cargo check --locked --tests --target x86_64-pc-windows-msvc` exits 0 in the worktree, and exits 0 again in a fresh copy (`win-check.log`). The Windows remote full test exits 0: 14, 0, 62, 83 and 18 passed; `powershell_install_script_validates_alias_before_writes ... ok` at line 129 of `tmp/remote/billet-win-20261217-093654.log`.
- Root cause of the missing env log: read `src/loop/session/worker.rs:46-49` and `:95`: the worker writes and renames `pid` before it launches the agent. `session start` returns when `pid` is ready (`src/loop/session/process.rs:410-435`), before the fake agent runs. The fake agent writes `FAKE_ENV_LOG` at `tests/cli.rs:12332`, before it writes the question; `session wait` returns after the session ends and has the question file. The old test read the env log too early.
- Race probe (in a copy): I added `sleep 1` before the env log line in `FAKE_AGENT`. With the old assertion position, `loop_sessions_run_the_agents` fails at `tests/cli.rs:14158` with `NotFound`; with the handoff change, it passes. This reproduces the issue on Linux and shows the cause.
- macOS full tests: rerun `sh tmp/remote-test.sh billet-mac /config/workspace/Billet-b193` exits 0; 14, 0, 61, 613 passed (1 ignored) and 23 passed; `loop_sessions_run_the_agents ... ok` at line 626 of `tmp/remote/billet-mac-20261217-093654.log`. Repeated probe on billet-mac: `loop_sessions_run_the_agents` passes 5 of 5 (`tmp/remote/billet-mac-20261217-094243.log`).
- Linux full tests: `cargo test --locked` exits 0; 14 + 60 + 650 passed (1 ignored) + 23 passed. `cargo +1.89 test --locked` exits 0 with the same counts. Local repeated probe: `loop_sessions_run_the_agents` passes 5 of 5.
- Gates (run by me in the worktree): `cargo fmt --all -- --check` exits 0; `cargo clippy --locked --all-targets -- -D warnings` exits 0.
- Contract notes: none in the issue; none missing from the handoff.
- Mutants (in copies in a temporary directory, only the named check or test run):
  - Windows build point: M1 makes `tree_bytes_b23` use the Unix-only `MetadataExt::mode`. `cargo check --locked --tests --target x86_64-pc-windows-msvc` fails (exit 101) at `tests/cli.rs:1084-1085`; caught.
  - Session env log point: M2 disables the supervised env in `src/loop/session/process.rs` (`if false && supervised`). `cargo test --locked --test cli -- --exact loop_sessions_run_the_agents` fails at the moved assertion `tests/cli.rs:14170` (left `"\n"`, right `"1\n"`); caught.
  - Session wait point: M3 ignores running sessions in `session_report` (`src/loop/session.rs`). The same test fails at `tests/cli.rs:14277`; caught.
  - No mutant for the gates or the `Done when` commands: these are checks, not product behavior. The moved assertion is test code; reverting it is the old bug, so M2 and M3 check the product behavior it protects.

First-round cases:
- Files (missing, unreadable, not made by the tool, empty): checked by the race probe for the missing env log. Not used here for unreadable, empty or not-made files, because the fake agent writes this file itself as one non-empty line (`1\n`) and the diff reads no other file.
- Tool or command failing in the middle of a change: not used here, because the diff is test-only: it moves one read after an existing wait and removes one `cfg` attribute; it writes no product data.
- Parallel work: checked by probe. `main` moved from base 10abcc7 to 5332b35 while the branch waited (commits 2dba02a, bc18b82, 432e238, 5332b35 touch `tests/cli.rs`, `src/loop/session.rs`, `process.rs`, `worker.rs`). In a clone, I applied the B193 diff to 10abcc7, committed it and rebased onto 5332b35: clean, no conflicts. On the rebased tree, `loop_sessions_run_the_agents` passes (656 filtered out, 1 passed).
- Repository (submodules, nested checkouts, renames, long histories): not used here, because the diff changes no git or path logic; the helper body and all callers are the same. The Linux full suite covers the existing linked-worktree, nested and submodule tests.
- System (another OS, another git version, long paths, case-insensitive file system): checked by probes: Linux (git 2.43.0); Windows cross check and remote full tests on MINGW64_NT with git 2.56.1.windows.2; macOS remote full tests on Darwin 25.6.0 with git 2.54.0 and APFS where the case probe says `MAC_CASE_INSENSITIVE`; a 303-character path probe on Linux passes. Long paths on Windows were not probed (see Not verified).
- Run started again or stopped in the middle: checked by probes: the test answers a question to resume a session, and repeated runs pass 5 of 5 on Linux and 5 of 5 on macOS. A run stopped in the middle is not used here, because the diff does not touch stop or state handling.

## Not verified

- Windows long paths in `tree_bytes_b23`: not probed. A Windows temporary path longer than 260 characters would confirm it. The diff changes no path code.
