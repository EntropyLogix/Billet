# Decision: B42, round 07

## Verdict

changes needed

## Changes

### D1 (P1) Make document path matching safe for Git-quoted paths

- Change: Update `archive_documents_match` so Git paths are read and compared without C-quoting or shell escape ambiguity. Preserve the summary skip for nested registries and names containing non-ASCII characters, quotes, or backslashes.
- Where: `crew/bin/crew`.
- Acceptance: A valid tracked `summary.md` in a registry below a non-ASCII, quote, or backslash directory passes `archive --finish`; add a regression test.

### D2 (P2) Reject malformed `git show` shell quoting

- Change: Make `archive_shown` accept only correctly escaped single-quoted paths or safe unquoted paths. A raw single quote inside a quoted object must fail validation.
- Where: `crew/bin/crew` and `tests/cli.rs`.
- Acceptance: A summary containing an unescaped quote is refused without changing files. A valid escaped quote still archives and its command succeeds in `sh`.

### D3 (P2) Preserve `BLT_DIR` in printed commands

- Change: Include the resolved `BLT_DIR` in `Finish:` and every archive refusal `Next:` command when it was set for discovery.
- Where: `crew/bin/crew`, `crew/README.md` if command examples need updating, and `tests/cli.rs`.
- Acceptance: Running from another checkout with `BLT_DIR` set prints commands that act on the named registry and those exact commands do so.

### D4 (P2) Report every refusal with issues left

- Change: Route candidate-check refusals through the archive failure message so the person sees issues done, issues left, and the exact retry command. Keep the operation unchanged and leave all files untouched.
- Where: `crew/bin/crew` and `tests/cli.rs`.
- Acceptance: A refusal in `archive_one` for one of several IDs names all issues left and says no issue was archived in that run. The same holds for `--release`.

### D5 (P2) Add the two missing contract tests

- Change: Add tests for a summary-only directory that is edited or uncommitted on archive start, and for `archive --finish` when the document commit is not on the upstream.
- Where: `tests/cli.rs`.
- Acceptance: Mutant M2e, which skips `archive_clean` on start, and mutant M2f, which skips the upstream check on finish, both fail.

### D6 (P3) Enforce the summary heading template

- Change: Require `summary.md` to begin with the rendered first heading, contain exactly the template headings in order, and contain no other headings.
- Where: `crew/bin/crew` and `tests/cli.rs`.
- Acceptance: A wrong first heading, reordered heading, or extra heading is refused without changing files.

### D7 (P2) Warn about large summaries

- Change: When `summary.md` is larger than 3072 bytes, print a warning and continue the archive. Do not turn the warning into an error.
- Where: `crew/bin/crew`, `crew/README.md`, `crew/SKILL.md` if needed for the documented behavior, and `tests/cli.rs`.
- Acceptance: A valid summary over 3072 bytes archives successfully, emits one warning that names the summary and size condition, and the warning-only test passes.

### D8 (P3) Document both archivist entry forms

- Change: Update the archivist exception in `crew/SKILL.md` to name both `blt-crew archive ID...` and `blt-crew archive --release NAME`.
- Where: `crew/SKILL.md`.
- Acceptance: The role instructions cover both starts and tell the archivist to run the printed finish command.

### D9 (P3) Keep the archive explanation outside the closer section

- Change: Move the archive paragraph in `crew/README.md` after the closer section. Keep the row, layout, and archive command details intact.
- Where: `crew/README.md`.
- Acceptance: The closer section reads continuously and the archive step remains documented after a release.

## Rejected points

| Point | Verdict and reason |
| --- | --- |
| Report 2, 2-7 | False alarm. The contract specifies the archived status and summary `Read:` entry, not `Next: none` or `status ID ROUND` output. |

## Sources

- `blt show B42`
- `.blt/docs/3bb20d/review/round-07/handoff.md`
- `.blt/docs/3bb20d/review/round-06/decision.md`
- `.blt/docs/3bb20d/review/round-07/audit-2.md`
- `.blt/docs/3bb20d/review/round-07/audit-lead.md`
- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --lib --test cli`
- `cargo +1.89 test --locked`
