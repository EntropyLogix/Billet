# Audit: B131, round 08 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff: HEAD
`c5f5563253a14694dbba5b43b39bc445346317fc`, diff `bbd28c370b9f`,
untracked `e69de29bb2d1`. Its base is current `main`
(`90f21c6495ffe0cc8c1f7f747986a32c69bf892b`). The round changes one
test assertion at `tests/cli.rs:26103` and no product code.

## Findings

None. The handoff has no missing contract notes.

## Verified claims

- The B136 test checks zero renumber commits without a renumber and
  one after each of two receives, with a new tip each time
  (`tests/cli.rs:26059-26107`). It rejects false tips, restores the
  true tip, and shows that `contribute` accepts the replaced
  candidate, keeps the work, updates the pull request, and leaves
  upstream main alone (`tests/cli.rs:26148-26189,26251-26273`).
  A mutant gave the second renumber commit a plain subject. The test
  failed on line 26103 with zero `Renumber` commits instead of one.
- The other renumber tests check that the old renumber is gone from
  both the branch and the issue history. One new renumber stays, with
  the author's work, title, and identity
  (`tests/cli.rs:29532-29546,29692-29761`).
- The wait is 1800 seconds by default, or the set value. The round 07
  decision still holds: an invalid file stops before the wait, with
  the cause, verdict, and next step. The test sets 900 seconds in
  three forms and checks a merge with green CI
  (`tests/cli.rs:29882-29905,29942-29988`).
- Audit-only reports findings and the verdict without a push, CI
  approval, merge, or comment. Its retry keeps the flag, and a
  workflow change still stops it (`tests/cli.rs:28421-28479,29023-29068,
  29135-29195`). In a temp copy, a probe repeated an accepted audit
  with red CI and a changed mock lead reply. It showed the saved
  findings, started no new session, and left the fork unchanged.
- The exact SHAs or the same patch after a clean rebase can reuse an
  accepted local audit. A changed author head, contract, or patch
  runs a new audit, and a skip or refusal does not count
  (`tests/cli.rs:29069-29108,29202-29528`). A report in the pull request
  does not count; the test leaves that report in place and checks
  that fresh roles run (`tests/cli.rs:27575-27607`).
- No-audit still needs green CI for the current head, a good `blt
  check`, and safe paths. The test checks no audit sessions, the skip
  line in the output and merge record, and stops for red CI, a
  protected path, a changed workflow, or a failed `blt check`
  (`tests/cli.rs:29767-29863`). The skill requires the person's
  request in this session (`loop/SKILL.md:55-60`). The main result
  gives the exact SHA or the reason main could not move
  (`tests/cli.rs:27562,28990`).
- The round 08 count assertion was the only test change, and the
  mutant above covers it. The other checks use unchanged tests or
  check text. The audit-only repeat also has a separate probe.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`, `git diff
  --check 90f21c6495ffe0cc8c1f7f747986a32c69bf892b`, and `cargo clippy
  --quiet --locked --all-targets -- -D warnings` passed. `cargo test
  --quiet --locked` passed all 357 tests (13 lib and 344 CLI),
  including the B136 candidate test and the CI wait test. Cargo ran
  offline. Git status showed no changes from the probe or mutant.

## Not verified

No live GitHub or macOS run. The tests used local Git and GitHub
stubs on Linux.
