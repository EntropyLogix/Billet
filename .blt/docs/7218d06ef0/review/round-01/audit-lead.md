# Audit: B107, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `64968eb482fe673c811e1dbe49c1fd7ef1c38482`, diff `f963a59489a5`, untracked `b6ae1e697531`. I read the diff from its merge base with `main` and all three new icon files. `git status --short` was unchanged after the probes.

## Findings

### lead-1 (P2) Tall diagram text is larger than the page text

- Where: `site/styles.css:34,37`.
- Problem: At 760 px the two tall views show node text at 18 px. The summary and the other body text in this section use 16 px.
- Reproduce: Open the local site in Chromium at 760 px. For a node in each tall SVG, multiply its `getComputedStyle` font size by the scale from `getScreenCTM()`. Compare it with `.fork-summary` and `.loop-details`. The results are 18 and 16.
- Expected: The shown text in both tall views is no larger than the body text at 760 px. Keep it in the viewBox at 320 px.

### lead-2 (P2) The table mixes up issue state and pull request state

- Where: `loop/README.md:529-532`.
- Problem: The `contribute` cell for a known issue gives the result only for a closed upstream issue. The `sync` cell says it drops every commit for a closed issue, even if the commit also changes other files. The `receive` cells treat a closed issue or any second run as proof that the pull request is closed.
- Reproduce: Read `loop/bin/loop:8093-8109` and `:7963-7976`: for a local close of an issue still open upstream, `contribute` can send the close and keep the upstream number. `loop/bin/loop:7643-7668` drops a commit only if it is empty after the pick; `tests/cli.rs:24620` covers a shared commit. `loop/bin/loop:4093-4101` checks the pull request state, not the linked issue state; `:4715-4730` uses a known issue's base number. `tests/cli.rs:27774-27830` retries an open pull request and then merges it.
- Expected: Give separate results for an issue open upstream and a closed one. Say that `sync` drops only commits that become empty. Do not promise a `receive` stop from issue state alone. Limit the second-run stop to a pull request that has already merged.

### lead-3 (P2) The example gives the second number change to the wrong pull request

- Where: `loop/README.md:534-535` and the first version of the B107 example.
- Problem: `B122` became `B130` during PR #2, not PR #3. PR #3 kept `B102`.
- Reproduce: `git worktree list` shows `0100892` and `969d4d8` under the local `blt-loop-pr-2-` paths. Read `.blt/closed/01c7bf.md` at both commits: its number is 122 and then 130, and its history shows both changes. Read `.blt/closed/42192b.md` at `5429a4a` and `fd94ace` in the PR #3 worktrees: both show 102. The handoff copied the old required sentence as written.
- Expected: Use the example that the person approved: `PR #2: B118 became B122, then B130; PR #3: B102 kept its number.`

### lead-4 (P3) The fork figure does not follow three parts of the design

- Where: `site/index.html:194-275`, `site/styles.css:34`.
- Problem: The eyebrow is a separate element between the figures. The tall view labels the lanes, but the owner steps are on the same line as the contributor steps. Both views use new classes in place of the existing SVG classes named in D3.
- Reproduce: Inspect `.fork-figure.previousElementSibling` in the browser. It is `.fork-eyebrow`, not `.loop-figure`. In the tall SVG, compare the two owner nodes and the contributor nodes: their center is x=200. Both SVGs use `fork-node`, `fork-path` and `fork-label` instead of `loop-node`, `loop-path` and `loop-label`.
- Expected: The fork figure directly follows the loop figure and contains its own eyebrow. Indent the tall owner's nodes as the design says. Use the existing classes in both views.

## Verified claims

- No `Contract notes:` IDs to check. Both new SVGs parse as XML. The Python XML probe found the same seven labels, three lane labels, six paths and complete description in both views. Chromium exposed one named image with that description in each of the 320 px and 1280 px views. The site paragraph and README summary match the required sentence. The README has four columns and five rows. The README example matched the first contract text, not the local history.
- Chromium at 320, 400, 759, 760, 761, 1024 and 1280 px: `scrollWidth` equals `clientWidth`; no visible diagram text or path box leaves its SVG viewBox. I checked the marker size and path ends in the SVG source too. `--no-loop` uses one text rectangle at 320, 760 and 1280 px. At 760 px both tall views fail the text size check in `lead-1`.
- `file site/favicon.*` found an SVG, a 32 px PNG and a 32 px ICO. The ICO holds the same PNG. The SVG has the design's paper, outline, folder and dot. Chromium loaded the page and icon files from loopback and made no page request to another host. The README link uses the GitHub host already used by the site.
- `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, `cargo run --locked --quiet -- check` and `git diff --check` passed. Tests: 13 unit and 323 integration. `check` reports `registry is clean`. The Pages workflow copies and deploys the site; I found no site test gate there.
- No mutants: no new or changed tests. These are site and text changes; the browser and file probes check them directly.

## Not verified

- I did not check which icon a browser picks for its tab. The Chromium probe shows local icon requests, not the tab icon.
- I did not query live pull requests. The example check uses the local receive worktrees and issue history.
