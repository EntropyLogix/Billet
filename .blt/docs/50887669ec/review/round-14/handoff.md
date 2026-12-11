# Handoff: B129, round 14

## Summary

Stage 3 rework only. D1-D7 pass on Linux. The Windows build passes
Clippy. No push or CI run: B129 is in night mode.

## Changes

- `src/loop/navigate/batch.rs` locks navigator calls with the same real
  home before they read settings or notes. A short journal marks the
  batch as active or done. After a stopped call, the next call rolls
  back an active batch or cleans a done batch. Old files are renamed
  back, not copied.
- `src/loop/navigate.rs` reports failed topic list reads and checks each
  new thread ID before a move writes. A relative loop file path is
  opened from the registry root and printed as set.
- `src/loop/config.rs` reads only regular loop files. The batch renames
  an old pipe without reading it. `src/loop/json.rs` accepts a UTF-8 BOM.
- Tests add a Linux rename fault and lock check, five CLI cases, three
  release recordings and three written goldens.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: overlap | `tests/cli.rs:37134` and `:37188`: wait at the final rename, see `nav-blocked` from the other writer and from the topic reader, then check both topic rows or both project settings and no journal. |
| D1: stopped write | `tests/cli.rs:37242`: kill after the new topic exists and before the index rename. The next call sees the old index, no new topic or temp file, and a retry works. |
| D2: old files and links | `tests/cli.rs:37273`: fail the last index rename; exit 2, old files and mode `0640`, same device and inode as the hard link. Early refusals stay in `tests/cli.rs:36530` and `:36679`. |
| D2: new topic removed | `navigate/linux-late-index-write`: fail the index rename only after `topics/new.md` exists; exit 2, `files: {}`, old notes read, retry works. A copy that skips removing new files in rollback fails call 0 with `topics/new.md` in `files`. |
| D3: topics directory read | `navigate/unix-topic-list-read`: old topic and `topics/` mode `0300`; exit 2 names `topics`, `files: {}`. A readable empty list is covered by the recorded `navigate/make` case. |
| D4: named pipe | `tests/cli.rs:37324`: no pipe writer. Bounded shell and Rust calls give the same exit code, stdout, stderr, loop file and notes. |
| D5: BOM | Recorded `navigate/bom-config` and `navigate/bom-loop-file`: the project setting works; `place` keeps `invoke` and writes the new entry. |
| D6: relative loop path | Recorded `navigate/unix-relative-xdg`: run from `work/sub`; writes `work/rel/blt/loop.json`; a call at the root reads it; prints `rel/blt/loop.json`. |
| D7: all thread IDs fit | `navigate/move-thread-limit`: two threads and last ID `T9223372036854775806` refuse with no file change; `T9223372036854775805` allows both `T9223372036854775806` and `T9223372036854775807`. |
| Stage 3 hand-off | `tests/loop_golden.rs:991`; full Linux runs pass both the shell replay and the hand-off. Stage 3 goldens and prior shim changes from round 13 stay in place. |
| CI | Not run: the person set night mode for B129 from round 14. The tree `4dc8c1fd4969b08880df9914ed00958f06afe085` stays local. |

## Contract notes

- Written `navigate/linux-late-index-write`: a Rust rename fault after
  the first replacement tests E3 undo.
- Written `navigate/unix-topic-list-read`: the shell treats a failed
  directory read as an empty list. E3 requires refusal and no change.
- Written `navigate/move-thread-limit`: the shell can wrap the thread
  number. E3 requires refusal if the move does not fit.
- Prior written goldens and shim reasons are in the round 13 handoff.
  The name check and the read after a write need no tool fault case,
  as stated in the round 13 decision.
- The lock and journal cover calls with the same real home, including
  two projects that share settings. Other homes, other tools and power
  loss are not covered by this check.

## Checks run

- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked -q`: pass (13 + 23 + 433 + 18 tests).
- `cargo +1.89 test --locked -q`: pass (same counts).
- `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens`: new recordings from `v1.5.0`; no earlier recordings changed.
- `git diff --check HEAD`: pass. No install from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 975fc7341d53ccd5bd31b3aad537f54fc541306f diff 6fc53ad4ca60 untracked 7f6f4ba9565f
