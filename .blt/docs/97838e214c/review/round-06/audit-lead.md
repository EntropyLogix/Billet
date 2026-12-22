# Audit: B247, round 06 (lead)

## Verdict

accepted

## Code state

The header `Code:` line says the worktree matches the handoff (`HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 11519c636b3a untracked 296fd6a2a27f`). `git status --short` in `/config/workspace/Billet-b247` shows the 19 changed files and the untracked `src/loop/navigate/channel.rs`. The closer must commit `channel.rs` with the change (blt-loop fingerprint warning in the handoff). I changed nothing in the worktree; build and test output went only to its ignored `target/`. Probes ran with copies of the worktree binaries and fresh `HOME` directories under the default `TMPDIR` (shared notes must be outside every Git work tree). Mutants ran in a copy at `/tmp/tmp.F4xLTiX60C/b247/copy`, with its own test build (checked: the test binary runs the copy's `blt-loop`, not the worktree's). All of these are removed at the end.

## Findings

All three are rare cases. The product code meets the contract in normal use.

### lead-1 (P3) No test catches a wrong lock order for cross-notebook moves

- Kind: normal use (two moves at the same time, rare)
- Where: `src/loop/navigate/edits.rs:1761` (`if source_dir <= destination_dir`) and the same order in `move_cross_chapter` (`src/loop/navigate/edits.rs:2039-2043`); tests `loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`, `loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward`.
- Problem: Contract, "Atomicity": "Cross-notebook moves lock canonical paths in sorted order". Mutant `M28` (always lock the source first: `if true {`) passes the move test. With `M28`, six `move general.tN shared:general` and six `move shared:general.sN general` in one project at the same time: 1 of 12 moves ended, 11 hung until `timeout 20` stopped them (deadlock). The real code: all 12 moves ended with exit 0, every topic in its new notebook, 8 decisions in the shared notebook with no number twice, and no journal or temporary file left.
- Reproduce: apply `M28` in a copy, `cargo test --locked --test cli loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover -- --exact` passes; run the 6 + 6 parallel moves above with the mutant binary.
- Expected: A test runs cross-notebook moves in both directions at the same time between the same two notebooks and fails when the lock order is not sorted (for example by a time limit).

### lead-2 (P3) `say` sends the record, then exits 2 when the cursor cannot be written

- Kind: forced failure
- Where: `src/loop/navigate/channel.rs:335-350` (`write_atomic(&path, &raw)` first, then `cursor_lock` and `write_cursor`).
- Problem: When the cursor directory cannot be written, `say` appends the record to `channel.jsonl` and then prints `blt-loop: cannot write channel cursor: Permission denied (os error 13).` with exit 2. The person or navigator sees a failure and may send the text again, so other projects get it twice. The append itself is whole (contract "Each edit, channel append ... is whole or absent"), but the result says it was not sent.
- Reproduce (probe): `chmod 555 ~/.state/blt-loop/navigator/channels`, `navigate say "ro-state"` → exit 2 with the message above; the last line of `channel.jsonl` is `{"...","seq":19,"text":"ro-state",...}`.
- Expected: Either the cursor lock and directory are checked before the record is written (failure means nothing was sent), or `say` prints `Message N sent` and names the cursor problem separately.

### lead-3 (P3) A cursor file with other content is read as 0, so all foreign records are printed again

- Kind: forced failure (file not made by the tool)
- Where: `src/loop/navigate/channel.rs:235-240` (`read_cursor` returns `0` for any text that is not a number).
- Problem: When a cursor file holds other content (for example `xyz`), every reader starts from sequence 0 and prints all foreign records again, against "prints each foreign record once". It gives no message about the bad file.
- Reproduce (probe): after reading all records, write `xyz` into both cursor files; `navigate inbox` in project B printed all 10 records of project A again.
- Expected: A cursor file that is not a number is a named refusal with a repair `Next:` line, like a malformed channel record.

## Verified claims

### Gates (run by me)

- In the worktree: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (14, 0, 80, 896 passed / 1 ignored CLI, 23, 0, 0); `cargo +1.89 test --locked -q` exit 0 (same counts).
- No comment lines in the added Rust code (`git diff HEAD -U0 -- src` and `channel.rs`).

### Round-05 decision

