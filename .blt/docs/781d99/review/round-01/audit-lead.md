# Audit: B32, round 01 (lead)

## Verdict

changes needed. One P1 regression (the new AGENTS.md line is not seen in projects that have the old line), several P2 changes of meaning in the workflow block and in the `--approved` texts, and tests that do not protect the rules of item 3.

## Code state

crew reports: `Code: matches the handoff (HEAD e9d6b8a… diff 8922491bb706 untracked e69de29bb2d1)`. I audited the main checkout `/config/workspace/Billet` (branch `main`), as recorded in the handoff.

The work is not on its own branch in a linked worktree (`../Billet-b32`), as AGENTS.md requires (see lead-8). The same uncommitted tree on `main` also holds B34 registry and review files (`.blt/open/6433a1.md`, `.blt/docs/6433a1/review/round-0{2,3,4}/`).

## Findings

### lead-1 (P1) Projects with the old AGENTS.md line now get "instructions are missing" and a second line

- Where: `src/instructions.rs:27` (`LINE`), `present()` at `src/instructions.rs:29-32`, `problem()` at `src/instructions.rs:57-73`; README.md:498; SPEC.md:345.
- Problem: `present()` matches only the new `LINE`. Every project that ran `blt init` with an earlier version has the old line. On those projects, `blt check` reports `AGENTS.md: Billet instructions are missing`, and `blt init` adds the new line under the old one, so AGENTS.md then has two pointer lines. This repository is such a project: its own AGENTS.md has the old line. README.md:498 still says "The line never changes between versions, so there are no markers to maintain", which is no longer true. SPEC.md:345 still shows the old line. Contract item 1 puts the line in scope, but item 2 says the rules stay the same, and the README design depends on the line never changing. How to resolve this is a decision for the person (see the decision document).
- Reproduce (run by me): in `/config/workspace/Billet`, `target/debug/blt check` prints `AGENTS.md: Billet instructions are missing` / `hint: run \`blt init\` to add the instructions`. In a new git repo, `blt init --no-hooks` with the installed blt 1.1.0 (old line), then `target/debug/blt check` (same problem), then `target/debug/blt init --no-hooks`: AGENTS.md has the old line, an empty line, and the new line.
- Expected: a project with the old line is not reported as missing and does not get a second pointer line; README and SPEC say what really happens to the line between versions; a test covers an AGENTS.md that has the old line.

### lead-2 (P2) The `--approved` option help says "proposal" and lost what the flag does

- Where: `src/commands.rs:1306`, output of `blt help add`.
- Problem: the text is `person asked or agreed; proposal; use \`blt note\``. The flag creates the issue as `open`, but the text names "proposal" and does not say what the flag does (the old text: "create the issue as open instead of proposed"). It reads as if `--approved` makes a proposal. Item 2 (the meaning stays) and item 3 (the help says: if a person asked or agreed, use `--approved`; found work stays a proposal, with a `blt note` on the issue where it was found) are not met: "on the issue where it was found" is missing.
- Reproduce: `target/debug/blt help add`.
- Expected: the line says that the flag creates an open issue, that it is for work a person asked for or agreed to, and that found work stays a proposal with a `blt note` on the issue where it was found. If the line is too long for the help layout, the rule may be in the command's help page in another place, but it must be readable as sentences.

### lead-3 (P2) The MCP `add` description names the CLI flag `--approved` and `blt note`, not the MCP parameter and tool

- Where: `src/mcp.rs:105-106`.
- Problem: the MCP instructions say to use the tools instead of `blt` in a shell, but the `add` description says "Use `--approved`" and "add a `blt note`". The tool's input field is `approved` (boolean), and the note is made with the `note` tool. It also drops "on the issue where it was found" (item 3). The text is also a special case written inside `tool_list()`, apart from the other descriptions in `COMMANDS`, and it starts with a lower-case sentence "add an issue." followed by full sentences.
- Reproduce: `tools/list` over `target/debug/blt mcp`; the `add` tool has `"description":"add an issue. Use \`--approved\` when a person asked or agreed. New work found by an agent stays a proposal; add a \`blt note\`."` and `"approved":{"type":"boolean"}`.
- Expected: the description names the `approved` field and the `note` tool, says found work stays a proposal with a note on the issue where it was found, and is consistent in form with the other tool descriptions.

