# Steps: code on its own branch

Do the steps below in this order. Never use `--force` or `-D`.

1. **Commit the code.** In {{WORKTREE}}, run `git status --porcelain`. If
   it shows changes outside the registry, commit all of them as one commit
   on {{BRANCH}}:
   `cd {{WORKTREE}} && git add -A -- . ':(glob,exclude)**/.blt/**' && git commit`.
   If `git status --porcelain` still shows changes after the commit, stop.
2. **Rebase.** Run `{{CLOSE_COMMAND}} --rebase`.
   On a conflict in scope, it records a `Conflict key:` and aborts the
   rebase so the branch is as before. Show the conflict and stop. Fix it
   only if the person then says yes to that conflict in this session,
   then follow "Conflict fix" below. On any other failure, stop.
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

**Conflict fix** (only after the person's yes): run `{{CLOSE_COMMAND}}
--approve-conflict KEY` with the key shown to the person. If the target
or conflict changed, show the new conflict as `Next:` says and wait for
a new yes; fix nothing first.

At each rebase conflict, before editing or staging, run
`git ls-files --unmerged` in {{WORKTREE}}. If a line starts with `160000`, run
`{{CLOSE_COMMAND}} --check-base` before ending the rebase; it saves the
stop for this round and refuses. Follow its `Next:` line and do not end
the rebase if saving failed. If the fix would change a gitlink
(submodule), stop and hand it to the person. In either case, do not run
gates, merge, or finish.

After `--approve-conflict` prints `Conflict: approval saved`, fix the
files in {{WORKTREE}} (keep both sides where possible), `git add` them,
and run `git -c rerere.enabled=false rebase --continue`. If another
conflict stops it, run the gitlink check above first. Go on only if the
person's yes in this session covers that fix; else ask and wait for yes,
then fix it and continue the same rebase. Do not run `--approve-conflict`
during the rebase. If you abort, return to step 2 and get a new yes
before any fix.

After the rebase, run `{{CLOSE_COMMAND}} --check-base` and run the gates
in {{WORKTREE}}. If a gate fails, stop without saving a pass or merging.
If the gates pass, run the `Save the pass` command from the check, merge
with the command in step 3 (stop on failure; do not rebase again), and
finish with `{{CLOSE_COMMAND}} --finish-conflict --summary TEXT`, never
`--finish`.
