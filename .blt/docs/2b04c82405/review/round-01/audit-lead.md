# Audit: B273, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line: matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 35fd23a9c962 untracked e69de29bb2d1). I read the diff of `src/loop/navigate.rs` and `tests/cli.rs` in `/config/workspace/Billet-b273` against `main` (ea660dd).

## Findings

### lead-1 (P3) Tests do not guard the two conditions of `shared_files_dir`

- Kind: normal use
- Where: `src/loop/navigate.rs:815-817` (`shared_files_dir`); test `tests/cli.rs:80022` (`loop_navigator_shared_accepts_only_files_folder_and_keeps_it`).
- Problem: the test covers only a real `files/` folder in a shared directory. No test fails when one of the two guard conditions is dropped. Case group (same function, same cause: only the good case is tested):
  1. `plain_dir` dropped (mutant M1): a shared directory whose only entry is a file or a symbolic link named `files` is accepted as a new notebook. The contract accepts only a `files/` folder; other content must be refused.
  2. `self.shared` dropped (mutant M2): `blt-loop navigate place DIR` on a project notes directory with only `files/` is accepted. Today it is refused (`the file .../files was not made by blt-loop.`, `Next: blt-loop navigate place DIR`). The handoff says "Project notes behavior is unchanged", but no test keeps it.
- Reproduce: in a copy of the worktree, change `name == b"files" && plain_dir(&join(&self.dir, name))` to `name == b"files"` and run `cargo test --locked --test cli loop_navigator_shared`: 9 passed. Change `self.shared && name == b"files"` to `name == b"files"` and run `cargo test --locked --test cli loop_navigator`: 114 passed. Probe with the M1 build: `shared DIR` where `DIR/files` is a symlink to a file prints `Shared notes: ...`, exit 0. Probe with the M2 build: `place DIR` where `DIR` has only `files/` prints `Notes: ... exists`.
- Expected: tests that fail on both mutants: (1) a shared directory with only a file named `files` and with only a symlink named `files` is refused with the new Next line, and nothing is made; (2) `place DIR` on a directory with only `files/` is refused as today.

## Verified claims

- A directory with only `files/` is accepted as a new notebook: the test at `tests/cli.rs:80022` passes (`cargo test --locked`); I read its assertions (`index.md`, `open.md`, `topics/` made; `shared` key in loop.json; `start` shows `--- shared notes ---`). Probe: an empty `files/` folder, and a `files/` folder with an unreadable subdirectory (`chmod 000`), are accepted and their content stays. Confirmed.
- `files/` content stays as it is: `snapshot_tree(&files_dir)` asserts after `shared` and after `topic` (`tests/cli.rs:80036`, `:80049`). Probe: `topic shared:t1` after setup leaves `files/x/q`. Confirmed.
- Other content is refused and the message says what to do: `assert_eq!` at `tests/cli.rs:79891` and `:80058` with the full text. Probes, all exit 2 with `Next: move that file out or use an empty directory, then run blt-loop navigate shared DIR`: `files/` plus `.DS_Store`; `files` as a regular file; `files` as a symlink to a directory (nothing made, link kept); `Files/` (other letter case); `.git` alone; `.git` plus `files/`. Confirmed.
- The new test fails without the fix: mutant M4 (filter removed) fails `loop_navigator_shared_accepts_only_files_folder_and_keeps_it` at `tests/cli.rs:54616`. Confirmed.
- Gates, run by me in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` exit 0; `cargo test --locked` exit 0 (14, 99, 973 with 1 ignored, 23 passed). I did not run `cargo +1.89 test`.
- Mutants (in a copy under `tmp/`, separate target dir):
  - M1 `plain_dir` dropped: not caught (lead-1).
  - M2 `self.shared` dropped: not caught (lead-1).
  - M3 new refusal replaced by the old `foreign` message: caught by both tests (`tests/cli.rs:80058`, `:79891`).
  - M4 `files` filter removed: caught (`tests/cli.rs:54616`).
  - M5 all top entries ignored when `files` exists: caught (`tests/cli.rs:54622`).
  - "files unchanged" has no mutant: the test compares a full snapshot before and after, and no product code writes into `files/`.
- Case list:
  - files: missing, unreadable, not made by the tool, empty: checked by a probe (empty `files/`, unreadable `files/` with `chmod 000`, unreadable subdirectory, `files` as file and symlink, foreign `index.md` next to `files/` gives the old repair message, a partial notebook `files/` plus `topics/` gives the old repair message).
  - a tool or command failing in the middle of a change: checked by a probe. A read-only shared directory with `files/`: exit 2 `cannot make ...`, nothing made, `files/` unchanged. A read-only loop file: exit 2 `cannot write ~/.config/blt/loop.json`, but `index.md`, `open.md`, `topics/` are already made; the same happens with an empty directory on this code, so it is old behavior, not from this change, and outside this issue.
  - parallel work: not used here, because the change only adds a name filter in `layout`; the lock and journal path (`Scope::notes_blocking`, `recover_notes`) is not changed.
  - the repository: checked by a probe for a git repository as the shared directory (`.git` refused as before). Submodules, renames and long histories are not used here, because the code reads only the top names of one directory.
  - the system: Windows checked by clippy for the Windows target; the tests are `#[cfg(unix)]` like the other shared tests. A file system that ignores letter case: checked by a probe that `Files/` is refused; the name test is on the stored name, so on such a system `Files/` is refused too. Long paths: not used here, because no path is built past `DIR/files`.
  - a run started again or stopped in the middle: checked by a probe. `shared DIR` again on a set-up directory with `files/` exits 0 and keeps `files/`.

## Not verified

- `cargo +1.89 test --locked` (handoff claim): I did not run it. Running it in the worktree would confirm it.
- macOS: a Finder `.DS_Store` next to `files/` is refused (probe on Linux). This follows the contract ("other content is refused"); a run on macOS would show if Finder makes this file there in normal use.
