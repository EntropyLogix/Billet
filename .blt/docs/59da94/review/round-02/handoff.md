# Handoff: B20, round 02

## Summary

Wdrożone D1–D3 z decyzji rundy 01. Odmowa `revise` podpowiada teraz tylko komendy, które działają dla wymienionych statusów, a test wykonuje te komendy. Zasada o podzadaniach w tekście `blt start` jest chroniona testem. Krok 5 w roli designera jest poprawnie zawinięty.

## Changes

- D1: `src/commands.rs:2428`–`2434` — podpowiedź w odmowie `revise` składa się z części zależnych od statusów na liście: dla `claimed` „unclaim or close the claimed ones”, dla `review` „close the ones in review, or rework and then unclaim them”. `SPEC.md:132` opisuje to samo. Test sprawdza dokładny komunikat dla obu statusów naraz, dla samego `review` i dla samego `claimed`, a pomiędzy odmowami wykonuje podpowiedziane komendy: `unclaim` na `claimed`, potem `rework` i `unclaim` na podzadaniu z `review`.
- D2: `tests/cli.rs:1626`–`1628` — trzy nowe frazy w uporządkowanej liście `start_covers_workflow_rules_in_order`: `blt add TITLE --parent ID --body TEXT`, „divides the issue's scope and inherits its approval”, „new scope is a separate proposal without `--parent`”. Tekst w `src/instructions.rs` bez zmian.
- D3: `crew/roles/designer.md`, krok 5 zawinięty do pełnej szerokości; treść bez zmian.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: odmowa przy `claimed` i `review` naraz | `subtasks_inherit_their_parents_approval`, tests/cli.rs:581 |
| D1: po `unclaim` na `claimed` odmowa wymienia tylko `review` z podpowiedzią dla `review` | tests/cli.rs:595 (poprzedzone `unclaim` podzadania `claimed`, które przechodzi) |
| D1: podpowiedź dla `review` działa | tests/cli.rs:599 `rework` przechodzi; potem tests/cli.rs:604 odmowa z samym `claimed`, a następnie `unclaim` przechodzi |
| D1: podpowiedź zależy od statusów | mutanty w kopii repo: „podpowiedź dla `review` zawsze” → zabity przez `subtasks_inherit_their_parents_approval`; „podpowiedź dla `claimed` zawsze” → zabity przez ten sam test |
| D1: opis w SPEC zgodny z komunikatem | `SPEC.md:132`–`135` |
| D2: zasada w tekście `blt start` chroniona | `start_covers_workflow_rules_in_order`, tests/cli.rs:1626–1628; mutant usuwający fragment „, which divides the issue's scope and inherits its approval, so new scope is a separate proposal without `--parent`” z `src/instructions.rs` → zabity przez `start_covers_workflow_rules_in_order` |
| D3: zawijanie | `sed -n 30,34p crew/roles/designer.md` — akapit zawinięty jak sąsiednie; `git diff` dla pliku zmienia względem rundy 01 tylko układ linii kroku 5 |

## Checks run

- `cargo test` → 11 + 43 testy, wszystkie przechodzą (w worktree oraz jako punkt odniesienia w kopii do mutantów).
- `cargo fmt --all -- --check` → czysto.
- `cargo clippy --locked --all-targets -- -D warnings` → bez ostrzeżeń.

## Disputed

Brak.

## Unrelated problems recorded

Brak nowych (B21 zgłoszone w rundzie 01).

Fingerprint: HEAD 8da731737ad7eef303ac0363d04019b4e67b7dcb diff 7d4e08a0ef87 untracked 3896ead207a5
