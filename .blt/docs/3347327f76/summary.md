# Archive: B108

## Work

Release 1.5.0 was prepared, sealed (`v1.5.0`), and published on GitHub and crates.io. Set version 1.5.0 in `Cargo.toml`, `Cargo.lock`, and `README.md`, merged `packaging/notes/v1.4.5.md` into `packaging/notes/v1.5.0.md`, and removed `packaging/notes/v1.4.5.md`. The live pull request flow test passed with PR #3 (`receive` rebased, kept B102, and did not stop on the base check; merged by hand after review).

## Decisions

- Cut 1.5.0 to the minimum path; moved B141, B126, and B125 to 1.5.2 to do them in Rust after the port (B129, 1.5.1).
- A person checks `site/index.html` by hand at 320, 760, and 1280 px before release, because no browser runs on the build machine.

## Rejected points

None.

## Commits

9a1a9a1 Release 1.5.0
bfc797e Seal release 1.5.0

## Full documents

Full documents commit: 26e8faea935e9093684eefce7ba6270329cf599c
No old documents.
