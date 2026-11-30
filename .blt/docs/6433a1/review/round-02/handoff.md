# Handoff: B34, round 02

## Summary

All seven items of the round-01 decision are done. `blt-crew close ID`
now resumes after a stopped closer: it prints only the steps from the
first one that is not done. It commits the registry in the registry's own
directory (a subdirectory works, with and without BLT_DIR). It refuses a
registry that is not in the main checkout's repository, and a handoff
without `Worktree:`/`Branch:` lines. New tests protect the texts named in
D3, D4, D5 and D7. Every mutant named in the decision fails a test (see
Checks run).

## Changes

- D1: `role_close` (crew/bin/crew, `check_registry`) refuses before any
  step when `git rev-parse --show-toplevel` in the registry's directory
  fails or is not the main checkout. The message gives `<path>/.blt`, says
  "named by BLT_DIR" or "found from the current directory; BLT_DIR is not
  set", and "closes B1 by hand". The registry commit in both step files
  is now `cd {{ROOT}} && git add -A -- ':(glob).blt/*/KEY.md' DOCS && git commit`
  (new `{{ROOT}}` placeholder). It is step 7 in closer-branch.md and step 3
  in closer-main.md.
- D2: the steps of closer-branch.md are now 1 commit, 2 rebase, 3 merge
  (with the gates before it), 4 remove the worktree, 5 delete the branch,
  6 close, 7 commit the registry. closer-main.md keeps 1 commit, 2 close,
  3 commit the registry. crew finds the first step that is not done from
  git and Billet, prints `Start: step N of M`, and drops the lines of the
  earlier steps (an awk filter on the numbered items). The checks are: the
  worktree is dirty outside .blt; the branch is not on the main branch; the
  branch is not merged; the worktree or the branch still exists; the issue
  is not closed; the issue's files are not committed. A closed issue is
  accepted when only the registry commit is left. When that commit is done,
  crew refuses with "is closed and its registry files are committed".
  Code check: on a run where the fingerprint matches, crew writes
  `Change: <hash>` under `Fingerprint:` in the handoff. The hash is of
  `git diff-tree -p -U0` from the audited base (`merge-base HEAD0 main`) to
  the worktree tree, with hunk headers and index lines made the same.
  After the closer committed, rebased, or merged, crew accepts the branch
  only if the worktree is clean outside .blt and, for some j up to the
  number of audited commits + 1, `tip~j` is on the main branch and the
  change `tip~j..tip` has the same hash. In every other case it refuses with
  "changed after the closer committed it" and a new `Next:` line (no
  "restore the code"). Before the commit (HEAD is still the handoff's
  HEAD), the old refusal with "restore the code of round NN" stays. After
  the worktree and the branch are removed, the code is not checked. The
  gates now run when `git merge-base HEAD main` in the worktree is not the
  audited base. crew prints this base in step 3, so the check is still
  correct when a resume starts at step 3.
- D3, D4, D7: new prose assertions in `crew_closer`. SKILL.md assertion in
  `crew_shows_people_only_the_usage_forms`.
- D5: the flow rule list in `crew_review_loop` has the README row 5, and
  the lead output must say "The person starts the closer (`blt-crew close
  ID`); never run `" and not "The person closes the issue".
- D6: when the handoff is missing or has no `Worktree:` or `Branch:`
  line, crew refuses: "the handoff of ID does not record where the code
  is: HANDOFF has no Worktree: and Branch: lines." Its `Next:` line says
  what to add, or to close by hand.
- closer.md: the intro and the stop rule say that a new `blt-crew close
  ID` prints only the steps that are left. crew/README.md Role details
  describe the refusal, the resume, the `Change:` line, and the registry
  commit in the registry's directory.
- Tests: the old `crew_closer` is replaced by a `Closer` fixture
  (tests/cli.rs:8642) and four tests: `crew_closer`,
  `crew_closer_resumes_after_each_step`,
  `crew_closer_commits_a_registry_in_a_subdirectory`,
  `crew_closer_refuses_a_registry_outside_the_repository`. The fixture
  reads each printed step, checks that it is the expected command
  (tests/cli.rs:8850), and runs it with sh.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 subdirectory, 4 cases | `crew_closer_commits_a_registry_in_a_subdirectory` (tests/cli.rs:9217): registry `main/sub`, branch and main mode, with and without BLT_DIR. The printed commands run, including `cd main/sub && git add ...` (tests/cli.rs:8850). The last commit holds only the issue's files (tests/cli.rs:8913). `main:sub/.blt/closed/KEY.md` exists, the log has one code commit and one registry commit (tests/cli.rs:8901), status closed. |
| D1 refusal | `crew_closer_refuses_a_registry_outside_the_repository` (tests/cli.rs:9227): BLT_DIR to a registry not in git (main and branch mode), BLT_DIR to a registry in another git repository, and a registry above the repository without BLT_DIR. Each checks the full stderr (tests/cli.rs:9258) and that status, HEAD, handoff, issue status and worktree did not change (tests/cli.rs:9267). |
| D1 mutant | registry commit with `cd {{MAIN}}` in closer-branch.md or closer-main.md: killed (crew_closer). |
| D2 resume | `crew_closer_resumes_after_each_step` (tests/cli.rs:9206): stop after each of steps 1–7 (branch) and 1–3 (main). Run close again and assert `Start: step N+1` (tests/cli.rs:8961), the step numbers N+1..M (tests/cli.rs:8969), and no done step or command (tests/cli.rs:8974). Then run the rest and check the end state (`assert_closed`, tests/cli.rs:8894). A stop after the last step is refused as done (tests/cli.rs:8932). |
| D2 code changed after commit/merge | `crew_closer`: an uncommitted change after the code commit (tests/cli.rs:9099) and after the merge (tests/cli.rs:9134), an amended code commit (tests/cli.rs:9108), and an extra commit before (tests/cli.rs:9113) and after the merge (tests/cli.rs:9140) are refused. Main mode: an amended commit (tests/cli.rs:9190). |
| D2 mutants | start always 1: killed. Accept any code after a commit (return before the j loop): killed. Refuse every closed issue: killed. |
| D3 | tests/cli.rs:9078, 9079, 9084. Mutants (a), (b), (c): each killed. (d) is killed by any of them. |
| D4 | tests/cli.rs:9076 ("allows, for this issue only, the steps below"), tests/cli.rs:9299 (SKILL.md). Both mutants killed. |
| D5 | tests/cli.rs:7559 (flow row 5), tests/cli.rs:7878 (lead). Both mutants killed. |
| D6 | tests/cli.rs:9038 (the full refusal). `Closer::refused` asserts that no close refusal has "(branch )" or "out  in" (tests/cli.rs:8776). Mutant that skips the check: killed. |
| D7 | tests/cli.rs:9085, 9086 (branch), 9170, 9171 (main). Mutants: each of the four killed. |

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: all pass (lib 11, cli 80).
- `cargo +1.89 test --locked`: all pass (lib 11, cli 80).
- `sh -n crew/bin/crew`: ok.
- A mutant script (in the project's tmp/, deleted after use) applied each
  mutant from D1–D7 and some extra ones, and ran the relevant tests:
  18 of 18 killed.

## Disputed

None. One remark on D2 "for each step": the gates are part of step 3
(merge), not a step of their own. crew cannot see whether gates passed, so
a separate gates step could never count as done. With the gates in step 3,
the merge shows that step 3 is done, and every step can be found as done
or not done.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b34
Branch: b34-closer-role
Fingerprint: HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0 diff 0ff452c6f7b1 untracked ca6c2b68bb0a
