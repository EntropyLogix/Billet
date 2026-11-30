# Decision: B36, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test the base branch when crew starts outside the main checkout

- Change: add a test for contract point 2. In worktree mode, start `blt-crew dev ID` for a new issue from a linked worktree whose branch has a commit that the main checkout's branch does not have. Do not change the product code for this; today it is correct (`make_worktree` uses `$MAIN_BRANCH`).
- Where: `tests/cli.rs` (new test or a new part of `crew_project_mode_worktree_makes_and_keeps_the_issue_worktree`).
- Done when: the test asserts that the new worktree's HEAD is the tip of the main checkout's branch and that the `Worktree:` line says "made by crew from <main checkout's branch>". The mutant "in `make_worktree`, use `$(git -C "$here" rev-parse HEAD)` instead of `$MAIN_BRANCH`" fails the test.

### D2 (P3) Refuse a path that git still registers as a worktree, before the claim

- Change: today a path that git registers as a worktree but that is gone from disk passes `plan_worktree`. Then crew claims the issue, `git worktree add -b` makes the branch and fails on the path, so the issue stays `claimed` with no handoff, and the next `blt-crew dev ID` refuses because of the branch crew just made. Make `plan_worktree` also find the planned path among the worktrees git registers, and refuse in the same way as for an existing path (name it, say crew does not reuse or remove it, `Next:` for a person, for example `git worktree prune`), before the claim.
- Where: `crew/bin/crew` `plan_worktree`; `tests/cli.rs` `crew_project_mode_refuses_an_existing_path_or_branch` or a new test.
- Done when: with `git worktree add -b other ../Proj-b1 main && rm -rf ../Proj-b1` before the first `blt-crew dev B1` in worktree mode, crew refuses with exit 2 and names the path; the issue is still `open`; no `.blt/docs/<key>` exists; no branch `b1-…` exists. After `git worktree prune`, `blt-crew dev B1` succeeds. A test asserts all of this.

### D3 (P3) Make the dev role text true when an issue keeps a place from another mode

- Change: `crew/roles/dev.md` says "When the line `Crew mode:` says `worktree`, crew made this worktree and its branch for {{ID}}". That is false for an issue that started in checkout mode and keeps the main checkout after the mode changed to worktree: crew prints `Crew mode: worktree` and `Worktree: <main checkout> (branch main)`. Tie the sentence to what is true, for example to the words "made by crew" in the `Worktree:` line, and keep the rule that the developer never makes another worktree when one is recorded.
- Where: `crew/roles/dev.md`, "While you work", first point; the test that checks the role text, if it quotes this sentence.
- Done when: no sentence of the dev role text says that crew made the worktree in the case of `crew_project_mode_change_keeps_an_issue_in_progress` (first part: checkout → worktree, code in the main checkout). The gates pass.

### D4 (P3) Hand over through crew

- Change: after D1–D3, run `blt-crew dev B36` from `/config/workspace/Billet-b36`, write the round 02 handoff with the fingerprint, run the gates from the README, and submit with `blt review`.
- Where: `.blt/docs/20351b/review/round-02/handoff.md`.
- Done when: `blt-crew status B36` shows the round 02 handoff, and its `Code:` line matches.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-4 (README/SPEC text not tested) | Contract point 8 asks the documents to be updated, and lists the tests it requires; it does not ask for tests of document text. The lead checked README.md and SPEC.md by reading, and they match the code. Do not add such tests. |
| Mutant M18 (crew reads `$ROOT/.blt/config.json` instead of `$BLT_DIR/config.json`) | Equivalent mutant: `blt` requires BLT_DIR to name a `.blt` directory, and crew sets ROOT to its parent, so it is the same file. No change. |

## Decided by the person

- The three decisions recorded in the round 01 handoff are confirmed by the person: (1) `blt-crew config` is a minimal configurator that sets only the mode, and B35 adds profiles later; (2) in the worktree path only the issue ID is lower case, the checkout directory name stays as it is (`../Billet-b36`); (3) in both modes the worktree that a handoff records wins, and only a person moves the code, by editing the `Worktree:`/`Branch:` lines of the handoff. Do not change these.
- The person rewrites the issue description (the contract) to record these decisions. The developer does not change the description.

## Sources

- `.blt/docs/20351b/review/round-01/audit-lead.md` (the only report of this round; no other auditor had started).
- `.blt/docs/20351b/review/round-01/handoff.md`.
