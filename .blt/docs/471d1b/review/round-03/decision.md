# Decision: B16, round 03

## Verdict

changes needed

## Changes

### D1 (P3) Test the installer's Antigravity scope options

- Change: Extend the installer test so that it runs `crew/install.sh --agy` and `crew/install.sh --uninstall --agy` in its temporary HOME, and so that the existing `--claude` and `--codex` runs also check the Antigravity directories. Do not change the installer's behavior.
- Where: `tests/cli.rs` (`crew_install_and_uninstall`); the behavior under test is in `crew/install.sh` (argument parsing at lines 120-122).
- Done when: The test asserts that `--agy` installs `~/.gemini/antigravity-cli/skills/blt-crew` and `~/.gemini/config/skills/blt-crew` and nothing under `~/.claude/skills` or `~/.agents/skills`; that `--uninstall --agy` removes exactly those two directories; and that `--claude` and `--codex` leave both Antigravity directories absent. Two temporary mutants must each make it fail: (a) `--agy|--antigravity) codex=no ;;` (so `--agy` also installs Claude Code), and (b) `--claude) codex=no ;;` (so `--claude` also installs Antigravity). The current tree passes it.

### D2 (P3) Test the SKILL.md frontmatter `name`

- Change: Add an assertion that the frontmatter of `crew/SKILL.md` has a `name` field equal to `blt-crew`, the directory name the installer uses for every client (the Agent Skills format that `agy` loads requires the name to match the skill directory). Do not change `crew/SKILL.md`.
- Where: `tests/cli.rs` (`crew_shows_people_only_the_usage_forms`, next to the existing `description` and `argument-hint` checks).
- Done when: A temporary mutant changing `name: blt-crew` to `name: blt crew`, and another removing the `name:` line, each make the targeted test fail, and the current tree passes it and the full test suite.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-3 | The person exempted B16 from the linked-worktree rule: the work started before the rule was added in `075ed7f`. When integrating, only the B16 files are committed. Do not move the work. |
| Mutant m1c (README sentence on `~/.agents/skills`) | The contract does not require this sentence in the README; no change. |
| Mutant m3f (Antigravity fallback paths in `crew/SKILL.md`) | Not a contract point; the installer always links `blt-crew` into a PATH directory; no change. |
| Mutant m3h (`sed` substitution for the Antigravity CLI path) | Equivalent mutant: the path is always under `$HOME`, so the substitution is the identity; no change. |
| Mutants m4c, m4d (other `agy` mentions in `crew/README.md`) | The required sentence is already protected by the round-02 D1 assertion; no change. |

## Decided by the person

- lead-3: B16 is exempt from the linked-worktree rule in AGENTS.md; the work stays in the main checkout.

## Sources

- `blt show B16`
- `.blt/docs/471d1b/review/round-03/handoff.md`
- `.blt/docs/471d1b/review/round-02/decision.md`
- `.blt/docs/471d1b/review/round-03/audit-lead.md`
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`
- Mutants m1a-m4d in a temporary copy of the tree
- `agy -p "/blt-crew status B1"` and `agy -p "/blt-crew dev B1"` in a temporary project; `~/.gemini/antigravity-cli/log/cli-20261129_182047.log`, `cli-20261129_175131.log`
