use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::i18n::{Config, Lang};
use crate::model::{Course, Progress, validate_course};

pub const BUILTIN_CS_SPEED: &str = include_str!("../builtin/kurs_rychleho_cteni.cs.json");
pub const BUILTIN_EN_SPEED: &str = include_str!("../builtin/kurs_rychleho_cteni.en.json");
pub const BUILTIN_PL_SPEED: &str = include_str!("../builtin/kurs_rychleho_cteni.pl.json");
pub const BUILTIN_SK_SPEED: &str = include_str!("../builtin/kurs_rychleho_cteni.sk.json");

pub const BUILTIN_CS_2026: &str = include_str!("../builtin/rychlocteni_2026.cs.json");
pub const BUILTIN_EN_2026: &str = include_str!("../builtin/rychlocteni_2026.en.json");
pub const BUILTIN_PL_2026: &str = include_str!("../builtin/rychlocteni_2026.pl.json");
pub const BUILTIN_SK_2026: &str = include_str!("../builtin/rychlocteni_2026.sk.json");

pub const BUILTIN_CS_TREK: &str = include_str!("../builtin/star_trek.cs.json");
pub const BUILTIN_EN_TREK: &str = include_str!("../builtin/star_trek.en.json");
pub const BUILTIN_PL_TREK: &str = include_str!("../builtin/star_trek.pl.json");
pub const BUILTIN_SK_TREK: &str = include_str!("../builtin/star_trek.sk.json");

pub const BUILTIN_CS_ATARI: &str = include_str!("../builtin/atari_8bit.cs.json");
pub const BUILTIN_EN_ATARI: &str = include_str!("../builtin/atari_8bit.en.json");
pub const BUILTIN_PL_ATARI: &str = include_str!("../builtin/atari_8bit.pl.json");
pub const BUILTIN_SK_ATARI: &str = include_str!("../builtin/atari_8bit.sk.json");

fn builtin_sources(lang: Lang) -> [&'static str; 4] {
    match lang {
        Lang::Cs => [BUILTIN_CS_SPEED, BUILTIN_CS_2026, BUILTIN_CS_TREK, BUILTIN_CS_ATARI],
        Lang::En => [BUILTIN_EN_SPEED, BUILTIN_EN_2026, BUILTIN_EN_TREK, BUILTIN_EN_ATARI],
        Lang::Pl => [BUILTIN_PL_SPEED, BUILTIN_PL_2026, BUILTIN_PL_TREK, BUILTIN_PL_ATARI],
        Lang::Sk => [BUILTIN_SK_SPEED, BUILTIN_SK_2026, BUILTIN_SK_TREK, BUILTIN_SK_ATARI],
    }
}

/// Courses shipped with the binary. They are always available even without
/// `~/.read4speed/courses.json`.
pub fn builtin_courses_for_lang(lang: Lang) -> Vec<Course> {
    let mut out = Vec::new();
    for src in builtin_sources(lang) {
        for c in parse_courses(src).unwrap_or_default() {
            if !out.iter().any(|x: &Course| x.id == c.id) {
                out.push(c);
            }
        }
    }
    out
}

