# Decision: B293, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep good issue IDs when one registry file is bad

- Change: `navigate save` keeps the IDs of all issues that can be read, also when one file in `.blt/open` or `.blt/closed` is bad (as `blt list` skips it). One bad file does not empty `## Issue IDs from shell commands`. (lead-1)
- Where: `src/loop/navigate/save.rs` `project_issue_ids` and the `retain` in `save_state`.
- Done when: a test with a bad file in the registry and IDs of good issues in the commands; the state has those IDs (for example `- B1, B2`); the test fails without the change.

### D2 (P2) Say that a wait runs also with `listen start`

- Change: with `listen start` and a wait of this project running, the start says that a wait runs and that no other is needed; the navigator does not ask the person for a new one. The role text says this for both `listen` settings. (lead-2, contract point 1)
- Where: `src/loop/navigate.rs` channel start (`listening`, `Listen:` lines); `loop/roles/navigator.md` listen paragraph; prompt snapshots.
- Done when: a test with `listen start` and a running `inbox --wait` asserts the new line; the test fails without the change; the `listen always` test still passes.

### D3 (P2) README agrees with the new save and load output

- Change: the save paragraph says that only issue IDs of this project are kept and that times are local; the load text says that with the talk the state is printed without `Recent exchanges`; if D2 changes the start output, the listen text agrees. (lead-3, Done when: README)
- Where: `loop/README.md` save, load and listen paragraphs (about lines 855-862 and 1049-1075).
- Done when: the README text names these three points; Basic English.

### D4 (P3) Wrap the new role text line

- Change: wrap the listen paragraph in `loop/roles/navigator.md` like the other lines (at most 78 characters). (lead-4)
- Where: `loop/roles/navigator.md:45`
- Done when: no line in that paragraph is longer than 78 characters; prompt snapshots updated if they change.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

none; no contract point is changed. D2 follows the text of contract point 1 ("When one already listens, say that and do not ask for a new one").

## Sources

- `audit-lead.md` (this round): lead-1 to lead-4, all with a verdict above. No other auditor reports in this round (`blt-loop status B293`).
