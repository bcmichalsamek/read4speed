# read4speed

Rust-based course manager for the speed reading training materials (1980s Czech TV serial *Kurs rychločtení*).

## What it does

- **List** installed courses, including the built-in course **Kurs rychlého čtení** (10 Czech lessons).
- **Install** from GitHub (`owner/repo`), a URL, a local archive (zip, tar, tar.gz), or a local path; finds `courses.json` and merges the courses (deduplicated by `id`).
- **Run** a course by ID or number; the TUI offers interactive training (timed reading with WPM, comprehension questions, block and count exercises). Progress is saved in `~/.read4speed/progress.json`.
- **Update** installed courses from their source; **uninstall** removes an installed course (the built-in course stays).
- Terminal **TUI** mode (list → select → detail → install input) when run on a terminal.
- Optional retro view: `--retro` or `F2` toggles a 4:3-style frame with ČST colors; the default view stays clean.

Course data is stored in `~/.read4speed/courses.json` (default JSON format). The built-in course is embedded in the binary.

## Author
- **Name:** Bc. Michal Samek
- **Email:** bc.michal.samek@gmail.com

## Odkazy

- [Jak vypadal původní seriál a materiály (howitlooked)](docs/howitlooked.md)
- [Rychločtení — seriál, kurz a metoda](docs/Rychlocteni.md)
- [Výuka — metody rychločtení](docs/Vyuka.md)
- [Aplikace — plánování Rust terminálového TUI](docs/Aplikace.md)

## Rust app commands
- `cargo build` — build the binary
- `cargo run -- list` — list installed courses
- `cargo run -- install <source>` — install a course from GitHub, URL, archive or local path
- `cargo run -- update [id-or-number]` — refresh installed courses from their source
- `cargo run -- uninstall <id-or-number>` — remove an installed course
- `cargo run -- run <id-or-number>` — run a course
- `cargo run -- --retro` — start the TUI with the retro view

## Builds
- `./scripts/build.sh setup` — install Rust targets and check linkers
- `./scripts/build.sh local [all|win64|linux-amd64|rpi64]` — build and package into `dist/`
- `./scripts/build.sh gh [all|win64|linux-amd64|rpi64]` — trigger the GitHub Actions release workflow
- `.github/workflows/release.yml` builds artifacts for `win64`, `linux-amd64` and `rpi64` (64-bit Raspberry Pi OS)

## Data format (courses.json)
Each course is a JSON object:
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
Each lesson can contain a reading (`text` and `questions`) and exercises. See `docs/Aplikace.md` for the full format.
