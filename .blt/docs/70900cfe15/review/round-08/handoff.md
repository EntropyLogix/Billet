# Handoff: B157, round 08

## Summary

Follow the narrowed contract: the alias name check reads only skill folder
names in the skill folders that the installer writes to, and a plain `name:`
line (no quotes, or one pair of quotes) in `SKILL.md` front matter. Remove the
YAML reader and the checks of other skill folders. Keep the alias install,
update, removal, refusals with `Next:`, unchanged files on refusal, and the
install without an alias.

## Changes

- `src/loop/skill.rs:538-595`: replace the YAML front matter reader and the
  recursive scan with `plain_skill_name` and `skill_name_conflict`. A name is
  read only from a plain `name:` line in front matter, with no quotes or one
  matching pair of quotes. Other forms are not read. Folder and name conflicts
  are checked only for direct child skills.
- `src/loop/skill.rs:597-645`: `validate_alias` checks conflict roots only from
  `entries(opts)`, the skill folders the installer writes to. Removed
  `project_root`, `windsurf_skills`, `conflict_roots`, and the extra project,
  Windsurf, Cursor, Devin, Cognition, and other-agent root checks.
- `tests/cli.rs:26159-26267`: test plain, double-quoted, and single-quoted
  plain `name:` lines refuse with exit 1, `Next:`, and unchanged home and
  project trees. Test quoted-key, flow-mapping, and project-root skill names
  are not read and do not block the alias.
- `tests/cli.rs:26071-26157`: remove the Devin and Cognition root refusals
  from the bad-name test. Keep invalid, built-in, folder-name, `blt-loop`, and
  uninstall refusals.
- Remove the three tests for the removed non-written skill roots.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Optional alias installs a second skill next to `blt-loop` for each agent; its `SKILL.md` sends the call to `/blt-loop` with the same arguments, reads `../blt-loop/SKILL.md`, and has the same `allowed-tools` | `tests/cli.rs:25857-26069` (`loop_install_alias_files_and_removal`) asserts the alias file in all four roots, equal `allowed-tools`, `name: bl`, the description and call text, `Read ../blt-loop/SKILL.md and follow it.`, and `Arguments: $ARGUMENTS`. `src/loop/skill.rs:900-916` builds the file. |
| With no alias, nothing changes | `tests/cli.rs:25501-25616` (`loop_install_and_uninstall`) checks each skill root contains only `blt-loop` after a no-alias install, and checks installed files, modes, and command link. `tests/cli.rs:24516-24531`, `24566`, `24576` check a no-alias release install adds no extra skill. |
| Refuse invalid name, built-in name, folder name, and `blt-loop` with `Next:` and no file changes | `tests/cli.rs:26071-26157` checks each refusal exits 1, prints `refusing alias`, has a `Next:` line, and leaves the home tree unchanged. `src/loop/skill.rs:597-645` validates the name, built-ins, and conflicts. |
| Refuse a plain `name:` line with no quotes or one pair of quotes, with `Next:` and no file changes | `tests/cli.rs:26159-26246` checks `name: plain-check`, `name: "double-check"`, and `name: 'single-check'` exit 1 with the refusal and `Next:`, and leave home and project trees unchanged. `src/loop/skill.rs:544-574` reads only the plain line. |
| No YAML parser: other forms of `name` are not read; no other skill folders are checked | `tests/cli.rs:26247-26266` installs aliases matching a quoted-key `"name": quoted-key-check`, a flow mapping `{name: flow-check}`, and a project-root skill `name: project-check`; all succeed and the project tree stays unchanged. `validate_alias` at `src/loop/skill.rs:636-645` loops only `entries(opts)` roots. |
| Update or new install keeps the alias up to date; alias removal exists | `tests/cli.rs:25857-26069` checks rewrite on the same alias and without `--alias`, rename removes the old alias, `--remove-alias` removes only aliases, and `--uninstall` removes aliases and skills. `tests/cli.rs:26271-26394` checks failed updates keep old files. |
| README names the option | `README.md:33-34`, `49`, `54`, `135`, `160-167`, `710-711`; `loop/README.md:693-701`, `713-725`. |
| README gates pass | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 lib, 47 blt-loop, 502 cli passed and 1 ignored, 22 loop prompt); `cargo +1.89 test --locked --quiet` exit 0 (same counts); `sh -n install.sh`, `sh -n loop/install.sh`, `git diff --check` exit 0. |
| Contract notes | None. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 lib, 47 blt-loop, 502 cli passed (1 ignored), 22 loop prompt tests passed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts.
- `sh -n install.sh`, `sh -n loop/install.sh`, `git diff --check`: exit 0.
- Before the last fingerprint, `git add -N src/loop/skill.rs` marked the new work
  file intent-to-add so its full new-file diff is in the fingerprint and no
  untracked file warning remains.

## Disputed

None. Round 07 D1's YAML requirement is superseded by the person's narrowed
contract in the navigator note of 2026-12-16 10:10:56.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 1997cde1c9fa untracked e69de29bb2d1
