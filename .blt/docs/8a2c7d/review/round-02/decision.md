# Decision: B68, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Test that a running designer or architect session does not let the contract audit start again

- Change: a test where a designer (or architect) session of round 00 still runs after the last contract audit session (for example a fake session directory with `info`, no `exit` and no `pid` file; `session_running` counts it as running), and `session start ID audit` is refused. (2-1)
- Where: `tests/cli.rs` (`loop_session_starts_the_contract_auditor`); code `loop/bin/loop:2695`.
- Done when: the test passes; with `elif ! session_running "$dir"; then` changed to `elif true; then` at `loop/bin/loop:2695`, it fails.

### D2 (P3) README sentences of the repeat rule name the session they mean

- Change: in the `session start` text, "ended after its last session" becomes "ended after the last contract audit session", and "a contract audit session ended after its own last session" becomes "a contract audit session ended after the last session of that designer or architect" (or other Basic English text with one meaning). (2-2)
- Where: `loop/README.md:160`–`165`.
- Done when: each of the two sentences names the session it means. For all changes: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` exit 0.

## Rejected points

| Point | Reason |
| --- | --- |
| Not verified (audit-2): a designer or architect session that started before the last contract audit but ended after it | Not reproduced; in a supervised run these sessions run one at a time, so start order is end order. |
| Not verified: live `blt-loop work` run with a real agent | Needs a real agent session; not a finding. |

## Decided by the person

No new contract or scope points in this round. The repeat rule (option A, `.blt/docs/8a2c7d/questions/03-lead.md`) is still not in the issue description: the person answered "A" but not "yes" to the replacement text. The rule stays in round-01 D3, the code and `loop/README.md`. No contract point is changed.

## Sources

- `.blt/docs/8a2c7d/review/round-02/audit-2.md`
- `.blt/docs/8a2c7d/review/round-02/audit-lead.md`
- `.blt/docs/8a2c7d/review/round-01/decision.md`
- `.blt/docs/8a2c7d/questions/03-lead.md`
