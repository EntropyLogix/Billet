# Contract audit: B95

## Verdict

accepted with notes

## Findings

All findings of the last audit are fixed:

- CA1 (P1): fixed by A4 (three-way merge of the issue file by field, by note line, and the body as one block), Change 1, and "Done when", sync (the owner's note case and the conflict stop).
- CA2 (P2): fixed by A13 (sync stops for linked worktrees and branches not on main), Change 1, V4, and "Done when", sync.
- CA3 (P2): fixed by A5 (which commits, `change_of HASH^ HASH`, commits with only `.blt` files not listed), Change 3, and "Done when", closer.
- CA4 (P2): fixed by Change 2 ("only for a local issue ... An issue open upstream keeps its number") and the architecture's Approach.
- CA5 (P3): fixed: "with code in the main checkout (one commit) and with code on its own branch".

### CA1 (P3) The A13 stop has no form for a detached worktree or for a temporary worktree from a run that was killed

- Owner: architect
- Where: architecture A13 ("a linked worktree of the main checkout (other than its own temporary worktree)"; text `worktree PATH (branch NAME)`); contract Change 1 and V4 (A13).
- Problem: a linked worktree can be detached, so it has no branch for `(branch NAME)`. Also, contribute runs the gates for minutes in a temporary worktree in the Git directory. When a person stops it with Ctrl-C, the contract does not say that the temporary worktree goes (only "on a stop"). It does not say if a temporary worktree from an earlier run is "its own" (not listed) or is listed in the stop.
- Reproduce: `git worktree list --porcelain` in this repository prints `worktree /config/workspace/Billet-atlas-pilot` with `detached`. Read A13 and Change 2 (last item).
- Expected: A13 gives the text for a detached worktree (for example `worktree PATH (detached)`). It says that "its own" is only the worktree of this run. It also says if a temporary worktree from an earlier blt-loop run is removed or listed in the stop (with its `Next:`).

### CA2 (P3) The `Next:` line of an issue file conflict tells the person to run a plain rebase

- Owner: architect
- Where: contract V4 ("An issue file conflict that A4 does not resolve uses the design's conflict stop and names the file"); design section 2 (`Next: rebase by hand (git rebase upstream/main), fix the conflict, then run blt-loop sync again`); architecture A3 and "Risks".
- Problem: sync does not rebase (A3). The architecture says that a plain rebase after a merged contribution conflicts every time (`AA .blt/closed/KEY.md`). So, after an A4 stop (for example the owner claimed the issue upstream), the `Next:` line sends the person to a rebase that can also stop at the files of every issue closed upstream, which sync would take from upstream with no conflict. The text gives no rule for those files. The stop itself is right (the person's answer: "it stops and does not overwrite").
- Reproduce: read A3 ("a probe showed that a plain rebase after the merge conflicts (`AA .blt/closed/KEY.md`) every time"; that probe is the architect's and was not run again here) and the design's conflict stop.
- Expected: the `Next:` line of the conflict stop (or `CONTRIBUTING.md`, which the stop can name) says what the person does with the other issue files in the manual rebase: take upstream's copy of each issue closed upstream, and fix only the named files.

## Sources

- Read: `blt show B95` (Version 99385ddeb5e433f7), `design.md`, `architecture.md` (A1-A14), `contract-audit-prev.md`, `questions/02-architect.md`, owner's note of 2026-12-06 07:23:33, `blt show B107`, AGENTS.md.
- Changed text since the last audit, from `git diff .blt/open/4e562c.md` and the architecture: A4, A5, A13, A14; Change 1, 2, 3, 7; V2, V4; "Done when" for sync, contribute and closer.
- `loop/bin/loop`: `accepted_on_main` (sets `FOUND_BASE`, `FOUND_TIP`; A5 can use them), `check_code`, `finish_run` (lines 1702-1760: in branch mode the closer removes the worktree with `git worktree remove` and deletes the branch with `git branch -d` before `blt close`, so a finished issue does not trigger A13).
- `loop/roles/closer-main.md`, `loop/roles/closer-branch.md`: developer and closer commits leave out `.blt` (`':(glob,exclude)**/.blt/**'`), as A5 expects.
- `src/commands.rs` `cmd_note`: a note is one line `- STAMP who: text` and sets `updated_at`, so A4's merge by note line and its `updated_at` rule fit the owner's note case. `src/issue.rs` render: `## Closing Summary` is between the front matter and the body, so it is in A4's "body" block; only the fork adds it, so it takes the fork's value.
- Probe in a new temporary directory, deleted afterwards: `blt note KEY "line one<LF>line two"` is refused ("note text must be a single line"). `git status` of the repository was unchanged afterwards.

## Not verified

- `gh auth status` with more than one host or account (it can fail for another host); the owner asked for this command.
- The site coordinates at 320 px, 760 px and 1280 px (no browser run); this text did not change.
