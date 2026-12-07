# Audit: B127, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `19277ac7926e899834a2946ebbf1f39a27ae9e11`, diff `4f3093492bc1`, untracked `e69de29bb2d1`. The probes and mutants ran in a copy. `git status --short` did not change in either live checkout.

## Findings

### lead-1 (P1) Receive can merge without `yes`

- Where: `loop/bin/loop:4572-4576`.
- Problem: The shell drops NUL bytes when it reads the answer. It treats `y\0es` as `yes`. In the probe, the new issue went to audit and the pull request merged.
- Reproduce: In a copy, use the new issue and green CI setup from `tests/cli.rs:26557`. Pass `Some("y\0es\n")` to `f.receive` in place of `Some("yes\n")`. The probe saw exit 0, `Lead: accepted`, and `Merged: #7`.
- Expected: Reject this answer, print `Next:`, and stop before audit, push, CI approval, or merge.

## Verified claims

- New issue with `yes`: `tests/cli.rs:26631-26655` checks the title, both body lines, the exact question, reports, and merge. A mutant that refused `yes` failed at the exit check.
- New issue with no answer: `tests/cli.rs:27252-27274` checks the refusal, `Next:`, no audit or reports, the same fork tip, and no CI approval or merge. A mutant that treated end of input as `yes` failed because receive merged.
- Round 01 D1: `tests/cli.rs:26833-26895` checks that `blt show --json` reads `open` and `blt check` passes with U+00A0 before the status colon. Receive merges the known issue and a request with no issue without asking. A mutant that asked for known open issues failed. A separate probe with a closed base issue and the prefix `TEST-` also merged without asking.
- Base proposal: `tests/cli.rs:26927-26949` checks that approval in the fork does not skip the question, and that `no` stops before audit. A mutant that skipped the question for any known issue failed.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`, and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed. `cargo test --locked --quiet --test cli loop_receive_` passed 9 tests. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed 13 library and 323 CLI tests.
- `loop/README.md:504-505` states when the question is asked. `blt show B127` and the handoff list no contract notes. No mutants for text or for points checked by a probe.

## Not verified

- Live GitHub: the tests and probes use local remotes and a fake `gh`.
