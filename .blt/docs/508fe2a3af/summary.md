# Archive: B225

## Work

Added the general context rule to `In the talk` in `loop/roles/navigator.md` and removed the repeated short-answer and long-work bullet. Changed `blt-loop navigate find TEXT` in `src/loop/navigate/views.rs` so open notes print as before, each closed note prints as one short line (place, number, state, and about 160 characters around the first match cut at UTF-8 character borders), and a last line gives the `--full` command. Added `find TEXT --full` in `src/loop/navigate.rs` to print closed notes in full. Updated `src/loop/help.rs`, `src/loop/text.rs`, `loop/README.md`, snapshots, and tests (including matches at start, end, and in non-ASCII text).

## Decisions

- 2026-12-20 (closer conflict in three snapshots): approved keeping both sides (main's `accept` text and B225's navigator and `find` text) and generating the snapshot files from the merged sources, not by hand.

## Rejected points

None.

## Commits

1bc02f0 Keep navigator context small with short find results

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/508fe2a3af/questions/04-closer.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/508fe2a3af/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/508fe2a3af/review/round-01/conflict-fix.diff'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/508fe2a3af/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/508fe2a3af/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/508fe2a3af/sessions.jsonl'
