# Archive: B6

## Work

`blt` became a native Windows program. It builds for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`; Unix file modes are behind `cfg(unix)`. `blt init` writes `.blt/.gitattributes` with `* text eol=lf`, and `check` reports a missing or changed file. An issue file, `config.json` or `memory.md` with any CRLF is reported as `CRLF line endings` with the hint `git add --renormalize .blt`. Paths in text and JSON output use `/` on Windows; on Unix a `\` in a file name stays. CI runs on Linux, macOS and Windows; the release builds Windows zip files into the same `SHA256SUMS`. New `install.ps1` installs from a release (latest or `-Version`), checks the checksum, adds the directory to the user `PATH`, and changes nothing on failure. Unix-only tests are behind `cfg(unix)`; Windows-only tests compile for both Windows targets.

## Decisions

- Running CI, a real release and a manual check on Windows moved to B9, because Windows was not available here.
- The person let the lead use the reports that were there and asked for no cross-check.

## Rejected points

- A shared helper function for paths: a refactor that does not change the contract.
- Pinning external actions in CI: not part of this issue.
- New `ProblemKind` variants: the contract asks for behavior and messages, not enum names.

## Commits

e0264c0 Add native Windows support

## Full documents

Full documents commit: aaf6df33d10f1bfab651f2a9736ae06dce84a7a3
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-01/audit-claude.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-01/audit-lead.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-01/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-01/handoff.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-02/audit-codex.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-02/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-02/handoff.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-03/audit-codex.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-03/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/14cc8f/review/round-03/handoff.md'
