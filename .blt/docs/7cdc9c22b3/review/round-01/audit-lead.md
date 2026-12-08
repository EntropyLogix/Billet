# Audit: B138, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff (`HEAD 36c05fd5dd1314e39c24898a25ba86417ebdaa7a diff eab2d9a5c74d untracked e69de29bb2d1`) in `/config/workspace/Billet-b138` (`M loop/bin/loop`, `M tests/cli.rs`).

## Findings

### lead-1 (P2) `next_step` still offers roles that `session start` refuses outside optional lists

- Where: `loop/bin/loop:353-370`, `loop/bin/loop:394-409`, `loop/bin/loop:492-508`, `tests/cli.rs:13468-13475`
- Problem: The contract says "`next_step` does not offer a role that `session start` refuses in that state." The change filters only optional roles (`open_optional_next` on open unclaimed issues and `--extra` in `review` when the run has 0 extra auditors). During an active supervisor run, `next_step` still offers the primary role when `session start` refuses it:
  - Claimed by `architect` or `designer` after that role ran and cannot repeat: `session start ID architect` refuses `architect` and prints `Next: blt-loop architect ID (the architect continues)` (asserted at `tests/cli.rs:13468-13475`; same for `designer` at `tests/cli.rs:13402`).
  - Claimed by `contract-auditor` (verdict not `changes needed`) after `00-contract-audit` ran: `session start ID audit` refuses `contract-audit` and prints `Next: blt-loop audit ID (the contract auditor continues)` (also present at `tests/cli.rs:13460-13467`).
  - Claimed by `contract-auditor` (`changes needed`, `contract_changes_next`) after the named author already ran since the last contract audit: `session start ID designer` refuses `designer` and prints `Next: blt-loop designer ID (the designer wrote the contract)`.
  - `pending_first` (`designer first:` or `architect first:`) after that role ran without a ready note: `session start ID designer` refuses `designer` and prints `Next: blt-loop designer ID (the designer goes first)`.
  - `open` or `claimed` by `dev` after `01-dev` ran without review (`session start ID dev` refuses `dev` and prints `Next: blt-loop dev ID`; also pre-B138 tests `tests/cli.rs:12000-12007`, `12618-12625`) or at the review round limit (`session start ID audit` prints `Next: blt-loop dev ID` while `session start ID dev` refuses `dev`; `work_limit_stop` at `loop/bin/loop:7267-7277` matches `blt-loop dev ID`).
  - `review` after `01-lead` ran without leaving review, or `decision.md` `accepted` after `01-closer` ran without closing (`session start ID audit` or `close` refuses the role and prints `Next: blt-loop audit ID ...` or `Next: blt-loop close ID ...`).
- Reproduce: Run `/config/workspace/Billet-b138/loop/bin/loop session start ID <role>` in an active supervisor run in each state above (reproduced in a temporary repo with probes 1-7 and 9, and visible at `tests/cli.rs:13468-13475`).
- Expected: Contract/scope decision needed from the person. Either narrow the contract to optional roles during an active supervisor run (keeping primary continuation steps and pre-B138 tests), or specify what `next_step` prints when the primary role is refused and update `next_step`, `work_limit_stop` if needed, and those tests.

### lead-2 (P2) Surviving mutants in `open_next`, `session_open_role_allowed`, and `next_step`

