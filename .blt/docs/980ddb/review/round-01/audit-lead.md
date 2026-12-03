# Audit: B75, round 01 (lead)

## Verdict

changes needed: 1 finding (P3).

## Code state

`Code:` line from `blt-loop audit B75`: matches the handoff (HEAD 80d932a, diff e3f97eeb068d, untracked e69de29bb2d1). `git status --porcelain` in the worktree: only `loop/README.md` changed. `git diff --stat main`: 1 file, only the section `## The loop` (README lines 17-54).

## Findings

### lead-1 (P3) Status paragraph says the closer session commits the files; blt-loop does

- Where: `loop/README.md:46-47` ("when a closer session is running, it says that this session commits them when it ends").
- Problem: the text says the session commits the files. The code says blt-loop commits them when the session ends: `loop/bin/loop:1467` (`pending_text`: `none: blt-loop commits the files of ID when this session ends`), used for `Next:` at `loop/bin/loop:252-253`, and `loop/bin/loop:1701` (`Commit: blt-loop commits the files of ID when this session ends`). "this session" also has two possible meanings in a paragraph about `blt-loop status` (the session that runs status, or the closer session). This breaks "one meaning" of the AGENTS.md text rule, which is the contract.
- Reproduce: read `loop/README.md:45-47` and `loop/bin/loop:250-256,1466-1468`.
- Expected: the sentence names blt-loop as the one that commits, and the closer session as the session whose end it waits for, for example that `Next:` says blt-loop commits them when the closer session ends. No word `worktree` or `registry` in the section (`tests/cli.rs:7803-7813`).

## Verified claims

- Step 3 "(the lead, with the person)": Basic English, same meaning. Read the diff.
- Step 4 fact fix: `loop/roles/dev.md:3-4` says the developer works from `blt show ID` and in rework also reads the decision; `loop/bin/loop:898-899,969` puts only the decision under the developer's `Read:`. The new text is right; the old "reads only `decision.md`" was wrong.
- Step 5: `loop/roles/closer-branch.md:5-20` (commit, rebase, merge) and `loop/roles/closer-main.md:6-12` (commit; code already on main) match "the closer commits the code and merges it into `main`". `loop/bin/loop:1694-1697` runs `git branch -d` ("deletes"). Also removes the worktree (`loop/bin/loop:1690-1692`), but the section may not say `worktree` (`tests/cli.rs:7803-7813`), so not a finding.
- Step 6: matches `loop/roles/archivist.md:3-5,36-37` (Git keeps the old documents; Finish removes other files, adds the note, no commit).
- Status paragraph facts other than lead-1: `loop/bin/loop:2647-2662` (archived: `Read:` summary; closed and not archived: `Uncommitted:`), `loop/bin/loop:250-256` (`Next:` is `close ID --finish` with no closer session). Line length: longest line of `loop/README.md:42-54` is 73 characters (awk).
- `blt-loop flow` prints the section: `./loop/bin/loop flow` diffed with the section from the README: same text, without the heading; `tests/cli.rs:7780-7781` asserts this.
- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --all-targets -q -- -D warnings` exit 0; `cargo test -q` exit 0 (11 + 197 passed, 0 failed). This covers `loop_review_loop` (`tests/cli.rs:7780-7813`) and `loop_shows_people_only_the_usage_forms`.
- Mutants: none. All points are text in a document; the evidence is reading against code and the existing tests.
- Contract notes: the header has no `Contract notes:` line; nothing to check.

## Not verified

- No probe ran `blt-loop status` on a closed issue with a running closer session; lead-1 is from reading the code at the lines above. A run of status in that state would show the `Next:` text.
