# read4speed

Rust-based course manager for the speed reading training materials (1980s Czech TV serial *Kurs rychločtení*).

## What it does

- **List** installed courses
- **Install** courses from GitHub (`owner/repo`) — clones the repo, finds `courses.json`, and merges the courses (deduplicated by `id`)
- **Run** a course by ID or number
- Terminal **TUI** mode (list → select → detail → install input) when run on a terminal

Course data is stored in `~/.read4speed/courses.json` (default JSON format).

## Author
- **Name:** Bc. Michal Samek
- **Email:** bc.michal.samek@gmail.com

## Docs (Czech)
- [Rychločtení — seriál, kurz a metoda](docs/Rychlocteni.md)
- [Výuka — metody rychločtení](docs/Vyuka.md)
- [Aplikace — plánování Rust terminálního TUI](docs/Aplikace.md)
- [Čeština — databáze oprav](docs/CzJazyk.md)

## Rust app commands
- `cargo build` — build the binary
- `cargo run -- list` — list installed courses
- `cargo run -- install <owner/repo>` — install a course from GitHub by cloning the repo and parsing its `courses.json` (a local path is also accepted)
- `cargo run -- run <id-or-number>` — run a course

## Data format (courses.json)
Each course is a JSON object:
```json
{
  "id": "example-course",
  "title": "Example Course",
  "description": "First exercise description",
  "github": "owner/repo",
  "installed": true,
  "path": null
}
```
