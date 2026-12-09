# Contract audit: B129

## Verdict

no findings

## Findings

None. CA1 of the last audit is fixed.

## Checked

- CA1: G4 in `architecture.md` (lines 155-175) and Done when 2 of the contract now say: only commit ids get named tokens, from the names and refs of every repository of the case (sync, contribute, receive); blob and tree ids (`fingerprint` `diff` and `untracked`, closer `Change` and `Change tree`) stay as printed, because the recipe fixes their content.
- "Decided by the person" (Q1-Q3, QA, QB): the change touches none of them.
- "No new behavior": the change only says which ids the test normalizer changes; it keeps the 1.5.0 output as the reference and adds no behavior.
- No other text changed; `rg -i "object id"` finds no old wording left in the architecture or the contract.

## Sources

- `blt show B129`; `.blt/docs/50887669ec/architecture.md` G4; `git diff .blt/open/50887669ec.md`.

## Not verified

- No probes run; text only. Whether `Change tree` ids are equal in two runs of one recipe (from the last audit) stays for the developer.
