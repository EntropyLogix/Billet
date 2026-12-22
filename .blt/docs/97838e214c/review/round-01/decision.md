# Decision: B247, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Read and advance shared channel messages on ended cruise runs

- Change: Update `ended_run_read` (and its call sites in `attempt`) in `src/loop/cruise.rs` so reading the final output of an already-ended cruise run uses the same shared-channel read, output and cursor-advance operation as `wait_cruise` (including `SharedDir::Unavailable` and `ChannelError` output before `Next: none`, and advancing the cursor only after complete output).
- Where: `src/loop/cruise.rs:544-570`, `src/loop/cruise.rs:1502-1507`, `src/loop/cruise.rs:1581-1589`, `tests/cli.rs`
- Done when: A CLI test finishes a cruise run in the background before `blt-loop navigate cruise` is called while a foreign channel message is unread, verifies `blt-loop navigate cruise` prints the `--- shared messages ---` section before `Next: none`, and verifies a follow-up `blt-loop navigate inbox` is empty.

### D2 (P1) Emit runnable find --full Next commands when search text starts with shared:

- Change: Fix `Nav::find` and `prefix_find_arg` so a shortened project search whose text starts with `shared:` emits `Next: blt-loop navigate find -- <TEXT> --full`, and a shortened shared search always prepends one outer `shared:` prefix to the search argument even when `<TEXT>` itself starts with `shared:`.
- Where: `src/loop/navigate/views.rs:910-916`, `src/loop/navigate.rs:129-141`, `src/loop/navigate.rs:156-163`, `tests/cli.rs`
- Done when: CLI tests run `find -- shared:literal` on a closed project decision and `find shared:shared:ops.other` on a closed shared decision, execute each emitted `Next:` command, and confirm each returns the full matching note from the right notebook (`gate-2`).

### D3 (P2) Allow cross-notebook moves when removed decisions left stale chain or replaced_by entries

- Change: Update cross-notebook decision-chain checking and rewriting in `src/loop/navigate/edits.rs` so `move` and `move chapter` refuse with `cannot move with cross-notebook decision chain` only when a replacement edge or shared chain root connects a moved decision with an existing unmoved decision. Handle removed predecessors and removed `replaced_by` targets without panicking, preserve chain links among moved decisions that shared a removed chain root, and drop stale chain entries to non-existent decisions.
- Where: `src/loop/navigate/edits.rs:113-145`, `src/loop/navigate/edits.rs:1765-1785`, `src/loop/navigate/edits.rs:2069-2089`, `tests/cli.rs`
- Done when: CLI tests verify cross-notebook topic and chapter moves succeed after `remove decision` on a replaced predecessor or replacing successor when no unmoved decision shares the chain, preserve chain membership when two moved decisions shared a removed root, and still refuse when a moved decision and an existing unmoved decision share a removed chain root (`gate-3`).

### D4 (P2) Use shared repair Next commands and suppress stderr leaks on empty or invalid shared directories

- Change: Ensure `navigate shared DIR`, `print_shared_start`, and addressed shared commands never emit project-only `Next: blt-loop navigate make` or `Next: blt-loop navigate place DIR` for shared notebook paths, never leak `deny` stderr during `navigate` or `navigate load`, and emit a named shared refusal with `Next: blt-loop navigate shared DIR` when the configured shared directory is empty (`State::Empty`) or contains unmanaged/corrupt files (`gate-4`).
- Where: `src/loop/navigate.rs:770-775`, `src/loop/navigate.rs:924-928`, `src/loop/navigate.rs:1020-1039`, `src/loop/navigate.rs:1461-1476`, `src/loop/navigate.rs:1650-1677`, `src/loop/navigate.rs:2018-2111`, `tests/cli.rs`
- Done when: CLI tests verify `navigate shared DIR` on a directory with a foreign file, `navigate` / `navigate load` (with empty stderr) and `navigate topic shared:x` on both a corrupt shared directory and an empty shared directory all emit a shared refusal with `Next: blt-loop navigate shared DIR` and never suggest `make` or `place DIR`.

### D5 (P2) Add tests for active cruise wake, live concurrent reader + inbox --wait termination, and secondary-first pair recovery

- Change: Expand `tests/cli.rs` to test: (1) `navigate cruise` actively waiting on a running role and waking promptly when another project runs `navigate say`, (2) `navigate inbox --wait` terminating cleanly on a subsequent foreign message while a real concurrent reader process (`inbox`) races on an earlier foreign message, and (3) `Scope::recover_pair` rollback and forward commit when recovery is triggered by locking the secondary notebook first (`!pair.primary`).
- Where: `tests/cli.rs:75914-76191`
- Done when: The new tests pass under `cargo test --locked` and `cargo +1.89 test --locked`, kill mutants `M11c` (`src/loop/cruise.rs:332`) and `M13` (`src/loop/navigate/batch.rs:668`), and pass all README gates (`gate-5`).

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None.

## Sources

- Contract: `cd /config/workspace/Billet && blt show B247` (hash `5ea468d82035951d`).
- Architecture: `.blt/docs/97838e214c/architecture.md`.
- Contract audit: `.blt/docs/97838e214c/contract-audit.md`.
- Handoff: `.blt/docs/97838e214c/review/round-01/handoff.md`.
- Gate audit: `.blt/docs/97838e214c/review/round-01/audit-gate.md`.
