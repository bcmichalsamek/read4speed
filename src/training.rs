use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::i18n::{Lang, Ui};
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
    lang: Lang,
    tick: u64,
}

impl Training {
    pub fn new(course: Course, lang: Lang) -> Self {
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
            lang,
            tick: 0,
        }
    }

    pub fn set_lang(&mut self, lang: Lang) { self.lang = lang; }
    fn ui(&self) -> Ui { Ui::new(self.lang) }

    pub fn poll_timeout(&self) -> Option<Duration> {
        match self.screen {
            TrainScreen::Reading if self.reading_started.is_some() => Some(Duration::from_millis(250)),
            TrainScreen::Exercises if self.blocks_started => Some(Duration::from_millis(30)),
            _ => Some(Duration::from_millis(250)),
        }
    }

    pub fn tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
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
        let ui = self.ui();
        let mut s = format!("{}\n", self.course.title);
        s.push_str(&format!("{}\n\n", ui.select_lesson()));
        if self.course.lessons.is_empty() {
            s.push_str(&format!("{}\n", ui.no_lessons()));
            return s;
        }
        let cp = self.progress.courses.get(&self.course.id);
        let mut total = 0u32; let mut scored = 0u32;
        for (i, lesson) in self.course.lessons.iter().enumerate() {
            let marker = if i == self.selected { ">" } else { " " };
            let lp = cp.and_then(|c| c.lessons.get(&lesson.id));
            let status = if lp.map(|p| p.completed).unwrap_or(false) { "x" } else { " " };
            let mut extra = String::new();
            if let Some(p) = lp {
                if let Some(wpm) = p.best_wpm { extra.push_str(&format!(" | {:.0} {}", wpm, ui.wpm())); }
                if let Some(score) = p.best_score { extra.push_str(&format!(" | {}% ", score)); total += score; scored += 1; }
            }
            s.push_str(&format!("{marker} [{status}] {}{}\n", lesson.title, extra));
        }
        if scored > 0 {
            let avg = total as f64 / scored as f64;
            s.push_str(&format!("\n{}: {} {:.0}%\n", ui.total(), bar(avg, 100.0, 18), avg));
        }
        if let Some(sel) = self.course.lessons.get(self.selected) {
            s.push_str(&format!("\n{}\n", sel.summary));
        }
        s
    }

    fn text_reading(&self) -> String {
        let ui = self.ui();
        let Some(lesson) = self.course.lessons.get(self.selected) else { return format!("{}\n", ui.no_lessons()); };
        let Some(reading) = &lesson.reading else { return "No reading.\n".to_string(); };
        let mut s = format!("{}\n\n{}\n\n", lesson.title, reading.text);
        match self.reading_started {
            None => {
                s.push_str(&format!("\n{} {}\n", spinner(self.tick), ui.press_enter_start()));
            }
            Some(start) => {
                let secs = start.elapsed().as_secs_f32();
                let words = word_count(&reading.text);
                let wpm = (words as f32 / (secs / 60.0).max(0.01)) as u32;
                s.push_str(&format!("\n{}: {:.1}s | {}: {} | ~{} {}\n", ui.elapsed(), secs, ui.words(), words, wpm, ui.wpm()));
                s.push_str(&format!("{}\n", bar(secs as f64, 120.0, 24)));
                s.push_str(&format!("{}\n", ui.press_enter_finish()));
            }
        }
        s
    }

    fn text_questions(&self) -> String {
        let ui = self.ui();
        let Some(lesson) = self.course.lessons.get(self.selected) else { return format!("{}\n", ui.no_lessons()); };
        let Some(reading) = &lesson.reading else { return "No questions.\n".to_string(); };
        let Some(q) = reading.questions.get(self.q_idx) else { return "Done.\n".to_string(); };
        let mut s = format!("{} — {} {} / {}\n\n{}\n\n", lesson.title, ui.question(), self.q_idx + 1, reading.questions.len(), q.prompt);
        for (i, opt) in q.options.iter().enumerate() {
            let marker = if i == self.q_selected { ">" } else { " " };
            s.push_str(&format!("{marker} {}) {}\n", i + 1, opt));
        }
        if self.q_answered {
            let ok = self.q_selected == q.answer;
            let msg = if ok { format!("\n{}\n", ui.correct()) } else { format!("\n{}\n", ui.wrong()) };
            s.push_str(&msg);
            s.push_str(&format!("{}: {}) {}\n", ui.answer_label(), q.answer + 1, q.options[q.answer]));
            if let Some(expl) = &q.explanation { s.push_str(expl); s.push('\n'); }
            s.push_str(&format!("{}\n", ui.continue_key()));
        } else {
            s.push_str(&format!("\n{}\n", ui.choose_key()));
        }
        s
    }

    fn text_exercises(&self) -> String {
        let ui = self.ui();
        let Some(lesson) = self.course.lessons.get(self.selected) else { return format!("{}\n", ui.no_lessons()); };
        let Some(ex) = lesson.exercises.get(self.ex_idx) else { return "Done.\n".to_string(); };
        let mut s = format!("{} — {} {} / {}\n{}\n\n", lesson.title, ui.exercise(), self.ex_idx + 1, lesson.exercises.len(), ex.title);
        if !ex.instructions.is_empty() { s.push_str(&ex.instructions); s.push_str("\n\n"); }
        let media = render_media(ex);
        if !media.is_empty() { s.push_str(&media); s.push_str("\n"); }
        match ex.kind {
            ExerciseKind::Practice => {
                s.push_str(&ex.body);
                s.push_str(&format!("\n\n{}\n", ui.continue_key()));
            }
            ExerciseKind::Blocks => {
                let blocks = block_lines(ex);
                if self.blocks_started {
                    let block = blocks.get(self.blocks_idx).map(String::as_str).unwrap_or("");
                    s.push_str(&format!("[{} / {}] {}\n\n{}\n\n{}\n", self.blocks_idx + 1, blocks.len(), spinner(self.tick), block, ui.watch_blocks()));
                    s.push_str(&format!("{}\n", bar((self.blocks_idx+1) as f64, blocks.len().max(1) as f64, 20)));
                } else if self.blocks_done {
                    s.push_str(&format!("{}\n{}\n", ui.blocks_done(), ui.continue_key()));
                } else {
                    s.push_str(&ex.body);
                    s.push_str(&format!("\n\n{}\n", ui.start_blocks()));
                }
            }
            ExerciseKind::Count => {
                s.push_str(&ex.body);
                s.push_str("\n\n");
                if self.ex_answered {
                    let ok = ex.answer.as_deref().map(|a| normalize_answer(a) == normalize_answer(&self.input)).unwrap_or(false);
                    let msg = if ok { format!("{}\n", ui.correct()) } else { format!("{}\n", ui.wrong()) };
                    s.push_str(&msg);
                    if let Some(a) = &ex.answer { s.push_str(&format!("{}: {a}\n", ui.answer_label())); }
                    if let Some(expl) = &ex.explanation { s.push_str(expl); s.push('\n'); }
                    s.push_str(&format!("{}\n", ui.continue_key()));
                } else {
                    s.push_str(&format!("{}: {}\n", ui.your_answer(), self.input));
                    s.push_str(&format!("{}\n", ui.continue_key()));
                }
            }
            ExerciseKind::Choice => {
                if !ex.body.is_empty() { s.push_str(&ex.body); s.push_str("\n\n"); }
                for (i, opt) in ex.options.iter().enumerate() {
                    let marker = if i == self.ex_selected { ">" } else { " " };
                    s.push_str(&format!("{marker} {}) {}\n", i + 1, opt));
                }
                if self.ex_answered {
                    let ok = Some(self.ex_selected) == ex.correct;
                    let msg = if ok { format!("\n{}\n", ui.correct()) } else { format!("\n{}\n", ui.wrong()) };
            s.push_str(&msg);
                    if let Some(c) = ex.correct { if let Some(opt) = ex.options.get(c) { s.push_str(&format!("{}: {}) {}\n", ui.answer_label(), c + 1, opt)); } }
                    if let Some(expl) = &ex.explanation { s.push_str(expl); s.push('\n'); }
                    s.push_str(&format!("{}\n", ui.continue_key()));
                } else {
                    s.push_str(&format!("\n{}\n", ui.choose_key()));
                }
            }
        }
        s
    }

    fn text_summary(&self) -> String {
        let ui = self.ui();
        let Some(lesson) = self.course.lessons.get(self.selected) else { return format!("{}\n", ui.no_lessons()); };
        let mut s = format!("{} — {}\n\n", lesson.title, ui.lesson_done());
        if let Some(wpm) = self.reading_wpm {
            s.push_str(&format!("{}: {:.0} {}\n", ui.speed(), wpm, ui.wpm()));
            s.push_str(&format!("{}\n", bar(wpm, 500.0, 24)));
        }
        s.push_str(&format!("{}: {} %\n", ui.score(), self.last_score));
        s.push_str(&format!("{}\n", bar(self.last_score as f64, 100.0, 24)));
        if self.ex_checked > 0 {
            s.push_str(&format!("{}: {} / {}\n", ui.exercise(), self.ex_correct, self.ex_checked));
        }
        let cp = self.progress.courses.get(&self.course.id);
        if let Some(lp) = cp.and_then(|c| c.lessons.get(&lesson.id)) {
            s.push_str(&format!("{}: {}\n", ui.attempts(), lp.attempts));
            if let Some(best) = lp.best_wpm { s.push_str(&format!("{}: {:.0} {}\n", ui.best_speed(), best, ui.wpm())); }
            if let Some(best) = lp.best_score { s.push_str(&format!("{}: {} %\n", ui.best_score(), best)); }
        }
        // total course score graph
        if let Some(cp) = cp {
            let mut total=0u32; let mut n=0u32;
            for l in &self.course.lessons { if let Some(lp)=cp.lessons.get(&l.id) { if let Some(bs)=lp.best_score { total+=bs; n+=1; } } }
            if n>0 { let avg=total as f64/n as f64; s.push_str(&format!("\n{}: {} {:.0}% ({}/{})\n", ui.total(), bar(avg,100.0,20), avg, n, self.course.lessons.len())); }
        }
        if let Some(msg) = &self.message { s.push_str(&format!("\n{msg}\n")); }
        s.push_str(&format!("\n{}\n", ui.continue_key()));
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

fn render_media(ex: &Exercise) -> String {
    if ex.media.is_empty() { return String::new(); }
    let mut out = String::new();
    for m in &ex.media {
        if !m.caption.is_empty() { out.push_str(&format!("[{}]\n", m.caption)); }
        let path = std::path::Path::new(&m.path);
        if m.kind == "image" && path.exists() {
            if let Some(txt) = render_image_ascii(&m.path) { out.push_str(&txt); }
            else { out.push_str(&format!("(image: {})\n", m.path)); }
        } else if m.kind == "cast" && path.exists() {
            out.push_str(&format!("[terminal cast] {}\n$ asciinema play {}\n", m.caption, m.path));
        } else {
            out.push_str(&format!("(media: {})\n", m.path));
        }
        out.push('\n');
    }
    out
}

fn render_image_ascii(path: &str) -> Option<String> {
    let candidates: [(&str, Vec<&str>); 3] = [
        ("chafa", vec!["--format=symbols", "--size=56x18", path]),
        ("jp2a", vec!["--width=56", path]),
        ("img2txt", vec!["-W", "56", path]),
    ];
    for (cmd, args) in candidates {
        if let Ok(o) = std::process::Command::new(cmd).args(&args).output() {
            if o.status.success() {
                let txt = String::from_utf8_lossy(&o.stdout).to_string();
                if !txt.trim().is_empty() { return Some(txt); }
            }
        }
    }
    let script = "from PIL import Image; import sys\nimg=Image.open(sys.argv[1]).convert('L')\nimg.thumbnail((56,22))\nw,h=img.size\nchars=' .:-=+*#%@'\nfor y in range(h):\n  line=''\n  for x in range(w):\n    p=img.getpixel((x,y))\n    line+=chars[min(int(p/256*len(chars)),len(chars)-1)]\n  print(line)";
    std::process::Command::new("python3").args(["-c", script, path]).output().ok()
        .and_then(|o| if o.status.success() { String::from_utf8(o.stdout).ok() } else { None })
        .filter(|s| !s.trim().is_empty())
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::builtin_courses_for_lang;
    use crate::i18n::Lang;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
    }

    #[test]
    fn builtin_courses_have_lessons() {
        let courses = builtin_courses_for_lang(Lang::Cs);
        assert!(courses.len() >= 4);
        let speed = courses.iter().find(|c| c.id == "kurs-rychleho-cteni").unwrap();
        assert_eq!(speed.lessons.len(), 10);
        for lesson in &speed.lessons {
            assert!(lesson.reading.as_ref().unwrap().questions.len() >= 3);
            assert!(!lesson.exercises.is_empty());
        }
    }

    #[test]
    fn training_starts_first_lesson() {
        let course = builtin_courses_for_lang(Lang::Cs).remove(0);
        let mut tr = Training::new(course, Lang::Cs);
        assert!(tr.render_text().contains("1."));
        tr.handle_key(key(KeyCode::Enter));
        assert!(tr.render_text().to_lowercase().contains("enter") || tr.render_text().contains("Měření") || tr.render_text().contains("Start"));
        tr.handle_key(key(KeyCode::Esc));
        assert!(tr.render_text().contains("1."));
    }
}
