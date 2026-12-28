# read4speed

[Čeština](README.cs.md) | [English](README.md) | **Polski** | [Slovenčina](README.sk.md)

Aplikacja terminalowa do treningu szybkiego czytania (Rust, ratatui). Inspirowana czechosłowackim kursem telewizyjnym *Kurs rychlého čtení* z lat 80.

## Co zawiera

- **4 wbudowane kursy** (domyślnie czeski, także `en`, `pl`, `sk`):
  - *Kurs szybkiego czytania* — 10 lekcji
  - *Szybkie czytanie 2026 — trening konkursowy* — 6 testów
  - *Star Trek — quiz wiedzy* — 6 lekcji
  - *Atari 8-bit — gry i wiedza* — 6 lekcji
- **Interaktywny trening**: pomiar czasu (słowa/min), wynik rozumienia, ćwiczenia, podsumowanie i prosty wykres.
- **Postęp** zapisany w `~/.read4speed/progress.json`; ustawienia w `~/.read4speed/config.json`.
- **Przełącznik języka** (`l`, `--lang cs|en|pl|sk`). Pliki kursów mają sufiks języka (`*.cs.json` itd.).
- **Przełącznik kolorów/motywu** (`t`/`F2`, `--theme default|retro|contrast`).
- **Instalacja/aktualizacja/usuwanie** z GitHuba, URL, archiwum zip/tar.gz lub ścieżki lokalnej.

## Uruchomienie

```bash
cargo build --release
./target/release/read4speed --lang pl
```

## Autor

- Bc. Michal Samek
- bc.michal.samek@gmail.com
