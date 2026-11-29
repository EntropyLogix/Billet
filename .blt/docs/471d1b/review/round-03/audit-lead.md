# Audit: B16, round 03 (lead)

## Verdict

changes needed

## Code state

The crew `Code:` line reports `matches the handoff` (HEAD `d4a1af73763cf2d029c3742f3875c7c0eb0f5e68`, diff `024e92b2b363`, untracked `e69de29bb2d1`). All mutants ran in a copy of the tree in a temporary directory; the shared working tree was not changed.

## Findings

### lead-1 (P3) Installer scope options for Antigravity are not protected by tests

- Where: `crew/install.sh:120-122`, `crew/README.md:85-89`, `tests/cli.rs:6502-6636` (`crew_install_and_uninstall`)
- Problem: The round added `--agy` (and the undocumented alias `--antigravity`) and changed `--claude` and `--codex` so that they no longer install the Antigravity copies. `crew/README.md` documents `--claude` as "only Claude Code", `--agy` as "only Google Antigravity", and `--uninstall` combined with `--agy`. No test runs `--agy`, and the `--claude` and `--codex` runs do not check the two `~/.gemini/.../skills/blt-crew` directories.
- Reproduce: In a temporary copy, mutant m3c changes `--agy|--antigravity) claude=no; codex=no ;;` to `--agy|--antigravity) codex=no ;;` (so `--agy` also installs Claude Code); mutant m3d changes `--claude) codex=no; antigravity=no ;;` to `--claude) codex=no ;;` (so `--claude` also writes into `~/.gemini`). With each, `cargo test --locked --test cli` → `45 passed; 0 failed`.
- Expected: The installer test fails for both mutants: `--agy` installs exactly the two Antigravity copies and nothing for Claude Code or Codex, `--uninstall --agy` removes exactly those two, and `--claude` and `--codex` leave both Antigravity directories absent.

### lead-2 (P3) The frontmatter validity required for `agy` is not protected by a test

- Where: `crew/SKILL.md:1-6`, `tests/cli.rs` (`crew_shows_people_only_the_usage_forms`)
- Problem: Contract point 3 requires that the SKILL.md frontmatter is valid for `agy`. The tests check `description` and `argument-hint`, but nothing checks `name`, which the Agent Skills format that `agy` loads requires to be present and equal to the skill's directory name (`blt-crew`).
- Reproduce: In a temporary copy, mutant m3g changes `name: blt-crew` to `name: blt crew` in `crew/SKILL.md`. `cargo test --locked --test cli` → `45 passed; 0 failed`.
- Expected: A test fails when the frontmatter `name` is missing or differs from `blt-crew`, the directory name the installer uses for every client, and passes on the current tree.

### lead-3 (P3) B16 is worked on in the main checkout, not in its own linked worktree

- Where: `AGENTS.md` ("Every issue is worked on its own branch in a linked worktree next to the main checkout (`../Billet-bN`) …"); command `git worktree list`
- Problem: The B16 changes are uncommitted in `/config/workspace/Billet` on `main`, mixed with registry changes of another issue (`.blt/open/79e69e.md`, B18 in review) and untracked documents of other issues. `git worktree list` shows no `../Billet-b16`. The rule was committed in `075ed7f` (2026-11-29 15:30 UTC), after round 01 was handed over (13:31 UTC) and before rounds 02 and 03.
- Reproduce: `git worktree list` → only `/config/workspace/Billet [main]` and `/tmp/Billet-B18`; `git status --short` lists the B16 files as modified on `main`.
- Expected: Decided by the person (see the decision): either the B16 diff moves to a `../Billet-b16` branch created from the current `main` before integration, or the person exempts this issue because the work started before the rule existed.

## Verified claims

