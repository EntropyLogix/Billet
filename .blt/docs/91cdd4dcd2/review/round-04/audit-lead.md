# Audit: B226, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `b137fc4f975c181367a936b760c7af430820e0d2`,
diff `93199df3f8dd`, untracked `e69de29bb2d1`. Read the diff from its
base with `main`. The worktree did not change in the probes. The main
checkout's stats file changed while other work ran.

## Findings

### lead-1 (P1) A waiting add uses the settings of a run that ended

- Kind: normal use
- Where: `src/loop/cruise.rs:643-646,674-692,1003-1008,1247-1251`.
- Problem: D4, case group: replace the run while an add waits. The add
  reads the saved defaults before it takes its issue locks. Both checks
  after the locks can see a live run without seeing that it is a different
  run. The command then joins the new queue with the old profile, limits
  and roles. A command that only changes a choice also uses the old
  default name to decide whether to show a choice.
- Reproduce: Start B1 with default `one` (Claude, two rounds, two Claude
  sessions). Take B2's issue lock; start `navigate cruise B2` and wait
  for it to block. Stop B1, wait for the end, change the loop default to
  `two` (Codex, six rounds, three Codex sessions) and start B3. Free B2's
  lock. The add prints `Added: B2`, and the queue has B3 and B2, but B2's
  `run` has `profile=one`, a Claude dev row, `limit=2` and the old cap.
  Both runs in the probe even had the same `started` time.
- Expected: Check the choice against the run that takes the issue.
  Replan from that run and use its defaults, or refuse without a write.

### lead-2 (P1) Finishing a run drops an issue just added back

- Kind: normal use
- Where: `src/loop/engine/driver.rs:273-301`.
- Problem: D4, case group: add an ID still known to the finishing driver.
  The driver sees that the old issue is stopped. At the last queue check
  it looks only for IDs it has not seen. The same ID can be back in the
  queue with new state, so the check can end a run that still has work.
- Reproduce: Start a run with just B1. Pause `cruise stop B1` after it
  writes `state=stopped` and before it locks the queue to remove B1.
  Let the driver see the stopped issue, then pause it before its final
  queue lock. Let stop finish and run `navigate cruise B1` again. It
  reports `Added: B1`. When the driver goes on, it writes `end` and
  `Run ended: 0 issues: 0 closed, 0 stopped` although the queue is `B1`
  and B1's state is `running`. The probe used `strace` to delay the lock
  calls; neither command failed.
- Expected: Recheck current state, not just the ID, at the end check.
  The added issue stays in a live run and starts its next role.

### lead-3 (P1) A reader of old events removes a new run

- Kind: normal use
- Where: `src/loop/cruise.rs:392-398,406-415,1228-1231`.
- Problem: D4, case group: an old wait or read deletes a run by path
  after the path has been used for a new run. The cleanup has no run
  check and takes no queue lock. The handoff names both cleanup paths.
- Reproduce: Leave an ended run with enough events to fill an output
  pipe. Start `navigate cruise` without an ID and wait for the reader
  to block printing the old events. In a second command start B4 and
  check that it prints `Added: B4` and writes B4 to the queue. Drain the
  old reader's pipe. The reader exits with code 0 and deletes the new
  `queue` and `settings`; B4's issue state still exists. A new wait call
  now refuses with usage.
- Expected: Reading or cleaning an ended run affects only that run.
  B4's queue, settings and next start stay intact.

### lead-4 (P2) Tests miss an error from a role taken out of the choice

- Kind: normal use
- Where: `src/loop/engine/driver.rs:859-879`; `tests/cli.rs:68000,68134`.
- Problem: Test proposal for point 11. The gate-off test lets the old
  gate finish without an error. It does not check the path that avoids
  a `failed` stop after a role is taken out.
- Reproduce: Remove the `!role_present` guard in `process_completed`
  from a copy. The gate-off test still passes.
- Expected: End a gate or an extra auditor with an error after it is
  taken out. Check that this gives no `failed` stop. No change to the
  verdict for this test gap.

### lead-5 (P2) The choice reset test misses a new add in a live run

- Kind: normal use
- Where: `src/loop/cruise.rs:834`; `tests/cli.rs:68229-68280`.
- Problem: Test proposal for point 13. The test adds the issue after
  the whole run ends. It misses the live add path.
- Reproduce: In a copy, keep the old choice marker for a live add with
  no options. The test passes. In a probe, start B1 and B2 with
  `--role dev=b`, stop only B1, and add it back with no options. The
  copy still shows `; dev=b`, though its actual dev is Claude. The
  handoff code gives the right result in this probe.
- Expected: Test the reset while B2 keeps the run live as well. No
  change to the verdict for this test gap.

### lead-6 (P2) A work restart still needs the roles link

- Kind: forced failure
- Where: `src/loop/work.rs:321-324`; `src/loop/session_state.rs:635-647,656-683`.
- Problem: Proposal outside the D3 cruise change. The handoff says
  `roles` is only a link for people, but `work` still checks for it
  before attaching.
- Reproduce: Start `work B1 --role dev=b` in a new issue. Delay the
  rename of `roles.loop-link` with `strace` and kill the command after
  its `run` rename. `run` holds Codex and says `state=running`, but
  `work B1 --role dev=a` prints `Run: new` and saves Claude.
- Expected: Attach using the combined file when it exists. No change
  to the verdict for this new kill case.

### lead-7 (P3) A refused link stage leaves its earlier temp file

