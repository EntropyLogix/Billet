# Decision: B23, round 07

## Verdict

changes needed

## Changes

### D1 (P2) Test that a registry above the main checkout is never used

- Change: Add a CLI test where a directory above the main checkout holds a
  `.blt` registry and the main checkout itself has none. A command run
  from a linked worktree of that main checkout must be refused, naming the
  main checkout, and must not read or write the outer registry or the
  branch's copy. Today the code behaves correctly (checked by probe), but
  no test protects it: if the loop guard `if dir == main ||
  dir.join(".git").exists() { break; }` in `discover_linked` is removed,
  discovery walks past the main checkout into the outer registry and the
  whole suite still passes. Change no product code unless the new test
  shows a real defect.
- Where: `tests/cli.rs` (next to
  `linked_worktree_refusals_do_not_use_branch_registry`);
  `src/store.rs` `discover_linked` is the code under test.
- Done when: the new test passes; `ready` (or another command) from the
  linked worktree fails with `no .blt registry in the main checkout MAIN`
  where MAIN is the main checkout's canonical path; the outer registry and
  the worktree are byte-for-byte unchanged (`tree_bytes_b23`); removing
  the whole `break` guard in `discover_linked` fails the test. The
  handoff names this mutant and its result, and the gates (`cargo fmt
  --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`)
  pass in `/config/workspace/Billet-b23` with test counts that match the
  run.

## Rejected points

| Point | Reason |
| --- | --- |
| Round-06 D1, "a linked worktree of a `--separate-git-dir` checkout must use that checkout's registry" | The person accepted the current refusal (see below). Do not change it; keep the test that asserts the refusal names the Git directory Git lists. |
| M23 (removing canonicalization of Git's paths survives) | No case found where it changes the result: Git printed real paths in a symlink probe. No change requested. |
| Git 2.7 as the stated minimum | Not verifiable here (only Git 2.43 installed); already rejected in round 06. No change requested. |
| crew's `Code:` warning for this round | crew fingerprints the main checkout, while the handoff fingerprints `/config/workspace/Billet-b23`; `blt-crew fingerprint` there matches the handoff. A crew matter, not B23 work. Keep recording the worktree fingerprint in the handoff as before. |

## Decided by the person

- Linked worktrees of a `git init --separate-git-dir` checkout: Git does
  not record that checkout's path, so blt refuses them with a message
  naming the listed Git directory. The person accepted this refusal
  (answer: "Odmowa OK"); support for that layout, for example through a
  `BLT_DIR` override, is separate work and not part of B23.

## Sources

- `.blt/docs/38d843/review/round-07/audit-lead.md`
- `.blt/docs/38d843/review/round-07/handoff.md`
- `.blt/docs/38d843/review/round-06/decision.md`
- `blt show B23`
- `AGENTS.md`
