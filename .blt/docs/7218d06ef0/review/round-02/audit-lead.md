# Audit: B107, round 02 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff: HEAD `737c947012bf4ca65037064010bdabe434bd6231`,
diff `997a0da78c18`, untracked `b6ae1e697531`. I read the diff from the
merge base with `main` and all three new icon files. `git status --short`
did not change after the probes.

## Findings

None.

## Verified claims

- Round 01 D1: A local Chromium probe found no sideways scroll at any
  width from 320 to 1920 px. At 320, 760, 761 and 1280 px I checked the
  text boxes, paths, strokes, arrow tips and `--no-loop`. No label overlaps
  another; nothing leaves its viewBox. The token has one text box. Both
  tall views have at most 15.75 px text at 760 px, below the 16 px prose.
  At 320 px their text is about 12.6 px and the figure is 280 px wide.
- Round 01 D2: `loop/README.md:521-532` gives four columns and five cases.
  `loop/bin/loop:7963-7976,8088-8105` shows when `contribute` sends a
  local close or stops and when it keeps the upstream number.
  `loop/bin/loop:7537-7558,7643-7688` keeps closed upstream issue files
  and drops an empty pick, not a shared commit with work left.
  `loop/bin/loop:4093-4101,4715-4730` checks the pull request state and
  uses the base number for a known issue. The last row is about a second
  `receive` after a merge, not a separate run of `sync` or `contribute`.
  The suite covers the merge, shared commit, open issue notes and numbers,
  and taken number cases in `tests/cli.rs:24527-24736,25060-25109,26980-27029`.
- Round 01 D3: `loop/README.md:534` has the exact example. Local receive
  worktrees and `git show` give B118, B122 and B130 at `0100892^`,
  `0100892` and `969d4d8` for PR #2, and B102 at both `5429a4a` and
  `fd94ace` for PR #3.
- Round 01 D4: In Chromium, the fork figure follows the loop figure
  directly and starts with `FORK FLOW`. Both layouts use `loop-node`,
  `loop-path` and `loop-label`, with six arrows and all seven steps in
  order. Tall owner nodes center at x=245 and contributor nodes at x=200.
  At each checked width the accessibility tree has one fork image with
  the exact title and full description. The paragraph matches the README
  summary and the link points to its heading on the same GitHub host the
  site already uses.
- `site/index.html:13-15` links local ICO and PNG fallbacks before the
  SVG. The local HTTP probe got 200 for each and saw no page request to
  another host. The SVG has the four design colors and the specified
  shapes. The ICO holds the same 32 px image as the PNG.
- `cargo fmt --check`, `cargo clippy --locked --all-targets --quiet --
  -D warnings`, `cargo test --locked --quiet`, `cargo run --locked --quiet
  -- check` and `git diff --check` passed. 13 unit and 323 integration
  tests passed. `check` reports `registry is clean`. The Pages workflow
  copies and deploys the site; it has no site test gate.
- No `Contract notes:` IDs to check. No mutants: no tests changed, and
  the probes check the site and text changes directly.

## Not verified

- Which icon the browser picks for its tab. The probe checked the links
  and files, not the tab.
- Live pull request history. I used the kept local receive worktrees and
  Git history.
