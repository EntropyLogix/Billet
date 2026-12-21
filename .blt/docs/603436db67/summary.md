# Archive: B234

## Work

Added optional `"supervisor": {"projects": {"ROOT": "NAME"}}` to the loop file to pick a default profile per main checkout root. Used one shared lookup across `work`, `session one`, `navigate cruise`, and `receive` (with order `--profile NAME`, then project entry, then `supervisor.default`), including from linked worktrees. Marked the project default in `config --show` and in `work` and cruise headers, accepted existing profile names including `""`, reported invalid shapes or unknown names at `supervisor.projects.ROOT` even when `profiles` is missing or broken, and updated `loop/roles/config.md`, `loop/README.md`, snapshots, and tests.

## Decisions

- Adam (2026-12-20): approved for the planned release, after B226 and B227.

## Rejected points

- Add `--profile` to `session one` or `receive`: rejected to keep existing command limits.
- Let `receive` run from a linked worktree: rejected to keep `receive` in the main checkout.

## Commits

a408f49 Set a default profile for each project in the loop file
45779a1 Close Set a default profile for each project in the loop file

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/603436db67/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/603436db67/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/603436db67/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/603436db67/review/round-02/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/603436db67/review/round-02/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/603436db67/review/round-02/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/603436db67/sessions.jsonl'
