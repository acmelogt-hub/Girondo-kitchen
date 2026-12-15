//! Optional spell check with Hunspell dictionaries already on the computer
//! (not bundled: their licenses differ from the app's).
use crate::config::{data_dir, Lang};
use crate::doc::Glyph;
use std::path::PathBuf;

pub struct Spell {
    dict: spellbook::Dictionary,
}

fn candidates(lang: Lang) -> Vec<PathBuf> {
    let names: &[&str] = match lang {
        Lang::Es => &["es", "es_AR", "es_ES", "es_MX", "es_ANY", "es_419"],
        Lang::En => &["en", "en_US", "en_GB"],
    };
    let dirs = [data_dir().join("diccionarios"), "/usr/share/hunspell".into(), "/usr/share/myspell/dicts".into()];
    dirs.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).collect()
}

impl Spell {
    pub fn load(lang: Lang) -> Option<Self> {
        for base in candidates(lang) {
            let (aff, dic) = (base.with_extension("aff"), base.with_extension("dic"));
            if let (Ok(a), Ok(d)) = (std::fs::read_to_string(&aff), std::fs::read_to_string(&dic)) {
                if let Ok(dict) = spellbook::Dictionary::new(&a, &d) {
                    return Some(Self { dict });
                }
            }
        }
        None
    }

    /// true per glyph that belongs to a misspelled word.
    pub fn marks(&self, g: &[Glyph]) -> Vec<bool> {
        let mut out = vec![false; g.len()];
        let mut i = 0;
        while i < g.len() {
            if !g[i].c.is_alphabetic() {
                i += 1;
                continue;
            }
            let start = i;
            while i < g.len() && (g[i].c.is_alphabetic() || g[i].c == '\'') {
                i += 1;
            }
            let word: String = g[start..i].iter().map(|x| x.c).collect();
            if !self.dict.check(&word) {
                out[start..i].iter_mut().for_each(|m| *m = true);
            }
        }
        out
    }
}
