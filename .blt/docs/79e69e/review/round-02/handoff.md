# Handoff: B18, round 02

## Summary

Round 02 fixes D1–D8 from `round-01/decision.md`. The work now lives in the
linked worktree `/config/workspace/Billet-b18` (`../Billet-b18`), branch
`b18-cli-help`, created from current `main` (`e17d887`); nothing is
committed. The old `/tmp/Billet-B18` worktree and its branch
`dev/b18-cli-help` are removed (the person approved it). Changed files:
`src/commands.rs`, `tests/cli.rs`, `SPEC.md`, `README.md`, `TESTING.md`.

Note for the audit: this registry lives in the main checkout, while the code
is in `../Billet-b18`. Until B21/B23, `blt-crew` fingerprints the main
checkout, so its code-state line will report a mismatch. The fingerprint
below was taken with `blt-crew fingerprint` inside `../Billet-b18`; compare
it there. `blt-crew dev B18` could not be run from the worktree: there it
reads the worktree's own committed `.blt/` (B18 `open`, no rounds), not this
registry (see Disputed).

## Changes

- **D1.** `git worktree add -b b18-cli-help ../Billet-b18 main`, applied the
  round-01 diff (`git apply --3way`, clean), then did D2–D8 there. Removed
  `/tmp/Billet-B18` (`git worktree remove --force`) and
  `git branch -d dev/b18-cli-help` (merged: `82dd4dd` is in `main`).
- **D2.** New `asks_for_help` in `src/commands.rs` walks the arguments with
  the same option table as the parser (`option_table`, extracted from
  `parse_command_tail`): it stops at `--` and skips the value of every option
  that takes one, so `--help`/`-h` asks for the page only as an option.
  `run_inner` checks it only for the CLI (`cli` flag, formerly
  `show_usage`); `run_mcp` never returns the page.
- **D3.** The option placeholder is taken from the command's synopsis
  (`synopsis_placeholder`), so option lines and synopsis cannot differ:
  `--by NAME`, `--parent ID`, `--dep ID...`, `--markdown FILE`,
  `--body BODY|-`.
- **D4.** No fallbacks: `command_examples` and `option_description`
  (now keyed by command and option) panic on a missing entry, and the page
  test renders every command. All option descriptions say what the option
  does (e.g. `update --title` "replace the title", `--release` "move a
  closed issue to RELEASE", `--number` "renumber the issue to an unused
  NUMBER", `list --release` "closed issues sealed with RELEASE",
  `claim --force` "bypass unfinished blockers and active subtasks", which
  also corrects the round-01 text "claim even when already claimed"). `mcp`
  has the single example `blt mcp`.
- **D5.** `command_details` adds to the `approve` page "It also approves
  every proposed subtask." and to the `revise` page "It also returns every
  open subtask to proposed, and refuses while any / subtask is claimed or
  in review." (wrapped to 80 columns).
- **D6.** SPEC.md: Help text gains the placeholder rule and the pointer to
  `blt help CMD`; new item **Command help** (three forms, stdout, exit 0,
  synopsis, options, examples, 80 columns, the D2 rule, `help UNKNOWN` and
  `help CMD EXTRA` exit 2, usage hint on stderr with exit 2); two acceptance
  items. README.md names `blt help CMD`, `blt CMD --help`, `blt CMD -h`.
  TESTING.md: the Commands family row now names the per-command page and
  the synopsis in usage errors.
- **D7.** `blt help CMD EXTRA` → `blt: unexpected argument EXTRA; try
  \`blt help CMD\`` with exit 2.
- **D8.** `wrap_synopsis` packs the synopsis in `[...]` groups up to 80
  columns, continuation aligned under the command (11 spaces); the general
  help uses the same function (its output is unchanged).
- Tests: new `check_command_page` (called from `check_command_contract` for
  every `COMMANDS` entry); new cases in `text_representatives`, in the MCP
  parity cases and in `command_contract_globals`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `git worktree list` shows `/config/workspace/Billet-b18 e17d887 [b18-cli-help]` and no `/tmp/Billet-B18`; `git -C ../Billet-b18 merge-base HEAD main` = `git rev-parse main` = `e17d887043eb…`; `ls -d /tmp/Billet-B18` → "No such file or directory". Gates there: see Checks run. |
