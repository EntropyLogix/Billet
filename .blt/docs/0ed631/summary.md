# Archive: B27

## Work

Removed duplicated subtask creation and approval rules from crew/roles/architect.md, crew/roles/designer.md, and crew/roles/dev.md so they appear only in crew/roles/splitting.md. Shortened the language rule in crew/roles/common.md without changing its meaning, aligned crew/SKILL.md so status and flow output uses the reply language, reflowed paragraphs in architect.md and designer.md, and added crew_subtask_rules_only_in_splitting in tests/cli.rs.

## Decisions

- Require a literal-phrase test only for subtask rules in crew/roles/splitting.md (D2), and no tests for the language rule, crew/SKILL.md, or line reflow, because contract item 5 did not require new prompt tests.

## Rejected points

- Round 02 lead-1 (prompt mutants M3 and M5-M9 survive): the person chose in round 01 to test only D2's literal phrases for subtask rules, with no tests for rewording, language rules, crew/SKILL.md, or line reflow.

## Commits

85142e9 Remove duplicated rules from blt-crew prompts

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/0ed631/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/0ed631/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/0ed631/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/0ed631/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/0ed631/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/0ed631/review/round-02/handoff.md'
