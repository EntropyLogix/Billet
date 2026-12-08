# Handoff: B107, round 01

## Summary

Added the fork pull-request flow diagram (`FORK FLOW` eyebrow, wide and tall SVGs, summary sentence, and README link) to `site/index.html`, added the `Issue numbers in a fork` section and five-case table to `loop/README.md`, added local favicons (`favicon.svg`, `favicon.png`, `favicon.ico`), capped narrow diagram width at `400px` at `760px` and below, and kept `--no-loop` on one line.

## Changes

- `site/index.html`: linked local `favicon.svg`, `favicon.png`, and `favicon.ico`; added `Fork flow` eyebrow, `.fork-figure` with `.fork-wide` and `.fork-tall` SVGs (`role="img"`, `<title>`, `<desc>`), `.fork-summary`, and `.fork-readme-link`.
- `site/styles.css`: styled `.fork-eyebrow`, `.fork-figure`, `.fork-diagram`, `.fork-summary`, and `.fork-readme-link`; capped `.loop-figure` and `.fork-figure` to `max-width: 400px` at `max-width: 760px`; added `white-space: nowrap` on `.loop-install code`.
- `site/favicon.svg`, `site/favicon.png`, `site/favicon.ico`: added local favicon assets with no external requests.
- `loop/README.md`: added `Issue numbers in a fork` section with summary sentence, four-column five-case table, and the PR #2 / PR #3 example.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Fork diagram XML and labels | `python3` `ET.fromstring` on `<figure class="fork-figure">` in `site/index.html` passed (`fork-figure XML valid`); wide and tall SVGs match `design.md` |
| Local favicons | `file site/favicon.*` confirmed valid SVG, 32x32 PNG, and MS Windows ICO |
| README table and example | `loop/README.md#issue-numbers-in-a-fork` has all 4 columns, 5 cases, and exact summary/example text |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: exited 0
- `cargo clippy --locked --all-targets -- -D warnings`: exited 0
- `cargo test --locked`: 13 unit tests + 323 integration tests passed
- `cargo run --locked -- check`: `registry is clean`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b107
Branch: b107-show-the-pull-request-flow-on-the-site
Fingerprint: HEAD 737c947012bf4ca65037064010bdabe434bd6231 diff f963a59489a5 untracked b6ae1e697531
