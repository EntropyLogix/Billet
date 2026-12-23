# Audit: B268, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B268` printed `Code: matches the handoff (HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff aa898b2b7ed9 untracked e69de29bb2d1)`. The audit read `/config/workspace/Billet-b268` as a diff against its base `8fd4aff` (`git diff HEAD`). `main` is now at `9dc5687`; that commit is not in this branch and is not part of this audit.

## Findings

### lead-1 (P1) The new cruise channel test fails about half of the runs, so the full test suite is red

- Kind: normal use
- Where: `tests/cli.rs:84955-84962` (`loop_navigator_cruise_channel_separate_listen_and_two_waits`, panic at `tests/cli.rs:84961`, `second cruise did not end`)
- Problem: The handoff says the full suite was not run again after the last edits. Run here: `cargo test --locked -q` failed with exit 101 (`cli`: 1026 passed, 1 failed). The same test alone failed 5 of 10 runs (`cargo test --locked -q --test cli loop_navigator_cruise_channel_separate_listen_and_two_waits`): each failed run waits the full `LONG_LIMIT` of 120 s (finished in 123-124 s), each passing run ends in 4-6 s. So the second cruise run does not end at all in a failed run; it is not only slow. The machine load average was about 20-36 during the runs. A README gate (the full test suite) is not passed.
- Reproduce: in `/config/workspace/Billet-b268`, run the command above 10 times; about half fail at `tests/cli.rs:84961` after 120 s.
- Expected: the test passes in every run, also on a loaded machine. If the second cruise hangs because of product code (for example a lock or listen guard of the ended `cruise --wait` before it, see 2-2), fix that code; if the test waits for a state that may not come, fix the test. Then the full suite passes.

### lead-2 (P2) An older copy of a writer's own file makes new messages invisible to every reader, with `read all`

