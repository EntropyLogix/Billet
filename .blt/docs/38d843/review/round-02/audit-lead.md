# Audit: B23, round 02 (lead)

## Verdict

changes needed — D1–D5 from round 01 done; two P3 findings and one point for the person.

## Code state

The installed crew's `Code:` line says "matches the handoff", but that comparison proves nothing: the handoff fingerprint (`HEAD e17d887… diff e69de29bb2d1 untracked e69de29bb2d1`) is the empty-diff hash computed in the main checkout, while the code is uncommitted in `/config/workspace/Billet-b23` (the crew limitation B21 fixes). I audited the worktree as it was: `blt-crew fingerprint` run in `/config/workspace/Billet-b23` at the start and again at the end of the audit gave `HEAD e17d887043eba2bdb196cc7477d652f197679d90 diff aceab5bc3baf untracked e69de29bb2d1`; changed files README.md, SPEC.md, src/commands.rs, src/store.rs, tests/cli.rs.

## Findings

### lead-1 (P3) `core.bare` with an inline comment or a quoted value is not recognized

- Where: `src/store.rs`, `config_is_bare`.
- Problem: the parser compares the whole text after `=` with `true|yes|on|1`, so `bare = true # x`, `bare = true ; x` and `bare = "true"` read as not bare, although git reads all three as `true`. A bare repository stored in `repo/.git` is then taken for a main checkout `repo`: commands refuse with "no .blt registry in the main checkout …/repo", and `init` prints `Next: cd …/repo && blt init` — the advice D4 removed for the plain form, and following it would create a registry in a directory that is not a checkout.
- Reproduce: `git clone --bare main repo2/.git`; edit `repo2/.git/config` to `bare = true # bare`; `git config --file repo2/.git/config core.bare` → `true`; `git -C repo2/.git worktree add ../../rwt2`; in `rwt2`: `blt ready` → `blt: no .blt registry in the main checkout …/repo2 …`; `blt init --no-hooks` → `Next: cd …/repo2 && blt init`. Same for `; bare` and `"true"`.
- Expected: `core.bare` is read as git reads it for these forms (inline `#`/`;` comments, quoted values); a worktree of such a bare repository gets the bare-repository refusal and `init` does not print `Next: cd …`. A test covers at least an inline comment and a quoted value.

### lead-2 (P3) A `commondir` pointing to a missing directory is not covered by a test

- Where: `src/store.rs`, `linked_worktree` (`if !common.is_dir() { return Ok(Some(Linked::Missing(common))); }`); `tests/cli.rs`.
- Problem: the branch refuses a worktree whose `commondir` resolves to a missing directory, but the mutant that turns it into a plain checkout (`return Ok(None);`) passes the whole suite. Under that mutant blt walks up from the worktree and uses the branch's copy of `.blt` — exactly what the contract forbids.
- Reproduce: in a copy of the worktree (fresh build, no copied `target`) replace that `return Ok(Some(Linked::Missing(common)));` with `return Ok(None);` → `cargo test --locked --test cli` all pass.
- Expected: a test where the worktree's git directory exists and its `commondir` names a missing directory (for example an absolute path that does not exist) asserts the refusal for `ready` and `init` and an unchanged worktree including its `.blt` copy; the mutant above fails it.

## Verified claims

- Gates in `/config/workspace/Billet-b23`: `cargo test --locked` → 11 + 53 passed; `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -- -D warnings` → no warnings.
- D1: probe in a scratch repo with the worktree binary: normal redirect from `wt/sub` writes to `main/.blt` with the `Registry:` line in `show`; after `mv main main2`, `blt add y --approved` in `wt` → exit 1 with the missing-git-directory message, `init --no-hooks` → refusal with `Next: run `blt init` in the repository's main checkout`, and `main2/.blt/open` unchanged. Mutants D1a (missing gitdir → plain checkout) and D1b (gitdir under `worktrees/` without `commondir` → plain checkout) killed by `linked_worktree_with_a_missing_git_directory_is_refused`. D1c → lead-2.
- D2: probe `git init --separate-git-dir gd sep` + `git worktree add ../sepwt`: `ready` → "cannot be located from its git directory …/gd", no "bare"; `init` → generic `Next:`. Mutant `Unlocated` → `Bare` killed by `linked_worktree_without_a_locatable_main_checkout_is_refused`.
- D3: mutant "no root prefix" on the first `output.push_str(&root);` (src/commands.rs:1980) killed by `linked_worktree_uses_the_main_checkouts_registry`.
- D4: probe `git clone --bare main repo/.git` + worktree: `ready` → bare-repository refusal; `init` → `Next: run `blt init` in a non-bare clone`, no `Next: cd`. Mutant `config_is_bare` → `false` killed by both bare-repository tests.
- D5: probe `blt start --json` in a linked worktree → keys `registry`, `workflow`; SPEC.md:26-33 matches.
- Contract mutants: no redirect from a worktree (K1), `init` not refused (K2), no `Registry:` line (K3), relative path ignored (K4) — all killed (K1 by 7 tests, K2 by 5, K3 by `linked_worktree_uses_the_main_checkouts_registry`, K4 by `linked_worktree_finds_a_nested_registry_at_the_same_path`).
- MCP from a linked worktree: `tools/call add` in `wt` → `B2`, `isError: false`, issue written to `main/.blt/open`.

## Not verified

- Point for the person, not a defect against a written rule: the change adds 31 comment lines (mostly `///` doc comments) to `src/store.rs` and `src/commands.rs`, while the existing `src/` code has essentially none (one comment in `src/ident.rs`). No Billet guideline covers comments, so whether to keep them is the person's decision.