| D2 `add -- --help` | `tests/cli.rs:2622` (Label `"--help"` accepted) → `add -- VALUE` (`text_case_argv`), stored title asserted at `tests/cli.rs:2759`. |
| D2 `note ID -- -h` | `tests/cli.rs:2643` (Note `"-h"` accepted) → `note -- ID VALUE`, stored note asserted at `tests/cli.rs:2759`. |
| D2 `add y --body --help` | `tests/cli.rs:2663` (Body `"--help"` accepted) → `add x --body VALUE` (and through stdin), stored body asserted at `tests/cli.rs:2759`. Also Multiline `-h` (`:2652`), Free `--help` (`:2674`), ID `-h` refused as an invalid ID (`:2617`). |
| D2 MCP `add` title `--help` | parity case `tests/cli.rs:2232` (same result and registry bytes as CLI) and `tests/cli.rs:2461-2466` (the MCP registry holds the issue with title `--help` and body `-h`). |
| D2 page still shown | `blt add --help`: `tests/cli.rs:5427` for every command; `blt add X -h`: `tests/cli.rs:5764`; `-h` among the sample arguments: `tests/cli.rs:5431`. |
| D2 mutant | `run_inner` check replaced by `tail.iter().any(|a| a == "--help" \|\| a == "-h")`: `every_text_argument_by_kind` fails (`tree.id (Id) value "-h" must be a usage error`). |
| D3 | `tests/cli.rs:5458-5495`: for every command each option line carries the placeholder that follows the option in the synopsis; `tests/cli.rs:5446-5449`: no one-letter placeholder in the synopsis. Mutants: `list` synopsis `--status S` → fails `list page: placeholder S`; option lines `--opt N` → fails `close page: --reason placeholder`. |
| D4 | `tests/cli.rs:5480-5485` (one line per CLI option, plus `--json`/`--help`), `tests/cli.rs:5496-5501` (description non-empty and not the option's name), `tests/cli.rs:5503-5516` (1–2 examples, each `blt NAME`). Mutants: `update` arm renamed → `update page: exit code` (panic); `priority` line dropped → `add page: one line per option`. |
| D5 | `tests/cli.rs:5772-5781` asserts both sentences. Mutants: either sentence removed → `approve page` / `revise page` failure. |
| D6 | SPEC.md:503-516 (Help text + Command help), SPEC.md:643-651 (acceptance), README.md:221-223. Protected by `every_command_contract` (`check_command_page`, `command_contract_globals` incl. README at `tests/cli.rs:5765-5771`, usage hint at the existing `refusal` check) and `every_text_argument_by_kind` / `mcp_cli_parity_all_tools` for the D2 rule. |
| D7 | `tests/cli.rs:5750-5763`: `help update extra junk` exits 2, empty stdout, exact stderr. Mutant: extra check disabled → test fails. |
| D8 | `tests/cli.rs:5432-5436`: no page line over 80 columns, for every command; `tests/cli.rs:5438-5445`: wrapped synopsis joins back to `Usage: blt SYNTAX`. Mutant: wrap width 800 → `list page: fits 80 columns`. `blt help update` → `Usage: blt update ID [--title TITLE] [-p PRIORITY] [--body BODY\|-]` / `           [--release RELEASE] [--number NUMBER]`. |

Mutants were applied one at a time to `src/commands.rs` in `../Billet-b18`
and `cargo test --locked --test cli -q` was run; all 9 were killed, and the
file was restored byte for byte (`cmp` against the saved copy).

## Checks run

In `/config/workspace/Billet-b18`, after the last edit:

- `cargo fmt -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked` → exit 0 (11 + 45 tests passed, 0 failed)
- Manual: in a fresh registry `blt add -- --help` → `B1` (title `--help`),
  `blt note B1 -- -h` → `noted B1`, `blt add y --body --help` → `B2`,
  `blt help update extra junk` → exit 2, `blt help nope` → exit 2.

## Disputed

- D1, "Hand the round over from that worktree with `blt-crew dev B18`": not
  possible with the current tools. In `../Billet-b18`, `blt show B18`
  reports `status: open` and `blt-crew status B18` "No review rounds yet",
  because there `blt` reads the worktree's committed `.blt/`. Running
  `blt-crew dev B18` there would claim B18 in a second, stale registry. I
  kept the claim, this handoff and `blt review` in the main checkout and
  recorded the worktree's fingerprint by hand. This is the gap B21/B23
  address; everything else in D1 is done.

## Unrelated problems recorded

None.

Fingerprint: HEAD e17d887043eba2bdb196cc7477d652f197679d90 diff 87e1fc885478 untracked e69de29bb2d1