- D1 (P1, `say` cursor): read `src/loop/navigate/channel.rs:338-349`: the cursor stays at its old value when a foreign record after it is unread, else it moves past the new record. Probes: A says, B says, B `inbox` printed `from A`, a second B `inbox` printed nothing, A `inbox` printed `from B`; after A2, B2, A3 (no reads between), B's start printed `Unread foreign messages: 2` with A2 and A3, and A's `inbox` printed B2. 6 + 6 parallel `say` with an `inbox --wait` of A running: the wait printed all six B records, A's later `inbox` printed none of them again, B's `inbox` printed all six A records, `channel.jsonl` had 17 lines. The new test asserts the B inbox at `tests/cli.rs:76462-76470` and the per-project burst at `tests/cli.rs:76666-76707`. Mutant `M1` (`if false && has_unread_foreign_before`) is caught at `tests/cli.rs:76564`.
- D2 (P3, four tests): each mutant from round 05 is now caught: `L1` as `M2` (drop `real.starts_with(other)`) fails `["shared", ".../outside-project-notes/child"]` in `loop_navigator_shared_setup_refusal_config_and_compatibility`; `L11` as `M4` (`unwrap_or("free")`) fails at `["say", "needs permission"]: Message 1 sent`; `L12` as `M5` (no shared early return in `Nav::git`) fails at `tests/cli.rs:76528`; `L20` (write the setting before setup) fails at `tests/cli.rs:75436`. The exact overlap message is asserted at `tests/cli.rs:75317-75322`.

### Contract notes

- CA1 (handoff: done): the setup test asserts the start and load shared section `shared notes are not readable.` with `Next: blt-loop navigate shared DIR` and a later project edit (`tests/cli.rs:75391-75420`); mutant `M30` (no shared branch for a missing directory in `need_dir`) passes, but it is not reachable: `shared_setting` refuses an unreadable directory first (`src/loop/navigate.rs:1549-1562`), checked by the probe below. Probe: shared directory renamed away → `inbox` refused with `shared notes are not readable.` and the repair line; start printed the project section and the same shared lines.
- CA2 (handoff: done): probe with the project paused: `topic shared:p` worked; `topic local2` and `move general.local shared:general` refused with the pause message and `Next: blt-loop navigate resume`. Mutant `M12b` (no pause check in a cross-notebook topic move) is caught (`["move", "general.proj-only", "shared:dest"]` succeeded).

### Mutants (one per behavior point; in the copy, one at a time, only the test for that point)

| Point | Mutant | Result |
| --- | --- | --- |
| Overlap: shared inside project notes | `M2` | caught (setup test) |
| Git work-tree refusal | `M3` skip the check | caught (`tests/cli.rs:75305`) |
| Nearest existing ancestor for a missing path | `M31` check the missing path itself | caught (setup test) |
| `talk` default `ask` | `M4` | caught |
| Shared edits skip the commit path | `M5` | caught (`tests/cli.rs:76528`) |
| `shared: false` named refusal | `M6` refused shown as not configured | caught (`tests/cli.rs:75261`) |
| Refused setup leaves the loop file | `L20` | caught (`tests/cli.rs:75436`) |
| Start unchanged with no `shared` key | `M19` print the shared section for a missing key | caught (`tests/cli.rs:75221`) |
| `find -- TEXT` project search | `M7b` keep `--` in the project text | caught (`tests/cli.rs:75797`); first form `M7` was the same as the real code |
| Later `shared:` word stays project | `M8` route on the last word | caught (`tests/cli.rs:75791`) |
| Per-project shared current chapter | `M9` key without the project root | caught (`tests/cli.rs:75783`) |
| Bare shared topic uses the current chapter | `M10` always `general` | caught (`tests/cli.rs:75770`) |
| `use shared:` writes per-project state, not notes | `M35` | caught (`tests/cli.rs:75764`) |
| `shared:` prefix on labels | `M11` thread label without prefix | caught (`tests/cli.rs:75772`) |
| `shared:` prefix on `Next:` commands | `M32` | caught (`tests/cli.rs:75915`) |
| Pause blocks cross-notebook project edits | `M12b` | caught; first form `M12` was the same as the real code (shared meta has no pause) |
| Cross-notebook decision renumbering | `M13` keep old numbers | caught (`tests/cli.rs:76090`) |
| Chain refusal | `M14` no chain check | caught |
| Thread-link refusal, open thread | `M15` | caught |
| Chapter refusal for an outside redirect | `M16` | caught |
| Moved `thread_ids` owners | `M17` | caught (`tests/cli.rs:76261`) |
| `move decision` cross refusal | `M18b` | caught (`tests/cli.rs:75858`); first run `M18` used the move test, where this point is not tested |
| Sorted lock order | `M28` | survived: lead-1 |
| Pair rollback when the second apply fails | `M29` drop the first rollback | survived, but not a fault: the pair journal stays and the next command's recovery rolls it back, which the contract allows ("recoverable old or new state") |
| Readers skip own records | `M20` | caught (`tests/cli.rs:76556`) |
| Failed output leaves the cursor | `M21` write the cursor before output | caught (`tests/cli.rs:76877`) |
| Wait retries after a lost race | `M22` exit after any wake | caught (`tests/cli.rs:76768`) |
| Wait holds no lock while polling | `M23` hold the cursor lock | caught (`tests/cli.rs:76729`) |
| Wait drains unread records first | `M33` | caught (`tests/cli.rs:76923`) |
| Sender ID is the canonical root | `M24b` sender = basename | caught (`tests/cli.rs:76556`) |
| Monotonic sequence | `M25` step 2 | caught (`tests/cli.rs:76549`) |
| Single-line text | `M26` | caught (`tests/cli.rs:76936`) |
| Cruise wakes on a new foreign record | `M27` | caught (`tests/cli.rs:77047`) |
| `say` keeps unread foreign records | `M1` | caught (`tests/cli.rs:76564`) |

