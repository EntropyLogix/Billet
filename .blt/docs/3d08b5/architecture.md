# Architecture: B99

## Goal

`blt update ID ... --if-version V` writes only when the issue is still at
version V. `blt show` gives V. The form, texts and states are in
`design.md`; this document says what V is made of, where the check runs,
and which files change.

Read for this document: `cmd_show`, `cmd_update`, `cmd_note`, `cmd_claim`,
`cmd_dep`, the `update` `CommandSpec`, `command_examples` and
`option_description` in `src/commands.rs`; `Loaded`, `write_issue`,
`move_issue` and `atomic_write` in `src/store.rs`; `new_issue_id` in
`src/ident.rs`; `src/instructions.rs`; `loop/roles/{designer,architect,dev,lead}.md`,
`loop/README.md` and the `Write:` line in `loop/bin/loop`; the tests that
quote these texts in `tests/cli.rs`.

## Decisions

- **V is a hash of the whole issue file**, as it is on disk (the bytes of
  `.blt/open/KEY.md` or `.blt/closed/KEY.md`): 16 lowercase hex digits of
  64-bit FNV-1a. Every change of the file makes a new V: description,
  title, priority, number, release, notes, history, claim, status,
  dependencies, deferral, a hand edit, a Git merge. The person chose
  this (`questions/02-architect.md`). Reason: one meaning ("the issue is
  not as you read it"), and hand edits and merges are caught.
- **The time in the refusal is `updated_at`**: the last change that `blt`
  made. A hand edit or a Git merge changes V but not `updated_at`, so
  after one of them the time can be before the change (design state 4).
  V, not the time, decides the refusal.
- **The hash is FNV-1a 64, written in this repository.** Reasons: the same
  value from every build, Rust version and platform (`DefaultHasher` does
  not promise that); no new dependency; a few lines. V guards against
  lost writes, not against attacks, so a non-cryptographic hash is enough.
- **Not `updated_at`.** It has one-second steps (two changes in one second
  have the same value), it is `null` in some files, and a hand edit does
  not change it.
- **The check runs under the registry write lock**, after `load` and
  before any other change of the issue in `cmd_update`, on the hash of the
  `Loaded.text` that the same `load` read. Nothing between the check and
  the write can change the file, because every writer takes the same lock.
- **Order of errors** (design state 7): usage errors found before the
  lookup (no field to change, empty `--if-version`) first, then an unknown
  ID or an unusable file, then `--release` on an open issue, then the
  version check, then invalid `-p` text, invalid `--number` text and
  `number ... is already used`. The check goes in `cmd_update` right
  after the `--release` check; nothing else moves. Reasons: an update
  without `--if-version` keeps the order of today (code read:
  `parse_priority` and the number parse run after `load` and after the
  `--release` check, `src/commands.rs:2737-2759`); a writer at an old
  version must read again first, and its other errors may be gone on the
  new text.
- **No-op updates are checked too.** An update that changes nothing (same
  number, same release) with a wrong V is refused; with the right V it
  prints `updated ID` as now and writes nothing, as now.
- **`show` text and JSON compute V from the file bytes of the same
  `load`** (`Loaded.text`), so V belongs to the issue that `show` printed.
  V is the hash of the file, not of the printed text: text `show` prints
  `named_text` (`src/commands.rs:2185`), with the handle in `id:` and no
  `number:` line, so the printed bytes are not the file bytes.
- **MCP** gets `if_version` from the `update` argument spec, as every other
  option. No MCP-only code.
- **Help example** uses a real-looking V: `blt update B12 --body - --if-version 3f9c2a7d41b8e605`.
- **Every text that tells an agent to run `update ID --body -` gets
  `--if-version V`**: `src/instructions.rs` (and so `blt start` and the
  instruction files it writes), the four roles, the `Write:` line of
  `loop/bin/loop`, and the line in `loop/README.md` (section on contract
  changes by the developer and lead). Texts as in `design.md`, with the
  next point for the roles.
- **Agents and roles take V right before they write** (the person's
  decision, also for the workflow line: contract audit CA1). A writer
  runs `blt show ID` again just before the update, after its own claim
  and notes. In the roles, a role runs `{{BLT}} show {{ID}}` again just before the update, after its
  own claim and notes, takes V from that output, and makes its change on
  the description of that output, keeping changes by others. So a role is
  not refused for its own claim or notes, and a change by another writer
  that came before this `show` is not lost: the role writes on top of it.
  Role sentence (once per role, as in `design.md`):
  "Before the update, run `{{BLT}} show {{ID}}` again, after your own
  claim and notes. V is its `Version:` line. Make your change on the
  description in that output, and keep changes by others. If the update
  is refused, read the issue again and make your change on the new text."
- **The workflow line in `src/instructions.rs`** has the same rule, in the
  text of `design.md` (Texts, "Workflow line"). Without it, `blt claim`
  and `blt note` (both write the file, `src/commands.rs:2658`, `3074`)
  make a new V, and the first update of every agent that read before its
  claim is refused for its own change.

## Approach

1. A function in the library makes V from file bytes (FNV-1a 64, 16 hex
   digits). One place, used by `show` and `update`.
2. `show`: text output gets `Version: V` as the first line after the issue
   text, before `Blocks:`; JSON gets `"version":"V"` right after
   `"updated_at"`. All statuses, open and closed directories.
3. `update`: new option `--if-version VERSION` in `ARGS_UPDATE` (so help,
   completion and MCP get it). Empty value: usage error. The check as in
   Decisions. The refusal is a `fail` (exit 1) with the three lines of
   design state 4 or 4b; the time is `updated_at` turned into the History
   form (`YYYY-MM-DD HH:MM:SS UTC`). If `updated_at` is set but not a
   valid time, use the 4b form.
4. Help: `syntax`, option text and example as in the design.
5. Texts: README command line and a few lines of rule in README,
   `src/instructions.rs`, loop roles, `loop/bin/loop`, `loop/README.md`.
   SPEC changes in these places:
   - Issue Workflow, the `update` point (about line 275): the rule of
     `--if-version` in a few lines.
   - Issue Workflow, the `Blocks:` point (about line 221): text `show`
     gives `Version: V` as the first line after the issue text, before
     `Blocks:`; what V is (FNV-1a 64 of the file bytes, 16 hex digits).
   - File And CLI Details, "Read JSON" (about line 546): `show` returns
     `version` too.
   - Agent Instructions Line, the workflow quote (about line 409):
     `blt update ID --body - --if-version V`, with V from a `blt show ID`
     right before the update.
6. Tests in `tests/cli.rs`, and the tests that quote the changed texts.
   The contract lists the cases; it also has a no-op update with a wrong
   V (refused, nothing written) and a wrong V with a used `--number` (the
   version refusal, not the number error).

## Affected code

- `src/commands.rs`: `cmd_show`, `cmd_update`, `ARGS_UPDATE`, the `update`
  `CommandSpec` syntax, `option_description`, `command_examples`.
- A small hash function: `src/ident.rs` or `src/store.rs` (developer's
  choice), public in the library.
- `src/instructions.rs`: the description line.
- `src/mcp.rs`: no change expected; check that `if_version` shows in the
  tool schema.
- `src/completion.rs`: no change expected if it reads the arg spec; check.
- `README.md`, `SPEC.md`.
- `loop/roles/designer.md`, `architect.md`, `dev.md`, `lead.md`,
  `loop/bin/loop` (line 2827), `loop/README.md` (line 539).
- `tests/cli.rs`: new tests; the tests that quote the instruction line,
  the role texts and the `Write:` line (about lines 2937, 2984, 7764,
  7903, 9583).

## Steps

One step; the work is small enough for one round.

## Contract audit

- CA1: the workflow line takes V from a `show` right before the update
  (Decisions; text in `design.md`; contract).
- CA2: invalid `-p` and `--number` text keep their place of today, after
  the version check (Decisions, "Order of errors"; contract).
- CA3: the time is the last change by `blt`; V is the hash of the file,
  not of the printed text (Decisions).
- CA4: the test list in the contract has the two cases (Approach 6).
- CA5: fixed in the contract by the designer; checked.
- CA6: the SPEC places are in Approach 5 and the contract.
- CA7: designer; `design.md` now has the texts of the contract.

## Risks and open questions

- **Risk: refusals in loops.** A note by another session (for example the
  supervisor) between the role's last `show` and its update makes the
  update fail once. The role text says to read again and write again, so
  no work is lost.
- **Risk: a fresh V hides an old read.** A role that read the description
  early and takes V late could write over a change made in between. The
  role sentence says to make the change on the description of the late
  `show`, so the role sees that change and keeps it.
- **Risk: a writer keeps an old V for a second write.** Its own first
  write made a new V, so the second write is refused. The role text and
  design step 3 say every rewrite starts with a new `blt show`.
- **Risk: texts drift.** Tests quote the instruction line, the role lines
  and the `Write:` line; they must change with the texts.
