# Questions: B92

## Question

The repository files are done in `/config/workspace/Billet-b92` (not committed): `CONTRIBUTING.md`, `SECURITY.md`, `.github/ISSUE_TEMPLATE/{bug,idea,config}.yml`, `.github/pull_request_template.md`, and a "Contributing" section in `README.md`. The gates pass.

The GitHub settings need your permission. Now (read with `gh api`, as account `EntropyLogix`): merge commit, squash and rebase are all allowed; branches are not deleted after merge; no ruleset; private vulnerability reporting is off; Wiki is on.

1. May I make these GitHub settings with `gh api` as `EntropyLogix`?
   - allow only "Rebase and merge"; delete the branch after merge;
   - a ruleset for `main`: the `ci` checks (`check (ubuntu-latest)`, `check (macos-latest)`, `check (windows-latest)`) must pass before a pull request is merged; repository admin role can always bypass;
   - private vulnerability reporting on;
   - Wiki off.
   "Hide Packages from the home page" has no API; you must clear the "Packages" box in the home page settings (gear next to "About") yourself.
2. The "Done when" checks (community profile lists the files; a direct push to `main` by the owner still works) need the files on `main`. Do you want to commit and push them yourself after audit, or may I commit and push to `main`? If no, I mark these two checks "not verified" in the handoff.

## Answer

 1. Yes. Make the GitHub settings now with gh api as EntropyLogix: only "Rebase and merge", delete the branch after merge, the ruleset for main with the 
  three ci checks and bypass for the repository admin role, private vulnerability reporting on, Wiki off. Read each setting back after you set it. I hide 
  Packages myself.
  2. No. Do not commit or pu
