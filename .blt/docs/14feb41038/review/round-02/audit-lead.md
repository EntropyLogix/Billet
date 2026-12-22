# Audit: B264, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B264` printed `Code: matches the handoff (HEAD f2e230af5255 diff 8f0ab023c32e untracked e69de29bb2d1)`.
I read the worktree `Billet-b264` as a diff against its base `f2e230a`
(`git merge-base HEAD main`). Changed files: `src/loop/navigate.rs`,
`src/loop/navigate/batch.rs`, `tests/cli.rs`, `tests/cli/loop_navigator_fault.c`.
No new files. No debug code: `git diff f2e230a -U0` has no added
`eprintln`, `dbg!`, `println`, `fprintf`, `TODO` or `XXX` lines.

## Findings

### lead-1 (P2) Retry guards that the contract needs still have no test

- Kind: normal use
- Where: case group "a stale or replaced scope at acquisition, alias or
  recovery must give a retry, and no test fails without the guard" (the
  D1 group of round 01, on guards D1 did not list):
  - `src/loop/navigate.rs:1712`, `1834`, `1894`: the
    `Err(error) if error.stale => return Ok(Setup::Retry)` arms in
    `shared` and `place`. Without them a stale scope becomes
    `lock_failed`, the exit-2 lock error (contract point 3).
  - `src/loop/navigate/batch.rs:566`: `lock.current_dir(&again)` in
    `Scope::open` after the lock is acquired. Without it, a directory
    replaced while the run waits for the lock gives a scope on the old
    object; the generic path (`Scope::notes(&nav.dir, None)` in
    `navigate`, `navigate.rs:2794`) has no later identity check
    (contract points 1 and 3).
  - `src/loop/navigate/batch.rs:443-446`: the check of `settings` and
    `source` before `place_notes` makes an alias. Without it `place_notes`
    can alias a stale held lock and `recover_notes` runs under it before
    the caller's check at `navigate.rs:1900` (contract point 4).
  - `src/loop/navigate/batch.rs:812`: the `failure.stale` arm in
    `recover_loop`. Without it a loop-file scope made stale during
    recovery is a recovery error, not a retry (contract point 5,
    architecture "the same rule applies while loading and recovering").
- Problem: each guard can be removed and all 115 `loop_navigator_` CLI
  tests and the 5 `batch::tests` unit tests still pass.
- Reproduce: in a copy of the worktree, make one mutant, then run
  `cargo test --locked --quiet --bin blt-loop batch::tests` and
  `cargo test --locked --quiet --test cli loop_navigator_`. All pass for:
  - M18: the three stale arms above removed.
  - M21: `&& lock.current_dir(&again)` removed at `batch.rs:566`.
  - M14a: the checks at `batch.rs:443-446` removed.
  - M5c: the arm at `batch.rs:812` removed.
- Expected: for each guard, a test that fails when it is removed; or the
  guard is removed and the handoff shows why that path cannot be stale
  (navigator note of round 01: prefer removal where the path cannot be
  stale).

### lead-2 (P3) Duplicate stale checks are still there, in new places

- Kind: normal use
- Where: case group "a check that repeats a check next to it on the same
  path" (the D2 group of round 01). D2's listed checks are gone
  (`Scope::alias` at `batch.rs:488-495` only builds the scope; no checks at
  the start of `shared`, before its pin, at the start of `place`, or before
  its commit). But these checks have no test that needs them:
  - `src/loop/navigate.rs:1613` (start of `write_loop_setting`) and
    `navigate.rs:1622` (start of `write_loop_setting_pinned`): both repeat
    the check before the rename at `navigate.rs:1667`.
  - `src/loop/navigate/batch.rs:463-466`: the second check in
    `place_notes`, after the scope is made; the caller checks again at
    `navigate.rs:1900`.
  - `src/loop/navigate/batch.rs:553`: the held check after
    `DirLock::acquire` in `open`.
  - `src/loop/navigate/batch.rs:828`: `|| !notes.current_dir()` in
    `recover_referenced`, right after `referenced` opened and validated
    `notes`.
  - `src/loop/navigate.rs:2619` and `navigate.rs:2624`: both checks in
    `load_nav` around the `loop.json` read; `recover_loop` checks at its
    start and the write checks before the rename.
- Problem: the round-01 decision D2 asked for one check per boundary. The
  checks moved or were added; the change is still larger than
  `architecture.md` says.
- Reproduce: as in lead-1, all tests pass for M4c+M4d (both start checks
  made `false`), M14b (`batch.rs:463-466` removed), M15b (`batch.rs:553`
  removed), M5b1 (`|| !notes.current_dir()` removed), M16+M16b (the
  `load_nav` check at 2619 removed and the one at 2624 made `true`).
- Expected: one check per boundary that a test covers; remove the others,
  or give each a test that fails without it.

### lead-3 (P3) A file at the selected path: retry not tested

