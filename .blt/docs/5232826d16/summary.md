# Archive: B289

## Work

Fix of the broken-pipe race in `loop_navigator_channel_broken_pipe_preserves_marks`. The work was done in B279, round 02: the test closes the read end of the pipe before it starts the child. This issue had no work of its own.

## Decisions

None.

## Rejected points

None.

## Commits

None. Closed with no commit of its own; the closing commit is in the history of B279.

## Full documents

Full documents commit: b1f64208f915c4c003c951044454fb3959af68d4
No old documents.
