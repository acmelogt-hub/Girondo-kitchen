use crate::config::Lang;
use macroquad::prelude::*;

pub fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgba(c[0], c[1], c[2], 255)
}

pub struct Palette {
    pub es: &'static str,
    pub en: &'static str,
    pub ui_bg: [u8; 3],
    pub ui_fg: [u8; 3],
    pub accent: [u8; 3],
    pub solid: [u8; 3],
    pub wall: [u8; 3],
    pub wood: [u8; 3],
    pub sky: [u8; 3],
}

pub const PALETTES: &[Palette] = &[
    Palette { es: "Sepia", en: "Sepia", ui_bg: [245, 232, 208], ui_fg: [70, 48, 32], accent: [176, 98, 52], solid: [92, 64, 44], wall: [118, 86, 62], wood: [140, 92, 56], sky: [36, 30, 58] },
    Palette { es: "Terracota", en: "Terracotta", ui_bg: [242, 228, 218], ui_fg: [58, 40, 36], accent: [190, 104, 76], solid: [60, 44, 40], wall: [92, 66, 58], wood: [132, 80, 60], sky: [34, 26, 44] },
    Palette { es: "Fría", en: "Cold", ui_bg: [222, 232, 240], ui_fg: [32, 44, 60], accent: [70, 126, 176], solid: [44, 58, 78], wall: [70, 88, 110], wood: [96, 104, 118], sky: [16, 24, 48] },
    Palette { es: "Pastel", en: "Pastel", ui_bg: [250, 238, 244], ui_fg: [88, 70, 96], accent: [180, 113, 139], solid: [186, 170, 214], wall: [214, 196, 226], wood: [226, 186, 160], sky: [96, 88, 150] },
    Palette { es: "Bosque", en: "Forest", ui_bg: [226, 236, 214], ui_fg: [36, 52, 36], accent: [96, 140, 72], solid: [42, 62, 44], wall: [64, 86, 60], wood: [110, 82, 54], sky: [20, 36, 40] },
    Palette { es: "Medianoche", en: "Midnight", ui_bg: [36, 34, 52], ui_fg: [222, 216, 240], accent: [150, 130, 230], solid: [22, 20, 34], wall: [40, 36, 60], wood: [70, 56, 78], sky: [10, 10, 26] },
];

pub const PAPERS: &[(&str, &str, [u8; 3])] = &[
    ("Blanco", "White", [250, 249, 245]),
    ("Crema", "Cream", [246, 238, 218]),
    ("Viejo", "Aged", [234, 218, 182]),
    ("Gris", "Grey", [226, 226, 222]),
    ("Rosa", "Pink", [246, 230, 228]),
];

pub const INKS: &[(&str, &str, [u8; 3])] = &[
    ("Negra", "Black", [30, 26, 24]),
    ("Azul", "Blue", [36, 56, 120]),
    ("Sepia", "Sepia", [96, 60, 36]),
    ("Verde", "Green", [36, 84, 52]),
    ("Violeta", "Violet", [88, 48, 112]),
    ("Gris", "Grey", [90, 90, 96]),
];
pub const RED_INK: [u8; 3] = [178, 38, 38];

pub const BUILTIN_FONTS: &[(&str, &[u8], f32)] = &[
    // (name, bytes, minimum crisp pixel size)
    ("Courier Prime", include_bytes!("../assets/fonts/CourierPrime-Regular.ttf"), 10.0),
    ("Special Elite", include_bytes!("../assets/fonts/SpecialElite-Regular.ttf"), 10.0),
    ("VT323", include_bytes!("../assets/fonts/VT323-Regular.ttf"), 16.0),
    ("Press Start 2P", include_bytes!("../assets/fonts/PressStart2P-Regular.ttf"), 8.0),
];
pub const UI_FONT: &[u8] = include_bytes!("../assets/fonts/VT323-Regular.ttf");

