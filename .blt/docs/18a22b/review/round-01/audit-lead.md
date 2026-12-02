# Audit: B63, round 01 (lead)

## Verdict

changes needed

The only point is lead-1, a small output change; the person decides it in `decision.md`. The code meets "each command reads the registry at most once", the gates pass, and the output is the same as before in every damaged registry I tested, except the one case in lead-1.

## Code state

`blt-loop audit B63`: `Code: matches the handoff (HEAD 38468474790b0581fa7a6e1ee8df1e90bb1f03e2 diff 55bd0a14caec untracked e69de29bb2d1)`. I read the work as `git diff` in `/config/workspace/Billet-b63` against the base `38468474` (the merge base with `main`): `src/commands.rs` and `tests/cli.rs`, no new files.

## Findings

### lead-1 (P3) dep add names a different broken file when two or more issue files are broken

- Where: `src/commands.rs:2938` (`dep_graph`, the `min_by_key` choice); `src/check.rs:388` sorts the snapshot problems by path.
- Problem: the contract says "Change no output". When one directory has two or more issue files with a blocking problem, the old `dep add` (through `store::load_all`) named the first broken file in `read_dir` order. The new one names the broken file with the lowest path, because `check::scan` sorts its problems by path. On one file system `read_dir` order is the same each run, so the same command on the same registry now gives a different message. The handoff says the old order "is not fixed" and the new order is "open, then closed, then duplicates"; it is: not a duplicate, then `open/` before `closed/`, then lowest path.
- Reproduce: a registry with B1, B2, B3 (B2 waits for B1). Add two issue files in `.blt/open/` that sort as `a1a1a1.md` and `f1f1f1.md`, where `ls -f` lists `f1f1f1.md` first; make one have `priority: null` and the other an invalid key. In that same directory run the old binary (built from `38468474`) and the new one: `blt dep add B1 B2`. Old: `blt: .blt/open/f1f1f1.md: invalid issue key "f1f1f1"`. New: `blt: .blt/open/a1a1a1.md: field priority must be an integer from 0 to 4; got "null"`. Both exit 1, and `.blt` does not change. With the problems swapped between the files, the old one names `f1f1f1.md` and the new one names `a1a1a1.md` again.
- Expected: the same text as before, or the person accepts the new choice of file (the lowest path) as an allowed output change.

## Verified claims

- `cmd_claim` scans once: read in the diff. `src/commands.rs:2606` is the only `check::scan` in `cmd_claim`; `names()` is not called; `load` reads one issue file with `store::find`.
- `cmd_dep` scans once: `src/commands.rs:3004` is the only scan; `dep_graph(&snap)` at `:3025`; `store::find` reads only the two named issue files.
- Other commands: `grep` for `names(`, `check::scan`, `check::collect`, `load_all` and `load_place` in `src/`. Each command has one full read: `cmd_ready` `:1945`, `cmd_show` `:2217`, `cmd_list` `:2372`, `cmd_release` `:2887`, `cmd_check` (`check::collect`, which calls `scan` once at `src/check.rs:593`), `completion.rs:216`, and the commands that call `names()` once (`:1861`, `:2668`-`:2859`, `:3052`, `:3075`) then read only single files (`store::find`, `store::exists`). `load_all` has no caller left outside `store.rs`. `src/mcp.rs` has no scan.
- Same output in a healthy and a damaged registry: my own probe compared the old binary (from `git archive 38468474`) and the new one on fresh copies of one registry, with `dep add` (cycle), `dep add` (ok), `dep rm` and `claim`. Cases: none, priority null, wrong directory, two broken files on the issue IDs, `.blt/open` as a symbolic link, `.blt/closed` as a file, `.blt/closed` not listable, a directory named `zzzzzz.md`, a broken file in `closed/`, the same issue in `open/` and `closed/`, a file name mismatch with a duplicate key, unexpected and temporary files, broken files in both `open/` and `closed/`. Stdout, stderr and exit code are the same in every case except lead-1.
- `dep add` refuses on an unrelated broken file with the old text: `tests/cli.rs:5227`-`5236` expects the exact old text; `dep rm` still works after it.
- Gates in `/config/workspace/Billet-b63`: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked`: lib 11 and cli 164 pass, exit 0.
- Mutants (in a copy of the worktree, test `cli readiness_table`, which runs `dependency_edits`):
  - `graph_blocking` without `IssuePriority` (dep add no longer refuses on a broken file): caught, 1 failed.
  - `dep_graph` builds every node with no edges (cycle check from the snapshot lost): caught, 1 failed.
  - `IssuePriority` moved to the arm that adds `; run \`blt check\`` (text changed): caught, 1 failed.
- No mutant: "reads at most once" (no test can see the number of scans; checked by reading); the `open/` before `closed/` choice and the duplicate-key text (checked by the probe).

## Not verified

- The new directory-kind text (`PATH: PROBLEM; run \`blt check\``, `src/commands.rs:2957`). In my probes a symbolic link, a file or a directory that cannot be listed at `.blt/open` or `.blt/closed` is refused, or ignored, before `dep_graph`, with the same text as the old binary. I did not reach this branch. A test or probe that makes `check::scan` report `IssueDirectory`, `IssueDirectoryUnlistable` or `IssueEntryUnlistable` while `dep add` gets to `dep_graph` would confirm it.
