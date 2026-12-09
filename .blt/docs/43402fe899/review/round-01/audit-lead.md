# Audit: B115, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B115`: matches the handoff (HEAD `2eaa02010578a80749787e84dedfa29e2c166ace`, diff `0fc7f0ff1e41`, untracked `e69de29bb2d1`). `git status --short` in `/config/workspace/Billet-b115` showed the same four changed files before and after my probes and gates.

## Findings

### lead-1 (P1) A failed move loses the open threads and blocks the notes

- Where: `loop/bin/loop` `nav_move`, the three `mv` calls near the end (topic file, source `open.md`, target `open.md`). Same as audit-2 `2-1`.
- Problem: `move` moves the topic file and replaces the source `open.md` (threads marked `moved to`) before it writes the target `open.md`. If the last write fails, the threads are open nowhere. The indexes are not made again, so the source index still names a topic that is gone, and every later command refuses the notes as not made by blt-loop, with `Next: blt-loop navigator place DIR`.
- Reproduce: copy of the real notes, chapter `zed` added, `mv` shim on `PATH` that fails only for `.../chapters/zed/open.md`. `navigator move general.release zed` exits 2 (`cannot move topic general.release`). After it: `topics/release.md` is in `zed`, root `open.md` has T3, T5, T6 marked `(moved to zed.T1..T3 ...)`, `chapters/zed/open.md` has 0 open threads. `blt-loop navigator` and `navigator show general.navigator` then refuse: `the file .../topics/release.md was not made by blt-loop.`
- Expected: when any write of `move` fails, the notes stay as before the command (topic and open threads in the source, both indexes valid), and the command refuses. A test forces a failed write and checks this.

### lead-2 (P2) Start and named commands read the threads of `general` when another chapter is current

- Where: `loop/bin/loop` `nav_layout` (parse of root `open.md` with `nav_open_format`), called by `nav_start` and through `nav_need_dir` by every command. Same as audit-2 `2-2`.
- Problem: the contract says start "does not read topics or threads of other chapters", and the handoff claims it. With `zed` current, start and `show zed.api` read root `open.md`.
- Reproduce (uid 1001): chapter `zed`, `use zed`, `chmod 000` root `open.md`. `blt-loop navigator` and `navigator show zed.api` both print `awk: cannot open .../open.md (Permission denied)` and refuse the file. With read access back, both work.
- Expected: start with another chapter current, and a command on another chapter, do not read the threads of `general`; start takes the `general` count from its index. A test covers the case where `general` is not current.

### lead-3 (P2) Commands other than start read `current.md`, and a bad `current.md` cannot be fixed with `use`

- Where: `loop/bin/loop` `nav_layout` (`nav_current_format` on `current.md`), reached by every command. Same as audit-2 `2-3`. Docs: `loop/README.md` says "every read or write command never reads `current.md`".
- Problem: the contract says only start reads `current.md` and only `use` writes it. Every command parses it. A `current.md` whose second line is not a chapter name (for example `Zed`) makes every command refuse, `use general` too, with `Next: blt-loop navigator place DIR`, so the person cannot fix it with the tool.
- Reproduce: probe 1: second line `Zed`: `show zed.api`, `decide zed.api x`, `use general`, `use zed` all refuse `the file .../current.md was not made by blt-loop.` Probe 2 (uid 1001): valid `current.md` with mode `000`: `show zed.api` and `use general` print `awk: cannot open .../current.md` and refuse.
- Expected: only start reads the chapter name in `current.md`. `use` replaces it (it may still refuse a file without the blt-loop mark line, so it never takes over a foreign file). Other commands do not read it. The README says the same.

### lead-4 (P3) With no chapters, a bad topic name now gives the setup error first

- Where: `loop/bin/loop` `nav_topic` (`nav_need_dir` now runs before the name check). Same as audit-2 `2-4`.
- Problem: the contract says that with no chapters other than `general`, commands work as before. The error order changed.
- Reproduce: notes directory missing. Base `loop/bin/loop navigator topic BAD`: `"BAD" is not a topic name: ...`. Candidate: `the notes directory ... does not exist.`
- Expected: the bad name error comes first, as in B113.

## Audit-2 report

Report used: `audit-2.md` (Devin, `--extra`), finished, no report in progress.

