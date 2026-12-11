# Audit: B129, round 21 (lead)

## Verdict

changes needed

## Code state

`Code:` line: matches the handoff (HEAD 78935825feec40e5b173bea0de7681fe770e9212
diff 7e223947eff9 untracked 426f9add61ae). Diff read against `7893582`
(the stage 4 commit): `loop/bin/loop`, `src/loop/{issue,main,status,text}.rs`,
new `src/loop/contract_role.rs`, `tests/loop_golden.rs`, new
`tests/golden/loop/{design,arch,audit}/**`. Only stage 5 code changed (QB).

## Findings

### lead-1 (P2) Contract audit through the hand-off prints the wrong root when BLT_DIR goes through a symbolic link

- Kind: normal use
- Where: `src/loop/contract_role.rs:75-79` and `:110-114` (dispatched
  `audit` takes the root from `fs::canonicalize(current_dir)`), started by
  `loop/bin/loop:11345`.
- Problem: in the dispatched form the root is the real path of the
  working folder. 1.5.0 uses `ROOT`, the folder of the registry that
  `blt start --json` names, which can keep a symbolic link. `Root:`, the
  `Read:` line and every `{{BLT}}` in the instructions then differ from
  1.5.0. `design` and `arch` (direct Rust path) and direct Rust `audit`
  give the 1.5.0 bytes; only the dispatched `audit` is wrong.
- Reproduce: probe (real `blt` 1.5.0, scratch repository with one open
  issue `B1` and a link `link -> .` in its top folder). From the top
  folder, `BLT_DIR=link/.blt BLT_LOOP_INTERNAL=1 sh <v1.5.0>/loop/bin/loop audit B1`
  prints `Root:  <repo>/link ...` and `cd <repo>/link && BLT_DIR=<repo>/link/.blt blt ...`.
  The same call of the worktree script with
  `BLT_LOOP_RUST=<abs>/target/debug/blt-loop` prints
  `Root:  <repo> ...` and `cd <repo> && BLT_DIR=<repo>/link/.blt blt ...`
  (6 changed lines). The Rust binary called directly prints the 1.5.0
  lines.
- Expected: the hand-off of contract `audit` gives the 1.5.0 bytes for a
  registry named through a symbolic link: the same root as 1.5.0 in
  `Root:`, `Read:` and the instructions.

### lead-2 (P2) No golden covers the contract roles with BLT_DIR; three mutants live

- Kind: normal use
- Where: `tests/golden/loop/{design,arch,audit}/**` (no recipe sets
  `BLT_DIR`); code in `src/loop/contract_role.rs:111-114` (dispatched
  registry), `:211-213` (claim and reload with `BLT_DIR`), `:379-383`
  (`BLT_DIR=` in the `blt` lines).
- Problem: QA asks a mutant for each behavior point of the stage. The
  registry choice under `BLT_DIR` is a behavior point of these commands
  (claims go to that registry; the printed commands name it), and no
  test fails when it breaks.
- Reproduce: scratch copy, stage 5 goldens and `tests/loop_golden.rs`,
  `cargo test --locked -q --test loop_golden`; each mutant passes 20/20:
  M7 dispatched `BLT_DIR` ignored (`.filter(|_| false)` at `:112`);
  M11 no `BLT_DIR=` in the `blt` line (`:379`); M12 no `BLT_DIR` for the
  `blt claim`/`unclaim` calls (`:211`). M12 is a real fault: with
  `BLT_DIR=../.blt` from a subfolder, the mutant's `design B1` fails with
  `blt: BLT_DIR=../.blt names <repo>/../.blt, which does not exist`;
  the unchanged code and 1.5.0 give the same bytes (probe).
- Expected: recorded golden cases (from `v1.5.0`) of `design`, `arch` and
  contract `audit` with `BLT_DIR` set (a relative value from a subfolder,
  and a path through a symbolic link as in lead-1) that fail for M7, M11,
  M12 and for the fault of lead-1.

### lead-3 (P3) No test for a previous contract audit path that is a folder

- Kind: normal use
- Where: `src/loop/contract_role.rs:303-307`.
- Problem: when `contract-audit-prev.md` is a folder, 1.5.0 `cp` copies
  the report into it as `contract-audit-prev.md/contract-audit.md`. The
  port does the same (probe: same bytes and files as 1.5.0), but no
  test covers it.
- Reproduce: mutant M3 (`if previous.is_dir()` -> `if false`) passes all
  stage 5 goldens in the hand-off mode and in a simulated Windows run
  (direct Rust for recorded cases). With M3 the call exits 2 and does
  not copy.
- Expected: a recorded golden in which `contract-audit-prev.md` is a
  folder and the report says `changes needed`; it fails for M3.

### lead-4 (P2) Loop name differs from 1.5.0 when HOME is a symbolic link

- Kind: rare system
- Where: `src/loop/issue.rs` `loop_name` (`fs::canonicalize(&home)`),
  from the stage 2 commit `975fc73`; used by every ported command,
  among them `design` and `arch` of this stage.
