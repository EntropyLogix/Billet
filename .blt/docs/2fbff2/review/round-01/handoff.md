# Handoff: B67, round 01

## Summary

`blt-loop work` runs role sessions in Antigravity (`agy`): the loop file
accepts `agy` (with `"effort": ""` for `agy` only), `ANTIGRAVITY_AGENT=1`
chooses `agy` without the loop file, the skill check accepts either
`agy` skill directory, `launch` starts and resumes `agy` sessions with
`stream-json`, `session answer` resumes the same conversation, and
`session probe agy` works. Tests use a fake `agy`; one real full round ran
with every role in `agy` and the supervisor in `claude`.

## Changes

- `loop/bin/loop`:
  - `LOOP_FILTER` `entry`: `agy` is a valid agent; for `agy` an `effort` of
    `""` passes the check (the key stays required); the error is
    `use "claude", "codex" or "agy"`.
  - `own_agent`: `agy` when `ANTIGRAVITY_AGENT=1`, after `claude` and `codex`.
  - `skill_file` for `agy`: the first of
    `~/.gemini/antigravity-cli/skills/blt-loop/SKILL.md` and
    `~/.gemini/config/skills/blt-loop/SKILL.md` that exists; with neither,
    the text names both (used by `agent_problems`).
  - `launch`: `agy --output-format stream-json --dangerously-skip-permissions
    [--model M] [--effort E] --add-dir DIR... [--conversation SID] -p TEXT`;
    TEXT is the prompt, an empty line and the `supervised.md` text.
  - `session_run`: for `agy` with no `sid`, saves the first
    `conversation_id` of the log.
  - `session_start`: `call=/blt-loop ROLE ID` for `claude` and `agy`.
  - `session_answer`: the missing-id refusal covers `codex` and `agy`
    ("the agy session id of ... is not in its log").
  - `session_probe`: accepts `agy`; refusal `use claude, codex or agy`.
    An empty EFFORT gives no `--effort` (same `launch`).
- `loop/roles/config.md`: `agy` as agent, the empty effort and when to use
  it, step 6 form `session probe agy MODEL ""`.
- `loop/README.md`: supervisor names the three agents; loop file (`agy`,
  empty effort, `ANTIGRAVITY_AGENT=1`, the two skill directories); role
  sessions (`agy` command line; writes not limited to the given
  directories, unlike `claude` and `codex`; network, unlike `codex`; id
  from the log and `--conversation`; role text after the call for `codex`
  and `agy`).
- `README.md`: the blt-loop part names `agy` role sessions, their full
  permissions and network, with a link to `loop/README.md#supervisor`.
- `tests/cli.rs`: `loop_command` removes `ANTIGRAVITY_AGENT` and
  `ANTIGRAVITY_CONVERSATION_ID`; `Supervised::command` drops PATH entries
  with `agy`; the fake agent acts as `agy` (init line with
  `conversation-id`, a second line with another id, `FAKE_NO_ID`);
  `install_skill` knows `agy` and `agy-config`; two existing assertions
  take the new error text; four new tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Loop file: `agy` accepted, `agy` with `"effort": ""` accepted | `tests/cli.rs:11183` `loop_file_accepts_agy_and_its_empty_effort`: `work` ok, roles show `dev agy, gem, default effort` and `lead agy, gem, high` |
| `claude`/`codex` with empty effort are errors | `tests/cli.rs:11183`: refused with `supervisor.profiles.p.dev.effort: not a text` (claude) and `...closer.effort: not a text` (codex) |
| Unknown agent error names `claude`, `codex`, `agy` | `tests/cli.rs:11226`, `:10789`, `:10804` |
| No loop file + `ANTIGRAVITY_AGENT=1` gives every role `agy` | `tests/cli.rs:11232`: `Profile: none: every role runs in agy ...`; `ANTIGRAVITY_CONVERSATION_ID` alone is not enough (refused "cannot tell which agent") |
| Skill check: either directory is enough; neither names both | `tests/cli.rs:11246` (refusal names both paths); then ok with only `~/.gemini/config/...` and ok with only `~/.gemini/antigravity-cli/...` |
| Start args without model/effort, prompt `/blt-loop dev ID` + empty line + `supervised.md` | `tests/cli.rs:11276` `loop_sessions_run_agy`: first 3 args fixed, only `--add-dir` pairs until `-p`, no `--model`/`--effort`, prompt starts `/blt-loop dev {id}\n\n# Supervised session\n` |
| Start args with model and effort; with model and empty effort | `tests/cli.rs:11276` loop over profiles `full` (`--model gem --effort high --add-dir`) and `plain` (`--model gem-low --add-dir`) |
| Resume args: same + `--conversation ID` before `-p`; id is the first `conversation_id`; TEXT = resume prompt + empty line + `supervised.md` | `tests/cli.rs:11347` and the next asserts; `sessions.jsonl` session `conv-<pid>`, not the later `"later"` id |
| Question and answer path of an `agy` session | `tests/cli.rs:11276`: wait shows the question, `Resumed: 01-dev (agy, ...)`, `ended, exit code 0` |
| Refusal when the log has no id | `tests/cli.rs:11412` |
| `session probe agy` with and without effort; refusal for unknown agent | `tests/cli.rs:11418` `loop_probe_runs_agy` (`probe agy, gem-low, default effort: ok`, no `--effort`), `:11463` |
| Tests give the same result with `ANTIGRAVITY_*` set and real `agy` on PATH | `tests/cli.rs:7465`, `:10572`; command `ANTIGRAVITY_AGENT=1 ANTIGRAVITY_CONVERSATION_ID=x cargo test -q` with `/config/.local/bin/agy` (1.5.22) on PATH: all pass (11, 176) |
| `config.md`, `loop/README.md`, `README.md` | `git diff main -- loop/roles/config.md loop/README.md README.md` (read, not tested by a doc test) |
| Real run | see below |

