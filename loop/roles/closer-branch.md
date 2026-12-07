# Steps: code on its own branch

Do the steps below in this order. Never use `--force` or `-D`.

1. **Commit the code.** In {{WORKTREE}}, run `git status --porcelain`. If
   it shows changes outside the registry, commit all of them as one commit
   on {{BRANCH}}:
   `cd {{WORKTREE}} && git add -A -- . ':(glob,exclude)**/.blt/**' && git commit`.
   If `git status --porcelain` still shows changes after the commit, stop.
2. **Rebase.** `cd {{WORKTREE}} && git rebase {{MAIN_BRANCH}}`. On a conflict, run
   `git rebase --abort` so the branch is as before, and stop.
3. **Merge.** Run `{{CLOSE_COMMAND}} --check-base`.
   If the check says `Gates: run again`, run the repository's gates (AGENTS.md and the guides it names) in
   {{WORKTREE}}. If a gate fails, stop. If they pass, run the `Save the pass`
   command from this check. If the check says `Gates: still valid`, do not
   run the gates again. Then merge:
   `cd {{MAIN}} && git merge --ff-only {{BRANCH}}`.
   If the merge fails and `git merge-base --is-ancestor {{MAIN_BRANCH}} HEAD`
   in {{WORKTREE}} also fails, {{MAIN_BRANCH}} moved after the rebase:
   this is not a stop. Do step 2 and this step again. After 3 failed
   merges, stop.
4. **Finish.** Run `{{FINISH}}`. When the command has `--summary TEXT`,
   put one line about what the work changed, from the handoff, in place
   of TEXT.
