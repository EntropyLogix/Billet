# Audit: B212, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff (HEAD f53afbf, diff e909d0b57116). Only `tests/cli.rs` changed; no product code.

## Findings

none

## Verified claims

- Diff read (`git diff main` in the worktree): `write_script` writes the script in a child `sh` and sets mode 755; `archive_blt_shim` and `add_archive_git_shim` use it. The test process never holds a write fd to the shim, so a fork from another thread cannot inherit it. Cause (ETXTBSY on exec of a shim still open for write) is named in the handoff and is consistent with `src/loop/issue.rs` mapping the spawn error to exit 2.
- `cargo test --locked --test cli loop_archive`: 39 passed.
- `cargo fmt --all -- --check`: passed. `cargo clippy --locked --all-targets -- -D warnings`: no output, passed.
- Named test, 120 runs, 16 parallel, with 6 busy CPU loops: 0 failures.
- Files missing/unreadable/empty: not used here, test helper only; `write_script` asserts child exit status.
- Failing mid-change: checked by reading; the assert fails the test loudly, no silent state.
- Parallel work, repository, system, restart cases: not used here, because the change is a test helper with no product or repository behavior.
- Mutants: none made. The contract has no product behavior point; the old bug is a race that a mutant cannot reproduce reliably.
- Other fixtures with the same race: recorded in B217 (proposed), outside this contract.

## Not verified

- Full suite and MSRV (1.89) runs from the handoff were not repeated; only the archive tests, fmt and clippy were.
