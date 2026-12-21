# Audit: B238, round 01 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B238` reported code matching the handoff: HEAD `f6f7383cf0295305d50595c9ecf36d80ac7021a8`, diff `29616360701a`, untracked `e69de29bb2d1`. I read `/config/workspace/Billet-b238` and its two-file diff. The worktree still has only the two handed-over test files modified.

## Findings

None.

## Verified claims

- Change 1 is done. `tests/loop_prompts/sandbox.rs:452-471` converts a `roles` file to `Entry::Link("run")` only when the sibling `run` entry is also a file with equal bytes. `snapshot` calls it only when `cfg!(windows)`. Unix keeps the existing symlink walk. The Linux targeted test and full suite passed. Windows-target clippy passed, and the handoff records two successful Windows executions with 19 `loop_prompts` tests each.
- Change 2 is done. `tests/loop_prompts.rs:1549-1580` has a Windows-only test that accepts equal mirror bytes and rejects `other\n` bytes. The assertion lines were read. The test is included in the Windows test binary and the handoff records it passing on billet-win.
- No product writer changed. The diff contains only `tests/loop_prompts.rs` and `tests/loop_prompts/sandbox.rs`, so the roles writer remains unchanged.
- Gates run in `/config/workspace/Billet-b238`: `cargo fmt --all -- --check` passed, `cargo clippy --locked --all-targets -- -D warnings` passed, `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` passed, `cargo test --locked --test loop_prompts --quiet` passed with 23 tests, `cargo test --locked --quiet` passed with 887 passed and 1 ignored, and `git diff --check` passed.
- Files missing, unreadable, not made by the tool, or empty: not used here because the changed helper only transforms entries already returned by `walk`; it requires both file entries and equal bytes, while `walk` retains its existing error handling. The existing snapshot change test covers creation and deletion.
- A tool or command failing in the middle: not used here because the change is a pure in-memory snapshot transformation with no external mutation.
- Parallel work: not used here because the helper has no shared or persistent state.
- Submodules, nested checkouts, renames, and long histories: not used here because the helper consumes normalized relative keys from one snapshot and does not inspect Git history or checkout metadata.
- Another OS, Git version, long paths, and case-insensitive filesystems: Linux gates passed and the handoff records Windows test runs. The local Windows test could not be linked because `link.exe` is unavailable. The helper uses logical snapshot keys and does not depend on Git version.
- A run started again or stopped in the middle: not used here because the change has no persisted state or recovery path.
- Mutants for the two behavior points are Windows-only. No local Windows executor is available, so I did not claim a local mutant run. The handoff's billet-win executions cover the added equal-byte and unequal-byte assertions. Text, snapshot, and gate points need no mutants.
- The contract lists no `Contract notes:` IDs. There were no other auditor reports to merge.

## Not verified

- I did not rerun `CLEAN=1 sh tmp/remote-test.sh billet-win ...`. The script copies the repository to another machine, which the repository instructions prohibit without an explicit request. The handoff includes its exit-0 logs and test counts.
- The MSRV command `cargo +1.89 test --locked --quiet` was not rerun. The handoff records it passing, and the current stable full suite passed.
