# Handoff: B63, round 01

## Summary

`blt claim` and `blt dep` now read the registry once. Each builds the names and the dependency data from one `check::scan` snapshot. No other command reads the registry twice. Output stays the same in a healthy registry and in every damaged registry I tested. The person decided how `dep add` behaves on a damaged registry (see Changes).

## Changes

- `src/commands.rs:2600` `cmd_claim`: one `check::scan`, then `snapshot_names(billet, &snap)`. It no longer calls `names(billet)`, which did a second scan.
- `src/commands.rs:2999` `cmd_dep`: one `check::scan` at `:3004`, and the names come from it. `dep add` builds the cycle graph from the same snapshot (`dep_graph(&snap)`) and no longer calls `store::load_all`.
- `src/commands.rs:2938` `dep_graph`: builds the graph from `snap.records`. Before, `load_all` failed when any issue file was broken. Now `dep add` still refuses when the snapshot has an issue-file problem of a kind in `graph_blocking` (`:2968`). The kinds are: issue directory, directory or entry not listable, unreadable, bad priority, duplicate key, file name mismatch, wrong directory. The kinds that `load_all` skipped (unexpected file, temporary file, non-UTF-8 name) do not refuse, as before. The problem shown is the first problem in `open/`, then `closed/`, then duplicate keys, which is the order of `load_all`.
- Error text: the same as `load_all` for file problems (`PATH: PROBLEM`) and duplicate keys (`duplicate issue key X`). For the three directory kinds the text is new: `PATH: PROBLEM; run `blt check``. This follows the person's decision.
- Decision of the person in this session (cmd_dep): "dep add must see the full graph to reject cycles, so it still refuses when the snapshot has issue-file problems. Keep the current error text if you can; if not, the new message names the broken file and blt check." The contract was not changed.
- `tests/cli.rs:5227`: in `dependency_edits` (run by `readiness_table`), `dep add` refuses with an unrelated broken file (priority null). The test checks the exact old text and that `.blt` does not change. `dep rm` still works.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `cmd_claim` scans once | Code: `src/commands.rs:2606`, the only `check::scan` in `cmd_claim`. `names()` (the scan wrapper at `:745`) is not called. |
| Other commands checked; each reads the registry at most once | `grep -rn "load_all\|check::scan\|dep_graph(" src`: every full read is one `check::scan` per command (`:1945`, `:2217`, `:2372`, `:2606`, `:2887`, `:3004`, and `names()` at `:746`). `load_all` has no caller left in `src` outside `store.rs`. Commands that use `names()` read only single files after it (`store::find`/`exists`). `check::collect` scans once. |
| `cmd_dep` scans once | Code: `src/commands.rs:3004` is the only scan, and `dep_graph(&snap)` is at `:3025`. |
| No output change, healthy registry | Existing tests pass (`cargo test --locked`), including `dependency_edits` cycle, not found and self-dependency refusals (`tests/cli.rs:5171`-`5225`) and the claim tests. |
| No output change, damaged registry | I compared the old binary (built from `main` with `git archive`) with the new one on copies of the same registry. Cases: none, priority null, CRLF, wrong directory, file name mismatch, duplicate key in open and closed, unexpected file, broken frontmatter. Commands: `dep add` (cycle), `dep add` (ok), `dep rm`, `claim`. Result: stdout, stderr and exit code are the same in all 32 cases. The `.blt` trees after the commands are the same, except the random `claim_id` after `claim`. |
| `dep add` refuses on a broken file with the old text | `tests/cli.rs:5227`-`5235`: expects `.blt/open/KEY.md: field priority must be an integer from 0 to 4; got "null"`, and `.blt` unchanged. |
| Directory-kind message (new text) | Not verified by a test or a run. Code only: `src/commands.rs:2957`. |
| `cargo fmt`, clippy, full tests | See Checks run. |

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0, no output.
- `cargo test --locked`: all pass (lib 11, cli 164).
- The old/new comparison script above: 32 of 32 the same.

## Disputed

- None. One note: in a damaged registry, `dep add` now names the first broken file in a fixed order (open, then closed, then duplicates). Before, it named the first file in `read_dir` order, which is not fixed. With one broken file the output is the same.

## Unrelated problems recorded

- None.

Worktree: /config/workspace/Billet-b63
Branch: b63-read-the-registry-once-in-blt-claim
Fingerprint: HEAD 38468474790b0581fa7a6e1ee8df1e90bb1f03e2 diff 55bd0a14caec untracked e69de29bb2d1
Change: 9b2f35afd76454549b3572aabda73b5ca7a9c43c
