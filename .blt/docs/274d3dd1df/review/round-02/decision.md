# Decision: B268, round 02

## Verdict

changes needed

## Changes

### D1 (gate-1, P1) Remove shared notes from the channel paths

- Place: `src/loop/navigate.rs:2492` (`print_shared_start`), `src/loop/cruise.rs:1135`
  (`ended_run_read`), `src/loop/navigate.rs:519` (`shared_dir_for_root`).
- Change: shared notes must never read or write the channel, print a
  shared-messages section, or create `DIR/channel/` files, writer state,
  locks or a machine ID. Start/load and ended cruise must use only the
  configured channel directory, and nothing channel-related is written when
  `channel` is not set. Update the old assertion at
  `tests/cli.rs:81073-81081` that expects `--- shared messages ---` and
  `Unread foreign messages: 2` on load.
- Proof: a fresh project with only `navigate shared DIR` and no `channel`,
  then `navigate` start and `navigate load`: no shared-messages section, no
  `DIR/channel/`, no `STATE/blt-loop/machine-id`, no writer state/lock; an
  ended cruise with a separate channel reads the channel directory, not the
  shared directory.

### D2 (gate-2, P1) Do not show own `person, through` messages

- Place: `src/loop/navigate/channel.rs:525-528`.
- Change: for the reader's own writer, select only messages with
  `by == "person"`; own `person, through` and own navigator messages are not
  selected. Other writers still see `person, through`.
- Proof: navigator A runs `say --person TEXT`, then A's `inbox` and `start`
  show nothing of that message; B's `inbox` shows
  `person, through NAME (TIME): TEXT`; A's own `person` message still shows
  at A's next `inbox`.

### D3 (gate-3, P1) Make load read and print the channel section

- Place: `src/loop/navigate/save.rs:2401-2402`, `src/loop/navigate.rs:2275-2276`.
- Change: load must call the same channel start/output path as start, print
  the `--- channel ---` section with `Channel:`, `Writers:` (other writers),
  `Not read:` and unread messages, consume and mark read the messages, set
  `seen`, and print the `Listen: always` line when set. It must not use
  shared notes for this (D1).
- Proof: with a configured channel and unread messages, `navigate load`
  prints the section, marks the messages read, sets `seen`, and a following
  `inbox` is empty; with `listen always`, load prints `Listen: always; start
  now in the background: LOOP navigate inbox --wait` (or cruise form when a
  cruise run is active).

### D4 (gate-4, P1) Write read marks only after output succeeds

- Place: `src/loop/navigate/channel.rs:553-565, 649-661` and all callers of
  `collect`/`with_unread`/`with_unread_info`.
- Change: collect and show messages first; write the new read marks only
  after the output write succeeds. On a failed or broken output write, leave
  read marks unchanged and return the error as now.
- Proof: close the read end of an `inbox` stdout pipe; command exits with the
  output error and the next `inbox` shows the same message again; the same
  for `inbox --wait` and start/load output errors; add the regression test
  back.

### D5 (gate-5, P1) Ignore non-writer names and never panic on a name

- Place: `src/loop/navigate/channel.rs:403-431, 462`.
- Change: read only files whose basename is a valid writer ID plus
  `.json`/`.jsonl` (except the old `channel.jsonl`/`channel.json` rule as
  needed); ignore every other name in `DIR/channel/`. Never slice a name or
  hash by a fixed byte index without checking its length.
- Proof: `copy.json`/`copy.jsonl` in `DIR/channel/` are ignored by list,
  inbox, start and say; `a.json`/`b.json` with the same project and machine
  do not panic (`navigate channel`, `navigate` exit 0 and list no ghost
  writer); add tests for stray files and short names.

### D6 (gate-6, P2) Use the shortest distinguishing hash prefix and distinct IDs

- Place: `src/loop/navigate/channel.rs:433-468`.
- Change: for writers with the same project name and same machine name,
  compute the shortest prefix of the hash (at least 3 characters) that
  tells them apart. If the hash suffix is identical (old and new machine ID
  for one checkout), use enough of the full writer ID or another distinct
  form so two writers never share a display name.
- Proof: synthetic writers `linux-aaa.3f9a2c` and `linux-bbb.3f9b1d` show
  different names with a prefix longer than 3 characters (`3f9a` vs `3f9b`,
  or the shortest that works); after removing `machine-id` the old and new
  writers of one checkout show different names; add tests for both.

### D7 (gate-7, P2) Read the system host name

- Place: `src/loop/navigate/channel.rs:84-93`.
- Change: get the machine name from the OS host name on Linux and macOS
  (and `COMPUTERNAME` on Windows), not from the optional `HOSTNAME`
  environment variable.
- Proof: `env -u HOSTNAME` still writes the real host name in
  `WRITER.json.machine`; on Windows `COMPUTERNAME` is used; add a test for
  the machine field.

### D8 (gate-8, P2) Apply the first-use 20-message rule on any first command

- Place: `src/loop/navigate/channel.rs:466-483, 681-686, 693-702`.
- Change: a new writer's first message-reading command applies the last-20
  rule and prints `N older messages not shown`, even if `say` or the list
  command already created `WRITER.json`; keep a clear first-use marker or
  mark older messages read at first use so later start/inbox cannot show all
  old messages.
- Proof: channel with 25 messages; new checkout runs `say` first then
  `inbox`, and another runs `navigate channel` first then `inbox`: both show
  the last 20 and `5 older messages not shown` (or the correct count), and
  skipped messages are marked read; add tests.

### D9 (gate-9, P2) Print bad-line warnings from the list command

- Place: `src/loop/navigate/channel.rs:693-715`.
- Change: `navigate channel` must emit the bad-line warning line that names
  the file and line, as inbox/start do, while still showing other writers
  and counts.
