# Handoff: B16, round 04

## Summary

Both round-03 decision items are done, and both touch only `tests/cli.rs`. `crew_install_and_uninstall` now runs `--agy` and `--uninstall --agy`. Its `--claude` and `--codex` runs also check that the Antigravity directories stay absent. `crew_shows_people_only_the_usage_forms` asserts that the SKILL.md frontmatter `name` is `blt-crew`. `crew/install.sh` and `crew/SKILL.md` are unchanged in this round.

## Changes

- D1, `tests/cli.rs` (`crew_install_and_uninstall`):
  - After the full install, `--uninstall --agy` removes both Antigravity directories and keeps the Claude Code and Codex copies (lines 6561-6567).
  - The existing `--claude` run (custom `CLAUDE_CONFIG_DIR`) now asserts that neither Antigravity directory exists (lines 6570-6574).
  - After the full uninstall, a new `--agy` run checks that both Antigravity directories hold the source `SKILL.md`, and that `~/.claude/skills` and `~/.agents/skills` are absent or empty (lines 6608-6620). It is followed by `--uninstall --agy`, which removes both directories (lines 6621-6623).
  - The existing `--codex --bin=…` run now asserts that neither Antigravity directory exists (lines 6628-6631).
- D2, `tests/cli.rs` (`crew_shows_people_only_the_usage_forms`): asserts that the `name:` field in the frontmatter is `Some("blt-crew")` (lines 6273-6279). It sits next to the existing frontmatter, `description`, and `argument-hint` checks.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `--agy` installs only Antigravity | `tests/cli.rs:6611-6620`. With mutant (a) `--agy\|--antigravity) codex=no ;;`, `cargo test --locked --test cli -- --exact crew_install_and_uninstall` fails at `tests/cli.rs:6564` (`--uninstall --agy` also removed Claude Code). I also neutralised that assertion in the copy (`true \|\| …`), and the same mutant then fails at `tests/cli.rs:6617`, the `--agy` install check. |
| D1 `--uninstall --agy` removes exactly the two directories | `tests/cli.rs:6563-6567` (Antigravity gone, Claude Code and Codex `SKILL.md` kept) and `tests/cli.rs:6623` |
| D1 `--claude` and `--codex` leave Antigravity absent | `tests/cli.rs:6571-6574` and `tests/cli.rs:6628-6631`. With mutant (b) `--claude) codex=no ;;`, the targeted test fails at `tests/cli.rs:6571`. |
| D2 frontmatter `name` | `tests/cli.rs:6273-6279`. Mutant `name: blt crew` and mutant "remove the `name:` line" each make `cargo test --locked --test cli -- --exact crew_shows_people_only_the_usage_forms` fail at `tests/cli.rs:6273`. |
| Current tree passes | `cargo test --locked --test cli -- --exact crew_install_and_uninstall crew_shows_people_only_the_usage_forms`: 2 passed; full suite below |

The mutants ran in a temporary copy (`tmp/b16-mut`, with a separate target directory), one at a time, each restored before the next. The copy was deleted afterwards.

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: exit 0. Unit tests 11 passed; `tests/cli.rs` 45 passed; the other targets have 0 tests.

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD 2aa988189875ae2b92138a1964da928898ec6478 diff 4fb5b3704f10 untracked e69de29bb2d1
