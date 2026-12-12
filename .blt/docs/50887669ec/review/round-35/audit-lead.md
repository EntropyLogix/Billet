# Audit: B129, round 35 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD `7d3311c`, diff `e71effd16e48`,
untracked `d36d3a782bb3`). Read as the diff since the stage 9 commit
`7d3311c` (QB), with the new files `src/loop/sync/contribute.rs`,
`src/loop/sync/contribute/receive_tip.rs` and
`tests/golden/loop/contribute/**`. The handoff (10:20) is older than the
person's E8 choice (note of 2026-12-12 10:29:09, now E8 in the
description and `architecture.md`); I audit against the description as it
is now.

## Findings

### lead-1 (P2) E8 is not made: no `sh.exe` of Git for Windows

- Kind: normal use (Windows)
- Where: `src/loop/sync/contribute.rs:1070-1086` (`gates`);
  `tests/golden/loop/contribute/gates-nosh-windows`
- Problem: when `sh` is not on `PATH` on Windows, `gates` refuses at once
  (`sh is required for the gate: ...`). E8 says: first use the `sh.exe`
  of the Git for Windows install of the `git` on `PATH`
  (`usr\bin\sh.exe` or `bin\sh.exe` under it); refuse only with neither.
  No code looks for that `sh.exe` (`grep -rn 'sh.exe' src/loop`: no
  match). The written case `gates-nosh-windows` puts a copy of `git` alone
  on `PATH` and expects the refusal, so it tests the old 07:15:40 answer.
- Reproduce: by reading `contribute.rs:1070-1086` and the case; on
  Windows with only `C:\Program Files\Git\cmd` on `PATH`, `contribute`
  refuses before the push in place of running the gates.
- Expected: E8: with no `sh` on `PATH` on Windows, the gates run with
  `sh.exe` of the Git for Windows install of the `git` on `PATH`
  (`usr\bin\sh.exe`, else `bin\sh.exe`); with neither, the refusal before
  any push. Written cases (G3) for both: a `git` on `PATH` from a Git for
  Windows folder layout (its `sh.exe` runs the gates), and a `git` with no
  `sh.exe` near it (refusal). Reasons in the handoff.

### lead-2 (P1) golden `contribute/send`, `replay-map`, `pr-fail` fail on Windows

- Kind: rare system (Windows)
- Where: `tests/loop_golden.rs:291` (setup `git` arguments use
  `sand.expand`, native `\`) against `tests/loop_golden.rs:639` (stub
  arguments use `sand.expand_text`, `/` on Windows;
  `tests/loop_golden/sandbox.rs:216-228`)
- Problem: the recipes write `url.${CASE}/work/upstream.git.insteadof`
  with `sand.expand`, so Git gives `C:\...\case/work/upstream.git`, and
  blt-loop passes it on as `--repo C:\...\case/work/upstream` (as 1.5.0
  passes the URL that Git gives). The `gh` stub waits for
  `${CASE}/work/upstream` in the `expand_text` form `C:/.../case/...`, so
  the call is "unexpected". It is a fault of the harness, not of the port.
- Reproduce: log of the navigator's remote run on the handoff fingerprint,
  `tmp/remote/billet-win-20261212-112116.log:210-220` (hex arguments:
  `--repo` = `C:\Users\...\case/work/upstream`). I read the two expand
  calls; I could not run Windows.
- Expected: one `${CASE}` form for the setup and the stub arguments of a
  case (or a recipe form that gives the same bytes), so the three cases
  pass on Windows; no change of the product output.

### lead-3 (P1) golden `contribute/gates-nosh` fails on macOS

- Kind: rare system (macOS)
- Where: `tests/loop_golden.rs` `Step::CopyTool` (copies the `git` binary
  alone into `work/tools`); `tests/golden/loop/contribute/gates-nosh`
- Problem: on macOS a copy of the `git` file out of its install does not
  work (the `git` of the remote Mac gives no repository), so the case
  stops at `the registry .../case/work/fork is not in a git repository`
  in place of the gate result.
- Reproduce: `tmp/remote/billet-mac-20261212-112116.log:563-567`
  (`contribute/gates-nosh [rust] call 0`). Not run by me (no macOS).
- Expected: the case passes on Linux and macOS: a `PATH` with no `sh` that
  still has a working `git` (for example a link or a small native
  wrapper that runs the real `git`, or a folder of links to the real
  tools without `sh`), or `linux_only` with the reason in the handoff.

### lead-4 (P2) a gate that leaves a child process stops `contribute` until the child ends

- Kind: normal use
- Where: `src/loop/sync/contribute.rs:1076` (`Sync::merged`),
  `src/loop/sync.rs:486-495`
- Problem: the gate's stdout and stderr go to a pipe that blt-loop reads
  to its end. A child process that the gate starts in the background keeps
  the pipe open, so blt-loop waits for that child, not for `sh`. 1.5.0
  writes the output to a file (`>"$FORK_TMP/gate.out" 2>&1`) and goes on
  when `sh` ends. A gate that starts a server or daemon that keeps its
  output open makes `contribute` hang.
- Reproduce: probe in a scratch copy (`tmp/`): the case `gate-fail` with
  the gates `` `sleep 20 & echo started` `` and `` `echo stop && false` ``,
  recorded from `v1.5.0` (`BLT_LOOP_GOLDEN=record`, prefix
  `contribute/probe`): the record of four probe cases took 2.3 s. The
  normal run (shell and hand-off) of the same four cases: 24.5 s; without
  this case: 4.6 s. Output bytes are the same.
- Expected: as 1.5.0: blt-loop goes on when the gate's `sh` ends (output
  to a file in the lock folder, or no wait for other holders of the
  pipe), and the last 20 lines are from that output. A test with a gate
  that leaves a background child checks that `contribute` ends before the
  child.

### lead-5 (P2) gate points with no test: CRLF template, `BLT_DIR`, 20 lines

- Kind: normal use
- Where: `src/loop/sync/contribute.rs:108` (`\r` at the line end),
  `:1074` (`env_remove("BLT_DIR")`), `:1094` (`last_lines(&out, 20)`)
- Problem: three mutants live (QA asks a caught mutant for each behavior
  point): M1 no `\r` in the line end set (1.5.0 `sed ...
  [[:space:]]*$` takes `- [ ] \`cmd\`\r`), M2 the gate gets `BLT_DIR`
  (1.5.0 `env -u BLT_DIR`), M3 200 lines in place of 20 (1.5.0 `tail -n
  20`). All contribute CLI tests and goldens pass with each mutant.
