# Audit: B204, round 06 (2)

## Verdict

accepted

## Code state

`blt-loop audit B204` matched the handoff: HEAD `c80d774f70bb030e27e7a8f0f4827c5bda61333a`, diff `3174edc344a5`, untracked `e69de29bb2d1`. I read the diff from the merge base in `/config/workspace/Billet-b204`. It changes `src/hold.rs`, `src/loop/session_state.rs` and `tests/cli.rs`. `git diff --check` passed. `blt show B204` has no `Contract notes:` IDs and the handoff's `## Contract notes` is empty.

## Findings

None.

## Verified claims

- Round 05 D1: `src/loop/session_state.rs:302-358` keeps raw bytes, strips the `gitdir: ` prefix, trims only trailing CR/LF and resolves relative targets as code says. `git_link` and `common_dir` return `GitPath::Unknown` for an unreadable or invalid target; `git_store` then returns `None` and `root_hash` uses `root_hash_uncached` without a cache read or write (`src/loop/session_state.rs:164-195`). I ran Git 2.43.0 probes in `tmp/`: trailing spaces are kept, all trailing CR/LF are removed, leading spaces and tabs are kept, and relative paths resolve from the Git file parent and from the git dir for `commondir`. The code matches these results.
- New tests: `root_hash_follows_a_git_file_with_trailing_spaces` (`src/loop/session_state.rs:1220-1264`) and `root_hash_follows_a_git_file_with_non_utf8_target` (`src/loop/session_state.rs:1268-1317`) retarget one Git file from a SHA-1 store to a SHA-256 store and check both values against fresh `git hash-object --stdin` and that they differ (`1232-1233`, `1280-1281`). `cargo test --locked --quiet --bin blt-loop root_hash_follows` passed 6 tests: the four older root hash tests and the two new tests. The non-UTF-8 test returns before creating stores when `fs::create_dir` for `probe\xff` fails (`1287`).
- Mutant M1: In a scratch copy I added `b' '` to the trim condition in `trim_line_end`. `cargo test --locked --quiet --bin blt-loop root_hash_follows_a_git_file_with` failed at `1232` for trailing spaces (`left: "a2fcadbcda615315"`, `right: "238a51093d18a4fc"`, exit 101); the non-UTF-8 test passed.
- Mutant M2: In a scratch copy I replaced `path_from_bytes`'s raw conversion with `String::from_utf8_lossy`. The same command failed at `1280` for non-UTF-8 (`left: "e9ba2f7ea9038632"`, `right: "178b9e938a7bc94e"`, exit 101); the trailing spaces test passed.
- Mutant M1+M2: With both old parser behaviors in one scratch copy, both new tests failed at `1232` and `1280`, exit 101. This confirms the handoff claim that the tests fail on round-05 code. I deleted the scratch copies and probes at the end.
- Points without a mutant: the macOS zombie check, the free-place fix and the earlier cache cases. Round 06 does not change their tests or product code, so no new mutant is needed; their prior evidence still covers them.
- Linux gates: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 with unit 14, loop 80, cli 801 passed / 1 ignored, prompts 23; `cargo +1.89 test --locked --quiet` exit 0 with the same counts; `cargo package --locked --allow-dirty --quiet` exit 0; `cargo check --locked --tests --target x86_64-pc-windows-msvc --quiet` exit 0.
- macOS logs: I read `tmp/remote/billet-mac-20261219-024117.log` and `tmp/remote/billet-mac-20261219-024919.log`. Both headers say `host: billet-mac  code: c80d774 + worktree changes  command: cargo test --locked`. Both show all suite summaries `ok`: unit 14, loop 81, cli 765 passed / 1 ignored, prompts 23. Both show the six root hash tests, `mac_pid_running_ignores_zombie_child` and all 16 `loop_engine_session_limit_*` tests as `ok`.
- No other auditor report exists in round 06. The round-05 report 2 was `accepted` and has no numbered findings.

## Not verified

- I did not send the worktree to billet-mac or rerun the macOS suite. The logs show all suite results but contain no script `exit:` line; the handoff's `exit: 0` comes from the terminal output I did not see.
- I did not verify on macOS that `fs::create_dir` for `probe\xff` returns code 92 or that the non-UTF-8 test returns early there. On Linux the test runs and fails on the old parser.
- I did not run the Windows tests. Only the Windows cross-target check ran.
- I did not verify the exact left and right hash values listed in the handoff for round-05 code; those values depend on the temporary path. The combined old parser failed both tests.
