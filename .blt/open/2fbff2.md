---
id: "2fbff2"
number: 67
title: "Run blt-loop role sessions in Antigravity (agy)"
status: open
priority: 2
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-02T17:12:01Z"
updated_at: "2026-12-02T17:12:01Z"
closed_at: null
release: null
claim_id: null
---

## Problem

`blt-loop work` starts role sessions only in `claude` and `codex` (`launch` in `loop/bin/loop`). A person who uses Antigravity (`agy`) can run roles by hand with `/blt-loop ROLE ID`, but cannot use `work`, and a profile with `"agent": "agy"` is an error.

## Change

- `"agent": "agy"` is valid in a profile of the loop file.
- `launch` starts an `agy` role session like the other agents: no person in the loop, the chosen model and effort, automatic permissions inside Root, the code worktree and the session's temporary directory, the text of `roles/supervised.md`, and the explicit skill call `/blt-loop ROLE ID`.
- `session answer` resumes the same `agy` session.
- `work` checks that `agy` is on PATH and that its blt-loop skill is installed, in the Antigravity skill directories.
- Without the loop file, `work` started in `agy` runs every role in `agy`, as it does for `claude` and `codex`.
- `session probe agy MODEL EFFORT` works, so `blt-loop config` can test it.
- Devin is not part of this issue.

First check what the `agy` CLI can do: a run without a person, model, effort, a session id and resume, automatic permissions, extra directories, a system prompt, and how blt-loop can tell that it runs inside `agy`. If one of these is missing, write it in the architecture document and ask the person before development.

## Docs

Update `loop/README.md` (supervisor, loop file, role sessions) and the blt-loop part of README.md.

## Done when

- `work` with a profile that uses `agy` runs a full round, also with a question and its answer.
- The loop file check accepts `agy`; other unknown agents are still errors.
- Tests cover the new launch arguments and the file check.
- The gates from the README pass.


## History

- 2026-12-02 17:12:01 UTC approved

## Notes

