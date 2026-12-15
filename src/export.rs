use crate::doc::{layout, Doc, Glyph};
use std::io::{BufWriter, Cursor};
use std::path::Path;

/// All pages joined: page breaks come from paper size, not from the text.
fn glyphs(doc: &Doc) -> Vec<Glyph> {
    doc.all_pages().concat()
}

pub fn to_txt(doc: &Doc) -> String {
    glyphs(doc).iter().filter(|g| !g.struck).map(|g| g.c).collect()
}

pub fn to_md(doc: &Doc) -> String {
    let mut s = String::new();
    let mut in_strike = false;
    for g in glyphs(doc) {
        let strike = g.struck && !g.c.is_whitespace();
        if strike != in_strike {
            s += "~~";
            in_strike = strike;
        }
        s.push(g.c);
    }
    if in_strike {
        s += "~~";
    }
    s
}

/// advance = char width / font size of the chosen font; letter = Letter paper instead of A4.
pub fn to_pdf(doc: &Doc, path: &Path, font: &[u8], advance: f32, ink: [u8; 3], red: [u8; 3], letter: bool) -> Result<(), String> {
    use printpdf::*;
    let (w, h) = if letter { (215.9, 279.4) } else { (210.0, 297.0) };
    let (size, margin) = (11.0f32, 22.0f32);
    let pt = 0.3528f32; // mm per point
    let adv = size * advance * pt;
    let line_h = size * 1.45 * pt;
    let cols = ((w - 2.0 * margin) / adv).floor().max(10.0) as usize;
    let lpp = ((h - 2.0 * margin) / line_h).floor() as usize;

    let g = glyphs(doc);
    let l = layout(&g, g.len(), cols, true);
    let (pdf, p1, l1) = PdfDocument::new("Girondo-kitchen", Mm(w), Mm(h), "texto");
    let f = pdf.add_external_font(Cursor::new(font.to_vec())).map_err(|e| e.to_string())?;
    let color = |c: [u8; 3]| Color::Rgb(Rgb::new(c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, None));
    let pages = l.lines.div_ceil(lpp).max(1);
    let mut layers = vec![pdf.get_page(p1).get_layer(l1)];
    for _ in 1..pages {
        let (p, ly) = pdf.add_page(Mm(w), Mm(h), "texto");
        layers.push(pdf.get_page(p).get_layer(ly));
    }
    for (gl, &(line, col)) in g.iter().zip(&l.pos) {
        if gl.c.is_whitespace() {
            continue;
        }
        let layer = &layers[line / lpp];
        let x = margin + col as f32 * adv;
        let y = h - margin - ((line % lpp) as f32 + 1.0) * line_h;
        let c = if gl.red { red } else { ink };
        layer.set_fill_color(color(c));
        layer.use_text(gl.c.to_string(), size, Mm(x), Mm(y), &f);
        if gl.struck {
            layer.set_outline_color(color(c));
            layer.set_outline_thickness(0.8);
            let yy = y + size * 0.3 * pt;
            layer.add_line(Line {
                points: vec![(Point::new(Mm(x - adv * 0.1), Mm(yy)), false), (Point::new(Mm(x + adv * 1.1), Mm(yy)), false)],
                is_closed: false,
            });
        }
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    pdf.save(&mut BufWriter::new(file)).map_err(|e| e.to_string())
}

/// Stack page images (RGBA, rows bottom-up as GL returns them) into one PNG.
pub fn to_png(pages: &[(u32, u32, Vec<u8>)], path: &Path) -> Result<(), String> {
    let w = pages.iter().map(|p| p.0).max().unwrap_or(1);
    let gap = 8;
    let h: u32 = pages.iter().map(|p| p.1 + gap).sum::<u32>() - gap;
    let mut out = image::RgbaImage::new(w, h.max(1));
    let mut y0 = 0;
    for (pw, ph, bytes) in pages {
        for y in 0..*ph {
            let src = (ph - 1 - y) as usize * *pw as usize * 4;
            for x in 0..*pw {
                let i = src + x as usize * 4;
                out.put_pixel(x, y0 + y, image::Rgba([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]));
            }
        }
        y0 += ph + gap;
    }
    out.save(path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Fx;
    #[test]
    fn md_strikes_and_txt_drops() {
        let mut d = Doc::default();
        for (i, c) in "gato perro".chars().enumerate() {
            d.page.push(Glyph { c, red: false, struck: i < 4, fx: Fx::default() });
        }
        assert_eq!(to_md(&d), "~~gato~~ perro");
        assert_eq!(to_txt(&d), " perro");
    }
}
