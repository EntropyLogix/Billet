# Audit: B247, round 03 (gate)

## Verdict

changes needed

## Code state

The header `Code:` line matches the handoff (`HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 24054568fff8 untracked 1b35184ed01e`). `git status --short` in `/config/workspace/Billet-b247` shows the 19 modified files and the new `src/loop/navigate/channel.rs` that the handoff names. No other files changed. Probes and mutant copies ran in a temporary directory outside the repository and were removed after.

## Findings

### gate-1 (P2) Shared brainstorm listing drops the `shared:` prefix

- Kind: normal use
- Where: `src/loop/navigate/brainstorm.rs:667,677` (`brainstorm_list` passes `false` to `row_line` for open and closed rows), `src/loop/navigate.rs:147` (`shared_command` prefixes the first word after `brainstorm`)
- Problem: A missing shared brainstorm error prints `Next: blt-loop navigate brainstorm shared:--history`. Running that command lists shared brainstorms, but their labels have no `shared:` prefix (`- brainstorm ch2.idea ...`). The contract says every address emitted for a shared record, including labels and `Next:` commands, carries the `shared:` prefix. The command also routes a flag (`shared:--history`) as an address.
- Reproduce:
  1. Attach project `a` to a shared directory. Run `blt-loop navigate chapter shared:ch 'X'`, save a brainstorm `shared:ch.idea`, then run `blt-loop navigate show brainstorm shared:ch.missing`.
  2. The error ends with `Next: blt-loop navigate brainstorm shared:--history`.
  3. Run `blt-loop navigate brainstorm shared:--history`. It prints `- brainstorm ch.idea (2026-12-21; open): brainstorm/2026-12-21-ch.idea.md` without `shared:`.
- Expected: The shared brainstorm listing prints `shared:ch.idea`, and the printed `Next:` command runs and lists shared brainstorms with prefixed labels. Bare `blt-loop navigate brainstorm --history` remains a project-only listing. A CLI test proves this.

### gate-2 (P2) Shared path inside another Git work tree is accepted when Git fails

