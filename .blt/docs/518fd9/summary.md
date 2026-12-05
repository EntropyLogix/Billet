# Archive: B91

## Work

`blt-loop archive ID...` and `archive --finish ID...` now go on past issues that are not closed. When these are the only cause of the refusal, `Next:` gives the command without them and names them with their status, for example `Next: blt-loop archive B85 (B90 is open; archive it after it is closed)`. When no ID is left, `Next:` names only the issues and their status (`Next: B90 is open`). Other causes keep the old `Next:` line. `issues left:` names every given issue not archived, in the given order, also issues not closed. Changed `loop/bin/loop`, `loop/README.md`, and `tests/cli.rs` (test `loop_archive_next_names_command_without_issues_not_closed`, for one, some and all IDs not closed).

## Decisions

None.

## Rejected points

- A closed ID given twice stays twice in the command: the contract asks to leave out only issues that are not closed; the old command kept repeats too.
- Status printed as stored (`B3 is proposed`): same form as the old refusal line; meaning is clear.

## Commits

b00815a Name the archive command without the issues that are not closed

## Full documents

Full documents commit: dbf5a524c3fcdbef1b8a9c3feedb4f8b2f6ba773
git show 'dbf5a524c3fcdbef1b8a9c3feedb4f8b2f6ba773:.blt/docs/518fd9/review/round-01/audit-lead.md'
git show 'dbf5a524c3fcdbef1b8a9c3feedb4f8b2f6ba773:.blt/docs/518fd9/review/round-01/decision.md'
git show 'dbf5a524c3fcdbef1b8a9c3feedb4f8b2f6ba773:.blt/docs/518fd9/review/round-01/handoff.md'
git show 'dbf5a524c3fcdbef1b8a9c3feedb4f8b2f6ba773:.blt/docs/518fd9/review/round-02/audit-lead.md'
git show 'dbf5a524c3fcdbef1b8a9c3feedb4f8b2f6ba773:.blt/docs/518fd9/review/round-02/decision.md'
git show 'dbf5a524c3fcdbef1b8a9c3feedb4f8b2f6ba773:.blt/docs/518fd9/review/round-02/handoff.md'
git show 'dbf5a524c3fcdbef1b8a9c3feedb4f8b2f6ba773:.blt/docs/518fd9/sessions.jsonl'
