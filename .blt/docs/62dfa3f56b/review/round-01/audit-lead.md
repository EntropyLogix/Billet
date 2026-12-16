# Audit: B159, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `871e7415567a`, untracked `08e4ad69f864`. Base: the same HEAD.
No `Contract notes:` IDs were listed for this round.

## Findings

### lead-1 (P1) A failed chapter removal deletes the notes

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:983-993,1258-1277`.
- Problem: `remove` reports failure after the files and current chapter change.
- Reproduce: Make chapter `zed` current and give it a topic, a decision and a thread. Wrap `rmdir` to return `EIO` for `chapters/zed/topics`; run `navigate remove chapter zed`. It exits 2 with no stdout and a `.done` journal. The topic is gone and `current.md` says `general`. Run again without the fault; recovery keeps the removal.
- Expected: A failed write leaves the old notes. If the write has committed, do not report it as a failed removal; keep enough state to finish cleanup on the next run.

### lead-2 (P1) Old thread numbers are lost on removal and rename

- Kind: normal use
- Where: `src/loop/navigate/edits.rs:646-750,782-797,850-859`; `src/loop/navigate/model.rs:886-939`.
- Problem: The first edit can remove the only record of a number before saving the limit.
- Reproduce: In 1.5.x notes with a done `T9` and no `.state.json`, remove `T9`, then open a thread in that topic. It gets `T1`, not `T10`. In a separate copy with done `alpha.T9`, rename `alpha` to `beta`, make chapter `alpha` and its topic again, then open a thread there. It gets `alpha.T1`, not `alpha.T10`.
- Expected: Keep the old high number before any affected thread can leave its files. Keep it under both names on rename and after removing a chapter, topic or thread.

### lead-3 (P1) An empty 1.5.x topic breaks reads after an edit

- Kind: normal use
- Where: `src/loop/navigate/model.rs:915-928,1032-1042`.
- Problem: The scan gives a topic with no old decisions no map entry. The saved map then makes the loader reject the topic.
- Reproduce: Use the `v1.5.0` navigator to make topics `empty` and `api`. Add a decision in `api`. Read both with the new tool, then add the next decision to `api` with the new tool. `show empty` now exits 2 and says `.state.json` was not made by blt-loop. `pause` on an empty old topic also triggers the error.
- Expected: The first and later edits leave empty old topics readable and usable without a hand edit.

### lead-4 (P1) An edit can make old free text unreadable

- Kind: normal use
- Where: `src/loop/navigate/model.rs:458-479,563-588,620-651`.
- Problem: Old text kept as a plain line is read as a new decision after the format changes.
- Reproduce: In a `v1.5.0` topic, add `- 17 (free text outside the 1.5.x decision format)` under `## Decisions`. The old tool can still add a decision. The new `show` reads both lines. Run a new `decide` in that topic. It succeeds, but the next `show` says the topic file was not made by blt-loop.
- Expected: The old free line stays readable and cannot turn into a decision or make the next read fail.

### lead-5 (P1) A thread can leave a closed topic or become open in it

- Kind: normal use
- Where: `src/loop/navigate/edits.rs:602-635,1045-1076`; `src/loop/navigate/views.rs:403-429`.
- Problem: Thread reopen checks only the chapter; thread move checks the destination but not the source topic. A reopened thread then leaks into start while `find` calls it hidden.
- Reproduce: Make topics `api` and `other`. Open `T1` in `api`, close it, then close `api`. `reopen thread T1` succeeds. Start shows `T1` and `Open threads: 1`; `find` calls it `closed by topic general.api`. `move thread T1 other` also succeeds.
- Expected: Both writes refuse with `Next:` to reopen the source topic, with no file change. If its chapter is closed too, name the chapter first.

### lead-6 (P1) Git-free lookup refuses notes other reads can find

- Kind: normal use
- Where: `src/loop/issue.rs:149-176,220-237`.
- Problem: A `.git` file need not be a linked worktree. Also, splitting the link into lines cuts off a valid path.
- Reproduce: In a local submodule or a checkout made with `git init --separate-git-dir`, make a topic and a decision. `show` works; `remove` fails while looking for the linked `gitdir` file. In a linked worktree whose main checkout name contains a newline, `show` works; `remove` says the linked `.git` directory does not resolve. A linked checkout whose own name has an internal space or newline works when the main path is plain.
- Expected: Use the same registry and notes as the other commands, without running Git. Do not fall back to the branch registry if the main path of a real linked worktree is missing.

