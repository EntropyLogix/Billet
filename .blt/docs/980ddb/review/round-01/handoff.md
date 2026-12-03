# Handoff: B75, round 01

## Summary

Reviewed the section `## The loop` of `loop/README.md` (what `blt-loop flow` prints) against the AGENTS.md text rule and the role texts after B74. Fixed one wrong fact (step 4), made steps 3, 5 and 6 clearer, and wrote the `blt-loop status` paragraph again in short sentences with normal line length.

## Changes

- `loop/README.md`, step 3: "(the lead, interactive)" is now "(the lead, with the person)". Basic English; same meaning.
- `loop/README.md`, step 4: "the developer reads only `decision.md`" was wrong. `loop/roles/dev.md:3-4` says the developer implements from `blt show ID` and in rework also reads `decision.md`. Now: "the developer reads the contract and `decision.md`, not the audit reports".
- `loop/README.md`, step 5: the result now says who does it: "the closer commits the code and merges it into `main`; then `blt-loop close ID --finish` deletes the issue's branch, ...". "removes the branch" is now "deletes" (the code runs `git branch -d`, `loop/bin/loop:1696`).
- `loop/README.md`, step 6: "other documents leave the working tree, an archivist note is added" is now active: "it removes the other documents from the working tree (Git keeps them) and adds an archivist note; no commit". Matches `loop/roles/archivist.md` ("Git keeps the old documents", "Finish ... removes the other files ... adds the archivist note, and makes no commit").
- `loop/README.md`, status paragraph: one 300-character line split into short sentences and lines of at most 73 characters. Same facts, checked against `loop/bin/loop:2645-2662` (archived: `Read:` summary; closed and not archived: `Uncommitted:`) and `loop/bin/loop:250-256` (`Next:` is `close ID --finish`, or the running closer session text). "each whole verdict" is now "each full verdict"; "the same `Next:` line" is now "this `Next:` line" (one meaning: the line of `blt-loop status`).
- Checked and kept: steps 0a-0d, 1, 2, 7, 8, the `all` row, the start-command paragraph and the session paragraph. Their facts match `loop/roles/supervisor.md:24-27` (contract audit for large or risky work), `loop/roles/lead.md` (step 6 runs `blt rework`), `loop/roles/archive-audit.md` (no file, `archive-auditor` note) and `loop/bin/loop:2280` (`Archive issue documents` commit). Many of these strings are pinned by `tests/cli.rs:7783-7795`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Review the section against the AGENTS.md rule (Basic English, few tokens, clear, one meaning) | Changes above; `git diff main -- loop/README.md` shows only the section `## The loop` changed |
| Review it against the role texts after B74 | Step 4 fixed from `loop/roles/dev.md:3-4`; steps 5 and 6 from `loop/roles/closer.md`, `loop/roles/archivist.md`, `loop/bin/loop:1663-1720`; other rows checked, see Changes |
| `blt-loop flow` prints the new section | `tests/cli.rs:7780-7781` (`loop_review_loop`): flow output equals the section; passes in `cargo test` |
| Pinned flow strings still present, no `worktree`/`release` words | `tests/cli.rs:7782-7812` (`loop_review_loop`); passes |
| Every `blt-loop ...` code span is a usage form | `tests/cli.rs:15464` (`loop_shows_people_only_the_usage_forms`); passes |

## Contract notes

No `Contract notes:` line in the header.

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy --all-targets -q -- -D warnings`: exit 0
- `cargo test -q`: exit 0; 11 + 197 tests passed, 0 failed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b75
Branch: b75-review-the-loop-readme-text-that-blt-loop-flow-prints
Fingerprint: HEAD 80d932a7c7477867060c73c0e3fdd0f028020a76 diff e3f97eeb068d untracked e69de29bb2d1
