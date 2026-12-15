//! Pixel menus: options and the save dialog.
use crate::config::{self, data_dir, documents_dir, Action, Bind, Lang, Theme, ACTIONS, BINDABLE};
use crate::style::*;
use crate::{export, open_folder, scan_fonts, App, Mode};
use macroquad::prelude::*;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
pub enum Item {
    Palette, Font, FontSize, Pixel, Visor, Ink, InkR, InkG, InkB, Dark, FontsOpen,
    PaperColor, Texture, Lines, Margins, PaperSize,
    Intensity, Stamp, Carriage, InkFx, Particles, TearAnim,
    SoundSet, VolKeys, VolTear,
    BgKind, BgImage, BgOpen, DayNight, Blur, Dim,
    Eol, Backspace, Spell, FocusLine, FocusHide, Words, Time,
    Key(Action), ResetKeys,
    ThemeNew, Theme(usize),
    Lang, Fullscreen, Restore, BinOpen,
}

const TABS: [&str; 9] = ["t_look", "t_paper", "t_anim", "t_sound", "t_bg", "t_write", "t_keys", "t_themes", "t_general"];

#[derive(Default)]
pub struct MenuState {
    pub tab: usize,
    pub sel: usize,
    pub scroll: usize,
    pub wait_bind: Option<Action>,
    pub theme_name: Option<String>,
}

pub struct SaveState {
    pub dir: PathBuf,
    pub entries: Vec<String>,
    pub sel: usize,
    pub scroll: usize,
    pub name: String,
    pub fmt: usize,
    /// 0 name, 1 format, 2 folders, 3 save, 4 bin
    pub focus: usize,
    pub error: Option<String>,
}

fn list_dirs(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|r| {
            r.filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| !n.starts_with('.'))
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|n| n.to_lowercase());
    v.insert(0, "..".into());
    v
}

impl SaveState {
    pub fn new(fmt: usize) -> Self {
        let dir = documents_dir();
        Self { entries: list_dirs(&dir), dir, sel: 0, scroll: 0, name: String::new(), fmt: fmt.min(3), focus: 0, error: None }
    }
    fn open(&mut self, i: usize) {
        let target = if self.entries[i] == ".." { self.dir.parent().map(|p| p.to_path_buf()) } else { Some(self.dir.join(&self.entries[i])) };
        if let Some(t) = target {
            self.dir = t;
            self.entries = list_dirs(&self.dir);
            self.sel = 0;
            self.scroll = 0;
        }
    }
}

fn cyc(v: usize, n: usize, d: i32) -> usize {
    let d = if d == 0 { 1 } else { d };
    (v as i32 + d).rem_euclid(n as i32) as usize
}

fn bar(v: f32) -> String {
    let n = (v * 10.0).round() as usize;
    format!("[{}{}]", "#".repeat(n), "-".repeat(10 - n.min(10)))
}

