//! Pixel-art backgrounds, drawn in low-res target pixels.
use crate::style::{rgb, Palette};
use chrono::Timelike;
use macroquad::prelude::*;

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, 1.0)
}

fn shade(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

/// 0 = full day, 1 = full night, from the local clock.
pub fn night_factor() -> f32 {
    let now = chrono::Local::now();
    let h = now.hour() as f32 + now.minute() as f32 / 60.0;
    // dusk 18-20, dawn 6-8
    if (8.0..18.0).contains(&h) {
        0.0
    } else if (18.0..20.0).contains(&h) {
        (h - 18.0) / 2.0
    } else if (6.0..8.0).contains(&h) {
        1.0 - (h - 6.0) / 2.0
    } else {
        1.0
    }
}

pub fn solid(w: f32, h: f32, p: &Palette) {
    draw_rectangle(0.0, 0.0, w, h, rgb(p.solid));
}

pub fn desk(w: f32, h: f32, t: f32, p: &Palette, night: f32) {
    let wall = shade(rgb(p.wall), 1.0 - night * 0.55);
    draw_rectangle(0.0, 0.0, w, h, wall);
    // wallpaper stripes
    let mut x = 0.0;
    while x < w {
        draw_rectangle(x, 0.0, 2.0, h * 0.62, shade(wall, 0.92));
        x += 14.0;
    }
    // window with the outside light
    let (wx, wy, ww, wh) = (w * 0.68, h * 0.08, w * 0.2, h * 0.3);
    let sky = mix(Color::from_rgba(150, 196, 230, 255), rgb(p.sky), night);
    draw_rectangle(wx, wy, ww, wh, sky);
    if night > 0.5 {
        for i in 0..12 {
            let (sx, sy) = (wx + hash(i) * ww, wy + hash(i + 50) * wh * 0.7);
            let a = 0.5 + 0.5 * (t * 1.5 + i as f32).sin();
            draw_rectangle(sx.floor(), sy.floor(), 1.0, 1.0, Color::new(1.0, 1.0, 0.9, a * (night - 0.5) * 2.0));
        }
    }
    let frame = shade(rgb(p.wood), 0.7);
    draw_rectangle_lines(wx, wy, ww, wh, 3.0, frame);
    draw_rectangle(wx + ww / 2.0 - 1.0, wy, 2.0, wh, frame);
    draw_rectangle(wx, wy + wh / 2.0 - 1.0, ww, 2.0, frame);
    // desk
    let top = h * 0.62;
    let wood = shade(rgb(p.wood), 1.0 - night * 0.4);
    draw_rectangle(0.0, top, w, h - top, wood);
    draw_rectangle(0.0, top, w, 3.0, shade(wood, 1.2));
    let mut y = top + 10.0;
    let mut i = 0;
    while y < h {
        draw_rectangle(0.0, y, w, 1.0, shade(wood, 0.82));
        // grain knots
        for k in 0..4 {
            let gx = hash(i * 7 + k) * w;
            draw_rectangle(gx.floor(), y + 3.0, 10.0, 1.0, shade(wood, 0.9));
        }
        y += 12.0;
        i += 1;
    }
    // props grow with the window so they keep their presence
    let u = (h / 260.0).max(1.0).floor();
    // lamp (left) with glow at night
    let (lx, ly) = ((w * 0.1).floor(), top);
    let metal = Color::from_rgba(60, 70, 60, 255);
    let shade_c = Color::from_rgba(64, 110, 70, 255);
    draw_rectangle(lx - 10.0 * u, ly - 4.0 * u, 20.0 * u, 4.0 * u, metal);
    draw_rectangle(lx - u, ly - 46.0 * u, 3.0 * u, 42.0 * u, metal);
    draw_triangle(vec2(lx - 18.0 * u, ly - 44.0 * u), vec2(lx + 18.0 * u, ly - 44.0 * u), vec2(lx, ly - 62.0 * u), shade_c);
    draw_rectangle(lx - 18.0 * u, ly - 45.0 * u, 36.0 * u, 2.0 * u, shade(shade_c, 0.7));
    let glow = 0.15 + night * 0.55 + 0.02 * (t * 3.0).sin();
    for r in (1..7).rev() {
        draw_circle(lx, ly - 40.0 * u, r as f32 * 12.0 * u, Color::new(1.0, 0.85, 0.5, glow * 0.10));
    }
    draw_triangle(vec2(lx - 18.0 * u, ly - 43.0 * u), vec2(lx + 18.0 * u, ly - 43.0 * u), vec2(lx, ly), Color::new(1.0, 0.9, 0.6, glow * 0.25));
    // mug (right) with steam
    let (mx, my) = ((w * 0.88).floor(), top + 14.0 * u);
    let cup = Color::from_rgba(230, 226, 214, 255);
    draw_rectangle(mx, my, 16.0 * u, 18.0 * u, cup);
    draw_rectangle(mx, my + 16.0 * u, 16.0 * u, 2.0 * u, shade(cup, 0.8));
    draw_rectangle_lines(mx + 15.0 * u, my + 4.0 * u, 6.0 * u, 8.0 * u, 2.0 * u, cup);
    draw_rectangle(mx + u, my + u, 14.0 * u, 3.0 * u, Color::from_rgba(80, 50, 30, 255));
    for k in 0..6 {
        let ph = (t * 0.5 + k as f32 / 6.0).fract();
        let sx = mx + 8.0 * u + (ph * 7.0 + k as f32).sin() * 3.0 * u;
        draw_rectangle(sx.floor(), (my - ph * 30.0 * u).floor(), 2.0 * u, 2.0 * u, Color::new(1.0, 1.0, 1.0, 0.4 * (1.0 - ph)));
    }
    // books
    let colors = [[150, 60, 50], [60, 90, 130], [190, 150, 70], [90, 120, 80]];
    for (k, c) in colors.iter().enumerate() {
        let bw = (46.0 - k as f32 * 5.0) * u;
        let by = top + 10.0 * u + k as f32 * 7.0 * u;
        draw_rectangle(w * 0.03 + (k % 2) as f32 * 3.0 * u, by, bw, 7.0 * u, shade(rgb(*c), 1.0 - night * 0.4));
        draw_rectangle(w * 0.03 + (k % 2) as f32 * 3.0 * u + bw - 4.0 * u, by + u, 3.0 * u, 5.0 * u, Color::new(1.0, 1.0, 0.95, 0.5));
    }
    // pencil
    draw_rectangle(w * 0.8, top + 40.0 * u, 30.0 * u, 3.0 * u, Color::from_rgba(230, 180, 60, 255));
    draw_rectangle(w * 0.8 + 30.0 * u, top + 40.0 * u, 4.0 * u, 3.0 * u, Color::from_rgba(60, 50, 40, 255));
    // warm light over everything at night
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.05, 0.02, 0.1, night * 0.25));
}

