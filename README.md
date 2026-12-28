# read4speed

[Čeština](README.cs.md) | **English** | [Polski](README.pl.md) | [Slovenčina](README.sk.md)

Terminal app for speed-reading training (Rust, ratatui). Inspired by the 1980s Czechoslovak TV course *Kurs rychlého čtení*.

## What it includes

- **4 built-in courses** (Czech default, also `en`, `pl`, `sk`):
  - *Kurs rychlého čtení* — 10 lessons (timed reading, comprehension, exercises)
  - *Speed Reading 2026 — Competition Drill* — 6 competitive tests
  - *Star Trek — Knowledge Quiz* — 6 lessons
  - *Atari 8-bit — Games and Knowledge* — 6 lessons
- **Interactive training**: timed reading (WPM), comprehension score, blocks/count/choice exercises, session summary and bar graph.
- **Progress** saved to `~/.read4speed/progress.json`; config (language/theme) to `~/.read4speed/config.json`.
- **Language switch** in app (`l`) and CLI (`--lang cs|en|pl|sk`). Course files are suffixed by language code (`*.cs.json`, `*.en.json`, ...).
- **Theme/colors switch** in app (`t` or `F2`) and CLI (`--theme default|retro|contrast`): default, retro ČST 4:3, high contrast.
- **Install/update/uninstall** courses from GitHub (`owner/repo`), URL, zip/tar.gz archive, or local path.

## Run

```bash
cargo build --release
./target/release/read4speed
./target/release/read4speed --lang en --theme retro
./target/release/read4speed list
./target/release/read4speed run 1
```

## TUI keys

- `j/k` or arrows: move
- `Enter`: select / continue
- `r`: run training
- `i`: install source
- `u`: update course
- `d`: uninstall course (built-ins stay)
- `l`: language switch (cs/en/pl/sk)
- `t` / `F2`: theme/colors switch
- `q`: quit

## Experimental media

- Image exercises can include ASCII preview (`chafa`/`jp2a`/`img2txt`, fallback: Python PIL).  
- Terminal cast files (`.cast`, asciinema) can be attached to exercises.  
- Sample Star Trek media is in `media/star-trek-vedomosti/` (see attribution).

## Course format

Courses are JSON (array or single object). Built-in courses use language-suffixed files (`name.cs.json`). Progress is stored separately.

## Docs (Czech)

- [Jak vypadal původní seriál a materiály (howitlooked)](docs/howitlooked.md)
- [Rychločtení — seriál, kurz a metoda](docs/Rychlocteni.md)
- [Výuka — metody rychločtení](docs/Vyuka.md)
- [Aplikace — plánování Rust terminálového TUI](docs/Aplikace.md)

## Author

- Bc. Michal Samek
- bc.michal.samek@gmail.com
