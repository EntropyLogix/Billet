# Decision: B35, round 02

## Verdict

accepted

## Changes

### D1 (P2) Przyjąć działającą składnię uprawnień Codex CLI

- Change: punkt 5 kontraktu B35 został zaktualizowany do `codex --approve-for-me`, który wybiera sandbox `workspace-write` z automatycznym review. Implementacja przy wznawianiu używa konfiguracji Codex przez `-c`, zgodnie z interfejsem `codex exec resume`.
- Where: opis B35 w rejestrze, punkt 5.
- Done when: `codex exec --skip-git-repo-check -s workspace-write --approve-for-me ...` jest odrzucony przez Codex CLI 0.172.0 jako kombinacja wzajemnie wykluczająca, a `codex exec --skip-git-repo-check --approve-for-me ...` przechodzi walidację flag. Punkt 5 kontraktu opisuje działającą składnię.

### D2 (P2) Zachować odmowę zakończonych sesji

- Change: bez dalszych zmian. `session start` odrzuca istniejącą sesję o tym samym issue, roli, rundzie i numerze auditora także po jej zakończeniu.
- Where: `crew/bin/crew`, kontrola duplikatów w `session_start`.
- Done when: test `crew_sessions_run_the_agents` przechodzi, a mutant usuwający odmowę zakończonej sesji kończy się niepowodzeniem testu.

### D3 (P2) Zachować ochronę wiersza supervisora w `flow`

- Change: bez dalszych zmian. Test sprawdza pełny wiersz `blt-crew work ID` w person-facing loop.
- Where: `tests/cli.rs`, `crew_review_loop`.
- Done when: mutant usuwający wiersz z `crew/README.md` kończy się niepowodzeniem `crew_review_loop`.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Wszystkie punkty poprzedniej decyzji zostały wykonane. |

## Decided by the person

- Punkt 5 kontraktu. Osoba wybrała działającą składnię Codex CLI i upoważniła do aktualizacji kontraktu.

## Sources

- `blt show B35`
- `.blt/docs/1154ad/architecture.md`
- `.blt/docs/1154ad/review/round-01/decision.md`
- `.blt/docs/1154ad/review/round-02/handoff.md`
- `/config/workspace/Billet-b35/crew/bin/crew`
- `/config/workspace/Billet-b35/tests/cli.rs`
- `codex exec --help`
