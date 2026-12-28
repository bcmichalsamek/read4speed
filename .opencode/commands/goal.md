---
description: Audit češtiny podle docs/CzJazyk.md, oprava a ověření nuly chyb
---

Načti `docs/CzJazyk.md` jako závaznou databázi češtiny. Pak projdi kriticky
`README.md`, `AGENTS.md`, `docs/*.md` a české texty v kódu:

1. Oprav každý špatný tvar, pravopis, diakritiku, uvozovky a styl podle
   databáze. Každý nový nález přidej do tabulky v `docs/CzJazyk.md`.
2. Zkontroluj věcnou správnost: žádné výmysly o ZX Spectrum ani cizích
   8bitových projektech, žádné vychvalování autora ani sebechvála; autor
   je zmíněn jen decentně v `README.md` (jméno, e-mail).
3. Detekce úspěchu — všechno musí být zelené:
   - `grep -niE '\b(klon[í]|slu[č]í|slu[č]it|ztr[á]til|tvo[ř]ívost|plá[n]o|aut[o]ri|Term[i]ny|ded[up]|Stor[age]|Roadm[ap]|terminál[n]ího)\b' README.md AGENTS.md docs/*.md` → nula nálezů
   - `grep -niE '^#+ .*(Rychloc[t]ení|Vy[u]ka)|\[[^]]*(Rychloc[t]ení|Vy[u]ka)[^]]*\]|„[^“]*"' README.md AGENTS.md docs/*.md` → nula nálezů
   - každý odkaz `docs/...` v `README.md` a `docs/*.md` existuje
   - `cargo build` bez chyb a warningů, `cargo test` bez selhání
   - `git status --porcelain` je prázdné a `git rev-parse HEAD` sedí s `git ls-remote origin HEAD`
4. Pokud cokoliv selže, oprav to a jdi znovu na krok 1. Končí se až při
   nule chyb; pak napiš jen stručné výsledky kontrol.