- Kind: rare system
- Where: `src/loop/navigate/batch.rs:284` (`DirLock::acquire` gives
  `NotADirectory` when the opened object is not a directory) and
  `batch.rs:559` (`open` retries on `NotADirectory`).
- Problem: contract point 3 says `open` retries when the selected
  directory is replaced. A file put at the path is that case on Unix (the
  read-only open of a file succeeds). No test fails when either part is
  removed.
- Reproduce: as in lead-1, all tests pass for M19 (`if !metadata.is_dir()`
  made `false`) and M20 (retry only on `NotFound`).
- Expected: a test where the selected directory is replaced by a file
  during acquisition and the run retries, or a reason in the handoff why
  this path cannot happen.

## Verified claims

Gates, run by me in `Billet-b264`:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: first run 967 passed, 1 failed
  (`loop_cruise_retries_other_roles_over_own_in_progress_reports`,
  `tests/cli.rs:82704`) while my mutant builds ran at the same time; that
  test passed 3 of 3 alone; a second full run with no other load: exit 0,
  968 passed and 1 ignored in `cli`, all other targets pass. The cruise
  test does not touch the changed code paths; I count it as load, not this
  change.
- `cargo test --locked --quiet --test cli config_dir` five times: 4 of 4
  each time (the three B264 regressions and the older fresh-config test).

Previous decision:

- D1: M4a and M4a+M4d are caught by
  `loop_navigator_talk_reloads_settings_after_replaced_config_dir_before_rename`
  (confirmed). M5 is caught: M5a by
  `recover_loop_retries_when_its_directory_is_replaced` (`batch.rs:2278`),
  M5b by `recover_referenced_retries_when_its_directory_is_replaced`
  (`batch.rs:2294`). M8 is caught by
  `replay_leaves_a_journal_when_the_held_settings_scope_is_replaced`
  (`batch.rs:2315`). M9 is caught by
  `replay_leaves_a_journal_when_referenced_settings_scope_is_stale`
  (`batch.rs:2338`). Done for the listed guards; other guards of the same
  group are open (lead-1).
- D2: M3 (alias checks) and M13 (four `settings_stale()` checks) are gone,
  read in the diff. New checks of the same group are open (lead-2).
- Note on M4a: in the talk regression the temp file is in the removed
  directory, so without the guard the rename fails and the command exits
  with `cannot write .../loop.json`; the guard turns that into a retry. The
  test asserts both settings, so it catches the mutant.

Navigator note 2 of 3: `talk` now runs in the same retry loop as `shared`
(`navigate.rs:2711-2726`); `talk` is `Route::Project` in `route_request`,
so moving it out of the generic path skips only `nav.shown` and the notes
scope, which `talk` does not use (read). `shared --no` and `talk` return
`Setup::Retry` from the write. Covered by the talk regression.

Mutants (copy under the main checkout's `tmp/`, own target dir):

| Contract point | Mutant | Result |
| --- | --- | --- |
| Reread before write (5) | M4a, M4a+M4d | caught by the talk regression |
| Same | M4c, M4d, M4c+M4d | not caught (lead-2) |
| Recovery retry (5) | M5a, M5b | caught by unit tests |
| Same | M5c, M5b1, M5b1+M5c | not caught (lead-1, lead-2) |
| Replay guards (5) | M8, M9 | caught by unit tests |
| Borrowed scope (4) | M15a (held check before select in `open`) | caught by `scope_rejects_a_directory_recreated_at_the_same_path` |
| Same | M14a, M14b, M14a+M14b, M15b | not caught (lead-1, lead-2); M15a+M15b caught |
| Open retries, no exit 2 (3) | M18 | not caught (lead-1) |
| Identity after acquire (1, 3) | M21 | not caught (lead-1) |
| Not a directory (3) | M19, M20 | not caught (lead-3) |
| `load_nav` reread | M16, M16b, M16+M16b | not caught (lead-2) |
| Shared post-recovery pair | M22 (`|| !scope.current_dir()` at `navigate.rs:1718` removed) | not caught alone; round 01 showed the pair is caught together (M1+M11); no finding |
| Compatibility of names and formats (6) | none | read: no change to slot names, journal or reference formats, or lock order |

Later round, cases on the paths of D1 and D2:

- Files missing (directory removed and made again): checked by the
  mutants above and the three regressions.
- Parallel work: the six-run regression ran five times, all exit 0.
- A run stopped in the middle: the regressions kill the first run at
  `index.md` and the next run recovers; passed.
- Replacement by a file: not tested (lead-3).

## Not verified

- Native macOS and Windows runs of round 02. Round 01 passed natively
  (navigator note); round 02 changed only code that also builds for
  `x86_64-pc-windows-msvc` with Clippy clean. A run on `billet-mac` and
  `billet-win` would confirm.
- `main` moved since the base `f2e230a` (release 1.5.6;
  `src/loop/navigate.rs` and `tests/cli.rs` changed). The rebase before the
  merge may conflict; not checked.
