# Archive: B242

## Work

Added a POSIX commit-msg hook and repository rule to strip AI attribution lines from commit messages.

- `.githooks/commit-msg`: removes `Co-authored-by:`, `Claude-Session:`, and `Generated with ...` lines naming Claude, Codex, Gemini, or Devin (any case, leading space allowed), then trims trailing empty lines. Uses POSIX `sh`, `grep`, and `sed` only.
- `AGENTS.md`: added the rule against AI attribution in commits and pull requests, pointing to `blt-loop stats` and issue documents, and documenting `git config core.hooksPath .githooks`.
- `.gitattributes`: added `.githooks/** text eol=lf` so the hook stays LF on Git for Windows.
- Old commits were not rewritten.

## Decisions

- Preparation (navigator, under decision 366): no designer, architect, or contract audit; lead auditor only, because the contract is small and clear.

## Rejected points

None. The extra `.gitattributes` line was kept because it supports the required Git for Windows behavior.

## Commits

b46ff93 Strip AI attribution lines from commit messages

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/3295b1f738/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/3295b1f738/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/3295b1f738/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/3295b1f738/sessions.jsonl'
