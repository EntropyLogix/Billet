# Handoff: B32, round 02

## Summary

Round 02 makes the fixes D1-D9 from `round-01/decision.md`. The AGENTS.md line is back to the text at HEAD. The workflow block keeps the simple words and has the five lost meanings back. The `--approved` help, the MCP `add` description and the README rule are rewritten, and tests now compare whole sentences. The other agent texts with "manually", "refusing" and "e.g." are rewritten. The work stays on `main`, as the person decided; B34 files in the same tree were not touched.

## Changes

- D1: `LINE` in `src/instructions.rs:27`, the README code block (README.md:497), `AGENTS_LINE` (`tests/cli.rs:2415`) and the `contains("run `blt start`")` check (`tests/cli.rs:2527`) have the exact text from HEAD again.
- D2: the `--approved` option line is now "create the issue as open, not proposed" (`src/commands.rs:1306`). The `add` help page has a details block under the description (`command_details`, `src/commands.rs:1387`), the same place `completion` uses: "Use --approved when a person asked for the issue or agreed to it. Work that you found yourself stays a proposal. Put a `blt note` on the issue where you found it."
- D3: the MCP `add` description (`src/mcp.rs:105-110`) is built from the command description, in the same lower-case form as the other tools: "add issue (proposed by default); set `approved` when a person asked for the issue or agreed to it; work you found yourself stays a proposal, with a `note` on the issue where you found it". It names the input field `approved` and the `note` tool.
- D4: the workflow block (`src/instructions.rs:10-20`) has these meanings back:
  1. found work: "put a `blt note ID TEXT` on the issue where you found it";
  2. blockers: `blt add` only "If that work has no issue yet"; then `blt dep add ID BLOCKER`, "which means ID waits for BLOCKER", then the `blt note` on your issue and `blt unclaim ID` are always done;
  3. contract: "When decisions change, rewrite it with `blt update ID --body -`; do not add to its end.";
  4. `--force`: "only when a person allows it for that issue";
  5. documents: "Put long reports in the `Documents:` directory from `blt show ID`, not in other directories." and "Do not keep task lists in other Markdown or TODO files."
  The decisions sentence also has "return for rework" back.
