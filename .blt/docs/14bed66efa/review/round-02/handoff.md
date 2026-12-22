# Handoff: B275, round 02

## Summary

Fixed all three items from round-01 decision (`D1`, `D2`, `D3`) in `src/loop/navigate.rs` and `tests/cli.rs`: moved `--- shared chapters ---` after `Chapter:`, kept start and load printing the shared index, open threads and messages when a non-current chapter `about.md` is bad (naming that chapter with its file), and strengthened the tests to cover real chapter text, all custom chapters closed, section order, and bad `about.md` cases.

## Changes

- `src/loop/navigate.rs:2127-2150`: load the current shared chapter and print `Chapter: <display> (<about>)` before collecting and printing `--- shared chapters ---`; emit `--- shared chapters ---` only when the list is non-empty (`D1`, `D3`).
- `src/loop/navigate.rs:2483-2517`: add `shared_chapter_line` to format open chapters, omit closed chapters and chapters removed concurrently (`NotFound` with directory gone), and report bad `about.md` files as `the file <path> was not made by blt-loop` (`parse_about` is `None`) or `cannot read <path>` (read error, including `chmod 000` and missing `about.md` in an existing chapter directory) (`D1`).
- `tests/cli.rs:81166-81242`: update `loop_navigator_shared_start_lists_open_chapters` to put a topic (`secret-topic`) and decision (`Hidden decision body`) inside `shared:alpha` via `use shared:alpha`, check that `Notes:` is followed by `Chapter:`, then `--- shared chapters ---`, then `--- shared index (`, assert exact chapter list text, assert none of `secret-topic`, `Hidden topic summary` or `Hidden decision body` appears in `start`, and close `shared:alpha` and `shared:beta` to assert no `--- shared chapters ---` with `Chapter:` and `Unread foreign messages: 0` still printed (`D2`, `D3`).
- `tests/cli.rs:81246-81302`: add `loop_navigator_shared_start_reports_bad_chapter_about` covering a non-current chapter `gamma` with `garbage`, missing `about.md`, and `chmod 000` (run as non-root `uid=1001(abc)`, permissions restored to `0o600` after `run_in`), asserting exit 0, empty stderr, `Chapter:`, `alpha`, `chapters/gamma/about.md` with its reason, shared index (`shared:general.home`), shared open thread (`Keep visible`), and `Unread foreign messages: 0` (`D1`).
- `loop/README.md`, `loop/roles/navigator.md`, `tests/snapshots/loop/navigate/{start,place}/expected.json`: no further change from round 01; they describe the open chapter list, index, open threads and unread messages without stating an order relative to `Chapter:`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 case group (non-current chapter `about.md`: not made by the tool, missing, unreadable `chmod 000`, concurrent dir removal) | `src/loop/navigate.rs:2483-2517` (`shared_chapter_line`); `tests/cli.rs:81246-81302` covers `garbage` (`:81287`), missing `about.md` (`:81293`), and `chmod 000` (`:81301`). Concurrent dir removal shares the `NotFound && !is_dir(&dir)` branch (`src/loop/navigate.rs:2508`). |
| D1 fails without fix | Before editing `src/loop/navigate.rs`: `cd /config/workspace/Billet-b275 && cargo test --test cli loop_navigator_shared_start_ -- --nocapture` exited `101`; `loop_navigator_shared_start_reports_bad_chapter_about` panicked at `tests/cli.rs:81258:9` (before `cargo fmt`) with shared output `shared notes could not be read.\nNext: blt-loop navigate shared DIR`. |
| D2 real chapter text omitted | `tests/cli.rs:81182-81190` creates `shared:alpha.secret-topic` (`Hidden topic summary`) with decision `Hidden decision body` and verifies `show shared:alpha.secret-topic` contains it; `tests/cli.rs:81223-81225` asserts none of those three strings appears in `start`. |
| D2 all custom chapters closed | `tests/cli.rs:81227-81241` closes `shared:alpha` and `shared:beta` and asserts `Chapter: shared:general (`, no `--- shared chapters ---`, and `Unread foreign messages: 0`. |
| D2 mutant `text` killed | Appended `load_chapter(name, ...).index_view(name, &c)` after each chapter line in `src/loop/navigate.rs` and ran `cargo test --test cli loop_navigator_shared_start_lists_open_chapters -- --exact`: exited `101`, panicked at `tests/cli.rs:81214:5` (before `cargo fmt`) showing `shared:alpha.secret-topic` and `Hidden topic summary` in `left`. Source restored immediately after. |
| D2 mutant `header` killed | Removed `if !lines.is_empty()` around `--- shared chapters ---` in `src/loop/navigate.rs` and ran `cargo test --test cli loop_navigator_shared_start_lists_open_chapters -- --exact`: exited `101`, panicked at `tests/cli.rs:81231:5` (before `cargo fmt`). Source restored immediately after. |
| D3 `Chapter:` stays a header line | `src/loop/navigate.rs:2127-2146`; `tests/cli.rs:81198-81222` asserts line order `Notes:`, `Chapter: shared:general (`, blank line, `--- shared chapters ---`, exact items, then `\n\n--- shared index (`. Before fix, `loop_navigator_shared_start_lists_open_chapters` failed at `tests/cli.rs:81199:5` (before `cargo fmt`) because `--- shared chapters ---` came before `Chapter:`. |
| Contract: no chapter | `tests/cli.rs:81173-81177` asserts no `--- shared chapters ---` before custom chapters exist. |
| Contract: two open chapters and closed chapter omitted | `tests/cli.rs:81217-81222` uses `assert_eq!` for exactly `alpha` and `beta` with `shared:` read commands (`closed` omitted). |
| Contract: snapshots and docs | Unchanged from round 01 (`loop/README.md`, `loop/roles/navigator.md`, `tests/snapshots/loop/navigate/{start,place}/expected.json`). |
| Load path | `print_start` calls `print_shared_start` (`src/loop/navigate.rs:2446`); not run in a separate probe (`load` needs a session transcript). |

## Contract notes

none

## Checks run

- `cd /config/workspace/Billet-b275 && cargo fmt`: exit 0 (after `cargo fmt --check` flagged 5 line wraps in `src/loop/navigate.rs` and `tests/cli.rs`).
- `cd /config/workspace/Billet-b275 && cargo clippy --all-targets --all-features -- -D warnings`: exit 0.
- `cd /config/workspace/Billet-b275 && cargo test --all-targets --all-features --quiet`: exit 0 (`14 passed; 0 failed`, `0 passed; 0 failed`, `99 passed; 0 failed`, `974 passed; 0 failed; 1 ignored`, `23 passed; 0 failed`, `0 passed; 0 failed`).
- `cd /config/workspace/Billet-b275 && cargo test --test cli loop_navigator_shared_start_`: exit 0 (`2 passed; 0 failed`).
- `cd /config/workspace/Billet-b275 && cargo test --test cli loop_navigator_shared_start_ -- --nocapture` (before fix): exit 101 (`0 passed; 2 failed`).
- Mutant checks (`text`, `header`) via `cargo test --test cli loop_navigator_shared_start_lists_open_chapters -- --exact`: both exit 101 (`0 passed; 1 failed`), source restored.

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b275
Branch: b275-show-the-chapters-of-the-shared-notebook-at-the-navigator-start
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff f72e46233418 untracked e69de29bb2d1
Change: 8da004800327485ec4a045bfc84ed4d11353064f
Change base: ea660dde884cfaf0928936036d6828aead0256d5
Change tree: 74fbfc4bb8fefdab66479b8cd1d879606e11bb44
