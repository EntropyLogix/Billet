# Decision: B129, round 46

## Verdict

changes needed

## Changes

Stage 13 (`work`, `session`) is accepted with no open findings. Round 45
D1 is done: `session/git-failure-after-start` skips only its shell replay
on macOS (`recipe.json:4`, `skip_shell_macos`, the G4 listed set) and
keeps the Rust hand-off there (`tests/loop_golden.rs:1028-1044`); the
Linux bytes did not change. Goldens on billet-mac are green 3 of 3 on this
fingerprint (`tmp/remote/billet-mac-20261213-195236.log`, `-201445.log`,
`-203313.log`); the one red cli run (`-194809.log`) is only the B160 flake
`loop_closer_conflict_handles_two_stops_in_one_rebase`, red on `main`
too. Windows is green (`billet-win-20261213-194809.log`). All local gates
pass (my runs: fmt, Clippy, Windows Clippy, `git diff --check`,
`cargo test --locked` 577, `cargo +1.89 test --locked` 577,
`tests/cli.rs` with no `blt` 488). Proof: `audit-lead.md` and report 2,
"Verified claims".

The verdict starts stage 13a under Q3; it asks for no more stage 13
changes. First the stage 13 work is committed on
`b129-port-blt-loop-to-rust`. Do not start stage 13a before that commit.
No push, no CI run and no install from the branch.

### D1 (P2) Stage 13a: Prompts

- Change: no new port. Record from `v1.5.0` every path that prints a
  role, skill or template text (architecture stage 13a, Done when 11):
  each command and internal form that prints one, in `checkout` and
  `worktree` mode, first and later round, with and without `--extra
  [N]`, each `invoke` state, each agent of a profile, and each branch
  that picks, joins or fills these texts. In `v1.5.0` these texts come
  from `render` of `roles/*.md` and `templates/*.md`, the loop part of
  `README.md`, `SKILL.md` paths and `roles/receive-audit.md` (lines 436,
  458-459, 836, 992, 1408, 1472, 2175, 3436, 3874, 6649, 7504-7513, 8037,
  8077). Add a test that fails when a file of `loop/roles/*.md`,
  `loop/templates/*.md`, `loop/SKILL.md`, the loop part of
  `loop/README.md`, or a `{{NAME}}` in them, is in no recorded case. No
  E1-E6 difference in these texts; E7 waits for stage 14. No product
  change, unless a recorded case shows that the Rust bytes differ; then
  fix the Rust code and name the case in the handoff.
- Where: `tests/golden/loop/**` (new prompt cases),
  `tests/loop_golden.rs` and `tests/loop_golden/*` (the coverage test);
  `src/loop/` only for a byte difference a case finds.
- Done when:
  - Every path above has a case recorded from `v1.5.0`, and it passes
    against the shell and the hand-off on Linux and against the Rust
    binary on Windows. Each path with no case has its reason in the
    handoff.
  - The coverage test passes, and it fails (mutant) when one role file,
    one template file, `SKILL.md`, the loop part of `README.md`, or one
    `{{NAME}}` is in no recorded case; the handoff lists each mutant and
    the test that catches it.
  - The README gates (`cargo fmt --check`,
    `cargo clippy --locked --all-targets -- -D warnings`,
    `cargo test --locked`), `cargo +1.89 test --locked`, Windows Clippy
    (`cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`),
    and `tests/cli.rs` with no `blt` on `PATH` pass. No push, no CI run
    and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Report 2 and the lead report have no findings. |

## Decided by the person

- No question in this round: both reports were done when the lead
  decided. Stage 13 is accepted and stage 13a follows by Q3.
- No contract point changed.

## Sources

- `blt show B129` (Done when 2, 3, 4, 10, 11, Q3, QA, QB; notes
  `2026-12-13 08:02:28`, `18:48:09`, `19:45:26`); `blt show B160`;
  `architecture.md` (G4, G5, E7, `## Steps` stages 13, 13a, 14).
- `review/round-45/decision.md`; `review/round-46/handoff.md`; reports
  `review/round-46/audit-lead.md` and `review/round-46/audit-2.md`.
- `tmp/remote/billet-mac-20261213-{194809,195236,201445,203313}.log`,
  `billet-mac-20261213-182119.log`; `billet-win-20261213-194809.log`.
- `git show v1.5.0:loop/bin/loop` (lines named in D1).
- My runs: all gates, `cargo +1.89 test --locked`, Windows Clippy,
  `tests/cli.rs` with no `blt` on `PATH`.