### lead-7 (P1) A chapter with an old move link cannot be renamed

- Kind: normal use
- Where: `src/loop/navigate/edits.rs:824-848`; `src/loop/navigate/batch.rs:1160-1179`.
- Problem: The write for a changed history link is staged in the new chapter folder before it exists.
- Reproduce: Move `alpha.api` with an open thread to `beta`, remove `beta`, then rename `alpha` to `beta`. The old history now has a link from `beta.T1` to `beta.T1`. `rename chapter beta gamma` fails with `cannot write .../chapters/gamma/history.md`.
- Expected: A valid rename works even if its history has a link with the same chapter name. Keep the old row and change names and tool links in the same edit.

### lead-8 (P2) Topic history includes a thread left by a move

- Kind: normal use
- Where: `src/loop/navigate/views.rs:129-151,378-395`.
- Problem: Topic history checks the topic text, not whether the thread is still part of that topic.
- Reproduce: Close `general.T1` in `general.api`, move `general.api` to chapter `zed`, then create `general.api` again. `show general.api --history` prints the old thread from the moved topic.
- Expected: The old row remains in `show chapter general --history` and `find`, not in the new topic's history. It joins an open topic only after `move thread`.

### lead-9 (P2) `place` checks its target before the pause

- Kind: normal use
- Where: `src/loop/navigate.rs:956-972`.
- Problem: `place` checks the text of `DIR` before it checks the source notes for the pause.
- Reproduce: Pause the notes, then run `place` with one argument that contains a line break. The tool says `DIR has a line break or another control character` and does not print the resume hint. Files do not change.
- Expected: The pause refusal and `Next:` for `resume` come before checks of `DIR`, as for the other writes.

### lead-10 (P2) Some thread forms do not follow the design

- Kind: normal use
- Where: `src/loop/navigate/edits.rs:87-91,114-145,1017-1043`; `tests/cli.rs:40840-40842`.
- Problem: `close thread` prints `T1 is closed`, takes a blank result, and drops a supplied result from the `Next:` command for an old move ID. `move thread` also takes a bare destination when the notes have chapters. A close summary made of only a non-breaking space passes the blank check.
- Reproduce: Close `T1` with `'   '`; it succeeds. Move a topic with an open thread to `zed`, then run `close thread general.T1 'Result to keep'`; the `Next:` ends at `close thread zed.T1`. With chapters present, move a closed orphan with `move thread general.T1 api`; it succeeds without a chapter on `api`. Close a topic with only U+00A0 for its summary; it succeeds.
- Expected: Use `Closed thread THREAD` for `close thread` and keep `THREAD is done` for `done`. Refuse blank results and blank close summaries. Keep the result text when pointing to the new thread ID. Require chapter prefixes for topic arguments when chapters exist.

### lead-11 (P2) Help and guide give incomplete or wrong write rules

- Kind: normal use
- Where: `src/loop/text.rs:63-83`; `src/loop/navigate.rs:20`; `loop/README.md:630-663`; `loop/roles/navigator.md:61-77`.
- Problem: Help and usage do not show the optional chapter prefix or the decision number for `reopen` and `remove`. The guide says `pause` stops all writes, and says `decide`, `open` and `done` can keep partial writes. The role asks for a result on `done`, whose form has no result.
- Reproduce: Read help, trigger navigator usage, and read the cited guide and role lines. `done THREAD RESULT` is not a command, and `remove` works while paused.
- Expected: Give the same full forms and labels, say what the pause allows, and state the all-or-nothing write rule. Use `close thread THREAD [RESULT]` when giving a result.

### lead-12 (P2) Required cases are missing from the CLI tests

