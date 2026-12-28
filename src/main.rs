use std::env;
use std::path::PathBuf;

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

/// Print help
fn print_help() {
    eprintln!("read4speed - Speed reading course manager");
    eprintln!("Usage:");
    eprintln!("  read4speed                Show this help");
    eprintln!("  read4speed list           List installed courses");
    eprintln!("  read4speed install REPO   Install course from GitHub (owner/repo)");
    eprintln!("  read4speed run ID         Run a course by ID");
}

/// Main entry point
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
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
                        c.description.lines().next().unwrap_or("").trim()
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
            // TODO: clone from GitHub, parse courses.json, merge, save
            // For now: just add a placeholder course if not already present
            let mut courses = load_courses();
            let new_id = format!("gh_{}", repo.replace('/', "_"));
            if !courses.iter().any(|c| c.id == new_id) {
                courses.push(Course {
                    id: new_id,
                    title: repo.to_string(),
                    description: format!("Course from GitHub: {repo}"),
                    github: Some(repo.clone()),
                    installed: true,
                    path: None,
                });
                save_courses(&courses);
            }
            println!("Course installed. Use 'list' to see it.");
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
                    println!("Running course: {}", c.title);
                    println!("Description: {}", c.description);
                    // TODO: load and run course exercises from path or GitHub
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