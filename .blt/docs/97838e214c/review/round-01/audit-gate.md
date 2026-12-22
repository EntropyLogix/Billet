# Audit: B247, round 01 (gate)

## Verdict

changes needed

## Code state

Code matches the handoff (`HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff b268defac667 untracked 1b35184ed01e`), checked with `blt-loop fingerprint` and `git status --short` in `/config/workspace/Billet-b247`.

## Findings

### gate-1 (P1) Ended cruise run drops unread foreign channel messages

- Kind: normal use
- Where: `src/loop/cruise.rs:544-570`, `src/loop/cruise.rs:1502-1507`
- Problem: When a cruise run ends in the background before the navigator runs `blt-loop navigate cruise` with no IDs (for example, right after `blt-loop answer ID stop --reason ...` or when the last issue closes between cruise calls), `paths.end` already exists. `attempt` takes `ended_run_read` instead of `wait_cruise`. `ended_run_read` does not read the shared channel, prints no `--- shared messages ---` block, and does not advance the cursor.
- Reproduce: Attach two projects `proj1` and `proj2` to one shared notebook and set `talk` to `free` on `proj2`. Start a cruise run on `proj1` that stops on `B1`, answer `blt-loop answer B1 stop --reason "done"`, wait 1 second for the background driver to write `end`, run `blt-loop navigate say "msg"` in `proj2`, then run `blt-loop navigate cruise` in `proj1`. It prints `Run ended:` and `Next: none` without the message, and `blt-loop navigate inbox` in `proj1` still prints `msg`.
- Expected: `blt-loop navigate cruise` uses the same locked channel read, output and cursor-advance step on ended-run output as on live cruise output, prints unread foreign messages (or the shared error block when unreadable or malformed) before `Next: none`, and advances the cursor only after complete output.

### gate-2 (P1) Find Next command routes to the wrong target when text starts with shared:

- Kind: normal use
- Where: `src/loop/navigate/views.rs:910-916`, `src/loop/navigate.rs:129-141`, `src/loop/navigate.rs:156-163`
- Problem: When `find` matches a closed note without `--full`, its `Next:` line fails in two cases on the same path where the searched text begins with `shared:`:
  1. Project search (`blt-loop navigate find -- shared:literal`): `Nav::find` emits `Next: blt-loop navigate find shared:literal --full` without `--`. Running that `Next:` command routes to the shared notebook (or refuses when shared notes are not set) instead of searching project notes.
  2. Shared search (`blt-loop navigate find shared:shared:ops.other`): `prefix_find_arg` does not add `shared:` when the argument already starts with `shared:`. `Nav::find` emits `Next: blt-loop navigate find shared:ops.other --full`, which strips `shared:` when run and searches shared notes for `ops.other` instead of `shared:ops.other`.
- Reproduce:
  1. In project notes, add a decision containing `shared:literal`, close that decision, run `blt-loop navigate find -- shared:literal`, and run the printed `Next:` command. It prints `No notes match.` (or refuses if shared notes are off).
  2. In shared notes, add a decision containing `shared:ops.other`, close that decision, and run `blt-loop navigate find shared:shared:ops.other`. The printed `Next:` command is `blt-loop navigate find shared:ops.other --full`.
- Expected: For a project search whose text starts with `shared:`, the `Next:` command includes `--` (`blt-loop navigate find -- shared:literal --full`). For a shared search, the `Next:` command always adds one outer `shared:` prefix so running it searches shared notes for the same text (`blt-loop navigate find shared:shared:ops.other --full`).

### gate-3 (P2) Cross-notebook topic and chapter moves refuse after remove decision

