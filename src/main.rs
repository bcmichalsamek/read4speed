use std::env;
use std::io;
use std::path::{Path, PathBuf};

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

/// Clone a repo (GitHub URL or local path) and return parsed courses from its courses.json.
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