# Audit: B159, round 12 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `b542e8da4b4e`, untracked `5cb30ebff89b`. The worktree status did
not change after the probes.

## Findings

### lead-1 (P1) New note files need hard links

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:1314`,
  `src/loop/navigate.rs:680` and `src/loop/navigate.rs:695`.
- Problem: The only way to put a new `.state.json` or `history.md` in
  place is a hard link. A store can allow reads, file creation and
  renames but still not allow hard links. The first edit that needs
  either file then fails, even when its path is still free. The old
  batch used `fs::rename` to put staged files in place
  (`git show v1.5.1:src/loop/navigate/batch.rs`).
- Reproduce: Use a 1.5.x topic `api` with one decision, a done thread
  `T1`, an open thread `T2`, and neither new file. On Linux, make
  `linkat` return `EOPNOTSUPP` with `LD_PRELOAD`; leave other calls
  alone. `show api` prints the old decision with ID 1. `decide api
  "Second choice"` and `pause` exit 2 at `.state.json`. `remove thread
  T2` exits 2 at `history.md`. Each leaves the notes tree unchanged.
  On that same store, all three writes succeed without the shim.
- Expected: The edits work when the path is free, even if hard links
  are not supported. A late file still must not be replaced. A
  failure or stop still must undo only the batch's own writes.

## Verified claims

- Round 11 D1: `tests/cli.rs:41670` checks refusal, forced failure and a
  stop with late files in 1.5.x notes. It checks the whole notes tree
  and no leftover files. The `.state.json` case checks that the batch
  had put its own `history.md` in place and must undo it. A separate
  probe stopped at `.state.json` after `history.md` was linked, then
  ran history twice. The first read restored the old tree and the
  second did not change it.
- Round 10 D1 and D2: `tests/cli.rs:41510`, `:41560` and `:41609`
  check new foreign paths, replacement files with both changed and
  equal bytes, and late history files. Refusals leave the notes
  unchanged and give no success text.
- Contract 1 and 2: `tests/cli.rs:40916`, `:41216`, `:41377`, `:42682`
  and `:43263` check views, state, close and reopen, the fall back to
  `general`, summaries, search, numbers and replacement chains. A
  probe checked a topic named `chapter` with both show forms. Removing
  it after its file went missing refused without any change.
- Contract 3: `tests/cli.rs:41420`, `:41743`, `:41844`, `:41880`,
  `:41977` and `:43076` check the removal forms, notice, note stores and
  Git state. `src/loop/navigate.rs:1534` uses `issue::locate`. The
  diff does not change `src/loop/issue.rs` or `src/store.rs`. The guide
  at `loop/README.md:708-719` keeps the shared lookup and fixed notice.
- Contract 4 to 6: `tests/cli.rs:38791`, `:42062`, `:42212`, `:42592`,
  `:42632`, `:42723`, `:42839`, `:43154`, `:43224` and `:43444` check
  moves, renames, pause and number limits.
- Contract 7 and 8: `tests/cli.rs:39858` and `:39962` check recovery
  with the five-field journal. `:43013` checks topic removal with
  the seven-field journal; `:41670` checks the eight-field journal.
  `:42336`, `:42502`, `:43263`, `:43293` and `:43351` check 1.5.x
  notes, stale indexes, old done and moved rows, and read-only views.
  See `lead-1` for the limit on legacy edits.
- Contract 9 and 10: Read the navigator role and guide. Checked the
  tests at `tests/cli.rs:19739` and `:39489` and the navigator
  snapshots in the full suite. `cargo fmt --all -- --check`,
  `git diff --check`, `cargo clippy --offline --locked --quiet
  --all-targets -- -D warnings`, and `cargo check --offline --locked
  --quiet --target x86_64-pc-windows-msvc` exited 0.
  `cargo test --offline --locked --quiet` and `cargo +1.89 test
  --offline --locked --quiet` each passed 598 tests, with one ignored.
- Mutants: None. The changed safety point is covered by the
  late-file test and the probe that stops after a new file is put
  in place. Other tests cited above did not change in this round.

## Not verified

- Windows was checked but not linked or run. The hard-link probe used
  a forced system call result, not a second file system.
