# Aplikace — plánování Rust terminálového TUI

## Souhrn

**read4speed** je Rust program s minimálním prostředím: standardní
knihovna + `serde`/`serde_json` pro JSON databázi, `ratatui`/`crossterm`
pro terminální rozhraní a `zip`/`tar`/`flate2` pro čtení archivů. Obsahuje
funkční CLI, terminální TUI a vestavěný kurz.

## Funkce (implementované)

- `read4speed list` — vypíše nainstalované kurzy, včetně vestavěného
  kurzu **Kurs rychlého čtení**.
- `read4speed install <source>` — nainstaluje kurz z GitHubu
  (`owner/repo`), z URL, z lokálního archivu (zip, tar, tar.gz) nebo z
  lokální cesty. Najde v zdroji `courses.json`, načte kurzy a sloučí je
  do lokální databáze (bez duplicit podle `id`).
- `read4speed update [id-or-number]` — obnoví nainstalované kurzy ze
  zdrojů uložených v poli `path` nebo `github`.
- `read4speed uninstall <id-or-number>` — odstraní z nainstalovaného
  kurzu (vestavěný kurz zůstává dostupný).
- `read4speed run <id-or-number>` — spustí kurz podle ID nebo čísla.
  V terminálu spustí interaktivní trénink, jinak vypíše přehled.
- `read4speed` / `help` — zobrazí pomoc.
- `--lang cs|en|pl|sk` — jazyk rozhraní.
- `--theme default|retro|contrast` — vzhled/barevný režim (v TUI `t` nebo `F2`).

## Funkce TUI (implementované)

Spustit bez argumentů v terminálu (`read4speed`; detekce
`stdin.is_terminal()`):

- Seznam kurzů (vybraný kurz zvýrazněn `>`).
- `j` / `k` (nebo šipky) — posun výběru, `Enter` — detail kurzu.
- V detailu: `r` — spustit trénink kurzu, `u` — obnovit kurz ze zdroje,
  `d` — začít odinstalovat (potvrzení `y`), `Esc`/`Enter` — zpět na seznam.
- `i` — instalace kurzů přímo z TUI (textový vstup pro zdroj).
- Přehrání tréninku: seznam lekcí, čtení s měřením času, otázky,
  cvičení, shrnutí a uložení do `~/.read4speed/progress.json`.
- `F2` — přepnout mezi čistým a retro vzhledem.

Použito: `ratatui::try_init()` / `restore()`, vykreslení přes `Paragraph`.

## Trénink (implementovaný)

Trénink kurzů s lekcemi a cvičeními funguje takto:

1. Vybere se lekce z seznamu; lekce s postupem označen `[x]`.
2. Čtení: text lekce se zobrazí a Enter zapne měření času; druhý
   Enter zastaví čas a přejde na otázky. Rychlost čtení je počet
   slov dělený časem.
3. Otázky: vybírá se odpověď (číslem nebo `j`/`k`), po potvrzení se
   zobrazí správná odpověď a vysvětlení. Skóre je procento správných
   odpověďí.
4. Cvičení: typy jsou `practice` (ukázka a pokračování Enterem),
   `blocks` (slova jsou zobrazována po jednom v pevném rytmu) a
   `count`/`choice` (otázka s odpovědí nebo možností).
5. Shrnutí ukazuje rychlost, skóre, výsledek cvičení a stav postupu.
   Zbývá se vycítit do `~/.read4speed/progress.json`.

Postup ukládá pokusy, nejlepší rychlost a nejlepší skóre na úrovni
kurzu i lekce.

## Datový model (courses.json)

Každý kurz je JSON objekt:

```json
{
  "id": "example-course",
  "title": "Example Course",
  "description": "First exercise description",
  "language": "cs",
  "github": "owner/repo",
  "installed": true,
  "path": null,
  "lessons": []
}
```

Pole `language`, `github`, `installed`, `path` a `lessons` mají výchozí
hodnoty, takže starší soubory se stále načtou. Výběr zdroje pro
aktualizaci pochází z polí `path` nebo `github`.

Každá lekce má `id`, `title`, `summary`, volitelný `reading` (s `text`
a `questions`) a `exercises`. Otázka má `prompt`, `options`, `answer`
(index správné možnosti) a volitelně `explanation`.

## Instalace kurzů z různých zdrojů

- Lokální cesta (soubor `courses.json` ve složce) se načte přímo.
- Lokální soubor `courses.json`, `.zip`, `.tar` nebo `.tar.gz` se
  přečte přímo nebo z archivu do dočasného adresáře.
- URL se stáhne do dočasného souboru a zpracuje podle obsahu.
- `owner/repo` se klonuje přes `git`; zdroj uloží cestu nebo URL v
  poli `path`, takže pozdější aktualizace funguje i bez opětovného
  zadávání zdroje.

## Retro vzhled

Režim s původním vzhledem vykresluje obsah do obdélníku s poměrem 4:3
a upřednostňuje československé televize barvy: tmavě modré pozadí,
světlý text a červený rámec. Výchozí vzhled zůstává čistý.

## Sestavení a vydání

- `scripts/build.sh` podporuje režimy `setup`, `local` a `gh`.
- `./scripts/build.sh local all` sestaví a zabalí `win64` (`.zip`),
  `linux-amd64` a `rpi64` (`.tar.gz`) do `dist/`.
- `.github/workflows/release.yml` sestaví stejné tři cíle v GitHub
  Actions; při tagu `v*` navíc vytvoří GitHub Release s balíčky.

## Odkazy

- [Rychločtení](Rychlocteni.md)
- [Výuka](Vyuka.md)
- [Jak vypadal původní seriál a materiály](howitlooked.md)
