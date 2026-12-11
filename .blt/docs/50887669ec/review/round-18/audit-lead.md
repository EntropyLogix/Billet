# Audit: B129, round 18 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B129` gave `Code: matches the handoff (HEAD 486d107e7f0bad61066f08d2a69b51f09ede9a3e
diff 694d1d2217e7 untracked deef5e8ac342)`. Worktree
`/config/workspace/Billet-b129`, branch `b129-port-blt-loop-to-rust`.
Stage 3 is commit `486d107` (`git log main..HEAD`); the diff of this
round is stage 4 only: `loop/bin/loop` (hand-off line), `src/loop/config.rs`,
`src/loop/main.rs`, `src/loop/text.rs`, `tests/loop_golden.rs`, and the new
`tests/golden/loop/config/**` and `tests/golden/loop/invoke/**`.
QA applies: this stage round is audited as a first round.

## Findings

### lead-1 (P2) Loop file and project config refuse JSON that 1.5.0 reads

- Kind: forced failure
- Where: `src/loop/json.rs:37` (`stream`: `std::str::from_utf8` and the
  strict `serde_json` parser), used by `read_loop_file`
  (`src/loop/config.rs:450`) and `read_project` (`src/loop/config.rs:108`).
- Problem: 1.5.0 reads these files with `jq` (1.7 on the recording
  machine). `jq` takes a string with bytes that are not UTF-8 and a lone
  low surrogate escape (`"\udc00"`), and puts U+FFFD in their place. The
  Rust code says the file is not valid JSON. So `config`, `config --show`
  and `invoke` give other output. This is not one of E1-E6.
- Reproduce (probe: run `v1.5.0` `loop/bin/loop` and the worktree script
  with `BLT_LOOP_RUST`, in a new repository, `XDG_CONFIG_HOME` in a
  temporary folder):
  - loop file `{"x":"\xff"}` (byte FF): `invoke` in 1.5.0 prints
    `- unknown key "x"`; Rust prints `- the file is not valid JSON`.
  - loop file with a valid profile whose `dev.model` is `"m\xfe"`:
    `config --show` in 1.5.0 prints `Invoke: here`, the profile rows
    (`dev        claude, m<U+FFFD>, e`) and the agent problems; Rust prints
    `Invoke: off (the loop file is not valid)` and
    `- the file is not valid JSON`.
  - same profile with `"model":"\udc00"`: 1.5.0 prints the rows with
    U+FFFD; Rust refuses the file.
  - `.blt/config.json` `{"prefix":"B","x":"\xff"}`: 1.5.0 prints
    `Loop mode: not set in .blt/config.json, ...`; Rust prints
    `Loop mode: the loop section of .blt/config.json is not valid:` and
    `- .blt/config.json is not valid JSON`.
  - A lone high surrogate (`"\ud800"`) is refused by both (same output).
- Expected: the same stdout, stderr and exit code as 1.5.0 for these
  files: bytes that are not UTF-8 and lone low surrogates become U+FFFD,
  as `jq` does. Recorded goldens from `v1.5.0` for the loop file and for
  `.blt/config.json`.

### lead-2 (P2) Unset HOME changes the stdout of config and invoke

- Kind: rare system
- Where: `src/loop/config.rs` `skill_file` (from `env_bytes("HOME")`) and
  the loop file path of `read_loop_file`.
- Problem: in 1.5.0 (`set -u`) an unset `HOME` makes `$HOME` fail; the
  path becomes empty. E1 allows leaving out the shell error lines, but
  stdout and exit code must stay as in 1.5.0. Rust builds paths from an
  empty `HOME` (`/.claude/...`, `/.config/blt/loop.json`).
- Reproduce (same probe):
  - `env -u HOME` with `XDG_CONFIG_HOME` set and a loop file with
    profiles, `config --show`: 1.5.0 prints
    `- agent claude has no blt-loop skill ( is missing); ...` (also for
    `agy` and `codex`); Rust prints
    `(/.claude/skills/blt-loop/SKILL.md is missing)`,
    `(/.agents/...)`, `(/.gemini/antigravity-cli/... or /.gemini/config/...)`.
  - `env -u HOME -u XDG_CONFIG_HOME`, `invoke`: 1.5.0 prints
    `Invoke: off (no loop file at )`; Rust prints
    `Invoke: off (no loop file at /.config/blt/loop.json)`. `config`
    likewise (`Loop file:  (does not exist)`, `Read:`/`Write:` lines and
    the `{{LOOP_FILE}}` fields of the role text are empty in 1.5.0).
  - Exit code is 0 in both.
- Expected: 1.5.0 stdout and exit code (empty path where 1.5.0 has one),
  no shell error lines (E1); a golden for each of the two forms (it is a
  shell-only fault, so a `written` case with its reason in the handoff is
  allowed under G3).

### lead-3 (P2) No test for the LOOP text of config and invoke with a line break

- Kind: normal use
- Where: `src/loop/text.rs:171` (`render_loop_name`, new in this round).
- Problem: when the program path or `BLT_DIR` has a line break, 1.5.0
  writes `{{LOOP}}` in the role text as `sh -c '...' sh`. Rust does the
  same (probe: `BLT_DIR` ending in a line break, `config` and `invoke`
  give the same bytes as 1.5.0, 7 and 11 `sh -c` lines). But mutant M17
  (`if !newline` made `if true`, so the plain name is always used) passes
  all of `tests/loop_golden.rs` and all 440 tests of `tests/cli.rs`.
- Reproduce: in a scratch copy apply M17, run
  `cargo test --locked -q --test loop_golden` and
  `cargo test --locked -q --test cli`: both pass.
- Expected: a recorded golden (Linux and macOS, name says so, G5) of
  `config` and `invoke` with `BLT_DIR` (or the program path) ending in a
  line break; M17 fails it.

## Verified claims

- Gates (run in the worktree, quiet output): `cargo fmt --check` pass;
  `cargo clippy --locked --all-targets -- -D warnings` pass;
  `cargo test --locked` pass (13 + 23 + 440 + 19); `cargo +1.89 test
  --locked` pass; `cargo clippy --locked --target x86_64-pc-windows-msvc
  --bin blt-loop --test loop_golden -- -D warnings` pass.
- D1 record before the port: in a scratch copy
  `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden
  loop_goldens -- --exact` passed and changed no file
  (`git status --short` empty). All 14 new cases are `"source":
  "recorded"`, 68 calls in total, as the handoff says. No written cases.
- Hand-off: `loop/bin/loop:11286` no longer lists `config` and
  `invoke`; `src/loop/main.rs:190-191` sends them to `config::run` and
  `config::invoke`. `tests/loop_golden.rs:991` checks both reach the
  stub; mutant M18 (no `invoke` dispatch) fails it and five goldens.
- E1: `tests/loop_golden.rs:1048` (invoke with no tools, config with
  only `blt` and `git`); probes with `PATH` missing `blt` and missing
  `git` give the 1.5.0 bytes.
- E5: `tests/loop_golden.rs:1095` is `cfg(windows)`; it compiles
  (Windows Clippy). Not run (no Windows machine).
- Probes, 1.5.0 against the hand-off, same bytes, exit code and stderr
  unless named in a finding:
  - files: loop file missing, empty, a folder, unreadable (mode 000, not
    root), two objects, array, trailing text, NUL, BOM, duplicate key,
    escapes, key order of problems, comment, very large number;
    `.blt/config.json` missing, empty, bad JSON, eight mode shapes;
    checked by a probe (lead-1 for not-UTF-8 bytes and `\udc00`).
  - profiles: default as object with `*`, rounds `2.0`, extra auditors,
    `agy` with empty effort, model with tab, line break, CR, ESC,
    U+2028, emoji pair, non-ASCII profile names, `%s` in effort, second
    `agy` skill path, relative `CLAUDE_CONFIG_DIR` and relative `PATH`
    entry from a subfolder: checked by a probe.
  - usage: `config x`, `config --show x`, `config --sho`, `config --`,
    `config ''`, `invoke x`, `invoke --help`; no registry for both:
    checked by a probe.
  - a tool or command failing in the middle of a change: not used here,
    because `config` and `invoke` write no files.
  - parallel work: not used here, because both commands only read.
  - the repository: linked worktree, linked worktree of a bare
    repository, `BLT_DIR` absolute, relative, empty and ending in a line
    break: checked by a probe. Submodules and long histories: not used
    here, because registry lookup is the stage 1 code and these commands
    read no history.
  - the system: paths of 600 bytes: checked by a probe; unset `HOME`:
    checked by a probe (lead-2); a working folder ending in a line break
    (`config` refuses in 1.5.0, Rust uses its own registry: E4, B147, as
    allowed); macOS, Windows and a case-insensitive file system: not
    used here, no such machine; night mode has no CI run.
  - a run started again or stopped in the middle: not used here, because
    both commands write nothing.
- Mutants (scratch copy, each run against `tests/loop_golden.rs`; one
  per behavior point of the stage):

  | Mutant | Point | Result |
  | --- | --- | --- |
  | M1 | `config` usage refusal | caught: config/forms, config/project |
  | M2 | `--show` prints no Role, Read, Write, role text | caught: 9 config cases |
  | M3 | Root line from the caller's folder | caught: config/unix-blt-dir |
  | M4 | mode problems block | caught: config/project |
  | M5 | `(does not exist)` mark | caught: config/project |
  | M6 | `Invoke: off (not set)` | caught: config/profiles, config/project |
  | M7 | `default for` keys of an object default | caught: config/profiles, config/unix-profiles-diagnostics |
  | M8 | default rounds 3 | caught: same two |
  | M9 | extra auditor numbers from `audit-2` | caught: same two |
  | M10 | agent not on PATH | caught: config/unix-profiles-diagnostics |
  | M11 | `CLAUDE_CONFIG_DIR` | caught: same |
  | M12 | second `agy` skill path | caught: same |
  | M13 | skill paths from the registry root | caught: same |
  | M14 | `invoke` rules for values other than `off` | caught: 4 cases |
  | M15 | `invoke` usage refusal | caught: invoke/files |
  | M16 | `Next:` line for a bad loop file | caught: invoke/files, invoke/unix-entry |
  | M17 | `{{LOOP}}` with a line break | not caught (lead-3); also not by `tests/cli.rs` |
  | M18 | `invoke` dispatch | caught: 5 cases and the hand-off test |
  | M19 | missing loop file in `invoke` | caught: invoke/directory, invoke/files |
  | M20 | `(default)` mark of a text default | caught: config/profiles |
  | M21 | agent problems sorted | caught: config/unix-profiles-diagnostics |
  | M22 | bad loop file in settings | caught: config/files, config/profile-problems |
  | M23 | row padding | caught: 2 cases |
  | M24 | `default effort` | caught: 2 cases |
  | M25 | `BLT_DIR` in `{{BLT}}` | caught: config/unix-blt-dir |
  | M26 | `invoke` relative loop path from the caller's folder | caught: config/relative-xdg |
  | M27 | profile mark in the profile line | caught: 2 cases |

- Previous decision (round 17 D1): goldens recorded first, all recorded,
  `config`, `config --show`, `invoke`, usage refusals, success paths, and
  missing, bad and good loop files with profiles are covered; goldens
  pass against shell and hand-off; CLI tests pass with the hand-off on;
  gates pass; no push, no CI (night mode); stage 3 committed before
  (Q3). Open: lead-1, lead-2 (behavior not as 1.5.0), lead-3 (mutant not
  caught).
- No comments added in code (diff read). No role or template text
  changed (`git diff --stat` has no `loop/roles` or `loop/templates`).
- The `blt-loop` header printed no `Contract notes:` IDs, so no finding
  for missing contract notes.

## Not verified

- macOS and Windows runs of the new goldens and of
  `invoke_prefers_appdata_over_xdg_config_home`: no such machine, night
  mode has no CI run. The CI check by hand of the night mode note would
  confirm them.
- Other `jq` versions (1.6) for lead-1: only `jq-1.7` is on this
  machine; the recorder uses the same machine.
