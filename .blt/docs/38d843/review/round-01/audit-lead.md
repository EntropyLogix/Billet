# Audit: B23, round 01 (lead)

## Verdict

changes needed: one P2 (a broken worktree link silently uses and writes the
branch's copy of `.blt`) and four P3. All gates pass; every other contract
point holds and is protected by tests.

## Code state

crew's `Code:` line reports CHANGED since the handoff (handoff diff
`b97304be4ae6`, now `e69de29bb2d1`, same HEAD `e17d887`). crew computes the
fingerprint in its root, the main checkout `/config/workspace/Billet`, which
has no code diff; the developer's changes are uncommitted in the linked
worktree `../Billet-b23` (branch `b23-worktree-registry`), which is where the
handoff fingerprint was taken. This is the crew limitation B21 addresses
(not merged into `main`), not a change of the code after the handoff:
`git -C ../Billet-b23 status --short` shows exactly the five files the
handoff names (README.md, SPEC.md, src/commands.rs, src/store.rs,
tests/cli.rs). I audited the code as it is now in `../Billet-b23`.

## Findings

### lead-1 (P2) A linked worktree whose git directory is missing uses and writes the branch's copy

- Where: `src/store.rs:203-208` (`linked_worktree`: an unreadable `gitdir`
  or `commondir` returns `Ok(None)`, i.e. plain checkout); SPEC.md:36-37.
- Problem: when the worktree's `.git` file points to a git directory that
  does not exist (the main checkout was moved or renamed, or its
  `.git/worktrees/NAME` was pruned), the worktree is treated as a plain
  checkout and the old loop takes the branch's copy of `.blt`. Reads show
  the stale copy and writes land in it, silently. The contract says "the
  branch's copy is never used".
- Reproduce (probe run with `../Billet-b23/target/debug/blt`): repository
  `main` with a committed registry, `git worktree add ../wt`, `blt add
  "after branch" --approved` in `main`, then `mv main main2`. In `wt`:
  `blt ready` prints nothing (exit 0, the copy is read); `blt add "lands
  where?" --approved` prints `B1`, exit 0, and creates
  `wt/.blt/open/01379f.md` in the copy. `git status` in `wt` fails with
  `fatal: not a git repository: .../main/.git/worktrees/wt`.
