//! Sons synthétisés au démarrage (aucun fichier audio) : des WAV générés en mémoire.
//!
//! Chaque univers a son timbre (forme d'onde, hauteur, brillance) : la pose d'une pièce y sonne
//! différemment, et chaque pièce posée monte d'un degré de la gamme.

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use std::cell::Cell;

const RATE: u32 = 22050;

/// Le volume des effets à chaque cran du réglage (0 à 3) : coupé, -14 dB, -7 dB, plein. En tiers, le premier cran
/// n'était qu'à 9,5 dB du plein (« effets sonores à 1 est déjà trop fort », retour du 24/12/2026) ; à -20 dB, on
/// n'entendait plus la croix.
pub const GAINS_EFFETS: [f32; 4] = [0.0, 0.2, 0.447, 1.0];
/// Le volume d'une note de pièce, effets au plein.
const VOLUME_PIECE: f32 = 0.7;
/// Le volume d'un tic du glissé, effets au plein.
const VOLUME_TIC: f32 = 0.6;
/// La gamme des pièces, en demi-tons : pentatonique, sur trois octaves.
const GAMME: [u8; 15] = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26, 28, 31, 33];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// Une croix posée.
    Cross,
    /// Une croix enlevée : la même goutte, à l'envers.
    Uncross,
    /// Reniflement du hérisson (victoire du Pré).
    Sniff,
    /// Une étoile qui s'affiche.
    Star,
    Erase,
    Wrong,
    Win,
    Lose,
    Click,
    Unlock,
    Hint,
    Tick,
    /// La mascletà des Fallas (14:00, du 1er au 19 mars) : une salve de pétards de 2 s, de plus en plus
    /// serrée, au volume des effets.
    Mascleta,
    /// « Toca madera » : deux coups sur du bois.
    Knock,
    /// Un secret trouvé : un accord, puis le déclic d'une serrure.
    Secret,
    /// Le rideau d'un tableau qui s'ouvre : un froissement de velours, d'un peu plus d'une seconde.
    Rideau,
}

/// Le timbre d'un univers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timbre {
    /// 0 : sinus doux, 1 : triangle, 2 : carré feutré, 3 : cloche (FM), 4 : corde pincée boisée
    /// (Karplus-Strong), 5 : marimba (Atelier), 6 : bip FM (Flotte), 7 : bloc de bois (Jardin).
    pub wave: u8,
    /// Note de base (Hz) de la gamme des pièces.
    pub base: f32,
    /// Durée d'une note de pièce (s).
    pub dur: f32,
}

pub struct Audio {
    sounds: Vec<(Sfx, Sound)>,
    /// Notes de pose, par univers : 15 notes pentatoniques sur trois octaves.
    scales: Vec<Vec<Sound>>,
    /// Tics du glissé, de plus en plus aigus (7 crans).
    ticks: Vec<Sound>,
    /// Le son de pose équipé (v1.3) : (onde, univers, ses 15 notes), synthétisé à la demande.
    pub alt: Option<(u8, usize, Vec<Sound>)>,
    /// La musique d'ambiance de l'univers en cours (v1.3), chargée à la demande, et son volume (0 : éteinte).
    pub ambient: Option<AmbientBank>,
    pub amb: f32,
    pub enabled: bool,
    /// Le volume des effets, de 0 à 1 ; les tics et les notes des pièces le suivent (24/12/2026).
    pub fx: f32,
}

impl Audio {
    pub fn silent() -> Audio {
        Audio {
            sounds: Vec::new(), scales: Vec::new(), ticks: Vec::new(), alt: None, ambient: None, amb: 0.0, enabled: false, fx: 1.0,
        }
    }

    pub async fn load(timbres: Vec<Timbre>) -> Audio {
        let mut sounds = Vec::new();
        for (kind, samples) in [
            (Sfx::Cross, synth_croix()),
            (Sfx::Uncross, synth_drop(LA5, LA4, 0.085, 0.1360)),
            (Sfx::Sniff, synth_sniff()),
            (Sfx::Star, synth_star()),
            (Sfx::Erase, synth_tap(900.0, 0.04, 0.2)),
            (Sfx::Wrong, synth_wrong()),
            (Sfx::Win, synth_win()),
            (Sfx::Lose, synth_lose()),
            (Sfx::Click, synth_clic()),
            (Sfx::Unlock, synth_unlock()),
            (Sfx::Hint, synth_hint()),
            (Sfx::Tick, synth_tap(2400.0, 0.02, 0.18)),
            (Sfx::Mascleta, synth_mascleta()),
            (Sfx::Knock, synth_knock()),
            (Sfx::Secret, synth_secret()),
            (Sfx::Rideau, synth_rideau()),
        ] {
            if let Ok(s) = load_sound_from_bytes(&wav(&samples)).await {
                sounds.push((kind, s));
            }
        }
        let mut scales = Vec::new();
        for t in &timbres {
            scales.push(scale(*t).await);
        }
        let mut ticks = Vec::new();
        for k in 0..7 {
            if let Ok(snd) = load_sound_from_bytes(&wav(&synth_tic(k))).await {
                ticks.push(snd);
            }
        }
        Audio {
            sounds, scales, ticks, alt: None, ambient: None, amb: 0.0, enabled: true, fx: 1.0,
        }
    }

