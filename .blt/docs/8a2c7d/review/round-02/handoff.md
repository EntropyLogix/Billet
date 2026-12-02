# Handoff: B68, round 02

## Summary

Fixes D1–D7 of the round-01 decision. `session start ID audit` now has the
repeat rule of option A (new function `repeat_allowed`), the decision line
of the preparation note is `Contract audit decision:` in `status` and
`dev`, `prepared_audit` reads the text after the first "preparation: ", and
tests cover the designer and architect claims, the `audit.lead` setting,
every allowed and refused repeat case and the two round checks.

## Changes

- `loop/bin/loop`:
  - New `repeat_allowed ROUND KEY` (`loop/bin/loop:2688`). It walks the
    sessions of ROUND in start order (session directory order). A session
    of KEY resets the mark; an ended session of the paired role sets it
    (for `contract-audit`: `designer` or `architect`; for `designer` and
    `architect`: `contract-audit`). Then: `contract-audit` may start again
    when the mark is set, or when the issue is `open` and
    `contract-audit.md` says `changes needed`; `designer` and `architect`
    may start again when the mark is set and `contract-audit.md` says
    `changes needed` (the file holds the verdict of the last contract
    audit session, which is after the mark). Other keys: never.
  - `session_start` (`loop/bin/loop:2806`–`2817`): the running check is as
    before; the "already exists" refusal now applies unless
    `repeat_allowed` says yes. The old "last session of the round is of
    another role" rule is gone.
  - `prepared_audit` (`loop/bin/loop:847`): `choices=${1#*preparation: }`,
    then `${choices%%:*}` — the text between the first "preparation: " and
    the next ":".
  - Label: `Contract audit decision: <...> (supervisor NOTE)` in `dev`
    (`loop/bin/loop:802`), `Contract audit decision: <...>` in `status`
    (`loop/bin/loop:2251`). `Contract audit:` is now only the
    `contract-audit.md` line.
- `loop/README.md:153`–`165`: the `session start` text states the repeat
  rule of option A in Basic English.
- `tests/cli.rs`:
  - `loop_session_starts_the_contract_auditor` (`tests/cli.rs:11178`)
    rewritten: profile `other` with `audit.lead` = `claude, fable, xhigh`
    (no other role has this model or effort); runs all D1, D2, D3 and
    D7(a) cases.
  - `loop_shows_the_contract_audit_decision` (`tests/cli.rs:11375`): new
    label, two new notes (D5, D6), and a `contract-audit.md` so `status`
    has both lines; asserts exactly one `\nContract audit:`.
  - New `loop_status_shows_the_maker_of_each_round` (`tests/cli.rs:11426`)
    for D7(b).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 contract auditor on an issue claimed by `designer` / `architect` | `tests/cli.rs:11286`–`11291` (claimed by designer, `Started: 00-contract-audit (`) and `11293`–`11297` (claimed by architect). Mutant: `claimed:designer \| claimed:architect \| ` removed from the `session_start` case (`loop/bin/loop:2761`) → test fails (panic in `loop_checked_ok`, `tests/cli.rs:7436`). |
| D2 contract auditor uses `audit.lead` | `tests/cli.rs:11252` `Started: 00-contract-audit (claude, fable, xhigh)`; `11269` status mark `[claude, fable, xhigh]`; `11275`–`11279` `sessions.jsonl` agent/model/effort = claude/fable/xhigh. Mutant `role_setting architect` at `loop/bin/loop:2790` → test fails. |
| D3 allowed: contract audit after designer | `tests/cli.rs:11291`. |
| D3 allowed: contract audit after architect (only the architect since the last contract audit) | `tests/cli.rs:11297`. Mutant dropping `contract-audit:architect` → fails; dropping both `contract-audit:designer \| contract-audit:architect` → fails. |
| D3 allowed: contract audit on an open issue with `changes needed` after `blt unclaim` | `tests/cli.rs:11327` (after `unclaim` at `11322`). Mutant `return 1` instead of the open condition → fails. |
| D3 allowed: designer and architect after a contract audit with `changes needed` | `tests/cli.rs:11301`, `11305`. Mutant `designer \| architect) return 1` → fails; mutant dropping `architect:contract-audit` → fails. |
| D3 refused: designer, architect twice with no contract audit between | `tests/cli.rs:11288`, `11307`, `11308` ("already exists"). |
| D3 refused: contract audit after contract audit, claimed by the contract auditor (with `changes needed`) | `tests/cli.rs:11284`. Mutant dropping `[ "$STATUS" = open ]` → fails. |
| D3 refused: designer / architect after a contract audit with `no findings` | `tests/cli.rs:11316`, `11320`. Mutant dropping the `changes needed` check for designer/architect → fails. |
| D3 refused: contract audit after `no findings` on an open issue | `tests/cli.rs:11323` (also `11260`: open, no verdict yet). Mutant dropping the `changes needed` check of the open condition → fails. |
| D3 README text | `loop/README.md:159`–`165`. |
| D4 one label, one meaning | `tests/cli.rs:11412` (`status`: `Contract audit decision: {shown}`), `11418` (`dev`: `Contract audit decision: {shown} (supervisor `), `11415` exactly one `\nContract audit:` in `status` of an open issue with a preparation note and `contract-audit.md`. |
| D5 only the decision part is read | `tests/cli.rs:11391` note `... architect needed: contract audit needed later` → `not decided`. Mutant `choices=$1` → fails. |
| D6 first "preparation: " | `tests/cli.rs:11395` → `needed`. Mutant `${1##*preparation: }` (last occurrence) → fails. |
| D7(a) round check of the repeat rule | `tests/cli.rs:11330`–`11345`: an ended fake session `round=01, role=designer` after the last round-00 contract audit, issue claimed by `contract-auditor`; `session start ID audit` is refused "already exists". Mutant without the round check in `repeat_allowed` → fails. |
| D7(b) `made_by` per round | `tests/cli.rs:11450`, `11454`: round 01 `[claude, sonnet, medium]`, round 02 `[codex, gpt-x, high]`. Mutant `select(.role == $role)` → fails. |
| Contract items of round 01 (supervisor text, `session start` in review, proposed refusal, `--extra` refusal, `sessions.jsonl`, flow text) | Kept as in the round-01 handoff; assertions still in `tests/cli.rs:11232`–`11246`, `11350`–`11370`, `7721`, `8004`. Live supervisor run: not verified (needs a real agent). |

Mutants were run one at a time on a copy of `loop/bin/loop` with
`cargo test --locked --test cli -q -- contract_audit maker_of_each`; the
original was restored and compared with `cmp` (equal).

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0 (lib 11 passed, cli 167 passed).

## Disputed

- "Ended after" (D3) is read as: started later (session directory order)
  and ended (has an exit). A designer or architect session that still
  runs does not allow a new contract audit. A mutant that also counts
  running sessions is not caught by a test; the decision does not ask
  for one.
- The person chose option A, but the contract text was not changed (the
  person did not say "yes" to replacement text). The rule lives in D3, the
  code and `loop/README.md`; the issue description still names no repeat
  rule.
- The round-01 dispute about `Next:` naming both the designer and the
  architect after `changes needed` stays as it was.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b68
Branch: b68-let-the-supervisor-run-the-contract-audit
Fingerprint: HEAD 8d654dc2919d3bc49ba72813ac3263c24c5f9c7e diff 3c4941c9a765 untracked e69de29bb2d1
