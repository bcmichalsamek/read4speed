# Aplikace — plánování Rust terminálního TUI

## Souhrn

**read4speed** je Rust program s minimálním prostředím: standardní
knihovna + `serde`/`serde_json` pro JSON databázi a `ratatui`/`crossterm`
pro terminální rozhraní. Obsahuje funkční CLI a terminální TUI.

## Funkce (implementované)

- `read4speed list` — vypíše nainstalované kurzy.
- `read4speed install <owner/repo>` — naklonuje repozitář z GitHubu (nebo
  z lokální cesty), najde v něm `courses.json`, načte kurzy a sloučí je
  do lokální databáze (bez duplicit podle `id`).
- `read4speed run <id-or-number>` — spustí kurz podle ID nebo čísla.
- `read4speed` / `help` — zobrazí pomoc.

## Funkce TUI (implementováno)

Spustit bez argumentů v terminálu (`read4speed`; detekce
`stdin.is_terminal()`):

- Seznam kurzů (vybraný kurz zvýrazněn `>`).
- `j` / `k` (nebo šipky) — posun výběru, `Enter` — detail kurzu
  (`id`, `title`, `description`, `github`, `path`).
- `r` v detailu — spuštění kurzu, `Esc` — zpět na seznam.
- `i` — instalace kurzu přímo z TUI (textový vstup pro `owner/repo`
  nebo lokální cestu).
- `q` — ukončení.

Použito: `ratatui::try_init()` / `restore()`, vykreslení přes `Paragraph`.

## Funkce plánované pro TUI

- Přejíždění mezi kurzy a jejich testy / lekcemi.
- Více typů testů (časované, výběr, cvičení z repozitáře).

## Datový model (courses.json)

Každý kurz je JSON objekt:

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

Databáze se ukládá na `~/.read4speed/courses.json` (na Windows pod
`USERPROFILE`).

## Instalace kurzů z repozitářů

- Kurz je reprezentován repozitářem (git repo) s `courses.json`.
- Instalace: `git clone --depth 1 <url> <tmp>` → najít `courses.json`
  rekurzivně → načíst do `Vec<Course>` → sloučit do lokální databáze
  (bez duplicit podle `id`).
- Lokální cesty jsou přijaty jako vstup (např. `./mycourse.git`).

## Další postup

- **Ukládání**: JSON databáze (implementováno); plánuje se rozšíření o
  další formáty a správa kurzů jako samostatných repozitářů.
- **Stažení a instalace z webu**: instalace z GitHubu přes `git clone`
  (implementováno); plánována podpora archivů (zip/tar) a HTTP download.
- **Testy a lekce**: kurz může obsahovat testy/lekce (plán).
- **Jazyky**: rozhraní začíná česky, později anglicky.

## Sestavení a vydání

- `scripts/build.sh` podporuje režimy `setup`, `local` a `gh`.
- `./scripts/build.sh local all` sestaví a zabalí `win64` (`.zip`),
  `linux-amd64` a `rpi64` (`.tar.gz`) do `dist/`.
- `.github/workflows/release.yml` sestaví stejné tři cíle v GitHub Actions;
  při tagu `v*` navíc vytvoří GitHub Release s balíčky.

## Odkazy

- [Rychločtení](Rychlocteni.md)
- [Výuka](Vyuka.md)
