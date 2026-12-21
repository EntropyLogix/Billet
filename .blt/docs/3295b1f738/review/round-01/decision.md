# Decision: B242, round 01

## Verdict

accepted

## Changes

- C1, `.githooks/commit-msg`: added the executable POSIX hook that removes the contracted attribution lines, trims trailing blank lines, and preserves other message content. Proof: direct shell probes, temporary Git commit probes, syntax checks, and caught mutants.
- C2, `AGENTS.md`: added the rule against AI attribution in commits and pull requests, the source of contribution records, the hook behavior, and the one-time `core.hooksPath` setup. Proof: diff inspection at lines 7-11.
- C3, `.gitattributes`: added `.githooks/** text eol=lf` to keep the hook in LF format on Git for Windows. Proof: diff inspection and the hook ran from a temporary repository.
- C4, repository history: left old commits unchanged. Proof: `HEAD` stayed `471a77c90e41176902c49bbeb3ff9fbf22e893e9` and no history rewrite occurred.
- C5, repository gates: formatting, clippy, and the full default-toolchain test suite pass. Proof: commands ran during this audit.

The changed contract points are attribution filtering, message preservation and trailing cleanup, portable hook execution, clone setup documentation, LF checkout behavior, and the prohibition on rewriting old commits.

## Rejected points

None. The extra `.gitattributes` line is within scope because it supports the required Git for Windows behavior.

No contract point changed by the review decision. No other auditor report was available.
