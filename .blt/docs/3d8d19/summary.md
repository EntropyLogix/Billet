# Archive: B29

## Work

- Reorganized `README.md` to open with a short pitch, `Install`, `Quick start`, and `Everyday workflow` (including `blt remember` and `blt recall`), followed by `Reference` for `Command reference`, `Shell completion`, `Optional: blt-crew`, and all other details, with one source per fact.
- Reorganized `crew/README.md` to open with `The loop` (the person-facing rules and `status` summaries) and move worktrees, `Install` (with the Windows Git Bash/WSL note), `Layout`, and `Role details` after it.
- Updated `tests/cli.rs` for the `Command reference` and `Shell completion` subheadings under `Reference`, and extended `crew_review_loop` to check that `blt-crew flow` shows the loop rules without crew internals.

## Decisions

- No tests for README structure, duplicated facts, prose command forms, or link anchors: the person rejected these tests so README prose and links are not pinned in tests (checked by audit instead).
- Keep the `crew_review_loop` test at its current strength: the person rejected stronger checks because they would pin README prose in the test.
- Explain `blt remember` and `blt recall` in `Everyday workflow`: the person kept this in scope so the README basics cover project memory as well as issues, without adding them to `Quick start`.
- Put `Shell completion` under `Reference` after `Installation details` with one link in `Install`, and describe `status ID ROUND` only in `crew/README.md`: the person chose this after rebasing on `main` to keep the basic sections short and in order with one source per fact.

## Rejected points

- Testing README section order, duplicated facts, prose command forms, or link anchors: rejected by the person to avoid pinning README structure and prose in tests.
- Strengthening `crew_review_loop` against moved `Role details` paragraphs or a missing `status ID ROUND` sentence: rejected by the person to avoid pinning README prose in tests.
- Removing the Antigravity `/blt-crew dev ID` sentence from `README.md` as a duplicate of `crew/README.md`: kept because `readme_documents_antigravity_integration_contract` requires it in `README.md`.

## Commits

dbc179e Reorganize the READMEs around the person-facing workflow

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/3d8d19/review/round-04/handoff.md'