- Kind: normal use
- Where: `src/loop/navigate/edits.rs:113-145`, `src/loop/navigate/edits.rs:1765-1785`, `src/loop/navigate/edits.rs:2069-2089`
- Problem: `remove decision` removes a decision row and removes its key from `meta.chain`, while keeping `(child, root)` entries in `meta.chain` when `root` was removed and keeping `replaced_by` on an older decision when the newer decision was removed. `check_decision_chains` refuses whenever an endpoint in `source_meta.chain` or `decision.replaced_by` is not in `moved_numbers`, even when that endpoint no longer exists anywhere in the source notebook. Moving that topic or moving the whole chapter across notebooks then fails with `cannot move with cross-notebook decision chain` even though no unmoved decision is linked to any moved decision. In addition, `decision_map[&number]` indexes without checking for a removed `replaced_by` target.
- Reproduce: In shared chapter `shared:ch1`, make topic `shared:ch1.t1`, add decision `N1`, add decision `N2` with `--replaces N1`, run `blt-loop navigate remove decision shared:ch1.t1 N1`, then run `blt-loop navigate move shared:ch1.t1 general` or `blt-loop navigate move chapter shared:ch1 local-ch1`. Both fail with `blt-loop: cannot move with cross-notebook decision chain`.
- Expected: A cross-notebook topic or chapter move refuses with `cannot move with cross-notebook decision chain` only when a replacement or shared chain root links a moved decision with an existing unmoved decision. When the other decision was removed and no existing unmoved decision is in that chain, the move succeeds without crashing, renumbers existing moved chain edges, and drops stale chain entries to removed decisions.

### gate-4 (P2) Shared notebook errors emit project-only Next commands, leak stderr on start, and skip refusal on an empty directory

- Kind: normal use
- Where: `src/loop/navigate.rs:770-775`, `src/loop/navigate.rs:924-928`, `src/loop/navigate.rs:1020-1039`, `src/loop/navigate.rs:1461-1476`, `src/loop/navigate.rs:1650-1677`, `src/loop/navigate.rs:2018-2111`
- Problem: Three cases share the cause that shared-notebook setup and layout checks reuse project-only error paths:
  1. `blt-loop navigate shared DIR` on a directory containing a file not made by `blt-loop` refuses with `Next: blt-loop navigate place DIR` (`place` is project-only).
  2. When a configured shared directory has a corrupt or unmanaged file (such as a bad `index.md`), `blt-loop navigate` and `blt-loop navigate load` call `deny` inside `layout` / `load_chapter`, leaking `blt-loop: the file ... was not made by blt-loop.\nNext: blt-loop navigate place DIR` to stderr while returning exit 0 and also printing `shared notes could not be read.\nNext: blt-loop navigate shared DIR` on stdout; addressed shared commands (`topic shared:x`) refuse with `Next: blt-loop navigate place DIR`.
  3. When a configured shared directory is empty (`State::Empty`), addressed shared commands (`topic shared:x`) refuse with `Next: blt-loop navigate make` (`make` is project-only), and `blt-loop navigate` / `blt-loop navigate load` print only `Notes: DIR` in the shared section with neither the shared index/threads/messages nor a named refusal and `Next: blt-loop navigate shared DIR`.
- Reproduce:
  1. Put `notes.txt` in `DIR` and run `blt-loop navigate shared DIR`.
  2. Attach a valid shared `DIR`, write `corrupt` to `DIR/index.md`, and run `blt-loop navigate` and `blt-loop navigate topic shared:x`.
  3. Empty `DIR` (`find DIR -mindepth 1 -delete`) and run `blt-loop navigate` and `blt-loop navigate topic shared:x`.
- Expected: Shared setup and shared commands never emit `navigate make` or `navigate place DIR`; they emit `Next: blt-loop navigate shared DIR`. On an empty or invalid configured shared directory, `navigate` and `navigate load` write nothing to stderr and print a named refusal with `Next: blt-loop navigate shared DIR` in the shared section, and addressed shared commands refuse with `Next: blt-loop navigate shared DIR`.

### gate-5 (P2) Missing required tests and surviving mutants for live cruise wake, live reader race termination, and secondary-first pair recovery

- Kind: normal use
- Where: `tests/cli.rs:75914-75966`, `tests/cli.rs:76014-76059`, `tests/cli.rs:76063-76191`, `.blt/docs/97838e214c/review/round-01/handoff.md:33-34`
- Problem: Three required test proofs from the contract are missing or do not catch their product mutant:
  1. `loop_navigator_cruise_reads_shared_channel_and_wakes` queues the message before starting `navigate cruise`, and its fake agent stops right away. Mutant `M11c` (`let has_msg = false;` in `src/loop/cruise.rs:332`) survives, and the handoff marks active cruise wake as `not verified`.
  2. The contract requires a test for `wait termination while another reader runs`. The handoff marks live `inbox --wait` termination while a second reader process races concurrently as `not verified` (the test writes the cursor file by hand under a manual directory lock).
  3. In `loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward`, `proj_dir` (`.../main/.navigator`) sorts before `shared_real` (`.../shared-notes`), so `find anything` always locks `primary` first and never runs the `!pair.primary` branch of `Scope::recover_pair` (`src/loop/navigate/batch.rs:664-678`). Mutant `M13` (rolling back instead of committing forward when `!pair.primary && committed`) survives.
