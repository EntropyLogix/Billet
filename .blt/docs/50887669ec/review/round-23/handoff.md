# Handoff: B129, round 23

## Summary

Stage 6 is ready for audit. Stage 5 was committed as `4159bd2` before
stage 6 work entered the branch. No later stage started.

## Changes

- Rust runs `dev ID`, the review lead, and `audit ID --extra [N]`.
  The shell still runs archive audit and the later stages.
- The developer checks claims and mode before worktree creation. It
  keeps the last worktree of this run or starts one from the main
  checkout branch, then writes the handoff.
- Review roles create or keep reports and the decision from the built-in
  texts. They read and compare the handoff fingerprint in the recorded
  code folder.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: usage, routing and status | `dev/forms` and `audit/review-forms` check the exact refusals, including frozen review, a wrong holder, a wait for a ready note, a bad auditor number and a missing report. `handoff_routes_contract_and_review_but_not_archive_forms` checks which calls reach Rust. `audit/review-archive-routing` checks the shell output of closed and multi-ID audit. |
| D1: claim and checkout | `dev/checkout` checks a first claim, an existing handoff, a detached checkout, linked code with a main registry, and a run with no Git repo. It also checks rework with and without a prior decision. `dev/config-faults` checks unclaim and claim failures and the `dev 1` reload as `B1`. `dev/unix-missing-tools` checks missing `blt` and `git`. |
| D1: worktree and handoff | `dev/worktree` checks the branch name, the files and ref made by Git, path and branch conflicts, a stale Git entry, a missing kept worktree, a detached main checkout and a bare repo. Call 17 checks that a registry in a linked worktree still starts code at the main tip. `dev/checkout` calls 18-20 check place line updates and the reopen cutoff. |
| D1: round files and reports | `audit/review-checkout` checks first, later and first after reopen, new and existing templates, the order of reports and the first free auditor. Calls 2-3 create and keep `audit-3.md` with higher reports already present. `audit/review-allocate-fault` checks refusal without any file change. `audit/review-worktree` checks first and later rounds for both lead and extra. |
| D1: fingerprint | `audit/review-worktree` checks exact match, a tracked file change in the recorded code folder, and a code folder with no Git repo. `audit/review-checkout` checks a missing handoff, a missing fingerprint and a missing recorded worktree. The diff and untracked hashes stay as printed. |
| G2 and G4: recording | Ten recorded groups, with 101 calls. The first capture used the Linux recorder before the Rust port went into the issue worktree. Changed recipes were recorded again from `git archive v1.5.0 loop` in scratch at `4159bd2` with the recipe rename step when needed. Other expected files stayed byte for byte. No written case. |
| QA: mutants | Tests caught gates removed for frozen review, first-role wait and takeover; wrong branch, stale path ignored, old place kept across reopen, old place lines kept, a noncanonical claim reload, and lost shell dispatch. They also caught a bad auditor number accepted, a wrong start number, failure to skip an occupied report, a skip over the first free report, lost fixes mode or prior decision, the wrong code folder, wrong fingerprint results and the wrong template state. In scratch, `dev/worktree` calls 7 and 17 caught the stale path and wrong main branch; `dev/config-faults` call 4 caught the noncanonical reload; `audit/review-checkout` call 2 caught auditor 6 in place of 3. |
| Q3 and QB: scope | The diff since `4159bd2` covers only stage 6 and its shared helpers, hand-off and tests. No change to `tests/cli.rs` was needed. |

## Contract notes

- No `Contract notes:` IDs were printed for this round.
- Final install, package, shell removal and cross-platform runtime
  checks are not verified in this round.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  pass, 496 tests each, including 440 CLI tests with the hand-off and
  20 golden harness tests. Recorded cases pass on Linux in the shell
  and hand-off forms that apply to each case.
- `cargo clippy --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `sh -n loop/bin/loop` and `git diff --check`: pass.
- No macOS or Windows runtime run. No commit, push, CI run or install
  from the branch in night mode.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 4159bd213219e6fe2a51a6417dce8fa67166e8fa diff 55e47529fe02 untracked 0e2361fb8785
