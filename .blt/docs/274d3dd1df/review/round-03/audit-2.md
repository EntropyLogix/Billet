# Audit: B268, round 03 (2)

## Verdict

changes needed

## Code state

Code in `/config/workspace/Billet-b268` matches the round-03 handoff fingerprint (`HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff aa898b2b7ed9 untracked e69de29bb2d1`), confirmed by `blt-loop audit B268 --extra 2`.

## Findings

### 2-1 (P1) Writer list and start Writers line show the caller's unread messages from each writer instead of what each writer has read

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:637-666`
- Problem: Case group: per-writer read status in `blt-loop navigate channel` and in the `Writers:` line of `blt-loop navigate` start and `blt-loop navigate load`. `read_snapshot` sets `unread_counts[id]` from `own_state.read.get(id)` (how many messages sent by `id` the caller has not read) and never reads `state.read` of writer `id`. Cases: (1) after writer A sends 2 messages that writer B has not read, A's `blt-loop navigate channel` and A's start and `load` `Writers:` line print `B: ..., read all` instead of `2 not read`; (2) after writer B sends 3 messages and reads all messages in the channel while A has not read B's 3 messages, A's `blt-loop navigate channel` prints `- A (you): ..., read all` and `- B: ..., 3 not read` instead of `- A (you): ..., 3 not read` and `- B: ..., read all`; (3) no test checks from the sender's side that another writer shows `N not read` before reading and `read all` after reading.
- Reproduce: With isolated `HOME`, `XDG_CONFIG_HOME` and `XDG_STATE_HOME`, create two repositories `projA` and `projB`, set both to one channel directory and `talk free`, and run `blt-loop navigate inbox` in `projB`. With `CLAUDECODE=1`, run `blt-loop navigate say "m1"` and `blt-loop navigate say "m2"` in `projA`, then run `blt-loop navigate channel` and `blt-loop navigate` in `projA`: both print `projB: ..., read all`. Next send 3 messages from `projB`, run `blt-loop navigate inbox` in `projB`, and run `blt-loop navigate channel` in `projA`: it prints `- projA (you): ..., read all` and `- projB: ..., 3 not read`.
- Expected: For each writer `W`, `read all` or `N not read` in `blt-loop navigate channel` and in start and `load` `Writers:` gives how many valid messages in the channel `W` has not read by `W`'s own `read` map (other writers' messages with `n > W.read[other]`, plus `W`'s own `person` messages with `n > W.read[W]`), and tests verify `N not read` before `W` reads and `read all` after `W` reads.

### 2-2 (P1) Holding the writer lock across output blocks same-writer commands and deadlocks concurrent cruise readers

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:754-782`, `src/loop/cruise.rs:612-646,697-720,915-999,1064-1089,1145-1163`, `src/loop/engine.rs:226,1899`
- Problem: Case group: holding `WRITER.lock` across the `emit` callback in `with_read`. Cases: (1) while `inbox`, `inbox --wait`, `navigate` start, `navigate load`, or `cruise` blocks writing to a slow or unread stdout pipe, `WRITER.lock` remains held and blocks `navigate say` (even though `say` does not change read marks), `navigate channel`, `begin_listen`, and `ListenGuard` drop for that writer; (2) in `src/loop/cruise.rs`, `wait_return` locks `WRITER.lock` in `with_read` and then locks `cruise.read.lock` in `print_peeked_in_run`, whereas `wait_end_return`, ended `wait_cruise`, and `ended_run_read` lock `cruise.read.lock` in `take_cruise_end` and then lock `WRITER.lock` in `with_read`; when one cruise reader enters `wait_return` as the run ends and another enters `take_cruise_end`, the two processes wait on each other's lock forever.
- Reproduce: Case 1: send 40 messages of 4000 bytes from `projB`, spawn `blt-loop navigate inbox` in `projA` with stdout piped and not read, then run `blt-loop navigate say "urgent"` in `projA`; `say` blocks until `inbox` stdout is drained. Case 2: with unread channel messages on a project with an active cruise run, spawn `blt-loop navigate cruise --wait --wake off` so `wait_return` holds `WRITER.lock` inside `with_read`, write the run's `end` file, and spawn `blt-loop navigate cruise` so `take_cruise_end` holds `cruise.read.lock` and enters `with_read`; both processes hang indefinitely.
- Expected: A slow or stopped stdout reader does not block `navigate say` or `navigate channel` of that writer, and all cruise paths take cruise and channel locks in one consistent order that cannot deadlock while still saving read marks only after output succeeds and delivering each message to only one waiter.

