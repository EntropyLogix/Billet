# Handoff: B47, round 01

## Summary

`blt add` now creates an `open` issue with the `approved` history entry, as
`approve` does. `blt add --proposed` (MCP: `"proposed": true`) creates a
`proposed` issue with no history. `--approved` is removed from CLI and MCP and
is refused. All texts that told agents to use `--approved`, or to add found
work with a plain `blt add`, now say `--proposed`. The person chose to skip the
designer (asked in this session: "Nie, implementuj").

## Changes

- `src/commands.rs`: `ARGS_ADD` argument `approved`/`--approved` renamed to
  `proposed`/`--proposed`; `handle_add` makes `open` + `approved` history by
  default and `proposed` with empty history on `--proposed`; synopsis
  `add TITLE [--proposed] ...`, description `add issue (open by default)`,
  option text and help details.
- `src/mcp.rs`: `add` tool description names `proposed`.
- `src/instructions.rs` (`blt start`, SessionStart and MCP text): person-asked
  work uses `blt add TITLE --body TEXT`; found work and new blockers use
  `blt add TITLE --body TEXT --proposed`.
- `README.md`: status paragraph, command synopsis, quick start (no `approve`
  step), blocker example `--proposed`, release example without `--approved`.
- `SPEC.md`: issue workflow, `revise` meaning (idea not thought through),
  agent rules for found work and blockers, lifecycle test plan.
- `crew/roles/dev.md`, `crew/roles/architect.md`, `crew/roles/designer.md`,
  `crew/bin/crew` (proposal role header): proposals use `add ... --proposed`.
  `dev.md` line "Do not commit, push or tag unless the person asks" became
  "Commit, push or tag only when the person asks" to stay under the
  350-word test limit (`crew_review_loop`, tests/cli.rs:7272).
- `tests/cli.rs`: helper `add` and all old `--approved` calls use plain `add`;
  every test that needs a proposal uses `--proposed`; text assertions follow
  the new texts; new assertions for the refused old flag.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `blt add` creates `open` | tests/cli.rs:4410-4424 (`lifecycle_transition_matrix` via `lifecycle_lists_and_release`): `--json list` gives `("added as approved","open")`; tests/cli.rs:4427 history of plain `add` is `["approved"]`, same as after `approve` (4428) |
| 1. `blt add --proposed` creates `proposed` | tests/cli.rs:4401 and 4425 no history, 4410-4424 status `proposed`; tests/cli.rs:4603 (`readiness_rows_status`) row `proposed` shows `Ready: no — status proposed`; tests/cli.rs:3310 (`mcp_cli_parity_all_tools`) MCP `"proposed":true` equals CLI `--proposed` |
| 2. `--approved` removed, no old forms | tests/cli.rs:4404-4409: `blt add "old flag" --approved` exits 2 with `blt: unknown option --approved`; tests/cli.rs:3087-3093 (`mcp_protocol_transport`): MCP `"approved":true` gives `-32602 unknown argument "approved"`; `git grep -n -- "--approved" -- ':!.blt'` finds only SPEC.md:639 (states it is refused) and these two tests |
| 3. help | tests/cli.rs:6878-6890 (`every_command_contract`): exact `blt help add` page with `[--proposed]`, `open by default`, `--proposed` option text |
| 3. MCP tool | tests/cli.rs:2962 (`mcp_tools_list_dispatcher_consistency`): exact `add` description with `proposed` |
| 3. `blt start` / SessionStart / instructions.rs | tests/cli.rs:2684, 2720, 2728 (`start_covers_workflow_rules_in_order`): exact sentences for found work and blockers with `--proposed`; text, `--json` and `--hook-json` compared to the same workflow |
| 3. README.md | tests/cli.rs:2647 (`init_keeps_antigravity_on_agents_without_a_hook`): README contains the new paragraph; README.md:320, 455, 470 read by hand — not verified by a test |
| 3. SPEC.md | SPEC.md:171-174, 189, 379, 389, 636-639 read by hand — not verified by a test |
| 4. `approve` / `revise` keep meaning | code of `approve`/`revise` not changed (`git diff main -- src/commands.rs` touches only `add`); tests/cli.rs:4426 `approve` of a `--proposed` issue still works; `revise` text in SPEC.md:189 and README.md:67-71 says it is for an idea not thought through |
| 5. tests updated | `cargo test -q`: 154 passed, 0 failed (run twice) |

## Checks run

- `cargo fmt --check`: OK
- `cargo clippy -q --all-targets -- -D warnings`: exit 0, no output
- `cargo test -q`: 11 + 154 passed, 0 failed, run twice

## Disputed

- Crew texts (`crew/roles/*.md`, `crew/bin/crew`) are not named in item 3,
  but they told agents to add found work and proposals with plain
  `blt add`, which after item 1 would create `open` work. I changed them to
  `--proposed` to keep their meaning. The auditor may judge this out of scope.
- `blt add` without `--proposed` writes the `approved` history entry. The
  contract does not say this; it keeps the former `add --approved` behaviour
  and SPEC.md:171-172 says so.
- AGENTS.md asks for a linked worktree per issue, so the work is in
  `/config/workspace/Billet-b47` on its own branch, not in the main
  checkout that crew first named. The person also asked for this in the
  session.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b47
Branch: b47-add-issues-as-open-by-default
Fingerprint: HEAD 26b362600dd318865c7dd81fdb6f0b2d41c3ca39 diff d2bbfcd7aee8 untracked e69de29bb2d1
