# Decision: B129, round 01

## Verdict

changes needed

## Changes

Round 02 is stage 0 again: only these fixes, no stage 1 code (Q3 as changed below). Reports used: `audit-lead.md` (the only report of this round).

### D1 (P2) Recordings with no temp path of their own run; a version warning golden (lead-1)

- Change: the recorder and the shell replay use skill folders that give the same skill version and a path the normalizer changes to a token (or that the recipe fixes), so the 1.5.0 version warning (`warn_skill_version`, its `install.sh` path) records the same bytes on every run and replays against the work tree script.
- Where: `tests/loop_golden.rs` `release_script` (line 530 `VERSION`), `extract_release`, `modes`; `tests/loop_golden/normalize.rs` `roots` if needed.
- Done when: the recipe of lead-1 (a `blt` stub that prints `blt 1.5.1`, call `flow`) recorded two times gives the same `expected.json`, and replay passes; a test shows it.

### D2 (P2) `~/` is not the HOME token (lead-2)

- Change: the normalizer leaves `~/` and `~\` as printed (or gives them a token other than the HOME path's).
- Where: `tests/loop_golden/normalize.rs:32-33`; the assertion at `tests/loop_golden.rs:891-901`.
- Done when: a test shows `~/x` and `<HOME>/x` differ after normalization.

### D3 (P2) Test: the recorder refuses another script (lead-3)

- Change: a test runs the recorder path (`release_script` or `record_case`) with a script that is not the `v1.5.0` blob.
- Where: `tests/loop_golden.rs` (call at line 525).
- Done when: the test fails when the call at line 525 is removed, and no `expected.json` is written.

### D4 (P2) Test: the recorder leaves `written` cases alone (lead-4)

- Change: a test runs record mode on a `written` case.
- Where: `tests/loop_golden.rs:659`.
- Done when: the test shows the case's `expected.json` bytes do not change, and fails when line 659 records the case.

### D5 (P2) A case that runs in no mode fails (lead-5)

- Change: on Linux each recorded case runs at least against the shell; a case that runs in no mode where it must run fails.
- Where: `tests/loop_golden.rs` `modes`, `replay_case`.
- Done when: a test fails when `Mode::Shell` is dropped from `modes` (line 566).

### D6 (P3) Test: an unexpected tool call fails a case (lead-6)

- Change: a test runs a case whose call makes a stub call with no reply.
- Where: `tests/loop_golden.rs:436-438`.
- Done when: the test sees the case fail with `unexpected tool call`, and fails when the check is removed.

For each change: the handoff names the test and the gates of the README pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Contract notes not done (B138, navigator items, B147, B153) | Planned for later stages in `## Steps`; the handoff names the stage of each. |
| Comment at `tests/loop_golden/sandbox.rs:81-82` | It names a git rule the code can not show; AGENTS.md allows it. |
| Handoff count "437 passed" | `tests/cli.rs` + `loop_golden` = 437; the 13 unit tests come in addition. No effect. |

## Decided by the person

- Round 02 has only the fixes of stage 0. Rule for every stage: a stage repeats rounds with fixes until the lead accepts it with no open findings; then the person commits the stage; the next stage starts only after that commit.
- Contract changed with the person's yes (`blt update B129`, hash before `aa708daafa09a638`): `## Change` item 2 ("one stage at a time (see Q3 ...)") and Q3 of "Decided by the person". `architecture.md` `## Steps` still says "One stage is one review round"; the contract is first. The architecture document is not changed in this round.

## Sources

- `.blt/docs/50887669ec/review/round-01/audit-lead.md`, `handoff.md`; `blt show B129`; probes and mutants in a clone in a temp folder (listed in the audit report).
