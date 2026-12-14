# Decision: B129, round 49

## Verdict

changes needed

## Changes

Stage 14 (switch and remove) does what round 48 D1-D3 ask:
- D1: `loop/bin/loop`, `BLT_LOOP_RUST` and the goldens are gone;
  `tests/cli.rs:7625` runs the binary; the 30 prompt cases are snapshots
  that pass with no repository and no `v1.5.0` tag; E7 is made
  (`src/loop/archive.rs:814`); the skill-path test exists
  (`tests/cli.rs:25248`); install and release need no `jq`.
- D2: `tests/cli.rs:40533` has a 120 s limit with the message and output.
- D3: `skip_shell_macos` is gone.

All gates pass (my runs and report 2): fmt, `git diff --check`, Clippy,
Windows Clippy, `cargo test --locked` 569, `cargo +1.89 test --locked`
569, `cargo package`, `cargo install --path . --locked` into a temporary
root. The navigator's runs on this fingerprint are green: billet-mac 3 of
3, billet-win. Proof: `audit-lead.md` and report 2, "Verified claims".

Two P3 findings stay open (lead-1, lead-2). Under Q3 a stage is accepted
only with no open findings, so stage 14 goes on in round 50 with D1 and
D2 below. After the round that accepts stage 14: the person commits it,
returns the issue with the reason "final audit", and the lead audits the
whole branch against `main` (QB). No install from the branch into the
person's `PATH`; no push.

### D1 (P3) README tells the truth about the Cargo install of this version

- Change: from lead-1. `README.md:58-64` says
  `cargo install --locked blt` installs only `blt` ("from the current
  source it also installs `blt-loop`"). The crate of this version has two
  `[[bin]]`, so each Cargo install of it (crates.io, `--git --tag`,
  `--path .`) installs `blt` and `blt-loop`. Say that. Say that the agent
  skill still comes from `loop/install.sh`. Remove the sentence "The
  `v1.5.0` tag has only `blt`" (`README.md:147-150`) and any other text
  that depends on an old tag.
- Where: `README.md` only.
- Done when: `README.md` names `blt` and `blt-loop` for every Cargo install
  form and names no old tag outside the line that
  `packaging/check-release.sh:29` checks;
  `packaging/check-release.sh 1.5.0` still passes; the
  `rg -n 'jq|Git Bash|POSIX shell'` check of Done when 9 still finds no
  `jq` need.

### D2 (P3) A test catches a dropped `blt --version` check

- Change: from lead-2. In a clone, `loop/install.sh:177-182` refuses when
  `blt --version` is not the clone's version (A7), but no test catches a
  removal of that check. Add a case where the `blt` next to a right-version
  `blt-loop` prints another version: the install exits 1, prints the
  `cargo install --path . --locked` text, and installs no skill.
- Where: `tests/cli.rs` (`loop_install_checks_the_blt_loop_next_to_blt`
  or a new test next to it). No change to `loop/install.sh`.
- Done when: the test passes; in a scratch copy, deleting the line
  `&& [ "$blt_version" = "blt $version" ]` of `loop/install.sh` makes it
  fail (mutant in the handoff); all gates pass as above.

## Rejected points

| Point | Reason |
| --- | --- |
| Report 2: "a separate mutant adds nothing" for the clone rule | My mutant M2 (drop the `blt` version compare) passes all four `loop_install_*` tests; this is D2. |
| E7 shape (template text in the `Read:` list, no indent, no marker) | The person keeps it: E7 as written; "E7 is the only change of a text" allows no marker (answer 2). |
| `BLT_LOOP_INTERNAL=1 blt-loop --version` as a new form | The person keeps it: internal, needed by Done when 7 (answer 3). |

## Decided by the person

- Question 1 (`questions/06-lead.md`): report 2 is done (no findings);
  this decision uses it.
- Question 2: keep E7 as written, no marker.
- Question 3: keep the internal `--version` form.
- Question 4: yes, round 50 with D1 and D2; then commit, "final audit",
  and the person's checks (release trial on `main`, Git Bash archive
  install, CI on three systems).
- No contract point changed.

## Sources

- `blt show B129` (Done when 1, 5, 7, 9, 11; Q3, QB, QD; navigator notes
  2026-12-14 01:35:28, 03:44:16).
- `architecture.md` (A7, E7, `## Steps` 14).
- `review/round-48/decision.md`; `review/round-49/handoff.md`; reports
  `review/round-49/audit-lead.md` and `review/round-49/audit-2.md`.
- My runs: all gates, package and temporary install, clone and archive
  install probes with no `jq`, snapshot comparison with `8a71ff2`, mutants
  M1-M4.
