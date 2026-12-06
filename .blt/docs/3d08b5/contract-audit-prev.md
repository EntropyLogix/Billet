# Contract audit: B99

## Verdict

changes needed

## Findings

### CA1 (P2) The workflow line makes the normal agent flow refuse its own update

- Owner: architect
- Where: contract, `Done when`, point "The workflow line in `src/instructions.rs` is the text in the design (... V from the `Version:` of the `blt show ID` you read ...)"; `architecture.md`, Decisions, last point ("The workflow line ... keeps the design text"); `design.md`, Texts, "Workflow line".
- Problem: V is a hash of the whole file, so `blt claim` and `blt note` make a new V (`cmd_claim` and `cmd_note` write the file and set `updated_at`, `src/commands.rs:2658`, `src/commands.rs:3074`). The workflow (`src/instructions.rs:12-16`) has agents read with `blt show ID`, then `blt claim ID` before work. With V from "the `blt show ID` you read", the first update of every agent that claimed or left a note after its read is refused for its own change. The person's answer in `questions/02-architect.md` ("so they are not refused for their own changes") is used only for loop roles; the same problem stays for every other agent.
- Reproduce: `blt show B1` (keep V1), `blt claim B1 --by dev`, `printf x | blt update B1 --body - --if-version V1`: by the contract this is refused with exit code 1.
- Expected: the workflow line says to take V from a `blt show ID` run right before the update, after your own claim and notes, and to make the change on the description of that output (as the role sentence does); or the contract says why the workflow line keeps the refusal and accepts it.

### CA2 (P3) Usage errors for `-p` and `--number` text: order not in the contract

- Owner: architect
- Where: contract, `Done when`, "Order of errors"; `architecture.md`, Decisions, "Order of errors" ("invalid priority or number text" are usage errors that come first).
- Problem: today `parse_priority` and the number parse run after `load` and after the `--release` check (`src/commands.rs:2737-2759`). The contract names only "no field to change" and the empty `--if-version` as usage errors; the architecture also moves invalid `-p` and `--number` text before the lookup. That also changes the order for updates without `--if-version`, but the contract says those work "as now".
- Reproduce: on an open issue B1, `blt update B1 --release x -p 9`: today `blt: issue B1 is not closed` (exit 1). With the architecture's order: `blt: invalid priority "9"; expected 0..=4` (exit 2).
- Expected: the contract says whether invalid `-p` and `--number` text come before the ID lookup, for all updates or only with `--if-version`.

### CA3 (P3) Two claims about V in the architecture are not true for the code

- Owner: architect
- Where: `architecture.md`, Decisions, first point ("the time in the refusal is the time of that change, hand edits are caught") and "`show` text and JSON compute V from the same bytes they print".
- Problem: (1) A hand edit or a Git merge changes V but not `updated_at`, so the refusal says "it changed at T" with a time before the change. (2) `show` text prints `named_text` (`src/commands.rs:2185-2200`): it puts the handle in `id:` and drops `number:`, so the printed text is not the hashed bytes (on disk: `id: "3d08b5"`, `number: 99`).
- Reproduce: (1) Edit one byte of `.blt/open/KEY.md` by hand, then `blt update ID --title t --if-version OLD`: the time is the `updated_at` from before the edit. (2) `head -3 .blt/open/3d08b5.md` against `blt show B99 | head -3`.
- Expected: the architecture says the time is the last change made by `blt`, and V is the hash of the file, not of the printed text. The contract text itself is already right ("the bytes of the issue file").

### CA4 (P3) Tests do not cover two rules of the contract

- Owner: architect
- Where: contract, `Done when`, point "Tests cover: ...".
- Problem: the contract says the check covers "an update that changes nothing", and that the version check comes before `number ... is already used`. The test list has neither case, so a developer can leave them out and still meet the test point.
- Reproduce: read the "Tests cover" list; it has no wrong-V no-op update (for example `--number` equal to the current number) and no wrong V with a used number.
- Expected: the test list also has: a no-op update with a wrong V is refused and writes nothing; a wrong V with a used `--number` gives the version refusal.

### CA5 (P3) Unclear texts in `Done when`: `Write:` line and MCP text