    /// Reprend le son et le volume des effets de la sauvegarde (crans baissés : 0 plein, 3 coupé).
    pub fn configure(&mut self, on: bool, fx_down: u8) {
        self.enabled = on;
        self.fx = GAINS_EFFETS[3 - fx_down.min(3) as usize];
    }

    pub fn play(&self, kind: Sfx) {
        self.play_vol(kind, 1.0);
    }

    /// Les sons sont synthétisés et chargés (au lancement, `Audio::silent` les attend quelques images).
    pub fn ready(&self) -> bool {
        !self.sounds.is_empty()
    }

    /// Une croix enlevée : la goutte à l'envers.
    pub fn uncross(&self) {
        self.play(Sfx::Uncross);
    }

    pub fn play_vol(&self, kind: Sfx, volume: f32) {
        if !self.enabled || self.fx <= 0.0 {
            return;
        }
        if let Some((_, s)) = self.sounds.iter().find(|(k, _)| *k == kind) {
            play_sound(s, PlaySoundParams { looped: false, volume: volume * self.fx });
        }
    }

    /// Lance ce que la musique d'une partie joue à cette image.
    pub fn musique(&self, image: &regions::ambiance::Image) {
        if let Some(f) = image.fondu {
            self.ambient_fade(f);
        }
        for &(idx, volume) in &image.notes {
            self.ambient_note(idx, volume);
        }
        if let Some(v) = image.pouls {
            self.ambient_pulse(v);
        }
    }

    /// Une note de la musique d'ambiance (`idx` dans sa banque), à `volume` (déjà réglé par la montée).
    pub fn ambient_note(&self, idx: usize, volume: f32) {
        let v = (volume * self.amb).clamp(0.0, 1.0);
        if !self.enabled || v <= 1e-4 {
            return;
        }
        if let Some(b) = self.ambient.as_ref() {
            if let Some(Some(s)) = b.notes.get(idx) {
                play_sound(s, PlaySoundParams { looped: false, volume: v });
                b.vols[idx].set(v);
                b.live.set(true);
            }
        }
    }

    /// Une mesure du pouls de l'ambiance.
    pub fn ambient_pulse(&self, volume: f32) {
        let v = (volume * self.amb).clamp(0.0, 1.0);
        if !self.enabled || v <= 1e-4 {
            return;
        }
        if let Some(b) = self.ambient.as_ref() {
            if let Some(s) = b.pulse.as_ref() {
                play_sound(s, PlaySoundParams { looped: false, volume: v });
                b.vols[b.notes.len()].set(v);
                b.live.set(true);
            }
        }
    }

    /// Le fond de l'ambiance qui joue encore (bourdons, textures, pouls : des sons de 3 à 8 s) passe à `f` de
    /// son volume : le fondu de la pause et de la fin d'une grille. À 0, il se tait. Les notes de la voix (le
    /// bouquet de la victoire) ne sont pas touchées.
    pub fn ambient_fade(&self, f: f32) {
        use regions::ambiance::{INDICE_TEXTURE_DEBUT, INDICE_VOIX1_DEBUT};
        let Some(b) = self.ambient.as_ref() else { return };
        let fond = (0..b.notes.len()).filter(|&i| i < INDICE_VOIX1_DEBUT || i >= INDICE_TEXTURE_DEBUT);
        let sons = fond.filter_map(|i| b.notes[i].as_ref().map(|s| (s, i))).chain(b.pulse.as_ref().map(|s| (s, b.notes.len())));
        for (s, i) in sons {
            if f <= 0.0 {
                stop_sound(s);
            } else {
                set_sound_volume(s, b.vols[i].get() * f);
            }
        }
    }

    /// Les notes de la voix qui sonnent encore passent à `f` de leur volume ; à 0, elles se taisent (un extrait des
    /// réglages en remplace un autre, au nouveau volume).
    pub fn ambient_voix_fade(&self, f: f32) {
        use regions::ambiance::{INDICE_TEXTURE_DEBUT, INDICE_VOIX1_DEBUT};
        let Some(b) = self.ambient.as_ref() else { return };
        for (s, vol) in b.notes.iter().zip(&b.vols).take(INDICE_TEXTURE_DEBUT).skip(INDICE_VOIX1_DEBUT) {
            match s {
                Some(s) if f <= 0.0 => stop_sound(s),
                Some(s) => set_sound_volume(s, vol.get() * f),
                None => {}
            }
        }
    }

