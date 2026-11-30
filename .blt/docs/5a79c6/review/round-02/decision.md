# Decision: B24, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Crew's printed commands work with a relative `BLT_DIR`

- Change: when `BLT_DIR` is set, every `blt` command that crew prints (the
  `cd ROOT && blt …` text in `Read:`, the instructions, and the `Next:`
  lines) must read the registry `BLT_DIR` names when the person or agent runs
  it unchanged in the shell that ran crew, also when the value is relative.
  Today crew makes the value absolute only in its own process, so after
  `cd ROOT` a relative value is resolved against ROOT. Choose the way (for
  example, print the absolute value in the command); document it in
  crew/README.md where it says the printed commands are `cd ROOT && blt ...`.
  Unset or empty `BLT_DIR` must print exactly what it prints now.
- Where: crew/bin/crew `locate` (crew/bin/crew:117-128) and the places that
  use `$BLT`; crew/README.md "Worktrees".
- Done when: a test creates registries in `S/a` and `S/b`, an issue in
  `S/b`, runs `BLT_DIR=b/.blt crew dev ID` from `S`, takes the printed
  `blt show` command, runs it with `BLT_DIR=b/.blt` in the environment, and
  it succeeds and shows the issue from `S/b`; and `BLT_DIR=b/.blt crew
  status ID` from `S` reads the handoff back. The mutant "crew does not
  replace `BLT_DIR` with the absolute path" (delete `BLT_DIR=$registry` and
  `export BLT_DIR`) must be killed; today it survives (lead-1, lead-2).
  Reproduction: from `S`, `BLT_DIR=b/.blt crew dev B1` prints
  `cd S/b && blt show B1`, and that command with `BLT_DIR=b/.blt` prints
  `blt: BLT_DIR=b/.blt names S/b/b/.blt, which does not exist; …`.

### D2 (P3) Test crew with `BLT_DIR` from a worktree that has no usable main checkout

- Change: no product change expected. Add a test that runs crew with a valid
  `BLT_DIR` from a linked worktree of a bare repository (or one whose main
  checkout is missing); crew must use the named registry and not refuse.
- Where: tests/cli.rs, next to `crew_follows_blt_dir`.
- Done when: the test passes, and the mutant "remove
  `[ -z "${BLT_DIR:-}" ] &&` at crew/bin/crew:109" is killed; today it
  survives (lead-3).

### D3 (P3) `blt init` says `BLT_DIR` is ignored also when it refuses

- Change: with `BLT_DIR` set and not empty, `blt init` states
  `BLT_DIR=VALUE is ignored; …` also when init fails (for example nesting
  under an existing registry, or a directory that cannot be written), in the
  CLI and over MCP. Successful init and unset or empty `BLT_DIR` are
  unchanged.
- Where: src/commands.rs `handle_init`.
- Done when: a test runs `blt init --no-hooks` with `BLT_DIR` set in a
  subdirectory of an existing registry: it exits non-zero, stderr holds both
  the nesting refusal and the `BLT_DIR=VALUE is ignored` text, and nothing
  is created. The mutant "warning only on success" (today's code) must be
  killed (lead-5).

### D4 (P3) Remove the duplicate attribute

- Change: one `#[cfg(unix)]` on `crew_follows_blt_dir`.
- Where: tests/cli.rs:8012-8013.
- Done when: the attribute appears once (lead-4).

## Rejected points

| Point | Reason |
| --- | --- |
| Windows behavior of `BLT_DIR` (audit-lead "Not verified") | No evidence of a defect; rejected already in round 01. |
| Branch is based on 5d66cb3, `main` is at de3ea38 | Not a defect of this round; rebase with `git rebase main` at integration, as AGENTS.md says. |

## Decided by the person

No new decisions in this round. Decisions from round 01 still hold:
`check --json` always names the registry; `blt-crew` follows `BLT_DIR`.

## Sources

- .blt/docs/5a79c6/review/round-02/handoff.md (round-01 D1, D2, D3: done and
  verified, see audit-lead "Verified claims")
- .blt/docs/5a79c6/review/round-02/audit-lead.md (lead-1, lead-2 → D1;
  lead-3 → D2; lead-5 → D3; lead-4 → D4)
- No other auditor reports existed for this round.
