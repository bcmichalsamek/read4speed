use std::env;
use std::io::IsTerminal;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

mod i18n;
mod model;
mod store;
mod training;

use i18n::{Config, Lang, Theme, Ui};
use model::Course;
use store::{
    install_from_source, load_config, load_courses, load_courses_for_lang, save_config,
    uninstall_course, update_course, update_courses,
};
use training::{TrainAction, Training};

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or("").trim().to_string()
}

fn run_course(c: &Course) -> String {
    format!(
        "{}: {}\n{}: {}\n",
        "Course",
        c.title,
        "Description",
        first_line(&c.description)
    )
}

fn find_course(arg: &str, lang: Lang) -> Option<Course> {
    let courses = load_courses_for_lang(lang);
    if let Ok(number) = arg.parse::<usize>() {
        courses.get(number.saturating_sub(1)).cloned()
    } else {
        courses.into_iter().find(|c| c.id == arg)
    }
}

fn print_help(lang: Lang) {
    let ui = Ui::new(lang);
    eprintln!("read4speed");
    eprintln!("{}:", ui.usage());
    eprintln!("  read4speed                TUI / help");
    eprintln!("  read4speed list           List installed courses");
    eprintln!("  read4speed install SRC    {}", ui.help_install());
    eprintln!("  read4speed update [ID]    {}", ui.help_update());
    eprintln!("  read4speed uninstall ID   {}", ui.help_uninstall());
    eprintln!("  read4speed run ID         {}", ui.help_run());
    eprintln!("Options:");
    eprintln!("  --lang cs|en|pl|sk        {}", ui.help_lang());
    eprintln!("  --theme default|retro|contrast  {}", ui.help_theme());
    eprintln!("  --retro                   theme=retro (shortcut)");
}

// ---------------------------------------------------------------------------
// Terminal UI (TUI)
// ---------------------------------------------------------------------------

enum Screen {
    List,
    Detail,
    InstallInput,
    ConfirmUninstall,
}


struct AppState {
    courses: Vec<Course>,
    selected: usize,
    screen: Screen,
    install_input: String,
    pending_uninstall: String,
    output: Option<String>,
    training: Option<Training>,
    config: Config,
    tick: u64,
}

impl AppState {
    fn new(config: Config) -> Self {
        AppState {
            courses: load_courses_for_lang(config.lang),
            selected: 0,
            screen: Screen::List,
            install_input: String::new(),
            pending_uninstall: String::new(),
            output: None,
            training: None,
            config,
            tick: 0,
        }
    }

    fn ui(&self) -> Ui { Ui::new(self.config.lang) }

    fn selected_course(&self) -> Option<&Course> {
        self.courses.get(self.selected)
    }

    fn reload_courses(&mut self) {
        let id = self.selected_course().map(|c| c.id.clone());
        self.courses = load_courses_for_lang(self.config.lang);
        if let Some(id) = id {
            if let Some(i) = self.courses.iter().position(|c| c.id == id) { self.selected = i; }
        }
        if self.selected >= self.courses.len() && !self.courses.is_empty() {
            self.selected = self.courses.len() - 1;
        }
    }

    fn set_lang(&mut self, lang: Lang) {
        self.config.lang = lang;
        self.reload_courses();
        let _ = save_config(&self.config);
        if let Some(t) = self.training.as_mut() { t.set_lang(lang); }
    }

    fn cycle_lang(&mut self) {
        self.set_lang(self.config.lang.next());
    }

    fn cycle_theme(&mut self) {
        self.config.theme = self.config.theme.next();
        let _ = save_config(&self.config);
    }
}

fn bar(value: f64, max: f64, width: usize) -> String {
    let width = width.max(1);
    let ratio = if max <= 0.0 { 0.0 } else { (value / max).clamp(0.0, 1.0) };
    let filled = (ratio * width as f64).round() as usize;
    let filled = filled.min(width);
    format!("[{}{}]", "█".repeat(filled), "░".repeat(width - filled))
}

fn spinner(tick: u64) -> &'static str {
    match tick % 4 { 0 => "|", 1 => "/", 2 => "-", _ => "\\" }
}

