# Handoff: B37, round 02

## Summary

Fixed D1, D2 and D3 from the round-01 decision. Three sentences came back in short form, in crew/roles/common.md, dev.md and designer.md. No Rust code changed.

After the first submission of this round, the person asked for a rebase onto `main`, so that `git merge --ff-only` works later. The work is now one commit, 16b447e "Make the blt-crew skill and role texts short and simple", on top of 737fd80. caf636a on `main` changed the same text in crew/SKILL.md and crew/roles/dev.md; the conflicts are resolved as below.

## Changes

- D1, crew/roles/common.md:3-5: the first sentence now says "Write every message to the person, and every crew document, in the language of the issue description of {{ID}}, or in the person's language if they write in another one." The paragraph has 54 words; the base paragraph (9ac7d2e) has 67.
- D2, crew/roles/dev.md:15-18, **Large work**: added "Continue if the person says so." after the question to the person. The two answers are now both clear: the person sends the issue to the architect (and back with `blt revise`), or the person says to go on and the developer continues.
- D3, crew/roles/designer.md:24-28, **Add to the contract**: added "Keep every decision in one place:" before "if an architecture document exists, do not repeat or change its decisions."
- Rebase, crew/SKILL.md: the description and `argument-hint` have the `config` form and "configurator" from caf636a, in the short wording; "Never start a role (`designer`, `architect`, `dev`, `audit`, `close`, `config`) yourself." is word for word as on `main`. 345 -> 339 words against `main`.
- Rebase, crew/roles/dev.md, **While you work**: the worktree rules from caf636a in short form: work in the worktree under `Worktree:` also when crew started elsewhere; crew keeps that worktree in every round; only a person moves the code by changing the `Worktree:` and `Branch:` lines; do not make another worktree or branch. The sentence `When the `Worktree:` line says "made by` / `crew", crew made that worktree ...` stays word for word with its line break, because a test compares it. The round-01 sentence "If the code is in another worktree, run `{{CREW}} dev {{ID}}` from that worktree to record it" is gone, because caf636a made crew keep the recorded worktree. 540 -> 463 words against `main`.
- crew/README.md merged without conflict; the caf636a text is not changed.
- Words per file, base (9ac7d2e) -> before the rebase: common.md 411 -> 397, dev.md 485 -> 420, designer.md 342 -> 322.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | Text review: crew/roles/common.md:3 "Write every message to the person, and every crew document, ...". Length: `git show 9ac7d2e:crew/roles/common.md \| sed -n '3,8p' \| wc -w` gives 67; `sed -n '3,7p' crew/roles/common.md \| wc -w` gives 54. |
| D2 | Text review: crew/roles/dev.md:17-18 "Continue if the person says so." after "ask the person if it goes to the architect first (they send it back with `{{BLT}} revise`)". No test compares this item; `grep -n "Large work" tests/cli.rs` finds only the architect's item (tests/cli.rs:7298). |
| Rebase | `git merge-base --is-ancestor main HEAD`: exit 0. `grep -c '<<<<<<<\|>>>>>>>' crew/SKILL.md crew/roles/dev.md`: 0 and 0. crew_shows_people_only_the_usage_forms (tests/cli.rs:10185) and crew_project_mode_change_keeps_an_issue_in_progress (assertion tests/cli.rs:9178) pass in the full suite below. |
| D3 | Text review: crew/roles/designer.md:26-28 "Keep every decision in one place: if an architecture document exists, do not repeat or change its decisions." crew_review_loop (tests/cli.rs:7111) passes in the full suite below. |

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0; results 11, 0, 103, 0 passed, 0 failed (before the rebase)
- After the rebase onto caf636a: `cargo fmt --all -- --check` exit 0, `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0, `cargo test --locked --quiet` exit 0 (11, 0, 112, 0 passed, 0 failed). The second rebase onto 737fd80 changed only `.blt/`, no code.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b37
Branch: b37-crew-basic-english
Fingerprint: HEAD 16b447e8d8d8fd1166daa7e2df3dd25916b45758 diff e69de29bb2d1 untracked e69de29bb2d1
