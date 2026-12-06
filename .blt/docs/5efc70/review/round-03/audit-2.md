# Audit: B98, round 03 (2)

## Verdict

changes needed

## Code state

`blt-loop audit` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff af55b48774c6 untracked e69de29bb2d1)`. `blt-loop fingerprint` in the worktree at the end of this audit printed the same value. Read as `git diff HEAD` in `/config/workspace/Billet-b98` (the branch has no commits over `main`; all work is not committed): `loop/bin/loop`, `loop/README.md`, `loop/SKILL.md`, `loop/roles/supervisor.md`, `tests/cli.rs`.

## Findings

### 2-1 (P3) The "no `dev 02` row" assertion of the D3 test can never fail

- Where: `tests/cli.rs:21824` (`loop_report_counts_a_round_whose_only_session_still_runs`, `assert!(!out.contains("\ndev   02 "), ...)`).
- Problem: decision D3 "Done when" asks for a test that proves there is no `dev 02` row. The assertion looks for `dev` and 3 spaces. The `Role` column is always at least 5 wide (`Total` is always a row), so a `dev` row always has 4 spaces before the round (`dev    01`). The string is never in the output, with or without a `dev 02` row. Today only the header count (`2 sessions`) catches a `dev 02` row in the table.
- Reproduce: in a copy, add `panic!("{:?}", out)` after the assertion and run the test. The output has `\ndev    01            1  claude ...` (4 spaces). Any `dev 02` row has the same form, `dev    02`.
- Expected: the assertion checks the row form the table really prints (for example no line that starts with `dev` and has round `02`), so that it fails when a `dev 02` row is in the table.

### 2-2 (P3) The JSON check takes an indented line as "the first line that starts with `{`"

- Where: `loop/bin/loop` `report_tokens`, `grep -h -m 1 '^[[:space:]]*{'`; `loop/README.md:345` ("first line that starts with `{`"); decision `round-02/decision.md` D2.
- Problem: decision D2 and README say: the first line that *starts with* `{` decides. The code also takes a line with spaces before `{`, so the file is judged by a different line than the rule names. The test `loop_report_shows_n_a_when_a_subagent_file_is_not_json` (case `"preamble\n  {\"type\":\"user\"}\n"`) proves the code form, not the rule form.
- Reproduce: probe test in a copy: `report_with_subagent_file("p", "  {broken\n{\"type\":\"user\"}\n", 0o644)` gives `["n/a", "n/a", "n/a", "n/a"]`. By the rule the first line that starts with `{` is `{"type":"user"}`, a JSON object, so the cells are `1 2 3 4`.
- Expected: code, test and README give one rule. Either the code takes only a line whose first character is `{`, or README (and the decision text) says that spaces before `{` are allowed.

## Verified claims

Gates, run in `/config/workspace/Billet-b98`:

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 13 and 240 passed, 0 failed (exit 0).

Previous decision (`round-02/decision.md`):

- D1: done. `loop_report_shows_n_a_when_a_subagent_file_cannot_be_read` (`tests/cli.rs:21787`): mode 000 gives `n/a` x4, mode 644 gives `1 2 3 4`. Mutant (in a copy with its own `target/`): `if [ ! -r "$file" ]` and `if [ "$seen" != true ]` both set to `if false`: the test fails. The handoff "Disputed" point holds: an unreadable file gives no `grep` output, so `seen` is not `true` and the JSON check gives `n/a` too (read in `report_tokens`).
- D2: done, apart from 2-2. Check per file in `report_tokens` (read). README `### Report` has the rule (`loop/README.md:345-349`, read). Mutant: JSON check only over `"$1"` (main file): `loop_report_shows_n_a_when_a_subagent_file_is_not_json` fails. `loop_report_shows_n_a_for_a_transcript_that_cannot_be_read` passes (in the run of all 17 `loop_report_` tests).
- D3: done, apart from 2-1. `$R` comes from `$all` (`report_data`, read). Mutant: `$R` from `$roles`: `loop_report_counts_a_round_whose_only_session_still_runs` fails. Test output (printed in a copy): header `2 review rounds, 2 sessions, ... 1 session still running`, line `round 02: no decision`, rows `dev 01`, `lead 01`, `Total` only.

Past the handoff:

- Real run, read only: `/config/workspace/Billet-b98/loop/bin/loop report B98` in the main checkout: exit 0; 10 role rows with Claude tokens from this machine's transcripts (subagent files found: 18 under `projects/*/*/subagents/`); `waiting n/a, other n/a` (the lines were written by the installed loop, without `part_started`); `1 session still running`; `questions to the person: 4` (files have 1, 1 and 2 `## Question` lines, `grep -c`); `sessions failed or started again: 2 (dev 01 failed, dev 01 started again)`; `commit: none` (no accepted round). `git status --short` was the same before and after, and `find -newer` found no changed file in the main checkout or the worktree.
- An empty subagent file gives `n/a` x4 (probe). This follows the rule (no line that starts with `{`). This machine has no empty transcript files (`find -size 0`: 0), so no finding.
- `loop/roles/supervisor.md` step 6, `loop/SKILL.md` syntax line and README `### Report`: read; Basic English, no comment lines in the code diff.

Mutants: D1, D2 and D3 above, each caught. No mutant for 2-1 and 2-2: they are test and text points, shown by probes.

## Not verified

- A real `blt-loop work` run made with this branch (supervisor line, `part_started`, `run`, three times on real data): the real run above was recorded by the installed loop. A run of `work` with this branch's script would confirm it.
- A real Codex rollout file: none read. A Codex session run with this branch, then `blt-loop report`, would confirm it.
