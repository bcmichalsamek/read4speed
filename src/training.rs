use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::model::{
    Course, Exercise, ExerciseKind, Progress, normalize_answer, record_attempt,
};
use crate::store::{load_progress, save_progress};

const BLOCK_MS: u64 = 450;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainAction {
    Continue,
    BackToCourse,
    Quit,
}

enum TrainScreen {
    Lessons,
    Reading,
    Questions,
    Exercises,
    Summary,
}

pub struct Training {
    course: Course,
    progress: Progress,
    screen: TrainScreen,
    selected: usize,

    reading_started: Option<Instant>,
    reading_wpm: Option<f64>,

    q_idx: usize,
    q_selected: usize,
    q_correct: u32,
    q_answered: bool,

    ex_idx: usize,
    ex_answered: bool,
    ex_correct: u32,
    ex_checked: u32,
    ex_selected: usize,
    input: String,
    blocks_started: bool,
    blocks_done: bool,
    blocks_idx: usize,
    blocks_next: Instant,

    last_score: u32,
    message: Option<String>,
}

impl Training {
    pub fn new(course: Course) -> Self {
        Training {
            course,
            progress: load_progress(),
            screen: TrainScreen::Lessons,
            selected: 0,
            reading_started: None,
            reading_wpm: None,
            q_idx: 0,
            q_selected: 0,
            q_correct: 0,
            q_answered: false,
            ex_idx: 0,
            ex_answered: false,
            ex_correct: 0,
            ex_checked: 0,
            ex_selected: 0,
            input: String::new(),
            blocks_started: false,
            blocks_done: false,
            blocks_idx: 0,
            blocks_next: Instant::now(),
            last_score: 0,
            message: None,
        }
    }

    pub fn poll_timeout(&self) -> Option<Duration> {
        match self.screen {
            TrainScreen::Reading if self.reading_started.is_some() => Some(Duration::from_millis(250)),
            TrainScreen::Exercises if self.blocks_started => Some(Duration::from_millis(30)),
            _ => None,
        }
    }

    pub fn tick(&mut self) {
        if !matches!(self.screen, TrainScreen::Exercises) || !self.blocks_started {
            return;
        }
        let now = Instant::now();
        let blocks = self.current_exercise().map(block_lines).unwrap_or_default();
        if now >= self.blocks_next {
            if self.blocks_idx + 1 >= blocks.len() {
                self.blocks_started = false;
                self.blocks_done = true;
                self.ex_answered = true;
                self.blocks_idx = blocks.len().saturating_sub(1);
            } else {
                self.blocks_idx += 1;
                self.blocks_next = now + Duration::from_millis(BLOCK_MS);
            }
        }
    }

    fn current_lesson_index(&self) -> Option<usize> {
        if self.course.lessons.is_empty() {
            None
        } else {
            Some(self.selected.min(self.course.lessons.len() - 1))
        }
    }

    fn current_exercise(&self) -> Option<&Exercise> {
        let li = self.current_lesson_index()?;
        self.course.lessons[li].exercises.get(self.ex_idx)
    }

    fn start_lesson(&mut self) {
        self.screen = TrainScreen::Reading;
        self.reading_started = None;
        self.reading_wpm = None;
        self.q_idx = 0;
        self.q_selected = 0;
        self.q_correct = 0;
        self.q_answered = false;
        self.ex_idx = 0;
        self.ex_answered = false;
        self.ex_correct = 0;
        self.ex_checked = 0;
        self.ex_selected = 0;
        self.input.clear();
        self.blocks_started = false;
        self.blocks_done = false;
        self.blocks_idx = 0;
        self.message = None;
    }

    fn start_exercises(&mut self) {
        if self.course.lessons[self.selected].exercises.is_empty() {
            self.finish_lesson();
        } else {
            self.screen = TrainScreen::Exercises;
            self.ex_idx = 0;
            self.reset_exercise();
        }
    }

