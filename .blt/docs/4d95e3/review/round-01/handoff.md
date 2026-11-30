# Handoff: B30, round 01

## Summary

Subtasks are removed from `blt` and blt-crew. Every issue is top-level and
numbered; the on-disk format has no `parent` field and no dotted keys, with
no read tolerance or migration. Docs, `blt start` text, crew roles and tests
follow the new model (ordinary issues plus `blt dep add`). By the person's
decision in this session, the `parent: null` line is also removed from every
tracked file of this repository's own `.blt` in the B30 branch.

## Changes

- `src/issue.rs`: `Issue.parent` removed, `number` is `u64` (always
  positive), `KEYS` has no `parent`; `valid_key` accepts only six-hex keys;
  `Reference::Number(u64)` without a dotted suffix; `handle(prefix, number)`;
  `number: null` and any `parent` line are refused (unknown key).
- `src/names.rs`, `src/ident.rs`: no root key or dotted handle logic.
- `src/domain.rs`: `eligibility` takes only the blocker resolver; no
  ancestor deferral, no `deferred_by`, no `subtasks`, no
  `Unresolved::Subtask`; `bypassed()` removed.
- `src/check.rs`: no child index, `descendants`, `unresolved_descendants`;
  problem kinds `MissingParent` and `UnresolvedReference` removed (the
  latter could only come from ancestors or descendants once they are gone).
- `src/commands.rs`: `add --parent`, `next_child`, `tree` command (CLI,
  MCP tool, help, examples), approval/revise cascade and `subtree`, the
  subtask branch of `update --number`, `parent` in show text/JSON and in the
  Markdown snapshot, `deferred_by`/`subtasks` in readiness JSON; forced
  claim history is `claimed --force[ by NAME] bypassing blockers IDS`.
- `src/instructions.rs`: `blt start` text teaches separate issues plus
  `blt dep add` instead of subtasks.
- `src/text.rs`, `src/store.rs`: unit fixtures without dotted IDs/`parent`.
- SPEC.md, README.md: subtask rules, `tree`, `parent`, `deferred_by`,
  `subtasks` removed; new "no subtasks" rule, on-disk rule for `parent` /
  `number: null` / dotted keys, and acceptance check for them.
- TESTING.md: no change needed; it names no subtask family or row (the
  readiness rows live in `tests/cli.rs`).
- crew: `roles/splitting.md` deleted; subtask points removed from `dev.md`,
  `lead.md`, `architect.md` (step 5 now: split large work into separate
  proposals linked with `dep add`), `designer.md`; `tree` removed from
  `common.md`; `## Subtasks` removed from `templates/architecture.md`;
  `bin/crew` no longer reads `.parent`, walks ancestors, prints `tree` or
  `--parent`; `crew/README.md` updated.
- `tests/cli.rs`: subtask tests removed (`child_numbering_and_tree`,
  `subtasks_inherit_their_parents_approval`, readiness group `subtasks`,
  ancestor and descendant rows, damage kinds `MissingParent` and
  `UnresolvedReference`, `tree` in lists/parity/text fields/completion);
  damaged-registry base is flat; new legacy-format damage cases; parity
  helper `issue_ids` now maps generated keys (it only matched an old `B-`
  file form, so new top-level keys were never mapped).
- `.blt/open/*.md`, `.blt/closed/*.md` (32 tracked files): only the line
  `parent: null` removed. `cd /config/workspace/Billet-b30 &&
  BLT_DIR=$PWD/.blt target/debug/blt check` → `registry is clean`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. no `--parent`, `tree`, MCP tool | `every_command_contract`, help pages without `subtask`/`--parent`/`tree`: tests/cli.rs:6625; `mcp_tools_list_dispatcher_consistency` tests/cli.rs:2748 (tools = `command_names()`), read tools list tests/cli.rs:2749; probe: `blt tree B1` → `blt: unknown command tree`, exit 2; `blt add x --parent B1` → `blt: unknown option --parent`, exit 2 |
