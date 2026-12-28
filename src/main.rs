use std::env;
use std::io::IsTerminal;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

mod model;
mod store;
mod training;

use model::Course;
use store::{
    install_from_source, load_courses, uninstall_course, update_course, update_courses,
};
use training::{TrainAction, Training};

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or("").trim().to_string()
}

/// Human-readable run info for a course.
fn run_course(c: &Course) -> String {
    format!(
        "Running course: {}\nDescription: {}\n",
        c.title,
        first_line(&c.description)
    )
}

fn find_course(arg: &str) -> Option<Course> {
    let courses = load_courses();
    if let Ok(number) = arg.parse::<usize>() {
        courses.get(number.saturating_sub(1)).cloned()
    } else {
        courses.into_iter().find(|c| c.id == arg)
    }
}

/// Print help
fn print_help() {
    eprintln!("read4speed - Speed reading course manager");
    eprintln!("Usage:");
    eprintln!("  read4speed                Show this help (or open TUI when stdin is a terminal)");
    eprintln!("  read4speed list           List installed courses");
    eprintln!("  read4speed install SRC    Install from GitHub (owner/repo), URL, archive or local path");
    eprintln!("  read4speed update [ID]    Refresh installed courses from their source");
    eprintln!("  read4speed uninstall ID   Remove an installed course");
    eprintln!("  read4speed run ID         Run a course by ID or number");
    eprintln!("Options:");
    eprintln!("  --retro                   Start with the 4:3 retro frame (toggle with F2)");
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
    retro: bool,
}

impl AppState {
    fn new(retro: bool) -> Self {
        AppState {
            courses: load_courses(),
            selected: 0,
            screen: Screen::List,
            install_input: String::new(),
            pending_uninstall: String::new(),
            output: None,
            training: None,
            retro,
        }
    }

    fn selected_course(&self) -> Option<&Course> {
        self.courses.get(self.selected)
    }
}

fn handle_key(state: &mut AppState, key: KeyEvent) -> bool {
    // Only react to Press events (unified mode).
    if key.kind != KeyEventKind::Press {
        return true;
    }
    if key.code == KeyCode::F(2) {
        state.retro = !state.retro;
        return true;
    }
    if let Some(training) = state.training.as_mut() {
        return match training.handle_key(key) {
            TrainAction::Continue => true,
            TrainAction::BackToCourse => {
                state.training = None;
                true
            }
            TrainAction::Quit => false,
        };
    }
    match state.screen {
        Screen::List => match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                if !state.courses.is_empty() {
                    state.selected = (state.selected + 1).min(state.courses.len() - 1);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if state.selected > 0 {
                    state.selected -= 1;
                }
            }
            KeyCode::Enter => {
                if state.selected < state.courses.len() {
                    state.screen = Screen::Detail;
                }
            }
            KeyCode::Char('i') => {
                state.screen = Screen::InstallInput;
                state.install_input.clear();
            }
            KeyCode::Char('t') => state.retro = !state.retro,
            KeyCode::Char('q') => return false,
            _ => {}
        },
        Screen::Detail => match key.code {
            KeyCode::Esc | KeyCode::Enter => {
                state.screen = Screen::List;
            }
            KeyCode::Char('r') => {
                if let Some(c) = state.selected_course().cloned() {
                    state.training = Some(Training::new(c));
                }
            }
            KeyCode::Char('u') => {
                if let Some(c) = state.selected_course().cloned() {
                    match update_course(&c.id) {
                        Ok(updated) => {
                            state.courses = load_courses();
                            state.output = Some(format!("Updated: {}\n", updated.title));
                        }
                        Err(e) => state.output = Some(format!("Update failed: {e}\n")),
                    }
                }
            }
            KeyCode::Char('d') => {
                if let Some(c) = state.selected_course() {
                    state.pending_uninstall = c.id.clone();
                    state.screen = Screen::ConfirmUninstall;
                }
            }
            KeyCode::Char('t') => state.retro = !state.retro,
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
                            state.courses = load_courses();
                            state.selected = 0;
                            state.output = Some(format!(
                                "Installed {} course(s) from {}.\n",
                                added.len(),
                                input
                            ));
                        }
                        Err(e) => {
                            state.output = Some(format!("Install failed: {e}\n"));
                        }
                    }
                }
            }
            KeyCode::Esc => {
                state.screen = Screen::List;
            }
            KeyCode::Backspace => {
                state.install_input.pop();
            }
            KeyCode::Char(c) => state.install_input.push(c),
            _ => {}
        },
        Screen::ConfirmUninstall => match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                let id = std::mem::take(&mut state.pending_uninstall);
                match uninstall_course(&id) {
                    Ok(c) => {
                        state.courses = load_courses();
                        if state.selected >= state.courses.len() && !state.courses.is_empty() {
                            state.selected = state.courses.len() - 1;
                        }
                        state.output = Some(format!("Uninstalled: {}\n", c.title));
                    }
                    Err(e) => state.output = Some(format!("Uninstall failed: {e}\n")),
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
    let mut s = String::from("Installed courses:\n");
    if state.courses.is_empty() {
        s.push_str("No courses. Use 'i' to install one.\n");
    }
    for (i, c) in state.courses.iter().enumerate() {
        let marker = if i == state.selected { ">" } else { " " };
        s.push_str(&format!("{marker}) {} — {}\n", c.title, first_line(&c.description)));
    }
    s.push_str("Keys: j/k move, Enter select, i install, q quit\n");
    if let Some(out) = &state.output {
        s.push_str(out);
    }
    s
}

