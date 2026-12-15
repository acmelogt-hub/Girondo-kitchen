use macroquad::prelude::KeyCode;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Lang {
    Es,
    En,
}

/// Everything a theme saves.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Visual {
    pub palette: usize,
    pub font: String,
    pub font_size: usize,
    pub ink: [u8; 3],
    pub paper_color: usize,
    pub texture: usize,
    pub lines: usize,
    pub margins: usize,
    pub dark: bool,
    pub pixel_scale: u32,
    pub bg_kind: usize,
    pub bg_image: String,
    pub bg_blur: bool,
    pub bg_dim: f32,
}

impl Default for Visual {
    fn default() -> Self {
        Self {
            palette: 0,
            font: "Courier Prime".into(),
            font_size: 1,
            ink: [30, 26, 24],
            paper_color: 1,
            texture: 1,
            lines: 0,
            margins: 1,
            dark: false,
            pixel_scale: 1,
            bg_kind: 2,
            bg_image: String::new(),
            bg_blur: false,
            bg_dim: 0.0,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Theme {
    pub name: String,
    pub visual: Visual,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Action {
    Tear,
    Dark,
    Menu,
    Fullscreen,
    Focus,
    Ribbon,
}

pub const ACTIONS: [Action; 6] = [
    Action::Tear,
    Action::Dark,
    Action::Menu,
    Action::Fullscreen,
    Action::Focus,
    Action::Ribbon,
];

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Bind {
    pub key: String,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Bind {
    fn new(key: KeyCode, ctrl: bool, shift: bool) -> Self {
        Self { key: format!("{key:?}"), ctrl, shift, alt: false }
    }
    pub fn keycode(&self) -> Option<KeyCode> {
        BINDABLE.iter().copied().find(|k| format!("{k:?}") == self.key)
    }
    pub fn label(&self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s += "Ctrl+";
        }
        if self.alt {
            s += "Alt+";
        }
        if self.shift {
            s += "Shift+";
        }
        s + &self.key
    }
}

use KeyCode::*;
pub const BINDABLE: &[KeyCode] = &[
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z, Key0, Key1, Key2,
    Key3, Key4, Key5, Key6, Key7, Key8, Key9, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Escape, Enter, Tab, Space, Insert, Delete, Home, End, PageUp, PageDown,
];

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub visual: Visual,
    pub paper_size: usize,
    pub visor: usize,
    pub anim_intensity: f32,
    pub anim_stamp: bool,
    pub anim_carriage: bool,
    pub anim_ink: bool,
    pub particles: bool,
    pub eol_bell: bool,
    pub backspace_strike: bool,
    pub tear_anim: usize,
    pub sound_set: usize,
    pub vol_keys: f32,
    pub vol_tear: f32,
    pub day_night: bool,
    pub focus_line: bool,
    pub focus_hide: bool,
    pub show_words: bool,
    pub show_time: bool,
    pub spell: bool,
    pub last_dir: Option<PathBuf>,
    pub last_format: usize,
    pub binds: Vec<(Action, Bind)>,
    pub themes: Vec<Theme>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::Es,
            visual: Visual::default(),
            paper_size: 0,
            visor: 0,
            anim_intensity: 0.6,
            anim_stamp: true,
            anim_carriage: true,
            anim_ink: true,
            particles: true,
            eol_bell: false,
            backspace_strike: false,
            tear_anim: 0,
            sound_set: 0,
            vol_keys: 0.6,
            vol_tear: 0.7,
            day_night: false,
            focus_line: false,
            focus_hide: false,
            show_words: false,
            show_time: false,
            spell: false,
            last_dir: None,
            last_format: 0,
            binds: default_binds(),
            themes: Vec::new(),
        }
    }
}

pub fn default_binds() -> Vec<(Action, Bind)> {
    vec![
        (Action::Tear, Bind::new(Enter, false, true)),
        (Action::Dark, Bind::new(D, true, false)),
        (Action::Menu, Bind::new(Escape, false, false)),
        (Action::Fullscreen, Bind::new(F11, false, false)),
        (Action::Focus, Bind::new(F, true, false)),
        (Action::Ribbon, Bind::new(R, true, false)),
    ]
}

impl Settings {
    pub fn bind(&self, a: Action) -> Bind {
        self.binds
            .iter()
            .find(|(x, _)| *x == a)
            .map(|(_, b)| b.clone())
            .unwrap_or_else(|| default_binds().into_iter().find(|(x, _)| *x == a).unwrap().1)
    }
    pub fn set_bind(&mut self, a: Action, b: Bind) {
        self.binds.retain(|(x, _)| *x != a);
        self.binds.push((a, b));
    }
}

pub fn data_dir() -> PathBuf {
    let d = dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("girondo-kitchen");
    for sub in ["", "papelera", "fuentes", "fondos", "diccionarios"] {
        let _ = std::fs::create_dir_all(d.join(sub));
    }
    d
}

pub fn load() -> Settings {
    let path = data_dir().join("config.json");
    let Ok(s) = std::fs::read_to_string(&path) else { return Settings::default() };
    serde_json::from_str(&s).unwrap_or_else(|_| {
        quarantine(&path);
        Settings::default()
    })
}

pub fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d_%H-%M-%S_%3f").to_string()
}

/// Keep an unreadable file aside instead of letting the next save overwrite it.
pub fn quarantine(path: &std::path::Path) {
    if path.exists() {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let _ = std::fs::rename(path, path.with_file_name(format!("{stem}-dañado-{}.json", stamp())));
    }
}

pub fn save(s: &Settings) {
    if let Ok(j) = serde_json::to_string_pretty(s) {
        let _ = write_atomic(&data_dir().join("config.json"), j.as_bytes());
    }
}

/// Write to a temp file, then rename: a crash mid-write never leaves a broken file.
pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    std::io::Write::write_all(&mut f, bytes)?;
    f.sync_all()?;
    std::fs::rename(&tmp, path)
}

pub fn documents_dir() -> PathBuf {
    dirs::document_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from("."))
}
