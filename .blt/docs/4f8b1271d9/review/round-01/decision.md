# Decision: B300, round 01

## Verdict

accepted

## Changes

### D1 (contract point 1) Refuse unknown `say` options

- Change: `src/loop/navigate.rs` parses options before `--`, refuses every unknown `--` argument and a `--wake` value that starts with `--`, and leaves all text after `--` unchanged.
- Proof: `tests/cli.rs:85651-85680` covers the refusal, unchanged writer bytes, `--` text, and quoted option text. The option mutant fails at line 85662.

### D2 (contract point 2) Label listening and later readers

- Change: `src/loop/navigate/channel.rs` stores no seen time for a listening navigator, and `src/loop/navigate.rs` renders that row as `NAME (listens)` and all other rows as `NAME (seen TIME)`.
- Proof: `tests/cli.rs:85609-85613` and `85683-85685` cover both states. The listener-label mutant fails at line 85610.

### D3 Documentation and snapshots

- Change: `loop/README.md`, `src/loop/help.rs`, `src/loop/text.rs`, and both usage snapshots use the new `say` form and listener labels.
- Proof: the help, prompt, and full test suites pass, and the changed files match the handoff.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None. No contract text changed in this audit.

## Sources

- `audit-lead.md`: no findings. There are no other auditor reports.
