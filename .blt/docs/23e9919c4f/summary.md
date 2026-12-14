# Archive: B141

## Work

No product change. Designed `remove` (`topic`, `decision`, `thread`, `chapter`), `pause`, and `resume` (`paused.md`) for navigator notes in `design.md` and updated the contract, then closed the issue without code because its scope moved into B159 (one model for open, closed, and removed navigator notes).

## Decisions

- While notes are paused, `use` and all `remove` commands stay allowed and only commands that add to the notes refuse, so a person can read, switch chapters, and remove a mistake without resuming first; the navigator also does not put the talk in other places while paused unless asked.
- Moved out of 1.5.0 to 1.5.2 to do it in Rust after the port (B129, 1.5.1).
- Closed and merged into B159 so open, closed, and removed navigator notes share one model.

## Rejected points

None.

## Commits

None; the issue was closed in 04f1222 Merge the navigator note issues into B159.

## Full documents

Full documents commit: 26e8faea935e9093684eefce7ba6270329cf599c
git show '26e8faea935e9093684eefce7ba6270329cf599c:.blt/docs/23e9919c4f/design.md'
