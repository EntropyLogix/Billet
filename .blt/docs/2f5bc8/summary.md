# Archive: B47

## Work

`blt add` creates an `open` issue; `blt add --proposed` creates a proposal. `--approved` was removed, with no old forms kept. `proposed` now means an idea that is not thought through yet, and `open` means work the person wants. Help, the MCP tool, `blt start` and SessionStart text, `src/instructions.rs`, README and SPEC tell agents to add work they found themselves with `--proposed` and to put a `blt note` on the issue where they found it. `blt approve` and `blt revise` keep their meaning. Tests were updated.

## Decisions

- Crew role texts were changed too, so the roles add found work as proposals and not as `open` work.
- Plain `add` writes the `approved` history entry, as `add --approved` did.
- The designer, architect and contract audit still worked only on proposals until B46.
- Text for agents is short, simple Basic English with one meaning.

## Rejected points

None.

## Commits

bd962db Add issues as open by default

## Full documents

Full documents commit: aaf6df33d10f1bfab651f2a9736ae06dce84a7a3
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/2f5bc8/review/round-01/audit-lead.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/2f5bc8/review/round-01/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/2f5bc8/review/round-01/handoff.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/2f5bc8/review/round-02/audit-lead.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/2f5bc8/review/round-02/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/2f5bc8/review/round-02/handoff.md'
