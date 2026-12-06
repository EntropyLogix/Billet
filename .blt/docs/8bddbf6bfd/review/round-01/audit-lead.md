# Audit: B110, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B110` printed `Code: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 72ed68135f1d untracked 561f20732d78)`. I read the code in `/config/workspace/Billet-b110` as a diff against `main` (14 changed files and the new `packaging/notes/v1.4.5.md`).

## Findings

No new findings of my own. I reproduced 2-1 (see the decision):

- `target/debug/blt` of the worktree, in a new temporary dir: `blt show B1` ends with `Hash: 5aadef69d0bb4a76`, `Ready: yes`, `Documents: ...`; there is no `Version:` line.
- `git show v1.4.4:loop/roles/dev.md | grep -n "Version:"` gives line 20: "V is its `Version:` line". The blt-loop that runs this session prints the same sentence in the lead role.

The header has no `Contract notes:` IDs, and the handoff says "None in the header", so there is no finding for them.

## Verified claims

Gates (run in the worktree, quiet output):

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 13 unit and 252 `cli` tests passed, 0 failed, exit 0.

Contract points:

- `Hash:` in text and `hash` in JSON: code `src/commands.rs:2279,2291,2313`; probe: text line `Hash: 5aadef69d0bb4a76`, JSON `hash` and `version` both `5aadef69d0bb4a76`. Tests `show_gives_the_hash_for_every_status`, `old_names_of_the_hash_still_work`. No mutant of my own: auditor 2 made M2, M4 and M7 on these points; all killed.
- `--if-hash` write and refusal, new words: code `src/commands.rs:2772-2786`; test `update_with_an_old_hash_is_refused` and `old_names_of_the_hash_still_work` (`is not at hash`, `Next: blt show`). Auditor 2 mutants M5, M6, M8 killed.
- Old `--if-version` hidden but working: code `src/commands.rs:633-643` (`parse_table`), used for parsing and help detection only; completion uses `option_table` (`src/completion.rs:93,149`). Probes: `blt update --help` has no "vers"; `blt __complete 2 update B1 --` gives `--title --priority --body --release --number --if-hash --help`; `--if-version` with no value gives `missing value for --if-version` (exit 2); `--if-version` on `note` gives `unknown option --if-version` (exit 2). The `--opt=value` form is refused for both names, as for every option on `main`.
  - Mutant L1: `OLD_OPTIONS` maps `--if-version` to the arg `if_version` (the check then never runs). Ran `old_names_of_the_hash_still_work`: killed (panic at the refusal step).
  - Mutant L2: completion uses `parse_table` (old option shown in completion). Ran the `cli` suite: killed by `completion_engine_follows_the_command_table` (`tests/cli.rs:20330`).
- MCP `if_hash` and hidden `if_version`: code `src/mcp.rs:186-192`; test `mcp_update_checks_the_hash`, `old_names_of_the_hash_still_work` (old name works, not in `tools/list`). Auditor 2 mutant M3 killed.
- No old word in help and role texts: test `help_and_texts_name_if_hash` (`tests/cli.rs:21490`) reads `help update`, `help`, `start`, the four roles, README and `loop/README.md`. `git grep -n -I -i -e 'if.version' -e 'Version:' -e 'version_of' -- ':!.blt' ':!tests'` finds only `packaging/notes/v1.4.4.md:9`, `src/commands.rs:633`, `src/mcp.rs:189`; `packaging/notes/v1.4.5.md` (untracked) names the old words only as old names. No mutant: text points.
- Texts in Basic English: read the diffs of `src/instructions.rs`, `loop/roles/{architect,designer,dev,lead}.md`, `loop/README.md`, `loop/bin/loop:2830`, README, SPEC and the release notes: short, one meaning, same sense as before.
- Release notes: `packaging/notes/v1.4.5.md` names `Hash:`, `hash`, `--if-hash`, MCP `if_hash`, the old names and "They go away in a later release." Its line "Roles of blt-loop 1.4.4 keep working with this `blt`" is the point of 2-1.

## Not verified

- A real run of a blt-loop 1.4.4 role with this `blt` that changes a contract: it would show whether an agent takes V from the `Hash:` line without help (2-1).
- Windows and the release pipeline: not run.
