# Audit: B129, round 49 (lead)

## Verdict

changes needed

Stage 14 does what D1-D3 of round 48 ask, and all gates pass. Two small
findings stay (both P3). Under Q3 a stage is accepted only with no open
findings.

## Code state

`blt-loop audit B129` and `blt-loop status B129`: `Code: matches the
handoff (HEAD 8a71ff268fb0 diff f8352d192b42 untracked 85042c547745)`.
I read the diff against `8a71ff2` (the stage 13a commit, QB) with the
changes not committed and the new files. My scratch work was in
`/config/workspace/Billet/tmp/r49-lead` (a copy of the worktree, a
separate target dir). The worktree has the same 468 changed paths before
and after my work.

## Findings

### lead-1 (P3) README says the Cargo install from crates.io gives only `blt`

- Kind: normal use
- Where: `README.md:58-64` and `README.md:147-150` (worktree).
- Problem: the text says "With Cargo, on any platform: it installs `blt`;
  from the current source it also installs `blt-loop`", over the command
  `cargo install --locked blt`. With this change the crate has two
  `[[bin]]` (`Cargo.toml:28-34`), so the 1.5.1 crate on crates.io, and the
  `--tag v1.5.1` line that `packaging/check-release.sh:29` makes the
  release keep, install `blt` and `blt-loop`. The README of 1.5.1 then
  says a wrong thing about its own release. "The `v1.5.0` tag has only
  `blt`" names an old tag that the README at line 146 no longer shows
  after the release bump.
- Reproduce: read `README.md:58-64`; `cargo package --locked --allow-dirty`
  in a copy, then `cargo install --path . --locked --root R`: `R/bin` has
  `blt` and `blt-loop` (my run). The same crate goes to crates.io.
- Expected: the README says that each Cargo install of this version
  (crates.io, `--git --tag`, `--path .`) installs `blt` and `blt-loop`,
  and that the agent skill still comes from `loop/install.sh`. No text
  depends on the old tag.

### lead-2 (P3) No test catches a dropped `blt --version` check in the clone install

- Kind: normal use
- Where: `loop/install.sh:177-182`; test
  `tests/cli.rs:25201` (`loop_install_checks_the_blt_loop_next_to_blt`).
- Problem: A7 says the clone install refuses when the `blt-loop` next to
  `blt` is missing or `blt --version` is not the clone's version. The code
  checks both versions. The tests check only a missing and a wrong-version
  `blt-loop`. A mutant that removes the line
  `&& [ "$blt_version" = "blt $version" ]` passes all four
  `loop_install_*` tests.
- Reproduce: in a copy of the worktree, delete that line of
  `loop/install.sh`; `cargo test --locked --test cli loop_install_`:
  4 passed. Without the mutant, a probe with a `blt` that prints
  `blt 1.4.9` next to a matching `blt-loop` refuses with exit 1 and the
  `cargo install --path . --locked` line (my run), so the code is right
  today; only the guard is missing.
- Expected: a test where `blt` next to a right-version `blt-loop` prints
  another version; the install refuses with the
  `cargo install --path . --locked` text and installs no skill. The mutant
  above then fails.

## Verified claims

