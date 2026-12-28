use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Cs,
    En,
    Pl,
    Sk,
}

impl Default for Lang {
    fn default() -> Self {
        Lang::Cs
    }
}

impl Lang {
    pub fn label(self) -> &'static str {
        match self {
            Lang::Cs => "čeština",
            Lang::En => "English",
            Lang::Pl => "polski",
            Lang::Sk => "slovenčina",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Lang::Cs => Lang::En,
            Lang::En => Lang::Pl,
            Lang::Pl => Lang::Sk,
            Lang::Sk => Lang::Cs,
        }
    }
    pub fn from_code(code: &str) -> Self {
        match code.to_lowercase().as_str() {
            "en" => Lang::En,
            "pl" => Lang::Pl,
            "sk" => Lang::Sk,
            _ => Lang::Cs,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    Default,
    RetroCst,
    HighContrast,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Default
    }
}

impl Theme {
    pub fn next(self) -> Self {
        match self {
            Theme::Default => Theme::RetroCst,
            Theme::RetroCst => Theme::HighContrast,
            Theme::HighContrast => Theme::Default,
        }
    }
    pub fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Theme::Default, Lang::Cs) => "výchozí",
            (Theme::Default, Lang::En) => "default",
            (Theme::Default, Lang::Pl) => "domyślny",
            (Theme::Default, Lang::Sk) => "predvolený",
            (Theme::RetroCst, Lang::Cs) => "retro ČST",
            (Theme::RetroCst, Lang::En) => "retro CST",
            (Theme::RetroCst, Lang::Pl) => "retro CST",
            (Theme::RetroCst, Lang::Sk) => "retro ČST",
            (Theme::HighContrast, Lang::Cs) => "vysoký kontrast",
            (Theme::HighContrast, Lang::En) => "high contrast",
            (Theme::HighContrast, Lang::Pl) => "wysoki kontrast",
            (Theme::HighContrast, Lang::Sk) => "vysoký kontrast",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    #[serde(default)]
    pub lang: Lang,
    #[serde(default)]
    pub theme: Theme,
}

impl Default for Config {
    fn default() -> Self {
        Self { lang: Lang::Cs, theme: Theme::Default }
    }
}

pub struct Ui {
    pub lang: Lang,
}

impl Ui {
    pub fn new(lang: Lang) -> Self { Self { lang } }

