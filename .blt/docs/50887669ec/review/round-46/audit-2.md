# Audit: B129, round 46 (2)

## Verdict

no findings

## Code state

Matches the handoff. `git rev-parse HEAD` in
`/config/workspace/Billet-b129` is
`b7bb02dd7f0443b63d4f99bcf21b6acc6a35c7b3`; `git status --short` shows the
same modified and untracked files as the handoff fingerprint (diff
`324443644221`, untracked `d4f3b2724067`). I changed no file.

## Findings

None.

## Verified claims

- D1 change: `tests/golden/loop/session/git-failure-after-start/recipe.json:4`
  sets `skip_shell_macos: true`. `tests/loop_golden.rs:1028-1030` computes
  `shell_required` only when `cfg!(target_os = "macos") && skip_shell_macos`
  is false, so the shell replay is skipped only on macOS. `ported: true`
  keeps the Rust hand-off there (`tests/loop_golden.rs:1038`). On Linux the
  flag is a no-op, so the recorded bytes still replay against both the
  shell and the hand-off.
- The means is the one the round 45 decision named: `skip_shell_macos` is a
  harness field that already exists and is used by
  `renamed/unix-path-line-break`, `config/unix-program-path-line-break` and
  `archive/no-summary-final-lf`.
- The cause the developer wrote is consistent with the code. The 1.5.0
  shell builds the `tmp=` line with `tmp=$(mktemp -d)`
  (`git show v1.5.0:loop/bin/loop`, line 8049), which on macOS writes the
  real `/var/folders/.../T/tmp.*` path and not the sandbox `TMPDIR`. The
  Rust binary uses `env::var_os("TMPDIR")` and then canonicalizes it
  (`src/loop/session/process.rs:62-63`), so its `tmp=` line matches the
  recipe's `<tmp>/` rule on every system. The normalizer rule that failed
  is `recipe.json:171-174` (`before: "tmp=<tmp>/"` on `sessions/01/info`),
  exactly the line the handoff names.
- Gates: `cargo fmt --check`, `git diff --check`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` pass.
- `cargo test --locked --quiet --test loop_golden`: 31 passed, 0 failed
  (Linux; this case runs shell and hand-off there).
- `cargo test --locked --quiet --test cli` with no `blt` on `PATH`:
  488 passed, 0 failed.
- No mutant needed: the round changes only a recipe flag (test
  configuration), not product behavior, so the rule for text, documents or
  configuration applies. The macOS skip path is checked by the navigator's
  remote run, not a Linux probe.

## Not verified

- Native macOS and Windows golden runs: I did not run them. The navigator's
  round 46 note in `blt show B129` (`2026-12-13 19:45:26 UTC`) reports
  `billet-win` green (cli 75, golden 20) and `billet-mac` goldens green 3 of
  3 on this fingerprint (full run 1 red only in the known B160 flake).
- `cargo +1.89 test --locked` and the Windows clippy target: not re-run
  here (long); the handoff claims 577 passed and the msvc Clippy pass.
