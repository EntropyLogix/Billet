# Audit lead: B184, round 01

Code: matches the handoff (HEAD 2058df7, diff 54b9a96fe1c7).

## Verdict

accepted

## Findings

None.

## Verified claims

- Diff: only `tests/cli.rs` (10 insertions, 5 deletions), read with `git diff`. Product code unchanged.
- `set_nonblocking(false)` at `tests/cli.rs:27593`, before the read loop and all writes: read.
- Write errors: `.expect(...)` on the 404, header and body writes; the panic reaches the test through `server.join().unwrap()`: read.
- Done when 1: log `tmp/remote/billet-mac-20261216-170412.log` has 10 lines `1 passed`. Not re-run on billet-mac. The handoff also has a negative probe there (WouldBlock, exit 101).
- Done when 3: `cargo fmt --check` ok, `cargo clippy --locked --all-targets -- -D warnings` ok (run by me). The full test suite and `cargo package` are from the handoff, not re-run.
- Local run, 5 times: test passes 5 of 5.
- Done when 2: needs the merge and CI on main. Not verifiable now.
- Contract notes: none in the issue; none missing.

Edge cases (first round):
- files missing/unreadable/empty: not used here, because the change is only socket mode and error handling.
- tool failing mid-change: not used here, because it is a test-only change with no writes.
- parallel work: not used here, because the server binds port 0 per test.
- repository (submodules, renames): not used here, because one file changes.
- another OS: checked by a probe (billet-mac log, negative probe in the handoff). Linux run checked by me.
- run again or stopped: checked by a probe (5 local runs).

Mutants:
- "stream blocking": the mutant (non-blocking kept) does not fail on Linux, since the accepted socket does not inherit the mode there. The handoff negative probe on macOS shows it fails. I did not repeat it.
- "write failure not silent": the change is in the test itself. A mutant is not meaningful.

## Not verified

- A client that closes early would now panic the server (BrokenPipe). In 5 local runs and the 10 mac runs this did not happen. A run that fails this way would confirm it.
- Done when 2 (CI on main).
