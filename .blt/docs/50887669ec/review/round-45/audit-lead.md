# Audit: B129, round 45 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B129`: matches the handoff (HEAD
`b7bb02d` diff `324443644221` untracked `c95efce62c11`). After my runs,
`blt-loop fingerprint` in the worktree gives the same value and
`git status --short` the same 15 entries.

This is a fix round of stage 13 (`work`, `session`), Q3. I read the diff
of the worktree against `b7bb02d` (the stage 12 commit) for the files the
handoff names, and the navigator's remote logs of this round.

## Findings

### lead-1 (P1) macOS: new golden `session/git-failure-after-start` is red

- Kind: normal use
- Where: `tests/golden/loop/session/git-failure-after-start/recipe.json`
  (call 0, `normalize[2]`: the `info` rule with `before` `tmp=<tmp>/`).
- Problem: the case that round 44 D3 asked for ("a `git` failure after a
  successful `session start`") fails on macOS in all 3 of the navigator's
  full runs of this round:
  `session/git-failure-after-start [shell] call 0 normalize[2]: rule temp anchor not found`.
  `cargo test --locked` is red on macOS (golden harness 27 passed, 1
  failed); CLI 467 passed. Linux and Windows are green (Windows runs no
  shell side). It is the only case of stage 13 whose call starts a real
  worker and takes a snapshot of the session `info` file, so it is the
  only one with a `tmp=` line from the 1.5.0 `mktemp -d` (1.5.0 line
  about 8050: `tmp=$(mktemp -d)`; `printf 'tmp=%s\n' "$tmp"`). On macOS
  the value is not under the case `TMPDIR` spelling that the normalizer
  knows, so the rule finds no anchor.
- Reproduce: `tmp/remote/billet-mac-20261213-182119.log:596`,
  `-183758.log:595`, `-185450.log` (same line); navigator note
  2026-12-13 18:11:42.
- Expected: the case passes on macOS with no change of its Linux
  recorded bytes; the Rust side of the same point (Git failure after a
  start: second `session start` exits 2, prints no running supervisor
  run, changes no files; first start writes the `info` file with
  `tmp=<tmp>/<temp>`) still runs on macOS. Use a means the harness
  already has (G5 `skip_shell_macos`, or a normalizer rule of G4 that
  covers the macOS form of the 1.5.0 value), and say in the handoff what
  the 1.5.0 shell writes there on macOS. Done when green on `billet-mac`
  in the navigator's runs after the handoff.

## Verified claims

Round 44 decision items:

- D1 (macOS `-e1` cases): done. `session/one-e1`,
  `session/start-status-e1`, `work/refusals-e1` have
  `"linux_only": true` (read in `recipe.json`); the `-e1-rust` partners
  are `written` with no OS filter. The three mac logs of this round no
  longer name these cases; the only red case is lead-1.
- D2 (Windows `APPDATA`, old name entry): done. Every `session/` and
  `work/` recipe that writes `xdg/config` sets `APPDATA` (grep: `one`,
  `one-e1`, `one-e1-rust`, all `work/*` but `usage`).
  `session/start-renamed-role/recipe.json:4` has `"entry": "loop.exe"`;
  `expected.json:5` records `Next: env -u BLT_DIR <home>/loop/bin/loop.exe
  session start B1 design`. `billet-win-20261213-182119.log:160,187`:
  cli 75 and golden harness 20 passed.
- D3 (missing cases): the cases exist and pass on Linux in shell and
  hand-off replay (`work/empty-run`, `work/foreign-run`,
  `work/foreign-run-e1-rust`, `session/git-failure-after-start`,
  `session/start-role-gates`); I read `start-role-gates/expected.json`
  (three exit-2 refusals, exact stderr, no files) and
  `empty-run/expected.json` (status, refused `session start`, `work`
  with `base=0`). The handoff names each refusal with no case and its
  reason. Not done on macOS: lead-1.
- D4 (empty count): done. `src/loop/session_state.rs:522-525`
  `run_rounds` gives `None` when `base` is missing or empty;
  `src/loop/work.rs:308-314` prints it as empty; `work.rs:114-118` and
  `session.rs:444-449` do not stop on `None`.

Gates (my runs in the worktree, quiet output):

- `cargo fmt --check`: 0. `cargo clippy --locked --all-targets -- -D
  warnings`: 0. Same with `--target x86_64-pc-windows-msvc`: 0.
  `git diff --check`: 0.
- `cargo test --locked`: 0, 577 passed. `cargo +1.89 test --locked`: 0,
  577 passed.
- `PATH=<stable toolchain>/bin:/usr/bin:/bin cargo test --locked --test
  cli` (`command -v blt` empty): 0, 488 passed.

Mutants (temp clone at `b7bb02d` with the worktree files copied in, only
`session/`, `work/` and `usage/no-args` goldens kept; baseline green):

- M1 (D4) `run_rounds` reads a missing `base` as 0 again: caught by
  `work/foreign-run-e1-rust [rust] call 1`.
- M2 (D3) `session start ID audit` on an issue claimed by the developer
  loses its own refusal (arm removed, falls to the "audited while in
  review" text): caught by `session/start-role-gates [handoff] call 1`.
- No mutant: D1 and D2 change only recipes (configuration); the empty
  run and the Git failure cases test code that round 44 already checked
  with mutants M1-M7, and lead-1 is a recipe fault, not product code.

Contract notes: the handoff has QC, `done`, with the case
`session/start-status-e1-rust`; no other `Q` or `CA` point of the
contract is open for this stage.

## Not verified

- Native macOS: what `mktemp -d` of the 1.5.0 script gives on macOS with
  the case `TMPDIR` (for example a value outside `TMPDIR`, or another
  spelling). A run of `session/git-failure-after-start` alone on
  `billet-mac` with the raw `info` file printed would confirm it.
- Native macOS: the Rust side of `session/git-failure-after-start`; the
  shell side fails first in that case.
