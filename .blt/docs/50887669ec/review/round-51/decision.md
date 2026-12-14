# Decision: B129, round 51

## Verdict

accepted

## Changes

None. The final audit of the whole branch against `main` (QB) has no
findings: report lead (accepted) and report 2 (no findings).

Proof (`audit-lead.md` and `audit-2.md`, "Verified claims"):
- All gates pass on `1e42e05` in both reports: fmt, `git diff --check`,
  Clippy, `cargo test --locked` 569, `cargo +1.89 test --locked` 569,
  `cargo package`, `check-release.sh 1.5.0`, temporary `cargo install`
  (both programs, 1.5.0). Windows Clippy: my run.
- CI `49215643774` on `1e42e05` and CI `49189383997` on `8a71ff2` (goldens
  before removal): green on ubuntu, macOS and Windows (`gh run view`, my
  run). This closes the CI item that the handoff and report 2 list as not
  verified.
- Probes against `v1.5.0:loop/bin/loop`: same bytes and exit codes for 34
  usage and refusal forms and 7 commands on a real registry, except E2, E6
  and the program path (A4).
- Mutant on the P5 start check (`src/loop/status.rs:822`): caught at
  `tests/cli.rs:14147`.
- Navigator question of 2026-12-14 04:55:50 (close gates and a background
  child): blt-loop `close` runs no gate command, in 1.5.0 and in Rust;
  it runs only `git` and waits for each one (both reports). No change.

Next steps (Q3, answer 2): no closer. The person integrates the branch
into `main` (`git rebase main`, `git merge --ff-only`) and closes B129 by
hand, and deletes `b129-ci` at close (note 2026-12-10 12:10:58). The
person's checks stay after integration: release trial on `main`, Git Bash
install from the Windows archive, Homebrew install (R6, R8).

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2, not verified: the clean-`PATH` `--test cli` run (no `blt`, `blt-loop`, `jq`) | Not a finding: its probe broke the test's own `git` shim. `jq` is not in `src/loop` (both reports); CI runners pass the full suite; `real_tool` gives `CARGO_BIN_EXE_blt` for `blt` (round 36 D7). |
| Report 2, not verified: native macOS and Windows runs | CI `49215643774` on `1e42e05` is green on both (my `gh run view`). |
| Stopping a live process tree on native Windows (E5) | Not on any test machine here; earlier `billet-win` runs and the Windows CI job pass. It stays a known gap, not a change. |

## Decided by the person

- Question 1 (`questions/08-lead.md`): report 2 is done (no findings);
  this decision uses it.
- Question 2: yes; accepted, then the person integrates and closes by hand
  (Q3), with the person's checks after integration.
- No contract point changed.

## Sources

- `blt show B129` (Done when 1-11; Q3, QB, QD; navigator notes 2026-12-10
  12:10:58, 2026-12-14 04:55:50 and 05:07:36).
- `review/round-50/decision.md`; `review/round-51/handoff.md`; reports
  `review/round-51/audit-lead.md` and `review/round-51/audit-2.md`.
- My runs: all gates, Windows Clippy, package and temporary install,
  `check-release.sh`, `gh run view` of the two CI runs, the 1.5.0 probes,
  the P5 mutant.
