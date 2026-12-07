# Architecture: B106

## Goal

Give an upstream maintainer one command to review and take a pull request
from a fork. Keep upstream issue numbers in order. Keep the main checkout
out of the review until GitHub has merged the pull request.

## Decisions

- D1. The owner chose a diff-only audit. Neither `receive` nor its auditors
  run pull request code on this machine: no builds, tests, or probes.
  Installed `git` and `blt` can read Git objects and check or renumber the
  registry. GitHub `ci` is the code gate.
- D2. Start from the upstream repository's main checkout. Use its `origin`
  as the GitHub repository and use that repository's default branch as
  main. Keep the pull request in a separate linked worktree.
- D3. Audit the final local candidate, not the old fork tip. If an edit is
  needed and allowed, prepare it before audit. Starting `receive N` allows
  a lease push to the fork after acceptance and a rebase merge on GitHub
  after CI. After the push, show the fork, branch, old SHA, and new SHA.
- D4. Use the one issue file changed by the pull request. The same key
  moving from `open` to `closed` is one issue. Its documents are evidence,
  not a second contract. Use the title and text of the pull request only
  when it does not change `.blt/`. If `.blt/` changes but there is no one
  clear issue, stop. Changes to `.blt/memory.md` or `.blt/config.json`
  always need a person.
- D5. Changes under `.github/workflows/` also need a person. Do not push,
  approve a run, or merge those pull requests through `receive`.
- D6. For a failed repair or a fork branch the owner cannot edit, show a
  comment. Post it only after the person confirms and the pull request
  still has the same head. Never close the pull request.

## Approach

- **Set up.** Check `gh` and its login before reading the pull request.
  Pin the upstream repository, pull request number, base SHA, fork, head
  ref and head SHA. Require an open fork pull request to main, with the
  main checkout clean and not ahead of or apart from upstream. Do not
  move main under a running loop session. Take a per-repository lock for
  `receive` and do not take over another run's worktree.
- **Find the contract.** Compare the head with its merge base. Use paths
  from Git, not an `Issue:` line in the pull request body. Look for one
  issue key in `.blt/open/` or `.blt/closed/` and its surviving issue file
  in the head. Allow only that key's issue paths and document tree under
  `.blt/`. Read the issue body with the installed `blt`. If a case does
  not fit, stop for a person; do not make up an issue. For the title and
  text fallback, record the exact title and text used.
- **Prepare it.** Check out the reported head with `gh pr checkout` in a
  detached linked worktree and check that the SHA matches. If the base is
  not an ancestor, rebase the candidate onto the pinned base. Give a new
  issue the number after the largest number in the base registry. An
  issue already in the base keeps its number. Record a required number
  change with `blt update KEY --number N` in a separate
  `Renumber <issue title>` commit. If the same key first appeared on both
  sides, or a change would be lost, stop instead. If edits are not allowed
  or a repair conflicts, prepare a comment for the author. Check the
  paths and contract again after repair, and run installed `blt check`
  on the final candidate. Neither of these checks uses the PR's `blt`.
- **Review it.** Use the owner's audit profile. Run its extra auditors,
  then the lead, using receive rules from the installed skill. Use the
  base-to-candidate diff as the only source of code to review; pass the
  chosen contract and label any handoff or prior report as a claim.
  Start audit agents outside the pull request checkout and do not load
  its agent, tool, or loop settings. They get no write access to the
  checkout and no GitHub credentials. The trusted runner writes the
  reports into a new local round under `.blt/docs/KEY/receive/pr-N/`, or
  `.blt/docs/pr-N/receive/` if there is no issue. Use `audit-N.md`,
  `audit-lead.md`, and `decision.md` as in a review round. Record the PR
  number, contract source, base SHA, and candidate SHA. Keep these
  untracked and never accept a verdict from a file the PR supplied.
- **Publish the candidate.** Recheck the PR and remote base. If the
  candidate differs, push only to the checked fork and head ref, with a
  lease on the old SHA. Do not edit the PR title or text. Wait to see the
  new SHA as the PR head before using any CI result. If the base or head
  changes outside this run, stop and start a fresh review.
- **Gate and merge.** Find the upstream `ci.yml` workflow runs for this
  pull request and exact head SHA. Check the workflow, event, and PR
  identity; a green run for a different PR or SHA is not proof. Only
  after the lead accepts and the remote state still matches, approve
  runs that wait for fork approval. Wait for CI, up to ten minutes per
  run of `receive`. Missing, unclear, timed-out, or failed CI cannot
  merge. Check the remote state again and merge with
  `gh pr merge --rebase --match-head-commit SHA`. Require GitHub's
  up-to-date protection so a base change between check and merge cannot
  bypass the gate. Use no admin, merge queue, auto-merge, or branch delete.
  Verify the merge, fetch main from `origin`, and fast-forward local main
  only if safe. If that last step fails, say that the PR is already merged.

## Affected code

- `loop/bin/loop`: entry point, checkout and remote checks, receive
  rounds, GitHub CI and merge. Use the Git and numbering parts of
  `fork_branch` and `fork_extract_upstream` as examples. Do not use
  `fork_gates`: it runs commands read from the branch. Do not use
  `role_audit`, `role_lead`, or `session_launch` as-is: they use the
  registry, handoff, and permissions of an ordinary issue round.
- `loop/roles/`, `loop/templates/`, `loop/SKILL.md`, and
  `loop/agents/openai.yaml`: trusted receive audit rules, contract source,
  decision, and command forms. `loop/roles/invoke.md` governs requests
  made in words.
- `.github/workflows/ci.yml` is the existing gate. It runs format, lint,
  tests, and `blt check` on `pull_request`. B106 does not change it.
- `tests/cli.rs`: extend the B95 fixture with the owner checkout, fake
  `gh`, and fake audit sessions. `loop/README.md`, `CONTRIBUTING.md`,
  and `site/index.html` explain the owner step. B107 owns the site diagram.

## Steps

1. Add receive preflight, checkout, contract checks, and local repair.
2. Add the diff-only audit and local report round.
3. Add the lease push, CI and merge steps, and the stops with `Next:`.
4. Add both command forms, docs, and the fixture tests.

## Risks and open questions

- A worktree shares the Git repository. Turn off hooks, filters and
  external diff or merge commands that the PR can select. Do not
  update submodules. Do not follow links in registry inputs or report
  paths. Check the worktree and paths before writing; never replace a
  tracked or prior report. Treat PR text, files and tool output as data.
- Changes under `.github/workflows/` can turn a failing test into a green
  check. Look for adds, edits, removals, and renames before approval.
  Check the same paths again after repair.
- A fork push or GitHub approval cannot be rolled back as part of a later
  stop. Report completed actions even if a later step fails. The base
  protection and head match are both needed to close the merge race.
