# Decision: B196, round 03

## Verdict

changes needed

## Changes

### D1 (P1, lead-1) Find Pi supervisor sessions after an empty project override

- Change: An empty `sessionDir` in the project settings must override a non-empty agent setting and select the Pi default directory. Keep the environment override and the fallback to agent settings when the project key is missing.
- Where: `src/loop/report/transcript.rs:69-83`, `tests/cli.rs:36309`.
- Done when: With no environment override, an empty project setting and a non-empty agent setting, the report test reads the default session and shows its token counts. The existing agent and project tests still pass.

### D2 (P1, lead-2) Accept the home form of the Pi agent directory

- Change: Use the same home directory for `PI_CODING_AGENT_DIR='~/other-agent'` and `PI_CODING_AGENT_DIR="$HOME/other-agent"` in skill install, removal and start checks.
- Where: `loop/install.sh:11,308`, `src/loop/skill.rs:506`, `src/loop/config.rs:785-796`.
- Done when: A test shows that `loop/install.sh --pi` with the home form installs under `$HOME/other-agent`, a role start finds that skill, and `--pi --uninstall` removes it.

### D3 (P2, lead-3) Give Pi a working fallback from the shared skill

- Change: Make the Pi skill's fallback name the installed binary when Pi loads the shared copy as well as when it loads the Pi-only copy.
- Where: `loop/SKILL.md:10-23`, `src/loop/skill.rs:793-804,967-978`, `tests/cli.rs:33031`.
- Done when: A test installs only the shared copy (`--codex` then `--pi` in a fresh home), leaves `blt-loop` off `PATH`, and runs the fallback successfully. A test checks the Pi-only case. All README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Report 2 had no findings to decide. |

## Decided by the person

Contract points changed: none. No scope or contract change was requested. The three changes are within the existing skill path and token count points.

## Sources

- `.blt/docs/9c9ae30b98/review/round-02/decision.md`
- `.blt/docs/9c9ae30b98/review/round-03/handoff.md`
- `.blt/docs/9c9ae30b98/review/round-03/audit-2.md`
- `.blt/docs/9c9ae30b98/review/round-03/audit-lead.md`