| Finding | Verdict |
| --- | --- |
| 2-1 (P1) failed move | Accepted as lead-1. Reproduced; also found that the notes are blocked after it. |
| 2-2 (P2) start reads `general` threads | Accepted as lead-2. Reproduced. |
| 2-3 (P2) commands read `current.md` | Accepted as lead-3. Reproduced; also a bad name blocks `use`. |
| 2-4 (P3) bad topic error order | Accepted as lead-4. Reproduced. |
| Not verified: "every output line names the chapter" for raw Markdown, `- none` and `Not committed:` | Not a finding. `design.md` "Views and states" gives the exact outputs; the code matches them; raw topic and index text is under a `Chapter:` or `--- index (CHAPTER) ---` line. |

Its verified claims (gates, tests at the named lines, its mutants) match my own runs below.

## Verified claims

- Gates (run by me in `/config/workspace/Billet-b115`): `sh -n loop/bin/loop`, `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked` (13 lib, 352 cli), `cargo +1.89 test --quiet --locked` (13 lib, 352 cli): all exit 0.
- Old notes with no chapters work as before: probe on two copies of the person's real notes (`~/workspace/Billet-navigator`), with a temporary `XDG_CONFIG_HOME` and project. Start output before `--- instructions ---` is the same as base. The same command list (`show`, `decide`, `open`, `done t3`, `done T3`, `done T99`, `topic`, `topic BAD`, `show nope`) gives the same output with base and candidate, except the new usage line and the path, and the same files after it. No `current.md` is made.
- With chapters (probe on a copy): `chapter`, `chapter general`, `use`, start list (`general` first, counts, `(current)`), `Chapter: NAME: TEXT` with a colon, bare `decide`/`open`/`show`/`done T3` refused with the full form in `Next:`, `general.t5` case-folded, `move` with thread renumbering after the target's highest number and original dates, `done` on a moved thread pointing to the new ID, refusals for same chapter, missing topic, missing `FROM.`: all as in `design.md`.
- Mutants (copy in `tmp/`, tests `loop_navigator_*`, 12 tests; base run passes):
  - M1 bare topic accepted with chapters: killed (`loop_navigator_chapters_require_prefix_and_qualify_output`).
  - M2 bare `T3` accepted with chapters: killed (same test).
  - M3 start ignores `current.md`: killed (`..._start_chapter_and_use`, `..._git_and_foreign_files`).
  - M4 `use` does not write `current.md`: killed (same two tests).
  - M5 a named command takes the chapter from `current.md`: killed (`..._require_prefix_...`, `..._start_chapter_and_use`).
  - M6 `move` does not mark the source thread: killed (`loop_navigator_move_transfers_topic_and_open_threads`).
  - M7 `move` numbers from 1, not after the target's highest: killed (same).
  - M8 thread IDs prefixed with no chapters: killed (`loop_navigator_keeps_topics_threads_and_an_index`, `..._start_chapter_and_use`).
  - M9 an empty `chapters/` counts as chapters: killed (`..._start_chapter_and_use`).
  - M10 `move` also moves done threads: killed (move test).
  - M11 `chapter` writes `current.md`: killed (`..._start_chapter_and_use`, `..._git_and_foreign_files`).
  - M12 `done` on a moved thread not refused: killed (move test).
- No mutants for: role text, README and usage (text points, checked by reading and by `loop_navigator_role_text_and_docs`, `loop_shows_people_only_the_usage_forms`); `Not committed:` paths (audit-2 mutant killed, not repeated).
- Role text (`loop/roles/navigator.md`): same as `design.md` except Start step 4, which names the current chapter as the navigator note on B115 asks. No example chapter names (only `general` and upper-case placeholders). The loop-role warning is in "In the talk". Basic English. `loop/SKILL.md` not changed.
- Two sessions: no named command reads `current.md` to pick its chapter (code of `nav_parse_topic`, `nav_done`, `nav_move`; mutant M5 killed). The only reads are the layout check in lead-3.
- Navigator note on B115 (colon in `Chapter: NAME: TEXT`): done in code and tests. The contract and `design.md` still say `Chapter: CHAPTER — TEXT`; see "Not verified".

## Not verified

- Contract text: the contract point on start and `design.md` (views 1 and 3) give `Chapter: CHAPTER — TEXT`; the code follows the navigator note (colon). The contract should say the same as the code. This needs the person's yes; it is in the decision.
- `move` leaves temporary files (`open.md.append.*`, `move.log.*`) in the chapter directories only if the process is killed between `mktemp` and `rm`. I did not kill a run; no harm shown.
