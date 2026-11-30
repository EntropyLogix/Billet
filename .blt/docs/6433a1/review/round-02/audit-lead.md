# Audit: B34, round 02 (lead)

## Verdict

changes needed

## Code state

crew reports: matches the handoff (HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0
diff 0ff452c6f7b1 untracked ca6c2b68bb0a). I audited the worktree
/config/workspace/Billet-b34 (branch b34-closer-role). The person told me
during the audit that B30 is closed on `main` at the same time; this does
not change the audited code, but `main` moves, so the closer of B34 will
rebase onto a new base.

## Findings

### lead-1 (P2) No test for a resume when the branch had commits at the handoff

- Where: crew/bin/crew `check_code`, the line
  `limit=$(($(cd "$MAIN" && git rev-list --count "$BASE..$HEAD0") + 1))`;
  tests/cli.rs `Closer::new` (tests/cli.rs:8718-8721: the developer never
  commits, so HEAD0 is the base).
- Problem: contract point 7 says the code check accepts unchanged code
  also after the closer committed, rebased, or merged it. When the
  developer committed on the branch before the handoff, the check must
  look back further than one commit (`tip~j`, j up to the number of
  audited commits + 1). The code does this, but no test covers it: the
  mutant `limit=1` survives all tests.
- Reproduce: probe (my script, in a copy): a linked worktree with two
  developer commits (`c1`, `c2`) at the handoff, main moved by one commit,
  round accepted. `blt-crew close B1` (Start: step 2, correct), then
  `git rebase main` in the worktree, then `blt-crew close B1`:
  real code prints `Start: step 3 of 7`; with the mutant `limit=1` it
  refuses "the commits of b1 are not the accepted change of round 01".
  With the mutant, `cargo test --test cli crew` passes (13 of 13).
- Expected: a test where the branch has developer commits at the handoff
  stops after the rebase (and after the merge) and asserts the resume; the
  mutant `limit=1` fails it.

### lead-2 (P2) No test for "the base is on the main branch" in the code check

- Where: crew/bin/crew `check_code`, the condition
  `(cd "$MAIN" && git merge-base --is-ancestor "$base" "$MAIN_BRANCH") &&`.
- Problem: without this condition crew accepts a branch whose own commits
  give the accepted change but which sits on top of commits that are not
  on the main branch; step 3 (`git merge --ff-only`) then brings those
  commits into `main`. That breaks contract point 2/7 (only the accepted
  code is integrated). The mutant that drops the condition survives all
  tests.