- Kind: forced failure
- Where: `src/loop/navigate.rs:595-625` (`git_worktree`)
- Problem: `git_worktree` returns `false` when Git cannot be started or when either `git rev-parse` exits nonzero for any reason. A repo with `fatal: detected dubious ownership` (exit 128) or a failing Git gives `false`, so `navigate shared DIR` accepts a path inside another project checkout, creates managed notes there and writes the setting. That breaks the refusal of shared paths inside any Git work tree and the rule that shared edits never make another project repository dirty.
- Reproduce: Create Git repos `a` and `b`. Put a `git` earlier on `PATH` that exits 128 with `fatal: detected dubious ownership in repository at ...` (exit 1 with no message also works). From `a` run `blt-loop navigate shared /path/to/b/inner-shared`. It exits 0, prints `Notes: made ...`, creates `index.md` and `open.md` inside `b`, and records the path in the loop file.
- Expected: When Git fails or cannot confirm the path is outside a work tree (any nonzero that is not Git's normal not-a-repository result), refuse with `shared notes cannot be inside a Git worktree.` and `Next: blt-loop navigate shared DIR`, leave `b` and the loop file unchanged. A CLI test with a failing Git proves this.

### gate-3 (P2) Missing tests for cross-notebook conflicts, moving general and chapter thread renumbering

- Kind: normal use (missing required test)
- Where: `tests/cli.rs:75760-76050` (`loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`); `src/loop/navigate/edits.rs:1826,2043-2061,2183-2188`
- Problem: The contract says tests prove cross-notebook conflicts and thread renumbering. No B247 test moves a topic, chapter or brainstorm onto an existing destination record in either direction, moves `general` across notebooks, or cross-moves a chapter whose moved thread old number differs from the destination next free number. In an isolated copy, the mutant `let new_n = *old_n;` at `src/loop/navigate/edits.rs:2183` passes the cross-move test: its only moved chapter thread is `T1` and the new destination chapter has no `thread_high`. Probes show the current code refuses conflicts and general without changes, and renumbers `T2` to `T1`, but no test guards these paths.
- Reproduce: In an isolated copy set the cross-chapter thread number to `*old_n` and run `cargo test --locked --test cli loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover -- --exact`. It exits 0.
- Expected: Extend the cross-notebook move test with: external topic, chapter and brainstorm destination conflicts in both directions (shared to project and project to shared) with refusal and both notebooks unchanged; `move chapter` of `general` in both directions; and a cross-chapter move of a chapter whose only moved thread is `T2` (remove `T1` first) or otherwise needs a new number, asserting the destination number (`T1`) and `thread_ids` owner. The renumbering test must fail the mutant above.

### gate-4 (P2) Missing tests for channel cursor and input behavior

- Kind: normal use (missing required test)
- Where: `tests/cli.rs:76052-76418` (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`); `src/loop/navigate/channel.rs:295-343,392,409-440`
- Problem: Four contract points have no test that fails on a break:
  1. Every reader skips own records while advancing. Dropping `message.sender != sender` at `channel.rs:392` passes the test, because the own-message check runs after `say` moved the cursor past it.
  2. `say` advances its own cursor past its new record. Removing the cursor write at `channel.rs:336-343` passes the test; no test reads the cursor after `say`.
  3. `inbox --wait` first prints and drains already-unread foreign records and exits. Removing the first `with_unread` in `wait_unread` (`channel.rs:409-423`) passes the test; every waiting case starts with no unread record.
  4. `say` validates one non-empty single line. Disabling `single_line(text)` at `channel.rs:298` passes the test; no test sends empty or control text to `say`.
- Reproduce: In an isolated copy apply each change and run the channel test; each exits 0.
- Expected: Add CLI checks so that each change fails:
  1. After an own `say`, reset or delete the own cursor, run `inbox`; it prints nothing for the own record and advances the cursor to that record's sequence.
  2. After `say`, the cursor file in the state directory equals the new sequence.
  3. With an unread foreign record, run `inbox --wait`; it prints the record and exits 0.
  4. `say` and `say --allow` with empty, newline and control text refuse with exit 2 and add no channel record.

### gate-5 (P2) Missing test for cruise output with no shared notes

- Kind: normal use (missing required test)
- Where: `tests/cli.rs:76420-76592` (`loop_navigator_cruise_reads_shared_channel_and_wakes`); `src/loop/cruise.rs:497-501`
- Problem: No cruise test runs without a `shared` key or with `shared: false`. In an isolated copy, adding `--- shared messages ---` to the `SharedDir::Unset` branch still passes the cruise test. The contract says existing output stays unchanged and no-shared/false compatibility is tested.
- Reproduce: In an isolated copy add the shared messages header to the `SharedDir::Unset` branch and run the cruise test; it exits 0.
- Expected: Run cruise in a project with no `shared` key and with `shared: false`; assert the output has no shared section and keeps the old `Next:` output, and no shared cursor state is needed. The test must fail on the change above.

## Verified claims

### Gates and handoff checks

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed (exit 0).
- `cargo test --locked -- --quiet`: passed (exit 0; 14 lib, 80 `blt-loop`, 894 `tests/cli.rs` with 1 ignored, 23 `tests/loop_prompts.rs`, 0 others).
- `cargo +1.89 test --locked -- --quiet`: passed (exit 0; same counts).
- No comments in added or edited Rust code: `git diff HEAD -- 'src/*.rs' 'src/**/*.rs' 'tests/*.rs' | rg '^\+.*(//|/\*)'` and `rg -n '//|/\*' src/loop/navigate/channel.rs` found none.
- Read the diff of `loop/roles/navigator.md`, `loop/README.md`, `src/loop/help.rs`, `src/loop/text.rs` and the new messages: Basic English; navigator role text and cruise question 10 match the contract; help and usage list the new commands and options.
- All six B247 CLI tests pass in the full suite: `tests/cli.rs:75170`, `75520`, `75760`, `76052`, `76420`, `76596`.

### Round-02 decision item D1

- D1 (literal `--` in `find` and runnable `Next:`): read `src/loop/navigate.rs:130-154`, `2778-2790` and `src/loop/navigate/views.rs:908-922`. `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes` passes. Probes ran every required form: `find shared:-- foo` matched only the dash decision; `find shared:--` printed `Next: blt-loop navigate find shared:-- --full` and running it showed the full record; `find -- shared:literal` printed and ran `Next: blt-loop navigate find -- shared:literal --full` on project notes; `find -- marker` searched `-- marker` and its quoted Next ran; `find --` searched `--` and its Next ran; `find foo shared:bar` stayed project-only; `find -- shared:literal --full` stayed project search.

### Full-round probe categories

- files: missing, unreadable, not made by the tool, empty: `checked by a probe` — missing, `chmod 000` and empty shared dirs refused with named messages and `Next: blt-loop navigate shared DIR` on start, load, addressed commands and channel commands; a plain file or a directory with a foreign file refused `navigate shared DIR`; corrupt `index.md` refused addressed commands and printed a named shared section on start/load with stderr empty; missing, empty, unreadable, malformed, non-increasing and no-final-newline channel files gave named errors and kept the cursor; corrupt cursor file fell back to 0 and advanced after output.
- a tool or command failing in the middle of a change: all or nothing: `checked by a probe` — a read-only destination topics directory made a cross-notebook topic move and a shared topic edit fail with exit 2; file hashes of both notebooks stayed equal and no journal files were left. The broken-pipe output test confirms cursor unchanged.
- parallel work: other loops, other issues changing main: `checked by a probe` — six concurrent `decide` commands from two projects into one shared topic produced decisions 1-6 without loss; opposite-direction cross-notebook moves from two projects both succeeded; a linked worktree used the main checkout's shared setting and saw the shared topic; the suite's eight parallel `say` and eight parallel `topic` commands passed.
- the repository: submodules, nested checkouts, renames, long histories: `checked by a probe` — `navigate shared DIR` refused paths in a nested Git checkout, a bare repo, an embedded checkout and a linked worktree, and refused the project path itself; a 227-byte nested shared path attached and created notes; re-running `navigate shared DIR` on an existing notebook kept its topics; uppercase chapter/topic names were refused.
- the system: another OS, another git version, long paths, a file system that ignores letter case: `checked by a probe` for long paths (227 bytes) and `~/` display in `config --show`; other OS and case-insensitive file system cases are in Not verified.
- a run started again or stopped in the middle: `checked by a probe` — `SIGKILL` of a polling `inbox --wait` left the notes directory lock free and a restarted wait received the next message; 30 `SIGKILL` runs of a cross-notebook chapter move gave only old (15) or new (15) state after recovery, 17 left a journal and recovery removed all journals with no partial state.

### Mutants

Mutants ran only in the isolated copy `/tmp/.../gate-b247-r03/mutant-repo` (deleted after), one product change at a time, each with only the test for that point:

- Shared settings and paths: caught — false treated as missing, overlap check dropped, Git worktree check dropped, `place` overlap dropped, missing-dir readable check dropped, config display swapped, talk stored as ask, talk `ask` ignored by `say`, missing-key refusal dropped, `shared --no` stored as empty, `shared` path not recorded.
- Routing, labels, find and pause: caught — shared current forced to `general`, `shared_address` identity, `find --` escape off, literal `--` stripped, later `shared:` word routed shared, `close` not routed, project pause off, cross-move pause off for topic and chapter, cross `move decision`/`move thread` named errors off, `use shared:` writing `current.md` into shared notes.
- Moves: caught — chain check off, stale chain filters off, open-thread refusal off, outbound and inbound redirect checks off, source `thread_ids` kept for topic and chapter, topic and chapter decision renumbering off, topic thread renumbering off, `replaced_by` rewrite off, chain rewrite off, same-notebook chapter brainstorm move off, cross-chapter thread renumber mutant `new_n = *old_n` **survived** -> gate-3.
- Channel: caught — malformed `Next:` repair off, sender basename, wait retry off, cursor written before output, cursor under project root, pair key without shared path, `--allow` changing talk, wait locks. Survived: own-record filter off, `say` cursor write off, wait initial drain off, `say` text validation off -> gate-4.
- Cruise and recovery: caught — cruise wake `has_msg = false`, ended cruise shared read off, secondary-first pair recovery rollback instead of forward commit. Survived: extra shared header in `SharedDir::Unset` -> gate-5.
- Points without mutants: navigator role text, cruise interview text, help, usage, README and snapshots (text); no-comments rule and README gates; probe-only system and parallel cases need none under the rules.

## Not verified

- Native Windows and macOS test runs; the new B247 tests in `tests/cli.rs` are `#[cfg(unix)]`.
- A file system that ignores letter case: not tested here.
- A cross-notebook chapter move with an internal `moved_to` link whose two ends move: no CLI path creates that state without handcrafted notes; the rewrite at `src/loop/navigate/edits.rs:2245-2250` was checked by reading only.
- Concurrent first-time `navigate shared DIR` from two projects when `~/.config/blt/` does not exist yet: not probed.
- "Source order" for source decision rows not in ascending number order: unchanged from round 01; numeric order is used.
