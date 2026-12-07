# Handoff: B113, round 01

## Summary

New role `blt-loop navigator`: one long session with the person. It keeps
decisions and open threads in plain Markdown notes, with tool commands that
keep the format and the index. The notes directory comes from the person's
loop file, else from the project config, else `.navigator` in the main
checkout. The language of the notes is asked at the first start and kept in
the loop file. Role text from the draft, in `loop/roles/navigator.md`.

## Decisions

- Command names. Person form: `blt-loop navigator` (the start; it prints
  the state and the role text). Internal forms: `navigator make`,
  `navigator place DIR`, `navigator language TEXT`, `navigator topic NAME`,
  `navigator decide TOPIC TEXT`, `navigator open TOPIC TEXT`,
  `navigator done THREAD`, `navigator show TOPIC`. They ask nothing.
  `decide`, `open` and `language` join the rest of the words with spaces.
- Notes layout: `index.md` (made again after each change: topics with the
  number of decisions and open threads, and the number of open threads);
  `open.md` (`# Open threads`, lines `- [ ] Tn DATE TOPIC: TEXT`; a done
  thread becomes `- [x] Tn DATE TOPIC: TEXT (done DATE)` and stays);
  `topics/NAME.md` (`# NAME`, `## Decisions`, lines `- DATE: TEXT`). The
  person may add other text to a topic file; `decide` adds at the end of the
  `## Decisions` part. Dates are UTC `YYYY-MM-DD`. Thread numbers go on
  from the largest. Topic names: `[a-z0-9][a-z0-9-]{0,39}`. Text must be one
  line without control characters.
- Notes directory, in this order: the person's loop file
  `"navigator": {"ROOT": {"dir": "PATH"}}` (ROOT is the main checkout root;
  PATH absolute, `~`, or `~/…`); the project `.blt/config.json`
  `"loop": {"navigator": "PATH"}`, relative to the main checkout root
  (absolute or `~` is a config problem, as an unknown mode is); else
  `ROOT/.navigator`. The `loop` section may now have `navigator` without
  `mode`; then the mode is unset, as before.
- `navigator place DIR` writes `dir` in the loop file: `~` paths and
  absolute paths as given, a relative path made absolute from ROOT. Then it
  makes the directory. The loop file is written with `jq`, so its layout
  changes; its other keys stay.
- Language: kept in the person's loop file
  (`"navigator": {"ROOT": {"language": "TEXT"}}`), not in the project
  config: it is the person's choice, and a colleague may want another.
- Git: blt-loop never commits. When the notes directory is in a Git work
  tree and has changes, the start and each change end with
  `Not committed: FILE, FILE` (paths from the notes directory). Outside Git,
  when Git ignores the notes, or when all is committed: no line.
- An invalid loop file: the start warns and uses the project config;
  `place` and `language` refuse.
- Role text: `loop/roles/navigator.md`. Rules as in the draft; changed
  words: step 1 reads the output of `blt-loop navigator` (it is the start),
  steps 3 and 4 name the commands, the notes rule names the commands one
  per line, and notes are written in the language of the notes.
- `navigator` is added to the "never start a role" list of
  `invoke-off.md`, and to the "always here" list of `invoke.md`. The
  configurator keeps the `navigator` keys as they are.

## Changes

- `loop/bin/loop`: `navigator` in usage and dispatch; `nav_*` functions and
  `role_navigator`; `MODE_FILTER` takes `navigator`; `LOOP_FILTER` takes
  `navigator` with `dir` and `language`.
- `loop/roles/navigator.md`: new role text.
- `loop/SKILL.md`: `navigator` in the description, argument-hint and
  Syntax; the navigator exception.
- `loop/README.md`: `## Navigator` section; `navigator.md` in Layout.
- `loop/roles/config.md`, `loop/roles/invoke-off.md`,
  `loop/roles/invoke.md`: `navigator` as above.
- `tests/cli.rs`: three navigator tests; usage forms and two help/role
  assertions updated.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Index after topics and threads are added | tests/cli.rs:25080 (`- api: 1 decisions, 2 open threads`, `Open threads: 2`) |
| Thread marked done with date, not removed | tests/cli.rs:25086-25106 (`- [x] T1 DATE api: Check v2 (done DATE)`, refuses done again and unknown thread) |
| Start reads only index and open threads | tests/cli.rs:25113-25125 (`--- index ---`, only T2 under `--- open threads ---`) |
| Default notes directory | tests/cli.rs:25020 (`.navigator (default) does not exist`, make/place hints) |
| Set notes directory (project config, relative to main root) | tests/cli.rs:25139, 25152 (from a linked worktree: Root and notes of the main checkout) |
| Absolute or empty project path refused | tests/cli.rs:25174-25190 |
| Loop file overrides, `~` allowed; place writes the loop file | tests/cli.rs:25196-25222 |
| Invalid loop file: warning, project config used | tests/cli.rs:25227 |
| Uncommitted notes message in Git | tests/cli.rs:25042-25052; none after commit: 25119 |
| No message outside Git | tests/cli.rs:25145, 25146 |
| Language question at the first start only | tests/cli.rs:25248-25275 (asked, kept, not asked again; another project asks) |
| `navigator` in the skill usage | tests/cli.rs:16070 (`loop_shows_people_only_the_usage_forms`: argument-hint equals person forms; internal forms list at 16099) |
| Role text from the draft | `loop/roles/navigator.md`; diff against `.blt/docs/82e110affe/navigator-role.md` |

## Contract notes

- "keeps the answer in the config": kept in the person's loop file, per
  project root (see Decisions). If the person wants it in the project
  config, it is a small change.
- The contract says "`start`"; the start is `blt-loop navigator` with no
  argument, as other roles start.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked`: passed (13 + 292).
- `cargo +1.89 test --locked`: passed (13 + 292).
- Manual probe in a temporary project under `tmp/`: start, make, place,
  language, topic, decide, open, done, show; probe removed, `git status` of
  the main checkout unchanged.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b113
Branch: b113-add-the-navigator-role-to-blt-loop
Fingerprint: HEAD d97bec0eabdaeea82a34183a5707f2438f367aa4 diff ef849e0ac8c6 untracked ba48eb785a2e
