# Audit lead: B218, round 02

Code: matches the handoff. No other auditor reports.

## Verdict

accepted

## Previous decision
- lead-1 (P1) fixed: `loop/install.sh:42` `checkout_built` only compares the `__source` path to the checkout root; no `cmp` or `target/` lookup. Test `loop_install_accepts_a_checkout_build_that_differs_from_target` passes.
- lead-2 (P2) fixed: `loop_install_refuses_an_old_blt_loop_from_a_checkout` uses another `__source`. My mutant (`[ "$reported" = "$checkout_root" ]` -> `true`, in a copy under `tmp/`, removed): that test failed, 14 others passed.

## Verified claims
- `cargo test --locked --quiet --test cli loop_install`: 15 passed.
- Diff read: `loop/install.sh`, `src/loop/main.rs` (`__source`, internal only), `loop/README.md`, `README.md` agree with the contract.
- Contract notes: none listed, none missing.
- Mutants: source-path check (done, caught). Text points need none.
- Cases (later round, same group as lead-1/lead-2): release build with debug build present (test), older pair with other source (test), missing or wrong blt-loop beside blt (existing test), uninstall from checkout (existing tests).

## Findings
None.

## Not verified
- A stale build of the same checkout path with the same version is accepted (the source path is the only proof). This is the choice made in round 01. A check would need a build id; outside the contract.
- Running `install.sh` from a linked worktree when `cargo install` ran in main: refused, by design (different path).
