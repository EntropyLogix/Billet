---
name: blt-loop
description: "Review loop for Billet issues: designer, architect, contract auditor, developer, auditors, lead, closer, supervisor, archivist, archive auditor, configurator, navigator. Use it when the person talks about the review, audit, handoff, rework or next step of a Billet issue. A role starts only when the person calls blt-loop by name, or asks in words when the person's loop file lets the agent do it. Syntax: dev ID | audit ID | audit ID --extra [N] | audit ID... | designer ID | architect ID | close ID | close ID... | contribute ID [--force] | sync | receive N [--no-audit|--audit-only] | work ID [--profile NAME] [--rounds N] | archive ID... | config [--show] | status ID [ROUND] | report ID | navigator | flow"
argument-hint: "dev ID | audit ID | audit ID --extra [N] | audit ID... | designer ID | architect ID | close ID | close ID... | contribute ID [--force] | sync | receive N [--no-audit|--audit-only] | work ID [--profile NAME] [--rounds N] | archive ID... | config [--show] | status ID [ROUND] | report ID | navigator | flow"
allowed-tools: Bash(blt-loop:*), Bash(~/.claude/skills/blt-loop/bin/loop:*), Bash(~/.agents/skills/blt-loop/bin/loop:*), Bash(~/.gemini/antigravity-cli/skills/blt-loop/bin/loop:*), Bash(~/.gemini/config/skills/blt-loop/bin/loop:*)
---

For each command in this file, use this form:

```sh
if command -v blt-loop >/dev/null 2>&1; then blt-loop ARGS; else "PATH-OF-SKILL/bin/loop" ARGS; fi
```

Replace `ARGS` with the command arguments, or leave it out if there are none.
Replace `PATH-OF-SKILL` with the path for your agent. Keep the quotes.
In the path, put `\` before each `\`, `"`, `$` or backtick.
Then change a leading `~/` to `$HOME/`.
- Claude Code: `~/.claude/skills/blt-loop`
- Codex and Devin: `~/.agents/skills/blt-loop`
- Antigravity CLI: `~/.gemini/antigravity-cli/skills/blt-loop`
- Antigravity 2.0: `~/.gemini/config/skills/blt-loop`

Never use `||` to run it again.

The person's arguments: $ARGUMENTS
If the line above shows a placeholder, use the text after the skill's
command in the person's message.

**The person started the skill** by typing its command: `/blt-loop`
(Claude Code, Antigravity `agy`), `$blt-loop` (Codex), or `/agents:blt-loop`
or `/claude:blt-loop` (Devin). This is the case unless you loaded the skill
yourself with a tool call. Run `blt-loop` with their arguments, exactly as
given, and do what its output says: it gives your role, the files you read,
and the only files you write. Without arguments, show the usage it printed,
and stop.

**You loaded the skill yourself.** Run `blt-loop invoke` first, and do
what its output says.

**The exceptions.** When the person started `blt-loop work ID`, you
are its supervisor: you start the roles of that issue, and only of that
issue, with `blt-loop session start ID ROLE`. When the person started
`blt-loop archive ID...`, you are its archivist. When the person started
`blt-loop navigator`, you are the navigator for the whole session: you run
the navigator commands that its role text names. When the output of
`blt-loop invoke` lets you, you start the role that the person asked for
in words, as that output says.

**The tools.** `blt-loop contribute ID [--force]` and `blt-loop sync` are
tools, not roles: they ask nothing. When the person starts one, run it and
show its output as printed: the number changes, the `Files:` list, the pull
request URL and the `Next:` line. Use `--force` only when the person says
so.

**Receive.** When the person asks to take pull request N, run
`blt-loop receive N`. When the person asks to only audit it, run
`blt-loop receive N` with `--audit-only`: it prints the findings and
the verdict and takes nothing. Add `--no-audit` only when the person
says so in this session. Show its output, including `Verdict:` and `Next:`.
Do not post a comment without the person's yes.

**Refusal.** When blt-loop prints a `blt-loop:` refusal, give the person
its message with its `Next:` line, and stop. Go on only if the person
says so, and write that in your loop document, if you have one.

**Order of rules.** The person's words in this session, then the
repository's AGENTS.md and its guidelines, then blt-loop's rules.

**Language.** Reply in the person's language; before they write, in the
language of the issue description. Write loop documents in the language
of the issue description, and add no sections to them. In every
language, keep code, commands, names, paths, IDs, report numbers, keys,
values, verdicts, quoted output and template headings as printed. This
English text does not change that.
