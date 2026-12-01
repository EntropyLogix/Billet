# Architecture: B35

## Goal

Today the person starts every crew role by hand, in a new session, and
carries questions and results between them. With `blt-crew work ID` one
agent in the person's session, the supervisor, runs the whole loop for one
issue: it starts every role in its own clean non-interactive session, waits
for it, takes its questions to the person, and gives the person's answers
back to the same session. The person only answers questions and makes
decisions. The loop by hand stays as it is.

## Decisions

Decisions of the person (2026-11-30), from the developer session and the
architect session:

- D1. The work is large, so the architect looked at it first.
- D2. One `blt-crew config` for both files. B35 extends the configurator
  from B36: at start it shows the project crew mode and the personal crew
  file, and asks what to change. The configurator writes only
  `.blt/config.json` (its `crew` section, not committed) and the personal
  crew file, each one only after the person says yes to that file.
- D3. No blocker on B37. The code (`crew/bin/crew`) and the tests come
  first. `crew/SKILL.md`, `crew/roles/*.md` and `crew/README.md` change
  only after B37 is on `main`, in B37's style. B37 is now on `main`
  (commit `e94f5e4`), so the developer first rebases the B35 branch on
  `main` (step 1).
- D4. The code is in the linked worktree `/config/workspace/Billet-b35`,
  branch `b35-add-the-supervisor-role-that-runs-the-blt-crew-loop`, as
  recorded in `review/round-01/handoff.md`.
