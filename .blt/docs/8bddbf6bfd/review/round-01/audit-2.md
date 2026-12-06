# Audit: B110, round 01 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B110 --extra 2` printed `Code: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 72ed68135f1d untracked 561f20732d78)`. I read the code in `/config/workspace/Billet-b110` as a diff against `main` (14 changed files and the new `packaging/notes/v1.4.5.md`).

## Findings

### 2-1 (P3) Roles of blt-loop 1.4.4 name a `Version:` line that this `blt show` does not print

- Where: `src/commands.rs:2313` (`Hash: ` line); `packaging/notes/v1.4.5.md:12-13`; contract point "Roles of blt-loop 1.4.4 keep working with this `blt`".
- Problem: the roles of 1.4.4 say "V is its `Version:` line" (`git grep -n "Version:" v1.4.4 -- loop/` finds `loop/roles/architect.md:26`, `designer.md:31`, `dev.md:20`, `lead.md:21`). With this build, `blt show` has only a `Hash:` line; there is no `Version:` line. The `--if-version` option of these roles works (probe below), but the step that tells the agent where to get V names a line that is not there. The release notes say without condition that roles of 1.4.4 "keep working". The contract keeps only `--if-version` and the JSON key `version` as old names, so the developer followed its words; the gap is in the contract, and the lead or the person decides it.
- Reproduce: in a new temporary dir, `git init; blt init --no-hooks; blt add One --body x; blt show B1` with `target/debug/blt` of the worktree: the output ends with `Hash: 8fb3f6c871b239b7`, `Ready: yes`, `Documents: ...`, and no `Version:` line. Then `git show v1.4.4:loop/roles/dev.md | grep -n "Version:"`.
- Expected: an agent that follows a 1.4.4 role text word for word finds the value it names in `blt show` of this release, or the contract and the release notes say that 1.4.4 roles must take V from the `Hash:` line and do not claim more.

## Verified claims

Gates (run in the worktree, quiet output):

- `cargo fmt --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 13 unit, 252 `cli` tests passed, 0 failed, exit 0. Same as the handoff.

Contract points:

- `Hash:` in text: code `src/commands.rs:2313`; probe above prints `Hash: <16 hex>`. Test `show_gives_the_hash_for_every_status`. Mutant M4 (`Hash: ` back to `Version: `): killed. Mutant M7 (JSON `version` before `hash`): killed.
- `hash` in JSON: code `src/commands.rs:2279,2291`; probe: `.hash` and `.version` both `8fb3f6c871b239b7`. Mutant M2 (JSON `version` key removed): killed by `old_names_of_the_hash_still_work` and `numbers_follow_the_configured_prefix`.
- `--if-hash` write and refusal: probe: right hash writes (`updated B1`, exit 0); old hash gives `B1 is not at hash ...; it changed at ... Nothing was written.`, `... update with the new hash.`, `Next: blt show B1`, exit 1. Tests `update_with_the_current_hash_writes`, `update_with_an_old_hash_is_refused`. Mutants M5 (`is not at version`) and M6 (`with the new version`): killed by `update_with_an_old_hash_is_refused`. Mutant M8 (empty value message back to `--if-version needs the version ...`): killed by `if_hash_errors_come_in_the_set_order` and `mcp_update_checks_the_hash`.
- Old `--if-version` still works, hidden: probe: write with the right hash (exit 0), refusal with a wrong one (exit 1, new words); `--if-version` without value gives `missing value for --if-version`; `--if-hash H --if-version H` gives `duplicate option --if-version`. Not in `blt help update`, `blt update --help`, `blt help`, nor in `blt __complete 2 update B1 --` (lists `--if-hash`, no `--if-version`): completion uses `option_table`, parsing uses `parse_table` (`src/commands.rs:633-643,672,694`; `src/completion.rs:93,149`). Mutant M1 (`OLD_OPTIONS` empty): killed by `old_names_of_the_hash_still_work`.
- MCP: probe with `blt mcp`: `tools/list` for `update` has the keys `body,id,if_hash,number,priority,release,title` (no `if_version`); `if_version` with a wrong hash gives the refusal with `isError: true`; `if_hash` and `if_version` together give `-32602 unknown argument "if_version"`; `if_version` on `note` gives the same error. Mutant M3 (rename in `src/mcp.rs:189` broken): killed by `old_names_of_the_hash_still_work`.
- No old word in help and role texts: test `help_and_texts_name_if_hash` (`tests/cli.rs:21490`) checks `help update`, `help`, `start`, the four role files, README and `loop/README.md`; `tests/cli.rs:9601` checks the `loop/bin/loop` `Write:` line with `--if-hash H`. No mutant: text points.
- Every text uses the new words: `git grep -n -I -e if-version -e if_version -e "Version:" -- ':!.blt' ':!tests'` finds only `packaging/notes/v1.4.4.md:9`, `packaging/notes/v1.4.5.md:4,9`, `src/commands.rs:633`, `src/mcp.rs:189`. `grep -i version` in README, SPEC, `loop/` and `src/` finds only the program or package version. Read the diffs of `src/instructions.rs`, `loop/roles/{architect,designer,dev,lead}.md`, `loop/README.md`, `loop/bin/loop:2830`, README and SPEC: the new words are Basic English and keep the old meaning. SPEC and README do not name the hidden old names, as the contract says. No mutant: text points.
- Release notes: `packaging/notes/v1.4.5.md` names `Hash:`, `hash`, `--if-hash`, MCP `if_hash`, the old names, and "They go away in a later release." Format is the same as `v1.4.4.md`. No mutant: document. See 2-1 for its sentence about 1.4.4 roles.
- blt-loop 1.4.4 script: `loop/bin/loop` (`load`, lines 162-183) reads `blt show --json` only for `id, key, status, title, assignee, readiness, docs_dir, notes, history`, not `version`; so the script is not affected by the rename.

## Not verified

- Whether an agent that runs a 1.4.4 role really fails at the missing `Version:` line, or takes the `Hash:` value without help (2-1). A run of a 1.4.4 role against this `blt` with a contract change would confirm it.
- Windows behavior and the release pipeline: not run here.
