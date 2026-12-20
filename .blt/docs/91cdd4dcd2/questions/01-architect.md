## Question

Trzy rzeczy w opisie B226 można zrozumieć na dwa sposoby. Reszta projektu jest w `.blt/docs/91cdd4dcd2/architecture.md`. Wystarczy odpowiedź typu `1A, 2A, 3A`.

**1. Co znaczy lista w `--role audit=codex,sonnet`?**
Opis mówi, że lista to kolejność przy limicie. Ale `audit` to dodatkowi audytorzy, a profil może ich mieć kilku.
- **A (radzę):** jeden dodatkowy audytor: codex, a po limicie sonnet. Zastępuje wszystkich dodatkowych audytorów z profilu. Lista znaczy wtedy to samo w każdej roli. Gdy potrzeba dwóch audytorów naraz, używa się profilu.
- **B:** dwóch dodatkowych audytorów naraz: codex i sonnet. Wtedy dla `audit` nie da się podać zastępcy na wypadek limitu.

**2. Co się dzieje z wcześniejszym wyborem, gdy zmieniasz issue, które już jest w przebiegu?**
Przykład: najpierw `cruise B1 --role dev=agy`, później `cruise B1 --role lead=sonnet`.
- **A (radzę):** zmienia się tylko podana rola, więc `dev=agy` zostaje. `--profile NAZWA` zaczyna od nowa: ten profil i tylko role z tej samej komendy. Powrót do ustawień domyślnych to `--profile` z nazwą profilu domyślnego.
- **B:** każda komenda podaje cały wybór, więc `dev` wraca do agenta z profilu.

**3. Jakie nazwy agentów są dozwolone?**
Opis mówi „jak nazwy profili", ale dla nazw profili nie ma w kodzie żadnej reguły (sprawdziłem: profil `a,b c` przechodzi). W `--role` przecinek rozdziela nazwy, a `none` wyłącza bramkę.
- **A (radzę):** nazwa agenta nie może być pusta, nie może mieć przecinka, `=`, białych znaków ani znaków sterujących i nie może brzmieć `none`. Nazwy profili zostają bez reguły, żeby stare pliki działały.
- **B:** ostrzej: tylko małe litery, cyfry i `-`, do 40 znaków, jak nazwy rozdziałów notatek.

## Answer

1A, 2A, 3A.
