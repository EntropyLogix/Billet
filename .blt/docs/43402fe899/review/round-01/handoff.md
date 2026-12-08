# Handoff: B115, round 01

## Summary

Added chapters to navigator notes (`general` at the notes root, named chapters under `chapters/NAME/`, `current.md`, `about.md`), added `chapter`, `use`, and `move` commands, required `CHAPTER.` prefixes once chapters exist, updated `loop/roles/navigator.md` and `loop/README.md`, and added tests covering all requirements. Applied the person's review note on `B115`: `Chapter: NAME: TEXT` (colon) in `start` and `use`, and Start step 4 naming the current chapter in `loop/roles/navigator.md`.

## Changes

- `loop/bin/loop`:
  - Updated `usage()` and `NAV_USAGE` with `chapter NAME TEXT`, `use CHAPTER`, `[CHAPTER.]` forms, and `move FROM.TOPIC TO`.
  - Added chapter validation (`nav_chapter_name`, `nav_about_format`, `nav_current_format`, `nav_chapter_dir`, `nav_chapter_exists`, `nav_need_chapter`, `nav_chapter_about`, `nav_index_open_count`), per-chapter checks (`nav_check_chapter`, `nav_check_chapter_summary`), and `nav_layout` support for `about.md`, `current.md`, and `chapters/`.
  - Updated `nav_start` to read `current.md` (default `general`, refuse missing chapter with `Next: blt-loop navigator use general`), print `Chapter: NAME: TEXT`, `--- chapters ---`, `--- index (NAME) ---`, and `--- open threads (NAME) ---` without reading other chapters' `open.md` or `topics/*.md`.
  - Added `nav_chapter`, `nav_use`, `nav_move`, and updated `nav_topic`, `nav_decide`, `nav_open`, `nav_done`, `nav_show`, `nav_index`, and `nav_git`.
- `loop/roles/navigator.md`: updated verbatim from `design.md` with Start step 4 naming the current chapter, `## Chapters`, the loop-role warning in `## In the talk`, and zero example chapter names.
- `loop/README.md`: updated `## Navigator` in Basic English with chapters, `current.md`, new commands, `[CHAPTER.]` forms, `move`, Git reporting, and the loop-role warning.
- `tests/cli.rs`: updated `loop_shows_people_only_the_usage_forms` and `loop_navigator_has_no_notes_language_setting`; added five chapter tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Start with no chapters works as before (even with empty `chapters/` and `about.md`) | `tests/cli.rs:30822` (`loop_navigator_keeps_topics_threads_and_an_index`), `tests/cli.rs:31427` (`loop_navigator_chapters_start_chapter_and_use`) |
| Start with chapters prints `Chapter: NAME: TEXT`, `--- chapters ---` (`general` first, C locale sort, open counts, `(current)`), current index/threads only, without reading other chapters' notes | `tests/cli.rs:31427` (`loop_navigator_chapters_start_chapter_and_use`, including `0o000` permissions on other chapter's `open.md` and `topics/tokens.md`) |
| Missing chapter in `current.md` refuses on start and `use general` recovers | `tests/cli.rs:31427` (`loop_navigator_chapters_start_chapter_and_use`) |
| `chapter` adds/updates chapters and `general` without changing `current.md`; rejects invalid names/text | `tests/cli.rs:31427` (`loop_navigator_chapters_start_chapter_and_use`) |
| `use` writes `current.md`, prints `Chapter: NAME: TEXT` (or `Chapter: general`), index, and threads, and does not change target of named commands | `tests/cli.rs:31427` (`loop_navigator_chapters_start_chapter_and_use`) |
| With chapters, bare topic and bare `T3`/`t1` refuse with `Next:`, `done` case-folds only after `.`, outputs name chapter, threads print `CHAPTER.TN` | `tests/cli.rs:31630` (`loop_navigator_chapters_require_prefix_and_qualify_output`) |
| With no chapters, bare commands/threads and `general.` prefixes work as before | `tests/cli.rs:30822` (`loop_navigator_keeps_topics_threads_and_an_index`), `tests/cli.rs:31427` (`loop_navigator_chapters_start_chapter_and_use`) |
| `move` moves topic file whole, marks open threads moved with `TO.TN TODAY`, opens in `TO` with original dates and next numbers, leaves done/other threads untouched, rebuilds both indexes, refuses bad moves, and `done` on moved thread points to `TO.TN` | `tests/cli.rs:31752` (`loop_navigator_move_transfers_topic_and_open_threads`) |
| `Not committed:` reports root `about.md`, `current.md`, and `chapters/*/` files; foreign chapter files refused | `tests/cli.rs:31917` (`loop_navigator_chapters_git_and_foreign_files`) |
| `loop/roles/navigator.md` (with Start step 4, loop-role warning, zero example names), `loop/README.md`, `usage()`, and `loop/SKILL.md` match | `tests/cli.rs:32009` (`loop_navigator_role_text_and_docs`), `tests/cli.rs:17624` (`loop_shows_people_only_the_usage_forms`), `tests/cli.rs:31152` (`loop_navigator_has_no_notes_language_setting`) |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: passed (exit 0)
- `sh -n loop/bin/loop`: passed (exit 0)
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0)
- `cargo test --locked`: passed (exit 0; 13 unit tests, 352 CLI tests, 0 doc-tests)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b115
Branch: b115-add-chapters-to-navigator-notes
Fingerprint: HEAD 10beaa0c7cc2ccc02d249145d860144674104808 diff 0fc7f0ff1e41 untracked e69de29bb2d1
