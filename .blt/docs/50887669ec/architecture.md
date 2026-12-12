# Architecture: B129

## Goal

`blt-loop` becomes a Rust binary in the crate of `blt`, with the same
behavior as the released 1.5.0 shell script `loop/bin/loop`. Release 1.5.1
is only this port: no new behavior. At the end the shell script is gone,
and blt-loop runs on Linux, macOS and Windows without `sh`, Git Bash, `jq`,
`awk`, `sed`, `setsid` or `perl`. Only its install on Windows still goes
through Git Bash in 1.5.1 (Q2).

Sources read for this plan: `loop/bin/loop` (11393 lines, 510 functions,
same bytes as tag `v1.5.0`: `git diff --stat v1.5.0 HEAD -- loop src tests`
is empty), `loop/install.sh`, `loop/SKILL.md`, `loop/README.md`,
`install.sh`, `install.ps1`, `packaging/`, `.github/workflows/`,
`Cargo.toml`, `TESTING.md`, the loop harness in `tests/cli.rs` (lines
7625-7860), all notes on B129, and the navigator notes `rust-port` and
`release`.

## Decisions

Decisions of the person (binding):

- P1. 1.5.1 is only the port. 1.5.0 is the reference. New ideas wait for
  1.5.2.
- P2. All work stays in B129. Its stages are the `## Steps` below. Each
  stage ends in a working, tested state. The shell script is removed only
  in the last stage.
- P3. Goldens recorded from 1.5.0 are the measure of "same behavior", on
  Linux, macOS and Windows CI.
- P4. Commands are actions (`design`, `arch`, `navigate`, `dev`, `audit`,
  `close`, ...); stored role names (`designer`, `architect`, `navigator`,
  `contract-auditor`, ...) stay. The old names `designer`, `architect`,
  `navigator`, `nav` refuse as in 1.5.0.
- P5. Items from the notes on B129 (each is a golden case, see G5):
  - one function decides if a role may start now; `status` (`Next:`) and
    `session start` both use it (B105, B138). The rule stays the 1.5.0
    rule (B138, option A of the person): during an active supervisor run,
    `Next:` leaves out an optional role (designer, architect, contract
    audit on an open issue, extra auditors in review) exactly when
    `session start` refuses it; main roles stay in `Next:` even when
    `session start` refuses them, because the supervisor starts them.
    Outside a supervisor run `Next:` is as in 1.5.0. (`loop/bin/loop`
    `next_step`, `open_optional_next`, `session_open_role_allowed`,
    lines 462-600.)
  - each navigator command writes all its files in one step (all or
    nothing), also `decide`, `open` and `done` when the read after the
    write fails;
  - a failed step of the thread count refuses and changes nothing (no
    second `T1`);
  - `move` and `topic` leave no temporary or backup files
    (`*.bak.*`, `move.log.*`, `*.append.*`); a failed check of a name
    reports the real error, not "bad name";
  - `topic` when the index write fails after the topic file is written:
    the topic file is removed (as in 1.5.0), covered by a golden;
  - real paths, not shell strings: a working directory whose name ends in
    a line break uses its own registry (B147); a program path that ends
    in a line break keeps it in the `Next:` line of a renamed command, on
    macOS too (B153).
- P6. Q1 (stage order of `## Steps`), Q2 (Windows install through Git
  Bash in 1.5.1; native installer B154), Q3, QA, QB: see "Decided by the
  person" in the contract, and `## Steps` below.

Decisions of this plan (architect):

- A1. One crate, one version. `Cargo.toml` gets a second `[[bin]]`
  `blt-loop`. Its code is a module tree of its own (for example
  `src/loop/`), not part of `blt`'s commands. `cargo install` installs
  both programs.
- A2. Texts are built in. `loop/roles/*.md`, `loop/templates/*.md` and the
  `## The loop` part of `loop/README.md` are read at build time
  (`include_str!`). `Cargo.toml` `include` adds these files, so
  `cargo package` and crates.io builds work. The skill folder no longer
  needs `roles/` and `templates/`. The texts do not change in 1.5.1,
  except E7.