fn handle_key(state: &mut AppState, key: KeyEvent) -> bool {
    if key.kind != KeyEventKind::Press { return true; }
    if key.code == KeyCode::F(2) { state.cycle_theme(); return true; }
    if let Some(training) = state.training.as_mut() {
        return match training.handle_key(key) {
            TrainAction::Continue => true,
            TrainAction::BackToCourse => { state.training = None; true }
            TrainAction::Quit => false,
        };
    }
    let ui = state.ui();
    match state.screen {
        Screen::List => match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                if !state.courses.is_empty() { state.selected = (state.selected + 1).min(state.courses.len() - 1); }
            }
            KeyCode::Char('k') | KeyCode::Up => { state.selected = state.selected.saturating_sub(1); }
            KeyCode::Enter => { if state.selected < state.courses.len() { state.screen = Screen::Detail; } }
            KeyCode::Char('i') => { state.screen = Screen::InstallInput; state.install_input.clear(); }
            KeyCode::Char('l') => state.cycle_lang(),
            KeyCode::Char('t') => state.cycle_theme(),
            KeyCode::Char('q') => return false,
            _ => {}
        },
        Screen::Detail => match key.code {
            KeyCode::Esc | KeyCode::Enter => { state.screen = Screen::List; }
            KeyCode::Char('r') => {
                if let Some(c) = state.selected_course().cloned() {
                    state.training = Some(Training::new(c, state.config.lang));
                }
            }
            KeyCode::Char('u') => {
                if let Some(c) = state.selected_course().cloned() {
                    match update_course(&c.id) {
                        Ok(updated) => { state.reload_courses(); state.output = Some(format!("{}: {}\n", ui.updated(), updated.title)); }
                        Err(e) => state.output = Some(format!("{}: {e}\n", ui.failed())),
                    }
                }
            }
            KeyCode::Char('d') => {
                if let Some(c) = state.selected_course() { state.pending_uninstall = c.id.clone(); state.screen = Screen::ConfirmUninstall; }
            }
            KeyCode::Char('l') => state.cycle_lang(),
            KeyCode::Char('t') => state.cycle_theme(),
            KeyCode::Char('q') => return false,
            _ => {}
        },
        Screen::InstallInput => match key.code {
            KeyCode::Enter => {
                let input = std::mem::take(&mut state.install_input);
                state.screen = Screen::List;
                if !input.is_empty() {
                    match install_from_source(&input) {
                        Ok(added) => {
                            state.reload_courses();
                            state.selected = 0;
                            if added.is_empty() {
                                state.output = Some(format!("{}\n", ui.no_new_courses()));
                            } else {
                                state.output = Some(format!("{} {} {} {}.\n", ui.installed(), added.len(), ui.courses_word(), ui.from_word()));
                            }
                        }
                        Err(e) => { state.output = Some(format!("{}: {e}\n", ui.failed())); }
                    }
                }
            }
            KeyCode::Esc => { state.screen = Screen::List; }
            KeyCode::Backspace => { state.install_input.pop(); }
            KeyCode::Char(c) => state.install_input.push(c),
            _ => {}
        },
        Screen::ConfirmUninstall => match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                let id = std::mem::take(&mut state.pending_uninstall);
                match uninstall_course(&id) {
                    Ok(c) => { state.reload_courses(); state.output = Some(format!("{}: {}\n", ui.uninstalled(), c.title)); }
                    Err(e) => state.output = Some(format!("{}: {e}\n", ui.failed())),
                }
                state.screen = Screen::List;
            }
            KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {
                state.pending_uninstall.clear();
                state.screen = Screen::Detail;
            }
            _ => {}
        },
    }
    true
}

fn list_text(state: &AppState) -> String {
    let ui = state.ui();
    let mut s = String::new();
    s.push_str(&format!("read4speed  [{}]  [{}]\n", ui.lang_label(), state.config.lang.label()));
    s.push_str(&format!("{}  [{}: {}]\n\n", ui.installed_courses(), ui.theme_label(), state.config.theme.name(state.config.lang)));
    if state.courses.is_empty() {
        s.push_str(&format!("{}\n", ui.no_courses()));
    }
    for (i, c) in state.courses.iter().enumerate() {
        let marker = if i == state.selected { ">" } else { " " };
        let lessons = c.lessons.len();
        s.push_str(&format!("{marker} {:<28} {:>2} {}  {}\n", c.title, lessons, ui.lessons_label(), first_line(&c.description)));
    }
    s.push_str(&format!("\n{}\n", ui.list_keys()));
    if let Some(out) = &state.output { s.push_str(out); }
    s
}

