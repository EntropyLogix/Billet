# Architecture: B67

## Goal

`blt-loop work` runs role sessions in Antigravity (`agy`) as it does in
`claude` and `codex`: from a profile with `"agent": "agy"`, and, without a
loop file, when the supervisor itself runs in `agy`.

## Decisions

What `agy` 1.5.22 can do. The architect checked each point with a real run
of `agy` in a temporary directory, and read `agy --help`, the built-in
`conversations` skill and the live docs (`antigravity.google/docs/cli/*`).

| Need | `agy` | Checked by |
|---|---|---|
| run without a person | `-p PROMPT` (`--print`). `-p` takes the next argument as the prompt, so `-p` comes last, with the prompt right after it. | run: `-p` before `--output-format` gave exit 2: "-p took "--output-format" as its prompt" |
| session id | not chosen up front. The first line of `--output-format stream-json` is `{"event":"init","conversation_id":...}`; the last line is `{"event":"result","result":{...}}`. | run |
| resume | `--conversation ID` with the same flags; the session remembered its earlier turn | run |
| model, effort | `--model M --effort E`. `--effort` works with a base model name (`gemini-4-neon` + `high`: ok). It is an error with a name that has a level (`gemini-4-neon-low` + `high`: "conflicts") and with an Orchestrator model ("--effort is not supported"). Without `--effort` every model works. | run |
| error exit code | not 0 (1 for a bad model or effort, 3 for a used-up quota) | run |
| permissions | `--dangerously-skip-permissions` approves every tool call (the `agy` command denylist still applies). `--mode auto` on this account: "not available for this account; continuing in the default mode". In the default mode, `-p` silently denies calls that need a person; it worked here only because the person's `settings.json` has `toolPermission: always-proceed`. | run, docs |
| extra directories | `--add-dir DIR` (repeatable) | run: writes in the directory worked |
| system prompt | no flag and no settings key | `--help`, docs |
| skill call | `/blt-loop ARGS` at the start of the `-p` text runs the skill. `$ARGUMENTS` in `SKILL.md` is not replaced; the skill's fallback line ("use the text after the skill's command") covers this. | run |
| running inside `agy` | `ANTIGRAVITY_AGENT=1` (also `ANTIGRAVITY_CONVERSATION_ID`) in the agent's shell | run: `env` |
| skill directories | `~/.gemini/antigravity-cli/skills/` and `~/.gemini/config/skills/` (the two that `loop/install.sh --agy` writes) | docs, `loop/install.sh` |

Decisions agreed with the person:

1. **Permissions: `--dangerously-skip-permissions`.** `claude` uses
   `--permission-mode auto` and `codex` the workspace-write sandbox with
   automatic review: both are limited automatic modes. In `agy` the same
   mode is `--mode auto`, but it is not on every account, and its fallback
   gives a session that does nothing. So `agy` gets full automatic approval
   and `--add-dir` for Root, the code worktree and the session's temporary
   directory. Writes are not limited to these directories. `loop/README.md`
   says this in plain words. The flag is fixed in the code, as for the
   other agents.
2. **Empty effort for `agy`.** In the loop file, an `agy` entry may have
   `"effort": ""`; then `launch` gives no `--effort`, and `agy` uses the
   model's own level (needed for Orchestrator models and for model names
   with a level). The key stays required. For `claude` and `codex` an empty
   effort is still an error. `session probe agy MODEL ""` tests such an
   entry.

Decisions of the architect:

3. **Output `stream-json`.** The id is in the first line of the log, so
   blt-loop can read it even when the session ends early, and the log shows
   the steps. After the run, `session_run` reads the first
   `conversation_id` from the log into `sid`, as it reads `thread_id` for
   `codex`.
4. **Role text in the prompt.** There is no system prompt flag, so the
   text of `roles/supervised.md` goes after the skill call, after an empty
   line, as for `codex`. The call is `/blt-loop ROLE ID` (as for `claude`).
5. **Detection.** `own_agent` gives `agy` when `ANTIGRAVITY_AGENT=1`, after
   the checks for `claude` and `codex`.
6. **Skill check.** `agent_problems` accepts the blt-loop skill for `agy`
   in either directory; the message names both when neither has it.
7. **Devin** is not part of this issue.
8. **Resume prompt (CA2).** The resume `-p` text is the resume prompt of
   `session_run`, an empty line, and the text of `roles/supervised.md`, as
   for `codex`. One rule for both agents that have no system prompt flag.
9. **Probe (CA3, CA4).** `session probe` accepts `agy`; its refusal for
   an unknown agent names `claude`, `codex` and `agy`. `loop/roles/config.md`
   step 6 shows `session probe agy MODEL ""` for an empty effort.
10. **Network (CA5, round 2 CA2).** `launch` does not use the `agy`
    sandbox (on this machine every command in it failed, and `agy` still
    gave exit 0). So an `agy` session has the network of a normal shell.
    `loop/README.md` says, next to the write permissions: its writes are
    not limited to the given directories, unlike `claude` and `codex`; it
    has network access, unlike `codex` (`claude` has network too).
