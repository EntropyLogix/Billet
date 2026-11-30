# Audit: B23, round 09 (lead)

## Verdict

changes needed: round-08 D1 is implemented and works in every layout I
probed, but two plausible mutants of the new skip survive the full suite
(lead-1, lead-2), so the tests do not protect the point D1 required.

## Code state

`blt-crew audit B23` reported `Code: matches the handoff (HEAD
85142e906ba4cd909415366ed471200d9c647187 diff b55c63661a80 untracked
e69de29bb2d1)`. I read the code in `/config/workspace/Billet-b23`. Mutants
and probes ran in a copy under my session's scratchpad, never in the
worktree, and the copy was deleted.

## Findings

### lead-1 (P2) An initialized submodule (a `.git` file) in the main checkout is not tested; a mutant that only sees `.git` directories survives

- Where: `src/store.rs:360` (`dir.join(".git").exists()` in the
  `rposition` guard of `discover_linked`); `tests/cli.rs:559`
  (`linked_worktree_ignores_repository_only_in_main_checkout` builds the
  nested repository with `git init`, so `main/lib/.git` is a directory).
- Problem: the round-08 decision names an initialized submodule as the
  primary case. Its `.git` in the main checkout is a file. Mutant M6,
  `dir.join(".git").exists()` → `dir.join(".git").is_dir()`, passes all 66
  tests (`cargo test --all`: 11 + 55 passed), yet with a real submodule
  that has its own registry the command in the worktree silently uses the
  submodule's registry and `check` labels it "the main checkout's".
- Reproduce (probe, run in a temporary directory): repository `lib` with
  one commit; `main` with `git init`, `blt init --no-hooks`, an issue
  "main issue", `git -c protocol.file.allow=always submodule add <lib> lib`,
  commit; `git worktree add -b feat wt` (so `wt/lib` is an empty
  directory, `main/lib/.git` is a file); `blt init --no-hooks` and an issue
  "nested issue" in `main/lib`. In `wt/lib`:
  - real code: `list` shows "main issue", `check` prints `Registry:
    .../main/.blt (the main checkout's; this is a linked worktree)`;
  - M6 binary: `list` shows "nested issue", `check` prints `Registry:
    .../main/lib/.blt (the main checkout's; this is a linked worktree)`.
- Expected: a test with a nested repository whose `.git` in the main
  checkout is a file (a `git submodule add`, or a `.git` file written by
  hand pointing to a Git directory) where the commands in the worktree use
  `main/.blt` and never the nested registry; M6 fails it.

### lead-2 (P2) Only one nested level is tested; a mutant that skips only up to the innermost repository survives

- Where: `src/store.rs:360` (`.rposition(...)`), `tests/cli.rs:559`.
- Problem: the handoff states the walk skips everything at or below the
  *outermost* main-only repository on the path. Mutant M1,
  `.rposition(` → `.position(` (skip only up to the innermost one), passes
  all 66 tests. With two nested main-only repositories it uses the outer
  one's registry.
- Reproduce (probe): `main` with tracked `a/b/f`, `blt init --no-hooks`,
  issue "main issue", commit; `git worktree add -b feat wt`; in `main/a`:
  `git init`, `blt init --no-hooks`, issue "outer nested issue"; in
  `main/a/b`: `git init`. In `wt/a/b`:
  - real code: `list` shows "main issue", `check` names `.../main/.blt`;
  - M1 binary: `list` shows "outer nested issue", `check` prints
    `Registry: .../main/a/.blt (the main checkout's; this is a linked
    worktree)`.
- Expected: a test with two nested main-only repositories on the path
  (the outer one holding a registry) where the commands in the innermost
  directory of the worktree use `main/.blt`; M1 fails it.

## Verified claims

- Gates in `/config/workspace/Billet-b23` (run by me): `cargo fmt --check`
  exit 0; `cargo clippy --all-targets -- -D warnings` exit 0, no output;
  `cargo test --all` exit 0 with 11 unit, 0 main, 55 `tests/cli.rs`, 0 doc
  tests — the counts match the handoff.
- Previous decision, D1: `discover_linked` (`src/store.rs:342-373`)
  collects the chain from the mapped start up to and including `main`,
  skips every directory at or below the outermost non-main directory with
  `.git`, and looks for `.blt` only above it; the walk never goes past
  `main`. Read in the code and confirmed by both probes above (real
  binary uses `main/.blt` in the submodule layout with and without
  `main/lib/.blt`, and in the two-level layout).
- New test lines: `tests/cli.rs:559` is the test; 593/594/595 are the
  `ready`/`list`/`check` assertions of case (a); 602/603 the contains /
  not-contains assertions of case (b); 605 `check`; 606/607 the
  `tree_bytes_b23` comparisons. Read by me; they match the handoff table.
- Handoff "current code fails case (a)": I replaced the chain with a
  round-08-style loop (check `.blt`, then break at `dir == main ||
  .git exists`), reconstructed from the round-08 decision's description →
  the new test fails at `tests/cli.rs:85` (the `ok` helper, i.e. the
  `ready` call). Confirmed.
- Handoff mutant `if dir == main { break; }` → the new test fails at
  `tests/cli.rs:602`. Confirmed.
- Handoff mutant `.map_or(0, |_| 0)` → 54 passed, 1 failed at
  `tests/cli.rs:602`. Confirmed (killed).
- Handoff mutant `dir != &main` removed → 52 passed, 3 failed
  (`crew_linked_worktree`, `linked_worktree_cli_and_mcp_use_main_registry`,
  the new test), all at `tests/cli.rs:85`. Confirmed (killed).
- My mutant M3, `index + 1` → `index` (the main-only repository's own
  directory counted as a registry) → killed at `tests/cli.rs:602`.
- My mutant M7, upper bound at `main` removed → killed by
  `linked_worktree_never_uses_registry_above_main_checkout`
  (`tests/cli.rs:95`).
- My mutant M1 (`position`) → survives: lead-2.
- My mutant M6 (`is_dir`) → survives: lead-1.
- Protected behaviour named in the round-08 decision
  (`linked_worktree_finds_a_nested_registry_at_the_same_path`,
  `linked_worktree_never_uses_registry_above_main_checkout`,
  `git_boundary_stops_discovery`,
  `separate_git_dir_and_submodule_keep_plain_discovery`) passes in the full
  run.
- `SPEC.md:20-46` and `README.md:113-140` unchanged in this round; they say
  the main checkout's registry is used at the same path relative to the
  repository root and do not describe where the walk stops. Still
  consistent with the code. No change needed.
- Rejected points of the round-08 decision (M24, round-06 D1 /
  separate-git-dir refusal decided by the person, M23, Git 2.7 statement)
  are not reopened by this round's diff.
- No subtasks under B23 (`blt tree B23`).

## Not verified

- A registry tracked by the outer repository below a directory over which
  a nested repository was later `git init`-ed in the main checkout only
  (for example tracked `lib/sub/.blt` with `main/lib/.git`). The code skips
  it; the round-08 decision ("neither a registry nor a stop") supports
  that, but a plain checkout of the branch would find `lib/sub/.blt`. I
  did not probe it and do not raise it: the layout is contrived and the
  decision's wording covers the current behaviour.
