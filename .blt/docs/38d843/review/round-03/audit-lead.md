# Audit: B23, round 03 (lead)

## Verdict

changes needed — D1–D3 from round 02 done in `src/`; one P3: comments added in `tests/cli.rs`.

## Code state

The installed crew's `Code:` line says CHANGED because it computes the fingerprint in the main checkout (crew before B21). `blt-crew fingerprint` run in `/config/workspace/Billet-b23` at the start and at the end of the audit: `HEAD e17d887043eba2bdb196cc7477d652f197679d90 diff 5c51ef8b2169 untracked e69de29bb2d1` — matches the handoff. The code is uncommitted on branch `b23-worktree-registry` (base `e17d887`); `git merge-tree` of that state with the current `main` (`9be67d3`) has no conflicts.

## Findings

### lead-1 (P3) Comments added in `tests/cli.rs`

- Where: `tests/cli.rs` — the comment lines in the new worktree tests ("A submodule's `.git` file: its git directory exists and has no `commondir` …", the `///` lines above the helper that builds `d/main` and `d/wt`, "The main checkout itself is a plain checkout …", "The main checkout's own `.git` file has no `commondir` …").
- Problem: `AGENTS.md` says "No comments in code, except for an external constraint the code cannot express"; tests are code, and `tests/cli.rs` on `main` has no comments. Round 02's D3 named only `src/`, but the rule covers the whole change.
- Reproduce: `git -C /config/workspace/Billet-b23 diff -- tests | grep -E '^\+\s*//'` → 6 lines.
- Expected: no comments added anywhere in the change; what they said is carried by test and helper names.

## Verified claims

- Gates in `/config/workspace/Billet-b23`: `cargo test --locked` → 11 + 54 passed; `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -- -D warnings` → no warnings.
- D1: probes with the worktree binary, a bare repository in `r/.git` and its worktree, for each `core.bare` value compared with `git config --type=bool core.bare`: `true # x`, `true;x`, `"true"`, `TRUE`, `yes` → git `true`, blt gives the bare-repository refusal; `false # true`, `"false"` → git `false`, blt treats `r` as a checkout without a registry. Only the partly quoted `"tr"ue` (git `true`) is not read as bare; that form is outside D1 and needs no change. Mutants in a fresh copy: no comment stripping, `;` not a comment, no quote stripping — all killed by `linked_worktree_of_a_bare_repository_in_a_dot_git_directory_is_refused`.
- D2: mutant `return Ok(Some(Linked::Missing(common)));` → `return Ok(None);` killed by `linked_worktree_with_a_missing_commondir_target_is_refused`.
- D3: `git diff -- src | grep -E '^\+\s*//'` → none.
- Contract: mutant "no redirect from a linked worktree" killed by 8 tests (fresh copy, baseline passes).

## Not verified

- Nothing.
