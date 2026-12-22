# Decision: B247, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Keep literal `--` text in `find` and emit runnable literal `--` Next commands

- Change: In `src/loop/navigate.rs`, strip a leading `--` in `find` only when the raw argument after `find` is `--` and the joined text after it begins with `shared:`. Do not strip `--` when it appears after `shared:` routing, and do not change existing project searches whose text does not begin with `shared:`. In `shared_command` and `Nav::find`, make sure a shortened shared search for text `--` keeps the `shared:` target and a shortened project search for text `--` emits a runnable `Next:` command.
- Where: `src/loop/navigate.rs:129-180`, `src/loop/navigate.rs:228-239`, `src/loop/navigate.rs:2778-2787`, `src/loop/navigate/views.rs:909-917`, `tests/cli.rs`
- Done when: CLI tests prove: `find shared:-- foo` on shared notes with `dash -- foo shared text` and `plain foo` matches only the dash decision; `find shared:--` searches shared notes for `--` or prints `No notes match.` instead of the usage refusal, and if shortened its `Next:` command keeps `shared:` and runs; `find -- shared:literal` still searches project notes for `shared:literal`; `find -- marker` searches project notes for `-- marker`; `find --` searches project notes for `--`; and the shortened `Next:` command from a closed project match for `--` runs and shows the full note.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None.

## Sources

- Contract: `cd /config/workspace/Billet && blt show B247` (hash `b2e9211933917da5`).
- Architecture: `.blt/docs/97838e214c/architecture.md`.
- Contract audit: `.blt/docs/97838e214c/contract-audit.md`.
- Handoff: `.blt/docs/97838e214c/review/round-02/handoff.md`.
- Gate audit: `.blt/docs/97838e214c/review/round-02/audit-gate.md`.