pub const TEXTURES: [(&str, &str); 4] = [("Lisa", "Plain"), ("Grano", "Grain"), ("Manchas", "Stains"), ("Arrugas", "Creases")];
pub const LINES: [(&str, &str); 3] = [("Ninguno", "None"), ("Renglones", "Ruled"), ("Cuadrícula", "Grid")];
pub const MARGINS: [(&str, &str, f32); 3] = [("Chicos", "Small", 2.0), ("Medios", "Medium", 4.0), ("Grandes", "Large", 6.0)];
pub const SIZES: [(&str, &str); 3] = [("Chica", "Small"), ("Mediana", "Medium"), ("Grande", "Large")];
/// (es, en, columns, height/width ratio; 0 = infinite)
pub const PAPER_SIZES: [(&str, &str, usize, f32); 3] = [("A4", "A4", 64, 1.414), ("Carta", "Letter", 66, 1.294), ("Infinita", "Endless", 64, 0.0)];
pub const SCALES: [(&str, &str); 4] = [("Nítido", "Sharp"), ("Fino (32-bit)", "Fine (32-bit)"), ("Retro (16-bit)", "Retro (16-bit)"), ("Muy retro", "Very retro")];
pub const BG_KINDS: [(&str, &str); 4] = [("Color liso", "Solid color"), ("Imagen propia", "Own image"), ("Escritorio", "Wooden desk"), ("Cielo nocturno", "Night sky")];
pub const TEARS: [(&str, &str); 3] = [("Tirón", "Yank"), ("Se arruga", "Crumple"), ("Vuela", "Fly away")];
pub const SOUNDS: [(&str, &str); 4] = [("Mecánica", "Mechanical"), ("8-bit", "8-bit"), ("Suave", "Soft"), ("Muda", "Silent")];
pub const VISORS: [(&str, &str); 3] = [("Moderno", "Modern"), ("Clásico", "Classic"), ("Ninguno", "None")];
pub const FORMATS: [&str; 4] = ["md", "txt", "pdf", "png"];

pub fn pick<'a>(lang: Lang, es: &'a str, en: &'a str) -> &'a str {
    if lang == Lang::Es { es } else { en }
}

