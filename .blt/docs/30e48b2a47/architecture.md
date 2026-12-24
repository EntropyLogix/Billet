# Architecture: B292

## Goal

A running engine (`_engine work` or `_engine cruise`) goes on after an install replaced its program. With the same version it starts its next roles. With another version it starts no new role, makes a clear stop and ends, so that the run goes on with only the new version. A `failed` stop of a role that could not start names the reason.

## Decisions

1. **Program: the start path (option A2, Adam, 2026-12-24, `questions/01-architect.md`).** Every process that blt-loop starts of itself uses the canonical path that `self_path()` in `src/loop/main.rs` got at the start of the process. No code calls `env::current_exe()` again. Reason: after an install this path is the new program on Linux and macOS; the deleted old file cannot be started by path on macOS, and agents in roles already call the new program by the skill path.
2. **Version check before a role start.** Before the engine starts a role (the worker `session _run`, and the `dev` call in `prepare_dev`), it asks the program at the start path for its version (`PATH --version`, line `blt-loop X`) and compares `X` with its own `CARGO_PKG_VERSION`.
   - Same version: start the role with that program.
   - Other version, missing program, or no `blt-loop X` line: start no role. Make a `failed` stop on that issue with a `Reason:` line (texts below) and `Next:` with the usual `answer ID again` and `stop` commands. Then the engine process ends at once. It does not write the run's `end` file and does not set the run state to `ended`, so the next `blt-loop answer`, `blt-loop work ID` or navigator command starts a new engine with the program at the path (`ensure_work_driver`, `ensure_cruise_driver`).
   - No warning-only mode.
3. **Roles that already run.** The old engine does not stop them. Their workers end as usual and write their results in their session directories. The new engine handles them (`process_completed`) like any ended session. Nothing in the session directory is removed because of the version change.
4. **Closer commit in an old worker.** The worker runs `session _commit` after a closer. It must not lose the commit after an install. Recommended: call the commit code in the worker's own process. If the developer keeps a separate process, it uses the start path and the same version check; on another version it writes `Not committed: REASON` in `result` and keeps the work tree as it is.
5. **Reasons in `failed` stops.** When a role cannot start, the stop has a line `Reason: TEXT` before its `Log:` line. The start keeps its error (spawn error, refusal text of `prepare_dev`, version result) where the engine can read it when it makes the stop. Texts (Basic English, as printed; PATH is the start path, X and Y versions):
   - `Reason: blt-loop at PATH is version X; this engine is version Y. Start the run again to use version X.`
   - `Reason: blt-loop at PATH is missing.`
   - `Reason: blt-loop at PATH gives no version.`
   - `Reason: cannot start PATH: ERROR` (the OS error text).
   - other start failures: the first refusal line that the start printed, else `Reason: the session wrote no log and no exit code.`
6. **Other spawns of itself** (`detach` for `_engine` from commands, manual `blt-loop session start`): use the start path. A manual `session start` does the same version check and refuses with the same reason text and exit code 2. Starting an engine needs no check: a new engine is what the person wants.

## Approach

Facts from reading the code (to be proved by the first test):

- `src/loop/main.rs` `self_path()` gets `env::current_exe()` once and makes it canonical. All commands get it.
- These places call `env::current_exe()` again at each start: `src/loop/session/process.rs` `detach` (engine driver and role workers), `src/loop/session.rs` `prepare_dev` (`dev` call), `src/loop/session/worker.rs` (`session _commit`).
- `install.sh` puts `blt` in place by `mv`. The skill install (`src/loop/skill.rs`, `__skill install`) renames the skill directory with `bin/loop` to a backup, renames the new one in, and removes the backup. `~/.local/bin/blt-loop` is a link to `.../skills/blt-loop/bin/loop`.
- On Linux `current_exe()` reads `/proc/self/exe`, which is `.../bin/loop (deleted)` after the rename, so the spawn fails. The start path now points to the new program.
- `src/loop/engine/driver.rs` makes the `failed` stop with a fixed `Log: none` (near lines 1037, 2198, 2272). The spawn error is lost: `prepare_dev` maps it to `2`, the engine's stderr is null.
- No state file has a format version. That is why another version must not run under the old engine.

Pass the start path down to the places in the list (the driver already has `self_path`). Put the version check in one function that the engine and `session start` use. The check may skip `--version` when the file at the path is the same as at the last check (same file identity and time), but this is a choice for the developer.

## Affected code

`src/loop/main.rs`, `src/loop/session.rs`, `src/loop/session/process.rs`, `src/loop/session/worker.rs`, `src/loop/engine.rs`, `src/loop/engine/driver.rs`, `src/loop/close.rs` (if the commit runs in process), `tests/cli.rs` or a new test file, `README.md`.

## Steps

1. Test first: a test that copies the built `blt-loop` to a temporary install directory, starts a `work` run and a `cruise` run with that copy, replaces the copy by rename (the same way as the skill install: new directory renamed in, old one removed) while the engine waits at a test gate, and checks that the next role starts. It must fail on the current code on Linux. Use the existing gates (`BLT_LOOP_TEST_LAUNCH_PAUSE_FILE`, `pause_at_gate`) or add one in the same style.
2. Use the start path in every spawn of itself (decision 1).
3. Version check and the stop that ends the engine (decision 2), and the reason lines (decision 5). Tests below.
4. Closer commit after an install (decision 4).
5. README text and the handoff note on macOS and Windows.

## Risks and open questions

- Platforms (from knowledge of the platforms, not tested here): on macOS `current_exe()` gives the path, not the file, so the bug does not show there; the test of step 1 fails without the fix only on Linux, and must pass on macOS. On Windows a running `.exe` cannot be replaced: `install.ps1` (`Move-Item -Force`) and the skill rename fail while an engine runs, so the engine goes on with its own program. Tests that rename a running program are `#[cfg(unix)]`.
- If the old engine took an answer (for example `again`) and then hit another version, that answer is used up; the new `failed` stop asks for `again` once more. This is accepted.
- Between the end of the old engine and the start of the new one, nothing drives the run. A navigator or supervisor command, or the answer, starts the new engine.
- Agents in roles that already run call the new version for their own `blt-loop` commands. This is outside this issue.
- A fake program for the other-version test (a script that prints `blt-loop 0.0.0`) works only on unix.
