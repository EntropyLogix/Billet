# Audit: B159, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 361d727d9b76 untracked 26c78e1e646c`. I read the diff from `main` and the three new source files. The probes did not change the worktree status.

## Findings

### lead-1 (P1) Remove can delete notes beside a bare repository

- Kind: rare system
- Where: `src/loop/issue.rs:192-215`
- Problem: A common Git directory named `.git` does not prove that its parent is the main checkout. `remove` uses the parent's registry even when normal navigator lookup says there is no main checkout.
- Reproduce: In a test project, make notes with topic `api`, commit `.blt`, set `git config core.bare true`, and add a linked worktree with `git --git-dir=.git worktree add -b linked PATH`. Git lists the first entry as `bare`. From the link, `navigate show api` refuses. With an empty `PATH`, `navigate remove topic api` exits 0 and deletes the topic in the parent of `.git`.
- Expected: Refuse like `show`. Do not call Git or change the old checkout's notes, the linked copy, either registry or either Git index.

### lead-2 (P1) A moved 1.5.x thread can make its chapter unreadable

- Kind: normal use
- Where: `src/loop/navigate/model.rs:337-358`
- Problem: The old reader treats ` (done ` inside the thread text as the close suffix before it checks for the real move suffix.
- Reproduce: With `v1.5.0`, make a topic `general.api` and chapter `zed`, open `general.api` with text `Keep (done later)`, then `move general.api zed`. The source row ends with `Keep (done later) (moved to zed.T1 DATE)`. With this worktree, `show chapter general --history` exits 2 and calls the valid `open.md` foreign.
- Expected: Read the row with the original date and text and the move date and link. Reads change no bytes. The first edit keeps the same data.

### lead-3 (P1) Creating a topic can attach an unrelated old thread

- Kind: normal use
- Where: `src/loop/navigate/model.rs:1092-1095`, `src/loop/navigate/edits.rs:210-232`
- Problem: The reader finds a 1.5.x orphan while its topic is absent, but making a topic with the old name does not save that fact. The next read treats the thread as a child of the new topic.
- Reproduce: With `v1.5.0`, open and finish `general.T1` under `general.api`, then `move general.api zed`. With this worktree, `show chapter general --history` shows the old thread. After `topic general.api 'Unrelated work'`, `show general.api --history` shows it too and `reopen thread general.T1` succeeds without a move.
- Expected: The old thread stays in chapter history and `find`, not in the new topic's history or open views. Refuse reopen until an explicit move attaches it.

### lead-4 (P2) Fix hints keep the wrong command or target

- Kind: normal use
- Where: `src/loop/navigate.rs:683-695,734-741`, `src/loop/navigate/edits.rs:1090-1095`
- Problem: A missing chapter prefix can make `Next:` switch the command to `done` or drop its kind or other arguments. A hint for a moved thread keeps a destination topic in the wrong chapter.
- Reproduce: With chapters, `remove thread T1` and `close thread T1 'Some result'` both suggest `done CHAPTER.T1`. `close decision api 1` suggests `close CHAPTER.api`; `reopen topic api` suggests `reopen CHAPTER.api`. After moving the whole topic from `general` to `zed`, `move thread general.T1 general.more` suggests `move thread zed.T1 general.more`; following it refuses because the target must be in `zed`.
- Expected: Keep the requested action, kind and other arguments when asking for a chapter prefix. For a moved thread, name its new ID and show that the topic must be in its new chapter. A refusal changes no notes.

### lead-5 (P2) Topic summaries can break the one-line view

- Kind: normal use
- Where: `src/loop/navigate/edits.rs:199-215`, `src/loop/navigate.rs:398-408`
- Problem: Summary validation for `topic` accepts Unicode line separators that `close topic` refuses.
- Reproduce: Set an open topic summary to `First` + U+2028 + `Second`. The command succeeds; `show chapter general` prints that separator in the topic's index row.
- Expected: Refuse a summary with a line break on both create and update. Leave the topic and its index unchanged.

## Verified claims

