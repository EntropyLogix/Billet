# Audit: B23, round 05 (lead)

## Verdict

changes needed

## Code state

WARNING: CHANGED since the handoff. The handoff records HEAD
a1485d409f6585f88e00661b825b24ec3454cfa1 with the B23 implementation, while
the current root is HEAD 1b271b374eee4216e0bd0694d93458f037bccc12. The current
root has no linked-worktree implementation in `src/store.rs` and no B23
linked-worktree tests.

## Findings

### lead-1 (P1) Linked worktrees use the branch registry

- Where: `src/store.rs:128-139` (`discover_raw`)
- Problem: Discovery only walks to the nearest `.git` and returns the first
  `.blt` it sees. It does not detect a linked worktree or redirect to the main
  checkout. Every CLI and MCP read or write therefore uses the branch copy.
- Reproduce: In a temporary Git repository, initialize and commit `.blt` in
  the main checkout, add a linked worktree, and run `blt add branch --approved`
  from a nested directory of the worktree. It returned `B2` and created the
  issue under the worktree's `.blt`; the main checkout still showed only its
  original issue. Removing the main `.blt` afterward still let `blt ready` and
  `blt check` succeed from the branch copy.
- Expected: A linked worktree and its subdirectories use the main checkout's
  registry at the corresponding relative path, and never read or write the
  branch copy, including through MCP.

### lead-2 (P1) Linked-worktree refusal and `init` guard are absent

- Where: `src/commands.rs:1991-2001` (`cmd_init`) and
  `src/store.rs:128-139`
- Problem: `cmd_init` has no linked-worktree refusal. A linked worktree at its
  root accepted `blt init --no-hooks` and printed `initialized .blt/`. A linked
  worktree made from a bare repository returned the generic no-registry error
  for `ready` and successfully initialized its own `.blt`.
- Reproduce: Create a bare clone, add a worktree from it, then run
  `blt ready` followed by `blt init --no-hooks`. The observed results were
  exit 1 with `no .blt registry found; run \`blt init\` in the project root`,
  then exit 0 with `initialized .blt/`.
- Expected: Bare, unlocatable, missing, or Git-failing linked worktrees refuse
  every command with a message naming the main checkout or failure. `blt init`
  refuses without changing files and prints a `Next:` line naming the main
  checkout for usable linked worktrees.

### lead-3 (P2) Contract documentation and regression tests are missing

- Where: `README.md:3-7`, `SPEC.md:15-19`, and `tests/cli.rs`
- Problem: README and SPEC still state that each checkout sees its own files,
  omit the Git minimum and linked-worktree discovery/refusal rules, and do not
  contain the B23 acceptance contract. `tests/cli.rs` has no tests for linked
  registry redirection, bare or Git-failure refusals, `init` refusal, or plain
  checkout discovery without Git. The current full suite passes despite the
  two P1 failures.
- Reproduce: `rg -n "linked_worktree_uses|git_cannot_run|plain_checkout_discovery|bare_repository" tests/cli.rs`
  returns no B23 test names. `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, and `cargo test --all` all
  passed on the current root.
- Expected: README and SPEC describe Git-based discovery, the minimum Git
  version, main-checkout redirection, and every refusal. Tests cover all listed
  linked-worktree, refusal, `init`, nested-path, MCP, and unchanged plain
  checkout cases.

## Verified claims

- The current root passes `cargo fmt --check`.
- The current root passes `cargo clippy --all-targets -- -D warnings`.
- The current root passes `cargo test --all` with 11 unit tests, 47 CLI tests,
  and 0 doctests failing. This does not cover B23 because the B23 tests are
  absent from the current root.
- The handoff's claimed implementation was present in the separate developer
  worktree `../Billet-b23`, not in the audited root. As a supplemental mutation
  check, a temporary copy of that worktree was mutated in six ways. Changing
  relative-path redirection, bare detection, `init` refusal, Git-failure
  handling, output redirection, or plain-checkout Git avoidance was killed by
  its corresponding B23 test. The shared worktree was not modified.

## Not verified

- The handoff claims for Git plumbing, inherited `GIT_DIR`, commented bare
  configuration, missing Git metadata, and the README/SPEC changes could not
  be confirmed in the current root because those changes are absent from it.
