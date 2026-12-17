# Audit lead: B178, round 01

Code: matches the handoff (HEAD e7a5436, diff 763118bd3894).

## Verified claims

- B175 closed, release 1.5.2: `blt show B175`. OK.
- All 20 dependencies closed: `blt show` on each, all `status: closed`. OK.
- Main has them: `git log v1.5.2..main -- . ':!.blt'` gives 27 commits. The registry has 27 closed issues with `release: null` (grep of `.blt/open/*.md`). Same count as the notes cover. OK.
- Version in `Cargo.toml`, `Cargo.lock`, `README.md`: `git diff main` shows only 1.5.2 -> 1.5.3 on those lines. `sh packaging/check-release.sh 1.5.3 v1.5.3` exit 0. OK.
- Notes `packaging/notes/v1.5.3.md`: read in full; sections match the closed issues and the style of v1.5.2.md. OK.
- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -D warnings` exit 0; `cargo test --locked --quiet` all ok (14, 60, 648 + 1 ignored, 23). Not run: `cargo +1.89` and `cargo package` (the handoff claims them; same files, not repeated).
- `blt release 1.5.3`: not run by design (person's step after close). Not a finding.

First-round cases (files, failure in the middle, parallel work, repository, system, restart):
`not used here, because` the change is four text/metadata files with no new behavior. Only the existing `release_metadata` tests apply.

Mutants: `not used here, because` no contract point is about product behavior; all are about text, version and configuration.

## Contract notes

None in the handoff header; none required.

## Findings

None.

## Not verified

- `cargo +1.89 test` and `cargo package --locked --allow-dirty`: handoff claim only. The closer runs the gates again on main.
- Accuracy of each note line against its issue: spot read only.

## Verdict

accepted
