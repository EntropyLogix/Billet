# Audit: B296, round 04 (lead)

## Verdict

changes needed

## Code state

The `Code:` line matches the handoff: HEAD `99fc27613cc210008cc2e508f456bc9878f9b32a`, diff `76c69f175dad`, untracked `e73a40aa9d03`. I read the diff from the merge base and the new compact module and role text. I used the round-04 gate report; it has no findings. The probes below confirmed its note about a second `Text:` line.

## Findings

### lead-1 (P1) A stale draft can replace a good compact file

- Kind: normal use
- Where: `src/loop/navigate/compact.rs:1330-1341`, `--write` draft check.
- Problem: `--write` changes an undecided section to `whole` before checking the draft. This skips the checks of its proposal. `Show` can say the draft is no longer valid, yet `--write` replaces an existing compact and removes the draft.
- Reproduce: With three kept parts A, B, C, write an old compact. Save a new draft for `Range: A C`, `Proposal: mixed`, no `Choice:`, and `Text:` with `Quote: B`. Change B in the transcript and remove the cached day file so refresh uses the changed talk. A and C stay the same. In the probe, Show printed `quote of unknown ID 5bcb6e05`. `--write` exited 0, changed the old compact bytes and removed the draft.
- Expected: Under [7], [8] and [11], check the stored draft as given after refresh, using the proposal for any missing choice. Refuse a stale draft and keep both files. A draft that passes still writes undecided sections whole.

### lead-2 (P1) A refused draft save can replace the old draft

- Kind: forced failure
- Where: `src/loop/navigate/compact.rs:1419-1427,1475-1483`, `--draft` and the view and index writes.
- Problem: The command commits the new draft before it writes the view and index. A failure at either later write can leave the saved draft changed even though the command refuses. The index failure also follows the view write, so files used to go on with the talk can disagree.
- Reproduce: Save a valid draft titled `Old`. Replace `compact/DAY.index.md` with a directory. Give a valid draft titled `New` using the same range. The probe got exit 2 and `cannot write .../compact: Is a directory`, but `compact/DAY.md` contained `New`.
- Expected: A refused `--draft` keeps the old draft. An error saving a view or index must not leave the request partly done while reporting failure. The same rule applies when there was no old draft.

### lead-3 (P2) A second `Text:` line is not refused

- Kind: normal use
- Where: `src/loop/navigate/compact.rs:345-357,1728-1737`, draft parser and problem-line test.
- Problem: Architecture [7] lists a second `Text:` among the lines that must give `line N: given twice`, and `Done when` asks for a test of each line. The parser stores it as text and there is no test for it.
- Reproduce: Give one valid `short` section with `Text:`, `first text`, a second unescaped `Text:`, then `second text`. The probe and gate both got exit 0. The probe confirmed the second `Text:` was saved as text.
- Expected: Refuse with `line N: given twice` and keep the old draft. Use the existing leading `\` rule for a literal `Text:` line.

### lead-4 (P2) Show can rebuild a draft from a compact of the wrong day

- Kind: normal use
- Where: `src/loop/navigate/compact.rs:1139-1146,1429-1442`, compact file read checks.
- Problem: Load checks the day in the file title. Show parses the title but does not check it against the requested day before making a draft. [10] requires the load checks when starting a draft again.
- Reproduce: Write a compact and leave no draft. Change only the title day from `2026-12-15` to `2026-12-14`. In the probe, `load --list` warned `it is of 2026-12-14`, but `navigate compact 2026-12-15` made and listed a draft from the same file.
- Expected: Warn that the compact is of another day and do not make a draft from it.

### lead-5 (P2) A topic can split the choice table into extra columns

- Kind: normal use
- Where: `src/loop/navigate/compact.rs:723-744`, draft and final tables.
- Problem: The table prints the topic straight into a Markdown cell. An accepted topic with `|` shifts the size, proposal and choice out of their columns. This is the table the person uses to decide.
- Reproduce: Give a valid draft headed `# A | B`. The probe printed `| 1 | 10:00-10:00 | A | B | 0.0 KB | short | short | 0.1 KB |` under a seven-column header.
- Expected: Keep the full topic in one cell and keep the sizes and choices under their headings, in both the draft and final tables.

## Verified claims

