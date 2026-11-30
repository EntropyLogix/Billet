# Audit: B24, round 03 (lead)

## Verdict

accepted: no findings. Round-02 D1-D4 are done, the gates pass, and every
contract point has a mutant that the tests kill.

## Code state

`Code:` line from crew: matches the handoff (HEAD 5d66cb3, diff
0baaba5adcb9, untracked e69de29bb2d1). The worktree HEAD is 5d66cb3; `main`
is now at 1c1647f, so the branch needs `git rebase main` before integration
(not a finding).

## Findings

None.

## Verified claims

- Gates, run in /config/workspace/Billet-b24: `cargo fmt --all -- --check`
  exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0;
  `cargo test --locked` exit 0 (lib 11, cli 76 passed);
  `cargo +1.89 test --locked` lib 11, cli 76 passed. The suite also passes
  with an inherited `BLT_DIR=/nonexistent/.blt` (the test helpers remove the
  variable, tests/cli.rs:51 and 7305).
- Round-02 D1 (printed commands with a relative `BLT_DIR`): read
  crew/bin/crew:117-133 and the test `crew_prints_commands_for_relative_blt_dir`
  (tests/cli.rs:8174-8228: the `Read:` command is run with `sh -c` and
  `BLT_DIR=b/.blt`, it shows the issue from `S/b`, the instructions print the
  same command, `status` reads the handoff back). Probe: registry in
  `S/my dir/b`, `BLT_DIR="my dir/b/.blt" crew dev B1` from `S` prints
  `cd '…/S/my dir/b' && BLT_DIR='…/S/my dir/b/.blt' blt show B1`; run with
  `sh -c` in `S` with the same `BLT_DIR`, it shows the issue from `S/my dir/b`
  (quoting of a path with a space works). `Next:` lines that print
  `blt close`/`blt approve` without `cd` run in the shell that ran crew,
  where the relative value still names the same registry. crew/README.md
  "Worktrees" documents the `cd ROOT && BLT_DIR=REGISTRY blt ...` form.
- Round-02 D2: test `crew_follows_blt_dir_from_bare_repository_worktree`
  (tests/cli.rs:8230-8297) read; it asserts the refusal without `BLT_DIR`,
  `Root:`, the handoff in the named registry, the claim, and unchanged
  `.blt` in main and the worktree.
- Round-02 D3: test `init_names_ignored_blt_dir_when_it_refuses`
  (tests/cli.rs:1380-1420) read. Probes: in a read-only directory with
  `BLT_DIR` set, `blt init --no-hooks` prints
  `blt: create .blt: Permission denied (os error 13)` and the
  `blt: warning: BLT_DIR=… is ignored; …` line, exit 1; `blt init extra` and
  `blt init --json` print the usage error, the warning line, and the usage,
  exit 2; over MCP the nesting refusal gives `isError` true with both lines.
- Round-02 D4: `#[cfg(unix)]` appears once before `crew_follows_blt_dir`
  (tests/cli.rs:8055); no doubled attribute anywhere in tests/cli.rs.
