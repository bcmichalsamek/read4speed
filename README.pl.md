# read4speed

[Čeština](README.cs.md) | [English](README.md) | **Polski** | [Slovenčina](README.sk.md)

Aplikacja terminalowa do treningu szybkiego czytania (Rust, ratatui). Inspirowana czechosłowackim kursem telewizyjnym *Kurs rychlého čtení* z lat 80.

## Co zawiera

- **4 wbudowane kursy** (domyślnie czeski, także `en`, `pl`, `sk`):
  - *Kurs szybkiego czytania* — 10 lekcji (czytanie na czas, rozumienie, ćwiczenia)
  - *Szybkie czytanie 2026 — trening konkursowy* — 6 testów konkursowych
  - *Star Trek — quiz wiedzy* — 6 lekcji
  - *Atari 8-bit — gry i wiedza* — 6 lekcji
- **Interaktywny trening**: pomiar czasu (słowa/min), wynik rozumienia, ćwiczenia bloki/liczenie/wybór, podsumowanie i prosty wykres.
- **Postęp** zapisany w `~/.read4speed/progress.json`; ustawienia (język/kolory) w `~/.read4speed/config.json`.
- **Przełącznik języka** w aplikacji (`l`) i w CLI (`--lang cs|en|pl|sk`). Pliki kursów mają sufiks języka (`*.cs.json`, `*.en.json`, ...).
- **Przełącznik kolorów/motywu** w aplikacji (`t` lub `F2`) i w CLI (`--theme default|retro|contrast`): domyślny, retro ČST 4:3, wysoki kontrast.
- **Instalacja/aktualizacja/usuwanie** kursów z GitHuba (`owner/repo`), URL, archiwum zip/tar.gz lub ścieżki lokalnej.

## Uruchomienie

```bash
cargo build --release
./target/release/read4speed
./target/release/read4speed --lang pl --theme retro
./target/release/read4speed list
./target/release/read4speed run 1
```

## Klawisze w TUI

- `j/k` lub strzałki: ruch
- `Enter`: wybór / dalej
- `r`: uruchom trening
- `i`: zainstaluj źródło
- `u`: zaktualizuj kurs
- `d`: odinstaluj kurs (wbudowane zostają)
- `l`: przełącz język (cs/en/pl/sk)
- `t` / `F2`: przełącz kolory/motyw
- `q`: wyjście

## Format kursu

Kursy są w JSON (tablica albo pojedynczy obiekt). Wbudowane kursy używają plików z sufiksem języka (`name.cs.json`). Postęp jest zapisywany osobno.

## Eksperymentalne media

- Zadania obrazkowe mogą mieć podgląd ASCII (`chafa`/`jp2a`/`img2txt`, fallback: Python PIL).
- Do zadań można dołączyć nagrania terminala (`.cast`, asciinema).
- Przykładowe media Star Trek są w `media/star-trek-vedomosti/` (zob. atrybucja).

## Dokumentacja (czeska)

- [Jak vypadal původní seriál a materiály (howitlooked)](docs/howitlooked.md)
- [Rychločtení — seriál, kurz a metoda](docs/Rychlocteni.md)
- [Výuka — metody rychločtení](docs/Vyuka.md)
- [Aplikace — plánování Rust terminálového TUI](docs/Aplikace.md)

## Autor

- Bc. Michal Samek
- bc.michal.samek@gmail.com
