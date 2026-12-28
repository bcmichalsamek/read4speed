use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{Course, Progress, validate_course};

pub const BUILTIN_COURSES_JSON: &str = include_str!("../builtin/kurs_rychleho_cteni.json");

/// Courses shipped with the binary. They are always available even without
/// `~/.read4speed/courses.json`.
pub fn builtin_courses() -> Vec<Course> {
    parse_courses(BUILTIN_COURSES_JSON).unwrap_or_default()
}

pub fn progress_path() -> PathBuf {
    data_dir().join("progress.json")
}

pub fn load_progress_from(path: &Path) -> Progress {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn load_progress() -> Progress {
    load_progress_from(&progress_path())
}

pub fn save_progress_to(path: &Path, progress: &Progress) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(progress).unwrap_or_default();
    fs::write(path, json)
}

pub fn save_progress(progress: &Progress) -> io::Result<()> {
    save_progress_to(&progress_path(), progress)
}

fn home_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("READ4SPEED_HOME") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    #[cfg(target_os = "windows")]
    {
        PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default())
    }
    #[cfg(not(target_os = "windows"))]
    {
        PathBuf::from(std::env::var("HOME").unwrap_or_default())
    }
}

pub fn data_dir() -> PathBuf {
    home_dir().join(".read4speed")
}

pub fn data_path() -> PathBuf {
    data_dir().join("courses.json")
}

/// Parse either an array of courses (the `courses.json` format) or one object.
pub fn parse_courses(content: &str) -> Result<Vec<Course>, String> {
    let value: serde_json::Value =
        serde_json::from_str(content).map_err(|e| format!("invalid JSON: {e}"))?;
    let courses: Vec<Course> = match value {
        serde_json::Value::Array(_) => serde_json::from_value(value)
            .map_err(|e| format!("invalid course list: {e}"))?,
        serde_json::Value::Object(_) => {
            let course: Course =
                serde_json::from_value(value).map_err(|e| format!("invalid course: {e}"))?;
            vec![course]
        }
        _ => return Err("courses.json must contain an array or one object".to_string()),
    };
    for course in &courses {
        validate_course(course)?;
    }
    Ok(courses)
}

pub fn load_courses_from(path: &Path) -> Vec<Course> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| parse_courses(&s).ok())
        .unwrap_or_default()
}

pub fn load_courses() -> Vec<Course> {
    let mut courses = builtin_courses();
    for course in load_courses_from(&data_path()) {
        if !courses.iter().any(|c| c.id == course.id) {
            courses.push(course);
        }
    }
    courses
}

pub fn save_courses_to(path: &Path, courses: &[Course]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(courses).unwrap_or_default();
    fs::write(path, json)
}

pub fn save_courses(courses: &[Course]) {
    let _ = save_courses_to(&data_path(), courses);
}

/// Recursively find a file by name under a directory.
pub fn find_file_recursive(dir: &Path, name: &str) -> Option<PathBuf> {
    if dir.is_file() {
        if dir.file_name().map(|f| f == name).unwrap_or(false) {
            return Some(dir.to_path_buf());
        }
        return None;
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(found) = find_file_recursive(&path, name) {
                return Some(found);
            }
        }
    }
    None
}

/// Temporary directory removed on drop.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new(prefix: &str) -> io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("{prefix}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(Self { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn io_err(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::Other, msg)
}

fn read_courses_from_dir(dir: &Path, source: &str) -> io::Result<Vec<Course>> {
    let courses_json_path = find_file_recursive(dir, "courses.json")
        .ok_or_else(|| io_err(format!("courses.json not found in {source}")))?;
    let content = fs::read_to_string(&courses_json_path).map_err(|e| io_err(e.to_string()))?;
    parse_courses(&content).map_err(io_err)
}

/// Clone a repo (GitHub URL or local path) and merge its courses.json into the local data.
pub fn install_from_git(repo: &str) -> io::Result<Vec<Course>> {
    let url = if repo.contains("://") || repo.starts_with('/') || repo.starts_with('.') {
        repo.to_string()
    } else {
        format!("https://github.com/{repo}.git")
    };

    let tmp = TempDir::new("read4speed-install")?;
    let status = std::process::Command::new("git")
        .args(["clone", "--depth", "1", &url])
        .arg(tmp.path())
        .status()
        .map_err(|e| io_err(e.to_string()))?;
    if !status.success() {
        return Err(io_err(format!("git clone failed for {repo}")));
    }

    let mut fetched = read_courses_from_dir(tmp.path(), repo)?;
    for c in fetched.iter_mut() {
        c.installed = true;
        c.path = Some(repo.to_string());
    }

    let mut courses = load_courses();
    for c in fetched.iter() {
        if !courses.iter().any(|x| x.id == c.id) {
            courses.push(c.clone());
        }
    }
    save_courses(&courses);
    Ok(fetched)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_accepts_array_and_single_object() {
        let array = r#"[{"id":"a","title":"A","description":"D"}]"#;
        let one = r#"{"id":"b","title":"B","description":"D"}"#;
        assert_eq!(parse_courses(array).unwrap()[0].id, "a");
        assert_eq!(parse_courses(one).unwrap()[0].id, "b");
        assert!(parse_courses("null").is_err());
    }

    #[test]
    fn parse_rejects_invalid_question_index() {
        let json = r#"[{
            "id":"a","title":"A","description":"D",
            "lessons":[{
                "id":"l","title":"L",
                "reading":{"text":"x","questions":[{"prompt":"q","options":["a"],"answer":5}]}
            }]
        }]"#;
        assert!(parse_courses(json).is_err());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let tmp = TempDir::new("read4speed-test").unwrap();
        let path = tmp.path().join("courses.json");
        let courses = vec![Course {
            id: "a".into(),
            title: "A".into(),
            description: "D".into(),
            language: None,
            github: None,
            installed: true,
            path: None,
            lessons: vec![],
        }];
        save_courses_to(&path, &courses).unwrap();
        assert_eq!(load_courses_from(&path), courses);
    }
}
