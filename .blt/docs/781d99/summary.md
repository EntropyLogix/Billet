# Archive: B32

## Work

- Rewrote `blt` agent texts in simple Basic English (`blt start`, SessionStart hook, MCP instructions and tool descriptions, CLI help and options, errors, `blt check` problems, and `crew/templates/handoff.md`), keeping command names, flags, headings, and the `AGENTS.md` pointer line unchanged.
- Updated `blt start`, `--approved` help, MCP `add`, and `README.md` so work a person asked for or agreed to uses `--approved` (`approved` in MCP), while agent-found work stays a proposal with a `blt note` on the issue where it was found.
- Fixed the unlisted linked-worktree error hint to tell the user to run `git worktree repair` in that linked worktree instead of the main checkout, and updated tests to match.

## Decisions

- Keep the `AGENTS.md` line from `blt init` unchanged: projects already have it, and `README.md` says it never changes between versions.
- Keep B32 work on `main` instead of a linked worktree (`../Billet-b32`) and leave B34's files untouched: the person chose not to move the work off `main` for this issue.
- Do not add new tests for texts that had no test before (`claim` help, `claim --force`, duplicate key error, pending-move errors, `AGENTS.md` metadata hint): contract item 5 only asks to update existing text tests.
- Fix the `Linked::Unlisted` repair hint in B32 to name the linked worktree (an exception to contract item 2): `git worktree repair` without a path repairs nothing in the main checkout and fixes the link when run in the linked worktree, and B32 already rewrites this text and its test.

## Rejected points

- Adding text tests for `claim` help, `claim --force`, duplicate key error, pending-move errors, `AGENTS.md` metadata hint, and the `crew/templates/handoff.md` Fingerprint line: not done because contract item 5 only updated existing tests, so those texts remain untested.
- Changing the `AGENTS.md` pointer line or its docs in `README.md` and `SPEC.md`: rejected because existing projects would fail `blt check` and get a duplicate line.

## Commits

1498a2f Rewrite the text blt prints for agents in Basic English

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/781d99/review/round-04/handoff.md'
