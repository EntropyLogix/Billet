---
name: blt-crew
description: "Review loop for Billet issues (designer, architect, developer, auditors, lead, closer, configurator). Use when the person mentions the review, audit, handoff, rework, or next step of a Billet issue; a role starts only when the person invokes blt-crew explicitly. Syntax: dev ID | audit ID | audit ID --extra [N] | designer ID | architect ID | close ID | config | status ID [ROUND] | flow"
argument-hint: "dev ID | audit ID | audit ID --extra [N] | designer ID | architect ID | close ID | config | status ID [ROUND] | flow"
allowed-tools: Bash(blt-crew:*), Bash(~/.claude/skills/blt-crew/bin/crew:*), Bash(~/.agents/skills/blt-crew/bin/crew:*), Bash(~/.gemini/antigravity-cli/skills/blt-crew/bin/crew:*), Bash(~/.gemini/config/skills/blt-crew/bin/crew:*)
---

The command is `blt-crew`. If it is not on PATH, use
`~/.claude/skills/blt-crew/bin/crew` (in Codex and Devin
`~/.agents/skills/blt-crew/bin/crew`, in Antigravity CLI
`~/.gemini/antigravity-cli/skills/blt-crew/bin/crew`, or in Antigravity 2.0
`~/.gemini/config/skills/blt-crew/bin/crew`) with the same arguments.

The person's arguments: $ARGUMENTS (where this is not replaced, the text
after the skill's command in the person's message).

**Explicit invocation.** The person invoked this skill when they typed its
command: `/blt-crew` (Claude Code or Antigravity `agy`), `$blt-crew` (Codex), or
`/agents:blt-crew` or `/claude:blt-crew` (Devin). This is the case
whenever you did not load the skill yourself with a tool call. Then run
`blt-crew` with their arguments exactly as given and follow its output: it
defines your role, the files you read, and the only files you write. If
it printed a `blt-crew:` refusal, tell the person that message, including
its `Next:` line, and stop. Without arguments, show the usage it printed
and stop.

**Your own choice.** If you loaded this skill yourself with a tool call,
run only `blt-crew status ID` (or `blt-crew flow`), show the result, and
propose the command from its `Next:` line for the person to run. Never
start a role (`designer`, `architect`, `dev`, `audit`, `close`,
`config`) yourself.

**Showing `status` and `flow`.** Translate the explanations into the
language of your reply. Keep commands, paths, issue IDs, report numbers,
and verdicts exactly as printed.

Reply in the language of the issue description, unless the person writes
to you in another language; English here does not change that.
