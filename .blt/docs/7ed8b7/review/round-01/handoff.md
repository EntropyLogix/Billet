# Handoff: B28, round 01

## Summary

crew/README.md now states the same language rule as crew/roles/common.md
and crew/SKILL.md: agents use the language of the issue description, unless
the person writes to them in another language.

## Changes

- crew/README.md:86-89: replaced "Agents talk to the person, and write their
  documents, in the person's language." with "Agents talk to the person, and
  write their documents, in the language of the issue description; if the
  person writes to them in another language, they use the person's
  language. The English instructions do not change that."

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| README states the issue-description language rule | `grep -n -i "language" crew` in the worktree: crew/README.md:87-89 now match crew/roles/common.md:3-6 and crew/SKILL.md:36-37 (issue description's language; the person's language when they write in another; English instructions do not change it) |
| No other file changed | `git diff --stat`: `crew/README.md | 4 +++-`, 1 file changed |

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy --all-targets -- -D warnings`: exit 0
- `cargo test`: exit 0 (11 + 56 passed, 0 failed)

The change is documentation only; no test covers README wording.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b28
Branch: b28-crew-readme-language
Fingerprint: HEAD b2909a0bb540beced3f93a32766c9c083b1344c8 diff ee25a2ca3061 untracked e69de29bb2d1