### 2-3 (P1) inbox --wait prints bad-file warnings every 50 ms and hangs when a piped stderr fills

- Kind: forced failure
- Where: `src/loop/navigate/channel.rs:763-765,795-813`
- Problem: Case group: unconditional `stderr` warning writes inside `with_read` during `wait_unread` polling. `wait_unread` calls `with_read` every 50 ms even when there are no unread messages, and `with_read` writes `snapshot.warnings` to `stderr` on every call. Cases: (1) a single bad line in any writer's `.jsonl` or bad `.json` state makes `inbox --wait` write 20 duplicate `Warning:` lines per second instead of one warning line (contract item 3); (2) when `inbox --wait` runs with `stderr` piped and unread until exit, the OS pipe buffer fills and `stderr().write_all` blocks forever inside `with_read` while holding `WRITER.lock`, so `inbox --wait` does not return when a valid message arrives and blocks `navigate say` for that writer.
- Reproduce: Configure `projA` and `projB` on one channel, run `blt-loop navigate inbox` in `projA`, write `broken\n` to 10 writer `.jsonl` files in `DIR/channel/`, and spawn `blt-loop navigate inbox --wait` in `projA` with `stdout` and `stderr` piped. After 0.55 s `stderr` already has duplicate `Warning:` lines from every poll; after 3.5 s (64 KB pipe full), send a valid message from `projB`: `inbox --wait` stays hung and `blt-loop navigate say` in `projA` times out waiting for `WRITER.lock`.
- Expected: `inbox --wait` prints at most one warning line for a bad file instead of repeating it on idle polls, never fills `stderr` while waiting, returns when a valid unread message arrives, and does not stall holding `WRITER.lock`.

### 2-4 (P1) Commands overwrite a malformed own WRITER.json and read_writer silently ignores unreadable WRITER.jsonl files

- Kind: forced failure
- Where: `src/loop/navigate/channel.rs:356-359,462-512,546,740-743,770-780,815-834`
- Problem: Case group: bad or unreadable file handling in `channel.rs`. Cases: (1) when the caller's own `WRITER.json` exists and is malformed (`exists && !valid`), `read_state` returns empty `object` and `read` maps; `writer_status` (`navigate channel`, which calls `touch_seen` before `read_snapshot`), `say_as` (`navigate say`), and `begin_listen` (`inbox --wait`, `cruise --wait`) immediately overwrite `WRITER.json` with `"read": {}` and emit no warning, erasing all read marks and unknown fields (unlike `say_as` on a malformed own `WRITER.jsonl`, which refuses), while `with_read` (`inbox`, start, `load`, `cruise`) warns once, shows all historical messages a second time, and overwrites `WRITER.json` without its unknown fields; (2) in `read_writer` (`line 357`), non-`NotFound` read errors on `WRITER.jsonl` (for example `PermissionDenied` on `chmod 000`) return `(Vec::new(), None)` with no warning, hiding that writer's messages and reporting `read all`.
- Reproduce: Case 1: after `projA` reads messages so its `WRITER.json` has read marks and an unknown key, write `{corrupt json` to `projA`'s `WRITER.json` and run `blt-loop navigate channel` in `projA`: exit code is 0, `stderr` is empty, and `WRITER.json` is overwritten with `"read": {}` and no unknown key. Case 2: send a message from `projB`, run `chmod 000` on `projB`'s `.jsonl`, and run `blt-loop navigate inbox` and `blt-loop navigate channel` in `projA`: both exit 0 with empty `stderr` and print `projB: ..., read all`.
- Expected: Commands do not silently overwrite the caller's malformed `WRITER.json` or drop its read marks and unknown fields, `navigate channel` reports a bad state instead of erasing it before `read_snapshot`, and an unreadable `WRITER.jsonl` produces a warning naming the file without claiming `read all`.

