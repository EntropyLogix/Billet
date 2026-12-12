# Decision: B129, round 36

## Verdict

changes needed

## Changes

Stage 10 (contribute) is accepted with no open findings. D1-D8 of round 35
are done (see `audit-lead.md`, "Verified claims"), and the navigator's
remote runs on macOS (`tmp/remote/billet-mac-20261212-124815.log`) and
Windows (`tmp/remote/billet-win-20261212-124815.log`) are green on the
handoff fingerprint. The verdict starts stage 11 under Q3; it asks for no
more stage 10 changes. First the stage 10 work is committed on
`b129-port-blt-loop-to-rust`. Do not start stage 11 before that commit.
No push, no CI run and no install from the branch.

### D1 (P2) Stage 11: Receive, audit only

- Change: record the stage 11 goldens from `v1.5.0` before porting, then
  port `receive N --audit-only` (architecture stage 11; `v1.5.0` lines
  4386-6790 and the `--audit-only` flow of `role_receive` and
  `receive_cleanup` in lines 7200-7415: usage checks for `--audit-only`,
  environment and Git config setup, preflight, reading the PR, local state,
  exact-head checkout, `.blt` tree and worktree checks, contract read and
  confirmation, candidate rebase and renumber reuse/reapply, merge settings
  and `ci.yml` workflow id checks, audit recall and store, audit profile
  and agent runs with their time limit, report writing and pruning,
  findings extraction, `.github/workflows/` refusal, and `Verdict:` /
  `Next:` output). Turn on the hand-off in `loop/bin/loop` for
  `receive N --audit-only` only; `receive N`, `receive N --no-audit`,
  `work`, `session` and the later stages stay in the shell, and shell
  `receive N` still reads the reports, audit cache and local state that
  Rust `receive N --audit-only` writes. `receive` runs only `git`, `gh`,
  `blt` and the configured audit agents (`claude`, `codex`, `agy`) from
  `PATH` (no `jq`, `awk`, `sed`, `timeout`, `gtimeout`, `mktemp`, `date`,
  `sh`). Timeouts and process-group cleanup run in Rust (E5). No new
  behavior.
- Where: `src/loop/` (a new module for receive, reusing `config.rs`,
  `issue.rs`, `session_state.rs`, `sync.rs` and `paths.rs` where they fit),
  `loop/bin/loop` (hand-off for `receive ... --audit-only` only),
  `tests/golden/loop/receive/**` (or `tests/golden/loop/receive-audit/**`),
  `tests/loop_golden.rs`, and `tests/cli.rs` if needed (G7).
- Done when:
  - Recorded goldens from `v1.5.0` with a local upstream/fork repository
    and stubbed `gh` and agents (G6) cover: usage refusals of
    `--audit-only`; preflight, checkout, session and lock refusals; PR
    read, draft, merge-settings, `ci.yml` workflow-id and live-head
    refusals; `.blt` tree and contract checks (bad contract, changed
    contract, missing or bad issue); candidate rebase and renumber;
    `.github/workflows/` change (`Audit verdict:` and refusal); audit
    profile and agent runs (extra auditors and lead, accepted, changes
    needed, bad lead verdict, missing findings, agent failure or timeout);
    cached audit recall and store; and written reports. Commit tokens name
    the commits of every repository of the case (Done when 2, G4). Each
    written case, and each refusal with no case, has its reason in the
    handoff.
  - Golden or CLI tests show the result when `git`, `gh`, `blt` or an agent
    fails or times out in the middle, when the run is stopped by a signal,
    and when a lock is held or left, with cleanup of the temporary worktree
    and lock: as in 1.5.0.
  - A test or the handoff shows that the port uses only the Git options of
    1.5.0, and Git's and `gh`'s error lines are shown or hidden as in 1.5.0.
  - No path that `receive` gives to Git, `gh`, agents or prints is in
    Windows verbatim form (use `src/loop/paths.rs`).
  - All goldens pass against the shell and the hand-off; all CLI tests pass
    with the hand-off on (any test that shimmed a system tool Rust no
    longer runs follows G7 and is listed in the handoff). Each behavior
    point of the stage has a mutant that its tests catch; the handoff lists
    mutant and test.
  - The README gates (`cargo fmt --check`,
    `cargo clippy --locked --all-targets -- -D warnings`,
    `cargo test --locked`), `cargo +1.89 test --locked`, Windows Clippy
    (`cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`),
    and `tests/cli.rs` with no `blt` on `PATH` pass. No push, no CI run and
    no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| Windows-only mutants (`D1` on `gates-git-sh-windows`, `D8(a)` on `worktree_matches`) not run locally | No Windows machine here; Linux unit-test mutants on `git_for_windows_sh` and `preserve_trailing_sep` failed as expected, Windows Clippy passed, and the navigator's remote `billet-win` run passed on the handoff fingerprint. |
| Handoff D5 summary wrote `.blt/` guard in place of `BLT_DIR` | Text slip in the handoff only; `loop_contribute_gate_crlf_blt_dir_and_tail_limit` tests `BLT_DIR` unset and caught mutant `D5-keep-blt-dir`. |
| Close gates (stage 6) background child wait (noted in round 35) | Outside stage 10 and round-35 D1-D8; stays for the final audit or a later round if needed. |

## Decided by the person

None in this round. No contract point changed, and no point of contract or
scope is open. Stage 11 starts only after the commit of stage 10 (Q3).

## Sources

- `blt show B129` (Change, Done when 2, 4, 6, 10, Q3, QA, QB, E5, E8;
  notes of `2026-12-11 05:08:03`, `2026-12-12 10:29:09`, `11:59:19`);
  `architecture.md` (G1-G7, E1-E8, `## Steps` stages 10-11).
- `review/round-35/decision.md`; `review/round-36/handoff.md`;
  `review/round-36/audit-lead.md`, the only report of this round.
- `git show v1.5.0:loop/bin/loop`, lines 4386-6790, 7200-7415, 10150-10265.
- `tmp/remote/billet-mac-20261212-124815.log`,
  `tmp/remote/billet-win-20261212-124815.log`.
