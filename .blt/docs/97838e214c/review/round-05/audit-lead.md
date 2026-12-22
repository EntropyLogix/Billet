# Audit: B247, round 05 (lead)

## Verdict

changes needed

## Code state

The header `Code:` line says the worktree matches the handoff (`HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 19c2deafae1d untracked 1b35184ed01e`). `git status --short` in `/config/workspace/Billet-b247` shows the 19 modified files and the untracked `src/loop/navigate/channel.rs` named in the handoff. I changed nothing in the worktree. Probes ran with copied binaries from the worktree build and with fresh `HOME` directories under the default `TMPDIR` (shared notes must be outside every Git work tree, so they cannot be in the project `tmp/`). Mutants ran in a copy at `/config/workspace/Billet/tmp/lead-b247-r05/copy`. All of these are removed at the end.

## Findings

### lead-1 (P1) `say` moves the cursor over unread foreign records, so those records are never shown

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:340` (`let next_cursor = read_cursor(&cursor).max(message.seq);` in `say`).
- Problem: `say` sets this project's cursor to the sequence of its new record. Every foreign record with a lower sequence that this project has not read yet is now behind the cursor. `inbox`, `inbox --wait`, the start and load sections and cruise never print it. This breaks the contract: "Every reader skips own records while advancing and prints each foreign record once." Case group (one cause, the cursor write in `say`):
  - one project answers (or writes) before it reads its inbox: the other project's earlier message is lost for it;
  - two projects write at about the same time: each one loses the other's messages;
  - a cruise or `inbox --wait` reader of the same project that has not run yet loses the records too, because it uses the same cursor.
- Reproduce (probe, fresh `HOME`, projects `a/app` and `b/app`, both `navigate shared S` and `navigate talk free`):
  1. `a$ blt-loop navigate say "from A"` → `Message 1 sent`; `b$ blt-loop navigate say "from B"` → `Message 2 sent`; `b$ blt-loop navigate inbox` prints nothing (exit 0); `a$ blt-loop navigate inbox` prints `from B`. Both cursor files hold `2`. `channel.jsonl` holds both records.
  2. Six `say` commands from each project in parallel, then `inbox` in each: A printed 0 of B's 6 records, B printed 1 of A's 6 records.
  The channel test (`tests/cli.rs:76487-76491`) only checks a first record with no unread foreign record before it, and after the parallel burst (`tests/cli.rs:76511-76550`) it does not read the inbox of either project.
- Expected: After `say`, every foreign record that was unread before it is still unread, and the next reader prints it once. The own new record is still never printed to its sender (readers already skip own records). The cursor moves past the new record only when no unread foreign record is before it. A test shows: A says, B says without reading, B's `inbox` prints A's record; and after parallel `say` from two projects, each project's `inbox` prints every record of the other project once.

### lead-2 (P3) Four contract points have no test that fails when they break

- Kind: normal use
- Where: `tests/cli.rs` (setup test `loop_navigator_shared_setup_refusal_config_and_compatibility`, channel test `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`); product code is right (checked by probes below).
- Problem: These mutants pass the tests for their point. Case group: missing assertions for contract points that the code meets today.
  - `L1`: drop `real.starts_with(other)` from the overlap check at `src/loop/navigate.rs:1596-1597`. The setup test puts project notes inside the main checkout, so the Git work-tree refusal also refuses every overlap case there (the test accepts "overlap" or "Git worktree"). Overlap with project notes placed outside Git (`navigate place DIR`) is not proven. Probe on the real code: with notes at `base/notes`, `navigate shared` for `base/notes`, `base/notes/child`, a symlink into `base/notes` and `base` all refuse with `shared notes overlap the project, loop file or project notes.`
  - `L11`: `unwrap_or("ask")` → `unwrap_or("free")` at `src/loop/navigate.rs:1747`. No test runs `say` with no `talk` key; the default `ask` (permission) is not proven.
  - `L12`: remove the `if self.shared { return; }` early return of `Nav::git` (`src/loop/navigate.rs:1381-1384`). The test with `navigator_commit: on` checks only that the repositories stay clean, not that shared edits skip the commit path (no `Not committed:` or commit output on shared edits).
  - `L20`: write the loop-file `shared` setting before `setup` in `Nav::shared` (`src/loop/navigate.rs:1680-1711`). No test checks that a refused setup (for example a foreign file in DIR) leaves the loop file without `shared`. Probe on the real code: `navigate shared base/foreign` (with `x.txt` in it) refused with `was not made by blt-loop` and `config --show` still printed `Shared notes: off (not set)`.
- Reproduce: apply one mutant at a time in a copy and run `cargo test --locked --test cli <test> -- --exact`; each passes.
- Expected: Tests fail for each mutant: overlap refusal with project notes outside Git (equal, shared inside notes, symlink into notes); `say` refused with no `talk` key; no commit-path output for a shared edit with commits on; a refused `navigate shared DIR` leaves the loop file unchanged.

## Verified claims

### Gates (run by me in the worktree)

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked -- --quiet`: exit 0 (14 lib, 0, 80, 896 passed / 1 ignored CLI, 23, 0, 0).
- `cargo +1.89 test --locked -- --quiet`: exit 0 (same counts).

### Round-04 decision D1