- A3. External programs stay external, as in 1.5.0: `blt`, `git`, `gh`,
  and the agent programs `claude`, `codex`, `agy` are run from `PATH`.
  Everything that the script did with `jq`, `awk`, `sed`, `sort`,
  `mktemp`, `date`, `cksum`, `setsid`, `perl`, `kill`, `uuidgen` is done
  in Rust. No new crate without the person's yes; `std` and `serde_json`
  are enough (process group on Unix: `CommandExt::process_group`; on
  Windows: creation flags and `taskkill /T`).
- A4. The program name in printed commands (`LOOP`) follows the 1.5.0
  rule: `blt-loop` when `blt-loop` on `PATH` is this program or
  `*/skills/blt-loop/bin/loop`; else the full real path of this program,
  with `~` for `HOME`. "This program" is the resolved real path of the
  running binary (`current_exe`, then symlinks resolved). On Windows
  `bin/loop.exe` counts as `bin/loop`.
- A5. Version check. The skill version is the built-in version of the
  binary. In an installed skill it is the same as its `VERSION` file, so
  the warning is the same as in 1.5.0 ("the skill is X, blt is Y; install
  the skill again: ..."). For a binary outside a skill folder (for example
  `~/.cargo/bin/blt-loop`) it is no longer `unknown`.
- A6. Install layout stays as in 1.5.0 (no new behavior): each skill
  folder has `bin/loop` (Windows: `bin/loop.exe`), now the Rust binary,
  with `SKILL.md`, `README.md`, `agents/openai.yaml`, `VERSION`, `SOURCE`.
  `~/.local/bin/blt-loop` stays a link to the Claude Code copy. So
  `loop/SKILL.md` does not change: its `if command -v blt-loop ...; else
  "PATH-OF-SKILL/bin/loop" ...; fi` line and `allowed-tools` still work.
  In Git Bash, `.../bin/loop` runs `bin/loop.exe`.
- A7. Where the installers get the binary:
  - release archives (and so `install.sh`, Homebrew `pkgshare`,
    `install.ps1`) carry the `blt-loop` of the same build at
    `loop/bin/loop` (Windows: `loop/bin/loop.exe`), and `loop/VERSION`;
  - `loop/install.sh` copies `$SRC/bin/loop` as today; in a clone (no
    `bin/loop`, `../Cargo.toml` present) it takes the `blt-loop` next to
    the `blt` on `PATH` (the pair from `cargo install --path . --locked`)
    and refuses, naming that command, when it is missing or `blt
    --version` is not the clone's version;
  - `loop/install.sh` no longer needs `jq`; it needs `blt` and `git`.
  - Windows (Q2): as in 1.5.0, `install.ps1` puts the archive's `loop`
    in `$Dir\loop` and prints the Git Bash step
    (`Next: sh '…/loop/install.sh'`); `loop/install.sh` run in Git Bash
    installs `bin/loop.exe` from the archive into each skill folder and
    the `blt-loop` command as in 1.5.0. Its line before `Next:` no longer
    says that blt-loop needs Git Bash or WSL: it becomes
    `To install blt-loop, run this in Git Bash:`. A native Windows
    installer is B154, after this port.
- A8. Hand-off during the port. Until the last stage the entry stays
  `loop/bin/loop`. When `BLT_LOOP_RUST` names an executable, the script
  runs it (`exec`) for each ported command, with the same arguments, the
  script's real path (for A4) and its own version warning already done
  (the warning prints once). Without `BLT_LOOP_RUST` the script runs its
  own code. The shell code of ported commands stays until the last stage,
  so each golden runs against both. `BLT_LOOP_RUST` is internal and is
  removed with the script. A ported command that needs an unported one
  runs the script for it.