/// UI strings: key -> (es, en).
pub fn tr(lang: Lang, key: &str) -> &'static str {
    let (es, en) = match key {
        "title" => ("Opciones", "Options"),
        "preview" => ("Vista previa", "Preview"),
        "t_look" => ("Aspecto", "Look"),
        "t_paper" => ("Hoja", "Paper"),
        "t_anim" => ("Animación", "Animation"),
        "t_sound" => ("Sonido", "Sound"),
        "t_bg" => ("Fondo", "Background"),
        "t_write" => ("Escritura", "Writing"),
        "t_keys" => ("Atajos", "Shortcuts"),
        "t_themes" => ("Temas", "Themes"),
        "t_general" => ("General", "General"),
        "palette" => ("Paleta", "Palette"),
        "font" => ("Letra", "Font"),
        "font_size" => ("Tamaño de letra", "Font size"),
        "pixel" => ("Pixelado", "Pixel size"),
        "ink" => ("Tinta", "Ink"),
        "ink_r" => ("Tinta rojo", "Ink red"),
        "ink_g" => ("Tinta verde", "Ink green"),
        "ink_b" => ("Tinta azul", "Ink blue"),
        "dark" => ("Hoja negra", "Black page"),
        "visor" => ("Visor de la máquina", "Typewriter guide"),
        "paper_color" => ("Color del papel", "Paper color"),
        "texture" => ("Textura", "Texture"),
        "lines" => ("Líneas", "Lines"),
        "margins" => ("Márgenes", "Margins"),
        "paper_size" => ("Tamaño de hoja", "Paper size"),
        "intensity" => ("Intensidad", "Intensity"),
        "stamp" => ("Letra golpea", "Letter stamp"),
        "carriage" => ("Hoja se mueve (carro)", "Carriage moves"),
        "inkfx" => ("Tinta irregular", "Uneven ink"),
        "particles" => ("Partículas", "Particles"),
        "tear_anim" => ("Al arrancar la hoja", "Tear animation"),
        "sound_set" => ("Sonido de teclas", "Key sound"),
        "vol_keys" => ("Volumen teclas", "Key volume"),
        "vol_tear" => ("Volumen arrancar", "Tear volume"),
        "bg_kind" => ("Tipo de fondo", "Background"),
        "bg_image" => ("Imagen", "Image"),
        "bg_open" => ("Abrir carpeta de fondos", "Open backgrounds folder"),
        "day_night" => ("Día y noche (hora real)", "Day/night (real time)"),
        "blur" => ("Desenfocar fondo", "Blur background"),
        "dim" => ("Oscurecer fondo", "Dim background"),
        "eol" => ("Fin de línea", "End of line"),
        "eol_auto" => ("Salto automático", "Auto wrap"),
        "eol_bell" => ("Campanita y Enter", "Bell and Enter"),
        "backspace" => ("Retroceso", "Backspace"),
        "bs_del" => ("Borra", "Deletes"),
        "bs_strike" => ("Tacha", "Strikes out"),
        "spell" => ("Corrector", "Spell check"),
        "focus_line" => ("Foco: resaltar línea", "Focus: highlight line"),
        "focus_hide" => ("Foco: ocultar todo", "Focus: hide all"),
        "words" => ("Contador de palabras", "Word count"),
        "time" => ("Tiempo escribiendo", "Writing time"),
        "lang" => ("Idioma", "Language"),
        "fullscreen" => ("Pantalla completa", "Fullscreen"),
        "restore" => ("Recuperar última hoja de la papelera", "Restore last page from bin"),
        "fonts_open" => ("Abrir carpeta de letras", "Open fonts folder"),
        "reset_keys" => ("Atajos por defecto", "Default shortcuts"),
        "theme_new" => ("Guardar tema actual...", "Save current theme..."),
        "theme_name" => ("Nombre del tema:", "Theme name:"),
        "theme_hint" => ("Enter aplica · Supr borra", "Enter applies · Del deletes"),
        "press_key" => ("Apretá la nueva combinación... (Esc cancela)", "Press the new combination... (Esc cancels)"),
        "a_tear" => ("Arrancar hoja", "Tear page"),
        "a_dark" => ("Hoja negra", "Black page"),
        "a_menu" => ("Opciones", "Options"),
        "a_full" => ("Pantalla completa", "Fullscreen"),
        "a_focus" => ("Modo foco", "Focus mode"),
        "a_ribbon" => ("Cinta negra/roja", "Black/red ribbon"),
        "on" => ("Sí", "On"),
        "off" => ("No", "Off"),
        "none" => ("(ninguna)", "(none)"),
        "menu_help" => ("Flechas: elegir y cambiar · Tab: sección · Esc: volver", "Arrows: select and change · Tab: section · Esc: back"),
        "save_title" => ("Guardar la hoja", "Save the page"),
        "save_name" => ("Nombre", "Name"),
        "save_format" => ("Formato", "Format"),
        "save_folder" => ("Carpeta", "Folder"),
        "save_ok" => ("Guardar", "Save"),
        "save_cancel" => ("A la papelera", "To the bin"),
        "save_help" => ("Tab cambia · Enter abre/guarda · Esc papelera", "Tab moves · Enter opens/saves · Esc bin"),
        "saved" => ("Guardado en", "Saved to"),
        "trashed" => ("Hoja en la papelera (Opciones > General la recupera)", "Page in the bin (Options > General restores it)"),
        "restored" => ("Hoja recuperada", "Page restored"),
        "no_trash" => ("La papelera está vacía", "The bin is empty"),
        "no_dict" => ("Sin diccionario: instalá hunspell-es_any o hunspell-en_us", "No dictionary: install hunspell-es_any or hunspell-en_us"),
        "err" => ("Error", "Error"),
        "words_n" => ("palabras", "words"),
        "theme_saved" => ("Tema guardado", "Theme saved"),
        "ribbon_red" => ("Cinta roja", "Red ribbon"),
        "ribbon_black" => ("Cinta normal", "Normal ribbon"),
        "focus_off" => ("Foco: apagado", "Focus: off"),
        "focus_l" => ("Foco: resaltar línea", "Focus: highlight line"),
        "focus_h" => ("Foco: ocultar todo", "Focus: hide all"),
        "focus_lh" => ("Foco: línea y ocultar", "Focus: line and hide"),
        "bin_open" => ("Abrir carpeta de la papelera", "Open bin folder"),
        "browse" => ("Hoja {n} de {t} · RePág/AvPág · otra tecla vuelve", "Page {n} of {t} · PgUp/PgDn · any key returns"),
        "no_prev" => ("No hay hojas anteriores", "No previous pages"),
        "undone" => ("Deshecho", "Undone"),
        "undo_none" => ("Nada que deshacer", "Nothing to undo"),
        "bind_mod" => ("Esa tecla escribe: usala con Ctrl o Alt", "That key types: use it with Ctrl or Alt"),
        "bind_swap" => ("Atajo intercambiado con", "Shortcut swapped with"),
        _ => ("?", "?"),
    };
    if lang == Lang::Es { es } else { en }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: [u8; 3]) -> f64 {
        let ch = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c[0]) + 0.7152 * ch(c[1]) + 0.0722 * ch(c[2])
    }

    fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn palette_accents_are_visible_on_their_background() {
        // el acento dibuja el marco interior de paneles y avisos: 3:1 mínimo (WCAG, elementos gráficos)
        for p in PALETTES {
            let r = contrast(p.accent, p.ui_bg);
            assert!(r >= 3.0, "acento de {} con contraste {:.2}", p.es, r);
        }
    }
}
