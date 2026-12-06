# Design: B99

## Goal

A writer that read an older version of an issue cannot remove a newer
change with `blt update`. The writer sees the version in `blt show`, gives
it back with `--if-version`, and gets a clear refusal with one next step
when the issue changed. A write without `--if-version` works as now.

Read for this design: `blt show`, `blt update` and their help in
`src/commands.rs` (`cmd_show`, `cmd_update`, `option_description`,
examples), the error form in `src/main.rs` (`blt: ` and exit code 1 for
`fail`, 2 for `usage`), the `Next:` form in `src/store.rs`, the workflow
line in `src/instructions.rs`, and the roles that rewrite descriptions in
`loop/roles/` and `loop/bin/loop` (the `Write:` line).

## Decisions

- Option name `--if-version VERSION`: it reads as the rule ("update if
  the version is VERSION") and is not like the global `--version`.
- The word is "version" in all places (`Version:`, `version`,
  `--if-version`, messages): one word, one meaning, as in the issue.
- The value is one token: 16 characters `0-9a-f`. What it is made of is
  in `architecture.md` (a hash of the whole issue file). Reason: the value
  and the check are architecture; this design fixes its form and where it
  shows.
- `blt show` text gives the value on its own `Version:` line, the first
  line after the issue text. Reason: an agent finds it by name and copies
  it, also when the value is like a YAML field.
- JSON `show` gives `"version"`, a string, right after `"updated_at"`.
- The check covers the whole write: every field of the same `update`
  (`--title`, `-p`, `--body`, `--release`, `--number`). Reason: one
  command, one rule.
- The refusal says "is not at version V", not "changed after V". Reason:
  it is also true for a mistyped value.
- The refusal gives the time of the last change in the form of
  `## History` (`2026-12-05 20:15:36 UTC`). Reason: the same form people
  read in the issue.
- The success output stays `updated ID`. Reason: scripts read it; a
  second write starts with a new `blt show`.
- A refusal has exit code 1, as other refusals of a write (`fail`).
- Workflow text and roles always use `--if-version` when they rewrite a
  description. People may leave it out.
- The workflow line and the role sentence say the same rule: take V from a
  `blt show ID` run right before the update, after your own claim and
  notes, and make the change on the description of that output. Reason:
  a claim or a note makes a new V, so V from an earlier read refuses the
  writer's own update (contract audit CA1); the person's answer in
  `questions/02-architect.md` asks for this rule.
- The MCP refusal has the text of state 4 without the `blt: ` prefix, as
  other MCP errors. Reason: one form for all MCP errors.

## Views and states

### 1. `blt show ID` (text)

The issue text as now, an empty line, then the new `Version:` line before
`Blocks:`, `Ready:` and `Documents:`:

```text
---
id: B99
title: "Refuse a description update over a newer change"
...
---

<description, History, Notes as now>

Version: <V>
Blocks: B101
Ready: no — status claimed
Documents: .blt/docs/3d08b5/
  .blt/docs/3d08b5/design.md
```

- `<V>` is the current version. The line is always there, for every
  status (closed issues too).
- With a registry redirect, the line order is `Version:`, `Blocks:`,
  `Ready:`, the redirect line, `Documents:`.

### 2. `blt show ID --json`

```text
{"id":"B99",...,"updated_at":"2026-12-05T20:17:52Z","version":"<V>","closed_at":null,...}
```

- `version` is a JSON string, never `null`.

### 3. `blt update ID ... --if-version V`: success

V is the current version. The write happens as now; output as now:

```text
updated B99
```

Exit code 0. After the write, `blt show` gives a new version (any write
that changes the file changes it).

### 4. `blt update ID ... --if-version V`: refused

V is not the current version (the issue changed after the writer read
it, or V is wrong). Nothing is written; standard input from `--body -` is
read and dropped. On stderr, exit code 1:

```text
blt: B99 is not at version <V>; it changed at 2026-12-05 20:15:36 UTC. Nothing was written.
Read it again, make your change on the new text, then update with the new version.
Next: blt show B99
```

- `<V>` is the value the writer gave, as given.
- The time is `updated_at`, the last change that `blt` made, in the
  History form. After a hand edit or a Git merge, V changes but this time
  does not, so the time can be before the change.
- The ID is the handle (`B99`), also when the writer gave a number or a
  key.

State 4b, the issue has no time of change (`updated_at: null`):

```text
blt: B99 is not at version <V>. Nothing was written.
Read it again, make your change on the new text, then update with the new version.
Next: blt show B99
```

### 5. `--if-version` with an empty value

Usage error, exit code 2, nothing written:

```text
blt: --if-version needs the version from blt show
```

A missing value after `--if-version` gives the usual error of the option
parser for a missing value.

### 6. `--if-version` alone

`blt update B99 --if-version V` with no field to change gives the error
of today: `blt: update requires at least one change` (exit code 2). The
version is not checked.

### 7. Other refusals come first or as now

An unknown ID, an unusable file, or `--release` on an open issue fail as
now. The version check does not change their text.

### 8. `blt update` without `--if-version`

No change: no check, same output, same exit codes.

### 9. MCP

The `update` tool has a new optional string argument `if_version`, made
from the same argument spec. A refusal comes back as a tool error
(`isError: true`) with the three lines of state 4 (or 4b) without the
`blt: ` prefix, as other MCP errors:

```text
B99 is not at version <V>; it changed at 2026-12-05 20:15:36 UTC. Nothing was written.
Read it again, make your change on the new text, then update with the new version.
Next: blt show B99
```

## Texts

### Help: `blt help update`

```text
Usage: blt update ID [--title TITLE] [-p PRIORITY] [--body BODY|-]
           [--release RELEASE] [--number NUMBER] [--if-version VERSION]

change issue fields

Options:
  --title TITLE            replace the title
  -p, --priority PRIORITY  0 (highest) to 4
  --body BODY|-            issue text, or - to read standard input
  --release RELEASE        move a closed issue to RELEASE
  --number NUMBER          give the issue an unused NUMBER
  --if-version VERSION     write only if the issue is still at VERSION
  --help, -h               show this help page

Examples:
  blt update B12 -p 1
  blt update B12 --title "New title"
  blt update B12 --body - --if-version 3f9c2a7d41b8e605
```

The line wrap follows the help code of today.

### README command reference

```text
blt update ID [--title T] [-p|--priority N] [--body TEXT|-] [--release NAME] [--number N] [--if-version V]
```

README and SPEC say the rule in a few lines: `show` gives `Version:` and
JSON `version`; `update --if-version V` writes only when the issue is
still at V and otherwise refuses, names the time of the last change, and
writes nothing; without `--if-version` there is no check; agents use it
for every rewrite of a description.

### Workflow line (`src/instructions.rs`, shown by `blt start`)

Replace the second sentence of the line on the issue description with:

```text
- The issue description is the contract. When decisions change, rewrite it with `blt update ID --body - --if-version V`; do not add to its end. Before the update, run `blt show ID` again, after your own claim and notes. V is its `Version:` line. Make your change on the description in that output, and keep changes by others. If the update is refused, read the issue again and make your change on the new text. Put long reports in the `Documents:` directory from `blt show ID`, not in other directories.
```

SPEC quotes this rule in the workflow list (`blt update ID --body -`);
it says `blt update ID --body - --if-version V` with V from a `blt show ID`
right before the update.

### blt-loop

- Every role text that says `{{BLT}} update {{ID}} --body -` (designer,
  architect, dev, lead, and any other found by search) says
  `{{BLT}} update {{ID}} --body - --if-version V`, and once per role:
  "Before the update, run `{{BLT}} show {{ID}}` again, after your own
  claim and notes. V is its `Version:` line. Make your change on the
  description in that output, and keep changes by others. If the update
  is refused, read the issue again and make your change on the new text."
- `loop/README.md` says `blt update ID --body - --if-version V` where it
  says `blt update ID --body -` today.
- The `Write:` line of `loop/bin/loop` prints its current form plus
  ` --if-version V`:
  `the description of B99 (cd ROOT && blt update B99 --body - --if-version V)`.

## Interactions

1. The writer reads the issue, claims it and leaves its notes.
2. Right before the update, the writer runs `blt show B99`, keeps
   `Version: V`, makes its change on the description of that output
   (keeping changes by others), and runs
   `blt update B99 --body - --if-version V`.
3. Success: `updated B99`. A second rewrite starts again at step 1.
4. Refusal: another writer changed the issue after step 2's `show`. The
   writer goes to step 2 again: a new `show`, its change on the new text,
   the new version.

## Accessibility

- Plain text, ASCII apart from the `—` that `Ready:` has today. No colour.
  The same in a pipe and a terminal.
- The refusal is on stderr with a non-zero exit code, so scripts and
  agents see it without reading text.
- The version is one word of 16 characters `0-9a-f`, so it is easy to
  copy and needs no quotes in a shell.
- Each refusal line says one thing: what happened, what to do, the next
  command.

## Contract audit

- CA1: the workflow line now has the same rule as the role sentence
  (Texts, "Workflow line"; Decisions). The last point of
  `architecture.md` ("keeps the design text ... for the loop roles") is
  for the architect to bring in line.
- CA5: the MCP text (state 9) and the `Write:` line form (Texts,
  "blt-loop") are fixed here and in the contract.
- CA7: this document now has the texts of the contract: the role
  sentence, the example `3f9c2a7d41b8e605`, 16 characters. The open
  question is answered in `questions/02-architect.md`.
- CA2, CA3, CA4, CA6: architect (order of errors, claims about V in
  `architecture.md`, test list, SPEC places). The visible texts above do
  not change with them.
