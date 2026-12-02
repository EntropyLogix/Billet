---
id: "4afeb5"
number: 65
title: "Let an agent start a blt-loop role when the person asks in words"
status: open
priority: 2
depends_on: []
assignee: null
defer_until: null
created_at: "2026-12-02T14:57:50Z"
updated_at: "2026-12-02T14:57:50Z"
closed_at: null
release: null
claim_id: null
---

## Problem

A person can start a blt-loop role only by typing its command (`/blt-loop audit B55`). When the person asks in words ("audit B55"), the agent loads the skill itself, and `SKILL.md` lets it run only `status` and `flow` and give the command to the person. Some people want the agent to start the role. Others do not.

## Change

### Setting

The person's loop file (`loop.json`) gets a top-level key `"invoke"` with one of these values:

- `"off"`: as now. When the agent loaded the skill itself, it runs only `status` and `flow` and gives the person the command. This is the value when the key or the file is not there.
- `"here"`: when the person asks for a role in words, the agent itself takes that role in the current session, the same as when the person types the command.
- `"session"`: when the person asks for a role in words, the agent starts that role in a new, clean session, as the supervisor of `work` does.

A loop file with only `"invoke"` is valid; `work` then works as without the file. Any other value is an error, listed with the other problems of the file. `blt-loop config` can set this key, with the same confirmation as for the rest of the file.

### Rules for the agent

- The person's words choose over the setting: "here" or "in this session" means `here`; "in a new session" means `session`. With `off`, the words do not start a role.
- The agent starts only a role that the person clearly asked for, and only for the issue the person named. When the request is not clear, it asks.
- The agent never starts the next step of the loop itself; that is `work`.
- `status` and `flow` work with every value.
- `work`, `config` and `archive` always run in the current session.

### How the agent knows the setting

`SKILL.md` tells an agent that loaded the skill itself to run one new command (for example `blt-loop invoke`) first. Its output gives the value and the rules for that value. `SKILL.md` does not hold the rules for each value.

### `session` value

- The agent starts one role session (`designer`, `architect`, `dev`, `audit`, `audit --extra`, `close`) with the same machinery as `work`: its own process group, a line in `sessions.jsonl`, questions in `questions/`. `session start` today needs a running `work` run; add a run of one role for this.
- Agent, model and effort come from the default profile, as in `work`; without profiles, as `work` without the file.
- The agent waits for the session, gives its questions to the person and the answers back, and at the end gives the result and the `Next:` line. The run then ends; no next role starts.

### Steps

1. `off` and `here`: the setting, its check, the new command, `SKILL.md`.
2. `session`: the run of one role.

## Docs

Describe this well for people in `loop/README.md`: what each value does, an example of a request in words for each value, how the words choose over the setting, and why a new session is better for audits (independent eyes, only the contract, the model from the profile). Update the blt-loop part of README.md and the `flow` text where they speak about how a role starts.

## Done when

- Without `"invoke"` nothing changes.
- With `"here"` and `"session"`, a request in words starts the named role as described; with `off`, it does not.
- An unknown value is an error from `work` and `config`.
- Tests cover the new command for each value, the file checks, and a run of one role.
- `loop/README.md` and README.md describe the setting.
- The gates from the README pass.


## History

- 2026-12-02 14:57:50 UTC approved

## Notes