- Gates: `cargo fmt --check`; `cargo clippy -q --locked --all-targets -- -D warnings`; the same Clippy command with `--target x86_64-pc-windows-msvc`; `cargo test -q --locked`. All passed. Tests: 14 library, 191 loop binary, 1,083 CLI (one ignored), 23 prompt.
- Round-03 lead-1: `blt show B296` has the approved [13] sentence word for word. `load.rs` uses the stored form for `Loaded before`; `loop_navigator_load_full_reads_no_compact_file` and `loop_navigator_load_list_keeps_both_sizes_when_all_sections_fall_back` check the marks and sizes, with and without `--full`. Round-03 lead-2: `help.rs`, `text.rs`, `loop/README.md` and the CLI usage check at `tests/cli.rs:89113-89121` agree. Round-03 lead-3: `load_refused` prints notices after warnings; the file-write error check at `tests/cli.rs:89125-89156` passes. N4: `compact.rs:60-68` hashes the file name, kind and words, not the heading; the unit test at `compact.rs:1623` and the UTC to UTC+1 load and index test at `tests/cli.rs:89160-89204` pass. This use of [2] follows the current issue and N4, not the old architecture wording. No contract note IDs were assigned in the role header.
- Contract and tests read: `loop_navigator_compact_keeps_a_checked_draft_and_writes_the_compact_file` checks command forms, header, index and view, saved and refused drafts, sizes, `--write`, `--drop`, permissions and unchanged day bytes. `compact.rs` unit tests check the part words and IDs, draft errors, quotes with multi-byte letters, spaces and heading text, escaped lines, and the round trip with two day files and no machine path. The duplicate `Text:` case is missing. The CLI coverage test and the changed-section unit test check gaps, later talk, a second session, and a section left out. The load tests check changed-quote fallback, old loaded-days files, `--full` grammar and forms, and both `--list` sizes. I checked `loop/roles/compact.md` and `loop/roles/navigator.md` against the contract, N1-N3 and the role text review. The role names the forms and defaults, the table talk, the person's yes and the way to go on after a context compaction. The role text test and prompt snapshot pass.
- Mutants in a scratch copy: all 11 were caught by their targeted tests. Point 1: view without IDs ([11]). Point 2: write undecided sections as proposed ([8]). Point 3: allow overlaps ([7]), include time in IDs ([2]), compare quote size rather than quote bytes ([6], [13]). Point 4: cite the day instead of the day file ([5]). Point 5: omit uncovered bracket lines ([1], [13]). Point 6: suppress the single draft notice ([14]). Point 7: rebuild without the old choices ([10]). Point 8: only use compact text for `--list` ([13]). One more mutant dropped the compact options from top-level usage. No mutants for prose, role text or documents. The tests and the file probes cover that `--full` reads no compact file, `load` does not read drafts, and compact does not change the day files apart from refresh.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. Absent compact loaded normally; empty, foreign, non-UTF-8 and mode-000 compact files warned and fell back. Absent and empty drafts refused `--write`; the mode-000 draft refused with its path and error and still gave a load notice. The wrong-day compact acted differently in Show and load (lead-4).
- Failure in the middle of a change: checked by a probe. Making the compact work directory read-only stopped draft removal after `--write` and restored the old compact bytes. Making the index path a directory reproduced lead-2. The saved draft in the stale quote case was replaced as in lead-1.
- Parallel work: checked by a probe. Two commands for distinct days in one state finished; 50 pairs of same-day `--write` calls showed no lost compact. Other issues changing main are not used here, because these commands read the navigator state, not issue or branch history.
- Repository: checked by a probe from a nested working directory. It used the project root and its state. Submodules, Git renames and long histories are not used here, because these paths do not read the Git tree or walk history.
- System: checked by a probe for a 796-byte root path and the N4 time-zone test. Other Git versions and case-insensitive file systems are not used here: the added path uses no Git version-specific commands and the generated day keys have fixed case. Windows cross-target lint passed; it is not a native test.
- Restart and stop: checked by a probe. Stopping `--draft` while stdin was open kept the old bytes. Then `--write`, Show and `--drop` wrote, rebuilt and dropped the draft as expected. Scratch probes and mutant copies were removed.

## Not verified

- The same-day stress run did not prove that all races are safe. A test that holds one write at each file change could check more orders. Native Windows/macOS and case-insensitive or CRLF cases were not run.
