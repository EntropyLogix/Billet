# Audit: B112, round 09 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD
`ef57d5ea02bb6e67c23f8224878a974d43387122`, diff `404cd9b0570a`,
untracked `e69de29bb2d1`. The worktree did not change during this audit.

## Findings

### lead-1 (P1) A hidden submodule change can enter the accepted commit

- Where: `loop/bin/loop:1413-1419,1680-1695`.
- Problem: In main mode the submodule check skips a gitlink when the
  handoff commit and current HEAD point to the same commit. Git can
  hide a different checkout from the fingerprint, but the temporary
  index still picks it up. The closer writes it into the accepted file
  list and can reuse a gate result from the wrong checkout.
- Reproduce: Set `diff.ignoreSubmodules=all`. Hand off a `code.txt`
  edit on main with both the gitlink `deps/lib` and its checkout at A.
  A gate checks that `deps/lib/gate.txt` contains `good`. Leave the
  gitlink at A, check out B with `bad`, and commit a file only in
  `.blt`. The probe confirmed that the diff and untracked fingerprints
  still match and the gate now fails. `close ID` prints `Gates: still
  valid`, adds `File: deps/lib` to the handoff, and prints a commit for
  both files. The printed commit records B and the printed finish
  closes the issue. In a second probe, commits moved the gitlink to B
  and back to A while the checkout stayed at B. Close asked for gates
  but still put `deps/lib` in the accepted file list.
- Expected: Stop on the hidden checkout mismatch before updating the
  handoff, saving gate state, or showing commit steps. Name the
  submodule. A gitlink edit that was visible in the audited diff and
  still matches that diff is not a hidden mismatch.

## Verified claims

- Round 08 D1: `tests/cli.rs:14701-14792` checks refusal before a
  handoff write when main's gitlink changed, checks the accepted file
  list after the checkout is fixed, and checks that a failed gate
  blocks finish. The test caught a mutant that skips all gitlinks in
  the main check. `lead-1` covers a different case.
- Round 08 D2: `tests/cli.rs:14796-14902` checks refusal before a
  branch check or save, unchanged gate state, and a fresh pass saved
  for the new base. It caught both mutants: skip the check for
  `--check-base`, or skip it for `--gates-passed`. The retry in
  `loop/roles/closer-branch.md:12-19` needs no hash; no text mutant.
- Round 07 D1: `tests/cli.rs:14906-15015,15297-15444` checks old
  save commands and a fresh pass on the changed inputs. Each mode's
  test caught its mutant that ignores the save ID.
- Main gate results and commit names: `tests/cli.rs:15019-15223,
  15501-15547` checks registry commits and merges, a code move, a
  failed gate, finish after a late move, and code changed and restored.
  The tests caught mutants that count `.blt`, ignore code, skip
  intermediate commits, or let finish use a stale pass. Commit names
  are checked by the same tests; no separate text mutant.
- Main refusal: `tests/cli.rs:15589-15632` checks changed diff,
  changed untracked files, and a diverged HEAD. Each of the three
  mutants that lets one of these cases pass was caught.
- Branch gate base: `tests/cli.rs:14519-14661` checks registry-only
  and code moves, commit names, a failed gate, and the saved base.
  The tests caught mutants that count `.blt`, hide a gitlink change,
  or save the old base.
- `tests/cli.rs:15550-15585` still passes. The diff does not change
  `accepted_on_main`; the previous decision kept that rule. No
  mutant for this unchanged point.
- The two new tests passed. `cargo fmt --all -- --check`,
  `sh -n loop/bin/loop`, `git diff --check "$(git merge-base main HEAD)"`,
  and `cargo clippy --locked --quiet --all-targets -- -D warnings`
  passed. `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and
  308 CLI tests with the default `TMPDIR`. No mutant for a gate command.
- The probes ran the copied tool in new local repositories. A control
  with a visible gitlink edit in the handoff still listed that edit
  after a registry-only move. No mutant for the probes. The contract
  has no contract note IDs and the handoff lists none.

## Not verified

None.
