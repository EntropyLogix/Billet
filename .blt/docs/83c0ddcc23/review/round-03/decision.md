# Decision: B143, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Keep the registry when BLT_DIR was unset

- Change: Make the next command use no override when the old command had
  no `BLT_DIR`. Keep set values, including an empty value, as before.
- Where: `loop/bin/loop:179-181` and the refusal tests. Accepts `lead-1`.
- Done when: With another registry exported, run the old command through
  `env -u BLT_DIR`. It changes neither registry. Run the `Next:` line in
  the same shell. It claims only the issue in the current project. The
  empty and literal `~` tests still pass.

### D2 (P1) Name the script that refused the old command

- Change: Print the absolute path of the copy that ran in the refusal's
  `Next:` command. Do not rely on the caller's `PATH` or command cache.
- Where: `loop/bin/loop:172-185` and the refusal tests. Accepts `lead-2`.
- Done when: With an old copy on `PATH`, use a one-command `PATH` override
  to run the old name on the new copy. Replay `Next:` without the override
  and check that the new copy starts the role. The old name does no work.
  The earlier test with the old copy on `PATH` still passes.

### D3 (P1) Print one line for the replacement command

- Change: Keep literal values in the refusal, including line breaks,
  without adding physical lines to the `Next:` command.
- Where: `loop/bin/loop:153-161,179-185` and the refusal tests. Accepts `lead-3`.
- Done when: A test sets `BLT_DIR` to a registry path with a line break.
  The old command changes no files. Running just the `Next:` line with
  `sh` claims the intended issue.

### D4 (P1) Test the refusal with a quoted script path

- Change: Check that the printed command keeps the script path and
  the `rock'n'roll` argument without assuming that only spaces need quotes.
- Where: `tests/cli.rs:11725-11738`. Accepts `lead-4`.
- Done when: `loop_renamed_commands_refuse_without_work` passes in a
  checkout named `O'Brien` and in the normal worktree. The README gates
  pass in the normal worktree.

## Rejected points

None.

## Decided by the person

No change to the contract or scope was needed.

## Sources

- `blt show B143`
- `handoff.md`
- Round 01 and 02 `decision.md`
- `audit-lead.md` (the only audit report this round)
