# Audit: B76, round 01 (lead)

## Verdict

changes needed: one P3 finding (lead-1). All "Done when" points and the
gates hold.

## Code state

`blt-loop audit B76`: `Code: matches the handoff (HEAD e48756ffa858 diff
7531fd49a743 untracked e69de29bb2d1)`. Audited the worktree
`/config/workspace/Billet-b76`, diff against `main` (e48756f), changes not
committed.

## Findings

### lead-1 (P3) `config ""` starts the configurator in place of the refusal

- Where: `loop/bin/loop:1051` (`role_config`, `case $* in '') ;;`)
- Problem: the new parser looks at `$*`, not at the number of arguments.
  One empty argument gives `$* = ''`, so it is taken as no argument. The
  old code (`[ $# -eq 0 ]`) refused it. The contract says: other
  arguments, refusal `usage: blt-loop config [--show]`, exit 2.
- Reproduce: in a temporary project (`git init`, `blt init`), run
  `loop/bin/loop config ""`: it prints the configurator header and
  instructions, exit 0. (`config --show ""` and `config "" ""` are refused,
  exit 2.)
- Expected: `blt-loop config ""` is refused with
  `blt-loop: usage: blt-loop config [--show]`, exit 2, and a test shows it.

## Verified claims

- Gates, run in the worktree: `cargo fmt --check` exit 0;
  `cargo clippy --quiet --all-targets -- -D warnings` exit 0, no output;
  `cargo test --quiet`: 11, 198 and two 0-test suites, 0 failed.
- Exact `config --show` output for the six states: `tests/cli.rs:15376`
  `assert_eq!` on the whole stdout, cases 1-6 read and match the design
  texts (`Loop file: ... (does not exist)`, `Invoke: off (not set)`,
  `Invoke: off (the loop file is not valid)`, both `Profile: none:` lines,
  `Profile NAME (default)`, `audit-2 ... default effort`, `Problems: none`,
  problem texts of `LOOP_FILTER` and `agent_problems`).
- Exit 0 and empty stderr: `tests/cli.rs:15370` and the next assertion.
- Writes no file: `tests/cli.rs:15377`, `tree_bytes(&s.root)` before and
  after, each case.
- Header has the same block: `tests/cli.rs:15384`, `starts_with` of
  `Role:`, `Root:`, the exact `--show` output, then `Read:`.
- Refusals: `tests/cli.rs:10574` (`config x`), `tests/cli.rs:15391`
  (`config --show x`, `config --shows`).
- `loop_shows_people_only_the_usage_forms`: passed in the full run; usage
  in `loop/bin/loop:48` and `argument-hint`/`description` in
  `loop/SKILL.md` both have `config [--show]`; usage text is the design's.
- Mutants (copy of the worktree in a temporary directory, only
  `loop_config_show_prints_the_settings` run; baseline passes):
  - no agent problems (`problems=` in place of `agent_problems`): caught;
  - ` (default)` never shown: caught;
  - `audit.extra` rows dropped from `PROFILES_FILTER`: caught;
  - `--show*` accepted: caught (`config --shows`);
  - `--show` writes `.blt/show-mark`: caught at `tests/cli.rs:15377`
    ("config --show writes no file").
- Probes (temporary project, `XDG_CONFIG_HOME` and `HOME` in it), no
  mutant needed:
  - loop section of `.blt/config.json` not valid: `Loop mode:` keeps the
    old multi-line form, the rest follows, exit 0;
  - loop file not valid JSON: `Problems:` `- the file is not valid JSON`,
    exit 0;
  - two profiles, `codex` and `agy` in many roles, `audit-2`/`audit-3`:
    rows in file order, each agent problem once (`agent_problems` uses
    `sort -u`), exit 0;
  - `{"invoke":"off"}`: `Invoke: off`, no-profile line, exit 0;
  - outside a registry: the existing refusal, exit 2 (not a loop file
    problem).
- Agent names are only `claude`, `codex`, `agy` (`LOOP_FILTER` checks them
  before `AGENTS_FILTER` runs), so the unquoted word split in
  `settings_block` is safe.
- Docs: `loop/README.md`, `loop/roles/config.md` step 6 changed; no other
  text in `loop/`, `src/`, `README.md` names the old `Loop file: none at`
  or `profiles:` line (grep). Texts are Basic English.
- Contract notes: the header has no `Contract notes:`; nothing to check.

## Not verified

- Windows path of the loop file (`APPDATA`): not changed by this work; not
  run.
- `config --show` without `jq` on PATH: same as the old `config`; not run.
