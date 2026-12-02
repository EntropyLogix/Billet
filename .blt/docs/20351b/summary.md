# Archive: B36

## Work

Projects can set a `crew` object with `mode` (`worktree` or `checkout`) in `.blt/config.json`; `blt` accepts the object without reading it, and `blt-crew` validates it. In `worktree` mode, `blt-crew dev` creates the issue's linked worktree and branch from the main checkout's branch on round 01, refuses existing or stale-registered paths and existing branches before claiming, and keeps any worktree recorded in a handoff across rounds and mode changes. Added `blt-crew config` to set the mode after confirmation, and updated docs, role texts, and tests.

## Decisions

- `blt-crew config` sets only the mode for now; B35 waits on B36 and will add profiles to the same role later.
- Only the issue ID is lower case in the worktree path (`../<checkout dir>-<id>`) while the checkout directory keeps its case, to match `AGENTS.md` (`../Billet-b36`).
- A worktree recorded in a handoff wins in both modes, and only a person moves the code by editing the handoff's `Worktree:` and `Branch:` lines, instead of moving on rerun.

## Rejected points

- Testing `README.md` and `SPEC.md` text about `crew`: rejected because the contract lists the required tests without asking for doc-text tests, and reading confirms the docs match the code.
- Reading `$ROOT/.blt/config.json` instead of `$BLT_DIR/config.json` in `crew`: equivalent, because `blt` requires `BLT_DIR` to name a `.blt` directory and `crew` sets `ROOT` to its parent, so both paths point to the same file.

## Commits

caf636a Let a project choose whether crew makes a worktree for each issue

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/20351b/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/20351b/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/20351b/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/20351b/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/20351b/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/20351b/review/round-02/handoff.md'
