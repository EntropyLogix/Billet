# Audit: B143, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `32f1b01ffd647eba173b048abe2ec6fed4e3632d`,
diff `88c8e2ce1909`, untracked `e69de29bb2d1`. Git status did not
change after the probes.

## Findings

### lead-1 (P1) The replay claims the issue but loses the role text

- Where: `loop/bin/loop:356-392,3489-3495`;
  `tests/cli.rs:11871-11892`.
- Problem: `Next:` keeps the line break, but the role puts that line break
  in a `sed` command. Replay exits 0, claims the issue, and leaves an
  empty `design.md` with no role instructions. With a line break at the
  end of the script name, the role text instead gives a `status` command
  that drops the line break and exits 127.
- Reproduce: With no `blt-loop` on `PATH`, copy the whole skill to a
  directory with a line break in its name. In a new registry, run the
  copy with `designer ID`. Run just its `Next:` command with `sh -c`.
  Repeat with a plain skill path and `BLT_DIR` set to `.blt` under a
  directory with a line break. Both old calls exit 2 and do not change
  the issue. Both replays exit 0 with `sed: ... unterminated 's'
  command`, no `# Role: designer`, and a file of zero bytes. A plain
  path for both gives the role text and a filled file. For the last
  line break case, put it at the end of the `loop` file name and run
  the `status` command from the role text.
- Expected: Replay starts the role in full: it shows the rules, writes
  the design template, and gives a `status` command that works.

### lead-2 (P2) Two session tests do not check the role call

- Where: `loop/bin/loop:6866-6880,7076-7079`;
  `tests/cli.rs:12799-12817,13599-13608,13687-13699`.
- Problem: The tests see the stored role and that the stub agent ran.
  They do not check what role the agent was told to run for `session one
  ID design` and `session start ID arch`.
- Reproduce: In a copy, set `call` to `audit $ID` in `role_checks` only
  for `one:design` and `start:arch`, after the normal `call` is set.
  `cargo test --locked --offline --quiet --test cli loop_session_ --
  --test-threads=1` still passes all 7 tests.
- Expected: Check the first prompt sent to the stub in both forms. It
  must name `design ID` or `arch ID`, as asked, and the stored role
  names must stay as they are.

## Verified claims

- Round 03 D1 and round 01 D1: Tests at `tests/cli.rs:11804-11867`
  replay the unset, empty, and literal `~` cases. Only the intended
  issue is claimed. Round 03 D2: `tests/cli.rs:11896-11950` replays
  both calls with a stale copy on `PATH`. Round 03 D4:
  `tests/cli.rs:11771-11800` replays an apostrophe in the script
  path and argument. All 6 refusal tests pass in a copy named
  `O'Brien`. These tests run the printed command and check its
  effect; no extra mutant.
- Round 03 D3: `tests/cli.rs:11771-11800,11871-11892` shows that
  `Next:` stays on one line and keeps the path. The test fails if
  replay drops the line break. A probe with a line break and shell
  signs in an argument gave the same result as the direct call.
  The tests do not show that the role starts in full; see `lead-1`.
- Old names: `tests/cli.rs:11676-11740` checks the refused forms,
  their new names in `Next:`, and no claim, document, notes or
  agent call. The test fails if old `navigator make` makes the
  notes before the refusal.
- New roles and old data: `tests/cli.rs:8080-8142,8947-8969,31315-31349`
  checks direct role starts and the old role notes and claims. The
  old note test fails if the tool skips `architect first:`. A probe
  also read notes made by the base `navigator` with `nav show`, with
  no change to the notes. No extra mutant for the direct calls:
  the tests check the role output and its use in the same run.
- Sessions: `tests/cli.rs:11434-11442,12799-12817,13687-13699`
  checks both forms and their saved role names. The wrong-call
  mutant was not caught for two pairs; see `lead-2`.
- Help and guides: `tests/cli.rs:17919-18047` passed. The diff and
  `git grep` show new command names. The old navigator marker and
  index text name the role in saved notes, not a command. No mutant
  for text. The issue has no `Contract notes:` IDs to check.
- Gates passed: `sh -n loop/bin/loop`, `git diff --check` against the
  base, `cargo fmt --all -- --check`, and `cargo clippy --locked
  --offline --all-targets --quiet -- -D warnings`. Full tests with
  `cargo test --locked --offline --quiet` and `cargo +1.89 test
  --locked --offline --quiet` passed all 382 tests each.

## Not verified

None.
