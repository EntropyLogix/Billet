# Decision: B24, round 01

## Verdict

changes needed

## Changes

### D1 (P2) `blt-crew` follows `BLT_DIR`

- Change: when `BLT_DIR` is set and not empty, crew takes its registry root
  from it instead of from Git and the upward search: the root is the
  directory holding the `.blt` that `BLT_DIR` names (resolved as `blt`
  resolves it, relative values against the current directory). Crew's
  `Root:` line, every crew document it creates or reads (`$ROOT/$DOCS/...`),
  and the `cd ROOT && blt …` commands it prints then refer to that registry.
  An invalid `BLT_DIR` is refused with `blt`'s own refusal (crew must not
  fall back to the registry found from the current directory). The code
  location (`Worktree:`, the fingerprint) still comes from Git in the current
  directory. Unset or empty `BLT_DIR` behaves exactly as now. Document it in
  crew/README.md and in the README.md "Registry location" section.
- Where: crew/bin/crew `locate` (crew/bin/crew:96-125) and its callers;
  crew/README.md; README.md; SPEC.md if it describes crew's root.
- Done when: a test runs crew from a directory holding another registry
  (and from a linked worktree) with `BLT_DIR` naming a registry with the
  issue; `dev ID` prints `Root:` as the named registry's directory, creates
  the handoff under the named registry's `docs/`, creates nothing under the
  current directory's `.blt/docs`, and `status ID` reads it back; an invalid
  `BLT_DIR` makes crew exit non-zero with the `BLT_DIR=VALUE` message and
  no file created; the existing crew tests still pass with `BLT_DIR`
  removed. The mutant "`locate` ignores `BLT_DIR`" must be killed.
  Reproduction from the audit (lead-3): `git init` and
  `blt init --no-hooks` in `S/a` and `S/b`, `blt add "only in b" --approved`
  in `S/b`, then from `S/a` `BLT_DIR=S/b/.blt crew dev B1` today prints
  `Root: S/a` and creates `S/a/.blt/docs/<id>/review/round-01/handoff.md`.

### D2 (P3) `check --json` always names the registry

- Change: `check --json` (CLI and the MCP `check` tool) always prints an
  object that names the absolute path of the registry it read and holds the
  problem list, for example `{"registry": "/abs/.blt", "problems": [...]}`,
  with and without `BLT_DIR` and in a linked worktree. The person decided
  this changes the JSON shape also without `BLT_DIR`. Text `check` is
  unchanged. Fix the SPEC.md sentence "`show`, `check`, and `start` (text,
  JSON, and `--hook-json`) identify the registry …" so it states exactly
  what each command's text and JSON output carry, and update every place in
  SPEC.md and README.md that documents the `check --json` shape.
- Where: src/commands.rs `cmd_check` (src/commands.rs:2025-2060); SPEC.md
  "Installation And Project Discovery" and the `check` JSON description;
  README.md; tests that parse `check --json` (tests/cli.rs:236-305, 1857,
  3403, 3809, 4228 and others).
- Done when: tests assert the `registry` field equals the absolute registry
  path for a plain checkout, from a subdirectory, with `BLT_DIR` from an
  unrelated directory, and from a linked worktree, and that `problems`
  carries the existing items; an MCP `check` call asserts the same field. The
  mutants "`registry` omitted when `BLT_DIR` is unset" and "`registry`
  always the current directory's `.blt`" must be killed.

### D3 (P3) Resolve `BLT_DIR` the way the operating system does

- Change: a `..` in `BLT_DIR` that follows a symbolic link must be resolved
  against the link's target, as the operating system resolves the path, not
  removed lexically. A value whose OS path does not exist is refused with
  the existing `… names PATH, which does not exist` message naming
  `BLT_DIR` and its value. The `Registry:` line keeps printing an absolute
  path. A `.blt` that is itself a symbolic link stays refused.
- Where: src/store.rs `named_registry` (src/store.rs:436, using `normalize`
  from src/store.rs:138).
- Done when: a unix test creates `S/real/x`, a link `S/link -> S/real/x`, and
  a registry at `S/proj/.blt`; `BLT_DIR=S/link/../proj/.blt blt ready`
  is refused naming the value, and with a registry at `S/real/proj/.blt`
  the same value uses that registry. Today the first case exits 0 and reads
  `S/proj/.blt` (lead-1). The mutant "lexical normalization restored" must
  be killed.

## Rejected points

| Point | Reason |
| --- | --- |
| Windows behavior of `BLT_DIR` (audit-lead "Not verified") | Not reproduced; no evidence of a defect. Not a change for this round. |

## Decided by the person

- `check --json`: the person chose that it always names the registry
  ("nie mamy skryptow - mozemy zmieniac"; "nie musi dzialac jak wczesniej"),
  so the JSON shape changes also without `BLT_DIR` (D2).
- `blt-crew` and `BLT_DIR`: the person chose to add it to B24 (D1).
- The B24 description was updated with both decisions (`blt show B24`).

## Sources

- .blt/docs/5a79c6/review/round-01/handoff.md
- .blt/docs/5a79c6/review/round-01/audit-lead.md (lead-1 → D3, lead-2 → D2,
  lead-3 → D1)
- No other auditor reports existed for this round.