11. **Real run (CA1).** The run checks what only a real run can: `dev` in
    `agy` in the `worktree` mode (the worktree comes only from `--add-dir`,
    `cwd` is Root), the question from an `agy` role and its resume, and
    the role text not taken as arguments of the skill call. The supervisor
    runs in `claude` or `codex`; `agy` as the supervisor is not tested.
12. **Test isolation (round 2 CA1).** The gates run also in an `agy`
    shell (the `dev` session of the real run), where `ANTIGRAVITY_AGENT=1`
    and `ANTIGRAVITY_CONVERSATION_ID` are set and the real `agy` is on
    PATH. `loop_command` in `tests/cli.rs` removes both variables, as it
    removes `CLAUDECODE` and `CODEX_THREAD_ID`, and the PATH filter of
    `Supervised::command` also drops directories that have `agy`. So the
    tests give the same result with and without these variables and with
    a real `agy` on PATH. A test that wants `agy` sets the variable or puts
    the fake `agy` in its own `bin`.

## Approach

`launch` for `agy`, start:

```
agy --output-format stream-json --dangerously-skip-permissions \
    [--model M] [--effort E] --add-dir DIR... -p "PROMPT

SUPERVISED TEXT"
```

Resume: the same, with `--conversation SID` before `-p`. The `-p` text is
the resume prompt of `session_run`, an empty line, and the text of
`roles/supervised.md` (decision 8). `session answer` refuses an `agy` session with no
`sid` with the same words as for `codex` ("the agy session id of ... is not
in its log").

## Affected code

- `loop/bin/loop`:
  - `LOOP_FILTER` (`entry`): accept `agy`; for `agy` an empty `effort`
    text is valid; the error names `"claude"`, `"codex"` or `"agy"`.
  - `own_agent`, `skill_file` or `agent_problems` (two directories for
    `agy`).
  - `launch`: the `agy` case.
  - `session_run`: read `sid` from the log for `agy`.
  - `session_start`: `call=/blt-loop ...` for `agy`.
  - `session_answer`: the missing-id refusal for `agy`.
  - `session_probe`: accept `agy`; an empty effort passes no `--effort`;
    the refusal for an unknown agent names `claude`, `codex` and `agy`.
- `loop/roles/config.md`: `agent` may be `agy`; empty effort for `agy` and
  when to use it; step 6 shows `session probe agy MODEL ""` (Basic English).
- `loop/README.md`: loop file, supervisor without the file, role sessions
  (the `agy` command line; its writes are not limited to the given
  directories, unlike `claude` and `codex`; it has network access, unlike
  `codex`).
- `README.md`: the blt-loop part.
- `tests/cli.rs`: a fake `agy` on PATH that records its arguments and
  prints `stream-json` lines, as the fake `codex` does. `loop_command`
  removes `ANTIGRAVITY_AGENT` and `ANTIGRAVITY_CONVERSATION_ID`; the PATH
  filter of `Supervised::command` drops directories with `agy` (decision
  12).

## Steps

1. Test isolation in `tests/cli.rs` (decision 12), then the loop file
   check (`LOOP_FILTER`) and its tests.
2. `own_agent` and the skill check, with tests (no loop file, supervisor
   with `ANTIGRAVITY_AGENT=1`; skill in each of the two directories; skill
   missing).
3. `launch`, `session_start`, `session_run`, `session_answer` for `agy`,
   with tests of the start and resume arguments, the saved `sid`, and the
   question and answer path.
4. `session_probe agy`, with tests (with and without effort; the refusal
   for an unknown agent).
5. `loop/roles/config.md`, `loop/README.md`, `README.md`.
6. Gates, then one real run with `agy` (decision 11, the contract).

## Risks and open questions

- **No directory limit.** `--dangerously-skip-permissions` lets a role
  session write outside Root, the worktree and its temporary directory.
  Accepted by the person; written in `loop/README.md`.
- **Arguments of the skill call.** `agy` does not replace `$ARGUMENTS`;
  the agent takes the arguments from the text after `/blt-loop`. It could
  take the role text as arguments. In the architect's run it did not. The
  real run in step 6 checks it, with `dev`, whose text is the longest.
- **`ask_question` in `-p`.** The `agy` tool gives an empty answer and the
  run ends with exit 0. A role must write its question in the file, as
  `roles/supervised.md` says. The real run checks it.
- **Untrusted workspace.** The docs do not say how `-p` with a skill call
  works in a directory not in `trustedWorkspaces`. The real run uses
  Root as it is on the developer's machine; the review says if Root is
  trusted.
- **`agy` as the supervisor.** Long commands in the `agy` shell tool go to
  the background after a few seconds, so `session wait` (up to 540 s) may
  need more than one look. Not tested. If it fails, it is a separate
  proposal, not this issue.
- **Quota.** A role may end with exit 3 when the `agy` quota is used up;
  `session wait` shows the end of the log, as for other errors.

## Contract audit

Round 1:

- CA1: accepted; decision 11, the "Done when" real run line.
- CA2: accepted; decision 8, the `session answer` line of the contract.
- CA3: accepted; decision 9, the `config.md` line of the contract.
- CA4: accepted; decision 9, the `session probe` line and its test.
- CA5: accepted; decision 10, the Docs part of the contract.

Round 2:

- CA1: accepted; decision 12, the "Done when" line on test isolation.
- CA2: accepted; decision 10, the Docs part of the contract.