### lead-4 (P2) The workflow block changed the meaning of several rules

- Where: `src/instructions.rs:10-20`.
- Problem (each point compared with the text at HEAD):
  1. Found work: "then note the issue with `blt note ID TEXT`" does not say which issue. The old text and item 3 say: on the issue where it was found.
  2. Blockers: "If it has no issue, use `blt add …`, run `blt dep add ID BLOCKER`, note it …, and run `blt unclaim ID`" puts all four steps under "if it has no issue". The old rule: create the issue only if it is missing; `dep add`, the note and `unclaim` are always done. The explanation "which means ID waits for BLOCKER" (the order of the arguments) is gone.
  3. Contract: "Update it with `blt update ID --body -` when decisions change" lost "rewrite … instead of appending".
  4. `--force`: "only with a person's permission" lost "for that issue".
  5. Documents: "Put long reports in the `Documents:` directory" lost "not in other directories"; "Keep task lists out of Markdown and TODO files" lost "other" (issues are Markdown files too).
- Reproduce: `git diff src/instructions.rs`, read side by side.
- Expected: each of these rules has its old meaning in Basic English (item 2). Only item 3 changes a rule.

### lead-5 (P2) The tests do not protect the rules of item 3 or other workflow rules

- Where: `tests/cli.rs:2561-2586` (`start_covers_workflow_rules_in_order`), `tests/cli.rs:2779-2792` (MCP `add`), `tests/cli.rs:6675-6683` (`blt help add`).
- Problem: the tests check only that some words are present. These mutants of the product code survived the full `cargo test --locked --lib --test cli` (run by me in a copy in `tmp/`):
  - M1b, workflow: "use `blt add TITLE --body TEXT --approved`" → "do not use --approved; use `blt add TITLE --body TEXT`" — survived.
  - M1c, workflow: "then note the issue with `blt note ID TEXT`." → "and skip `blt note ID TEXT`." — survived.
  - M2, `--approved` help → "no person asked or agreed: proposal; else `blt note`" — survived.
  - M3, MCP `add` → "Use `--approved` for new work found by an agent; a person must turn it into a proposal; add a `blt note`." — survived.
  - M4, workflow: "Use `--force` only with a person's permission." → "Use `--force` when blockers are not done." — survived.
  - M5, workflow: "Do not remove dependencies or approve proposals to unblock work." → "Remove dependencies to unblock work." — survived.
  - M6, workflow: "People approve, revise, return, and close issues unless a person lets you do so for this issue." → "…, and you may too." — survived. The old token "for people unless a person explicitly tells you otherwise" would have killed this; the new token list dropped the condition.
- Reproduce: apply one mutant, run `cargo test --locked --lib --test cli`.
- Expected: each mutant above is killed by a test, for example by comparing whole sentences (as the test already does for the "large work" bullet) for the rule 3 bullet, the `--approved` help line, the MCP `add` description, and the bullets with `--force`, decisions and `blt check`.

### lead-6 (P3) README rule text for item 3 is not tested and speaks to "you"

- Where: README.md:68-71.
- Problem: mutant M9 (README "Work found by an agent stays a proposal." → "Work found by an agent is added with `--approved`.") survived. The README is for people, but "Add a `blt note` to the issue where you found it" speaks to the agent as "you".
- Reproduce: apply M9, run the tests.
- Expected: README states the rule for people (the agent adds a note on the issue where it found the work); a test checks the README rule text, as `readme_*` tests already do for other README fragments.

### lead-7 (P3) Handoff template lost "last"

- Where: `crew/templates/handoff.md:18`.
- Problem: old text: "run … fingerprint in the worktree above last". The new text "run `{{CREW}} fingerprint` in Worktree and put the output here" does not say to run it as the last step, after all changes; a fingerprint taken earlier does not match. Mutant M8 (text replaced by "put the output of `{{CREW}} fingerprint` here when you start") survived.
- Reproduce: read the diff; apply M8, run the tests.
- Expected: the template says to run the command as the last step; template headings stay as they are.

