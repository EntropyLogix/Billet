# Decision: B196, round 04

## Verdict

changes needed

## Changes

### D1 (P1, lead-1) Use the Pi default session directory for a null project setting

- Change: Treat project `sessionDir: null` as an explicit reset to the Pi default, like an empty project string. Keep the environment override and the fallback to agent settings for a missing project key.
- Where: `src/loop/report/transcript.rs:69-88`, `tests/cli.rs:36414`.
- Done when: With no environment override, a null project setting and a non-empty agent setting, a report test shows the default session's counts. The empty, missing, non-empty and environment override cases still work.

### D2 (P1, lead-2) Read Pi settings with a UTF-8 BOM

- Change: Read a UTF-8 BOM at the start of either settings file the same way Pi does. Keep the current order for settings and the environment override.
- Where: `src/loop/report/transcript.rs:69-73`, `tests/cli.rs:36343,36414`.
- Done when: Report tests read the right session when a BOM precedes a non-empty `sessionDir` in the project file and, with no project override, in the agent file.

### D3 (P1, lead-3) Install the Pi skill with a relative agent directory

- Change: Resolve a relative `PI_CODING_AGENT_DIR` from the installer's working directory for install and removal, so `relative-agent` and `./relative-agent` work the same way. Keep the home and absolute forms. Explain that a role resolves a relative path from the issue root; use the same root for install and roles or set an absolute path.
- Where: `loop/install.sh:11-16,248-328`, `src/loop/skill.rs:529-534,1262-1286`, `loop/README.md:1057-1067`, `tests/cli.rs:18417`.
- Done when: In a fresh project, each relative form can install the skill, pass a role start check, and remove the skill from that project. The home-form and shared fallback tests still pass. All README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Report 2 had no findings to reject. |

## Decided by the person

Contract points changed: none. No approval for new contract text was asked for or given. The changes keep the existing Pi skill path and token count points. The round 03 fixes were verified.

## Sources

- `.blt/docs/9c9ae30b98/review/round-03/decision.md`
- `.blt/docs/9c9ae30b98/review/round-04/handoff.md`
- `.blt/docs/9c9ae30b98/review/round-04/audit-2.md`
- `.blt/docs/9c9ae30b98/review/round-04/audit-lead.md`
