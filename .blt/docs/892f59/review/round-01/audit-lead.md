# Audit: B70, round 01 (lead)

## Verdict

changes needed

## Code state

blt-loop printed `Code: matches the handoff (HEAD 4e5fee296bd7b59b519337bdc69d37e6c52cd081 diff 18ff3895ae44 untracked e69de29bb2d1)`. Base of the branch: `4e5fee2` (`git merge-base HEAD main` in `/config/workspace/Billet-b70`). I read the work as `git diff HEAD` there: `loop/README.md`, `loop/roles/closer-branch.md`, `loop/roles/closer.md`, `tests/cli.rs`; `git status --short` shows no new files.

## Findings

### lead-1 (P3) No test covers the reason for the changed pathspec

- Where: `loop/roles/closer-branch.md:19`, `tests/cli.rs:11657` (`loop_closer_merges_again_when_main_moves`)
- Problem: the handoff disputes the contract's pathspec `':(exclude).blt'` and uses `':(glob,exclude)**/.blt/**'` so that a registry in a subdirectory is also left out. The new test uses `Closer::new("closer-moved", "main", ...)`, where the registry is at the top (`prefix` is empty, `tests/cli.rs:9502-9505`), so the tests do not see the difference.
- Reproduce: in a copy of the worktree, change line 19 of `loop/roles/closer-branch.md` to the contract's `':(exclude).blt'` and run `cargo test -q --test cli loop_closer`: 30 passed, the mutant is not caught.
- Expected: a test where the registry is in a subdirectory (as `main/sub` in other closer tests) and main gets a commit with only files of that registry: the printed `git diff` prints nothing. The mutant above then fails.

### lead-2 (P3) "NEW is now GATED" can be read two ways

- Where: `loop/roles/closer-branch.md:24`, asserted at `tests/cli.rs:11479`
- Problem: the step names two values, GATED and NEW. "If they pass, NEW is now GATED." can be read as "NEW takes the value of GATED", the opposite of the intent (GATED takes the value of NEW). AGENTS.md asks for one meaning in text that agents read.
- Reproduce: `sed -n 24p loop/roles/closer-branch.md`.
- Expected: one meaning, for example "If they pass, set GATED to NEW.", and the same text in the prose rule of `loop_closer`.

### lead-3 (P3) Two changed lines are not wrapped (same as 2-1)

- Where: `loop/roles/closer.md:23` (132 characters), `loop/README.md:414` (102 characters)
- Problem: new words were put into the line without wrapping the paragraph again; the lines around them are at most about 78 characters.
- Reproduce: `awk 'length > 80 {print FILENAME":"FNR": "length}' loop/roles/closer.md` prints `loop/roles/closer.md:23: 132`; `awk 'FNR>=390 && FNR<=420 && length>78 {print FNR": "length}' loop/README.md` prints `414: 102`.
- Expected: both paragraphs wrapped like the lines around them, same words.

## Verified claims

- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked -q --all-targets -- -D warnings` exit 0; `cargo test --locked -q` exit 0 (lib 11, cli 167 passed).
- Step 3 (`loop/roles/closer-branch.md:16-28`, read): GATED starts at `{{BASE}}`; NEW is `git merge-base HEAD {{MAIN_BRANCH}}`; gates run only when the `git diff` prints files; a failed gate stops; a failed merge with a failed `git merge-base --is-ancestor {{MAIN_BRANCH}} HEAD` is not a stop, the closer does step 2 and step 3 again and keeps GATED; after 3 failed merges it stops. A merge that fails for another reason (main still an ancestor) is still a stop. A rebase conflict (step 2, not changed) still stops.
- Stop rule (`loop/roles/closer.md:19-24`) and README (`loop/README.md:400-405`, `414`) say the same as the step. `grep -rn -i "gates again\|new base\|moved the code\|merge --ff-only" loop/ src/` finds no old rule; `loop/roles/closer-main.md:5` is about the main checkout and stays right. `loop/bin/loop` has no text about the gates of the closer (`grep -n -i "gate\|rebase"`), so it needs no change.
- Done-when tests, assertion lines read:
  - `.blt`-only commit on main: `tests/cli.rs:11677-11682` (`c.other_file` is `{prefix}.blt/open/<key>.md`, `tests/cli.rs:9561`; the printed merge fails, `is-ancestor` fails, rebase, printed `git diff` prints nothing).
  - code commit on main: `tests/cli.rs:11684-11690` (prints `code2.txt`), then merge, steps 4-7 and `closed`, `tests/cli.rs:11692-11704`.
  - first rebase onto a code change: `tests/cli.rs:11524-11528`.
  - limit of 3 and the stop rule exception: prose rules `tests/cli.rs:11473-11482`.
- Mutants: my mutant (contract pathspec `':(exclude).blt'`) was not caught: see lead-1. Auditor 2 reports M1-M4 (no pathspec, `**/.blt` without `/**`, swapped `is-ancestor`, GATED reset to BASE) caught; I did not run them again.
- Without a mutant: README and stop rule are text (read, prose rules); the limit of 3 is a rule for the agent with no state in `loop/bin/loop`.
- Handoff disputes: the wider pathspec is right (auditor 2 probe: top-level and nested `.blt` left out, `.bltx` and `src/.blt.txt` kept); GATED starting again at BASE after a new session is safe (gates only run more).

## Not verified

- That an agent counts 3 failed merges and keeps GATED between tries: agent behavior, not script behavior. Only a real closer session with main moving 3 times would confirm it.