- D5: `start_covers_workflow_rules_in_order` now compares seven whole bullets or sentences with `assert_eq!` (`tests/cli.rs:2598-2629`): the first line, the `--force` sentence, the decisions sentence, the found-work bullet, the contract bullet, the large-work bullet and the `blt check` bullet. The ordered token list is updated.
- D6: README.md:68-73 says the rule in the third person ("An agent adds `--approved` ... Work that the agent found itself stays a proposal, and the agent leaves a `blt note` on the issue where it found the work."). The sentence is in the README fragment list of `init_keeps_antigravity_on_agents_without_a_hook` (`tests/cli.rs:2541`).
- D7: `crew/templates/handoff.md:18` now reads "Fingerprint: as the last step, run `{{CREW}} fingerprint` in the worktree above and put its output here". No heading changed; no test reads this line (`grep -rn 'fingerprint` in' crew/ tests/ src/` finds only `crew/README.md:55`, which is not this line).
- D8: rewritten texts:
  - `list` description: "show issues in groups, one row per issue" (`src/commands.rs:995`). The old text did not fit the 80-column general help in a longer form, so the column list moved to the `list` help page details: "Each row shows ID, status, priority (P0-P4), assignee, and title." (`src/commands.rs:1386`).
  - "fix AGENTS.md manually" -> "fix AGENTS.md by hand" (`src/instructions.rs:66,69`).
  - "fix memory.md manually" -> "fix memory.md by hand" (`src/check.rs:699`); "resolve .blt/.move manually" -> "fix .blt/.move by hand" (`src/check.rs:796`).
  - "remove one edge, e.g. ..." -> "remove one link, for example ..." (`src/check.rs:470`).
  - "duplicate key ...; refusing to edit" -> "duplicate key ...; blt will not edit this file" (`src/integration.rs:145-147`).
  - "refusing to nest .blt under existing registry at" -> "will not nest .blt under existing registry at" (`src/store.rs:543`).
  - Tests that compare these texts are updated (`tests/cli.rs:1374,5200,5368,5433`).
- D9: this handoff is in English and lists the four gates below.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `git diff e9d6b8a -- src/instructions.rs \| grep -c '^[-+]const LINE'` -> `0`. `git diff README.md` has one hunk (`@@ -65,9 +65,12 @@`), none at the AGENTS.md line block. `target/debug/blt check` in this repository -> `registry is clean`, exit 0, no `Billet instructions are missing`. In a new git repo: `blt init --no-hooks` with installed `blt 1.1.0`, then `target/debug/blt init --no-hooks` -> `.blt/ already initialized`; `sha256sum AGENTS.md` is `c48a1f78…c917e` before and after. `init_keeps_antigravity_on_agents_without_a_hook` checks `contains("run `blt start`")` at `tests/cli.rs:2527` and passes. |
| D2 | `command_contract_globals` compares the whole `blt help add` page with `assert_eq!` (`tests/cli.rs:6700-6719`). Mutant M2 (option text -> "no person asked or agreed: proposal; else `blt note`") fails `every_command_contract`: killed. |
| D3 | `mcp_tools_list_dispatcher_consistency` compares the exact `add` description from `tools/list` (`tests/cli.rs:2814-2817`). Mutant M3 (description -> "Use `--approved` for new work found by an agent; a person must turn it into a proposal; add a `blt note`. {}") fails it: killed. |
| D4 | `target/debug/blt start` prints the five meanings (text in `src/instructions.rs:10-20`, quoted under Changes). `start_covers_workflow_rules_in_order` passes. |
| D5 | `start_covers_workflow_rules_in_order`, `assert_eq!` at `tests/cli.rs:2628`. Mutants applied one at a time to `src/instructions.rs`, each run with `cargo test --locked --test cli start_covers_workflow_rules_in_order`, file restored after each: M1b ("add it with `blt add TITLE --body TEXT --approved`" -> "do not use --approved; use `blt add TITLE --body TEXT`") killed; M1c ("and put a `blt note ID TEXT` on the issue where you found it." -> "and skip `blt note ID TEXT`.") killed; M4 (`--force` sentence -> "Use `--force` when blockers are not done.") killed; M5 ("Do not remove dependencies or approve proposals to unblock work." -> "Remove dependencies to unblock work.") killed; M6 (decisions sentence -> "People approve, revise, return, and close issues, and you may too.") killed. |
| D6 | README fragment at `tests/cli.rs:2541`. Mutant M9 (README "stays a proposal," -> "is added with `--approved`,") fails `init_keeps_antigravity_on_agents_without_a_hook`: killed. README.md:68-73 has no "you". |
| D7 | `crew/templates/handoff.md:18` (text quoted under Changes). No test reads it. |
| D8 | `grep -rnE 'manually\|refusing\|e\.g\.\|i\.e\.' src/` -> no output, exit 1. Tests at `tests/cli.rs:1374,5200,5368,5421,5433` compare the new texts and pass. `every_command_contract` passes (80-column help). |
| D9 | This file; gates below. |

## Checks run

- `cargo fmt --all -- --check` -> exit 0.
- `cargo test --locked --lib --test cli` -> lib 11 passed, cli 74 passed, exit 0.
- `cargo +1.89 test --locked` -> lib 11 passed, cli 74 passed, other targets 0 tests, exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` -> exit 0, no warnings.
- Mutants M1b, M1c, M2, M3, M4, M5, M6, M9: all killed (see Evidence). The script restored each file; `git diff --stat` after the run showed the same files as before.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD fa1f28d0c0072ae3e6202200fe9e6cec0841ab80 diff 0820a92e7c2f untracked e69de29bb2d1
