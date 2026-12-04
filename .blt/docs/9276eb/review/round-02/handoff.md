# Handoff: B79, round 02

## Summary

Implemented the requested web discovery fixes after round 01.

## Changes

- Updated custom-domain metadata and discovery URLs.
- Removed the checked-in site preview copy and made Pages copy it during deploy.
- Added the four README install forms to the site.
- Removed the external font request and used system font stacks.
- Wrapped the README tracker comparison line.
- Replaced the preview image with a generated 1280x640 PNG containing the required text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `rg -n 'github\\.io' site` returned no matches. `rg -n 'https://billet\\.entropylogix\\.com' site/index.html site/robots.txt site/sitemap.xml` found canonical, `og:url`, `og:image`, sitemap and robots URLs. |
| D2 | `file packaging/social-preview.png` returned `PNG image data, 1280 x 640`; `wc -c` returned `268813`; `test ! -e site/social-preview.png` passed. The image was opened and read after generation. Workflow copies it into `site/` before upload. |
| D3 | `rg -n 'http' site/styles.css` returned no matches. |
| D4 | `rg` found the Homebrew, shell installer, PowerShell and `cargo install --locked blt` forms in both README.md and the site install section. |
| D5 | `awk 'NR>=9 && NR<=22 && length > 80 { print NR ":" length ":" $0 }' README.md` returned no lines. |

## Contract notes

All round-01 contract notes D1 through D5 are done with the evidence above.

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-features` — 11 unit tests, 210 integration tests and 0 doctests failed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b79
Branch: b79-make-billet-easy-to-find-on-the-web
Fingerprint: HEAD 884d39326c486fe1ff768001474e857624621b62 diff ea2a1c92ee38 untracked 70b5e0899364
Change: a9f9107c56dffabeca4f1cf652f596ed4aa90c5c
