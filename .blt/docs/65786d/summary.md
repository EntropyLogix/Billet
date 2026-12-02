# Archive: B19

## Work

- Added `blt completion bash|zsh|fish|powershell` and a hidden `blt __complete` engine in `src/completion.rs` that reads the parser's command and option tables to complete commands, options, `--status`/enum values, and registry issue IDs only at ID arguments.
- Updated `install.sh` to install the Bash and Fish completion scripts without changing any shell startup files.
- Documented setup for all four shells in `README.md` and `SPEC.md`, and added completion, shell-probe, README, and installer tests.

## Decisions

- Re-implemented B19 in a linked worktree (`../Billet-b19`) and removed stale B19 changes from the main checkout, keeping other issues' changes intact, so concurrent work stayed separate.
- Installed `zsh` and `fish` on the test machine instead of skipping or dropping their probes, so all four shells run live tests.
- Kept work on the issue branch as one amended commit and deferred the fast-forward merge until the main checkout was clean.

## Rejected points

- Use `XDG_DATA_HOME` or `XDG_CONFIG_HOME` in `install.sh`: rejected because the contract names `~/.local/share/bash-completion/completions/blt` and `~/.config/fish/completions/blt.fish`.
- Support `zsh` `fpath` autoloading (`#compdef` first-Tab delay): out of scope because `README.md` documents only `source <(blt completion zsh)`.
- Add tests for equivalent `Arity::Many` mutants (`word != "--"` and `values == 0 ||`) in `src/completion.rs`: `is_option("--")` already matches `--`, and the parser rejects `--dep` values starting with `-`.
- Test live `bash-completion` autoloading: skipped because the `bash-completion` package is not installed; installer tests check the file path and content instead.

## Commits

b2909a0 Add shell completion for blt

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-04/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-05/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-05/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/65786d/review/round-05/handoff.md'
