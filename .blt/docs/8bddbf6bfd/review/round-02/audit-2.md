# Audit: B110, round 02 (2)

## Verdict

no findings

## Code state

`blt-loop audit B110 --extra 2` printed `Code: matches the handoff (HEAD f43c1c587ada diff 72ed68135f1d untracked 910dcff888c7)`. The round 01 handoff has the same HEAD and the same `diff 72ed68135f1d`. Only `untracked` changed (`561f20732d78` to `910dcff888c7`), and the only untracked file is `packaging/notes/v1.4.5.md` (`git ls-files --others --exclude-standard`). So round 02 changed only the release notes, as the handoff says.

## Findings

None.

## Verified claims

- D1 (decision round 01): `packaging/notes/v1.4.5.md:12-15` reads "Roles of blt-loop 1.4.4 keep working with this `blt`: their `--if-version` works, and they take V from the `Hash:` line." This is the text of the changed contract point. It is in Basic English. Checked by reading the file.
- D1, no new places: `git grep -n -i -E "if-version|if_version|Version:|version_of|\"version\""` outside `.blt`, `tests` and `packaging/notes/v1.4.4.md` finds only `src/commands.rs:633` (`OLD_OPTIONS`), `src/mcp.rs:189` (the old MCP name) and the MCP protocol/server version (`src/mcp.rs:7,101`), which do not name the issue hash. `git grep -i version -- loop/` finds nothing.
- Gates (run by me in the worktree): `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo test -q` exit 0, 13 + 252 passed, 0 failed.
- Contract, by probe with `target/debug/blt` in a new temporary repository:
  - `blt show B1` prints `Hash: e39747d1694ea39a` and no `Version:` line. `--json show` has the same value under `hash` and `version`.
  - `update --if-hash H` writes (exit 0). With a stale H: exit 1, "B1 is not at hash …; it changed at …. Nothing was written.", "then update with the new hash.", `Next: blt show B1`.
  - `update --if-version H` writes the same way (exit 0). With a stale H it gives the same refusal, with the new words (exit 1).
  - `--if-hash` and `--if-version` given together: usage error "duplicate option --if-version", exit 2.
  - `blt update --help` and `blt help` name only `--if-hash HASH`. Neither names `--if-version`.
  - MCP `tools/list`: `update` has `if_hash` and no `if_version`. `tools/call update` with `if_version` writes when the hash is current. With a stale value it gives `isError: true` and the same refusal. `if_hash` writes. MCP `show` has `hash` and `version` with the same value.
- Tests named in "Done when" (read in `tests/cli.rs`):
  - `Hash:` in text: `show_gives_the_hash_for_every_status` (21101), assertion at 21118.
  - `hash` in JSON: the same test (21127-21133). `version` equals `hash`: `old_names_of_the_hash_still_work` (21452).
  - `--if-hash` write and refusal: `update_with_an_old_hash_is_refused`, `if_hash_errors_come_in_the_set_order` (21320) and `mcp_update_checks_the_hash`.
  - Old `--if-version` and MCP `if_version` still work: `old_names_of_the_hash_still_work` (21456-21486).
  - No old word in help, `start` and role texts: `help_and_texts_name_if_hash` (21490-21525).
- Mutants (in a copy of the worktree in a temporary directory, with only the named tests run):
  - M1: `OLD_OPTIONS` empty (the CLI `--if-version` is gone). Caught by `old_names_of_the_hash_still_work`.
  - M2: the MCP `if_version` mapping turned off. Caught by `old_names_of_the_hash_still_work`.
  - M3: JSON `version` is a fixed value, not the hash. Caught by `old_names_of_the_hash_still_work`.
  - M4: the hash check refuses only short values. Caught by 5 tests (`update_with_an_old_hash_is_refused`, `if_hash_errors_come_in_the_set_order`, `mcp_update_checks_the_hash`, `closed_issue_with_an_old_hash_is_refused_with_release`, `old_names_of_the_hash_still_work`).
- No mutants for these points, because they are about text and a probe checked them: the `Hash:` label, help, refusal words, README, SPEC, `loop/` texts, `src/instructions.rs` and the release notes.

## Not verified

- That an agent using the role texts of blt-loop 1.4.4 ("V is its `Version:` line") really takes V from the `Hash:` line. The person decided this point (option A, `questions/04-lead.md`); no test can show it. A session that runs a 1.4.4 role against this `blt` would confirm it.
