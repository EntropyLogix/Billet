# Archive: B211

## Work

Isolated `XDG_CONFIG_HOME` in the remaining test commands in `tests/cli.rs` that run the installer or `blt-loop`:

- Removed `XDG_CONFIG_HOME` from installer and `blt-loop` commands in `Closer::shell`, the Pi installer tests, the version warning tests, the installer alias tests, `loop_install_checks_the_blt_loop_next_to_blt`, `loop_install_uninstall_without_blt_on_path_from_checkout`, `loop_install_warns_when_gh_is_missing`, and `loop_version_flag_prints_the_package_version`.
- Gave `Closer::shell` its own temporary `XDG_CONFIG_HOME`.

The leaking tests were `loop_install_alias_refuses_bad_names_without_changes` and `loop_install_alias_late_conflict_rolls_back`. No product code changed.

## Decisions

None. Accepted in round 01 with no contract change.

## Rejected points

None.

## Commits

7126383 Keep the test suite out of the person's XDG_CONFIG_HOME

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/6ea15a8d03/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/6ea15a8d03/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/6ea15a8d03/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/6ea15a8d03/sessions.jsonl'
