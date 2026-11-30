# Handoff: B36, round 01

## Summary

A project now chooses the crew mode in a `crew` section of `.blt/config.json`. In `worktree` mode, `blt-crew dev ID` makes the issue's linked worktree and branch on the first round. In `checkout` mode, or when the section is missing, crew works where it is started. The `blt` core accepts a `crew` object and does not read it. A new `blt-crew config` role sets the mode. In both modes, once a handoff records a worktree, crew keeps it.

The person made three decisions in this session (developer session, before any code). The contract left these points open:

1. Point 7: `blt-crew config` did not exist yet. B35 defines it, and B35 waits for B36. B36 adds a minimal configurator role that sets only the mode. B35 will add the profiles to the same role later.
2. Point 2, path case: the checkout directory name stays as it is, and only the ID is lower case: `../Billet-b36`, which matches AGENTS.md.
3. Point 5: in both modes, the worktree that a handoff records wins. When crew is started in another directory, it says so plainly and names the recorded path. Only a person moves the code, by editing the `Worktree:`/`Branch:` lines of the handoff. The sentence in `crew/roles/dev.md` about running dev again from another worktree was rewritten. The old "(was: …)" move behaviour is gone, and the two tests that checked it were changed.

The worktree for this issue (`../Billet-b36`, branch `b36-crew-mode`) was made by hand before the change, as AGENTS.md asks.

## Changes

- `src/config.rs`: `parse` accepts the key `crew` when its value is a JSON object (error `crew must be a JSON object` otherwise). Every other unknown key is still `unknown key …`.
- `crew/bin/crew`:
  - `read_mode`/`valid_mode`: a jq filter checks the `crew` section. It reports every problem at once: an unknown key, a missing `mode`, or an unknown mode value. With BLT_DIR, the file is `$BLT_DIR/config.json`.
  - `kept_place`: finds the `Worktree:`/`Branch:` lines recorded in the current round's handoff or, if there are none, in the most recent earlier round.
  - `plan_worktree`: in `worktree` mode, works out `../<checkout dir>-<id lower>` and `<id lower>-<slug of title>` (ASCII lower case, other characters become `-`). It refuses when the path or the branch exists, and names them. It also refuses when there is no git repository, for a bare repository, or when the main checkout is detached.
  - `make_worktree`: runs `git worktree add -b`.
  - `role_dev`: checks the mode and the place before it claims, so a refusal leaves the issue open and creates no handoff. It prints a `Crew mode:` line, and a `Worktree:` line that says "made by crew from BRANCH" or "work there, not in X where crew was started".
  - `role_config`: the new configurator. It prints the current mode or the problems and does not refuse on an invalid section.
  - `usage`: adds `blt-crew config`.
- `crew/roles/config.md` (new): the configurator steps. It shows the section, explains the modes, asks the person, shows the whole file, writes only after confirmation, does not commit, then runs `blt-crew config` and `blt check`.
- `crew/roles/dev.md`: the place of the code (recorded worktree wins; only a person moves it; in `worktree` mode, do not make another worktree).
- `crew/SKILL.md`: `config` added to the syntax, the argument hint, and the list of roles an agent never starts itself.
- `SPEC.md`, `README.md`: the `crew` section of `.blt/config.json`.
- `crew/README.md`: the "Worktrees" section (the modes, `blt-crew config`, mode change, recorded worktree wins) and the Layout section.
- `tests/cli.rs`: 7 new tests, and changed assertions in `crew_linked_worktree`, `crew_follows_blt_dir`, and `crew_shows_people_only_the_usage_forms`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. The core accepts a `crew` object; other unknown keys are still errors; crew validates and lists every problem | `config_accepts_a_crew_object_and_no_other_key` tests/cli.rs:10663 (list and check pass with crew objects; `crew` string/null and key `other` are refused, assertions near :10687). `crew_project_mode_refuses_an_invalid_section_with_every_problem` tests/cli.rs:8976: three problems in one refusal :8986, missing mode :8989, issue stays open :9008, `blt-crew config` lists the same problems :9016 |
| 2. `worktree` mode makes the worktree and branch from the main checkout's branch, prints the directory; existing path/branch refused; later rounds use the recorded one | `crew_project_mode_worktree_makes_and_keeps_the_issue_worktree` tests/cli.rs:8877: slug branch `b1-make-w-s-api-v2` :8886, line with "made by crew from trunk" :8897, branch :8908, HEAD is the tip of `trunk` :8912, round 02 after rework uses the recorded worktree :8958, only one worktree made :8970. `crew_project_mode_refuses_an_existing_path_or_branch` tests/cli.rs:9023: path :9035, path and branch :9044, branch only, nothing claimed or created, then it succeeds after the branch is removed |
| 3. `checkout` mode works in the checkout where crew is started | `crew_project_mode_without_a_section_and_in_checkout_mode` tests/cli.rs:8850 and the recorded `Worktree:`/`Branch: main` lines :8864 |
| 4. No section: works as checkout, prints one line naming `blt-crew config`; an invalid section is an error | tests/cli.rs:8830 (the line) and :8834 (exactly one such line); invalid section: see item 1 |
| 5. Mode change keeps an issue in progress | `crew_project_mode_change_keeps_an_issue_in_progress` tests/cli.rs:9070: checkout→worktree keeps the main checkout :9083, worktree→checkout keeps the linked worktree :9098, no section keeps it too, a person moves it by editing the handoff :9128, a recorded worktree that is missing is refused :9144. `crew_linked_worktree` :8189 and `crew_follows_blt_dir` :7922: the recorded worktree wins when dev is started elsewhere |
| 6. The closer takes the way to integrate from the handoff | No change needed: `role_close` reads `Worktree:`/`Branch:` from the handoff and picks `closer-branch.md` for a linked worktree (crew/bin/crew:1107). The worktree crew makes is an ordinary linked worktree on its own branch. Existing `crew_closer` tests (tests/cli.rs:9185 and the following ones) pass unchanged. No closer test runs on a worktree made by crew mode. |
| 7. `blt-crew config` sets the mode, writes only after confirmation, does not commit | `crew_config_role` tests/cli.rs:9152: header :9157, instruction text (confirm, run again, no commit, `blt check`) :9163, mode shown from a subdirectory :9174, the command writes nothing itself :9179; `usage: blt-crew config` for extra arguments. The confirmation itself is done by the agent's role text (crew/roles/config.md steps 3–5); no test can check what an agent does |
| 8. Docs and tests | SPEC.md (config.json paragraph), README.md ("Issue numbers"), crew/README.md ("Worktrees", "Layout"), crew/roles/dev.md, crew/SKILL.md. `crew_shows_people_only_the_usage_forms` tests/cli.rs:10114 checks the SKILL.md role list and that every documented `blt-crew …` form is a usage form |

## Checks run

All in `/config/workspace/Billet-b36`, after the last edit:

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: lib 11 passed, cli 110 passed, 0 failed
- `cargo +1.89 test --locked` (MSRV): lib 11 passed, cli 110 passed, 0 failed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b36
Branch: b36-crew-mode
Fingerprint: HEAD 9ac7d2efce547ed5e372ecb53866711ed2b530d0 diff 16efe1799444 untracked 6df743cbdc22
