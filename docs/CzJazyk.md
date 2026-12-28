# Čeština — databáze oprav

Toto je závazná databáze pro české texty v repozitáři (`README.md`, `AGENTS.md`,
`docs/*.md`). Před psaním čehokoliv českého ji načti; při kontrole ji používej
jako seznam zakázaných forem a pravidel.

## Opravy slov a tvarů

| Špatně | Správně | Poznámka |
| --- | --- | --- |
| kloní | naklonuje | `naklonuje repozitář` |
| slučí | sloučí | `sloučí kurzy do databáze` |
| slučit | sloučit | infinitiv stejného slovesa |
| ztrátil | ztratil | `aniž by ztratil smysl` |
| tvořívost | tvořivost | |
| pláno | plánuje se / plánováno | `plánována podpora`, `plánuje se rozšíření` |
| Rychloctení | Rychločtení | v nadpisech i v popiscích odkazů |
| Vyuka | Výuka | v nadpisech i v popiscích odkazů |
| „text" | „text“ | české uvozovky mají obě čárky nahoře |
| autori | autoři | |

## Styl a tón

- Věcně, stručně, bez kázání, bez pouček typu „nedělej toto" a bez patosu.
- Žádné vychvalování autora ani sebechvála v dokumentaci: žádné „35+ let",
  „několikanásobný nárůst", „nejlepší věc, jakou se kdy naučil", „RAM vs.
  procesor". Autor je zmíněn jen decentně v `README.md` (jméno, e-mail).
- Žádné vymýšlené souvislosti se ZX Spectrum ani odkazy na cizí 8bitové
  projekty.
- Anglické termíny ponechávej jen tam, kde jsou zavedené (`CLI`, `TUI`,
  `JSON`, `git`, `repo`); kde existuje běžné české slovo, použij ho
  (`deep reading` → `hluboké čtení`).
- Žádné překvapivé ani nepravdivé tvrzení o tom, co aplikace umí; popisuj
  jen implementované funkce.

## Pravidlo údržby

Každá nová chyba nalezená při kontrole se přidá do tabulky výše, opraví se
všude v repozitáři a znovu se ověří, že se už neobjevuje.
