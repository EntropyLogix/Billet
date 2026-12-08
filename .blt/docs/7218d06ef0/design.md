# Design: B107

## Goal

Show the fork handoff next to the existing `blt-loop` review loop. A
contributor can see where `work` ends, where the pull request is reviewed,
and where `sync` brings the merge back. The page and `loop/README.md` use the
same command names and number rules.

## Decisions

- D1. Add a second figure immediately after the existing loop figure. It has
  two labelled lanes: `Contributor` and `Owner`. The path is `Closer` ->
  `blt-loop contribute ID` -> `Pull request` -> `blt-loop receive N` ->
  `Merge on GitHub` -> `blt-loop sync`. The last node is in the contributor
  lane and says that local issue numbers change. This is the shortest path
  that shows every actor and command named by the contract.
- D2. Use the exact visible sentence below the figure: `Numbers upstream
  stay in order; local numbers change at sync, and blt-loop prints each
  change.` It is one paragraph and is also the summary sentence in the
  README section.
- D3. Use inline plain SVGs with the existing `loop-node`, `loop-path` and
  `loop-label` classes. The wide view is used above 760 px; the tall view is
  used at 760 px and below. Both views have the same nodes, arrows and words.
  The figure has `role="img"`, a `<title>` and a `<desc>`; the description
  names both lanes and all six steps in the same order as the visible path.
- D4. Keep every node and label inside its viewBox. Give the figure
  `width="100%"`, `height="100%"`, `max-width: 850px`, and an aspect ratio
  for each layout. At 320 px, the tall view uses the page's 20 px side
  padding; at 760 px it remains in that column and does not scale its text
  above the surrounding page text. No horizontal scrolling is allowed.
- D5. The favicon is a small square paper tile matching the site: a dark
  `#172027` outline, an `#fffdf8` paper field, a `#2f62e5` folder with a tab,
  and one `#e8795d` dot. The dot is the only decoration. Link
  `favicon.svg` as the primary icon and `favicon.ico` as the fallback; both
  are local files and need no network request.
- D6. Add the README section `Issue numbers in a fork` after the fork-flow
  prose. Its table has the columns `Case`, `contribute`, `sync` and
  `receive`, and uses the five cases in the contract. The example text is
  exactly: `PR #2: B118 became B122; PR #3: B122 became B130; B102 kept its
  number.` The table explains that an upstream issue keeps its number and
  that a second receive run stops because its pull request is no longer
  open. These rules match the site sentence and diagram.

## Views and states

### Fork flow figure

Success view, wide layout:

```text
Contributor                         Owner                         Contributor
[Closer] -> [blt-loop contribute ID] -> [Pull request]
                                      -> [blt-loop receive N]
                                      -> [Merge on GitHub]
                                      -> [blt-loop sync]
                                      -> local issue numbers change
```

Success view, tall layout keeps the same order and lanes, with the owner
steps indented between the pull request and `sync` so each arrow has room.
The visible node labels are exactly `Closer`, `blt-loop contribute ID`,
`Pull request`, `blt-loop receive N`, `Merge on GitHub`, `blt-loop sync` and
`local issue numbers change`; the lane labels are exactly `Contributor` and
`Owner`.

The paragraph under both layouts is:

```text
Numbers upstream stay in order; local numbers change at sync, and blt-loop prints each change.
```

There is no interactive control. The existing `loop/README.md` link remains
the way to read the full table and command details.

### Favicon

The browser tab shows the folder tile described in D5. The SVG is the primary
resource. A local ICO fallback is present for browsers that do not use SVG
favicons. Neither resource changes page layout.

### Existing site states corrected by this issue

- At 320 px and 760 px the tall loop diagrams fit the content box and keep
  readable text; at 1280 px the wide diagrams fit the same max-width.
- The install copy keeps `--no-loop` as one unbroken inline token. It may
  wrap before or after the token, never inside it.
- Loading, error and empty states do not apply: the site is static and the
  diagrams are always present.

## Texts

Visible text for the new figure:

- Eyebrow: `FORK FLOW`
- Lane labels: `Contributor`, `Owner`, `Contributor`
- Nodes: `Closer`, `blt-loop contribute ID`, `Pull request`,
  `blt-loop receive N`, `Merge on GitHub`, `blt-loop sync`,
  `local issue numbers change`
- Paragraph: `Numbers upstream stay in order; local numbers change at sync,
  and blt-loop prints each change.`
- Link after the paragraph: `Read Issue numbers in a fork ↗`

Accessible title: `Fork and upstream review flow`.

Accessible description (used by both SVG layouts): `Contributor work ends at
Closer. Contributor runs blt-loop contribute ID to open a pull request. The
Owner runs blt-loop receive N to review it, then merges it on GitHub.
Contributor runs blt-loop sync to take the merge; upstream numbers stay in
order and local issue numbers change, with each change printed by blt-loop.`

README table text:

| Case | contribute | sync | receive |
| --- | --- | --- | --- |
| Issue only in the fork | Sends it in a pull request with a temporary local number; the branch can renumber it before push. | Gives it a number after the largest upstream number when upstream work arrives. | Reviews the pull request and renumbers the candidate when its number is taken or out of order, if the owner can edit the branch. |
| Issue known upstream | Reports it is already upstream; it sends no second pull request and keeps the number. | Keeps the upstream issue and merges allowed upstream notes. | Reviews the open pull request using that issue's existing number. |
| Taken number | Rebuilds the branch with the next free upstream number. | Renumbers local issues after the largest upstream number, in local order. | Renumbers a new candidate when allowed; otherwise stops and asks the contributor to run contribute again. |
| Issue closed upstream; its commits are dropped by sync | Reports the issue is already upstream and sends nothing. | Drops commits whose issue is already closed upstream and keeps the upstream files. | A pull request for that already closed work is not open work to take; receive stops before changing main. |
| Second receive run | No effect on the contributor branch. | No effect on local numbers. | Stops because the pull request is no longer open; it does not audit, push or merge again. |

Summary sentence for the section: `Numbers upstream stay in order; local
numbers change at sync, and blt-loop prints each change.` Example:
`PR #2: B118 became B122; PR #3: B122 became B130; B102 kept its number.`

## Interactions

- The figure is informational. It has no click, hover or keyboard action.
- The README link is a normal keyboard-focusable link. Its target is the
  local repository URL already used by the site; no new host is requested.
- Favicon loading is local and does not trigger a request to another host.

## Accessibility

- The SVGs use `role="img"`, a unique `<title>` and the same complete
  `<desc>` in both layouts. The figure is not `aria-hidden`.
- Text labels are real SVG text, not paths. Color is supplementary: arrows,
  lane labels and node borders remain understandable in grayscale and with
  increased contrast.
- The two lanes and arrow order provide a linear reading order. At 320 px,
  no label or arrow crosses the viewBox edge or another label.
- The page keeps the existing ink, paper, blue and coral colors and their
  contrast. The one main action remains the existing install link; the new
  figure adds no competing button.

## Open questions

None.
