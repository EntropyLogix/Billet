# B129 round 49: questions of the lead

## Question

Round 49 (stage 14) lead audit: changes needed, 2 findings, both P3
(`.blt/docs/50887669ec/review/round-49/audit-lead.md`). Round 48 D1-D3
are done: `loop/bin/loop` and `BLT_LOOP_RUST` are gone, the 30 prompt
cases are snapshots with no `v1.5.0` tag, E7 is made, install and release
need no `jq`. All gates pass in my runs (fmt, Clippy, Windows Clippy,
`cargo test --locked` 569, `cargo +1.89 test --locked` 569, package,
temporary install). The navigator's Mac and Windows runs are green.
- lead-1: `README.md:58` says `cargo install --locked blt` gives only
  `blt`; the 1.5.1 crate gives `blt` and `blt-loop`.
- lead-2: no test catches a dropped `blt --version` check in the clone
  install (A7); the code is right today.

1. Report 2 (`review/round-49/audit-2.md`) is still "in progress" (only
   the template). Do I wait for it? Advice: yes, wait, then decide with
   it.

Scope points (advice in brackets; no contract change is needed):

2. E7: the archivist prompt prints the summary template text in the
   `Read:` list in place of the path line, with no indent and no marker
   (`tests/snapshots/loop/archive/lifecycle/expected.json`, call 0).
   [keep: this is E7 as written, and "E7 is the only change of a text"
   allows no added marker.]
3. `BLT_LOOP_INTERNAL=1 blt-loop --version` prints `blt-loop X.Y.Z`. It is
   a new internal form, so `loop/install.sh` can check the version of the
   `blt-loop` next to `blt` (Done when 7). Without that variable the
   output is as in 1.5.0. [keep: internal, needed by Done when 7.]
4. Under Q3 the two P3 findings make the decision `changes needed`; stage
   14 goes to round 50 with D1 (lead-1) and D2 (lead-2). After the round
   that accepts stage 14, you commit it, return the issue with the reason
   "final audit", and the lead audits the whole branch against `main`
   (QB). Your checks stay: release trial on `main`, the Git Bash archive
   install on Windows, and CI on three systems. [yes]

## Answer

1. Report 2 is done now (review/round-49/audit-2.md: no findings); decide with it.
2. Keep (E7 as written, no marker).
3. Keep (internal, needed by Done when 7).
4. Yes.
