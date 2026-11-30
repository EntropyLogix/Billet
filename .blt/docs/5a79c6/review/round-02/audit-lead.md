# Audit: B24, round 02 (lead)

## Verdict

changes needed: two P2 findings in `blt-crew` with a relative `BLT_DIR`
(lead-1, lead-2), two P3 test gaps or nits (lead-3, lead-4), one P3 init
message gap (lead-5).

## Code state

`Code:` line from crew: matches the handoff (HEAD 5d66cb3, diff 9305486e5ee5,
untracked e69de29bb2d1). The worktree HEAD is 5d66cb3; `main` is now at
de3ea38, so the branch needs `git rebase main` before integration (not a
finding).

The audit was interrupted once by a usage limit and continued in the same
session; all mutants listed below were run after the continuation or rerun
on a fresh copy.

## Findings

### lead-1 (P2) Crew's printed `cd ROOT && blt …` commands fail with a relative `BLT_DIR`

- Where: crew/bin/crew:117-125 (`locate`) and the `BLT=` commands it prints.
- Problem: crew exports an absolute `BLT_DIR` only in its own process. The
  person's or agent's shell keeps the relative value. After `cd ROOT` that
  value is resolved against ROOT, so the printed commands refuse or read
  another registry. Round-01 D1 required that the printed commands refer to
  the named registry.
- Reproduce (ran it, with the worktree's `blt` and crew): `git init` and
  `blt init --no-hooks` in `S/a` and `S/b`; `blt add "only in b" --approved`
  in `S/b`; from `S`: `BLT_DIR=b/.blt crew dev B1` prints
  `Read:  cd S/b && blt show B1`. Running that command with the same
  `BLT_DIR=b/.blt` prints `blt: BLT_DIR=b/.blt names S/b/b/.blt, which does
  not exist; …`.
- Expected: every blt command crew prints works, unchanged, in the shell that
  ran crew with that `BLT_DIR`, and reads the named registry.

### lead-2 (P2) Mutant "crew keeps the relative `BLT_DIR`" survives

- Where: crew/bin/crew:121-122; tests/cli.rs `crew_follows_blt_dir`.
- Problem: deleting `BLT_DIR=$registry` and `export BLT_DIR` leaves all
  tests passing (`cargo test --locked --test cli crew_` → 7 passed). The only
  relative value in the test, `../b/.blt` from `S/a`, names the same registry
  from `S/a` and from `S/b`.
- Reproduce: apply the mutant in a copy, run the command above.
- Expected: a test with a relative value that names another registry after
  `cd ROOT` (for example `BLT_DIR=b/.blt` from `S`) fails with this mutant.

### lead-3 (P3) Mutant "crew does the linked-worktree lookup also with `BLT_DIR`" survives

- Where: crew/bin/crew:109 (`[ -z "${BLT_DIR:-}" ] &&`).
- Problem: removing this condition leaves all tests passing (7 passed). Then
  crew refuses in a linked worktree of a bare repository, or with a missing
  main checkout, although `BLT_DIR` names a valid registry; `blt` does not.
- Reproduce: apply the mutant in a copy, run `cargo test --locked --test cli crew_`.
- Expected: a test runs crew with `BLT_DIR` from such a worktree and it
  succeeds.

### lead-4 (P3) Duplicate attribute

- Where: tests/cli.rs:8012-8013, `#[cfg(unix)]` twice on `crew_follows_blt_dir`.
- Expected: one attribute.

### lead-5 (P3) A failing `blt init` with `BLT_DIR` set does not say the variable is ignored

- Where: src/commands.rs `handle_init` (the `?` on `cmd_init` returns before
  the warning is added).
- Problem: the contract says `blt init` with `BLT_DIR` set says the variable
  is ignored; README.md and SPEC.md say it warns. When init refuses, the
  warning is missing, and a message like
  `blt: refusing to nest .blt under existing registry at .blt` can look as if
  it came from the registry `BLT_DIR` names.
- Reproduce (ran it): in a read-only directory,
  `BLT_DIR=/abs/p/.blt blt init --no-hooks` prints only
  `blt: create .blt: Permission denied (os error 13)`, exit 1; in
  `p/sub` under registry `p`, it prints only the nesting refusal.
- Expected: with `BLT_DIR` set, `blt init` states that the variable is
  ignored also when it refuses (CLI and MCP).

## Verified claims

- Gates in /config/workspace/Billet-b24: `cargo fmt --all -- --check` exit 0;
  `cargo clippy --locked --all-targets -- -D warnings` exit 0;
  `cargo test --locked` lib 11 passed, cli 73 passed.
- Mutants (each in a copy under the main checkout's ignored `tmp/`, source
  touched after restore so cargo rebuilds; copy deleted):
  - invalid `BLT_DIR` falls back to the search (`discover_raw`): killed (4
    tests, among them `blt_dir_refuses_invalid_values_without_fallback`).
  - `redirection` ignores `BLT_DIR` (no `Registry: … (from BLT_DIR)` in
    text show/check/start/hook): killed (5 tests).
  - init warning dropped: killed (`init_ignores_blt_dir`, `mcp_uses_blt_dir`).
  - empty `BLT_DIR` treated as set: killed (2 tests).
  - linked-worktree redirection checked before `BLT_DIR`: killed
    (`blt_dir_precedes_linked_worktree_redirection`, `crew_follows_blt_dir`).
  - directory that holds `.blt` accepted as a second form: killed
    (`blt_dir_refuses_invalid_values_without_fallback`).
  - `init` locks through `registry(cwd)` (follows `BLT_DIR`): killed
    (`init_ignores_blt_dir`).
  - dev's D1 mutant (`locate` ignores `BLT_DIR`): killed.
  - dev's D2 mutant (`registry` is `cwd/.blt`): killed (4 tests).
  - dev's D3 mutant (lexical `normalize`): killed.
- Read: crew test asserts `Root:`, the handoff under `S/b`, nothing under
  `S/a/.blt/docs`, `status` read-back, the linked-worktree run
  (tests/cli.rs:8015-8120); D2 tests (tests/cli.rs:1057-1066, 1269-1272,
  1410, helper 6265-6275 used by every `check --json` test); D3 test
  (tests/cli.rs:1180-1227); B23 note: the unlocated-worktree refusal points
  to `BLT_DIR` (tests/cli.rs:1300-1319).
- Probe: `BLT_DIR=f/../p/.blt` where `f` is a regular file is refused with
  the `BLT_DIR=VALUE … does not exist` message, as the OS refuses
  `ls f/../p`.
- Docs: README.md "Registry location", MCP example, `check --json` shape;
  SPEC.md `BLT_DIR` paragraph, linked-worktree paragraph, "Registry Check",
  acceptance list; crew/README.md "Worktrees" and "Layout" match the code,
  except the init warning (lead-5) and the printed commands (lead-1).

## Not verified

- Windows behavior (`resolve_os` falls back to lexical `normalize`): no
  Windows machine; rejected as a change in round 01.
