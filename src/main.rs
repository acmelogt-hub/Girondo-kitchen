// En Windows, la versión de release no abre una consola negra junto a la ventana.
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod config;
mod doc;
mod export;
mod scene;
mod sound;
mod spell;
mod style;
mod ui;

use config::{data_dir, Action, Lang, Settings};
use doc::{layout, Doc, Glyph, Layout};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use style::*;

fn conf() -> Conf {
    Conf {
        window_title: "Girondo-kitchen".into(),
        window_width: 1280,
        window_height: 800,
        window_resizable: true,
        icon: Some(macroquad::miniquad::conf::Icon {
            small: *include_bytes!("../assets/icon/small-16.rgba"),
            medium: *include_bytes!("../assets/icon/medium-32.rgba"),
            big: *include_bytes!("../assets/icon/big-64.rgba"),
        }),
        ..Default::default()
    }
}

pub struct FontEntry {
    pub name: String,
    pub bytes: Vec<u8>,
    pub min_px: f32,
    pub font: Font,
}

/// Sizes in low-res target pixels, recomputed every frame.
#[derive(Clone, Copy, Default)]
pub struct Geo {
    pub tw: f32,
    pub th: f32,
    pub scale: f32,
    pub font_px: u16,
    pub char_w: f32,
    pub line_h: f32,
    pub ascent: f32,
    pub mx: f32,
    pub mtop: f32,
    pub page_w: f32,
    /// INFINITY for endless paper
    pub page_h: f32,
    pub cols: usize,
    pub lpp: usize,
    pub wrap: bool,
    pub ui_px: u16,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max: f32,
    color: Color,
    size: f32,
}

pub struct Browse {
    i: usize,
    /// page width, font size, dark: redraw when any changes
    key: (u32, u16, bool),
    rt: RenderTarget,
    h: f32,
    label: String,
}

pub struct TearFx {
    kind: usize,
    t0: f64,
    layer: RenderTarget,
}

pub enum Mode {
    Write,
    Menu(ui::MenuState),
    Save(ui::SaveState),
    Tearing(TearFx),
    /// Reading a filled page (PageUp), read-only.
    Browse(Browse),
}

/// Cache key of the live page layout: (text revision, cursor, cols, wrap).
type LayoutKey = (u64, usize, usize, bool);

pub struct App {
    pub s: Settings,
    pub doc: Doc,
    pub fonts: Vec<FontEntry>,
    pub ui_font: Font,
    pub sounds: sound::Sounds,
    pub bg_img: Option<scene::BgImage>,
    spot: Texture2D,
    pub mode: Mode,
    pub geo: Geo,
    pub toast: Option<(String, f64)>,
    pub fullscreen: bool,
    pub red: bool,
    pub spell: Option<spell::Spell>,
    spell_tried: Option<Lang>,
    marks: Vec<bool>,
    marks_dirty: bool,
    dead: Option<char>,
    view: Vec2,
    shake: f32,
    particles: Vec<Particle>,
    swap: Option<(Vec<Glyph>, f32, f64)>,
    enter_t0: f64,
    rt: Option<RenderTarget>,
    blur_rt: Option<RenderTarget>,
    paper: Option<((u32, u32, usize, usize, bool), Texture2D)>,
    autosave_dirty: bool,
    last_autosave: f64,
    last_key: f64,
    writing_time: f64,
    repeat: Option<(KeyCode, f64)>,
    /// Layout of the live page, keyed by (text revision, cursor, cols, wrap).
    lcache: RefCell<Option<(LayoutKey, Rc<Layout>)>>,
    /// Word count, keyed by text revision.
    wcache: Cell<Option<(u64, usize)>>,
}

fn ease_out(k: f32) -> f32 {
    1.0 - (1.0 - k).powi(3)
}
fn ease_in(k: f32) -> f32 {
    k * k * k
}

pub fn rt_camera(rt: &RenderTarget, w: f32, h: f32) -> Camera2D {
    let mut c = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h));
    c.render_target = Some(rt.clone());
    c
}

fn new_rt(w: f32, h: f32, filter: FilterMode) -> RenderTarget {
    let rt = render_target(w.max(1.0) as u32, h.max(1.0) as u32);
    rt.texture.set_filter(filter);
    rt
}

pub fn scan_fonts() -> Vec<FontEntry> {
    let mut v: Vec<FontEntry> = Vec::new();
    for (name, bytes, min_px) in BUILTIN_FONTS {
        if let Ok(mut f) = load_ttf_font_from_bytes(bytes) {
            f.set_filter(FilterMode::Nearest);
            v.push(FontEntry { name: name.to_string(), bytes: bytes.to_vec(), min_px: *min_px, font: f });
        }
    }
    if let Ok(rd) = std::fs::read_dir(data_dir().join("fuentes")) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            if ext != "ttf" && ext != "otf" {
                continue;
            }
            if let Ok(bytes) = std::fs::read(&p) {
                if let Ok(mut f) = load_ttf_font_from_bytes(&bytes) {
                    f.set_filter(FilterMode::Nearest);
                    let name = p.file_stem().unwrap().to_string_lossy().into_owned();
                    v.push(FontEntry { name, bytes, min_px: 10.0, font: f });
                }
            }
        }
    }
    v
}

