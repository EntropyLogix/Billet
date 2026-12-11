# Handoff: B129, round 21

## Summary

Stage 5 is ready for audit. `design ID`, `arch ID` and contract
`audit ID` run in Rust. Stage 6 did not start.

## Changes

- `src/loop/contract_role.rs` checks issue state, keeps or takes claims,
  reads role notes and writes the built-in templates. A new audit keeps
  the last report only as 1.5.0 does.
- `src/loop/issue.rs`, `src/loop/status.rs` and `src/loop/text.rs` share
  issue reads, `Next:` and template rendering with the port.
- `loop/bin/loop` hands off only these forms. It still selects the
  `audit` form before passing the contract role to Rust.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: record before port | `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens -- --exact` passed before the Rust change. It recorded seven cases with the checked script from `git archive v1.5.0 loop`. No recorded output was edited. |
| D1: design and arch | `design/lifecycle` checks force claim on a blocked issue, a kept claim, a takeover, a numeric ID, the last role note, the Read list and new and existing documents. It checks both the claim file and the document bytes. |
| D1: contract audit | `audit/rollover` checks all four `Contract by:` lines, a stale previous report, copy on `changes needed`, removal on `no findings` and `accepted with notes`, and keep on an unset or unknown verdict. `audit/linked` checks that only the main registry gains the claim and report. |
| D1: refusals | `design/gates` and `arch/gates` check missing and extra args, no registry, a missing issue, claim failure, proposed, deferred, claimed by a person, review, closed and an unknown state. `arch/takeover-faults` checks failed release, failed claim after release and failed read after claim. `audit/gates` checks usage, a missing issue, proposed and deferred issues, and refusal if the issue changes to review at the second read. |
| D1: hand-off | `tests/loop_golden.rs:1049` checks exec of `design`, `arch` and contract `audit` via a relative `BLT_LOOP_RUST` from below the registry. Review audit, extra audit, archive audit and `dev` stay in the shell. `renamed/actions` keeps the old-name refusals. |
| D1: matched output | The goldens passed in shell and hand-off modes. The eight stage 5 cases also passed in direct Rust mode on Linux in a scratch copy; Windows target Clippy builds the native path. |
| D1 and QA: mutants | In a fresh scratch copy, 22 mutants failed assertions: usage, defer, proposal, foreign claim, review and closed refusals, force, keep, release, takeover warning, reload, existing document, prior note, authors, document order, previous copy and cleanup, dangling copy, each of the three hand-offs, and too broad an audit hand-off. The unchanged copy passed first. |
| Q3 and QB: scope | `git log -1` gave `7893582`, the accepted stage 4 commit. The diff from it changes only stage 5. |

## Contract notes

- No `Contract notes:` IDs in the role header.
- `audit/linux-copy-dangling` is `written` under E1. A Linux `cp` probe
  refused a dangling destination link and made no target. Rust keeps
  exit 2 and the same files but leaves out the `cp` error line.
- No CLI tool shim changed. With the shell entry, `audit` still needs
  the shell tools for its form check. Direct Rust does not use them.
- Final install, package, shell removal and CI checks wait for their
  stages.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked` and `cargo +1.89 test --locked`: pass,
  496 tests each, including 440 CLI tests and 20 golden harness tests.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `sh -n loop/bin/loop` and `git diff --check`: pass.
- No macOS or Windows runtime check. No commit, push, CI run or install
  from the branch in night mode.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 78935825feec40e5b173bea0de7681fe770e9212 diff 7e223947eff9 untracked 426f9add61ae