- Problem: 1.5.0 compares the real script path with `$HOME` as written
  (`loop/bin/loop` v1.5.0 lines 40-46). The port first makes HOME a real
  path. When HOME is a link to the folder that holds the script and
  `blt-loop` on `PATH` is not that script, 1.5.0 prints the full path;
  Rust prints `~/...`. This breaks "its output does not change".
- Reproduce: probe. `hlink -> hreal`, the script copied to
  `hreal/sk/loop/bin/loop`, `PATH` with only `blt`, `git`, `jq`,
  `HOME=<scratch>/hlink`. `status B1` with 1.5.0 gives
  `Next: <scratch>/hreal/old/bin/loop dev B1, ...`; with the hand-off it
  gives `Next: ~/sk/loop/bin/loop dev B1, ...`. `design B1` shows the
  same difference in its instructions. Dispatched `audit B1` matches
  1.5.0, because the shell passes its own `LOOP`.
- Expected: the loop name in every ported command is the 1.5.0 one for
  a HOME that is a symbolic link, with a golden case that shows it.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --all -- --check` pass;
  `cargo clippy --locked --all-targets -- -D warnings` pass;
  `cargo test --locked` pass (13 + 23 + 440 CLI + 20 golden harness);
  `cargo +1.89 test --locked` pass (same counts);
  `cargo clippy --locked --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  pass; `sh -n loop/bin/loop` and `git diff --check` pass.
- D1 record before port / no edits: in a scratch copy (own git repository
  with tag `v1.5.0`),
  `BLT_LOOP_GOLDEN=record cargo test --locked -q --test loop_golden loop_goldens -- --exact`
  passed and left `git status` clean: the recorded bytes are what
  `v1.5.0` gives.
- D1 coverage: eight cases: `design/lifecycle`, `design/gates`,
  `arch/gates`, `arch/takeover-faults`, `audit/rollover`, `audit/gates`,
  `audit/linked`, `audit/linux-copy-dangling` (written). Refusals for
  proposed, deferred, review, closed, foreign claim are in the gates
  cases; my probes with real `blt` gave the same bytes as 1.5.0 for:
  open `design` from a subfolder, numeric and lower-case IDs, missing
  issue, empty ID, takeover from `dev` and from `contract-auditor`,
  foreign claim, deferred issue, `audit` on a claimed `dev` issue
  (shell role, stage 6), relative `BLT_DIR` from a subfolder.
- Written case `audit/linux-copy-dangling`: reason in the handoff (E1,
  GNU `cp` refuses a dangling target link; the `cp` line is left out).
  Recipe has `"source": "written"`, `"linux_only": true`. Accepted.
- Hand-off routing: `tests/loop_golden.rs:1049`
  (`contract_handoff_routes_only_stage_five_forms`) asserts exit 37 and
  the stub output for `design`, `arch`, contract `audit`, the lead
  auditor role for review, archive refusal for closed, extra audit
  refusal and `dev` usage from the shell. Mutant M8 (dispatch off) is
  caught.
- Direct Rust mode (Windows path): in a scratch copy I made the harness
  run recorded ported cases directly (as on Windows); all stage 5 goldens
  pass, confirming the handoff claim. M9 (no second read in direct
  `audit`) is caught there by `audit/gates`; on Linux only the hand-off
  runs, which does its own second read.
- Probes with E1 differences only: report path is a folder
  (`awk: read error`), docs folder blocked by a file (`mkdir`, `cannot
  create`), read-only existing report (`cannot create`).
- Repository top folder whose name ends in a line break: `design B1`
  and `audit B1` give the 1.5.0 bytes (probe).
- Mutants (scratch copy, stage 5 goldens and harness tests):
  - caught: M1 deferred check only for `open`; M2 `accepted with notes`
    keeps the old copy; M4 contract-auditor claim not routed (caught by
    `audit/linux-copy-dangling`); M6 claim text not trimmed; M8 dispatch
    off; M9 no second read (simulated Windows run).
  - live: M3 (lead-3); M7, M11, M12 (lead-2); M5b dispatched loop name
    from `loop_name(self_path)` instead of the shell's `LOOP`: equal
    bytes except for a HOME link (lead-4); no separate finding.
  - not made: M10 (`audit ID --flag` in direct mode) is the stage 6
    form; the text points (templates, role texts) are covered by the
    golden bytes, no mutants needed.
- `Contract notes:` IDs: the header lists none; the handoff says so.
- Shims: `git diff --stat HEAD` shows no change to `tests/cli.rs`, so no
  CLI test shim changed.
- CI: night mode (note 2026-12-10 21:13:50): no CI run is checked; not a
  finding.

## Not verified

- macOS and Windows runtime of the stage 5 goldens (night mode, no CI).
  A green CI run of this tree would confirm it.
- Whether other ported commands besides `status`, `design` and `arch`
  show lead-4; the root cause is one shared function, so a golden in
  each stage is not needed, but `navigate` and `config` were not probed.
