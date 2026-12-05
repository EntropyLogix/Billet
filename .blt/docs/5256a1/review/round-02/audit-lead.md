# Audit: B88, round 02 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B88` printed `Code: matches the handoff (HEAD d737c68607265551ea34715e620eb138a3b718dd diff 38f53466b418 untracked e69de29bb2d1)`. I read the work as `git diff` in `/config/workspace/Billet-b88` (5 changed files, no new files).

## Findings

None.

## Verified claims

Gates (run by me in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0, no output.
- `cargo test -q`: 11 passed, 214 passed, doc tests 0; 0 failed.

Contract notes: the description has no `Contract notes:` IDs; the empty `Contract notes` section of the handoff is correct.

Decision of round 01:

- D1: `choose_roles` (`loop/bin/loop:2981-2989`) gives `session one` (third argument `one`, `loop/bin/loop:3556`) a `Next:` line with only `config`. `tests/cli.rs` asserts the whole end of the message for agent codex and for no agent (`err.ends_with(...)`, read). Done.
- D2: with no agent, `who` is `an agent that blt-loop cannot tell` and `next` is `to add a "*" entry` (`loop/bin/loop:2979-2981`). `tests/cli.rs` has `assert_eq!` on the whole `work` message for no agent (read). Done.
- D3: `role_work` (`loop/bin/loop:3890-3896`): `why=`, else `file=`, else no brackets. The test deletes `why=`, then `file=`, from the run file and asserts `Profile: x (<loop file>)` and `Profile: x` (read). Done.

Contract points:

1. Object `"default"`: check at `loop/bin/loop:2826-2840` accepts a string or an object. Read; tests use both forms.
2. Choice by agent: `DEFAULT_FILTER` (`loop/bin/loop:2848-2853`): own entry, then `*`, else empty, then refusal with agent and `Next:`. `own_agent` (`loop/bin/loop:3038-3046`) gives `claude`, `codex`, `agy`, the same keys the check accepts. Tests cover codex, claude, `*` for codex, `*` for no agent, own entry before `*`, refusal for codex and for no agent, `--profile` with no entry, string default (read).
3. Header: `Profile: x (default for codex)`, `Profile: c (--profile)`, `Profile: x (default for *)` asserted with `assert_eq!`; an attached run keeps its reason (asserted). Supervisor rule: `loop/roles/supervisor.md:18-19`.
4. Probe (temporary `XDG_CONFIG_HOME` under `/tmp`, deleted): `config --show` with `{"claude": "c", "codex": "x", "*": "c"}` printed `Profile c (default for claude, *), rounds: 3` and `Profile x (default for codex), rounds: 3`. With `{"claude": "c", "gemini": "x", "codex": "gone", "*": 3}` the check printed `unknown agent "gemini"`, `supervisor.default.codex: no profile named "gone"`, `supervisor.default.*: not a text`. The configurator step is `loop/roles/config.md:77-79`.
5. Documents: `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/config.md` and the `work` help (`loop/bin/loop:47-48`) are changed (diff read). Text is short Basic English with one meaning. `grep 'default profile'` over `loop/bin/loop`, `loop/SKILL.md`, `loop/roles`, `loop/templates` finds no old text; `ROLES_FILTER` (`loop/bin/loop:2855-2857`) is the only reader that took `$s.default` as a name, and it now takes the chosen name.

Mutants: none of my own. Auditor 2 made 10 mutants on points 1-4 and D1-D3 (`audit-2.md`), all killed; I read the assertions those mutants break and they are whole-line or `assert_eq!` checks. Points 5 and the supervisor rule are text: no mutant.

## Not verified

- A run inside a real Codex or Antigravity session: tests and my probe set only the environment variables `own_agent` reads. Running `blt-loop work ID` in a real Codex session would confirm it.
