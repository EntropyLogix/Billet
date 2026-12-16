# Handoff: B163, round 01

## Summary

Implemented the new slug rule for new blt-loop branch names and added tests for Latin letters with marks, non-Latin titles, and recorded old branch names.

## Changes

- `src/loop/review_role.rs`: `slug` now folds Latin letters with marks to their base letters before the ASCII step, removes combining marks, and keeps non-Latin letters as separators.
- `src/loop/review_role.rs`: added unit tests for the Polish title, each Polish letter in small and capital form, German and French titles, and non-Latin titles.
- `tests/cli.rs`: updated the worktree branch expectation for the Polish title and added a test that a recorded old branch name stays in use.
- `tests/snapshots/loop/dev/worktree/recipe.json` and `expected.json`: updated the snapshot branch name for the accented title.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Done when 1: Polish title gives `kolumna-heksow-w-rozwinietym-wierszu` | `src/loop/review_role.rs:1434` asserts `slug("kolumna heksów w rozwiniętym wierszu") == "kolumna-heksow-w-rozwinietym-wierszu"`; `cargo test --locked --quiet slug` passed 2 tests. |
| Done when 1: each Polish letter in small and capital form | `src/loop/review_role.rs:1437` loops over `ą/Ą`, `ć/Ć`, `ę/Ę`, `ł/Ł`, `ń/Ń`, `ó/Ó`, `ś/Ś`, `ź/Ź`, `ż/Ż` and asserts each gives `a c e l n o s z z`. |
| Done when 1: one German and one French title | `src/loop/review_role.rs:1452` asserts `"Große Straße für Mädchen"` gives `grosse-strasse-fur-madchen`; `src/loop/review_role.rs:1456` asserts `"Élève à l'école, leçon déjà rêvée"` gives `eleve-a-l-ecole-lecon-deja-revee`. |
| Done when 1: title with only non-Latin letters gives the same name as today | `src/loop/review_role.rs:1465` asserts Cyrillic and CJK-only titles give `""`; `src/loop/review_role.rs:1467` asserts `"Привет 123"` gives `"123"`. |
| Done when 1: branch name reaches git | `tests/cli.rs:10705` creates `b1-make-zolw-s-api-v2` at line 10714 and asserts it in the worktree; snapshot `tests/snapshots/loop/dev/worktree/expected.json:57,62,68` expects `b2-unicode-stuff-x-y` for `"Ünïcodé STUFF — x/y"`. |
| Done when 2: a work in progress with an old name goes on with that name | `tests/cli.rs:10804` records `b1-kolumna-heks-w-w-rozwini-tym-wierszu`, runs `blt-loop dev`, and asserts the old branch in the output, HEAD, branch list, and handoff; `cargo test --locked --quiet --test cli loop_project_mode_worktree` passed 3 tests. |
| Done when 3: README gates pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet` all passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed, 577 tests (1 ignored existing test); added 3 tests.
- `cargo +1.89 test --locked --quiet`: passed, 577 tests (1 ignored existing test).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b163
Branch: b163-keep-letters-with-marks-readable-in-blt-loop-branch-names
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 10bfe14bc080 untracked e69de29bb2d1
Change: 98c4f8d3e074cf84e0df4c2843debbc80203a2b1
Change base: b19c6a7374664ee89cd2dd25374d0a289cf2ea87
Change tree: a493eb139535009033bea643990a59e7b6b3f7eb
