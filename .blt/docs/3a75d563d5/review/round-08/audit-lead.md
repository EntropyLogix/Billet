# Audit: B204, round 08 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B204` matched the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `bd0c745d8b0c`, untracked `e69de29bb2d1`. I read the diff against `git merge-base main HEAD` in `/config/workspace/Billet-b204`. `git diff --check` passed. The worktree status did not change. `blt show B204` has no contract note IDs.

## Findings

### lead-1 (P1) The cache keeps a stale hash after a Git setting changes

- Kind: normal use
- Where: `src/loop/session_state.rs:164-180`, `:210-213`, `:237-250`, `:293-301`, `:454-466`.
- Problem: The key records the path in `GIT_CONFIG_GLOBAL` but not the settings Git reads from that file. A change to `safe.bareRepository` can make Git stop using a bare store without changing the cache key. `root_hash` then returns the old hash. The contract only allows a cache that gives the same value.
- Reproduce: In one test process on Linux with Git 2.43.0, set `GIT_CONFIG_NOSYSTEM=1` and `GIT_CONFIG_GLOBAL` to a file outside a new bare SHA-256 store. Write `[safe]` with `bareRepository = all` in that file. Call `root_hash` at the bare root and check it against fresh `git hash-object --stdin` on the root path bytes. Write `bareRepository = explicit` to the same file without changing the environment or store. Call both again. My scratch test failed with exit 101: the cache kept `5bc1942aa038b47e`, and fresh Git gave `3f7be6aecfb2cc88`. The same test passed when the second call used `root_hash_uncached`.
- Expected: Both `root_hash` calls match fresh Git; the two hashes differ.

## Verified claims

- Round 07 D1 is fixed for the case it names. `src/loop/session_state.rs:293-325` checks the bare root before an outer `.git` and keeps the explicit `GIT_DIR`, `.git` and store validity checks. The test at `:1168-1193` checks both values against fresh Git and checks that they differ when bare `HEAD` is moved. `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed all 8 tests, including the 7 older store tests.
- The new test failed on reconstructed round-07 code in a scratch copy (exit 101 at the second hash check). A separate mutant that checked only for the bare `objects` directory also failed at the second hash check. No new mutants for the unchanged older tests in this later round. The Git settings case was checked by the probe in lead-1.
- `src/hold.rs:33-65` adds the macOS zombie check without changing the Linux or Windows path. `tests/cli.rs:66112-66125` checks that the test PID is live, waits for an unreaped child to be a zombie, checks that it is not live, then reaps it. The earlier targeted macOS logs `tmp/remote/billet-mac-20261218-220631.log` and `tmp/remote/billet-mac-20261218-220641.log` show a pass and a failure, respectively, for this test. The round-02 handoff lists the second as the mutant without the zombie check.
- Both macOS logs (`tmp/remote/billet-mac-20261219-040024.log`, `tmp/remote/billet-mac-20261219-040826.log`) have the handoff's HEAD, worktree and command header. Both show all suites passing, all 8 store tests and the zombie test passing, and every test marked failed in `tmp/remote/billet-mac-20261218-201513.log` passing. Main suite counts: 14, 83, 765 (1 ignored), and 23.
- All four README Development gates passed on Linux: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`. Each full Linux suite had 14, 82, 801 (1 ignored), and 23 passing tests in its main suites. `cargo package --locked --allow-dirty --quiet` and `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` also passed.
- I used round-08 report 2. It has no findings to decide. Its checks for round 07 D1 agree with mine; lead-1 adds a case its probes did not cover.

## Not verified

- I read the macOS logs but did not send code or run new remote tests. `tmp/remote-test.sh` prints `exit:` to its caller, not to the log. The logs confirm the suite results, not the literal `exit: 0` lines or the exact diff bytes run there.
- I did not run Windows tests. The Windows target check only checks that the code builds.
