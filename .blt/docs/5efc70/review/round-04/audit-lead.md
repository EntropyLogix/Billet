# Audit: B98, round 04 (lead)

## Verdict

no findings

## Code state

`blt-loop audit B98` printed `Code: matches the handoff (HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 9559cdf43aad untracked e69de29bb2d1)`. Code read in `/config/workspace/Billet-b98` (changes not committed, against `main`). Mutants ran in a copy in the main checkout's `tmp/` (ignored) with its own `target/`; the copy is deleted. `git status` of the main checkout and of the worktree did not change.

## Findings

None.

## Verified claims

Gates (run in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: exit 0.
- `cargo test`: 13 and 240 passed, 0 failed.

Previous decision (`round-03/decision.md`):

- D1: done. `tests/cli.rs:21830-21836` checks that no line has `dev` then `02` as its first two words. Mutant M4 (running-session filter at `loop/bin/loop:4038` removed): the test failed at `tests/cli.rs:21824` (header). With the header assertion also turned off in the copy, it failed at `tests/cli.rs:21832`, and the output had `dev    02            1  claude  claude-sonnet-5-5  high      30s    n/a ...`. So the row assertion alone catches the row.
- D2: done. `loop/bin/loop:4164` is `grep -h -m 1 '^{'`. `tests/cli.rs:21800-21801` (`"preamble\n{...}\n"`) gives `1 2 3 4`; `tests/cli.rs:21802-21803` (`"  {...}\n"`) gives `n/a` x4. Mutant M1 (`'^[[:space:]]*{'`): failed at `tests/cli.rs:21803`. Mutant M3 (`head -n 1` in place of the grep, so the first line must be JSON): failed at `tests/cli.rs:21801`. `git diff main -- loop/README.md`: `### Report` has "first line that starts with `{`", as the code does.
- D3: done. `tests/cli.rs:21804-21809` (`reportsubfirstbrace`, `"{broken\n{...}\n"`) gives `n/a` x4. Mutant M2 (`-m 1` removed): failed at `tests/cli.rs:21809`.

Contract notes: CA1 is in the handoff's `Contract notes` as done in round 01. Checked: `tests/cli.rs:21611`, `21636`, `21657` and `21710` (`loop_report_splits_the_wall_time_in_three`) expect `waiting 0s`, the form the design mock-up uses.

Past the handoff (probes):

- Real run: from the main checkout, the branch's `loop/bin/loop report B98`: exit 0; `waiting n/a, other n/a` (lines from before the change); `1 session still running` (this audit); 14 role rows and `Total` with 18 sessions; `questions to the person: 4` (1 + 2 + 1 in the three question files); `sessions failed or started again: 2 (dev 01 failed, dev 01 started again)`; `round 04: no decision`; `commit: none`. `git status` of the main checkout was the same before and after.
- Text: `git diff main -- loop/bin/loop tests/cli.rs` adds no comment lines (only `#[cfg(unix)]` and `#[test]` attributes). `usage()` line at `loop/bin/loop:58`; usage refusal at `loop/bin/loop:4395-4397`.

Mutants: M1-M4 for D1-D3 (all caught, see above). No other product change in round 04. README not changed in this round, so no mutant.

## Not verified

- A supervisor row from a real `work` run made with this branch: the real B98 run started before the change, so it has no `supervisor` line. A `blt-loop work` run with this branch, then `blt-loop report`, would confirm it. The fixture tests cover it.
- A real Codex session through the full `report` command: no registry `sessions.jsonl` has a `codex` session. Report 2 checked the token program on a real rollout; the file lookup under `CODEX_HOME` is covered only by fixture tests.