No mutants for text points (help, usage, README, navigator role text, cruise question 10). The only change to the start snapshot is the navigator role text and question 10 (diff read); it is Basic English and matches the contract.

### Full-round cases

- files: missing, unreadable, not made by the tool, empty: checked by a probe. Missing shared directory (CA1 above). Empty `channel.jsonl`: `inbox` printed nothing, then `say` sent `Message 1`. Missing shared `index.md`: `topic shared:q` refused with `... was not made by blt-loop.` and `Next: blt-loop navigate shared DIR`; start printed `shared notes could not be read.` with the same line (project notes give the same first message, so this is old behavior). `chmod 000` on shared `topics`: named refusal, exit 2. A cursor file with other content: lead-3.
- a tool or command failing in the middle of a change: all or nothing: checked by a probe. Cursor directory read-only during `say`: lead-2. After 12 parallel opposite cross-notebook moves no journal or temporary file was left. `M29` and the pair-journal test cover a failure between the two notebooks.
- parallel work: checked by a probe. Other loops: 6 + 6 parallel `say` with a running `inbox --wait`, and 12 parallel opposite moves (lead-1 for the test). Other issues changing main: `main` moved from `da586d9` to `3e13f3f`. In a clone in a temporary directory, the work rebased onto `3e13f3f` with conflicts only in `tests/snapshots/loop/navigate/place/expected.json` and `tests/snapshots/loop/navigate/start/expected.json` (both sides add navigator role text). With the branch side of these two files, `cargo test --locked -q` passed 910 CLI tests; only these two snapshot cases failed. The closer merges both role-text additions into the two snapshots at rebase.
- the repository: checked by a probe. A renamed project root has no `navigator` entry, so shared commands refuse with `shared notes are not configured.` and the `Next:` line (same as project notes today); a renamed shared directory gives `shared notes are not readable.`. Nested checkouts and paths inside `.git` are refused by the setup test (`tests/cli.rs:75296-75309`, mutant `M3`). Long histories: not used here, because the work-tree check reads no history.
- the system: long paths checked by a probe (three 120-byte path parts: set up, exit 0). Another OS, another Git version and a file system that ignores letter case: not used here, because this machine has only Linux and one Git; Windows is checked only by the Windows clippy gate.
- a run started again or stopped in the middle: checked by a probe. While `inbox --wait` polled, `topic shared:w1` and `inbox` of the same project ended at once; after `kill -9` of the wait, B's `say` and A's `inbox` worked and printed `after kill`.

### Normal use (probes)

`topic`, `decide`, `open`, `close thread` with `shared:` worked and printed `shared:` labels; `find shared:IPv6` printed `decision shared:general.net 1`; `find -- shared:IPv6` and `find foo shared:IPv6` searched project notes; `find shared:` refused with `Next: blt-loop navigate find shared:TEXT`; `move general.local shared:general` renumbered the decision to the next shared number (2); `move decision shared:general.net 1 general` refused with `cannot move decision across notebooks`; `config --show` printed the path and `Talk: free`.

## Not verified

- Native Windows and macOS runs, another Git version and a case-insensitive file system (needs such a machine).
- A real `SIGKILL` between the two journal renames of a cross-notebook move (the timing cannot be hit by a probe; the pair-journal test injects the failure instead).
