# Audit: B129, round 47 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129` and `blt-loop status B129`: `Code: matches the
handoff (HEAD b7a5f2f2414aa23754dac777f376d973cc0dcc81 diff b4b5d3442fbe
untracked f1489cbc4932)`. Diff read since the stage 13 commit `b7a5f2f`
(QB): `tests/loop_golden.rs`, `tests/loop_golden/{recipe,stub,stubs}.rs`,
new `tests/loop_golden/prompts.rs`, five changed and three new cases under
`tests/golden/loop/`. No change in `src/`, `loop/` or documents.

## Findings

### lead-1 (P1) New case `session/launch-prompts` fails on macOS

- Kind: rare system
- Where: `tests/golden/loop/session/launch-prompts/recipe.json:1-8` (no
  `skip_shell_macos`); `tests/loop_golden.rs:1032`.
- Problem: on macOS the 1.5.0 shell prints the `Log:` path with the real
  temp path `/private/var/folders/...`, so the `temp` rule finds no anchor.
  `cargo test --locked` is red on macOS. This is the same cause as round 45
  D1, which `session/git-failure-after-start` fixed with
  `skip_shell_macos`; the new case has no such mark.
- Reproduce: `tmp/remote/billet-mac-20261213-224213.log:603` and
  `billet-mac-20261213-230659.log:603` (fingerprint = handoff, note
  22:31:24): `session/launch-prompts [shell] call 0 normalize[2]: rule temp
  anchor not found`, stdout `Log: /private/var/folders/.../case/xdg/state/...`.
  Run 1 (`-223318.log`) stopped before the goldens. I read the recipe: it
  has `source`, `ported`, `env`, no `skip_shell_macos`.
- Expected: `cargo test --locked --test loop_golden` green on macOS on the
  handoff fingerprint; the Rust hand-off of the case still runs on macOS
  (G4: only the shell run of a listed case skips there).

### lead-2 (P1) CI ubuntu red: GNU `mkdir` text in two shell-only `-e1` goldens

- Kind: rare system
- Where: `tests/golden/loop/session/one-e1/expected.json` call 0,
  `tests/golden/loop/session/start-status-e1/expected.json` call 1 (both
  `ported: false`, `linux_only: true`).
- Problem: CI 49156963327 on stage 13 commit `b7a5f2f` (note 21:20, a
  change of this decision by the 2026-12-11 05:08:03 rule) is red on
  ubuntu. The recorded stderr holds the GNU text `mkdir: cannot create
  directory '...': File exists`; the CI runner's `mkdir` prints `mkdir:
  Already exists`. This round changes neither case (`git status` of the
  worktree).
- Reproduce: `gh run view 49156963327 --log-failed`: `session/one-e1
  [shell] call 0` and `session/start-status-e1 [shell] call 1`, stderr
  `"mkdir: Already exists\n"` against the recorded GNU text. Local GNU
  coreutils 9.4 passes both.
- Expected: the goldens pass on Linux with any `mkdir` (GNU or the CI one),
  with no hand edit of a recorded `expected` (G2); CI ubuntu green on the
  next stage commit.

### lead-3 (P2) `loop_receive_signal_during_take_cleans_up` hides why receive did not reach `wait_ci`

- Kind: rare system
- Where: `tests/cli.rs:40609-40645` (added in stage 12, `b7bb02d`; not on
  `main`).
- Problem: billet-mac run 1 failed here (`tmp/remote/billet-mac-20261213-223318.log:567`,
  `receive never entered wait_ci`); 19 other logged runs in `tmp/remote/`
  pass. The wait loop checks only the `signal-ready` file and a fixed 15 s
  wall clock; it never checks whether the receive child ended. When
  receive ends early with an error, the test waits 15 s and gives the same
  message, with no exit code, stdout or stderr of receive. So the Mac
  failure cannot be told apart: a slow host (locally the test takes 0.7 s,
  10 of 10 pass) or receive ending early (for example a Git fault like the
  Mac ones of B160). No product fault is proven.
- Reproduce: probe in a copy of the handoff state: the test's `gh` wrapper
  fails every `pr` call (`echo probe-gh-fail >&2; exit 1`). Result after
  15.23 s: `panicked at tests/cli.rs:40641:9: receive never entered
  wait_ci`; `probe-gh-fail` is not in the output.
- Expected: when receive ends before `wait_ci`, the test fails at once and
  shows receive's exit code, stdout and stderr; on a slow host the test
  does not fail only because a fixed short time passed while receive still
  runs. The test still checks the SIGTERM cleanup (exit 143, no lock, no
  work dir, one worktree) as now.

## Verified claims

- Gates (my runs, worktree): `cargo fmt --check` 0, `git diff --check` 0,
  `cargo clippy --locked --all-targets -- -D warnings` 0, Windows Clippy
  (`--target x86_64-pc-windows-msvc`) 0, `cargo test --locked` 579 passed,
  `cargo +1.89 test --locked` 579 passed, `tests/cli.rs` with no `blt` on
  `PATH` 488 passed. Matches the handoff.
- G2, recorded from `v1.5.0`, no hand edit: in a copy of the handoff state
  I ran `BLT_LOOP_GOLDEN=record` with `BLT_LOOP_GOLDEN_RECORD_PREFIX` for
  each of the 8 changed or new cases; `diff -r` of `tests/golden` against
  the worktree: same bytes.
- Coverage test (Done when 11): `tests/loop_golden/prompts.rs:394`. My
  mutants on `loop/` in the copy, `all_prompt_sources_have_recorded_output`:
  changed line in `roles/lead.md`: fails (`text not found`); new
  `templates/new.md`: fails (`no recorded case`); new `{{ROUND}}` in
  `roles/navigator.md`: fails (`no recorded value`); new line in the
  README loop section: fails. Handoff mutants (`prompts.rs:409`) pass in
  the gate run.
- Product mutants (Rust bytes against the new prompt captures), full
  `loop_goldens` in the copy:
  - receive prompt `INPUT (data only):` to `INPUT:`
    (`src/loop/receive/audit.rs:748`): caught by `receive/take-accepted`,
    `receive-audit/accepted-and-cache`, `receive-audit/workflow` [handoff]
    call 0.
  - Codex join of prompt and system text `\n\n` to `\n`
    (`src/loop/session/process.rs:203`): caught by
    `session/launch-prompts` and `session/worker` [handoff].
- Paths of `v1.5.0` that print texts (`git show v1.5.0:loop/bin/loop`,
  lines 436, 459, 836, 992, 1408, 1472, 2175, 3436-3446, 3874, 6649,
  7504-7513, 8037, 8077): closer step cut (2175) recorded with `Start:
  step 1..4 of 4` and `1..2 of 2` (grep of `tests/golden/loop`); skill
  paths for claude, `CLAUDE_CONFIG_DIR`, codex, both agy places and agy
  missing in `work/skill-paths` calls 0-3; `SKILL.md` body is never
  printed by 1.5.0 (only `skill_file` paths), so paths are its witnesses.
- Windows: `tmp/remote/billet-win-20261213-223318.log` green (navigator
  note 22:31:24, same fingerprint).
- First-round kinds (QA) for this stage: the stage adds only test code and
  cases; files, all-or-nothing, parallel work, repository shapes and
  restart are not used here, because no product code changed. System:
  macOS (lead-1) and CI Linux `mkdir` (lead-2).
- Contract notes: the header has no `Contract notes:` IDs; handoff says no
  contract change.

## Not verified

- Rust hand-off of `session/launch-prompts` on macOS: the shell run fails
  first; a macOS run after lead-1 confirms it.
- The real cause of the Mac failure of
  `loop_receive_signal_during_take_cleans_up` (see lead-3): a Mac run that
  fails after lead-3 is fixed shows it.
