# Handoff: B247, round 05

## Summary

Fixed D1 from `.blt/docs/97838e214c/review/round-04/decision.md`. On first-time
`blt-loop navigate shared DIR`, `Nav::shared` held the loop-file lock on the
nearest existing ancestor and then called `Scope::notes(&self.dir, None)`,
which tried to take a second exclusive lock on the same directory and hung.
Added `Scope::notes_blocking` to reuse the held loop-file lock when both
scopes select the same directory while still blocking when they select
different directories, and kept the loop-file lock through shared setup and
the loop-file write. Added a CLI regression test for fresh `HOME` setup and
two concurrent first-time setups sharing a missing config path.

## Changes

- `src/loop/navigate/batch.rs:379-381` adds
  `Scope::notes_blocking(path: &[u8], held: Option<&Scope>)`, which calls
  `Self::open(Kind::Notes, path, held, true)`. This reuses `held.lock` when
  `same_dir(&held.dir, &dir)` holds and blocks otherwise.
- `src/loop/navigate.rs:1696-1700` updates `Nav::shared` to call
  `Scope::notes_blocking(&self.dir, self.settings.as_ref())` and
  `scope.recover_notes(self.settings.as_ref())`. `self.settings` stays held
  through `self.setup`, `self.commit`, `self.scope.take()` and
  `self.write_loop_setting`.
- `tests/cli.rs:75602-75712` adds
  `loop_navigator_shared_first_setup_and_concurrent_fresh_config` covering:
  - Fresh `HOME` with no `.config`, `XDG_CONFIG_HOME` and `XDG_STATE_HOME`
    unset, and project outside `HOME`, running
    `blt-loop navigate shared ~/new-shared` with a 10 s timeout: exit 0,
    managed `topics/`, `index.md` and `open.md` exist, loop file records
    the canonical shared path, and no `.blt-nav-notes-*` files remain in
    `HOME`.
  - Two projects running `blt-loop navigate shared <cfg>/new/shared`
    concurrently with a missing `XDG_CONFIG_HOME=<cfg>` (both scopes select
    the same ancestor directory): both exit 0 within 10 s, managed files
    exist, `<cfg>/blt/loop.json` records both canonical project roots with
    the canonical shared path, and no `.blt-nav-notes-*` files remain in the
    parent directory.
- `src/loop/navigate/channel.rs` remains an untracked product file from the
  B247 implementation (`blt-loop fingerprint` warning); keep it with the
  change when committing.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 reproduced before fix | Probe in `/tmp/tmp.HJ10OC8NL0/repro-d1.*` with fresh `HOME` (no `.config`), `XDG_CONFIG_HOME` and `XDG_STATE_HOME` unset, project outside `HOME`, and `timeout 3 ... blt-loop navigate shared "$HOME_DIR/new-shared"`: exited `124`, `shared missing`, `loop file missing`. |
| D1 new test fails without fix | With `src/loop/navigate.rs:1696` reverted temporarily to `Scope::notes(&self.dir, None)` and `scope.recover_notes(None)`, `cargo test --locked --test cli loop_navigator_shared_first_setup_and_concurrent_fresh_config -- --exact --nocapture` exited `101`: `thread 'loop_navigator_shared_first_setup_and_concurrent_fresh_config' ... panicked at tests/cli.rs:75617:17: fresh home navigate shared ~/new-shared: timed out after 10s`. |
| D1 fix and case group | `src/loop/navigate/batch.rs:379-381`, `src/loop/navigate.rs:1696-1700`, and `tests/cli.rs:75602-75712`. Same-directory lock reuse covers both fresh `HOME` (missing `.config`, missing `~/new-shared`) and concurrent missing `XDG_CONFIG_HOME` with missing `<cfg>/new/shared`; `recover_notes` also reuses `self.settings` when a leftover journal references the same loop file; different-directory notes locks still block (`block = true`). `Scope::notes` callers (`Nav::place` and others) keep their existing behavior. Other `Scope::notes` call sites were checked with `rg -n "Scope::" src/loop/`: `navigate.rs:2696`, `channel.rs:262`, `edits.rs:1766,1770,2039,2043` and `navigate.rs:2052` run after `nav.settings` is dropped at `navigate.rs:2692`; `Nav::place` (`navigate.rs:1799,1851`) already passes `self.settings.as_ref()`. |
| D1 test passes with fix | `cargo test --locked --test cli loop_navigator_shared_first_setup_and_concurrent_fresh_config -- --exact --nocapture` exited `0` (`1 passed; 0 failed; finished in 0.46s`). |
| Full gates | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, `cargo test --locked -- --quiet`, and `cargo +1.89 test --locked -- --quiet` all exited `0`. |

## Contract notes

- CA1: done. Unchanged from round 04; `loop_navigator_shared_setup_refusal_config_and_compatibility` passed in both full test suites.
- CA2: done. Unchanged from round 04; `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes` passed in both full test suites.

## Checks run

- `cargo fmt --all && cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed (exit 0).
- `cargo test --locked -- --quiet`: passed (exit 0): 14 lib, 0 `blt` bin, 80 `blt-loop`, 896 passed / 1 ignored CLI, 23 `loop_prompts`, 0 `test_paths`, 0 doc-tests.
- `cargo +1.89 test --locked -- --quiet`: passed (exit 0): 14 lib, 0 `blt` bin, 80 `blt-loop`, 896 passed / 1 ignored CLI, 23 `loop_prompts`, 0 `test_paths`, 0 doc-tests.
- `git diff -- src/loop/navigate.rs src/loop/navigate/batch.rs tests/cli.rs | tail -n 140 | rg -n '^\+.*(//|/\*)'`: no comments in added lines.
- `blt-loop fingerprint`: printed `warning: untracked src/loop/navigate/channel.rs is part of the handoff code; commit it with the change, remove it, or add it to .git/info/exclude` (expected for B247 before commit).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b247
Branch: b247-share-navigator-notes-and-a-message-channel-between-projects
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 19c2deafae1d untracked 1b35184ed01e
