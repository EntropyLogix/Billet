# Decision: B224, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test for find in the closing summary (lead-1)

- Change: add a test where the search text is only in the closing summary of a closed brainstorm.
- Where: `tests/cli.rs`, with the other `loop_navigator_brainstorm_*` tests.
- Done when: `find TEXT` prints one row for that file, without the summary and body; the test fails when `matches` in `src/loop/navigate/brainstorm.rs` ignores the summary.

### D2 (P3) CRLF input (lead-2)

- Change: a save with `\r\n` line ends must not give the message `has no line "## Question"` when the line is there. Accept a CR before the line break on heading lines, or say in the refusal that lines end with CR.
- Where: `save_text` in `src/loop/navigate/brainstorm.rs`.
- Done when: a test shows the chosen behavior and that a refused save writes nothing.

## Rejected points

| Point | Reason |
| --- | --- |
| NUL bytes accepted in saved text | The contract keeps other text as given. |

## Decided by the person

Nothing. No person was asked; no contract point changes.

## Sources

- `.blt/docs/981a17ce3e/review/round-01/audit-lead.md`
- `.blt/docs/981a17ce3e/review/round-01/handoff.md`
