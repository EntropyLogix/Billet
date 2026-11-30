# Audit: B27, round 01 (lead)

## Verdict

changes needed

## Code state

crew printed `Code: WARNING: CHANGED since the handoff` (handoff HEAD
1b271b3, now HEAD 096f3fe). crew ran from the main checkout
(`Root: /config/workspace/Billet`), which is not where the code is: the
handoff says the code is in the linked worktree
`/config/workspace/Billet-b27`, and the installed crew predates B21, so the
handoff has no `Worktree:` line. The change crew sees is in the main
checkout: commit 096f3fe (`Recommend a new session per role and round`,
only `crew/README.md`) and the main checkout's own uncommitted work.

I audited the code in `/config/workspace/Billet-b27`. There, `git worktree
list` shows HEAD 1b271b3 (branch `b27-crew-prompt-dedup`), and `git status
--short` shows exactly the five files the handoff lists as modified
(`crew/SKILL.md`, `crew/roles/{architect,common,designer,dev}.md`), no
untracked files. I did not recompute the fingerprint.

## Findings

### lead-1 (P2) The language rule no longer says template headings stay unchanged

- Where: `crew/roles/common.md:7-8` (worktree `Billet-b27`)
- Problem: contract item 2 lists "template headings unchanged" as part of
  the rule that must keep its meaning. The old text said "keep the
  template's headings unchanged"; the new text says only "keep the
  template's headings", which an agent writing a Polish document can read
  as "keep the sections" and still translate them. crew reads verdicts by
  the literal heading `## Verdict` (`crew/bin/crew:223`), so a translated
  heading makes `blt-crew status` and the role header show no verdict.
- Reproduce: `git diff 1b271b3 -- crew/roles/common.md` in the worktree;
  compare with contract item 2 in `blt show B27`.
- Expected: the rule states that template headings are kept unchanged
  (not translated or reworded), as contract item 2 requires.

### lead-2 (P3) Tests do not protect contract points 1–4

- Where: `tests/cli.rs` (crew tests, around `:6213-6243` and `:6656-6667`)
- Problem: seven of nine mutants of the prompt text survive the full test
  suite (see "Verified claims"). In particular, re-adding subtask creation
  and approval rules to `architect.md` or `dev.md` (M1, M2), which is the
  duplication this issue removes, passes every test. Contract item 5 asks
  only that existing prompt tests keep passing; it does not require new
  tests, so this point goes to the person.
- Reproduce: in a copy of the worktree, apply M1 or M2 below and run
  `cargo test --locked`: exit 0.
- Expected: per the person's decision.

## Verified claims

- Gates (handoff "Checks run", contract item 5): in the worktree,
  `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings
  && cargo test --locked` exit 0; 11 unit tests and 46 tests in
  `tests/cli.rs` passed. `git diff 1b271b3 --stat` touches no test file, so
  the prompt tests passed unchanged.
- Contract 1: `grep -nE 'approved together|start(s)? .?(open|proposed|as
  proposals)|--parent|dep add' crew/roles/*.md` finds `--parent`, "approved
  together" and `open`/`proposed` only in `splitting.md`; `dep add` outside
  it only in the command lists of architect and designer and in
  `architect.md:30`, which is about other work that must happen first
  (blockers), not about subtasks. `crew/bin/crew:445`, `:564`, `:645` load
  `splitting.md` for dev, lead, and architect/designer. `dev.md` keeps when
  the developer proposes a split and what it does afterwards;
  `architect.md:25-28` and `designer.md:30-32` keep that a subtask's
  document adds details and never changes an ancestor's decision.
- Contract 2: apart from lead-1, every element of the old paragraph is in
  the new one (read in the diff): replies and crew documents in the issue
  description's language, the person's language when they write in
  another, the crew command and English instructions do not count, code,
  commands, identifiers, paths and quoted output kept, no extra sections.
- Contract 3: `crew/SKILL.md:32-37`: status/flow explanations go into "the
  language of your reply", and the only rule choosing that language is the
  last paragraph. Consistent.
- Contract 4: `awk 'length($0)<40 && NF'` over `architect.md` and
  `designer.md` shows only paragraph ends and "6. **Finish.** Run" before a
  line holding one long command; no orphaned words.
- Word counts in the handoff: confirmed with `git show 1b271b3:FILE | wc -w`
  against `wc -w FILE` for all five files.
- Mutants (copy of the worktree in the project's `tmp/`, clean build,
  `cargo test --locked`, copy deleted afterwards):
  - M1, contract 1: re-add "Create subtasks with `{{BLT}} add TITLE
    --parent {{ID}} --body TEXT`; they start as proposals and are approved
    together with {{ID}}." to `architect.md` step 5: survived (lead-2).
  - M2, contract 1: re-add "they start `open`, because {{ID}} is approved"
    to `dev.md`: survived (lead-2).
  - M3, contract 1: delete the whole **Subtasks** point from `dev.md`:
    killed (`tests/cli.rs:6663`, `unclaim` command missing).
  - M4, contract 1: delete the ancestor rule from `designer.md` step 5:
    survived (lead-2).
  - M9, contract 1: stop loading `splitting.md` for the dev role
    (`crew/bin/crew:445`): killed (`tests/cli.rs:6235`).
  - M5, contract 2: language rule becomes "in the person's language":
    survived (lead-2).
  - M6, contract 2: replace the headings clause with "Translate template
    headings.": survived (lead-2).
  - M7, contract 3: restore "Present the output in the person's language"
    in `SKILL.md`: survived (lead-2).
  - M8, contract 4: break "tell" onto its own line in `architect.md`
    step 6: survived (lead-2).
  - Contract 5 is the gate itself; covered by the gate run above.

## Not verified

- Whether agents follow the shorter language rule as reliably as the old
  one (for example the final message, which the old text named explicitly
  with "the final one too"). Confirming it needs live role sessions on an
  issue in another language; the meaning on paper is the same.
