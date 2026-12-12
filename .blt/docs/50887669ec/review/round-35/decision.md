# Decision: B129, round 35

## Verdict

changes needed

## Changes

Stage 10 (contribute) is not accepted yet. This round stays in stage 10
(Q3): fix D1-D8 on the same uncommitted stage 10 work in
`/config/workspace/Billet-b129`; do not start stage 11. D7 and D8 are the
red CI and remote runs of earlier stages (note of 2026-12-11 05:08:03:
a red OS is a change of the next lead decision). No push, no CI run and
no install from the branch.

### D1 (P2) E8: run the gates with the `sh.exe` of Git for Windows

- Change: lead-1. In `gates`, when `sh` is not on `PATH` on Windows, find
  the Git for Windows install of the `git` on `PATH` and run each gate
  with its `usr\bin\sh.exe`, else `bin\sh.exe`, with `-c` as now. Only
  with neither, refuse before any push with the present `blt-loop:` line
  that names the gate and its `Next:`. Paths in the plain form of
  `src/loop/paths.rs`.
- Where: `src/loop/sync/contribute.rs:1070-1086`;
  `tests/golden/loop/contribute/gates-nosh-windows` and a new written
  case; handoff.
- Done when: two `windows_only` written cases (G3): (a) `PATH` has a `git`
  in a Git for Windows folder layout with `usr\bin\sh.exe` (or `bin\sh.exe`)
  and no `sh` on `PATH`: the gates run and pass, the push and the pull
  request follow; (b) a `git` with no `sh.exe` near it: the refusal, nothing
  pushed. A mutant that skips the `sh.exe` lookup fails (a). Each case has
  its reason in the handoff.

### D2 (P1) Windows: contribute goldens with `--repo`

- Change: lead-2. Give the setup arguments and the stub arguments of a
  case the same `${CASE}` form, so the URL that Git gives back is the one
  the `gh` stub waits for. No change of blt-loop output.
- Where: `tests/loop_golden.rs` (`run_steps` `:291`, `run_case` `:639`),
  `tests/loop_golden/sandbox.rs`, the contribute recipes if needed.
- Done when: by reading, `${CASE}` in a setup `git` argument and in a stub
  argument expand to the same bytes on Windows; `contribute/send`,
  `replay-map` and `pr-fail` keep passing on Linux.

### D3 (P1) macOS: `contribute/gates-nosh`

- Change: lead-3. Make the "no `sh` on `PATH`" case use a `git` that works
  on macOS (for example a link to the real `git` or a native wrapper built
  by `cargo test`, not a copy of the file), or mark it `linux_only` with
  the reason in the handoff.
- Where: `tests/loop_golden.rs` (`Step::CopyTool`),
  `tests/golden/loop/contribute/gates-nosh/recipe.json`.