- D5. Permissions of role sessions are fixed in the code, not in the
  profile:
  - `claude`: `--permission-mode auto`.
  - `codex`: `-s workspace-write --approve-for-me`.
  - Both: `--add-dir` for Root, for the code worktree, and for the
    session's own temporary directory (for probes and mutants).
  - When a tool is refused, the role writes a question and ends its
    session (see D9), and the supervisor asks the person.
  - Network for Codex: the gates of this repository work without a network
    when the crates are in the cargo cache (`cargo check --offline
    --all-targets` passed on 2026-11-30, run by the architect). So crew does
    not turn the network on. If the developer finds that the gates fail in
    the Codex sandbox only because there is no network, crew adds
    `-c sandbox_workspace_write.network_access=true`, and the contract
    point about permissions is changed to say so (with the person's yes).
- D6. Waiting: `start` begins a session in its own process group (with
  `setsid`) and returns at once. `wait` blocks for at most about 9 minutes
  and then returns one of: running, ended (with the exit code), or a
  question for the person. The supervisor calls `wait` again while a
  session runs. Inside `wait`, crew checks the state every few seconds;
  this is crew's own loop, not the supervisor polling.
- D7. The state of each session (PID and process group, log, exit code,
  role, round, auditor number, agent, model, effort, session id) is kept
  in a file, not in the supervisor's memory. When the supervisor dies,
  `blt-crew work ID` again attaches to the running session and does not
  start a second one. `start` refuses when a session of the same role and
  round (and auditor number) is already running. Stopping a session kills
  its whole process group.
- D8. `--rounds N` counts the review rounds of this run of `work`. The
  counter is in the run's state file: attaching after a supervisor crash
  continues the same run and its counter. Only a new `work` after the run
  stopped or ended counts from zero.

Decisions of the architect (implementation details, open to change by
the person):

- D9. Questions. A role session that needs the person writes its question
  to the question file that crew names for that session, and ends. `wait`
  then returns "question" with the file's path. The supervisor asks the
  person. `blt-crew session answer` (answer on standard input) adds the
  answer to the same file and resumes the same session in the same agent
  (`claude -p -r SESSION` or `codex exec resume SESSION`), with the same
  model, effort, permissions and directories. The question file stays in
  the issue's documents, so the record of what the person decided is
  kept.
- D10. The role sessions get their instructions from their own prompt, not
  from an environment variable: the prompt is the agent's explicit skill
  call (`/blt-crew ROLE ID` for `claude`, `$blt-crew ROLE ID` for `codex`)
  followed by the text of a new file `crew/roles/supervised.md`. That text
  says: no person is in this session; write questions to `QUESTION` and
  end; a refused tool is a question; do not wait for input. The role
  commands themselves (`dev`, `audit`, ...) do not change their behavior
  in a supervised session, so the loop by hand stays the same.
- D11. Extra auditor numbers. `session start ID audit --extra N` first
  makes `audit-N.md` from the template (it refuses when the file exists),
  and then starts the role with `blt-crew audit ID --extra N`, which today
  reopens an existing report. So the number does not depend on start
  order, and `role_audit` does not change.
- D12. Where state lives:
  - Durable facts go in the issue's documents (the registry), written only
    by crew: `DOCS/sessions.jsonl`, one JSON line per session (role, round,
    auditor number, agent, model, effort, session id, start and end time,
    exit code, question file). `status` reads it (point 10 of the
    contract). The closer commits it with the other `.blt` files of the
    issue.
  - Question files: `DOCS/questions/NN-ROLE.md` (numbered in order;
    `ROLE` is `designer`, `architect`, `dev`, `lead`, `audit-N` or
    `closer`).
  - Machine-local state (PIDs, logs, exit code files, the run file with
    the profile and the rounds counter) goes in
    `${XDG_STATE_HOME:-$HOME/.local/state}/blt-crew/<hash of Root>/<KEY>/`.
    Logs are not committed.
  - Each session gets its own temporary directory, made by crew with
    `mktemp -d`, given to the agent with `--add-dir` and as `TMPDIR`, and
    removed by crew when the session ends without a question.
- D13. The internal commands are grouped under `blt-crew session ...`:
  `start ID ROLE [--extra N]`, `wait ID`, `answer ID QUESTION-FILE`,
  `stop ID`, `probe AGENT MODEL EFFORT`. All agent calls go through one
  function in `crew/bin/crew` (`launch`), so a new agent is added in one
  place. These forms are for the supervisor and the configurator, not for
  people: `usage` shows them in their own block, and the SKILL.md
  argument-hint does not list them (the usage-form test is changed to
  match).
- D14. Which agent the supervisor runs in, for the case without the crew
  file: `CLAUDECODE=1` in the environment means `claude` (seen by the
  architect in this Claude Code session); for `codex` the developer checks
  which variable Codex sets for its shell commands and writes it in the
  handoff. When crew finds neither, `work` without the crew file refuses
  and says to run `blt-crew config`.
- D15. Preparation (point 5) is recorded with
  `blt note ID --by supervisor "preparation: designer <needed|not needed>, architect <needed|not needed>: <reason>"`.
  For an open issue the note says `preparation: the issue was already open`.
  `blt-crew dev` reads the newest such note and prints
  `Designer: not needed (supervisor ...)` or `Architect: ...`; the dev role
  text says that the developer does not ask about a decision that the
  supervisor recorded. After the designer or the architect, the
  supervisor asks a person to approve the issue; it does not approve it
  itself unless the person tells it to for this issue.
- D16. The probe (configurator, point 4) goes through `launch` with the
  same permissions as a role. Its prompt asks the agent to run the shell
  command `printf %s blt-crew-probe-ok` and to reply with its output only.
  The probe passes only when the reply has that text. So a model that the
  agent rejects, and a sandbox that cannot run commands, are both seen
  before the first real session.

## Approach

`blt-crew work ID [--profile NAME] [--rounds N]`:

1. Reads and checks the crew file (all problems at once; see "Crew file").
   Without the file it uses the supervisor's own agent (D14) with that
   agent's default model and effort for every role, and one extra
   auditor when the supervisor runs extra auditors.
2. Checks the chosen profile only: each agent is on PATH and has the
   blt-crew skill installed (`${CLAUDE_CONFIG_DIR:-~/.claude}/skills/blt-crew/SKILL.md`
   for `claude`, `~/.agents/skills/blt-crew/SKILL.md` for `codex`).
3. Makes the run file, or attaches to the run and its running sessions
   when a run of this issue is not stopped or ended (D7, D8).
4. Prints a header: issue, status, profile (or the one line that
   `blt-crew config` chooses agents and models), and for each role its
   agent, model and effort; the running sessions it attached to; then the
   supervisor's instructions (`crew/roles/supervisor.md`).

The supervisor (an agent following `supervisor.md`) then:

- For a proposal: decides if the designer and the architect are needed,
  records it (D15), runs them, and asks a person to approve the issue.
- For an open issue: records D15 and goes on.
- Runs the loop: developer; then, for each round, either every extra
  auditor of the profile in parallel and then the lead, or the lead alone,
  and says why; on rework the same auditors again; after an accepted
  decision, the closer. Each step is `session start`, then `session wait`
  until the session ends or asks.
- After N rounds of this run (D8) without acceptance, it shows
  `blt-crew status ID` and asks the person what to do.
- Never edits code, reports or decisions. It runs only `blt-crew` commands,
  `blt show`, `blt note --by supervisor` for D15, and talks to the person.

Crew file: `$XDG_CONFIG_HOME/blt/crew.json`, by default
`~/.config/blt/crew.json`; on Windows (Git Bash or WSL with `APPDATA` set
and `uname` giving MINGW, MSYS or CYGWIN) `$APPDATA/blt/crew.json`. Its
format and rules are in the contract (point 3). The check is one `jq`
program that gives a list of all problems, like `MODE_FILTER` for the
project mode.

`launch` builds the command line for one agent:

- `claude -p --session-id UUID --model M --effort E --permission-mode auto --add-dir ... PROMPT`;
  the resume is `claude -p -r UUID` with the same flags. crew makes the
  UUID (from `/proc/sys/kernel/random/uuid`, `uuidgen`, or
  `/dev/urandom`).
- `codex exec --json -m M -c model_reasoning_effort=E -s workspace-write --approve-for-me --add-dir ... PROMPT`;
  the session id is the `thread_id` of the first JSON event in the log.
  The resume is `codex exec resume ID PROMPT`, with the same settings
  given as `-c` values where `resume` does not take the flags.
- With no model or effort (no crew file), the flag is left out.
- The working directory of a session is Root; the role's header names the
  code worktree.

`status` (point 10): next to each handoff, report and decision it prints
the agent, model and effort from `sessions.jsonl`, or `by hand` when no
crew session made that document. `flow` prints the README section, which
gets a row for `work`.

## Affected code

- `crew/bin/crew`: new `work`, `session start|wait|answer|stop|probe`,
  crew file reading and checking, `launch`, the run and session state,
  `status` (agent and model), `dev` header (supervisor note), `config`
  header (the personal crew file next to the project mode), `usage`.
- New `crew/roles/supervisor.md` and `crew/roles/supervised.md`.
- `crew/roles/config.md`: profiles added to the configurator (D2).
- `crew/roles/dev.md`: the supervisor's preparation decision (D15).
- `crew/SKILL.md`: `work` and `config` forms; the one exception to
  "never start a role yourself" (only `work`, only for that issue).
- `crew/README.md`: the supervisor, the crew file with the example, the
  internal commands, `The loop` (so `flow`).
- `tests/cli.rs`: new tests with fake `claude` and `codex` scripts on PATH
  that record their arguments and act out a role (write a handoff or a
  report, write a question, fail, sleep).

## Steps

1. Rebase the branch on `main` (B37 is there now) before any change.
2. Crew file: path, reading, the `jq` check with every problem at once,
   `--profile` and `default`; installed checks for the chosen profile
   only. Tests for every problem kind, for an uninstalled agent in a
   profile that is not chosen, and for `default` and `--profile`.
3. `launch` and `session probe` for `claude` and `codex`. Tests with the
   fake agents: the exact arguments, a model the agent rejects.
4. `session start`, `wait`, `stop`, the session and run state files,
   `sessions.jsonl`, question files and `session answer` (resume in the
   same agent). Tests: start returns at once (detached), a second start
   of the same role and round is refused, `stop` kills the whole process
   group, `wait` returns running, ended with the code, or question, the
   numbering of extra auditors.
5. `work`: header, profile print, no-file line, refusal without a known
   supervisor agent, attach after a supervisor crash (same run, same round
   counter), `--rounds`. Tests for each.
6. `status` with agent and model; `dev` header with the supervisor note;
   `config` header with both files. Tests.
7. Texts in B37's style: `supervisor.md`, `supervised.md`, `config.md`,
   `dev.md`, `SKILL.md`, `crew/README.md`, `usage`. Tests for the
   configurator text (no file, no overwrite without a yes) and the usage
   forms.
8. Check by hand, where the machine allows it: one real `session probe`
   for `claude`; the Codex sandbox (see Risks). Write the results in the
   handoff.
9. Gates: `cargo fmt`, `cargo clippy -D warnings`, the full test suite.

## Risks and open questions

- The Codex sandbox does not run on this machine. `codex sandbox -P
  :workspace` fails with "bwrap: No permissions to create a new namespace"
  (run by the architect on 2026-11-30; only `:danger-full-access` works).
  So on this machine every `codex` role session fails at its first
  command, and `session probe` must report it. Whether cargo works inside
  the Codex sandbox (for example writing its lock in `~/.cargo`) cannot be
  checked here. The developer writes in the handoff what was checked and
  where; a machine with a working sandbox is needed for a full check.
- `claude --permission-mode auto` in `-p` mode was not run by the
  architect; the developer checks it with one `session probe`.
- Starting `claude -p` inside a Claude Code session works: a nested
  `claude -p --model nonexistent-model-xyz` started and reported "There's
  an issue with the selected model" (run by the architect).
- `setsid` is in util-linux; macOS and Git Bash may not have it. `start`
  uses `setsid`, else `perl -e 'setpgrp; exec @ARGV'`, else refuses with a
  clear message.
- The environment variable that shows a Codex supervisor (D14) is not yet
  known.
- B38 (open) also changes `crew/roles/dev.md` and `crew/roles/lead.md`.
  Whichever is merged second rebases and keeps both changes.
- A role that asks no question and makes no document (a crash, a refused
  model) ends with a code; the supervisor shows the end of the log to the
  person. crew does not retry by itself.
