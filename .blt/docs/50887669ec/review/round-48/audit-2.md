# Audit: B129, round 48 (2)

## Verdict

changes needed

## Code state

Matches the handoff. `git rev-parse HEAD` in `/config/workspace/Billet-b129`
is `b7a5f2f2414aa23754dac777f376d973cc0dcc81`; `git status --short` shows the
same 17 modified and 4 untracked entries as the handoff fingerprint (diff
`99ac3dfee77d`, untracked `101424f11d48`). I changed no file in the
worktree.

## Findings

### 2-1 (P3) D3 test has no upper bound: a hang before wait_ci hangs the suite

- Kind: rare system
- Where: `tests/cli.rs:40650-40658`
- Problem: The new wait loop checks `child.try_wait()` (early exit) and
  `ready.exists()` (wait_ci entered), then sleeps 20 ms, with no deadline.
  The old code had a 15 s deadline. D3 required the test not to fail only
  because a fixed short time passed while receive still runs; that is met.
  But the change also removed the only upper bound: if receive neither
  exits nor reaches wait_ci (a product hang before wait_ci), the loop runs
  forever and hangs the whole test suite and CI job, with no message.
- Reproduce: From the code, the loop has no exit path except the two checks
  above. To confirm, make receive hang before its first
  `gh .../ci.yml/runs` call in a scratch copy; the test never returns.
- Expected: A true hang before wait_ci still fails the test with a clear
  message, without failing a slow-but-progressing receive.

### 2-2 (P3) skip_shell_macos with ported=false runs nothing on macOS

- Kind: normal use
- Where: `tests/loop_golden.rs:1036-1062`, `tests/loop_golden/recipe.rs:855-872`
- Problem: `skip_shell_macos` is accepted for any recorded case, but it is
  only correct when `ported: true` (there is a Rust hand-off to keep). With
  `ported: false`, on macOS `shell_required` is false and no Rust mode is
  added, so `modes` returns an empty list and `replay_case` iterates zero
  modes, so the case passes trivially. The empty-mode check at
  `tests/loop_golden.rs:1059-1060` does not catch it (it needs
  `source == Written || ported`). The current case (`session/launch-prompts`)
  has `ported: true`, so this round is not affected.
- Reproduce: On macOS, add a recorded case with `"source": "recorded"`,
  `"ported": false`, `"skip_shell_macos": true`; the golden passes without
  running any mode.
- Expected: The parser or `modes` refuses `skip_shell_macos: true` unless
  `ported: true`, so a case can never run zero modes on macOS.

## Verified claims

- D1: `tests/golden/loop/session/launch-prompts/recipe.json:4` sets
  `"skip_shell_macos": true`. `modes` (`tests/loop_golden.rs:1036-1038`) uses
  it only to skip the shell replay on macOS; the hand-off push at
  `tests/loop_golden.rs:1046-1049` is gated only on `ported`, so the Rust
  hand-off still runs on macOS. On Linux the shell replay still runs (the
  macOS cfg is false there). Correct.
- D2: the two `-e1` recipes add only
  `{ "wrap_tool": { "tool": "mkdir", "dir": "${BIN}" } }`
  (`session/one-e1/recipe.json:8`, `session/start-status-e1/recipe.json:10`);
  the `-e1-rust` recipes have no `wrap_tool`, so they are not changed. The
  wrapper (`tests/loop_golden/stub.rs:300-318`) runs the host mkdir with the
  same args; on a `mkdir -p` file collision it nulls stderr and, when the
  exit code is not zero, prints `mkdir: cannot create directory '<path>':
  File exists`, then exits with the tool's code. My probe: with a fake mkdir
  that prints `mkdir: Already exists` and exits 1, the wrapper prints the
  recorded GNU line and exits 1. A mutant that changes the text to
  `Already exists` changes the output, so the recorded bytes catch it.
  `cargo test --locked --test loop_golden`: 33 passed.
- D3: `tests/cli.rs:40650-40662` — `try_wait` checks for exit on every pass
  and panics with the status and the collected stdout/stderr; the assertions
  after SIGTERM still check exit 143, no lock, no work dir, and one worktree
  (unchanged). `cargo test --locked --test cli
  loop_receive_signal_during_take_cleans_up`: 1 passed in 0.68 s.
- Recorded bytes: `git diff --stat` changes only `recipe.json` (not
  `expected.json`) for the two `-e1` cases. D1's case is untracked, so its
  earlier SHA-256 is not in git, but the change adds only a recipe flag and
  re-records nothing.
- Gates, all pass: `cargo fmt --check`, `git diff --check`,
  `cargo clippy --locked --quiet --all-targets -- -D warnings`,
  `cargo clippy --locked --quiet --all-targets --target
  x86_64-pc-windows-msvc -- -D warnings`, `cargo test --locked --quiet`
  (579 passed), `cargo +1.89 test --locked --quiet` (579 passed),
  `cargo test --locked --quiet --test cli` with no `blt` on PATH (488
  passed).

## Not verified

- Native macOS and Windows runs by me. The navigator's round 48 note in
  `blt show B129` reports all green: billet-mac 3 of 3 full runs (cli 467,
  golden 30) and billet-win (cli 75, golden 22). Ubuntu CI was not run (no
  push before accept), which the handoff also states.
- The D3 early-exit probe in the handoff ("gh pr checkout failed" in
  0.42 s) was not re-run; the code reading above confirms the logic, and the
  normal test passes.
