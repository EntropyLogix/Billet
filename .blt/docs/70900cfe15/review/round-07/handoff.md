# Handoff: B157, round 07

## Summary

Read the skill front matter `name` as a YAML mapping, matching how Codex
extracts and parses `SKILL.md`, instead of matching a few text forms. The
conflict scan still skips installer-owned aliases and keeps the same roots
and checks.

## Changes

- `src/loop/skill.rs:538-1527`: replace the line-prefix name reader with a
  YAML front matter reader. It extracts front matter delimited by `---` like
  Codex, parses block and flow mappings, quoted and plain keys and values,
  double-quoted escapes, block scalars, tags, comments, nested values, and
  multiline scalars; it defaults missing or empty names to the directory
  basename and collapses whitespace like Codex. `skill_name_conflict` keeps
  skipping `is_our_alias` directories at `src/loop/skill.rs:1516`.
- `tests/cli.rs:26176-26264`: extend the existing contract test with
  `"name": quick-check` in `task-folder`, a plain name case in `plain-folder`,
  a flow mapping in `flow-folder`, and the nested quoted name case; each
  alias refusal checks exit 1, the refusal message, `Next:`, and unchanged
  home and project trees.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: read the front matter name as Codex does | `src/loop/skill.rs:538-1503` parses the front matter YAML mapping name. `tests/cli.rs:26176-26264` (`loop_install_alias_refuses_skill_name_from_skill_file`) passes with `"name": quick-check`, plain `name: plain-check`, flow `{name: flow-check, ...}`, and nested `name: "nested-check"`. |
| D1: refusal exits 1 with `Next:` and leaves home and project trees unchanged | The test at `tests/cli.rs:26229-26259` asserts exit 1, `refusing alias`, `another installed skill`, a `Next:` line, and equal home and project trees for each alias. |
| D1: Codex `skills/list` shows one enabled `quick-check` before and after | In a fresh home with `"name": quick-check` in `.agents/skills/task-folder/SKILL.md`, `codex app-server` `skills/list` returned 1 enabled `quick-check` (task-folder/SKILL.md), 0 errors; `loop/install.sh --codex --alias=quick-check` exited 1, printed `Next: /config/workspace/Billet-b157/loop/install.sh --alias NAME`, left home and project trees unchanged; `skills/list` after returned the same 1 enabled `quick-check` and 0 errors. |
| D1: existing plain and nested name cases still pass | `tests/cli.rs:26176-26264` covers plain `name: plain-check`, quoted `name: "nested-check"` in `group/nested`, and quoted key `"name": quick-check`; the whole test passes. |
| D1: installer-owned alias updates still work | `tests/cli.rs:25857-26069` (`loop_install_alias_files_and_removal`) and `tests/cli.rs:26071-26173` (`loop_install_alias_refuses_bad_names_without_changes`) pass; `skill_name_conflict` skips `is_our_alias` at `src/loop/skill.rs:1516`. |
| Contract notes | None. |
| README gates | See below. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 lib, 47 blt-loop, 505 cli passed (1 ignored of 506), 22 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- `sh -n install.sh`, `sh -n loop/install.sh`, `git diff --check`: exit 0.
- Manual probe: fresh home with `"name": quick-check` in `task-folder/SKILL.md`; Codex `skills/list` before and after install alias refusal showed one enabled `quick-check` and 0 errors; installer exited 1 with `Next:` and changed no home or project files.
- Manual probes of quoted, single-quoted, escaped, flow, block scalar, tagged, explicit-key, nested scalar, null fallback, nested map trap, block scalar trap, comment trap, and multiline quoted/flow traps exited as expected and changed no files on refusal.
- Not run: native Windows PowerShell 5.1, macOS or Windows install runs; live model call of an alias skill.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff b5c799248efc untracked af3d50396506
