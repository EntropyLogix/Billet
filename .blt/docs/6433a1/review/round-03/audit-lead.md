# Audit: B34, round 03 (lead)

## Verdict

changes needed

## Code state

crew reports: matches the handoff (HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0
diff 910c9a778196 untracked ca6c2b68bb0a). I audited the worktree
/config/workspace/Billet-b34 (branch b34-closer-role). Probes and mutants
ran in a copy under the main checkout's `tmp/`, deleted afterwards.

## Findings

### lead-1 (P1) The clippy gate of the README fails

- Where: tests/cli.rs:9277 (`crew_closer_rejects_a_base_outside_main`,
  `c.refused(&format!("the commits of b1 are not the accepted change of round 01."))`).
- Problem: the README gate is
  `cargo clippy --locked --all-targets -- -D warnings` (README.md:610).
  It fails with `clippy::useless_format` on this line, so the test target
  does not compile under the gate. The handoff says "`cargo clippy -- -D
  warnings` — passed": that command leaves out `--all-targets`, so it does
  not check tests/cli.rs.
- Reproduce: `cd /config/workspace/Billet-b34 && cargo clippy --locked --all-targets -- -D warnings`:
  `error: useless use of format!  --> tests/cli.rs:9277:15`, exit 101.
- Expected: the four README gates pass, and the handoff names the gate
  commands as the README writes them.

### lead-2 (P2) The closer integrates the code of a closed issue when the code is uncommitted

- Where: crew/bin/crew `role_close`, branch mode, the block after
  `check_code "$tip"`: `merged` is computed from `tip`; with
  `[ "$STATUS" = closed ] && [ "$merged" = no ] && closed_before_integration`
  a closed issue passes when `tip` is an ancestor of the main branch, and
  then `dirty "$WORKTREE"` gives `start=1`.
- Problem: contract point 8: "If the code is not on `main`, crew refuses
  before any step ... The closer never integrates the code of a closed
  issue." When the developer did not commit (the common case: HEAD0 is the
  base, which is on `main`) and a person closes the issue before
  integration, `tip` is on `main`, so crew counts it as merged. The
  accepted code is only uncommitted changes in the worktree, not on `main`,
  but crew prints steps 1, 2, 3, 4, 5, 7 and the closer commits, rebases and
  merges the code of the closed issue. The same holds when the branch has
  developer commits that are on `main` and more uncommitted code.
- Reproduce: probe (a test with the `Closer` fixture, linked, no developer
  commits): `blt close B1 --reason x --summary y`, then `blt-crew close B1`:
  exit 0, `Code:  matches the handoff (...)`, `Start: step 1 of 7`, steps
  printed `[1, 2, 3, 4, 5, 7]`. Running steps 1–5 puts `code.txt` = `b` on
  `main` while B1 is closed.
- Expected: a closed issue whose accepted code is not on the main branch is
  refused before any step with the point-8 message, also when the code is
  uncommitted in the worktree (whatever `tip` is). A test covers this case
  and asserts the full refusal and that nothing changed.

### lead-3 (P3) README and step text do not describe contract point 8

- Where: crew/README.md Role details (the paragraph "When the closer
  stopped ..."); crew/roles/closer-branch.md, the first paragraph ("crew
  printed only the steps from the first one that is not done").
- Problem: the README says "A closed issue whose registry files are not
  committed gets only the registry step." That is no longer true: a closed
  issue whose branch is merged but whose worktree is not removed gets steps
  4, 5, 7 (test `crew_closer_skips_close_for_a_closed_merged_issue`). The
  README does not say that crew refuses a closed issue whose code is not on
  the main branch, nor that a person then reopens it or integrates by hand
  (decision round 02, D4 "Where: ... crew/README.md Role details").
  closer-branch.md says crew printed the steps "from the first one that is
  not done", but for a closed issue step 6 is left out in the middle.
- Reproduce: `grep -n -i 'closed\|reopen' crew/README.md crew/roles/closer*.md`
  in the worktree: no text on the refusal or on `blt reopen`.
- Expected: the README states the point-8 rules (closed + code on main:
  `blt close` counts as done; closed + code not on main: refusal, reopen or
  integrate by hand) and no longer says "only the registry step";
  closer-branch.md does not say that only earlier steps are left out.

### lead-4 (P3) The point-8 refusal after a removed branch is not tested, and refusal tests do not check that nothing changed

- Where: crew/bin/crew `role_close`, the line
  `[ "$STATUS" = closed ] && closed_before_integration` in the branch where
  `refs/heads/$BRANCH` is missing; tests/cli.rs
  `crew_closer_rejects_a_closed_unmerged_issue` (9357) and
  `crew_closer_rejects_a_removed_branch_before_merge` (9286).
- Problem: the mutant that removes that line (crew then gives the general
  "not seen on main" refusal instead of the point-8 message) survives every
  test (M8 below). `crew_closer_rejects_a_closed_unmerged_issue` checks only
  a substring and not that nothing changed (round 02 D4 asked for "full
  refusal, nothing changed"); `crew_closer_rejects_a_removed_branch_before_merge`
  checks a substring without the `Next:` line and does not check the
  handoff (round 02 D3 asked for "the full refusal" and "handoff apart from
  what crew records").
- Reproduce: apply M8 in a copy, `cargo test --locked --test cli crew`:
  22 of 22 pass.
- Expected: a test with a closed issue, the branch removed, and the code
  not on main asserts the full point-8 refusal; the refusal tests above
  assert the full message with its `Next:` line and that HEAD of main, the
  issue status and the handoff (apart from the `Change:` line) did not
  change. M8 fails a test.

### lead-5 (P3) The proof of the merge reads the whole history of the main branch

- Where: crew/bin/crew `accepted_on_main`:
  `for candidate in $(cd "$MAIN" && git rev-list "$MAIN_BRANCH")`.
- Problem: when the branch is removed, crew walks every commit of the main
  branch, with at least two `git diff-tree` runs per commit, until it finds
  the change. When there is no proof (the refusal case), it reads the full
  history. Commits older than the audited base cannot hold the accepted
  change.
- Reproduce: probe: closer step 1, `git worktree remove` + `git branch -D b1`,
  then 1000 commits on main, then `blt-crew close B1`: refusal after
  23.5 s. With 300 commits after a real merge (proof found): 4.5 s. The time
  grows with the length of the history.
- Expected: the search reads only commits that can hold the accepted change
  (not commits before the base of the audited code), so the time does not
  grow with the age of the repository; the existing tests keep passing.

## Verified claims

Gates, run by me in /config/workspace/Billet-b34:

- `cargo fmt --all -- --check`: exit 0.
- `cargo test --locked`: lib 11, cli 88, all pass.
- `cargo +1.89 test --locked`: lib 11, cli 88, all pass.
- `cargo clippy --locked --all-targets -- -D warnings`: fails (lead-1).
  `cargo clippy --locked -- -D warnings` (the handoff's command): exit 0.

Previous decision (round 02), item by item:

- D1: done. `crew_closer_resumes_committed_branch_after_main_moves`
  (tests/cli.rs:9227) has two developer commits and main moved; it asserts
  Start 2, then Start 3 after the rebase. It does not stop after the merge
  (steps 3–5 run together), but mutant M1 (`limit=1` in `check_code`) is
  killed by it and three other tests.
- D2: done. `crew_closer_rejects_a_base_outside_main` (9266) asserts the
  refusal, unchanged HEAD and status. M2 killed.
- D3: done in the code, README sentence replaced. Tests at 9286 and 9300
  read and pass; M3 ("branch missing → merged" restored) killed by
  `crew_closer_rejects_a_removed_branch_before_merge`; M4 (`limit=1` in
  `accepted_on_main`) killed. Test gaps: lead-4. Speed: lead-5.
- D4: partly done. Merged + closed skips step 6 (test 9319, M5 killed);
  closed + unmerged branch refused (test 9357, M6 killed); main mode closed
  + uncommitted code refused (test 9377, M7 killed). Not done: closed issue
  with uncommitted code and a tip on main (lead-2); README (lead-3); M8
  survived (lead-4).
- D5: done. Test 9395 asserts the full message; M9 killed.

Mutants per contract point (each in a copy, `cargo test --locked --test cli crew`):

- Point 1: M12 (remove "Never push, unless the person tells you to.")
  killed by `crew_closer`.
- Point 2: M2 killed; M17 (accept a fingerprint mismatch without a
  `Change:` line) killed by `crew_review_loop`.
- Point 3: M13 ("run the repository's gates" → "you may run ...") killed by
  `crew_closer`.
- Point 4: M14 (`blt close` without `--summary`) killed by nine tests.
- Point 5: M15 (status `Next:` back to "a person closes it") killed by
  `crew_closer`, `crew_review_loop`.
- Point 6: M16 (drop the same-repository check) killed by
  `crew_closer_refuses_a_registry_outside_the_repository`.
- Point 7: M1, M3, M4 killed; M11 (no `start=7` for a closed issue with
  the branch removed) killed by five tests.
- Point 8: M5, M6, M7 killed; M10 (closed main mode starts at step 2)
  killed by three tests; M8 survived (lead-4). The behavior gap lead-2 has
  no test at all.

Other probes:

- Main mode, issue closed by hand after the code was committed by hand,
  before crew ever ran (no `Change:` line): crew refuses "the code of B1 is
  not the code of the last handoff" with `Next:` "... blt rework". It
  refuses, which is the safe side; see "Not verified".

## Not verified

- The case above (closed by hand, code committed by hand, crew never ran):
  the refusal's `Next:` line proposes `blt rework`, which does not apply to
  a closed issue. Contract point 8 says committed code in the main checkout
  counts as on main; without a `Change:` line crew has no hash to prove it.
  Whether this case must be accepted is a question of the contract; I did
  not raise it as a finding because the closer never makes this state.
