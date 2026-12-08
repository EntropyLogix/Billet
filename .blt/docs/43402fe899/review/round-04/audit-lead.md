# Audit: B115, round 04 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (`HEAD 10beaa0c7cc2ccc02d249145d860144674104808 diff f6072556e29d untracked e69de29bb2d1`) in `/config/workspace/Billet-b115`. No other auditor reports this round (the person chose no extra auditor).

## Findings

None.

## Verified claims

- **Round 03 D1 (refuse when the thread numbers cannot be read).** Read `loop/bin/loop:9779-9784` (`nav_next_thread`, `sed` status checked, refuses before any write), callers `:9837` (`nav_open`) and `:9975` (`nav_move`). Test `tests/cli.rs:32275` read: exit 2, empty stdout, exact refusal, `nav_files` byte-equal, no ID twice, then `general.T2` and `zed.T2`, `zed.T3`. Mutants: M1 (drop the `sed` status check) killed by that test; M2 (`nav_move` counts the source `open.md`, not the target) killed by `loop_navigator_move_transfers_topic_and_open_threads` and the D1 test; M10 (first number, not the largest) killed by the move test. Probe: forced failure of every `sed`, `awk`, `grep`, `mv`, `cat`, `mktemp`, `sort`, `tail` call of `open general.release Later` and of `sed`…`cp` calls of `move general.rust-port port` on a copy of the person's notes with a chapter (shim fails call N, N = 1 up to the last call): a failed `sed` read refuses with no change. See "Out of scope" for `sort`/`tail`.
- **Round 03 D2 (`topic` does not lock the notes).** Read `loop/bin/loop:9746-9777`: `added` after the index write; `nav_topic_drop` on a failed index make and on a failed index write. Test `tests/cli.rs:32335` read: exit 2, no `added`, no `topics/new.md`, `index.md` and all notes byte-equal, then start, `show` and `topic` work. Mutants: M3 (print `added` before the index write) killed by 6 tests; M4 (no drop when the index cannot be made) killed by the D2 test; M5 (no drop when the index write fails) survives, see "Out of scope". Probe: every `sed`, `awk`, `grep`, `mv`, `cat`, `mktemp`, `rm` call of `topic general.newt` failed in turn: each refusal left the notes byte-equal (also for the failed index write, so the M5 path works), start, `show` and `decide` exit 0 after, no temp files.
- **Round 03 D3 (test each read check of the index).** Read `nav_index_make` (`loop/bin/loop`, per-topic `grep -c` and total `grep -c` status checks, `awk` status) and `nav_index` (refuses, old index kept). Test `tests/cli.rs:32380` read. Mutants: M6 (drop the per-topic `grep -c` check), M7 (drop the total check), M8 (`nav_index` ignores a failed make) each killed only by `loop_navigator_index_checks_each_read`; M9 (a failed topic read counts 0) killed by 4 tests.
- **Person's decision (no D4).** Probe of `decide`, `open`, `done` with every later `awk`, `grep`, `mv`, `cat`, `mktemp` call failed: when only the read or write after the write fails, the command keeps its write, refuses, keeps the old `index.md`, and start, `show` and the next `decide` work (the next write makes the index again). No lock, no duplicate ID.
- **README sentence.** `loop/README.md:628-634` read; it matches the probes.
- **Old notes, no chapters.** The same 12 commands (start, `show`, `topic`, `decide`, `open`, `done`, refusals) on two copies of the person's notes with the `main` script and with the worktree script: output equal except the new usage line; the notes are byte-equal after.
- **Normal use with chapters.** On a copy: `open`, `move general.rust-port port`, `done general.T7` (gives `Next: blt-loop navigator done port.T2`), `move port.rust-port general`, `open`: thread IDs unique in both `open.md` (`general.T9`, `T10`, `T11`; `port.T1`-`T3`), moved threads marked, start shows `Chapter: general (project-wide notes)`, `use port` shows `Chapter: port (Rust port)`.
- **Role text.** `loop/roles/navigator.md` has no example chapter names (grep for the design's example names: none).
- **Gates, run in the worktree.** `sh -n loop/bin/loop`: ok. `cargo fmt --all -- --check`: ok. `cargo clippy -q --locked --all-targets -- -D warnings`: no output. `cargo test -q --locked`: 13 and 361 passed. `cargo +1.89 test -q --locked`: 13 and 361 passed.

## Out of scope (agreed with the person: shim-only cases go to B129)

- A failed `sort` or `tail` in `nav_next_thread` gives no last number, so `open` and `move` give `T1` again (probe: `sort` call 2 and `tail` call 1 make a second `T1`). Needs a shim; `sed` (the read) is checked as D1 asked. Noted on B129.
- A failed `rm` in `move` leaves `*.bak.*`, `move.log.*` or `*.append.*` files in the notes directory; start still works. A failed `grep` in a name check gives a wrong name message. Noted on B129.
- M5: no test covers the drop when the index write fails in `topic`; the probe shows the code works. Noted on B129 for the port goldens.

## Not verified

None.
