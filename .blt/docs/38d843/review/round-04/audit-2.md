# Audit: B23, round 04 (2)

## Verdict

changes needed

## Code state

The crew header reported a fingerprint mismatch before this audit.

```text
handoff: HEAD a1485d409f6585f88e00661b825b24ec3454cfa1 diff e69de29bb2d1 untracked e69de29bb2d1
now:     HEAD 575263d48ba0d1085bb15ada5d272c81790498ac diff 0a72bebdf545 untracked e69de29bb2d1
```

The current checkout is `main`, while the implementation under review is in `/config/workspace/Billet-b23`. I audited that worktree after recording the warning. Its working tree was clean, `main` was an ancestor of `HEAD`, and `git merge-tree $(git merge-base main HEAD) main HEAD` exited 0.

## Findings

### 2-1 (P2) A valid commented `[core]` section header misclassifies a bare repository

- Where: `src/store.rs:195-196`.
- Problem: `config_is_bare` requires the section line to equal exactly `[core]`. Git accepts comments after section headers, so `[core] # trailing` is a valid header and the following `bare = true` is still `core.bare`. Billet leaves `core` false, classifies the worktree as unlocated, and emits the generic “main checkout cannot be located” refusal instead of naming the bare repository.
- Reproduce: Create a non-bare repository with a committed `.blt`, clone it with `git clone --bare`, change the bare repository's `config` section header from `[core]` to `[core] # trailing`, add a worktree with `git -C BARE worktree add WT`, and run `blt ready` in `WT`.
- Expected: The command refuses as a bare-repository worktree and names the bare repository path, as the contract requires and as the existing `linked_worktree_of_a_bare_repository_is_refused` test asserts.

## Verified claims

- Baseline gates passed in `/config/workspace/Billet-b23`. `cargo fmt --all -- --check` passed, `cargo clippy --locked --all-targets -- -D warnings` passed, and `cargo test --locked --lib --test cli` passed with 11 unit tests and 55 CLI tests.
- D1 is present. `git diff main -- src tests | rg '^\\+\\s*//'` produced no output. The renamed test and helper are at `tests/cli.rs:331` and `tests/cli.rs:377`.
- D2 is present. `git merge-base --is-ancestor main HEAD` exited 0 and `git merge-tree $(git merge-base main HEAD) main HEAD` exited 0.
- A mutant bypassing linked-worktree discovery failed `linked_worktree_uses_the_main_checkouts_registry` at `tests/cli.rs:426`.
- A mutant ignoring the relative path from the worktree root failed `linked_worktree_finds_a_nested_registry_at_the_same_path` with the required main-checkout refusal.
- A mutant disabling registry redirection failed `linked_worktree_uses_the_main_checkouts_registry` at `tests/cli.rs:449`.
- A mutant falling back to the branch copy when the main registry was absent failed `linked_worktree_refuses_without_a_main_registry` because `ready` unexpectedly succeeded.
- A mutant disabling bare-repository detection failed `linked_worktree_of_a_bare_repository_is_refused` with an unlocated-worktree message.
- A mutant removing the `init` refusal failed `init_in_a_linked_worktree_refuses_without_changes` because `init` unexpectedly succeeded.
- A mutant treating a missing linked-worktree git directory as a plain checkout failed `linked_worktree_with_a_missing_git_directory_is_refused` because `ready` unexpectedly succeeded.
- The unchanged plain-checkout probe passed. `git init -q` followed by `blt init --no-hooks` exited 0 and printed `initialized .blt/`.
- The plain-checkout mutant was rejected by the same probe with the linked-worktree refusal, so that behavior is protected by the probe even though the existing suite does not exercise a real `.git` directory.
- `README.md` and `SPEC.md` describe main-checkout discovery, refusal cases, `init` behavior, and the `Registry:` output. The linked-worktree test at `tests/cli.rs:414` covers CLI writes, MCP reads and writes, subdirectory discovery, visible redirection, and preservation of the branch copy.

## Not verified

No additional unverified contract points.
