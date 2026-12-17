# Contract audit: B190

## Verdict

changes needed

## Findings

### CA1 (P2) Notes signed by `navigator` are not read as preparation or contract audit answers

- Owner: architect
- Where: design decisions 6 and 10, V3 (`prepare`, `one-more-audit`,
  `go-to-dev`); architecture decision 8 ("The note parser in `status.rs`
  still reads the old form").
- Problem: in cruise, `answer` writes its note `--by navigator` (decision
  6). Today the parsers read only notes by `supervisor`:
  `status::preparation_note` (`src/loop/status.rs:108-114`,
  `who == "supervisor"`), `RunState::contract_audit_decision`
  (`src/loop/session_state.rs:296-320`) and `contract_audit_limit`
  (`src/loop/session_state.rs:368-384`). A cruise `prepare`,
  `one-more-audit` or `go-to-dev` answer has no effect, and the engine
  stops again at the same stop. Decision 10 also says the navigator note on
  B190 "stays usable"; it is not read today (`blt-loop status B190` shows no
  preparation), and its text (`architect by the designer's advice`,
  `Review: lead Opus, extra auditor Devin`) does not match
  `review_role::prepared_for` (`src/loop/review_role.rs:515-525`): the
  architect part gives `not reviewed, not asked`, and no auditors part is
  found.
- Reproduce: read the three functions above; run `blt-loop status B190`
  (no `Contract audit decision:` or preparation line, though the navigator
  note has `preparation:`).
- Expected: the contract names the signers each parser reads
  (`supervisor` and `navigator`), and decision 10 either drops the B190
  example or says what an old note in another form gives (for example: a
  `preparation` stop, not only an `auditors` stop).

### CA2 (P2) No stop for issue states outside the loop steps

- Owner: designer
- Where: design V2 (stop kinds table); architecture decision 6 (step
  function).
- Problem: `status::next_step_kind` gives `NextStep::Other` for states the
  loop cannot go on from: a proposed issue, an issue claimed by another
  name, a deferred issue, an issue whose developer added a blocker and
  unclaimed it (`src/loop/status.rs:709-726`). Today the supervisor handles
  some of them (`loop/roles/supervisor.md` step 1: "Proposed: ask a person
  to approve"; "Claimed by another name: record `preparation: the issue
  was already claimed`"), and cruise prints `Next:` and returns
  (`src/loop/cruise.rs`, `NextStep::Other`). V2 has no kind for these, so
  the engine's action (stop, leave the run, or start a role) is not
  defined, and the supervisor text that handled them is removed.
- Reproduce: `blt-loop work ID` or `navigate cruise ID` on a proposed
  issue, or on an issue claimed by another name; look up the stop kind in
  V2.
- Expected: V2 has a stop kind (for example `not ready` with `Next:` of
  `status ID` as a line, answers `again`, `stop`) or a rule that the issue
  leaves the run with a named line; the "claimed by another name" note is
  kept or dropped in words.

### CA3 (P2) Note form of the `auditors` stop answer is not defined

- Owner: designer
- Where: design V3 (`prepare ... At an auditors stop only auditors=A is
  allowed. Writes preparation: designer ..., auditors extra: REASON`),
  decision 10.
- Problem: the written form needs the designer, architect and contract
  audit values, but at an `auditors` stop the answer gives only
  `auditors=`. `status::preparation_note` takes the last preparation note
  (`src/loop/status.rs:109`, `.rev()`). A new note with only the auditors
  part makes `prepared_audit` give `not decided` and `prepared_for` give
  `not reviewed, not asked`, which changes `contract_audit_is_next`
  (`src/loop/work.rs:79-107`). If the old note is in another form (as on
  B190), there are no values to copy.
- Reproduce: read V3 and the functions above; make the note for
  `blt-loop answer B190 prepare auditors=extra --reason TEXT`.
- Expected: V3 says the written note copies the choices of the earlier
  preparation note and adds `auditors A` (with the exact text), or the
  auditors choice gets its own note form that the parser reads; and the
  case of an old note whose choices cannot be read is named (CA1).

### CA4 (P2) The last events of a run are lost when it ends between calls

- Owner: designer
- Where: design V1 states ("No run, no IDs: usage"), T3, T8; architecture
  decision 7 (per run event file with read offsets).
- Problem: the run can end while no `navigate cruise` waits, for example
  when the navigator answers `stop` on the last issue, or the last issue
  closes while the navigator answers another stop and then the last one.
  `answer` returns `Next: run blt-loop navigate cruise again` (T4). That
  call has no IDs and finds no running run, so it prints the usage (T10),
  not the unread `Step:` lines, the report, `Run ended:` and the stats
  lines.
- Reproduce: follow V1 and T4 with a run of one issue: answer its stop
  with `stop`, then run `blt-loop navigate cruise`.
- Expected: V1 says an ended run with unread events counts as a run for
  one more call (it prints the events, `Run ended:` and `Next: none`), or
  `answer` prints the end itself.

### CA5 (P3) Comparing `Step:` and `Stop:` lines of both modes conflicts with their planned differences

- Owner: architect
- Where: issue "Done when" (first point); architecture step 7.
- Problem: the modes differ by design at `changes needed` (a stop only in
  cruise), in note signers, in `Next:` after `answer` (T4) and in the
  `Stops:` header line. "Compare their `Step:` and `Stop:` lines" without
  a named set of states or named differences cannot be checked one way.
- Reproduce: run both modes to a lead verdict `changes needed`: cruise
  prints a `Stop:` block, `work` prints `Step: dev ... started`.
- Expected: the states compared are named (for example: preparation,
  question, fingerprint, failed, no agent left, round limit, accepted to
  closed), and `changes needed` is compared as the one named difference.

### CA6 (P3) Navigator rules before B189 exist are not said

- Owner: designer
- Where: issue "Change" (cruise: "answers within the work contract in its
  notes (B189)"); V1 `Stops:` line; architecture Approach (`navigator.md`).
- Problem: B189 depends on B190 (`blt show B189`: `depends_on: [B190]`),
  so when B190 ends there is no work contract. The contract does not say
  what `navigator.md` says until then, or if today's rule stays: "After
  `changes needed`, read the decision and put findings outside the
  contract into other issues" (`loop/roles/navigator.md`, section Issues).
- Reproduce: read B189's dependencies and the navigator role text.
- Expected: one sentence: with no work contract, the navigator asks the
  person at each stop; and the `changes needed` rule is kept or dropped.

### CA7 (P3) The close lock list of commands is not complete

- Owner: architect
- Where: architecture decision 3 (list of `blt-loop close ID ...`
  commands).
- Problem: the list leaves out `--gates-passed CHECK`
  (`src/loop/close.rs:1953`, usage at `:883`) and the archive forms:
  `close ID...` with several IDs and `close ID` for a closed issue with an
  uncommitted `summary.md` (`src/loop/close.rs:1980-2041`). The issue says
  "every `blt-loop close ID ...` command". The archive forms also commit on
  `main`, but their issue is not at the close step, so the free rule
  frees their lock at once.
- Reproduce: read `close::run` and decision 3.
- Expected: decision 3 names `--gates-passed`, and says if the archive
  forms take the lock (and how, with several IDs) or are outside it.

## Sources

- Read: `blt show B190`, B186, B189, B191, B192, B83;
  `.blt/docs/4d57c11e32/design.md`, `architecture.md`; `AGENTS.md`.
- Code read: `src/loop/work.rs`, `src/loop/cruise.rs`,
  `src/loop/session.rs` (Form, `choose_roles`, `prepare_dev`,
  `start_cruise_role`, `wait_session_end`), `src/loop/session_state.rs`
  (`session_running`, `contract_audit_decision`, `contract_audit_limit`,
  `run_rounds`), `src/loop/status.rs` (`pending_first`, `prepared_audit`,
  `preparation_note`, `NextStep`, `next_step_kind`),
  `src/loop/review_role.rs` (`prepared_for`), `src/loop/close.rs`
  (`run`), `src/loop/config.rs` (`profile_table`), `loop/roles/supervisor.md`,
  `loop/roles/navigator.md`, `tmp/night/drive.sh`, `queue.sh`,
  `closeds.sh`.
- Checked: `File::lock` is used in `src/store.rs:827` and
  `src/loop/navigate/batch.rs:211`; `rust-version = "1.89"` in
  `Cargo.toml`; `process::detach` in `src/loop/session/process.rs:438`;
  cruise tests in `tests/cli.rs` are `#[cfg(unix)]`.
- Command run: `blt-loop status B190`.

## Not verified

- No probe was run; the effects in CA1 to CA4 follow from the code read,
  not from a run.
- The Windows path of `process::detach` for a long driver process.
- `loop/README.md` sections `## Supervisor` and `## Navigator` were only
  located, not read in full.
