# Decision: B78, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test that `cargo publish` runs only after a yes to the publish question

- Change: add a test where the answer to `Publish vX to crates.io?` is not `y` (the earlier questions get `y`). It expects exit 1, no `cargo publish` in the calls, the tag and the GitHub release kept. The test runner must be able to give a different answer to one question. Source: 2-1.
- Where: `tests/cli.rs` (`release_run` and a new `release_` test); product point `packaging/release.sh:146-149`.
- Done when: the test passes; with `ask` moved after `cargo publish --locked || fail ...`, the test fails.

### D2 (P3) Pin the token check before `git fetch`

- Change: the no-token case in `release_script_refuses_before_network` also checks that `git fetch` did not run (for example, a `git` stub that logs `fetch`, or another sign the test can see). Source: 2-2.
- Where: `tests/cli.rs:17908-17926`; product point `packaging/release.sh:98-99`.
- Done when: the test passes; with the token check moved after the `ls-remote` `esac`, the test fails.

### D3 (P3) After a no to the publish question, say what to run

- Change: when the person answers no to the publish question, the script prints that the tag and the release stay and the command to run later (`cargo publish --locked` on the tag), as for a failed publish, and exits 1. The README paragraph at `README.md:530-532` names both cases: a no answer and a failed publish. The test from D1 asserts the message. Source: 2-3.
- Where: `packaging/release.sh:146-149`; `README.md:530-532`; `tests/cli.rs`.
- Done when: the D1 test asserts the message with `cargo publish --locked`; the README paragraph names the no answer.

### D4 (P3) Wrap release step 1 in the README

- Change: wrap release step 1 at 80 characters or less, as the other steps. Source: 2-4.
- Where: `README.md:513`.
- Done when: `awk 'length > 80' README.md` lists no line in the release steps (now lines 509-535).

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff Disputed: `homepage` is `https://github.com/EntropyLogix/Billet#readme` | Accepted as is: the same URL as `repository` gives the cargo warning `redundant_homepage`; the contract does not name the URL. |
| Handoff Disputed: `include` patterns start with `/` | Accepted as is: without `/`, `README.md` also takes `loop/README.md`; the package list has only the named files. |
| Handoff Disputed: the token check also reads `$CARGO_HOME/credentials.toml` | Accepted as is: with no `CARGO_HOME` it is `~/.cargo/credentials.toml`, as the contract says; with `CARGO_HOME` it is the file cargo reads. |
| Handoff: the version stays 1.4.1 | Accepted: the contract says the first publish is release 1.4.2; the release commit sets the version, as in `4b96146`. |
| Handoff: `SPEC.md` changed | Accepted: the old text said the package is `billet`. |

## Decided by the person

No contract point changed. No point needs the person's decision: D1-D4 keep to contract item 3 and 4 and the README style.

## Sources

- `.blt/docs/60e8d7/review/round-01/audit-2.md` (finished): 2-1 → D1, 2-2 → D2, 2-3 → D3, 2-4 → D4.
- `.blt/docs/60e8d7/review/round-01/audit-lead.md`: no own findings; confirms 2-1, 2-2 (mutants), 2-3 (reading), 2-4 (`awk`).