    /// Toute l'ambiance se tait (on a quitté la grille).
    pub fn ambient_stop(&self) {
        let Some(b) = self.ambient.as_ref() else { return };
        if b.live.replace(false) {
            for s in b.notes.iter().flatten().chain(b.pulse.as_ref()) {
                stop_sound(s);
            }
        }
    }

    /// Tic du glissé : `step` monte d'un cran par case (7 crans au plus).
    pub fn tick(&self, step: usize) {
        if self.enabled && self.fx > 0.0 && !self.ticks.is_empty() {
            play_sound(&self.ticks[step.min(self.ticks.len() - 1)], PlaySoundParams { looped: false, volume: VOLUME_TIC * self.fx });
        }
    }

    /// La note de la ligne `degree` (chaque ligne a sa note), dans le timbre de l'univers `u`, au volume des effets :
    /// une pièce posée, l'air de fin de grille, les notes des boîtes.
    pub fn place(&self, u: usize, degree: usize) {
        if !self.enabled || self.fx <= 0.0 {
            return;
        }
        // Le son de pose équipé, s'il est prêt pour cet univers (sinon le timbre de l'univers).
        let alt = self.alt.as_ref().filter(|(_, au, s)| *au == u && !s.is_empty()).map(|(_, _, s)| s);
        if let Some(scale) = alt.or(self.scales.get(u)).or(self.scales.first()) {
            if !scale.is_empty() {
                play_sound(&scale[degree.min(scale.len() - 1)], PlaySoundParams { looped: false, volume: VOLUME_PIECE * self.fx });
            }
        }
    }
}

/// La banque de la musique d'ambiance d'un univers (`regions::ambiance`), en sons prêts à jouer.
pub struct AmbientBank {
    pub universe: usize,
    pub soir: bool,
    /// La musique de base (accordée sur l'univers), ou rien pour la musique propre de l'univers.
    pub base: Option<regions::ambiance::Base>,
    /// Les sons de la banque, à leur indice (un son qui n'a pas pu se charger laisse sa place vide).
    pub notes: Vec<Option<Sound>>,
    pub pulse: Option<Sound>,
    pub bouquet: [usize; 3],
    /// Le dernier volume donné à chaque son (le pouls en dernier), pour les fondus.
    vols: Vec<Cell<f32>>,
    /// Un son a joué depuis le dernier silence.
    live: Cell<bool>,
}

/// Synthétise et charge la banque d'ambiance d'un univers (ou la musique de base `base`, accordée sur lui), et
/// son pouls (en tâche de fond).
pub async fn ambient_bank(universe: usize, soir: bool, base: Option<regions::ambiance::Base>) -> AmbientBank {
    use regions::ambiance::{bouquet, figure_pouls, FabriqueBase, FabriqueUnivers, Univers, GRANDEUR_CHOISIE};
    let u = Univers::TOUS[universe.min(3)];
    // Synthétisée d'un bloc, la banque figerait l'image (jusqu'à 0,2 s en wasm) : un son par image.
    let b = match base {
        Some(base) => {
            let mut f = FabriqueBase::nouvelle(base, u, GRANDEUR_CHOISIE);
            while f.suivant() {
                macroquad::window::next_frame().await;
            }
            f.banque()
        }
        None => {
            let mut f = FabriqueUnivers::nouvelle(u, soir);
            while f.suivant() {
                macroquad::window::next_frame().await;
            }
            f.banque()
        }
    };
    let mut notes = Vec::new();
    for e in &b.echantillons {
        notes.push(load_sound_from_bytes(&wav(e)).await.ok());
        // Un son par image : le chargement ne fige pas l'écran.
        macroquad::window::next_frame().await;
    }
    let pulse = load_sound_from_bytes(&wav(&figure_pouls(b.base_hz))).await.ok();
    let vols = (0..=notes.len()).map(|_| Cell::new(0.0)).collect();
    AmbientBank { universe, soir, base, notes, pulse, bouquet: bouquet(&b), vols, live: Cell::new(false) }
}

/// Les 15 notes des poses dans le timbre `t` : la gamme pentatonique majeure sur trois octaves (toutes les
/// notes vont bien ensemble). Pour l'univers, ou pour un son de pose équipé (son onde, la note de l'univers).
pub async fn scale(t: Timbre) -> Vec<Sound> {
    let mut v = Vec::new();
    for st in GAMME {
        let f = t.base * 2f32.powf(st as f32 / 12.0);
        if let Ok(s) = load_sound_from_bytes(&wav(&synth_note(t, f))).await {
            v.push(s);
        }
        macroquad::window::next_frame().await;
    }
    v
}