- Expected: a `.git` file whose git directory is missing (or otherwise
  cannot be read as a worktree's git directory) is refused with a message
  that names the `.git` file / missing git directory and says the branch's
  copy is not used; nothing in the worktree changes. A submodule's `.git`
  file whose git directory exists and has no `commondir` stays a plain
  checkout. SPEC.md states the rule. A test covers the moved-main case
  (refusal, copy byte-identical).

### lead-2 (P3) Non-bare repositories are called "bare" in refusals

- Where: `src/store.rs:209-220` (`Linked::Bare` whenever the common dir is
  not named `.git` or its parent has no `.git` directory), messages at
  `src/store.rs:228-234` and in `refuse_init_in_worktree`.
- Problem: worktrees of non-bare repositories whose main checkout cannot be
  derived from the common dir are reported as belonging to "the bare
  repository": a main checkout made with `git init --separate-git-dir`
  (`core.bare = false`, `git rev-parse --is-bare-repository` prints
  `false`), and a worktree of a submodule (common dir
  `super/.git/modules/lib`, `core.bare = false`). Refusing is safe (the copy
  is not used), but the message is false, and `init`'s `Next: run blt init
  in a non-bare clone` sends the person to something that already exists.
- Reproduce: (a) `git init --separate-git-dir=$T/sep-git.git main`, `blt
  init --no-hooks`, commit, `git worktree add ../wt`; in `wt`: `blt ready`
  → `blt: this linked worktree belongs to the bare repository
  $T/sep-git.git, which has no main checkout ...`; `blt init --no-hooks` →
  same "bare repository" wording. (b) submodule `lib` (with a registry) in
  `super`, `git worktree add` from `super/lib`; in that worktree `blt ready`
  → `... bare repository $T/sm/super/.git/modules/lib ...`.
- Expected: "bare" is used only when the repository's config has
  `core.bare = true`; otherwise the refusal says that the main checkout
  cannot be located from the git directory (naming it). Locating the main
  checkout through `core.worktree` is not required.

### lead-3 (P3) Document paths printed from the main checkout are not tested

- Where: `src/commands.rs:1988` (each listed document prefixed with the main
  checkout's root); the only assertion is `tests/cli.rs:449`, the
  `Documents: ... (none)` header.
- Problem: mutant M4e (drop the root prefix for listed documents, keep it in
  the header) survives the full suite. SPEC.md (new linked-worktree bullet)
  and README.md promise that `show` prints document paths from the main
  checkout; a relative `.blt/docs/...` path read in the worktree names the
  branch's copy.
- Reproduce: in a sandbox copy, change `src/commands.rs:1988-1989` to push
  only `path`; `cargo test --locked --lib --test cli` passes.
- Expected: a test with at least one document under the issue's docs
  directory asserts that `show` from a worktree subdirectory lists it as
  `MAIN/.blt/docs/KEY/FILE`; mutant M4e fails it.

### lead-4 (P3) A bare repository stored in a directory named `.git` is not tested

- Where: `src/store.rs:164` (`config_is_bare`) and its use at
  `src/store.rs:210`; test `tests/cli.rs:559` uses `bare.git` only.
- Problem: mutant M5b (`config_is_bare` always `false`) survives. With it, a
  worktree of a bare repository at `repo/.git` is treated as a worktree of a
  main checkout `repo`: the refusal names `repo` as a main checkout without
  a registry, and `blt init` prints `Next: cd repo && blt init`, which would
  create a registry next to the bare repository.
- Reproduce: correct code, probe: `git clone --bare SRC repo/.git`, `git -C
  repo/.git worktree add ../../bwt`; in `bwt`: `blt ready` and `blt init`
  refuse with "bare repository .../repo/.git" (correct). In a sandbox copy
  with M5b applied, the suite passes.
- Expected: the bare-repository test (or a new one) also covers a bare
  repository whose directory is named `.git`, for `ready` and `init`;
  mutant M5b fails it.

### lead-5 (P3) SPEC says `start --json` prints a `Registry:` line

- Where: SPEC.md:26-30.
- Problem: the sentence says `show` and `check` (text) and `start` "(text,
  `--json` and `--hook-json`) name that registry with a `Registry: PATH
  ...` line". `start --json` has no such line; it has the `registry` field
  (stated in the next sentence). Verified by running `blt start --json` in a
  probe worktree: `{"workflow":...,"registry":"..."}`.
- Reproduce: read SPEC.md:26-30; run `blt start --json` in a linked
  worktree.
- Expected: SPEC.md lists `start --json` only with the `registry` field, the
  `Registry:` line only for the text outputs and `--hook-json`.

## Verified claims

Gates, run by me in `../Billet-b23`: `cargo fmt --all -- --check` exit 0;
`cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test
--locked` 11 + 50 passed, exit 0; `cargo +1.89 test --locked` 11 + 50 passed,
exit 0. Handoff line references spot-checked (tests/cli.rs:422, 427, 439,
445, 455, 458, 466, 481, 486, 496, 515, 523, 549, 575, 584, 611, 617): each is
the assertion it claims.

Mutants, each run with `cargo test --locked --lib --test cli` in a sandbox
copy of `../Billet-b23` under `tmp/` (deleted afterwards):

| Contract point | Mutant | Result |
| --- | --- | --- |
| Worktree uses the main registry (all commands) | M1: drop the linked-worktree branch in `discover_raw` | killed (4 worktree tests) |
| Same path relative to the root | M2: start the walk at the main root, ignoring the relative path | killed (`..._nested_registry_at_the_same_path`) |
| Discovery from a subdirectory | M3: look for `.git` only in `cwd` itself | killed (4 tests) |
| `show`/`check`/`start` name the registry | M4: `redirection` always `None` | killed |
| | M4b: no `registry` field in `show --json` | killed |
| | M4c: no `Registry:` line in `check` text | killed |
| | M4d: no line in `start --hook-json` | killed |
| | M4e: listed documents without the main root | **survived** → lead-3 |
| Bare repository refused, copy unused | M5: bare falls back to the plain loop | killed |
| | M5b: `config_is_bare` always `false` | **survived** → lead-4 |
| Main checkout without registry refused | M6: fall back to the nearest `.blt` above `cwd` | killed |
| `init` refuses without changes, `Next:` | M7: no refusal call | killed |
| | M7b: refuse after `store::init` | killed |
| | M7c: `Next:` without `cd MAIN &&` | killed |
| Plain checkout unchanged | M8: `Registry:` line always shown | killed (7 tests incl. `session_start_hook_payload_is_static_and_read_only`) |
| (internal) | M9: drop `main != worktree` | survived; equivalent (a worktree's `.git` is a file, so `main.join(".git").is_dir()` already excludes it) |

Probes with `../Billet-b23/target/debug/blt`, besides those in the findings:

- Worktree inside the main checkout (`main/.wt/b/sub`): uses `main/.blt`;
  `show` prints `Registry: MAIN/.blt ...` and `Documents: MAIN/.blt/docs/...`.
- `.git` file with a relative `gitdir: ../main/.git/worktrees/wt`: resolved
  correctly, `ready` lists the issue added in main.
- Submodule checkout (`.git` file `gitdir: ../.git/modules/lib`, no
  `commondir`): plain checkout, uses its own `.blt` as before.
- B21 compatibility: `../Billet-b21/crew/bin/crew status B1` run from a
  worktree subdirectory with the B23 `blt` first on `PATH`: prints the
  status of the main checkout's issue, exit 0. Code read in
  `../Billet-b21/crew/bin/crew:105-127,136`: crew `cd`s into the main
  checkout and reads `docs_dir`, which stays relative.
- MCP: shares `commands::run_mcp` with the CLI (`src/mcp.rs:179`), cwd taken
  once at start (`src/main.rs:5,13`); covered by tests/cli.rs:481, 486.
- All registry-touching commands go through `store::discover`
  (`src/commands.rs:685,690,1402`) or `discover_raw` (`src/commands.rs:1653`);
  `init` is the only command that uses `cwd` directly, and it now refuses
  first (`src/commands.rs:1383`).

## Not verified

- Windows paths (`path_text`, drive-letter `gitdir:` values): not run; would
  be confirmed by the CI Windows job or a probe on Windows.
- Git ≥ 2.48 `worktree.useRelativePaths` (relative `commondir` and
  `gitdir`): local git is 2.43; simulated only by a hand-edited relative
  `.git` file (works). A real `git worktree add --relative-paths` probe would
  confirm it.
