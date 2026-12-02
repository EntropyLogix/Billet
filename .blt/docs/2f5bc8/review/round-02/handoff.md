# Handoff: B47, round 02

## Summary

Fix D1 from `round-01/decision.md`: README and SPEC now give one meaning of
`proposed` (an idea that is not thought through yet; not work) and `open`
(work that a person wants). The text that said `proposed` is where an issue
is defined, and that `approve` means the contract is agreed, is removed.
Code and tests did not change in this round.

## Changes

- `README.md:60-61`: status table rows `proposed` and `open` have the new
  meaning.
- `SPEC.md:169-170`: first point of "Issue Workflow" says what `proposed`
  and `open` are (old: "the contract is not approved yet").
- `SPEC.md:175-181`: second point rewritten: while an issue is `proposed`,
  people and agents think the idea through; description, `update`,
  documents and `claim` rules kept; `approve` makes the issue work that a
  person wants.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 README table | `sed -n 58,72p README.md`: row `proposed` = "an idea that is not thought through yet; not work", row `open` = "work that a person wants; it can be implemented"; same meaning as README.md:67-71 |
| D1 SPEC | `sed -n 168,192p SPEC.md`: 169-170 and 175-181 match 171-175 (`add`, `add --proposed`) and 187-189 (`revise` for an idea not thought through) |
| D1 old text removed | `grep -n "definition\|contract is agreed\|contract is not approved\|where an issue is defined" README.md SPEC.md`: no output |
| D1 README tests | tests/cli.rs:2647 (`init_keeps_antigravity_on_agents_without_a_hook`) passes in `cargo test --locked` |
| Contract items 1-5 | unchanged since round 01; see `round-01/handoff.md`; full suite passes |

## Checks run

- `cargo fmt --check`: OK
- `cargo clippy -q --locked --all-targets -- -D warnings`: exit 0, no output
- `cargo test -q --locked`: 11 + 154 passed, 0 failed

## Disputed

None. The points rejected in `round-01/decision.md` (crew texts, `approved`
history entry, gap until B46) were accepted by the person and are not
changed.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b47
Branch: b47-add-issues-as-open-by-default
Fingerprint: HEAD 26b362600dd318865c7dd81fdb6f0b2d41c3ca39 diff 33e6f4967ede untracked e69de29bb2d1
Change: 34f1248bec36fa9582f63fad4805b3700855e205