// ---------------------------------------------------------------------------------------------------
// Synthèse
// ---------------------------------------------------------------------------------------------------

pub fn wav(samples: &[f32]) -> Vec<u8> {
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
    match t.wave {
        4 => return synth_pluck(f, t.dur),
        7 => return synth_wood(f, t.dur),
        _ => {}
    }
    let dur = t.dur;
    let mut ph = 0.0f32;
    let mut ph_m = 0.0f32;
    let mut ph2 = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let tt = i as f32 / RATE as f32;
            ph += f / RATE as f32;
            ph_m += f * 3.5 / RATE as f32;
            ph2 += f * 2.0 / RATE as f32;
            let s = match t.wave {
                0 => (ph * TAU).sin() + 0.25 * (ph * 2.0 * TAU).sin(),
                1 => tri(ph),
                2 => 0.6 * soft_sq(ph),
                5 => {
                    // Marimba : fondamental, et partiel × 4 à −12 dB qui s'éteint plus vite.
                    (ph * TAU).sin() + 0.25 * (ph * 4.0 * TAU).sin() * (-tt * 14.0).exp()
                }
                6 => {
                    // Bip FM : porteuse sinus, modulante au double, indice de 1,5 à 0 en 150 ms.
                    let idx = 1.5 * (1.0 - tt / 0.15).max(0.0);
                    (ph * TAU + idx * (ph2 * TAU).sin()).sin()
                }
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

/// Clic d'un bouton, au niveau de la croix (24/12/2026 : il était 11 dB au-dessus d'elle, puis les deux ont pris 6 dB).
fn synth_clic() -> Vec<f32> {
    synth_tap(1200.0, 0.05, 0.168)
}

/// Tic du glissé, au cran `k` (0 à 6) : il monte d'un ton à chaque cran.
fn synth_tic(k: usize) -> Vec<f32> {
    synth_tap(1100.0 * 2f32.powf(k as f32 * 2.0 / 12.0), 0.03, 0.44)
}

/// Erreur : petit glissando de 900 à 600 Hz en 120 ms.
fn synth_wrong() -> Vec<f32> {
    let dur = 0.12;
    let mut ph = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let f = 900.0 - 300.0 * (t / dur);
            ph += f / RATE as f32;
            (tri(ph) * 0.8 + (ph * TAU).sin() * 0.2) * env(t, 0.004, dur) * 0.4
        })
        .collect()
}

/// Corde pincée boisée (Karplus-Strong) : un bruit de 8 ms dans une ligne à retard filtrée.
fn synth_pluck(f: f32, dur: f32) -> Vec<f32> {
    let len = ((RATE as f32 / f).round() as usize).max(2);
    let mut noise = Noise(1234 + f as u32);
    let mut buf: Vec<f32> = (0..len).map(|i| if i < n(0.008).max(len) { noise.next() } else { 0.0 }).collect();
    // Amortissement : la note s'éteint en `dur` environ.
    let decay = (0.001f32).powf(1.0 / (dur * f)).min(0.9995);
    let mut out = Vec::with_capacity(n(dur));
    let mut idx = 0;
    let mut lp = 0.0f32;
    for i in 0..n(dur) {
        let a = buf[idx];
        let b = buf[(idx + 1) % len];
        let v = 0.5 * (a + b) * decay;
        buf[idx] = v;
        idx = (idx + 1) % len;
        // Un peu de corps boisé : passe-bas doux.
        lp += (a - lp) * 0.6;
        let t = i as f32 / RATE as f32;
        let fade = if t > dur - 0.03 { ((dur - t) / 0.03).max(0.0) } else { 1.0 };
        out.push(lp * 0.55 * fade);
    }
    out
}

/// Bloc de bois (Jardin) : un coup de bruit de 60 ms dans un passe-bande résonant (Q 8) à deux fois la
/// note, plus la note en sinus, vite éteinte. Pour la note 450 Hz : bande à 900 Hz (verdict §3.4).
fn synth_wood(f: f32, dur: f32) -> Vec<f32> {
    let fc = (2.0 * f).min(RATE as f32 * 0.4);
    let q = 8.0;
    let w0 = TAU * fc / RATE as f32;
    let al = w0.sin() / (2.0 * q);
    let (a0, a1, a2) = (1.0 + al, -2.0 * w0.cos(), 1.0 - al);
    let (b0, b2) = (al / a0, -al / a0);
    let (a1, a2) = (a1 / a0, a2 / a0);
    // Le passe-bande ne garde qu'une part du bruit, proportionnelle à sa largeur : on la compense.
    let gain = 0.22 / ((fc / q) / (RATE as f32 * 0.5)).sqrt();
    let mut noise = Noise(4321 + f as u32);
    let (mut x1, mut x2, mut y1, mut y2) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut ph = 0.0f32;
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let x = if t < 0.06 { noise.next() * (1.0 - t / 0.06) } else { 0.0 };
            let y = b0 * x + b2 * x2 - a1 * y1 - a2 * y2;
            (x2, x1) = (x1, x);
            (y2, y1) = (y1, y);
            ph += f / RATE as f32;
            let body = (ph * TAU).sin() * (-t / 0.035).exp();
            let fade = if t > dur - 0.01 { ((dur - t) / 0.01).max(0.0) } else { 1.0 };
            ((y * gain).clamp(-0.6, 0.6) + 0.4 * body) * fade
        })
        .collect()
}

