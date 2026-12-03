# Questions: architect, B72

## Question

The note of 2026-12-03 09:32:35 UTC says: "the closer steps after the merge become code (blt-loop close ID --finish), and session_run commits after the closer session ends. This replaces the note of 09:30 and answer A." The body of B72 and `architecture.md` do not have `--finish` yet (contract audit CA1). Before I write it, I need your decisions. I read `role_close`, `session_run`, `record_session` in `loop/bin/loop`, and `roles/closer.md`, `closer-branch.md`, `closer-main.md`.

Facts: today the closer model does, after the merge, step 4 `git worktree remove`, step 5 `git branch -d`, step 6 `blt close ID --reason "accepted in round N" --summary TEXT` (TEXT: one line the model writes from the handoff), step 7 the registry commit. In the main checkout: step 2 close, step 3 the registry commit. `role_close` already finds which steps are done (`start`).

**1. What `blt-loop close ID --finish` does.**

- **A (my recommendation):** after all checks of `close ID` of today (code is the accepted code, it is merged into main), it does in code only the steps that are not done: on its own branch, remove the worktree, `git branch -d`, `blt close`, commit the files of the issue; in the main checkout, `blt close`, commit the files of the issue. Subject `Close TITLE`. It refuses, with `Next: blt-loop close ID`, when the code is not yet merged (steps 1-3 left). The closer role files lose steps 4-7 (2-3 in the main checkout); their last step becomes "run `blt-loop close ID --finish ...`". The model keeps only commit, rebase, gates and merge.
- **B:** your own scope.

**2. The close summary (`blt close --summary`), which today the model writes.**

- **A (my recommendation):** the closer gives it: `blt-loop close ID --finish --summary TEXT`. On an issue that is already closed, `--summary` is not needed.
- **B:** code makes it, for example from the issue title. Then the closer gives nothing.

**3. What is left of answer A (the `Uncommitted:` line of `status`, and the commit in plain `close ID`).**

- **A (my recommendation):** all commits of B72 come from one code path, `--finish`. Plain `close ID` acts as today (prints the closer role from the first step not done, or refuses). For a closed issue whose files are not committed, `status` shows `Uncommitted: PATH ...` and `Next: blt-loop close ID --finish`. `--finish` on such an issue (also one closed by hand, without an accepted decision: your case "close ID commits them and stops") only commits, and does not archive. The checks of today still run first for an issue closed by the loop.
- **B:** keep answer A as it was: plain `close ID` commits the files of a closed issue, and `--finish` is only for the steps after the merge.
- **C:** no `Uncommitted:` line and no commit for an issue closed by hand: the person commits it, as today.

**4. The commit in `session_run`.**

- **A (my recommendation):** after `record_session` writes the end of a closer session with exit code 0, and only when the issue is closed and files of the issue are not committed (usually only `sessions.jsonl`): the commit step of `--finish` only (no worktree, branch or close step). Subject `Record the sessions of TITLE` when it has only documents, `Close TITLE` when it has the issue file. `session wait` prints `Commit: HASH SUBJECT` or `Not committed: TEXT`. When the issue is not closed (the closer stopped), no commit.
- **B:** `session_run` runs the whole `--finish` (all steps left) after every closer session with exit code 0. This needs answer B of question 2, because there is no model to give the summary.

Answer each with A, B or C (or your own words).

## Answer

The B72 body is already rewritten; read it with blt show B72.
1. A.
2. A.
3. A.
4. Neither: as in the body. Inside a closer session of work or session one, --finish does not commit. session_run commits once, after record_session
writes the end of the session: subject Close TITLE, with the end line in it. It commits when the issue is closed and has files not committed, for 
any exit code. session wait prints Commit: HASH SUBJECT or Not committed: TEXT. One registry commit for each close.
