# Decision: B19, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Restrict issue-ID completion to ID arguments

- Change: Rework the generated Bash, Zsh, Fish, and PowerShell completion logic so it determines the current positional argument or option value from the command's `ArgSpec`. Use the registry lookup only for `TextKind::Id` and `TextList(TextKind::Id)` arguments. Keep ordinary text values such as an `add` title, `note` text, and `--body` out of the ID lookup.
- Where: `src/commands.rs` completion metadata and all four generated script functions.
- Done when: A completion probe returns registry IDs for `show ID`, `add --parent ID`, and the ID positions of `dep`, while `note` text, `add` title, and `add --body` return no registry IDs. Add coverage for the four generated scripts where their test facilities permit it.

### D2 (P2) Keep Fish enum values on their enum argument

- Change: Correct Fish option generation so `--help` and `-h` remain boolean options and do not inherit values from an unrelated positional enum. Make `dep` action values available only at its first positional argument.
- Where: `src/commands.rs:1893-1903` and the Fish completion test.
- Done when: `blt completion fish` has no `-a 'add rm'` on the `dep` help options, and a Fish completion probe offers `add|rm` only for the `dep` action position.

### D3 (P2) Test complete completion metadata and behavior

- Change: Replace substring-only assertions in `tests/cli.rs:6949-6970` with assertions for every command and every parser option for every shell. Assert status values in the `list --status` branch, exercise dynamic ID lookup at an ID argument and a text argument, and retain installer assertions.
- Where: `tests/cli.rs` completion tests.
- Done when: The tests fail for these mutants: changing `STATUS_VALUES` entry `all`, removing `mcp` from `completion_command_names`, removing the generated ID dispatch, and removing an option from `completion_option_names`.

### D4 (P2) Test the required README completion instructions

- Change: Add a documentation assertion for the B19 shell-completion section.
- Where: `tests/cli.rs`, covering `README.md:62-93`.
- Done when: The test requires all four shell names, the Bash and Fish installer paths, the Bash and Fish one-off commands, the Zsh startup line, and the PowerShell profile line. Removing the PowerShell setup sentence or command must fail the test.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All four findings are within the approved B19 contract. |

## Decided by the person

No person decision was required. The issue contract already requires the behavior, tests, installer behavior, and README documentation covered by D1-D4.

## Sources

- `blt show B19`
- `.blt/docs/65786d/review/round-01/handoff.md`
- `.blt/docs/65786d/review/round-01/audit-lead.md`
- `src/commands.rs:1725-1988`
- `install.sh:91-107`
- `README.md:62-93`
- `tests/cli.rs:6949-7042`
- Fresh `cargo fmt --check`
- Fresh `cargo clippy --locked --all-targets -- -D warnings`
- Fresh `cargo test --locked`
