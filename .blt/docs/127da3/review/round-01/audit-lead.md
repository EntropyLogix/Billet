# Audit: B92, round 01 (lead)

## Verdict

no findings. The repository files and the GitHub settings match the contract. Three "Done when" points are open: they need the files on `main` on GitHub or the person's own action (see "Not verified").

## Code state

`blt-loop audit B92`: `Code: matches the handoff (HEAD 5f2fdd5f3ca8 diff 520b481cf38e untracked 9b64b824240b)`. Read in `/config/workspace/Billet-b92` with `git status --short`, `git diff` and the new files.

## Findings

None.

## Verified claims

| Point | Evidence |
| --- | --- |
| `CONTRIBUTING.md`: report through GitHub issues, no `blt` needed | read `CONTRIBUTING.md:3-9` |
| `CONTRIBUTING.md`: fork, branch, pull request to `main` | read `CONTRIBUTING.md:13-26` |
| `CONTRIBUTING.md`: gates from the README | `CONTRIBUTING.md:17-24` has the same four commands and the `git`/`jq` note as `README.md` "Development" (`README.md:693-702`) |
| `CONTRIBUTING.md`: commit subject rule | `CONTRIBUTING.md:30-31` matches `AGENTS.md` (imperative, capitalized, no period, no prefix, no issue number) |
| `CONTRIBUTING.md`: fork numbers can clash, owner may renumber; optional `blt add --proposed` | `CONTRIBUTING.md:40-43`; anchor `README.md#issue-numbers` exists (`README.md:233 ### Issue numbers`) |
| Bug form, idea form | probe `python3 -I` + `yaml.safe_load` on `.github/ISSUE_TEMPLATE/*.yml`: both have `name`, `description`, `labels`, `body`; ids are unique; required fields as meant. Labels `bug` and `enhancement` exist (`gh api repos/EntropyLogix/Billet/labels`) |
| `config.yml` points security reports to `SECURITY.md` | `config.yml:3-5`: contact link to `/security/policy` (GitHub shows `SECURITY.md` there); `blank_issues_enabled: false` |
| Pull request template: what, why, gate check list | read `.github/pull_request_template.md:1-11` |
| `SECURITY.md`: private report through GitHub, not a public issue | read `SECURITY.md:3-8` |
| README "Contributing" section links to `CONTRIBUTING.md` | `git diff README.md`: section at `README.md:704-708`, before "License" |
| Only "Rebase and merge"; delete branch after merge; Wiki off | `gh api repos/EntropyLogix/Billet`: `allow_merge_commit:false, allow_squash_merge:false, allow_rebase_merge:true, delete_branch_on_merge:true, has_wiki:false` |
| Private vulnerability reporting on | `gh api .../private-vulnerability-reporting`: `{"enabled":true}` |
| Ruleset for `main`: `ci` checks must pass; owner can bypass | `gh api .../rulesets/28806449`: `enforcement: active`, include `~DEFAULT_BRANCH` (`main`), `required_status_checks` `check (ubuntu-latest)`, `check (macos-latest)`, `check (windows-latest)`, integration 15368; `bypass_actors` RepositoryRole 5 `always`; `current_user_can_bypass: always`. The names match the check runs of `ci.yml` on `main` (`gh api .../commits/main/check-runs`). Owner `EntropyLogix` is a `User` with `admin` role. Target is `branch`, so the tag push in `packaging/release.sh:142` is not in its scope |
| Basic English in new files | read all new text: short sentences, common words, one meaning; terms from the GitHub UI kept as printed |
| Gates | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (11 + 215 passed); `cargo +1.89 test --locked` exit 0 (11 + 215 passed). `cargo test --locked --lib --test cli` is a part of `cargo test --locked` |
| Contract notes | the description has no `Contract notes:` IDs |

Mutants: none. The change has no product code; all points are text, configuration or GitHub settings, checked by reading and by probes.

## Not verified

- Community profile lists contributing, issue templates, pull request template and security policy. Now `gh api repos/EntropyLogix/Billet/community/profile`: `contributing`, `issue_template`, `pull_request_template` are `false`, because the files are not on `main` on GitHub. Confirm: after the files are pushed to `main`, the same command shows them `true` (security policy: `https://github.com/EntropyLogix/Billet/security/policy` shows `SECURITY.md`).
- A direct push to `main` by the owner still works. The ruleset settings above say yes. Confirm: the push of the merged work to `main` is accepted.
- "Packages" is hidden from the home page. There is no API for it; the person said they do it. Confirm: the person looks at the home page.