fn detail_text(state: &AppState) -> String {
    let mut s = String::new();
    if let Some(c) = state.selected_course() {
        s.push_str(&format!("Course: {}\n", c.id));
        s.push_str(&format!("Title: {}\n", c.title));
        s.push_str(&format!("Description: {}\n", first_line(&c.description)));
        s.push_str(&format!("GitHub: {}\n", c.github.as_deref().unwrap_or("-")));
        s.push_str(&format!("Path: {}\n", c.path.as_deref().unwrap_or("-")));
        s.push_str(&format!(
            "Language: {}\n",
            c.language.as_deref().unwrap_or("-")
        ));
        s.push_str(&format!("Lessons: {}\n", c.lessons.len()));
        if !c.lessons.is_empty() {
            for (i, lesson) in c.lessons.iter().enumerate() {
                s.push_str(&format!("  {}. {}\n", i + 1, lesson.title));
            }
        }
        s.push_str("Keys: j/k move, Esc back, r run, u update, d uninstall, F2 retro, q quit\n");
    } else {
        s.push_str("No course selected.\n");
    }
    if let Some(out) = &state.output {
        s.push('\n');
        s.push_str(out);
    }
    s
}

fn render(state: &AppState, frame: &mut ratatui::Frame) {
    let text = if let Some(training) = &state.training {
        training.render_text()
    } else {
        match &state.screen {
            Screen::List => list_text(state),
            Screen::Detail => detail_text(state),
            Screen::InstallInput => {
                format!(
                    "Install from repo, URL or local archive:\n{}\n\nKeys: type, Enter confirm, Esc cancel\n",
                    state.install_input
                )
            }
            Screen::ConfirmUninstall => {
                format!(
                    "Uninstall course '{}'? Its lessons and local data will be removed.\n\nKeys: y/Enter confirm, n/Esc cancel\n",
                    state.pending_uninstall
                )
            }
        }
    };
    draw_text(frame, &text, state.retro);
}

fn draw_text(frame: &mut ratatui::Frame, text: &str, retro: bool) {
    let area = frame.area();
    if !retro {
        let paragraph = Paragraph::new(text.to_string()).wrap(Wrap { trim: false });
        frame.render_widget(paragraph, area);
        return;
    }
    let height = area.height.min(area.width * 3 / 4).max(3).min(area.height);
    let width = (height * 4 / 3).min(area.width).max(3);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    let rect = Rect::new(x, y, width, height);
    let bg = Color::Rgb(12, 24, 84);
    let fg = Color::Rgb(240, 228, 170);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(240, 200, 90)).bg(bg))
        .title(" ČST · read4speed ")
        .style(Style::default().bg(bg).fg(fg));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let paragraph = Paragraph::new(text.to_string())
        .wrap(Wrap { trim: false })
        .style(Style::default().bg(bg).fg(fg));
    frame.render_widget(paragraph, inner);
}

