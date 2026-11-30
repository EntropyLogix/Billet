# Audit: B29, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-crew audit B29` and `blt-crew status B29` report `Code: matches the
handoff` (HEAD `85142e9`, diff `374016b5aa76`, untracked `e69de29bb2d1`).
The code was read in the recorded worktree `/config/workspace/Billet-b29`
(branch `b29-readme-structure`); `git status --short` there shows only
` M README.md`, ` M crew/README.md`, ` M tests/cli.rs`.

`main` has moved since the branch base: `git log --oneline 85142e9..main`
prints `b2909a0 Add shell completion for blt` and `5051f91 Show review results
by round in blt-crew status`. Both change `README.md`, `crew/README.md` and
`tests/cli.rs` (lead-1).

## Findings

### lead-1 (P2) The branch does not integrate with current main; main's new README text is not in the new structure

- Where: `README.md`, `crew/README.md`, `tests/cli.rs` against `main`
  (`b2909a0`, `5051f91`).
- Problem: AGENTS.md requires integration with `git rebase main` and
  `git merge --ff-only`, and the contract (points 1-4) must hold for what
  reaches `main`. The round was built on `85142e9`; since then `main` added:
  - `README.md` `## Shell completion` (main `README.md:67-100`), placed
    between `## Install` and `## Quick start`, and the line
    `blt completion bash|zsh|fish|powershell` in "Command reference";
  - `README.md` "Optional: blt-crew": a new `status` description and
    `/blt-crew status ID ROUND`;
  - `crew/README.md` "The loop": a rewritten `status` paragraph (findings by
    priority, the three recognized verdicts, "unrecognized verdict",
    `/blt-crew status ID ROUND`);
  - `tests/cli.rs`: `readme_documents_shell_completion` reads the text
    between `\n## Shell completion\n` and the next `\n## `, and
    `crew_review_loop` changes.
  None of this is in the branch. Rebased as is, the result either conflicts
  or, resolved naively, puts a 34-line `## Shell completion` between Install
  and Quick start (contract 1: Install, Quick start, Everyday workflow in
  that order, each about a screen) and repeats crew's `status` description in
  `README.md` (contract 2, round-01 D3: "Optional: blt-crew" keeps no
  `status` description).
- Reproduce: in a clone of the main checkout, check out `85142e9`, apply
  `git diff HEAD -- README.md crew/README.md tests/cli.rs` from the worktree,
  commit, and run `git rebase main`: it stops with `UU README.md` and
  `UU crew/README.md` (`tests/cli.rs` merges cleanly).
- Expected: the branch is rebased onto current `main`; main's shell
  completion and `status ROUND` text sit in the new structure with one
  source per fact; the gates and the full suite pass on the rebased branch.

## Verified claims

- Round-02 D1 (handoff D1): `grep -c 'agents:blt-crew' crew/README.md` prints
  `1` (line 23, "The loop"). `crew/README.md:90-92` ends "as shown in
  [The loop](#the-loop)"; my link checker (relative paths and heading
  anchors, code fences skipped) resolves it. "The loop" still holds the
  sentence `tests/cli.rs` requires ("In Antigravity (`agy`), start a role
  with `/blt-crew dev ID`."). `crew/bin/crew flow` output equals the body of
  "The loop" extracted with `awk` (`diff`: only the heading line, which
  `flow` drops by design, `crew/bin/crew:181`). Headings stay at lines 10, 35,
  65, 94, 113, as in round 02.
- Round-02 D2: `grep -n -i 'git bash' README.md` prints nothing;
  `crew/README.md:68-69`, in "Install" right after the requirements, is the
  only match.
- Round-02 D3: `README.md:71-73`, the last paragraph of "Everyday workflow",
  before `## Reference` (75). Outside "Command reference" (217-218) each form
  appears once. Probe with `target/debug/blt` in a fresh `git init`
  directory: after two `remember` calls, `blt recall` printed `build.cmd` and
  `lint` (topic names), `blt recall build.cmd` printed the text; the sentence
  is accurate. "Everyday workflow" is 21 lines (54-74).
- Round-02 D4: the handoff has `Worktree:` and `Branch:` lines and the
  fingerprint matches (`Code:` line). Gates run by me in
  `/config/workspace/Billet-b29`: `cargo fmt --all -- --check` exit 0;
  `cargo clippy --locked --all-targets -- -D warnings` exit 0;
  `cargo test --locked` exit 0 (11, 0, 47, 0 passed); `cargo +1.89 test
  --locked` exit 0 (same counts); `git diff --check` no output. Counts match
  the handoff.
- Contract 1: Quick start extracted from `README.md` and run with `sh -e` in a
  fresh `git init` directory with the worktree's `blt`: exit 0.
- Contract 4: links in `README.md` (7 local) and `crew/README.md` (2) all
  resolve.
- Mutants in a copy of the worktree (separate target directory),
  `cargo test --locked --test cli`:
  - M1, `## Quick start` moved before `## Install`: survived; covered by the
    person's round-01 decision (no README structure tests).
  - M2, the Windows note copied back into `README.md` "Installation details":
    survived; same decision.
  - M3a, "Start each role in a new session … for the round." deleted: killed
    (`crew_review_loop`).
  - M3g, the Windows sentence appended to "The loop": survived; covered by
    the person's round-02 decision on lead-3 (the `flow` test stays).
  - M4a, `blt recall [TOPIC] [--json]` deleted from "Command reference":
    killed (`every_command_contract`).
  - M4b, D3 prose changed to the unreal form `blt recall --topic T`:
    survived; covered by the person's round-01 decision (no tests for command
    forms in prose).
  - M4c, the new anchor in crew "Install" changed to `#the-lop`: survived;
    same decision (no link tests); links checked by this audit.
- Subtasks: `blt tree B29` lists none.

## Not verified

- That "The loop" is byte-identical to its round-02 state: round 02 is not a
  commit. Heading lines and the quoted sentences match the round-02 audit;
  confirming it fully would need the round-02 working tree.
- How `tests/cli.rs` on `main` behaves after the rebase: the probe showed it
  merges without conflict, but the suite was not run on a rebased tree.
