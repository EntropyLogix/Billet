# Audit: B129, round 44 (2)

## Verdict

changes needed

## Code state

Matches the handoff. `git rev-parse HEAD` in `/config/workspace/Billet-b129` is
`b7bb02dd7f0443b63d4f99bcf21b6acc6a35c7b3`; `git status --short` shows the same
modified and untracked files as the handoff fingerprint (diff `b7aae54e8e89`,
untracked `26f9ff9fd6e6`). I changed no file.

## Findings

### 2-1 (P2) Three required failure cases have no test

- Kind: normal use
- Where: `tests/golden/loop/session/*`, `tests/golden/loop/work/*`,
  `tests/cli.rs`; contract `blt show B129` "Done when 3", round 43 D1
  "Done when 3"
- Problem: Round 43 D1 asks for golden or CLI tests that show the result
  when `git`, `blt` or an agent fails in the middle, and when a run record
  is missing, empty or not made by the tool, as in 1.5.0. The handoff
  ("D1: tool failures and run records") admits: "An empty run file, a
  foreign run file, and a Git failure after a successful start were not
  checked as separate cases." The port has no test that these three paths
  match 1.5.0.
- Reproduce: read `review/round-44/handoff.md` (D1 row). No golden case
  writes an empty run file, a run file not made by the tool, or fails a
  `git` call after a session start.
- Expected: one case per path: an empty run file, a run file not made by
  the tool, and a `git` failure after a session start, each with the 1.5.0
  output.

### 2-2 (P1) macOS goldens fail: the -e1 cases record GNU mkdir text

- Kind: rare system
- Where: `tests/golden/loop/session/one-e1/expected.json`,
  `tests/golden/loop/session/start-status-e1/expected.json`,
  `tests/golden/loop/work/refusals-e1/expected.json`
- Problem: These three cases record the stderr of a failed `mkdir` from
  Linux GNU mkdir ("cannot create directory"). On macOS the 1.5.0 shell
  runs BSD mkdir, which prints "File exists". The shell golden run fails
  on macOS, so `cargo test --locked` is red there. This platform text is
  not in the G4 skip list (B153).
- Reproduce: `cargo test --locked --test loop_golden` on `billet-mac`;
  the navigator ran it three times, all red. Logs
  `tmp/remote/billet-mac-20261213-161758.log`, `-163512.log`,
  `-165217.log`; note in `blt show B129` at `2026-12-13 16:09:25 UTC`.
- Expected: the recorded text or the normalizer must not depend on GNU
  mkdir stderr, so the shell run passes on macOS, as G4 already does for
  B153.

### 2-3 (P1) Windows goldens fail: loop file location and the renamed Next line

- Kind: rare system
- Where: `tests/golden/loop/session/one`, `session/one-e1-rust`,
  `session/start-status` (call 32), `work/profile`, `work/refusals`,
  `work/run`
- Problem: Two problems. (a) The recipes write the loop file at the Linux
  XDG path (`<case>/xdg/config/blt/loop.json`), but the Rust binary on
  Windows reads `%APPDATA%\blt\loop.json`, so `session one`, `work
  --profile` and `work` report a wrong or missing loop file. (b) The
  `designer` old-name refusal prints
  `Next: ... <home>/loop/bin/blt-loop.exe ...`, but the recorded expected
  says `<home>/loop/bin/loop`; the A4 "bin/loop.exe counts as bin/loop"
  rule is not met for this path.
- Reproduce: `cargo test --locked --test loop_golden` on `billet-win`
  (log `tmp/remote/billet-win-20261213-161758.log`; note in
  `blt show B129` at `2026-12-13 16:09:25 UTC`).
- Expected: the golden recipe or normalizer maps the loop file location
  for Windows (E5), and the renamed `Next:` line uses `loop` on Windows
  (A4).

## Verified claims

- Code state: `git status` in `/config/workspace/Billet-b129` matches the
  handoff fingerprint; no file changed by me.
- `cargo test --locked --quiet`: pass, 577 tests (the lib, `blt-loop`,
  `cli` and `loop_golden` targets), matching the handoff.
- `cargo fmt --check`: pass. `git diff --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc
  -- -D warnings`: pass.
- Golden coverage read: `work/usage`, `work/run`, `work/profile`,
  `work/refusals`, `session/usage`, `session/one`, `session/probe`,
  `session/start-status`, `session/worker` cover the stage 13 forms and
  refusals the handoff lists. `session/start-status` pairs `status` and
  `session start` on the same registry shapes (the P5 table test).
- P5: `status.rs` `open_optional_next` and `session start` both call
  `SessionState::start_block` (the one start check of Done when 3).
- Mutant: in a temp copy I changed `src/loop/session_state.rs` line 470 to
  `let failed = false;`; `cargo test --bin blt-loop
  start_block_ignores_an_extra_report_when_the_last_session_failed` fails
  with "a failed last session leaves the role open for retry". So the
  retry-after-failure behavior is tested. The copy was removed and the
  worktree stayed unchanged.

## Not verified

- `cargo +1.89 test --locked`: not re-run here (long); the handoff claims
  577 passed.
- The handoff's "gone-role test passed 20 of 20" loop: not re-run; I ran
  the full suite once.
- Findings 2-2 and 2-3 come from the navigator's remote runs (logs in
  `tmp/remote/`), not from a run I started; the exact bytes were read from
  those logs.