fn detail_text(state: &AppState) -> String {
    let ui = state.ui();
    let mut s = String::new();
    if let Some(c) = state.selected_course() {
        s.push_str(&format!("{}: {}\n", ui.course_label(), c.id));
        s.push_str(&format!("{}: {}\n", ui.title_label(), c.title));
        s.push_str(&format!("{}: {}\n", ui.desc_label(), first_line(&c.description)));
        s.push_str(&format!("GitHub: {}\n", c.github.as_deref().unwrap_or("-")));
        s.push_str(&format!("Path: {}\n", c.path.as_deref().unwrap_or("-")));
        s.push_str(&format!("{}: {}\n", ui.lang_label(), c.language.as_deref().unwrap_or("-")));
        s.push_str(&format!("{}: {}\n", ui.lessons_label(), c.lessons.len()));
        if !c.lessons.is_empty() {
            let progress = crate::store::load_progress();
            let cp = progress.courses.get(&c.id);
            let mut total_score: u32 = 0;
            let mut scored: u32 = 0;
            for (i, lesson) in c.lessons.iter().enumerate() {
                let lp = cp.and_then(|x| x.lessons.get(&lesson.id));
                let mark = if lp.map(|p| p.completed).unwrap_or(false) { "x" } else { " " };
                let mut extra = String::new();
                if let Some(p) = lp {
                    if let Some(wpm) = p.best_wpm { extra.push_str(&format!(" {:>4.0} {}", wpm, ui.wpm())); }
                    if let Some(score) = p.best_score { extra.push_str(&format!(" {}%", score)); total_score += score; scored += 1; }
                }
                s.push_str(&format!("  [{}] {:>2}. {}{}\n", mark, i + 1, lesson.title, extra));
            }
            if scored > 0 {
                let avg = total_score as f64 / scored as f64;
                s.push_str(&format!("\n{}: {} {:.0}%\n", ui.total(), bar(avg, 100.0, 20), avg));
            }
        }
        s.push_str(&format!("\n{}\n", ui.detail_keys()));
    } else {
        s.push_str(&format!("{}\n", ui.no_course_selected()));
    }
    if let Some(out) = &state.output { s.push('\n'); s.push_str(out); }
    s
}

fn render(state: &AppState, frame: &mut ratatui::Frame) {
    let ui = state.ui();
    let text = if let Some(training) = &state.training {
        training.render_text()
    } else {
        match &state.screen {
            Screen::List => list_text(state),
            Screen::Detail => detail_text(state),
            Screen::InstallInput => format!("{}\n{}\n\n{}\n", ui.install_prompt(), state.install_input, ui.install_keys()),
            Screen::ConfirmUninstall => format!("{} '{}'? \n\n{}\n", ui.uninstall_prompt(), state.pending_uninstall, ui.uninstall_keys()),
        }
    };
    draw_text(frame, &text, state.config.theme, state.tick);
}

fn draw_text(frame: &mut ratatui::Frame, text: &str, theme: Theme, tick: u64) {
    let area = frame.area();
    let (bg, fg, border, title) = match theme {
        Theme::Default => (Color::Reset, Color::Reset, Color::Cyan, format!(" read4speed {} ", spinner(tick))),
        Theme::RetroCst => (Color::Rgb(12, 24, 84), Color::Rgb(240, 228, 170), Color::Rgb(240, 200, 90), format!(" ČST · read4speed {} ", spinner(tick))),
        Theme::HighContrast => (Color::Black, Color::White, Color::LightGreen, format!(" READ4SPEED {} ", spinner(tick))),
    };
    if matches!(theme, Theme::Default) {
        let block = Block::default().borders(Borders::ALL).border_style(Style::default().fg(border)).title(title);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let paragraph = Paragraph::new(text.to_string()).wrap(Wrap { trim: false });
        frame.render_widget(paragraph, inner);
        return;
    }
    let height = area.height.saturating_sub(2).max(3);
    let width = match theme { Theme::RetroCst => (height * 4 / 3).min(area.width.saturating_sub(2)).max(20), _ => area.width.saturating_sub(2).max(20) };
    let x = area.x + area.width.saturating_sub(width + 2) / 2;
    let y = area.y + area.height.saturating_sub(height + 2) / 2;
    let rect = Rect::new(x, y, (width + 2).min(area.width), (height + 2).min(area.height));
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border).bg(bg))
        .title(title)
        .style(Style::default().bg(bg).fg(fg));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let paragraph = Paragraph::new(text.to_string()).wrap(Wrap { trim: false }).style(Style::default().bg(bg).fg(fg));
    frame.render_widget(paragraph, inner);
}

