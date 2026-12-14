# Audit: B129, round 50 (2)

## Verdict

no findings

## Code state

Matches the handoff. In `/config/workspace/Billet-b129`, `git rev-parse
HEAD` is `8a71ff268fb0b855924dfb1a4e84f44e2b69b19f`. The working tree
carries the stage 14 change set from round 49 plus this round's rework.
`git status --porcelain` shows the same untracked entries as round 49
(`tests/cli/`, `tests/loop_prompts.rs`, `tests/loop_prompts/`,
`tests/snapshots/`), and the tracked diff hash is `eee153e0a8ed` (round
49 was `f8352d192b42`). The round 50 changes are `README.md` and
`tests/cli.rs` only. I changed no file in the worktree.

## Findings

None.

## Verified claims

- D1 (README), all four done-when points:
  - `Cargo.toml` has two `[[bin]]` (`blt`, `blt-loop`). The README says
    each of `cargo install --locked blt`, `--git ... --tag v1.5.0` and
    `--path .` installs `blt` and `blt-loop`, and names `loop/install.sh`
    for the agent skill (README.md:58-59, 138-148).
  - `rg -n 'v1\.5\.0' README.md` finds only line 143, the tag line that
    `packaging/check-release.sh:29` checks. No "only blt" or "tag has
    only" sentence remains.
  - `sh packaging/check-release.sh 1.5.0` passes.
  - `rg -n 'jq|Git Bash|POSIX shell' README.md loop/README.md
    CONTRIBUTING.md TESTING.md install.sh loop/install.sh install.ps1`
    finds no `jq`; the Git Bash and POSIX shell mentions name only the
    way to run `loop/install.sh`.
- D2 (test). `tests/cli.rs:25201`
  `loop_install_checks_the_blt_loop_next_to_blt` now has a third case: a
  `blt` next to a right-version `blt-loop` prints `blt 999.0.0`; the
  install must exit 1, print `cargo install --path . --locked`, and
  install no skill. `cargo test --locked --test cli
  loop_install_checks_the_blt_loop_next_to_blt -- --exact`: 1 passed.
- D2 mutant, in a scratch copy outside the repository (deleted after):
  remove only `&& [ "$blt_version" = "blt $version" ]` from
  `loop/install.sh`. The same test then fails at `tests/cli.rs:25229`
  (install status `Some(0)`, expected `Some(1)`), exit 101, and the
  output shows the skill was installed. The test catches the dropped
  `blt --version` check. Matches the handoff.
- `loop/install.sh` is unchanged: the A7 clone check still has
  `&& [ "$blt_version" = "blt $version" ]` (lines 178-182).
- Gates, all pass by me: `cargo fmt --all -- --check`, `git diff
  --check`, `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo test --locked` (569 passed, one fixture test ignored: lib 13,
  blt 0, blt-loop 45, cli 489 with 1 ignored, loop_prompts 22),
  `cargo package --locked --allow-dirty` (97 files),
  `sh packaging/check-release.sh 1.5.0`.
- No contract change this round: only `README.md` and `tests/cli.rs`.

Points without mutants: D1 is text and needs none; D2 is the one
new-test behavior point, and its mutant is above.

## Not verified

- `cargo +1.89 test --locked` and the Windows-target Clippy I did not
  re-run; the handoff claims both pass. The new test code uses only
  long-stable std APIs.
- Native macOS and Windows runs and Ubuntu CI on this fingerprint, the
  release trial on `main`, and the Git Bash archive install: the
  person's and navigator's checks. The navigator note 2026-12-14
  04:48:09 UTC in `blt show B129` reports round 50 remote all green
  (billet-mac 3 of 3, billet-win).
- The temporary `cargo install --path . --locked` probe was not re-run
  this round; round 50 changed no Cargo or build files, and round 49
  verified it.
