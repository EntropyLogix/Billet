# Audit: B129, round 45 (2)

## Verdict

changes needed

## Code state

Matches the handoff. `git rev-parse HEAD` in
`/config/workspace/Billet-b129` is
`b7bb02dd7f0443b63d4f99bcf21b6acc6a35c7b3`; `git status --short` shows the
same modified and untracked files as the handoff fingerprint (diff
`324443644221`, untracked `c95efce62c11`). I changed no file.

## Findings

### 2-1 (P1) macOS golden: the new `git-failure-after-start` case fails in shell mode

- Kind: rare system
- Where: `tests/golden/loop/session/git-failure-after-start/recipe.json`
  (call 0, the `tmp=<tmp>/` rule on `sessions/01/info`) and
  `expected.json` (recorded from Linux)
- Problem: The case is a D3 addition. On macOS the 1.5.0 shell prints the
  real temp path in `Log:` and in the session `info` file:
  `/private/var/folders/yk/.../T/billet-loop-golden/...`. The sandbox and
  the normalizer use the `TMPDIR` form `/var/folders/...`, so the temp
  anchor is not found and the golden fails. The round 44 D1 fix marked the
  three `-e1` shell cases Linux-only, but this new case has no such
  handling, so the macOS golden run is red again.
- Reproduce: `cargo test --locked --test loop_golden` on `billet-mac`.
  The navigator ran it three times in round 45, all red with
  `session/git-failure-after-start [shell] call 0 normalize[2]: rule temp
  anchor not found`. Logs
  `tmp/remote/billet-mac-20261213-182119.log`, `-183758.log`,
  `-185450.log`; note in `blt show B129` at `2026-12-13 18:11:42 UTC`.
- Expected: the macOS golden run is green. The shell replay of this case
  must not depend on the Linux-only temp path (skip the shell replay on
  macOS as G4 already does for B153, keeping the Rust replay), or the
  normalizer must map the macOS real temp path.

## Verified claims

- Code state: `git status` in `/config/workspace/Billet-b129` matches the
  handoff fingerprint; no file changed by me.
- D1: `session/one-e1`, `session/start-status-e1` and `work/refusals-e1`
  have `linux_only: true`; their `-e1-rust` pairs have no OS filter.
- D2: the loop-file recipes set `APPDATA` to `${CASE}/xdg/config`
  (`session/one`, `session/one-e1`, `session/one-e1-rust`, `work/profile`,
  `work/refusals`, `work/refusals-e1`, `work/refusals-e1-rust`,
  `work/run`, `work/empty-run`, `work/foreign-run`,
  `work/foreign-run-e1-rust`). `session/start-renamed-role` has
  `entry: loop.exe` and its expected `Next:` line uses
  `<home>/loop/bin/loop.exe`; `session/start-status` no longer has the
  `designer` old-name call.
- D3: `work/empty-run` (empty run file), `work/foreign-run`
  (`garbage\nstate=running\n`), `session/git-failure-after-start` and
  `session/start-role-gates` (dev on review, audit on claimed, audit on
  closed) exist with the expected exit codes and stderr. `dev` on a closed
  issue uses the same gate as the `dev` command, which `dev/forms`
  covers (`B3 is closed`), named in the handoff.
- D4: `run_rounds` in `src/loop/session_state.rs:522` returns
  `Option<i64>` and is `None` when the run file has no `base` value; the
  callers (`work.rs:119,312`, `session.rs:444`) show an empty count and do
  not meet the round limit.
- Gates: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D
  warnings` and `git diff --check` pass. `cargo test --locked --test
  loop_golden`: 31 passed. `cargo test --locked --test cli`: 488 passed.
- Mutant: in a temp copy I changed `run_rounds` to fall back to `"0"`
  when `base` is empty (the round 44 bug). `cargo test --locked --test
  loop_golden` fails on `work/foreign-run-e1-rust` with
  `review rounds: 0 of ` where the expected is `review rounds:  of `, so
  the D4 test catches a mutant that gives `0` again. The copy was removed
  and the worktree stayed unchanged.
- D1 and D2 are recipe configuration, not product behavior, so no mutant
  is needed for them (rule: text, documents or configuration need none).
  The D3 cases are checked by their recorded expected bytes.

## Not verified

- `cargo +1.89 test --locked`: not re-run here (long); the handoff claims
  577 passed.
- Native Windows replay: not run by me; the navigator's `billet-win` log
  is green (cli 75, golden 20), which confirms D2.
- Finding 2-1 comes from the navigator's remote runs (logs in
  `tmp/remote/`), not from a run I started; the exact bytes were read from
  those logs.
