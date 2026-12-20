# B206: change for round 6 (Adam, 2026-12-20)

Adam finds the page too black and the blue too sharp. The navigator made a trial of calmer styles, and Adam likes it. The exact look is `calm.css` in this directory: it was added to the end of `site/styles.css` for the trial.

1. Put the look of `calm.css` into `site/styles.css`. Edit the existing rules; do not add a second block of overrides at the end, and use no `!important`. The result must look the same as the trial.
2. In `site/index.html`, the four arrow markers: fill `#8296c6` in place of `#2f62e5`, `markerWidth` and `markerHeight` 5 in place of 6.
3. Remove style values and variables that nothing uses after this.
4. No change to texts, order or layout. The main heading stays as it is.

Check: compare the result with the trial, ready to open in `/config/workspace/Billet/tmp/b206-trial/index.html`, in screenshots at 1280, 760 and 320 px. Text contrast at least 4.5:1, also for inline code, links, tabs and the Copy button. Visible keyboard focus. No horizontal overflow. README gates pass.