### 2-5 (P2) First-use 20-message limit drops new replies when a writer first used an empty channel with say, list, or a wait

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:496,604,674-684,742,786,831`
- Problem: Case group: first-use tracking (`fresh` / `first_read`) when a writer's first action on an empty (or <=20-message) channel is `navigate say`, `navigate channel`, `inbox --wait`, or `cruise --wait`. Those commands write `WRITER.json` with `"read": {}` and leave `first_read` unset even when zero unread messages exist at that first use. When another writer later sends or syncs more than 20 messages before the first `inbox`, start, or `load` (or in one sync/burst during `--wait`), `read_snapshot` still treats the writer as `fresh` and drops `N` of those newer messages with `N older messages not shown`.
- Reproduce: Configure `founder` and `replier` on a new channel with `talk free`. With `CLAUDECODE=1`, run `blt-loop navigate say "hello"` in `founder` first while the channel is empty. Then send 25 messages `reply-01`..`reply-25` from `replier`, and run `blt-loop navigate inbox` in `founder`: `reply-01`..`reply-05` are skipped and marked read (`5 older messages not shown`).
- Expected: A checkout joining a channel that already has >20 messages still shows the last 20 and `N older messages not shown` on its first message-reading command (even after `say` or `navigate channel`), while a writer whose first use happened when the channel had no older messages loses none of the messages written after it joined.

### 2-6 (P2) Channel DIR validation and directory setup fail for new cruise channels, place overlaps, and file paths

- Kind: normal use
- Where: `src/loop/navigate.rs:535-549,1819-1842,1874-1886,2055-2069`
- Problem: Case group: channel directory setup and path validation across `navigate channel`, `navigate cruise`, and `navigate place`. Cases: (1) `blt-loop navigate channel NEW_DIR` saves `NEW_DIR` without creating it on disk; before another command creates `NEW_DIR/channel`, `channel_dir_for_root` sees `!real.is_dir()` and returns `Unavailable("channel is not readable.")`, so `navigate cruise` prints `channel is not readable.` and `navigate cruise --wait` neither acquires `.listen` nor wakes on messages; (2) `navigate place DIR` (`lines 2055-2069`) checks overlap against `shared_notes` but not against `channel`, allowing project notes to be moved onto or overlapping the configured `channel` `DIR` (violating contract item 4); (3) `validate_channel_path` does not check whether an existing path is a regular file, so `blt-loop navigate channel FILE` succeeds and later channel commands fail with `Not a directory`.
- Reproduce: (1) Run `blt-loop navigate channel /path/new_chan` (exits 0 without creating `/path/new_chan`), then run `blt-loop navigate cruise B1`: stdout prints `channel is not readable.` and `Next: blt-loop navigate channel DIR`. (2) Create `/path/new_chan` and run `blt-loop navigate place /path/new_chan`: exits 0 and places project notes in the channel directory. (3) Create file `/path/f.txt`, run `blt-loop navigate channel /path/f.txt` (exits 0), then run `blt-loop navigate channel`: exits 2 with `Not a directory (os error 20)`.
- Expected: A newly configured `channel DIR` works immediately in `navigate cruise` and `navigate cruise --wait`, `navigate place DIR` refuses paths that overlap the project's configured `channel` `DIR`, and `navigate channel DIR` refuses when `DIR` already exists as a non-directory file.

### 2-7 (P2) machine_id uses hex instead of a-z0-9, accepts unvalidated IDs that hide all own messages, and parse_message accepts invalid by values

- Kind: forced failure
- Where: `src/loop/navigate/channel.rs:95-115,150-197,338,628-635`
- Problem: Case group: ID and record field validation in `channel.rs`. Cases: (1) `machine_id()` takes 3 characters from `billet::ident::new_claim_id()` (hex `0-9a-f`, 4,096 values) instead of `a-z0-9` (46,656 values) from architecture D2 (`linux-k4p`); (2) `machine_id()` accepts any non-empty trimmed string from `STATE/blt-loop/machine-id` without checking the `<label>-<3chars>` rule enforced by `is_valid_writer_id()`, so an invalid `machine-id` file lets `navigate say` exit 0 and write `<id>.<hash>.jsonl`/`.json` files that `all_writers()` silently skips, making all messages and state of that machine invisible; (3) `parse_message()` accepts any non-empty non-control string for `"by"` instead of only `"project"`, `"person"`, or `"person-through"` (architecture D3 and D5), showing `"by": "bogus"` as a project message with no warning and advancing read marks past it.
- Reproduce: Write `LINUX-bad\n` to `$XDG_STATE_HOME/blt-loop/machine-id`, configure a channel and `talk free`, run `blt-loop navigate say "ghost"` with `CLAUDECODE=1` (exits 0: `Message 1 sent`), then run `blt-loop navigate channel`: zero writers are shown. Write `{"n":1,"time":"2026-12-23T00:00:01Z","by":"bogus","project":"p","text":"bad-by"}\n` to `DIR/channel/linux-aaa.123456.jsonl` and run `blt-loop navigate inbox`: exits 0 with empty `stderr` and prints `linux-aaa.123456 (2026-12-23T00:00:01Z): bad-by`.
- Expected: New machine IDs draw 3 random characters from `a-z0-9`, reading `STATE/blt-loop/machine-id` rejects values that do not form a valid writer ID, and `parse_message` rejects records whose `by` is not `"project"`, `"person"`, or `"person-through"` as a bad line with a warning and without advancing read marks past it.

### 2-8 (P2) Windows test suite never exercises channel writes, renames, locks, machine-id creation, or CLI commands

- Kind: normal use
- Where: `tests/cli.rs:83746-84758`, `src/loop/navigate/channel.rs:916-1067`
- Problem: Contract `Done when` requires channel tests on Linux, macOS and Windows, and round-02 decision D11 required Windows coverage. All 10 channel CLI tests in `tests/cli.rs` carry `#[cfg(unix)]`, and the 3 unit tests in `src/loop/navigate/channel.rs` only test `is_valid_writer_id`, `display_names`, `machine_name`, and `read_snapshot` on `fs::write`-created files. On Windows, zero tests run `machine_id` (`BCryptGenRandom` and `fs::hard_link`), `write_atomic` (`fs::rename` over an existing file and error on a file held open without share-delete), `local_lock`, `listen_lock`, `listening_now` (`LockFileEx`), `say_as`, `with_read`, `wait_unread`, or the `navigate channel|listen|say|inbox` CLI commands.
- Reproduce: Read `tests/cli.rs:83746,84158,84244,84345,84418,84472,84540,84613,84652,84756` and `src/loop/navigate/channel.rs:916-1067`; search `tests/snapshots/` and `tests/loop_prompts*` for `"channel"`, `"listen"`, `"say"`, or `"inbox"` (0 matches).
- Expected: Cross-platform tests that compile and run on Windows exercise `machine_id`, `write_atomic` replacement and Windows held-open rename failure, writer and listener file locks (`listening_now` while locked and after release), `say_as`, `with_read`, and the channel CLI commands.

