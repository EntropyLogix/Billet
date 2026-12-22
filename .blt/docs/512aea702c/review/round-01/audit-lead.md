# Audit: B257, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `3e13f3f7f812705f663ba844029d1d024b7abc28`,
diff `8d611e9043b6`, untracked `e69de29bb2d1`. The worktree has the four
handoff changes and no other changed files. Probes and the mutant copy were
under `tmp/` in the main checkout. The worktree code state stayed the same.

## Findings

### lead-1 (P2) The new default value has no test that can catch a wrong value

- Kind: normal use
- Where: `src/loop/engine.rs:17`, `src/loop/close_lock.rs:127-134`,
  `src/loop/session.rs:2188-2195`; the missing assertions are in the test
  suite.
- Problem: The contract fixes the default at 540 seconds for cruise waits,
  close waits and an omitted `session wait` timeout. The existing tests set
  `BLT_LOOP_WAIT` or `BLT_LOOP_CLOSE_WAIT` explicitly, or pass
  `--timeout`, so they do not observe the default. A mutant changing the
  shared constant from 540 to 541 compiled and the targeted wait tests still
  passed.
- Reproduce: In a fresh copy, change the constant initializer at
  `src/loop/engine.rs:17` from `540` to `541`. Run
  `cargo test --locked --test cli loop_close_lock_by_hand_waits_and_times_out`
  and
  `cargo test --locked --test cli loop_engine_session_wait_on_cruise_issue_starts_no_work_driver`.
  Both exit 0. The same mutant also passes the existing engine unit test.
- Expected: A focused test for each default path fails when the default is
  changed to 541 and proves that the absent environment variable or omitted
  timeout uses 540 seconds.

## Verified claims

- Contract 1: `src/loop/engine.rs:17` defines one `u64` constant with 540.
  `engine.rs:1631-1635`, `close_lock.rs:127-134` and `session.rs:2188-2195`
  all use it. `rg -n '540|BLT_LOOP_WAIT|BLT_LOOP_CLOSE_WAIT|DEFAULT_WAIT_SECONDS'
  src README.md` shows no other bare 540 in `src/` and shows all three uses.
- Contract 2: The existing parsing remains `parse::<u64>().ok()` followed by
  `unwrap_or`, so valid environment values remain overrides and invalid or
  missing values use the shared default. The CLI tests at
  `tests/cli.rs:67070-67135` and `67368-67410` exercise explicit close waits,
  and the cruise tests use explicit `BLT_LOOP_WAIT` values.
- Contract 3: `README.md:758-761` names both variables, their purposes and the
  540-second default under the foreground-shell limit.
- Contract 4: `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo test --locked` and `git diff --check` all exited 0. The full test
  command completed the library, loop, CLI, prompt, path and doc tests.
- Files: checked by a probe. All four changed paths exist, are readable and
  tracked by Git. `git status --short` shows only the four handoff files.
- A tool or command failing in the middle of a change: not used here, because
  the change only substitutes a compile-time constant and adds README text;
  it has no multi-step file mutation.
- Parallel work: checked by the handoff fingerprint and `git status --short`.
  No unreported worktree change is present.
- Repository submodules, nested checkouts, renames and long histories:
  checked by `git submodule status` and the changed-path listing. No
  submodules or renames are involved. Nested checkout and long-history
  behavior is not used here, because no repository traversal changed.
- Another OS, another Git version and a case-insensitive file system: not
  used here, because this change has no path lookup or OS-specific code.
- A run started again or stopped in the middle: not used here, because the
  change stores no run state and changes only default arguments.
- Mutant for the three behavior points: changed the shared initializer from
  540 to 541 in a temporary copy. The targeted close-lock and cruise-session
  tests, plus the engine unit test, all passed. The mutant was not caught.
  No separate mutant is needed for the README wording or the constant name.
- No contract note IDs were listed in the handoff. No other auditor report
  was present in `blt-loop status B257`, so there were no other findings to
  reconcile.

## Not verified

- The default timeout paths were not exercised for their full 540-second
  duration. The finding records the missing focused assertions.
- Windows, macOS, another Git version and a case-insensitive file system were
  not run. The changed code is compile-time constant and environment parsing.