| 1. no dotted keys or handles | `numbers_follow_the_configured_prefix` tests/cli.rs:8573 (`B1.1`, `1.1`, `KEY.1` are usage errors); `keys_references_and_handles` src/issue.rs:904, src/issue.rs:923; `format_kinds_accept_exactly_their_grammar` src/text.rs:354 |
| 1. number always positive | `frontmatter_scalars_are_strict_and_name_the_field` (`number: null` refused, names the field) src/issue.rs; damage case `legacy number null` tests/cli.rs:4923 |
| 1. no readiness reason / JSON field for subtasks; no `deferred_by` | `readiness_table` tests/cli.rs:4599 (JSON `readiness` compared whole, keys `ready, deferred_until, unresolved, blockers`; every key set by some row); combined row `deferred and blocked` tests/cli.rs:4380; `list_sort_by_creation_date` whole-row JSON |
| 1. no approval/close/deferral cascade | `lifecycle_transition_matrix` (approve/revise print one line and change one file); `readiness_table` deferred rows |
| 1. forced claim names only blockers | `readiness_table` history check tests/cli.rs:4561 |
| 1. no `parent` in JSON | `mcp_cli_parity_all_tools` tests/cli.rs:3076 (show JSON compared CLI vs MCP); `list_markdown_writes_a_snapshot_outside_the_registry` (no `Parent:` fact) |
| 1. no check problems about descendants | `damaged_registry_by_problem_kind` tests/cli.rs:6032 iterates `ProblemKind::ALL` (37 kinds, `MissingParent`/`UnresolvedReference` gone) |
| 2. `parent` line / dotted key invalid, `check` reports it | damage cases `legacy parent null` tests/cli.rs:4903, `legacy parent key`, `legacy number null` tests/cli.rs:4923, `legacy dotted key` tests/cli.rs:4933 (file `.blt/open/KEY.1.md`): each is reported by `check` as unreadable with hint, skipped once by `list`/`ready`, refused by `show`/`claim`/`update`, `check` changes no byte; codec level src/issue.rs:875 |
| 3. SPEC.md, README.md | `git diff 10982e9 -- SPEC.md README.md`; `grep -niE 'subtask|parent|dotted|ancestor|descendant|\btree\b'` leaves only the new "no subtasks" rule and the legacy-format rule |
| 3. `blt start` text | `start_covers_workflow_rules_in_order` tests/cli.rs:2555 (new tokens in order; `subtask` and `--parent` absent, tests/cli.rs:2618) |
| 3. MCP descriptions | tool descriptions come from `COMMANDS`; `tree` and `parent` removed there; parity test above |
| 3. crew | `crew_has_no_subtask_rules` tests/cli.rs:6922 (no `splitting.md`; no `subtask`, `--parent`, `splitting`, `ancestor`, `blt tree`, `` `tree` `` in crew README, SKILL, bin, roles, templates); `crew_review_loop` tests/cli.rs:7005 (no role output names subtasks; dev of the approved proposal lists its own design and architecture) |
| 4. tests follow TESTING.md | subtask tests and rows removed or rewritten as listed above; legacy format is a member of the Damaged registry family, not a separate test |

## Checks run

- `cargo fmt --check` → clean.
- `cargo clippy --locked --all-targets -- -D warnings` → no warnings.
- `cargo test --locked` → 11 unit + 74 integration tests pass. On `main`
  (10982e9): 11 + 76. Time on a built tree: branch 5.2 s and 5.4 s, `main`
  5.5 s (one more `main` run took 11.8 s because it rebuilt).
- Manual probe of the new binary: `tree`, `--parent`, `B1.1` refused with
  exit 2 (see Evidence).

## Disputed

None. Notes for the lead and the person:

- `deferred_by` is removed from readiness JSON: it existed only for
  deferral inherited from an ancestor and would always be `null` now.
- `main` moved after the branch was cut (7924c48 adds/changes
  `.blt/open/1154ad.md`, `50581f.md`, `6433a1.md`, `781d99.md`). After
  `git rebase main`, remove `parent: null` from those files again (and from
  any issue created meanwhile): `sed -i '/^parent: null$/d'
  .blt/open/*.md .blt/closed/*.md`. Until the new `blt` is installed, the
  installed `blt` cannot read files without `parent`, so the merge and the
  install go together.
- Other registries (person's decision: after the work is finished, not in
  B30): EntropyFX 458 files and AnomalyProtocol 328 files only need the
  `parent: null` line removed; Forge has 15 files and one real subtask,
  `Forge/.blt/open/88e14c.1.md`, which a person converts to an ordinary
  issue or closes.
- My manual probe ran in the linked worktree, so `blt add a` went to the
  main checkout's registry and created `.blt/open/2c985d.md`. I removed that
  file; the main registry is clean again (`blt check` → `registry is clean`).

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b30
Branch: b30-remove-subtasks
Fingerprint: HEAD 10982e9d5bcedd40896c8e5b97c02ea01b77d07f diff b01f327f2048 untracked e69de29bb2d1
