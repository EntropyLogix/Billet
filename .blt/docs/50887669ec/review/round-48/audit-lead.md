# Audit: B129, round 48 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B129`: `Code: matches the handoff (HEAD b7a5f2f2414aa23754dac777f376d973cc0dcc81 diff 99ac3dfee77d untracked 101424f11d48)`.
I read the diff in `/config/workspace/Billet-b129` against `b7a5f2f` (the
stage 13 commit; QB), with the untracked files. Probes ran in a copy in
`tmp/lead48/copy` with its own target directory.

## Findings

None.

## Verified claims

- D1 (`session/launch-prompts` on macOS):
  - `tests/golden/loop/session/launch-prompts/recipe.json:4` has
    `"skip_shell_macos": true`; `"ported": true` stays (line 3).
  - `tests/loop_golden.rs:1036-1053` (`modes`): the flag only drops
    `Mode::Shell` on macOS; `Mode::Handoff` is still added for a ported
    case on unix. So the Rust hand-off runs on macOS.
  - Navigator note 2026-12-14 00:43:09 (fingerprint = handoff): billet-mac
    3 of 3 full runs green. I read the logs
    `tmp/remote/billet-mac-20261214-{002841,005257,011807}.log`: each has
    `467 passed` (cli) and `30 passed` (loop_golden), 0 failed, and
    `loop_receive_signal_during_take_cleans_up ... ok`.
    `billet-win-20261214-002841.log`: cli 75, golden 22, 0 failed.
  - Linux shell replay of the case passes in `cargo test --locked` (my
    run), so `expected.json` still has the 1.5.0 bytes.
- D2 (`mkdir` text in two `-e1` cases):
  - `git status`: only the two `recipe.json` files changed (one line each,
    `wrap_tool` `mkdir` in `${BIN}`); both `expected.json` are not
    changed against `b7a5f2f`. No hand edit of a recorded output (G2).
  - Wrapper: `tests/loop_golden/stub.rs:298-322`. Only for `mkdir -p PATH`
    where PATH is a file and the exit code is not 0, it hides the host
    stderr and writes the GNU text; exit code and stdout come from the
    host tool. `recipe.rs:372` and `loop_golden.rs:294` allow `mkdir` only
    as a wrapped tool.
  - Probe (forced failure): a `mkdir` shim first on `PATH` that prints
    `mkdir: Already exists` and exits 1 for `mkdir -p` on a file, and logs
    each hit. `cargo test --locked --test loop_golden loop_goldens --
    --exact`: passed (273 s). The shim was hit 8 times: `c00000000005`,
    `c00000000007`, `c00000000016` `/questions`, and `c00000000008`,
    `13`, `17`, `18`, `19` `/sessions`, as the handoff says.
  - Negative control: the same run with the two `wrap_tool` lines removed
    fails: `session/one-e1 [shell] call 0` and
    `session/start-status-e1 [shell] call 1`, `"stderr": "mkdir: Already
    exists\n"` (the CI 49156963327 fault). So the wrapper is what makes
    the cases pass.
  - `grep -rl "cannot create directory|File exists|Already exists"
    tests/golden/loop`: only these two cases hold a `mkdir` text; both are
    `linux_only`.
- D3 (`loop_receive_signal_during_take_cleans_up`):
  - `tests/cli.rs:40631-40662`: stdout and stderr go to files; each pass
    calls `try_wait` first and panics with the status, stdout and stderr
    if receive ended; then it waits for `signal-ready`. No fixed time
    limit. The end checks stay: exit 143 (`:40662`), no lock, no work dir,
    one worktree.
  - Probe (forced failure): in the copy, the test's `gh` shim fails every
    `pr checkout` call. The test failed in 0.37 s at `tests/cli.rs:40652`:
    `receive exited before wait_ci: exit status: 2` with receive's stderr
    (`Next: update gh, then run ... receive 7 again`). Without the probe
    the test passes (my gate runs, the Mac logs above).
- Gates (my runs, on the handoff fingerprint):
  - `cargo fmt --check`, `git diff --check`: pass.
  - `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass.
  - `cargo clippy --locked --quiet --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: pass.
  - `cargo test --locked --quiet`: 13 + 45 + 488 + 33 = 579 passed, exit 0.
  - `cargo +1.89 test --locked --quiet`: 579 passed, exit 0.
  - `cargo test --locked --quiet --test cli` with
    `PATH=/config/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin`
    (no `blt`): 488 passed, exit 0.
- Contract notes: the header names no `Contract notes:` IDs; the handoff
  says "No contract change". Nothing missing.
- Mutants: none in product code. This round changes only test code and
  two recipes; D2 and D3 are checked by the probes above (a forced
  `mkdir` text, a negative control, a forced `gh` failure). Stage 13a
  product points had mutants in round 47 (`review/round-47/audit-lead.md`).
- Scope: no file under `src/`, `loop/` or a prompt text is changed in this
  round's work (the diff is `tests/**` only); no stage 14 work.

## Not verified

- Ubuntu CI with the CI `mkdir`: can run only on the next stage commit
  (navigator note 2026-12-14 00:43:09: no push before accept). My local
  shim gives the same text as CI 49156963327; the navigator confirms on
  the stage 13a commit.
- The Mac logs are from the navigator's runs; I did not run on macOS. Their
  header says `code: b7a5f2f + worktree changes`; the match with this
  fingerprint is the navigator's claim.
