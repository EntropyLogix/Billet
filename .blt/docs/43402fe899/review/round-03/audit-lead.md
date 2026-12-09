# Audit: B115, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (`HEAD 2eaa02010578a80749787e84dedfa29e2c166ace diff ce5595b72f30 untracked e69de29bb2d1`) in `/config/workspace/Billet-b115`. Probes and mutants ran in copies under `/config/workspace/Billet/tmp/lead115r3/` with a temporary `HOME`, `XDG_CONFIG_HOME` and `XDG_STATE_HOME`.

## Findings

### lead-1 (P1) A failed read of the thread numbers gives two threads the same ID

- Where: `loop/bin/loop:9955-9956` (`nav_move`), `loop/bin/loop:9817-9818` (`nav_open`). Accepts audit-2 `2-2`.
- Problem: the last thread number comes from `sed … | sort -n | tail -n 1`; only the status of `tail` counts. When `sed` cannot read `open.md`, the number starts at `T1` even when `T1` exists. `nav_open` has the same read; the contract point added after round 02 covers `open` and `open.md`.
- Reproduce: notes with `general.api` (`T1`) and chapter `zed` with `zed.db` (`T1`). `move general.api zed` with a `sed` shim that exits 2 for `*/chapters/zed/open.md`: exit 0, `Moved thread general.T1 to zed.T1`, two `T1` rows in `chapters/zed/open.md`. `done zed.t1` without the shim marks both rows done. Then `open zed.db "z two"` with the same shim: exit 0, `Opened zed.T1`, a third `T1` row.
- Expected: when the numbers cannot be read, `move` and `open` refuse and change nothing; else the new thread gets the next free number.

### lead-2 (P1) A failed read after `topic` writes its file locks the notes

- Where: `loop/bin/loop:9752-9762` (`nav_topic`), `loop/bin/loop:9577-9580` (`nav_index`), `loop/README.md:628-630`. Accepts audit-2 `2-1` (the `topic` part).
- Problem: `topic` writes the new topic file and prints `Topic … added` before it makes the index. When that read fails, `nav_index` refuses and keeps the old `index.md`, but the new file stays. The layout check then counts a topic file that is not in `index.md` as foreign, so every command refuses.
- Reproduce: notes with `general.api` and chapter `zed`. `topic general.new` with an `awk` shim that exits 2 for `*/topics/new.md`: stdout `Topic general.new added`, then `cannot read …/topics/new.md; …/index.md did not change.`, exit 2; `topics/new.md` exists; `index.md` byte-equal. Without the shim, start, `show general.api` and `decide general.api x` all exit 2 with `the file …/topics/new.md was not made by blt-loop.` and `Next: blt-loop navigator place DIR`.
- Expected: no success line before the index is written; on the failure `topic` removes the new file and refuses; start and `show` work after. The README sentence at `:629-630` (`it refuses and changes nothing`) is true for the read before the first write only; it must match the behavior.

### lead-3 (P2) The tests do not catch three read checks of the index

- Where: `tests/cli.rs:32177-32255` (`loop_navigator_index_refuses_when_a_file_cannot_be_read`); `loop/bin/loop:9577-9580`, `:9610-9614`, `:9621-9625`. Accepts audit-2 `2-3` and adds two more.
- Problem: mutants in a copy that the named tests pass:
  - per-topic `grep -c` status check removed (audit-2 `2-3`; Devin showed it writes `open threads ` with no count when only that read fails);
  - chapter total `grep -c` status check removed (in a chapter with no topics nothing else reads `open.md`);
  - the refusal in `nav_index` removed (`nav_index_make … || :`): no test makes a read fail after the first write, so the late path is not tested (the handoff says so).
- Expected: a test fails for each of these three mutants: exit 2 and the old `index.md` bytes.

## Check of the extra report (audit-2)

- `2-1` (P1): reproduced. The `topic` part is `lead-2`. The `decide` part: with an `awk` shim that fails only on the third read of `topics/api.md` (the read after the write), `decide` exits 2 and keeps the new decision, `index.md` stays old (`decisions 1` while the file has 2). `show` and start work; the next write makes the index right. The contract point (refuse, keep the old index, never an index with empty counts) holds. Rejected as a change in this round; see "Scope question" in the decision.
- `2-2` (P1): reproduced; accepted as `lead-1`, extended to `open`.
- `2-3` (P2): reproduced by mutant; accepted in `lead-3`.

## Verified claims

- Round 02 D1 (index failure in `move`): `loop_navigator_move_refuses_when_an_index_cannot_be_made` passes. Mutants killed: `awk` failure ignored in `nav_index_make`; no target precheck in `nav_move`; target index failure not undone.
- Round 02 D2 (backups kept on a failed undo): `loop_navigator_move_keeps_the_backups_when_the_undo_fails` passes. Mutant killed: the target `open.md` backup not cleared after a failed restore. Code read: `nav_move_undo` (`:10024-10049`) and `nav_move_keep` (`:10051-10054`).
- Round 02 D3 (README prefix rule): `loop/README.md:605-610` names `topic`, `decide`, `open`, `done`, `show`, the forms of `move`, and start, `use`, `chapter`, `make`, `place` without a prefix. Text point; no mutant.
- Contract point added after round 02 (refuse and keep the old index): mutants killed for the precheck in each of `topic`, `decide`, `open`, `done`, and for the `awk` failure; three survivors are `lead-3`. The late read is `lead-2` and the `decide` part above.
- Old notes: a copy of the person's real notes, with no chapters: start, `show`, `topic`, `decide`, `open`, `done` (also lower case and unknown IDs), a bad topic name and an unknown topic give the same output as `main` except the usage line, and the files end byte-equal.
- Chapters on a copy of the real notes: `chapter port`, `topic port.plan`, `open port.plan`, `move general.rust-port port` gives `port.T2` after the existing `port.T1` and keeps the date; bare `T7` refuses with `Next:`; `done general.T7` says it moved to `port.T2`; `use port` and start print `Chapter: port (Rust port)`, the chapter list and only the `port` index and threads. The original notes did not change.
- Gates, run by me in the worktree: `sh -n loop/bin/loop`, `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked` (13 and 358 passed), `cargo +1.89 test --quiet --locked` (13 and 358 passed). All exit 0.
- `Contract notes`: none in the handoff and none needed.

## Not verified

- A real disk or permission fault between two reads in one command; the late-read cases above used shims.
- A failed write of `index.md` after `topic`, `decide`, `open` or `done` wrote their file (B113 has the same order). Not in this contract.
