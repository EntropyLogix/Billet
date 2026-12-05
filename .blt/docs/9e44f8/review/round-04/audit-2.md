# Audit: B87, round 04 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B87 --extra 2` gives `Code: matches the handoff (HEAD a5e04be7fedf3fb31d175f903d6998f71162626b diff 5176156163c2 untracked e69de29bb2d1)`. I read the worktree `/config/workspace/Billet-b87` as a diff against its base `a5e04be` (`git merge-base HEAD main`), with changes not committed.

## Findings

### 2-1 (P2) The narrow-screen figure of the site still says "up to 3 contract audits"

- Where: `site/index.html:162-164` (in `<svg class="loop-tall">`: `up to 3` / `contract` / `audits`, three `<text>` lines).
- Problem: contract 4 says the site gives the contract audit limit as 3 by default, the same as the review round limit, and D1 of round 03 says the same for the figure. Round 04 changed the wide figure (`:114`) and the figcaption (`:63`), but not the tall figure. `site/styles.css:37` (`@media (max-width: 760px)`) hides `.loop-wide` and shows `.loop-tall`, so on a narrow screen the site still gives a fixed limit of 3. The handoff check `grep -n -i "3 contract"` does not find it, because the text is on three lines. The label of the review round loop in the same figure (`:165-166`, `another round,` / `3 by default`) already has the new form.
- Reproduce: in the worktree, `grep -n -E "up to 3|>contract<|>audits<" site/index.html` gives lines 162, 163 and 164; `git show a5e04be:site/index.html | grep -n "up to 3"` shows the same line 162 before the change. Then `grep -n "loop-tall\|loop-wide" site/styles.css` shows that the tall figure is the only one shown at a width of 760px or less.
- Expected: the tall figure says that the contract audit limit is 3 by default, with the same meaning as `:114` (for example `3 audits` / `by default`). Then `grep -n -i "up to 3" site/index.html` gives no lines, and the gates of AGENTS.md pass.

## Verified claims

- D1 of round 03, figcaption: `git diff a5e04be -- site/index.html` shows `:63` changed to "Contract audit returns to Designer or Architect for another audit, 3 by default." Done; Basic English, same form as the review round text after it.
- D1 of round 03, wide figure label: the same diff shows `:114` changed to `3 audits by default`. Done.
- D1 "Done when" command: `git ls-files | grep -v '^.blt/' | xargs grep -n -i "3 contract" | grep -v tests/cli.rs` gives no lines (exit 1). Confirmed, but the command misses the split text of 2-1, so D1 is not fully done.
- The rest of the diff (`loop/bin/loop`, `loop/README.md`, `loop/roles/supervisor.md`, `loop/roles/config.md`, `tests/cli.rs`) is not changed in this round: `git diff --stat` against the base gives the same files as round 03, and the handoff names only `site/index.html`.
- Gates, run by me in the worktree: `cargo fmt --check` exit 0; `cargo clippy --all-targets -q -- -D warnings` exit 0, no output; `cargo test -q` exit 0: 11 and 213 passed, 0 failed.
- Mutants: none. The only change of this round is site text (a text point; no mutant needed by the rules). No test covers `site/` (`grep -rn "site/" tests/*.rs` gives no lines).

## Not verified

- How the site looks in a browser (place and width of the new labels in both figures). A look at the page at a width over 760px and at 760px or less would confirm that `3 audits by default` and the fix of 2-1 fit next to their arrows.
