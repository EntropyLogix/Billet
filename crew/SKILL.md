---
name: blt-crew
description: "Review loop for Billet issues: designer, architect, contract auditor, developer, auditors, lead, closer, supervisor, archivist, configurator. Use it when the person talks about the review, audit, handoff, rework or next step of a Billet issue. A role starts only when the person calls blt-crew by name. Syntax: dev ID | audit ID | audit ID --extra [N] | designer ID | architect ID | close ID | work ID [--profile NAME] [--rounds N] | archive ID... | archive --release NAME | config | status ID [ROUND] | flow"
argument-hint: "dev ID | audit ID | audit ID --extra [N] | designer ID | architect ID | close ID | work ID [--profile NAME] [--rounds N] | archive ID... | archive --release NAME | config | status ID [ROUND] | flow"
allowed-tools: Bash(blt-crew:*), Bash(~/.claude/skills/blt-crew/bin/crew:*), Bash(~/.agents/skills/blt-crew/bin/crew:*), Bash(~/.gemini/antigravity-cli/skills/blt-crew/bin/crew:*), Bash(~/.gemini/config/skills/blt-crew/bin/crew:*)
---

The command is `blt-crew`. If it is not on PATH, run the same arguments with:
- Claude Code: `~/.claude/skills/blt-crew/bin/crew`
- Codex and Devin: `~/.agents/skills/blt-crew/bin/crew`
- Antigravity CLI: `~/.gemini/antigravity-cli/skills/blt-crew/bin/crew`
- Antigravity 2.0: `~/.gemini/config/skills/blt-crew/bin/crew`

The person's arguments: $ARGUMENTS
If the line above shows a placeholder, use the text after the skill's
command in the person's message.

**The person started the skill** by typing its command: `/blt-crew`
(Claude Code, Antigravity `agy`), `$blt-crew` (Codex), or `/agents:blt-crew`
or `/claude:blt-crew` (Devin). This is the case unless you loaded the skill
yourself with a tool call. Run `blt-crew` with their arguments, exactly as
given, and do what its output says: it gives your role, the files you read,
and the only files you write. If it printed a `blt-crew:` refusal, give the
person that message with its `Next:` line, and stop. Without arguments,
show the usage it printed, and stop.

**You loaded the skill yourself.** Run only `blt-crew status ID` or
`blt-crew flow`, show the result, and give the person the command from its
`Next:` line. Never start a role (`designer`, `architect`, `dev`, `audit`,
`close`, `archive`, `config`, `work`) yourself.

**The two exceptions.** When the person started `blt-crew work ID`, you
are its supervisor: you start the roles of that issue, and only of that
issue, with `blt-crew session start ID ROLE`, as its output says. When the
person started `blt-crew archive ID...` or
`blt-crew archive --release NAME`, you are its archivist: you write the
summaries it names and run the `Finish:` command it prints.

**Showing `status` and `flow`.** Put the explanations in the language of
your reply. Keep commands, paths, issue IDs, report numbers and verdicts as
printed.

Reply in the language of the issue description, or in the person's
language if they write in another one. This English text does not change
that.
