# Audit: B168, round 01 (lead)

## Verdict

accepted

## Code state

Code matches the handoff (HEAD f10a5eb, diff e3cf372961a6). No other auditor reports.

## Findings

None.

## Verified claims

- Gates, run by me in the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -D warnings` exit 0; `cargo test --locked --quiet` all pass (576 + 23, 1 ignored).
- `locate` (`src/loop/issue.rs:126`) runs `blt check --json`, takes `registry`, root is its parent; `BLT_DIR` kept in `blt_dir` only when set and not empty. Read the diff. No Git lookup left in blt-loop: `find_registry`, `locate_with_worktree_list`, `first_record` removed; `sync`, `contribute`, `load_for_acceptance` use `locate`. Checked with grep of every `locate(` call.
- Contract case 1 (main moved): checked by a probe (real binary, moved main). `status`, `sync`: exit 2, empty stdout, `blt:` refusal. Test `loop_lookup_refuses_when_main_checkout_is_missing` passes.
- Contract case 2 (`core.bare=false` in linked, true in common): checked by a probe (`extensions.worktreeConfig`). `status`, `archive`: exit 2, bare-repository refusal. Test `loop_lookup_refuses_worktree_of_bare_repository_with_worktree_config` passes.
- Linked checkout, subdirectory of it, folder outside Git: checked by a probe; results as before (`Issue: B1 (open)`, outside: `no .blt registry found above ...`, exit 2).
- `blt` missing, and `git` missing: checked by a probe; exit 2 with a message each.
- Files unreadable or empty, failure in the middle of a change, parallel work: not used here, because the lookup is read-only (one `blt check --json` call) and writes nothing; no state to leave half done. A run started again gives the same result: checked by a probe (repeated runs).
- Submodules, long histories, case-insensitive file systems, another OS: not used here, because blt-loop no longer reads Git files; the lookup is in `blt`. Newline in the main path: covered by the test `loop_linked_worktree_finds_main_checkout_ending_in_newline` (passes).
- Mutants, in a copy in a temporary directory:
  - blt failure ignored (`locate` returns `here` after a `blt` error): killed by 3 of 4 `loop_lookup_*` tests.
  - `blt_dir` dropped when `BLT_DIR` is set: killed by 4 tests (`loop_follows_blt_dir` and others).
  - Contract points about text (README, loop/README): no mutants needed.
  - Note: the first two mutant runs passed only because the build was stale; after a touch and rebuild the mutant was killed. Not a finding.
- Scope: the change in `src/store.rs` (bare check in the main worktree, `-z` listing with fallback) is needed so `blt` refuses case 2; the description says `blt` already refuses it, but it did not. This is inside the aim of the issue.

## Not verified

- `git worktree list -z` fallback on a Git without `-z` (before 2.36): only Git 2.43.0 here. A test with a shim would confirm.
- `cargo +1.89 test` from the handoff: not run.
- Windows paths in `locate` (`#[cfg(windows)]`): not built.
