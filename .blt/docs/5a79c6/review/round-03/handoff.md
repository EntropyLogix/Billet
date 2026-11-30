# Handoff: B24, round 03

## Summary

Fixes D1-D4 from round-02/decision.md. Crew now prints
`cd ROOT && BLT_DIR=<absolute .blt> blt ...` when `BLT_DIR` is set, so the
printed commands work also when the value is relative. `blt init` names the
ignored `BLT_DIR` also when it refuses (CLI and MCP). New tests for a relative
`BLT_DIR`, for crew in a worktree of a bare repository, and for the init
refusal. The duplicate attribute is gone. Code is in /config/workspace/Billet-b24
(branch b24, not committed).

## Changes

- D1: crew/bin/crew:132: with `BLT_DIR` set, `$BLT` is
  `cd ROOT && BLT_DIR=REGISTRY blt`, where REGISTRY is the absolute path that
  `blt start --json` reports (`locate` already sets `BLT_DIR` to it). With
  `BLT_DIR` unset or empty, line 131 sets `$BLT` as before, so the output does
  not change. `Next:` lines print `blt close`/`blt approve` without `cd`; they
  run in the shell that ran crew, so a relative value still works there, and
  they are unchanged. crew/README.md:62-66 ("Worktrees") documents the form.
  The existing assertion in `crew_follows_blt_dir` (tests/cli.rs:8115) now
  expects the new form.
- D2: no product change. New test `crew_follows_blt_dir_from_bare_repository_worktree`
  (tests/cli.rs:8233).
- D3: src/commands.rs `handle_init` (line 1636): the warning text is made
  before `cmd_init` runs; on success it is a warning as before; on failure it
  is added to the error message as a second line `blt: warning: BLT_DIR=VALUE
  is ignored; ...`. The CLI prints the message on stderr, MCP returns it in the
  `isError` result.
- D4: tests/cli.rs:8055: one `#[cfg(unix)]` on `crew_follows_blt_dir`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 printed command works with relative `BLT_DIR` | `crew_prints_commands_for_relative_blt_dir`: registries in `S/a` and `S/b`, issue in `S/b`, `BLT_DIR=b/.blt crew dev ID` from `S`; the `Read:` `blt show` command run with `sh -c` and `BLT_DIR=b/.blt` succeeds (tests/cli.rs:8208) and shows the issue from `S/b` (tests/cli.rs:8210); the instructions print the same command (tests/cli.rs:8213) |
| D1 `crew status` with relative `BLT_DIR` reads the handoff | same test, tests/cli.rs:8222 (`Issue: ID (claimed, dev)`) and tests/cli.rs:8226 (`Worktree:` line from the handoff) |
| D1 mutant "delete `BLT_DIR=$registry` and `export BLT_DIR`" | ran it with `sed` on crew/bin/crew: `crew_prints_commands_for_relative_blt_dir` FAILED (assertion at tests/cli.rs:8185: crew dev exits non-zero); file restored |
| D1 extra mutant "print the original relative value in `$BLT`" | FAILED at tests/cli.rs:8208 (the printed command fails); file restored |
| D1 unset/empty `BLT_DIR` unchanged | `crew_linked_worktree`, `crew_review_loop` and other crew tests that assert `cd ROOT && blt ...` without `BLT_DIR` pass (full suite below) |
| D2 crew with valid `BLT_DIR` from a bare-repository worktree | `crew_follows_blt_dir_from_bare_repository_worktree`: without `BLT_DIR` crew refuses (tests/cli.rs:8263); with it, `Root:` is the named registry (tests/cli.rs:8275), the handoff in that registry records the worktree (tests/cli.rs:8291), the issue is claimed (tests/cli.rs:8294), main's and the worktree's `.blt` are unchanged (tests/cli.rs:8295-8296) |
| D2 mutant "remove `[ -z "${BLT_DIR:-}" ] &&`" | ran it: the test FAILED (assertion at tests/cli.rs:8272: crew refused); file restored |
| D3 init refusal names ignored `BLT_DIR` (CLI) | `init_names_ignored_blt_dir_when_it_refuses`: `blt init --no-hooks` in `proj/sub` with `BLT_DIR` set exits non-zero, stderr has the nesting refusal (tests/cli.rs:1399) and the `BLT_DIR=VALUE is ignored` line (tests/cli.rs:1400), nothing is created (tests/cli.rs:1401-1402); empty `BLT_DIR` gives no `BLT_DIR` text (tests/cli.rs:1407) |
| D3 over MCP | same test: `isError` true (tests/cli.rs:1415), text has both lines (tests/cli.rs:1416-1417), nothing created |
| D3 success path unchanged | `init_ignores_blt_dir` (exact stderr) and `mcp_uses_blt_dir` pass |
| D3 mutant "warning only on success" | ran it (the `Err` arm returned the error unchanged): the test FAILED at tests/cli.rs:1400; file restored |
| D4 | `sed -n 8050,8057p tests/cli.rs` shows `#[cfg(unix)]` once before `#[test] fn crew_follows_blt_dir` |

## Checks run

In /config/workspace/Billet-b24, after the last edit:

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked --lib --test cli`: exit 0 (lib 11 passed, cli 76 passed)
- `cargo +1.89 test --locked`: exit 0 (11 + 76 passed)

## Disputed

None.

## Unrelated problems recorded

- B33 (proposal): `blt init` nesting refusal says `existing registry at .blt`
  and does not say where the registry is. Same on `main`. Not changed here;
  the new test expects today's text.

Worktree: /config/workspace/Billet-b24
Branch: b24
Fingerprint: HEAD 5d66cb3a79a66b37095427013e5e15af3f9c3b1e diff 0baaba5adcb9 untracked e69de29bb2d1
