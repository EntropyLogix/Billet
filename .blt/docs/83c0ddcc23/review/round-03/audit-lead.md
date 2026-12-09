# Audit: B143, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `32f1b01ffd647eba173b048abe2ec6fed4e3632d`,
diff `988c2e6e1c37`, untracked `e69de29bb2d1`. After each probe, `git
status --short` showed the same ten changed files and no new files.

## Findings

### lead-1 (P1) The next command claims an issue in the wrong registry

- Where: `loop/bin/loop:179-181`; round 02 D1.
- Problem: The `Next:` command omits `BLT_DIR` when it was unset for the
  old call. When the caller has another value set, the next command uses it.
- Reproduce: Make two projects with open `B1` issues. From the first,
  export `BLT_DIR` as the second project's `.blt`. Run `env -u BLT_DIR
  "$loop" designer B1`, with `loop` set to the script path. The old name
  exits 2 and leaves both registries unchanged. Run the `Next:` line in
  the same shell. It exits 0 and claims `B1` in the second registry; the
  first stays open. The direct new call with `env -u BLT_DIR` claims only
  the first issue.
- Expected: The next command claims only `B1` in the first registry.

### lead-2 (P1) The next command runs another copy of the script

- Where: `loop/bin/loop:20-26,175-178`; round 02 D2.
- Problem: The script checks its own `PATH`, not what the caller's
  shell will use when it runs the next command.
- Reproduce: Put a stale `blt-loop` on `PATH`. Link `new-bin/blt-loop`
  to the B143 script. In a project with open `B1`, run
  `PATH="$new_bin:$PATH" blt-loop designer B1`. The old name exits 2 and
  prints `Next: blt-loop design B1`. Run that line in the same shell:
  it calls the stale copy (exit 21 in the probe). The same result holds
  with a Bash `hash -p` entry for the stale copy and a direct call to
  the B143 script. In both probes the issue stayed open; direct `design`
  on the B143 copy started the designer.
- Expected: The next command runs the copy that refused the old name.

### lead-3 (P1) The next command breaks at a line break in BLT_DIR

- Where: `loop/bin/loop:153-159,179-185`; round 01 D1.
- Problem: A line break in `BLT_DIR` is printed inside a shell quote.
  The command spans two lines, so the `Next:` line cannot run on its own.
- Reproduce: Create a project in a directory named `team` followed by a
  line break and `registry`. Set `BLT_DIR` to its `.blt` and run the old
  `designer B1` from outside that project. It exits 2 and leaves the
  registry unchanged. Pass only the text on the `Next:` line to `sh -c`.
  It exits 2 with `Unterminated quoted string`. The direct `design`
  command with the same override works. The full two-line command also
  works; the first line alone does not.
- Expected: Run the single `Next:` line as printed. It must keep the
  path and claim the issue in the named registry.

### lead-4 (P1) The new refusal test fails in a checkout with an apostrophe

- Where: `tests/cli.rs:11725-11738`.
- Problem: The test only expects shell quotes around the script path
  when it contains a space. An apostrophe also needs quoting.
- Reproduce: Copy the worktree files to a directory named `O'Brien`.
  Run `cargo test --locked --offline --quiet --test cli
  loop_renamed_commands_refuse_without_work -- --exact`. It fails at
  line 11734. The printed command quotes the path and the `rock'n'roll`
  argument correctly, but the assertion expects an unquoted path.
- Expected: The test passes and still checks that the `Next:` command
  keeps the script path and the argument.

## Verified claims

- Round 02 D1: `tests/cli.rs:11822-11833` checks both registries before
  and after the retry with an empty `BLT_DIR`. It caught a mutant that
  omitted the empty value. The unset case is `lead-1`.
- Round 02 D2: `tests/cli.rs:11838-11870` checks the retry with the old
  copy on `PATH`. It caught a mutant that printed the resolved `PATH`
  copy instead of the script that ran. The caller cases are `lead-2`.
- Round 01 D1: `tests/cli.rs:11775-11802` checks a literal `~` path
  against a second registry. It caught a mutant that let the shell
  expand `~`. A probe with a space and apostrophe in `BLT_DIR` also
  passed. The line break case is `lead-3`.
- New commands: `tests/cli.rs:8076-8083,8125-8130,31239-31251` checks
  the role starts and stored names. Mutants that ran the designer for
  `arch` and skipped the navigator start for `nav` both failed.
- Sessions: `tests/cli.rs:13607-13618,12720-12739` checks `design` and
  `arch`, the stored names and the `arch` prompt. Both tests caught a
  mutant that used the designer for `arch` in their session form.
- Old names: `tests/cli.rs:11671-11743` checks the refusals, the next
  commands, and no work. It caught a mutant that claimed the issue
  before printing the same refusal. See `lead-4` for a test path case.
- Stored roles and notes: `tests/cli.rs:8942-8964` checks old role
  notes, the next step and the stored claim. It caught a mutant that
  ignored the pending `architect first:` note. The session tests also
  check stored session names.
- Help and guides: `tests/cli.rs:17840-17968` passed. The diff and
  `git grep` in `loop`, `README.md`, `CONTRIBUTING.md` and `site` show
  no old commands; the stored navigator marker and index text remain.
  No mutant: help and guide text.
- No `Contract notes:` IDs in `blt show B143`; the handoff says `None`.
- `cargo test --locked --offline --quiet --test cli loop_renamed_command`
  passed all 4 tests in the copy before the mutants. `sh -n
  loop/bin/loop`, `git diff --check` against the base, `cargo fmt --all
  -- --check`, and `cargo clippy --locked --offline --all-targets
  --quiet -- -D warnings` passed. `cargo test --locked --offline
  --quiet` and `cargo +1.89 test --locked --offline --quiet` each
  passed all 380 tests in the worktree. No mutant for the gates.

## Not verified

None.
