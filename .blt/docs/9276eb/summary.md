# Archive: B79

## Work

A static site for GitHub Pages in `site/` (plain HTML and CSS, system fonts, no request to another host): what Billet is, the flow, the four install forms (Homebrew, shell installer, PowerShell, `cargo install --locked blt`), and links to README, SPEC.md, crates.io and releases. `robots.txt` and `sitemap.xml` name `https://billet.entropylogix.com/`, as do `canonical` and the `og:` tags. `.github/workflows/pages.yml` deploys `site/` on push to `main` when `site/` or `packaging/social-preview.png` changes, and copies the preview image into the site. The README start has a four-command example (add, claim, review, close) and one line on how Billet differs from a hosted tracker. `packaging/social-preview.png` is a 1280x640 PNG under 300 KB with the name `Billet` and the line `File-based issue tracker for people and coding agents`.

## Decisions

- Site on the custom domain `billet.entropylogix.com`, not `entropylogix.github.io/Billet`: a domain Google already knows. The person added the CNAME and TXT records at Hostido, verified the domain, and set the custom domain with HTTPS.
- The preview image shows the name and one line, so shared links say what the project is.
- Pages was turned on before the push, so the push deploys the site.
- The lead did not wait for audit 2 in round 01, by the person's choice.

## Rejected points

- lead-1 (first deploy after Pages is turned on): done by the person, who turned on Pages before the push.

## Commits

2c18588 Make Billet easy to find on the web

## Full documents

Full documents commit: 740b0476db5e6018cd306f1d1484eb683f34568a
git show '740b0476db5e6018cd306f1d1484eb683f34568a:.blt/docs/9276eb/review/round-01/audit-2.md'
git show '740b0476db5e6018cd306f1d1484eb683f34568a:.blt/docs/9276eb/review/round-01/audit-lead.md'
git show '740b0476db5e6018cd306f1d1484eb683f34568a:.blt/docs/9276eb/review/round-01/decision.md'
git show '740b0476db5e6018cd306f1d1484eb683f34568a:.blt/docs/9276eb/review/round-01/handoff.md'
git show '740b0476db5e6018cd306f1d1484eb683f34568a:.blt/docs/9276eb/review/round-02/audit-lead.md'
git show '740b0476db5e6018cd306f1d1484eb683f34568a:.blt/docs/9276eb/review/round-02/decision.md'
git show '740b0476db5e6018cd306f1d1484eb683f34568a:.blt/docs/9276eb/review/round-02/handoff.md'
