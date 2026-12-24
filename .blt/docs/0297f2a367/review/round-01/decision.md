# Decision: B301, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Keep `load --list` read-only for registration

- Change: Keep `Choice::List` out of the registration path.
- Where: `src/loop/navigate/load.rs`.
- Done when: The focused session-isolation test passes. Verified.

### D2 (P2) Keep one-project ownership for new sessions

- Change: Keep the foreign-project line and the no-registration behavior for
  `navigate`, `navigate load` and `--list`.
- Where: `src/loop/navigate/load.rs` and `src/loop/navigate.rs`.
- Done when: The focused session-isolation test passes for two projects, a
  linked worktree and a removed project. Verified.

### D3 (P2) Put the read line first and last

- Change: Keep the talk part before notes and repeat the final `Read` line at
  the end when notes are shown.
- Where: `src/loop/navigate/load.rs`.
- Done when: The long-output focused test passes. Verified.

### D4 (P2) Warn on long navigator output

- Change: Keep the 25,000-character first-line warning for `navigate` and
  `navigate load`.
- Where: `src/loop/navigate.rs`.
- Done when: The long-output focused test passes. Verified.

### D5 (P2) Select hook days at the 60 KB boundary

- Change: Keep `--days 1` for 60 KB or more and `--days 2` below it.
- Where: `src/loop/navigate/hook.rs`.
- Done when: The focused 59 KB and 60 KB test passes. Verified.

### D6 (P2) Preserve image parts

- Change: Keep `[image]` as a separate person part for Claude and Codex
  image blocks.
- Where: `src/loop/navigate/talk.rs`.
- Done when: The focused image test passes. Verified.

### D7 (P2) Recognize legacy registrations without `root`

- Change: A foreign session in an existing `sessions` or `started` file must
  remain owned by that live project even when the new `root` file is absent.
  Do not add it to another project.
- Where: `src/loop/navigate/load.rs:145-169`.
- Done when: A regression test covers a pre-B301 registration with no `root`
  and the second project leaves its registration files byte for byte. Not
  done in this round.

### D8 (P1) Make registration all or nothing

- Change: If writing `sessions`, `started` or `root` fails, leave all
  registration files unchanged and do not continue as if the session joined
  the project.
- Where: `src/loop/navigate/load.rs:182-200` and
  `src/loop/navigate.rs:2329-2342`.
- Done when: A forced `root` write failure leaves no new session row and a
  later project cannot register that session. Not done in this round.

## Rejected points

| Point | Reason |
| --- | --- |
| None | No contract or scope point was rejected. |

## Decided by the person

No new contract text or person answer was used. Advice for every contract
point is to keep D1 through D6 and rework only D7 and D8. No person decision
was recorded in this session.

## Sources

- `blt show B301`
- `.blt/docs/0297f2a367/review/round-01/handoff.md`
- `tests/cli.rs` focused tests named in the audit
- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
- `cargo test --locked --no-fail-fast`
