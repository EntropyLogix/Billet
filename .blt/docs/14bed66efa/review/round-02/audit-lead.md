# Audit: B275, round 02 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B275` and `blt-loop status B275`: `Code: matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff f72e46233418 untracked e69de29bb2d1)`. Read in `/config/workspace/Billet-b275` as the diff against `main` (`git diff $(git merge-base main HEAD)`), no commits on the branch, changes not committed. `git status --short` after the audit shows the same 6 changed files.

## Findings

none

## Verified claims

- Gates (run by me in `/config/workspace/Billet-b275`): `cargo fmt --check` exit 0; `cargo clippy --all-targets --all-features --quiet -- -D warnings` exit 0; `cargo test --all-targets --all-features --quiet` exit 0 (`14`, `0`, `99`, `974 passed; 1 ignored`, `23`, `0`; no failures).
- D1 (bad `about.md` of a non-current chapter does not hide the shared section): read `src/loop/navigate.rs:2483-2517`. `shared_chapter_line` returns `Option`, so no read or parse error reaches the `?` in `print_shared_start`; the old error path is gone. Test `tests/cli.rs:81246-81302` covers `garbage`, missing `about.md` and `chmod 000` and asserts `Chapter:`, the index (`shared:general.home`), the open thread (`Keep visible`) and `Unread foreign messages: 0`; it passed in the full run. Checked by a probe (built `target/debug/blt-loop`, two projects in a temporary directory): `about.md` made a directory gives `- alpha: cannot read .../chapters/alpha/about.md` and the rest of the section; empty `about.md` gives `- delta: the file .../about.md was not made by blt-loop`. Same case group, all kept the section.
- D1 load path: `load` calls `print_start` (`src/loop/navigate.rs:2017`), which calls `print_shared_start` (`:2423`); same code as start, by reading.
- D2 (text rule, no open chapter): `tests/cli.rs:81182-81190` puts a topic and a decision in `shared:alpha`; `:81223-81225` assert they are not in start; `:81227-81241` close all custom chapters and assert no `--- shared chapters ---`. Handoff mutants `text` and `header` not run again by me; the assertions they need are present on those lines.
- D3 (`Chapter:` stays a header line): code at `src/loop/navigate.rs:2133-2145` prints `Chapter:` then the list section, then the index. Probe output: `Notes:`, `Chapter: shared:general (project-wide notes)`, blank line, `--- shared chapters ---`, items, `--- shared index (shared:general) ---`. Test `tests/cli.rs:81198-81222` asserts this order.
- Contract "each with its name and summary on one line, and the command that reads one": probe ran the printed command `blt-loop navigate show chapter shared:alpha` from the other project; exit 0, prints `Chapter: shared:alpha (Alpha notes)` and its index.
- Edge cases on the same path (probes): current chapter `shared:beta` (set with `use` in the other project) is still listed with `alpha`; after `rename chapter shared:alpha shared:delta` the list shows `beta`, `delta` and not the retired name; order is by name (`list.sort()` in `layout`, `:966`).
- Mutants: one, in a copy in a temporary directory. Point "a closed chapter is not listed" (changed test): list a chapter with any `closed` value (`Some((about, _))`, the `Some((_, Some(_))) => None` arm removed). `cargo test --test cli loop_navigator_shared_start_` exit 101, `loop_navigator_shared_start_lists_open_chapters` panicked at `tests/cli.rs:81217:5`. Killed. No other mutants: D1 is checked by probes; D3 is about text order and checked by a probe; documents and snapshots are text.
- Documents: `loop/README.md` and `loop/roles/navigator.md` name the open chapter list, the summary and `show chapter shared:CHAPTER`, in Basic English; snapshots `tests/snapshots/loop/navigate/{start,place}/expected.json` changed with them and pass.
- Contract notes: the handoff says `none`; `blt show B275` has no notes. Nothing missing.

## Not verified

- A chapter directory with mode `000`: start prints `cannot recover .../chapters/delta/.blt-nav-notes-....tmp.new ...: Permission denied` and hides the shared section. This comes from `recover_notes` (`src/loop/navigate.rs:2110`), before the new code, so it is not a regression of this change; to confirm it is old behavior, run the same probe on `main`.
- Tests with `chmod 000` pass only as a user that is not root, like the other 8 such tests in `tests/cli.rs`.