- Proof: append `broken` to one writer's JSONL; `navigate channel` prints the
  `Warning: PATH line N: ...` line (stdout or stderr), still lists other
  writers; add a test asserting the warning names file and line.

### D10 (gate-10, P2) Choose cruise --wait in the `Listen: always` line

- Place: `src/loop/navigate.rs:2382-2387`.
- Change: print `LOOP navigate inbox --wait` normally and
  `LOOP navigate cruise --wait` when a cruise run goes on. Add the same line
  to load (D3).
- Proof: start/load with `listen always` and no cruise run print the inbox
  form; with an active cruise run they print the cruise form; add tests for
  both forms.

### D11 (gate-11, P2) Add every `Done when` test case

- Place: `tests/cli.rs` (new tests; do not gut the existing one).
- Change: write tests for every case listed in gate-11 and in the issue
  `Done when`, including: two and three projects; settings alone/together,
  `config --show`, refusal Next lines with other projects' DIRs, start
  not-set line in its two cases and absent otherwise; machine ID once,
  shared across projects, new after removal; listening/not listening after
  end and kill for both waits; read marks/counts and own `person` vs
  `person-through`; `say`, list and start output and all item-5 names; order
  and older-time-late message; unknown fields in both files; broken writer
  JSONL/state rules and warnings; all three signatures and `--allow` rules;
  old `channel.jsonl` and old read positions; first use over 20 and later
  writer; two waits of one writer and one message (inbox and cruise);
  concurrent first commands give one machine ID; many concurrent `say`
  processes lose nothing and number 1..N per writer; Windows coverage.
- Proof: each named case runs and fails if that behavior breaks; full CLI
  and prompt test suites pass.

### D12 (gate-12, P2) Restore the old checks that still hold

- Place: `tests/cli.rs` deleted lines from
  `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` and
  `loop_navigator_shared_setup_refusal_config_and_compatibility`.
- Change: bring back the still-valid checks listed in gate-12: broken pipe
  read marks, invalid say text, wait lock behavior and immediate unread
  return, wait race with a competing reader, concurrent says no loss and
  distinct sender IDs/per-writer numbers, parallel shared topic edits,
  shared notebook no-commit/fake-git/clean-repo checks, and the navigator
  `talk is ask` refusal with `Next: say --allow`.
- Proof: those tests exist and pass; each still catches a regression in its
  rule.

### D13 (gate-13, P2) Make the unknown-state-field test deterministic

- Place: `tests/cli.rs:83689-83706`.
- Change: edit the state file of the writer that `run(&proj_a, ["say",
  "keeps state"])` will rewrite (match the writer ID/state path for
  `proj_a`), or edit both writers' states, and assert the rewritten state
  still has the unknown field.
- Proof: the mutant that drops unknown fields when `write_state` rewrites a
  state file fails the test; the unmutated code passes.

### D14 (gate-14, P2) Correct README, navigator role text and help forms

- Place: `loop/README.md:837-865`, `loop/roles/navigator.md:41-46`,
  `src/loop/help.rs:190`, `src/loop/text.rs:103-104`,
  `tests/snapshots/usage.json`.
- Change: remove the claims that shared notes show unread messages or that
  the shared inbox is `navigate inbox`; describe the separate channel and
  `say --person`. Add the item-9 rule to the navigator role text: the
  signature is no proof, both person forms are a wish or information from
  the person, never permission for push/release/remove/approve, and those
  permissions are given in the navigator's own session. Add
  `say --person TEXT` to the `navigate say` help entry and internal usage
  forms and update snapshots.
- Proof: read the named documents and run the help/usage snapshots; they
  show the new channel wording and `--person` form, and the navigator role
  text contains the no-proof/own-session rule.

### D15 (gate-15, P3) Exclude the own writer from the start/load Writers line

- Place: `src/loop/navigate.rs:2360-2370`.
- Change: the start/load `Writers:` line lists only other writers, with the
  same facts as the list; `navigate channel` still lists all writers with
  `(you)`.
- Proof: two writers; start as one shows only the other in `Writers:`;
  `navigate channel` still shows both and `(you)` on own.

### D16 (gate-16, P3) Mark unset listen value in `config --show`

- Place: `src/loop/config.rs:2344-2349`.
- Change: show `Listen: start (not set)` when the key is missing, and
  `Listen: start` or `Listen: always` when set, as `Shared notes:`/`Talk:`
  do.
- Proof: default loop file shows `Listen: start (not set)`; after
  `navigate listen always` it shows `Listen: always`; snapshots updated.

### D17 (gate-17, P3) Update seen and hold the listen lock in cruise waits

- Place: `src/loop/cruise.rs:730-755, 836-875, 1188`.
- Change: both cruise wait paths write `seen` at wait start and end and hold
  the listen lock for the whole wait, including the ended-run wait path.
- Proof: with existing writer state, start an active or ended `cruise --wait`;
  `WRITER.json.seen` changes at start; `navigate channel` from another
  project shows `listens now` while it runs and not after it ends or is
  killed.

### D18 (gate-18, P3) Record or fix the Windows-target check

- Place: `tests/cli.rs:80075` (pre-existing on main), handoff `Checks run`.
- Change: run `cargo clippy --locked --all-targets --target
  x86_64-pc-windows-msvc -- -D warnings`; either fix the unrelated
  `git_repo`/`#[cfg(unix)]` test line so it passes, or record it as an
  unrelated problem with its exact error and that it is also on `main`, and
  put the Windows check result in the handoff.
- Proof: the Windows clippy command has a recorded result (pass, or the
  exact pre-existing failure and comparison with main) in the handoff.
