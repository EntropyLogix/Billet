# Audit: B143, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `32f1b01ffd647eba173b048abe2ec6fed4e3632d`,
diff `8f3ff88090ea`, untracked `e69de29bb2d1`. Git status in the
worktree did not change after the probes and mutants.

## Findings

### lead-1 (P1) The role's status command can use the wrong registry

- Where: `loop/bin/loop:366-392`, `loop/roles/common.md:28`.
- Problem: `render` puts the literal `BLT_DIR` into `{{LOOP}}`. A
  later `sed` rule then replaces `{{MAIN_BRANCH}}` inside that path
  with `none`. The designer claims the right issue, but the `status`
  command in its rules reads another registry or fails.
- Reproduce: Make two scratch projects with the same open issue ID.
  Name their directories `path<LF>with {{MAIN_BRANCH}}` and
  `path<LF>with none`, with a real line break for `<LF>`. Set `BLT_DIR`
  to the first project's `.blt`. Run `designer ID`, then run only its
  `Next:` command with `sh -c`. Both issues stay open on refusal; the
  replay claims only the first. Run the `status` command from the
  role's rules with `sh -c`. It prints `Issue: B1 (open)` from the
  second project. Without that project it exits 2.
- Expected: The role's `status` command is one line, keeps the path
  as given, and reports `Issue: B1 (claimed, designer)` from the
  first project.

## Verified claims

- Round 04 D1: `tests/cli.rs:11808-11866,11938-11955` checks the full
  role, the template bytes, and the printed status command for all
  three paths in the decision. The two tests fail when `render`
  uses the plain `LOOP` value for those paths. That does not cover
  template marks in path values; see `lead-1`.
- Round 04 D2: `tests/cli.rs:12863-12885,13764-13769` checks the
  session calls and stored role names. Both prompt tests fail when
  the agent gets `audit ID` with the same stored names. The start
  test also fails when `arch` stores `designer`.
- `tests/cli.rs:8080-8142,11357-11442,12863-12885,13755-13769,31387-31420`
  checks direct starts, both session forms, and `nav` forms. The
  direct test fails when `design` is sent to the architect.
- `tests/cli.rs:11676-11740,11774-11999` checks refusal before work,
  the new words, and replays with the same script, registry and
  arguments. It fails when the old `navigator` starts. No other
  refusal mutant: the replay tests check the effect in the intended
  project and the lack of change in the other project.
- `tests/cli.rs:8947-8969` checks old role notes and the stored
  claim. It fails if `Next:` uses the old role word for
  `architect first:`. A probe read a decision made by the base
  navigator with `nav show` and changed no note bytes.
- The help test passed in the full suite. `git grep` for old command
  names in the product and guides found only the old name in the
  saved navigator marker and index text, not a command. No mutant
  for text. There are no `Contract notes:` IDs.
- `sh -n loop/bin/loop`, `git diff --check` against the base,
  `cargo fmt --all -- --check`, and `cargo clippy --locked --offline
  --all-targets --quiet -- -D warnings` passed. The refusal and
  session filters passed 7 tests each. The full test suite passed
  383 tests on both the default toolchain and Rust 1.89. Mutants
  ran in a copy with its own Cargo target.

## Not verified

None.
