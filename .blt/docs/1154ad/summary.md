# Archive: B35

## Work

- Added `blt-crew work ID [--profile NAME] [--rounds N]` and internal `blt-crew session start|wait|answer|stop|probe` commands so a supervisor runs each role in a clean detached `claude` or `codex` session.
- Added per-person role profiles in `crew.json`, extended `blt-crew config` to edit and probe them, and tracked runs, question files, and `sessions.jsonl`.
- Updated `blt-crew status`, `dev`, `usage`, `SKILL.md`, `crew/README.md`, and role texts (`supervisor.md`, `supervised.md`, `config.md`, `dev.md`) with agent attribution and preparation notes.

## Decisions

- Run the architect first because the change is large.
- Keep one `blt-crew config` command for `.blt/config.json` and the personal crew file, writing each file only after the person confirms.
- Build `crew/bin/crew` and tests first, then rebase on B37 before editing role texts and docs so they use B37's short Basic English style.
- Fix role permissions in code, not in profiles (`claude --permission-mode auto`, `codex --approve-for-me`, `--add-dir` for Root, worktree, and temp dir; no Codex network while offline gates pass), and treat refused tools as questions for the person.
- Change contract point 5 to `codex --approve-for-me` alone because Codex CLI 0.172.0 rejects `-s workspace-write --approve-for-me`.
- Keep session and run state on disk with detached process groups (`start`, ~9 min `wait`, process-group `stop`), so `work` attaches after a supervisor crash and keeps the `--rounds` count until stop or end.

## Rejected points

- Passing `-s workspace-write` with `--approve-for-me` to `codex`: rejected by Codex CLI 0.172.0 as mutually exclusive (`--approve-for-me` alone sets `workspace-write`).
- Putting `supervised.md` text after `/blt-crew ROLE ID` in the `claude -p` prompt: replaced with `--append-system-prompt` so trailing text is not read as skill arguments.
- Calling `claude -p` without `--` before the prompt or `codex` without `--skip-git-repo-check`: `--add-dir` consumed the prompt as a path, and `codex` failed outside trusted Git directories.

## Commits

728f73a Add the supervisor role that runs the blt-crew loop
3e0a77f Close the supervisor role issue
71e2bda Add role profiles to the supervisor contract
65e5ef0 Add a crew file configurator to the supervisor contract
fa1f28d Let the supervisor choose the agent and model for each role

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/1154ad/architecture.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/1154ad/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/1154ad/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/1154ad/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/1154ad/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/1154ad/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/1154ad/review/round-02/handoff.md'
