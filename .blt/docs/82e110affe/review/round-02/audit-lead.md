# Audit: B113, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B113`: `Code: matches the handoff (HEAD d97bec0eabda diff 200e221f24a9 untracked 46433eb46f82)`. Audited the worktree `/config/workspace/Billet-b113` against `d97bec0`.

## Findings

### lead-1 (P1) Setting up a directory replaces a person's own index.md

- Where: `loop/bin/loop:5634-5645` (`nav_setup` calls `nav_index`, which writes `index.md` with no check), used by `nav_make` (5647) and `nav_place` (5667).
- Problem: `navigator place DIR` and `navigator make` on an existing directory that has a file `index.md` not made by blt-loop write over it. The person's file is lost. `open.md` is kept, but is then read as threads.
- Reproduce: in a temp Git repo with `.blt`, temp `HOME`: `mkdir docs; echo 'my own index' > docs/index.md; blt-loop navigator place "$PWD/docs"` exits 0, and `docs/index.md` is now `# Notes index ... Made by blt-loop navigator`. The same with `navigator make` on a set directory with its own `index.md`.
- Expected: setup never writes over an `index.md` or `open.md` that blt-loop did not make (for example: no `Made by blt-loop navigator` line in `index.md`, no `# Open threads` first line in `open.md`). It refuses with the path of the file and a `Next:` line (another place), and does not change the loop file. A test covers `place` and `make` with a foreign `index.md` and a foreign `open.md`: files unchanged, exit 2, loop file unchanged.

## Verified claims

- Gates (run by the lead in the worktree, `TMPDIR` and `CARGO_TARGET_DIR` outside it): `sh -n loop/bin/loop` pass; `cargo fmt --all -- --check` pass; `cargo clippy --locked --quiet --all-targets -- -D warnings` pass; `cargo +1.89 test --locked --quiet` pass (13 + 294).
- Previous decision D1-D7: the tests named in the handoff exist and pass. Probes in a temp repo with temp `HOME`:
  - D1: start in a linked worktree prints the saved index and open threads; `git status --short` stays empty.
  - D2: start with no directory gives `make` and `place`; with a set, empty directory, `place` sets it up.
  - D3: after a good `place`, `place` on a regular file exits 2 with `cannot make`, the loop file sha1 is unchanged, and start uses the good path.
  - D4: a topic with one dated line in `## Decisions` and one in `## References` counts 1 decision.
  - D7: a linked worktree finds the notes of the main checkout.
- Tool: `topic` refuses `Api` and says `Topic api exists` for a second add; `decide` refuses a line break and an unknown topic with `Next: ... topic nope`; text with backticks, `|`, `&`, `$HOME`, `\1` is kept as given; `done` refuses `T9` and a second `done T1`; a done thread stays in `open.md` with `(done DATE)`; the index counts drop.
- Contract notes 2026-12-06 20:44:15 (both): `loop/roles/navigator.md` Notes says there is no fixed list, make a topic from the talk, read the index first, name form. No sample topic names in the role, the Navigator part of `loop/README.md`, or navigator usage and messages (read).
- Role text against `.blt/docs/82e110affe/navigator-role.md`: rules kept; start reads the tool output; `--if-hash` (B110 is in the base).
- Mutants (in a copy under a temporary dir):
  - start rebuilds the index (`nav_index` at the top of `nav_start`): `loop_navigator_keeps_topics_threads_and_an_index` fails at `tests/cli.rs:25134`. Caught.
  - No mutants for role and README text and invoke rules (text points).

## Not verified

- A live navigator talk with an agent: whether it makes topics from the talk and records without being asked. A first live start in this project would show it.
