# Handoff: B157, round 09

## Summary

Add the best-effort alias name check line to `README.md` and
`loop/README.md`, per round 08 decision D1. No contract point changes and no
code changes since round 08.

## Changes

- `README.md:167-169`: add "The name check is best effort; the person who
  picks the alias owns any conflict it cannot see." to the alias text.
- `loop/README.md:724-726`: add the same sentence to the alias text that
  repeats the refusal list.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: best-effort line in README; gates pass | `grep -n -i "best effort" README.md loop/README.md` exits 0 with `README.md:167` and `loop/README.md:724`. `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` exit 0. |
| Optional alias installs a second skill next to `blt-loop` for each agent; its `SKILL.md` sends the call to `/blt-loop` with the same arguments, reads `../blt-loop/SKILL.md`, and has the same `allowed-tools` | `tests/cli.rs:25857-26069` (`loop_install_alias_files_and_removal`) passes; `src/loop/skill.rs:900-916` builds the file. |
| With no alias, nothing changes | `tests/cli.rs:25501-25616` (`loop_install_and_uninstall`) passes; no-alias release installs checked by `tests/cli.rs:24516-24576`. |
| Refuse invalid name, built-in name, folder name, and `blt-loop` with `Next:` and no file changes | `tests/cli.rs:26071-26157` passes; `src/loop/skill.rs:597-645` validates the name. |
| Refuse a plain `name:` line with no quotes or one pair of quotes, with `Next:` and no file changes | `tests/cli.rs:26159-26246` passes; `src/loop/skill.rs:544-574` reads only the plain line. |
| No YAML parser: other forms of `name` are not read; no other skill folders are checked | `tests/cli.rs:26247-26266` passes; `src/loop/skill.rs:636-645` loops only `entries(opts)` roots. |
| Update or new install keeps the alias up to date; alias removal exists | `tests/cli.rs:25857-26069` and `tests/cli.rs:26271-26394` pass. |
| README names the option | `README.md:33-34`, `49`, `54`, `135`, `160-169`, `712-713`; `loop/README.md:693-705`, `713-728`. |
| README gates pass | `cargo fmt --all -- --check` exit 0; `cargo clippy -q --locked --all-targets -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (14 lib, 47 blt-loop, 502 cli passed and 1 ignored, 22 loop prompt). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy -q --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked -q`: exit 0; 14 lib, 47 blt-loop, 502 cli passed (1 ignored), 22 loop prompt tests passed.
- `grep -n -i "best effort" README.md loop/README.md`: exit 0; matches at `README.md:167` and `loop/README.md:724`.
- `blt-loop fingerprint`: no untracked file warning (`src/loop/skill.rs` is intent-to-add).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b157
Branch: b157-install-a-local-alias-for-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff ff793b8e7131 untracked e69de29bb2d1
Change: 674eecc8b236fd664575f1c73c283cd0e0ade4ac
Change base: b19c6a7374664ee89cd2dd25374d0a289cf2ea87
Change tree: 1eb0ee5da7942753097b58ef35f4e4b789550a00
