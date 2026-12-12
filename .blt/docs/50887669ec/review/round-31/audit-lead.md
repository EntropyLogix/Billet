# Audit: B129, round 31 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 27af55f8fe19, diff e5ec34cd1c05,
untracked 6b3164f8f928). Stage 8 (archive), fix round for D1 of round 30.
Base: the stage 7 commit `27af55f` (QB).

## Findings

### lead-1 (P1) With an older Git, blt-loop refuses in every linked worktree

- Kind: rare system (a Git without `worktree list -z`)
- Where: `src/loop/issue.rs:113` (`worktree_main`), called by `locate`
  (`src/loop/issue.rs:181`).
- Problem: the port finds the main checkout with `git worktree list
  --porcelain -z`. 1.5.0 (line 308) and `blt` (`src/store.rs:298`) run it
  without `-z`. Git has this `-z` since 2.36; Ubuntu 22.04 has Git 2.34.
  `README.md:229` says that linked worktrees need Git 2.7 or newer. With
  an older Git every command that finds the registry from a linked
  worktree stops with exit 2. The main checkout and `BLT_DIR` are not
  affected. The line is from stage 2 (`975fc73`); the D1 change of this
  round also shows Git's usage text there.
- Reproduce: put first on `PATH` a `git` that, for `worktree list` with
  `-z`, writes ``error: unknown switch `z'`` and the usage line and exits
  129, and runs the real Git for all other calls. In a linked worktree of
  a repository with a registry, run `status B1`. 1.5.0: the issue status,
  exit 0. Hand-off and binary: Git's error, then `blt-loop: the main
  checkout of PATH is missing.`, exit 2. Same for `report`, `navigate`,
  `config --show`, `design`, `arch`, `audit`, `dev`, `archive` and `close`.
- Expected: the same result as 1.5.0 with such a Git.

### lead-2 (P3) A failed `git rev-parse --git-dir` selects the branch's registry

- Kind: forced failure
- Where: `src/loop/issue.rs:178` (`git_dir.is_some()` in `locate`).
- Problem: when only this call fails in a linked worktree, 1.5.0 still
  takes the checkout as linked and uses the registry of the main checkout
  (lines 305-307). The port takes it as not linked and uses the branch's
  own copy of `.blt`: it prints that `Root:` and writes the loop documents
  there. `README.md` says that this copy is never read or written.
- Reproduce: a `git` first on `PATH` that exits 128 for `rev-parse
  --git-dir` and runs the real Git for all other calls; in a linked
  worktree whose branch has `.blt`, run `design B1`. 1.5.0 makes
  `design.md` in the main checkout; hand-off and binary make it in the
  linked worktree. Same for `arch`, `audit`, `dev`; `navigate` and
  `archive` print the wrong root.
- Expected: the same registry as 1.5.0.

## Verified claims

- Gates (run by the lead): `git diff --check`, `cargo fmt --check`, `cargo
  clippy --locked -q --all-targets -- -D warnings` and the same for
  `x86_64-pc-windows-msvc` passed; `cargo test --locked -q` and `cargo
  +1.89 test --locked -q` passed (library 23, cli 462, loop_golden 26 each).
- D1 of round 30: done. Probe with 25 calls (`status`, `report`,
  `navigate`, `config --show`, `invoke`, `fingerprint`, `flow`, `design`,
  `arch`, `audit`, `dev`, `archive`, `close`, with one and two IDs) in the
  main checkout and in a linked worktree, for six states: normal, empty
  branch refs, garbage in the refs, detached HEAD, damaged HEAD of the
  worktree, missing `commondir`. In all 300 cases the hand-off and the
  binary give the exit code, stdout, stderr and list of files of 1.5.0. No
  line is printed two times, so no exception is needed.
- D1, one Git call fails with its own error line (`symbolic-ref`,
  `--git-common-dir`, `--show-toplevel`, `--path-format`, `--git-dir`,
  `worktree list`), same 25 calls and two folders: differences only in
  lead-2 and in the point under "Not findings".
- D1, tests: the five `loop_git_*` tests compare exit code, stdout and
  stderr of the shell, the hand-off and the binary (the stream test: shell
  and hand-off).
- Mutants in a copy, all caught by `loop_git_*`: stderr hidden for
  `symbolic-ref`, `--git-dir`, `--git-common-dir`, `worktree list` and the
  closer's `symbolic-ref`; stderr shown for `--show-toplevel`; no `-q` for
  `symbolic-ref`; registry found again for the second ID of `close`. No
  other point has a new test.
- `close ID...` finds the registry once, as 1.5.0 `locate` does (it
  returns when `ROOT` is set).
- Other Git options: each option text in `src/loop` is also in the 1.5.0
  script; the option of lead-1 is there, but not for `worktree list`.
- Contract notes: the header printed no `Contract notes:` line.

Not findings:

- When `git worktree list` itself fails, 1.5.0 goes on with the linked
  worktree and `blt` refuses (`navigate` and `config --show` print that
  root). The port refuses before that and writes nothing. Only a stub
  makes it.
- A main checkout whose name ends in a line break: from its linked
  worktree 1.5.0 refuses, the port finds it. This was shown in the handoff
  of round 09 (B147, E4) and has a test in `src/loop/issue.rs`.

## Not verified

- lead-1 with a real Git older than 2.36: the permission check of this
  session refused to unpack and run one. The stub gives the refusal of
  `-z`; the number 2.36 is from the Git release history, not from a run.
- The goldens on macOS and Windows, and the cause of the Windows failures
  of round 29: no push and no CI in this round (note of 2026-12-12
  00:33:55). The next CI run shows it.
