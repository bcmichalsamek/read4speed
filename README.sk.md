# read4speed

[Čeština](README.cs.md) | [English](README.md) | [Polski](README.pl.md) | **Slovenčina**

Terminálová aplikácia na tréning rýchleho čítania (Rust, ratatui). Inšpirovaná československým televíznym kurzom *Kurs rychlého čtení* z 80. rokov.

## Čo obsahuje

- **4 vstavané kurzy** (predvolená čeština, aj `en`, `pl`, `sk`):
  - *Kurz rýchleho čítania* — 10 lekcií
  - *Rýchle čítanie 2026 — súťažný tréning* — 6 testov
  - *Star Trek — kvíz vedomostí* — 6 lekcií
  - *Atari 8-bit — hry a vedomosti* — 6 lekcií
- **Interaktívny tréning**: meranie času (slová/min), skóre porozumenia, cvičenia, zhrnutie a jednoduchý graf.
- **Postup** sa ukladá do `~/.read4speed/progress.json`; nastavenia do `~/.read4speed/config.json`.
- **Prepínač jazyka** (`l`, `--lang cs|en|pl|sk`). Súbory kurzov majú príponu jazyka (`*.cs.json` atď.).
- **Prepínač farieb/vzhľadu** (`t`/`F2`, `--theme default|retro|contrast`).
- **Inštalácia/aktualizácia/odinštalovanie** z GitHubu, URL, archívu zip/tar.gz alebo lokálnej cesty.

## Spustenie

```bash
cargo build --release
./target/release/read4speed --lang sk
```

## Autor

- Bc. Michal Samek
- bc.michal.samek@gmail.com