Real run (commands run by the developer, 2026-12-03):

- Project: a throwaway git project `tmp/agyrun/proj` under the main
  checkout (git-ignored `tmp/`), `blt init`, `.blt/config.json`
  `{"loop": {"mode": "worktree"}}`, issue B1 "Add a greeting script"
  whose contract makes `dev` ask Hello or Hi.
- Supervisor: `claude` (this session, Claude Code), running the worktree
  script `/config/workspace/Billet-b67/loop/bin/loop work B1` with
  `XDG_CONFIG_HOME` pointing to a separate loop file, so the person's
  `~/.config/blt/loop.json` was not changed.
- Profile `agyrun`: every role `agy`; `dev` `gemini-4-neon-medium` with
  `"effort": ""`, `lead` `gemini-4-neon` with `high`, `closer`
  `gemini-4-neon-low` with `""`.
- Full round: `dev` asked "which greeting word should `greet.sh` use:
  `Hello` or `Hi`?" in `questions/01-dev.md`; the person answered `Hello`;
  `session answer` resumed it; `lead` accepted; `closer` merged and closed
  B1 (`main`: `0bef747 Add a greeting script`, `192c492 Close Add a
  greeting script`). Every session exit code 0.
- `agy` session ids (from `sessions.jsonl`): dev
  `d105fd96-4b6c-41ac-8d86-1782f3be685a` (both lines, start and resume;
  the dev log has 100 `conversation_id` fields, all this id, so the resume
  used the same conversation), lead `5dffef76-f0b9-4eaa-83d7-b678dc9e2131`,
  closer `2ebea390-b308-4172-991e-6c1cb43aad16`.
- `dev` worked in the linked worktree `tmp/agyrun/proj-b1` (branch
  `b1-add-a-greeting-script`; `git worktree list`; `greet.sh` and
  `README.md` changed there; `sh greet.sh Ann` printed `Hello, Ann`), with
  `cwd` Root (log `init.cwd`).
- Role text not taken as arguments: the dev log shows the skill command
  `blt-loop dev B1 || ~/.gemini/antigravity-cli/skills/blt-loop/bin/loop dev B1`.
- `trustedWorkspaces` of `~/.gemini/antigravity-cli/settings.json` has
  `/config/workspace/Billet`, the parent of the run's Root; the Root
  itself (`/config/workspace/Billet/tmp/agyrun/proj`) is not in the list.
  The run worked.
- Limit: the `agy` sessions ran the installed copy of the skill
  (`~/.gemini/antigravity-cli/skills/blt-loop`, not this branch) for their
  own `blt-loop ROLE ID` call; the supervisor commands and the session
  runner (`session _run`, `launch`) were this branch's script. The role
  commands are not changed by B67.
- The throwaway project, its state directory and its loop file were
  removed after the run.

## Checks run

- `cargo fmt --check`: ok.
- `cargo clippy -q --all-targets -- -D warnings`: no output, exit 0.
- `cargo test -q`: all pass (11 + 176).
- `ANTIGRAVITY_AGENT=1 ANTIGRAVITY_CONVERSATION_ID=x cargo test -q` with a
  real `agy` on PATH: all pass (11 + 176).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b67
Branch: b67-run-blt-loop-role-sessions-in-antigravity-agy
Fingerprint: HEAD d82dc1aa25c95c8141ed9cfeccfe46ebfbe2ed3b diff 4012aef24437 untracked e69de29bb2d1
Change: 225d8a342b8e0b8e6d8c87e547fe69cb6cbbda26