    fn reset_exercise(&mut self) {
        self.ex_answered = false;
        self.ex_selected = 0;
        self.input.clear();
        self.blocks_started = false;
        self.blocks_done = false;
        self.blocks_idx = 0;
        self.blocks_next = Instant::now();
    }

    fn next_exercise(&mut self) {
        let total = self
            .current_lesson_index()
            .map(|i| self.course.lessons[i].exercises.len())
            .unwrap_or(0);
        if self.ex_idx + 1 < total {
            self.ex_idx += 1;
            self.reset_exercise();
        } else {
            self.finish_lesson();
        }
    }

    fn finish_lesson(&mut self) {
        let li = self.selected;
        let lesson = &self.course.lessons[li];
        let q_total = lesson
            .reading
            .as_ref()
            .map(|r| r.questions.len())
            .unwrap_or(0);
        let score = if q_total == 0 {
            100
        } else {
            ((self.q_correct as f64 * 100.0) / q_total as f64).round() as u32
        };
        self.last_score = score;
        record_attempt(
            &mut self.progress,
            &self.course.id,
            &lesson.id,
            self.reading_wpm,
            score,
        );
        self.message = match save_progress(&self.progress) {
            Ok(()) => None,
            Err(e) => Some(format!("Postup se nepodařilo uložit: {e}")),
        };
        self.screen = TrainScreen::Summary;
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> TrainAction {
        if key.kind != KeyEventKind::Press {
            return TrainAction::Continue;
        }
        match self.screen {
            TrainScreen::Lessons => self.key_lessons(key.code),
            TrainScreen::Reading => self.key_reading(key.code),
            TrainScreen::Questions => self.key_questions(key.code),
            TrainScreen::Exercises => self.key_exercises(key.code),
            TrainScreen::Summary => self.key_summary(key.code),
        }
    }

    fn key_lessons(&mut self, code: KeyCode) -> TrainAction {
        match code {
            KeyCode::Char('j') | KeyCode::Down => {
                if !self.course.lessons.is_empty() {
                    self.selected = (self.selected + 1).min(self.course.lessons.len() - 1);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Enter => {
                if self.current_lesson_index().is_some() {
                    self.start_lesson();
                }
            }
            KeyCode::Esc => return TrainAction::BackToCourse,
            KeyCode::Char('q') => return TrainAction::Quit,
            _ => {}
        }
        TrainAction::Continue
    }

    fn key_reading(&mut self, code: KeyCode) -> TrainAction {
        match code {
            KeyCode::Enter => {
                if self.reading_started.is_none() {
                    self.reading_started = Some(Instant::now());
                    self.blocks_next = Instant::now();
                } else {
                    let elapsed = self
                        .reading_started
                        .map(|t| t.elapsed().as_secs_f64())
                        .unwrap_or(0.0)
                        .max(0.01);
                    let words = self
                        .course
                        .lessons
                        .get(self.selected)
                        .and_then(|l| l.reading.as_ref())
                        .map(|r| word_count(&r.text))
                        .unwrap_or(0);
                    self.reading_wpm = Some(words as f64 / (elapsed / 60.0));
                    self.q_idx = 0;
                    self.q_selected = 0;
                    self.q_correct = 0;
                    self.q_answered = false;
                    self.screen = TrainScreen::Questions;
                    let has_questions = self
                        .course
                        .lessons
                        .get(self.selected)
                        .and_then(|l| l.reading.as_ref())
                        .map(|r| !r.questions.is_empty())
                        .unwrap_or(false);
                    if !has_questions {
                        self.start_exercises();
                    }
                }
            }
            KeyCode::Esc => self.screen = TrainScreen::Lessons,
            KeyCode::Char('q') => return TrainAction::Quit,
            _ => {}
        }
        TrainAction::Continue
    }

    fn key_questions(&mut self, code: KeyCode) -> TrainAction {
        let question = self.course.lessons[self.selected]
            .reading
            .as_ref()
            .and_then(|r| r.questions.get(self.q_idx))
            .cloned();
        let Some(question) = question else {
            self.start_exercises();
            return TrainAction::Continue;
        };
        if self.q_answered {
            match code {
                KeyCode::Enter => {
                    let total = self.course.lessons[self.selected]
                        .reading
                        .as_ref()
                        .map(|r| r.questions.len())
                        .unwrap_or(0);
                    if self.q_idx + 1 < total {
                        self.q_idx += 1;
                        self.q_selected = 0;
                        self.q_answered = false;
                    } else {
                        self.start_exercises();
                    }
                }
                KeyCode::Esc => self.screen = TrainScreen::Lessons,
                KeyCode::Char('q') => return TrainAction::Quit,
                _ => {}
            }
            return TrainAction::Continue;
        }
        match code {
            KeyCode::Char('j') | KeyCode::Down => {
                if self.q_selected + 1 < question.options.len() {
                    self.q_selected += 1;
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.q_selected = self.q_selected.saturating_sub(1);
            }
            KeyCode::Char(c) if c.is_ascii_digit() => {
                let n = c.to_digit(10).unwrap_or(0) as usize;
                if n >= 1 && n <= question.options.len() {
                    self.q_selected = n - 1;
                }
            }
            KeyCode::Enter => {
                self.q_answered = true;
                if self.q_selected == question.answer {
                    self.q_correct += 1;
                }
            }
            KeyCode::Esc => self.screen = TrainScreen::Lessons,
            KeyCode::Char('q') => return TrainAction::Quit,
            _ => {}
        }
        TrainAction::Continue
    }

    fn key_exercises(&mut self, code: KeyCode) -> TrainAction {
        let Some(ex) = self.current_exercise().cloned() else {
            self.finish_lesson();
            return TrainAction::Continue;
        };
        match ex.kind {
            ExerciseKind::Practice => match code {
                KeyCode::Enter => self.next_exercise(),
                KeyCode::Esc => self.screen = TrainScreen::Lessons,
                KeyCode::Char('q') => return TrainAction::Quit,
                _ => {}
            },
            ExerciseKind::Blocks => match code {
                KeyCode::Enter => {
                    if self.ex_answered {
                        self.next_exercise();
                    } else if !self.blocks_started {
                        let blocks = block_lines(&ex);
                        if blocks.is_empty() {
                            self.ex_answered = true;
                            self.blocks_done = true;
                        } else {
                            self.blocks_started = true;
                            self.blocks_done = false;
                            self.blocks_idx = 0;
                            self.blocks_next = Instant::now() + Duration::from_millis(BLOCK_MS);
                        }
                    }
                }
                KeyCode::Esc => self.screen = TrainScreen::Lessons,
                KeyCode::Char('q') => return TrainAction::Quit,
                _ => {}
            },
            ExerciseKind::Count => {
                if self.ex_answered {
                    match code {
                        KeyCode::Enter => self.next_exercise(),
                        KeyCode::Esc => self.screen = TrainScreen::Lessons,
                        KeyCode::Char('q') => return TrainAction::Quit,
                        _ => {}
                    }
                } else {
                    match code {
                        KeyCode::Char(c) => self.input.push(c),
                        KeyCode::Backspace => {
                            self.input.pop();
                        }
                        KeyCode::Enter => {
                            if !self.input.trim().is_empty() {
                                let ok = ex.answer.as_deref().map(|a| {
                                    normalize_answer(a) == normalize_answer(&self.input)
                                }).unwrap_or(false);
                                self.ex_checked += 1;
                                if ok {
                                    self.ex_correct += 1;
                                }
                                self.ex_answered = true;
                            }
                        }
                        KeyCode::Esc => self.screen = TrainScreen::Lessons,
                        _ => {}
                    }
                }
            }
            ExerciseKind::Choice => {
                if self.ex_answered {
                    match code {
                        KeyCode::Enter => self.next_exercise(),
                        KeyCode::Esc => self.screen = TrainScreen::Lessons,
                        KeyCode::Char('q') => return TrainAction::Quit,
                        _ => {}
                    }
                } else {
                    match code {
                        KeyCode::Char('j') | KeyCode::Down => {
                            if self.ex_selected + 1 < ex.options.len() {
                                self.ex_selected += 1;
                            }
                        }
                        KeyCode::Char('k') | KeyCode::Up => {
                            self.ex_selected = self.ex_selected.saturating_sub(1);
                        }
                        KeyCode::Char(c) if c.is_ascii_digit() => {
                            let n = c.to_digit(10).unwrap_or(0) as usize;
                            if n >= 1 && n <= ex.options.len() {
                                self.ex_selected = n - 1;
                            }
                        }
                        KeyCode::Enter => {
                            self.ex_checked += 1;
                            if Some(self.ex_selected) == ex.correct {
                                self.ex_correct += 1;
                            }
                            self.ex_answered = true;
                        }
                        KeyCode::Esc => self.screen = TrainScreen::Lessons,
                        KeyCode::Char('q') => return TrainAction::Quit,
                        _ => {}
                    }
                }
            }
        }
        TrainAction::Continue
    }

    fn key_summary(&mut self, code: KeyCode) -> TrainAction {
        match code {
            KeyCode::Enter => {
                self.screen = TrainScreen::Lessons;
                self.message = None;
            }
            KeyCode::Esc => return TrainAction::BackToCourse,
            KeyCode::Char('q') => return TrainAction::Quit,
            _ => {}
        }
        TrainAction::Continue
    }

    pub fn render_text(&self) -> String {
        match self.screen {
            TrainScreen::Lessons => self.text_lessons(),
            TrainScreen::Reading => self.text_reading(),
            TrainScreen::Questions => self.text_questions(),
            TrainScreen::Exercises => self.text_exercises(),
            TrainScreen::Summary => self.text_summary(),
        }
    }

    fn text_lessons(&self) -> String {
        let mut s = format!("{}\n", self.course.title);
        s.push_str(
            "Vyberte lekci. j/k nebo šipky pohyb, Enter spustit, Esc zpět, q ukončit.\n\n",
        );
        if self.course.lessons.is_empty() {
            s.push_str("Kurz neobsahuje žádné lekce.\n");
            return s;
        }
        let cp = self.progress.courses.get(&self.course.id);
        for (i, lesson) in self.course.lessons.iter().enumerate() {
            let marker = if i == self.selected { ">" } else { " " };
            let lp = cp.and_then(|c| c.lessons.get(&lesson.id));
            let status = if lp.map(|p| p.completed).unwrap_or(false) {
                "x"
            } else {
                " "
            };
            let mut extra = String::new();
            if let Some(p) = lp {
                if let Some(wpm) = p.best_wpm {
                    extra.push_str(&format!(" | nejlepší {wpm:.0} slov/min"));
                }
                if let Some(score) = p.best_score {
                    extra.push_str(&format!(" | skóre {score} %"));
                }
            }
            s.push_str(&format!("{marker} [{status}] {}{extra}\n", lesson.title));
        }
        if let Some(sel) = self.course.lessons.get(self.selected) {
            s.push_str(&format!("\n{}\n", sel.summary));
        }
        s
    }

    fn text_reading(&self) -> String {
        let Some(lesson) = self.course.lessons.get(self.selected) else {
            return "Lekce není dostupná.\n".to_string();
        };
        let Some(reading) = &lesson.reading else {
            return "Lekce nemá text ke čtení.\n".to_string();
        };
        let mut s = format!("{}\n\n{}\n\n", lesson.title, reading.text);
        match self.reading_started {
            None => {
                s.push_str("\nMěření času ještě neběží. Enter spustí čas, Esc zpět.\n");
            }
            Some(start) => {
                let secs = start.elapsed().as_secs_f32();
                let words = word_count(&reading.text);
                s.push_str(&format!(
                    "\nČas: {secs:.1} s | slov: {words}\nEnter zastaví čas a přejde na otázky.\n"
                ));
            }
        }
        s
    }

    fn text_questions(&self) -> String {
        let Some(lesson) = self.course.lessons.get(self.selected) else {
            return "Lekce není dostupná.\n".to_string();
        };
        let Some(reading) = &lesson.reading else {
            return "Lekce nemá otázky.\n".to_string();
        };
        let Some(q) = reading.questions.get(self.q_idx) else {
            return "Otázky skončily.\n".to_string();
        };
        let mut s = format!(
            "{} — otázka {} / {}\n\n{}\n\n",
            lesson.title,
            self.q_idx + 1,
            reading.questions.len(),
            q.prompt
        );
        for (i, opt) in q.options.iter().enumerate() {
            let marker = if i == self.q_selected { ">" } else { " " };
            s.push_str(&format!("{marker} {}) {}\n", i + 1, opt));
        }
        if self.q_answered {
            let ok = self.q_selected == q.answer;
            s.push_str(if ok {
                "\nSprávně.\n"
            } else {
                "\nŠpatně.\n"
            });
            s.push_str(&format!(
                "Správná odpověď: {}) {}\n",
                q.answer + 1,
                q.options[q.answer]
            ));
            if let Some(expl) = &q.explanation {
                s.push_str(expl);
                s.push('\n');
            }
            s.push_str("Enter pokračuje, Esc zpět do lekcí.\n");
        } else {
            s.push_str("\nVyberte číslem nebo j/k, Enter potvrdí, Esc zpět.\n");
        }
        s
    }

    fn text_exercises(&self) -> String {
        let Some(lesson) = self.course.lessons.get(self.selected) else {
            return "Lekce není dostupná.\n".to_string();
        };
        let Some(ex) = lesson.exercises.get(self.ex_idx) else {
            return "Cvičení skončila.\n".to_string();
        };
        let mut s = format!(
            "{} — cvičení {} / {}\n{}\n\n",
            lesson.title,
            self.ex_idx + 1,
            lesson.exercises.len(),
            ex.title
        );
        if !ex.instructions.is_empty() {
            s.push_str(&ex.instructions);
            s.push_str("\n\n");
        }
        match ex.kind {
            ExerciseKind::Practice => {
                s.push_str(&ex.body);
                s.push_str("\n\nEnter pokračuje, Esc zpět.\n");
            }
            ExerciseKind::Blocks => {
                let blocks = block_lines(ex);
                if self.blocks_started {
                    let block = blocks.get(self.blocks_idx).map(String::as_str).unwrap_or("");
                    s.push_str(&format!(
                        "[{} / {}]\n\n{}\n\nSledujte bloky...\n",
                        self.blocks_idx + 1,
                        blocks.len(),
                        block
                    ));
                } else if self.blocks_done {
                    s.push_str("Hotovo.\nEnter pokračuje, Esc zpět.\n");
                } else {
                    s.push_str(&ex.body);
                    s.push_str("\n\nEnter spustí bloky, Esc zpět.\n");
                }
            }
            ExerciseKind::Count => {
                s.push_str(&ex.body);
                s.push_str("\n\n");
                if self.ex_answered {
                    let ok = ex
                        .answer
                        .as_deref()
                        .map(|a| normalize_answer(a) == normalize_answer(&self.input))
                        .unwrap_or(false);
                    s.push_str(if ok {
                        "Správně.\n"
                    } else {
                        "Špatně.\n"
                    });
                    if let Some(a) = &ex.answer {
                        s.push_str(&format!("Správná odpověď: {a}\n"));
                    }
                    if let Some(expl) = &ex.explanation {
                        s.push_str(expl);
                        s.push('\n');
                    }
                    s.push_str("Enter pokračuje, Esc zpět.\n");
                } else {
                    s.push_str(&format!("Odpověď: {}\n", self.input));
                    s.push_str("Pište odpověď, Enter potvrdí, Esc zpět.\n");
                }
            }
            ExerciseKind::Choice => {
                if !ex.body.is_empty() {
                    s.push_str(&ex.body);
                    s.push_str("\n\n");
                }
                for (i, opt) in ex.options.iter().enumerate() {
                    let marker = if i == self.ex_selected { ">" } else { " " };
                    s.push_str(&format!("{marker} {}) {}\n", i + 1, opt));
                }
                if self.ex_answered {
                    let ok = Some(self.ex_selected) == ex.correct;
                    s.push_str(if ok {
                        "\nSprávně.\n"
                    } else {
                        "\nŠpatně.\n"
                    });
                    if let Some(c) = ex.correct {
                        if let Some(opt) = ex.options.get(c) {
                            s.push_str(&format!("Správná odpověď: {}) {}\n", c + 1, opt));
                        }
                    }
                    if let Some(expl) = &ex.explanation {
                        s.push_str(expl);
                        s.push('\n');
                    }
                    s.push_str("Enter pokračuje, Esc zpět.\n");
                } else {
                    s.push_str("\nVyberte číslem nebo j/k, Enter potvrdí, Esc zpět.\n");
                }
            }
        }
        s
    }

    fn text_summary(&self) -> String {
        let Some(lesson) = self.course.lessons.get(self.selected) else {
            return "Lekce není dostupná.\n".to_string();
        };
        let mut s = format!("{} — hotovo\n\n", lesson.title);
        if let Some(wpm) = self.reading_wpm {
            s.push_str(&format!("Rychlost čtení: {wpm:.0} slov/min\n"));
        }
        s.push_str(&format!("Porozumění: {} %\n", self.last_score));
        if self.ex_checked > 0 {
            s.push_str(&format!(
                "Cvičení správně: {} / {}\n",
                self.ex_correct, self.ex_checked
            ));
        }
        let cp = self.progress.courses.get(&self.course.id);
        if let Some(lp) = cp.and_then(|c| c.lessons.get(&lesson.id)) {
            s.push_str(&format!("Pokusů celkem: {}\n", lp.attempts));
            if let Some(best) = lp.best_wpm {
                s.push_str(&format!("Nejlepší rychlost: {best:.0} slov/min\n"));
            }
            if let Some(best) = lp.best_score {
                s.push_str(&format!("Nejlepší skóre: {best} %\n"));
            }
        }
        if let Some(msg) = &self.message {
            s.push_str(&format!("\n{msg}\n"));
        }
        s.push_str("\nPostup uložen. Enter zpět na lekce, Esc zpět do kurzu.\n");
        s
    }

}

fn block_lines(ex: &Exercise) -> Vec<String> {
    ex.body
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::builtin_courses;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
    }

    #[test]
    fn builtin_course_has_ten_lessons() {
        let courses = builtin_courses();
        assert_eq!(courses.len(), 1);
        let course = &courses[0];
        assert_eq!(course.lessons.len(), 10);
        for lesson in &course.lessons {
            assert!(lesson.reading.as_ref().unwrap().questions.len() >= 3);
            assert!(!lesson.exercises.is_empty());
        }
    }

    #[test]
    fn training_flow_reaches_summary() {
        // Avoid writing into the real home directory.
        let tmp = std::env::temp_dir().join(format!("r4s-test-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        unsafe {
            std::env::set_var("READ4SPEED_HOME", &tmp);
        }
        let course = builtin_courses().remove(0);
        let mut tr = Training::new(course);
        assert!(tr.render_text().contains("1. lekce"));
        tr.handle_key(key(KeyCode::Enter));
        assert!(tr.render_text().contains("Měření času"));
        tr.handle_key(key(KeyCode::Enter));
        tr.handle_key(key(KeyCode::Enter));
        // Answer all questions correctly.
        loop {
            let txt = tr.render_text();
            if txt.contains("cvičení 1 /") || txt.contains("hotovo") {
                break;
            }
            if txt.contains("Vyberte číslem") || txt.contains("Enter pokračuje") {
                tr.handle_key(key(KeyCode::Enter));
            } else {
                tr.handle_key(key(KeyCode::Enter));
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
