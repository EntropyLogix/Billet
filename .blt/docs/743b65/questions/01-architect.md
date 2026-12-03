# Questions: architect, B72

## Question

I read `loop/bin/loop` (`role_close`, `registry_committed`, `session_run`, `record_session`, `session_report`, `close_archive`) and `loop/roles/supervisor.md`, `closer-branch.md`, `closer-main.md`. Facts:

- `session_run` writes the closer's end to `sessions.jsonl` (`record_session`) after the closer process ends, so after its commit. No change to the closer can put this line in its own commit.
- `blt-loop close ID...` already makes a commit in code, without a model, for archive summaries (subject `Archive issue documents`).
- The supervisor may run only `blt-loop` commands now (`supervisor.md`, Limits).

**1. Who makes the commit of the issue files after the closer?**

- **A (my recommendation):** blt-loop, in code. `blt-loop close ID` on a closed issue whose code is already integrated (only the registry commit is left) commits the files of the issue that are not committed (`.blt/*/KEY.md` and its documents), and only them, with no role session, as it does for archives. `status` shows these files in a line, with `Next: blt-loop close ID`. The supervisor, after the closer ends, runs `status`; when it shows the line, it runs `blt-loop close ID` and tells the person the commit. Good: no model can skip it; tests can prove all three cases; the supervisor keeps "only `blt-loop` commands"; a person uses the same command by hand. Cost: blt-loop fixes the commit subject (it cannot read AGENTS.md), and the supervisor commits through blt-loop, not with `git` as the description says.
- **B:** the supervisor model runs `git add -A -- FILES && git commit` itself, as the description says now. A model can skip it, as the closer of B71 did; tests can check only the text of `supervisor.md` and `status`; the supervisor gets git rights.
- **C:** `blt-loop session wait` commits by itself when it reports a closer that ended with exit code 0 and the issue is closed. The supervisor does nothing more. But a `wait` that commits is unexpected, and a closer run by hand without `work` still leaves the files.

**2. Commit subject** (with A or C blt-loop writes it):

- My recommendation: `Close TITLE` when the commit has the issue file (the closer skipped step 7: the same subject step 7 gives), and `Record the sessions of TITLE` when it has only documents (the usual case: only `sessions.jsonl`).
- Or one fixed subject for both, as for archives, for example `Record issue files`.

Answer with A, B or C, and the subject choice (or your own).

## Answer

1. A.
2. The architect's subjects: "Close TITLE" when the commit has the issue file, "Record the sessions of TITLE" when it has only documents.
Also: today `blt-loop close ID` on a closed issue is the archive form. When the closed issue has files that are not committed, `close ID` commits 
them and stops; the archive stays a separate, optional Next:. Put this case in the contract and in a test.
