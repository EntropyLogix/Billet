# Steps: code on its own branch

Do the steps below in this order. blt-loop printed only the steps that are
not done: it left out the steps before the first one that is not done,
and for an issue that is already closed it also left out step 6. Each
step keeps its number in the full list of 7.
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
4. **Remove the worktree.** Do this from {{MAIN}}, not from inside the worktree:
   `cd {{MAIN}} && git worktree remove {{WORKTREE}}`.
5. **Delete the branch.** `cd {{MAIN}} && git branch -d {{BRANCH}}`.
6. **Close.** `{{BLT}} close {{ID}} --reason TEXT --summary TEXT`. The
   reason is "accepted in round {{ROUND}}"; the summary is one line about
   what the work changed, from the handoff.
7. **Commit the registry.** Commit only the files of {{ID}}, so that
   {{MAIN_BRANCH}} has the issue closed:
   `cd {{ROOT}} && git add -A -- ':(glob).blt/*/{{KEY}}.md' {{DOCS}} && git commit`.
   Before the commit, `git diff --cached --name-only` must show only those
   files; other changes in the registry stay as they are.

Then tell the person the commits (hash and subject), that {{ID}} is closed,
that the worktree and the branch are removed, and that nothing was pushed.
