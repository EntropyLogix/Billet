# Archive: B23

## Work

- Commands run in a linked Git worktree (CLI and MCP) now use the main checkout's `.blt` registry at the same relative path and never touch the branch copy; `show`, `check`, and `start` name that registry.
- When `.git` is a file, `blt` detects linked worktrees through Git plumbing (`git rev-parse`, `git worktree list --porcelain`, Git 2.7+); a `.git` directory skips Git, and `--separate-git-dir` and submodule checkouts keep plain discovery.
- `blt init` in a linked worktree refuses without changing files and prints a `Next:` line naming the main checkout; bare, missing, unlocated, unlisted, or Git-failing worktrees are also refused.

## Decisions

- Never give a linked worktree its own registry, and refuse `blt init` there: prevents split-brain writes to the branch copy (`BLT_DIR` override is separate work).
- Detect linked worktrees through Git plumbing (`git rev-parse`, `git worktree list --porcelain`), not by parsing Git's files, and refuse on missing or failing Git: hand-written config parsing kept diverging from Git (comments, quotes, section headers), and falling back would touch the branch copy.
- Refuse linked worktrees of a `git init --separate-git-dir` checkout, naming the listed Git directory: Git does not record the main checkout's path, and handling that via `BLT_DIR` is separate work.
- Allow no comments in Billet code except for a real external constraint: keeps code self-explanatory via names and tests, matching AnomalyProtocol.

## Rejected points

- `check --json` has no `registry` field: text output names the registry, and adding a field would break the JSON array shape.
- Minimum Git version (2.7) was not tested locally because only Git 2.43 was installed: kept as documented; verify on Git 2.7 if older Git support matters.
- Defensive canonicalization of Git's paths has no dedicated test (mutant M23 survived): Git already returned canonical paths in symlink probes.
- A tracked outer registry below a main-only nested repository (e.g. `lib/sub/.blt` under `main/lib/.git`) is skipped: treated as an edge case covered by ignoring main-only repositories.
- `init` refusal `Next:` line always names the main checkout root even for nested registries: matches the contract.

## Commits

c6840e6 Use the main checkout's registry from linked worktrees

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-04/audit-2.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-04/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-05/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-05/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-05/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-06/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-06/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-06/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-07/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-07/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-07/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-08/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-08/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-08/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-09/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-09/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-09/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-10/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-10/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/38d843/review/round-10/handoff.md'