pub fn builtin_courses() -> Vec<Course> {
    builtin_courses_for_lang(Lang::Cs)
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

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn load_config() -> Config {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(config: &Config) -> io::Result<()> {
    if let Some(parent) = config_path().parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(config_path(), serde_json::to_string_pretty(config).unwrap_or_default())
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

pub fn load_stored_courses() -> Vec<Course> {
    load_courses_from(&data_path())
}

pub fn load_courses() -> Vec<Course> {
    load_courses_for_lang(Lang::Cs)
}

pub fn load_courses_for_lang(lang: Lang) -> Vec<Course> {
    let mut courses = builtin_courses_for_lang(lang);
    // fallback to Czech builtins if some ids missing
    for c in builtin_courses_for_lang(Lang::Cs) {
        if !courses.iter().any(|x| x.id == c.id) {
            courses.push(c);
        }
    }
    for course in load_stored_courses() {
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

fn is_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

fn is_archive_name(s: &str) -> bool {
    let lower = s.to_lowercase();
    lower.ends_with(".zip")
        || lower.ends_with(".tar")
        || lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
}

fn parse_json_content(content: &str) -> io::Result<Vec<Course>> {
    parse_courses(content).map_err(io_err)
}

fn download_url(url: &str, out: &Path) -> io::Result<()> {
    let curl = Command::new("curl")
        .args(["-fsSL", "--max-time", "120", "-o"])
        .arg(out)
        .arg(url)
        .status();
    if let Ok(status) = curl {
        if status.success() {
            return Ok(());
        }
    }
    let wget = Command::new("wget")
        .args(["-q", "-T", "120", "-O"])
        .arg(out)
        .arg(url)
        .status();
    if let Ok(status) = wget {
        if status.success() {
            return Ok(());
        }
    }
    #[cfg(target_os = "windows")]
    {
        let escaped_url = url.replace('\'', "''");
        let escaped_out = out.to_string_lossy().replace('\'', "''");
        let script = format!(
            "Invoke-WebRequest -UseBasicParsing -Uri '{escaped_url}' -OutFile '{escaped_out}'"
        );
        if let Ok(status) = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .status()
        {
            if status.success() {
                return Ok(());
            }
        }
    }
    Err(io_err(format!(
        "nepodařilo se stáhnout {url} (chybí curl, wget nebo powershell)"
    )))
}

fn extract_archive(archive: &Path, dest: &Path) -> io::Result<()> {
    let mut file = File::open(archive)?;
    let mut magic = [0u8; 4];
    let n = file.read(&mut magic)?;
    drop(file);
    if n >= 2 && magic[0] == 0x1f && magic[1] == 0x8b {
        let decoder = flate2::read::GzDecoder::new(File::open(archive)?);
        let mut tar = tar::Archive::new(decoder);
        tar.unpack(dest)
            .map_err(|e| io_err(format!("nepodařilo se rozbalit tar.gz: {e}")))?;
        return Ok(());
    }
    if n >= 2 && &magic[..2] == b"PK" {
        let file = File::open(archive)?;
        let mut zip = zip::ZipArchive::new(file)
            .map_err(|e| io_err(format!("nepodařilo se otevřít zip: {e}")))?;
        for i in 0..zip.len() {
            let mut entry = zip
                .by_index(i)
                .map_err(|e| io_err(format!("chyba zip položky: {e}")))?;
            let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let out = dest.join(rel);
            if entry.is_dir() {
                fs::create_dir_all(&out)?;
            } else {
                if let Some(parent) = out.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut outfile = File::create(&out)?;
                io::copy(&mut entry, &mut outfile)?;
            }
        }
        return Ok(());
    }
    let file = File::open(archive)?;
    let mut tar = tar::Archive::new(file);
    tar.unpack(dest)
        .map_err(|e| io_err(format!("nepodporovaný archiv nebo poškozený tar: {e}")))?;
    Ok(())
}

fn fetch_from_local_file(path: &Path, source: &str) -> io::Result<Vec<Course>> {
    let mut file = File::open(path)?;
    let mut prefix = Vec::new();
    file.by_ref().take(512).read_to_end(&mut prefix)?;
    drop(file);
    let trimmed = prefix
        .iter()
        .copied()
        .skip_while(|b| b.is_ascii_whitespace())
        .collect::<Vec<u8>>();
    if trimmed.first() == Some(&b'{') || trimmed.first() == Some(&b'[') {
        let content = fs::read_to_string(path).map_err(|e| io_err(e.to_string()))?;
        return parse_json_content(&content);
    }
    let tmp = TempDir::new("read4speed-extract")?;
    extract_archive(path, tmp.path())?;
    read_courses_from_dir(tmp.path(), source)
}

/// Fetch courses from a directory, local archive/JSON file, HTTP(S) URL or git repo.
pub fn fetch_source(source: &str) -> io::Result<Vec<Course>> {
    let src = source.trim();
    if src.is_empty() {
        return Err(io_err("zdroj nesmí být prázdný".to_string()));
    }
    if is_url(src) {
        let tmp = TempDir::new("read4speed-url")?;
        let file = tmp.path().join("download.bin");
        download_url(src, &file)?;
        let mut fetched = fetch_from_local_file(&file, src)?;
        for c in &mut fetched {
            c.installed = true;
            c.path = Some(src.to_string());
        }
        return Ok(fetched);
    }
    let path = Path::new(src);
    if path.exists() {
        let stored = fs::canonicalize(path)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| src.to_string());
        let mut fetched = if path.is_dir() {
            read_courses_from_dir(path, &stored)?
        } else {
            fetch_from_local_file(path, &stored)?
        };
        for c in &mut fetched {
            c.installed = true;
            c.path = Some(stored.clone());
        }
        return Ok(fetched);
    }
    if is_archive_name(src) {
        return Err(io_err(format!("soubor neexistuje: {src}")));
    }
    let repo = src;
    let url = if repo.contains("://") || repo.starts_with('/') || repo.starts_with('.') {
        repo.to_string()
    } else {
        format!("https://github.com/{repo}.git")
    };
    let tmp = TempDir::new("read4speed-install")?;
    let dest = tmp.path().join("repo");
    let status = Command::new("git")
        .args(["clone", "--depth", "1", &url])
        .arg(&dest)
        .status()
        .map_err(|e| io_err(format!("spuštění gitu se nezdařilo: {e}")))?;
    if !status.success() {
        return Err(io_err(format!("git clone selhal pro {repo}")));
    }
    let mut fetched = read_courses_from_dir(&dest, repo)?;
    for c in &mut fetched {
        c.installed = true;
        c.path = Some(repo.to_string());
    }
    Ok(fetched)
}

fn install_into(stored_path: &Path, source: &str) -> io::Result<Vec<Course>> {
    let fetched = fetch_source(source)?;
    let mut stored = load_courses_from(stored_path);
    let builtin_ids: Vec<String> = builtin_courses().into_iter().map(|c| c.id).collect();
    let mut added = Vec::new();
    for course in fetched {
        if builtin_ids.iter().any(|id| id == &course.id) {
            continue;
        }
        if !stored.iter().any(|c| c.id == course.id) {
            stored.push(course.clone());
            added.push(course);
        }
    }
    save_courses_to(stored_path, &stored)?;
    Ok(added)
}

/// Install a course from a GitHub repo, URL, archive or local path and merge it.
pub fn install_from_source(source: &str) -> io::Result<Vec<Course>> {
    install_into(&data_path(), source)
}

fn update_in(stored_path: &Path, course_id: &str) -> Result<Course, String> {
    if builtin_courses().iter().any(|c| c.id == course_id) {
        return Err("vestavěný kurz se neaktualizuje".to_string());
    }
    let mut stored = load_courses_from(stored_path);
    let idx = stored
        .iter()
        .position(|c| c.id == course_id)
        .ok_or_else(|| format!("kurz '{course_id}' není nainstalovaný"))?;
    let source = stored[idx]
        .path
        .clone()
        .or_else(|| stored[idx].github.clone())
        .ok_or_else(|| format!("kurz '{course_id}' nemá uvedený zdroj"))?;
    let fetched = fetch_source(&source).map_err(|e| e.to_string())?;
    let updated = fetched
        .into_iter()
        .find(|c| c.id == course_id)
        .ok_or_else(|| format!("zdroj {source} už neobsahuje kurz {course_id}"))?;
    stored[idx] = updated;
    save_courses_to(stored_path, &stored).map_err(|e| e.to_string())?;
    Ok(stored[idx].clone())
}

pub fn update_course(course_id: &str) -> Result<Course, String> {
    update_in(&data_path(), course_id)
}

pub fn update_courses(target: Option<&str>) -> Vec<(String, Result<Course, String>)> {
    match target {
        Some(id) => vec![(id.to_string(), update_course(id))],
        None => load_stored_courses()
            .into_iter()
            .map(|c| {
                let result = update_course(&c.id);
                (c.id, result)
            })
            .collect(),
    }
}

fn uninstall_from(stored_path: &Path, course_id: &str) -> Result<Course, String> {
    if builtin_courses().iter().any(|c| c.id == course_id) {
        return Err("vestavěný kurz nelze odinstalovat".to_string());
    }
    let mut stored = load_courses_from(stored_path);
    let idx = stored
        .iter()
        .position(|c| c.id == course_id)
        .ok_or_else(|| format!("kurz '{course_id}' není nainstalovaný"))?;
    let removed = stored.remove(idx);
    save_courses_to(stored_path, &stored).map_err(|e| e.to_string())?;
    Ok(removed)
}

pub fn uninstall_course(course_id: &str) -> Result<Course, String> {
    uninstall_from(&data_path(), course_id)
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

    fn course_json(id: &str, title: &str) -> String {
        format!(
            r#"[{{"id":"{id}","title":"{title}","description":"Testovací kurz"}}]"#
        )
    }

    fn make_source_dir(base: &Path, id: &str, title: &str) -> PathBuf {
        let src = base.join("src-repo");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("courses.json"), course_json(id, title)).unwrap();
        src
    }

    fn make_zip(zip_path: &Path, src: &Path) {
        let file = File::create(zip_path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options =
            zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        writer
            .start_file("repo/courses.json", options)
            .unwrap();
        io::Write::write_all(
            &mut writer,
            fs::read(src.join("courses.json")).unwrap().as_slice(),
        )
        .unwrap();
        writer.finish().unwrap();
    }

    fn make_targz(tgz_path: &Path, src: &Path) {
        let file = File::create(tgz_path).unwrap();
        let enc = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(enc);
        builder.append_dir_all("repo", src).unwrap();
        let enc = builder.into_inner().unwrap();
        enc.finish().unwrap();
    }

    #[test]
    fn install_update_uninstall_from_zip() {
        let tmp = TempDir::new("read4speed-archive").unwrap();
        let data = tmp.path().join("data").join("courses.json");
        let src = make_source_dir(tmp.path(), "zip-course", "Zip One");
        let zip_path = tmp.path().join("course.zip");
        make_zip(&zip_path, &src);

        let added = install_into(&data, zip_path.to_str().unwrap()).unwrap();
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].id, "zip-course");
        assert_eq!(added[0].path.as_deref(), Some(zip_path.to_str().unwrap()));
        let again = install_into(&data, zip_path.to_str().unwrap()).unwrap();
        assert!(again.is_empty());
        assert_eq!(load_courses_from(&data).len(), 1);

        fs::write(src.join("courses.json"), course_json("zip-course", "Zip Two")).unwrap();
        make_zip(&zip_path, &src);
        let updated = update_in(&data, "zip-course").unwrap();
        assert_eq!(updated.title, "Zip Two");

        let removed = uninstall_from(&data, "zip-course").unwrap();
        assert_eq!(removed.id, "zip-course");
        assert!(load_courses_from(&data).is_empty());
    }

    #[test]
    fn fetch_from_targz_and_json() {
        let tmp = TempDir::new("read4speed-targz").unwrap();
        let src = make_source_dir(tmp.path(), "tar-course", "Tar Course");
        let tgz = tmp.path().join("course.tar.gz");
        make_targz(&tgz, &src);
        let fetched = fetch_source(tgz.to_str().unwrap()).unwrap();
        assert_eq!(fetched.len(), 1);
        assert_eq!(fetched[0].id, "tar-course");

        let json_path = tmp.path().join("single.json");
        fs::write(&json_path, course_json("json-course", "Json Course")).unwrap();
        let fetched = fetch_source(json_path.to_str().unwrap()).unwrap();
        assert_eq!(fetched[0].id, "json-course");

        let dir_source = tmp.path().join("direct-dir");
        fs::create_dir_all(&dir_source).unwrap();
        fs::write(dir_source.join("courses.json"), course_json("dir-course", "Dir")).unwrap();
        let fetched = fetch_source(dir_source.to_str().unwrap()).unwrap();
        assert_eq!(fetched[0].id, "dir-course");
    }

    #[test]
    fn builtin_cannot_be_uninstalled() {
        assert!(uninstall_from(Path::new("/nonexistent/courses.json"), "kurs-rychleho-cteni").is_err());
        assert!(update_in(Path::new("/nonexistent/courses.json"), "kurs-rychleho-cteni").is_err());
    }
}
