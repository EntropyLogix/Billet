# Decision: B32, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Put back the old AGENTS.md line

- Change: the person decided that the line `blt init` adds to AGENTS.md does not change. Put `LINE` back to the exact text at HEAD: ``This project tracks work with `blt` (https://github.com/EntropyLogix/Billet): run `blt start` before you begin and follow its rules; if `blt` is missing, ask a person to install it.`` Put back the same text in the README code block and in `AGENTS_LINE` in the tests, and the `contains("run `blt start`")` check in `init_keeps_antigravity_on_agents_without_a_hook`.
- Where: `src/instructions.rs:27`, README.md:495, `tests/cli.rs:2415`, `tests/cli.rs:2527`.
- Done when: `git diff e9d6b8a -- src/instructions.rs` shows no change to `LINE`; README.md has no change at the AGENTS.md line block; in this repository `target/debug/blt check` does not print `AGENTS.md: Billet instructions are missing`; in a project made by blt 1.1.0, `blt init --no-hooks` with the new build leaves AGENTS.md byte for byte the same.

### D2 (P2) Fix the `--approved` option help

- Change: the `--approved` line in `blt help add` says, in Basic English sentences, that the flag creates the issue as open (not proposed), that it is for an issue a person asked for or agreed to, and that work the agent found itself stays a proposal, with a `blt note` on the issue where it was found. The text must not read as if `--approved` makes a proposal. If the full rule does not fit in the option line, keep the option line short and true ("create the issue as open …") and put the rule on the `add` help page in a place the `every_command_contract` layout allows.
- Where: `src/commands.rs:1306` (and the `add` help page if needed).
- Done when: the output of `blt help add` has these meanings in full sentences; a test compares the exact text (not single words), so that mutant M2 (option text → "no person asked or agreed: proposal; else `blt note`") is killed.

### D3 (P2) Fix the MCP `add` tool description

- Change: the description names the MCP input field `approved` (not the CLI flag `--approved`) and the `note` tool (not `blt note`); says: set `approved` when a person asked for the issue or agreed to it; work the agent found itself stays a proposal, with a note on the issue where it was found. Write it in the same form as the other tool descriptions (no lower-case "add an issue." followed by full sentences).
- Where: `src/mcp.rs:105-106`.
- Done when: `tools/list` returns this text for `add`; a test compares the exact description, so that mutant M3 (description → "Use `--approved` for new work found by an agent; a person must turn it into a proposal; add a `blt note`.") is killed.

### D4 (P2) Keep the meaning of each workflow rule

- Change: in the workflow block, keep the simple words, but put back these meanings from the text at HEAD:
  1. Found work: the `blt note` goes on the issue where the work was found.
  2. Blockers: `blt add` only when the blocking work has no issue yet; `blt dep add ID BLOCKER`, the `blt note` on your issue and `blt unclaim ID` are always done. Say that `blt dep add ID BLOCKER` means ID waits for BLOCKER.
  3. Contract: rewrite the description when decisions change, do not append to it.
  4. `--force`: only when a person allows it for that issue.
  5. Documents: long reports go in the `Documents:` directory and not in other directories; task lists are not kept in other Markdown or TODO files.
- Where: `src/instructions.rs:10-20`.
- Done when: each of the five meanings can be read in `blt start` output; tests are updated (D5).

### D5 (P2) Tests that protect the workflow rules

- Change: make `start_covers_workflow_rules_in_order` (or a new test) compare whole sentences, as it already does for the "Keep large work" bullet, for at least: the rule 3 bullet (found work / `--approved`), the `--force` sentence, the decisions sentence (people approve, revise, return, close, unless a person allows it for this issue), and the `blt check` bullet.
- Where: `tests/cli.rs:2547-2620`.
- Done when: each of these mutants of `src/instructions.rs` fails `cargo test --locked --lib --test cli`:
  - M1b: "use `blt add TITLE --body TEXT --approved`" → "do not use --approved; use `blt add TITLE --body TEXT`";
  - M1c: the `blt note` sentence of rule 3 → "and skip `blt note ID TEXT`.";
  - M4: the `--force` sentence → "Use `--force` when blockers are not done.";
  - M5: "Do not remove dependencies or approve proposals to unblock work." → "Remove dependencies to unblock work.";
  - M6: the decisions sentence → "People approve, revise, return, and close issues, and you may too."
  (Adjust the text to match after D4; the mutant must change the same rule in the same way.)

### D6 (P3) README rule text for people, with a test

- Change: README.md describes the item 3 rule for people, in the third person (the agent adds `--approved` when a person asked for the issue or agreed to it; work the agent found itself stays a proposal, and the agent leaves a `blt note` on the issue where it found it). Add the sentence to an existing README fragment test.
- Where: README.md:68-71; the README fragment test near `tests/cli.rs:2530-2543`.
- Done when: README has no "you" in this rule; mutant M9 (README "stays a proposal" sentence → "is added with `--approved`") is killed.

### D7 (P3) Handoff template says to run the fingerprint last

- Change: the Fingerprint line of `crew/templates/handoff.md` says, in Basic English, to run `{{CREW}} fingerprint` in the worktree as the last step and to put its output there. No headings change.
- Where: `crew/templates/handoff.md:18`.
- Done when: the line says "last" (or the same meaning); if a test reads this line, it is updated. No test is required for this wording.

### D8 (P3) Finish the remaining texts of item 1

- Change: rewrite in Basic English, with the same meaning: the `list` command description ("grouped rows: ID/status/P0-P4/assignee/title"); the hints with "manually" (`src/instructions.rs:66,69`, `src/check.rs:699`, `src/check.rs:796`); "e.g." in `src/check.rs:470`; "refusing to edit" (`src/integration.rs:145`); "refusing to nest" (`src/store.rs:543`). Look for other help, error and `blt check` texts with the same kind of words (`grep -rnE 'manually|refusing|e\.g\.|i\.e\.' src/`) and do the same.
- Where: the files above.
- Done when: the grep above finds no agent-facing text with these words; tests that compare these texts are updated and pass.

### D9 (P3) Handoff in English with all gates

- Change: write the next handoff in English (the language of the issue description) and list all four README gates: `cargo fmt --all -- --check`, `cargo test --locked --lib --test cli`, `cargo +1.89 test --locked`, `cargo clippy --locked --all-targets -- -D warnings`. Hand over through `blt-crew dev B32`.
- Where: `.blt/docs/781d99/review/round-02/handoff.md`.
- Done when: the handoff is in English, lists the four gates with results, and its fingerprint matches.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-8 (work on `main`, not in `../Billet-b32`) | The person decided to keep the work on `main` for this issue. Do not move it. Do not touch B34's files in the same tree (`.blt/open/6433a1.md`, `.blt/docs/6433a1/`). |
| lead-1, part "README and SPEC must say what really happens to a changed line" | Not needed: the person decided the line does not change (D1), so README.md:498 and SPEC.md:345 stay true as they are. |

## Decided by the person

- lead-1: keep the old AGENTS.md line ("Zostaw starą linię"). The line that `blt init` adds is no longer part of item 1. At the person's request, the issue description was updated: item 1 no longer names the line, and new item 6 says the line does not change.
- lead-8: leave the work on `main` for this issue ("Zostawić na main").

## Sources

- `.blt/docs/781d99/review/round-01/audit-lead.md` (lead-1 … lead-10). No other auditor reports were present when the lead decided (`blt-crew status B32` listed only the lead's report).
- `blt show B32` (contract), `.blt/docs/781d99/review/round-01/handoff.md`.