- Kind: forced failure
- Where: `src/loop/session_state.rs:576-595`.
- Problem: Proposal for the Unix link stage. An error removing the
  temp link takes a return path that skips temp cleanup.
- Reproduce: Start from a plain `roles` file and put a directory at
  `roles.loop-link`. Run a live profile change. It fails and leaves
  `run.loop-tmp` behind. The published `run` is unchanged.
- Expected: A failed stage removes the temp file it made. No change
  to the verdict for this new failure case.

## Verified claims

- D1 and D2: the tests at `tests/cli.rs:69531,69611` passed. They
  check prior state by bytes, the queue, kept events and a later
  successful run. A separate `strace` probe forced `EIO` on the third
  rename of a live two-issue change, after B1's `run` and `engine`
  were replaced. Both `run` files, queue and roster were restored.
- D3: `tests/cli.rs:69683` passed, including the check of the next
  agent. I also killed an actual change between its `run` and `roles`
  renames. A new wait showed `; profile two` with the old `roles`
  file still in place. The new `run` had the new dev and sessions,
  and the old `limit=2` and `audits=2`.
- D4: `tests/cli.rs:69740` passed for an add to a run that ends with
  no replacement. Same-ID add and add/stop tests at `68708` and
  `69239` passed. The other ways to overlap commands in lead-1 through
  lead-3 fail.
- D5 through D7: `tests/cli.rs:69803,69864,64634` passed. They check
  the full default name and choice markers, refusal before any add
  with a bad saved table, and a real wait on the old session cap.
  `chmod 000` on `default.table` also refused before a write.
  `tests/cli.rs:68887,69324` check a bad or partial issue table.
- Points 1 to 5: `src/loop/config.rs` and `src/loop/receive/audit.rs`
  agree for single named entries. `tests/cli.rs:66937,67169,67355,
  68434,68503,68595` check fields, name rules, paths, known and
  missing names, the `Agents:` part, the old file form, and what
  each command runs or refuses.
- Points 6 to 10: `tests/cli.rs:67169,67355,67415,67502,67637,
  68000,68134,68461,69443` check the choice for each ID, a saved
  default and no default, per-issue limits, role changes and
  replacement by `--profile`. Read the contract audit role lookup
  in `src/loop/engine/driver.rs:1710` and the limit writes in
  `src/loop/cruise.rs:951-973`. Lead-1 applies to points 7, 8 and 10.
- Points 11 to 16: `tests/cli.rs:67637,67718,67822,67869,68000,
  68134,68229,68461,68543,69021,69443` check active and waiting
  sessions, the start window, limit marks, a removed or added
  optional role, a closed issue, restart and re-add, and row and
  header text. `tests/cli.rs:67169` checks the work header and
  keeping the running choice. A live re-add probe also passed.
- Points 17 to 20: `tests/cli.rs:16120,67169,68281,68595` check
  usage, option checks, two good IDs plus one bad ID, saved unread
  events, install checks and refused run flags. Read the changed
  usage snapshots and the diff in `loop/README.md`, `loop/SKILL.md`,
  `loop/roles/navigator.md` and `loop/roles/config.md`. Old-run
  and peak-hour tests passed. No new code comments.
- Files (missing, unreadable, foreign, empty): checked by a probe
  for the unreadable saved table and by the named bad-state tests
  for the other cases. Command failure in the middle: checked by
  a probe (failed rename and rollback). Parallel work: checked by
  a probe for two calls in one run, a run replaced, and a stop and
  add-back; changes on `main` are not used to choose roles.
- Repository: checked by a probe in a project with a nested Git
  checkout. Submodules, Git renames and long histories are not
  used here: the choice writes go to the project state, not to
  Git paths or commits. System: checked by a probe with a 120-byte
  project path part on Linux and Git 2.43.0; Windows clippy passed.
  A second Git version and a case-folding disk were not used.
  Run started again or stopped in the middle: checked by a probe
  (actual kill between replaces; stop and add-back).
- Tests caught these mutants: skip named-entry checks (1), allow
  space (2), drop named dev rows (3), omit list index (4), omit
  install checks for named agents (5), keep old extras or keep the
  gate row (`work` caught the latter) (6), save the first explicit
  profile as the default (7), drop the new session cap (8), reset
  an attached work run (9), drop earlier role choices (10), drop
  effort from the limit mark (11), print `Already in the run` for a
  closed ID (12), accept a repeated name (`work` caught it) (17),
  accept `--allow-peak` in a live run (18). The launch recheck
  mutant (11) started the old `dev claude B1`; the test waiting for
  Codex hit the 100-second audit limit instead of finishing.
- The tests also caught these D1 to D7 mutants: ignore an aside
  rename error, read ended events before a new start can pass,
  prefer `roles` to `run`, skip the live-run checks, leave the
  default name raw, skip saved-table validation, and drop the
  split old session cap (also point 19). The removed-role and
  live re-add mutants that passed are lead-4 and lead-5. No mutant
  for the text-only points 14 to 16 and 20.
- The eight named handoff tests passed in a direct run. `cargo fmt
  --all -- --check`, `git diff --check`, host and Windows clippy
  with `-D warnings`, `cargo test --locked --quiet` and
  `cargo +1.89 test --locked --quiet` passed. There are no contract
  note IDs to check. No other auditor report was present.

## Not verified

- No runtime test on Windows, macOS or a case-folding file system.
- The one peak-hour wait-line failure noted in the handoff did not
  recur in either full run. No cause was proved.
