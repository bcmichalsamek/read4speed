# Aplikace — plánování Rust terminálního TUI

## Souhrn

Aplikace **read4speed** je Rust program (`read4speed`) s minimálním
prostředím: pouze standardní knihovny + serde/serde_json (JSON databáze).
Kromě klasického CLI reálně implementovaného režimu existuje plán
terminálního **TUI** (user interface), který bude navržen tak, aby
podporoval pohyb mezi kurzy a jejich testy.

## Funkce (implementované)

- `read4speed list` — vypíše nainstalované kurzy.
- `read4speed install <owner/repo>` — kloní repozitář z GitHub (nebo lokální
  cestou), najde v něm `courses.json`, načte kurzy a slučí je do lokální
  databáze (dedup podle `id`).
- `read4speed run <id-or-number>` — spustí kurz podle ID nebo čísla.
- `read4speed` / `help` — zobrazí pomoc.

## Funkce TUI (implementováno)

Spustit bez argumentů v terminálu (`read4speed`; detekce `stdin.is_terminal()`):

- Seznam kurzů (vybraný kurz zvýrazněn `>`).
- `j` / `k` (nebo šipky) — posun výběru, `Enter` — detail kurzu
  (id, title, description, github, path).
- `r` v detailu — spuštění kurzu (výpis průběhu), `Esc` — zpět na seznam.
- `i` — instalace kurzu přímo z TUI (textový vstup pro `owner/repo`
  nebo lokální cestu).
- `q` — ukončení.

Použito: `ratatui` + `crossterm` (`ratatui::try_init()` / `restore()`),
vykreslení přes `Paragraph`, minimální závislosti.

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
  rekurzivně → načíst do `Vec<Course>` → slučit do lokální databáze
  (dedup podle `id`).
- Lokální cesty jsou přijaty jako vstup (např. `./mycourse.git`).

## Roadmap a plánované funkce

- **Storage**: JSON databáze (implementováno); pláno rozšíření o více
  formátů a správa kurzů jako samostatných repozitářů.
- **Web download / install**: instalace přímo z URL (GitHub) — implementováno
  přes `git clone`; pláno podpora archivů (zip/tar) a HTTP download.
- **Testy a lekce**: kurz může obsahovat testy/lekce (plán).
- **Jazyky**: UI bude primárně česky (první), později rozšíření na
  angličtinu.

## Odkazy

- [Rychloctení](Rychlocteni.md)
- [Autori](Autori.md)
- [Vyuka](Vyuka.md)
- [ZxSpectrum](ZxSpectrum.md)
