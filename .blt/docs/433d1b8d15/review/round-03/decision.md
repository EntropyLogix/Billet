# Decision: B286, round 03

## Verdict

changes needed

## Changes already done

### D1 (P2) Say the talk is the past

- Place: `src/loop/navigate/talk.rs` and its frame test.
- Exact change: Use `This is the past talk with the person.` as the first frame line.
- Proof: The targeted frame test and the full test suite pass.

### D2 (P2) Keep role sessions out of `started` and the register

- Place: `src/loop/navigate/save.rs` and the role-session CLI test.
- Exact change: Do not mark or register a session when `BLT_LOOP_SUPERVISED=1`.
- Proof: `loop_navigator_role_session_is_not_started_or_registered` passes, and the full test suite passes.

### D3 (P3) Name `started` in README removal steps

- Place: `loop/README.md`.
- Exact change: Name `talks/`, `sessions` and `started` in the removal sentence.
- Proof: The document and snapshot checks in the full test suite pass.

## Changes needed

### L1 (P1) Preserve person text around XML tags

- Place: `src/loop/navigate/talk.rs:299-332`.
- Exact change: Remove only complete injected system-reminder blocks and parse slash wrappers only when the whole record is that wrapper. Preserve surrounding person text and whitespace byte for byte.
- Proof: Not done. The reproduction in lead-1 still loses words.
- Contract points: 1.

### L2 (P1) Filter Codex content blocks separately

- Place: `src/loop/navigate/talk.rs:287-297, 498-505`.
- Exact change: Filter each Codex content block before joining person text, so injected blocks are dropped without dropping adjacent person blocks or retaining loaded skill text.
- Proof: Not done. The reproduction in lead-2 still loses or leaks text.
- Contract points: 1.

### L3 (P1) Preserve the register on read errors

- Place: `src/loop/navigate/talk.rs:168-201`.
- Exact change: Treat only a missing `sessions` file as an empty register. Return other read errors and do not replace the existing file.
- Proof: Not done. The forced-failure reproduction in lead-3 still overwrites prior sessions.
- Contract points: 2.

### L4 (P2) Make `--talk` parsing strict

- Place: `src/loop/navigate.rs:3080-3106, 3344-3349`.
- Exact change: Consume and validate the value after each `--talk`, reject invalid and duplicate options, and reject `--talk` with `load --list`.
- Proof: Not done. The reproductions in lead-4 still produce unrelated errors or ignore the option.
- Contract points: 4.

### L5 (P2) Test `started` before a non-empty register

- Place: `src/loop/navigate/talk.rs:183` and the talk tests.
- Exact change: Add a test with existing `sessions` rows and a different `started` ID that asserts `started` is first. The test must fail if `insert(0, ...)` becomes `push(...)`.
- Proof: Not done. The mutant survives the current test suites.
- Contract points: 2 and Done-when test coverage.

### L6 (P3) Document talk recreation after removal

- Place: `loop/README.md:1106-1110`.
- Exact change: Say that the running session's talk comes back on the next `save` or `--talk` while its transcript still exists.
- Proof: Not done. The required sentence is absent.
- Contract points: 8.

## Rejected points

None.

## Contract and scope decisions

No new contract text was approved in this session. CA1, CA2, CA3 and CA4 remain the contract notes named in the handoff. The changes above affect contract points 1, 2, 4 and 8. The contract itself is unchanged.

## Sources

- `.blt/docs/433d1b8d15/review/round-03/audit-lead.md`
- `.blt/docs/433d1b8d15/review/round-03/audit-2.md`
- `.blt/docs/433d1b8d15/review/round-03/handoff.md`
- `.blt/docs/433d1b8d15/review/round-02/decision.md`
