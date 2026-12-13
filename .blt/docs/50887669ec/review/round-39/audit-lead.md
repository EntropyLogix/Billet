# Audit: B129, round 39 (lead)

## Verdict

accepted

Stage 11 (`receive N --audit-only`) is accepted. Round 38 D1 is done by
its "Done when": the navigator's macOS run of this fingerprint passes
`cargo test --locked`, Windows and Linux are green, and the handoff names
a cause with evidence. The one finding (lead-1, P3) is about that cause;
it is rejected in `decision.md` with its reason.

## Code state

`blt-loop audit B129` prints `Code: matches the handoff (HEAD
118b0b45bffdbb859cbc4279db708564af78497d diff 02b0f3eb0e5f untracked
280686b25d25)`. This is the same fingerprint as the round 38 handoff
(`review/round-38/handoff.md:68`). No code changed in this round.

## Findings

### lead-1 (P3) The handoff's cause of the macOS failures is not proven

- Kind: rare system
- Where: `review/round-39/handoff.md`, Evidence row D1;
  `tests/cli.rs:30364-30470` (`contribute_replays_two_receives_in_order`),
  `tests/cli.rs:28468-28475` (`commit_all`, `owner_push`).
- Problem: the handoff says the two round 38 macOS failures came from
  "transient loose-object loss" on the host. Its evidence only shows that
  the tests read as isolated and that later runs pass. Nothing shows a
  host fault (no disk, file system or system log). Against a host cause:
  both failures were in the same two of 464 tests (the two with 257 owner
  commits after a rename), in two runs in a row, and 2 of the 4 full
  macOS runs with these tests failed (12:59 and 16:46 pass, 23:01 and
  23:07 fail, 03:13 pass). A test-side cause is not ruled out: each
  `git commit` of `commit_all` may start Git's detached auto maintenance
  in `owner`; if the Git on `billet-mac` packs loose objects in that run,
  it races the next `git add`/`git commit`/`git push` of the test (this
  gives "invalid object" and "unable to read"). The Git version of
  `billet-mac` is not in any log of `tmp/remote/`.
- Reproduce: `grep -n "FAILED\|panicked\|error" tmp/remote/billet-mac-20261212-230118.log tmp/remote/billet-mac-20261212-230713.log`
  (both in `loop_contribute_again_replays_two_receives_past_...`);
  `tmp/remote/billet-mac-20261213-031302.log` passes. Not reproduced on
  Linux (Git 2.43.0: a probe of 300 commits in a temp repository left 900
  loose objects and no pack, so no auto maintenance ran there).
- Expected: the handoff names a proven cause, or says the cause is not
  known; if these tests fail again on macOS, the fix makes them not
  depend on Git's background maintenance (or the cause found then).

## Verified claims

- Previous decision D1 (P1) macOS `cargo test --locked` passes: done.
  - `tmp/remote/billet-mac-20261213-031302.log:1`: `host: billet-mac
    code: 118b0b4 + worktree changes command: cargo test --locked`;
    results 13 + 0 + 39 + 464 cli (line 558) + 28 golden (line 593) + 0,
    all `ok`; `tmp/remote/r38-mac3.out`: `exit: 0`.
  - `tmp/remote/billet-mac-20261213-031142.log`: the two `renamed_file`
    tests alone with `--test-threads=1`: `2 passed`, `exit: 0`
    (`tmp/remote/r38-mac-alone.out`).
  - Windows: `tmp/remote/billet-win-20261212-230118.log`: 13 + 0 + 40 +
    75 cli + 20 golden + 0, all `ok`.
  - The logs name only `118b0b4 + worktree changes`, not the fingerprint.
    `tmp/remote-test.sh` sends HEAD and all worktree changes and new
    files; the worktree has the round 38 fingerprint since 22:00 UTC on
    2026-12-12 (both handoffs), and the 03:13 local run is after that, so
    it ran this code.
  - Handoff claim (1): read `tests/cli.rs:14-60`: each test gets its own
    `run-<pid>-<n>` root, made with `create_dir` (no reuse), and `Drop`
    removes only that root. `rg -n "set_var|remove_var" tests src loop`:
    no match. `rg -n "billet-tests"`: only `tests/cli.rs:50` and
    `src/store.rs:1095` (test bases, no removal of the base). Confirmed.
  - Handoff claim (2): `commit_all` and `owner_push` run Git
    synchronously (`tests/cli.rs:28468-28475`, `closer_git` at 9845).
    `owner` is a local clone of `upstream.git` (`tests/cli.rs:28356-28366`),
    not with alternates. Confirmed; see lead-1 for the background Git
    process it does not cover.
  - Handoff claim (3): the error lines are as quoted (`r38-mac.out`,
    `r38-mac2.out`). Confirmed.
- Gates, my runs in `/config/workspace/Billet-b129`:
  - `cargo fmt --check`: exit 0.
  - `cargo clippy --locked -q --all-targets -- -D warnings`: exit 0.
  - `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
  - `cargo test --locked -q`: exit 0 (13 lib + 0 `blt` + 39 `blt-loop` + 485 cli + 31 `loop_golden` + 0 doc-tests, all `ok`).
  - `cargo +1.89 test --locked -q`: exit 0 (13 + 0 + 39 + 485 cli + 31 golden + 0, all `ok`).
  - `tests/cli.rs` with no `blt` on `PATH`: exit 0 (`485 passed; 0 failed`).
  - `git diff --check`: exit 0.
- Mutants: none. This round changes no code and no test, so no contract
  point has new or changed test evidence. The stage 11 points got their
  mutants in rounds 37 and 38 (`review/round-38/audit-lead.md`).
- `Contract notes:` IDs: none are listed in `blt-loop audit B129`, and
  the handoff has `None`. No finding.
- Past the handoff: the CI note of 2026-12-12 15:41:45 (macOS
  `loop_session_does_not_start_a_gone_role_again`) was a change of round
  37 and is done (round 38 summary; the test passes in the 03:13 macOS
  log). No other open navigator note names a change for this stage.

## Not verified

- The cause of the two round 38 macOS failures (lead-1). To confirm:
  `git --version` and `git config --show-origin --get-regexp
  'maintenance|gc'` on `billet-mac`; then the two `renamed_file` tests
  in the full run with `GIT_TRACE2_EVENT` set, or with
  `-c maintenance.auto=false -c gc.auto=0` added to `closer_git`, a few
  times. A host fault would show in the macOS system log for 23:01-23:13
  on 2026-12-12.
- Free disk space on `billet-mac` at 23:01-23:13 (not logged; the
  navigator measured 55 GiB free at 03:37).
