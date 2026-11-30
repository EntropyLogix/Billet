# Handoff: B24, round 02

## Summary

Round 02 implements D1, D2 and D3 from `.blt/docs/5a79c6/review/round-01/decision.md`.
`blt-crew` follows `BLT_DIR`. `check --json` is always an object
`{"registry": ABS, "problems": [...]}`. `BLT_DIR` resolves `..` through the
file system, so a `..` after a symbolic link goes to the parent of the link's target.

## Changes

- D1: `crew/bin/crew` `locate`: when `BLT_DIR` is set and not empty, crew
  asks `blt start --json` for the registry (so `blt` resolves and checks the
  value), exports the absolute path as `BLT_DIR`, and sets `ROOT` to the
  directory that holds that `.blt`. On refusal, `blt`'s message goes to
  stderr and crew exits 2. Crew never falls back. Git in the current
  directory still gives `Worktree:`, `Branch:` and the fingerprint. The
  linked-worktree lookup of the main checkout is skipped only when
  `BLT_DIR` is set. Docs: `crew/bin/crew` usage, `crew/README.md`
  ("Worktrees" and "Layout"), README.md "Registry location".
- D2: `src/commands.rs` `cmd_check`: JSON is always
  `{"registry":ABS,"problems":[...]}` (CLI and MCP; the MCP tool runs the same
  code with `--json`). Text output is unchanged. SPEC.md: the `BLT_DIR`
  paragraph and the linked-worktree paragraph now say what text and JSON
  `show`/`check`/`start` and `--hook-json` each carry. "Registry Check" and
  README.md `blt check` describe the new shape. Every test that reads
  `check --json` now uses `check_problems`/`check_json`, which assert
  `registry`.
- D3: `src/store.rs` `named_registry` uses a new `resolve_os` in place of
  `normalize`. On unix, a `..` component canonicalizes the prefix before it
  and then pops one component. Other components stay as given, so a value
  without `..` prints as before. On other platforms `normalize` is kept,
  because Windows resolves `..` lexically. A missing prefix is refused with
  `BLT_DIR=VALUE names PATH, which does not exist`. A `.blt` that is a
  symbolic link is still refused. SPEC.md and README.md describe this.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `Root:` is the named registry from a directory with another registry | tests/cli.rs:8061 (`crew_follows_blt_dir`, from `S/a` with `BLT_DIR=S/b/.blt`) |
| D1 handoff created under the named registry, nothing under the current one | tests/cli.rs:8077, 8078, 8079 |
| D1 printed commands are `cd S/b && blt …` | tests/cli.rs:8072 |
| D1 `status ID` reads it back (relative `BLT_DIR=../b/.blt`) | tests/cli.rs:8086, 8090 |
| D1 from a linked worktree: `Root:` the named registry, worktree recorded | tests/cli.rs:8098, 8103, 8112, 8115 |
| D1 invalid `BLT_DIR`: non-zero, `BLT_DIR=VALUE` message, no file created | tests/cli.rs:8046-8055 |
| D1 existing crew tests pass with `BLT_DIR` removed | `crew_command` keeps `.env_remove("BLT_DIR")`; full `cargo test` passes (below) |
| D1 mutant "`locate` ignores `BLT_DIR`" killed | `if [ -n "${BLT_DIR:-}" ]` in `locate` changed to `if false`: `cargo test --test cli crew_follows` → `FAILED. 0 passed; 1 failed` |
| D1 lead-3 reproduction | by hand, from `S/a`: `BLT_DIR=S/b/.blt crew dev B1` printed `Root:  S/b`; the only handoff was `S/b/.blt/docs/3195c7/review/round-01/handoff.md`; `BLT_DIR=S/nope/.blt crew dev B1` printed `blt: BLT_DIR=… names …, which does not exist; …` and exit=2 |
| D2 `registry` in a plain checkout and from a subdirectory | tests/cli.rs:1063 (`proj` and `proj/sub/deep`); the helper `assert_check_registry` tests/cli.rs:6265-6275 also runs in every existing `check --json` test |
| D2 with `BLT_DIR` from an unrelated directory | tests/cli.rs:1057 |
| D2 linked worktree (redirection, and with `BLT_DIR`) | tests/cli.rs:1269, 1272 |
| D2 `problems` keeps the existing items | tests/cli.rs:239-301 (`crlf_and_gitattributes_are_reported_and_repaired`), `check_entries` and `damaged_registry_by_problem_kind` read `problems` |
| D2 MCP `check` names the registry | tests/cli.rs:1410 (`mcp_uses_blt_dir`); tests/cli.rs:3560 (`mcp_cli_parity_all_tools`, checks `registry` against each side's registry) |
| D2 mutant "`registry` omitted when `BLT_DIR` is unset" killed | `assert_check_registry` unwraps `report["registry"]` in every plain `check --json` test (tests/cli.rs:6266); the format-string mutant fails `crlf_and_gitattributes_are_reported_and_repaired` |
| D2 mutant "`registry` always the current directory's `.blt`" killed | `cwd.join(".blt")` in place of `billet`: `blt_dir_names_registry_from_unrelated_directory` and `blt_dir_precedes_linked_worktree_redirection` → each `FAILED. 0 passed; 1 failed` |
| D3 `S/link/../proj/.blt` refused with the value, `S/proj` not read | tests/cli.rs:1193-1201 (`blt_dir_resolves_parent_after_symbolic_link_like_the_os`) |
| D3 same value uses `S/real/proj/.blt`; absolute `Registry:` | tests/cli.rs:1208-1221 |
| D3 a `.blt` symbolic link stays refused | tests/cli.rs:1226 |
| D3 mutant "lexical normalization restored" killed | `resolve_os(&joined)` changed to `Ok(normalize(&joined))`: `cargo test --test cli blt_dir_resolves` → `FAILED. 0 passed; 1 failed` |

## Checks run

In `/config/workspace/Billet-b24`:

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → no warnings
- `cargo test --locked` → lib 11 passed, cli 73 passed, 0 failed
- `cargo +1.89 test --locked` → lib 11 passed, cli 73 passed, 0 failed
- The four mutants above were applied one at a time, run, and reverted
  (the source files were restored from copies; `git status` showed only the intended files).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b24
Branch: b24
Fingerprint: HEAD 5d66cb3a79a66b37095427013e5e15af3f9c3b1e diff 9305486e5ee5 untracked e69de29bb2d1
