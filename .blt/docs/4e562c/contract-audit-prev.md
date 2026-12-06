# Contract audit: B95

## Verdict

changes needed

## Findings

### CA1 (P1) A Git merge of an issue file that both sides changed always conflicts, so the owner's note cannot reach the branch

- Owner: architect
- Where: architecture A4; contract "Change" 1 (third sentence) and 2 ("keeps the owner's upstream notes that sync brought"); "Done when", contribute: "an issue open upstream (... keeps the owner's note ...)"; person's answer in `questions/02-architect.md`, case 2.
- Problem: A4 brings owner changes to an issue open upstream through "Git's normal three-way merge". When the fork has changed the same issue file, the merge conflicts. Each `blt` change rewrites front-matter lines next to each other (`status`, `assignee`, `updated_at`, `closed_at`, `claim_id`) and adds lines at the end of `## Notes`. A fork that sends an issue open upstream has always claimed and closed it. So when the owner adds a note after the fork took the issue, sync always stops. The "Done when" case "keeps the owner's note" cannot pass, and the person's case 2 never works. The contract gives no other merge rule for issue files.
- Reproduce: a probe in a new temporary directory, with real `blt`. Upstream: `blt init`, `blt add First`, commit, then clone it as the fork. Upstream: `blt note KEY "owner note" --by owner`, commit. Fork: `blt claim KEY`, `blt review KEY`, `blt close KEY --reason ok`, commit, `git fetch`, `git rebase origin/main`. Result: `UU .blt/closed/KEY.md` with a conflict at `closed_at` (between `updated_at` and `release`). A cherry-pick or merge of the same two changes gives the same three-way result.
- Expected: the architect gives a rule that brings the owner's notes when the fork also changed the issue. For example, take the fork's front matter, body and history, and add the upstream notes that the fork does not have, in time order. The rule also says which conflicts still stop. If the only rule is "stop", the person must agree to it again (their answer asks to keep the notes), and the "Done when" case becomes a test of that stop.

### CA2 (P2) Issue branches made before sync conflict at the closer's rebase, and their numbers change

- Owner: architect
- Where: contract "Change" 1 (checks of sync) and the design's stop table; architecture A3, "Risks". AGENTS.md: "Every issue is worked on its own branch in a linked worktree ... (`../Billet-bN`) ... integrated with `git rebase main`"; `loop/roles/closer-branch.md` step 2 (`git rebase {{MAIN_BRANCH}}`).
- Problem: sync stops only for a running session and for uncommitted changes. Between sessions, an issue in work can have its own branch and worktree, made from the old `main`, with all files committed. sync replays `main` without the files of upstream issues and drops commits that are then empty, so the old local commits are on the issue branch but not on the new `main`. The closer's `git rebase main` then replays them again. A commit whose patch changed in the replay no longer matches by patch ID, so the rebase conflicts or adds the old issue files again. Also, sync gives new numbers, and blt-loop names new worktrees by number (`plan_worktree`: `$(basename "$MAIN")-$lower`). An old worktree `Billet-b96` can then belong to another issue, and `dev` of the new B96 stops at "the path ... already exists". The contract has no rule for this case, and no test covers it.
- Reproduce: a probe in a new temporary directory, with plain Git (the replay of A3 left `main` the same as `origin/main` because every local commit was empty). Fork: `Add k1` (`.blt/open/k1.md`), `Code k1`, `Close k1` (moved to `.blt/closed/k1.md`); branch `dev` from it with `Code k2`. Upstream: `Code k1`, `Close k1` with another number. Fork: `git reset --hard origin/main`, then on `dev`, `git rebase main`. Result: `AA .blt/closed/k1.md`; `main..dev` still lists `Add k1`, `Code k1` and `Close k1`.
- Expected: the contract chooses one rule and tests it. For example: sync stops while a local branch or linked worktree of an issue that is not closed exists (with the `blt-loop:` and `Next:` lines of that stop), or sync also moves such branches onto the new `main` in the same replay.

### CA3 (P2) The contract does not say which commits are the code commits, or how to get the change ID of one commit

