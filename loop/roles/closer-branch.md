# Steps: code on its own branch

Do the steps below in this order. blt-loop printed only the steps that are
not done: it left out the steps before the first one that is not done.
Each step keeps its number in the full list of 4.
Never use `--force` or `-D`.

1. **Commit the code.** In {{WORKTREE}}, run `git status --porcelain`. If
   it shows changes outside the registry, commit all of them as one commit
   on {{BRANCH}}:
   `cd {{WORKTREE}} && git add -A -- . ':(glob,exclude)**/.blt/**' && git commit`.
   If `git status --porcelain` still shows changes after the commit, stop.
2. **Rebase.** `cd {{WORKTREE}} && git rebase {{MAIN_BRANCH}}`. On a conflict, run
   `git rebase --abort` so the branch is as before, and stop.
3. **Merge.** GATED is the base on which the gates last passed: first
   {{BASE}}, the base of the audited code. In {{WORKTREE}}, run
   `git merge-base HEAD {{MAIN_BRANCH}}`: this is NEW, the new base. Then
   run `git diff --name-only GATED NEW -- . ':(glob,exclude)**/.blt/**'`
   there. If it prints nothing, {{MAIN_BRANCH}} changed no files outside
   `.blt`, and the gate result stays valid. If it prints files, run the
   repository's gates (AGENTS.md and the guidelines it names) in
   {{WORKTREE}} again. If a gate fails, stop. If they pass, set GATED to
   NEW. Then merge: `cd {{MAIN}} && git merge --ff-only {{BRANCH}}`.
   If the merge fails and `git merge-base --is-ancestor {{MAIN_BRANCH}} HEAD`
   in {{WORKTREE}} also fails, {{MAIN_BRANCH}} moved after the rebase:
   this is not a stop. Do step 2 and this step again; keep GATED. After 3
   failed merges, stop.
4. **Finish.** Run `{{FINISH}}`. When the command has `--summary TEXT`,
   put one line about what the work changed, from the handoff, in place
   of TEXT.

Then tell the person the hash and subject of the code commit of step 1,
if there is one, the lines of the `--finish` output, and that nothing was
pushed.