- Reproduce: mutants in the scratch copy; for each, `cargo test --locked
  -q --test cli loop_contribute` (27 tests) and `--test loop_golden
  loop_goldens` with the contribute cases: all pass.
- Expected: goldens recorded from `v1.5.0` (or CLI tests for shell and
  hand-off) for a template with CRLF line ends, a gate that prints
  `BLT_DIR` when it is set, and a failed gate with more than 20 lines of
  output, so that M1-M3 fail.

### lead-6 (P2) three recorded cases keep a commit id with no token

- Kind: normal use
- Where: `tests/golden/loop/contribute/gate-fail/expected.json`
  (`Committed: 9733426 Close Mine`), `force/expected.json` (`2230a29`),
  `push-fail/expected.json` (`7b450ad`); `gates-nosh*` use the `temp`
  kind for the `Picked:` and `Committed:` commits
- Problem: Done when 2 and G4: a commit id gets a token that names the
  commit, and an id with no name fails the case. These ids are the commit
  that `contribute` makes in its temporary worktree; no `normalize` rule
  covers them, so they are compared as raw text and the cases pass. The
  `temp` kind is for temporary folders, not commits.
- Reproduce: `grep -rhoE 'Committed: [0-9a-f]{7} ' tests/golden/loop/contribute/*/expected.json`.
- Expected: each commit id in the contribute goldens is a `<commit:...>`
  token from a name the recipe or a ref gives; with no such name the case
  fails (the harness may give a name to the commit of the branch that
  `contribute` makes, for example from a ref left by the run or from the
  parent of a named commit).

### lead-7 (P1) `tests/cli.rs` sync fault test needs `blt` on the test `PATH` (red CI of stage 9)

- Kind: normal use (CI)
- Where: `tests/cli.rs:31148-31155` (`real_tool` reads the `PATH` of the
  test process), used by `loop_sync_refuses_the_failed_step_and_cleans_up`
  (`:31208`, case `blt-update`)
- Problem: the CI runner has no `blt` on `PATH`, so the test panics `no
  blt on test PATH` (CI 48945069730, note of 2026-12-12 07:12:19). It
  passes here only because the rustup proxy puts `~/.cargo/bin`, which
  has a `blt`, on `PATH`.