- Mutants: run in a copy of the worktree under the main checkout's ignored
  `tmp/`, one at a time, `cargo test --locked --test cli` after each, copy
  deleted afterwards. The first copy lacked README.md, SPEC.md,
  `packaging/`, the install scripts and similar files, so six tests that
  read those files failed in every run (`crew_shows_people_only_the_usage_forms`,
  `init_keeps_antigravity_on_agents_without_a_hook`, `every_command_contract`,
  `readme_documents_antigravity_integration_contract`,
  `readme_documents_shell_completion`,
  `release_scripts_trust_only_published_checksums`). The unmutated copy
  failed in exactly these six; with the files added it passed 76 of 76.
  Every mutant below also failed other tests, named here, so each one is
  killed:
  - M01 `discover_raw` ignores `BLT_DIR` (every command uses it): killed by
    `blt_dir_names_registry_from_unrelated_directory`, `mcp_uses_blt_dir`,
    `blt_dir_refuses_invalid_values_without_fallback`, the crew tests, and
    others.
  - M02 worktree redirection checked before `BLT_DIR` (precedence): killed
    by `blt_dir_precedes_linked_worktree_redirection`, `crew_follows_blt_dir`,
    `crew_follows_blt_dir_from_bare_repository_worktree`.
  - M03 directory that holds `.blt` accepted (one form only): killed by
    `blt_dir_refuses_invalid_values_without_fallback`.
  - M04 invalid value falls back to the search: killed by
    `blt_dir_refuses_invalid_values_without_fallback`, `mcp_uses_blt_dir`,
    `crew_follows_blt_dir`, `blt_dir_resolves_parent_after_symbolic_link_like_the_os`.
  - M05 refusal names the joined path instead of the value: killed by
    `blt_dir_refuses_invalid_values_without_fallback`.
  - M06 `redirection` ignores `BLT_DIR` (Registry line in show, check,
    start, hook): killed by 7 tests, among them
    `blt_dir_names_registry_from_unrelated_directory` and `mcp_uses_blt_dir`.
  - M07 `check --json` keeps the old array shape without `BLT_DIR`: killed
    by 7 tests, among them `damaged_registry_by_problem_kind` and
    `mcp_cli_parity_all_tools`.
  - M08 `init` follows `BLT_DIR`: killed by `init_ignores_blt_dir`,
    `init_names_ignored_blt_dir_when_it_refuses`, `mcp_uses_blt_dir`.
  - M09 init warning dropped on success: killed by `init_ignores_blt_dir`,
    `mcp_uses_blt_dir`.
  - M10 init warning only on success (round-02 D3): killed by
    `init_names_ignored_blt_dir_when_it_refuses`.
  - M11 empty `BLT_DIR` treated as set: killed by
    `blt_dir_names_registry_from_unrelated_directory`, `init_ignores_blt_dir`,
    `init_names_ignored_blt_dir_when_it_refuses`.
  - M12 crew ignores `BLT_DIR`: killed by the three crew `BLT_DIR` tests.
  - M13 crew keeps the relative value (round-02 D1 mutant): killed by
    `crew_prints_commands_for_relative_blt_dir`.
  - M14 crew does the worktree lookup also with `BLT_DIR` (round-02 D2
    mutant): killed by `crew_follows_blt_dir_from_bare_repository_worktree`.
  - M15 crew prints `cd ROOT && blt` without `BLT_DIR=`: killed by
    `crew_follows_blt_dir`, `crew_prints_commands_for_relative_blt_dir`.
  - M16 the unlocated-worktree refusal does not point to `BLT_DIR` (B23
    note): killed by `blt_dir_precedes_linked_worktree_redirection`.
  - M17 text `start` without the Registry line: killed by
    `blt_dir_names_registry_from_unrelated_directory`.
  - M18 text `show` without the Registry line: killed by 3 tests.
  - M19 text `check` without the Registry line: killed by
    `blt_dir_names_registry_from_unrelated_directory`.
  - M20 `start --hook-json` without the Registry line: killed by
    `blt_dir_names_registry_from_unrelated_directory`.
  - M21 a relative value stays relative in the reported registry path:
    killed by `blt_dir_names_registry_from_unrelated_directory`,
    `crew_prints_commands_for_relative_blt_dir`.
  - M22 JSON `start` without `registry` under `BLT_DIR`: killed by 5 tests,
    among them `mcp_uses_blt_dir` and the crew tests.
- Docs read: README.md "Registry location", the linked-worktree paragraph,
  the MCP `BLT_DIR` example, the `check --json` shape; SPEC.md `BLT_DIR`
  paragraph, linked-worktree paragraph, "Registry Check", acceptance list;
  crew/README.md "Worktrees" and "Layout"; crew usage text. They match the
  code and the probes.
- Subtasks: `blt tree B24` lists none.

## Not verified

- Windows behavior (`resolve_os` falls back to lexical `normalize`): no
  Windows machine; rejected as a change in round 01.
