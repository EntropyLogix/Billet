# Audit: B129, round 51 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B129`: `Code: matches the handoff` (HEAD `1e42e05`, diff and
untracked empty). `git status --short --branch` in the worktree: no changes.
Base `67a8f6b` (`git merge-base main HEAD`), `main` `ef5ba72`. Final audit
of the whole branch against `main` (QB): `git diff main...HEAD`, 17 commits
(harness, stages 1-13, 13a, 14).

## Findings

None.

## Verified claims

Gates (my runs on the handoff fingerprint):
- `cargo fmt --all -- --check`, `git diff --check main...HEAD`: pass.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass; same
  with `--target x86_64-pc-windows-msvc`: pass.
- `cargo test --locked --quiet`: 13 + 45 + 489 (1 ignored) + 22 = 569 pass.
  `cargo +1.89 test --locked --quiet`: the same 569 pass.
- `cargo package --locked --quiet`: pass. `sh packaging/check-release.sh
  1.5.0`: pass.
- `cargo install --path . --locked --root <temp>`: installs `blt` and
  `blt-loop`; `blt 1.5.0`; `blt-loop` with no arguments prints the usage.
  Temp folder removed.

Contract points:
- Change, texts unchanged: `git diff --exit-code main...HEAD -- loop/SKILL.md
  loop/roles loop/templates loop/agents` is empty. `Cargo.toml` adds only
  `[[bin]] blt-loop`, `default-run`, the `include` of the built-in texts and
  the `serde_json` feature `raw_value` (no new crate, A3).
- Change, programs run: `rg 'Command::new\('` in `src/loop` finds only
  `git`, `gh`, `blt`, agent programs, the gate `sh` of `contribute`
  (`src/loop/sync/contribute.rs:1083-1089`, E8), `taskkill` (Windows, A3),
  and `sh` in one unit test (`src/loop/receive/exec.rs:770`). No `jq`,
  `awk`, `sed`, `setsid`, `perl`, `date`.
- Change, 1.5.0 output: probe (temp dir) with `git show v1.5.0:loop/bin/loop`
  against `target/debug/blt-loop` for 34 argument forms (no arguments,
  `--version`, `-h`, `help`, unknown command, the old names `designer`,
  `architect`, `navigator`, `nav`, and the usage refusals of each command):
  same stdout, stderr and exit code, except the E6 warning line (the
  extracted script has no `VERSION`), the program path in `Next:` (A4) and
  `flow` (E2: the extracted script has no README). Second probe on a real
  registry (`blt init`, one open issue; a 1.5.0 skill folder from the tag
  against the Rust binary in a copy): `status B1`, `dev B1`, `status B1`,
  `fingerprint`, `report B1`, `arch B1`, `flow` give the same bytes after
  the path; the file lists and the issue file are the same after
  timestamps and claim ids.
- Done when 1: `Cargo.toml:32-34` and the install above.
- Done when 2 and 4: historical (stage rounds 01-48). At `1e42e05`
  `git ls-tree` has no `tests/loop_golden*` or `tests/golden/`; QD.
- Done when 3, P5 start check: mutant in a copy (fresh target dir):
  `if false && sup && !...session_open_role_allowed(...)` in
  `src/loop/status.rs:822`; `loop_next_step_omits_refused_optional_roles`
  fails at `tests/cli.rs:14147`. So the CLI tests now run the built binary
  (`tests/cli.rs:7625`, `env!("CARGO_BIN_EXE_blt-loop")`) and catch it.
- Done when 5: `rg 'BLT_LOOP_RUST|BLT_LOOP_GOLDEN|v1\.5\.0' src tests loop
  .github` finds nothing; no `loop/bin/loop` in `git ls-tree HEAD`.
  `gh run view 49189383997`: success on ubuntu, macOS and Windows,
  headSha `8a71ff2` (goldens before removal). `gh run view 49215643774`:
  success on ubuntu, macOS and Windows, headSha `1e42e05` (the handoff's
  "Not verified" CI is now verified).
- Done when 6: the Windows job of both runs above passes; Windows Clippy
  passes here.
- Done when 7: read `git diff main...HEAD -- loop/install.sh install.sh
  install.ps1 .github`: `release.yml` copies `blt-loop` to
  `loop/bin/loop` and `blt-loop.exe` to `loop/bin/loop.exe` after the CR
  check, with `loop/VERSION`; the `jq` install step is gone;
  `loop/install.sh` needs `blt` and `git`, takes `bin/loop.exe` or
  `bin/loop`, in a clone the `blt-loop` next to `blt` with the version
  check; `install.ps1:88` has the line of Q2. Test
  `loop_install_checks_the_blt_loop_next_to_blt` (`tests/cli.rs:25201`):
  read; it refuses with no sibling, a wrong `blt-loop` and a wrong `blt`.
- Done when 9: `rg -n 'jq|Git Bash|POSIX shell'` on the seven files: no
  `jq`; Git Bash and POSIX shell only for `loop/install.sh`
  (`loop/README.md:676,683,687`, `README.md:49,136`, `install.ps1:88`).
- Done when 10: gates above.
- Done when 11: `tests/loop_prompts.rs` 22 pass; E7 at
  `src/loop/archive.rs:814` prints the built-in template where 1.5.0
  printed `$SKILL_DIR/templates/summary.md (template)`
  (`v1.5.0:loop/bin/loop:3874-3895`). Text point; no mutant.
- AGENTS.md: `rg '^\s*//' src/loop` finds no comments; no `TODO`, `FIXME`,
  `dbg!`.
- Navigator note 2026-12-14 04:55:50, close gates and a background child
  (round 36 rejected point 3): blt-loop `close` runs no gate command.
  `rg 'Command|process::'` in `src/loop/close.rs` and `src/loop/close/`
  finds only `git` (`close/git.rs`); `--gates-passed` only saves the
  closer's result (`close/gates.rs:125`). 1.5.0 is the same:
  `sh -c` in `v1.5.0:loop/bin/loop` is only at lines 381 (render), 1888
  (walk), 3376 (find) and 10170 (the `contribute` gate). The closer agent
  runs the gates, not blt-loop. Nothing to wait for; no finding.

Mutants: one (P5 start check, above), caught. No other mutants: this round
changes no code or tests, and each behavior point had mutants in its stage
round (QA); points of text, documents and configuration need none.

First-round cases: not used here, because this is a later round of a
final audit with no code change; each stage round checked them (QA).

## Not verified

- Release trial on `main`, Git Bash install from the Windows archive and
  Homebrew install (R6, R8): the person's checks after integration.
- Stopping a live process tree on native Windows (E5): no Windows here;
  only the Windows CI job and earlier `billet-win` runs.
- First mutant attempt in a copy reused the copied `target/` and did not
  rebuild (dep-info names the worktree paths); the rerun with a fresh
  target dir is the result above.