- Contract 1 and D5: `tests/cli.rs:40868,42293` check all four kinds, history hints, the current chapter fallback, hidden rows and closed source refusals. Mutant A also closed every open child decision on chapter close. The test failed at `tests/cli.rs:41068` because decision 3 had a close date.
- Contract 2: `tests/cli.rs:41168` checks summaries, stable IDs, literal, case-sensitive search, and a replacement chain after removal of its middle member with the open member hidden by two parents. Mutant P treated the literal `--replaces` as a flag after `--`. The named test failed with `TEXT is empty` instead of adding decision 5.
- Contract 3 and D6: `tests/cli.rs:41311,41401,41434,41656` check the four remove forms, the same output before and after a commit, no Git calls, and unchanged other files and Git indexes. The named fixtures cover named registries, linked paths with spaces, a line break and raw Unix bytes, a missing linked main, a submodule and a separate Git directory. They pass, but miss the bare case in lead-1.
- Contract 4 and D8, D10: `tests/cli.rs:38744,41168,41753,42373` check the old whole-topic move with fixed thread dates, decision and thread IDs, the current chapter marker, old move links, a closed orphan move and reopen, and the listed name and target refusals. They check the difference between `done` and `close thread`, bad results, the moved-ID close hint, and a bare move target. Lead-3 and lead-4 give cases those tests miss.
- Contract 5 and D9: `tests/cli.rs:41895-42015` check a second start, each blocked command and a bad `place` target, all read and remove forms, `pause` and `resume`. The refusals keep notes and settings unchanged.
- Contract 6 and D2: `tests/cli.rs:42203,42243,42334` check old and new number limits, all three forms of removal that remove a thread, both chapter names on rename, and a higher saved limit at the new name.
- Contract 7 and D1, D7: the write fault and stop probes in `tests/cli.rs:42373,42547` compare the full notes tree after a path changes, including `current.md` and `.state.json`. They check no success output before commit and that the next run keeps a committed removal after a prune fault. The two-rename case keeps the old history and updates only the names on success. These are fault probes, not mutants.
- Contract 8 and D3, D4: `tests/cli.rs:42019` checks the old empty topic, stale index, done and moved rows, and free lines with new-format markers. It compares bytes after reads and checks IDs, dates and text after migration. Lead-2 and lead-3 give legacy cases outside that fixture.
- Contract 9 and D11: `tests/cli.rs:19739,39442`, the prompt snapshots, `src/loop/text.rs`, `src/loop/navigate.rs`, `loop/roles/navigator.md` and `loop/README.md` cover the forms, pause rules, one-step edits and `close thread` results. No mutants for text or documents.
- Contract 10: `cargo fmt --all -- --check`, `git diff --check`, and `cargo clippy --locked --quiet --all-targets -- -D warnings` passed. Both `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` had 583 passed, 1 ignored and no failures. The audit used the read-only format gate, not `cargo fmt --all` without `--check`.
- D12: both round 01 survivors now fail their named tests with the intended change. I also checked the assertions for the hidden chain, paired removal output, the linked copy and Git index, paused forms, and `current.md` and metadata on rollback. The remaining behavior checks above use the CLI and fault probes as noted.
- An independent CLI probe confirmed that a closed topic blocks thread move and reopen, a parent hides a decision without closing it, and reopening the parent does not bring back a thread closed in its own right. `show`, `find`, and the refusals left the files unchanged.
- A probe removed a thread with a failing Git shim, found no Git call, and got the next thread number on open. A new invocation saw the pause, with the resume hint before a bad `place`, `make`, `use` or `rename`; the probe compared files before and after. Removal left the pause in force.
- A separate `v1.5.0` probe confirmed D2-D4: an old `T3` was not reused after thread, topic or chapter removal or under either name after rename. Read bytes stayed fixed, old decisions kept their IDs, an empty topic stayed readable after pause and edits, and a line that looked like a new decision stayed free text.
- Probes used new directories under `tmp/`. I removed them and checked the worktree status. No `Contract notes:` IDs were listed.

## Not verified

- Windows and case-insensitive file systems. Repeat lookup, rename and recovery tests there.
- A linked worktree made from `git init --separate-git-dir` on Git 2.43.0: `show` and `remove` both refused, with different reasons. I did not count this as a new `remove` regression because normal lookup did not find a main checkout either. A Git version that lists the main checkout for this setup would help check it.
