# Audit: B136, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `20c7dbd54f1362074fca069cccec6b905f2fdd5b`,
diff `e281a05f6154`, untracked `e69de29bb2d1`. The worktree was unchanged
after the probes.

## Findings

### lead-1 (P1) A long history on an issue path hides a valid receive base

- Where: `loop/bin/loop:8018-8020`, `8067-8092`.
- Problem: The new order finds the rename past unrelated commits. When
  many newer commits touch the renamed path, it tries them first and
  runs out of tries before it finds the valid chain.
- Reproduce: In a copy, use the two real `receive` pushes from
  `tests/cli.rs:26192-26315`, including the reflog expiry after the first
  push. Instead of changing `owner-marker.txt`, add or change a line at
  the end of `moved.txt` for 256 commits after the rewrite. In the 257th
  commit, remove that line so the final file matches the rewrite. The
  second `receive` pushes the right file. `contribute` reports
  `the search limit was reached` and stops. The fork tip and upstream
  do not move, and there is no PR edit.
- Expected: `contribute` proves both steps and updates PR 7. It keeps
  the contributor's edit and the upstream rewrite. It still stops
  without a push or PR edit when it cannot prove the tip.

### lead-2 (P2) Tests do not guard the final replay comparison

- Where: `loop/bin/loop:8030-8032`, `tests/cli.rs:26011-26181`.
- Problem: All 21 `loop_contribute` tests pass if the final log
  comparison is replaced with `exit 0`. The existing unknown-tip
  cases stop before this check.
- Reproduce: In a copy, use the case with one `receive` push and no
  renumber. Amend only the message of its last commit and put that tip
  on the test origin. The code and issue trees, base and commit count
  stay the same. The unmutated script refuses the tip and leaves both
  remotes and the PR unchanged. The mutant returns 0 instead of 2.
- Expected: Keep a test for this case. It must check refusal, no push
  and no PR edit, and fail without the final comparison.

## Verified claims

- Round 05 D1: Both chain tests at `tests/cli.rs:26186-26315` pass.
  Each runs two real `receive` pushes and expires the first reflog
  entry. Both keep the contributor edit and the upstream rewrite,
  update PR 7 and leave upstream unchanged. The unrelated-file test
  also checks the last value of `owner-marker.txt`. It fails when path
  order is removed. The lead-1 probe also confirms that the limit
  message differs from a mismatch and leaves the remote and PR alone.
- The proof compares at the exact final base (`loop/bin/loop:8030-8032`).
  The normal tests at `tests/cli.rs:25629` and `26011-26181` reject
  unknown tips, extra notes and extra paths. The final-compare mutant
  passes those tests but fails the lead-2 probe. The push uses the
  checked tip (`loop/bin/loop:8301`); the test at `tests/cli.rs:26319`
  catches a push without a lease.
- The tests at `tests/cli.rs:25704-26007` check new worktree creation
  from current main, both notes and code commits in order, retry with
  no extra note, and code already on upstream. The tests fail if the
  old handoff is reused, only the last code note is sent, retry always
  adds a note, or an absent change is treated as covered on upstream.
- `CONTRIBUTING.md:44-51` and `loop/README.md:497-504` give the fork
  steps. `loop/README.md:395-405` explains the new worktree. Checked
  the text and the contract notes list; no mutant is needed for text.
- `sh -n loop/bin/loop`, `git diff --check` against the merge base,
  `cargo fmt --all -- --check`, and `cargo clippy --offline --locked
  --quiet --all-targets -- -D warnings` passed. The full tests on the
  default toolchain and Rust 1.89 each passed 13 library and 329 CLI
  tests.

## Not verified

None.