fn run_tui(initial: Option<Course>, retro: bool) {
    let mut terminal = match ratatui::try_init() {
        Ok(t) => t,
        Err(_) => return,
    };
    let mut state = AppState::new(retro);
    if let Some(course) = initial {
        if let Some(idx) = state.courses.iter().position(|c| c.id == course.id) {
            state.selected = idx;
        }
        state.screen = Screen::Detail;
        state.training = Some(Training::new(course));
    }

    loop {
        if let Err(e) = terminal.draw(|f| render(&state, f)) {
            eprintln!("draw error: {e}");
            break;
        }
        let timeout = state
            .training
            .as_ref()
            .and_then(|t| t.poll_timeout());
        if let Some(timeout) = timeout {
            match event::poll(timeout) {
                Ok(true) => match event::read() {
                    Ok(Event::Key(key)) => {
                        if !handle_key(&mut state, key) {
                            break;
                        }
                    }
                    Ok(_) => {}
                    Err(_) => break,
                },
                Ok(false) => {}
                Err(_) => break,
            }
            if let Some(training) = state.training.as_mut() {
                training.tick();
            }
        } else {
            match event::read() {
                Ok(Event::Key(key)) => {
                    if !handle_key(&mut state, key) {
                        break;
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
    }

    ratatui::restore();
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

fn main() {
    let raw_args: Vec<String> = env::args().collect();
    let retro = raw_args.iter().any(|a| a == "--retro");
    let args: Vec<String> = raw_args.into_iter().filter(|a| a != "--retro").collect();

    if args.len() < 2 {
        // No command: open the TUI when stdin is a terminal, otherwise show help.
        if std::io::stdin().is_terminal() {
            run_tui(None, retro);
        } else {
            print_help();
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
            println!("Installing course from: {source}");
            match install_from_source(source) {
                Ok(courses) => {
                    if courses.is_empty() {
                        println!("No new courses installed from {source} (already installed or built-in).");
                    } else {
                        println!("Installed {} course(s) from {source}.", courses.len());
                        for c in &courses {
                            println!("  {} — {}", c.id, c.title);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Install failed: {e}");
                }
            }
        }
        "update" => {
            let target = args.get(2).map(|s| s.as_str());
            let target_id = target.map(|t| {
                find_course(t).map(|c| c.id).unwrap_or_else(|| t.to_string())
            });
            let results = update_courses(target_id.as_deref());
            if results.is_empty() {
                println!("No installed courses to update.");
            }
            for (id, result) in results {
                match result {
                    Ok(c) => println!("Updated: {} ({})", c.title, id),
                    Err(e) => eprintln!("Update failed for {id}: {e}"),
                }
            }
        }
        "uninstall" => {
            if args.len() < 3 {
                eprintln!("Usage: read4speed uninstall <course-id-or-number>");
                return;
            }
            let arg = &args[2];
            let id = find_course(arg).map(|c| c.id).unwrap_or_else(|| arg.clone());
            match uninstall_course(&id) {
                Ok(c) => println!("Uninstalled: {} ({})", c.title, c.id),
                Err(e) => eprintln!("Uninstall failed: {e}"),
            }
        }
        "run" => {
            if args.len() < 3 {
                eprintln!("Usage: read4speed run <course-id-or-number>");
                return;
            }
            let arg = &args[2];
            match find_course(arg) {
                Some(c) => {
                    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                        run_tui(Some(c), retro);
                    } else {
                        print!("{}", run_course(&c));
                        for (i, lesson) in c.lessons.iter().enumerate() {
                            println!("  {}. {}", i + 1, lesson.title);
                        }
                    }
                }
                None => {
                    eprintln!("Course not found. Use 'list' to see available courses.");
                }
            }
        }
        "help" | "--help" | "-h" => {
            print_help();
        }
        _ => {
            print_help();
        }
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
        assert!(out.contains("Running course: First course"));
        assert!(out.contains("Description: First description"));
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
            retro: false,
        };
        assert!(matches!(state.screen, Screen::List));
        assert!(list_text(&state).contains("First course"));

        assert!(handle_key(&mut state, key(KeyCode::Char('j'))));
        assert_eq!(state.selected, 1);

        assert!(handle_key(&mut state, key(KeyCode::Enter)));
        assert!(matches!(state.screen, Screen::Detail));
        assert!(detail_text(&state).contains("Course: second"));
        assert!(detail_text(&state).contains("Second course"));

        assert!(handle_key(&mut state, key(KeyCode::Char('r'))));
        assert!(state.training.is_some());
        assert!(handle_key(&mut state, key(KeyCode::Esc)));
        assert!(state.training.is_none());
        assert!(matches!(state.screen, Screen::Detail));

        assert!(handle_key(&mut state, key(KeyCode::F(2))));
        assert!(state.retro);
        assert!(handle_key(&mut state, key(KeyCode::F(2))));
        assert!(!state.retro);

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
            retro: false,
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
