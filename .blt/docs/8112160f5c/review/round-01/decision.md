# Decision: B283, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Allow local `.blt/loop.json` in `blt-loop receive` without `.gitignore`

- Change: Update `check_main_changes_with` so an untracked or unconflicting `.blt/loop.json` in `self.main` (when it does not overlap `all_paths`) does not stop `blt-loop receive` with `main has changes that are not committed.`, and remove the `.git/info/exclude` workaround from `loop_local_file_in_receive`.
- Where: `src/loop/receive/preflight.rs:741-784`, `tests/cli.rs:79725`
- Done when: `loop_local_file_in_receive` passes with no `/.blt/loop.json` rule in `.gitignore` or `.git/info/exclude`.

### D2 (P2) Keep valid `.blt/loop.json` clean when the person's file has malformed JSON structure

- Change: Skip cross-file missing-profile checks on `.blt/loop.json` whenever the person's file exists and has no valid `supervisor.profiles` JSON object, skip cross-file missing-agent checks on `.blt/loop.json` whenever the person's file exists and has no valid `supervisor.agents` JSON object, and do not report `supervisor.default: no profile named ...` against a local `supervisor.profiles` that is not a JSON object.
- Where: `src/loop/config.rs:548-563`, `src/loop/config.rs:831-839`, `tests/cli.rs`
- Done when: Unit and CLI tests confirm that with a valid `.blt/loop.json` referencing a global profile or agent and `~/.config/blt/loop.json` set to `[]`, `{"supervisor": []}`, `{"supervisor": {"default": "g", "profiles": []}}`, or `{"supervisor": {"default": "g", "agents": [], "profiles": {"g": ...}}}`, `config --show` and `work` report problems only on `~/.config/blt/loop.json`.

### D3 (P2) Name the file that defines a failing agent in `agent_problems` refusals

- Change: Track which loop file(s) define the agent entries used in the resolved role table (across profile entries, local agent overrides, `--role` overrides, and saved cruise defaults) so `agent_problems` refusals in `work`, `session one`, and `navigate cruise` name the file (or both files) where the failing agent comes from, never blaming an untouched valid file or a deleted `.blt/loop.json`.
- Where: `src/loop/config.rs`, `src/loop/session.rs:715-735`, `src/loop/cruise.rs:1519-1521, 1658-1675, 1793-1804`, `tests/cli.rs`
- Done when: CLI tests verify that (1) a global profile using a local agent override or `--role` local agent with a missing CLI names `.blt/loop.json`, (2) a local profile using a global agent with a missing CLI names the person's loop file, and (3) after `.blt/loop.json` is deleted during a running cruise run, `--role` with a bad global agent names the person's loop file.

### D4 (P2) Fix saved `file` setting and `# choice profile` in running `navigate cruise` runs

- Change: Save the default profile's file path in cruise run settings so issues added without `--profile` record the default profile's file; update `file` in `Classified::Change` when `--profile` changes an issue's profile; and record `# choice profile NAME` in `Classified::Add` and `Classified::Change` whenever `!defaults.has_default || defaults.profile != name || defaults.profile_local != is_local`.
- Where: `src/loop/cruise.rs:1211-1275, 1519-1521, 1634-1636, 1685-1689, 1733-1737, 1808-1825, 2349-2386`, `tests/cli.rs`
- Done when: CLI tests verify that in a running cruise run (1) changing an issue between global and local profiles updates `file=` in its `roles` state, (2) starting with `--profile` from one file and adding an issue without `--profile` records the default profile's `file=`, and (3) creating or deleting `.blt/loop.json` with a same-named profile `same` and running `navigate cruise ID --profile same` records `# choice profile same` and shows `; profile same` in `Issues:`.

### D5 (P2) Complete the `Done when` test matrix and kill mutants for points 3 and 5

- Change: Add tests covering: (1) for `navigate cruise`: local agent replacing same-named global agent, `--role` over a local profile, default only in the person's file (both with no local file and with a local file that omits `default`), and a problem in the person's file; (2) for `session one`: default only local, default only in the person's file (with no local file and with a local file that omits `default`), and a problem in the person's file; (3) no mixing inside a profile or agent (global `same` with `gate` and `rounds`, and global `shared` with `peak_hours`, replaced by local `same` and `shared` without those keys); and (4) a person's loop file referencing a local-only profile or agent is refused even when `.blt/loop.json` defines it.
- Where: `tests/cli.rs:79221-79898`, `src/loop/config.rs:2396-2450`
- Done when: All new and existing tests pass under `cargo test --locked`.

### D6 (P3) Put `.blt/loop.json` in backticks in `loop/roles/navigator.md`

- Change: Wrap `.blt/loop.json` in backticks in `loop/roles/navigator.md` and update the two navigator prompt snapshots.
- Where: `loop/roles/navigator.md:197`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`
- Done when: `cargo test --locked --test loop_prompts` passes with `` `.blt/loop.json` `` in `navigator.md`.

### D7 (P3) Deduplicate loop-file reading, invalid-file rendering, and `receive` problem checks

- Change: Pass validated `LoopFiles` into `receive` audit profile resolution (or use `problems_refusal` so problem lines are printed instead of duplicating a header-only check in `src/loop/receive/audit.rs:476-501`), share one file-reading helper between `read_loop_file` and `read_local_loop_file`, and share one invalid-file tail in `settings_block`.
- Where: `src/loop/receive.rs:472`, `src/loop/receive/audit.rs:474-502`, `src/loop/config.rs:754-829, 1975-2068`
- Done when: The duplicated blocks are removed and all README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None.

## Sources

- `.blt/docs/8112160f5c/review/round-01/audit-gate.md` (`gate-1` to `gate-7`)