- Gates on the current tree: `cargo fmt --all -- --check` → exit 0, no output; `cargo clippy --locked --all-targets -- -D warnings` → exit 0, no warnings; `cargo test --locked` → `11 passed`, `0 passed`, `45 passed`, `0 passed`, no failures.
- Round-02 D1 is done: `tests/cli.rs:6292-6298` reads `crew/README.md`, normalizes whitespace, and asserts “In Antigravity (`agy`), start a role with `/blt-crew dev ID`.”. Mutant m4a removing that sentence → killed, panic at `tests/cli.rs:6295:5`. The sentence is present at `crew/README.md:22`.
- Contract point 1 (README): mutant m1a replacing “does not import `.claude/settings.json` or `.codex/hooks.json`” with “imports `.claude/settings.json`” → killed (`tests/cli.rs:1627`); mutant m1b removing the `agy mcp add blt blt mcp` paragraph → killed (`tests/cli.rs:1625`). Mutant m1c flipping “does not read the global `~/.agents/skills/` copy” to “also reads” survived; the contract does not require that sentence in the README, so it is not a finding.
- Contract point 2 (init): mutant m2a adding `(".agents", "hooks.json")` to `CONFIGS` in `src/integration.rs:8` → killed (`tests/cli.rs:1647`, “blt init must not create an Antigravity hook”).
- Contract point 3 (installer and SKILL.md): mutant m3a omitting the `~/.gemini/config/skills/blt-crew` install → killed (`tests/cli.rs:6515`); mutant m3b omitting the removal of `~/.gemini/antigravity-cli/skills/blt-crew` → killed (`tests/cli.rs:6577`); mutant m3e removing “or Antigravity `agy`” from the explicit-invocation sentence of `crew/SKILL.md` → killed (`tests/cli.rs:6292`). Surviving: m3c, m3d (lead-1), m3g (lead-2). Mutant m3f removing the Antigravity fallback paths from `crew/SKILL.md` survived; the contract does not require them and the installer always links `blt-crew` into a PATH directory, so it is not a finding. Mutant m3h dropping the installer's `sed` substitution for the Antigravity CLI path survived; it is equivalent, because that path is always under `$HOME` and `display` maps it to the identical `~/...` text.
- Contract point 4 (docs): m4a above; mutant m4b removing “In Google Antigravity (`agy`), start a role with `/blt-crew dev ID`.” from `README.md` → killed (`readme_documents_antigravity_integration_contract`). Mutants m4c (dropping the `--agy` line from the install block) and m4d (dropping “or Antigravity (`agy`)” from the explicit-invocation list) in `crew/README.md` survived; the required sentence is protected by m4a, so these are not findings on their own.
- Live `agy` 1.5.20 run (by me) in a temporary Billet project (`git init`, `blt init`, one approved issue B1) with the skill copied to the workspace directory `.agents/skills/blt-crew` and no `.agents/hooks.json`: `agy -p "/blt-crew status B1"` printed the crew status of B1 with `Next: blt-crew dev B1`. Its log `~/.gemini/antigravity-cli/log/cli-20261129_182047.log` shows `expanded slash command "blt-crew" (skill)` and that the agent ran `blt start` first, which only `AGENTS.md` told it to do. `agy -p "/blt-crew dev B1"` left B1 `claimed` by `dev` with `.blt/docs/6caf30/review/round-01/handoff.md` created, then stopped with `RESOURCE_EXHAUSTED (code 429): Individual quota reached`.
- The global CLI skill directory: the log of an earlier run, `~/.gemini/antigravity-cli/log/cli-20261129_175131.log:155`, shows `agy` executing `~/.gemini/antigravity-cli/skills/blt-crew/bin/crew dev B1` from a temporary project. This is log evidence, not a run of mine.

## Not verified

- That `agy` loads the skill from the globally installed `~/.gemini/antigravity-cli/skills/blt-crew` in a run of mine. Installing into the real `~/.gemini` was refused by this session's permission classifier, and the `agy` quota is exhausted (resets in about 123 hours). A person running `crew/install.sh --agy` and then `agy -p "/blt-crew status ID"` in a project without `.agents/skills` would confirm it.
- That `name: blt crew` (mutant m3g) actually makes `agy` reject the skill; lead-2 rests on the Agent Skills format rule that `name` matches the directory name, not on an `agy` run.
