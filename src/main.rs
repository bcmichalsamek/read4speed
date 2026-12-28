use std::env;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::widgets::Paragraph;
use serde::{Deserialize, Serialize};

/// Course data structure — minimal description lang/database
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Course {
    id: String,
    title: String,
    description: String,
    github: Option<String>,
    installed: bool,
    path: Option<String>,
}

/// Path for course data: ~/.read4speed/courses.json
fn data_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    #[cfg(not(target_os = "windows"))]
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join(".read4speed").join("courses.json")
}

fn ensure_data_dir() {
    if let Some(parent) = data_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
}

fn load_courses() -> Vec<Course> {
    if let Ok(data) = std::fs::read_to_string(data_path()) {
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        vec![]
    }
}

fn save_courses(courses: &[Course]) {
    ensure_data_dir();
    if let Some(p) = data_path().parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::write(&data_path(), serde_json::to_string_pretty(courses).unwrap_or_default());
}

/// Recursively find a file by name under a directory.
fn find_file_recursive(dir: &Path, name: &str) -> Option<PathBuf> {
    if dir.is_file() {
        if dir.file_name().map(|f| f == name).unwrap_or(false) {
            return Some(dir.to_path_buf());
        }
        return None;
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(found) = find_file_recursive(&path, name) {
                return Some(found);
            }
        }
    }
    None
}

/// Clone a repo (GitHub URL or local path) and merge its courses.json into the local data.
fn install_from_git(repo: &str) -> io::Result<Vec<Course>> {
    // Determine URL: if it looks like a path, use as-is; otherwise assume owner/repo on GitHub.
    let url = if repo.contains("://") || repo.starts_with('/') || repo.starts_with('.') {
        repo.to_string()
    } else {
        format!("https://github.com/{repo}.git")
    };

    // Create a unique temp directory for the clone
    let tmp = std::env::temp_dir().join(format!("read4speed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);

    // Clone
    let status = std::process::Command::new("git")
        .args(["clone", "--depth", "1", &url])
        .arg(&tmp)
        .status()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    if !status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(io::Error::new(io::ErrorKind::Other, format!("git clone failed for {repo}")));
    }

    // Find courses.json in the cloned repo
    let courses_json_path = match find_file_recursive(&tmp, "courses.json") {
        Some(p) => p,
        None => {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(io::Error::new(io::ErrorKind::Other, format!("courses.json not found in {repo}")));
        }
    };

    // Parse courses.json (expect a JSON array of Course objects)
    let content = std::fs::read_to_string(&courses_json_path)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    let mut fetched: Vec<Course> = serde_json::from_str(&content)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("failed to parse courses.json: {e}")))?;

    // Mark courses as installed and set their source repo
    for c in fetched.iter_mut() {
        c.installed = true;
        c.path = Some(repo.to_string());
    }

    // Merge into local data (dedup by id, keep first occurrence)
    let mut courses = load_courses();
    for c in fetched {
        if !courses.iter().any(|x| x.id == c.id) {
            courses.push(c);
        }
    }
    save_courses(&courses);

    // Cleanup
    let _ = std::fs::remove_dir_all(&tmp);

    Ok(courses)
}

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

/// Print help
fn print_help() {
    eprintln!("read4speed - Speed reading course manager");
    eprintln!("Usage:");
    eprintln!("  read4speed                Show this help (or open TUI when stdin is a terminal)");
    eprintln!("  read4speed list           List installed courses");
    eprintln!("  read4speed install REPO   Install course from GitHub (owner/repo) or local path");
    eprintln!("  read4speed run ID         Run a course by ID or number");
}

// ---------------------------------------------------------------------------
// Terminal UI (TUI)
// ---------------------------------------------------------------------------

enum Screen {
    List,
    Detail,
    InstallInput,
}

struct AppState {
    courses: Vec<Course>,
    selected: usize,
    screen: Screen,
    install_input: String,
    output: Option<String>,
}

impl AppState {
    fn new() -> Self {
        AppState {
            courses: load_courses(),
            selected: 0,
            screen: Screen::List,
            install_input: String::new(),
            output: None,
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
            KeyCode::Char('q') => return false,
            _ => {}
        },
        Screen::Detail => match key.code {
            KeyCode::Esc | KeyCode::Enter => {
                state.screen = Screen::List;
            }
            KeyCode::Char('r') => {
                if let Some(c) = state.selected_course() {
                    state.output = Some(run_course(c));
                }
            }
            KeyCode::Char('q') => return false,
            _ => {}
        },
        Screen::InstallInput => match key.code {
            KeyCode::Enter => {
                let input = std::mem::take(&mut state.install_input);
                state.screen = Screen::List;
                if !input.is_empty() {
                    match install_from_git(&input) {
                        Ok(_) => {
                            state.courses = load_courses();
                            state.selected = 0;
                            state.output = None;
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
        s.push_str("Keys: j/k move, Esc back, r run, q quit\n");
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
    let text = match &state.screen {
        Screen::List => list_text(state),
        Screen::Detail => detail_text(state),
        Screen::InstallInput => {
            format!("Install from repo (owner/repo or local path):\n{}\n\nKeys: type, Enter confirm, Esc cancel\n", state.install_input)
        }
    };
    frame.render_widget(Paragraph::new(text), frame.area());
}

fn run_tui() {
    let mut terminal = match ratatui::try_init() {
        Ok(t) => t,
        Err(_) => return,
    };
    let mut state = AppState::new();

    loop {
        if let Err(e) = terminal.draw(|f| render(&state, f)) {
            eprintln!("draw error: {e}");
            break;
        }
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

    ratatui::restore();
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        // No command: open the TUI when stdin is a terminal, otherwise show help.
        if std::io::stdin().is_terminal() {
            run_tui();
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
                eprintln!("Usage: read4speed install <owner/repo>");
                return;
            }
            let repo = &args[2];
            println!("Installing course from GitHub: {repo}");
            match install_from_git(repo) {
                Ok(courses) => {
                    println!("Installed {} course(s) from {repo}.", courses.len());
                    println!("Course installed. Use 'list' to see it.");
                }
                Err(e) => {
                    eprintln!("Install failed: {e}");
                }
            }
        }
        "run" => {
            if args.len() < 3 {
                eprintln!("Usage: read4speed run <course-id-or-number>");
                return;
            }
            let arg = &args[2];
            let courses = load_courses();
            let course = if arg.parse::<usize>().ok().is_some() {
                // It's a number, select by index
                let idx = arg.parse::<usize>().unwrap_or(0).saturating_sub(1);
                courses.get(idx).cloned()
            } else {
                // Search by ID
                courses.iter().find(|c| c.id == *arg).cloned()
            };
            match course {
                Some(c) => {
                    print!("{}", run_course(&c));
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
                github: Some("owner/repo".into()),
                installed: true,
                path: None,
            },
            Course {
                id: "second".into(),
                title: "Second course".into(),
                description: "Second description".into(),
                github: None,
                installed: true,
                path: None,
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
            output: None,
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
        assert_eq!(state.output.as_deref(), Some("Running course: Second course\nDescription: Second description\n"));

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
            output: None,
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
