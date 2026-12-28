# Čeština — databáze oprav

Toto je závazná databáze pro české texty v repozitáři (`README.md`, `AGENTS.md`,
`docs/*.md`). Před psaním čehokoliv českého ji načti; při kontrole ji používej
jako seznam zakázaných forem a pravidel.

Toto je interní soubor pro agenty (odkazuje se na něj `AGENTS.md`);
nepřidávat do `README.md` ani do veřejných odkazů v `docs/*.md`.

Zakázané tvary jsou zapsané v hranatých závorkách (regex), aby se v repozitáři
nevyskytovaly ani jako příklady.

## Opravy slov a tvarů

| Zakázaný tvar | Správně | Poznámka |
| --- | --- | --- |
| `klon[í]` | naklonuje | `naklonuje repozitář` |
| `slu[č]í` | sloučí | `sloučí kurzy do databáze` |
| `slu[č]it` | sloučit | infinitiv stejného slovesa |
| `ztr[á]til` | ztratil | `aniž by ztratil smysl` |
| `tvo[ř]ívost` | tvořivost | |
| `plá[n]o` | plánuje se / plánováno | `plánována podpora`, `plánuje se rozšíření` |
| `Rychloc[t]ení` | Rychločtení | v nadpisech i v popiscích odkazů |
| `Vy[u]ka` | Výuka | v nadpisech i v popiscích odkazů |
| `aut[o]ri` | autoři | |
| `Term[i]ny` | Pojmy | při výčtu definic |
| `ded[up]` | bez duplicit | |
| `Stor[age]` | Ukládání | název sekce v českém textu |
| `Roadm[ap]` | Další postup | název sekce v českém textu |
| `termináln[í]ho` | terminálového | `terminálového TUI` |
| otevřená „ + rovná uvozovka | `„text“` | české uvozovky mají obě čárky nahoře |

## Styl a tón

- Věcně, stručně, bez kázání, bez pouček typu „nedělej toto“ a bez patosu.
- Žádné vychvalování autora ani sebechvála v dokumentaci: žádné „35+ let“,
  „několikanásobný nárůst“, „nejlepší věc, jakou se kdy naučil“, „RAM vs.
  procesor“. Autor je zmíněn jen decentně v `README.md` (jméno, e-mail).
- Žádné vymýšlené souvislosti se ZX Spectrum ani odkazy na cizí 8bitové
  projekty.
- Anglické termíny ponechávej jen tam, kde jsou zavedené (`CLI`, `TUI`,
  `JSON`, `git`, `repo`); kde existuje běžné české slovo, použij ho
  (`deep reading` → `hluboké čtení`).
- Žádné překvapivé ani nepravdivé tvrzení o tom, co aplikace umí; popisuj
  jen implementované funkce.

## Pravidlo údržby

Každá nová chyba nalezená při kontrole se přidá do tabulky výše (maskovaně),
opraví se všude v repozitáři a znovu se ověří, že se už neobjevuje.
