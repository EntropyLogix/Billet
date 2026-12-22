# Audit: B264, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B264` printed `Code: matches the handoff (HEAD f2e230af5255 diff 1324ad39058f untracked e69de29bb2d1)`.
I read the worktree `Billet-b264` as a diff against its base `f2e230a`
(`git merge-base HEAD main`). Changed files: `src/loop/navigate.rs`,
`src/loop/navigate/batch.rs`, `tests/cli.rs`, `tests/cli/loop_navigator_fault.c`.
No new or deleted files. No debug code: `git diff -U0` has no added
`eprintln`, `dbg!`, `println`, `fprintf` or `TODO` lines; the only
`BLT_TEST_*` names are in the tests and in the fault helper.

## Findings

### lead-1 (P2) Stale-state guards on contract paths have no test

- Kind: normal use
- Where: case group "a guard returns `Setup::Retry` or skips work when the
  loop-file or notes scope is stale, and no test fails without it":
  - `src/loop/navigate.rs:1622` and `src/loop/navigate.rs:1667`: the checks
    in `write_loop_setting_pinned` (after the pin, and before the rename).
    These are the only guards for navigator note 2 (`talk`, `shared --no`,
    the last `shared` write) and for contract point 5 ("a value read before
    the replacement is never used to overwrite").
  - `src/loop/navigate/batch.rs:800-833`: `recover_loop` and
    `recover_referenced` return `Setup::Retry` on a stale scope
    (architecture: "the same rule applies while loading and recovering the
    loop file").
  - `src/loop/navigate/batch.rs:1280-1295`: `replay` returns `Ok(())` and
    leaves the journal when the held loop-file scope is stale, or when
    `referenced` fails with `stale`.
- Problem: each guard can be removed and all 114 `loop_navigator_` tests,
  both new regressions and the unit test still pass. So the tests do not
  show that these parts are needed or that they work.
- Reproduce: in a copy of the worktree, make one mutant, then run
  `cargo test --locked --quiet --test cli loop_navigator_` (and
  `--bin blt-loop scope_rejects`). All pass for each of:
  - M4a: `if self.settings_stale()` before the rename (line 1667) made `if false`.
  - M4b: M4a plus the check at line 1622 made `if false`.
  - M5: the `!self.current_dir()` checks at the start of `recover_loop` and
    `recover_referenced` made `false`.
  - M8: `!held.current_dir()` in the first `replay` check made `false`.
  - M9: the `Err(failure) if failure.stale => return Ok(())` arm in `replay`
    removed (stale becomes a recovery error).
- Expected: for each guard, a test that fails when the guard is removed
  (for example a pause in the same fault helper between the read of
  `loop.json` and its write, while another run replaces the directory); or
  the guard is removed and the handoff shows why that path cannot be stale.

### lead-2 (P3) Duplicate stale checks that no test needs

- Kind: normal use
- Where:
  - `src/loop/navigate/batch.rs:488-498`: `alias` checks `held` and the new
    scope again, but every caller checked already: `open` at lines 540-542,
    `place_notes` at lines 443-446.
  - `src/loop/navigate.rs:1703` (start of `shared`), `1727` (before the pin
    in `shared`), `1831` (start of `place`), `1930` (before the commit in
    `place`): extra `settings_stale()` checks next to `load_nav`, which
    returns only a current scope, and next to the later write-time checks.
- Problem: the navigator asked whether each part is needed. These parts
  are not needed by any test, and the change is larger than the
  architecture says.
- Reproduce: M3 (the two checks in `alias` removed) and M13 (the four
  checks above removed): `cargo test --locked --quiet --test cli
  loop_navigator_` passes 114 of 114, and the unit test passes.
- Expected: keep one check at each boundary that a test covers; remove
  the others, or give each a test that fails without it.

## Verified claims

Gates, run by me in `Billet-b264`:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0 (967 passed and 1 ignored in `cli`; all other targets pass).
- `cargo test --locked --quiet --test cli loop_navigator_shared_` five times: 9 of 9 each time.

Handoff claims:

- Base fails: with the production files from `f2e230a` and the new tests,
  `loop_navigator_shared_reloads_settings_after_replaced_config_dir` fails
  at `tests/cli.rs:80083` (the other project's `talk` is lost), and
  `loop_navigator_shared_retries_when_selected_config_dir_disappears` fails
  at `tests/cli.rs:80155`. Confirmed.
- Directory identity: Unix keeps `(dev, ino)` from the locked handle
  (`batch.rs:282-290`); Windows keeps the mutex and reads `sys::file_id` from
  a handle with access 0, all share flags and backup semantics, closed at
  once (`batch.rs:1417-1427`). Read; Windows not run.
- Navigator notes 1 of 3, 2 of 3, 3 of 3 are in `Contract notes` and done in
  code; for note 2 the guards have no test (lead-1).

Mutants (in a copy under the main checkout's `tmp/`):

| Contract point | Mutant | Result |
| --- | --- | --- |
| Identity, `current_dir` | M1: Unix `current_dir` checks only `is_dir()` | caught by `scope_rejects_a_directory_recreated_at_the_same_path`; the e2e replaced-config test still passes |
| Identity in the e2e regression | M1 plus M11 (`|| !scope.current_dir()` removed after `recover_notes` in `shared`) | caught by `loop_navigator_shared_reloads_settings_after_replaced_config_dir` |
| `open` retries a vanished directory | M2: no retry on `NotFound`/`NotADirectory` | caught by `loop_navigator_shared_retries_when_selected_config_dir_disappears` |
| Non-transient errors keep behavior | M12: retry on every lock error | caught (the navigator tests hang; timeout 600 s) |
| Borrowed scope uses identity | M3b: no held checks in `alias` and `open` | caught by the unit test |
| Reread before write | M4a, M4b, M5, M8, M9 | not caught (lead-1) |
| Same, single checks after recovery | M6 (`settings_stale` removed after `recover_notes` in `shared`), M11 alone | not caught alone; each is enough for the regression, both together are caught |
| Compatibility of names and formats | none | no mutant: the diff does not change slot names, `states`, journal or reference formats, or lock order; read |

The e2e replaced-config regression passes through two checks: the notes
scope path check after `recover_notes` and the loop-file identity. I traced
it with a probe log: after the pause, the retry sees `cur=false` for the
notes scope and goes back to `load_nav`, which reads `loop.json` with
`talk: free`.

Cases past the handoff:

- Files missing: checked by a probe (unit probe in the copy): a directory
  removed after the lock gives `current_dir` false; a scope on a missing
  `a/b/c` locks the nearest parent and becomes false when `a` is made.
- Files unreadable: checked by a probe: a directory with mode 000 gives
  `PermissionDenied` with `stale=false`, the same error path as the base.
- Files not made by the tool: checked by a probe: a regular file, or a
  symlink to another directory, at the locked path gives `current_dir`
  false; a new lock through the symlink is current.
- Files empty: not used here, because the change reads no new file;
  `loop.json` is still read by `config::read_loop_file`.
- Failure in the middle of a change: checked by reading and by M12. A
  stale scope before the rename removes the temp file and drops the pin;
  the rename error path removes the temp file. No test covers the stale
  branch (lead-1).
- Parallel work: checked by running the six-run regression five times;
  all exit 0, no journals left.
- Repository (submodules, nested checkouts, renames, long histories): not
  used here, because the change is about config directories outside the
  repository.
- System: Windows target builds and passes Clippy; native macOS and Windows
  not run. A file system that ignores letter case: not used here, because
  identity is the inode or file ID, and the path comparison `same_dir` is
  not changed.
- A run stopped and started again: checked by the regressions (the first
  run is killed at `index.md`, the next run recovers).

## Not verified

- Native macOS and Windows runs. The unit test and the Windows identity code
  are not OS-gated; the two e2e regressions use the Linux GNU fault helper,
  as the architecture allows. CI (`.github/workflows/ci.yml`, three OSes)
  would confirm.
- On Windows, `GetFileInformationByHandleEx(FileIdInfo)` on a handle opened
  with access 0, and a directory that is pending delete (may give
  `PermissionDenied`, not `NotFound`, so `open` would not retry). A Windows
  run of the unit test with the directory removed while another handle is
  open would confirm.
- In the generic navigator path, `recover_notes(None)` can now return
  `Ok(())` and leave a journal when the notes scope itself is stale
  (`batch.rs:1294`); the command then goes on with that scope. Before the
  change it recovered through a path alias. A probe that replaces the notes
  directory between `Scope::notes` and `recover_notes` would confirm what the
  next commit does. This is outside the contract.
