//! All sounds are synthesized here, so there are no third-party audio licenses.
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::rand::gen_range;

const RATE: u32 = 44100;

fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = samples.len() as u32 * 2;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&RATE.to_le_bytes());
    v.extend_from_slice(&(RATE * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    v
}

fn synth(secs: f32, mut f: impl FnMut(f32, f32) -> f32) -> Vec<f32> {
    // f(t, noise) -> sample
    let n = (secs * RATE as f32) as usize;
    (0..n).map(|i| f(i as f32 / RATE as f32, gen_range(-1.0f32, 1.0))).collect()
}

fn mech_key(pitch: f32) -> Vec<f32> {
    synth(0.09, |t, n| {
        let click = n * (-t * 160.0).exp() * 0.8;
        let thump = (t * 140.0 * pitch * std::f32::consts::TAU).sin() * (-t * 45.0).exp() * 0.6;
        let clack = if t > 0.03 { n * (-(t - 0.03) * 220.0).exp() * 0.35 } else { 0.0 };
        click + thump + clack
    })
}

fn bit_key(pitch: f32) -> Vec<f32> {
    synth(0.05, |t, _| {
        let f = 880.0 * pitch * (1.0 - t * 4.0);
        let sq = if (t * f).fract() < 0.5 { 1.0 } else { -1.0 };
        sq * 0.25 * (1.0 - t / 0.05)
    })
}

fn soft_key(pitch: f32) -> Vec<f32> {
    let mut last = 0.0f32;
    synth(0.04, move |t, n| {
        last += (n - last) * 0.25 * pitch; // low-pass
        last * (-t * 120.0).exp() * 0.9
    })
}

fn bell() -> Vec<f32> {
    synth(0.9, |t, _| {
        let e = (-t * 5.0).exp();
        ((t * 2093.0 * std::f32::consts::TAU).sin() * 0.5 + (t * 3140.0 * std::f32::consts::TAU).sin() * 0.25) * e * 0.5
    })
}

fn tear() -> Vec<f32> {
    let mut last = 0.0f32;
    synth(0.45, move |t, n| {
        last += (n - last) * 0.6;
        let crackle = if gen_range(0, 30) == 0 { gen_range(-1.0, 1.0) } else { 0.0 };
        let env = (t / 0.03).min(1.0) * (1.0 - t / 0.45);
        (last * 0.6 + crackle * 0.5) * env
    })
}

fn crumple() -> Vec<f32> {
    synth(0.6, |t, n| {
        let burst = if gen_range(0, 12) == 0 { 1.0 } else { 0.15 };
        n * burst * 0.5 * (1.0 - t / 0.6)
    })
}

fn whoosh() -> Vec<f32> {
    let mut last = 0.0f32;
    synth(0.5, move |t, n| {
        let k = 0.05 + 0.25 * (t / 0.5 * std::f32::consts::PI).sin();
        last += (n - last) * k;
        last * (t / 0.5 * std::f32::consts::PI).sin() * 0.8
    })
}

pub struct Sounds {
    keys: [Vec<Sound>; 3],
    bell: Sound,
    tear: Sound,
    crumple: Sound,
    whoosh: Sound,
}

async fn load(s: Vec<f32>) -> Sound {
    load_sound_from_bytes(&wav(&s)).await.expect("synth sound")
}

impl Sounds {
    pub async fn new() -> Self {
        let mut keys: [Vec<Sound>; 3] = [vec![], vec![], vec![]];
        for p in [0.9, 1.0, 1.08, 1.16, 0.7] {
            keys[0].push(load(mech_key(p)).await);
            keys[1].push(load(bit_key(p)).await);
            keys[2].push(load(soft_key(p)).await);
        }
        Self {
            keys,
            bell: load(bell()).await,
            tear: load(tear()).await,
            crumple: load(crumple()).await,
            whoosh: load(whoosh()).await,
        }
    }

    /// space = true uses the deep variant (last one).
    pub fn key(&self, set: usize, vol: f32, space: bool) {
        if set >= 3 || vol <= 0.0 {
            return;
        }
        let v = &self.keys[set];
        let s = if space { &v[4] } else { &v[gen_range(0, 4)] };
        play_sound(s, PlaySoundParams { looped: false, volume: vol });
    }
    pub fn bell(&self, set: usize, vol: f32) {
        if set < 3 && vol > 0.0 {
            play_sound(&self.bell, PlaySoundParams { looped: false, volume: vol * 0.7 });
        }
    }
    /// kind: 0 yank, 1 crumple, 2 fly, 3 new page.
    pub fn tear(&self, kind: usize, vol: f32) {
        if vol <= 0.0 {
            return;
        }
        let s = match kind {
            0 => &self.tear,
            1 => &self.crumple,
            _ => &self.whoosh,
        };
        play_sound(s, PlaySoundParams { looped: false, volume: vol });
    }
}
