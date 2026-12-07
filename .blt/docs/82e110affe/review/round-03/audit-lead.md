# Audit: B113, round 03 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B113`: `Code: matches the handoff (HEAD d97bec0eabda diff 6300c0172c5c untracked 46433eb46f82)`. Audited the worktree `/config/workspace/Billet-b113` against `d97bec0`.

## Findings

### lead-1 (P2) The notes language is still in the tool and the role

- Where: `loop/bin/loop` (`navigator language`, `nav_settings` key `language`, `Language:` line at start), `loop/roles/navigator.md` (5 lines name language), `loop/README.md` (5 lines), `tests/cli.rs:25279`.
- Problem: the contract changed today (lead note 2026-12-07 05:25:10): no language command or setting; the role says nothing else about language; notes text rules ("Notes text") go in the role.
- Reproduce: in a temp repo, `blt-loop navigator` prints `Language: not set; keep the person's answer: blt-loop navigator language TEXT`; `grep -c -i language loop/roles/navigator.md` prints 5.
- Expected: as the contract point "Notes text" and the Done when line "no language question, command or setting".

### lead-2 (P3) The index count text is wrong for one

- Where: `loop/bin/loop` `nav_index`.
- Problem: the index line reads `- api: 1 decisions, 1 open threads`.
- Reproduce: `navigator topic api`, `decide api X`, `open api Y`; read `index.md`.
- Expected: a form right for every count, for example `- api: decisions 1, open threads 1`.

## Verdicts on audit-2

- 2-1 (P1): reproduced. `place` on a directory with only a foreign `open.md` that starts with `# Open threads` exits 0, makes `index.md` and `topics`, and saves the path. Accepted.
- 2-2 (P1): reproduced. A directory with `topics/`, a foreign `index.md` and a foreign `open.md`: start shows it as ready (no setup step), and `navigator topic plan` exits 0 and replaces `index.md` with `# Notes index`. Accepted.
- 2-3 (P1): reproduced. With no final newline in `open.md`, `open plan 'Keep T2'` prints `Opened T2`, the last line is `- [ ] T1 ... Keep T1- [ ] T2 ... Keep T2`, and `done T2` exits 2 (`there is no thread T2`). Accepted.

## Verified claims

- Round 02 D1: a foreign `index.md` with no blt-loop mark is refused by `make` and `place` (`tests/cli.rs:25339` checks exit, path, `Next:`, files and loop file unchanged). Gaps: 2-1 and 2-2.
- `cargo fmt --all -- --check` pass; `cargo test --locked --quiet --test cli navigator`: 6 passed (lead run). Full gates: audit-2 ran `cargo +1.89 test` (13 + 295) and clippy; not run again by the lead, no code change since its fingerprint check.
- No new mutants: audit-2 made five on these points, all caught.

## Not verified

- A live navigator talk with an agent.