- Where: `loop/bin/loop:365`, `loop/bin/loop:412-425`, `loop/bin/loop:442-454`, `tests/cli.rs:13369-13557`
- Problem: Five non-equivalent mutants in the new filtering logic are not caught by any test in `tests/cli.rs`:
  - M1 (`loop/bin/loop:442-446`): dropping the `session_running` loop lets `open_optional_next` offer `audit` while a `00-contract-audit` session is running on an open issue with verdict `changes needed` (`ca_count < ca_limit`), where `repeat_allowed` returns 0.
  - M2 (`loop/bin/loop:448`): dropping `! session_failed "$open_last"` wrongly hides a failed open-role session that `session start` allows retrying.
  - M4 (`loop/bin/loop:454`): dropping `|| { [ "$open_ca_count" -ge "$(run_limit)" ] && [ "$(contract_audit_decision)" = 'go to dev' ]; }` lets `open_optional_next` offer `audit` when `go to dev` follows `one more audit` at or above `run_limit`.
  - M5 (`loop/bin/loop:412-425`): reverting the `designer`, `architect`, and `contract-auditor` `last_step` branches of `open_next` to unfiltered `printf` passes all tests because neither changed test adds role notes, so only the `*)` branch at line 428 is tested.
  - M6 (`loop/bin/loop:365`): replacing `active_supervisor_run` with `state_dir` passes all tests; after a 0-extra supervisor run stops, `$ROLES_FILE` stays on disk and wrongly hides `--extra` in manual mode.
- Reproduce: Apply each mutation one at a time in a temporary copy of `/config/workspace/Billet-b138` and run `loop_session_starts_the_contract_auditor`, `loop_records_the_parts_the_run_and_the_supervisor`, `loop_sessions_run_the_agents`, and `loop_session_starts_a_failed_role_again` (all pass; grep of `tests/cli.rs` confirms no other test asserts those `Next:` outputs).
- Expected: Tests in `tests/cli.rs` kill each mutant by covering `open_next` filtering with `designer`, `architect`, and `contract-auditor` notes, a failed open-role session still offered, a running `contract-audit` with `changes needed` omitted, `go to dev` after `one more audit` at/above `run_limit` omitted, and `review` `Next:` showing `--extra` again after a 0-extra supervisor run is stopped.

## Verified claims

- **Architect claim restored before later checks in `loop_session_starts_the_contract_auditor`**: Confirmed by reading `tests/cli.rs:13468-13476` against pre-B102 `eb83fec3:tests/cli.rs:11459-11469` and running `cargo test -q --locked --lib --test cli`. No mutant: test-only state restoration, no product code changed for this point.
- **Unclaimed designer refusal omits `designer` in `Next:`**: Confirmed by reading `tests/cli.rs:13452-13459` (`Next: blt-loop dev <id>`) and running `cargo test -q --locked --lib --test cli`. Mutants run on the underlying `loop/bin/loop` filtering below.
- **`next_step` omits refused optional roles during an active supervisor run**: Confirmed for optional roles by reading `loop/bin/loop:362-370`, `411-490`, running `tests/cli.rs:13369-13377`, `13477-13510`, `13550-13557`, `24421-24432`, and probes 8, 10, 11. Mutants in a temporary copy against targeted tests (`loop_session_starts_the_contract_auditor`, `loop_records_the_parts_the_run_and_the_supervisor`, `loop_sessions_run_the_agents`, `loop_session_starts_a_failed_role_again`):
  - M3 (drop contract-audit limit block, `loop/bin/loop:451-457`): killed.
  - M7 (change `-eq 0` to `-ge 0` on `review` extra check, `loop/bin/loop:365`): killed.
  - M1, M2, M4, M5, M6: survived (recorded in `lead-2`).
  - Non-optional roles are not filtered (recorded in `lead-1`).
- **Gates from the README pass**: Verified directly in `/config/workspace/Billet-b138`:
  - `sh -n loop/bin/loop`: exit 0
  - `cargo fmt --all -- --check`: exit 0
  - `cargo clippy -q --locked --all-targets -- -D warnings`: exit 0
  - `cargo test -q --locked --lib --test cli`: 13 lib, 346 cli passed, 0 failed
  - `cargo +1.89 test -q --locked`: 13 lib, 0 main, 346 cli, 0 doc passed, 0 failed
  No mutant: gate commands, not product behavior.
- **AGENTS.md checks and Contract notes**: Confirmed no comments added in `loop/bin/loop` or `tests/cli.rs`, new `Next:` text is Basic English, and B138 has no `Contract notes:` (`handoff.md` lists `None`).

## Not verified

None.
