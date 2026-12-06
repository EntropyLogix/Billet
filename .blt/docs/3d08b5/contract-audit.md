# Contract audit: B99

## Verdict

accepted with notes

## Findings

### CA1 (P3) `design.md` still says the architecture must change its last point

- Owner: designer
- Where: `design.md`, section "Contract audit", point CA1: "The last point of `architecture.md` ("keeps the design text ... for the loop roles") is for the architect to bring in line."
- Problem: `architecture.md` was changed after `design.md` (21:30 against 21:28). Its last Decisions point now says the workflow line has the same rule as the roles, and `architecture.md` no longer has the words "keeps the design text". The sentence in `design.md` tells the developer that the two documents differ, and they do not.
- Reproduce: `grep -n "keeps the design text\|bring in line" .blt/docs/3d08b5/*.md`: the only hit is in `design.md`.
- Expected: `design.md` says that the architecture has the same rule (or the sentence is deleted). No other text changes.

## Previous findings

- CA1 (P2), workflow line: fixed. The contract point on `src/instructions.rs` has the text of `design.md` (Texts, "Workflow line"), word for word, and says that a claim or note before the update does not make the agent's own update fail. `architecture.md` (Decisions, last point) and the `Change` section say the same.
- CA2 (P3), order of `-p` and `--number` errors: fixed. Contract, `architecture.md` and the code agree: these errors stay after `--release`, and the version check goes between them (`src/commands.rs:2738-2763`: `--release` check, then `parse_priority`, then the number parse). An update without `--if-version` keeps the order of today.
- CA3 (P3), claims about V: fixed in `architecture.md` (Decisions: the time is the last change by `blt`; V is the hash of the file, not of the `named_text` that `show` prints) and in `design.md` (state 4).
- CA4 (P3), tests: fixed. The test list has the no-op update with a wrong V and the wrong V with a used `--number`.
- CA5 (P3), `Write:` and MCP texts: fixed. The contract quotes `(cd ROOT && blt update ID --body - --if-version V)`, which is the form of `loop/bin/loop:2827` (`$BLT` is `cd ROOT && blt`) plus ` --if-version V`. The MCP point says "without the `blt: ` prefix, as other MCP errors" (`src/mcp.rs:194-197` gives `error.msg`).
- CA6 (P3), SPEC places: fixed. The contract names Issue Workflow (`Blocks:` line, `SPEC.md:221`), "Read JSON" (`SPEC.md:546`) and Agent Instructions Line (`SPEC.md:409`); all three are in `SPEC.md` at these lines.
- CA7 (P3), `design.md` against the contract: fixed. `design.md` has the role sentence of the contract, the example `3f9c2a7d41b8e605`, "16 characters `0-9a-f`", and no open question. The stale sentence above is new (CA1 of this audit).

## Sources

- Read: `blt show B99`, `.blt/docs/3d08b5/design.md`, `architecture.md`, `contract-audit-prev.md`, `questions/02-architect.md`, `sessions.jsonl`, `AGENTS.md`.
- Code read: `src/commands.rs` (`cmd_update` 2723-2768, `ARGS_UPDATE` 277, update `CommandSpec` 1045); `src/mcp.rs` 125-200 (schema from `arg.name`, tool error with `error.msg`); `src/instructions.rs:16`; `loop/roles/dev.md` 10-30, `loop/roles/lead.md` 12-24; `loop/bin/loop` 2818-2830; `loop/README.md` 534-542; `SPEC.md` 221, 409, 546-554.
- Command: `grep -n "body -" src/instructions.rs loop/roles/*.md loop/README.md loop/bin/loop SPEC.md README.md`: the hits are only in the files the contract names (and `README.md:395`, `SPEC.md:278`, which are about stdin).
- Command: `grep -n "^#" SPEC.md`: sections "Issue Workflow" (170), "Agent Instructions Line" (354), "File And CLI Details" (511).
- Base: `main` at `6524163`.

## Not verified

- I ran no build of the new option (it does not exist yet); the findings are from reading the code and the documents.
- I did not check an FNV-1a 64 test vector; the developer's test fixes the value.
- Text that did not change since the last audit was checked only for P1 problems; I found none.
