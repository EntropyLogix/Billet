# Handoff: B29, round 04

## Summary

Round 04 implements decision D1 of round 03: the branch `b29-readme-structure`
in `/config/workspace/Billet-b29` now sits on current `main` (`4dc2171`), and
main's new text (shell completion, `status ID ROUND`, the finished-verdict
rules, B28's language sentence) is fitted into the new structure. The work
stays uncommitted, as before.

## Changes

- Rebase: the round-03 working-tree diff was saved as a patch outside the
  repository, the branch was moved with `git reset --hard main` (it had no
  commits of its own), and the patch was reapplied with `git apply --3way`.
  No `git stash` was used. `tests/cli.rs` applied cleanly; `README.md` and
  `crew/README.md` conflicted and were resolved by hand.
- `README.md`: main's `## Shell completion` is now `### Shell completion`
  under `## Reference`, directly after `### Installation details`, text
  unchanged. `## Install` only extends its last sentence: "To build from
  source, see [Installation details](#installation-details); to set up tab
  completion, see [Shell completion](#shell-completion)." Main's
  `blt completion bash|zsh|fish|powershell` line in "Command reference" is
  kept once. Main's old `## Optional: blt-crew` block (with its `status`
  sentences) was dropped in favour of the branch's short
  `### Optional: blt-crew`, which has no `status` description.
- `crew/README.md` "The loop": the `status` paragraph now says
  `blt-crew status ID` shows every round, the developer handoff, and each
  audit report and the decision with its verdict and the number of findings
  or changes by priority, and ends with `Next:`; a new sentence says
  `blt-crew status ID ROUND` shows one round in full (document paths, each
  whole verdict, titles of findings and changes). The rest of "The loop" is
  unchanged.
- `crew/README.md` "Role details": the sentence about finished reports is
  replaced by main's rule (finished once `## Verdict` starts with
  `changes needed`, `accepted`, or `no findings`; in progress until filled
  in; any other text is an unrecognized verdict). The language sentence at
  the end of "Role details" now has B28's wording from `4dc2171` (per the
  note on B29).
- `tests/cli.rs` `readme_documents_shell_completion`: reads from
  `\n### Shell completion\n` to the nearest `\n## ` or `\n### `; the
  fragments are unchanged. Main's other test changes are untouched.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 base on main | `git merge-base --is-ancestor main HEAD` in the worktree: exit 0; HEAD = main = `4dc2171` |
| D1 files touched | `git diff main --stat`: only `README.md`, `crew/README.md`, `tests/cli.rs` |
| D1 heading order | `grep -n '^#' README.md`: `## Install` (12), `## Quick start` (37), `## Everyday workflow` (55), `## Reference` (76), `### Installation details` (81), `### Shell completion` (116) |
| D1 Install length | lines 12-36 of `README.md`: 25 lines |
| D1 grep counts | `grep -c 'status ID ROUND' README.md` → 0; `grep -c 'status ID ROUND' crew/README.md` → 1 (The loop); `grep -c 'unrecognized verdict' crew/README.md` → 1 (Role details); `grep -c 'blt completion bash\|zsh\|fish\|powershell' README.md` → 2 |
| D1 flow | `crew_review_loop`, tests/cli.rs:6353 (`flow` equals the body of "The loop") and tests/cli.rs:6373 (no internals words) pass; a separate run of `crew/bin/crew flow` contains `status ID ROUND` and none of worktree, registry, install.sh, Requirements:, bin/crew, templates/, roles/ |
| D1 mutant | `### Shell completion` renamed to `### Completion` in a temporary edit: `cargo test --locked --test cli readme_documents_shell_completion` FAILED (panic at tests/cli.rs:8195, the section `expect`); the file was restored and `cmp` with the saved copy matched |
| D1 links | a script resolving every local link and anchor in `README.md` and `crew/README.md` (including `#shell-completion`): 0 broken |
| D1 gates | see Checks run |

## Checks run

All in `/config/workspace/Billet-b29` after the rebase and the last edit:

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets --locked -- -D warnings`: exit 0, no warnings.
- `cargo test --locked`: exit 0; 11 + 0 + 56 + 0 passed, 0 failed.
- `cargo +1.89 test --locked`: exit 0; 11 + 0 + 56 + 0 passed, 0 failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b29
Branch: b29-readme-structure
Fingerprint: HEAD 4dc21716f6aedaf6a9aebb08ab46d3f9281da5b0 diff fae215a9abed untracked e69de29bb2d1