/// Mascletà : 2 s de pétards (un coup sourd et un claquement de bruit chacun), de plus en plus serrés,
/// jusqu'au « terratrèmol » final.
fn synth_mascleta() -> Vec<f32> {
    let total = n(2.1);
    let mut out = vec![0.0f32; total];
    let mut at = 0.0f32;
    let mut k = 0u32;
    while at < 1.9 {
        let start = n(at);
        // Un coup sourd (sinus de 70 à 40 Hz, 140 ms) et un claquement (bruit de 400 Hz à 3 kHz, 70 ms).
        let thump_d = 0.14;
        let mut ph = 0.0f32;
        for i in 0..n(thump_d) {
            let t = i as f32 / RATE as f32;
            ph += (70.0 - 30.0 * t / thump_d) / RATE as f32;
            if let Some(o) = out.get_mut(start + i) {
                *o += (ph * TAU).sin() * env(t, 0.002, thump_d) * 0.55;
            }
        }
        for (i, v) in band_noise(900 + k * 7, 400.0, 3000.0, 0.07, 1.3).into_iter().enumerate() {
            if let Some(o) = out.get_mut(start + i) {
                *o += v;
            }
        }
        // L'écart entre deux coups passe de 0,28 s à 0,05 s.
        let gap = 0.05 + 0.23 * (1.0 - at / 1.9).powf(1.6);
        let jitter = ((k.wrapping_mul(2_654_435_761) >> 20) % 100) as f32 / 100.0 * 0.03;
        at += gap + jitter;
        k += 1;
    }
    // Pas de saturation : la somme est adoucie, puis la queue s'éteint.
    let len = out.len();
    for (i, o) in out.iter_mut().enumerate() {
        let fade = if i + n(0.1) > len { (len - i) as f32 / n(0.1) as f32 } else { 1.0 };
        *o = (*o * 0.9).tanh() * fade;
    }
    out
}

/// Un secret : un accord de do majeur en cloches douces (0,7 s), puis le déclic d'une serrure.
fn synth_secret() -> Vec<f32> {
    let dur = 0.9;
    let freqs = [523.25f32, 659.25, 783.99, 1046.5];
    let mut out: Vec<f32> = (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let mut v = 0.0;
            for (k, &f) in freqs.iter().enumerate() {
                // Les notes s'égrènent (40 ms d'écart), puis tiennent ensemble.
                let tk = t - k as f32 * 0.04;
                if tk > 0.0 {
                    v += (TAU * f * tk).sin() * (-tk / 0.35).exp() * (1.0 - (-tk / 0.004).exp());
                }
            }
            v * 0.16
        })
        .collect();
    for (i, v) in synth_tap(2600.0, 0.025, 0.3).into_iter().chain(std::iter::repeat(0.0).take(n(0.03))).chain(synth_tap(1700.0, 0.03, 0.35)).enumerate() {
        if let Some(o) = out.get_mut(n(0.6) + i) {
            *o += v;
        }
    }
    // Un fondu de 40 ms à la fin (pas de clic).
    let len = out.len();
    for (i, o) in out.iter_mut().enumerate() {
        if i + n(0.04) > len {
            *o *= (len - i) as f32 / n(0.04) as f32;
        }
    }
    out
}

/// « Toca madera » : deux coups secs sur du bois, à 120 ms d'écart.
fn synth_knock() -> Vec<f32> {
    let mut v = synth_wood(380.0, 0.09);
    v.extend(std::iter::repeat(0.0).take(n(0.03)));
    v.extend(synth_wood(360.0, 0.09));
    v
}

