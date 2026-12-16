# Audit: B159, round 10 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `15989d0d15bf`, untracked `252a86aef757`. Read the changes from
the branch base, including the new files. Probes wrote only in fresh
dirs under the ignored `tmp/` in the main checkout. The worktree's
code state stayed the same.

## Findings

### lead-1 (P1) Chapter removal deletes a foreign file at a checked path

- Kind: forced failure
- Where: `src/loop/navigate/edits.rs:748-757`,
  `src/loop/navigate/batch.rs:1142-1152,1207-1212,1284-1293`.
- Problem: The model checks a topic file, but the batch keeps only its
  path. The batch accepts a different plain file at that path. It moves
  that file to a backup and deletes it on success.
- Reproduce: Make `zed.api`, add a decision and use `zed`. Run
  `navigate remove chapter zed` with `tests/cli/loop_navigator_fault.c`
  and set `BLT_TEST_NAV_READ_PAUSE_AT` to `zed`'s `topics/api.md`.
  At `nav-read-paused`, move `api.md` out of the notes dir and place a
  plain foreign file at the old path. Resume. Exit is 0. The foreign
  file is gone. The output lists the old topic and decision and ends
  with the success notice.
- Expected: Refuse to remove a file that took the place of a checked
  note. Keep the foreign bytes and leave the rest of the notes as
  they were. Give no success output.

### lead-2 (P1) Topic and thread removal overwrite new foreign history

- Kind: forced failure
- Where: `src/loop/navigate/model.rs:1063-1083`,
  `src/loop/navigate/edits.rs:803-808,852-859`,
  `src/loop/navigate.rs:656-666`.
- Problem: The model checks history before it reads topics. The write
  checks whether `history.md` exists again and treats any new file as
  history. When old closed threads need a history file, the write
  also overwrites an unchecked file there.
- Reproduce: Make `zed.api` with a decision and an open thread. Start
  `navigate remove topic zed.api` or `navigate remove thread zed.T1`
  in a fresh fixture with the same read pause as `lead-1`. At the
  pause, put plain foreign text in the absent `zed/history.md`, then
  resume. Both commands exit 0 with the success notice and replace
  the foreign bytes with an empty history file. With a 1.5.x `open.md`
  that has a checked T1 and open T2, `remove thread zed.T2` instead
  overwrites the foreign file with the history row for T1.
- Expected: Leave unchecked files alone. If the edit needs the path
  to save closed threads, refuse with no changes or success output.

## Verified claims

- Round 09 D1: The exact test at `tests/cli.rs:41510-41556` passed.
  It checks both new files byte for byte and all success rows. A
  separate probe kept both files and gave the same output. In a copy
  with the old second listing and the old unconditional history removal,
  the exact test failed at `nav_files` (`tests/cli.rs:38965`): the
  chapter dir was gone. This checks new paths; `lead-1` and `lead-2`
  cover other ways unchecked files can be lost.
- Round 09 D2: `loop/README.md:679-681,708-717` gives one rule:
  `remove` uses shared lookup and does not check commits, change the
  Git index or give a `Not committed:` line. It gives the fixed last
  line. The guide no longer says `without Git`.
- Contract 1: `tests/cli.rs:40916,42499,43080` check the four close
  and reopen forms, notes hidden by a parent, `general`, refusals,
  history hints and no writes on reads.
- Contract 2: `tests/cli.rs:41216,41377` check changed summaries, numbered
  decisions, exact search rows and no matches, literal `--replaces`,
  and chain refusal under a closed parent after a link is removed.
- Contract 3: `tests/cli.rs:41074,41420,41510,41560,41661,41697,41794,42893`
  check removal rows, fixed last line, open and closed notes, foreign
  files, the `general` rules, and Git and non-Git cases. The linked
  checkout test checks the Git calls against `find`, both Git indexes
  and registries, and both notes dirs, with and without `BLT_DIR`.
  `src/loop/navigate.rs:1502-1504` uses `issue::locate`.
  `git diff HEAD -- src/loop/issue.rs src/store.rs` is empty.
  The added probes show two cases these tests miss.
- Contract 4: `tests/cli.rs:38791,41879,42656,42971` check note data
  and thread links on move or rename, refusals, and the current
  chapter on rename. The move and rename test moves and reopens an
  old done thread.
- Contract 5: `tests/cli.rs:42029,43041` check pause across calls,
  allowed reads and removal, the resume hint before target checks,
  and no note or settings changes on refusal.
- Contracts 6 and 8: `tests/cli.rs:41420,42153,42319,42409,42449,42540,
  42971,43080,43110,43168,43261` check number limits on close, remove,
  move and rename, and 1.5.x reads without writes. They cover stale
  indexes, done and moved rows, and old dates and text after edits.
- Contract 7: `tests/cli.rs:42656,42830` check no success output and
  all old file bytes after a late write failure, recovery after a
  stopped rename or remove, and keeping a removal after commit.
- Contract 9: `tests/cli.rs:19739,39489`, the loop prompt snapshots,
  `src/loop/text.rs`, `loop/roles/navigator.md` and `loop/README.md`
  cover the changed usage, guide, role and views.
- Contract 10: `cargo fmt --all -- --check`, `git diff --check`,
  `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`,
  `cargo test --offline --locked --quiet` and
  `cargo +1.89 test --offline --locked --quiet` all exited 0.
  The full tests had 595 passes and one ignored test on both
  Rust 1.100.0 and 1.89.0. Linux, Git 2.43.0. No write-mode format run.
- Round 08 D1-D5 stay set aside. Round 09 `lead-1` and `lead-2` stay
  out of scope by the person's decision, which puts them in B168.
  This round's two findings are about note writes, not lookup.
  No `Contract notes:` IDs were listed in the role header.
- Mutants: none required. The new test covers contract 3, checked
  by probes above. The old behavior in the copy was a control for
  the handoff claim. D2 is guide text. Other tests did not change
  this round.

## Not verified

- Windows, macOS, older Git and file systems that ignore letter case.
  Run the gates and check the same file changes there.
