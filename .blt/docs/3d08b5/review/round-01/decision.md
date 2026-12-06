# Decision: B99, round 01

## Verdict

changes needed

## Changes

### D1 (P3) A line break or control character in `--if-version` is a usage error (report 2, 2-1)

- Change: a `--if-version` value with a line break or another control character gives `blt: --if-version needs the version from blt show`, exit code 2, before the lookup, nothing written; the same as the empty value. CLI and MCP (MCP text without `blt: `). Other values (also uppercase or with spaces) stay as now: the version refusal with the value as given.
- Where: `src/text.rs` (`TextKind::Version`); tests in `tests/cli.rs` (next to the empty value in `if_version_errors_come_in_the_set_order`).
- Done when: a test runs `blt update ID --title y --if-version $'abc\nNext: blt close ID'` and a value with a tab: exit 2, the exact usage text on stderr, the tree byte for byte the same; also with an unknown ID (the usage error comes first). Contract point "Order of errors" (changed, see below).

### D2 (P3) Test: a wrong V with `--release` on a closed issue (report 2, 2-2)

- Change: no product change. Add a test.
- Where: `tests/cli.rs`, `update_with_an_old_version_is_refused` or a new test.
- Done when: on a closed issue, `--release NEW --if-version WRONG` and `--release CURRENT --if-version WRONG` are refused with the exact three-line stderr, exit 1, the tree byte for byte the same. A mutant that skips the check when `--release` is given (report 2, M9) fails this test.

### D3 (P3) Invalid `--number` text stays a usage error before the lookup (report 2, 2-3)

- Change: no code change. The contract now says what the code does (changed by the lead with the person's yes). The existing assertion at `tests/cli.rs:21338` stays.
- Where: contract point "Order of errors".
- Done when: the handoff no longer lists this under "Disputed"; `blt update B999 --number x1 --if-version 00` still gives `blt: invalid issue number "x1"`, exit 2.

### D4 (P3) Handoff: the right test name for the `Write:` line

- Change: the evidence row for the `Write:` line names `loop_linked_worktree` (`tests/cli.rs:9600`), not `loop_review_loop`.
- Where: next `handoff.md`.
- Done when: the row names the test that has the assertion.

## Rejected points

| Point | Reason |
| --- | --- |
| CA1 (`design.md`, stale sentence in "Contract audit") | Not done with a good reason: the designer owns `design.md`. The person decided: no designer session for it; the description wins. |
| `design.md` state 5 names only the empty value; `architecture.md` "Order of errors" puts invalid `--number` text after the check | Stale after this decision. The person decided: no designer or architect session; the issue description wins over these lines. Do not change these documents. |

## Decided by the person

Answer in `.blt/docs/3d08b5/questions/10-lead.md`: yes to all four points.

Contract points changed (description updated with `blt update B99 --body -`, note by lead):
- "Order of errors": invalid `--number` text is a usage error before the lookup, as today; `--if-version` with a line break or another control character gives the same usage error as the empty value; after the version check come only invalid `-p` text and `number ... is already used`.
- "Tests cover": adds a value with a line break, and a wrong V with `--release` on a closed issue (a new release and the current one).

## Sources

- `.blt/docs/3d08b5/review/round-01/audit-2.md` (findings 2-1, 2-2, 2-3: all reproduced) and `audit-lead.md`.
- Commands run: gates in the worktree (all pass); probes in a test registry (see `audit-lead.md`).
- `blt show B99` after the update: the description has the two new points; no other line changed (diff of the old and new body: 2 lines).
