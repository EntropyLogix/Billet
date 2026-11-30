# Decision: B23, round 09

## Verdict

changes needed

## Changes

### D1 (P2) Test a main-only repository whose `.git` is a file (initialized submodule)

- Change: no product change. Add a CLI test next to the other
  `linked_worktree*` tests in `tests/cli.rs` where the repository that
  exists only in the main checkout has a `.git` **file**: either a real
  `git submodule add` (use `git -c protocol.file.allow=always` for a local
  path) or a `.git` file written by hand that points to a valid Git
  directory. Layout: main checkout `main` with `blt init --no-hooks`, an
  issue, the submodule at `lib`, committed; linked worktree `wt`, whose
  `wt/lib` is an empty directory without `.git`; then `blt init --no-hooks`
  and an issue in `main/lib`.
- Where: `tests/cli.rs`. It may extend
  `linked_worktree_ignores_repository_only_in_main_checkout` or be a new
  test.
- Done when: in `wt/lib`, `ready`/`list` show the main registry's issue and
  never the submodule's, `check` names `main/.blt`, and nothing under
  `main/lib/.blt` or `wt` changes. Mutant `src/store.rs:360`
  `dir.join(".git").exists()` → `dir.join(".git").is_dir()` fails the test
  (it currently passes the full suite and makes `wt/lib` use
  `main/lib/.blt`). The handoff names the mutant and its result.

### D2 (P2) Test two nested main-only repositories on the path

- Change: no product change. Add a CLI test (or a case in an existing
  one) where the path from the worktree directory up to the main checkout
  crosses two repositories that exist only in the main checkout: `main`
  tracks `a/b/f`, `blt init --no-hooks`, an issue, committed; linked
  worktree `wt`; then `git init` plus `blt init --no-hooks` and an issue
  in `main/a`, and `git init` in `main/a/b`.
- Where: `tests/cli.rs`, next to the other `linked_worktree*` tests.
- Done when: in `wt/a/b`, `ready`/`list` show the main registry's issue
  and never `main/a`'s, and `check` names `main/.blt`. Mutant
  `src/store.rs:360` `.rposition(` → `.position(` fails the test (it
  currently passes the full suite and makes `wt/a/b` use `main/a/.blt`).
  The handoff names the mutant and its result.

### Both changes

- All existing tests pass; the gates (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --all`) pass in
  `/config/workspace/Billet-b23`, with test counts in the handoff that
  match the run. Hand over through `blt-crew dev B23`.

## Rejected points

| Point | Reason |
| --- | --- |
| A registry tracked by the outer repository below a nested repository created only in the main checkout (e.g. `lib/sub/.blt` under `main/lib/.git`) | Contrived layout; the round-08 decision ("a repository that exists only in the main checkout is neither a registry nor a stop") covers the current skip. No change. |
| `SPEC.md`/`README.md` describing where the walk in the main checkout stops | They state the same-relative-path rule, which still holds. No change. |
| M24 (loop guard reduced to `dir.join(".git").exists()`) | Equivalent mutant (round 08). No test requested. |
| Round-06 D1, separate-git-dir linked worktrees | The person accepted the refusal in round 07. Do not change it. |
| M23 (canonicalization of Git's paths) | Still no case where it changes the result. |
| Git 2.7 as the stated minimum | Not verifiable here (only Git 2.43); rejected in rounds 06–08. |

## Decided by the person

- Round 07: linked worktrees of a `git init --separate-git-dir` checkout
  are refused with a message naming the listed Git directory (answer:
  "Odmowa OK"). Still in force.

## Sources

- `.blt/docs/38d843/review/round-09/audit-lead.md`
- `.blt/docs/38d843/review/round-09/handoff.md`
- `.blt/docs/38d843/review/round-08/decision.md`
- `blt show B23`
- `AGENTS.md`
