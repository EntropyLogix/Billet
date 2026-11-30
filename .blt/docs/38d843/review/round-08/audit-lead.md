# Audit: B23, round 08 (lead)

## Verdict

changes needed: round-07 D1 is done (new test passes, mutant M21 now
killed, gates pass), but one new P2 contract violation (lead-1): from a
directory of a linked worktree where the main checkout has a nested Git
repository (typically a submodule that `git worktree add` leaves
uninitialized), discovery follows the main checkout's layout instead of the
worktree's.

## Code state

crew printed `Code: matches the handoff (HEAD 85142e9… diff fa2462cf18ca
untracked e69de29bb2d1)`. In a scratch clone at 85142e9 with the
worktree's changed files copied in, `git diff --binary HEAD -- .
':(glob,exclude)**/.blt/**' | git hash-object --stdin` gives
`fa2462cf18ca…`; with only the new test
`linked_worktree_never_uses_registry_above_main_checkout` removed from
`tests/cli.rs` it gives `4fe46d015cda…`, the round-07 handoff value. So
the only change in this round is that test; `src/`, `README.md` and
`SPEC.md` are byte-identical to round 07, and the round-07 mutant results
(M1–M20, M22 killed) still hold, since the suite only grew.

## Findings

### lead-1 (P2) A nested repository that exists only in the main checkout stops or redirects discovery from the linked worktree

- Where: `src/store.rs:349-364` (`discover_linked`: the walk starts at
  `main.join(relative)` and checks `.blt` and `.git` in the main
  checkout's directories, `src/store.rs:351-358`).
- Problem: The contract says every command in a linked worktree uses the
  main checkout's registry at the same path relative to the repository
  root. When the worktree directory is a plain directory of the worktree
  but the same path in the main checkout is a separate Git repository (an
  initialized submodule; `git worktree add` never initializes submodules),
  the walk applies the main checkout's repository boundary: (a) without a
  `.blt` in that nested repository, the command is refused with the false
  message "no .blt registry in the main checkout MAIN" although `MAIN/.blt`
  exists; (b) with a `.blt` in it, the command silently uses the nested
  repository's registry, and `check` labels it "the main checkout's".
  In a plain clone with the submodule uninitialized, the same command
  from the empty submodule directory uses the root registry.
- Reproduce (probe, Git 2.43, binary built from the worktree's code):
  `git init lib` with one commit; `git init main && cd main && blt init
  --no-hooks && git submodule add ../lib/.git lib && git commit -am r &&
  git worktree add -b f ../wt`. `../wt/lib` is an empty directory (`git
  submodule status` in `wt`: `-c0fd8fd… lib`). (a) `cd ../wt/lib && blt
  ready` → exit 1, `blt: no .blt registry in the main checkout …/main; a
  linked worktree uses the main checkout's registry and never the branch's
  copy of .blt`; `blt ready` in `wt` exits 0. (b) After `blt init
  --no-hooks && blt add "submodule issue"` in `main/lib` and `blt add "main
  issue"` in `main`: `blt list` in `wt/lib` prints `B1 … submodule issue`,
  `blt check` prints `Registry: …/main/lib/.blt (the main checkout's; this
  is a linked worktree)`; `blt list` in `wt` prints `B1 … main issue`.
  The same (a) happens with a plain nested `git init main/sub` over a
  tracked directory `sub`.
- Expected: From a directory that is not a separate repository in the
  worktree, a command uses the registry the walk finds within the
  worktree's own repository boundaries, mapped to the main checkout: in
  the probe, `main/.blt` from `wt/lib` in both (a) and (b). A refusal
  names the main checkout only when the main checkout really has no
  registry on that path. A test covers a nested repository (or submodule)
  present only in the main checkout, with and without its own `.blt`.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b23`: `cargo fmt --check`
exit 0; `cargo clippy --all-targets -- -D warnings` exit 0;
`cargo test --all --no-fail-fast` exit 0 with 11 (lib), 0 (`src/main.rs`),
54 (`tests/cli.rs`), 0 (doc) passed: 65, matching the handoff.

Round-07 decision:

- D1: done. `tests/cli.rs:557-605`
  `linked_worktree_never_uses_registry_above_main_checkout`: `outer/.blt`
  holds an issue (`tests/cli.rs:564`), the main checkout's `.blt` is
  removed after the worktree is made (`:584`), the branch's copy exists
  (`:585`), `ready` and `add` fail with `no .blt registry in the main
  checkout {canonical main};` (`:589-602`), and `outer/.blt` and the
  worktree are byte-identical (`:603-604`). Handoff claims at these lines
  checked by reading.
- Rejected points of round 07 (separate-git-dir refusal, M23, Git 2.7,
  crew `Code:` warning): no product change in this round, as required.

Mutants, in a scratch clone outside the repository, `cargo test --test
cli`, `src/store.rs` restored and checked with `cmp` after each:

| Mutant | Contract point | Result |
| --- | --- | --- |
| M21 whole `if dir == main \|\| dir.join(".git").exists() { break; }` removed | main without registry refused; never an outer registry | killed (`linked_worktree_never_uses_registry_above_main_checkout`, `["ready"] unexpectedly succeeded`) |
| M24 guard reduced to `dir.join(".git").exists()` | same | survived; equivalent: a main checkout always has `.git` (directory or file), bare is refused earlier |
| M25 guard reduced to `dir == main` | same | survived; not equivalent: it changes the lead-1 layout (nested repository below the main checkout), which no test covers; see lead-1 |
| M26 `if dir == main { break; }` moved before the `.blt` check | worktree uses main registry | killed (`crew_linked_worktree`) |

M1–M20 and M22 from round 07 were not rerun: the product code is
byte-identical to round 07 (see Code state) and tests were only added.

Subtasks: `blt tree B23` lists none.

Probes (scratch directories outside the repository, deleted): the two
lead-1 layouts above.

## Not verified

- Git 2.7 as the minimum version (`README.md`, `SPEC.md`): only Git 2.43
  is installed; confirming needs the linked-worktree tests run with Git
  2.7.
- M23 (no canonicalization of Git's paths, round 07): still no case found
  where Git prints a non-canonical path; not rerun.
