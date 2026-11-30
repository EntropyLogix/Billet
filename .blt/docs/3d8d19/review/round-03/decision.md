# Decision: B29, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Rebase onto current main and fit main's new text into the new structure

- Change: in `/config/workspace/Billet-b29`, move the branch's base to
  current `main` (which now has `5051f91 Show review results by round in
  blt-crew status` and `b2909a0 Add shell completion for blt`). The branch
  has no commits of its own (HEAD `85142e9` is an old `main` commit) and the
  work is uncommitted: do not commit unless the person asks (AGENTS.md), and
  do not use a bare `git stash` (the stash stack is shared). Reapply the
  round's changes on the new base and resolve `README.md` and
  `crew/README.md` as follows. The person decided the placement (see below).
  - `README.md`: main's `## Shell completion` section becomes
    `### Shell completion` under `## Reference`, directly after
    `### Installation details`, with its text unchanged. It must not stand
    between `## Install` and `## Quick start`. `## Install` gets at most one
    sentence pointing to it (for example extend "To build from source, see
    [Installation details](#installation-details)." to also name
    [Shell completion](#shell-completion)); no completion commands in the
    basics.
  - `README.md` "Command reference": keep main's line
    `blt completion bash|zsh|fish|powershell` (once).
  - `README.md` "Optional: blt-crew": drop main's `status` sentences
    ("`/blt-crew status ID` lists … findings by priority;" and
    "`/blt-crew status ID ROUND` shows …"); this section keeps no `status`
    description (round-01 D3).
  - `crew/README.md`: main's new `status` facts are stated once. The
    person-facing part goes into "The loop": `status ID` shows every round,
    the handoff, each report and the decision with its verdict and the
    number of findings or changes by priority, and ends with `Next:`;
    `/blt-crew status ID ROUND` shows one round in full (document paths, each
    whole verdict, titles of findings and changes). The internals go into
    "Role details", replacing its current sentence about finished reports: a
    report or decision counts as finished once its `## Verdict` section starts
    with `changes needed`, `accepted`, or `no findings`; until it is filled in
    it shows as in progress, and any other text shows as an unrecognized
    verdict. Keep the rest of "The loop" and of round-02 D1/D2 as they are.
  - `tests/cli.rs`: `readme_documents_shell_completion` is changed only for
    the new heading level: it reads the text from `\n### Shell completion\n`
    to the next heading (`\n## ` or `\n### `), with the same fragments.
    Main's other test changes are kept unchanged.
- Where: branch `b29-readme-structure` in `/config/workspace/Billet-b29`;
  `README.md`, `crew/README.md`, `tests/cli.rs`.
- Done when:
  - `git merge-base --is-ancestor main HEAD` in the worktree exits 0, and
    `git diff main --stat` touches only `README.md`, `crew/README.md`,
    `tests/cli.rs`.
  - `grep -n '^#' README.md` shows `## Install`, `## Quick start`,
    `## Everyday workflow`, `## Reference` in that order with
    `### Shell completion` after `### Installation details`; `## Install`
    is still under 30 lines.
  - `grep -c 'status ID ROUND' README.md` prints 0;
    `grep -c 'status ID ROUND' crew/README.md` prints 1 (in "The loop");
    `grep -c 'unrecognized verdict' crew/README.md` prints 1 (in "Role
    details"); `grep -c 'blt completion bash|zsh|fish|powershell' README.md`
    prints 2 (the section's first line and "Command reference").
  - `crew/bin/crew flow` prints exactly the body of "The loop", which
    contains `status ID ROUND` and no internals words.
  - Mutant: `### Shell completion` renamed to `### Completion` fails
    `readme_documents_shell_completion`.
  - All local links in `README.md` and `crew/README.md` resolve, including
    `#shell-completion`.
  - `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D
    warnings`, `cargo test --locked` and `cargo +1.89 test --locked` pass in
    the worktree after the rebase, and the handoff gives their counts and a
    fresh `blt-crew fingerprint` from that worktree.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutants M1, M2 (section order, the Windows note duplicated) | The person's round-01 decision: no tests for README structure. |
| Mutant M3g (a Windows sentence appended to "The loop" passes) | The person's round-02 decision on lead-3: the `flow` test stays as it is. |
| Mutants M4b, M4c (an unreal prose form, a broken anchor) | The person's round-01 decision: no tests for command forms in prose or links; links were checked by the audit. |

## Decided by the person

- lead-1: Shell completion goes under `## Reference` as
  `### Shell completion`, after "Installation details", with one pointer
  sentence in `## Install`; `status ID ROUND` is described only in
  `crew/README.md` (D1).

## Sources

- `.blt/docs/3d8d19/review/round-03/audit-lead.md` (finding lead-1, mutants
  M1, M2, M3a, M3g, M4a-M4c).
- No other auditor reports existed in round 03.
