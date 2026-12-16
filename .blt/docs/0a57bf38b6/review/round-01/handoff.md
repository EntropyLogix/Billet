# Handoff: B170, round 01

## Summary

Add the navigator model setting to the loop file. `blt-loop navigate`
prints `Model: MODEL` at start when it is set. The navigator role compares
it with its own model and waits for the person's yes in words. `blt-loop
config` and the `## Navigator` README section name the setting.

## Changes

- `src/loop/config.rs`: accept `navigator.model` as a non-empty text
  without control characters, add `LoopFile::navigator_model`, and print
  `Navigator model: MODEL` in `blt-loop config` when it is set.
- `src/loop/navigate.rs`: print `Model: MODEL` in the start output when
  the setting is present.
- `loop/roles/navigator.md`: add the model check as start step 1 and
  renumber the other steps.
- `loop/roles/config.md`: name the `navigator` `model` setting and tell
  the configurator to keep it.
- `loop/README.md` (`## Navigator`): document the setting and the rule.
- `tests/cli.rs`, `src/loop/config.rs` tests and the loop snapshots:
  cover start with and without the setting, the config line, the notes
  setting next to the model, and invalid values with other loop file
  problems.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Loop file names the model next to the notes setting | `tests/cli.rs:40993` writes `{"navigator": {"model": "MODEL"}}`, then `place` keeps `model` with the notes entry (`tests/cli.rs:41029`); unit test `src/loop/config.rs:949` accepts `{"navigator": {"model": "MODEL", "/p": {"dir": "notes"}}}` |
| Start prints the model when set and changes nothing when not set | `tests/cli.rs:40993` asserts `Model: MODEL` in the header when set (`tests/cli.rs:41018`) and no `Model:` line without the setting (`tests/cli.rs:41043`) |
| Invalid value is refused with other loop file problems | `tests/cli.rs:41052` writes bad `model` with bad `invoke`; start notice and `place` refusal list both problems (`tests/cli.rs:41058`, `tests/cli.rs:41065`); `config --show` lists both (`tests/cli.rs:41072`); bad values loops refuse (`tests/cli.rs:41079`); unit test `src/loop/config.rs:949` |
| `blt-loop config` names the setting | `src/loop/config.rs:766` prints `Navigator model:`; `loop/roles/config.md:66` names it; `tests/cli.rs:41026` checks the header and `tests/cli.rs:41049` checks no line when unset |
| Role text has the model rule | `loop/roles/navigator.md:9` says to compare the expected model with your own model, say it in the first line, do nothing else until the person says yes in words, and record that yes in the notes; `tests/cli.rs:42452` checks the role text |
| README `## Navigator` names the setting and rule | `loop/README.md:720`; `tests/cli.rs:42544` to `tests/cli.rs:42549` check the text |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked`: passed (14, 48, 577 with 1 ignored, 23).
- `cargo +1.89 test --locked`: passed (14, 48, 577 with 1 ignored, 23).

## Disputed

Designer is not reviewed and the person sees a change. I asked if the
designer goes first, but this run is non-interactive and the question was
cancelled, so I went on from the contract. Assumption: `navigator.model`
is a direct key of the `navigator` object, as the contract example shows.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b170
Branch: b170-check-the-navigator-model-at-start
Fingerprint: HEAD 4f99d414ba652af7614a1daaf97772bbcdc07dc2 diff 45045b02f7e6 untracked e69de29bb2d1
Change: 9a0933ba82bea8799649f2c28a2ec2962f9e4e82
Change base: 4f99d414ba652af7614a1daaf97772bbcdc07dc2
Change tree: b1c293ec73f3c49b575b5842d75e13854bb14011
