# Audit: B70, round 01 (2)

## Verdict

changes needed

## Code state

blt-loop printed `Code: matches the handoff (HEAD 4e5fee296bd7b59b519337bdc69d37e6c52cd081 diff 18ff3895ae44 untracked e69de29bb2d1)`. The base of the branch is `4e5fee2` (`git merge-base HEAD main` in the worktree). I read the work as `git diff HEAD` in `/config/workspace/Billet-b70`: `loop/README.md`, `loop/roles/closer-branch.md`, `loop/roles/closer.md`, `tests/cli.rs`; no new files.

## Findings

### 2-1 (P3) Two changed lines are not wrapped like the text around them

- Where: `loop/roles/closer.md:23`, `loop/README.md:414`
- Problem: the edit put new words into a line and did not wrap the paragraph again. `closer.md:23` is 132 characters, `README.md:414` is 102 characters; the other lines of both paragraphs are at most about 78. Before the change, `closer.md` had no line over 80 characters (`git show HEAD:loop/roles/closer.md | awk 'length>80' | wc -l` prints 0).
- Reproduce: `awk 'length > 80 {print FILENAME":"FNR": "length}' loop/roles/closer.md` prints `loop/roles/closer.md:23: 132`; `awk 'FNR>=395 && FNR<=420 && length>78 {print FNR": "length}' loop/README.md` prints `414: 102`.
- Expected: the stop rule paragraph in `closer.md` and the closer paragraph in `README.md` are wrapped like the lines around them, with the same words.

## Verified claims

- Gates (run in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked -q --all-targets -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (lib 11, cli 167 passed).
- Step 3 text (`loop/roles/closer-branch.md:16-28`, read): GATED starts at `{{BASE}}`; NEW is `git merge-base HEAD main`; gates run only when the `git diff --name-only GATED NEW` prints files; a passed gate makes NEW the GATED; a failed merge with a failed `git merge-base --is-ancestor main HEAD` is not a stop, the closer does step 2 and step 3 again and keeps GATED; after 3 failed merges it stops. A rebase conflict (step 2) and a failed gate still stop. `{{BASE}}` is the audited base: `loop/bin/loop:1358` sets it to `git merge-base HEAD0 MAIN_BRANCH`.
- Stop rule exception (`loop/roles/closer.md:19-24`) and README (`loop/README.md:400-405`, `413-415`) say the same as the step. No other text in `loop/`, `src/instructions.rs` or `loop/SKILL.md` names the old rule (`grep -rn -i "new base\|gates again\|moved the code\|failed merge"`). `loop/bin/loop` needs no change: it only renders the step, and its step detection (`loop/bin/loop:1371-1394`, start at step 2 when main is not an ancestor of the branch) works for a branch that main passed again.
- Disputed pathspec: I agree with the developer. Probe in a temporary repository: a commit with `.blt/open/a.md`, `sub/.blt/open/b.md`, `src/.blt.txt`, `.bltx`. `':(glob,exclude)**/.blt/**'` printed `.bltx`, `src/.blt.txt`; the contract's `':(exclude).blt'` also printed `sub/.blt/open/b.md`. So the step leaves out top-level and nested registries, keeps other files, and matches the pathspec of step 1.
- Done-when tests, assertion lines read and run (`cargo test --test cli loop_closer`: 30 passed):
  - `.blt`-only commit on main: `tests/cli.rs:11677-11682` (`moved(&c.other_file)`: the printed merge fails, `is-ancestor` fails, rebase; the printed `git diff` prints nothing). The handoff line numbers are 2 lines too high (it says 11679-11684); the content is as it says.
  - code commit on main: `tests/cli.rs:11684-11690` (prints `code2.txt`), then the merge and steps 4-7 pass and the issue is closed, `tests/cli.rs:11692-11704`.
  - first rebase onto a code change: `tests/cli.rs:11524-11528`.
  - rule text: `tests/cli.rs:11470-11482`.
- Mutants (in a copy of the worktree in a temporary directory, `cargo test --test cli loop_closer`, all caught):
  - M1, no exclude pathspec in the step 3 `git diff`: `loop_closer_merges_again_when_main_moves` fails.
  - M2, exclude `**/.blt` without `/**`: `loop_closer_merges_again_when_main_moves` fails.
  - M3, `is-ancestor` arguments swapped: `loop_closer` fails.
  - M4, "keep GATED" changed to "GATED is BASE again": `loop_closer` fails.
- Without a mutant: the README and the stop rule are text (checked by reading and by `loop_closer` prose rules); the limit of 3 failed merges is a rule for the agent, with no state in `loop/bin/loop`, checked by the prose rule at `tests/cli.rs:11482`.

## Not verified

- That an agent counts 3 failed merges right and keeps GATED between tries: it is behavior of the agent, not of `loop/bin/loop`. Only a real closer session with main moving 3 times during the gates would confirm it.
