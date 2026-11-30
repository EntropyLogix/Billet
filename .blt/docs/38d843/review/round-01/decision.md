# Decision: B23, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Refuse a linked worktree whose git directory is missing

- Change: when a `.git` file points to a git directory that does not exist
  (main checkout moved or renamed, `.git/worktrees/NAME` pruned), or whose
  `commondir` cannot be read although the directory lies under a
  `worktrees/` directory, refuse every command (including `init`) with a
  message that names the missing git directory and says the branch's copy
  of `.blt` is not used. A submodule's `.git` file whose git directory
  exists and has no `commondir` stays a plain checkout. Update the SPEC.md
  sentence "A submodule's `.git` file, or one whose git directory has no
  `commondir`, is a plain checkout" accordingly.
- Where: `src/store.rs:203-208` (`linked_worktree`), SPEC.md:36-37,
  tests/cli.rs.
- Done when: a test builds main with a committed registry, `git worktree add
  ../wt`, renames `main`, and asserts that `ready`, `add` and `init` in `wt`
  (root and a subdirectory) fail with that message and the worktree (copy
  included) is byte-identical; the existing submodule-style plain-checkout
  behaviour still passes. Audit probe: after `mv main main2`, `blt add x
  --approved` in `wt` must fail and create nothing.

### D2 (P3) Say "bare" only for bare repositories

- Change: use the bare-repository refusal only when the common dir's config
  has `core.bare = true`. Otherwise (e.g. `git init --separate-git-dir`, a
  worktree of a submodule) refuse with a message that the main checkout
  cannot be located from the git directory, naming it; `init`'s `Next:`
  must not send the person to "a non-bare clone". Locating the main
  checkout through `core.worktree` is not required.
- Where: `src/store.rs:209-234` (`linked_worktree`, `discover_linked`),
  `refuse_init_in_worktree`; SPEC.md/README.md if they name the cases.
- Done when: a test with `git init --separate-git-dir` + `git worktree add`
  asserts that `ready` and `init` in the worktree are refused, the message
  does not contain "bare repository", and the worktree is unchanged.

### D3 (P3) Test document paths listed from the main checkout

- Change: add a test where the issue has at least one document; `show` from
  a worktree subdirectory lists it as `MAIN/.blt/docs/KEY/FILE`.
- Where: tests/cli.rs (e.g. in `linked_worktree_uses_the_main_checkouts_registry`).
- Done when: the mutant "push only `path` at `src/commands.rs:1988-1989`
  (no root prefix for listed documents)" fails the suite.

### D4 (P3) Test a bare repository stored in a directory named `.git`

- Change: cover a worktree of a bare repository at `repo/.git`
  (`git clone --bare SRC repo/.git`, `git -C repo/.git worktree add ...`)
  for `ready` and `init`: both refuse with the bare-repository message, and
  `init` does not print `Next: cd repo && blt init`.
- Where: tests/cli.rs (`linked_worktree_of_a_bare_repository_is_refused` or
  a new test).
- Done when: the mutant "`config_is_bare` always returns `false`"
  (`src/store.rs:164`) fails the suite.

### D5 (P3) Fix the SPEC sentence about `start --json`

- Change: SPEC.md must not say that `start --json` prints a `Registry:`
  line; the line is for `show`/`check` text, `start` text and
  `--hook-json`, the `registry` field for `show --json` and `start --json`.
- Where: SPEC.md:26-30.
- Done when: the sentence matches the output of `blt start --json` in a
  linked worktree (`{"workflow":...,"registry":"..."}`).

## Rejected points

| Point | Reason |
| --- | --- |
| crew's `Code:` line reported CHANGED for round 01 | Not a change for you: crew computes the fingerprint in the main checkout, while the code is uncommitted in `../Billet-b23`; the five changed files there match the handoff. This is the crew limitation B21 fixes. Hand over round 02 with `blt-crew dev B23` as before; the lead will check the worktree state directly again. |
| Mutant M9 (drop `main != worktree`) survives | Equivalent mutant: a worktree's `.git` is a file, so `main.join(".git").is_dir()` already excludes it. No test needed; removing the condition is your choice. |
| `check --json` has no `registry` field | Not required: the contract asks for visibility "where it matters" with `show` and `check` as examples; the text output names the registry and the JSON array shape stays compatible, as SPEC.md documents. |

## Decided by the person

No points needed the person's decision in this round.

## Sources

- Lead audit: `.blt/docs/38d843/review/round-01/audit-lead.md` (findings
  lead-1 → D1, lead-2 → D2, lead-3 → D3, lead-4 → D4, lead-5 → D5).
- No other auditor reports existed when the decision was written
  (`blt-crew status B23` listed only the lead's report).
