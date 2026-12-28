use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Course stored in `~/.read4speed/courses.json`.
///
/// Fields added in v2 (`language`, `lessons`) have serde defaults so old
/// `courses.json` files keep loading.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Course {
    pub id: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub github: Option<String>,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub lessons: Vec<Lesson>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub reading: Option<Reading>,
    #[serde(default)]
    pub exercises: Vec<Exercise>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Reading {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Question {
    pub prompt: String,
    #[serde(default)]
    pub options: Vec<String>,
    /// Zero-based index of the correct option.
    #[serde(default)]
    pub answer: usize,
    #[serde(default)]
    pub explanation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseKind {
    /// Read and confirm with Enter; no answer is checked.
    #[default]
    Practice,
    /// Type the answer; compared case-insensitively after trimming.
    Count,
    /// Pick one numbered option.
    Choice,
    /// Lines of `body` are shown one at a time in a fixed rhythm.
    Blocks,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct MediaItem {
    #[serde(default)]
    pub kind: String, // image, cast
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub caption: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Exercise {
    pub title: String,
    #[serde(default)]
    pub instructions: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub kind: ExerciseKind,
    #[serde(default)]
    pub options: Vec<String>,
    /// Expected answer for `count` exercises.
    #[serde(default)]
    pub answer: Option<String>,
    /// Zero-based correct option for `choice` exercises.
    #[serde(default)]
    pub correct: Option<usize>,
    #[serde(default)]
    pub explanation: Option<String>,
    /// Optional media items (images/casts) shown before answering.
    #[serde(default)]
    pub media: Vec<MediaItem>,
}

/// Persistent training progress in `~/.read4speed/progress.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Progress {
    #[serde(default)]
    pub courses: BTreeMap<String, CourseProgress>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct CourseProgress {
    #[serde(default)]
    pub lessons: BTreeMap<String, LessonProgress>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LessonProgress {
    #[serde(default)]
    pub completed: bool,
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub best_wpm: Option<f64>,
    #[serde(default)]
    pub last_wpm: Option<f64>,
    #[serde(default)]
    pub best_score: Option<u32>,
    #[serde(default)]
    pub last_score: Option<u32>,
}

/// Validate lesson indexes so malformed data does not panic during training.
pub fn validate_course(course: &Course) -> Result<(), String> {
    for lesson in &course.lessons {
        if let Some(reading) = &lesson.reading {
            for (i, q) in reading.questions.iter().enumerate() {
                if q.options.is_empty() || q.answer >= q.options.len() {
                    return Err(format!(
                        "lesson '{}': question {} has invalid answer index",
                        lesson.id,
                        i + 1
                    ));
                }
            }
        }
        for (i, ex) in lesson.exercises.iter().enumerate() {
            if ex.kind == ExerciseKind::Choice {
                match ex.correct {
                    Some(c) if c < ex.options.len() && !ex.options.is_empty() => {}
                    _ => {
                        return Err(format!(
                            "lesson '{}': exercise {} has invalid correct option",
                            lesson.id,
                            i + 1
                        ));
                    }
                }
            }
            if ex.kind == ExerciseKind::Count && ex.answer.is_none() {
                return Err(format!(
                    "lesson '{}': exercise {} is missing answer",
                    lesson.id,
                    i + 1
                ));
            }
        }
    }
    Ok(())
}

pub fn normalize_answer(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Update progress after finishing a lesson. `score` is a percentage (0-100).
pub fn record_attempt(
    progress: &mut Progress,
    course_id: &str,
    lesson_id: &str,
    wpm: Option<f64>,
    score: u32,
) {
    let course = progress.courses.entry(course_id.to_string()).or_default();
    let lesson = course.lessons.entry(lesson_id.to_string()).or_default();
    lesson.completed = true;
    lesson.attempts = lesson.attempts.saturating_add(1);
    lesson.last_score = Some(score);
    lesson.best_score = Some(lesson.best_score.map_or(score, |best| best.max(score)));
    if let Some(wpm) = wpm {
        lesson.last_wpm = Some(wpm);
        lesson.best_wpm = Some(lesson.best_wpm.map_or(wpm, |best| best.max(wpm)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_course_json_defaults_new_fields() {
        let json = r#"[
            {
                "id": "old",
                "title": "Old course",
                "description": "Desc",
                "github": "owner/repo",
                "installed": true,
                "path": null
            }
        ]"#;
        let courses: Vec<Course> = serde_json::from_str(json).unwrap();
        assert_eq!(courses.len(), 1);
        assert_eq!(courses[0].id, "old");
        assert!(courses[0].lessons.is_empty());
        assert_eq!(courses[0].language, None);

        let back = serde_json::to_string(&courses).unwrap();
        let again: Vec<Course> = serde_json::from_str(&back).unwrap();
        assert_eq!(courses, again);
    }

    #[test]
    fn new_course_with_lessons_roundtrips() {
        let course = Course {
            id: "c".into(),
            title: "Course".into(),
            description: "Desc".into(),
            language: Some("cs".into()),
            github: None,
            installed: true,
            path: Some("builtin".into()),
            lessons: vec![Lesson {
                id: "l1".into(),
                title: "Lesson 1".into(),
                summary: "Summary".into(),
                reading: Some(Reading {
                    text: "Text".into(),
                    questions: vec![Question {
                        prompt: "Q?".into(),
                        options: vec!["A".into(), "B".into()],
                        answer: 1,
                        explanation: None,
                    }],
                }),
                exercises: vec![Exercise {
                    title: "Count".into(),
                    instructions: "Count".into(),
                    body: "AAA".into(),
                    kind: ExerciseKind::Count,
                    options: vec![],
                    answer: Some("3".into()),
                    correct: None,
                    explanation: None,
                    media: vec![],
                }],
            }],
        };
        validate_course(&course).unwrap();
        let json = serde_json::to_string(&course).unwrap();
        let back: Course = serde_json::from_str(&json).unwrap();
        assert_eq!(course, back);
    }

    #[test]
    fn progress_records_best_values() {
        let mut p = Progress::default();
        record_attempt(&mut p, "c", "l1", Some(200.0), 50);
        record_attempt(&mut p, "c", "l1", Some(180.0), 80);
        let lp = &p.courses["c"].lessons["l1"];
        assert!(lp.completed);
        assert_eq!(lp.attempts, 2);
        assert_eq!(lp.best_wpm, Some(200.0));
        assert_eq!(lp.last_wpm, Some(180.0));
        assert_eq!(lp.best_score, Some(80));
        assert_eq!(lp.last_score, Some(80));
    }

    #[test]
    fn answer_normalization() {
        assert_eq!(normalize_answer("  Sedm   Slov "), "sedm slov");
    }
}
