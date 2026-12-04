---
id: "2fbff2"
number: 67
title: "Run blt-loop role sessions in Antigravity (agy)"
status: closed
priority: 2
depends_on: []
assignee: "dev"
defer_until: null
created_at: "2026-12-02T17:12:01Z"
updated_at: "2026-12-04T05:22:54Z"
closed_at: "2026-12-03T07:21:01Z"
release: "1.4.0"
claim_id: null
---

## Closing Summary

> blt-loop work runs role sessions in Antigravity (agy): loop file, ANTIGRAVITY_AGENT, skill check, launch and resume, session probe

## Problem

`blt-loop work` starts role sessions only in `claude` and `codex` (`launch` in `loop/bin/loop`). A person who uses Antigravity (`agy`) can run roles by hand with `/blt-loop ROLE ID`, but cannot use `work`, and a profile with `"agent": "agy"` is an error.

## Change

Details, checks of the `agy` CLI and reasons: `.blt/docs/2fbff2/architecture.md`.

- Loop file: `"agent": "agy"` is valid. For `agy`, `"effort": ""` is valid and means no `--effort` (the key stays required). For `claude` and `codex` an empty effort is still an error; any other agent is still an error, and the message names `claude`, `codex` and `agy`.
- `launch` starts an `agy` session as: `agy --output-format stream-json --dangerously-skip-permissions [--model M] [--effort E] --add-dir DIR... -p TEXT`, with `--add-dir` for Root, the code worktree and the session's temporary directory, and `-p` last. TEXT is `/blt-loop ROLE ID`, an empty line, and the text of `roles/supervised.md`.
- After the session ends, blt-loop saves the first `conversation_id` of its log as the session id. `session answer` resumes it with the same command plus `--conversation ID` before `-p`. The resume TEXT is the resume prompt of `session_run`, an empty line, and the text of `roles/supervised.md`, as for `codex`. With no id it refuses, as for `codex`.
- `work` checks that `agy` is on PATH and that the blt-loop skill is in `~/.gemini/antigravity-cli/skills/blt-loop/` or `~/.gemini/config/skills/blt-loop/`; the message names both when neither has it.
- Without the loop file, `ANTIGRAVITY_AGENT=1` makes `agy` the agent of every role, as `CLAUDECODE=1` and `CODEX_THREAD_ID` do.
- `session probe agy MODEL EFFORT` works, also with an empty EFFORT (`""`). Its refusal for an unknown agent names `claude`, `codex` and `agy`.
- `loop/roles/config.md` names `agy` and when its effort is empty, and step 6 shows the form `session probe agy MODEL ""` for an empty effort.
- Devin is not part of this issue.

## Docs

Update `loop/README.md` (supervisor, loop file, role sessions: the `agy` command line; that its writes are not limited to the given directories, unlike `claude` and `codex`; that it has network access, unlike `codex`) and the blt-loop part of `README.md`.

## Done when

- The tests in `tests/cli.rs` give the same result with `ANTIGRAVITY_AGENT=1` and `ANTIGRAVITY_CONVERSATION_ID` in the environment and with a real `agy` on PATH: the harness removes both variables (as `CLAUDECODE` and `CODEX_THREAD_ID`) and takes `agy` off PATH (as `claude` and `codex`).
- Tests in `tests/cli.rs` with a fake `agy` on PATH cover:
  - the loop file check: `agy` accepted; `agy` with `"effort": ""` accepted; `claude` or `codex` with an empty effort, and an unknown agent, are errors;
  - `work` without the loop file and with `ANTIGRAVITY_AGENT=1` gives every role `agy`;
  - the skill check: the skill in each of the two directories is enough; with neither, `work` refuses and names both;
  - the start arguments (with and without model and effort) and the resume arguments with `--conversation`, the id from the log, and the resume TEXT with the `roles/supervised.md` text;
  - the question and answer path of an `agy` session, and the refusal when its log has no id;
  - `session probe agy` with and without effort, and its refusal for an unknown agent naming `claude`, `codex` and `agy`.
- One real run, written in the review: the supervisor runs in `claude` or `codex`; `work` in the `worktree` mode with a profile where at least `dev` runs in `agy` runs a full round; an `agy` role asks one question, gets its answer, and that session resumes the same `agy` conversation. The review names the profile, the supervisor agent, the `agy` session ids, whether Root is in the `agy` `trustedWorkspaces`, and that `dev` worked in the linked worktree and did not take the role text as arguments.
- The gates from the README pass.


## History

- 2026-12-02 17:12:01 UTC approved
- 2026-12-03 07:06:10 UTC submitted for review by dev
  summary: round 01: agy role sessions in work, loop file, probe, tests and docs; real full round with agy roles
- 2026-12-03 07:21:01 UTC closed: accepted in round 01

## Notes

- 2026-12-02 17:55:37 UTC architect: contract ready: agy sessions via -p stream-json, --dangerously-skip-permissions, empty effort allowed for agy, ANTIGRAVITY_AGENT=1 detection
- 2026-12-02 22:03:17 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 06:34:04 UTC architect: contract ready: answered CA1-CA5 (resume TEXT as codex, probe refusal names agy, config.md empty-effort probe, network in docs, real run with dev in agy in worktree mode)
- 2026-12-03 06:42:52 UTC contract-auditor: contract audit: changes needed
- 2026-12-03 06:45:54 UTC architect: contract ready: answered round 2 CA1-CA2 (tests remove ANTIGRAVITY_* and take agy off PATH; network unlike codex only)
- 2026-12-03 06:51:20 UTC contract-auditor: contract audit: no findings
- 2026-12-04 05:22:54 UTC archivist: archive: summary written

