# Audit: B259, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B259` printed `Code: matches the handoff (HEAD 57f3496fd720a24dc2b3c0ef7d59d9ae9c0c0df1 diff 91b1e9650b76 untracked e69de29bb2d1)`. Read as `git diff` against `57f3496` in `/config/workspace/Billet-b259` (no commits on the branch, 2 changed files: `src/loop/usage.rs`, `tests/cli.rs`).

## Findings

### lead-1 (P2) `loop_install_and_uninstall` still runs `blt-loop` with the `blt` on `PATH`

- Kind: normal use
- Where: `tests/cli.rs:37949` (`Command::new(skill.join("bin/loop"))`, once for each of 6 skills) and `tests/cli.rs:38076` (`Command::new(other.join("blt-loop")).arg("flow")`), in `loop_install_and_uninstall` (`tests/cli.rs:37845`).
- Problem: the contract says "any other test that runs `blt` or `blt-loop` uses the binaries built by the test, not the ones on `PATH`". These 7 commands set no `PATH`, so they get the outer `PATH`. `blt-loop` then runs `blt --version` on the `blt` it finds there (`src/loop/version.rs:146-150`), not the built `blt`. With an old `blt` on `PATH` (as on billet-mac, 1.5.2) each command prints "the blt on PATH ... is 1.5.2, older than the skill 1.5.5". The test passes only because it does not check stderr. The handoff's scan of the case group ("Test 2 case group audit") did not find these commands.
- Reproduce: make a dir with a fake `blt` that prints `blt 1.5.2` for `--version` and writes its parent command line to a log; run `PATH=FAKE:$PATH cargo test --locked --quiet` in the worktree. Suite exit 0, but the log has 7 `--version` calls, all from this test: parents `.../loophome-*/.claude/skills/blt-loop/bin/loop`, `.agents/...`, `.gemini/antigravity-cli/...`, `.gemini/config/...`, `.config/opencode/...`, `.pi/agent/...`, and `.../loopbin-*/blt-loop flow`. No other test in the suite reached the fake `blt`.
- Expected: the same probe logs no call from any test: these commands get a `PATH` with the built `blt` first (like the `install` closure at `tests/cli.rs:37849-37856`), and the test fails if `blt-loop` finds a `blt` that is not the built one, or the case is covered by an assertion on stderr.

## Verified claims

- Test 1 (`src/loop/usage.rs:1929-1937`): `touch -d` and `#[cfg(unix)]` removed; mtime set with `File::set_modified`. Checked by reading the diff; test passes on Linux stable and `cargo +1.89` (`--bin blt-loop usage_limit_keeps_recorded_deadline_on_replay` -> `1 passed`). Mutant: `recorded_time` (`src/loop/usage.rs:1373`) returns `now` and not the mtime -> test fails at `src/loop/usage.rs:1938`. Killed.
- Test 2 and sibling (`tests/cli.rs:80006-80012`, `tests/cli.rs:79091-79097`): `PATH` now comes from the command's own env and gets the fake dir first. Checked by a probe: with the fake old `blt` first on outer `PATH`, the base versions (from `57f3496`) of both tests fail ("the blt on PATH at .../fakebin/blt is 1.5.2, older than the skill 1.5.5", and `blt check --json` runs on the fake); the new versions pass and make no call to the fake. The rest of the case group: see lead-1.
- Test 3 cause (handoff "Cause of test 3"): `new_session_dir` makes `sessions/02` (`src/loop/session.rs:1322`) before `write_supervised_file`, `lock_session_live` and `launch_session_at`, which writes `info` (`src/loop/session.rs:1530`). Checked by reading and by a probe: in a copy, a 1500 ms sleep before `launch_session_at` (`src/loop/session.rs:1410`) makes the old test fail at `tests/cli.rs:22418` (`assert!(sessions/02/info is_file)`, the same line as the macOS report) and the new test pass. So the fault is in the test, and the fix is not a longer sleep.
- billet-mac evidence: `tmp/remote/billet-mac-20261222-102005.log` starts after the last change of both files (10:20:05 vs 10:19:58) and says `57f3496 + worktree changes`; it shows test 1 `1 passed`, tests 2 `2 passed`, `test3 ok 1/20` to `20/20`. Read the log; not run again.
- Gates on Linux: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14, 0, 91, 942 + 1 ignored, 23, 0, 0), run with the fake old `blt` first on `PATH`.
- Contract notes: the issue has no `Contract notes:` IDs; the handoff section is empty. Nothing missing.
- Edge cases:
  - files missing, unreadable, not made by the tool, empty: not used here, because the change is only in tests; `info` written as an empty file is still `is_file`, same as the old assertion.
  - a tool failing in the middle of a change: not used here, because no product code changed.
  - parallel work: checked by a probe: the full suite ran in parallel with the fake `blt` (no failure); the widened-window probe covers a slow launch under load.
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because the tests use their own scratch repositories and nothing in them changed.
  - the system: another OS checked by reading the billet-mac log; a file system that ignores case and long paths not used here, because no path names changed. Test 1 now also runs on Windows (the `#[cfg(unix)]` is gone): not verified, see below.
  - a run started again or stopped in the middle: not used here, because the change adds no state.
- Mutants: test 1 point: one mutant, killed. Test 2 point: no mutant, because the point is about test setup, not product code; checked by the fake `blt` probe. Test 3 point: no product mutant, because the fix is in the test; checked by the widened-window probe (old test fails, new test passes).

## Not verified

- Test 1 on Windows (it now runs there): `tmp/remote-test.sh billet-win WORKTREE "cargo test --locked --bin blt-loop -- --exact usage::tests::usage_limit_keeps_recorded_deadline_on_replay"` would confirm.
- The full suite on billet-mac (only the three tests ran there): `tmp/remote-test.sh billet-mac WORKTREE` would confirm.
