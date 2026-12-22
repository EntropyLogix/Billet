---
name: blt-loop
description: "Billet review loop: designer, architect, contract auditor, developer, gate auditor, auditors, lead, closer, supervisor, archivist, archive auditor, configurator, navigator. Use when the person talks about review, audit, handoff, rework or next step of a Billet issue. Start a role only when the person calls blt-loop by name, or asks in words and their loop file lets you. Syntax: dev ID | audit ID | audit ID --extra [N] | audit ID --gate | audit ID... | design ID | arch ID | close ID | close ID... | accept ID --reason TEXT [--no-audit] [--by navigator] | contribute ID [--force] | sync | receive [N] [--no-audit|--audit-only] | work ID [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--rounds N] | answer ID ANSWER [KEY=VALUE...] --reason TEXT | archive ID... | config [--show] | status [ID [ROUND]] | stats [--by agent|role|issue] [--json] | report ID | navigate | flow"
argument-hint: "dev ID | audit ID | audit ID --extra [N] | audit ID --gate | audit ID... | design ID | arch ID | close ID | close ID... | accept ID --reason TEXT [--no-audit] [--by navigator] | contribute ID [--force] | sync | receive [N] [--no-audit|--audit-only] | work ID [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--rounds N] | answer ID ANSWER [KEY=VALUE...] --reason TEXT | archive ID... | config [--show] | status [ID [ROUND]] | stats [--by agent|role|issue] [--json] | report ID | navigate | flow"
allowed-tools: Bash(blt-loop:*), Bash(~/.claude/skills/blt-loop/bin/loop:*), Bash(~/.agents/skills/blt-loop/bin/loop:*), Bash(~/.gemini/antigravity-cli/skills/blt-loop/bin/loop:*), Bash(~/.gemini/config/skills/blt-loop/bin/loop:*), Bash(~/.config/opencode/skills/blt-loop/bin/loop:*), Bash(~/.pi/agent/skills/blt-loop/bin/loop:*)
---

Run every command in this file as:

```sh
if command -v blt-loop >/dev/null 2>&1; then blt-loop ARGS; else "PATH-OF-SKILL/bin/loop" ARGS; fi
```

Replace `ARGS` with the arguments, or drop it if none.
Replace `PATH-OF-SKILL` with your agent's path, keeping quotes. If the line
for your agent gives two paths, use the one with a `bin/loop` file.
In the path, put `\` before each `\`, `"`, `$` or backtick, then change a
leading `~/` to `$HOME/`.
- Claude Code: `~/.claude/skills/blt-loop`
- Codex and Devin: `~/.agents/skills/blt-loop`
- Antigravity CLI: `~/.gemini/antigravity-cli/skills/blt-loop`
- Antigravity 2.0: `~/.gemini/config/skills/blt-loop`
- OpenCode: `~/.config/opencode/skills/blt-loop`
- Pi: `~/.pi/agent/skills/blt-loop` or `~/.agents/skills/blt-loop`

Never use `||` to run it again.

Arguments: $ARGUMENTS
If that shows a placeholder, use the text after the skill's command in the
person's message.

**The person started the skill** with `/blt-loop` (Claude Code,
Antigravity `agy`), `/skill:blt-loop` (Pi), `$blt-loop` (Codex),
`@blt-loop` (OpenCode), `/agents:blt-loop` or `/claude:blt-loop` (Devin).
That is true unless you loaded it with a tool call. Run `blt-loop` with
their exact arguments and do what its output says: your role, files to
read, and the only files to write. With no arguments, show the printed
usage and stop.

**You loaded the skill yourself.** Run `blt-loop invoke` first, and do
what its output says.

**Exceptions.** When the person started:
- `blt-loop work ID`, you are its supervisor: start only that issue's roles
  with `blt-loop session start ID ROLE`.
- `blt-loop archive ID...`, you are its archivist.
- `blt-loop navigate`, you are the navigator for the whole session: run the
  commands its role text names.
- `blt-loop navigate brainstorm TOPIC`, you lead this talk: do what its
  output says.

When `blt-loop invoke` lets you, follow it to start the role the person
asked for in words.

**Loop file names.** `supervisor.agents` in the loop file holds named role
entries. `--role ROLE=NAME[,NAME...]` picks named agents for a role (`lead`
also sets the contract auditor, `audit=A,B` is one extra auditor,
`gate=none` turns the gate off). `--profile` and `--role` apply only to the
IDs of the same command.

**Tools.** `blt-loop contribute ID [--force]` and `blt-loop sync` are tools, not
roles; they ask nothing. Run one when the person starts it and show its output
as printed (number changes, `Files:`, pull request URL, `Next:`). Use `--force`
only when the person says so.

**Long commands.** Before you run `receive`, `contribute` or `work`, tell
the person in one line what will happen and that it can take some minutes.
If the command prints a `Steps:` list and `Step` lines, read them; do not
guess what runs.

**Accept.** Only a person runs
`blt-loop accept ID --reason TEXT [--no-audit] [--by navigator]`, or the
navigator when the work contract allows it. The navigator adds
`--by navigator` and puts the decision in chapter `cruise` that allows it
in `--reason`. No other role runs it. A `changes needed` stop also offers
`accept`; it accepts that round with the changes not done.

**Receive.** When the person asks to take pull request N, run
`blt-loop receive N`. When the person asks to only audit it, run
`blt-loop receive N` with `--audit-only` (prints findings and verdict,
takes nothing). Add `--no-audit` only when the person says so in this
session. Show its output, with `Verdict:` and `Next:` if printed. Post no
comment without the person's yes.
When the person asks to list open fork pull requests, run
`blt-loop receive`. Show the list as printed.

**Refusal.** On a `blt-loop:` refusal, show the person its message and
`Next:` line, then stop. Go on only if they say so, and write that in your
loop document, if you have one.

**Order of rules.** The person's words in this session, then the
repository's AGENTS.md and its guides, then blt-loop's rules.

**Language.** Reply in the person's language; before they write, in the
language of the issue description. Write loop documents in the language
of the issue description, and add no sections to them. In every
language, keep code, commands, names, paths, IDs, report numbers, keys,
values, verdicts, quoted output and template headings as printed. This
English text does not change that.