- Read `src/loop/navigate.rs:1680-1711`: `Nav::shared` calls `Scope::notes_blocking(&self.dir, self.settings.as_ref())` and `recover_notes(self.settings.as_ref())`; the loop-file scope stays held through `setup`, `commit` and `write_loop_setting`.
- Probe: fresh `HOME` with no `.config`, `XDG_*` unset, project outside `HOME`: `timeout 10 blt-loop navigate shared ~/new-shared` exited 0, made `index.md`, `open.md`, `topics/`, and the loop file has the canonical path.
- Mutant `L24` (`notes_blocking(&self.dir, None)`): caught by `loop_navigator_shared_first_setup_and_concurrent_fresh_config` (timeout at `tests/cli.rs:75617`).

### Contract notes

- CA1 (handoff: done): checked by a probe. With the shared directory moved away, `navigate` printed the project section, then `shared notes are not readable.` and `Next: blt-loop navigate shared DIR`, exit 0; `topic local2` in project notes still worked; shared commands refused with the same named message.
- CA2 (handoff: done): checked by a probe. With the project paused, `topic shared:p`, `say` and a shared-to-shared move worked; `topic local` and both cross-notebook moves (project to shared and shared to project) refused with the pause message and `Next: blt-loop navigate resume`.

### Normal use (probes)

- Setup and settings: `config --show` printed `Shared notes: off (not set)`, the path, `Shared notes: off (refused)`, `Talk: ask (not set)`, `Talk: free`, `Talk: ask`. `navigate shared --no` then `topic shared:x`, `inbox` and `say` refused with `shared notes were refused.` and the `Next:` line; start output of the refused project had no shared section.
- Routing and output: `topic/decide/show/chapter/use/open/done/close thread/reopen thread/rename topic/remove topic` with `shared:` worked and printed `shared:` addresses; `use shared:ops` then `topic shared:deploy` made `shared:ops.deploy`; `find shared:notebook` printed `decision shared:general.net 1`; `find -- shared:x` searched project notes.
- Moves: `move general.net shared:ops` renumbered the moved decision to the next free shared number (2); `move chapter shared:ops ops2` and `move chapter ops2 shared:ops3` moved the chapter with new numbers and kept the replacement chain (only the active decision shown).
- Start and load: start showed `--- shared notes ---`, the shared index, open threads with `shared:` labels, `Unread foreign messages: 1` and the text; a second start showed `0`.
- `say` with `talk: ask` refused with `Next: blt-loop navigate say --allow 'need permission'`; `--allow` sent one record and `config --show` still printed `Talk: ask`.

### Full-round cases

- files: missing, unreadable, not made by the tool, empty: checked by a probe. Missing shared directory (above); `chmod 000 channel.jsonl` → `inbox` refused with `cannot read ...: Permission denied`, start printed the project section and that line; an extra `{"bad":1}` line → named malformed-record refusal with the repair `Next:` line for `inbox`, `say` and start; a directory with a foreign file → refused, loop file unchanged; an empty existing directory → set up in the managed format.
- a tool or command failing in the middle of a change: all or nothing: checked by a probe. `chmod 555` on the shared `topics` made `move general.net shared:general` exit 2 with `cannot write .../topics/net.md`; SHA-256 of every file in both notebooks was the same before and after, and no `.blt-nav-*` file remained.
- parallel work: checked by a probe. Twelve parallel `say` from two projects gave sequences without loss in `channel.jsonl` (but see lead-1 for the readers); six parallel `topic shared:taN` all made their files.
- the repository: checked by a probe. A shared path in a missing directory under a nested Git checkout and a symlink into another project's checkout both refused with `shared notes cannot be inside a Git worktree.`. Long histories: not used here, because the work-tree check reads no history.
- the system: long paths checked by a probe (a path with three 60-byte parts was set up, exit 0). Another OS, another Git version and a case-insensitive file system: in "Not verified".
- a run started again or stopped in the middle: checked by a probe. `SIGKILL` of `inbox --wait` after 1 s; a shared topic edit then worked at once; a new `inbox --wait` printed the next foreign record (`wake A`) and exited.

### Mutants (my own, in the copy; one at a time, only the test for the point)

- Caught: `L2` overlap "notes inside shared" dropped (setup test, `tests/cli.rs:75305`); `L3` loop-file overlap dropped (setup, 75305); `L4` Git check skipped for a missing path (setup); `L5` `Talk: ask (not set)` label (setup, 75215); `L6` cursor not moved past own records (channel, 76496); `L7` refused shown as not configured (setup, 75261); `L8` `find shared:` prefix not stripped (routing, 75749); `L15` shared current chapter not per project (routing, 75746); `L17` wait counts all records (channel, 76644); `L21` `say` does not write its cursor (channel, 76488); `L22` cursor not advanced in cruise (cruise, 76896); `L24` round-04 D1 (above).
- Survived: `L1`, `L11`, `L12`, `L20` (lead-2).
- The gate's 90 mutants cover the other points (moves, chain and thread-link refusals, owners, pause, wait race and lock release, malformed records, pair recovery); I read its list and did not repeat them.
- No mutants for text points (help, usage, README, navigator role, cruise question 10); I read their diffs: Basic English, and they match the contract.

### Gate report (round 05)

- The gate has no findings. Its survived mutants: `Ch9` (equal sequence boundary) and `R16` (`find shared:-- shared:...`) are rare cases beyond the listed tests; `Ch13` changes only timing; `C21` has no CLI path. I agree they are not findings here.

## Not verified

- Native Windows and macOS runs, another Git version and a case-insensitive file system.
- Lock order when two projects with different loop-file directories point their shared paths near the other's loop-file directory during first setup (needs a crafted cross-project setup).
- A cross-notebook chapter move with an internal `moved_to` link whose two ends move (no CLI path without handmade notes); read only at `src/loop/navigate/edits.rs:2208-2211`.