- Owner: architect
- Where: contract, `Done when`, the `loop/bin/loop` point and the MCP point.
- Problem: (1) "prints `the description of ID (ROOT update ID --body - --if-version V)`": the line prints `$BLT`, which is `cd ROOT && blt` (`loop/bin/loop:2827`, and the header of this session), not `ROOT`. "in its current form plus" makes the meaning clear, but the quoted form is wrong. (2) "a refusal is a tool error with the same text": MCP errors have no `blt: ` prefix (`src/mcp.rs:195-197` gives `error.msg`; `src/main.rs` adds `blt: `). "Same text" can be read with or without the prefix.
- Reproduce: compare the quoted line with `loop/bin/loop:2827`; compare `src/main.rs` with `src/mcp.rs:197`.
- Expected: the quote is `(cd ROOT && blt update ID --body - --if-version V)`; the MCP point says "the same text without the `blt: ` prefix, as other MCP errors".

### CA6 (P3) SPEC places that name `show` JSON and the workflow line are not named

- Owner: architect
- Where: contract, `Done when`, "README and SPEC say the rule in a few lines"; `architecture.md`, Approach 5 (names only Issue Workflow and Agent Instructions Line).
- Problem: SPEC lists the `show` JSON keys in "File And CLI Details", "Read JSON" (`SPEC.md:548-553`), and the `Ready:`/`Blocks:` line order (`SPEC.md:210-221`). It also quotes `blt update ID --body -` for the workflow (`SPEC.md:409`). The contract does not say these places change, so SPEC can say the rule and still list the old keys and order.
- Reproduce: `grep -n "Read JSON\|Blocks:\|body -" SPEC.md`.
- Expected: the contract or architecture names these SPEC places: `version` in the `show` JSON list, the `Version:` line before `Blocks:`, and `--if-version V` in the workflow quote.

### CA7 (P3) `design.md` differs from the contract

- Owner: designer
- Where: `design.md`, Texts ("blt-loop" role sentence and `Write:` line, help example `<V>`), Accessibility ("at most 32 characters"), Open questions.
- Problem: the contract uses the architecture's role sentence ("Before the update, run `{{BLT}} show {{ID}}` again ..."), the example `3f9c2a7d41b8e605` and 16 hex digits. `design.md` still has the old role sentence, `<V>`, "at most 32 characters", and an open question that `questions/02-architect.md` answered. Both documents are "part of this contract", so a developer reads two texts for one thing.
- Reproduce: compare `design.md`, section "blt-loop", with the contract point on `loop/roles/*.md`.
- Expected: `design.md` has the texts of the contract, or says that the architecture's texts replace these points.

## Sources

- Read: `blt show B99`, `.blt/docs/3d08b5/design.md`, `architecture.md`, `questions/02-architect.md`, `AGENTS.md`.
- Code read: `src/commands.rs` (`cmd_show` 2216-2333, `named_text` 2185, `cmd_update` 2723-2795, `load` 803, `body_arg`, `parse_priority` 872, `registry` 719, `ARGS_UPDATE`, update `CommandSpec`, `option_description`, `command_examples`, writers that set `updated_at`); `src/store.rs` (`Loaded`, `read_issue_file` 925, `find` 998, `exclusive_lock`); `src/instructions.rs`; `src/main.rs`; `src/mcp.rs` (tool error); `src/completion.rs` (reads the arg spec); `loop/roles/{designer,architect,dev,lead}.md`; `loop/bin/loop` 2810-2830; `loop/README.md` 530-545; `SPEC.md` 170-221, 270-280, 400-415, 540-560; `tests/cli.rs` 2984, 4470-4490, 7060-7100, 7750-7770, 7895-7908, 9583.
- Command: `grep -rn -- "--body -" loop/ src/ README.md SPEC.md`: only the files the contract names (and `README.md:395`, which is about stdin, not the workflow).
- Command: `head -5 .blt/open/3d08b5.md` (on-disk `id`/`number`).

## Not verified

- Reproduction steps of CA1, CA2 and CA3 are from reading the code and the contract; I ran no build of the new option (it does not exist yet).
- I did not check the FNV-1a test vector or that `3f9c2a7d41b8e605` is not a real V of some file; it only needs to be in the right form.
