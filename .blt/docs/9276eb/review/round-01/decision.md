# Decision: B79, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Site URLs on the custom domain

- Change: every site URL uses `https://billet.entropylogix.com/`: `sitemap.xml` `<loc>`, the `Sitemap:` line of `robots.txt`, `canonical`, `og:url` and `og:image` in `index.html`. No `CNAME` file: the domain is set in the repository settings.
- Where: `site/sitemap.xml`, `site/robots.txt`, `site/index.html`; contract point 1 (changed by the person).
- Done when: `grep -rn 'github.io' site` gives nothing, and the five places name `https://billet.entropylogix.com/`.

### D2 (P2) Preview image with the name, one copy, smaller

- Change: the image shows the name `Billet` and the line `File-based issue tracker for people and coding agents` in clear, readable text. Keep one copy in Git, at `packaging/social-preview.png`, 1280x640 PNG, under 300 KB. Remove `site/social-preview.png`; the Pages workflow copies the file into the uploaded site before upload, and its `paths` also has `packaging/social-preview.png`. If no tool here makes clear text, keep the image without text and say so in the handoff. Source: lead-3, contract point 3 (changed by the person).
- Where: `packaging/social-preview.png`, `site/social-preview.png`, `.github/workflows/pages.yml`.
- Done when: `file packaging/social-preview.png` gives 1280 x 640; `wc -c` is under 300000; `site/social-preview.png` is not in the tree; the workflow copies the file; the handoff names how the text was checked (for example the image was opened and read).

### D3 (P3) No font request to another host

- Change: remove the Google Fonts `@import`; use system font stacks. The page makes no request to another host.
- Where: `site/styles.css:1`. Source: lead-2.
- Done when: `grep -rn 'http' site/styles.css` gives nothing.

### D4 (P3) The four install forms on the page

- Change: the `install` part gives the same forms as the README start, short: Homebrew, the shell installer, PowerShell for Windows, `cargo install --locked blt`.
- Where: `site/index.html` (section `install`). Source: lead-4.
- Done when: the four commands are in the section, the same as in `README.md`.

### D5 (P3) Wrap the new README line

- Change: wrap the line after the example at 80 characters or less.
- Where: `README.md:18`. Source: lead-5.
- Done when: `awk 'NR>=9 && NR<=22 && length > 80' README.md` gives nothing.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P2): the first deploy does not happen | Done by the person: Pages is on (Source: GitHub Actions) before `main` is pushed, so the push of this work deploys `site/`. The contract now says this. |

## Decided by the person

- Contract point 1: the site is at `https://billet.entropylogix.com/`, not `https://entropylogix.github.io/Billet/`. The person added the DNS record, verified the domain and set the custom domain.
- Contract point 3: the image shows the name `Billet` and the line `File-based issue tracker for people and coding agents`.
- The person's steps: Pages is already on; the domain steps are done before close.
- Do not wait for report 2.

## Sources

- `.blt/docs/9276eb/review/round-01/audit-lead.md`: lead-1 → rejected, lead-2 → D3, lead-3 → D2, lead-4 → D4, lead-5 → D5.
- Report 2: not used; it was in progress, and the person said not to wait.