/// Typed text for name fields: no path or reserved characters.
fn typed(buf: &mut String) {
    while let Some(c) = get_char_pressed() {
        if !c.is_control() && !"/\\:*?\"<>|".contains(c) && !('\u{300}'..='\u{308}').contains(&c) && buf.chars().count() < 60 {
            buf.push(c);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        buf.pop();
    }
}

impl App {
    fn items(&self, tab: usize) -> Vec<Item> {
        use Item::*;
        match tab {
            0 => vec![Palette, Font, FontSize, Pixel, Visor, Ink, InkR, InkG, InkB, Dark, FontsOpen],
            1 => vec![PaperColor, Texture, Lines, Margins, PaperSize],
            2 => vec![Intensity, Stamp, Carriage, InkFx, Particles, TearAnim],
            3 => vec![SoundSet, VolKeys, VolTear],
            4 => vec![BgKind, BgImage, BgOpen, DayNight, Blur, Dim],
            5 => vec![Eol, Backspace, Spell, FocusLine, FocusHide, Words, Time],
            6 => ACTIONS.iter().map(|a| Key(*a)).chain([ResetKeys]).collect(),
            7 => [ThemeNew].into_iter().chain((0..self.s.themes.len()).map(Theme)).collect(),
            _ => vec![Lang, Fullscreen, Restore, BinOpen],
        }
    }

    fn label(&self, it: Item) -> String {
        use Item::*;
        let k = match it {
            Palette => "palette", Font => "font", FontSize => "font_size", Pixel => "pixel", Visor => "visor", Ink => "ink",
            InkR => "ink_r", InkG => "ink_g", InkB => "ink_b", Dark => "dark", FontsOpen => "fonts_open",
            PaperColor => "paper_color", Texture => "texture", Lines => "lines", Margins => "margins", PaperSize => "paper_size",
            Intensity => "intensity", Stamp => "stamp", Carriage => "carriage", InkFx => "inkfx", Particles => "particles", TearAnim => "tear_anim",
            SoundSet => "sound_set", VolKeys => "vol_keys", VolTear => "vol_tear",
            BgKind => "bg_kind", BgImage => "bg_image", BgOpen => "bg_open", DayNight => "day_night", Blur => "blur", Dim => "dim",
            Eol => "eol", Backspace => "backspace", Spell => "spell", FocusLine => "focus_line", FocusHide => "focus_hide", Words => "words", Time => "time",
            Key(a) => match a {
                Action::Tear => "a_tear", Action::Dark => "a_dark", Action::Menu => "a_menu",
                Action::Fullscreen => "a_full", Action::Focus => "a_focus", Action::Ribbon => "a_ribbon",
            },
            ResetKeys => "reset_keys", ThemeNew => "theme_new",
            Theme(i) => return self.s.themes.get(i).map(|t| t.name.clone()).unwrap_or_default(),
            Lang => "lang", Fullscreen => "fullscreen", Restore => "restore", BinOpen => "bin_open",
        };
        self.t(k).to_string()
    }

    fn value(&self, it: Item) -> String {
        use Item::*;
        let l = self.s.lang;
        let v = &self.s.visual;
        let yn = |b: bool| self.t(if b { "on" } else { "off" }).to_string();
        match it {
            Palette => { let p = &PALETTES[v.palette.min(PALETTES.len() - 1)]; pick(l, p.es, p.en).into() }
            Font => self.font().name.clone(),
            FontSize => pick(l, SIZES[v.font_size].0, SIZES[v.font_size].1).into(),
            Pixel => { let s = SCALES[(v.pixel_scale as usize).clamp(1, 4) - 1]; pick(l, s.0, s.1).into() }
            Ink => INKS.iter().find(|i| i.2 == v.ink).map(|i| pick(l, i.0, i.1).to_string()).unwrap_or_else(|| format!("#{:02x}{:02x}{:02x}", v.ink[0], v.ink[1], v.ink[2])),
            Visor => pick(l, VISORS[self.s.visor].0, VISORS[self.s.visor].1).into(),
            InkR => v.ink[0].to_string(),
            InkG => v.ink[1].to_string(),
            InkB => v.ink[2].to_string(),
            Dark => yn(v.dark),
            PaperColor => { let p = PAPERS[v.paper_color.min(PAPERS.len() - 1)]; pick(l, p.0, p.1).into() }
            Texture => pick(l, TEXTURES[v.texture].0, TEXTURES[v.texture].1).into(),
            Lines => pick(l, LINES[v.lines].0, LINES[v.lines].1).into(),
            Margins => pick(l, MARGINS[v.margins].0, MARGINS[v.margins].1).into(),
            PaperSize => pick(l, PAPER_SIZES[self.s.paper_size].0, PAPER_SIZES[self.s.paper_size].1).into(),
            Intensity => bar(self.s.anim_intensity),
            Stamp => yn(self.s.anim_stamp),
            Carriage => yn(self.s.anim_carriage),
            InkFx => yn(self.s.anim_ink),
            Particles => yn(self.s.particles),
            TearAnim => pick(l, TEARS[self.s.tear_anim].0, TEARS[self.s.tear_anim].1).into(),
            SoundSet => pick(l, SOUNDS[self.s.sound_set].0, SOUNDS[self.s.sound_set].1).into(),
            VolKeys => bar(self.s.vol_keys),
            VolTear => bar(self.s.vol_tear),
            BgKind => pick(l, BG_KINDS[v.bg_kind].0, BG_KINDS[v.bg_kind].1).into(),
            BgImage => if v.bg_image.is_empty() { self.t("none").into() } else { v.bg_image.clone() },
            DayNight => yn(self.s.day_night),
            Blur => yn(v.bg_blur),
            Dim => bar(v.bg_dim / 0.8),
            Eol => self.t(if self.s.eol_bell { "eol_bell" } else { "eol_auto" }).into(),
            Backspace => self.t(if self.s.backspace_strike { "bs_strike" } else { "bs_del" }).into(),
            Spell => yn(self.s.spell),
            FocusLine => yn(self.s.focus_line),
            FocusHide => yn(self.s.focus_hide),
            Words => yn(self.s.show_words),
            Time => yn(self.s.show_time),
            Key(a) => self.s.bind(a).label(),
            Lang => if l == config::Lang::Es { "Español".into() } else { "English".into() },
            Fullscreen => yn(self.fullscreen),
            _ => String::new(),
        }
    }

    /// d: -1 / +1 for arrows, 0 for Enter or click.
    fn change(&mut self, it: Item, d: i32) {
        use Item::*;
        let step = |v: f32, max: f32| ((v + if d < 0 { -0.1 } else { 0.1 } * max).clamp(0.0, max) * 100.0).round() / 100.0;
        let v = &mut self.s.visual;
        match it {
            Palette => v.palette = cyc(v.palette, PALETTES.len(), d),
            Font => {
                self.fonts = scan_fonts();
                let i = self.fonts.iter().position(|f| f.name == self.s.visual.font).unwrap_or(0);
                self.s.visual.font = self.fonts[cyc(i, self.fonts.len(), d)].name.clone();
            }
            FontSize => v.font_size = cyc(v.font_size, 3, d),
            Pixel => v.pixel_scale = cyc(v.pixel_scale as usize - 1, 4, d) as u32 + 1,
            Ink => {
                let i = INKS.iter().position(|x| x.2 == v.ink).unwrap_or(0);
                v.ink = INKS[cyc(i, INKS.len(), d)].2;
            }
            InkR | InkG | InkB => {
                let c = match it { InkR => 0, InkG => 1, _ => 2 };
                v.ink[c] = (v.ink[c] as i32 + if d < 0 { -16 } else { 16 }).clamp(0, 255) as u8;
            }
            Dark => v.dark = !v.dark,
            Visor => self.s.visor = cyc(self.s.visor, VISORS.len(), d),
            FontsOpen => open_folder(&data_dir().join("fuentes")),
            PaperColor => v.paper_color = cyc(v.paper_color, PAPERS.len(), d),
            Texture => v.texture = cyc(v.texture, TEXTURES.len(), d),
            Lines => v.lines = cyc(v.lines, LINES.len(), d),
            Margins => v.margins = cyc(v.margins, MARGINS.len(), d),
            PaperSize => self.s.paper_size = cyc(self.s.paper_size, PAPER_SIZES.len(), d),
            Intensity => self.s.anim_intensity = step(self.s.anim_intensity, 1.0),
            Stamp => self.s.anim_stamp = !self.s.anim_stamp,
            Carriage => self.s.anim_carriage = !self.s.anim_carriage,
            InkFx => self.s.anim_ink = !self.s.anim_ink,
            Particles => self.s.particles = !self.s.particles,
            TearAnim => self.s.tear_anim = cyc(self.s.tear_anim, TEARS.len(), d),
            SoundSet => {
                self.s.sound_set = cyc(self.s.sound_set, SOUNDS.len(), d);
                self.sounds.key(self.s.sound_set, self.s.vol_keys, false);
            }
            VolKeys => {
                self.s.vol_keys = step(self.s.vol_keys, 1.0);
                self.sounds.key(self.s.sound_set, self.s.vol_keys, false);
            }
            VolTear => {
                self.s.vol_tear = step(self.s.vol_tear, 1.0);
                self.sounds.tear(0, self.s.vol_tear);
            }
            BgKind => v.bg_kind = cyc(v.bg_kind, BG_KINDS.len(), d),
            BgImage => {
                let list = crate::scene::list_images(&data_dir().join("fondos"));
                if !list.is_empty() {
                    let i = list.iter().position(|n| *n == v.bg_image).map(|i| cyc(i, list.len(), d)).unwrap_or(0);
                    v.bg_image = list[i].clone();
                    v.bg_kind = 1;
                    self.load_bg();
                } else {
                    open_folder(&data_dir().join("fondos"));
                }
            }
            BgOpen => open_folder(&data_dir().join("fondos")),
            DayNight => self.s.day_night = !self.s.day_night,
            Blur => v.bg_blur = !v.bg_blur,
            Dim => v.bg_dim = step(v.bg_dim, 0.8),
            Eol => self.s.eol_bell = !self.s.eol_bell,
            Backspace => self.s.backspace_strike = !self.s.backspace_strike,
            Spell => self.s.spell = !self.s.spell,
            FocusLine => self.s.focus_line = !self.s.focus_line,
            FocusHide => self.s.focus_hide = !self.s.focus_hide,
            Words => self.s.show_words = !self.s.show_words,
            Time => self.s.show_time = !self.s.show_time,
            Key(a) => {
                if let Mode::Menu(m) = &mut self.mode {
                    m.wait_bind = Some(a);
                }
            }
            ResetKeys => self.s.binds = config::default_binds(),
            ThemeNew => {
                if let Mode::Menu(m) = &mut self.mode {
                    m.theme_name = Some(String::new());
                }
            }
            Theme(i) => {
                if let Some(t) = self.s.themes.get(i) {
                    self.s.visual = t.visual.clone();
                    self.load_bg();
                }
            }
            Lang => self.s.lang = if self.s.lang == config::Lang::Es { config::Lang::En } else { config::Lang::Es },
            Fullscreen => {
                self.fullscreen = !self.fullscreen;
                set_fullscreen(self.fullscreen);
            }
            Restore => self.restore_trash(),
            BinOpen => open_folder(&data_dir().join("papelera")),
        }
    }

    fn restore_trash(&mut self) {
        let dir = data_dir().join("papelera");
        let newest = std::fs::read_dir(&dir)
            .ok()
            .and_then(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).max());
        let Some(path) = newest else {
            self.toast(self.t("no_trash"));
            return;
        };
        if let Some(d) = crate::doc::Doc::load_from(&path) {
            if !self.doc.is_empty() && !self.trash_current() {
                self.toast(self.t("err"));
                return;
            }
            self.doc = d;
            let _ = std::fs::remove_file(&path);
            let _ = std::fs::remove_file(path.with_extension("md"));
            self.autosave_dirty = true;
            self.mode = Mode::Write;
            self.toast(self.t("restored"));
        }
    }

    /// Put the current pages in the bin (JSON to restore, .md to read).
    pub fn trash_current(&mut self) -> bool {
        let base = data_dir().join("papelera").join(config::stamp());
        self.doc.save_to(&base.with_extension("json")).is_ok()
            && std::fs::write(base.with_extension("md"), export::to_md(&self.doc)).is_ok()
    }

    pub fn update_menu(&mut self) {
        let Mode::Menu(m) = &mut self.mode else { return };
        // waiting for a new shortcut
        if let Some(a) = m.wait_bind {
            while get_char_pressed().is_some() {}
            if is_key_pressed(KeyCode::Escape) {
                m.wait_bind = None;
                return;
            }
            let (ctrl, shift, alt) = crate::mods();
            if let Some(k) = BINDABLE.iter().find(|k| is_key_pressed(**k)) {
                m.wait_bind = None;
                let new = Bind { key: format!("{k:?}"), ctrl, shift, alt };
                // a letter, number, space or Enter alone would stop typing it
                let types = matches!(k, KeyCode::Space | KeyCode::Enter) || new.key.len() == 1 || new.key.starts_with("Key");
                if types && !ctrl && !alt && !(shift && *k == KeyCode::Enter) {
                    self.toast(self.t("bind_mod"));
                    return;
                }
                // already used by another action: the two swap
                let old = self.s.bind(a);
                if let Some(&other) = ACTIONS.iter().find(|&&x| x != a && self.s.bind(x) == new) {
                    self.s.set_bind(other, old);
                    let msg = format!("{} {}", self.t("bind_swap"), self.label(Item::Key(other)));
                    self.toast(msg);
                }
                self.s.set_bind(a, new);
            }
            return;
        }
        // typing a theme name
        if let Some(name) = &mut m.theme_name {
            typed(name);
            if is_key_pressed(KeyCode::Escape) {
                m.theme_name = None;
            } else if is_key_pressed(KeyCode::Enter) && !name.trim().is_empty() {
                let name = name.trim().to_string();
                m.theme_name = None;
                self.s.themes.retain(|t| t.name != name);
                self.s.themes.push(Theme { name, visual: self.s.visual.clone() });
                config::save(&self.s);
                self.toast(self.t("theme_saved"));
            }
            return;
        }
        while get_char_pressed().is_some() {}
        let (tab, sel) = (m.tab, m.sel);
        let items = self.items(tab);
        let shift = crate::mods().1;
        let mut new_tab = tab;
        let mut new_sel = sel.min(items.len().saturating_sub(1));
        let mut act: Option<(Item, i32)> = None;
        if is_key_pressed(KeyCode::Escape) || self.bind_pressed(Action::Menu) {
            config::save(&self.s);
            self.mode = Mode::Write;
            return;
        }
        if is_key_pressed(KeyCode::Tab) {
            new_tab = cyc(tab, TABS.len(), if shift { -1 } else { 1 });
            new_sel = 0;
        }
        if is_key_pressed(KeyCode::Up) && new_sel > 0 {
            new_sel -= 1;
        }
        if is_key_pressed(KeyCode::Down) && new_sel + 1 < items.len() {
            new_sel += 1;
        }
        if let Some(&it) = items.get(new_sel) {
            if is_key_pressed(KeyCode::Left) {
                act = Some((it, -1));
            }
            if is_key_pressed(KeyCode::Right) {
                act = Some((it, 1));
            }
            if is_key_pressed(KeyCode::Enter) {
                act = Some((it, 0));
            }
            if is_key_pressed(KeyCode::Delete) {
                if let Item::Theme(i) = it {
                    self.s.themes.remove(i);
                    if i <= sel {
                        new_sel = new_sel.saturating_sub(1);
                    }
                }
            }
        }
        // mouse
        let lay = self.menu_layout();
        let mpos = Vec2::from(mouse_position()) / self.geo.scale;
        let wheel = mouse_wheel().1;
        let Mode::Menu(m) = &mut self.mode else { return };
        if wheel != 0.0 {
            m.scroll = if wheel > 0.0 { m.scroll.saturating_sub(1) } else { (m.scroll + 1).min(items.len().saturating_sub(lay.rows)) };
        }
        let left = is_mouse_button_pressed(MouseButton::Left);
        let right = is_mouse_button_pressed(MouseButton::Right);
        if left || right {
            if lay.prev.contains(mpos) {
                new_tab = cyc(tab, TABS.len(), -1);
                new_sel = 0;
            } else if lay.next.contains(mpos) {
                new_tab = cyc(tab, TABS.len(), 1);
                new_sel = 0;
            } else if mpos.x >= lay.x && mpos.x <= lay.x + lay.w && mpos.y >= lay.y0 {
                let r = ((mpos.y - lay.y0) / lay.row_h) as usize + m.scroll;
                if r < items.len() && r < m.scroll + lay.rows {
                    new_sel = r;
                    act = Some((items[r], if right { -1 } else { 1 }));
                }
            }
        }
        if new_tab != tab {
            m.scroll = 0;
        }
        m.tab = new_tab;
        m.sel = new_sel;
        if m.sel < m.scroll {
            m.scroll = m.sel;
        }
        if m.sel >= m.scroll + lay.rows {
            m.scroll = m.sel + 1 - lay.rows;
        }
        if let Some((it, d)) = act {
            self.change(it, d);
        }
    }

    fn menu_layout(&self) -> MenuLayout {
        let g = self.geo;
        let px = g.ui_px as f32;
        let w = (px * 26.0).min(g.tw - 16.0).round();
        let h = (g.th - 16.0).min(px * 22.0).round();
        let x = ((g.tw - w) / 2.0).round();
        let y = ((g.th - h) / 2.0).round();
        let row_h = (px * 1.2).round();
        let y0 = y + px * 3.4;
        let rows = (((y + h - px * 2.2) - y0) / row_h).floor().max(1.0) as usize;
        MenuLayout {
            x, y, w, h, row_h, y0, rows,
            prev: Rect::new(x + 8.0, y + px * 1.5, px, px * 1.2),
            next: Rect::new(x + w - 8.0 - px, y + px * 1.5, px, px * 1.2),
        }
    }

    fn text(&self, s: &str, x: f32, y: f32, c: Color) {
        draw_text_ex(s, x.round(), (y + self.geo.ui_px as f32 * 0.8).round(), TextParams { font: Some(&self.ui_font), font_size: self.geo.ui_px, color: c, ..Default::default() });
    }

    fn twidth(&self, s: &str) -> f32 {
        measure_text(s, Some(&self.ui_font), self.geo.ui_px, 1.0).width
    }

    fn panel(&self, x: f32, y: f32, w: f32, h: f32) -> (Color, Color, Color) {
        let p = &PALETTES[self.s.visual.palette.min(PALETTES.len() - 1)];
        let (bg, fg) = self.ui_colors(p);
        let acc = rgb(p.accent);
        draw_rectangle(x + 4.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_rectangle(x, y, w, h, bg);
        draw_rectangle_lines(x, y, w, h, 2.0, fg);
        draw_rectangle_lines(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 1.0, acc);
        (bg, fg, acc)
    }

    pub fn draw_menu(&self, m: &MenuState) {
        let lay = self.menu_layout();
        let px = self.geo.ui_px as f32;
        let (bg, fg, acc) = self.panel(lay.x, lay.y, lay.w, lay.h);
        let title = self.t("title");
        self.text(title, lay.x + (lay.w - self.twidth(title)) / 2.0, lay.y + px * 0.3, acc);
        let tab = self.t(TABS[m.tab]);
        self.text("<", lay.prev.x, lay.prev.y, fg);
        self.text(">", lay.next.x, lay.next.y, fg);
        let tab_s = format!("{}  ({}/{})", tab, m.tab + 1, TABS.len());
        self.text(&tab_s, lay.x + (lay.w - self.twidth(&tab_s)) / 2.0, lay.prev.y, fg);
        draw_rectangle(lay.x + 8.0, lay.y0 - px * 0.5, lay.w - 16.0, 1.0, acc);
        let items = self.items(m.tab);
        // Aspecto y Hoja muestran una vista previa de la hoja a la derecha
        let preview = m.tab <= 1;
        let list_w = if preview { (lay.w * 0.6).round() } else { lay.w };
        for (r, it) in items.iter().enumerate().skip(m.scroll).take(lay.rows) {
            let y = lay.y0 + (r - m.scroll) as f32 * lay.row_h;
            let sel = r == m.sel;
            if sel {
                draw_rectangle(lay.x + 6.0, y - 1.0, list_w - 12.0, lay.row_h, Color::new(acc.r, acc.g, acc.b, 0.3));
                draw_rectangle(lay.x + 6.0, y - 1.0, 3.0, lay.row_h, acc);
            }
            self.text(&self.label(*it), lay.x + 14.0, y, fg);
            let mut val = self.value(*it);
            if sel && m.wait_bind.is_some() {
                val = "...".into();
            }
            if !val.is_empty() {
                let shown = if sel { format!("< {val} >") } else { val };
                let tx = lay.x + list_w - 14.0 - self.twidth(&shown);
                self.text(&shown, tx, y, if sel { acc } else { fg });
                if let Item::Palette = it {
                    // franja con los colores de la paleta activa, antes del nombre
                    let p = &PALETTES[self.s.visual.palette.min(PALETTES.len() - 1)];
                    let sq = (px * 0.7).round();
                    let mut sx = tx - 12.0 - 4.0 * (sq + 4.0);
                    // el fondo de la paleta se confunde con el panel: se usan los demás colores
                    for c in [p.wall, p.solid, p.accent, p.sky] {
                        draw_rectangle(sx, y + 2.0, sq, sq, rgb(c));
                        sx += sq + 4.0;
                    }
                }
            }
            if let Item::InkR = it {
                // ink swatch
                draw_rectangle(lay.x + lay.w - 14.0 - px * 6.0, y + 2.0, px * 0.8, px * 0.8, rgb(self.s.visual.ink));
            }
        }
        if items.len() > lay.rows {
            let k = m.scroll as f32 / (items.len() - lay.rows) as f32;
            draw_rectangle(lay.x + lay.w - 6.0, lay.y0 + k * (lay.rows as f32 * lay.row_h - px), 2.0, px, acc);
        }
        if preview {
            self.draw_sheet(&lay, list_w, acc);
        }
        let help = if m.wait_bind.is_some() {
            self.t("press_key")
        } else if m.tab == 7 {
            self.t("theme_hint")
        } else {
            self.t("menu_help")
        };
        self.text(help, lay.x + (lay.w - self.twidth(help)) / 2.0, lay.y + lay.h - px * 1.4, Color::new(fg.r, fg.g, fg.b, 0.7));
        if let Some(name) = &m.theme_name {
            let w = lay.w * 0.8;
            let (x, y) = (lay.x + (lay.w - w) / 2.0, lay.y + lay.h / 2.0 - px * 1.5);
            draw_rectangle(x, y, w, px * 3.0, bg);
            draw_rectangle_lines(x, y, w, px * 3.0, 2.0, acc);
            self.text(self.t("theme_name"), x + 8.0, y + 4.0, fg);
            let caret = if (get_time() * 2.0).fract() < 0.5 { "_" } else { "" };
            self.text(&format!("{name}{caret}"), x + 8.0, y + px * 1.5, acc);
        }
    }

    /// Vista previa de la hoja con los ajustes de Aspecto y Hoja (papel, renglones, márgenes, tinta).
    fn draw_sheet(&self, lay: &MenuLayout, list_w: f32, acc: Color) {
        let px = self.geo.ui_px as f32;
        let v = &self.s.visual;
        let cx = (lay.x + list_w + 14.0).round();
        let avail_w = lay.x + lay.w - 14.0 - cx;
        let top = (lay.y0 + px * 1.6).round();
        let bottom = lay.y + lay.h - px * 2.6;
        let pw = avail_w.min((bottom - top) / 1.414).round();
        let ph = (pw * 1.414).round();
        self.text(self.t("preview"), cx, lay.y0, acc);
        draw_rectangle(cx + 5.0, top + 5.0, pw, ph, Color::new(0.0, 0.0, 0.0, 0.18));
        draw_rectangle(cx, top, pw, ph, rgb(self.paper_color()));
        draw_rectangle_lines(cx, top, pw, ph, 2.0, acc);

        let ink = rgb(v.ink);
        let step = (px * 1.2).round();
        let rule = Color::new(ink.r, ink.g, ink.b, 0.22);
        let first = top + step * 2.0;
        if v.lines > 0 {
            let mut ly = first;
            while ly < top + ph - 4.0 {
                draw_rectangle(cx + 2.0, ly, pw - 4.0, 1.0, rule);
                ly += step;
            }
        }
        if v.lines == 2 {
            let mut lx = cx + step;
            while lx < cx + pw - 4.0 {
                draw_rectangle(lx, top + 2.0, 1.0, ph - 4.0, rule);
                lx += step;
            }
        }
        // margen: lo marca MARGINS (chicos, medios, grandes)
        let mx = (cx + pw * [0.12, 0.17, 0.22][v.margins.min(2)]).round();
        draw_rectangle(mx, top + 2.0, 2.0, ph - 4.0, rgb(RED_INK));

        let tx = mx + px * 0.6;
        let mut ty = first - px * 0.2;
        for s in ["Girondo", "", "Tipeo sobre", "la hoja, una", "tecla por vez."] {
            if !s.is_empty() && tx + self.twidth(s) < cx + pw - 8.0 {
                self.text(s, tx, ty, ink);
            }
            ty += step;
        }
    }

    fn save_layout(&self) -> SaveLayout {
        let g = self.geo;
        let px = g.ui_px as f32;
        let w = (px * 28.0).min(g.tw - 16.0).round();
        let h = (px * 20.0).min(g.th - 16.0).round();
        let x = ((g.tw - w) / 2.0).round();
        let y = ((g.th - h) / 2.0).round();
        let row_h = (px * 1.15).round();
        let name = Rect::new(x + 10.0, y + px * 2.6, w - 20.0, px * 1.3);
        let fmt = Rect::new(x + 10.0, y + px * 4.4, w - 20.0, px * 1.3);
        let list_y = y + px * 7.4;
        let btn_y = y + h - px * 3.6;
        let rows = ((btn_y - px * 0.5 - list_y) / row_h).floor().max(1.0) as usize;
        let bw = (w - 30.0) / 2.0;
        SaveLayout {
            x, y, w, h, row_h, name, fmt, list_y, rows,
            save: Rect::new(x + 10.0, btn_y, bw, px * 1.5),
            bin: Rect::new(x + 20.0 + bw, btn_y, bw, px * 1.5),
        }
    }

    pub fn update_save(&mut self) {
        let lay = self.save_layout();
        let Mode::Save(sv) = &mut self.mode else { return };
        let shift = crate::mods().1;
        if is_key_pressed(KeyCode::Tab) {
            sv.focus = cyc(sv.focus, 5, if shift { -1 } else { 1 });
        }
        let mut do_save = false;
        let esc = is_key_pressed(KeyCode::Escape);
        let mut do_bin = false;
        match sv.focus {
            0 => {
                typed(&mut sv.name);
                if is_key_pressed(KeyCode::Enter) {
                    do_save = true;
                }
            }
            1 => {
                while get_char_pressed().is_some() {}
                if is_key_pressed(KeyCode::Left) {
                    sv.fmt = cyc(sv.fmt, 4, -1);
                }
                if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Enter) {
                    sv.fmt = cyc(sv.fmt, 4, 1);
                }
            }
            2 => {
                while get_char_pressed().is_some() {}
                if is_key_pressed(KeyCode::Up) && sv.sel > 0 {
                    sv.sel -= 1;
                }
                if is_key_pressed(KeyCode::Down) && sv.sel + 1 < sv.entries.len() {
                    sv.sel += 1;
                }
                if is_key_pressed(KeyCode::Enter) {
                    let i = sv.sel;
                    sv.open(i);
                }
                if is_key_pressed(KeyCode::Backspace) {
                    sv.open(0);
                }
            }
            f => {
                while get_char_pressed().is_some() {}
                if is_key_pressed(KeyCode::Enter) {
                    if f == 3 { do_save = true } else { do_bin = true }
                }
                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Right) {
                    sv.focus = if f == 3 { 4 } else { 3 };
                }
            }
        }
        // mouse
        let m = Vec2::from(mouse_position()) / self.geo.scale;
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            sv.scroll = if wheel > 0.0 { sv.scroll.saturating_sub(1) } else { (sv.scroll + 1).min(sv.entries.len().saturating_sub(lay.rows)) };
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            if lay.name.contains(m) {
                sv.focus = 0;
            } else if lay.fmt.contains(m) {
                sv.focus = 1;
                sv.fmt = cyc(sv.fmt, 4, 1);
            } else if lay.save.contains(m) {
                do_save = true;
            } else if lay.bin.contains(m) {
                do_bin = true;
            } else if m.x > lay.x && m.x < lay.x + lay.w && m.y >= lay.list_y && m.y < lay.list_y + lay.rows as f32 * lay.row_h {
                let r = ((m.y - lay.list_y) / lay.row_h) as usize + sv.scroll;
                if r < sv.entries.len() {
                    sv.focus = 2;
                    if sv.sel == r { sv.open(r) } else { sv.sel = r }
                }
            }
        }
        if sv.sel < sv.scroll {
            sv.scroll = sv.sel;
        }
        if sv.sel >= sv.scroll + lay.rows {
            sv.scroll = sv.sel + 1 - lay.rows;
        }
        if esc {
            self.mode = Mode::Write;
        } else if do_bin {
            if self.trash_current() {
                self.toast(self.t("trashed"));
                self.new_page();
            } else {
                self.toast(self.t("err"));
            }
        } else if do_save {
            self.save_now();
        }
    }

    fn save_now(&mut self) {
        let Mode::Save(sv) = &self.mode else { return };
        let name = sv.name.trim().to_string();
        if name.is_empty() {
            if let Mode::Save(sv) = &mut self.mode {
                sv.focus = 0;
                sv.error = Some(if self.s.lang == Lang::Es { "Escribí un nombre".into() } else { "Type a name".into() });
            }
            return;
        }
        let fmt = sv.fmt;
        let ext = FORMATS[fmt];
        // never overwrite: add (2), (3)...
        let mut path = sv.dir.join(format!("{name}.{ext}"));
        let mut n = 2;
        while path.exists() {
            path = sv.dir.join(format!("{name} ({n}).{ext}"));
            n += 1;
        }
        let res = match fmt {
            0 => std::fs::write(&path, export::to_md(&self.doc)).map_err(|e| e.to_string()),
            1 => std::fs::write(&path, export::to_txt(&self.doc)).map_err(|e| e.to_string()),
            2 => {
                let f = self.font();
                let adv = self.geo.char_w / self.geo.font_px as f32;
                export::to_pdf(&self.doc, &path, &f.bytes, adv, self.s.visual.ink, RED_INK, self.s.paper_size == 1)
            }
            _ => {
                let pages = self.render_pages_png();
                export::to_png(&pages, &path)
            }
        };
        match res {
            Ok(()) => {
                self.s.last_format = fmt;
                config::save(&self.s);
                self.toast(format!("{} {}", self.t("saved"), path.display()));
                self.new_page();
            }
            Err(e) => {
                let msg = format!("{}: {e}", self.t("err"));
                if let Mode::Save(sv) = &mut self.mode {
                    sv.error = Some(msg);
                }
            }
        }
    }

    pub fn draw_save(&self, sv: &SaveState) {
        let lay = self.save_layout();
        let px = self.geo.ui_px as f32;
        let (bg, fg, acc) = self.panel(lay.x, lay.y, lay.w, lay.h);
        let title = self.t("save_title");
        self.text(title, lay.x + (lay.w - self.twidth(title)) / 2.0, lay.y + px * 0.4, acc);
        let field = |r: Rect, focused: bool| {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(fg.r, fg.g, fg.b, 0.08));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if focused { 2.0 } else { 1.0 }, if focused { acc } else { fg });
        };
        // name
        self.text(self.t("save_name"), lay.name.x, lay.name.y - px * 1.0, fg);
        field(lay.name, sv.focus == 0);
        let caret = if sv.focus == 0 && (get_time() * 2.0).fract() < 0.5 { "_" } else { "" };
        self.text(&format!("{}{caret}.{}", sv.name, FORMATS[sv.fmt]), lay.name.x + 6.0, lay.name.y + 2.0, fg);
        // format
        field(lay.fmt, sv.focus == 1);
        let f = format!("{}:  < {} >", self.t("save_format"), FORMATS[sv.fmt].to_uppercase());
        self.text(&f, lay.fmt.x + 6.0, lay.fmt.y + 2.0, fg);
        // folder
        let mut dir = sv.dir.display().to_string();
        let maxw = lay.w - 20.0;
        while self.twidth(&format!("{}: ...{dir}", self.t("save_folder"))) > maxw && dir.chars().count() > 4 {
            dir = dir.chars().skip(1).collect();
        }
        self.text(&format!("{}: {}{dir}", self.t("save_folder"), if dir.len() < sv.dir.display().to_string().len() { "..." } else { "" }), lay.x + 10.0, lay.list_y - px * 1.4, fg);
        if sv.focus == 2 {
            draw_rectangle_lines(lay.x + 8.0, lay.list_y - 2.0, lay.w - 16.0, lay.rows as f32 * lay.row_h + 4.0, 2.0, acc);
        }
        for (r, e) in sv.entries.iter().enumerate().skip(sv.scroll).take(lay.rows) {
            let y = lay.list_y + (r - sv.scroll) as f32 * lay.row_h;
            if r == sv.sel {
                draw_rectangle(lay.x + 10.0, y, lay.w - 20.0, lay.row_h, Color::new(acc.r, acc.g, acc.b, 0.3));
            }
            let label = if e == ".." { format!("[..]") } else { format!("/{e}") };
            self.text(&label, lay.x + 16.0, y, fg);
        }
        // buttons
        for (i, (r, k)) in [(lay.save, "save_ok"), (lay.bin, "save_cancel")].into_iter().enumerate() {
            let focused = sv.focus == 3 + i;
            draw_rectangle(r.x, r.y, r.w, r.h, if focused { acc } else { bg });
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, fg);
            let t = self.t(k);
            self.text(t, r.x + (r.w - self.twidth(t)) / 2.0, r.y + px * 0.2, if focused { bg } else { fg });
        }
        let help = sv.error.as_deref().unwrap_or(self.t("save_help"));
        let c = if sv.error.is_some() { Color::new(0.85, 0.2, 0.2, 1.0) } else { Color::new(fg.r, fg.g, fg.b, 0.7) };
        self.text(help, lay.x + (lay.w - self.twidth(help)) / 2.0, lay.y + lay.h - px * 1.6, c);
    }
}

struct MenuLayout {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    row_h: f32,
    y0: f32,
    rows: usize,
    prev: Rect,
    next: Rect,
}

struct SaveLayout {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    row_h: f32,
    name: Rect,
    fmt: Rect,
    list_y: f32,
    rows: usize,
    save: Rect,
    bin: Rect,
}
