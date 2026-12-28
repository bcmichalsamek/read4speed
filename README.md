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

## Odkazy

- [Jak vypadal původní seriál a materiály (howitlooked)](docs/howitlooked.md)
- [Rychločtení — seriál, kurz a metoda](docs/Rychlocteni.md)
- [Výuka — metody rychločtení](docs/Vyuka.md)
- [Aplikace — plánování Rust terminálního TUI](docs/Aplikace.md)

## Rust app commands
- `cargo build` — build the binary
- `cargo run -- list` — list installed courses
- `cargo run -- install <owner/repo>` — install a course from GitHub by cloning the repo and parsing its `courses.json` (a local path is also accepted)
- `cargo run -- run <id-or-number>` — run a course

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
  "github": "owner/repo",
  "installed": true,
  "path": null
}
```