### 2-9 (P3) NAVIGATE_USAGE and its snapshot drop [CHAPTER.]TOPIC from rename topic

- Kind: normal use
- Where: `src/loop/help.rs:35`, `tests/snapshots/loop/navigate/place/expected.json:5`
- Problem: `NAVIGATE_USAGE` changed `rename topic [CHAPTER.]TOPIC NEW` to `rename topic CHAPTER NEW`, dropping `[CHAPTER.]` and `TOPIC`, and `tests/snapshots/loop/navigate/place/expected.json:5` recorded that text. `src/loop/help.rs:373,383` and `src/loop/text.rs:146` still use `rename topic [CHAPTER.]TOPIC NEW`.
- Reproduce: Run `git -C /config/workspace/Billet-b268 diff main -- src/loop/help.rs tests/snapshots/loop/navigate/place/expected.json`.
- Expected: `NAVIGATE_USAGE` and `tests/snapshots/loop/navigate/place/expected.json` keep `rename topic [CHAPTER.]TOPIC NEW`, matching `COMMANDS` and `src/loop/text.rs`.

### 2-10 (P3) inbox prints N older messages not shown after the 20 messages while start, load, and cruise print it before them

- Kind: normal use
- Where: `src/loop/navigate/channel.rs:703-711`, `src/loop/navigate.rs:2334-2341`, `src/loop/cruise.rs:1076-1084`
- Problem: `format_messages` (used by `inbox` and `inbox --wait`) puts `N older messages not shown` after the 20 shown messages, whereas `print_channel_start` (start and `load`) and `emit_shared` (`cruise`) put `N older messages not shown` before the 20 shown messages.
- Reproduce: Put 25 messages in a channel, then run `blt-loop navigate` in one fresh project (`5 older messages not shown` appears before `msg-06`) and `blt-loop navigate inbox` in another fresh project (`5 older messages not shown` appears after `msg-25`).
- Expected: Every channel reader prints `N older messages not shown` in the same place (before the 20 newer messages, in time order).

