# Decision: B47, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Give `proposed` and `open` the new meaning in README and SPEC

- Change: describe `proposed` as an idea that is not thought through yet, and `open` as work that the person wants. Remove the text that says `proposed` is where an issue is defined and that `approve` means the contract is agreed. Keep the other lines as they are. Write any text that agents read in short, simple Basic English (AGENTS.md).
- Where: `README.md:60-61` (status table rows `proposed` and `open`), `SPEC.md:176-182` (second point of "Issue Workflow").
- Done when: `sed -n 58,72p README.md` and `sed -n 168,192p SPEC.md` give one meaning of `proposed` and `open`, the same as `README.md:67-71` and `SPEC.md:170-174,186-188`; the README tests in `tests/cli.rs` still pass; `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Crew texts changed outside item 3 (`crew/roles/dev.md`, `architect.md`, `designer.md`, `crew/bin/crew:1921`) | Accepted as in scope: without `--proposed` these roles would create `open` work from found work. |
| Plain `add` writes the `approved` history entry | Accepted: it keeps `add` and `approve` the same, as `add --approved` did. |
| Designer, architect and contract audit still work only on `proposed` | Not a B47 change: B46 moves them to `open`. |

## Decided by the person

- D1: fix in this round.
- Crew texts, the `approved` history entry, and the gap until B46: accepted as they are.
- Rule for every change: write text for agents in simple Basic English, with as few tokens as possible, clear and with one meaning.

## Sources

- `.blt/docs/2f5bc8/review/round-01/audit-lead.md` (lead, finding lead-1).
