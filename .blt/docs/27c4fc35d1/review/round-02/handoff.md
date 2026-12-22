# Handoff: B267, round 02

## Summary

Fixed decision D1 (finding lead-1): `LoopFile::other_shared_notes` now joins a relative `shared` path of another project to that project's root (its key in `navigator`) and collapses `.`, `..` and extra `/` before trailing-slash cleanup, `~` display, deduplication and output. Absolute, `~` and `~/...` paths stay unchanged.

## Changes

- `src/loop/config.rs:732`: pass `key.as_bytes()` alongside `path.as_bytes()` from `LoopFile::other_shared_notes` to `normalize_shared_dir`.
- `src/loop/config.rs:1366`: updated `normalize_shared_dir(project_root, raw)` with helpers `slashes` (`src/loop/config.rs:1384`), `is_drive_root` (`src/loop/config.rs:1394`), `is_absolute_path` (`src/loop/config.rs:1402`), `join_shared` (`src/loop/config.rs:1406`) and `collapse_path` (`src/loop/config.rs:1418`). When `raw` is not `~`, `~/...` or absolute, it joins `raw` to `project_root` (normalizing `\` to `/` on Windows) and collapses `.`, `..` and repeated `/` (keeping root `/`, Windows drive root `C:/`, Windows UNC share root `//server/share`, `~/`, and leading `..` on relative keys). Absolute, `~` and `~/...` paths keep the existing trailing-`/` and `HOME` (`~`) handling.
- `tests/cli.rs:79488`: extended `loop_navigator_shared_not_set_header_line` with three cases on both `blt-loop navigate` and `blt-loop navigate load`:
  - `rel_home_loop` (`tests/cli.rs:79488`): `$HOME/elsewhere/app` with `../team` prints `~/elsewhere/team` and not `../team`.
  - `rel_dedup_loop` (`tests/cli.rs:79507`): `/other/elsewhere/app` with `../team` and `/other/abs` with `/other/elsewhere/team` prints `/other/elsewhere/team` one time and not `../team`.
  - `rel_group_loop` (`tests/cli.rs:79532`): `$HOME/elsewhere/sub` with `x/y` + absolute duplicate, and `$HOME/elsewhere/dot` with `.` + `~/elsewhere/dot/` duplicate, prints `other projects: ~/elsewhere/dot, ~/elsewhere/sub/x/y` with each path one time.
- `src/loop/config.rs:2183`: added unit test `normalize_shared_dir_resolves_relative_paths_from_project_root` covering `../team`, `x/y`, `x/y/`, `x//y/./z/../w`, `.`, `./`, `/app` + `..`, `/app` + `../../team`, `/` + `team`, `/` + `..`, relative keys (`rel/app` + `../team`, `app` + `../../team`, `app` + `..`), empty key (`""` + `../team`), `~`, `~/`, `~/team/`, `/other/abs/`, `~/elsewhere/app` + `../team` and `~/app` + `..`.

Round 01 files (`src/loop/navigate.rs`, `loop/roles/navigator.md`, `loop/README.md`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`) are unchanged in round 02.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 / lead-1 reproduced before fix | `cargo test --locked --test cli loop_navigator_shared_not_set_header_line` exited 101: `thread 'loop_navigator_shared_not_set_header_line' (35771) panicked at tests/cli.rs:79500:9:` with `Shared notes: not set; ask the person (blt-loop navigate shared ../team or blt-loop navigate shared --no)` |
| Case group "path of another project not made absolute from that project's root": `../x`, `x/y`, `.` | `tests/cli.rs:79488` (`../team` under `$HOME`, `start` and `load`), `tests/cli.rs:79507` (`../team` outside `$HOME` deduplicated with absolute, `start` and `load`), `tests/cli.rs:79532` (`x/y` and `.` deduplicated with absolute and `~/...`, `start` and `load`), `src/loop/config.rs:2183` (unit tests for `../team`, `x/y`, `x/y/`, `x//y/./z/../w`, `.`, `./`, root/relative/empty keys, `~`, `~/`, `~/team/`, absolute) |
| Absolute and `~` paths stay as before | `src/loop/config.rs:1368`, `src/loop/config.rs:2183`, `tests/cli.rs:79395` |
| Windows branch of `normalize_shared_dir`, `is_drive_root`, `collapse_path` | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` exited 0 (runtime on Windows not verified) |
| Prior round 01 contract items and README gates | Unchanged files plus `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet` all exited 0 (see round 01 handoff for per-item breakdown) |

## Contract notes

none

## Checks run

- Before fix: `cargo test --locked --test cli loop_navigator_shared_not_set_header_line`: exit 101 (failed at `tests/cli.rs:79500:9`: `start-rel-home` printed `blt-loop navigate shared ../team`)
- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0 (1.82s)
- `cargo test --locked --quiet`: exit 0 (14 + 0 + 99 + 971 [1 ignored] + 23 + 0 + 0 passed; 0 failed)
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0 (0.96s)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b267
Branch: b267-show-in-the-navigator-start-that-shared-notes-are-not-set
Fingerprint: HEAD 65db0df2aed01058364f0e6c4bd9a99519b473d1 diff 766fde91af24 untracked e69de29bb2d1
Change: bf663d7377d66e98cd00a707730f0f54f597414e
Change base: 65db0df2aed01058364f0e6c4bd9a99519b473d1
Change tree: 8f95aabd0569aef9278751a59730aeb085fcde38
