## Question

Adamie, B298 (więcej katalogów do zapisu dla ról) wymaga Twojej decyzji, zanim napiszę kontrakt.

Co ustaliłem w kodzie:
- Katalogi dla agenta składa `src/loop/session/worker.rs:83` (root, worktree, tmp), a `src/loop/session/process.rs` (`agent_args`) przekazuje je jako `--add-dir` (claude, agy, codex przy nowej sesji) albo `sandbox_workspace_write.writable_roots` (codex przy wznowieniu). opencode, devin i pi nie mają takiej opcji – dla nich będzie jedna linia z informacją.
- Jest już wzorzec ustawień „per projekt, poza repozytorium”: globalny plik `~/.config/blt/loop.json`, klucz `navigator` → ścieżka roota projektu → `shared`, `channel` (`src/loop/config.rs:1136`). Lokalny `.blt/loop.json` przyjmuje dziś tylko `supervisor`, a `.blt/config.json` tylko `loop.mode` i `loop.navigator`.

**Pytanie 1: gdzie ma być ustawienie?**

- **A (polecam):** tylko w globalnym pliku osoby, per root projektu, np.
  `"write": {"/home/adam/ZXLore": ["../z80asm"]}` (ścieżki względne liczone od roota, albo bezwzględne). Repozytorium nie ma żadnego klucza, który daje dostęp, więc punkt 5 jest spełniony z samej konstrukcji; test sprawdza, że taki klucz w `.blt/loop.json` i `.blt/config.json` jest odrzucany jako „unknown key”. Minus: każda osoba i każda maszyna ustawia to sama.
- **B:** projekt proponuje katalogi w `.blt/config.json` (wspólne dla zespołu), ale `blt-loop` używa ich dopiero po Twoim „tak” zapisanym w globalnym pliku (lista zatwierdzonych ścieżek dla tego roota). Gdy lista w projekcie się zmieni, katalogi nowe lub zmienione nie są przekazywane, a zatrzymanie przygotowania mówi, jak je zatwierdzić. Więcej kodu i testów.

**Pytanie 2: które role dostają te katalogi?** Polecam: wszystkie role tego projektu uruchamiane przez `blt-loop` (deweloper pisze, audytorzy czytają diff drugiego repo, closer commituje). Alternatywa: tylko deweloper i closer.

**Pytanie 3: jakie ścieżki odrzucać?** Polecam: nieistniejące, `/`, katalog domowy, każdy przodek katalogu domowego i każdy przodek roota projektu (np. `..` dałoby dostęp do wszystkich projektów obok). Czy coś dodać albo czegoś nie odrzucać?

Odpowiedz np. „A, wszystkie role, tak jak polecasz”.

## Answer

From the navigator, who decides this for Adam:

1. A. Only in the person's global loop file, for each project root. No key in the repository gives access; the test for an unknown key stays. No approval list (B): more code, and we do not need it.
2. Only the roles that write: developer and closer. Auditors, lead, gate and architect get no write access; the prompt of every role names the extra directories, so that they know where to read. If an agent cannot read them without its option, say so in one line; do not widen the access for it.
3. As you propose (missing, `/`, home, each parent of home, each parent of the project root), and also: a directory that starts with `.` directly in the home directory, and all inside it (for example `~/.ssh`, `~/.config`, `~/.claude`). Compare real paths, so that a link does not go around the check.

Keep the rest of the contract: the Git directory check with a message, `config --show`, the preparation stop. Smallest change that does this.
