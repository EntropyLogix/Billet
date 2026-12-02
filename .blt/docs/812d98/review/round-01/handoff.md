# Handoff: B48, round 01

## Summary

Crew documents use the language of the issue description. Messages to the
person use the person's language. Work is in `../Billet-b48`, not committed.

## Changes

- `crew/roles/common.md`, first paragraph: "Write crew documents in the
  language of the issue description of {{ID}}. Talk to the person in the
  person's language." Rest of the paragraph is the same.
- `crew/README.md`, end of "The loop": the same rule, for people.
- `tests/cli.rs`, `crew_review_loop`: asserts the new texts and that the
  old README text is gone.
- After `blt review`, the person asked for shorter Basic English. I made
  the `common.md` sentences shorter and ran all checks again.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Crew documents in the language of the issue description | `tests/cli.rs:7709`, asserted at `tests/cli.rs:7712` on `blt-crew dev` output |
| Talk to the person in the person's language | same, `tests/cli.rs:7709` |
| README has the new rule, not the old one | `tests/cli.rs:7425`, `tests/cli.rs:7428` |
| Tests check this text | No test checked it before (`grep "person's language" tests/cli.rs`: no match). With `main` copies of `common.md` and `README.md`, `cargo test -q --test cli crew_review_loop` failed at `tests/cli.rs:7712` and `tests/cli.rs:7424` |
| Simple Basic English | not verified by a test |

## Checks run

- `cargo fmt`: no change.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0.
- `cargo test -q`: all passed, exit 0.

## Disputed

- Crew recorded the main checkout as the worktree. AGENTS.md asks for a
  linked worktree, so the work is in `/config/workspace/Billet-b48`, made
  from `main` at 990b8ac.
- Not changed: `crew/SKILL.md`, `crew/roles/supervisor.md`,
  `crew/roles/archivist.md`, `crew/roles/archive-audit.md`. They only say
  how to reply to the person, not what language crew documents use.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b48
Branch: b48-crew-documents-in-project-language
Fingerprint: HEAD 990b8ac563584be81be861b7cb88354e3cbb4e0e diff dd2bca4a4b8d untracked e69de29bb2d1
Change: b341f2ac69312a9b11fa905f4097d9a025e5a2bc
