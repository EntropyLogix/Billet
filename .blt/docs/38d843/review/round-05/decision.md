# Decision: B23, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Restore linked-worktree registry discovery with Git plumbing

- Change: Reintroduce linked-worktree detection and registry selection from the
  handoff into the current root. Use Git's stable plumbing for `.git` files,
  remove inherited `GIT_*` variables from discovery calls, and refuse every
  failed or ambiguous discovery without using the branch's `.blt`. A usable
  linked worktree must select the main checkout's registry at the same relative
  path for CLI and MCP commands. Bare repositories, an unlocatable or missing
  Git directory, missing `commondir` metadata, and Git failures must name the
  relevant main checkout or failure. `init` in a linked worktree must refuse
  without changing files and print the required `Next:` guidance.
- Where: `src/store.rs`, `src/commands.rs`
- Done when: A nested linked-worktree `ready`, `show`, `check`, `start`, issue
  write, and MCP operation all use the main registry. Every refusal case names
  its cause and never reads or writes the branch copy. Plain checkouts, including
  one with `.git` as a directory and no Git executable, retain their existing
  behavior.

### D2 (P2) Restore the B23 contract documentation

- Change: Document linked-worktree discovery, main-checkout registry ownership,
  all refusal and `init` rules, and the minimum Git version required by the
  plumbing implementation. Remove the current statements that each checkout
  independently owns its registry where they conflict with B23.
- Where: `README.md`, `SPEC.md`
- Done when: The documents describe the complete B23 behavior, including nested
  paths, bare and unlocatable repositories, Git failures, `init` guidance,
  plain-checkout behavior, and the relationship to blt-crew's rooted commands.

### D3 (P2) Restore regression coverage for every B23 contract point

- Change: Add the linked-worktree CLI and MCP tests from the handoff, including
  nested registry discovery, branch-copy protection, bare repositories in both
  layouts, missing and unlocatable Git metadata, failing Git, inherited
  `GIT_DIR`, `init` refusal, and unchanged plain checkout discovery without
  Git. Include the documented Git minimum and assertion coverage for refusal
  messages and `Next:` lines.
- Where: `tests/cli.rs`
- Done when: The tests fail if linked commands use the branch registry, if any
  refusal falls back to the branch copy, if `init` changes files, if Git
  environment variables alter discovery, or if plain checkout discovery starts
  invoking Git. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  and `cargo test --all` pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No other auditor report was available and no finding was rejected. |

## Decided by the person

## Sources

- `.blt/docs/38d843/review/round-05/audit-lead.md`
- `blt show B23`
- `.blt/docs/38d843/review/round-05/handoff.md`
- `.blt/docs/38d843/review/round-04/decision.md`
