# Handoff: B50, round 01

## Summary

blt-crew is now blt-loop: directory `loop/`, script `loop/bin/loop`, command and skill `blt-loop`, project config key `"loop"`, user file `blt/loop.json`. No aliases and no migration. `git grep -n -i crew` outside `.blt/` finds nothing. All gates pass.

## Changes

- `git mv crew loop` and `git mv loop/bin/crew loop/bin/loop` (renames staged, not committed).
- `loop/bin/loop`: `CREW*` variables and `{{CREW}}`/`{{CREW_FILE}}` placeholders are `LOOP*`/`{{LOOP}}`/`{{LOOP_FILE}}`; self-detection `*/skills/blt-loop/bin/loop`; jq check of the `loop` section; `blt/loop.json`; state dir `blt-loop/`; `.loop-tmp` suffix; `loop-close-index`; headers `Loop mode:`, `Loop file:`; text "blt-loop works/was started/made by blt-loop"; skill paths `skills/blt-loop/SKILL.md`; probe text `blt-loop-probe-ok`; session calls `/blt-loop`, `$blt-loop`.
- `loop/SKILL.md`, `loop/agents/openai.yaml`, `loop/install.sh`: name, description, allowed tools, all five install paths, command forms.
- `loop/roles/*.md`, `loop/templates/handoff.md`, `loop/README.md`: "crew" as the tool is "blt-loop"; "crew documents/mode/file/section/settings/role" is "loop ...".
- `src/config.rs`: the core accepts the key `"loop"`, not `"crew"`; error "loop must be a JSON object".
- `README.md`, `SPEC.md`, `AGENTS.md`: names, paths, anchor `#optional-blt-loop`, config example.
- `tests/cli.rs`: all names, paths and expected texts. Rust helpers: `crew()` is `blt_loop()` (`loop` is a Rust keyword), `let loop_dir`, `set_crew(.., section)` is `set_loop(.., section)`. The check "refusal names the script" is now `!err.contains("bin/loop")`, because "loop" is also a normal word in messages.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `loop/`, `loop/bin/loop`, command `blt-loop` | `git diff --cached -M --name-status`: 28 `R` entries `crew/... -> loop/...`; tests/cli.rs:7101 runs `loop/bin/loop`; `loop_review_loop` tests/cli.rs:7269 passes |
| 2. Skill name, forms, `openai.yaml`, install paths | `loop_shows_people_only_the_usage_forms` tests/cli.rs:11929 (checks `/agents:blt-loop` in docs, tests/cli.rs:12052); `loop_install_and_uninstall` tests/cli.rs:14681 (paths of Claude Code, Codex/Devin, both Antigravity, tests/cli.rs:14701, 14773) |
| 3. Config `"loop"` key and `blt/loop.json` | `config_accepts_a_loop_object_and_no_other_key` tests/cli.rs:14963; src/config.rs:22,26; `loop_config_shows_the_loop_file_and_probes_agents` tests/cli.rs:10914 and expected header tests/cli.rs:10097 (`xdg-config/blt/loop.json`); `loop_work_checks_the_loop_file_and_chooses_a_profile` tests/cli.rs:10422. Probe with `target/debug/blt list` in a temp registry: `"crew"` key gives `blt: .blt/config.json: unknown key "crew"` (rc 1), `"loop"` key gives rc 0. This repository's `.blt/config.json` is `{"prefix": "B"}` with no `crew` key, so it needs no change. `%APPDATA%` path: loop/bin/loop `loop_file()` prints `%s/blt/loop.json`; not verified on Windows |
| 4. Texts, `Next:` lines, headers, `.loop-tmp`, READMEs | `git grep -n -i crew -- ':!.blt'` gives no output, exit 1; header text checked by `loop_project_mode_without_a_section_and_in_checkout_mode` tests/cli.rs:9667 |
| 5. Subcommand names unchanged | usage in loop/bin/loop keeps `dev`, `audit`, `close`, `work`, `archive`, `config`, `status`, `flow`; `loop_shows_people_only_the_usage_forms` tests/cli.rs:11929 passes |
| 6. Tests updated; no `crew` in grep | `cargo test -q`: 11 + 158 passed, 0 failed; `git grep -n -i crew -- ':!.blt'` exit 1 |

## Checks run

- `cargo fmt`: no diff left.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0, no output.
- `cargo test -q`: all suites ok (11 passed, 158 passed, 0 failed).
- `git grep -n -i crew -- ':!.blt'`: no output.

## Disputed

- Worktree: blt-crew printed `Worktree: /config/workspace/Billet (branch main)`, because the crew mode is not set. AGENTS.md says every issue works on its own branch in `../Billet-bN`, and AGENTS.md comes before the crew rules. So the work is in `/config/workspace/Billet-b50` on branch `b50`, made from `main` at 11e1ec7. The lines below record that place.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b50
Branch: b50
Fingerprint: HEAD 11e1ec75ed2f357d28da2edecd9be3c143e07d2f diff b762d99da2a0 untracked e69de29bb2d1
Change: 3c6788a2103c928d4654af868ad512d92782b701
