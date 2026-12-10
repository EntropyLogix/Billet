# Audit: B129, round 02 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B129` and `blt-loop status B129`: `Code: matches the handoff (HEAD 67a8f6bf3caef0d7bcd782ddabf8b9c58866b904 diff 7ed4483f62ff untracked 6e910128862b)`. Stage 0, against the branch base (`main` 67a8f6b): `.gitattributes` (`tests/golden/** -text`) and the new `tests/loop_golden.rs`, `tests/loop_golden/*.rs`, `tests/golden/loop/usage/no-args/*`. Probes and mutants ran in a clone in the scratch folder, not in the worktree; `git status --short` of the worktree is the same after the audit.

## Findings

None.

## Verified claims

- Gates (run in the worktree): `cargo fmt --check` 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` 0; `cargo test --locked --quiet` 0 (13 + 430 + 11 passed); `cargo +1.89 test --locked --quiet` 0 (13 + 430 + 11). `cargo check --locked --quiet --target x86_64-pc-windows-msvc --test loop_golden` 0. `git diff --check` 0. `git check-attr text -- tests/golden/loop/usage/no-args/expected.json`: `text: unset`.
- Previous decision, each item (read, run, and a mutant in the clone; only the named test):
  - D1: `tests/loop_golden.rs:723-745` records the recipe of round 01 lead-1 two times, checks exit 0 and the exact stderr `blt-loop: the skill is 1.5.0, blt is 1.5.1; install the skill again: ~/loop/install.sh`, checks the same bytes, then replays against the work tree script. Record and replay both use `HOME/loop` with `VERSION` 1.5.0 (`set_up_mode`, lines 346-383; `extract_release` into `sand.home`, line 540). Mutants: `VERSION` written only on record: caught; no `VERSION`: caught. The no-args recipe stubs `blt --version` as `blt 1.5.0` (read).
  - D2: `tests/loop_golden/normalize.rs:21-34` has no `~` entry; the test at `tests/loop_golden.rs:1019-1036` expects `<home>/x ~/x <home>\x ~\x ~ lone ~x`. Mutant: `~` as a HOME root (the likely old form): caught. A first mutant that added `~/` as a root changed nothing, because the path-byte rule (`find_bounded`) does not match before `x`; so it was not a real mutant.
  - D3: `recorder_refuses_changed_release_script` (line 749) runs `record_case` with a repo whose `v1.5.0` holds another script; it checks the error and that no `expected.json` exists. Mutant: no `verify_release_script` call in `release_script`: caught.
  - D4: `recorder_keeps_written_expected` (line 775) runs `run_recipe` in record mode on a `written` case. Mutant: record `written` cases: caught. Probe: a `written` case in `tests/golden/loop/probe/` with `BLT_LOOP_GOLDEN=record` kept `[]`; a replay then fails with `case needs the Rust blt-loop binary but none is built`.
  - D5: `recorded_case_runs_against_shell` (line 792) expects `shell-replay [shell]: 1 calls, expected 0`. Mutants: no `Mode::Shell` push: caught; shell needed only for ported cases: caught. `modes` (lines 577-608) refuses with `recorded case needs shell replay` and `case has no replay mode` (read).
  - D6: `unexpected_tool_call_fails_case` (line 805) expects the exact `unexpected tool call` error for `blt --version` with no reply. Mutant: no `stubs::violations` check: caught.
- Stage 0 check of `## Steps` (probe): in the clone, `BLT_LOOP_GOLDEN=record ... loop_goldens` two times; each time `expected.json` has the same bytes as the worktree's, and replay passes (11 passed). Two `cargo test --test loop_golden` at the same time both pass.
- Points with no new mutant this round: the normalizer kinds, commit names, snapshot, stub and record-only-on-Linux. Their code did not change in a way that touches them, and round 01 mutants for them were caught; `cargo test` still passes.
- Contract notes: the handoff lists each note item of Done when 3 as not done in stage 0, with its stage (2 and 13; 3; 1 and a later registry case). This is the plan of `## Steps`, so no finding.
- AGENTS.md comments: the only comment is `tests/loop_golden/sandbox.rs:81-82` (a git rule the code can not show), as in round 01.
- Handoff "Done when 1, 3, 5-9; G5: not verified in stage 0": right for stage 0; no command is ported and no Rust binary exists.

## Not verified

- macOS and Windows runs of `loop_golden` (only a Windows compile check here). Confirm with the person's CI.
- From stage 1 on: `set_up_mode` writes `VERSION` 1.5.0 also for the hand-off mode, but the Rust binary takes its built-in version (A5, E6). When `Cargo.toml` is 1.5.1, the version warning case may differ between shell and hand-off. Stage 1 must show how E6 is handled in that case.
- A commit id printed without a `commit` rule stays as printed (round 01). A later stage's case would show whether this hides a difference.
