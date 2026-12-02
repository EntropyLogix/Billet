# Archive: B34

## Work

- Added `blt-crew close ID` (`crew/bin/crew`, `crew/roles/closer*.md`) for worktree and main-checkout code: commits accepted code without `.blt`, rebases and re-runs gates in branch mode, ff-merges, removes worktree and branch, runs `blt close`, and commits the issue's `.blt` files in the registry directory.
- Added pre-flight refusals, step resume using `Change:`/`File:` lines in the handoff, and point-8 handling for already-closed issues.
- Updated `blt-crew status`, `blt-crew flow`, `crew/roles/lead.md`, `crew/SKILL.md`, `crew/README.md`, and `tests/cli.rs`.

## Decisions

- Unblocked B34 from B30 by writing the closer without subtasks.
- Order in branch mode: commit uncommitted code first (without `.blt`), rebase, `--ff-only` merge, remove worktree and branch, then `blt close` and commit `.blt` files on `main`.
- Main-checkout handoffs: commit accepted code there and skip rebase, merge, and removal (replaces an earlier choice to refuse main-checkout handoffs).
- Refuse registries outside the main checkout's repository (naming path and `BLT_DIR`) and support subdirectory registries (point 6).
- Resume stopped runs from the first unfinished step, require proof on `main` when the branch is gone (point 7), and handle already-closed issues (point 8).
- In main mode, ignore other sessions' commits and uncommitted files: require `HEAD0` on `main`, track `File:` paths, and commit only those files in step 1.
- Checked new texts against AGENTS.md Basic English; at integration, replaced `"ancestor"` with `".parent"` in `CREW_REMOVED_RULES` (`tests/cli.rs`) for `git --is-ancestor` and README text.

## Rejected points

- Running gates after any rebase that moves `HEAD` and refusing rebases that alter `-U0` diff lines: safe side, kept.
- Refusing main-mode commits that mix accepted and other files, paths with newlines, or hand-closed code committed before `Change:` exists: safe side, kept.
- Resuming in main mode after `git revert` of the closer's commit: follows the rule that later `main` commits do not block resume.
- No `HEAD0` floor or empty-change rule in branch mode after branch removal: out of main-mode scope; existing proof meets point 7.

## Commits

8e3ccc5 Add the closer role to blt-crew

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-04/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-05/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-05/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-05/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-06/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-06/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-06/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-07/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-07/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/6433a1/review/round-07/handoff.md'
