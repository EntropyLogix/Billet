# Audit: B67, round 01 (lead)

## Verdict

no findings

## Code state

`Code:` line of blt-loop: matches the handoff (HEAD d82dc1a, diff
4012aef24437, untracked e69de29bb2d1). The work is not committed; I read it
as `git diff` against `main` (merge base d82dc1a) in
`/config/workspace/Billet-b67`.

## Findings

None.

## Verified claims

Contract points, each checked by reading the diff of `loop/bin/loop` and by
the named command or test:

- Loop file: `LOOP_FILTER` `entry` (`loop/bin/loop:2353-2357`) accepts
  `agy`, allows `"effort": ""` only when `.agent == "agy"`, keeps the key
  required (`text($p; "effort")` still runs when the key is missing or not a
  string), error names `"claude", "codex" or "agy"`. Test
  `loop_file_accepts_agy_and_its_empty_effort`. Mutant M3.
- `launch` for `agy` (`loop/bin/loop:2582-2597`): fixed head
  `--output-format stream-json --dangerously-skip-permissions`, optional
  `--model`, `--effort`, `--add-dir` for every `DIRS` entry, `--conversation
  SID` only on resume, `-p TEXT` last; TEXT is prompt, empty line,
  `supervised.md`. Test `loop_sessions_run_agy`. Mutants M2, M6, M8, M9.
- Session id: `session_run` (`loop/bin/loop:2686-2689`) saves the first
  top-level `conversation_id`; the fake prints a second, other id
  (`"later"`) and the test asserts `conv-`. Mutant M1.
- Resume TEXT is the resume prompt, empty line, `supervised.md` text:
  `loop_sessions_run_agy` asserts the whole last argument. Mutant M6.
- Missing id refusal (`loop/bin/loop:2974-2978`): names `agy`; test asserts
  the whole line. Mutant M5.
- Skill call `/blt-loop ROLE ID` for `agy` (`loop/bin/loop:2872`): test
  asserts the prompt start. Mutant M10.
- Skill check (`skill_file`, `loop/bin/loop:2453-2461`): either directory
  is enough; with neither the message names both. Test
  `loop_work_without_a_loop_file_in_agy_and_its_skill_check`. Mutant M4.
  The PATH check is the shared `agent_problems`, not changed.
- Detection (`own_agent`, `loop/bin/loop:2444`): `ANTIGRAVITY_AGENT=1`, after
  `claude` and `codex`; `ANTIGRAVITY_CONVERSATION_ID` alone is refused (same
  test). Mutant M7.
- `session probe agy` (`loop/bin/loop:3030-3031`): test `loop_probe_runs_agy`.
  Also real runs (the person allowed `agy` with
  `--dangerously-skip-permissions` in this session), branch script:
  - `loop/bin/loop session probe agy gemini-4-neon high`: `ok`, exit 0;
  - `loop/bin/loop session probe agy gemini-4-neon-low ""`: `probe agy,
    gemini-4-neon-low, default effort: ok`, exit 0;
  - `loop/bin/loop session probe agy gemini-4-neon-low high`: failed, exit 1,
    with the `agy` "conflicts with --effort=high" error shown (as the
    architecture says);
  - `loop/bin/loop session probe gemini x y`: `unsupported agent "gemini";
    use claude, codex or agy`, exit 2.
- Test isolation: `tests/cli.rs:7464-7465` removes both variables;
  `Supervised::command` drops PATH entries with `agy`. Command
  `ANTIGRAVITY_AGENT=1 ANTIGRAVITY_CONVERSATION_ID=x cargo test -q` with the
  real `/config/.local/bin/agy` on PATH: 11 + 176 pass.
- Docs: read `git diff main -- README.md loop/README.md loop/roles/config.md`.
  `loop/README.md` has the `agy` command line, writes not limited unlike
  `claude` and `codex`, network unlike `codex`, `ANTIGRAVITY_AGENT=1`, both
  skill directories, id from the log and `--conversation`. `config.md` names
  `agy`, when the effort is empty, and step 6 `session probe agy MODEL ""`.
  `README.md` blt-loop part names `agy` sessions, full permissions and
  network. New text is Basic English.
- Real run: the throwaway project was removed, so I checked the local `agy`
  data in `~/.gemini/antigravity-cli`:
  - conversations `d105fd96-...` (dev), `5dffef76-...` (lead),
    `2ebea390-...` (closer) exist (`conversations/*.db`, `brain/`);
  - dev start log `log/cli-20261203_075653.log` and resume log
    `log/cli-20261203_080111.log` both use `d105fd96-...`; the resume log
    has `conversationID="d105fd96-..."` and "found conversation ...
    (active=false)": the same conversation was resumed;
  - the dev transcript has the call `blt-loop dev B1 ||
    ~/.gemini/antigravity-cli/skills/blt-loop/bin/loop dev B1` (role text
    not taken as arguments) and writes to `proj-b1/greet.sh` and
    `proj-b1/README.md` (the linked worktree);
  - `trustedWorkspaces` has `/config/workspace/Billet`, not the run's Root,
    as the handoff says.
- Gates (worktree): `cargo fmt --check` exit 0; `cargo clippy -q
  --all-targets -- -D warnings` exit 0; `cargo test -q` 11 + 176 pass.

Mutants (copy of the worktree in a temporary directory, `cargo test -q
--test cli agy`, 4 tests); every one was caught:

| Mutant | Change | Result |
| --- | --- | --- |
| M1 | last `conversation_id` instead of first | caught |
| M2 | no `--conversation` on resume | caught |
| M3 | empty effort valid for every agent | caught |
| M4 | only `~/.gemini/antigravity-cli` searched | caught |
| M5 | missing-id refusal only for `codex` | caught |
| M6 | no `supervised.md` text on resume | caught |
| M7 | detection by any `ANTIGRAVITY_*` value | caught |
| M8 | `--add-dir` only for Root; without the temp directory | caught (both) |
| M9 | `--effort ""` passed when effort is empty | caught |
| M10 | `$blt-loop` call for `agy` | caught |

No mutants for the docs points (text, read).

## Not verified

- The commits of the real run on the throwaway `main` (`0bef747`,
  `192c492`) and its `sessions.jsonl`: the project was removed. The `agy`
  logs above confirm the sessions, the resume and the worktree writes.
- `agy` as the supervisor: out of scope (architecture decision 11).
- `--add-dir` for the code worktree in the fake tests: the agy tests do not
  run in the `worktree` mode, so a mutant that drops only the worktree entry
  is not caught by them; the `DIRS` list is shared code, not changed by B67,
  and the real run covers `dev` in the worktree.