- Reproduce:
  1. In a temporary copy, change `let has_msg = ...` at `src/loop/cruise.rs:332` to `let has_msg = false;` and run `cargo test --locked --test cli loop_navigator_cruise_reads_shared_channel_and_wakes -- --exact`. Exit is 0.
  2. Read `.blt/docs/97838e214c/review/round-01/handoff.md:33-34` and `tests/cli.rs:75914-75966`.
  3. In a temporary copy, change `recover_one(path, plan, false)?;` at `src/loop/navigate/batch.rs:668` to `recover_one(path, plan, true)?;` and run `cargo test --locked --test cli loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward -- --exact`. Exit is 0.
- Expected: Automated tests in `tests/cli.rs` prove active `cruise` wait waking when a new foreign record is published (catching `M11c`), live `inbox --wait` termination while another reader process runs concurrently, and secondary-first pair journal recovery for both rollback and forward commit (catching `M13`).

## Verified claims

### Gates and handoff checks

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked -- --quiet`: passed (14 lib, 80 `blt-loop` unit, 894 `tests/cli.rs` with 1 ignored, 23 `tests/loop_prompts.rs`, 0 `tests/test_paths.rs`).
- `cargo +1.89 test --locked -- --quiet`: passed (same counts).
- No comments in added Rust code: checked with `git diff da586d9b846cfa53ed25834b064d792d78bd98fd -- 'src/*.rs' 'src/**/*.rs' 'tests/*.rs' | rg '^\+.*(//|/\*)'` and `rg -n '//|/\*' src/loop/navigate/channel.rs` (no matches).
- Basic English in agent prose and messages (`loop/roles/navigator.md`, `loop/README.md`, `src/loop/help.rs`, `src/loop/text.rs`, `src/loop/*.rs`): read in full diff; concise and clear.
- Named B247 tests in `tests/cli.rs`: read assertion lines and ran each test individually (`loop_navigator_shared_setup_refusal_config_and_compatibility` at `75170`, `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes` at `75385`, `loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover` at `75510`, `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` at `75723`, `loop_navigator_cruise_reads_shared_channel_and_wakes` at `76014`, `loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward` at `76063`). All 6 passed; the 2 handoff rows marked `not verified` are recorded in `gate-5`.

### First-round probe categories

- files: missing, unreadable, not made by the tool, empty: `checked by a probe` — missing shared dir, `chmod 000` shared dir, plain file at shared path, `chmod 000` `channel.jsonl`, empty `channel.jsonl`, corrupt cursor file (falls back to 0), and invalid `shared-chapters` file (falls back to `general`) behaved safely; foreign files and empty shared dir uncovered `gate-4`.
- a tool or command failing in the middle of a change: all or nothing: `checked by a probe` — a cross-notebook move with `chmod 500` on destination `.navigator/topics` failed cleanly leaving source and destination unchanged; broken pipe on `inbox` left cursor unchanged.
- parallel work: other loops, other issues changing main: `checked by a probe` — concurrent `say` and `topic` writers across equal-basename projects lost no message or topic; a linked worktree (`git worktree add`) shared the main checkout's `shared` setting, chapter state and cursor.
- the repository: submodules, nested checkouts, renames, long histories: `checked by a probe` — `navigate shared DIR` refused paths inside a bare Git repo, a Git submodule in another repo, a nested Git checkout, and a linked worktree; moved a 30-decision topic after 30 channel messages; re-running `navigate shared DIR` with existing `channel.jsonl` and chapters kept data intact.
- the system: another OS, another git version, long paths, a file system that ignores letter case: `checked by a probe` — attached and initialized a >180-byte nested shared path, verified `~/` display shortening in `config --show`, verified `git rev-parse --show-toplevel` and `--is-inside-git-dir` run with `GIT_*` stripped, and checked lowercase ASCII chapter/topic rules.
- a run started again or stopped in the middle: `checked by a probe` — `SIGKILL` on a polling `inbox --wait` left no held lock and a restarted `inbox --wait` received the next foreign message; active `cruise` wait woke in <1s on a live `say`, while `cruise` called after background run completion uncovered `gate-1`.

### Mutants

All mutants were built and run only in an isolated temporary copy outside the repository (`$TMPDIR/gate-b247-r01/mutant-repo`), then deleted:

- Git-worktree refusal on `navigate shared DIR` (`M1a`, drop `git_worktree(&ancestor)` in `src/loop/navigate.rs`): caught by `loop_navigator_shared_setup_refusal_config_and_compatibility`.
- Shared-path overlap refusal on `navigate place DIR` (`M1b`, drop `SharedNotes::Path` overlap check in `src/loop/navigate.rs`): caught by `loop_navigator_shared_setup_refusal_config_and_compatibility`.
- Missing/unreadable shared directory refusal (`M2`, skip `is_dir`/`read_dir` error in `src/loop/navigate.rs`): caught by `loop_navigator_shared_setup_refusal_config_and_compatibility`.
- `config --show` `Shared notes: off (refused)` vs `off (not set)` (`M3`, `src/loop/config.rs`): caught by `loop_navigator_shared_setup_refusal_config_and_compatibility`.
- Per-project shared current chapter (`M4`, force `GENERAL` in `shared_current` in `src/loop/navigate.rs`): caught by `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`.
- Named refusal for `shared: false` vs missing `shared` (`M5`, `src/loop/navigate.rs`): caught by `loop_navigator_shared_setup_refusal_config_and_compatibility`.
- `shared:` prefix on `close thread` `Next:` redirect (`M6`, `src/loop/navigate/edits.rs`): caught by `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`.
- `find -- TEXT` project-only escape (`M7a`, route `-- shared:...` to shared in `src/loop/navigate.rs`): caught by `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`.
- Project pause does not block shared commands (`M7b`, run `check_pause` on `Route::Shared` in `src/loop/navigate.rs`): caught by `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`.
- Cross-notebook decision-chain refusal (`M8a`, bypass `check_decision_chains` in `src/loop/navigate/edits.rs`): caught by `loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`.
- Cross-notebook outside thread-redirect refusal (`M8b`, drop outside redirect check in `move_cross_chapter` in `src/loop/navigate/edits.rs`): caught by `loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`.
- `Meta.thread_ids` source removal on cross-notebook move (`M8c`, keep old `thread_ids` entry in `src/loop/navigate/edits.rs`): caught by `loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`.
- Start and load output unchanged when `shared: false` (`M9`, allow `SharedNotes::Refused` into `print_shared_start` in `src/loop/navigate.rs`): caught by `loop_navigator_shared_setup_refusal_config_and_compatibility`.
- Canonical sender ID distinct for equal project basenames (`M10`, use project basename as `sender` in `src/loop/navigate/channel.rs`): caught by `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`.
- `inbox --wait` retries when another reader wins the cursor race (`M11a`, exit on `count == 0` in `wait_unread` in `src/loop/navigate/channel.rs`): caught by `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`.
- Cursor advances only after complete output (`M11b`, write cursor before `emit` in `with_unread` in `src/loop/navigate/channel.rs`): caught by `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`.
- `cruise` wakes its wait when a new foreign record is published (`M11c`, `let has_msg = false;` in `src/loop/cruise.rs`): **not caught** -> recorded as `gate-5`.
- Primary-first pair journal forward commit (`M13b`, force rollback on `primary.done` in `src/loop/navigate/batch.rs`): caught by `loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward`.
- Secondary-first pair journal forward commit (`M13`, force rollback when `!pair.primary && committed` in `src/loop/navigate/batch.rs`): **not caught** -> recorded as `gate-5`.
- Channel cursors kept outside repositories so repos stay clean with `navigator_commit: on` (`M14b`, place cursor under `root` in `src/loop/navigate/channel.rs`): caught by `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`. (Note: dropping `if self.shared { return; }` in `Nav::git()` alone did not fail because `shared_dir` is outside any Git repository.)
- Points without mutants: navigator role instructions and cruise interview wording (`loop/roles/navigator.md`, `loop/README.md`), help and usage text (`src/loop/help.rs`, `src/loop/text.rs`), no-comments rule, and README build/test gates — text, documentation and gate checks need no mutants.

## Not verified

- Native Windows and macOS test runs (this machine runs Linux, and the new B247 tests in `tests/cli.rs` are gated `#[cfg(unix)]`).
- Concurrent first-time `navigate shared DIR` from two projects when `~/.config/blt/` does not exist yet (`write_loop_setting` creates the parent directory directly under the ancestor directory lock without a `Scope::publish_ref` marker).
