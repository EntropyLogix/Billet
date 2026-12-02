# Audit: B47, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 26b362600dd3, diff d2bbfcd7aee8, untracked e69de29bb2d1). Audited in `/config/workspace/Billet-b47` as the diff against `main` plus changes not committed.

## Findings

### lead-1 (P3) README and SPEC still say that `proposed` is where an issue is defined

- Where: `README.md:60-61` (status table), `SPEC.md:176-182` (second point of "Issue Workflow").
- Problem: the contract says `proposed` is only for an idea that is not thought through yet, and `add` creates `open`. The README table still says `proposed` is "definition: the contract is being worked out" and `open` is "the contract is agreed". SPEC.md still says "`proposed` is where an issue is defined. Discussion and analysis happen while the issue is `proposed`" and "`approve` means the contract is agreed". The changed lines next to them (README.md:67-71, SPEC.md:170-174, 186-188) give the new meaning, so each document now says two different things.
- Reproduce: `sed -n 58,72p README.md`; `sed -n 168,192p SPEC.md`.
- Expected: the README table and the SPEC point describe `proposed` as an idea that is not thought through yet and `open` as work the person wants, the same as the changed lines.

## Verified claims

- Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy -q --locked --all-targets -- -D warnings` exit 0, no output; `cargo test -q --locked`: 11 + 154 passed, 0 failed.
- Item 1, `add` creates `open` and `add --proposed` creates `proposed`: probe in an empty registry: `blt add plain` gives `open` with history `approved`, listed by `blt ready`; `blt add idea --proposed --dep B1` gives `proposed` with empty history; `claim` refuses it with `awaits approval`. Code: `src/commands.rs:1849-1873`. Mutants (tests `lifecycle`, `readiness`, `mcp_cli_parity`, `mcp_protocol`):
  - `--proposed` ignored (status always `open`): caught, 2 tests fail.
  - plain `add` without the `approved` history entry: caught, 1 test fails.
  - `--proposed` with the `approved` history entry: caught, 1 test fails.
  - Unchanged copy: 4 passed.
- Item 2, `--approved` removed: probe `blt add z --approved` exits 2 with `blt: unknown option --approved`; MCP `tools/list` gives `add` properties `body, dep, priority, proposed, title`; test `tests/cli.rs:3087-3093` checks the MCP refusal. No mutant: a removed argument has no likely partial break.
- Item 3, texts: read in the diff. `src/commands.rs` help and option text, `src/mcp.rs:107`, `src/instructions.rs:15,17`, `README.md:67-71,320,455,470`, `SPEC.md:170-174,379-380,389-391,636-639`. Tests with exact text: `tests/cli.rs:2647`, `2717-2729`, `2962`, `6878-6890`. `git grep` outside `.blt` and `tests` finds no `--approved` and no "stays a proposal". No mutants: text points.
- Item 4, `approve` and `revise`: their code is not changed (diff of `src/commands.rs` touches only `add`); `tests/cli.rs:4426` approves a `--proposed` issue.
- Item 5, tests: every `--approved` call is replaced; proposals use `--proposed`.
- Handoff "Disputed":
  - Crew texts (`crew/roles/dev.md`, `architect.md`, `designer.md`, `crew/bin/crew:1921`) now say `add ... --proposed`. Without it these roles would create `open` work from found work, which breaks item 3 ("an agent adds work it found itself with `--proposed`"). In scope.
  - Plain `add` writes the `approved` history entry, as `add --approved` did before. Not named in the contract; it keeps `approve` and `add` the same.
  - `crew/roles/dev.md:8` "Commit, push or tag only when the person asks" has the same meaning as the old line.
  - Worktree `/config/workspace/Billet-b47`: required by AGENTS.md.

## Not verified

- Shell completion: `src/completion.rs` builds options from `ARGS_ADD`, so `--proposed` follows from the spec; no probe of the completion output was run.
- Until B46 is done, `blt-crew designer`, `architect` and the contract audit still work only on `proposed` issues (`crew/bin/crew:1897-1899`), so a new issue needs `--proposed` or `blt revise` to use them. This is B46 scope, not a B47 break.
