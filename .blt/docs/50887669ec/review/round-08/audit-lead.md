# Audit: B129, round 08 (lead)

## Verdict

accepted

## Code state

`Code: matches the handoff (HEAD 29aba2abe9a35b9dea1544fc36e835e256bb1748 diff 9005840283e8 untracked e69de29bb2d1)`.
`git diff 29aba2a` shows only `.github/workflows/ci.yml` and
`src/loop/main.rs`. No new files, tests, or stage 2 work. The probes used
a new folder in `tmp/`. `git status --short` was unchanged after them.

## Findings

None.

## Verified claims

- Linux CI: `.github/workflows/ci.yml:20-22` sets `fetch-depth: 0`.
  In local clones of the same branch, `git archive v1.5.0 loop` failed
  with exit 128 at depth 1 and passed with full history. The command
  also passed in the worktree. `tests/loop_golden.rs:780-790` records the
  warning, checks the exact text and exit code, checks that a second
  recording has the same bytes, and replays it. The test passed in both
  Linux suites. The workflow setting is configuration; no mutant.
- Windows Clippy: `src/loop/main.rs:46-50` checks for a regular file
  on both systems and checks execute permission only on Unix. Clippy
  passed for `x86_64-pc-windows-msvc`. On Linux a probe put a directory
  named `blt`, a file without execute permission and a broken link
  before a working `blt` in `PATH`. The warning named the working
  version. With only the first three entries there was no warning.
  No new test or behavior; the probe checks the Unix path, and the
  Windows lint gate checks the code changed to fix that lint.
- Gates: `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`,
  `cargo clippy --locked --quiet --target x86_64-pc-windows-msvc --all-targets -- -D warnings`,
  `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`,
  `cargo run --locked --quiet -- check`, and `git diff --check 29aba2a`
  all passed. Each full suite passed 461 tests (430 CLI and 17 golden
  harness tests). Nothing was installed from the branch.
- Round 07 D1 and contract notes: no `Contract notes:` IDs in the role
  header. The last navigator note on B129 limits this round to the two
  stage 1 CI fixes. D1 (stage 2, including B147 and the `Next:` part of
  B105/B138) is still due after the fix commit and green CI. No golden
  cases changed.
- Other first-round cases do not apply to this diff. It adds no product
  writes, multi-step changes or steps to resume. It does not change
  parallel work, submodules, nested checkouts, renames, or how paths
  are read. The probes cover the history depth and file checks changed
  here.

## Not verified

- GitHub Actions on the fix commit and native runs on Windows and
  macOS. Windows Clippy is a cross-target check, not a native run.
