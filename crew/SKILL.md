---
name: blt-crew
description: "Review loop for Billet issues (architect, developer, auditors, lead). Use when the person mentions the review, audit, handoff, rework, or next step of a Billet issue; a role starts only when the person invokes blt-crew explicitly. Syntax: dev ID | audit ID | audit ID --extra [N] | architect ID | status ID | flow"
argument-hint: "dev ID | audit ID | audit ID --extra [N] | architect ID | status ID | flow"
allowed-tools: Bash(blt-crew:*), Bash(~/.claude/skills/blt-crew/bin/crew:*)
---

The command is `blt-crew`. If it is not on PATH, use
`~/.claude/skills/blt-crew/bin/crew` (in Codex
`~/.agents/skills/blt-crew/bin/crew`) with the same arguments.

The person's arguments: $ARGUMENTS (in Codex, the text after `$blt-crew`
in the person's message).

**Explicit invocation.** The person invoked this skill only if their own
message starts with `/blt-crew` or `$blt-crew`. Then run `blt-crew` with
their arguments exactly as given and follow its output: it defines your
role, the files you read, and the only files you write. If it printed a
`blt-crew:` refusal, tell the person that message, including its `Next:`
line, and stop. Without arguments, show the usage it printed and stop.

**Your own choice.** If you chose this skill yourself, run only
`blt-crew status ID` (or `blt-crew flow`), show the result, and propose the
command from its `Next:` line for the person to run. Never start a role
(`architect`, `dev`, `audit`) yourself.

**Showing `status` and `flow`.** Present the output in the person's
language. Keep commands, paths, issue IDs, report numbers, and verdicts
exactly as printed.

Reply in the language of the issue description, unless the person writes
to you in another language; English here does not change that.