- Kind: normal use
- Where: `tests/cli.rs:40939-40990,41038-41048,41097-41126,41131-41304,41399-41460,41604-41662`.
- Problem: A cascade that closes decisions on chapter close and a parser that treats `--replaces` as a flag after `--` both pass the tests. Other required cases below are only covered by probes, not the tests named in the handoff.
- Reproduce: Mutants A and P pass the named tests. The chapter-close test has no open decision in its test chapter; the literal test puts `--replaces` inside a longer argument. The chain check after removing the middle member leaves the last member in an open scope. Removal compares different kinds for committed and uncommitted notes and does not check a branch copy with separate data. The pause test checks one remove form and some reads, without comparing all files for each blocked command. The fault fixture has no `current.md`.
- Expected: Catch both mutants. Check the chain with the last member hidden under a closed parent; compare the same removal with and without a commit and prove the branch copy and Git index stay unchanged; cover all paused forms and unchanged files; compare the current marker and metadata after a late failure on a chapter path change.

## Verified claims

- `git diff --check`, `cargo fmt --all -- --check`, `cargo clippy --offline --locked --quiet --all-targets -- -D warnings` and `cargo test --offline --locked --quiet` passed. CLI suite: 499 passed, 1 ignored. All suites: 578 passed, 1 ignored.
- The ten `loop_navigator_*` tests in the handoff passed in that suite. Read their assertions at `tests/cli.rs:40812-41662`: close/reopen and hidden decision view; view, summary, search and replace; remove output and children; Git-free lookup for the basic linked case; move/rename; pause; old topic reads; number limits on new notes; and pre-commit failure and restart. This evidence does not cover the failing cases in the findings.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. Each `remove topic` refused and kept the index. The unreadable case used mode `000`. The CLI tests also check foreign file retention and a late error.
- A command failing in the middle of a change: checked by a probe. Failing the `current.md` write after a chapter rename restored the entire old tree. A cleanup fault after committing a removal gave lead-1.
- Parallel work and changes to main: checked by a probe. Sixteen writes from main and a linked checkout while a fixture's main got 128 commits all succeeded and gave 16 distinct numbers.
- Repository (submodules, nested checkouts, renames and long histories): checked by probes. A nested checkout kept separate notes; the submodule and separate Git directory failed as in lead-6. Linked and renamed chapters and a 129-commit history were used.
- System: long paths and paths with spaces or newlines checked by probes on Linux with Git 2.43.0. The long fixture path was 255 characters. Git-free `remove` also passed with an empty `PATH`; the tests use a Git shim that records any call. Another Git version is not used by `remove`, which must not call Git. A second OS and a case-insensitive file system are not used in this audit; see Not verified.
- A run started again or stopped: checked by probes and a test. The existing test kills rename and remove before commit and checks the old tree. A probe stopped chapter rename and remove after the journal became `.done`; the next read kept the new state and cleared the journal. A normal retry after a rollback worked.
- Other probes: the released `v1.5.0` tool made done and moved rows that the new reader kept with the old dates, text and links. Reads left the notes unchanged, and the first edit used the next decision number. A chain stayed intact under two closed parents after removing its middle member. A separate `--replaces` argument after `--` was literal. All paused read/remove forms worked in a fresh process; valid blocked targets changed no files. Git-free removal from a linked checkout with relative `BLT_DIR` kept the branch copy and Git index and gave the same output for the same committed or uncommitted note. Probe folders and mutant copies were removed, and worktree status matched the start.
- Mutants killed: B open-thread close guard (`37749`); C topic summary (`41007`); D replacement closes old note (`41034`); E history keeps a hidden decision (`40890`); F case-sensitive find (`41084`); G topic file removal (`41178`); H Git-free lookup (`41241`, `41287`); I renamed current chapter (`41373`); J move keeps a thread closed (`37743`); K paused `use` (`37749`); L thread number limit (`41580`); M undo on a late write error (`41652`); N undo on restart (`37743`); O first old decision number (`41487`). Lines are in `tests/cli.rs`.
- More mutants killed: Q close falls back to `general` (`40951`); R chain survives removal of a middle member (`37749`); S decision numbers are not reused (`41572`); T move keeps decision IDs (`41103`); U old reads leave no new map (`41500`); V `topic` without text keeps the summary (`41010`).
- Total: 20 of 22 mutants killed. A closes topic decisions on chapter close; P treats `--replaces` as a flag after `--`. Both survived; see lead-12.
- No mutants for exact CLI text, the navigator role, usage and help, guide text, or gate setup. These are text, documents or configuration.

## Not verified

- Windows, a second Git version for Git-using commands, and a case-insensitive file system. Run the same linked path, rename and recovery probes on those systems to check them.
