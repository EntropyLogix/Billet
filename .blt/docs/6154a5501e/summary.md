# Archive: B221

## Work

Replaced the `root_hash` store-based cache key in `src/loop/session_state.rs` with a per-process `HashMap<PathBuf, String>` keyed only by the canonical root path. Removed `git_store`, its helper code, and the nine old-key tests (26 insertions, 1015 deletions). Kept `root_hash_uncached` (`git hash-object --stdin`), so existing state directories stay valid. Kept the macOS zombie process fix in `src/hold.rs` and its test in `tests/cli.rs`. Added `root_hash_matches_the_uncached_value_for_each_root`.

## Decisions

None.

## Rejected points

None.

## Commits

996009c Replace the root_hash cache key with a plain per-process cache

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/6154a5501e/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/6154a5501e/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/6154a5501e/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/6154a5501e/sessions.jsonl'
