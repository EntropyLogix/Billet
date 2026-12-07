# Audit: B106, round 02 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B106`: `Code: matches the handoff (HEAD ef57d5ea02bb diff 365eb5c9bb4e untracked 15192bf10b58)`. Audited the worktree `/config/workspace/Billet-b106` against `ef57d5e`.

## Findings

None.

## Verified claims

- Previous decision:
  - D1: `git ls-files -co --exclude-standard loop/bin` lists only `loop/bin/loop`; `grep -rn -i python loop/ README.md install.sh` prints nothing. `receive` is `role_receive` in `loop/bin/loop` (dispatcher `receive)` case).
  - D2: no `protection` or `/rules/` call in `loop/bin/loop` (grep). `receive_fetch_base` (5010) fetches the base from `origin`, stops when it moved, and checks `merge-base --is-ancestor` base candidate; then `receive_recheck` and `gh pr merge --rebase --match-head-commit` (5030). Protection text is gone from `README.md`, `loop/README.md`, `CONTRIBUTING.md`.
  - D3: in `role_receive`, before `receive_run_audits`: `receive_merge_settings` (rebase allowed, write access, head, draft, merge queue, auto-merge), `receive_workflow_id`, `receive_recheck`, `receive_fork_remote_ok`, and `receive_ci_inspect` when there is no repair (a failed CI stops before the audit). After acceptance the same checks run again before the lease push and CI approval.
  - D4: `README.md:30-31` and `install.sh:15-16` name `gh`, logged in, for receive.
- Safety, read in `loop/bin/loop`: audit agents start with `env -i` and only the agent env names, in a scratch dir, `claude --tools ''`, `codex --sandbox read-only --disable shell_tool`, `agy --mode plan`; `GIT_*` and `BLT_DIR` are unset; `core.hooksPath=/dev/null`, no submodules, no autostash, no gpg, `protocol.ext.allow never`. A workflow change is audited at its merge base and never pushed, approved or merged.
- Gates (lead run in the worktree, `TMPDIR` and `CARGO_TARGET_DIR` outside it): `sh -n loop/bin/loop`, `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`: pass. `cargo +1.89 test --locked --quiet`: pass (13 + 297).
- Mutants (in a copy under a temporary dir):
  - lead rejection ignored (`if [ "$RECEIVE_ACCEPTED" != yes ]` made false): `loop_receive_stops_for_safety` fails at `tests/cli.rs:25528`. Caught.
  - both stops in `receive_fetch_base` removed: the receive tests still pass, because `receive_recheck` (3772) runs next and stops on the same base move (`tests/cli.rs:26756`, `moved during the run`). The contract point (no merge after a base move) still holds; the ancestor check cannot fail when the base did not move, as the candidate is built on that base. Not a finding.
  - No mutants for docs, help and usage (text points).

## Not verified

- Live GitHub and live audit CLIs: the tests use a fake `gh` and fake sessions; agy is not in the fixtures.
- An audit session has 300 s; a large diff with high effort may need more. A first live run shows it.
- The base can move between `receive_fetch_base` and `gh pr merge`; the person accepted this window (round 01, point 7).
