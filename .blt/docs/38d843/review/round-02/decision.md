# Decision: B23, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Read `core.bare` the way git does

- Change: `config_is_bare` must recognize the value of `core.bare` as git reads it for an inline comment (`bare = true # x`, `bare = true ; x`) and a quoted value (`bare = "true"`). Today these read as not bare, so a bare repository stored in `repo/.git` is taken for a main checkout `repo`, commands refuse with "no .blt registry in the main checkout …/repo", and `init` prints `Next: cd …/repo && blt init`.
- Where: `src/store.rs`, `config_is_bare`; `tests/cli.rs` (next to `linked_worktree_of_a_bare_repository_in_a_dot_git_directory_is_refused`).
- Done when: for a bare repository in `repo/.git` whose config says `bare = true # x`, and separately `bare = "true"`, `ready` in its worktree gives the bare-repository refusal and `init` does not print `Next: cd`; a test asserts both forms, and the worktree is unchanged.

### D2 (P3) Test a `commondir` that points to a missing directory

- Change: add a test where the worktree's git directory exists and its `commondir` names a directory that does not exist (for example an absolute path that does not exist); `ready` and `init` refuse with the missing-git-directory message and the worktree, including its `.blt` copy, is byte-identical.
- Where: `tests/cli.rs` (`linked_worktree_with_a_missing_git_directory_is_refused` or next to it).
- Done when: the mutant replacing `return Ok(Some(Linked::Missing(common)));` in `linked_worktree` with `return Ok(None);` fails the suite (check it in a copy built from scratch).

### D3 Remove the comments added by B23

- Change: remove every comment B23 adds to the code (the `///` doc comments in `src/store.rs` and `src/commands.rs` and the `//` comment about document paths in `src/commands.rs`). Express what they said through names and tests. Billet code has no comments except for a real external constraint, as decided for this project.
- Where: `src/store.rs`, `src/commands.rs`.
- Done when: `git diff main -- src/ | grep -E '^\+\s*//'` prints nothing, and the gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff fingerprint computed in the main checkout | Not a change for you: the installed crew still predates B21, so the fingerprint does not cover the worktree. The lead records the worktree's fingerprint directly. Hand over round 03 with `blt-crew dev B23` as before. |

## Decided by the person

- No comments in Billet code, the same rule as in AnomalyProtocol: a comment only for a real external constraint, never to narrate the code (→ D3).

## Sources

- `.blt/docs/38d843/review/round-02/audit-lead.md` — lead-1 → D1, lead-2 → D2, the point for the person under "Not verified" → D3. D1–D5 from round 01 checked and done.
