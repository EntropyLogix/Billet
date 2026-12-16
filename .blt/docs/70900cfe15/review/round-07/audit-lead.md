# Audit: B157, round 07 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `b19c6a7374664ee89cd2dd25374d0a289cf2ea87`,
diff `b5c799248efc`, untracked `af3d50396506`. `git status --short`
showed no worktree changes from the probes.

## Findings

### lead-1 (P1) The name scan can abort an alias install

- Kind: normal use
- Where: `src/loop/skill.rs:1105-1146`, `1263-1285`, `1342-1368`.
- Problem: The parser reads nested values with no depth limit, even
  when the field is not used to find the name. A skill that Codex
  still loads can make the installer abort before it installs a free
  alias. The install with an alias in Done when is not met.
- Reproduce: In a fresh home, put a `SKILL.md` in
  `~/.agents/skills/task-folder/`. Between `---` lines put `extra: `
  followed by 16,000 `[` characters, `0`, and 16,000 `]` characters,
  then `name: task-check` and `description: A local check.` on their
  own lines. Run `loop/install.sh --codex --alias=unrelated-check`.
  On Linux it exits 134 with `stack overflow` and no `Next:`. The
  home and project trees stay unchanged. Codex CLI 0.177.4
  `skills/list` shows one enabled `task-check` and no load errors.
- Expected: Install the free alias without a crash. If the scan
  cannot check a file safely, stop before writes and print a clear
  error and `Next:`.

## Verified claims

- Round 06 D1: `loop_install_alias_refuses_skill_name_from_skill_file`
  checks exit 1, `Next:`, and equal home and project trees for the
  quoted key, plain name, flow mapping, and nested skill
  (`tests/cli.rs:26176-26264`). The suite passed. In a local probe,
  Codex `skills/list` showed one enabled `quick-check` and no errors
  both before and after the quoted-key refusal. The installer exited
  1 with `Next:` and did not change either tree.
- Round 06 D1 still fails as a whole. The parser discards YAML
  references at `src/loop/skill.rs:1140-1143` and `1291-1294`. With
  `x-label: &label anchor-check`, `name: *label`, and
  `description: A local check.` in `task-folder/SKILL.md`, local Codex
  listed one enabled `anchor-check`. Install with
  `--codex --alias=anchor-check` exited 0, changed files, and Codex
  then listed two enabled skills with that name and no errors. This
  is evidence for the open D1 name check, not a new name or root rule.
- Separate probes checked quoted and escaped text, flow mappings,
  block values, tags, explicit keys, nested values, null fallback,
  comments, and names inside fields other than `name`. The conflicts
  exited 1 with `Next:` and unchanged trees; the other installs
  succeeded.
- A probe in all four roots checked the alias text, `../blt-loop/SKILL.md`,
  `$ARGUMENTS`, and equal `allowed-tools`. Reinstall with the same
  alias and reinstall without the option both restored the tool
  line. Rename and removal worked. The fresh no-alias install matched
  the base installer in paths, modes, link target, and installed bytes
  other than the changed `README.md` and source path in `SOURCE`.
  The comparison used the same binary. The alias and refusal tests
  at `tests/cli.rs:25857-26173` passed. `README.md:160-167` and
  `loop/README.md:713-725` name the option and removal.
- `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets --quiet -- -D warnings`,
  both `sh -n` checks, and `git diff --check` passed.
  `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`
  each passed with 588 passed and 1 ignored.
- No mutants: probes cover the changed name check and alias
  behavior. The skill text and README do not need mutants. The
  handoff has no contract note IDs.

## Not verified

- No native Windows PowerShell 5.1, Git Bash, or macOS install run.
  No live model call of an alias. The agent check used local Codex
  `skills/list`, not a model response.
