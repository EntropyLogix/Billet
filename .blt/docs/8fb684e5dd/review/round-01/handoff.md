# Handoff: B178, round 01

## Summary

Prepared Release 1.5.3 metadata (`Cargo.toml`, `Cargo.lock`, `README.md`) and
release notes (`packaging/notes/v1.5.3.md`) for all 27 closed issues since
`v1.5.2`. Passed `packaging/check-release.sh 1.5.3 v1.5.3`, all README gates
and `cargo package --locked --allow-dirty`. Left `blt release 1.5.3`, the tag
and publishing for the person.

## Changes

- `Cargo.toml:4`: version `"1.5.2"` -> `"1.5.3"`.
- `Cargo.lock:7`: package `blt` version `"1.5.2"` -> `"1.5.3"`.
- `README.md:152`: source install tag `v1.5.2` -> `v1.5.3`.
- `packaging/notes/v1.5.3.md`: wrote the changes since 1.5.2 for the 27
  closed issues without a release: navigator cruise, save/load, commit, model
  check, stats, verdict check, opencode, long-step lines, waiting signal,
  number holds, receive changes, fingerprint, archive, Windows install and
  test fixes. Kept the B154 Windows install text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1.5.2 is released (B175 closed) | `cd /config/workspace/Billet && blt show B175` shows `status: closed` and `release: "1.5.2"`; tag `v1.5.2` is at `74b581f`. |
| All dependencies are closed and main has them | `blt show ID` for all 20 dependencies (`B168 B172 B177 B170 B171 B173 B175 B179 B182 B188 B181 B103 B125 B137 B121 B154 B165 B167 B187 B174`) shows `status: closed`. `git log --oneline v1.5.2..main -- . ':!.blt'` lists 27 commits, one for each closed issue without a release since 1.5.2 (`B103 B117 B118 B121 B125 B126 B137 B139 B140 B145 B154 B165 B166 B167 B169 B170 B171 B172 B173 B174 B177 B179 B181 B182 B185 B187 B188`), all on main `e7a5436`. |
| `Cargo.toml`, `Cargo.lock` and `README.md` name 1.5.3, and `packaging/notes/v1.5.3.md` names the changes since 1.5.2 | `sh packaging/check-release.sh 1.5.3 v1.5.3` exited 0 (`release check: 1.5.3`); `cargo package --locked --allow-dirty` exited 0 (`Packaged 113 files`, `Verifying blt v1.5.3`); `packaging/notes/v1.5.3.md` names all 27 issues above in its sections (`Navigator`, `blt-loop receive, sync and contribute`, `Fingerprint and archive`, `Install`, `Registry and tests`). |
| The gates from the README pass on main | In `/config/workspace/Billet-b178` (branch `b178-release-1-5-3` from main `e7a5436`): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (745 passed, 1 ignored); `cargo +1.89 test --locked --quiet` exit 0; `cargo package --locked --allow-dirty` exit 0. The closer runs the gates again on main after the merge. |
| `blt release 1.5.3` names the closed issues of this release | `not verified`: per `loop/roles/dev.md` and `README.md` (`### Releases`), the developer does not run `blt release`, tag or publish. After B178 closes, the person runs `packaging/release.sh 1.5.3`, which runs `blt release 1.5.3` and seals the 27 closed issues above plus B178. |

## Contract notes

None (no `Contract notes:` line in the header).

## Checks run

In `/config/workspace/Billet-b178`:
- `sh packaging/check-release.sh 1.5.3 v1.5.3`: exit 0 (`release check: 1.5.3`)
- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 + 60 + 648 + 23 = 745 passed, 1 ignored)
- `cargo +1.89 test --locked --quiet`: exit 0
- `cargo package --locked --allow-dirty`: exit 0 (`Packaged 113 files`; compiled `blt v1.5.3`)
- `cargo test --locked --quiet release_metadata`: exit 0
- `git status --short --untracked-files=all`: only `M Cargo.lock`, `M Cargo.toml`, `M README.md`, `M packaging/notes/v1.5.3.md`
- `blt-loop fingerprint`: exit 0, no untracked-file warnings

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b178
Branch: b178-release-1-5-3
Fingerprint: HEAD e7a54368d5bc0bb0763138cce011f72e278e7a03 diff 763118bd3894 untracked e69de29bb2d1
Change: 072ac7e0c0afa9e3afb7f731ddeebe9a61af5d26
Change base: e7a54368d5bc0bb0763138cce011f72e278e7a03
Change tree: f3de7f0b7bca9f8a7de57f5c1eef50895e5903de
