# Audit: B268, round 05 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B268`: `Code: matches the handoff (HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff 2a4c233453a3 untracked e69de29bb2d1)`. All work is not committed in the worktree (16 changed files). I changed nothing in the worktree; probes and mutants ran in `/tmp/b268r5.AdNM/` (own `HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`; a copy of the repository for mutants).

## Findings

### lead-1 (P1) The full test suite fails often: `loop_navigator_channel_empty_first_say_list_and_wait` has a race

- Kind: normal use
- Where: `tests/cli.rs:85290-85350` (`loop_navigator_channel_empty_first_say_list_and_wait`), assertion `tests/cli.rs:85315` (`waiter exited early`).
- Problem: the gate "full test suite" does not pass reliably. In the test, `founder-say` sends `hello` first; then `founder-wait` starts `inbox --wait`. This is the first use of `founder-wait`, with 1 message (20 or fewer), so by item 3 of the contract and round-03 D5 it shows `hello` and the wait ends at once (code read: `begin_listen` → `touch_seen_at` marks first use with an empty `read` map, then `run_read_at` finds `hello` with mark 0). The code is right; the test is wrong. It passes only when the `replier`'s `channel` list sees `founder-wait: listens now` before the waiter has ended. The handoff says this test failed once "under load"; it fails also with no load.
- Reproduce: `cargo test --locked -q` in the worktree: `FAILED. 1033 passed; 1 failed` (this test). Then `cargo test --locked -q --test cli -- --exact loop_navigator_channel_empty_first_say_list_and_wait` 8 times alone: 4 failed, each with `waiter exited early (exit status: 0): stdout=founder-say (...): hello`.
- Expected: the test is not timing-dependent and still checks round-03 D5 (a writer that starts in a channel with 20 or fewer messages loses none of the 25 later replies and shows no `older messages not shown` line). For example, the wait output may end with `hello`, or the waiter starts before any message. The test passes 20 of 20 alone and in two full suite runs.

### lead-2 (P3) No test for the third path of D1: `cruise --wait` after the run ended

- Kind: forced failure
- Where: `src/loop/cruise.rs:1304` (`read_ended_run`); test `loop_navigator_cruise_waits_keep_next_line_on_bad_own_channel_files` (`tests/cli.rs:85489`).
- Problem: case group of round-04 D1 (channel error from `begin_listen` in the three cruise waits). The code is right on all three paths (probe below), but no test runs the `read_ended_run` path. A mutant that puts back the old `map_err(|e| io::Error::other(e.message()))` only at line 1304 is not caught by the new test (it passes). The handoff says this openly.
- Reproduce: probe test in the copy: `wait_setup`, `channel DIR`, `navigate cruise ID` (`CRUISE_GATE=dev`), `navigate cruise stop`, `navigate channel`, write `{not valid json` into the own `WRITER.json`, then `navigate cruise --wait --wake off`. Result: code 2, `blt-loop: the channel file P has a bad record (has a bad state).` and `Next: check or fix P`; the file stays. With the mutant at line 1304: `no Next` (probe fails); `loop_navigator_cruise_waits_keep_next_line_on_bad_own_channel_files` passes.
- Expected: one test (or one more step in the existing test) runs `cruise --wait` after the run ended with a bad own `WRITER.json` and checks the `Next:` line with the file and that the file is unchanged.

## Verified claims

Gates (run by me, code as in `Code:`):
- `cargo fmt --check`: ok. `cargo clippy --locked -q --all-targets -- -D warnings`: ok. `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: ok.
- `cargo test --locked -q`: unit 14 and 123 pass; cli `1033 passed; 1 failed; 1 ignored` (lead-1). Handoff claim "`cargo test` all pass": not confirmed.

Items of the round-04 decision:
- D1: `listen_refusal` (`src/loop/cruise.rs:3011-3016`) keeps `error.next()`; used at `:777`, `:894`, `:1304`. Test `loop_navigator_cruise_waits_keep_next_line_on_bad_own_channel_files` passes and checks `Next:` with the file for `cruise --wait` and attached `cruise`, and `machine-id` for `cruise --wait`, files unchanged. The `read_ended_run` path: checked by a probe (above), right; no test (lead-2). The command refuses (the decision allows this when the refusal has the `Next:` line). Done.
- D2: `own_state_reason` (`src/loop/navigate/channel.rs:459-465`) takes off the `Warning: PATH ` prefix; `run_read_at` returns no warnings with the own state error. Probe (two projects, bad own `WRITER.json`): `say`, `inbox`, start, `cruise` paths: one line `blt-loop: the channel file P has a bad record (has a bad state).`, then `Next: check or fix P`, no `Warning:`; `navigate channel` (list, exit 0): one `Warning: P has a bad state` line. Test `loop_navigator_channel_bad_own_state_and_unreadable_jsonl` checks one line and no `Warning:` for `say`, `inbox`, `inbox --wait`. Done.
- Earlier case groups on this path (round-03 D4 refuse with `Next:` and keep the bad file; round-03 D7 bad `machine-id`): probe and the D1 test show the bad file stays byte for byte on all paths I ran. No change.
- Contract notes CA1-CA4: handoff says done in earlier rounds, no change in this round; code of round 05 does not touch them. No finding.

Mutants (copy in `/tmp/b268r5.AdNM/mut`, only the named tests run):
- M1 (D1) old `map_err` at `cruise.rs:777` (`wait_for_reason`): killed by `loop_navigator_cruise_waits_keep_next_line_on_bad_own_channel_files`.
- M2 (D1) old `map_err` at `cruise.rs:894` (`wait_cruise`): killed by the same test.
- M3 (D1) old `map_err` at `cruise.rs:1304` (`read_ended_run`): not killed by that test; killed by my probe (lead-2).
- M4 (D2) `own_state_reason` returns the warning with its prefix: killed by `loop_navigator_channel_bad_own_state_and_unreadable_jsonl`.
- M5 (D2) `run_read_at` returns the snapshot warnings with the own state error: killed by the same test.

## Not verified

- macOS and Windows runs: only Linux tests and the Windows clippy check ran here.
- Whether other tests of the suite have the same kind of race: only this one failed in my run; a few more full runs would show it.