- Reproduce: probe: after the first `blt-crew close B1`, create a branch
  `X` from `main` with one extra commit (`side.txt`), and
  `git rebase X` in the worktree. Real code refuses: "the commits of b1 are
  not the accepted change of round 01". With the mutant: `Code: the
  accepted change of round 01, committed by the closer`, `Start: step 3 of
  7`. With the mutant, `cargo test --test cli crew` passes.
- Expected: a test that rebases the branch onto a commit that is not on the
  main branch and asserts the refusal; the mutant fails it.

### lead-3 (P3) Branch removed without a merge is reported as "merged"

- Where: crew/bin/crew `role_close`, the `else` branch where
  `refs/heads/$BRANCH` is missing (`STATE="merged into $MAIN_BRANCH; ..."`,
  `start=6`).
- Problem: when the worktree and the branch are gone, crew assumes that the
  merge was done and does not check it. If a person removed the worktree
  and ran `git branch -D` before the merge, crew says "merged into main"
  and prints only `blt close` and the registry commit: the issue would be
  closed while its code is not on `main`. crew/README.md says this on
  purpose ("After the worktree and the branch are removed, crew does not
  check the code again").
- Reproduce: probe: after the first `blt-crew close B1`,
  `git worktree remove ../main-b1 && git branch -D b1`, then
  `blt-crew close B1`: `Code: merged into main; the worktree and the branch
  are removed`, `Start: step 6 of 7`.
- Expected: for the person (see the decision). The state needs a manual
  `git branch -D`, which the closer never runs.

### lead-4 (P3) An issue closed before the merge makes the closer loop at step 6

- Where: crew/bin/crew `role_close` (start is found only from git when the
  branch exists; `STATUS = closed` counts only at steps 3 and 7) and the awk
  filter that prints all steps from `start`.
- Problem: contract point 7 lists "the issue is closed" as a done step that
  is not repeated. When the issue is already closed but the branch is not
  merged, crew prints step 6 `blt close` again; `blt close` fails on a
  closed issue ("blt: issue B1 is already closed", exit 1), so the closer
  stops by the stop rule, and a new `blt-crew close` prints step 6 again.
- Reproduce: probe: after the first `blt-crew close B1`, run
  `blt close B1 --reason x --summary y`, then `blt-crew close B1`: `Start:
  step 2 of 7`, steps 2–7 printed, step 6 included.
- Expected: for the person (see the decision). The closer itself never
  makes this state; only a person who closes the issue by hand does.

### lead-5 (P3) The refusal for a closed issue with a decision that is not accepted is not tested

- Where: crew/bin/crew `role_close`:
  `[ "$STATUS" = closed ] && refuse "$ID is closed, and the last decision (round $ROUND) is not accepted: $decided."`.
- Problem: a mutant that removes this line (crew then prints the general
  refusal with a `Next:` line) survives all tests.
- Reproduce: apply the mutant in a copy, `cargo test --test cli crew`:
  13 of 13 pass.
- Expected: a test asserts this refusal; the mutant fails it.

## Verified claims

Gates, run by me in /config/workspace/Billet-b34:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: lib 11, cli 80, all pass.
- `cargo +1.89 test --locked`: lib 11, cli 80, all pass.

Previous decision (round 01), item by item:

- D1: done. `check_registry` refuses in ROOT (locate does `cd "$ROOT"`);
  the registry commit is `cd {{ROOT}} && git add -A -- ':(glob).blt/*/{{KEY}}.md' {{DOCS}} && git commit`
  in both step files. Tests at tests/cli.rs:9217 (4 cases) and
  tests/cli.rs:9227 (4 cases, full stderr and an unchanged snapshot) read
  and pass. Mutants M7 (drop the "same repository" check) and M8 (source
  text always "named by BLT_DIR"): killed by
  `crew_closer_refuses_a_registry_outside_the_repository`.
- D2: done, with gaps lead-1 and lead-2. `crew_closer_resumes_after_each_step`
  stops after every step of both modes and checks the printed start, the
  step numbers, and the end state (tests/cli.rs:8937-8992). My probe with
  developer commits resumes correctly after the rebase and the merge
  (Start: step 3, then step 4). Mutants killed: M11 (drop `closed → start=7`),
  M12 (main mode never starts at 1), M14 (registry never committed), M15
  (drop the refusal for uncommitted changes after a commit), M17 (branch
  mode never starts at 1), M19 (never start at 3), M20 (BASE = tip of
  main). Survived: M1 (lead-1), M2 (lead-2).
- D3: done. Assertions tests/cli.rs:9078, 9079, 9084. Mutant M5 ("run the
  repository's gates" → "you may run the repository's gates"): killed by
  `crew_closer`.
- D4: done. tests/cli.rs:9076 and 9299. Mutant M10 (remove "Never push,
  unless the person tells you to."): killed by `crew_closer`.
- D5: done. Mutant M9 (status `Next:` back to "a person closes it: blt
  close"): killed by `crew_closer` and `crew_review_loop`.
- D6: done. Full refusal asserted at tests/cli.rs:9038; `Closer::refused`
  checks for an empty branch name (tests/cli.rs:8776).
- D7: done. Assertions tests/cli.rs:9085, 9086, 9170, 9171 read.

Mutants per contract point (each in a copy under the project's tmp/,
`cargo test --locked --test cli crew`):

- Point 1: M10 killed (above).
- Point 2: M3 (refuse only a missing decision): killed by `crew_closer`,
  `crew_review_loop`. M4 (accept code that does not match the handoff
  before the commit): killed by `crew_review_loop`. M13 (no code check in
  main mode): killed. M21 (accept an open or in-progress issue): killed by
  `crew_review_loop`.
- Point 3: M5 killed (above).
- Point 4: M6 (`blt close` without `--summary`): killed by three closer
  tests.
- Point 5: M9 killed (above).
- Point 6: M7, M8 killed (above).
- Point 7: M11, M12, M14, M15, M17, M19, M20 killed; M1, M2 survived
  (lead-1, lead-2); M16 survived (lead-5).

Other checks:

- `blt-crew close` from the worktree uses the main checkout's registry
  (`locate`, and the tests run crew from the code directory).
- The `Change:` hash ignores hunk headers and index lines, so a rebase onto
  a moved `main` keeps it (probe: Start: step 3 after the rebase, step 4
  after the merge).
- B34 has no subtasks (`blt show B34`; `blt tree` is not a command of this
  blt).

## Not verified

- A rebase that changes the `-U0` lines of the change (for example `main`
  already holds one of the added lines) makes crew refuse "changed after
  the closer committed it". This is the safe side; I did not probe it.
- BLT_DIR naming a registry in another git repository when the worktree is
  already removed: `check_registry` runs first with `MAIN` empty, then
  `MAIN` comes from the registry's own repository, so the second check
  passes. A probe with BLT_DIR changed between two runs would confirm it;
  the closer itself never makes this state.
