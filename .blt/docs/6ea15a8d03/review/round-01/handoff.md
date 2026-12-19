# Handoff: B211, round 01

## Summary

Isolated `XDG_CONFIG_HOME` in the remaining test commands that run the
installer or `blt-loop`. The two tests that wrote to the person's
`opencode` directory were `loop_install_alias_refuses_bad_names_without_changes`
and `loop_install_alias_late_conflict_rolls_back`. The fix also isolates
`loop_install_places_the_pi_skill_when_needed` and
`loop_warns_when_the_versions_of_the_skill_and_blt_differ`, which could
read or replace an existing OpenCode skill in the person's config.

## Changes

`tests/cli.rs`:
- Removed `XDG_CONFIG_HOME` from installer and `blt-loop` commands in
  `Closer::shell`, the Pi installer tests, the version warning tests,
  the installer alias tests, `loop_install_checks_the_blt_loop_next_to_blt`,
  `loop_install_uninstall_without_blt_on_path_from_checkout`,
  `loop_install_warns_when_gh_is_missing`, and `loop_version_flag_prints_the_package_version`.
- Gave `Closer::shell` its own temporary `XDG_CONFIG_HOME`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Done when: full suite with a new empty `XDG_CONFIG_HOME` passes and leaves it empty | `XDG_CONFIG_HOME=/config/workspace/Billet/tmp/b211-xdg-full cargo test --locked`: exit 0; 922 passed, 0 failed, 1 ignored; `find /config/workspace/Billet/tmp/b211-xdg-full -mindepth 1` printed nothing. |
| Full suite without `XDG_CONFIG_HOME` | `env -u XDG_CONFIG_HOME cargo test --locked`: exit 0; 922 passed, 0 failed, 1 ignored. |
| Leaking tests no longer touch the person's config | `tests/cli.rs:33843` `loop_install_alias_refuses_bad_names_without_changes` and `tests/cli.rs:34173` `loop_install_alias_late_conflict_rolls_back` passed with a fresh XDG directory and left it empty. |
| Existing OpenCode skill stays unchanged | With a fake `opencode/skills/blt-loop/SKILL.md` in `XDG_CONFIG_HOME`, the four changed tests `loop_install_alias_refuses_bad_names_without_changes`, `loop_install_alias_late_conflict_rolls_back`, `loop_install_places_the_pi_skill_when_needed`, and `loop_warns_when_the_versions_of_the_skill_and_blt_differ` exited 0 and left the file byte-identical. |
| Installer and `blt-loop` commands isolated | `tests/cli.rs:11964`, `18719`, `18772`, `32808`, `33010`, `33335`, `33502`, `33843`, `33932`, `34173`, `34245`, `34300`, `34906`, `40031` now remove or set `XDG_CONFIG_HOME`. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `XDG_CONFIG_HOME=/config/workspace/Billet/tmp/b211-xdg-full cargo test --locked`: pass, 922 passed, 1 ignored; directory stayed empty.
- `env -u XDG_CONFIG_HOME cargo test --locked`: pass, 922 passed, 1 ignored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b211
Branch: b211-keep-the-test-suite-out-of-the-person-s-xdg-config-home
Fingerprint: HEAD 19bd2b5c40fefa29e117e38a8881d32e6e234497 diff 09f223305fbd untracked e69de29bb2d1
Change: 254a5496d22163c4f9039007b4fd906ad94020fb
Change base: 19bd2b5c40fefa29e117e38a8881d32e6e234497
Change tree: 73b75dea0bb6c510e4bf8c4b20a123483cfd5be1
