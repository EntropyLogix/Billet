# Audit: B87, round 03 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B87 --extra 2` printed `Code:  matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff aea65a8142e7 untracked e69de29bb2d1)`. Audited the worktree `/config/workspace/Billet-b87` as it is: `git diff` against `a5e04be` (the merge base with `main`), 5 changed files, no new files. `git status --short` after the audit: the same 5 files, no change by this audit.

## Findings

### 2-1 (P3) The Billet site still says "up to 3 contract audits"

- Where: `site/index.html:114` (`<text ...>up to 3 contract audits</text>`) and `site/index.html:63` (figcaption: "Contract audit returns to Designer or Architect for up to 3 contract audits. Lead returns to Developer for another round, 3 by default.").
- Problem: after this change the contract audit limit is N from `--rounds`, or `"rounds"` of the profile, or 3 (contract 1). The site gives 3 as a fixed limit, and gives the review round limit as "3 by default"; the two texts now say different things about the same N. The site is not in the list of contract 4, so this is a small inconsistency, not a break of the contract.
- Reproduce: `git ls-files | grep -v '^.blt/' | xargs grep -n -i "3 contract"` in the worktree → `site/index.html:63` and `site/index.html:114`.
- Expected: the site says that the contract audit limit is 3 by default, the same as for review rounds (or the lead records the site as outside B87).

## Verified claims

Previous decision (`round-02/decision.md`):

- D1, `"rounds"` of a profile chosen with `--profile NAME`: test read (`tests/cli.rs:13233-13239`, asserts `Run:   new; contract audits: 0 of 10, review rounds: 0 of 10` and `Profile: other (`, empty stderr through `clean`). Mutant M1 (`.supervisor.profiles[$name].rounds` → `.supervisor.profiles[.supervisor.default].rounds`): killed at `tests/cli.rs:13235`.
- D2, a `session one` run keeps the limit of the last `work` run: test read (`tests/cli.rs:13327-13358`). Mutant M2 (`audits=$(run_limit)` → `audits=3` in `new_run`): killed at `tests/cli.rs:13358`.
- D3, run file without `audits=`: test `loop_run_file_without_audits_key` read (`tests/cli.rs:13363-13419`; kind `one`, `limit=1` → `audits: 1 of 3`; kind `work`, `limit=4` → `audits: 1 of 4`). Mutant M3 (drop ` && [ "$(value "${RUN_FILE:-}" kind)" != one ]` in `run_limit`): killed at `tests/cli.rs:13415`.

Contract points (diff of `loop/bin/loop`, `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/config.md` read):

- 1, one limit N for each loop, from `--rounds`, then profile `"rounds"`, then 3: `loop/bin/loop` `role_work` (`limit=` empty, then `${PROFILE_ROUNDS:-3}`), `choose_roles` (`PROFILE_ROUNDS`), `new_run` (`audits=`). Extra mutants: M7 (`limit=${PROFILE_ROUNDS:-3}` → `limit=3`) killed at `tests/cli.rs:13191`; M8 (`audits=$2` → `audits=${PROFILE_ROUNDS:-3}`, so `--rounds` is not used for audits) killed at `tests/cli.rs:13228`. `config --show` and the `"rounds"` check: asserts at `tests/cli.rs:13149-13155` and `13275-13284` read; no mutant, the config text is checked by these asserts and a mistake costs little.
- 2, `session start ID audit` refused at the limit, `one more audit` lets one more start: `session_start` and `contract_audit_limit` read. Extra mutants: M9 (drop `+ extra_n`) killed at `tests/cli.rs:13216`; M5 (`-ge "$(run_limit)"` → `-ge 3` in the `go to dev` condition) killed at `tests/cli.rs:7521` in `loop_rounds_limits_each_loop`.
- 2/status, `status` reads the run of the issue: extra mutants M4 (drop the new `state_dir` line in `role_status`) killed at `tests/cli.rs:13358`; M6 (drop `[ "$1" = work ] || audits=$(run_limit)` in `new_run`) killed at `tests/cli.rs:13316`.
- 3, `work` header shows both counts: `loop/bin/loop:3830` read; asserts at `tests/cli.rs:13192`, `13217`, `13229`, `13236`, `13323`, `13331`. Covered by M7, M8, M9.
- 4, documents and help: diff read; the text "Contract audits do not count toward `--rounds`" is gone (`grep` for "do not count toward" in tracked files → no result). `work` help (`loop/bin/loop:45-49`), `loop/README.md:84-104` and `:117-149`, `:237-244`, `loop/roles/supervisor.md:47-67`, `loop/roles/config.md:55-74` say that `--rounds` limits each loop on its own. Text point; no mutant. See 2-1 for the site.
- 5, Basic English: changed text read; short, one meaning. Text point; no mutant.

Gates, run by this audit in `/config/workspace/Billet-b87`:

- `cargo fmt --all -- --check` → exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0, no output.
- `cargo test --locked -q` → 11 passed, 213 passed, 0 failed; exit 0.

Mutants were made in a copy of the worktree in a temporary directory (`loop/bin/loop` changed by exact string replacement, each pattern found once, the file restored and compared after each), each run with `cargo test --locked -q --test cli NAME -- --exact`. All 9 mutants were killed.

## Not verified

- Behavior with a real agent session (not the test stub): `work` with a profile `"rounds"` and a person who answers `one more audit` in a live run. A live `blt-loop work` run with a profile that has `"rounds": 2` would confirm it.
- The count of contract audits is for the issue and the limit is for the run: after `work ID --rounds 5` and 4 audits, a new `work ID` without `--rounds` shows `contract audits: 4 of 3` and refuses a new audit at once. This follows from contract 1 and 2 as written; a person's answer on the wanted behavior would confirm it is as meant. Not reproduced by a probe; seen only in the code (`contract_audit_limit` reads only the current run file).
