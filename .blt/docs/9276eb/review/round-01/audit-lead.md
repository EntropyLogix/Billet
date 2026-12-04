# Audit: B79, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 884d393, diff 2f3c82b85b0f, untracked e8a80ee45242). Audited the worktree `/config/workspace/Billet-b79`.

## Findings

### lead-1 (P2) The first deploy does not happen after the person turns on Pages

- Where: `.github/workflows/pages.yml:3-8`; contract, "After close, the person".
- Problem: the workflow runs only on a push to `main` that changes `site/**`, or by hand. The closer's push of this work runs it before Pages is on, so that run fails. After the person turns on Pages, no run deploys `site/` until `site/` changes again.
- Reproduce: read `pages.yml` `on:`; `gh api repos/EntropyLogix/Billet/pages` gives 404 now (Pages is off).
- Expected: the person's steps say the order: turn on Pages before `main` is pushed, or run the `pages` workflow by hand after (`gh workflow run pages.yml`). The handoff names the same step.

### lead-2 (P3) The page loads fonts from Google

- Where: `site/styles.css:1`.
- Problem: `@import url('https://fonts.googleapis.com/...')` makes each visitor's browser call Google. This sends visitor data to a third party (a GDPR point in the EU) and slows the first paint. The contract asks for plain HTML and CSS.
- Reproduce: `grep -n 'http' site/styles.css`.
- Expected: no request to another host; system font stacks.

### lead-3 (P3) The preview image is in the repository twice, 937 KB each

- Where: `packaging/social-preview.png`, `site/social-preview.png`.
- Problem: `cmp` shows the same file; 1.9 MB of binary goes into Git history for good.
- Reproduce: `wc -c site/social-preview.png packaging/social-preview.png`.
- Expected: one copy, at the contract path `packaging/social-preview.png`, and smaller (for example under 300 KB). The page's `og:image` points to a URL that serves that one file, or the deploy step copies it into the artifact.

### lead-4 (P3) The page install part has only Homebrew

- Where: `site/index.html` (section `install`).
- Problem: the contract asks for install from the README start. The README gives Homebrew, the shell installer, PowerShell for Windows and `cargo install --locked blt`; the page gives only Homebrew, so Linux without Homebrew and Windows have no way.
- Reproduce: read the `install` section.
- Expected: the same four install forms as the README start, short.

### lead-5 (P3) A new README line is 133 characters

- Where: `README.md:18`.
- Problem: the prose around it is wrapped at 80 characters (as asked in B78 D4).
- Reproduce: `awk 'NR==18{print length}' README.md`.
- Expected: wrapped at 80 characters or less.

## Verified claims

- README flow: a probe in a new temporary repository ran the four README commands (`blt add`, `claim`, `review`, `close`) as written; each passed, `blt add` printed `B1`. No mutant: text.
- Site files: `site/index.html`, `styles.css`, `robots.txt`, `sitemap.xml` exist; `sitemap.xml` names `https://entropylogix.github.io/Billet/`; `robots.txt` names the sitemap. Links to README, SPEC.md, crates.io and releases are in `index.html`. No mutant: files.
- Workflow: `pages.yml` uploads `site` and deploys with `actions/deploy-pages`; trigger is `paths: site/**`. No mutant: configuration.
- Image: read it; 1280x640 PNG. It has no name or text.
- Gates: `cargo fmt --check` passed; `cargo clippy --locked --all-targets -q -- -D warnings` no output; `cargo test --locked -q` 210 + 11 passed, 0 failed; `git diff --check` passed.

## Not verified

- A real Pages deploy: Pages is off; it needs the person's step.
- How the page looks in a browser: no browser here.