/// Bruit filtré en passe-bande (deux filtres d'un pôle), enveloppe courte.
fn band_noise(seed: u32, lo: f32, hi: f32, dur: f32, vol: f32) -> Vec<f32> {
    let mut noise = Noise(seed);
    let a_hi = 1.0 - (-TAU * hi / RATE as f32).exp();
    let a_lo = 1.0 - (-TAU * lo / RATE as f32).exp();
    let (mut lp1, mut lp2) = (0.0f32, 0.0f32);
    (0..n(dur))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let x = noise.next();
            lp1 += (x - lp1) * a_hi;
            lp2 += (lp1 - lp2) * a_lo;
            (lp1 - lp2) * env(t, 0.004, dur) * vol
        })
        .collect()
}

/// Les deux hauteurs de la croix : la, commun aux gammes de tous les univers. Elle s'entend juste avant chaque
/// note de pose.
const LA4: f32 = 440.0;
const LA5: f32 = 880.0;

/// Croix : une goutte feutrée, un sinus seul qui glisse de `de` à `a` en 45 ms. Douce par construction : attaque
/// en cosinus de 12 ms, fin en cosinus jusqu'à zéro (sans claquer), et moins de 100 ms.
fn synth_drop(de: f32, a: f32, dur: f32, gain: f32) -> Vec<f32> {
    use std::f32::consts::TAU;
    const ATTAQUE: f32 = 0.012;
    let rate = RATE as f32;
    let mut ph = 0.0f32;
    (0..(dur * rate) as usize)
        .map(|i| {
            let t = i as f32 / rate;
            let x = (t / 0.045).min(1.0);
            let x = x * x * (3.0 - 2.0 * x);
            ph = (ph + de * (a / de).powf(x) / rate).fract();
            let montee = if t < ATTAQUE { 0.5 - 0.5 * (TAU * 0.5 * t / ATTAQUE).cos() } else { 1.0 };
            let chute = if t < ATTAQUE { 1.0 } else { (-(t - ATTAQUE) / 0.030).exp() };
            let reste = ((dur - t) / 0.025).clamp(0.0, 1.0);
            (ph * TAU).sin() * (montee * chute * (0.5 - 0.5 * (TAU * 0.5 * reste).cos())) * gain
        })
        .collect()
}

/// La croix posée : la « Goutte », choisie par le propriétaire parmi quatre sons, au niveau de l'essai
/// n° 6 (24/12/2026). Une octave qui monte, de la à la : la note est dans la gamme de tous les univers.
fn synth_croix() -> Vec<f32> {
    synth_drop(LA4, LA5, 0.095, 0.1860)
}

/// Reniflement : deux bouffées de bruit autour de 3 kHz, 50 ms chacune.
fn synth_sniff() -> Vec<f32> {
    let mut v = band_noise(31, 2400.0, 3600.0, 0.05, 1.4);
    v.extend(std::iter::repeat(0.0).take(n(0.04)));
    v.extend(band_noise(32, 2400.0, 3600.0, 0.05, 1.4));
    v
}

fn synth_star() -> Vec<f32> {
    let c = 1046.5;
    notes(&[(c, 1.0), (c * 1.5, 2.5)], 0.06, 0.35)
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

/// Le velours : un souffle sans attaque, qui monte puis retombe, et le petit frottement des plis.
fn synth_rideau() -> Vec<f32> {
    use std::f32::consts::{PI, TAU};
    const DUR: f32 = 1.35;
    let mut bruit = Noise(0x5E1D_A7E5);
    let (mut lp1, mut lp2) = (0.0f32, 0.0f32);
    (0..n(DUR))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let k = t / DUR;
            // La coupure suit le geste : sourde, plus claire au milieu, sourde à la fin.
            let gonfle = (PI * k.powf(0.8)).sin().max(0.0);
            let coupure = |hz: f32| 1.0 - (-TAU * hz / RATE as f32).exp();
            lp1 += (bruit.next() - lp1) * coupure(700.0 + 1500.0 * gonfle);
            lp2 += (lp1 - lp2) * coupure(320.0);
            let plis = 1.0 + 0.28 * (TAU * (7.0 * t - 1.6 * t * t)).sin();
            (lp1 - lp2) * gonfle.powi(2) * plis * 0.2
        })
        .collect()
}

fn synth_unlock() -> Vec<f32> {
    let c = 659.25;
    notes(&[(c, 1.0), (c * 1.335, 1.0), (c * 1.682, 1.0), (c * 2.0, 2.5)], 0.075, 0.45)
}

