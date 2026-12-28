# read4speed

**Čeština** | [English](README.md) | [Polski](README.pl.md) | [Slovenčina](README.sk.md)

Terminálová aplikace pro trénink rychločtení (Rust, ratatui). Navazuje na československý televizní kurz *Kurs rychlého čtení* z 80. let.

## Co obsahuje

- **4 vestavěné kurzy** (výchozí čeština, také `en`, `pl`, `sk`):
  - *Kurs rychlého čtení* — 10 lekcí (čtení na čas, porozumění, cvičení)
  - *Rychločtení 2026 — soutěžní trénink* — 6 soutěžních testů
  - *Star Trek — test znalostí* — 6 lekcí
  - *Atari 8-bit — hry a znalosti* — 6 lekcí
- **Interaktivní trénink**: měření rychlosti (slova/min), skóre porozumění, cvičení bloky/počítání/volba, shrnutí a jednoduchý graf.
- **Postup** se ukládá do `~/.read4speed/progress.json`; nastavení (jazyk/barvy) do `~/.read4speed/config.json`.
- **Přepínač jazyka** v aplikaci (`l`) i v CLI (`--lang cs|en|pl|sk`). Soubory kurzů mají příponu jazyka (`*.cs.json`, `*.en.json`, ...).
- **Přepínač barev/vzhledu** v aplikaci (`t` nebo `F2`) i v CLI (`--theme default|retro|contrast`): výchozí, retro ČST 4:3, vysoký kontrast.
- **Instalace/aktualizace/odinstalace** kurzů z GitHubu (`owner/repo`), URL, archivu zip/tar.gz nebo lokální cesty.

## Spuštění

```bash
cargo build --release
./target/release/read4speed
./target/release/read4speed --lang cs --theme retro
./target/release/read4speed list
./target/release/read4speed run 1
```

## Klávesy v TUI

- `j/k` nebo šipky: pohyb
- `Enter`: výběr / pokračování
- `r`: spustit trénink
- `i`: instalovat zdroj
- `u`: obnovit kurz
- `d`: odinstalovat kurz (vestavěné zůstávají)
- `l`: přepnout jazyk (cs/en/pl/sk)
- `t` / `F2`: přepnout barvy/vzhled
- `q`: konec

## Formát kurzu

Kurzy jsou JSON (pole nebo jeden objekt). Vestavěné kurzy používají soubory s příponou jazyka (`name.cs.json`). Postup se ukládá zvlášť.

## Experimentální média

- Obrázkové úlohy umí ASCII náhled (`chafa`/`jp2a`/`img2txt`, záloha: Python PIL).
- K úlohám lze připojit terminálové záznamy (`.cast`, asciinema).
- Ukázková média Star Trek jsou v `media/star-trek-vedomosti/` (viz atribuce).

## Dokumentace

- [Jak vypadal původní seriál a materiály (howitlooked)](docs/howitlooked.md)
- [Rychločtení — seriál, kurz a metoda](docs/Rychlocteni.md)
- [Výuka — metody rychločtení](docs/Vyuka.md)
- [Aplikace — plánování Rust terminálového TUI](docs/Aplikace.md)

## Autor

- Bc. Michal Samek
- bc.michal.samek@gmail.com
