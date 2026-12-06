## Question

The lead of B95, round 01, needs three decisions before the rework.
Result: changes needed. Reports used: `review/round-01/audit-2.md`
(7 findings) and `review/round-01/audit-lead.md` (3 findings). Gates pass.
The draft decision is `review/round-01/decision.md` (D1-D8: tests, and the
fix for two runs at the same time).

**Q1. Site check at 320 px, 760 px and 1280 px ("Done when", V12; 2-3).**
No browser runs on this machine (the headless Chromium lacks system
libraries), so no agent can do this check. The coordinates match design
section 7 (both auditors read them).

- A (recommended): you open `site/index.html` in the worktree
  `/config/workspace/Billet-b95` at the three widths, in both layouts, and
  write the result here. The contract does not change.
- B: change "Done when" to "the coordinates match design section 7; a
  person checks the page before release", and the developer writes the
  coordinate check in the handoff.

**Q2. The lease of a rerun (A11, Change 2).** Now the lease is the value
that `git ls-remote origin` gives in the same run. So a commit that someone
else pushed to `origin`'s `contribute/KEY` between two runs (for example a
maintainer's edit of the pull request) is replaced, with only
`(replaced)`. This matches the words of A11.

- A (recommended): the lease is the local `contribute/KEY` (the tip this
  fork pushed the last time). When `origin` has another commit, contribute
  stops: `blt-loop: origin has a commit on contribute/KEY that blt-loop did
  not push: HASH.` and `Next: take it into main, or delete the branch on
  origin, then run blt-loop contribute B97 again`. A11 gets this text.
- B: keep it as it is; the contract does not change.

**Q3. Two runs at the same time (2-7, D6).** When sync runs while
contribute runs its gates, sync removes contribute's temporary worktree.
contribute then prints `Gates: passed` and stops with a shell error.
Nothing is pushed. D6 fixes it with a new stop (a new row in V4).

- A (recommended): text `blt-loop: blt-loop contribute B97 runs in this
  repository (process PID).` (or `blt-loop sync`) and `Next: wait for it,
  then run blt-loop sync again` (`blt-loop contribute B97` for
  contribute). V4 gets this row.
- B: other text (write it).

Answer with the letters, for example `Q1 A, Q2 A, Q3 A`. With an answer
that changes the contract, the lead shows the new text and updates B95
only after your yes.

## Answer

  Q1 A: checked with Playwright at 320, 760 and 1280 px: no page overflow (0 px); in both layouts Contribute comes after the Closer with a dashed 
  line and "pull request". Two notes outside B95: at 760 px the narrow diagram fills the full width, so its text is much bigger than the page text; 
  "--no-loop" breaks as "Add --" / "no-loop" in the install text. Q2 A, Q3 A. Yes to the contract change of Q2.
