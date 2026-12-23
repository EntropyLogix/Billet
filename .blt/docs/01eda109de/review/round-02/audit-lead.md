# Audit: B282, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 546a5199959261110bb9c8069823bfa324d91a0a, diff b4426618bb49, untracked e69de29bb2d1). The branch is on `main` (546a519); I read `git diff` in `/config/workspace/Billet-b282` (all changes are not committed).

## Findings

### lead-1 (P3) A mutant on `seq <= last_seq` lives: no test has `seq` equal to the last

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:176` (`parse_line`); test `tests/cli.rs:83396-83408` (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`)
- Problem: the test for a repeated `seq` writes `seq` 1 after `good_channel`, which has more than one record, so `seq` is less than the last, not equal. A mutant `seq < last_seq` passes the test. The case group: `seq` equal to the last record. The gap is old: the same test is on `main` (`git show main:tests/cli.rs`, line 83317) and the check was `seq <= last_seq` there too; this round changed only the `seq == 0` part of that line (D3).
- Reproduce: in a copy of the worktree, change `if seq <= last_seq {` to `if seq < last_seq {` in `channel.rs`, run `cargo test --locked --test cli loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit -- --exact`: 1 passed.
- Expected: a channel record whose `seq` equals the last `seq` is refused with `seq is not greater than the last`, and a test asserts it.

## Verified claims

- D1 / point 4: `loop/roles/navigator.md:188-200` (diff read) has `` `--profile` gives the agents of all roles; `--role` changes only the roles it names.`` before `` `--role` takes those names for a role``; `` `--role` keeps the other roles`` is gone; the `Changed:` sentence keeps `--profile starts again with that profile and only the --role options of the same command`. The rest of the point has the same words, only new line breaks. `tests/cli.rs:57375-57389` checks order, absence and the `Changed:` sentence; same at `:57518-57532`; both navigator snapshots have the new sentence (grep).
- D2: `grep -rn notebook src/ | grep '"'` finds only the hook input key `notebook_path` (`save.rs:655`) and calls of the internal `notebook_label`, which prints addresses, not the word. All 10 refusals now say `project notes` and `shared notes`. Meaning: `check_decision_chains` and the thread link checks are called only from `move_cross_topic` and `move_cross_chapter` (`edits.rs:1839`, `:2097`; `navigate.rs:2919-2922`), so `would link project notes and shared notes` is true at each place. Asserts at `tests/cli.rs:82314-82324`, `:82584`, `:82598`, `:82610`, `:82618`, `:82799` read the new texts.
- D3: `channel.rs:169-178`: `seq` 0 or not a `u64` gives `seq is missing or not a whole number from 1`; `seq is not greater than the last` needs `seq >= 1` and `seq <= last_seq`, so only after a record. Tests at `tests/cli.rs:83352-83408` cover `seq` 0 as the only line, `seq` 0 after good lines, `seq` -1 and a repeated `seq`, each with exit 2, `bad record` and `Next: check or fix`.
- D4: `navigate.rs:1803-1806` shows `talk is ask.` when `talk` is not `free`, set or not. `tests/cli.rs:80349-80364` asserts it with `talk` not set and with `talk ask`; `Next: blt-loop navigate say --allow` stays.
- Other rows of the handoff table: same text as round 01 (diff read), checked there for meaning; kept.
- Point 3: `git diff -- loop/README.md` still has only the two hunks of point 3. `loop/README.md:840` says `shared notebook`, but it is old text, and point 3 allows no other change in this README.
- Gates (my run in the worktree, default `TMPDIR`): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 + 117 + 1015 + 23 passed, 0 failed, 1 ignored).
- Mutants (in a copy in `/config/workspace/tmp-b282-mut`, deleted after):
  - D3, drop `.filter(|&seq| seq >= 1)`: caught (`tests/cli.rs:83361`).
  - D3, `seq <= last_seq` to `seq < last_seq`: not caught, see lead-1.
  - D4, default `unwrap_or("ask")` to `unwrap_or("free")`: caught (`loop_navigator_shared_setup_refusal_config_and_compatibility` fails).
  - None for D1, D2 and point 1 rows: text only.
- Later round, same case groups as the fixes: D2 all `notebook` strings in `src/` (grep, above); D3 all `seq` values on the `parse_line` path (0 first, 0 after a record, negative, less than last, equal to last: the last only by mutant, lead-1); D4 `talk` not set, `ask`, `free` (test reads `free` through `config --show` and `say` without `--allow` refused for `ask`).

## Not verified

- Windows clippy and `cargo +1.89 test` from the handoff: I did not run them; a run on that target and toolchain would confirm.
