//! Sons synthétisés au démarrage (aucun fichier audio) : des WAV générés en mémoire.
//!
//! Chaque univers a son timbre (forme d'onde, hauteur, brillance) : la pose d'une pièce y sonne
//! différemment, et chaque pièce posée monte d'un degré de la gamme.

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

const RATE: u32 = 22050;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Cross,
    Erase,
    Wrong,
    Win,
    Lose,
    Click,
    Unlock,
    Hint,
    Tick,
}

/// Le timbre d'un univers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timbre {
    /// 0 : sinus doux, 1 : triangle, 2 : carré feutré, 3 : cloche (FM).
    pub wave: u8,
    /// Note de base (Hz) de la gamme des pièces.
    pub base: f32,
    /// Durée d'une note de pièce (s).
    pub dur: f32,
}

pub struct Audio {
    sounds: Vec<(Sfx, Sound)>,
    /// Notes de pose, par univers : une gamme de 12 degrés.
    scales: Vec<Vec<Sound>>,
    pub enabled: bool,
}

impl Audio {
    pub fn silent() -> Audio {
        Audio { sounds: Vec::new(), scales: Vec::new(), enabled: false }
    }

    pub async fn load(timbres: Vec<Timbre>) -> Audio {
        let mut sounds = Vec::new();
        for (kind, samples) in [
            (Sfx::Cross, synth_tap(1500.0, 0.035, 0.25)),
            (Sfx::Erase, synth_tap(900.0, 0.04, 0.2)),
            (Sfx::Wrong, synth_wrong()),
            (Sfx::Win, synth_win()),
            (Sfx::Lose, synth_lose()),
            (Sfx::Click, synth_tap(1200.0, 0.05, 0.3)),
            (Sfx::Unlock, synth_unlock()),
            (Sfx::Hint, synth_hint()),
            (Sfx::Tick, synth_tap(2400.0, 0.02, 0.18)),
        ] {
            if let Ok(s) = load_sound_from_bytes(&wav(&samples)).await {
                sounds.push((kind, s));
            }
        }
        let mut scales = Vec::new();
        for t in &timbres {
            let mut v = Vec::new();
            // Gamme pentatonique majeure : toutes les notes vont bien ensemble.
            let steps = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26];
            for &st in &steps {
                let f = t.base * 2f32.powf(st as f32 / 12.0);
                if let Ok(s) = load_sound_from_bytes(&wav(&synth_note(*t, f))).await {
                    v.push(s);
                }
            }
            scales.push(v);
        }
        Audio { sounds, scales, enabled: true }
    }

    pub fn play(&self, kind: Sfx) {
        self.play_vol(kind, 1.0);
    }

    pub fn play_vol(&self, kind: Sfx, volume: f32) {
        if !self.enabled {
            return;
        }
        if let Some((_, s)) = self.sounds.iter().find(|(k, _)| *k == kind) {
            play_sound(s, PlaySoundParams { looped: false, volume });
        }
    }

    /// La note de la `degree`-ième pièce posée, dans le timbre de l'univers `u`.
    pub fn place(&self, u: usize, degree: usize) {
        if !self.enabled {
            return;
        }
        if let Some(scale) = self.scales.get(u).or(self.scales.first()) {
            if !scale.is_empty() {
                play_sound(&scale[degree.min(scale.len() - 1)], PlaySoundParams { looped: false, volume: 0.7 });
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Synthèse
// ---------------------------------------------------------------------------------------------------

fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32000.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn n(secs: f32) -> usize {
    (secs * RATE as f32) as usize
}

const TAU: f32 = std::f32::consts::TAU;

struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn env(t: f32, attack: f32, dur: f32) -> f32 {
    if t < attack {
        t / attack
    } else {
        (1.0 - (t - attack) / (dur - attack).max(1e-4)).max(0.0).powf(1.8)
    }
}

fn tri(p: f32) -> f32 {
    4.0 * (p.fract() - 0.5).abs() - 1.0
}

fn soft_sq(p: f32) -> f32 {
    // Carré arrondi : moins agressif qu'un vrai carré.
    ((p * TAU).sin() * 3.0).tanh()
}

fn synth_note(t: Timbre, f: f32) -> Vec<f32> {
    let dur = t.dur;
    let mut ph = 0.0f32;
    let mut ph_m = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let tt = i as f32 / RATE as f32;
            ph += f / RATE as f32;
            ph_m += f * 3.5 / RATE as f32;
            let s = match t.wave {
                0 => (ph * TAU).sin() + 0.25 * (ph * 2.0 * TAU).sin(),
                1 => tri(ph),
                2 => 0.6 * soft_sq(ph),
                _ => {
                    // Cloche : modulation de fréquence qui s'éteint.
                    let idx = 2.2 * (-tt * 9.0).exp();
                    (ph * TAU + idx * (ph_m * TAU).sin()).sin()
                }
            };
            s * env(tt, 0.004, dur) * 0.45
        })
        .collect()
}

fn synth_tap(f: f32, dur: f32, vol: f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            ph += f * (1.0 - 0.3 * t / dur) / RATE as f32;
            (ph * TAU).sin() * env(t, 0.002, dur) * vol
        })
        .collect()
}

fn synth_wrong() -> Vec<f32> {
    let dur = 0.26;
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    let mut noise = Noise(99);
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let f = 180.0 - 60.0 * (t / dur);
            ph += f / RATE as f32;
            let raw = soft_sq(ph) + 0.15 * noise.next();
            lp += (raw - lp) * 0.3;
            lp * env(t, 0.005, dur) * 0.4
        })
        .collect()
}

fn notes(seq: &[(f32, f32)], note_dur: f32, vol: f32) -> Vec<f32> {
    let mut out = Vec::new();
    for &(f, d) in seq {
        let dur = note_dur * d;
        let mut ph = 0.0f32;
        let mut ph2 = 0.0f32;
        for i in 0..n(dur) {
            let t = i as f32 / RATE as f32;
            ph += f / RATE as f32;
            ph2 += f * 2.003 / RATE as f32;
            out.push(((ph * TAU).sin() * 0.7 + tri(ph2) * 0.2) * env(t, 0.006, dur) * vol);
        }
    }
    out
}

fn synth_win() -> Vec<f32> {
    let c = 523.25;
    notes(&[(c, 1.0), (c * 1.25, 1.0), (c * 1.5, 1.0), (c * 2.0, 1.0), (c * 1.5, 0.8), (c * 2.0, 3.0)], 0.1, 0.5)
}

fn synth_lose() -> Vec<f32> {
    let c = 392.0;
    notes(&[(c, 1.5), (c * 0.89, 1.5), (c * 0.75, 4.0)], 0.14, 0.4)
}

fn synth_unlock() -> Vec<f32> {
    let c = 659.25;
    notes(&[(c, 1.0), (c * 1.335, 1.0), (c * 1.682, 1.0), (c * 2.0, 2.5)], 0.075, 0.45)
}

fn synth_hint() -> Vec<f32> {
    let c = 880.0;
    notes(&[(c, 1.0), (c * 1.5, 2.0)], 0.09, 0.3)
}
