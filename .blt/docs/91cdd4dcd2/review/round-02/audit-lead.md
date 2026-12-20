# Audit: B226, round 02 (lead)

## Verdict

changes needed

## Code state

Matches round 02: HEAD `b137fc4f975c181367a936b760c7af430820e0d2`, diff `3fbbc5700c19`, untracked `e69de29bb2d1`.

## Findings

### lead-1 (P1) A failed command leaves some writes in place

- Kind: forced failure
- Where: `src/loop/cruise.rs:1085-1137`
- Problem: The command writes the queue and new issue state before it stages any live profile change. It also publishes each profile change before clearing that issue's waits. A later write error can leave all or part of a refused choice in use. This is the write-error case group from round 01 D3 and point 17.
- Reproduce: With B1 and B2 in a live run and B3 approved, block B2's `run.loop-tmp` with a directory and run `navigate cruise B1 B2 B3 --profile two`. Exit 2, but B1's `roles` and `run` changed and B3 was in `queue` with a new `roles` file. In a one-ID run, block B1's `engine.loop-tmp` and run `navigate cruise B1 --profile two`. Exit 2, but `roles` and `run` changed while `engine` did not.
- Expected: A write error leaves the queue, roster, touched issues and waits as they were. A successful command applies the whole choice and clears the old waits.

### lead-2 (P1) A kill between replaces splits the choice

- Kind: forced failure
- Where: `src/loop/cruise.rs:627-674,1117-1132`
- Problem: Two `rename` calls publish `roles` and `run` in order. Error rollback does not run when the command dies. This is the interrupted profile change case in the architecture.
- Reproduce: Run B1 on `one` with `sessions={"claude":1}`. Run `navigate cruise B1 --profile two` with `two` set to Codex and `sessions={"codex":2}`. In a stub run on Linux, `strace -f -e trace=execve,rename -e inject=rename:delay_enter=4s:when=2` held the second rename. Kill the command as soon as `roles` shows `# choice profile two`. Kill and restart the engine. `Issues:` shows `profile two` and the table has `dev codex`, but `run` still says `profile=one` and `sessions={"claude":1}`.
- Expected: After restart, the shown choice, role table, profile and limits are all from the old state or all from the new state. Both round limits stay the same.

### lead-3 (P1) A concurrent stop makes a requested ID disappear

- Kind: normal use
- Where: `src/loop/cruise.rs:920-975,1142-1166`
- Problem: The locked recheck handles add to change but not change to add. It makes a `Changed` outcome with no change plan or output for the ID. This is the stop case of round 01 D2.
- Reproduce: Keep B1 running and B2 in the queue. Hold B1's issue lock so `navigate cruise B1 B2 --role dev=b` waits after it reads both IDs. Run `navigate cruise stop B2`, then free the lock. The first command exits 0, changes B1, and neither adds B2 nor reports an outcome for B2.
- Expected: Plan from queue membership under the locks. Add B2 if it can be added, or refuse the whole command with no changes. Do not silently skip B2.

### lead-4 (P1) A role-only change accepts a table with a missing required role

- Kind: forced failure
- Where: `src/loop/session.rs:449-474`; `src/loop/cruise.rs:1020-1032`
- Problem: The check accepts any nonempty set of rows with known role names. It does not check for all required roles. This is the partial table case of round 01 D4.
- Reproduce: While B1's stub dev runs, remove its `lead` row, leaving all other rows as written by cruise. Run `navigate cruise B1 --role dev=b`. Exit 0 and `Changed: B1`; the new table still has no `lead`.
- Expected: Refuse a role-only change on an incomplete table and leave the bytes as they were. Gate and extra rows are not required.

### lead-5 (P1) A valid profile name breaks the next role-only change

