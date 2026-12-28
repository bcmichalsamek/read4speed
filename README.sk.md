# read4speed

[Čeština](README.cs.md) | [English](README.md) | [Polski](README.pl.md) | **Slovenčina**

Terminálová aplikácia na tréning rýchleho čítania (Rust, ratatui). Inšpirovaná československým televíznym kurzom *Kurs rychlého čtení* z 80. rokov.

## Čo obsahuje

- **4 vstavané kurzy** (predvolená čeština, aj `en`, `pl`, `sk`):
  - *Kurz rýchleho čítania* — 10 lekcií (čítanie na čas, porozumenie, cvičenia)
  - *Rýchle čítanie 2026 — súťažný tréning* — 6 súťažných testov
  - *Star Trek — kvíz vedomostí* — 6 lekcií
  - *Atari 8-bit — hry a vedomosti* — 6 lekcií
- **Interaktívny tréning**: meranie času (slová/min), skóre porozumenia, cvičenia bloky/počítanie/výber, zhrnutie a jednoduchý graf.
- **Postup** sa ukladá do `~/.read4speed/progress.json`; nastavenia (jazyk/farby) do `~/.read4speed/config.json`.
- **Prepínač jazyka** v aplikácii (`l`) aj v CLI (`--lang cs|en|pl|sk`). Súbory kurzov majú príponu jazyka (`*.cs.json`, `*.en.json`, ...).
- **Prepínač farieb/vzhľadu** v aplikácii (`t` alebo `F2`) aj v CLI (`--theme default|retro|contrast`): predvolený, retro ČST 4:3, vysoký kontrast.
- **Inštalácia/aktualizácia/odinštalovanie** kurzov z GitHubu (`owner/repo`), URL, archívu zip/tar.gz alebo lokálnej cesty.

## Spustenie

```bash
cargo build --release
./target/release/read4speed
./target/release/read4speed --lang sk --theme retro
./target/release/read4speed list
./target/release/read4speed run 1
```

## Klávesy v TUI

- `j/k` alebo šípky: pohyb
- `Enter`: výber / pokračovanie
- `r`: spustiť tréning
- `i`: nainštalovať zdroj
- `u`: aktualizovať kurz
- `d`: odinštalovať kurz (vstavané zostanú)
- `l`: prepnúť jazyk (cs/en/pl/sk)
- `t` / `F2`: prepnúť farby/vzhľad
- `q`: koniec

## Formát kurzu

Kurzy sú JSON (pole alebo jeden objekt). Vstavané kurzy používajú súbory s príponou jazyka (`name.cs.json`). Postup sa ukladá osobitne.

## Experimentálne médiá

- Obrázkové úlohy vedia ASCII náhľad (`chafa`/`jp2a`/`img2txt`, záloha: Python PIL).
- K úlohám možno pripojiť terminálové záznamy (`.cast`, asciinema).
- Ukážkové médiá Star Trek sú v `media/star-trek-vedomosti/` (pozri atribúciu).

## Dokumentácia (po česky)

- [Jak vypadal původní seriál a materiály (howitlooked)](docs/howitlooked.md)
- [Rychločtení — seriál, kurz a metoda](docs/Rychlocteni.md)
- [Výuka — metody rychločtení](docs/Vyuka.md)
- [Aplikace — plánování Rust terminálového TUI](docs/Aplikace.md)

## Autor

- Bc. Michal Samek
- bc.michal.samek@gmail.com