fn run_tui(initial: Option<Course>, config: Config) {
    let mut terminal = match ratatui::try_init() {
        Ok(t) => t,
        Err(_) => return,
    };
    let mut state = AppState::new(config);
    if let Some(course) = initial {
        if let Some(idx) = state.courses.iter().position(|c| c.id == course.id) { state.selected = idx; }
        state.screen = Screen::Detail;
        let lang = state.config.lang;
        state.training = Some(Training::new(course, lang));
    }

    loop {
        if let Err(e) = terminal.draw(|f| render(&state, f)) {
            eprintln!("draw error: {e}");
            break;
        }
        let timeout = state.training.as_ref().and_then(|t| t.poll_timeout()).or(Some(std::time::Duration::from_millis(250)));
        match event::poll(timeout.unwrap_or(std::time::Duration::from_millis(250))) {
            Ok(true) => match event::read() {
                Ok(Event::Key(key)) => { if !handle_key(&mut state, key) { break; } }
                Ok(_) => {}
                Err(_) => break,
            },
            Ok(false) => {}
            Err(_) => break,
        }
        state.tick = state.tick.wrapping_add(1);
        if let Some(training) = state.training.as_mut() { training.tick(); }
    }

    ratatui::restore();
}
fn parse_theme_arg(args: &[String]) -> Option<Theme> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--theme" { return it.next().map(|v| match v.as_str() { "retro"|"cst" => Theme::RetroCst, "contrast"|"high-contrast" => Theme::HighContrast, _ => Theme::Default }); }
        if let Some(v) = a.strip_prefix("--theme=") { return Some(match v { "retro"|"cst" => Theme::RetroCst, "contrast"|"high-contrast" => Theme::HighContrast, _ => Theme::Default }); }
    }
    None
}
fn parse_lang_arg(args: &[String]) -> Option<Lang> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--lang" { return it.next().map(|v| Lang::from_code(v)); }
        if let Some(v) = a.strip_prefix("--lang=") { return Some(Lang::from_code(v)); }
    }
    None
}

