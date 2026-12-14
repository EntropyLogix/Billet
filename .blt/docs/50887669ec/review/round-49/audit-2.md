# Audit: B129, round 49 (2)

## Verdict

no findings

## Code state

Matches the handoff. In `/config/workspace/Billet-b129`, `git rev-parse
HEAD` is `8a71ff268fb0b855924dfb1a4e84f44e2b69b19f`. `git status
--porcelain` shows the stage 14 change set: 448 deletions (all of
`tests/golden/loop/**`, `tests/loop_golden.rs` and its modules,
`tests/loop_navigator_fault.c`), 16 modified files, and 4 untracked
entries (`tests/cli/`, `tests/loop_prompts.rs`, `tests/loop_prompts/`,
`tests/snapshots/`), matching the fingerprint diff `f8352d192b42`
untracked `85042c547745`. I changed no file in the worktree.

## Findings

None.

## Verified claims

- Removal. `rg -n 'BLT_LOOP_RUST'`, `rg -n 'BLT_LOOP_GOLDEN'` and
  `rg -n 'skip_shell_macos'` find nothing outside the issue documents.
  `loop/bin/` no longer exists. No `v1.5.0` tag or recorder reference
  remains in `tests/`.
- The binary is the entry. `tests/cli.rs:7625` `loop_binary()` returns
  `CARGO_BIN_EXE_blt-loop`; `loop_command_at` no longer sets
  `BLT_LOOP_RUST` and takes the built `blt` from `loop_blt_dir()` (a
  symlink to `CARGO_BIN_EXE_blt`), so the loop tests need no `blt` or
  `blt-loop` on `PATH`. `loop_script_awk_regexes_keep_slash_out_of_brackets`
  and the `bin/loop` part of `loop_has_no_subtask_rules` are gone.
- Prompt snapshots. 30 cases with 268 calls under `tests/snapshots/loop/`;
  `tests/loop_prompts.rs:693` runs the native binary and compares each call
  byte for byte. `cargo test --locked --test loop_prompts`: 22 passed.
- Mutants, in a scratch copy without `.git` (deleted after):
  - Changing one byte in `tests/snapshots/loop/flow/forms/expected.json`
    (`| Step |` to `| Stdp |`) fails `loop_prompts` at `flow/forms call 0`,
    and the two coverage tests fail with `loop/README.md: text not found in
    the snapshot case`. The byte comparison and the coverage wiring are real.
  - Reverting E7 at `src/loop/archive.rs:814` (print
    `templates/summary.md (template)` instead of `SUMMARY_TEMPLATE`) fails
    `loop_prompts` at `archive/lifecycle call 0` and `archive/refusals
    call 32`. The snapshots hold the E7 bytes.
- E7. `src/loop/archive.rs:13` defines `SUMMARY_TEMPLATE` from
  `include_str!`; `archive.rs:814` prints it, and `summary_problem`
  (`archive.rs:261`) renders summaries from it. `template_path` and
  `template_text` are removed. `tests/cli.rs:20960`
  `loop_archive_uses_the_built_in_summary_template` checks the exact
  template text in the output and that ` (template)` is absent.
- Coverage. `tests/loop_prompts/prompts.rs:388`
  `all_prompt_sources_have_snapshot_output` checks every role, template,
  `SKILL.md` and the loop part of `README.md` against a snapshot;
  `prompts.rs:403` `prompt_coverage_rejects_missing_witnesses` fails when a
  witness is dropped or a field becomes `{{UNRECORDED}}`. Both pass.
- Install, clone rule. `loop/install.sh` needs `blt` and `git`, not `jq`.
  With `$SRC/../Cargo.toml` present it takes the `blt-loop` next to `blt`
  on `PATH`, checks `blt --version` and
  `BLT_LOOP_INTERNAL=1 blt-loop --version` against the clone version, and
  refuses with `cargo install --path . --locked` when it is missing or of
  another version. Tests: `tests/cli.rs:24976` checks the exact installed
  file set and that `bin/loop` bytes equal the built binary;
  `tests/cli.rs:25201` checks both refusals (missing sibling, wrong
  version); `tests/cli.rs:25248` checks each `config` path against a real
  install.
- Package and install. `cargo package --locked --allow-dirty` builds and
  verifies (97 files). `cargo install --path . --locked --root
  /tmp/b129-install` installs `blt 1.5.0` and `blt-loop 1.5.0`;
  `BLT_LOOP_INTERNAL=1 /tmp/b129-install/bin/blt-loop --version` prints
  `blt-loop 1.5.0`.
- D2. `tests/cli.rs:40533` keeps the 120 s limit with
  `receive never entered wait_ci` and the collected stdout/stderr; the
  early-exit check and the cleanup checks (exit 143, no lock, no work dir,
  one worktree) are unchanged. I read the limit and the message.
- D3. `skip_shell_macos` is gone (`rg skip_shell_macos tests` finds
  nothing).
- Docs. `rg -n 'jq|Git Bash|POSIX shell' README.md loop/README.md
  CONTRIBUTING.md TESTING.md install.sh loop/install.sh install.ps1` finds
  no `jq`; the Git Bash and POSIX shell mentions name only the way to run
  `loop/install.sh`. `install.ps1:88` is
  `To install blt-loop, run this in Git Bash:`.
- Release. `release.yml` puts `blt-loop` at `loop/bin/loop` (Unix) and
  `loop/bin/loop.exe` (Windows, copied after the CR check) and drops the
  `jq` install; `ci.yml` drops `fetch-depth: 0`.
- Gates, all pass: `cargo fmt --check`, `git diff --check`,
  `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc --
  -D warnings`, `cargo test --locked` (569 passed), `cargo +1.89 test
  --locked` (569 passed).

Points without mutants: the install clone rule and file set are forced
failures the tests themselves encode (missing sibling, wrong version, exact
file set), so a separate mutant adds nothing; D2 is a probe point; the docs
and installer text points need no mutant.

## Not verified

- Native macOS and Windows runs by me. The navigator's round 49 note in
  `blt show B129` reports all green on this fingerprint: billet-mac 3 of 3
  full runs (cli 468, prompt snapshots 22) and billet-win (cli 75, 18).
- Ubuntu CI (no push before accept), the Git Bash archive install, and the
  release trial on `main`; these are the person's checks.
- The D2 hang probe (limit 2 s fails after 2.02 s) and the
  `tests/cli.rs` run with no `blt`, `blt-loop` or `jq` on `PATH` were not
  re-run by me. I read the 120 s limit code and the `loop_blt_dir()`
  mechanism above; the full suite passes.