pub fn night_sky(w: f32, h: f32, t: f32, p: &Palette, day_mode: bool, night: f32) {
    let night = if day_mode { night } else { 1.0 };
    let top_c = mix(Color::from_rgba(96, 160, 220, 255), rgb(p.sky), night);
    let bot_c = mix(Color::from_rgba(200, 226, 240, 255), shade(rgb(p.sky), 1.8), night);
    // dithered bands
    let bands = 10;
    for b in 0..bands {
        let y0 = h * b as f32 / bands as f32;
        let c = mix(top_c, bot_c, b as f32 / bands as f32);
        draw_rectangle(0.0, y0.floor(), w, (h / bands as f32).ceil() + 1.0, c);
    }
    if night > 0.3 {
        let a0 = (night - 0.3) / 0.7;
        for i in 0..160 {
            let (sx, sy) = ((hash(i) * w).floor(), (hash(i + 999) * h * 0.75).floor());
            let tw = 0.5 + 0.5 * (t * (0.8 + hash(i + 7) * 2.5) + i as f32).sin();
            let big = hash(i + 3) > 0.92;
            let c = Color::new(1.0, 0.97, 0.88, a0 * (0.3 + 0.7 * tw));
            draw_rectangle(sx, sy, 1.0, 1.0, c);
            if big && tw > 0.7 {
                draw_rectangle(sx - 1.0, sy, 3.0, 1.0, Color::new(1.0, 1.0, 1.0, a0 * 0.5));
                draw_rectangle(sx, sy - 1.0, 1.0, 3.0, Color::new(1.0, 1.0, 1.0, a0 * 0.5));
            }
        }
        // moon
        let (mx, my) = (w * 0.8, h * 0.18);
        // crescent, pixel by pixel so the sky shows through
        let r = (h / 20.0).max(10.0).floor();
        for yy in -r as i32..=r as i32 {
            for xx in -r as i32..=r as i32 {
                let (x, y) = (xx as f32, yy as f32);
                let inside = x * x + y * y <= r * r;
                let cut = (x - r * 0.45).powi(2) + (y + r * 0.3).powi(2) <= (r * 0.85).powi(2);
                if inside && !cut {
                    draw_rectangle((mx + x).floor(), (my + y).floor(), 1.0, 1.0, Color::new(0.97, 0.94, 0.82, a0));
                }
            }
        }
        // shooting star every ~9 s
        let cyc = t % 9.0;
        if cyc < 0.8 {
            let k = cyc / 0.8;
            let seed = (t / 9.0) as u32;
            let (sx, sy) = (w * (0.2 + hash(seed) * 0.5) + k * 60.0, h * 0.1 + k * 30.0);
            for j in 0..8 {
                draw_rectangle((sx - j as f32 * 2.0).floor(), (sy - j as f32).floor(), 1.0, 1.0, Color::new(1.0, 1.0, 1.0, a0 * (1.0 - k) * (1.0 - j as f32 / 8.0)));
            }
        }
    } else {
        // sun and clouds
        draw_circle(w * 0.8, h * 0.18, 14.0, Color::from_rgba(255, 236, 160, 255));
        for i in 0..5 {
            let cx = ((hash(i) * w + t * (4.0 + i as f32)) % (w + 80.0)) - 40.0;
            let cy = h * (0.1 + hash(i + 20) * 0.3);
            for k in 0..4 {
                draw_circle((cx + k as f32 * 9.0).floor(), cy.floor(), 7.0 + (k % 2) as f32 * 3.0, Color::new(1.0, 1.0, 1.0, 0.85));
            }
        }
    }
    // hills
    for x in 0..w as i32 {
        let xf = x as f32;
        let hy = h * 0.82 + (xf * 0.02).sin() * 10.0 + (xf * 0.05).sin() * 4.0;
        draw_rectangle(xf, hy.floor(), 1.0, h - hy + 1.0, shade(mix(Color::from_rgba(70, 110, 70, 255), rgb(p.solid), night), 0.8));
    }
}

