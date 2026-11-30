# Audit: B29, round 04 (lead)

## Verdict

no findings

## Code state

`blt-crew audit B29` printed `Code: matches the handoff (HEAD 4dc21716f6aedaf6a9aebb08ab46d3f9281da5b0 diff fae215a9abed untracked e69de29bb2d1)`.
The code was read in `/config/workspace/Billet-b29` (branch
`b29-readme-structure`). The branch has no commits of its own: `git log`
shows HEAD = `main` = `4dc2171`, and the work is uncommitted (`git status
--short`: `README.md`, `crew/README.md`, `tests/cli.rs` modified).

## Findings

None.

## Verified claims

Previous decision (round 03, D1), each "Done when" item checked myself in
the worktree:

- Base on main: `git merge-base --is-ancestor main HEAD` exit 0;
  `git diff main --stat` touches only `README.md`, `crew/README.md`,
  `tests/cli.rs`.
- Heading order: `grep -n '^#' README.md` gives `## Install` (12),
  `## Quick start` (37), `## Everyday workflow` (55), `## Reference` (76),
  `### Installation details` (81), `### Shell completion` (116), then the
  other reference sections, `## Development` (523), `## License` (534).
  `## Install` is lines 12-36, 25 lines; it ends with the single pointer
  sentence to `#installation-details` and `#shell-completion` and holds no
  completion commands.
- Shell completion text: `git diff main -- README.md` shows only the
  heading level changed (`## Shell completion` to `### Shell completion`);
  the body is unchanged.
- Counts: `grep -c 'status ID ROUND' README.md` 0;
  `grep -c 'status ID ROUND' crew/README.md` 1 (in "The loop");
  `grep -c 'unrecognized verdict' crew/README.md` 1 (in "Role details");
  `grep -c 'blt completion bash|zsh|fish|powershell' README.md` 2 (lines
  118 and 256).
- "Optional: blt-crew" in `README.md` has no `status` description (read
  lines 489-499).
- `crew/README.md`: main's `status` paragraph is split as decided: the
  person-facing part in "The loop", the finished-verdict rule, refusals'
  `Next:`, rerunning the lead and `--extra N` in "Role details". The final
  language paragraph is byte-identical to main's B28 wording (`git diff main
  -- crew/README.md` shows it removed and re-added unchanged), as the note on
  B29 requires.
- Claims in the new text match the tool: `crew/bin/crew status B29` lists
  each round's handoff, report and decision with verdict and counts by
  priority and ends with `Next:`; `crew/bin/crew status B29 03` shows the
  paths, the whole verdicts and the titles of findings and changes;
  `crew/bin/crew` lines 230-234 map `changes needed`, `accepted`,
  `no findings`, empty or template text to in progress, anything else to
  `unrecognized verdict`.
- Flow: `crew/bin/crew flow` output equals the body of "## The loop" in
  `crew/README.md` (diff of both, trailing blank lines trimmed: equal); it
  contains `status ID ROUND` once and none of worktree, registry,
  install.sh, Requirements:, bin/crew, templates/, roles/.
- Tests: `tests/cli.rs` diff against main has only the three expected
  hunks (`### Command reference` split, `crew_review_loop` flow rules and
  internals words, `readme_documents_shell_completion` reading to the next
  `\n## ` or `\n### `); main's other test changes are untouched.
- Links: a script resolving every local link and anchor outside code fences
  in `README.md` and `crew/README.md` (SPEC.md, `#installation-details`,
  `#shell-completion`, `crew/`, `crew/README.md#the-loop`,
  `crew/README.md#worktrees`, LICENSE, `licenses/THIRD-PARTY.md`,
  `#the-loop` twice): 0 broken. No other file in the repository links to a
  README anchor (`grep -rn 'README.md'` outside `target`, `.git`, `.blt`).
- Gates, run in the worktree: `cargo fmt --check` exit 0;
  `cargo clippy --all-targets --locked -- -D warnings` exit 0;
  `cargo test --locked` exit 0 (11 + 0 + 56 + 0 passed);
  `cargo +1.89 test --locked` exit 0 (11 + 0 + 56 + 0 passed).

Mutants, run with `cargo test --locked --test cli` in a copy of the
worktree in a temporary directory (copy deleted afterwards; each file
restored and compared with `cmp` between mutants):

- M1, contract 2 (one source; handoff claim): `### Shell completion`
  renamed to `### Completion`: killed (`readme_documents_shell_completion`).
- M2, contract 2: the `install.sh` paragraph of "Shell completion" deleted:
  killed (`readme_documents_shell_completion`).
- M3, contract 4: `### Command reference` renamed to `### Commands`: killed
  (`every_command_contract`).
- M4, contract 4: `blt completion bash|zsh|fish|powershell` deleted from
  "Command reference": killed (`every_command_contract`).
- M5, contract 3: an internals sentence ("Run it in the issue's worktree.")
  appended to "The loop": killed (`crew_review_loop`).
- M6, contract 3: "Start each role in a new session for each round …"
  deleted: killed (`crew_review_loop`).
- M8, contract 3: the `on && /^## / { exit }` stop removed from the `flow`
  awk in `crew/bin/crew` (flow prints all later sections): killed
  (`crew_review_loop`).
- M10, contract 3 (who closes): "The person closes an issue after the
  lead's decision." changed to "The lead closes the issue after its
  decision.": killed (`crew_review_loop`).
- M7, contract 3: the `blt-crew status ID ROUND` sentence deleted from "The
  loop": survived. Not a finding: the person decided in round 02 (lead-3)
  that the `flow` test stays as it is, and round-03 D1 asked for the
  sentence, not for a test.
- M9, contract 1: `## Quick start` moved after the reference sections:
  survived. Not a finding: the person decided in round 01 that README
  structure gets no tests; the order was checked by reading (above).

Contract 5 (the person reviewed the outline) was settled in round 01 and is
not affected by this round. `blt tree B29` shows no subtasks.

## Not verified

None.
