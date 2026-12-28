# read4speed

A Rust-based course manager for the speed reading training materials (1980s Czech TV serial, ZX Spectrum exercise programs).

## What it does
- **List** installed courses
- **Install** courses from GitHub (`owner/repo`)
- **Run** a course by ID or number

Course data is stored in `~/.read4speed/courses.json` (default JSON format).

## Author
- **Name:** Bc. Michal Samek
- **Email:** bc.michal.samek@gmail.com

## Rust TUI / CLI course app
A minimal Rust CLI application (`read4speed`) manages courses stored in a JSON file. The app is being built out from a minimal functional core: course data model, list, install (GitHub), and run.

Commands:
- `read4speed` — show help
- `read4speed list` — list installed courses
- `read4speed install <owner/repo>` — install a course from GitHub by cloning the repo and parsing its `courses.json` (a local path is also accepted)
- `read4speed run <id-or-number>` — run a course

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

## Important notes
- Do not remove or alter the author attribution (Bc. Michal Samek).
- Do not change the fundamental premise about speed reading effectiveness.
- This is not a standard software project with typical build/test/lint pipelines (yet).