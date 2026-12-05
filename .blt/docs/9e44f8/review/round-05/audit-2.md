# Audit: B87, round 05 (2)

## Verdict

no findings

## Code state

`Code:` line of `blt-loop audit B87 --extra 2`: matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff f64f467cf4de untracked e69de29bb2d1). `git status --short` in `/config/workspace/Billet-b87` at the end of the audit: the same six changed files (loop/README.md, loop/bin/loop, loop/roles/config.md, loop/roles/supervisor.md, site/index.html, tests/cli.rs), HEAD a5e04be. I read the work as `git diff HEAD` (base = `git merge-base main HEAD` = a5e04be).

## Findings

None.

## Verified claims

Round 04 decision:

- D1 (tall figure says the contract audit limit is 3 by default): done. `site/index.html:162-163` are `another audit,` / `3 by default`, the same form as the review round label at `:164-165` (`another round,` / `3 by default`), and the same meaning as the wide figure `:114` (`3 audits by default`) and the figcaption `:63` (`another audit, 3 by default`). The old lines `up to 3` / `contract` / `audits` are gone (read in `git diff HEAD -- site/index.html`).
- D1 "Done when" greps, run by me in the worktree: `grep -n -i -E "up to 3|>contract<" site/index.html` exit 1, no lines; `git ls-files | grep -v '^.blt/' | xargs grep -n -i -E "up to 3|3 contract" | grep -v tests/cli.rs` exit 1, no lines.
- `<svg` and `</svg>` counts in site/index.html: 3 and 3, the same as at HEAD (the edit did not break the markup).

Gates (run by me in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0.
- `cargo test -q`: exit 0; 11 and 213 passed, 0 failed (handoff numbers confirmed).

Contract, whole work (diff read; text and grep checks):

- 1, 4: `grep -n -i "count toward"` over tracked files outside `.blt/` gives no lines; README `loop/README.md:99-104`, supervisor `loop/roles/supervisor.md:48-67`, configurator `loop/roles/config.md:55-57,73-74`, `work` help `loop/bin/loop:45-49` say that `--rounds` (else profile `"rounds"`, else 3) limits each loop on its own.
- 2: refusal of `session start ID audit` uses `contract_audit_limit` = run limit + `one more audit` notes (`loop/bin/loop:416-421,3470-3476`); dev refusal at the review limit still reads `limit` of the run file (`loop/bin/loop:3373`), which `role_work` now fills from `--rounds`, else `PROFILE_ROUNDS`, else 3 (`:3824`).
- 3: header line `Run:   new; contract audits: N of M, review rounds: N of M` (`loop/bin/loop:3830-3837`); asserted in tests/cli.rs (for example `loop_rounds_limits_each_loop`, `loop_contract_audit_limit_and_person_answer`).
- 5: changed text read; short, plain words, one meaning. No finding.

Mutants (copy of the worktree in `/config/workspace/Billet/tmp/b87-r05-audit2`, own `CARGO_TARGET_DIR`, only the named tests run; each mutant changes one line of `loop/bin/loop`):

| Mutant | Contract point | Tests run | Result |
| --- | --- | --- | --- |
| M1: `contract_audit_limit` uses fixed 3, not `run_limit` (`:420`) | 1, 2 | `loop_rounds_limits_each_loop` | killed (cli.rs:13191) |
| M2: `go to dev` refusal compares with fixed 3 (`:3473`) | 2 | `loop_rounds_limits_each_loop` | killed (cli.rs:7521, "must refuse") |
| M3: `work` ignores profile `"rounds"` (`limit=3`, `:3824`) | 1 | `loop_rounds_limits_each_loop` | killed (cli.rs:13191) |
| M4: `run_limit` drops the `kind != one` condition (`:414`) | 1, 3 | `loop_status_audit_limit_ignores_one_runs`, `loop_run_file_without_audits_key` | killed (cli.rs:13415) |
| M5: profile check drops `.rounds > 9999` (`:2804`) | 1 (configurator) | `loop_rounds_limits_each_loop` | killed (cli.rs:13277) |
| M6: `new_run` of a one-role run keeps its own limit as `audits` (`:2963`) | 1, 3 | `loop_status_audit_limit_ignores_one_runs`, `loop_run_file_without_audits_key` | killed (cli.rs:13316) |

Points without a mutant: D1, contract 4 and 5 (text and documents; checked by greps and reading), `config --show` line `rounds: N` (text output; asserted in `loop_config_show_prints_the_settings` and `loop_rounds_limits_each_loop`).

## Not verified

- Look of the tall and wide figures in a browser (line length of `another audit,` next to the boxes). I did not open the page. A browser view of site/index.html at narrow and wide widths would confirm it. Not a finding: it is the same length as `another round,` at `:164`, which was already there.
