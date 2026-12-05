# Audit: B88, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B88 --extra 2` printed `Code: matches the handoff (HEAD d737c68607265551ea34715e620eb138a3b718dd diff cf5464178a57 untracked e69de29bb2d1)`. I read the worktree `/config/workspace/Billet-b88` as `git diff` against HEAD (all changes are not committed; no new files).

## Findings

### 2-1 (P3) The `session one` refusal gives a `Next:` step for `work`

- Where: `loop/bin/loop:2979-2980` (`choose_roles`), reached from `role_session_one` (`loop/bin/loop:3546`).
- Problem: `session one` now also takes the default profile of its agent (handoff, "Disputed"). When the map has no entry for the agent and no `*`, it refuses with `Next: ... or runs blt-loop work ID --profile NAME`. `session one` has no `--profile`, and `work` starts the whole loop, not the one role the person asked for. So the step does not fix the refused action. The `Next:` text is fixed in `choose_roles`, while its second argument (the caller's `Next:`) is not used here.
- Reproduce: scratch project, loop file with `"invoke": "session"`, `"default": {"claude": "c"}`, profiles `c` and `x`; run `CODEX_THREAD_ID=t1 blt-loop session one B1 dev`. Output:
  `blt-loop: the loop file .../loop.json has no default profile for the agent codex: "supervisor.default" has no entry for it and no "*" entry.`
  `Next: the person runs .../loop config to map the agent to a profile, or runs .../loop work B1 --profile NAME`, exit 2.
- Expected: for `session one`, the `Next:` step names only what fixes that action (map the agent, or add `*`, with `blt-loop config`); the `work ... --profile NAME` step only for `work`. A test asserts the `session one` refusal.

## Verified claims

Gates (run by me in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0, no output; `cargo test --locked`: 11 lib, 214 cli tests, all pass.

- 1, `default` as object or string: `LOOP_FILTER` (`loop/bin/loop:2826-2840`) accepts a string or an object; test `loop_work_takes_the_default_profile_of_the_agent` (`tests/cli.rs:10984`) asserts the unknown agent `gemini`, `no profile named "gone"`, `agy: 3` (not a text), `{}` and `3`. Mutants M4 (unknown-agent check dropped), M5 (profile check of map values dropped), M10 (empty map accepted): all caught.
- 2, agent entry, `*` fallback, refusal: `DEFAULT_FILTER` (`loop/bin/loop:2848-2853`) and `choose_roles` (`loop/bin/loop:2968-2985`). Test covers codex entry, claude entry, `*` for codex with no entry, `*` for no agent, own entry over `*`, refusal for codex (exact text with `the agent codex` and `Next:`), refusal for an agent that blt-loop cannot tell, string default with codex (`Profile: c (default)`). Mutants M1 (`*` fallback dropped), M2 (`*` before the agent entry), M7 (no refusal), M9 (`--profile` ignored): all caught. `own_agent` is unchanged (`loop/bin/loop:3028`); the test harness removes `CLAUDECODE`, `CODEX_THREAD_ID`, `ANTIGRAVITY_AGENT` (`tests/cli.rs:7466-7468`), so the "no agent" case is real.
- 3, header: `role_work` prints `Profile: NAME (WHY)` from `why=` of the run file (`loop/bin/loop:3880`). Test asserts `Profile: x (default for codex)`, `Profile: c (--profile)`, and that an attached run started from codex keeps `x (default for codex)` under a claude session. Mutants M3 (fixed `WHY=default`), M6 (`why=` not stored): both caught. Supervisor rule: `loop/roles/supervisor.md:18-19`, asserted in `tests/cli.rs:10877`.
- 4, `config --show` and the check: probe in a scratch project: `config --show` and `config` print `Profile c (default for claude, *), rounds: 3` and `Profile x (default for codex), rounds: 3`; with `{"claude":"c","*":"x"}`, `Profile x (default for *)`; with `"default": 3`, `Problems: - supervisor.default: not a text or a JSON object`. Mutant M8 (`*` left out of the mark): caught. The configurator step for the map (`loop/roles/config.md:77-79`) is text; read, not tested.
- 5, documents: read the diff of `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/config.md` and the `work` help (`loop/bin/loop:47-48`). They match the code; the text is short Basic English with one meaning.

Mutants were made in a copy of the worktree in a temporary directory, each run against `loop_work_takes_the_default_profile_of_the_agent` only; 10 of 10 caught. Points without mutants: README, config.md and help text (text, read only); `config --show` header layout (checked by probe).

## Not verified

- A run started before this change has no `why=` line; when `work` attaches to it, the header prints `(default)` even if that run was started with `--profile`. I did not reproduce it with a real old run file. A run file made by the base version, then `work` with this version, would confirm it.
- `session one` with a map that has an entry for its agent: no test runs it, and I did not probe it. A probe with `"invoke": "session"`, a map entry for codex and `CODEX_THREAD_ID` set would confirm that the session takes the mapped profile.
