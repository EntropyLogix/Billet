# Audit: B88, round 02 (2)

## Verdict

no findings

## Code state

`blt-loop audit B88 --extra 2` printed `Code: matches the handoff (HEAD d737c68607265551ea34715e620eb138a3b718dd diff 38f53466b418 untracked e69de29bb2d1)`. At the end of the audit, `git diff | git hash-object --stdin` in `/config/workspace/Billet-b88` still gave `38f53466b418`. I read the work as `git diff` against `d737c68` (the branch has no commits of its own; 5 files changed, no new files).

## Findings

None.

## Verified claims

Gates (run by me in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0, no output.
- `cargo test -q`: exit 0; 11 passed, 214 passed, doc tests 0; 0 failed.

Decision of round 01:

- D1: `choose_roles` (`loop/bin/loop:2976-2991`) takes a third argument `one`, given only by `session_one` (`loop/bin/loop:3556`). For `one`, `Next:` is `the person runs blt-loop config ...` with no `work`. `tests/cli.rs` asserts the whole end of the message for agent codex and for no agent (`err.ends_with(...)`). Mutant M2 (drop `one` at the call) was killed. Done.
- D2: with no agent, `who` is `an agent that blt-loop cannot tell` and `Next:` names `to add a "*" entry`, with `--profile NAME` for `work`. `tests/cli.rs` has `assert_eq!` on the whole message. Mutant M6 (drop the `*` text for an unknown agent) was killed. Done.
- D3: `role_work` (`loop/bin/loop:3889-3896`) shows `why=`, else `file=`, else no brackets. The test deletes `why=`, then `file=`, from the run file and asserts `Profile: x (<loop file>)` and `Profile: x`. Mutant M3 (drop the `file=` fallback) was killed. Done.

Contract points:

1. Object `"default"`: the loop file check (`loop/bin/loop:2826-2840`) accepts a string or an object. Tests use `{"claude": "c", "codex": "x", "agy": "c"}` and `{"claude": "c", "*": "x"}`; a string `"c"` gives `Profile: c (default)`. Mutant M10 (string default reason changed) was killed.
2. Choice by agent (`DEFAULT_FILTER`, `loop/bin/loop:2848-2853`): own entry, then `*`, else refusal that names the agent and `Next:`. Tests: codex, claude, `*` for codex, `*` for no agent, own entry before `*`, refusal for codex and for no agent, `--profile` with no entry. Mutants: M1 (`*` before the own entry) killed; M5 (first entry instead of refusal) killed; M7 (reason fixed to `default`) killed. Probe (a test added only in a copy): `ANTIGRAVITY_AGENT=1` with `{"claude": "c", "codex": "c", "agy": "x"}` gives `Profile: x (default for agy)`; `{"agy": "x"}` with `CLAUDECODE=1` refuses with `the agent claude` and the `work` `Next:` line.
3. Header: `Profile: x (default for codex)`, `Profile: c (--profile)`, `Profile: x (default for *)` asserted with `assert_eq!`. The attached run keeps its reason (asserted). The supervisor rule is in `loop/roles/supervisor.md:18-19` and asserted by `loop_work_without_a_loop_file`.
4. `config --show`: `PROFILES_FILTER` marks `(default for claude, *)`; asserted. Mutant M9 (match on key, not value) killed. Probe: string default still shows `Profile c (default)`; `{"agy": "x"}` shows `Profile x (default for agy)` and no mark on `c`. Check names unknown agents (`gemini`), unknown profiles (`gone`), a non-text value, `{}` and a number; all asserted. Mutants M4 (drop the agent check) and M8 (drop the profile check) were killed. The configurator step (`loop/roles/config.md:77-79`) asks which profile each agent takes.
5. Documents: `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/config.md` and the `work` help (`loop/bin/loop:47-48`, probe printed it) are changed. I read the new text for Basic English: short, one meaning. No other file under `loop/` or `src/` names the default profile (`grep`).

Mutants: 10 mutants in a copy of the worktree (`tmp/` of the main checkout), each run with `cargo test -q --test cli loop_work_takes_the_default_profile_of_the_agent`; all 10 killed (M1-M10 above). Points without mutants: the documents and help (text), and the supervisor rule (text, asserted by a prose test).

## Not verified

- The run of a real Codex or Antigravity session: tests and probes set only the environment variables that `own_agent` reads. A run of `blt-loop work ID` inside a real Codex session would confirm it.
- An empty profile name in the map (`{"claude": ""}`) is reported as `supervisor.default.claude: not a text`, but an empty string default (`""`) as `no profile named ""`. The profile fields use the same `not a text` rule (`loop/bin/loop:2781`), so I take it as the project's convention, not a finding.
