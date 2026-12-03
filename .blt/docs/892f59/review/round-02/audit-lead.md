# Audit: B70, round 02 (lead)

## Verdict

accepted

## Code state

blt-loop printed `Code: matches the handoff (HEAD 4e5fee296bd7b59b519337bdc69d37e6c52cd081 diff 1e6cec00e618 untracked e69de29bb2d1)`. Base of the branch: `4e5fee2` (`git merge-base main HEAD` in `/config/workspace/Billet-b70`). I read the work as `git diff HEAD` there: `loop/README.md`, `loop/roles/closer-branch.md`, `loop/roles/closer.md`, `tests/cli.rs`; `git status --short` shows no new files.

## Findings

None.

## Verified claims

- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked -q --all-targets -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (lib 11, cli 168 passed).
- Round 01 decision:
  - D1: `awk 'length > 80' loop/roles/closer.md` prints nothing; `awk 'FNR>=390 && FNR<=420 && length>78' loop/README.md` prints nothing. In the diff the words of both paragraphs are the same, only wrapped. `loop/roles/closer-branch.md` has lines over 80 at 12, 14 and 37, but these lines are not changed by this work.
  - D2: `grep -rn "NEW is now GATED" loop/ tests/` prints nothing; `loop/roles/closer-branch.md:23-24` says "If they pass, set GATED to NEW."; the prose rule is at `tests/cli.rs:11480`.
  - D3: `loop_closer_merges_again_when_main_moves_with_a_registry_in_a_subdirectory` (`tests/cli.rs:11663`) calls the shared body with `main/sub`; `Closer::new` then has `prefix` `sub/` and `other_file` `sub/.blt/open/<key>.md` (`tests/cli.rs:9501-9505`, `9561`). Assertion `tests/cli.rs:11689-11693`: the printed step 3 `git diff` prints nothing after that commit.
- Contract, read in `loop/roles/closer-branch.md:16-28` and checked by tests:
  - gate rule with `':(glob,exclude)**/.blt/**'` (contract text after the round 01 change): `tests/cli.rs:11524-11528` (first rebase, `other.txt`), `11689-11693` (only `.blt`, for `main` and `main/sub`), `11695-11701` (`code2.txt`, gates again).
  - failed merge because main moved is not a stop, rebase and merge again: `moved` in `tests/cli.rs:11678-11686` (merge fails, `is-ancestor` fails, step 2 again), then the merge, the other steps and `closed`, `tests/cli.rs:11703-11715`.
  - stop after 3 failed merges, and the stop rule exception in `loop/roles/closer.md:19-25`: prose rules `tests/cli.rs:11473-11482`.
  - rebase conflict and failed gate still stop at once: step 2 not changed; "If a gate fails, stop." at `loop/roles/closer-branch.md:23`.
  - `loop/README.md:400-405` and `414-416` say the same as the step.
- Mutants, each in a copy of the worktree, `cargo test -q --test cli loop_closer`:
  - MA, step 3 pathspec `':(exclude).blt'` (the handoff's D3 claim): caught, `loop_closer_merges_again_when_main_moves_with_a_registry_in_a_subdirectory` fails at `tests/cli.rs:11689`.
  - MB, step 3 pathspec `':(glob,exclude)*/.blt/**'` (top-level registry not left out): caught, `loop_closer_merges_again_when_main_moves` fails at `tests/cli.rs:11689`.
  - MC, the `git merge-base --is-ancestor` condition dropped from the merge-again rule: caught, `loop_closer` fails at `tests/cli.rs:11487`.
- Without a mutant: D1 and the README are text (read, prose rules); D2 is text with a prose rule; the limit of 3 is a rule for the agent with no state in `loop/bin/loop` (accepted in round 01).

## Not verified

- That an agent counts 3 failed merges and keeps GATED between tries: agent behavior, not script behavior. Only a real closer session with main moving 3 times would confirm it. Accepted in round 01 as a rule-text check.
- My mutant copy is in `/tmp/claude-1001/-config-workspace-Billet/6a1aee3a-6ffa-4649-b10b-0415ae067ea3/scratchpad/m`, outside the repository; a safety check stopped me from deleting it.
