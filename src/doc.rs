//! Text model: glyphs on the current page plus the pages already filled.
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Serialize, Deserialize)]
pub struct Glyph {
    pub c: char,
    #[serde(default)]
    pub red: bool,
    #[serde(default)]
    pub struck: bool,
    #[serde(skip)]
    pub fx: Fx,
}

/// Per-glyph randomness and stamp time (not saved).
#[derive(Clone, Copy, Default)]
pub struct Fx {
    pub dx: f32,
    pub dy: f32,
    pub alpha: f32,
    pub born: f64,
}

impl Fx {
    pub fn random(born: f64) -> Self {
        Self { dx: gen_range(-0.4, 0.4), dy: gen_range(-0.3, 0.3), alpha: gen_range(0.72, 1.0), born }
    }
}

/// Edits closer than this (seconds) continue the same undo step.
const GROUP_PAUSE: f64 = 1.5;
/// Undo steps kept; each one holds a copy of the live page.
const UNDO_MAX: usize = 100;

/// What kind of edit is being made: typing and deleting are separate undo groups.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Edit {
    Type,
    Delete,
}

/// The state before an undo group: live page, cursor, and how many pages were filled.
#[derive(Clone)]
struct Snap {
    page: Vec<Glyph>,
    cursor: usize,
    done: usize,
}

/// Source of revisions: each one is used once in the whole run, so a cache keyed by
/// `Doc::rev` never matches a different document or an older state of this one.
static REVISIONS: AtomicU64 = AtomicU64::new(1);

