# Handoff: B182, round 02

## Summary

Fixes the round-01 review points: a test for archive collection of a role
started by hand (D1), a stats file rewrite keeps unreadable lines and
unknown fields (D2), and `blt-loop stats` only reads and counts live rounds
from their round documents (D3).

## Changes

- tests: new `loop_archive_keeps_stats_of_a_role_started_by_hand`,
  `loop_stats_rewrite_keeps_unreadable_lines_and_unknown_fields` and
  `loop_stats_only_reads_and_shows_unarchived_rounds`; the by-hand test no
  longer uses `stats` to write a record.
- `src/loop/stats.rs`: the stats file is kept as entries. Records keep
  their raw line and parsed object; lines that are not records stay raw;
  a changed record updates its known fields and keeps unknown fields.
  `stats` reads the file, adds live records from round documents that are
  not in the file, and writes no file.
- `loop/README.md` and `README.md` say that `stats` only reads.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: archive writes the record of a by-hand role | `tests/cli.rs:13153` `loop_archive_keeps_stats_of_a_role_started_by_hand`: `blt-loop dev` and `audit` by hand (no session, no `stats`), close, `archive`, `archive --finish`; asserts `.blt/stats.jsonl` exists, dev record agent/model `by hand`, times, findings and changes, and `stats --by agent` shows `by hand` and dev. Mutant: removed `crate::stats::sync_issue(&issue);` at `src/loop/archive.rs:724`; `cargo test --locked --test cli loop_archive_keeps_stats_of_a_role_started_by_hand` failed at `tests/cli.rs:13167` (`archive finish writes the stats file`); with the line back it passes. |
| D2: rewrite keeps unreadable lines and unknown fields | `tests/cli.rs:13189` `loop_stats_rewrite_keeps_unreadable_lines_and_unknown_fields`: appends `garbage line` and a stale dev record with `"extra": "keep"`; archive finish changes the dev record to `by hand`; asserts the text line and `"extra": "keep"` are still in the file. Code: `src/loop/stats.rs:356` `Entry`, `:365` `parse_entry`, `:406` `serialize_entries`, `:430` `merge_records`. |
| D3: `stats` only reads and shows unarchived rounds | `tests/cli.rs:13228` `loop_stats_only_reads_and_shows_unarchived_rounds`: closed issue with committed round documents and no stats file; plain and `--json` stats show `by hand` dev round 1; `git status --porcelain --untracked-files=all` stays empty and `.blt/stats.jsonl` stays absent. Code: `src/loop/stats.rs:1076` `run` reads the file and merges `collect_live` (`:789`) without writing. `README.md:725` and `loop/README.md:409` say `stats` only reads. |
| By-hand test does not use `stats` to write | `tests/cli.rs:13130` `loop_stats_show_a_role_started_by_hand` asserts the stats output shows `by hand` and no `.blt/stats.jsonl` is made. |
| Contract points 1-5 still pass | `loop_stats_keep_rounds_by_agent_after_archive` (`tests/cli.rs:13049`), `loop_archives_closed_issue_documents` (`:22757`, asserts the archive commit adds `.blt/stats.jsonl`), `loop_stats_off_writes_no_record_and_says_off` (`:13253`), `loop_role_texts_name_stats_and_quality_notes` (`:13279`), all ran in the full suite. |
| Gates pass | `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked`: 14 + 60 + 609 passed (1 ignored) + 23 passed, 0 failed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked` (14 lib + 60 blt-loop unit + 609 CLI, 1 ignored + 23 prompt snapshot = 706 passed, 1 ignored)
- `blt-loop fingerprint` in the worktree

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b182
Branch: b182-keep-round-stats-after-archive-and-show-them-by-agent
Fingerprint: HEAD c478f220f563d8b72c7ff24fcc3dd70d130d6caa diff 3b922bd5d5f2 untracked 29994b828aa0
Change: 9780c0a07cd045224012a3b40b524f3c322e8966
Change base: c478f220f563d8b72c7ff24fcc3dd70d130d6caa
Change tree: 008032dd4a697ef18f8dac5bdb4c36a3abb17a3e
