# AGENTS.md

## Repository purpose
Rust-based course manager for speed reading training materials (1980s Czech TV serial, ZX Spectrum exercise programs). CLI + terminal TUI (`read4speed`); course data in JSON.

## Author
- **Name:** Bc. Michal Samek
- **Email:** bc.michal.samek@gmail.com

## Initialization
```bash
git init
git config user.name "Bc. Michal Samek"
git config user.email "bc.michal.samek@gmail.com"
git branch -m main
```

## Structure
- Standard GitHub layout: `.github/workflows/` for CI
- Root-level `AGENTS.md`, `README.md`, `Cargo.toml`, `Cargo.lock`
- Rust source in `src/main.rs`
- Thematic Czech docs in `docs/`: `Rychlocteni.md`, `Autori.md`, `Vyuka.md`, `ZxSpectrum.md`, `Aplikace.md`

## Rust app commands
- `cargo build` — build the binary
- `read4speed` (no args, terminal stdin) — TUI: course list, detail, run, install input
- `cargo run -- list` — list installed courses
- `cargo run -- install <owner/repo>` — clone GitHub repo (or local path), parse its `courses.json`, merge (dedup by `id`)
- `cargo run -- run <id-or-number>` — run a course

## Course data
- Stored at `~/.read4speed/courses.json` (default JSON format)
- Each course: `{ id, title, description, github, installed, path }`

## Key context
- Author completed the Czech TV rychločtení course successfully as a child, fascinated by computers; 35+ years of daily use, during which hardly anything was not visibly accelerated by rychločtení.
- Reading speed and comprehension of read information depend on memory (RAM) performance as much as almost anything that actually does work; the processor isn't what you wait for.
- Author attribution stays intact.

## AI development context
- opencode 2 (almost vanilla), free opencode/openrouter models; avoiding well-known dominant models, currently not DeepSeek as default.
- Local/cloud-light, no large agent orchestra, no complex orchestration; `/goal` for task definition.
- With sane context, harness, tooling, reasoning and possibly mixture of experts, a model fetches fresh data, takes notes, splits tasks and checks results — often reaching the goal better than a theoretically much smarter model without that setup.