- Reproduce: in the worktree, with `PATH` without `~/.local/bin` and
  `~/.cargo/bin` and with the toolchain's own `cargo`: `cargo test
  --locked -q --test cli`: 478 passed, 1 failed,
  `tests/cli.rs:31154:28: no blt on test PATH`.
- Expected: the test finds the `blt` of this build (as the rest of
  `tests/cli.rs` does), and the full CLI suite passes with no `blt` on
  `PATH`.

## Verified claims

Gates (run by me in the worktree, exit codes read once):

- `cargo fmt --check`: 0. `cargo clippy --locked -q --all-targets -- -D
  warnings`: 0.
- `cargo test --locked -q`: 0; 13 + 24 + 479 + 26 tests passed.
- `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc
  -- -D warnings`: 0. `cargo +1.89 test --locked -q`: 0, the same counts.
  `git diff --check`: 0.
- These local passes hide lead-7: `tests/cli.rs` needs a `blt` on the
  test `PATH`.

Handoff claims:

- Start after stage 9: `git log -1` in the worktree is `7d3311c Port
  sync of blt-loop to Rust`.
- Recorded goldens from `v1.5.0`: in the scratch copy (the worktree
  files plus tag `v1.5.0`) I ran `BLT_LOOP_GOLDEN=record
  BLT_LOOP_GOLDEN_RECORD_PREFIX=contribute/ cargo test --locked -q --test
  loop_golden loop_goldens`: exit 0, and `diff -r` of
  `tests/golden/loop/contribute` against the worktree is empty. 13 cases
  are `recorded`; `gates-nosh` and `gates-nosh-windows` are `written`,
  with reasons in the handoff (the second tests the old answer: lead-1).
- Hand-off: `loop/bin/loop:11296` takes only `contribute` out of the
  shell list; `src/loop/main.rs:207` routes it to `contribute::run`.
  `receive`, `work`, `session` stay in the shell.
- Usage: `contribute::run` (`contribute.rs:1435-1455`) matches `v1.5.0`
  `fork_contribute` (lines 10219-10232): `--force` anywhere, any other
  `-...` and a second ID refuse, an empty argument is skipped; golden
  `forms` passes.
- Flow: `contribute.rs:346-420` has the order of `v1.5.0` lines
  10233-10260 (checks, sync, load, mark, already upstream, closed,
  worktree, code commits, dependencies, branch, files, gates, push, pull
  request). Push and pull request (`:1115-1260`) match lines
  10181-10217 (lease, branch put back or deleted, `(replaced)`,
  `--repo`, `owner:branch`).
- The named CLI tests exist at the handoff's lines (`28870` ... `31095`)
  and pass in the full run.
- No verbatim path: `contribute.rs` and `receive_tip.rs` have no
  `canonicalize` and no `display()`; paths go through `path_bytes`.
- Contract notes: the role header lists none; the handoff says none.
- Windows and macOS: not run by the dev (handoff says so); the
  navigator's remote runs on the same fingerprint are lead-1 to lead-3.

First-round cases (QA) for the stage 10 code:

- Files: checked by reading and the golden `send` cases: a missing
  template gives `Gates: none` (CLI test `:29370`, part 2); an unreadable
  template gives no gates in both (1.5.0 `sed` fails, the port's
  `fs::read` fails).
- A tool failing in the middle: checked by a probe (lead-4, a gate that
  leaves a child), and the dev's fault tests (`:30672`, `:29370`,
  `:30527`-`:30595`, golden `pr-fail`), which pass.
- Parallel work: not used here, because the live and dead lock cases are
  in `:30900` and `:31095` (pass), and changes on main stop at the
  checks of goldens `stops` and `diverged`.
- The repository: not used here, because `contribute` gives renames and
  history to Git with the 1.5.0 options; the replay through renames is
  `:30359` (pass).
- The system: Windows lead-1, lead-2; macOS lead-3. Case-insensitive file
  systems: not used here, because the only new name test is `secret`,
  which is byte-exact as 1.5.0 `case` patterns.
- Started again or stopped: `:30672`, `:30759`, `:30787` pass.

Mutants (in the scratch copy; each runs `cargo test --locked -q --test
cli loop_contribute` and `--test loop_golden loop_goldens` with the
contribute cases). These are points that the dev's 37 mutants do not
name:

| Mutant | Point | Result |
| --- | --- | --- |
| M1 no `\r` at a gate line end (`contribute.rs:108`) | gate list from a CRLF template | **not caught**: lead-5 |
| M2 the gate gets `BLT_DIR` (`:1074`) | gate environment | **not caught**: lead-5 |
| M3 200 lines of gate output (`:1094`) | gate output in the refusal | **not caught**: lead-5 |
| M4 `.env.*` not a secret (`:93`) | secret check | caught: `loop_contribute_marks_every_secret_pattern_and_the_name_a_file_was_renamed_to` |
| M5 no host before the path for a non-GitHub host (`:52`) | `--repo` | caught: `loop_contribute_names_the_repository_and_the_owner_from_the_remote_urls` |
| M6 no owner from an scp-like origin URL (`:81`) | `--head owner:branch` | caught: `loop_contribute_names_the_repository_and_the_owner_from_the_remote_urls` |

Points without my mutant: the 37 points of the handoff's mutant table
(the dev's mutants; I did not run them again); E8 (not made, lead-1).

## Not verified

- Windows and macOS runs: no such machine here; lead-1 to lead-3 come from
  reading and the navigator's remote logs.
- Stage 9 Windows items still red in CI 48945069730 and the remote run
  (`cannot delete branch b1 used by worktree` in `close/branch-empty`,
  `branch-gates`, `conflict`, `archive/lifecycle`; `archive/lifecycle`
  and `archive/refusals` template path `<base>/templates` against
  `<home>/loop/templates`; `close/main-worktree-trailing-slash` gives
  status 0 in place of the refusal): from the note of 2026-12-12 07:12:19
  and `tmp/remote/billet-win-20261212-112116.log:166-209`. Not reproduced
  by me (no Windows). They are changes of this decision (note of
  2026-12-11 05:08:03).
- The close gates (stage 6) may wait for a background child too (lead-4);
  I did not read them in this round.
