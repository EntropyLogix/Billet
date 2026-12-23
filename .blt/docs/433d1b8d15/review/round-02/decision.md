# Decision: B286, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Say the talk is the past (gate-1)

- Change: In the talk frame, replace `This is the talk with the person before this session.` with `This is the past talk with the person.` Keep the rest of the frame as it is. Update the unit test that pins the exact frame text and any snapshot that contains it.
- Where: `src/loop/navigate/talk.rs:770`; test `src/loop/navigate/talk.rs:1808-1815`.
- Done when: `navigate load --talk` and `navigate --talk` print `This is the past talk with the person.` as the first frame line and no longer print `before this session`; the frame test and the full suite pass.

### D2 (P2) Keep role sessions out of `started` and the register (gate-2)

- Change: In a loop role session (`BLT_LOOP_SUPERVISED=1`), do not write the current session ID to `started`. `start()` and `show_start_once()` must not call `mark_start` for a role session, and no other path may put a role session into `started` or the register. A later talk command must not treat a role session as registered, write its talk file or list it.
- Where: `src/loop/navigate.rs:2271`; `src/loop/navigate/save.rs:2429`, `2085-2090`; `src/loop/navigate/talk.rs:179-183`; add a test next to `tests/cli.rs:59110`.
- Done when: With env `CLAUDECODE=1`, `CLAUDE_CODE_SESSION_ID=role1`, `BLT_LOOP_SUPERVISED=1` and a role transcript, running `navigate`, `save` and `navigate load --talk` leaves no role ID in `started`, no role ID in `sessions`, no `talks/*-role1.md` after a later `navigate --talk all`/`load --talk all`, and no role talk line in the output. The new test fails with the current code and passes after the fix.

### D3 (P3) README removal steps include `started` (gate-3)

- Change: In `loop/README.md`, change the removal sentence to: `To remove them, remove the \`talks/\` directory, the \`sessions\` file and the \`started\` file.` Keep the paragraph short Basic English.
- Where: `loop/README.md:1106-1108`.
- Done when: Following the README steps in a project with a `started` session and its transcript, a new session's `navigate load --talk all` does not recreate the old session's talk file; the full suite and README/role checks pass.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

No contract or scope point needs a decision: all changes come from contract B286 and the navigator's round-02 trial note. The contract is not changed.

## Sources

- `.blt/docs/433d1b8d15/review/round-02/audit-gate.md`: gate-1 to gate-3.
- `blt show B286`, `.blt/docs/433d1b8d15/architecture.md`, `.blt/docs/433d1b8d15/review/round-01/decision.md`, `.blt/docs/433d1b8d15/review/round-02/handoff.md`.
