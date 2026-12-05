# Handoff: B92, round 01

## Summary

Repository files for outside contributions are added (not committed). GitHub settings are set with `gh api` as `EntropyLogix`, with the person's permission (questions/01-dev.md), and read back. The person hides "Packages" from the home page. The person said not to commit or push, so the community profile and the owner's direct push to `main` are not verified.

## Changes

- `CONTRIBUTING.md` (new): report through GitHub issues (no `blt` needed); fork, branch from `main`, pull request to `main`; the four gates from README "Development"; `ci` must pass; rebase merge; commit subject rule from `AGENTS.md`; Basic English rule; optional `blt add --proposed`; fork issue numbers can clash with `main` (link to README "Issue numbers"), owner may give a new number.
- `SECURITY.md` (new): report in private through GitHub private vulnerability reporting, not in a public issue.
- `.github/ISSUE_TEMPLATE/bug.yml`, `idea.yml` (new): bug form and idea form.
- `.github/ISSUE_TEMPLATE/config.yml` (new): blank issues off; contact link "Security problem" to `/security/policy` (SECURITY.md).
- `.github/pull_request_template.md` (new): "What changes", "Why", check list of the four gates and the commit subject rule.
- `README.md`: "Contributing" section before "License", links to `CONTRIBUTING.md` and `SECURITY.md`.
- GitHub (not in the repository): merge commit off, squash off, rebase on; delete branch on merge on; Wiki off; private vulnerability reporting on; ruleset `main` (id 28806449) on `~DEFAULT_BRANCH`, active, `required_status_checks` `check (ubuntu-latest)`, `check (macos-latest)`, `check (windows-latest)` (integration 15368, GitHub Actions), bypass: RepositoryRole 5 (admin), always.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| CONTRIBUTING.md: report, send change, gates, commit rule, number clash | read `CONTRIBUTING.md`; gates text is the same as README.md "Development" |
| Issue templates: bug form, idea form, config.yml to SECURITY.md | read files; `yaml.safe_load` on the three files: ok |
| Pull request template: what, why, gate check list | read `.github/pull_request_template.md` |
| SECURITY.md: private report through GitHub | read `SECURITY.md` |
| README "Contributing" section | `git diff README.md`: 6 added lines |
| Only "Rebase and merge"; delete branch after merge; Wiki off | `gh api repos/EntropyLogix/Billet --jq ...` after PATCH: `allow_merge_commit:false, allow_squash_merge:false, allow_rebase_merge:true, delete_branch_on_merge:true, has_wiki:false` |
| Private vulnerability reporting on | `gh api repos/EntropyLogix/Billet/private-vulnerability-reporting`: `{"enabled":true}` (was false) |
| Ruleset for `main`: `ci` checks, owner bypass | `gh api repos/EntropyLogix/Billet/rulesets/28806449`: values as in Changes. Check names taken from `gh api .../commits/main/check-runs` |
| Hide "Packages" from home page | not done: no API; the person does it (questions/01-dev.md) |
| Community profile lists contributing, issue templates, PR template, security policy | not verified: files are not on `main`; the person said no commit or push. Now `gh api .../community/profile`: contributing no, issue_template no, pull_request_template no |
| A direct push to `main` by the owner still works | not verified: no push (the person's answer). Ruleset bypass is RepositoryRole admin, mode always |
| Basic English in new files | read by me; short sentences, one meaning; not checked by a tool |
| README gates pass | see Checks run |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: exit 0 (11 + 215 passed, 0 failed)
- `cargo +1.89 test --locked`: exit 0 (11 + 215 passed, 0 failed)

## Disputed

- None. The person's answer 2 is cut off ("Do not commit or pu"); I read it as "do not commit or push".

## Unrelated problems recorded

- None.

Worktree: /config/workspace/Billet-b92
Branch: b92-prepare-the-repository-for-outside-contributions
Fingerprint: HEAD 5f2fdd5f3ca88f4c997a3524d02c5f68a385ed62 diff 520b481cf38e untracked 9b64b824240b
Change: 5bbfe125362b0ad3fba3bd46f88d2bca559a48a4