fn next_rev() -> u64 {
    REVISIONS.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Doc {
    pub done: Vec<Vec<Glyph>>,
    pub page: Vec<Glyph>,
    pub cursor: usize,
    /// Changes on every edit, so callers can cache values derived from the text.
    #[serde(skip)]
    rev: u64,
    #[serde(skip)]
    history: Vec<Snap>,
    /// Kind, cursor after it and time of the last edit: decides if the next one groups with it.
    #[serde(skip)]
    last: Option<(Edit, usize, f64)>,
}

impl Default for Doc {
    fn default() -> Self {
        Doc { done: vec![], page: vec![], cursor: 0, rev: next_rev(), history: vec![], last: None }
    }
}

pub struct Layout {
    /// (line, col) per glyph; '\n' sits at the end of its line.
    pub pos: Vec<(usize, usize)>,
    pub cursor: (usize, usize),
    pub lines: usize,
}

/// wrap = word wrap at `cols`; otherwise lines only break on '\n'.
pub fn layout(g: &[Glyph], cursor: usize, cols: usize, wrap: bool) -> Layout {
    let mut pos = Vec::with_capacity(g.len());
    let (mut line, mut col) = (0usize, 0usize);
    let mut i = 0;
    while i < g.len() {
        let c = g[i].c;
        if c == '\n' {
            pos.push((line, col));
            line += 1;
            col = 0;
            i += 1;
            continue;
        }
        if wrap {
            let word_start = c != ' ' && (i == 0 || g[i - 1].c == ' ' || g[i - 1].c == '\n');
            if word_start && col > 0 {
                let len = g[i..].iter().take_while(|x| x.c != ' ' && x.c != '\n').count();
                if col + len > cols && len <= cols {
                    line += 1;
                    col = 0;
                }
            }
            if col >= cols {
                if c == ' ' {
                    // trailing space hangs in the margin
                    pos.push((line, col));
                    i += 1;
                    continue;
                }
                line += 1;
                col = 0;
            }
        }
        pos.push((line, col));
        col += 1;
        i += 1;
    }
    let cursor_pos = if cursor < pos.len() {
        pos[cursor]
    } else if wrap && col >= cols {
        (line + 1, 0)
    } else {
        (line, col)
    };
    Layout { pos, cursor: cursor_pos, lines: line.max(cursor_pos.0) + 1 }
}

/// Dead-key composition: accent + letter -> composed letter.
pub fn compose(accent: char, c: char) -> Option<char> {
    let table: &[(char, &str, &str)] = &[
        ('´', "aeiouyAEIOUYcnsz", "áéíóúýÁÉÍÓÚÝćńśź"),
        ('`', "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
        ('^', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        ('~', "anoANO", "ãñõÃÑÕ"),
        ('¨', "aeiouyAEIOU", "äëïöüÿÄËÏÖÜ"),
    ];
    let accent = match accent {
        '\u{301}' => '´',
        '\u{300}' => '`',
        '\u{302}' => '^',
        '\u{303}' => '~',
        '\u{308}' => '¨',
        a => a,
    };
    let (_, from, to) = table.iter().find(|(a, _, _)| *a == accent)?;
    from.chars().position(|x| x == c).and_then(|i| to.chars().nth(i))
}

/// Dead keys arrive as combining marks (see the miniquad patch).
pub fn is_dead(c: char) -> bool {
    matches!(c, '\u{300}' | '\u{301}' | '\u{302}' | '\u{303}' | '\u{308}')
}

/// Punctuation or symbol: not a space and not a letter or digit.
fn is_punct(c: char) -> bool {
    !c.is_whitespace() && !c.is_alphanumeric()
}

/// The visible accent of a dead key, for accent + space.
pub fn spacing(c: char) -> char {
    match c {
        '\u{300}' => '`',
        '\u{301}' => '´',
        '\u{302}' => '^',
        '\u{303}' => '~',
        '\u{308}' => '¨',
        c => c,
    }
}

impl Doc {
    pub fn all_pages(&self) -> Vec<&[Glyph]> {
        let mut v: Vec<&[Glyph]> = self.done.iter().map(|p| p.as_slice()).collect();
        v.push(&self.page);
        v
    }

    pub fn is_empty(&self) -> bool {
        self.done.is_empty() && self.page.is_empty()
    }

    /// Counter of text changes (see `rev`).
    pub fn rev(&self) -> u64 {
        self.rev
    }

    /// Opens a new undo step unless this edit continues the current one.
    fn checkpoint(&mut self, kind: Edit, now: f64) {
        let grouped = matches!(self.last, Some((k, at, t)) if k == kind && at == self.cursor && now - t < GROUP_PAUSE);
        if !grouped {
            if self.history.len() == UNDO_MAX {
                self.history.remove(0);
            }
            self.history.push(Snap { page: self.page.clone(), cursor: self.cursor, done: self.done.len() });
        }
    }

    /// After an edit: remember it for grouping and count it as a change.
    fn settle(&mut self, kind: Edit, now: f64) {
        self.last = Some((kind, self.cursor, now));
        self.rev = next_rev();
    }

    /// Ends the current undo step, e.g. when the cursor moves.
    pub fn break_group(&mut self) {
        self.last = None;
    }

    /// Restores the state before the last undo step, cursor included. False if there is none.
    pub fn undo(&mut self) -> bool {
        let Some(s) = self.history.pop() else { return false };
        self.page = s.page;
        self.cursor = s.cursor;
        // pages filled during the step came from this page: putting it back restores them
        self.done.truncate(s.done);
        self.last = None;
        self.rev = next_rev();
        true
    }

    pub fn insert(&mut self, c: char, red: bool, now: f64) {
        self.checkpoint(Edit::Type, now);
        self.page.insert(self.cursor, Glyph { c, red, struck: false, fx: Fx::random(now) });
        self.cursor += 1;
        self.settle(Edit::Type, now);
    }

    /// Deletes the char before the cursor. Returns false at the start of the page.
    pub fn backspace(&mut self, now: f64) -> bool {
        if self.cursor == 0 {
            return false;
        }
        self.checkpoint(Edit::Delete, now);
        self.cursor -= 1;
        self.page.remove(self.cursor);
        self.settle(Edit::Delete, now);
        true
    }

    /// Deletes the char after the cursor. Returns false at the end of the page.
    pub fn delete(&mut self, now: f64) -> bool {
        if self.cursor >= self.page.len() {
            return false;
        }
        self.checkpoint(Edit::Delete, now);
        self.page.remove(self.cursor);
        self.settle(Edit::Delete, now);
        true
    }

    /// Where Ctrl+Backspace starts deleting: the spaces before the cursor, then the
    /// punctuation stuck to the word (it belongs to it), then the letters.
    /// At the start of a line it only takes the line break.
    pub fn word_start(&self) -> usize {
        let g = &self.page;
        let mut i = self.cursor.min(g.len());
        if i > 0 && g[i - 1].c == '\n' {
            return i - 1;
        }
        while i > 0 && g[i - 1].c == ' ' {
            i -= 1;
        }
        if i == 0 || g[i - 1].c == '\n' {
            return i;
        }
        while i > 0 && is_punct(g[i - 1].c) {
            i -= 1;
        }
        while i > 0 && g[i - 1].c.is_alphanumeric() {
            i -= 1;
        }
        i
    }

    /// Ctrl+Backspace: deletes from the cursor back to `word_start`. False if nothing to delete.
    pub fn delete_word(&mut self, now: f64) -> bool {
        let start = self.word_start();
        if start == self.cursor {
            return false;
        }
        self.checkpoint(Edit::Delete, now);
        self.page.drain(start..self.cursor);
        self.cursor = start;
        self.settle(Edit::Delete, now);
        true
    }

    /// Strike the nearest unstruck char before the cursor (typewriter style).
    pub fn strike(&mut self, now: f64) -> bool {
        let found = self.page[..self.cursor].iter().rposition(|g| !g.struck && g.c != '\n' && g.c != ' ');
        let Some(i) = found else { return false };
        self.checkpoint(Edit::Delete, now);
        self.page[i].struck = true;
        self.page[i].fx.born = now;
        self.settle(Edit::Delete, now);
        true
    }

    /// Strike mode with Ctrl+Backspace: strikes the nearest word before the cursor, whole.
    pub fn strike_word(&mut self, now: f64) -> bool {
        let found = self.page[..self.cursor].iter().rposition(|g| !g.struck && g.c != '\n' && g.c != ' ');
        let Some(i) = found else { return false };
        let mut j = i;
        while j > 0 && !matches!(self.page[j - 1].c, ' ' | '\n') {
            j -= 1;
        }
        self.checkpoint(Edit::Delete, now);
        for g in self.page[j..=i].iter_mut().filter(|g| !g.struck) {
            g.struck = true;
            g.fx.born = now;
        }
        self.settle(Edit::Delete, now);
        true
    }

    /// Move the lines past `lpp` to a new page. Returns true if a page was filled.
    pub fn overflow(&mut self, cols: usize, wrap: bool, lpp: usize) -> bool {
        let l = layout(&self.page, self.cursor, cols, wrap);
        if l.lines <= lpp {
            return false;
        }
        let split = l.pos.iter().position(|p| p.0 >= lpp).unwrap_or(self.page.len());
        let rest = self.page.split_off(split);
        let filled = std::mem::replace(&mut self.page, rest);
        self.cursor = self.cursor.saturating_sub(split);
        self.done.push(filled);
        self.rev = next_rev();
        true
    }

    pub fn word_count(&self) -> usize {
        self.all_pages()
            .iter()
            .map(|p| {
                let s: String = p.iter().filter(|g| !g.struck).map(|g| g.c).collect();
                s.split_whitespace().count()
            })
            .sum()
    }

    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        crate::config::write_atomic(path, serde_json::to_string(self).map_err(std::io::Error::other)?.as_bytes())
    }

    pub fn load_from(path: &std::path::Path) -> Option<Doc> {
        let mut d: Doc = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
        d.cursor = d.cursor.min(d.page.len());
        d.rev = next_rev();
        for g in d.done.iter_mut().flatten().chain(d.page.iter_mut()) {
            g.fx = Fx::random(-10.0);
        }
        Some(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn glyphs(s: &str) -> Vec<Glyph> {
        s.chars().map(|c| Glyph { c, red: false, struck: false, fx: Fx::default() }).collect()
    }

    #[test]
    fn wraps_words() {
        let g = glyphs("hola mundo lindo");
        let l = layout(&g, g.len(), 10, true);
        assert_eq!(l.pos[5], (0, 5)); // "mundo" fits exactly
        assert_eq!(l.pos[11], (1, 0)); // "lindo" moves down
        assert_eq!(l.lines, 2);
        let l = layout(&g, g.len(), 10, false);
        assert_eq!(l.lines, 1);
    }

    #[test]
    fn dead_keys_are_only_real_accents() {
        // agudo, grave, circunflejo, tilde y diéresis cuentan como acento muerto
        for c in ['\u{301}', '\u{300}', '\u{302}', '\u{303}', '\u{308}'] {
            assert!(is_dead(c), "{c:?} debería ser acento muerto");
        }
        // macron, breve y punto arriba no se usan en español: no quedan pendientes
        for c in ['\u{304}', '\u{306}', '\u{307}', 'a'] {
            assert!(!is_dead(c), "{c:?} no debería ser acento muerto");
        }
    }

    #[test]
    fn overflow_moves_lines() {
        let mut d = Doc { page: glyphs("a\nb\nc\nd"), cursor: 7, ..Default::default() };
        assert!(d.overflow(10, true, 2));
        assert_eq!(d.done[0].len(), 4);
        assert_eq!(d.page.iter().map(|g| g.c).collect::<String>(), "c\nd");
        assert_eq!(d.cursor, 3);
    }

    #[test]
    fn composes_accents() {
        assert_eq!(compose('´', 'a'), Some('á'));
        assert_eq!(compose('~', 'n'), Some('ñ'));
        assert_eq!(compose('\u{308}', 'u'), Some('ü'));
        assert_eq!(compose('´', 'x'), None);
    }

    fn doc(s: &str) -> Doc {
        Doc { page: glyphs(s), cursor: s.chars().count(), ..Default::default() }
    }

    fn text(d: &Doc) -> String {
        d.page.iter().map(|g| g.c).collect()
    }

    /// Types `s` at `t0`, 0.1 s apart, as the keyboard would.
    fn type_str(d: &mut Doc, s: &str, t0: f64) {
        for (i, c) in s.chars().enumerate() {
            d.insert(c, false, t0 + i as f64 * 0.1);
        }
    }

    #[test]
    fn revisions_never_repeat_across_documents() {
        // caches keyed by rev must not match a new document (e.g. after saving a page)
        let mut a = doc("abc");
        let before = a.rev();
        let b = Doc::default();
        assert_ne!(b.rev(), before);
        a.insert('x', false, 0.0);
        assert_ne!(a.rev(), before);
        assert_ne!(a.rev(), b.rev());
    }

    #[test]
    fn undo_restores_text_and_cursor() {
        let mut d = Doc::default();
        type_str(&mut d, "hola", 0.0);
        assert!(d.undo());
        assert_eq!(text(&d), "");
        assert_eq!(d.cursor, 0);
        assert!(!d.undo(), "nothing left to undo");
    }

    #[test]
    fn continuous_typing_is_one_undo_step() {
        let mut d = Doc::default();
        type_str(&mut d, "hola mundo", 0.0);
        d.undo();
        assert_eq!(text(&d), "");
    }

    #[test]
    fn pause_splits_the_group() {
        let mut d = Doc::default();
        type_str(&mut d, "ab", 0.0);
        type_str(&mut d, "cd", 5.0);
        d.undo();
        assert_eq!(text(&d), "ab");
        assert_eq!(d.cursor, 2);
    }

    #[test]
    fn moving_the_cursor_splits_the_group() {
        let mut d = Doc::default();
        type_str(&mut d, "ab", 0.0);
        d.cursor = 1; // Left arrow
        d.break_group();
        d.insert('x', false, 0.3);
        assert_eq!(text(&d), "axb");
        d.undo();
        assert_eq!(text(&d), "ab");
        assert_eq!(d.cursor, 1, "undo puts the cursor back where the step began");
    }

    #[test]
    fn deleting_splits_typing_and_undoes_in_order() {
        let mut d = Doc::default();
        type_str(&mut d, "ab", 0.0);
        assert!(d.backspace(0.3));
        assert_eq!(text(&d), "a");
        d.insert('c', false, 0.4);
        assert_eq!(text(&d), "ac");
        d.undo();
        assert_eq!(text(&d), "a");
        d.undo();
        assert_eq!(text(&d), "ab");
        d.undo();
        assert_eq!(text(&d), "");
    }

    #[test]
    fn undo_puts_back_a_deleted_char_at_its_place() {
        let mut d = doc("hola");
        assert!(d.backspace(0.0));
        assert_eq!(text(&d), "hol");
        d.undo();
        assert_eq!(text(&d), "hola");
        assert_eq!(d.cursor, 4);
    }

    #[test]
    fn undo_steps_are_capped() {
        let mut d = Doc::default();
        for i in 0..UNDO_MAX + 20 {
            d.insert('x', false, i as f64);
            d.break_group();
        }
        let mut steps = 0;
        while d.undo() {
            steps += 1;
        }
        assert_eq!(steps, UNDO_MAX);
    }

    #[test]
    fn undo_takes_back_a_filled_page() {
        // a third line on a page of two lines: the page is filled and moves to `done`
        let mut d = Doc { page: glyphs("a\nb"), cursor: 3, ..Default::default() };
        d.insert('\n', false, 0.0);
        assert!(d.overflow(10, true, 2));
        assert_eq!(d.done.len(), 1);
        d.undo();
        assert!(d.done.is_empty(), "the filled page comes back to the live page");
        assert_eq!(text(&d), "a\nb");
        assert_eq!(d.cursor, 3);
    }

    #[test]
    fn ctrl_backspace_at_start_and_on_empty_text() {
        let mut d = doc("");
        assert_eq!(d.word_start(), 0);
        assert!(!d.delete_word(0.0));
        let mut d = doc("hola");
        d.cursor = 0;
        assert!(!d.delete_word(0.0));
        assert_eq!(text(&d), "hola");
    }

    #[test]
    fn ctrl_backspace_deletes_the_previous_word() {
        let mut d = doc("hola mundo");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "hola ");
        assert_eq!(d.cursor, 5);
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "");
    }

    #[test]
    fn ctrl_backspace_takes_the_spaces_before_the_cursor() {
        let mut d = doc("hola   ");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "");
        let mut d = doc("uno  dos   ");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "uno  ");
        let mut d = doc("   ");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "");
    }

    #[test]
    fn ctrl_backspace_takes_punctuation_with_the_word() {
        let mut d = doc("hola, mundo!");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "hola, ");
        let mut d = doc("hola,");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "");
        let mut d = doc("hola...  ");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "");
        let mut d = doc("foo.bar");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "foo.", "a dot inside a word is a boundary");
    }

    #[test]
    fn ctrl_backspace_at_line_start_takes_the_line_break() {
        let mut d = doc("uno\n");
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "uno");
        let mut d = doc("uno\ndos");
        d.cursor = 4; // right after the break
        assert!(d.delete_word(0.0));
        assert_eq!(text(&d), "unodos");
    }

    #[test]
    fn ctrl_backspace_is_undone_as_one_step() {
        let mut d = doc("hola mundo");
        d.delete_word(0.0);
        d.undo();
        assert_eq!(text(&d), "hola mundo");
        assert_eq!(d.cursor, 10);
    }

    #[test]
    fn strike_word_strikes_the_whole_word_and_undoes() {
        let mut d = doc("hola mundo");
        assert!(d.strike_word(0.0));
        assert!(d.page[..5].iter().all(|g| !g.struck), "\"hola \" untouched");
        assert!(d.page[5..].iter().all(|g| g.struck), "\"mundo\" struck whole");
        assert_eq!(text(&d), "hola mundo", "striking keeps the text");
        assert!(d.strike_word(5.0), "after a pause it is a new step");
        assert!(d.page.iter().all(|g| g.struck || g.c == ' '));
        d.undo();
        assert_eq!(d.page.iter().filter(|g| g.struck).count(), 5, "undo removes only the last strike");
    }
}