- Kind: normal use
- Where: `src/loop/session.rs:286-327`; `src/loop/cruise.rs:1020-1032`
- Problem: A profile name is written as raw text in a line of the roles file. A name with a line break adds a line that is not part of any role. This is another profile name case for round 01 D5 and point 2.
- Reproduce: Name an alternate profile `two\nnight` in JSON. Supply the name, with a real line break, to `navigate cruise B1 --profile NAME`. The command prints `Changed: B1`. Then run `navigate cruise B1 --role lead=a`. It exits 2 and says the roles of B1 are not valid. No outside tool wrote the roles file.
- Expected: All valid profile names stay intact in state and do not add role rows. A later role-only change keeps the selected profile and works.

### lead-6 (P2) Add and change disagree on the run's default profile

- Kind: normal use
- Where: `src/loop/cruise.rs:803-805,999-1008`
- Problem: Add compares with the saved default. Change compares with the default in the current file. The `Issues:` line then uses two meanings of default in one run. Points 7, 10 and 15 use the run's default.
- Reproduce: Start with default `one` and B1 in the run. Edit only `supervisor.default` to `two`. Run `navigate cruise B1 B3 --profile two` with B3 not yet queued. Both use `two`, but only B3 shows `; profile two`. B1 shows no choice.
- Expected: Use the saved run default name to decide whether either row needs a choice. Read entries and session limits from the current file when `--profile` is used.

## Verified claims

- D1 and D14: `tests/cli.rs:67154,68580` check work, live cruise and ended cruise install refusals. An add probe used a saved default whose dev was an uninstalled `pi`: an add with no option or an unrelated role was refused with the queue unchanged; an add with `--role dev=b` worked. No D1 mutant because of the probe. Mutants that skipped the effective install check for the named option in work and at a new cruise start were both caught. The latter test got past the live refusal and failed at the ended run refusal.
- D2: `tests/cli.rs:68768-68786` checks add to change under the lock, the kept sessions and the other roles. The mutant that returned `Already in the run:` after the locked add race was caught. The reverse race failed in a probe (lead-3).
- D3: `tests/cli.rs:68825-68864` checks a blocked staging write, a good profile change and a later restart. The independent write-error and kill probes found the cases in lead-1 and lead-2. No mutant for this group because of the probes.
- D4: `tests/cli.rs:68872-68948` checks missing, empty, foreign and unreadable tables and checks that a good change keeps `lead`. The incomplete table probe failed (lead-4). No mutant for this group because of the probe.
- D5: `tests/cli.rs:68972-68993` checks that `""` works as a saved default after restart; `tests/cli.rs:68446` covers no default. The mutant that read an empty saved name as no default was caught. A different valid profile name failed in a probe (lead-5).
- D6 to D9: `tests/cli.rs:66922-67120` checks the `Agents:` rows and both named-agent file and install problems, plus both `audit.extra` error paths. Dropping the control-character check was caught at `tests/cli.rs:67018`. No other mutant here: these checks cover the display and error text.
- D10: `tests/cli.rs:68037-68068,68096-68114` checks that the two old sessions can finish and the override keeps only `audit-2`, in the stated order. Keeping `audit-3` was caught at `tests/cli.rs:68047`.
- D11: `tests/cli.rs:67612-67616` checks that an explicit profile on an add still uses `--rounds 8`. Using the profile limit of 9 instead was caught.
- D12: `tests/cli.rs:67854-67980` checks the next entry and the old session's mark after a choice change. Ignoring model was caught by the missing `m2` start; including peak hours was caught by the wait for `no agent left` as the peak-only entry kept starting.
- D13: `tests/cli.rs:69031-69046` checks the exact closed line and unchanged roles. No mutant: the test checks the line and the skip of an already closed ID.
- The full suite also covers the prior text and behavior tests (including the prepare window and the question stop). No contract note in the handoff needs a verdict.
- `cargo fmt --all -- --check`, native and `x86_64-pc-windows-msvc` `cargo clippy --locked --all-targets -- -D warnings`, and `git diff --check` all exited 0. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` both exited 0 (945 passed, 1 ignored each). Probes and mutants ran only in a scratch copy; git status in the issue worktree was unchanged.

## Not verified

- No Windows runtime test or power cut test. The kill probe stopped a process on Linux, not the host.
