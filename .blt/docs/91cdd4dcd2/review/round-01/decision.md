# Decision: B226, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Check only agents that the issue will use

- Change: Use the effective table for install checks. For a role-only change, start with the issue table. For a role-only add, use the saved default table. Keep all checks before writes.
- Where: `src/loop/cruise.rs:1139-1172` (lead-1).
- Done when: The live change and the add after a loop file edit both succeed with a missing agent only in the unused current default. A missing agent in the effective table is still refused.

### D2 (P1) Recheck queue membership before reset

- Change: Check and lock the add and change cases before writing state. If another command added the ID, do not reset it; apply the rules for a live ID or refuse without a partial change.
- Where: `src/loop/cruise.rs:809-835,933-955` (lead-2).
- Done when: Two commands that race to add the same ID do not reset it or report `Already in the run:` while changing it.

### D3 (P1) Keep state whole on write failure

- Change: Keep the role table, saved choice, profile and session limits in step, with no partial apply on a failed profile write. Keep both round limits.
- Where: `src/loop/cruise.rs:958-973` (lead-3).
- Done when: Block a later write and show that roles and limits remain as before; after a successful change and restart they match the new choice.

### D4 (P1) Preserve other roles on a role-only change

- Change: Refuse a role-only change if the saved role table is missing, unreadable, foreign or empty. Do not replace it with a partial table.
- Where: `src/loop/cruise.rs:843-890` (lead-4).
- Done when: Each bad state is refused before a write, and good state still keeps every other role.

### D5 (P1) Keep an empty default profile name

- Change: Do not use an empty profile name to mean no default. Keep existing profile names valid.
- Where: `src/loop/cruise.rs:716-724,773-779,1416-1425` (lead-5).
- Done when: A default named `""` is shown as a default, survives a restart and is used by a later add without options. A run with no default is still handled as before.

### D6 (P2) Show every named agent once

- Change: Show named agents as data, even when a name matches an internal row or starts with `#`. Put all agents in an entry on its one line.
- Where: `src/loop/config.rs:806-817,1111-1119` (lead-6).
- Done when: A test shows full rows for `profile` and `#backup` and one full row for an entry with two agents.

### D7 (P2) Show all named-agent problems together

- Change: Show the readable named entries and report their install problems even when some entries have other problems.
- Where: `src/loop/config.rs:634-640,1194-1236` (lead-7).
- Done when: In one run of `config --show`, a malformed entry and a different uninstalled named agent both appear in `Problems:`; `Agents:` shows the readable entry. The test fails if the named-agent install check is dropped.

### D8 (P2) Test the full name rule

- Change: Add a test for a control character that is not white space.
- Where: `tests/cli.rs:67012` (lead-8).
- Done when: The test fails if the control-character check is removed.

### D9 (P2) Test both extra-audit name error paths

- Change: Check the error for a direct missing name in `audit.extra` as well as the error for a name in a list there.
- Where: `tests/cli.rs:66962-66985` (lead-9).
- Done when: The test checks the full error at both `audit.extra[0]` and `audit.extra[0][1]`.

### D10 (P2) Prove that an audit override replaces all extras

- Change: Test `audit=b,a` with two profile extras at start and on change. Check the actual role table or starts, not just the choice text or count of old sessions.
- Where: `tests/cli.rs:67778-67890` (lead-10).
- Done when: The test fails if `audit-3` is retained and still shows that running sessions can finish.

### D11 (P2) Test the run round limit on added profiles

- Change: Add a profile with a different round limit to a run started with `--rounds`.
- Where: `tests/cli.rs:67358-67433` (lead-11).
- Done when: The test checks that the add uses the run option for both `limit` and `audits`, and fails if the override is skipped.

### D12 (P2) Test model and peak hours in usage marks

- Change: Change to entries that vary model and peak hours, in addition to the effort and alias cases.
- Where: `tests/cli.rs:67700-67775` (lead-12).
- Done when: The test fails if the model is ignored or if a change in only peak hours lets the same identity be tried again.

### D13 (P2) Test the closed issue line

- Change: Cover a closed issue still in the run, with a valid change option.
- Where: `tests/cli.rs:67436-67515` (lead-13).
- Done when: The exact `Closed, not changed:` line is asserted and the issue's role state is unchanged.

### D14 (P2) Test install refusals for named options

- Change: Select a valid name whose agent is not installed in `work` and cruise. Cover a live run and an ended run for cruise.
- Where: `tests/cli.rs:67055-67176,68039-68190` (lead-14).
- Done when: The tests check the install error and no writes, including unchanged unread events in the ended run.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other report or scope change to decide. |

## Decided by the person

No new decision or contract text. All changes are within the current contract.

## Sources

- `blt show B226`, `architecture.md`, `contract-audit.md`, and round 01 `handoff.md`.
- Round 01 `audit-lead.md`; no other audit report in this round.
