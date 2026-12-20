# Contract audit: B226

## Verdict

no findings

## Findings

Findings of the last audit:

- CA1 fixed. Point 8 and D7 say where `rounds` and `sessions` live (the `roles` file of each issue, written by `engine::reset_issue_state`: `audits=`, `sessions=`, limit), what `sessions` limits, and that the round limit stays after a restart and after `--profile`.
- CA2 fixed. Point 11 and D11 define an entry as agent, model and effort; the test cases are in "Done when".
- CA3 fixed. Point 12 and D15 give the parts and their order, and the prepare-window line.
- CA4 fixed. Point 4 gives each path.
- CA5 fixed. Point 17 gives both usage lines, and says `cruise stop` refuses all options. `stop_command` in `src/loop/cruise.rs` already denies any argument that starts with `-`.
- CA6 fixed. Points 10, 12 and 15 cover the default profile with and without `--role`, and the line for a removed choice.

No new finding in the changed text. The text of the contract is consistent with the architecture (D1 to D15).

## Sources

- `blt show B226`, `architecture.md`, `contract-audit-prev.md`.
- `src/loop/engine.rs` (`reset_issue_state`, the `audits=` and `sessions=` lines), `src/loop/cruise.rs` (`stop_command`), `src/loop/config.rs` (audit is a required role; `rounds` key), `src/loop/receive/audit.rs` (`audit_profile` reads the profile by itself).

## Not verified

- The launch window in `start_named_role` and the lock order in the engine.
- No test or gate was run.