- A9. Goldens, see G1-G7 below.
- A10. During the port, blt-loop is not installed from the B129 branch
  (no `loop/install.sh` of the worktree, no `cargo install` of the
  branch into the person's `PATH`). The roles of B129 run with the
  released 1.5.0 skill. Tests install only into temporary folders.

### Goldens

- G1. Place: `tests/loop_golden.rs` (its own test target, so it runs in
  `cargo test --locked` on all three systems) and
  `tests/golden/loop/<command>/<case>/`. Each case has a recipe (setup
  steps as data: `blt` and `git` commands, files, environment, the
  stubbed tools' answers, then one or more blt-loop calls) and the
  expected result of each call: exit code, stdout, stderr, and the files
  that changed (path and normalized bytes). `.gitattributes` marks
  `tests/golden/**` as `-text`, so Windows checkouts keep the bytes.
- G2. Recording: only on Linux, only from 1.5.0. Each stage records the
  goldens of its own commands first, before their Rust code (Approach 1);
  stage 0 records none except the harness's sample case. The recorder
  (`BLT_LOOP_GOLDEN=record cargo test --locked --test loop_golden`)
  extracts `git archive v1.5.0 loop` to a temporary folder and runs that
  script; it never runs the work tree's script or the Rust binary. A
  recorded `expected` is never edited by hand.
- G3. Written cases: a case whose 1.5.0 result is a shell-only fault (the
  B115 tool-failure cases, the all-or-nothing writes of P5) has a
  hand-written `expected` and is marked `written`. The recorder does not
  touch it. The developer lists each written case and its reason in the
  handoff; auditors check it against the notes on B129.
- G4. Checking: one normalizer for all systems. It replaces only listed
  values with tokens: the case folder (as printed on each system, also in
  `~` form), `HOME`, timestamps (ISO and `UTC` stamp), durations (for
  example `15m37s` in `work`, `report` and session lines), token counts
  that the stubs do not fix, claim ids, UUIDs, process ids, temporary
  folders, commit ids, and the `blt` version. A commit id (full or
  short) becomes a token that says which commit it is, not its order of
  use. A case may have several repositories (sync, contribute and
  receive: upstream, fork, clone); the names come from every repository
  of the case: first a name the recipe gives to a commit it makes
  (`<commit:base>`), then a name from the refs of each repository after
  the call (`<commit:main>`, `<commit:b129>`, `<commit:main~1>`). Two
  different commits never get the same token; the same commit always
  gets the same token. A commit id that has no name fails the case, so
  the recipe must name it. Blob and tree ids (`fingerprint` `diff` and
  `untracked`, closer `Change` and `Change tree`) are not changed: the
  recipe fixes the content they hash, so they stay as printed. A test of the normalizer shows that changing a
  recorded id to another commit of the case repository fails. Nothing
  else is
  changed; no `contains` checks. On Unix each case runs against the shell
  (without `BLT_LOOP_RUST`) and against the hand-off (with it); on Windows
  it runs against the Rust binary directly, for ported commands only.
  Known 1.5.0 differences of the shell on macOS (B153) are a listed set:
  the shell run skips them on macOS; the Rust run never skips them.
- G5. Coverage: every command and internal form of the 1.5.0 usage text,
  every usage refusal, at least one success path and each kind of refusal
  per command, the old names of P4, every item of P5, and one case per
  exception E1-E8 below. A case with a path that ends in a line break
  runs on Linux and macOS (names say so). Permission-based failures run
  on Unix only (names say so).
- G6. Stubs for `gh`, `claude`, `codex`, `agy` (and failing `git` or
  `blt` where a case needs one) are a native program built by
  `cargo test`, never installed (for example the golden test binary
  itself in stub mode). No `sh` stub in `tests/loop_golden.rs`.
- G7. `tests/cli.rs` stays. Its loop tests set `BLT_LOOP_RUST`, so every
  test runs the Rust code of ported commands. A test that shims a system
  tool the Rust code no longer runs (`date`, `mv`, `rm`, `sort`, `tail`,
  `grep`, `sed`, `jq`, ...) gets a fault that the Rust code meets (a file
  in place of a folder, no permission, a stub of `git`, `gh`, `blt` or an
  agent). If no such fault exists, the case goes, and the handoff names
  it with the reason.

### Allowed differences from 1.5.0

Only these; anything else is a finding.

- E1. No refusal or message about a missing `jq`, `setsid` or `perl`, and
  no error text of a failed `sort`, `sed`, `mktemp` or other system tool.
- E2. No "README.md is missing ... reinstall blt-loop" refusal (A2).
- E3. The navigator items of P5: all-or-nothing writes, no second `T1`, no
  left temporary files, the real error. New error lines use the 1.5.0
  form `blt-loop: <message>` plus `Next:` where the command's other
  refusals have one; they are written goldens (G3).
- E4. Paths that end in a line break give the Linux 1.5.0 output on every
  system (B147, B153).
- E5. Windows runs natively: loop file `%APPDATA%\blt\loop.json` (as 1.5.0
  in Git Bash), role sessions in their own process group, `session stop`
  ends the whole tree.
- E6. The version check of A5.
- E7. `blt-loop archive` prints the text of the summary template in place
  of the path `SKILL-FOLDER/templates/summary.md (template)`, as the skill
  folder has no `templates/`. Made in stage 14, with the prompt snapshot
  tests; until then the output stays as in 1.5.0.
- E8. `blt-loop contribute` runs each PR template gate with `sh -c`, as
  1.5.0. When `sh` is not on `PATH` on Windows, it uses the `sh.exe` of the
  Git for Windows install of the `git` on `PATH` (`usr\bin\sh.exe` or
  `bin\sh.exe` under it). With neither, it refuses before any push with a
  `blt-loop:` line that names the gate, and `Next:` to install Git for
  Windows or run in Git Bash. Written cases; made in stage 10.

## Approach

Port one command group per stage, behind the hand-off of A8, in the order
of `## Steps`. Stage 0 builds only the harness and the recorder. Each
later stage:

1. adds or completes the golden cases of its commands, recorded from
   1.5.0 (G2), before any Rust code for them;
2. ports the commands, and turns on the hand-off for them;
3. ends with: the stage's goldens pass against Rust; all goldens and all
   of `tests/cli.rs` pass with the hand-off on; the README gates pass
   (`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D
   warnings`, `cargo test --locked`, `cargo +1.89 test --locked`);
   `cargo check --target x86_64-pc-windows-msvc --bin blt-loop` passes
   when that target is installed.

Shared parts come in the first stage that needs them: finding the
registry (A4, `BLT_DIR`, linked worktrees, bare repositories, real paths),
reading an issue (`blt show --json`), quoting (`quote`, `quote_literal`),
`refuse` and `Next:` lines, rendering texts with `{{...}}` fields, the
loop file, rounds and verdicts, and the one start check of P5.

JSON that blt-loop writes (for example `sessions.jsonl`) keeps the key
order and escaping of `jq -c` output; goldens cover strings with control
characters and non-ASCII text.

## Affected code

- `Cargo.toml` (`[[bin]] blt-loop`, `include`), new `src/loop/` (name is
  the developer's choice).
- `loop/bin/loop`: hand-off lines during the port; removed in the last
  stage.
- `tests/loop_golden.rs`, `tests/golden/loop/**`, `.gitattributes`.
- `tests/cli.rs`: the loop harness (`loop_command_at` and helpers) sets
  `BLT_LOOP_RUST`, later runs the binary; tool-shim cases (G7); tests of
  the script file itself (`loop_script_awk_regexes_keep_slash_out_of_brackets`,
  the `bin/loop` part of `loop_has_no_subtask_rules`) go with the script.
- Last stage: `loop/install.sh` (no `jq`; `bin/loop.exe` from a Windows
  archive; clone rule of A7), `install.sh`, `install.ps1` (only the line
  before `Next:`, A7),
  `packaging/homebrew/formula.sh` (only if needed),
  `.github/workflows/release.yml` (build `blt-loop`, put it at
  `loop/bin/loop[.exe]`, keep the CR check off the binary, no `jq`
  install), `.github/workflows/ci.yml` (if needed), `README.md`,
  `loop/README.md` (Install, Layout: blt-loop and its tests need no
  `jq`, Git Bash or POSIX shell; Git Bash and a POSIX shell are named
  only to run `loop/install.sh`, on Windows in Git Bash),
  `CONTRIBUTING.md` and `README.md` ("the tests need `git` and `jq`"
  becomes `git`; "Git Bash needs `jq`" goes), `TESTING.md` (golden
  level).
- Not changed: `loop/SKILL.md`, `loop/roles/*.md`,
  `loop/templates/*.md`, `loop/agents/openai.yaml`, the `blt` commands.

## Steps

Rounds and audits follow the person's decisions Q3, QA and QB in the
contract:

- One stage is one review round. The lead gives `changes needed` with the
  next stage until the last stage. The person commits each accepted
  stage on the issue branch.
- The audit of each stage round is a first-round audit (known kinds of
  problems, a mutant for each behavior point) for the code of that
  stage.
- In a stage round, auditors read the diff since the commit of the
  previous stage (stage 0: since the branch base) and run all goldens
  and all tests.
- No closer. After the last stage, the person returns the issue with
  the reason "final audit"; the lead audits the whole branch against
  `main`; the developer changes nothing unless the lead asks. Then the
  person integrates and closes the issue by hand.

Line numbers are of `loop/bin/loop` at `v1.5.0`. "Goldens" means the
golden cases of the stage's commands (G5), recorded in that stage from
`v1.5.0` before its Rust code.

0. **Harness and recorder.** `tests/loop_golden.rs`, recipe format,
   normalizer (G4), recorder (G2), native stub (G6), `.gitattributes`.
   No goldens of commands yet, and no Rust blt-loop. Check: tests of the
   normalizer (each token kind; two different commits give different
   tokens; a changed commit id fails); the recorder refuses any script
   that is not `v1.5.0`; one sample case (`blt-loop` with no arguments)
   recorded on Linux passes against the shell twice in a row; gates
   pass.
1. **Core.** `[[bin]] blt-loop`, A1-A6 basics, the hand-off (A8) in the
   script and in the `tests/cli.rs` harness. Commands: no arguments and
   `-h`/`--help`/`help` (usage), unknown command, the old names (P4,
   B153), `flow`, `fingerprint`, the version warning. (Lines 1-460,
   883-900, 11280-11393.) Check: their goldens are recorded and pass
   against Rust on Linux; the B153 case passes for Rust also where the
   shell run skips it.
2. **Status and report.** `status ID [ROUND]`, `report ID`; the one start
   check function (P5) that `Next:` uses. (Lines 462-880, 1536-1600,
   4004-4095, 8511-8928.) The start check keeps the 1.5.0 rule of P5.
   Check: goldens, including one per `Next:` kind and the B138 cases
   (optional roles left out during a supervisor run, main roles kept).
3. **Navigator.** `navigate` and all its subcommands, with the P5 items.
   (Lines 10266-11280.) Check: goldens, including the written cases of
   E3 and the `topic` index-write case.
4. **Loop file, config, invoke.** `config [--show]`, `invoke`, reading
   and checking the loop file and profiles. (Lines 1044-1080, 1321-1395,
   4252-4386.) Check: goldens for a missing, a bad and a good loop file.
5. **Contract roles.** `design ID`, `arch ID`, `audit ID` on open issues
   (contract auditor): claims, documents from templates, notes, the
   contract gate. (Lines 600-800, 943-1044, 1395-1433, 4095-4252.)
   Check: goldens, including the refusals for proposals, deferred,
   in-review and closed issues.
6. **Developer and review.** `dev ID`, `audit ID` in review (auditor,
   lead), `audit ID --extra [N]`, worktree modes, handoff and code
   fingerprint checks. (Lines 1080-1320, 1433-1800.) Check: goldens in
   `checkout` and `worktree` mode.
7. **Close.** `close ID` and all its internal forms (`--finish`,
   `--rebase`, `--approve-conflict`, `--finish-conflict`, `--check-base`,
   `--gates-passed`). (Lines 1800-3170.) Check: goldens for branch and
   main closers and one conflict path. If the round is too large, the
   lead may split it by form.
8. **Archive.** `archive ID...`, `archive --finish ID...`, `audit ID...`
   (archive auditor), `close ID...`. (Lines 3170-4004.) Check: goldens.
9. **Sync.** `sync` with `issue_merge` and renumbering. (Lines 8928-9664
   as used by `fork_sync`.) Check: goldens with a stubbed upstream.
10. **Contribute.** `contribute ID [--force]`. (Lines 9664-10266.) Check:
    goldens with a stubbed `gh`.
11. **Receive, audit only.** `receive N --audit-only`: reading the pull
    request, preflight, candidate, contract checks, audit agents with
    their time limit. The hand-off covers only this form. (Lines
    4386-6700.) Check: goldens with stubbed `gh` and agents.
12. **Receive.** `receive N` and `--no-audit`: taking, pushing, CI wait,
    merge, cleanup. (Lines 6700-7464.) Check: goldens.
13. **Work and sessions.** `work ID [...]`, `session start|one|wait|
    answer|stop|probe` and the internal `_run`, `_commit`; process groups
    on Unix and Windows (E5); `session start` uses the one start check.
    (Lines 7464-8510.) Check: goldens; one table test shows the 1.5.0
    rule of P5 for each registry shape: during an active supervisor run
    `Next:` leaves out an optional role exactly when `session start`
    refuses it, and keeps the main roles; outside a run `Next:` is as in
    1.5.0. The same cases are goldens recorded from `v1.5.0`.
13a. **Prompts.** No new port. Record from `v1.5.0` every path that
    prints a role, skill or template text: each command and internal
    form that prints one, in `checkout` and `worktree` mode, first and
    later round, with and without `--extra [N]`, each `invoke` state,
    each agent of a profile, and each branch that picks, joins or fills
    these texts. Check: all these cases pass against the Rust binary
    with the same bytes; a test fails when a file of `loop/roles/*.md`,
    `loop/templates/*.md`, `loop/SKILL.md`, the loop part of
    `loop/README.md`, or a `{{NAME}}` in them, is in no recorded case.
    In stage 14 these cases become plain snapshot tests (full expected
    texts in the repository, byte for byte, no recorder, no `v1.5.0`
    tag); they stay when the other goldens go.
14. **Switch and remove.** The Rust binary is the entry; `loop/bin/loop`
    and `BLT_LOOP_RUST` are removed; `tests/cli.rs` runs the binary;
    installers, release workflow and documents of `## Affected code`.
    Check: all goldens pass on Linux, macOS and Windows CI; all of
    `tests/cli.rs` passes on Linux and macOS; a release archive built by
    the workflow (trial run on `main`, by the person) has
    `loop/bin/loop[.exe]` and `loop/VERSION`; `loop/install.sh` from that
    archive and from a clone installs a working skill (Windows archive:
    in Git Bash, by the person); `rg -n 'jq|Git Bash|POSIX shell'
    README.md loop/README.md CONTRIBUTING.md TESTING.md install.sh
    loop/install.sh install.ps1` finds no `jq` need, and Git Bash or a
    POSIX shell only as the way to run `loop/install.sh` (on Windows, the
    step that `install.ps1` prints). E7 is made here; a test checks that
    every skill file path that blt-loop output names exists in the
    installed skill folder.

## Risks

- R1. Size: about 11400 lines of shell. Stages 7, 11 and 12 are the
  largest; the lead may split a stage by command form.
- R2. Tests that shim system tools (`date` for receive deadlines, `mv`,
  `rm`, `sort`, `tail`, `grep` for navigator faults) cannot drive Rust
  (G7). Each such case needs a new fault or goes, with a reason.
- R3. macOS and Windows are not on the build machine. Rust code that
  works on Linux can fail there; the person's CI runs are the only proof.
  `cargo check --target x86_64-pc-windows-msvc` finds compile errors
  early.
- R4. JSON bytes: `serde_json` maps sort keys; `jq` keeps them in order.
  Write JSON with a fixed key order (A3: no `preserve_order` crate
  feature without the person's yes).
- R5. The start check rule is the 1.5.0 rule of P5 (B138, option A), not
  "`Next:` names a role exactly when `session start` allows it". If a
  golden shows a shape that P5 does not describe, the 1.5.0 output is the
  rule; the developer does not change it.
- R6. Homebrew may change binaries under `share/` (relocation). The
  person checks the brew install of the first 1.5.1 build.
- R7. On Windows, PowerShell agents (Codex) cannot run the `sh` line of
  `SKILL.md`; they must run `blt-loop` from `PATH`. `SKILL.md` does not
  change in 1.5.1 (P1); a Windows form is an idea for 1.5.2.
- R8. The Windows install in Git Bash (`bin/loop.exe`, the `blt-loop`
  command in `~/.local/bin`) is not on CI. The person checks it with the
  first 1.5.1 Windows archive.
- Decisions of the person Q1, Q2, Q3, QA, QB are in the contract under
  "Decided by the person"; this plan follows them.