## Verified claims

- README gates and full test suite in `/config/workspace/Billet-b268`:
  - `cargo fmt --all -- --check`: exit 0.
  - `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
  - `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0 (confirms D18 / `tests/cli.rs:80073`).
  - `cargo +1.89 check --locked --all-targets` (with isolated `CARGO_TARGET_DIR`): exit 0.
  - `cargo test --locked -q`: exit 0 (`blt`: 14 passed; `blt-loop`: 121 passed; `cli`: 1027 passed, 1 ignored; `loop_prompts`: 23 passed).
  - No comments in changed Rust files (`git diff main -- 'src/*.rs' 'src/**/*.rs' 'tests/*.rs'` checked for `//` and `/*`): confirmed, 0 matches.
  - Old code and Git-check removal (contract items 10 and 11): confirmed by reading `src/loop/navigate/channel.rs`, `src/loop/navigate.rs`, and `src/loop/cruise.rs` and grepping for `acquire_notes_scope`, `channel_path`, `sender_id`, `shared_dir_for_root`, and `navigator/channels`; old `channel.jsonl` and `STATE/blt-loop/navigator/channels/` are neither read nor deleted (`tests/cli.rs:83978-83990`).
- Mutants run in an isolated copy under `/config/workspace/Billet/tmp/` (deleted after the run):
  - D1 (shared notes isolated from channel; ended cruise uses channel): mutant in `src/loop/cruise.rs:611` forcing `wait_end_return` to `SharedDir::Unset` — killed by `loop_navigator_cruise_channel_separate_listen_and_two_waits` (exit 101). Also confirmed `tests/cli.rs:84160` verifies nothing is written when `channel` is unset.
  - D2 (signatures and own `person` vs `person-through`): mutant in `src/loop/navigate/channel.rs:640` dropping `own_person` selection — killed by `loop_navigator_channel_signatures_and_order` (exit 101).
  - D3 (`load` prints `--- channel ---`, marks read, sets `seen`, prints `Listen: always`): mutant in `src/loop/navigate.rs:2356` returning `Ok((false, ()))` so start/`load` do not commit read marks — killed by `loop_navigator_channel_shared_isolation_and_load` (exit 101).
  - D4 (read marks saved only after output succeeds): mutant in `src/loop/navigate/channel.rs:804` ignoring `emit` failure in `wait_unread` — killed by `loop_navigator_channel_broken_pipe_preserves_marks` (exit 101). Locking impact checked by probe (finding 2-2).
  - D5 (non-writer names ignored; short names never panic): mutant in `src/loop/navigate/channel.rs:99` changing `suffix.len() != 6` to `suffix.is_empty()` — killed by `--bin blt-loop navigate::channel::tests::valid_writer_ids_and_display_names_handle_collisions_and_bad_state` (exit 101).
  - D6 (shortest hash prefix >= 3 and distinct fallback on identical hash): mutant in `src/loop/navigate/channel.rs:621` falling back to `{suffix}` instead of `{writer}` when hashes match — killed by `loop_navigator_channel_machine_id_and_concurrent_first_use` (exit 101).
  - D7 (OS host name via `gethostname` / `COMPUTERNAME`): mutant in `src/loop/navigate/channel.rs:143` returning `"unknown"` — killed by `loop_navigator_channel_names_stray_files_and_hostname` (exit 101).
  - D8 (first-use 20-message limit after `say` or list on existing >20-message channel): mutant in `src/loop/navigate/channel.rs:675` changing `saturating_sub(20)` to `saturating_sub(19)` — killed by `loop_navigator_channel_first_use_twenty_and_later_writer` (exit 101). Empty-channel first-use case checked by probe (finding 2-5).
  - D10 (`Listen: always` chooses `cruise --wait` only while cruise is active): mutant in `src/loop/navigate.rs:2322` dropping `&& !cruise_paths.end.is_file()` — killed by `loop_navigator_cruise_channel_separate_listen_and_two_waits` (exit 101).
  - D13 (deterministic unknown field preservation in `.json` and `.jsonl`): mutant in `src/loop/navigate/channel.rs:735` re-encoding old JSONL lines instead of keeping `raw` bytes — killed by `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` (exit 101). Malformed own `.json` overwrite checked by probe (finding 2-4).
  - D17 (listener lock and `seen` across `inbox --wait` and active/ended `cruise --wait`, and two waits delivering each message once): mutant in `src/loop/navigate/channel.rs:283` returning `false` on `WouldBlock` in `listening_now` — killed by `loop_navigator_channel_listen_lock_two_waits_and_always_next` (exit 101).