- Kind: rare system
- Where: `src/loop/navigate/channel.rs:752-756` (`say_as` numbers from the last line of its own file), `src/loop/navigate/channel.rs:632-639` (`read_snapshot` takes `n > mark` only)
- Problem: When an older copy of `WRITER.jsonl` comes back (a sync tool, a Git checkout of an older commit), `say` numbers the next message from the shorter file and so gives it an `n` that readers have already marked read. Readers never show it, give no warning, and `navigate channel` says `read all`. The README now says channel files are safe to bring together with Git or another sync tool (`loop/README.md:829-831`).
- Reproduce (probe, own `HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, two repositories `a` and `b` on one channel, `talk free`): `a` runs `navigate inbox`; `b` says `one`; copy `b`'s `.jsonl`; `b` says `two`, `three`; `a` runs `inbox` (shows all 3); put the copy back; `b` says `NEW-after-rollback` (`Message 2 sent`); `a` runs `inbox`: nothing, exit 0; `navigate channel` in `a`: `- b: seen ..., read all`.
- Expected: not in the contract text; see the decision (rejected point, for the person).

**Verdicts on the report of auditor 2**

| Finding | Verdict | Evidence |
| --- | --- | --- |
| 2-1 (P1) | accepted | Probe: after `projA` says `m1`, `m2` and `projB` has not read them, `navigate channel` in `projA` prints `- projB: ..., read all`; after `projB` says 3 and reads all, it prints `- projB: ..., 3 not read`. Code: `read_snapshot` counts `own_state.read` per writer (`channel.rs:632-639`), not the `read` map of that writer. |
| 2-2 (P1) | accepted | Case 1 by probe: with 40 messages of about 3000 bytes unread, `navigate inbox` in `a` piped to `sleep 8`; `navigate say urgent` in `a` took 6.0 s (blocked on `WRITER.lock` until the reader went away). Case 2 by code: `wait_return` takes `WRITER.lock` in `with_read` (`channel.rs:803`) and then `cruise.read.lock` in `print_peeked_in_run` (`engine.rs:225`); `wait_end_return` and `ended_run_read` take `cruise.read.lock` in `take_cruise_end` (`engine.rs:1899`) and then `WRITER.lock`. Lock order is reversed; not run as a race here. |
| 2-3 (P1) | accepted | Code: `wait_unread` calls `with_read` every 50 ms (`channel.rs:840-858`) and `with_read` writes all warnings to stderr on each call (`channel.rs:806-808`), while it holds `WRITER.lock`. Contract item 3 asks for one warning line. |
| 2-4 (P1) | accepted | Code: a bad own `WRITER.json` gives an empty `object` and `read` (`channel.rs:439-450`); `touch_seen` (`channel.rs:874-883`, first step of `writer_status` and `begin_listen`) and `say_as` (`channel.rs:780-782`) write that back with no warning, so read marks and unknown fields go (contract item 2: a writer keeps unknown fields). `read_writer` returns no warning on a read error that is not a missing file (`channel.rs:376-378`). |
| 2-5 (P2) | accepted | Probe: `founder` says `hello` in an empty channel; `replier` says 25; `founder` runs `inbox`: last 20 and `5 older messages not shown`. Contract item 3: only at the very first use of a channel. Same case group as round-02 D8 (first-use tracking). |
| 2-6 (P2) | accepted | Probe: `navigate channel FILE` exits 0, then `navigate channel` exits 2 (`Not a directory`); `navigate place DIR` onto the channel DIR exits 0; `navigate channel NEW_DIR` does not make it, and `channel_dir_for_root` returns `Unavailable` when it is not a directory (`navigate.rs:541-546`). |
| 2-7 (P2) | accepted | Probe: `machine-id` set to `LINUX-bad`: `say` prints `Message 1 sent` and writes `LINUX-bad.709837.*`, which `navigate channel` does not list (also not as `(you)`). A line with `"by":"bogus"` shows as `linux-aaa.123456 (...): bad-by`, exit 0, no warning. Code: `&random[..3]` of a hex claim ID (`channel.rs:181`). |
| 2-8 (P2) | accepted | All 10 channel CLI tests have `#[cfg(unix)]` (read at each test); the unit tests in `channel.rs` only test IDs, names and `read_snapshot` on plain files. `Done when` asks for Linux, macOS and Windows. |
| 2-9 (P3) | accepted | `git diff HEAD -- src/loop/help.rs`: `rename topic [CHAPTER.]TOPIC NEW` became `rename topic CHAPTER NEW`. |
| 2-10 (P3) | accepted | Probe: fresh `inbox` prints `6 older messages not shown` after the 20 messages; fresh start prints it before them. |

## Verified claims

- Gates in `/config/workspace/Billet-b268`: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked -q` exit 101 (`blt` 14 passed, `blt-loop` 121 passed, `cli` 1026 passed and 1 failed, see lead-1). Windows clippy: not run again here; auditor 2 reports exit 0.
- Previous decision (round 02), each item:
  - D1, D2, D3, D4, D10, D13, D16, D17: done; tests named in the handoff exist; auditor 2 killed a mutant for each with the named test (`audit-2.md`), and the lead read those tests. D4 is done for read marks, but the lock it holds over output is 2-2.
  - D5: done for stray names; the same group goes on in 2-7 (an own machine ID that is not a valid writer ID).
  - D6, D7, D9, D12, D14, D18: done (tests and texts read; `loop/README.md:827-831`, `loop/roles/navigator.md` have the two-machine and no-proof rules). D9 is done for the list; the same warning path repeats in `inbox --wait` (2-3).
  - D8: not fully done: a first use with an empty channel (2-5).
  - D11: not fully done: no test of what other writers have read (2-1), no Windows run of the store (2-8).
  - D15: done for the own writer; the read facts on that line are wrong (2-1).
- Contract notes: CA1, CA2, CA3, CA4 are `done` in the handoff with reasons. CA1 has the gap 2-5; CA3 has the lock gaps 2-2 and 2-3. No contract note is missing.
- Later round, case groups of the fixes:
  - First-use tracking (D8): `say` first, list first, start first, empty first (by test), empty channel then more than 20 (probe: 2-5).
  - Read marks after output (D4): broken pipe (by test); slow reader (probe: 2-2); idle wait with a bad file (code: 2-3).
  - Bad files (D5, D9): stray names (by test); bad own state (code: 2-4); bad `by` (probe: 2-7); older copy of a writer file (probe: lead-2).
  - Names (D6): checkout hashes of paths that differ only at the end: a script computed the first 6 hex characters of the hash for 56,354 paths `/home/user/work/proj` plus 1 to 3 characters; no two were the same.
  - Two machines and clocks: order is by time, read marks by `n` (code `channel.rs:665-670`, test `loop_navigator_channel_signatures_and_order` for an older time that comes later); Windows rename: `write_atomic` (`channel.rs:298-314`) renames over the file and returns the error with no retry, as the architecture risk says; Rust readers open files with share-delete, so not tested.
- Mutants (copy in the project `tmp/`, deleted after):
  - CA4 (one machine ID for concurrent first commands): `hard_link` changed to `rename` and the ID not read back: killed by `loop_navigator_channel_machine_id_and_concurrent_first_use` (`tests/cli.rs:84395`, exit 101).
  - Item 2 and Done when (many `say` lose nothing, numbers 1..N): the writer lock in `say_as` removed: killed by `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` (`tests/cli.rs:83938`, exit 101).
  - Other points: mutants of auditor 2 (`audit-2.md`), or checked by probe (2-1, 2-2, 2-5, 2-6, 2-7, 2-10, lead-2), or text points (D14, 2-9).

## Not verified

- The cause of lead-1 (product hang or test wait). Logs of the stuck second cruise run in a failed test run would confirm it.
- 2-2 case 2 as a real hang: shown by lock order in the code only. Two cruise readers started with `pause_before_end_lock` timing would confirm it.
- Runs on macOS and Windows.