fn synth_hint() -> Vec<f32> {
    let c = 880.0;
    notes(&[(c, 1.0), (c * 1.5, 2.0)], 0.09, 0.3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use regions::ambiance::*;

    fn db(v: f32) -> f32 {
        20.0 * v.log10()
    }

    /// Les crans des effets, et le clic : au niveau de la croix, et au 1er cran 9 dB au moins sous celui de l'essai
    /// n° 4 (amplitude 0,3, au tiers du volume), que le propriétaire trouvait trop fort.
    #[test]
    fn les_crans_des_effets() {
        assert!(GAINS_EFFETS[0] == 0.0 && GAINS_EFFETS[3] == 1.0);
        assert!((db(GAINS_EFFETS[1]) + 14.0).abs() < 0.5 && (db(GAINS_EFFETS[2]) + 7.0).abs() < 0.5);
        let clic = niveau_entendu(&synth_clic());
        let n4 = niveau_entendu(&synth_tap(1200.0, 0.05, 0.3)) + db(1.0 / 3.0);
        assert!(clic + db(GAINS_EFFETS[1]) < n4 - 9.0, "le clic au 1er cran : {:.1} dB, {n4:.1} dans le n° 4", clic + db(GAINS_EFFETS[1]));
        assert!((clic - niveau_entendu(&synth_croix())).abs() < 1.5);
    }

    /// Le rideau est doux : ni claquement au début ni à la fin, et pas plus fort que l'étoile.
    #[test]
    fn le_rideau_est_doux() {
        let (r, e) = (synth_rideau(), synth_star());
        assert!(r[..n(0.02)].iter().chain(&r[r.len() - n(0.02)..]).all(|x| x.abs() < 0.01));
        let (r, e) = (niveau_entendu(&r), niveau_entendu(&e));
        assert!(r < e && r > e - 14.0, "le rideau : {r:.1} dB, l'étoile : {e:.1}");
    }

    /// Ce que l'oreille entend (retour du 24/12/2026 : « Musique à 1 et effets à 3, la musique est trop forte, et on
    /// entend à peine les effets ») : au milieu d'une partie, effets au plein, la croix passe de 8 dB au moins devant la
    /// musique au 1er cran, et de 3 dB au 2e. Son niveau seul, contre le plus fort de la musique pendant 150 ms.
    #[test]
    fn la_croix_s_entend_devant_la_musique() {
        const DT: f32 = 1.0 / 60.0;
        let croix = niveau_entendu(&synth_croix());
        for base in [Some(BASE_CHOISIE), None] {
            for u in Univers::TOUS {
                let b = base.map_or_else(|| Banque::pour(u, false), |x| Banque::de_base(x, u));
                let pouls = figure_pouls(b.base_hz);
                let mut ecarts = Vec::new();
                for graine in 1..=6u32 {
                    let mut m = Musique::new(base.map_or_else(|| Sequenceur::pour(u, false, graine), |x| Sequenceur::de_base(x, u, graine)), graine);
                    let (mut mix, mut faites) = (vec![0.0f32; n(46.0)], 0u32);
                    for i in 0..(40.0 / DT) as usize {
                        let t = i as f32 * DT;
                        if faites < 5 && t >= 7.0 * (faites + 1) as f32 {
                            m.seq.on_pose(faites as usize * 3 % 9);
                            faites += 1;
                        }
                        let image = m.image(DT, Partie { geste: t > 2.0, poses: faites, total: 6, secs: t, t, prete: true, ..Default::default() });
                        let notes = image.notes.iter().map(|&(e, v)| (&b.echantillons[e], v));
                        for (son, v) in notes.chain(image.pouls.map(|v| (&pouls, v))) {
                            for (o, x) in mix[n(t)..].iter_mut().zip(son) {
                                *o += x * v;
                            }
                        }
                    }
                    let courbe = courbe_entendue(&mix);
                    // Une croix toutes les 0,7 s, du milieu de la partie.
                    ecarts.extend((0..36).map(|k| n(10.0 + 0.7 * k as f32)).map(|d| croix - courbe[d..d + n(0.15)].iter().fold(-120.0f32, |a, x| a.max(*x))));
                }
                ecarts.sort_by(f32::total_cmp);
                let milieu = ecarts[ecarts.len() / 2];
                for (cran, voulu) in [(1, 8.0), (2, 3.0)] {
                    let e = milieu - db(GAINS_CRANS[cran]);
                    assert!(e >= voulu, "{base:?} {u:?}, musique à {cran} : la croix à {e:+.1} dB de la musique");
                }
            }
        }
    }

    /// Le pire cas, tout à 3 crans : la musique à son sommet, le pouls, une pièce et une croix ensemble, un glissé
    /// aussitôt après, puis la fête (la mélodie des colonnes, le bouquet, le reniflement, les étoiles, un secret).
    /// Le mélangeur additionne sans limiteur : au-dessus de 1, il sature.
    #[test]
    fn rien_ne_sature_tout_ensemble() {
        const FIN: f32 = 45.0;
        const DT: f32 = 1.0 / 60.0;
        let degres = [0, 2, 4, 7, 9, 12, 14, 16];
        for base in [Some(BASE_CHOISIE), None] {
            for (k, u) in Univers::TOUS.into_iter().enumerate() {
                let b = base.map_or_else(|| Banque::pour(u, false), |x| Banque::de_base(x, u));
                let pouls = figure_pouls(b.base_hz);
                let timbre = crate::univers::UNIVERSES[k].timbre;
                let notes: Vec<Vec<f32>> = degres.iter().map(|d| synth_note(timbre, timbre.base * 2f32.powf(*d as f32 / 12.0))).collect();
                let (croix, reniflement, etoile, secret) = (synth_croix(), synth_sniff(), synth_star(), synth_secret());
                let tics: Vec<Vec<f32>> = (0..7).map(synth_tic).collect();
                for graine in 1..=100u32 {
                    // Chaque son joué : son nom, son début, son volume, et s'il est du fond (bourdons, textures, pouls),
                    // qui s'éteint en 1,5 s à la fin.
                    let mut joues: Vec<(&str, &[f32], f32, f32, bool)> = Vec::new();
                    let seq = base.map_or_else(|| Sequenceur::pour(u, false, graine), |x| Sequenceur::de_base(x, u, graine));
                    let mut m = Musique::new(seq, graine);
                    let mut faites = 0u32;
                    for i in 0..=(FIN / DT).round() as usize {
                        let t = i as f32 * DT;
                        // La musique passe avant le toucher, comme dans le jeu : la dernière pièce finit la partie.
                        let image = m.image(DT, Partie { geste: true, poses: faites, total: 8, secs: t, t, prete: true, ..Default::default() });
                        for (e, v) in image.notes {
                            let voix = (INDICE_VOIX1_DEBUT..INDICE_TEXTURE_DEBUT).contains(&e);
                            joues.push((if voix { "voix" } else { "fond" }, &b.echantillons[e], t, v * GAINS_CRANS[3], !voix));
                        }
                        if let Some(v) = image.pouls {
                            joues.push(("pouls", &pouls, t, v * GAINS_CRANS[3], true));
                        }
                        if faites < 8 && t >= FIN - 21.0 + 3.0 * faites as f32 - 0.5 * DT {
                            m.seq.on_pose(faites as usize);
                            joues.push(("pièce", &notes[(faites * 3 + graine) as usize % 8], t, VOLUME_PIECE, false));
                            joues.push(("croix", &croix, t, 1.0, false));
                            joues.extend(tics.iter().enumerate().map(|(k, tic)| ("tic", &tic[..], t + 0.1 + k as f32 / 30.0, VOLUME_TIC, false)));
                            faites += 1;
                        }
                    }
                    assert_eq!(faites, 8);
                    joues.extend(bouquet(&b).into_iter().map(|e| ("bouquet", &b.echantillons[e][..], FIN, VOLUME_BOUQUET * GAINS_CRANS[3], false)));
                    joues.extend((0..8).map(|c| ("colonne", &notes[(c * 5 + graine as usize) % 8][..], FIN + 0.16 + 0.09 * c as f32, VOLUME_PIECE, false)));
                    joues.push(("reniflement", &reniflement, FIN + 1.03, 1.0, false));
                    joues.extend((0..3).map(|e| ("étoile", &etoile[..], FIN + 1.1 + 0.17 * e as f32, 1.0, false)));
                    joues.push(("secret", &secret, FIN + 1.7, 1.0, false));
                    assert!(joues.iter().all(|j| (0.0..=1.0).contains(&j.3)), "volumes bornés par le jeu");
                    let valeur = |&(_, son, t, vol, fond): &(&str, &[f32], f32, f32, bool), i: usize| {
                        let f = if fond { (1.0 - (i as f32 / RATE as f32 - FIN).max(0.0) / 1.5).max(0.0) } else { 1.0 };
                        i.checked_sub(n(t)).and_then(|k| son.get(k)).map_or(0.0, |v| v * vol * f)
                    };
                    let mut mix = vec![0.0f32; n(FIN + 6.0)];
                    for j in &joues {
                        for (i, o) in mix.iter_mut().enumerate().skip(n(j.2)).take(j.1.len()) {
                            *o += valeur(j, i);
                        }
                    }
                    let pire = (0..mix.len()).max_by(|a, b| mix[*a].abs().total_cmp(&mix[*b].abs())).unwrap();
                    if mix[pire].abs() >= 1.0 {
                        let qui: Vec<_> = joues.iter().map(|j| (j.0, j.2 - FIN, valeur(j, pire))).filter(|x| x.2.abs() > 0.03).collect();
                        panic!("{base:?} {u:?} graine {graine} : crête {:.2} à {:+.2} s, {qui:.2?}", mix[pire], pire as f32 / RATE as f32 - FIN);
                    }
                }
            }
        }
    }
}
