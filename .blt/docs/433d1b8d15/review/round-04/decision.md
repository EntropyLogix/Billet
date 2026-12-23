# Decision: B286, round 04

## Verdict

accepted

## Changes already done

### D1 (P2) Keep the past-talk frame

- Place: `src/loop/navigate/talk.rs` and its frame test.
- Exact change: Use `This is the past talk with the person.` and the required past-talk instructions.
- Contract point: 5.
- Proof: The frame test and the full test suite pass.

### D2 (P2) Keep role sessions out of `started` and the register

- Place: `src/loop/navigate/save.rs` and the role-session CLI test.
- Exact change: A session with `BLT_LOOP_SUPERVISED=1` does not mark `started`, register, refresh or write talk files.
- Contract point: 2.
- Proof: `loop_navigator_role_session_is_not_started_or_registered` and the full test suite pass.

### D3 (P3) Document removal paths

- Place: `loop/README.md`.
- Exact change: Name `talks/`, `sessions` and `started` in the removal instructions.
- Contract point: 8.
- Proof: The README and snapshot checks in the full test suite pass.

### L1 (P1) Preserve Claude person text around tags

- Place: `src/loop/navigate/talk.rs`.
- Exact change: Drop only complete agent blocks and parse slash wrappers only when the whole record is the wrapper. Keep person text and whitespace byte for byte.
- Contract point: 1.
- Proof: `claude_person_text_with_tags_stays_byte_for_byte` passes.

### L2 (P1) Filter Codex blocks separately

- Place: `src/loop/navigate/talk.rs`.
- Exact change: Filter each Codex content block before joining the remaining person text.
- Contract point: 1.
- Proof: `codex_blocks_are_filtered_one_by_one` passes.

### L3 (P1) Preserve the register on read errors

- Place: `src/loop/navigate/talk.rs` and `src/loop/navigate/save.rs`.
- Exact change: Treat only a missing `sessions` file as an empty register, return other read errors, preserve non-UTF-8 path bytes and keep the existing register unchanged on failure.
- Contract point: 2.
- Proof: The named register unit tests and `loop_navigator_talk_keeps_a_register_it_cannot_read` pass.

### L4 (P2) Make `--talk` parsing strict

- Place: `src/loop/navigate.rs`.
- Exact change: Consume and validate every value, reject invalid and duplicate options, and reject `--talk` with `load --list`.
- Contract point: 4.
- Proof: `loop_navigator_talk_option_is_strict` passes.

### L5 (P2) Test `started` before existing rows

- Place: `src/loop/navigate/talk.rs` and its tests.
- Exact change: Add a non-empty-register test that requires an unlisted `started` session at index zero.
- Contract point: 2 and the required test coverage.
- Proof: `register_puts_an_unlisted_started_session_first` passes, and its isolated `push` mutant fails.

### L6 (P3) Document talk recreation after removal

- Place: `loop/README.md`.
- Exact change: Say that the running session's talk returns while its transcript exists, with the next `save` or after the session is registered again by `navigate` before `--talk`.
- Contract point: 8.
- Proof: The README paragraph and `loop_navigator_talk_comes_back_after_removal` pass.

## Rejected points

None.

## Contract and scope decisions

No new contract text was approved in this session. The implementation changes contract points 1, 2, 4, 5 and 8 while keeping the contract wording unchanged. CA1, CA2, CA3 and CA4 are done as stated in the handoff.

## Sources

- `.blt/docs/433d1b8d15/review/round-04/handoff.md`
- `.blt/docs/433d1b8d15/review/round-03/decision.md`
- `.blt/docs/433d1b8d15/review/round-03/audit-lead.md`
- `.blt/docs/433d1b8d15/review/round-03/audit-2.md`
- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
- `cargo test --locked -q`