- Points without mutants and why:
  - D9 (`navigate channel` bad-line warning), D15 (`Writers:` and list read status), CA4 / `machine_id` validation, and channel `DIR` / `place` validation: checked directly by probes (findings 2-1, 2-3, 2-4, 2-6, 2-7).
  - D11 (missing Windows runtime tests) and D12 (restored CLI checks at `tests/cli.rs:80848,83748,84615`): test-suite inspection and full `cargo test --locked -q` run (finding 2-8 for Windows coverage).
  - D14 (README, role texts, help, snapshots), D16 (`Listen: start (not set)` in `config --show`), and D18 (`#[cfg(unix)]` Windows clippy gate): text, configuration, and compile-gate points need no mutants per auditing rules; verified by reading `loop/README.md:829-863`, `loop/roles/navigator.md:35-48`, `loop/roles/config.md:137-140`, `src/loop/config.rs:2348-2351`, `src/loop/help.rs`, `src/loop/text.rs`, and running `loop_prompts` and Windows `clippy` (finding 2-9).

## Not verified

- Runtime test execution on macOS and Windows hosts (this audit ran on Linux; Windows target compilation passed via `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, and missing Windows channel tests are reported in 2-8). Running `cargo test --locked` on macOS and Windows after adding cross-platform channel tests would confirm runtime behavior on those systems.