    pub fn installed_courses(&self) -> &'static str {
        match self.lang { Lang::Cs=>"Nainstalované kurzy:", Lang::En=>"Installed courses:", Lang::Pl=>"Zainstalowane kursy:", Lang::Sk=>"Nainštalované kurzy:" }
    }
    pub fn no_courses(&self) -> &'static str {
        match self.lang { Lang::Cs=>"Žádné kurzy. Stiskněte 'i' pro instalaci.", Lang::En=>"No courses. Press 'i' to install one.", Lang::Pl=>"Brak kursów. Naciśnij 'i', aby zainstalować.", Lang::Sk=>"Žiadne kurzy. Stlačte 'i' na inštaláciu." }
    }
    pub fn list_keys(&self) -> &'static str {
        match self.lang {
            Lang::Cs=>"Klávesy: j/k pohyb, Enter detail, i instalace, l jazyk, t barvy, q konec",
            Lang::En=>"Keys: j/k move, Enter select, i install, l language, t theme, q quit",
            Lang::Pl=>"Klawisze: j/k ruch, Enter wybór, i instalacja, l język, t kolory, q wyjście",
            Lang::Sk=>"Klávesy: j/k pohyb, Enter detail, i inštalácia, l jazyk, t farby, q koniec",
        }
    }
    pub fn detail_keys(&self) -> &'static str {
        match self.lang {
            Lang::Cs=>"Klávesy: j/k pohyb, Esc zpět, r spustit, u obnovit, d odinstalovat, l jazyk, t barvy, q konec",
            Lang::En=>"Keys: j/k move, Esc back, r run, u update, d uninstall, l language, t theme, q quit",
            Lang::Pl=>"Klawisze: j/k ruch, Esc wstecz, r start, u aktualizuj, d odinstaluj, l język, t kolory, q wyjście",
            Lang::Sk=>"Klávesy: j/k pohyb, Esc späť, r spustiť, u obnoviť, d odinštalovať, l jazyk, t farby, q koniec",
        }
    }
    pub fn install_prompt(&self) -> &'static str {
        match self.lang {
            Lang::Cs=>"Instalace ze zdroje (repo, URL nebo lokální archiv/cesta):",
            Lang::En=>"Install from source (repo, URL or local archive/path):",
            Lang::Pl=>"Instalacja ze źródła (repo, URL lub lokalne archiwum/ścieżka):",
            Lang::Sk=>"Inštalácia zo zdroja (repo, URL alebo lokálny archív/cesta):",
        }
    }
    pub fn install_keys(&self) -> &'static str {
        match self.lang {
            Lang::Cs=>"Klávesy: psaní, Enter potvrdit, Esc zrušit",
            Lang::En=>"Keys: type, Enter confirm, Esc cancel",
            Lang::Pl=>"Klawisze: wpisywanie, Enter potwierdź, Esc anuluj",
            Lang::Sk=>"Klávesy: písanie, Enter potvrdiť, Esc zrušiť",
        }
    }
    pub fn uninstall_prompt(&self) -> &'static str {
        match self.lang {
            Lang::Cs=>"Opravdu odinstalovat kurz",
            Lang::En=>"Uninstall course",
            Lang::Pl=>"Odinstalować kurs",
            Lang::Sk=>"Naozaj odinštalovať kurz",
        }
    }
    pub fn uninstall_keys(&self) -> &'static str {
        match self.lang {
            Lang::Cs=>"Klávesy: y/Enter ano, n/Esc ne",
            Lang::En=>"Keys: y/Enter yes, n/Esc no",
            Lang::Pl=>"Klawisze: y/Enter tak, n/Esc nie",
            Lang::Sk=>"Klávesy: y/Enter áno, n/Esc nie",
        }
    }
    pub fn course_label(&self) -> &'static str { match self.lang { Lang::Cs=>"Kurz", Lang::En=>"Course", Lang::Pl=>"Kurs", Lang::Sk=>"Kurz" } }
    pub fn title_label(&self) -> &'static str { match self.lang { Lang::Cs=>"Název", Lang::En=>"Title", Lang::Pl=>"Tytuł", Lang::Sk=>"Názov" } }
    pub fn desc_label(&self) -> &'static str { match self.lang { Lang::Cs=>"Popis", Lang::En=>"Description", Lang::Pl=>"Opis", Lang::Sk=>"Popis" } }
    pub fn lessons_label(&self) -> &'static str { match self.lang { Lang::Cs=>"Lekce", Lang::En=>"Lessons", Lang::Pl=>"Lekcje", Lang::Sk=>"Lekcie" } }
    pub fn lang_label(&self) -> &'static str { match self.lang { Lang::Cs=>"Jazyk", Lang::En=>"Language", Lang::Pl=>"Język", Lang::Sk=>"Jazyk" } }
    pub fn theme_label(&self) -> &'static str { match self.lang { Lang::Cs=>"Barvy", Lang::En=>"Theme", Lang::Pl=>"Kolory", Lang::Sk=>"Farby" } }
    pub fn no_course_selected(&self) -> &'static str { match self.lang { Lang::Cs=>"Není vybrán žádný kurz.", Lang::En=>"No course selected.", Lang::Pl=>"Nie wybrano kursu.", Lang::Sk=>"Nie je vybraný žiadny kurz." } }
    pub fn updated(&self) -> &'static str { match self.lang { Lang::Cs=>"Aktualizováno", Lang::En=>"Updated", Lang::Pl=>"Zaktualizowano", Lang::Sk=>"Aktualizované" } }
    pub fn installed(&self) -> &'static str { match self.lang { Lang::Cs=>"Nainstalováno", Lang::En=>"Installed", Lang::Pl=>"Zainstalowano", Lang::Sk=>"Nainštalované" } }
    pub fn uninstalled(&self) -> &'static str { match self.lang { Lang::Cs=>"Odinstalováno", Lang::En=>"Uninstalled", Lang::Pl=>"Odinstalowano", Lang::Sk=>"Odinštalované" } }
    pub fn failed(&self) -> &'static str { match self.lang { Lang::Cs=>"Chyba", Lang::En=>"Error", Lang::Pl=>"Błąd", Lang::Sk=>"Chyba" } }
    pub fn courses_word(&self) -> &'static str { match self.lang { Lang::Cs=>"kurz(ů)", Lang::En=>"course(s)", Lang::Pl=>"kurs(ów)", Lang::Sk=>"kurz(ov)" } }
    pub fn from_word(&self) -> &'static str { match self.lang { Lang::Cs=>"z", Lang::En=>"from", Lang::Pl=>"z", Lang::Sk=>"z" } }
    pub fn no_new_courses(&self) -> &'static str { match self.lang { Lang::Cs=>"Žádné nové kurzy (už jsou nainstalované nebo vestavěné).", Lang::En=>"No new courses (already installed or built-in).", Lang::Pl=>"Brak nowych kursów (już zainstalowane lub wbudowane).", Lang::Sk=>"Žiadne nové kurzy (už sú nainštalované alebo vstavané)." } }
    pub fn usage(&self) -> &'static str { match self.lang { Lang::Cs=>"Použití", Lang::En=>"Usage", Lang::Pl=>"Użycie", Lang::Sk=>"Použitie" } }
    pub fn help_install(&self) -> &'static str { match self.lang { Lang::Cs=>"Instalace z GitHubu, URL, archivu nebo cesty", Lang::En=>"Install from GitHub, URL, archive or local path", Lang::Pl=>"Instalacja z GitHuba, URL, archiwum lub ścieżki", Lang::Sk=>"Inštalácia z GitHubu, URL, archívu alebo cesty" } }
    pub fn help_update(&self) -> &'static str { match self.lang { Lang::Cs=>"Obnoví nainstalované kurzy ze zdroje", Lang::En=>"Refresh installed courses from their source", Lang::Pl=>"Odświeża zainstalowane kursy ze źródła", Lang::Sk=>"Obnoví nainštalované kurzy zo zdroja" } }
    pub fn help_uninstall(&self) -> &'static str { match self.lang { Lang::Cs=>"Odstraní nainstalovaný kurz", Lang::En=>"Remove an installed course", Lang::Pl=>"Usuwa zainstalowany kurs", Lang::Sk=>"Odstráni nainštalovaný kurz" } }
    pub fn help_run(&self) -> &'static str { match self.lang { Lang::Cs=>"Spustí kurz podle ID nebo čísla", Lang::En=>"Run a course by ID or number", Lang::Pl=>"Uruchamia kurs według ID lub numeru", Lang::Sk=>"Spustí kurz podľa ID alebo čísla" } }
    pub fn help_lang(&self) -> &'static str { match self.lang { Lang::Cs=>"Jazyk rozhraní (cs,en,pl,sk)", Lang::En=>"UI language (cs,en,pl,sk)", Lang::Pl=>"Język interfejsu (cs,en,pl,sk)", Lang::Sk=>"Jazyk rozhrania (cs,en,pl,sk)" } }
    pub fn help_theme(&self) -> &'static str { match self.lang { Lang::Cs=>"Barvy/vzhled (default,retro,contrast)", Lang::En=>"Theme (default,retro,contrast)", Lang::Pl=>"Kolory/motyw (default,retro,contrast)", Lang::Sk=>"Farby/vzhľad (default,retro,contrast)" } }
    pub fn press_enter_start(&self) -> &'static str { match self.lang { Lang::Cs=>"Enter spustí měření, Esc zpět.", Lang::En=>"Enter starts timing, Esc back.", Lang::Pl=>"Enter rozpoczyna pomiar, Esc wstecz.", Lang::Sk=>"Enter spustí meranie, Esc späť." } }
    pub fn press_enter_finish(&self) -> &'static str { match self.lang { Lang::Cs=>"Enter zastaví čas a přejde dál.", Lang::En=>"Enter stops timing and continues.", Lang::Pl=>"Enter zatrzymuje czas i przechodzi dalej.", Lang::Sk=>"Enter zastaví čas a pokračuje ďalej." } }
    pub fn words(&self) -> &'static str { match self.lang { Lang::Cs=>"slov", Lang::En=>"words", Lang::Pl=>"słów", Lang::Sk=>"slov" } }
    pub fn elapsed(&self) -> &'static str { match self.lang { Lang::Cs=>"Čas", Lang::En=>"Time", Lang::Pl=>"Czas", Lang::Sk=>"Čas" } }
    pub fn wpm(&self) -> &'static str { match self.lang { Lang::Cs=>"slov/min", Lang::En=>"WPM", Lang::Pl=>"słów/min", Lang::Sk=>"slov/min" } }
    pub fn question(&self) -> &'static str { match self.lang { Lang::Cs=>"otázka", Lang::En=>"question", Lang::Pl=>"pytanie", Lang::Sk=>"otázka" } }
    pub fn exercise(&self) -> &'static str { match self.lang { Lang::Cs=>"cvičení", Lang::En=>"exercise", Lang::Pl=>"ćwiczenie", Lang::Sk=>"cvičenie" } }
    pub fn correct(&self) -> &'static str { match self.lang { Lang::Cs=>"Správně.", Lang::En=>"Correct.", Lang::Pl=>"Dobrze.", Lang::Sk=>"Správne." } }
    pub fn wrong(&self) -> &'static str { match self.lang { Lang::Cs=>"Špatně.", Lang::En=>"Wrong.", Lang::Pl=>"Źle.", Lang::Sk=>"Nesprávne." } }
    pub fn answer_label(&self) -> &'static str { match self.lang { Lang::Cs=>"Správná odpověď", Lang::En=>"Correct answer", Lang::Pl=>"Prawidłowa odpowiedź", Lang::Sk=>"Správna odpoveď" } }
    pub fn your_answer(&self) -> &'static str { match self.lang { Lang::Cs=>"Odpověď", Lang::En=>"Answer", Lang::Pl=>"Odpowiedź", Lang::Sk=>"Odpoveď" } }
    pub fn continue_key(&self) -> &'static str { match self.lang { Lang::Cs=>"Enter pokračuje, Esc zpět.", Lang::En=>"Enter continue, Esc back.", Lang::Pl=>"Enter dalej, Esc wstecz.", Lang::Sk=>"Enter pokračuje, Esc späť." } }
    pub fn choose_key(&self) -> &'static str { match self.lang { Lang::Cs=>"Vyberte číslem nebo j/k, Enter potvrdí, Esc zpět.", Lang::En=>"Choose with number or j/k, Enter confirm, Esc back.", Lang::Pl=>"Wybierz numerem lub j/k, Enter potwierdź, Esc wstecz.", Lang::Sk=>"Vyberte číslom alebo j/k, Enter potvrď, Esc späť." } }
    pub fn score(&self) -> &'static str { match self.lang { Lang::Cs=>"Porozumění", Lang::En=>"Comprehension", Lang::Pl=>"Zrozumienie", Lang::Sk=>"Porozumenie" } }
    pub fn speed(&self) -> &'static str { match self.lang { Lang::Cs=>"Rychlost čtení", Lang::En=>"Reading speed", Lang::Pl=>"Szybkość czytania", Lang::Sk=>"Rýchlosť čítania" } }
    pub fn attempts(&self) -> &'static str { match self.lang { Lang::Cs=>"Pokusů celkem", Lang::En=>"Attempts", Lang::Pl=>"Liczba prób", Lang::Sk=>"Pokusov spolu" } }
    pub fn best_speed(&self) -> &'static str { match self.lang { Lang::Cs=>"Nejlepší rychlost", Lang::En=>"Best speed", Lang::Pl=>"Najlepsza szybkość", Lang::Sk=>"Najlepšia rýchlosť" } }
    pub fn best_score(&self) -> &'static str { match self.lang { Lang::Cs=>"Nejlepší skóre", Lang::En=>"Best score", Lang::Pl=>"Najlepszy wynik", Lang::Sk=>"Najlepšie skóre" } }
    pub fn lesson_done(&self) -> &'static str { match self.lang { Lang::Cs=>"hotovo", Lang::En=>"done", Lang::Pl=>"gotowe", Lang::Sk=>"hotovo" } }
    pub fn select_lesson(&self) -> &'static str { match self.lang { Lang::Cs=>"Vyberte lekci. j/k pohyb, Enter spustit, Esc zpět, l jazyk, t barvy, q konec.", Lang::En=>"Select a lesson. j/k move, Enter start, Esc back, l language, t theme, q quit.", Lang::Pl=>"Wybierz lekcję. j/k ruch, Enter start, Esc wstecz, l język, t kolory, q wyjście.", Lang::Sk=>"Vyberte lekciu. j/k pohyb, Enter spustiť, Esc späť, l jazyk, t farby, q koniec." } }
    pub fn no_lessons(&self) -> &'static str { match self.lang { Lang::Cs=>"Kurz neobsahuje lekce.", Lang::En=>"Course has no lessons.", Lang::Pl=>"Kurs nie zawiera lekcji.", Lang::Sk=>"Kurz neobsahuje lekcie." } }
    pub fn start_blocks(&self) -> &'static str { match self.lang { Lang::Cs=>"Enter spustí bloky, Esc zpět.", Lang::En=>"Enter starts blocks, Esc back.", Lang::Pl=>"Enter uruchamia bloki, Esc wstecz.", Lang::Sk=>"Enter spustí bloky, Esc späť." } }
    pub fn watch_blocks(&self) -> &'static str { match self.lang { Lang::Cs=>"Sledujte bloky...", Lang::En=>"Watch the blocks...", Lang::Pl=>"Obserwuj bloki...", Lang::Sk=>"Sledujte bloky..." } }
    pub fn blocks_done(&self) -> &'static str { match self.lang { Lang::Cs=>"Hotovo.", Lang::En=>"Done.", Lang::Pl=>"Gotowe.", Lang::Sk=>"Hotovo." } }
    pub fn total(&self) -> &'static str { match self.lang { Lang::Cs=>"Celkem", Lang::En=>"Total", Lang::Pl=>"Razem", Lang::Sk=>"Spolu" } }
}
