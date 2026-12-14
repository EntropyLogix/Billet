# Audit: B129, round 47 (2)

## Verdict

changes needed

## Code state

Matches the handoff. `git rev-parse HEAD` in `/config/workspace/Billet-b129`
is `b7a5f2f2414aa23754dac777f376d973cc0dcc81`; `git status --short` shows the
same modified and untracked files as the handoff fingerprint (diff
`b4b5d3442fbe`, untracked `f1489cbc4932`). I changed no file in the
worktree.

## Findings

### 2-1 (P2) macOS golden red: session/launch-prompts lacks skip_shell_macos

- Kind: rare system
- Where: `tests/golden/loop/session/launch-prompts/recipe.json` (tmp rules
  at lines 143, 159, 181, 198, 222, 246; no `skip_shell_macos`)
- Problem: The new case writes the session `tmp=` line into
  `sessions/01/info`, but has no `skip_shell_macos`. On macOS the 1.5.0
  shell builds that line with `mktemp -d`
  (`git show v1.5.0:loop/bin/loop`, line 8049), which writes the real
  `/private/var/folders/...` path, not the sandbox `TMPDIR`. The normalizer
  rule `before: "tmp=<tmp>/"` then finds no anchor ("temp anchor not
  found"). The round 45 case `session/git-failure-after-start` has the same
  line and the same macOS fault, and it carries `skip_shell_macos: true`
  (recipe.json:4) for this reason. The Rust hand-off replay is not affected:
  `src/loop/session/process.rs:62-63` takes `TMPDIR` and canonicalizes it,
  so its `tmp=` line matches the rule on every system.
- Reproduce: Run the golden suite on macOS; the shell replay of
  `session/launch-prompts` fails at call 0, normalize rule 2. Evidence:
  navigator note 2026-12-13 22:31:24 UTC in `blt show B129`, logs
  `tmp/remote/billet-mac-20261213-{224213,230659}.log`.
- Expected: The golden suite passes on macOS. The shell replay of this case
  must be skipped on macOS (the `skip_shell_macos` field that
  `session/git-failure-after-start` already uses), because it is a known
  1.5.0 shell-only macOS difference; the Rust hand-off replay stays and
  passes.

## Verified claims

- D1 change: no product code or prompt text changed. `git diff --stat` in
  the worktree touches only `tests/golden/loop/**` and `tests/loop_golden*`
  files; no `src/`, `loop/`, or `Cargo.toml` change.
- Three new recorded cases (`design/worktree`, `session/launch-prompts`,
  `work/skill-paths`) and five extended (`audit/review-worktree`,
  `dev/worktree`, `receive-audit/accepted-and-cache`,
  `receive-audit/workflow`, `receive/take-accepted`). The new cases all have
  `"source": "recorded"` and `"ported": true`; no new `written` case.
- Stub capture: `tests/loop_golden/stub.rs` parses `BLTSTUB3` and writes the
  captured bytes from stdin, the last argument, or the argument after a
  `--flag`; `tests/loop_golden/stubs.rs` writes the capture fields. The
  captured prompt files are entries in `expected.json`, so the golden replay
  compares them byte for byte. `loop_goldens` passes.
- Coverage test: `tests/loop_golden/prompts.rs` maps all 20 role files, all
  7 template files, `SKILL.md`, and the README loop section to a recorded
  witness, and `fill` fails on any unvalued `{{NAME}}`. Both coverage tests
  pass (`cargo test --locked --quiet --test loop_golden prompt`: 2 passed).
- Mutants: my own mutant (a new file `loop/roles/unrecorded-role.md` in a
  copy) makes `all_prompt_sources_have_recorded_output` fail with
  `loop/roles/unrecorded-role.md: no recorded case`. The built-in mutant
  test `prompt_coverage_rejects_missing_witnesses` also passes (it drops the
  designer role, the design template, the SKILL paths, the README loop
  output, and an unrecorded `{{NAME}}`, one at a time).
- SKILL.md witness: the code prints only SKILL.md paths
  (`src/loop/config.rs:589-604`; `git show v1.5.0:loop/bin/loop` lines
  7504-7513), never its body, so the coverage test's path check is the right
  witness.
- Gates: `cargo fmt --check` and `git diff --check` pass;
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passes;
  `cargo clippy --locked --quiet --all-targets --target
  x86_64-pc-windows-msvc -- -D warnings` passes.
- `cargo test --locked --quiet`: 579 passed (13 lib + 45 blt-loop + 488 cli
  + 33 loop_golden). `cargo +1.89 test --locked --quiet`: 579 passed.
- `cargo test --locked --quiet --test cli` with no `blt` on `PATH` (blt
  removed via a temp bin dir): 488 passed.

## Not verified

- Native macOS and Windows runs by me. The navigator's round 47 note in
  `blt show B129` reports `billet-win` green (cli 75, golden 22) and
  `billet-mac` red on `session/launch-prompts [shell]` (finding 2-1) plus
  one cli timing flake (`loop_receive_signal_during_take_cleans_up`).
- The ubuntu CI red in `session/one-e1` (navigator note 21:20 UTC, "mkdir:
  Already exists") is a stage 13 CI text issue the navigator flagged for the
  lead; it is not from this round's diff, so I did not audit it.
- "No push, no CI run, no install from the branch": I did not re-run them;
  the worktree has no new commit (HEAD is still `b7a5f2f`), which is
  consistent with the claim.