/// Soft round light: transparent center, warm shadow at the edge.
fn spot_texture() -> Texture2D {
    let n = 256u16;
    let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let d = (((x as f32 + 0.5) / n as f32 - 0.5).hypot((y as f32 + 0.5) / n as f32 - 0.5) * 2.0).min(1.0);
            let a = d * d * (3.0 - 2.0 * d);
            img.set_pixel(x as u32, y as u32, Color::new(0.16, 0.11, 0.07, a));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

/// Glyph index at (line, col) of a layout: the last glyph at or before col on that line,
/// else the line end. Moving between lines keeps the column when the line is short.
fn glyph_at(l: &Layout, page: &[Glyph], line: usize, col: usize) -> usize {
    let mut best = None;
    for (i, p) in l.pos.iter().enumerate() {
        if p.0 == line {
            if p.1 <= col {
                best = Some(i);
            }
            if p.1 == col {
                return i;
            }
        } else if p.0 > line {
            return best.map(|b| if l.pos[b].1 < col { b + 1 } else { b }).unwrap_or(i);
        }
    }
    best.map(|b| if l.pos[b].1 < col && page[b].c != '\n' { b + 1 } else { b }).unwrap_or(page.len())
}

/// (ctrl, shift, alt) held now.
pub fn mods() -> (bool, bool, bool) {
    let down = |a, b| is_key_down(a) || is_key_down(b);
    (
        down(KeyCode::LeftControl, KeyCode::RightControl),
        down(KeyCode::LeftShift, KeyCode::RightShift),
        down(KeyCode::LeftAlt, KeyCode::RightAlt),
    )
}

pub fn open_folder(p: &std::path::Path) {
    let cmd = if cfg!(windows) { "explorer" } else { "xdg-open" };
    let _ = std::process::Command::new(cmd).arg(p).spawn();
}

impl App {
    async fn new() -> Self {
        macroquad::rand::srand(miniquad::date::now() as u64);
        let s = config::load();
        let mut ui_font = load_ttf_font_from_bytes(UI_FONT).expect("ui font");
        ui_font.set_filter(FilterMode::Nearest);
        let auto = data_dir().join("autosave.json");
        let doc = Doc::load_from(&auto).unwrap_or_else(|| {
            config::quarantine(&auto);
            Doc::default()
        });
        let mut app = Self {
            s,
            doc,
            fonts: scan_fonts(),
            ui_font,
            sounds: sound::Sounds::new().await,
            bg_img: None,
            spot: spot_texture(),
            mode: Mode::Write,
            geo: Geo::default(),
            toast: None,
            fullscreen: false,
            red: false,
            spell: None,
            spell_tried: None,
            marks: vec![],
            marks_dirty: true,
            dead: None,
            view: vec2(f32::NAN, f32::NAN),
            shake: 0.0,
            particles: vec![],
            swap: None,
            enter_t0: get_time(),
            rt: None,
            blur_rt: None,
            paper: None,
            autosave_dirty: false,
            last_autosave: 0.0,
            last_key: -100.0,
            writing_time: 0.0,
            repeat: None,
            lcache: RefCell::new(None),
            wcache: Cell::new(None),
        };
        app.load_bg();
        app
    }

    pub fn t(&self, key: &str) -> &'static str {
        tr(self.s.lang, key)
    }

    pub fn font(&self) -> &FontEntry {
        self.fonts.iter().find(|f| f.name == self.s.visual.font).unwrap_or(&self.fonts[0])
    }

    pub fn load_bg(&mut self) {
        let name = &self.s.visual.bg_image;
        if self.bg_img.as_ref().map(|b| &b.name) == Some(name) {
            return;
        }
        self.bg_img = if name.is_empty() { None } else { scene::BgImage::load(&data_dir().join("fondos").join(name)) };
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), get_time()));
    }

    fn compute_geo(&mut self) {
        let v = &self.s.visual;
        let scale = v.pixel_scale.clamp(1, 4) as f32;
        let (tw, th) = ((screen_width() / scale).ceil(), (screen_height() / scale).ceil());
        let fe = self.font();
        let (_, _, cols, ratio) = PAPER_SIZES[self.s.paper_size.min(2)];
        let margin_chars = MARGINS[v.margins.min(2)].2;
        // letter size follows the page width: small / medium / large = 62 / 78 / 95 % of the window
        let frac = [0.62, 0.78, 0.95][v.font_size.min(2)];
        let adv = measure_text("MMMMMMMMMM", Some(&fe.font), 32, 1.0).width / 320.0;
        let want = tw * frac / (cols as f32 + 2.0 * margin_chars);
        // retro scales: a bigger minimum keeps the letters crisp in big pixels
        let min_px = fe.min_px.max(4.0 * scale);
        let font_px = (want / adv.max(0.1)).round().clamp(min_px, 160.0) as u16;
        let char_w = (measure_text("MMMMMMMMMM", Some(&fe.font), font_px, 1.0).width / 10.0).max(1.0);
        let ascent = measure_text("Hg", Some(&fe.font), font_px, 1.0).offset_y;
        let line_h = (font_px as f32 * 1.5).round();
        let mx = (margin_chars * char_w).round();
        let mtop = (margin_chars * 0.6 * line_h).round();
        let page_w = cols as f32 * char_w + 2.0 * mx;
        let page_h = if ratio > 0.0 { (page_w * ratio).round() } else { f32::INFINITY };
        let lpp = if ratio > 0.0 { ((page_h - 2.0 * mtop) / line_h).floor().max(1.0) as usize } else { usize::MAX };
        let ui_px = (28.0 / scale).round().max(16.0) as u16;
        self.geo = Geo { tw, th, scale, font_px, char_w, line_h, ascent, mx, mtop, page_w, page_h, cols, lpp, wrap: !self.s.eol_bell, ui_px };
    }

    fn ink(&self) -> (Color, Color) {
        if self.s.visual.dark {
            (Color::from_rgba(238, 234, 228, 255), Color::from_rgba(236, 104, 96, 255))
        } else {
            (rgb(self.s.visual.ink), rgb(RED_INK))
        }
    }

    fn paper_color(&self) -> [u8; 3] {
        if self.s.visual.dark { [20, 19, 22] } else { PAPERS[self.s.visual.paper_color.min(PAPERS.len() - 1)].2 }
    }

    fn paper_tex(&mut self) -> Texture2D {
        let g = self.geo;
        let tile_h = if g.page_h.is_finite() { g.page_h } else { 512.0 };
        let v = &self.s.visual;
        let key = (g.page_w as u32, tile_h as u32, v.paper_color, v.texture, v.dark);
        if let Some((k, t)) = &self.paper {
            if *k == key {
                return t.clone();
            }
        }
        let (w, h) = (key.0.max(1), key.1.max(1));
        let base = self.paper_color();
        let mut img = Image::gen_image_color(w as u16, h as u16, rgb(base));
        let tex_kind = v.texture;
        let dark = v.dark;
        let mut set = |x: i32, y: i32, k: f32| {
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                return;
            }
            let i = (y as usize * w as usize + x as usize) * 4;
            for c in 0..3 {
                img.bytes[i + c] = (img.bytes[i + c] as f32 * k).clamp(0.0, 255.0) as u8;
            }
        };
        let hash = |i: u32| {
            let mut x = i.wrapping_mul(747796405).wrapping_add(2891336453);
            x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
            ((x >> 22) ^ x) as f32 / u32::MAX as f32
        };
        let amp = if dark { 0.25 } else { 0.06 };
        if tex_kind >= 1 {
            for y in 0..h as i32 {
                for x in 0..w as i32 {
                    let n = hash((y as u32).wrapping_mul(9973) ^ x as u32);
                    set(x, y, 1.0 + (n - 0.5) * amp * if dark { 2.0 } else { 1.0 });
                }
            }
        }
        if tex_kind == 2 {
            for s in 0..7u32 {
                let (cx, cy) = (hash(s * 31) * w as f32, hash(s * 77 + 5) * h as f32);
                let r = 6.0 + hash(s * 13) * 26.0;
                for y in (cy - r) as i32..(cy + r) as i32 {
                    for x in (cx - r) as i32..(cx + r) as i32 {
                        let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / r;
                        if d < 1.0 {
                            let ring = if d > 0.85 { 0.9 } else { 0.96 };
                            set(x, y, if dark { 1.0 + (1.0 - ring) * 2.0 } else { ring });
                        }
                    }
                }
            }
        }
        if tex_kind == 3 {
            for s in 0..5u32 {
                let (x0, y0) = (hash(s * 11) * w as f32, hash(s * 17 + 3) * h as f32);
                let ang = hash(s * 23) * std::f32::consts::PI;
                let (dx, dy) = (ang.cos(), ang.sin());
                let len = (w.max(h)) as f32;
                let mut t = -len;
                while t < len {
                    let (x, y) = ((x0 + dx * t) as i32, (y0 + dy * t) as i32);
                    set(x, y, if dark { 1.5 } else { 0.9 });
                    set(x + (dy.abs() > 0.5) as i32, y + (dy.abs() <= 0.5) as i32, if dark { 0.8 } else { 1.04 });
                    t += 1.0;
                }
            }
        }
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        self.paper = Some((key, tex.clone()));
        tex
    }

    fn update_spell(&mut self) {
        if !self.s.spell {
            return;
        }
        if self.spell_tried != Some(self.s.lang) {
            self.spell_tried = Some(self.s.lang);
            self.spell = spell::Spell::load(self.s.lang);
            if self.spell.is_none() {
                self.toast(self.t("no_dict"));
            }
            self.marks_dirty = true;
        }
        if self.marks_dirty {
            self.marks = self.spell.as_ref().map(|sp| sp.marks(&self.doc.page)).unwrap_or_default();
            self.marks_dirty = false;
        }
    }

    fn changed(&mut self) {
        self.autosave_dirty = true;
        self.marks_dirty = true;
    }

    /// Layout of the live page. It is computed once per change, not once per call:
    /// update, input, cursor and draw all ask for it several times a frame.
    fn live_layout(&self) -> Rc<Layout> {
        let g = self.geo;
        let key = (self.doc.rev(), self.doc.cursor, g.cols, g.wrap);
        let mut c = self.lcache.borrow_mut();
        if let Some((k, l)) = c.as_ref() {
            if *k == key {
                return l.clone();
            }
        }
        let l = Rc::new(layout(&self.doc.page, self.doc.cursor, g.cols, g.wrap));
        *c = Some((key, l.clone()));
        l
    }

    /// Word count, computed when the text changes (the HUD asks every frame).
    fn words(&self) -> usize {
        let rev = self.doc.rev();
        if let Some((r, n)) = self.wcache.get() {
            if r == rev {
                return n;
            }
        }
        let n = self.doc.word_count();
        self.wcache.set(Some((rev, n)));
        n
    }

    /// Ctrl+Z: undo the last step of writing.
    fn undo(&mut self) {
        self.dead = None;
        if self.doc.undo() {
            self.changed();
            self.shake = 0.6 * self.s.anim_intensity;
            self.toast(self.t("undone"));
        } else {
            self.toast(self.t("undo_none"));
        }
    }

    pub fn autosave(&mut self, force: bool) {
        let now = get_time();
        if self.autosave_dirty && (force || now - self.last_autosave > 3.0) {
            self.autosave_dirty = self.doc.save_to(&data_dir().join("autosave.json")).is_err();
            self.last_autosave = now;
        }
    }

    // ---------- input ----------

    fn bind_pressed(&self, a: Action) -> bool {
        let b = self.s.bind(a);
        let Some(k) = b.keycode() else { return false };
        let (ctrl, shift, alt) = mods();
        is_key_pressed(k) && b.ctrl == ctrl && b.shift == shift && b.alt == alt
    }

    /// Pressed now, or held with auto-repeat.
    fn key_rep(&mut self, k: KeyCode) -> bool {
        let now = get_time();
        if is_key_pressed(k) {
            self.repeat = Some((k, now + 0.4));
            return true;
        }
        if let Some((rk, next)) = self.repeat {
            if rk == k && is_key_down(k) && now >= next {
                self.repeat = Some((k, now + 0.035));
                return true;
            }
        }
        false
    }

    fn global_actions(&mut self) {
        if self.bind_pressed(Action::Fullscreen) {
            self.fullscreen = !self.fullscreen;
            set_fullscreen(self.fullscreen);
        }
        if self.bind_pressed(Action::Dark) {
            self.s.visual.dark = !self.s.visual.dark;
            config::save(&self.s);
        }
    }

    fn update_write(&mut self) {
        let now = get_time();
        let g = self.geo;
        if is_key_pressed(KeyCode::PageUp) {
            match self.doc.done.len() {
                0 => self.toast(self.t("no_prev")),
                n => self.show_page(n - 1),
            }
            return;
        }
        if self.bind_pressed(Action::Tear) {
            while get_char_pressed().is_some() {}
            self.start_tear();
            return;
        }
        if self.bind_pressed(Action::Menu) {
            self.dead = None;
            self.mode = Mode::Menu(ui::MenuState::default());
            return;
        }
        if self.bind_pressed(Action::Focus) {
            // off -> line -> hide -> both, as two bits
            let n = (self.s.focus_line as usize + 2 * self.s.focus_hide as usize + 1) % 4;
            (self.s.focus_line, self.s.focus_hide) = (n & 1 != 0, n & 2 != 0);
            config::save(&self.s);
            self.toast(self.t(["focus_off", "focus_l", "focus_h", "focus_lh"][n]));
        }
        if self.bind_pressed(Action::Ribbon) {
            self.red = !self.red;
            self.toast(self.t(if self.red { "ribbon_red" } else { "ribbon_black" }));
        }
        // Windows sends AltGr as Ctrl+RightAlt: those chars (@, #, ...) must still type
        let (ctrl, shift, alt) = mods();
        if ctrl && !shift && !alt && is_key_pressed(KeyCode::Z) {
            self.undo();
        }
        while let Some(c) = get_char_pressed() {
            if c.is_control() || (ctrl && !alt) {
                continue;
            }
            if cfg!(target_os = "linux") && doc::is_dead(c) {
                if let Some(p) = self.dead.take() {
                    self.type_char(doc::spacing(p));
                    if p == c { continue; }
                }
                self.dead = Some(c);
                continue;
            }
            if let Some(acc) = self.dead.take() {
                if c == ' ' {
                    self.type_char(doc::spacing(acc));
                    continue;
                }
                match doc::compose(acc, c) {
                    Some(x) => self.type_char(x),
                    None => {
                        self.type_char(doc::spacing(acc));
                        self.type_char(c);
                    }
                }
                continue;
            }
            self.type_char(c);
        }
        if is_key_pressed(KeyCode::Backspace) { self.dead = None; }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            if let Some(p) = self.dead.take() {
                self.type_char(doc::spacing(p));
            }
        }
        if (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter)) && !self.bind_pressed(Action::Tear) && !(shift && self.s.bind(Action::Tear).key == "Enter") {
            self.type_char('\n');
        }
        if self.key_rep(KeyCode::Backspace) {
            // Ctrl+Backspace works on the word before the cursor; strike mode strikes it instead
            let word = ctrl && !alt;
            if self.s.backspace_strike {
                let hit = if word { self.doc.strike_word(now) } else { self.doc.strike(now) };
                if hit {
                    self.sounds.key(self.s.sound_set, self.s.vol_keys, false);
                    self.shake = 0.6 * self.s.anim_intensity;
                }
            } else if word {
                if self.doc.delete_word(now) {
                    self.sounds.key(self.s.sound_set, self.s.vol_keys, false);
                }
            } else {
                self.doc.backspace(now);
                self.sounds.key(self.s.sound_set, self.s.vol_keys, false);
            }
            self.changed();
        }
        if self.key_rep(KeyCode::Delete) {
            self.doc.delete(now);
            self.sounds.key(self.s.sound_set, self.s.vol_keys, false);
            self.changed();
        }
        let l = self.live_layout();
        // moving the cursor ends the undo step being typed
        let cursor_before_moves = self.doc.cursor;
        if self.key_rep(KeyCode::Left) {
            self.doc.cursor = self.doc.cursor.saturating_sub(1);
        }
        if self.key_rep(KeyCode::Right) {
            self.doc.cursor = (self.doc.cursor + 1).min(self.doc.page.len());
        }
        if self.key_rep(KeyCode::Up) && l.cursor.0 > 0 {
            self.doc.cursor = glyph_at(&l, &self.doc.page, l.cursor.0 - 1, l.cursor.1);
        }
        if self.key_rep(KeyCode::Down) && l.cursor.0 + 1 < l.lines {
            self.doc.cursor = glyph_at(&l, &self.doc.page, l.cursor.0 + 1, l.cursor.1);
        }
        if is_key_pressed(KeyCode::Home) {
            self.doc.cursor = glyph_at(&l, &self.doc.page, l.cursor.0, 0);
        }
        if is_key_pressed(KeyCode::End) {
            self.doc.cursor = glyph_at(&l, &self.doc.page, l.cursor.0, usize::MAX);
        }
        // mouse: buttons, then click on the page moves the cursor
        if is_mouse_button_pressed(MouseButton::Left) {
            let m = Vec2::from(mouse_position()) / g.scale;
            match self.button_at(m) {
                Some(0) => {
                    self.s.visual.dark = !self.s.visual.dark;
                    config::save(&self.s);
                }
                Some(_) => self.mode = Mode::Menu(ui::MenuState::default()),
                None => {
                    let (px, py) = self.page_origin();
                    let line = ((m.y - py - g.mtop) / g.line_h).floor();
                    let col = ((m.x - px - g.mx) / g.char_w).round();
                    if line >= 0.0 && col >= 0.0 && m.x >= px && m.x <= px + g.page_w {
                        self.doc.cursor = glyph_at(&l, &self.doc.page, line as usize, col as usize);
                    }
                }
            }
        }
        if self.doc.cursor != cursor_before_moves {
            self.doc.break_group();
        }
    }

    fn type_char(&mut self, c: char) {
        let g = self.geo;
        let now = get_time();
        if !g.wrap && c != '\n' {
            // the whole line counts, also when typing in its middle
            let l = layout(&self.doc.page, self.doc.cursor, g.cols, false);
            let len = l.pos.iter().zip(&self.doc.page).filter(|(p, gl)| p.0 == l.cursor.0 && gl.c != '\n').count();
            if len >= g.cols {
                self.sounds.bell(self.s.sound_set, self.s.vol_keys);
                self.shake = 1.0;
                return;
            }
            if len + 1 == g.cols.saturating_sub(6) {
                self.sounds.bell(self.s.sound_set, self.s.vol_keys);
            }
        }
        self.doc.insert(c, self.red, now);
        self.last_key = now;
        let space = c == ' ' || c == '\n';
        self.sounds.key(self.s.sound_set, self.s.vol_keys, space);
        let k = self.s.anim_intensity;
        self.shake = if c == '\n' { 1.5 * k } else { 0.5 * k };
        if self.s.particles && !space && k > 0.0 {
            let (x, y) = self.cursor_px();
            let (ink, red) = self.ink();
            let col = if self.red { red } else { ink };
            for _ in 0..(2.0 + 5.0 * k) as usize {
                self.particles.push(Particle {
                    pos: vec2(x - g.char_w * 0.5, y + g.line_h * 0.5),
                    vel: vec2(gen_range(-30.0, 30.0), gen_range(-50.0, -5.0)) * (0.5 + k),
                    life: 0.0,
                    max: gen_range(0.25, 0.6),
                    color: col,
                    size: if gen_range(0, 4) == 0 { 2.0 } else { 1.0 },
                });
            }
        }
        if self.doc.overflow(g.cols, g.wrap, g.lpp) {
            let old = self.doc.done.last().cloned().unwrap_or_default();
            self.swap = Some((old, self.view.y, now));
            self.enter_t0 = now;
            self.view.y = f32::NAN;
            self.sounds.tear(2, self.s.vol_tear * 0.6);
        }
        self.changed();
    }

    fn start_tear(&mut self) {
        if self.doc.is_empty() {
            self.shake = 2.0;
            return;
        }
        let g = self.geo;
        let layer = new_rt(g.tw, g.th, FilterMode::Nearest);
        set_camera(&rt_camera(&layer, g.tw, g.th));
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        let (x, y) = self.page_origin();
        let tex = self.paper_tex();
        let lay = layout(&self.doc.page, self.doc.page.len(), g.cols, g.wrap);
        self.draw_page(&self.doc.page, &lay, None, x, y, None, &tex, None);
        set_default_camera();
        let kind = self.s.tear_anim.min(2);
        self.sounds.tear(kind, self.s.vol_tear);
        // paper scraps from the top edge
        if self.s.particles {
            let pc = rgb(self.paper_color());
            for _ in 0..30 {
                self.particles.push(Particle {
                    pos: vec2(x + gen_range(0.0, g.page_w), y.max(0.0) + gen_range(0.0, 6.0)),
                    vel: vec2(gen_range(-40.0, 40.0), gen_range(-90.0, -10.0)),
                    life: 0.0,
                    max: gen_range(0.4, 0.9),
                    color: pc,
                    size: gen_range(1.0, 3.0f32).floor(),
                });
            }
        }
        self.mode = Mode::Tearing(TearFx { kind, t0: get_time(), layer });
    }

    /// After save or bin: fresh page slides in.
    pub fn new_page(&mut self) {
        self.doc = Doc::default();
        self.autosave_dirty = true;
        self.autosave(true);
        self.enter_t0 = get_time();
        self.view = vec2(f32::NAN, f32::NAN);
        self.sounds.tear(3, self.s.vol_tear * 0.5);
        self.mode = Mode::Write;
    }

    // ---------- geometry ----------

    /// Target position of the page's top-left corner (unsmoothed).
    fn page_target(&self) -> Vec2 {
        let g = self.geo;
        let l = self.live_layout();
        let anchor = (g.th * 0.55).round();
        let y = anchor - g.mtop - l.cursor.0 as f32 * g.line_h;
        let cx = g.mx + l.cursor.1 as f32 * g.char_w;
        let x = if self.s.anim_carriage {
            // the carriage moves the page; the typing point stays under the guide
            (g.tw / 2.0 - cx - g.char_w / 2.0).round()
        } else if g.page_w <= g.tw - 8.0 {
            ((g.tw - g.page_w) / 2.0).round()
        } else {
            (g.tw / 2.0 - cx).clamp(g.tw - g.page_w - 4.0, 4.0).round()
        };
        vec2(x, y)
    }

    fn page_origin(&self) -> (f32, f32) {
        let mut v = self.view;
        if !v.x.is_finite() || !v.y.is_finite() {
            v = self.page_target();
        }
        let k = ease_out(((get_time() - self.enter_t0) as f32 / 0.5).min(1.0));
        (v.x.round(), (v.y + (1.0 - k) * self.geo.th).round())
    }

    fn cursor_px(&self) -> (f32, f32) {
        let g = self.geo;
        let l = self.live_layout();
        let (x, y) = self.page_origin();
        (x + g.mx + l.cursor.1 as f32 * g.char_w, y + g.mtop + l.cursor.0 as f32 * g.line_h)
    }

    /// Top-right buttons: 0 = dark page, 1 = options.
    fn button_rects(&self) -> [Rect; 2] {
        let s = self.geo.ui_px as f32;
        let x = self.geo.tw - 2.0 * (s + 4.0) - 4.0;
        [Rect::new(x, 4.0, s, s), Rect::new(x + s + 4.0, 4.0, s, s)]
    }

    fn button_at(&self, m: Vec2) -> Option<usize> {
        if self.s.focus_hide {
            return None;
        }
        self.button_rects().iter().position(|r| r.contains(m))
    }

    // ---------- update ----------

    fn update(&mut self) {
        self.compute_geo();
        self.update_spell();
        let dt = get_frame_time().min(0.05);
        let now = get_time();
        self.global_actions();
        match &self.mode {
            Mode::Write => self.update_write(),
            Mode::Browse(_) => self.update_browse(),
            Mode::Menu(_) => self.update_menu(),
            Mode::Save(_) => self.update_save(),
            Mode::Tearing(fx) => {
                while get_char_pressed().is_some() {}
                if now - fx.t0 > [0.55, 0.9, 0.8][fx.kind] {
                    self.mode = Mode::Save(ui::SaveState::new(self.s.last_format));
                }
            }
        }
        // smooth view
        let t = self.page_target();
        if !self.view.x.is_finite() || !self.view.y.is_finite() {
            self.view = t;
        }
        let kx = 1.0 - (-dt * 14.0).exp();
        let ky = 1.0 - (-dt * 10.0).exp();
        self.view.x += (t.x - self.view.x) * kx;
        self.view.y += (t.y - self.view.y) * ky;
        self.shake = (self.shake - dt * 8.0).max(0.0);
        for p in &mut self.particles {
            p.life += dt;
            p.vel.y += 160.0 * dt;
            p.pos += p.vel * dt;
        }
        self.particles.retain(|p| p.life < p.max);
        if let Some((_, _, t0)) = &self.swap {
            if now - t0 > 0.7 {
                self.swap = None;
            }
        }
        if now - self.last_key < 5.0 {
            self.writing_time += dt as f64;
        }
        self.autosave(false);
    }

    // ---------- draw ----------

    /// Draw one page at (x, y). cursor/marks only for the live page.
    #[allow(clippy::too_many_arguments)]
    fn draw_page(&self, glyphs: &[Glyph], l: &Layout, cursor: Option<usize>, x: f32, y: f32, marks: Option<&[bool]>, tex: &Texture2D, height: Option<f32>) {
        let g = self.geo;
        let now = get_time();
        let k = self.s.anim_intensity;
        let fe = self.font();
        let h = height.unwrap_or(if g.page_h.is_finite() { g.page_h } else { (g.th - y + 8.0).max(g.th) });
        // shadow + paper
        if height.is_none() {
            // soft layered shadow
            let s = (g.line_h * 0.12).max(1.0);
            for (i, a) in [(4.0, 0.06), (2.5, 0.08), (1.2, 0.12)] {
                draw_rectangle(x - s * i * 0.3, y + s * i * 0.5, g.page_w + s * i * 0.6, h, Color::new(0.0, 0.0, 0.0, a));
            }
        }
        let tile_h = tex.height();
        let mut ty = 0.0;
        while ty < h {
            let part = (h - ty).min(tile_h);
            let yy = y + ty;
            if yy + part > -2.0 && yy < g.th + 2.0 || height.is_some() {
                draw_texture_ex(tex, x, yy, WHITE, DrawTextureParams {
                    dest_size: Some(vec2(g.page_w, part)),
                    source: Some(Rect::new(0.0, 0.0, g.page_w, part)),
                    ..Default::default()
                });
            }
            ty += tile_h;
        }
        // ruled lines or grid
        let line_c = if self.s.visual.dark { Color::new(1.0, 1.0, 1.0, 0.08) } else { Color::new(0.25, 0.4, 0.7, 0.18) };
        let rows = ((h - g.mtop) / g.line_h) as i32;
        if self.s.visual.lines > 0 {
            for r in 1..=rows {
                let ly = (y + g.mtop + r as f32 * g.line_h - 2.0).floor();
                if ly > -1.0 && ly < g.th + 1.0 || height.is_some() {
                    draw_rectangle(x + 2.0, ly, g.page_w - 4.0, 1.0, line_c);
                }
            }
            if self.s.visual.lines == 2 {
                let mut gx = x + g.mx;
                while gx < x + g.page_w - 2.0 {
                    draw_rectangle(gx.floor(), y.max(0.0), 1.0, (h - (y.max(0.0) - y)).min(g.th + 2.0 - y.max(0.0)).max(0.0), line_c);
                    gx += g.char_w * 2.0;
                }
            }
        }
        let (ink, red) = self.ink();
        let mut buf = [0u8; 4];
        for (i, (gl, &(line, col))) in glyphs.iter().zip(&l.pos).enumerate() {
            if gl.c == '\n' || gl.c == ' ' {
                continue;
            }
            let base_x = x + g.mx + col as f32 * g.char_w;
            let base_y = y + g.mtop + line as f32 * g.line_h + g.ascent;
            if height.is_none() && (base_y < -g.line_h || base_y > g.th + g.line_h) {
                continue;
            }
            let mut c = if gl.red { red } else { ink };
            let (mut dx, mut dy, mut scale) = (0.0, 0.0, 1.0);
            if self.s.anim_ink {
                c.a = gl.fx.alpha;
                dx = gl.fx.dx * (0.4 + k);
                dy = gl.fx.dy * (0.4 + k);
            }
            let age = (now - gl.fx.born) as f32;
            if self.s.anim_stamp && cursor.is_some() && age < 0.16 && k > 0.0 {
                let t = 1.0 - age / 0.16;
                scale = 1.0 + t * t * 0.9 * k;
                dy -= t * 3.0 * k;
                c.a *= 1.0 - t * 0.3;
            }
            if self.s.focus_line && cursor.is_some() && line != l.cursor.0 {
                c.a *= 0.28;
            }
            let px = base_x + dx - g.char_w * (scale - 1.0) / 2.0;
            let py = base_y + dy + g.ascent * (scale - 1.0) * 0.3;
            let (px, py) = if self.s.anim_ink { (px, py) } else { (px.round(), py.round()) };
            draw_text_ex(gl.c.encode_utf8(&mut buf), px, py, TextParams { font: Some(&fe.font), font_size: g.font_px, font_scale: scale, color: c, ..Default::default() });
            if gl.struck {
                let sy = (base_y - g.ascent * 0.35).round();
                draw_rectangle(base_x - 1.0, sy, g.char_w + 2.0, (g.font_px as f32 / 12.0).ceil(), c);
            }
            if marks.and_then(|m| m.get(i)).copied().unwrap_or(false) {
                // wavy red underline, thicker with bigger letters
                let th = (g.font_px as f32 / 14.0).ceil();
                let uy = (base_y + th * 1.5).round();
                let half = (g.char_w / 2.0).ceil();
                let wave = Color::new(0.85, 0.15, 0.15, 0.85);
                draw_rectangle(base_x.round(), uy, half, th, wave);
                draw_rectangle(base_x.round() + half, uy + th, g.char_w - half, th, wave);
            }
        }
    }

    /// The typewriter guide at the typing point: modern capsule or classic machine.
    fn draw_visor(&self) {
        let g = self.geo;
        let (x, y) = self.cursor_px();
        let (x, y) = (x.round(), y.round());
        let cx = (x + g.char_w / 2.0).round();
        let base = y + g.ascent;
        let fp = g.font_px as f32;
        let kick = self.shake.min(2.0) * 0.6;
        let ink = self.ink().0;
        // T guide: points at the next letter
        let t_guide = |top: f32, bottom: f32, c: Color| {
            let w = (g.char_w * 1.1).round().max(3.0);
            let th = (fp * 0.11).ceil().max(1.0);
            draw_rectangle((cx - w / 2.0).round(), top, w, th, c);
            draw_rectangle((cx - th / 2.0).round(), top, th, (bottom - top).max(th), c);
        };
        match self.s.visor {
            0 => {
                let r = (fp * 0.26).round().max(2.0);
                let rod_y = (base + fp * 0.85 + kick).round();
                // warm light from the capsule onto the paper
                // the capsule lights the paper: everything else falls into soft shadow
                let a = 0.30 - self.shake.min(1.5) * 0.04;
                let rad = g.tw.max(g.th) * 0.42;
                let (sx, sy) = (cx - rad, rod_y - rad * 0.9);
                let tint = Color::new(1.0, 1.0, 1.0, a);
                draw_texture_ex(&self.spot, sx, sy, tint, DrawTextureParams { dest_size: Some(vec2(rad * 2.0, rad * 2.0)), ..Default::default() });
                let edge = Color::new(0.16, 0.11, 0.07, a);
                draw_rectangle(0.0, 0.0, g.tw, sy.max(0.0), edge);
                draw_rectangle(0.0, sy + rad * 2.0, g.tw, g.th, edge);
                draw_rectangle(0.0, sy, sx.max(0.0), rad * 2.0, edge);
                draw_rectangle(sx + rad * 2.0, sy, g.tw, rad * 2.0, edge);
                // rod across the window
                for i in 0..4 {
                    draw_rectangle(0.0, rod_y + r + i as f32 * r * 0.35, g.tw, r * 0.35, Color::new(0.0, 0.0, 0.0, 0.16 - i as f32 * 0.04));
                }
                draw_rectangle(0.0, rod_y - r, g.tw, r * 2.0, Color::from_rgba(64, 66, 72, 255));
                draw_rectangle(0.0, rod_y - r, g.tw, (r * 0.5).ceil(), Color::from_rgba(122, 124, 132, 255));
                draw_rectangle(0.0, rod_y + r * 0.6, g.tw, (r * 0.4).ceil(), Color::from_rgba(40, 41, 46, 255));
                // capsule
                let (cw, ch) = ((fp * 4.2).round(), (r * 3.6).round());
                let (x0, y0) = (cx - cw / 2.0, rod_y - ch / 2.0);
                let body = Color::from_rgba(238, 236, 238, 255);
                draw_rectangle(x0 + ch / 2.0, y0 + ch * 0.12, cw - ch, ch, Color::new(0.0, 0.0, 0.0, 0.2));
                draw_circle(x0 + ch / 2.0, rod_y, ch / 2.0, body);
                draw_circle(x0 + cw - ch / 2.0, rod_y, ch / 2.0, body);
                draw_rectangle(x0 + ch / 2.0, y0, cw - ch, ch, body);
                draw_rectangle(x0 + ch / 2.0, y0 + ch * 0.72, cw - ch, ch * 0.28, Color::from_rgba(214, 210, 216, 255));
                let d = (r * 0.45).max(1.0);
                let lit = if get_time() - self.last_key < 0.15 { Color::from_rgba(120, 210, 140, 255) } else { Color::from_rgba(70, 72, 78, 255) };
                draw_circle(cx - d * 0.4, rod_y, d, Color::from_rgba(70, 72, 78, 255));
                draw_circle(cx + d * 2.4, rod_y, d, lit);
                t_guide((base + fp * 0.12).round(), y0, Color::from_rgba(46, 46, 52, 255));
            }
            1 => {
                // ruler (moves with the page), card holder, ribbon and body
                let (px, _) = self.page_origin();
                let rh = (fp * 0.7).round();
                let ry = (y - rh - fp * 0.12).round();
                draw_rectangle(0.0, ry, g.tw, rh, Color::from_rgba(176, 178, 182, 255));
                draw_rectangle(0.0, ry, g.tw, (rh * 0.25).ceil(), Color::from_rgba(226, 228, 232, 255));
                draw_rectangle(0.0, ry + rh - 2.0, g.tw, 2.0, Color::from_rgba(96, 98, 104, 255));
                let first = ((-px - g.mx) / g.char_w).floor().max(0.0) as i32;
                let last = ((g.tw - px - g.mx) / g.char_w).ceil() as i32;
                for col in first..=last.min(g.cols as i32 + 4) {
                    let tx = (px + g.mx + col as f32 * g.char_w + g.char_w / 2.0).round();
                    let tall = col % 5 == 0;
                    draw_rectangle(tx, ry + rh * if tall { 0.25 } else { 0.5 }, 1.0, rh * if tall { 0.6 } else { 0.35 }, Color::from_rgba(70, 60, 60, 255));
                    if col % 10 == 0 && col > 0 {
                        let n = (col / 10).to_string();
                        draw_text_ex(&n, tx + 2.0, ry + rh * 0.8, TextParams { font: Some(&self.ui_font), font_size: (rh * 1.1) as u16, color: Color::from_rgba(120, 40, 40, 255), ..Default::default() });
                    }
                }
                let body_y = (base + fp * 0.55 + kick).round();
                let metal = Color::from_rgba(200, 202, 206, 255);
                let dark_metal = Color::from_rgba(110, 112, 118, 255);
                // body
                draw_rectangle(0.0, body_y, g.tw, g.th - body_y, Color::from_rgba(30, 29, 32, 255));
                draw_rectangle(0.0, body_y, g.tw, 2.0, Color::from_rgba(80, 80, 86, 255));
                // ribbon: black over red
                let rb = (fp * 0.55).round();
                draw_rectangle(0.0, body_y + rb * 0.4, g.tw, rb, Color::from_rgba(20, 20, 22, 255));
                draw_rectangle(0.0, body_y + rb * 1.4, g.tw, rb, Color::from_rgba(140, 22, 30, 255));
                draw_rectangle(0.0, body_y + rb * 1.4, g.tw, 1.0, Color::from_rgba(190, 60, 60, 255));
                // type guide fork
                let fw = (g.char_w * 1.6).round();
                draw_rectangle(cx - fw, body_y - 2.0, fw * 2.0, fp * 0.5, metal);
                draw_rectangle(cx - fw * 0.25, body_y - 2.0, fw * 0.5, fp * 0.4, Color::from_rgba(30, 29, 32, 255));
                let stem = fp * 2.6;
                draw_rectangle(cx - fw * 0.6, body_y + fp * 0.4, fw * 1.2, stem, metal);
                draw_rectangle(cx - fw * 0.12, body_y + fp * 0.6, fw * 0.24, fp * 1.4, Color::from_rgba(30, 29, 32, 255));
                draw_rectangle(cx - fw * 0.6, body_y + fp * 0.4, (fw * 0.15).ceil(), stem, Color::new(1.0, 1.0, 1.0, 0.5));
                // base plate with screws
                let (pw, py) = (fw * 7.0, body_y + fp * 0.4 + stem);
                draw_triangle(vec2(cx - pw * 0.35, py), vec2(cx + pw * 0.35, py), vec2(cx + pw * 0.5, py + fp * 0.9), metal);
                draw_triangle(vec2(cx - pw * 0.35, py), vec2(cx - pw * 0.5, py + fp * 0.9), vec2(cx + pw * 0.5, py + fp * 0.9), metal);
                draw_rectangle(cx - pw * 0.5, py + fp * 0.9, pw, fp * 0.5, dark_metal);
                for s in [-0.28f32, 0.28] {
                    draw_circle(cx + s * pw, py + fp * 0.5, fp * 0.22, dark_metal);
                    draw_line(cx + s * pw - fp * 0.15, py + fp * 0.5, cx + s * pw + fp * 0.15, py + fp * 0.5, 2.0, Color::from_rgba(40, 40, 44, 255));
                }
                // card holder wire
                let ww = g.char_w * 4.5;
                let wt = (fp * 0.14).max(2.0);
                let top = y - fp * 0.15;
                draw_line(cx - ww, body_y + fp * 0.3, cx - ww * 0.55, top, wt, metal);
                draw_line(cx + ww, body_y + fp * 0.3, cx + ww * 0.55, top, wt, metal);
                draw_line(cx - ww * 0.55, top, cx + ww * 0.55, top, wt, metal);
                for s in [-1.0f32, 1.0] {
                    draw_rectangle(cx + s * ww - fp * 0.35, body_y + fp * 0.1, fp * 0.7, fp * 0.9, dark_metal);
                    draw_rectangle(cx + s * ww - fp * 0.35, body_y + fp * 0.1, fp * 0.7, (fp * 0.15).ceil(), metal);
                }
            }
            _ => {
                let mut c = ink;
                c.a = 0.5;
                t_guide((base + fp * 0.15).round(), (base + fp * 0.6).round(), c);
            }
        }
    }

    fn draw_background(&self) {
        let g = self.geo;
        let t = get_time() as f32;
        let p = &PALETTES[self.s.visual.palette.min(PALETTES.len() - 1)];
        let night = if self.s.day_night { scene::night_factor() } else { 0.0 };
        match self.s.visual.bg_kind {
            1 => match &self.bg_img {
                Some(img) => img.draw(g.tw, g.th, t),
                None => scene::solid(g.tw, g.th, p),
            },
            2 => scene::desk(g.tw, g.th, t, p, if self.s.day_night { night } else { 0.35 }),
            3 => scene::night_sky(g.tw, g.th, t, p, self.s.day_night, night),
            _ => scene::solid(g.tw, g.th, p),
        }
    }

    fn draw(&mut self) {
        let g = self.geo;
        let now = get_time();
        if self.rt.as_ref().map(|r| (r.texture.width(), r.texture.height())) != Some((g.tw, g.th)) {
            self.rt = Some(new_rt(g.tw, g.th, FilterMode::Nearest));
            self.blur_rt = Some(new_rt((g.tw / 6.0).ceil(), (g.th / 6.0).ceil(), FilterMode::Linear));
        }
        let rt = self.rt.clone().unwrap();
        // background (optionally blurred through a tiny target)
        if self.s.visual.bg_blur {
            let b = self.blur_rt.clone().unwrap();
            set_camera(&rt_camera(&b, g.tw, g.th));
            self.draw_background();
            set_camera(&rt_camera(&rt, g.tw, g.th));
            draw_texture_ex(&b.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(g.tw, g.th)), flip_y: true, ..Default::default() });
        } else {
            set_camera(&rt_camera(&rt, g.tw, g.th));
            self.draw_background();
        }
        if self.s.visual.bg_dim > 0.0 {
            draw_rectangle(0.0, 0.0, g.tw, g.th, Color::new(0.0, 0.0, 0.0, self.s.visual.bg_dim));
        }
        let tex = self.paper_tex();
        // old page leaving after the page filled
        if let Some((old, oy, t0)) = &self.swap {
            let k = ease_in(((now - t0) as f32 / 0.7).min(1.0));
            let (x, _) = self.page_origin();
            let lay = layout(old, old.len(), g.cols, g.wrap);
            self.draw_page(old, &lay, None, x, oy - k * (g.th + g.page_h.min(g.th * 3.0)), None, &tex, None);
        }
        match &self.mode {
            // the machine stays while the page leaves and while saving
            Mode::Tearing(fx) => {
                self.draw_tear(fx);
                self.draw_visor();
            }
            Mode::Save(_) => self.draw_visor(),
            Mode::Browse(b) => self.draw_browse(b),
            _ => {
                let (mut x, mut y) = self.page_origin();
                if self.shake > 0.0 {
                    x += gen_range(-self.shake, self.shake);
                    y += gen_range(-self.shake, self.shake) * 0.5;
                }
                let marks = if self.s.spell { Some(self.marks.as_slice()) } else { None };
                let lay = self.live_layout();
                self.draw_page(&self.doc.page, &lay, Some(self.doc.cursor), x.round(), y.round(), marks, &tex, None);
                self.draw_visor();
            }
        }
        for p in &self.particles {
            let mut c = p.color;
            c.a *= 1.0 - p.life / p.max;
            draw_rectangle(p.pos.x.floor(), p.pos.y.floor(), p.size, p.size, c);
        }
        if !self.s.focus_hide || !matches!(self.mode, Mode::Write) {
            self.draw_hud();
        }
        match &self.mode {
            Mode::Menu(m) => self.draw_menu(m),
            Mode::Save(sv) => self.draw_save(sv),
            _ => {}
        }
        if let Some((msg, t0)) = &self.toast {
            if now - t0 < 3.5 {
                self.ui_text_box(msg, g.th - g.ui_px as f32 * 2.0);
            }
        }
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(&rt.texture, 0.0, 0.0, WHITE, DrawTextureParams {
            dest_size: Some(vec2(g.tw * g.scale, g.th * g.scale)),
            flip_y: true,
            ..Default::default()
        });
    }

    fn draw_tear(&self, fx: &TearFx) {
        let g = self.geo;
        let dur = [0.55, 0.9, 0.8][fx.kind];
        let k = ((get_time() - fx.t0) as f32 / dur).min(1.0);
        let tex = &fx.layer.texture;
        let (mut cx, mut cy, mut sc) = (g.tw / 2.0, g.th / 2.0, 1.0f32);
        let rot;
        let i = self.s.anim_intensity.max(0.2);
        match fx.kind {
            0 => {
                cy -= ease_in(k) * g.th * 1.4;
                rot = (k * 30.0).sin() * 0.03 * (1.0 - k) * i;
            }
            1 => {
                if k < 0.55 {
                    let q = k / 0.55;
                    sc = 1.0 - q * 0.9;
                    rot = q * 5.0 * i;
                } else {
                    // a paper ball falls
                    let q = (k - 0.55) / 0.45;
                    let (x, y) = (cx, cy + q * q * g.th);
                    let r = (g.page_w.min(g.th) * 0.08).max(6.0);
                    let pc = rgb(self.paper_color());
                    draw_circle(x, y, r, pc);
                    for j in 0..6 {
                        let a = j as f32 + q * 8.0;
                        draw_line(x + a.cos() * r * 0.2, y + a.sin() * r * 0.2, x + a.cos() * r * 0.9, y + a.sin() * r * 0.9, 1.0, Color::new(0.0, 0.0, 0.0, 0.25));
                    }
                    return;
                }
            }
            _ => {
                cx += ease_in(k) * g.tw * 1.2;
                cy -= (k * std::f32::consts::PI).sin() * g.th * 0.3;
                sc = 1.0 - k * 0.4;
                rot = k * 1.4 * i;
            }
        }
        let (w, h) = (g.tw * sc, g.th * sc);
        draw_texture_ex(tex, cx - w / 2.0, cy - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: rot, flip_y: true, ..Default::default() });
    }

    fn draw_hud(&self) {
        let g = self.geo;
        let p = &PALETTES[self.s.visual.palette.min(PALETTES.len() - 1)];
        let (bg, fg) = self.ui_colors(p);
        if matches!(self.mode, Mode::Write) {
            let [b0, b1] = self.button_rects();
            for r in [b0, b1] {
                draw_rectangle(r.x, r.y, r.w, r.h, bg);
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, fg);
            }
            // moon / sun
            let (cx, cy, rr) = (b0.x + b0.w / 2.0, b0.y + b0.h / 2.0, b0.w * 0.3);
            draw_circle(cx, cy, rr, fg);
            if !self.s.visual.dark {
                draw_circle(cx + rr * 0.5, cy - rr * 0.4, rr * 0.85, bg);
            }
            // gear
            let (gx, gy) = (b1.x + b1.w / 2.0, b1.y + b1.h / 2.0);
            for a in 0..8 {
                let ang = a as f32 * std::f32::consts::FRAC_PI_4;
                draw_circle(gx + ang.cos() * b1.w * 0.3, gy + ang.sin() * b1.w * 0.3, (b1.w * 0.09).max(1.0), fg);
            }
            draw_circle(gx, gy, b1.w * 0.25, fg);
            draw_circle(gx, gy, b1.w * 0.1, bg);
        }
        let mut parts = vec![];
        if self.s.show_words {
            parts.push(format!("{} {}", self.words(), self.t("words_n")));
        }
        if self.s.show_time {
            let m = self.writing_time as u64 / 60;
            parts.push(format!("{}:{:02}", m / 60, m % 60));
        }
        if !parts.is_empty() {
            let s = parts.join("  ·  ");
            let px = g.ui_px;
            let w = measure_text(&s, Some(&self.ui_font), px, 1.0).width;
            draw_rectangle(4.0, g.th - px as f32 - 8.0, w + 8.0, px as f32 + 4.0, Color::new(bg.r, bg.g, bg.b, 0.85));
            draw_text_ex(&s, 8.0, g.th - 9.0, TextParams { font: Some(&self.ui_font), font_size: px, color: fg, ..Default::default() });
        }
    }

    pub fn ui_colors(&self, p: &Palette) -> (Color, Color) {
        if self.s.visual.dark {
            (Color::from_rgba(26, 24, 30, 255), Color::from_rgba(230, 226, 220, 255))
        } else {
            (rgb(p.ui_bg), rgb(p.ui_fg))
        }
    }

    pub fn ui_text_box(&self, msg: &str, y: f32) {
        let g = self.geo;
        let p = &PALETTES[self.s.visual.palette.min(PALETTES.len() - 1)];
        let (bg, fg) = self.ui_colors(p);
        let w = measure_text(msg, Some(&self.ui_font), g.ui_px, 1.0).width;
        let x = ((g.tw - w) / 2.0).round();
        draw_rectangle(x - 6.0, y - 2.0, w + 12.0, g.ui_px as f32 + 6.0, bg);
        draw_rectangle_lines(x - 6.0, y - 2.0, w + 12.0, g.ui_px as f32 + 6.0, 2.0, rgb(p.accent));
        draw_text_ex(msg, x, y + g.ui_px as f32 * 0.8, TextParams { font: Some(&self.ui_font), font_size: g.ui_px, color: fg, ..Default::default() });
    }

    /// Full height of one page; endless paper grows with its text.
    fn page_height(&self, p: &[Glyph]) -> f32 {
        let g = self.geo;
        if g.page_h.is_finite() {
            g.page_h
        } else {
            layout(p, p.len(), g.cols, g.wrap).lines as f32 * g.line_h + 2.0 * g.mtop
        }
    }

    /// One page drawn into its own render target (camera left on it).
    fn render_page_rt(&self, p: &[Glyph], h: f32, filter: FilterMode, tex: &Texture2D) -> RenderTarget {
        let w = self.geo.page_w;
        let rt = new_rt(w, h, filter);
        set_camera(&rt_camera(&rt, w, h));
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        let lay = layout(p, p.len(), self.geo.cols, self.geo.wrap);
        self.draw_page(p, &lay, None, 0.0, 0.0, None, tex, Some(h));
        rt
    }

    /// Open filled page i for reading; rendered once, again only if the look changes.
    fn show_page(&mut self, i: usize) {
        self.dead = None;
        let g = self.geo;
        let key = (g.page_w as u32, g.font_px, self.s.visual.dark);
        if matches!(&self.mode, Mode::Browse(b) if b.i == i && b.key == key) {
            return;
        }
        let tex = self.paper_tex();
        let page = &self.doc.done[i];
        let h = self.page_height(page);
        let rt = self.render_page_rt(page, h, FilterMode::Linear, &tex);
        set_default_camera();
        let label = self.t("browse").replace("{n}", &(i + 1).to_string()).replace("{t}", &(self.doc.done.len() + 1).to_string());
        self.mode = Mode::Browse(Browse { i, key, rt, h, label });
    }

    /// PageUp / PageDown move between pages, any other key returns to writing.
    fn update_browse(&mut self) {
        let Mode::Browse(b) = &self.mode else { return };
        let i = b.i;
        let next = if is_key_pressed(KeyCode::PageUp) {
            Some(i.saturating_sub(1))
        } else if is_key_pressed(KeyCode::PageDown) {
            (i + 1 < self.doc.done.len()).then_some(i + 1)
        } else if get_last_key_pressed().is_some() || is_mouse_button_pressed(MouseButton::Left) {
            None
        } else {
            Some(i)
        };
        while get_char_pressed().is_some() {}
        match next {
            Some(i) => self.show_page(i),
            None => self.mode = Mode::Write,
        }
    }

    fn draw_browse(&self, b: &Browse) {
        let g = self.geo;
        let label_h = g.ui_px as f32 * 2.5;
        let k = ((g.th - label_h - 16.0) / b.h).min((g.tw - 16.0) / g.page_w).min(1.0);
        let (w, hh) = (g.page_w * k, b.h * k);
        let (x, y) = (((g.tw - w) / 2.0).round(), 10.0);
        draw_rectangle(x + 3.0, y + 5.0, w, hh, Color::new(0.0, 0.0, 0.0, 0.25));
        draw_texture_ex(&b.rt.texture, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, hh)), flip_y: true, ..Default::default() });
        self.ui_text_box(&b.label, g.th - label_h + 6.0);
    }

    /// Render each page to an image for PNG export.
    pub fn render_pages_png(&mut self) -> Vec<(u32, u32, Vec<u8>)> {
        let tex = self.paper_tex();
        let pages: Vec<Vec<Glyph>> = self.doc.all_pages().iter().map(|p| p.to_vec()).collect();
        let mut out = vec![];
        for p in pages.iter().filter(|p| !p.is_empty()) {
            let rt = self.render_page_rt(p, self.page_height(p), FilterMode::Nearest, &tex);
            unsafe { get_internal_gl().flush() };
            let img = rt.texture.get_texture_data();
            out.push((img.width as u32, img.height as u32, img.bytes));
        }
        set_default_camera();
        out
    }
}

#[macroquad::main(conf)]
async fn main() {
    let mut app = App::new().await;
    prevent_quit();
    loop {
        app.update();
        app.draw();
        if is_quit_requested() {
            app.autosave_dirty = true;
            app.autosave(true);
            config::save(&app.s);
            break;
        }
        next_frame().await;
    }
}
