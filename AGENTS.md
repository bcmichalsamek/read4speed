# AGENTS.md

## Repository purpose
Rust-based course manager for speed reading training materials (1980s Czech TV serial *Kurs rychločtení*). CLI + terminal TUI (`read4speed`); course data in JSON.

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
- Rust source in `src/` (`main.rs`, `model.rs`, data module, `training.rs`, `i18n.rs`), built-in courses in `builtin/*.cs.json|en.json|pl.json|sk.json`, build helper `scripts/build.sh`
- `.github/workflows/ci.yml` (build/test), `.github/workflows/release.yml` (win64, linux-amd64, rpi64)
- Thematic Czech docs in `docs/`: `Rychlocteni.md`, `Vyuka.md`, `Aplikace.md`, `CzJazyk.md`, `howitlooked.md`
- Before writing Czech text, load `docs/CzJazyk.md` as the language database; `/goal` runs the language audit until zero violations.

## Rust app commands
- `cargo build` — build the binary
- `read4speed` (no args, terminal stdin) — TUI: course list, detail, training, install, lang/theme switch
- `cargo run -- list` — list installed courses
- `cargo run -- install <source>` — install from GitHub (`owner/repo`), URL, archive or local path; parse its `courses.json`, merge (dedup by `id`)
- `cargo run -- update [id-or-number]` — refresh installed courses from their stored source
- `cargo run -- uninstall <id-or-number>` — remove an installed course (the built-in course stays)
- `cargo run -- run <id-or-number>` — run a course

## Course data
- Stored at `~/.read4speed/courses.json` (default JSON format)
- Each course: `{ id, title, description, language, github, installed, path, lessons }`; progress in `~/.read4speed/progress.json`, config in `~/.read4speed/config.json`

## AI development context
- opencode 2 (almost vanilla), free opencode/openrouter models; avoiding well-known dominant models, currently not DeepSeek as default.
- Local/cloud-light, no large agent orchestra, no complex orchestration; `/goal` for task definition.
- With sane context, harness, tooling, reasoning and possibly mixture of experts, a model fetches fresh data, takes notes, splits tasks and checks results — often reaching the goal better than a theoretically much smarter model without that setup.
