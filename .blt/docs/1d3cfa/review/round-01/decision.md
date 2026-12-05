# Decision: B96, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Release notes for 1.4.4 (finding 2-1)

- Change: Rename `packaging/notes/v1.5.0.md` to `packaging/notes/v1.4.4.md`; no `v1.5.0.md` stays. The text says: a registry with ten-character keys needs `blt` 1.4.4 or later, in every copy; what 1.4.3 and older do with such a file (as now). Say "1.4.3 and older", not "1.4.x". Say the behavior only for the versions you checked: probe a build of `v1.3.1` and `v1.0.0` too, or name the versions you probed. In `README.md` (the key paragraph, now "`blt` before the release that adds ten-character keys"), name 1.4.4. Do not change `Cargo.toml`: the contract does not ask for it.
- Where: `packaging/notes/`, `README.md:270-271`.
- Done when: `ls packaging/notes/` shows `v1.4.4.md` and no `v1.5.0.md`; `grep -rn '1\.5' packaging/notes/v1.4.4.md README.md SPEC.md` finds nothing about keys; the handoff lists the versions probed and their result.

### D2 (P2) Test that new keys use all ten characters (finding 2-2)

- Change: Add a test that fails when new keys do not use the full 40-bit space, for example when every new key starts with `0000`.
- Where: `src/ident.rs` tests, or `tests/cli.rs` `new_issues_get_ten_character_keys`.
- Done when: in a copy, the mutant `h.finish() & 0x00ff_ffff` (with `{:010x}`) at `src/ident.rs:123` makes the new test fail; the handoff gives the command and the result.

### D3 (P3) Wrap the changed lines (finding 2-3)

- Change: Wrap the changed paragraphs in `SPEC.md` (key rule, command forms) and `README.md` (key paragraph) like the text around them, near 76 characters.
- Where: `SPEC.md:136`, `SPEC.md:155`, `README.md:266`.
- Done when: `git diff -U0 main -- SPEC.md README.md | grep '^+[^+]' | awk '{print length($0)-1}' | sort -rn | head -1` prints 80 or less.

## Rejected points

| Point | Reason |
| --- | --- |
| Help text only in `blt help show` | Accepted as is: other commands show `ID` with no details, and `help show` says the rule. No auditor reported it. |
| `Cargo.toml` version | Not in the contract; set at release. |

## Decided by the person

No question asked in this round. The release version (1.4.4) comes from the owner note on B96 of 2026-12-05 18:20:00. No contract point is changed.

## Sources

- `.blt/docs/1d3cfa/review/round-01/handoff.md`
- `.blt/docs/1d3cfa/review/round-01/audit-2.md`: 2-1 accepted (D1), 2-2 accepted (D2), 2-3 accepted (D3)
- `.blt/docs/1d3cfa/review/round-01/audit-lead.md`: no new findings
