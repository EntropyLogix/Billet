# Audit: B87, round 05 (lead)

## Verdict

no findings

## Code state

`Code:` line of `blt-loop audit B87`: matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff f64f467cf4de untracked e69de29bb2d1). `git status --short` in `/config/workspace/Billet-b87` at the end: the same six changed files (loop/README.md, loop/bin/loop, loop/roles/config.md, loop/roles/supervisor.md, site/index.html, tests/cli.rs). Base `git merge-base main HEAD` = a5e04be; I read the work as `git diff HEAD`.

## Findings

None.

## Verified claims

Round 04 decision:

- D1: done. `git diff HEAD -- site/index.html`: the tall figure lines `up to 3` / `contract` / `audits` are now `another audit,` / `3 by default` (`site/index.html:162-163`), the same form as `another round,` / `3 by default` next to them. The figcaption (`:63`, `another audit, 3 by default`) and the wide figure (`:114`, `3 audits by default`) have the same meaning.
- D1 "Done when", run by me in the worktree: `grep -n -i -E "up to 3|>contract<" site/index.html` exit 1, no lines; `git ls-files | grep -v '^.blt/' | xargs grep -n -i -E "up to 3|3 contract" | grep -v tests/cli.rs` exit 1, no lines.

Contract notes: the handoff says "None in the header"; the `blt-loop audit B87` header has no `Contract notes:` line. Nothing to check.

Gates (run by me in the worktree):

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -q -- -D warnings`: exit 0.
- `cargo test -q`: exit 0; 11 and 213 passed, 0 failed.

Contract, whole work (diff of `loop/bin/loop`, `loop/roles/supervisor.md`, `loop/roles/config.md` read):

- 1: `role_work` takes `--rounds`, else `PROFILE_ROUNDS` (profile `"rounds"`), else 3 (`loop/bin/loop:3824`); `new_run` writes it as `limit=` and `audits=`; `run_limit` reads `audits`, else `limit` for runs not of kind `one`, else 3. Profile check accepts `"rounds"` only as a whole number from 1 to 9999; `config --show` prints `rounds: N` in the profile line.
- 2: `session start ID audit` refuses at `contract_audit_limit` = run limit + `contract audit: one more audit` notes (`loop/bin/loop:418-421,3470-3476`).
- 3: `Run:` line prints `contract audits: N of M, review rounds: N of M` for new and attached runs (`loop/bin/loop:3830-3837`).
- 4: `grep -n -i "count toward"` over tracked files outside `.blt/`: exit 1, no lines. Supervisor, configurator, `work` help, README and site say that `--rounds` limits each loop on its own.
- 5: changed text read; plain words, one meaning.

Mutants (copy of the worktree in the project `tmp/`, own `CARGO_TARGET_DIR`, only the named tests; deleted after):

| Mutant | Contract point | Tests run | Result |
| --- | --- | --- | --- |
| L1: profile check drops `"rounds"` from the known keys (`loop/bin/loop:2802`) | 1 (profile `"rounds"`) | `loop_rounds_limits_each_loop`, `loop_config_show_prints_the_settings` | killed (`loop_rounds_limits_each_loop`, cli.rs:13149) |

Report 2 mutants M1-M6 cover points 1, 2 and 3; I did not run them again. Points without a mutant: D1, 4 and 5 (text; checked by greps and reading).

## Not verified

- Look of the site figures in a browser. I did not open the page. A browser view at narrow and wide widths would confirm it. The new label is no longer than `another round,` already in the same figure.