- Done when: the case passes on Linux; the handoff says how it runs on
  macOS (the navigator's remote run checks it).

### D4 (P2) a gate's background child does not hold `contribute`

- Change: lead-4. As 1.5.0, `contribute` goes on when the gate's `sh`
  ends: the gate output goes to a file in the lock folder (as
  `$FORK_TMP/gate.out`), not to a pipe that blt-loop reads to its end; the
  refusal shows its last 20 lines as now.
- Where: `src/loop/sync/contribute.rs:1070-1080`.
- Done when: a test (golden recorded from `v1.5.0`, or a CLI test for shell
  and hand-off) has a gate that starts a background child that lives
  longer than the run (for example `sleep 30 &`) and checks that
  `contribute` ends long before the child, with the same output as 1.5.0;
  the old pipe code fails it.

### D5 (P2) tests for the gate points

- Change: lead-5. Add tests that catch M1-M3: a template with CRLF line
  ends (gates found), a gate that prints `BLT_DIR` when blt-loop runs with
  `BLT_DIR` set (empty, as `env -u BLT_DIR`), a failed gate with more than
  20 lines of output (only the last 20 shown).
- Where: `tests/golden/loop/contribute/**` (recorded from `v1.5.0`) or
  `tests/cli.rs` (shell and hand-off).
- Done when: M1 (no `\r` in the line end set, `contribute.rs:108`), M2 (no
  `env_remove("BLT_DIR")`, `:1074`) and M3 (`last_lines(&out, 200)`,
  `:1094`) each fail a test; the handoff lists them.

### D6 (P2) commit tokens in the contribute goldens

- Change: lead-6. Every commit id in `tests/golden/loop/contribute/*/expected.json`
  is a `<commit:...>` token that names the commit (Done when 2, G4); the
  commit that `contribute` makes in its temporary worktree gets a name
  (for example from a ref the run leaves, or a name the harness gives to
  that commit), and a case with an unnamed commit id fails. No `temp` kind
  for commits (`gates-nosh*`).
- Where: the `normalize` rules of the contribute recipes; the harness if
  it needs a new way to name such a commit; re-record from `v1.5.0`.
- Done when: `grep -rhoE '(Picked|Committed): [0-9a-f]{7,40} '
  tests/golden/loop/contribute/*/expected.json` gives nothing and no
  `<temp:...>` stands for a commit; changing one such id in an
  `expected.json` to another commit of the case fails the case.

### D7 (P1) CI: `loop_sync_refuses_the_failed_step_and_cleans_up`

- Change: lead-7. `real_tool` (or this test) uses the `blt` of this build,
  not one found on the `PATH` of the test process.
- Where: `tests/cli.rs:31148-31155`, `:31208`.
- Done when: with `PATH` without any installed `blt` (no `~/.local/bin`,
  no `~/.cargo/bin`, the toolchain's own `cargo`), `cargo test --locked -q
  --test cli` passes; the handoff gives the command and result.

### D8 (P1) Windows: earlier stage goldens

- Change: the Windows failures of CI 48945069730 (note of 2026-12-12
  07:12:19) and of the remote run
  `tmp/remote/billet-win-20261212-112116.log`: (a) close and archive
  [rust]: `cannot delete branch b1 used by worktree at .../case/code`:
  the code worktree is still known to Git when `git branch -d` runs
  (1.5.0 runs `git worktree remove` first, `v1.5.0:loop/bin/loop`
  2963-2967) (`close/branch-empty`, `branch-gates`, `conflict`,
  `archive/lifecycle`);
  (b) `archive/lifecycle`, `archive/refusals` [rust]: the template line is
  `<base>/templates/summary.md` in place of `<home>/loop/templates/summary.md`;
  (c) `close/main-worktree-trailing-slash` [rust]: status 0 and a closer
  role in place of the 1.5.0 refusal "the registry ... is not in the
  repository of the main checkout <case>/work/".
- Where: `src/loop/close.rs`, `src/loop/close/git.rs`,
  `src/loop/archive.rs`, or the harness where the cause is there.
- Done when: the cause of each is named in the handoff, with the code or
  test read; the fix keeps the Linux goldens passing; for (c) a unit or
  CLI test of the path compare with a trailing separator that runs on
  every OS. The Windows proof is the navigator's next remote or CI run.

## Rejected points

| Point | Reason |
| --- | --- |
| Windows and macOS runs in this round | No push and no CI in a dev round (note of 2026-12-11 05:08:03); the navigator's remote runs check D1-D3 and D8. |
| The gate refusal text with no `sh` (07:15:40 answer) | Replaced by the person's 10:29:09 choice (E8); D1 keeps the refusal only with no `sh.exe`. |

## Decided by the person

None in this round. E8 is the person's choice of 2026-12-12 10:29:09,
already in the description; no contract point changed by this decision,
and no contract or scope point is open.

## Sources

- `blt show B129` (Change, Done when 2, 4, 5, 6, 10, Q3, QA, QB, E8;
  notes of 2026-12-11 05:08:03, 2026-12-12 07:12:19, 10:29:09, 10:32:27);
  `architecture.md` (G3, G4, G5, E8, stage 10).
- `review/round-34/decision.md`; `review/round-35/handoff.md`;
  `review/round-35/audit-lead.md`, the only report of this round.
- `git show v1.5.0:loop/bin/loop`, lines 10157-10261.
- `tmp/remote/billet-mac-20261212-112116.log`,
  `tmp/remote/billet-win-20261212-112116.log`.