/// Own background image (PNG or animated GIF).
pub struct BgImage {
    pub name: String,
    frames: Vec<(Texture2D, f32)>,
    total: f32,
}

impl BgImage {
    pub fn load(path: &std::path::Path) -> Option<Self> {
        use image::AnimationDecoder;
        let bytes = std::fs::read(path).ok()?;
        let name = path.file_name()?.to_string_lossy().into_owned();
        let tex = |img: &image::RgbaImage| {
            let t = Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw());
            t.set_filter(FilterMode::Nearest);
            t
        };
        let frames: Vec<(Texture2D, f32)> = if name.to_lowercase().ends_with(".gif") {
            let dec = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).ok()?;
            dec.into_frames()
                .collect_frames()
                .ok()?
                .into_iter()
                .map(|f| {
                    let (n, d) = f.delay().numer_denom_ms();
                    (tex(f.buffer()), (n as f32 / d.max(1) as f32 / 1000.0).max(0.02))
                })
                .collect()
        } else {
            vec![(tex(&image::load_from_memory(&bytes).ok()?.to_rgba8()), 1.0)]
        };
        if frames.is_empty() {
            return None;
        }
        let total = frames.iter().map(|f| f.1).sum();
        Some(Self { name, frames, total })
    }

    pub fn draw(&self, w: f32, h: f32, t: f32) {
        let mut k = t % self.total;
        let mut tex = &self.frames[0].0;
        for (f, d) in &self.frames {
            tex = f;
            if k < *d {
                break;
            }
            k -= d;
        }
        // cover-fit
        let s = (w / tex.width()).max(h / tex.height());
        let (dw, dh) = (tex.width() * s, tex.height() * s);
        draw_texture_ex(tex, (w - dw) / 2.0, (h - dh) / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(dw, dh)), ..Default::default() });
    }
}

pub fn list_images(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|r| {
            r.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| {
                    let l = n.to_lowercase();
                    l.ends_with(".png") || l.ends_with(".gif") || l.ends_with(".jpg") || l.ends_with(".jpeg")
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}
