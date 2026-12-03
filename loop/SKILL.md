---
name: blt-loop
description: "Review loop for Billet issues: designer, architect, contract auditor, developer, auditors, lead, closer, supervisor, archivist, archive auditor, configurator. Use it when the person talks about the review, audit, handoff, rework or next step of a Billet issue. A role starts only when the person calls blt-loop by name, or asks in words when the person's loop file lets the agent do it. Syntax: dev ID | audit ID | audit ID --extra [N] | audit ID... | designer ID | architect ID | close ID | close ID... | work ID [--profile NAME] [--rounds N] | archive ID... | config | status ID [ROUND] | flow"
argument-hint: "dev ID | audit ID | audit ID --extra [N] | audit ID... | designer ID | architect ID | close ID | close ID... | work ID [--profile NAME] [--rounds N] | archive ID... | config | status ID [ROUND] | flow"
allowed-tools: Bash(blt-loop:*), Bash(~/.claude/skills/blt-loop/bin/loop:*), Bash(~/.agents/skills/blt-loop/bin/loop:*), Bash(~/.gemini/antigravity-cli/skills/blt-loop/bin/loop:*), Bash(~/.gemini/config/skills/blt-loop/bin/loop:*)
---

The command is `blt-loop`. If it is not on PATH, run the same arguments with:
- Claude Code: `~/.claude/skills/blt-loop/bin/loop`
- Codex and Devin: `~/.agents/skills/blt-loop/bin/loop`
- Antigravity CLI: `~/.gemini/antigravity-cli/skills/blt-loop/bin/loop`
- Antigravity 2.0: `~/.gemini/config/skills/blt-loop/bin/loop`

The person's arguments: $ARGUMENTS
If the line above shows a placeholder, use the text after the skill's
command in the person's message.

**The person started the skill** by typing its command: `/blt-loop`
(Claude Code, Antigravity `agy`), `$blt-loop` (Codex), or `/agents:blt-loop`
or `/claude:blt-loop` (Devin). This is the case unless you loaded the skill
yourself with a tool call. Run `blt-loop` with their arguments, exactly as
given, and do what its output says: it gives your role, the files you read,
and the only files you write. If it printed a `blt-loop:` refusal, give the
person that message with its `Next:` line, and stop. Without arguments,
show the usage it printed, and stop.

**You loaded the skill yourself.** Run `blt-loop invoke` first, and do
what its output says.

**The exceptions.** When the person started `blt-loop work ID`, you
are its supervisor: you start the roles of that issue, and only of that
issue, with `blt-loop session start ID ROLE`, as its output says. When the
person started `blt-loop archive ID...`, you are its archivist: you write the summaries it names and run the `Finish:` command
it prints. When the output of `blt-loop invoke` lets you, you start the
role that the person asked for in words, as that output says.

**Showing `status` and `flow`.** Put the explanations in the language of
your reply. Keep commands, paths, issue IDs, report numbers and verdicts as
printed.

Reply in the language of the issue description, or in the person's
language if they write in another one. This English text does not change
that.
