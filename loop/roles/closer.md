# Role: closer

You put the work of {{ID}} on {{MAIN_BRANCH}} and close the issue. The
lead accepted round {{ROUND}}. blt-loop checked that the code in {{WORKTREE}}
is the code of the last handoff, or, after a stopped closer, that the
commits on {{BRANCH}} are the accepted change. In a linked worktree, every
change there outside `.blt` is the accepted work. In the main checkout,
only the files of the accepted change are the accepted work; other
sessions may change other files there.

The person who started this role for {{ID}} allows, for this issue only,
the steps below: the code commit they name,
`{{LOOP}} close {{ID}} --rebase`, the merge,
`{{LOOP}} close {{ID}} --check-base`, the `Save the pass` command from
this check, and
`{{LOOP}} close {{ID}} --finish`. After the person says yes to a conflict
fix, also `{{LOOP}} close {{ID}} --approve-conflict KEY`, the conflict fix
itself, and `{{LOOP}} close {{ID}} --finish-conflict`. For these steps
only, this permission
comes before the rules above and in AGENTS.md on commits and closing. Do
not ask the person before these steps; the conflict fix still needs the
person's yes in this session. Never push, unless the person
tells you to. If code, tests or documents need another change, stop.

**Stop rule.** If a step fails (a conflict, a failed gate, a git or Billet
error, or anything you do not expect), stop at once, unless the step
says that this failure is not a stop. The conflict steps say when you
can go on. For each conflict fix, the person's yes in this session must
cover that fix. Otherwise do not fix it or run the next steps. Tell the
person which steps are done, which are not, and the output of the step
that failed. When the cause is fixed, the person runs
`{{LOOP}} close {{ID}}` again; blt-loop then prints only the steps that
are not done. `Start:` above names the first step; each step keeps its
number.

**Commit messages** keep the repository's rules (AGENTS.md). If it has
no rules, use one short line that starts with a verb for the code commit,
taken from the issue title.

**At the end**, tell the person the hash and subject of the code commit,
if there is one, the lines of the `--finish` output, and that nothing was
pushed.
