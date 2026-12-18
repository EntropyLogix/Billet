# Audit: B195, round 02 (2)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 59357a9e4261248d96deb0eb3673b006910871fa
diff 520299b6e4f9 untracked e69de29bb2d1). Read as a diff against `main`
59357a9 in `/config/workspace/Billet-b195`. `blt-loop fingerprint` after
the checks gave the same line. No other auditor report exists for this
round.

## Findings

None.

## Verified claims

- Round 01 D1, case group term: `loop/roles/auditing.md:35-37,52-58`,
  `loop/roles/lead.md:8-9`, `loop/roles/dev.md:8-9,34-37` and
  `loop/README.md:1119-1139` use "case group" for cases with the same
  cause on one path and state the rules from D1. `grep -ni "kind"
  loop/roles/auditing.md loop/roles/lead.md loop/roles/dev.md` gives only
  `Round kind:` at `auditing.md:24` and `Kind:` at `auditing.md:53,57`;
  lead and dev have no match. `grep -Rni "case group" loop` gives the
  same term in all four files and no old "kind" use for a group of cases.
- Round 01 D1, rule placement and `Kind:` values: the case group rule is
  outside the list after `Kind:`, in the `Findings` paragraph at
  `loop/roles/auditing.md:52-58`. `Kind:` keeps the three values.
  `loop/README.md:1138-1139` has a separate paragraph for the three
  values and says it is information only. The text checks at
  `tests/cli.rs:9487-9491,9589-9601,9798-9804` assert the new sentences.
- Round 01 D1, word limits and snapshots: `wc -w` gives 473 for `dev.md`
  and 393 for `lead.md`; `tests/cli.rs:9024` uses limits 480 and 400.
  The four prompt snapshots changed only for the new role texts.
  `loop_review_loop` and `loop_prompts` (23 tests) passed.
- Round 01 D2, round after P1/P2 then only P3: read
  `tests/cli.rs:25268-25343`. Round 05 decision has P2, round 06 has P3,
  round 07 asserts `Round kind: later round` for the lead and the extra
  auditor and not first or full. `cargo test --locked --quiet --test cli
  loop_audit_names_the_round_kind` passed.
- Mutant for D2 (new changed test, behavior): in a copy under
  `/config/workspace/Billet/tmp/`, I removed
  `&& decision_has_blocking_item(issue, issue.rounds - 1)` from
  `src/loop/review_role.rs`. `loop_audit_names_the_round_kind` failed at
  round 07 lead with `Round kind: full round (the two last decisions both
  have a P1 or P2 item)`. The copy is removed. D1 has no mutant: it
  changes text, documents, checks and snapshots only.
- Round kinds and reopen: the same test covers first round (01), later
  after P3 only (02, 03), later after one P1/P2 decision (04), full after
  two P1/P2 decisions (05, 06), later after P1/P2 then P3 (07), and first
  after each of two reopens (08, 09), for the lead and extra auditor.
- Product code unchanged in round 02: `git hash-object
  src/loop/review_role.rs` gives `399fe74a0f28f32450678aef9bac8dfce6d60876`,
  the new blob of the diff shown at the start of the round 02 work in
  `tmp/night/b195-dev-r02-deepseek.err`; no other product source changed.
- Gates: `cargo fmt --all -- --check` exit 0; `cargo clippy --locked
  --all-targets --quiet -- -D warnings` exit 0; `cargo test --locked
  --quiet` passed (14, 63, 738 passed and 1 ignored, 23 passed; 0 failed);
  `cargo +1.89 test --locked --quiet` passed with the same counts.

## Not verified

- The first `cargo test --locked --quiet` run failed two unchanged lock
  tests, `loop_engine_answer_reads_issue_again_under_lock` and
  `loop_engine_session_stop_reads_issue_again_under_lock`. Both passed
  alone, and the next full runs on stable and 1.89 passed. They do not
  use the round-kind code. Repeated full runs on `main` or CI would show
  if they fail at times without this change.
- Other operating systems were not tested.