### lead-8 (P2) The work is done on `main`, not on its own branch in `../Billet-b32`

- Where: `git worktree list` (only `/config/workspace/Billet [main]` and `Billet-b34`); handoff `Worktree: /config/workspace/Billet`, `Branch: main`.
- Problem: AGENTS.md: "Every issue is worked on its own branch in a linked worktree next to the main checkout (`../Billet-bN`), created from the current `main`". The B32 changes are uncommitted on `main`, in the same tree as B34's registry files, so they cannot be integrated with `git rebase main` and `git merge --ff-only` as AGENTS.md says.
- Reproduce: `git worktree list`, `git status --short`.
- Expected: B32's code changes are on a branch `b32-…` in `../Billet-b32`, made from the current `main`; `main` has none of B32's code changes; the handoff names that worktree and branch.

### lead-9 (P3) Remaining texts that are not simple Basic English

- Where: `src/commands.rs` (`list` description "grouped rows: ID/status/P0-P4/assignee/title"); `src/check.rs:470` ("e.g."), `src/check.rs:699`, `src/check.rs:796`, `src/instructions.rs:66,69` ("manually"); `src/integration.rs:145` ("refusing to edit"); `src/store.rs:543` ("refusing to nest").
- Problem: item 1 covers all command help, error messages and `blt check` problems. The handoff says only "selected" messages were changed. These texts still use words that are not Basic English.
- Reproduce: `grep -rnE 'manually|refusing to|e\.g\.' src/`; `target/debug/blt help`.
- Expected: these texts are in Basic English with the same meaning; tests that compare them are updated.

### lead-10 (P3) Handoff is not in the language of the issue and does not list the MSRV gate

- Where: `.blt/docs/781d99/review/round-01/handoff.md`.
- Problem: the issue description is in English; the crew rules say crew documents are in the language of the issue description; the handoff is in Polish. The README gate `cargo +1.89 test --locked` (README.md:587) is not in "Checks run".
- Reproduce: read the handoff and README.md:583-589.
- Expected: the next handoff is in English and lists all four README gates.

## Verified claims

- Gates (run by me on the tree as handed over): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` OK; `cargo test --locked` 11 lib + 74 CLI passed; `cargo +1.89 test --locked` 11 + 74 passed.
- `start_covers_workflow_rules_in_order` is at `tests/cli.rs:2547`; it checks that `blt start`, `start --json` and the `--hook-json` payload are the same text, and the order of tokens. Mutant M1 (rule 3 bullet with `--approved` after "Found work stays a proposal") was killed by it.
- `agent_instruction_line_states_preserve_outside_bytes` is at `tests/cli.rs:2418`; it uses the new `AGENTS_LINE`. It does not cover the old line (lead-1).
- MCP `add` and `blt help add` checks exist at `tests/cli.rs:2779-2792` and `tests/cli.rs:6675-6683` (handoff said 6674-6677); they check words only (lead-5).
- Item 3, default stays `proposed`: mutant M7 (`status: Status::Open` always) killed by `lifecycle_transition_matrix`, `every_command_contract`, `crew_review_loop` and others.
- Item 1/5, `blt check` hints compared: mutant M10 (pending-move hint → "fix it") killed by `damaged_registry_by_problem_kind`.
- Item 1/5, error messages compared: mutant M11 (`cannot recover pending .blt/.move: {e}; use \`blt check\`` → `cannot recover: {e}`) killed by `read_only_registry_reads_without_lock`.
- Item 2, command names and flags: `blt help` output keeps all command names, syntax lines and flags (read by me).
- Item 2, template headings: `crew/templates/*.md` headings unchanged (only the Fingerprint line in handoff.md changed).
- Item 4: SPEC.md and TESTING.md not changed; README changed at the item 3 rule and at the quoted AGENTS.md line (the second change follows from lead-1).

## Not verified

- Whether "Basic English" is met in full for every changed string: there is no mechanical check; I read the diff and list only clear cases (lead-4, lead-9).
- The behavior of real agents with the new SessionStart text: not tested; it would need a session in a project with the installed hook.
