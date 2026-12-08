# Audit: B115, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B115` reported: matches the handoff (HEAD `10beaa0c7cc2ccc02d249145d860144674104808`, diff `10997e71ba79`, untracked `e69de29bb2d1`). I read the diff from the merge base with `main` (`loop/bin/loop`, `loop/README.md`, `loop/roles/navigator.md`, `tests/cli.rs`).

## Findings

### lead-1 (P1) `move` reports success with a broken index after a read error

- Where: `loop/bin/loop:9581-9603` (`nav_index_text`), `loop/bin/loop:9966-9969` (`nav_move`).
- Problem: `nav_index_text` does not fail when it cannot read a topic file; its exit status is that of the last `printf`. `move` writes that text as an index after the topic and threads moved. Round 01 D1 asks that both indexes stay valid when a step fails.
- Reproduce (probe in a temp dir, temp loop file): notes with `general.api` (one decision, one open thread) and chapter `zed`; an `awk` shim first on `PATH` exits 2 when its last argument ends in `/chapters/zed/topics/api.md`. `blt-loop navigator move general.api zed` exits 0 and prints `Moved topic general.api to zed.api`. `chapters/zed/index.md` has `- api: decisions , open threads 1`. Start without the shim exits 2: `the file …/chapters/zed/index.md was not made by blt-loop.` Every later command refuses the same way.
- Expected: when `move` cannot make either index, it changes nothing and refuses, as for a failed write.

### lead-2 (P2) A failed undo removes the backups it could not put back

- Where: `loop/bin/loop:9993-10011` (`nav_move_undo` calls `nav_move_clean` before it checks `nav_undo`).
- Problem: when a second error stops the undo, the backups are deleted. The notes stay out of step, and nothing is left to repair them from.
- Reproduce (probe): `general.api` with one open thread, chapter `zed` with `db` and one thread. An `mv` shim fails for target `chapters/zed/index.md`, and for `chapters/zed/open.md` when the source is a `*.bak.*` file. The move exits 2 with `cannot move topic general.api, and cannot undo the change in …/n2 and …/n2/chapters/zed.` `chapters/zed/open.md` still has `- [ ] T2 … api: Check v2`, `api.md` is back in `general`, and no `.bak.` file is left.
- Expected: when the undo fails, keep each backup that was not put back, and name those files in the refusal.

### lead-3 (P3) The README says every command needs a prefix

- Where: `loop/README.md:605-608`.
- Problem: "Once chapters exist, each command requires an explicit chapter prefix". Start, `use`, `chapter`, `make` and `place` take no prefix; `move` takes `FROM.TOPIC` and a chapter name. The command list in the next paragraph says the right forms.
- Reproduce: with chapter `zed`, `blt-loop navigator` and `blt-loop navigator use general` work (probe).
- Expected: the sentence names the commands that need `CHAPTER.TOPIC` or `CHAPTER.T3` (`topic`, `decide`, `open`, `done`, `show`) and the forms of `move`.

## Check of report 2 (audit-2)

- `2-1` (P1): reproduced (see lead-1). Accepted.
- `2-2` (P1): reproduced (see lead-2). Accepted as P2: it needs two file errors in one run, and no note text is lost (the moved line stays in one of the files).
- `2-3` (P2): rejected. Every write of the B113 code (`nav_write`: `mktemp`, then `mv`) leaves the file at mode `0600`. Probe on base `main` with the same notes: `open.md` and `index.md` at `644`, `blt-loop navigator open release "mode probe"`, both are `600` after it. So a refused `move` leaves the same modes as any command that succeeds. Round 01 D1 and the contract are about the content of the notes; the content is byte-equal (test at `tests/cli.rs:31996`).
- `2-4` (P3): reproduced (see lead-3). Accepted.
- Its "In contrast to the handoff" point: true. The handoff says `move` makes all new files first; `nav_move` makes the two indexes after the first live `mv` (`loop/bin/loop:9966-9969`). Covered by lead-1.

## Verified claims

- Gates, run by me in `/config/workspace/Billet-b115`: `sh -n loop/bin/loop` exit 0; `cargo fmt --all -- --check` exit 0; `cargo clippy --quiet --locked --all-targets -- -D warnings` exit 0; `cargo test --quiet --locked` 13 unit and 355 CLI passed; `cargo +1.89 test --quiet --locked` 13 and 355 passed.
- Round 01 D1 (a failed write of `move` changes nothing): `tests/cli.rs:31958` fails each of five writes in turn and checks bytes, paths, start and `show`. My mutants, each in a copy under `tmp/`, with `loop_navigator_move_keeps_the_notes_when_a_write_fails`: undo skips the source `open.md` (killed), skips the target `open.md` (killed), skips the topic file (killed), keeps the temporary files (killed). A read error is not covered (lead-1).
- Round 01 D2 (no read of `general` from another chapter): code `loop/bin/loop:9437-9447` (with chapters, root files are checked by type only), `nav_start` (`general` gets `nav_check_chapter_summary`, count from `index.md`). Mutants: layout reads root `open.md` (killed, `loop_navigator_reads_only_the_named_chapter`); start counts from `open.md` (killed).
- Round 01 D3 (only start reads `current.md`; `use` replaces it): `nav_current_name` is called only in `nav_start` (`loop/bin/loop:10018`, grep). Probe: `current.md` with `Zed` gives `current chapter Zed does not exist in …` and `Next: blt-loop navigator use general`; `show zed.db` works; `use general` fixes it; start then prints `Chapter: general (project-wide notes)`. Mutants: `use` reads `current.md` (killed); `use` checks the old chapter (killed); start refusal without the `use general` line (killed).
- Round 01 D4 (name error first with no chapters): probe with no notes directory, `topic BAD` and `decide BAD x` give the name error. Mutant: syntax check after `nav_need_dir` (killed, `loop_navigator_topic_name_error_comes_before_the_notes_check`).
- Contract change `Chapter: CHAPTER (TEXT)` in start and `use`: probe output `Chapter: port (Rust port work)` in `use` and start. Mutant: colon form (killed, `loop_navigator_chapters_start_chapter_and_use`).
- Contract change, Start step 4 names the current chapter: `loop/roles/navigator.md` step 4 reads "the current chapter when the notes have chapters". No example chapter names in the role (read). `loop/SKILL.md` has no diff. No mutant: role text.
- Developer's change outside the decision (with no chapters, the layout check keeps the B113 order and checks `general` in full): `loop/bin/loop:9437-9459`. This is what the contract asks ("Notes with no chapter other than `general` work as before"). Probe on a copy of the person's notes (temp loop file): start and 11 commands (`topic`, `decide`, `open`, `show`, `done`, bad name, unknown thread, unknown topic) give the same output and exit codes as base `main`, except the new usage line; the files are byte-equal after the same commands.
- Probe with chapters on that copy: bare `decide release`, `done T2`, `show release` refuse with the `CHAPTER.` form in `Next:`; `general.release` works; `move general.rust-port port` marks `general.T7` `(moved to port.T1 2026-12-08)`, opens `port.T1` with the old date, moves the topic file, makes both indexes; `done general.T7` refuses with `Next: blt-loop navigator done port.T1`.
- `Contract notes`: B115 has none; the handoff says none.

## Not verified

- `nav_index` (B113, used by every write) has the same unchecked read as lead-1. Out of scope for B115; not a finding here.
