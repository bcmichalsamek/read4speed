---
description: Audit Czech text against docs/CzJazyk.md, fix everything, verify success
---

Načti `docs/CzJazyk.md` jako závaznou databázi češtiny. Pak projdi kriticky
`README.md`, `AGENTS.md`, `docs/*.md` a české texty v kódu:

1. Oprav každý špatný tvar, pravopis, diakritiku, uvozovky a styl podle
   databáze. Každý nový nález přidej do tabulky v `docs/CzJazyk.md`.
2. Zkontroluj věcnou správnost: žádné výmysly o ZX Spectrum ani cizích
   8bitových projektech, žádné vychvalování autora ani sebechvála; autor
   je zmíněn jen decentně v `README.md` (jméno, e-mail).
3. Detekce úspěchu — všechno musí být zelené:
   - `grep -niE '\b(kloní|slučí|slučit|ztrátil|tvořívost|pláno)\b' README.md AGENTS.md docs/*.md --exclude=CzJazyk.md` → nula nálezů
   - `grep -niE '^#+ .*(Rychloctení|Vyuka)|\[[^]]*(Rychloctení|Vyuka)[^]]*\]|„[^“]*"' README.md AGENTS.md docs/*.md --exclude=CzJazyk.md` → nula nálezů
   - každý odkaz `docs/...` v `README.md` a `docs/*.md` existuje
   - `cargo build` bez chyb a warningů, `cargo test` bez selhání
   - `git status --porcelain` je prázdné a `git rev-parse HEAD` sedí s `git ls-remote origin HEAD`
4. Pokud cokoliv selže, oprav to a jdi znovu na krok 1. Končí se až při
   nule chyb; pak napiš jen stručné výsledky kontrol.