Gates (my runs on the handoff fingerprint):
- `cargo fmt --check`: pass. `git diff --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: pass.
- `cargo test --locked`: pass (13 + 45 + 489 cli, 1 ignored + 22 prompt
  snapshots = 569). `cargo +1.89 test --locked`: pass, 569.
- Prompt snapshots in a copy with git discovery blocked
  (`GIT_CEILING_DIRECTORIES`, so no repository and no `v1.5.0` tag):
  22 passed. `rg 'v1\.5\.0|git archive' tests/loop_prompts*`: no match.
- `cargo package --locked --allow-dirty` in a copy: builds; the crate has
  `loop/roles/*.md` and `src/loop/main.rs`. `cargo install --path .
  --locked --root R`: `blt 1.5.0`, and `BLT_LOOP_INTERNAL=1 blt-loop
  --version` gives `blt-loop 1.5.0`.

Round 48 decision:
- D1, switch: `loop/bin/loop` is deleted; `rg 'BLT_LOOP_RUST|BLT_LOOP_SCRIPT|BLT_LOOP_GOLDEN|skip_shell_macos'`
  in `src tests loop .github` and the documents: no match. The removed
  `BLT_LOOP_SCRIPT` branches in `archive.rs`, `close.rs`,
  `contract_role.rs`, `review_role.rs` and `main.rs` were hand-off paths
  only; `audit` still routes to the contract audit at
  `src/loop/review_role.rs:1301`. `tests/cli.rs:7625` runs
  `CARGO_BIN_EXE_blt-loop`.
- D1, tests that went: I compared test names with `8a71ff2`: 4 removed
  (`loop_script_awk_regexes_keep_slash_out_of_brackets`, the script test;
  `loop_archive_refuses_missing_summary_template`, replaced by E7; two
  shell-arm tests, kept under native names), 5 added. This matches the
  handoff. The tests that still link `sh`, `sed`, `awk`, `setsid`
  (`tests/cli.rs:23370`, `23719`, `24079`) are of `packaging/release.sh`,
  not of blt-loop.
- D1, snapshots: 30 cases, 268 calls. My script compared each
  `expected.json` with `8a71ff2:tests/golden/loop/...`: only
  `archive/lifecycle` call 0 and `archive/refusals` call 32 differ, both
  in stdout only, and the diff is the E7 line (the template path line
  becomes the template text). The recipes lose only `ported`, `source`
  and `skip_shell_macos`. The harness files `commits`, `normalize`,
  `sandbox`, `stub` have no change; `prompts`, `recipe`, `stubs` lose the
  recorder parts.
- D1, E7: `src/loop/archive.rs:814` prints `SUMMARY_TEMPLATE` in place of
  the path line, as E7 says. Mutant M3 below.
- D1, skill paths: `tests/cli.rs:25248` installs into a temporary home
  and checks the 4 paths that `config` prints. The only skill file paths
  that blt-loop prints are these (`src/loop/config.rs:589-604`; `rg` for
  `SKILL.md`, `README.md`, `SOURCE`, `VERSION`, `openai.yaml` in
  `src/loop`). Mutant M4 below.
- D1, install and release: `loop/install.sh` diff: no `jq`; `bin/loop.exe`
  from an archive; the clone rule of A7. My probes with a `PATH` that has
  only `blt`, `blt-loop` and links to `sh`, `git` and basic tools (no
  `jq`): a clone install with `--codex` gives exactly `SKILL.md`,
  `README.md`, `VERSION`, `SOURCE`, `agents/openai.yaml`, `bin/loop` and
  the `~/.local/bin/blt-loop` link; an archive-shaped folder
  (`loop/bin/loop`, `loop/VERSION`, no `../Cargo.toml`) installs its own
  binary byte for byte, and the linked `blt-loop flow` and `config` run.
  `release.yml`: no `jq` install; the Unix archives copy `blt-loop` to
  `loop/bin/loop`; the Windows archive copies `blt-loop.exe` after the CR
  check. `ci.yml` no longer fetches tags. `install.ps1` changes only the
  line before `Next:`.
- D1, documents (Done when 9): `rg -n 'jq|Git Bash|POSIX shell'` on the 7
  files: no `jq`; Git Bash and a POSIX shell are named only to run
  `loop/install.sh` (`README.md:49,137`, `loop/README.md:676,683,687`,
  `install.ps1:88`). See lead-1 for another README point.
- D2: `tests/cli.rs:40575-40590`: a 120 s limit, kill, and the message
  "receive never entered wait_ci after ..." with receive's output; the
  early-exit check stays. I did not re-run the hang probe (P3, read only).
- D3: the flag is gone with the shell replay (`rg` above).
- Remote: navigator note 2026-12-14 03:44:16: on this fingerprint
  billet-mac 3 of 3 full runs and billet-win are green. Proof of all
  goldens before removal (QD): navigator notes 01:43 and 02:45 (round 48
  remote runs, CI 49189383997 green on three systems at `8a71ff2`).

Mutants (copy of the worktree, one at a time, only the tests of the
point):
- M1 `loop/install.sh`: drop the `blt-loop` version compare:
  `loop_install_checks_the_blt_loop_next_to_blt` fails (caught).
- M2 `loop/install.sh`: drop the `blt` version compare: not caught
  (lead-2).
- M3 `src/loop/archive.rs:814`: do not print the template:
  `loop_archive_uses_the_built_in_summary_template` fails, and
  `loop_prompts` fails at `archive/lifecycle` call 0 and
  `archive/refusals` call 32 (caught).
- M4 `src/loop/config.rs:594`: name `skill.md` in place of `SKILL.md`:
  `loop_install_places_each_skill_where_config_looks` fails with
  "config path ... is not installed" (caught).
- No mutants for documents, workflows and texts (rule); the snapshot
  byte change of the handoff is a test-data change, and M3 covers the
  product side.

Contract notes: the `audit` header names none; the handoff says
"No contract change".

## Not verified

- E7 shape: the template text sits in the `Read:` list with no indent,
  so its `## Full documents` line comes just before `Write:`. This is E7
  as written; an agent reading it is not tested. Confirm by a person's
  read of `tests/snapshots/loop/archive/lifecycle/expected.json` call 0.
- Windows: `loop/install.sh` in Git Bash with `bin/loop.exe`, and the
  `~/.local/bin/blt-loop` "link" there (Git Bash `ln -s` may copy the
  file); release trial on `main`; CI on three systems for this
  fingerprint. These are the person's checks (R8, Done when 5).
- Homebrew relocation of `share/blt/loop/bin/loop` (R6).
- `cargo install --path . --locked` from a dirty checkout with `git`
  metadata (I ran it in a copy without `.git`).
