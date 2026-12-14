# Audit: B129, round 50 (lead)

## Verdict

accepted

D1 and D2 of the round 49 decision are done. All gates pass in my runs.
No findings.

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD 8a71ff268fb0
diff eee153e0a8ed untracked 85042c547745)`. Against round 49 only the
`diff` part changed (`f8352d192b42` to `eee153e0a8ed`); the untracked part
is the same. I read `git diff HEAD -- README.md` and the new part of
`tests/cli.rs:25199-25252`. `git status --short` gives 468 paths before
and after my work. My scratch work was in temporary directories outside
the repository (a copy of the worktree for the mutant, gate logs); I
deleted them.

## Findings

None.

## Verified claims

- D1 (Done when 1 and 9), by reading and commands:
  - `README.md:58-59`: "With Cargo, on any platform: it installs `blt`
    and `blt-loop`. To install the agent skill, run `loop/install.sh`."
    `README.md:139-149`: each of the three Cargo forms (crates.io,
    `--git --tag`, `--path .`) installs both programs; the skill comes
    from `loop/install.sh`, which needs both programs at the checkout's
    version, else `cargo install --path . --locked`. This matches
    `loop/install.sh:166-188` (read).
  - The sentence "The `v1.5.0` tag has only `blt`" is gone.
    `grep -n 'v1\.5\.0' README.md` finds only line 143, the line that
    `packaging/check-release.sh:29` checks. `sh packaging/check-release.sh
    1.5.0`: `release check: 1.5.0`, exit 0.
  - `grep -n jq` in `README.md`, `loop/README.md`, `CONTRIBUTING.md`,
    `TESTING.md`, `install.sh`, `loop/install.sh`, `install.ps1`: no hits
    (exit 1). Git Bash and POSIX shell are named only for running
    `loop/install.sh` (`README.md:49,136`, `loop/README.md:675-687`).
  - Temporary `cargo install --path . --locked --root R`: `R/bin` has
    `blt` and `blt-loop`; `blt 1.5.0`, and with `BLT_LOOP_INTERNAL=1`,
    `blt-loop 1.5.0`. `cargo package --locked --allow-dirty`: exit 0.
- D2 (Done when 7, A7), by reading and a mutant:
  - `tests/cli.rs:25243-25251`: a `blt-loop` symlink to the real binary
    next to a `blt` script that prints `blt 999.0.0`; `refuse` asserts
    exit 1 (line 25229), the text `is missing or has another version`
    and `cargo install --path . --locked`, and no Codex skill folder.
    The two earlier cases (no `blt-loop`; `blt-loop 999.0.0`) stay.
  - Mutant (in a copy of the worktree): delete the line
    `&& [ "$blt_version" = "blt $version" ] \` of `loop/install.sh:180`.
    `cargo test --locked -q --test cli loop_install_checks_the_blt_loop_next_to_blt -- --exact`:
    exit 101, panic at `tests/cli.rs:25229`, left `Some(0)`, right
    `Some(1)`; the output shows the skill was installed. Caught.
- Gates (my runs on the worktree, default `TMPDIR`):
  `cargo fmt --all -- --check` 0; `git diff --check` 0;
  `cargo clippy --locked --all-targets -- -D warnings` 0; the same with
  `--target x86_64-pc-windows-msvc` 0; `cargo test --locked` 0 (569
  passed, 1 ignored); `cargo +1.89 test --locked` 0 (569 passed, 1
  ignored). Same counts as the handoff.
- Handoff claims "Done when 2-6, QD", "7 and 8", "11, E7": no code of
  those points changed in this round (only `README.md` and one test).
  Their proof is round 49 (`round-49/audit-lead.md`, report 2,
  navigator note 2026-12-14 03:44:16); the full suite passes again here,
  with the 22 prompt snapshot tests, the skill path test and the version
  warning tests.
- Navigator note 2026-12-14 04:48:09: billet-mac 3 of 3 and billet-win
  green on this fingerprint (I did not run them; a navigator claim).
- Contract notes: the handoff says "No contract change"; the header names
  no `Contract notes:` IDs. Nothing missing.
- First-round cases and mutants for other points: this is a later round
  of stage 14 with a text change and one test; the mutant above covers the
  only behavior point with a new test. Text points need no mutant.

## Not verified

- Native macOS and Windows runs on this fingerprint by me (navigator
  claim only), CI on three systems, release trial on `main`, Git Bash
  archive install on Windows, Homebrew install. These are the person's
  checks after the commit (round 49 decision, answer 4).
