# Decision: B129, round 13

## Verdict

changes needed

## Changes

Use `audit-lead.md` of this round only. All nine findings are accepted.
Stage 3 stays open. Do not start stage 4 or commit this stage as accepted.

### D1 (P1) Keep writes whole when calls overlap or stop

- Change: address lead-1 and lead-2. Do not let a write based on old
  notes replace a newer index, or an old loop file replace a new
  entry for another project. A navigator read must not see half a
  write. A new call after a stopped write must see the old state or
  the full change, with no stray temp files.
- Where: navigator batch, notes reads and `place` loop file reads
  and writes in `src/loop/navigate.rs`.
- Done when: force the two `topic` calls and the two `place` calls
  from the audit to overlap. Both changes stay, or a refused call
  leaves no change. Stop a call after the new topic file is put in
  place and before the index rewrite. A new call works without
  manual repair. Tests do not rely on a timing race.

### D2 (P1) Keep old files on a late write failure

- Change: address lead-3 and lead-9. A refusal after the first
  replacement must keep the previous files, permissions and links.
  A late index failure for a new topic leaves no topic or temp file.
- Where: `src/loop/navigate.rs` batch and the E3 cases in
  `tests/cli.rs` and `tests/golden/loop/navigate/`.
- Done when: after the first replacement, force the index change
  to fail. A `decide` test checks old bytes, mode and a hard link;
  a `topic` golden checks the old index and file list, and that
  the notes still work. A mutant that skips removing the new topic
  on undo fails the test. Keep the early failure checks as well.

### D3 (P1) Refuse when a topic directory cannot be read

- Change: address lead-4. Treat a failed read of the topic list as
  a read failure for the proposed change, not as an empty list.
- Where: topic collection and index preparation in
  `src/loop/navigate.rs`.
- Done when: with one old topic and mode `0300` on `topics/`,
  `navigate topic next` names the unreadable path and changes
  no files. An empty readable folder still works.

### D4 (P1) Do not read a named pipe as old loop file content

- Change: address lead-5. Keep `v1.5.0` behavior for `place` when
  the loop file path is a named pipe: do not wait for a pipe writer.
- Where: `src/loop/config.rs` and the old-file read in
  `src/loop/navigate.rs`.
- Done when: a Unix test with no writer ends in bounded time and
  matches `v1.5.0` in exit code, output, loop file and notes.

### D5 (P1) Read JSON with a UTF-8 BOM

- Change: address lead-6. Both config reads accept the UTF-8 BOM
  case accepted by `v1.5.0`.
- Where: `src/loop/json.rs`, its config callers and recorded
  navigator goldens.
- Done when: one case for config and one for the loop file replay
  with the same result as the release, including files set by
  `navigate place`.

### D6 (P1) Use the registry root for relative loop file paths

- Change: address lead-7. A relative `XDG_CONFIG_HOME` uses the
  registry root, not the caller's directory, as its base.
- Where: navigator settings and loop file reads and writes.
- Done when: a recorded Unix golden runs `navigate place notes`
  from `sub/` with `XDG_CONFIG_HOME=rel`, puts the loop file in
  root `rel/`, and reads the same setting from the root. Keep the
  printed path as in `v1.5.0`.

### D7 (P1) Check every thread ID before a move writes

- Change: address lead-8. Apply the thread number limit to every
  ID needed for a move. Refuse before any write if the whole set
  will not fit.
- Where: `next_thread` and `move_topic` in `src/loop/navigate.rs`.
- Done when: the case with two source IDs and last target ID
  `T9223372036854775806` refuses with the E3 read error, keeps
  the old files and leaves no temps. Test the last move that fits.

Run the stage 3 gates of round 12 D1 again, with the named CI run
on the same tree. List the reasons for any new written goldens.

## Rejected points

| Point | Reason |
| --- | --- |
| Shell name check and post-write index read need a Rust tool-failure case | The name check is in memory. `decide`, `open` and `done` build the index in memory before putting files in place. Test real read and late write failures, not faults of tools that no longer run. |

## Decided by the person

No contract point changed. The port keeps 1.5.0 behavior except for
the agreed E1-E6 points. D1-D3 and D7 apply the existing E3 rules.
D4-D6 restore parity. Stage 3 stays in rework under Q3.

## Sources

- `blt show B129` (Done when 2-4, Q3, QA, QB, navigator notes).
- `architecture.md` (P5, G2-G7, E1, E3, E4, stage 3).
- `review/round-12/decision.md`, `review/round-13/handoff.md`,
  `review/round-13/audit-lead.md`, and CI run `48595358884`.