fn main() {
    let raw_args: Vec<String> = env::args().collect();
    let mut config = load_config();
    if raw_args.iter().any(|a| a == "--retro") { config.theme = Theme::RetroCst; }
    if let Some(t) = parse_theme_arg(&raw_args) { config.theme = t; }
    if let Some(l) = parse_lang_arg(&raw_args) { config.lang = l; }
    let args: Vec<String> = raw_args.into_iter().filter(|a| a != "--retro" && !a.starts_with("--lang") && !a.starts_with("--theme") && !matches!(a.as_str(),"cs"|"en"|"pl"|"sk" if false)).collect();
    // remove values consumed by --lang/--theme
    let mut cleaned: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" || args[i] == "--theme" { i += 2; continue; }
        cleaned.push(args[i].clone()); i += 1;
    }
    let args = cleaned;

    if args.len() < 2 {
        if std::io::stdin().is_terminal() {
            run_tui(None, config);
        } else {
            print_help(config.lang);
        }
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "list" => {
            let courses = load_courses();
            if courses.is_empty() {
                println!("No courses found. Use 'install' to add some.");
            } else {
                println!("Installed courses:");
                for (i, c) in courses.iter().enumerate() {
                    println!(
                        "  {}) {} — {}",
                        i + 1,
                        c.title,
                        first_line(&c.description)
                    );
                }
            }
        }
        "install" => {
            if args.len() < 3 {
                eprintln!("Usage: read4speed install <owner/repo | URL | archive | path>");
                return;
            }
            let source = &args[2];
            println!("Installing: {source}");
            match install_from_source(source) {
                Ok(courses) => {
                    if courses.is_empty() { println!("No new courses installed from {source}."); }
                    else { println!("Installed {} course(s).", courses.len()); for c in &courses { println!("  {} — {}", c.id, c.title); } }
                }
                Err(e) => { eprintln!("Install failed: {e}"); }
            }
        }
        "update" => {
            let target = args.get(2).map(|s| s.as_str());
            let target_id = target.map(|t| find_course(t, config.lang).map(|c| c.id).unwrap_or_else(|| t.to_string()));
            let results = update_courses(target_id.as_deref());
            if results.is_empty() { println!("No installed courses to update."); }
            for (id, result) in results { match result { Ok(c) => println!("Updated: {} ({})", c.title, id), Err(e) => eprintln!("Update failed for {id}: {e}"), } }
        }
        "uninstall" => {
            if args.len() < 3 { eprintln!("Usage: read4speed uninstall <course-id-or-number>"); return; }
            let arg = &args[2];
            let id = find_course(arg, config.lang).map(|c| c.id).unwrap_or_else(|| arg.clone());
            match uninstall_course(&id) { Ok(c) => println!("Uninstalled: {} ({})", c.title, c.id), Err(e) => eprintln!("Uninstall failed: {e}"), }
        }
        "run" => {
            if args.len() < 3 { eprintln!("Usage: read4speed run <course-id-or-number>"); return; }
            let arg = &args[2];
            match find_course(arg, config.lang) {
                Some(c) => {
                    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                        run_tui(Some(c), config);
                    } else {
                        print!("{}", run_course(&c));
                        for (i, lesson) in c.lessons.iter().enumerate() { println!("  {}. {}", i + 1, lesson.title); }
                    }
                }
                None => { eprintln!("Course not found. Use 'list' to see available courses."); }
            }
        }
        "help" | "--help" | "-h" => { print_help(config.lang); }
        _ => { print_help(config.lang); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_courses() -> Vec<Course> {
        vec![
            Course {
                id: "first".into(),
                title: "First course".into(),
                description: "First description\nmore".into(),
                language: Some("cs".into()),
                github: Some("owner/repo".into()),
                installed: true,
                path: None,
                lessons: vec![],
            },
            Course {
                id: "second".into(),
                title: "Second course".into(),
                description: "Second description".into(),
                language: None,
                github: None,
                installed: true,
                path: None,
                lessons: vec![],
            },
        ]
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
    }

    #[test]
    fn first_line_and_run_course() {
        let courses = sample_courses();
        assert_eq!(first_line(&courses[0].description), "First description");
        let out = run_course(&courses[0]);
        assert!(out.contains("First course"));
        assert!(out.contains("First description"));
    }

    #[test]
    fn tui_navigation_and_run() {
        let mut state = AppState {
            courses: sample_courses(),
            selected: 0,
            screen: Screen::List,
            install_input: String::new(),
            pending_uninstall: String::new(),
            output: None,
            training: None,
            config: Config::default(),
            tick: 0,
        };
        assert!(matches!(state.screen, Screen::List));
        assert!(list_text(&state).contains("First course"));

        assert!(handle_key(&mut state, key(KeyCode::Char('j'))));
        assert_eq!(state.selected, 1);

        assert!(handle_key(&mut state, key(KeyCode::Enter)));
        assert!(matches!(state.screen, Screen::Detail));
        let d = detail_text(&state);
        assert!(d.contains("second"));
        assert!(d.contains("Second course"));

        assert!(handle_key(&mut state, key(KeyCode::Char('r'))));
        assert!(state.training.is_some());
        assert!(handle_key(&mut state, key(KeyCode::Esc)));
        assert!(state.training.is_none());
        assert!(matches!(state.screen, Screen::Detail));

        assert!(handle_key(&mut state, key(KeyCode::F(2))));
        assert!(matches!(state.config.theme, Theme::RetroCst));
        assert!(handle_key(&mut state, key(KeyCode::F(2))));
        assert!(matches!(state.config.theme, Theme::HighContrast));

        assert!(handle_key(&mut state, key(KeyCode::Esc)));
        assert!(matches!(state.screen, Screen::List));

        assert!(!handle_key(&mut state, key(KeyCode::Char('q'))));
    }

    #[test]
    fn tui_install_input() {
        let mut state = AppState {
            courses: vec![],
            selected: 0,
            screen: Screen::List,
            install_input: String::new(),
            pending_uninstall: String::new(),
            output: None,
            training: None,
            config: Config::default(),
            tick: 0,
        };
        assert!(handle_key(&mut state, key(KeyCode::Char('i'))));
        assert!(matches!(state.screen, Screen::InstallInput));
        for c in "owner/repo".chars() {
            assert!(handle_key(&mut state, key(KeyCode::Char(c))));
        }
        assert_eq!(state.install_input, "owner/repo");
        assert!(handle_key(&mut state, key(KeyCode::Backspace)));
        assert_eq!(state.install_input, "owner/rep");
        assert!(handle_key(&mut state, key(KeyCode::Esc)));
        assert!(matches!(state.screen, Screen::List));
    }
}
