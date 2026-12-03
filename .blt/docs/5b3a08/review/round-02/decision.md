# Decision: B69, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Stop when `git ls-remote` fails

- Change: when `git ls-remote` for the tag on `origin` fails with an error (not the "no match" exit 2), `packaging/release.sh` stops with a `release:` message and exit 1, before the gates. A test shows it with no network (for example a `git` wrapper first on `PATH` that exits 128 for `ls-remote`): exit 1, the message, and no `cargo` call. Source: lead-1. Contract: "Each step stops on an error".
- Where: `packaging/release.sh:67-69`; `tests/cli.rs`, `release_script_refuses_before_network` or a new test.
- Done when: the test passes; a mutant that takes the error as "no tag" makes it fail.

### D2 (P3) Test the good path of step 1

- Change: a test case in which every step-1 check passes (on `main`, clean tree, version matches, no tag here or on `origin`, `origin` not ahead, `gh auth status` passes) shows that the script goes to the gates: the first `cargo` stub call is `cargo fmt --check`. Source: 2-1.
- Where: `tests/cli.rs`, `release_script_refuses_before_network` or a new test.
- Done when: the test passes; mutant MC (`--exit-code` removed from `git ls-remote`, `packaging/release.sh:67`) makes it fail.

### D3 (P3) Make the "behind" test need `git fetch`

- Change: in the test for `release: main is behind origin/main`, move `origin` `main` ahead so that the local `refs/remotes/origin/main` does not change (for example from a second clone). Source: 2-2.
- Where: `tests/cli.rs:17894-17904`.
- Done when: the test passes; mutant MA (the `git fetch --quiet origin main` line removed, `packaging/release.sh:65`) makes it fail; mutant M13 still makes it fail.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

Nothing. No contract point is changed: D1 to D3 follow the contract as it is. Supervised session; no question for the person.

## Sources

- `.blt/docs/5b3a08/review/round-02/handoff.md`
- `.blt/docs/5b3a08/review/round-02/audit-2.md`: 2-1 accepted (D2, P3), 2-2 accepted (D3, P3).
- `.blt/docs/5b3a08/review/round-02/audit-lead.md`: lead-1 accepted (D1, P2).
- Round-01 decision D1 to D3: done (see audit-lead, Verified claims).