- Owner: architect
- Where: architecture A5; contract "Change" 3; "Done when", closer.
- Problem: A5 says that CHANGE is "the change ID that blt-loop already uses for the handoff's `Change:` line". That ID is for the whole accepted change, from a base to the tip, across any number of commits (`loop/bin/loop`, `check_code` and `accepted_on_main`: `change_of "$base" "$candidate"` with `$candidate~j`). In the branch mode, the work on `main` after `git merge --ff-only` can be more than one commit: the developer's commits of each round and the closer's commit (`loop/roles/closer-branch.md`, steps 1 to 3). A5 does not say: which commits of `main` the closer lists (all in `BASE..tip`? only those with a change outside `.blt`?); whether CHANGE of each is `change_of HASH^ HASH`; or what happens to a commit that changes only `.blt` files. Every such commit has the same empty change ID, so "the one commit in `upstream/<main>..<main>` with that change ID" is not one commit.
- Reproduce: read `check_code` (lines 1367-1383) and `accepted_on_main` (lines 1385-1408) in `loop/bin/loop`, and `closer-branch.md`. A branch with two commits gives one `Change:` ID for both, and that ID matches neither commit alone.
- Expected: A5 names the commits for each closer mode (`closer-main.md`, `closer-branch.md`), for example "each commit in `BASE..tip` of `main` that changes a file outside `.blt`, oldest first, with CHANGE = `change_of HASH^ HASH`". It also says that commits with no code change are not listed.

### CA4 (P2) The renumber rule of contribute conflicts with "keeps its upstream number"

- Owner: architect
- Where: contract "Change" 2, third item ("then `Renumber <issue title>` if the number is not the one after the largest upstream number"); "Words" (an issue open upstream "keeps its upstream number"); architecture A2; "Done when", contribute ("its number does not change").
- Problem: an issue open upstream has a number that is at most the largest upstream number, so it is never "the one after the largest upstream number". Read as written, item 2 renumbers it. That leaves a gap at its old number and fails `blt check` (item 4). "Words" and "Done when" say the opposite. A developer cannot meet both texts.
- Reproduce: upstream has B1 to B106; B50 is open upstream, and the fork closed it. Item 2 asks for `Renumber` to B107; "Words" and the test ask for B50.
- Expected: item 2 says: "`Renumber <issue title>` only for a local issue whose number is not the one after the largest upstream number; an issue open upstream keeps its number". The architecture's "Approach" (contribute) says the same.

### CA5 (P3) "both closer modes" has two meanings

- Owner: architect
- Where: contract "Done when", closer: "the `code commits:` note in both closer modes".
- Problem: blt-loop has two closer step files (`closer-main.md`, `closer-branch.md`) and two `--finish` modes (`FINISH_MODE` `finish` and `session` in `finish_run`). The text does not say which pair it means.
- Reproduce: `ls loop/roles/closer-*.md`; `grep -n FINISH_MODE loop/bin/loop`.
- Expected: name them, for example "with code in the main checkout and on its own branch".

## Sources

- Read: `blt show B95` (Version a4bce1ec9563b4ce), `design.md`, `architecture.md`, `questions/02-architect.md`, AGENTS.md, CONTRIBUTING.md ("Send a change", "Commits"), SPEC.md lines 130-165, `loop/README.md` table rows 0a-8, `loop/SKILL.md` syntax, `loop/roles/closer-main.md`, `loop/roles/closer-branch.md`, `loop/templates/handoff.md` (`## Summary`) and `summary.md` (`## Work`), `.github/workflows/ci.yml` (no `blt check` now), `.github/pull_request_template.md`.
- `loop/bin/loop`: `usage`, `refuse` (exit 2), `next_step`, `archive_next`, `change_of`, `check_code`, `accepted_on_main`, `main_code`, `finish_run`, `kept_place`, `plan_worktree`.
- `src/check.rs`: `ProblemKind::DuplicateNumber` exists (lines 50, 91, 651).
- `blt check` on this repository: "registry is clean", exit 0. The `number:` lines are 1 to 109 with no gap (A12 says 106; the rule holds).
- `blt --help`: no command deletes an issue, so a gap comes only from changes by hand or from the fork flow.
- Site: `site/index.html`, `site/styles.css`. The wide Closer is at x 920..1120, y 428..500; the tall Closer is at y 916..980, with "handoffs stay in .blt/docs/" at y 1012; the left return paths of the tall diagram end at y 844; the aspect ratios are `1124 / 596` and `400 / 1024`. The design's new coordinates fit these.
- Probes in new temporary directories, deleted afterwards (CA1, CA2). `git status` of the repository was unchanged afterwards.

## Not verified

- How the design's site coordinates render at 320 px, 760 px and 1280 px (no browser run).
- `git ls-remote --symref` against a local bare repository (A7) and `git push --force-with-lease` to it (A11); they are standard Git, not run here.
