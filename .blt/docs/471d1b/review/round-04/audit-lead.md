# Audit: B16, round 04 (lead)

## Verdict

accepted

## Code state

The crew `Code:` line reports `matches the handoff` (HEAD `2aa988189875ae2b92138a1964da928898ec6478`, diff `4fb5b3704f10`, untracked `e69de29bb2d1`). All mutants ran in a copy of the tree under the ignored `tmp/` directory with its own target directory; the shared working tree was not changed, and the copy was deleted afterwards. Before the mutants, `diff -r` showed the copy identical to the working tree (excluding `target/` and `tmp/`), and the copy passed `cargo test --locked --test cli` (45 passed).

## Findings

None.

## Verified claims

- Gates on the current tree (run by me): `cargo fmt --all -- --check` → exit 0, no output; `cargo clippy --locked --all-targets -- -D warnings` → exit 0; `cargo test --locked` → exit 0, `11 passed`, `0 passed`, `45 passed`, `0 passed`, no failures.
- Round-03 D1 is done (read in `tests/cli.rs:6561-6631`): `--uninstall --agy` after the full install asserts both Antigravity directories are gone and the Claude Code and Codex `SKILL.md` remain (6561-6567); the `--claude` run with a custom `CLAUDE_CONFIG_DIR` asserts both Antigravity directories are absent (6570-6574); after the full uninstall, `--agy` asserts both Antigravity copies equal the source `SKILL.md` and that `~/.claude/skills` and `~/.agents/skills` are absent or empty (6608-6620); `--uninstall --agy` then removes both (6621-6623); the `--codex --bin=…` run asserts both Antigravity directories are absent (6628-6631). Mutants (in `crew/install.sh`):
  - m3a `--agy|--antigravity) codex=no ;;` (decision mutant a) → killed, `tests/cli.rs:6564`.
  - m3b `--claude) codex=no ;;` (decision mutant b) → killed, `tests/cli.rs:6571`.
  - m3c `--codex) claude=no ;;` (so `--codex` also installs Antigravity) → killed, `tests/cli.rs:6628`.
  - m3d `--agy|--antigravity) claude=no ;;` (so `--agy` also installs Codex) → killed, `tests/cli.rs:6564`.
  - m3e `--uninstall --agy` also runs `remove_skill "$CLAUDE_SKILL"` → killed, `tests/cli.rs:6564`.
  - m3f `--uninstall --agy` no longer removes `~/.gemini/config/skills/blt-crew` → killed, `tests/cli.rs:6563`.
  - m3g, m3h install omits the Antigravity 2.0 copy, resp. the Antigravity CLI copy → each killed, `tests/cli.rs:6522`.
- Round-03 D2 is done (read in `tests/cli.rs:6272-6279`): the frontmatter `name` must equal `Some("blt-crew")`. Mutants in `crew/SKILL.md`: m3i `name: blt crew` → killed, `tests/cli.rs:6273`; m3j removing the `name:` line → killed, `tests/cli.rs:6273`. Mutant m3l unquoting the `description` value (which contains `: `) → killed, `tests/cli.rs:6282`, so the rest of the frontmatter is also checked as valid YAML.
- Contract point 1 (README, `README.md:426-437`): m1a replacing "does not import `.claude/settings.json` or `.codex/hooks.json`" with "imports `.claude/settings.json`" → killed, `tests/cli.rs:1627`; m1b removing the `agy mcp add blt blt mcp` paragraph → killed, `tests/cli.rs:1625`; m1c removing "`AGENTS.md`" from "Google Antigravity (`agy`) reads `AGENTS.md`" → killed, `tests/cli.rs:1625`.
- Contract point 2 (init): m2a adding `(".agents", "hooks.json")` to `CONFIGS` in `src/integration.rs:8` → killed, `tests/cli.rs:1647` ("blt init must not create an Antigravity hook").
- Contract point 3 (SKILL.md invocation): m3k replacing "(Claude Code or Antigravity `agy`)" with "(Claude Code)" in `crew/SKILL.md:18` → killed, `tests/cli.rs:6299`.
- Contract point 4 (docs): m4a removing "In Google Antigravity (`agy`), start a role with `/blt-crew dev ID`." from `README.md:464` → killed, `tests/cli.rs:1625`; m4c changing it to `/blt-crew:dev ID` → killed, `tests/cli.rs:1625`; m4b removing the same sentence from `crew/README.md:22` → killed, `tests/cli.rs:6302`.
- Probe by reading `crew/install.sh:114-126`: combining scope options (`--claude --agy`) turns all three off and prints the usage; this is the same behavior as `--claude --codex` before B16, and `crew/README.md:89` documents combining only with `--uninstall`, so it is not a finding.
- Done-when "in `agy` … a `agy -p` run shows it": verified in round 03 by a live `agy` 1.5.20 run (`.blt/docs/471d1b/review/round-03/audit-lead.md`, logs `~/.gemini/antigravity-cli/log/cli-20261129_182047.log` and `cli-20261129_175131.log`). Round 04 changes only `tests/cli.rs` (handoff claim; `crew/install.sh`, `crew/SKILL.md`, `README.md`, and `crew/README.md` read as described above), so that evidence still applies.
- The person's round-03 decision on lead-3 (exemption from the linked-worktree rule) stands; not reopened.

## Not verified

- That `agy` loads the skill from the globally installed `~/.gemini/antigravity-cli/skills/blt-crew` in a run of mine (carried over from round 03: installing into the real `~/.gemini` is outside this read-only audit). A person running `crew/install.sh --agy` and then `agy -p "/blt-crew status ID"` in a project without `.agents/skills` would confirm it.
