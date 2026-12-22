# Audit: B247, round 02 (gate)

## Verdict

changes needed

## Code state

The header `Code:` line matches the handoff (`HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 69e6cdd928f0 untracked 1b35184ed01e`). `git status --short` in `/config/workspace/Billet-b247` shows only the 19 modified files and the new `src/loop/navigate/channel.rs` that the handoff names.

## Findings

### gate-1 (P2) Find treats a leading `--` in shared text as an escape and prints broken literal `--` Next commands

- Kind: normal use
- Where: `src/loop/navigate.rs:228-239` (`route_request` for `find`), `src/loop/navigate.rs:2778-2787` (find dispatch strips `--`), `src/loop/navigate.rs:158-165` (`shared_command` does not prefix `--` for find)
- Problem: The contract says that when the first word of `find` begins with `shared:`, `find` strips that prefix and joins the remaining words as its text, and that `find -- TEXT` is the escape for project text that begins with `shared:`. The code strips `--` in find dispatch after `shared:` routing, so a shared search whose text begins with `--` loses that text. The code also strips `--` for project searches whose text is not `shared:...`, which changes existing unprefixed searches. For a shortened project search whose text is exactly `--`, the emitted `Next:` command cannot run. For a shortened shared search whose text is exactly `--`, `shared_command` skips the `shared:` prefix.
- Reproduce:
  1. Attach a project to shared notes. Add shared decisions with text `dash -- foo shared text` and `plain foo` in topic `shared:general.foo`. Run `blt-loop navigate find shared:-- foo`. It prints the topic and both decisions, because it searched for `foo`. Run `blt-loop navigate find shared:--`. It exits 2 with `blt-loop: give text to find.` and `Next: blt-loop navigate find shared:TEXT`.
  2. In project notes, add and close a decision with text `has -- marker`. Run `blt-loop navigate find -- marker`. It prints `Next: blt-loop navigate find marker --full`, because it searched for `marker` instead of the old text `-- marker`. Run `blt-loop navigate find --`. It exits 2 with `blt-loop: give text to find.`. Run `blt-loop navigate find -- --`; it prints `Next: blt-loop navigate find -- --full`; running that command exits 2 with `blt-loop: give text to find.`.
- Expected: `find shared:-- foo` searches shared notes for `-- foo` and matches only the decision that contains `-- foo`. `find shared:--` searches shared notes for `--` (or prints `No notes match.`), and any shortened `Next:` for a shared match keeps the `shared:` target and runs. `find -- shared:literal` keeps working as the project search for `shared:literal`. Other `find -- ...` project searches keep the old joined text, including `--` (`find -- marker` searches for `-- marker`; `find --` searches for `--`). Every shortened `Next:` command printed for text `--` runs and shows the full note.

## Verified claims

### Gates and handoff checks

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked -- --quiet`: passed (exit 0; 14 lib, 0 `blt` bin, 80 `blt-loop` bin, 894 passed and 1 ignored in `tests/cli.rs`, 23 `tests/loop_prompts.rs`, 0 `tests/test_paths.rs`, 0 doc-tests).
- `cargo +1.89 test --locked -- --quiet`: passed (exit 0; same counts).
- No comments in added or edited Rust code: `git diff HEAD -- 'src/*.rs' 'src/**/*.rs' 'tests/*.rs' | rg '^\+.*(//|/\*)'` and `rg -n '//|/\*' src/loop/navigate/channel.rs` found none.
- Added messages, help, `loop/README.md`, `loop/roles/navigator.md` and cruise interview text read in the diff: concise Basic English; the role text and interview wording match the contract.
- All six B247 CLI tests pass in the full suite (`tests/cli.rs:75170`, `75520`, `75712`, `76004`, `76372`, `76548`).

### Round-02 decision items and case groups

- D1 (ended cruise channel read, output, advance): read `src/loop/cruise.rs:321-590`, `1488-1625`; both `ended_run_read` call sites in `attempt` and the ended/not-ended `wait_cruise` output path use `emit_cruise_with_shared`, including `SharedDir::Unavailable` and `ChannelError` blocks before `Next: none`. The cruise test passes; mutant with `SharedDir::Unset` at the top of `ended_run_read` failed it at `tests/cli.rs:76436`.
- D2 (find `Next:` routing): read `src/loop/navigate/views.rs:901-922` and `src/loop/navigate.rs:129-180`, `228-239`, `2778-2787`. The routing test passes; mutants that remove the `-- ` Next prefix in `views.rs` and that make `prefix_find_arg` return the argument unchanged each failed the routing test (`tests/cli.rs:75646`, `75684`). The new probe for shared text starting `--` and project text `--` uncovered gate-1.
- D3 (cross-notebook moves after `remove decision`): read `src/loop/navigate/edits.rs:113-231`, `1738-2035`, `2009-2290`. The cross-move test passes for removed predecessor (`rm1`), removed successor (`rm3`), two moved decisions sharing a removed root (`rm2`) and refused split root (`rm4`); mutants that remove the `existing` filters in `check_decision_chains` and that keep moved source chain keys each failed it (`tests/cli.rs:51964`, `75952`).
- D4 (shared setup and layout refusals): read `src/loop/navigate.rs:820-830`, `920-1065`, `1461-1510`, `1638-1677`, `2007-2150`. The setup test passes; mutants that make `repair_next` project-only, set `quiet = false` in `print_shared_start`, and drop the `State::Empty` check each failed it (`tests/cli.rs:75390`, `75412`, `75476`). Probe: in a project with no notes and no `shared` key, `move shared:a.t b` and `move chapter shared:a b` refuse with `shared notes are not configured.` and `Next: blt-loop navigate shared DIR` (exit 2).
- D5 (new round-02 tests): read `tests/cli.rs:76004-76720`. Active cruise wake test fails when `has_msg` is forced to `false` (`tests/cli.rs:76468`, about 31 s); live/simulated wait race test fails when `wait_unread` exits on the retry count (`tests/cli.rs:76228`); secondary-first pair recovery test fails when the `!pair.primary && committed` branch rolls back instead of committing forward (`tests/cli.rs:76719`).
- Mutants ran only in the isolated copy `/config/workspace/Billet-b247/tmp/gate-mutant` (deleted after), one changed product file at a time, with only the test for that point.
- Points without mutants: help, usage, snapshots, navigator role text, README and cruise interview wording (text and documents need none); old unchanged round-01 probe points were not mutated again; the probes above need none.

## Not verified

- Native Windows and macOS test runs; the new B247 tests in `tests/cli.rs` are `#[cfg(unix)]`.
- A cross-notebook chapter move with an internal `moved_to` link whose two ends move: no CLI path creates that state without handcrafted legacy notes, and no B247 test covers it; the rewrite at `src/loop/navigate/edits.rs:2209-2212` was checked by reading only.
- Meaning of "source order" when source topic decision rows are not in ascending number order: a probe moved rows `[1,3,2]` to a project with next free numbers `1..3`, and the rows stayed `[1,3,2]` (numeric order mapping). Confirm with the contract author which order the contract requires.
- Concurrent first-time `navigate shared DIR` from two projects when `~/.config/blt/` does not exist yet (open point from round 01) was not probed again.
