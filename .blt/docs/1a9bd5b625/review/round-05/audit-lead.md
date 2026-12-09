# Audit: B131, round 05 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `64968eb482fe673c811e1dbe49c1fd7ef1c38482`,
diff `2be2c426e498`, untracked `e69de29bb2d1`. I read the diff from
the merge base with `main`. Git status in the worktree did not change.

## Findings

### lead-1 (P2) Some retry steps drop `--audit-only`

- Where: `loop/bin/loop:3618-3620,4120-4137,6039-6053`.
- Problem: The usage stop and four pull request checks tell the person
  to run `receive N` without `--audit-only`. With a valid number this
  means take, not audit only. It can push, approve CI, or merge.
- Reproduce: In the issue worktree, run `./loop/bin/loop receive 0
  --audit-only`. It exits 2 with `Next: run blt-loop receive N with a
  pull request number`. In a scratch probe, call `receive_check_pr`
  with `RECEIVE_RETRY="blt-loop receive 7 --audit-only"` and an otherwise
  valid response with `state: closed`. It prints `Next: run blt-loop
  receive N with an open pull request number`. A wrong repository,
  wrong base branch, or head that is not a fork gives the same loss of
  the flag. No GitHub call was made.
- Expected: A `Next:` command to retry or choose a valid pull request
  keeps `--audit-only` when that mode was selected. A separate take
  command after acceptance can still omit the flag.

## Verified claims

- Round 04 D1 partly passes: a lead refusal and a stop when the fork
  does not allow edits keep the flag, and acceptance gives a separate
  take command (`tests/cli.rs:28214-28231,28294-28309`). The probe found
  the cases above. No mutant was needed for the retry text.
- Round 04 D2 passes: no CI result or a failed CI run still stops and
  prints the saved acceptance once, with no new audit. A green result
  lets the take merge (`tests/cli.rs:28194-28200,28249-28292`).
- Round 04 D3 passes: the test sets two Git times instead of waiting
  (`tests/cli.rs:26283-26292,28561-28627`). Turning off both renumber
  reuse paths made the same-base and rebased tests fail at
  `tests/cli.rs:28625` and `:28593`.
- Audit-only prints the findings and verdict, and makes no GitHub write
  (`tests/cli.rs:28214-28248,28315-28372,28564-28579`). The tests caught
  mutants that added the CI inspection, merged, or posted a comment.
  The renumber test checks the fork ref even when the candidate differs.
- Same SHAs and equal patches reuse a local decision, including after a
  receive push (`tests/cli.rs:28249-28292,28479-28638`). New author
  heads, changed contracts and changed patches audit again; a skip,
  refusal or report in the PR does not count (`tests/cli.rs:26814-26846,
  28382-28464,28643-28708`). The tests caught mutants that disabled
  recall or ignored the author head, contract or patch match.
- The second renumber leaves one receive commit and keeps the author's
  work (`tests/cli.rs:28712-28730,28872-28941`). All three replacement
  tests failed when the mutant kept the old renumber.
- No-audit takes with green CI on the pushed head and no audit session.
  It records the skip and respects the protected path, workflow, failed
  CI and `blt check` stops (`tests/cli.rs:28947-29054`). Tests caught
  mutants that removed the skip or bypassed each stop. The shared safe
  checkout and Git settings still apply before the mode split
  (`loop/bin/loop:6075-6092,6130-6161`; existing test
  `tests/cli.rs:26939-26951`). `loop/SKILL.md:55-60` requires the
  person's request in this session; no mutant for this text.
- The tests check the 1800-second default, the loop file setting, and
  both `Main:` lines (`tests/cli.rs:26801,28170,29060-29150`). No mutant
  for the settings and output points.
- `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --quiet --locked --all-targets -- -D warnings` passed.
  `cargo test --quiet --locked` and `cargo +1.89 test --quiet --locked`
  each passed all 349 tests (13 lib, 336 CLI). Cargo ran offline.
- The handoff lists no contract notes. There are no note IDs to check.

## Not verified

No live GitHub or macOS run was used. The local tests use GitHub stubs.
