//! Les musiques de base candidates (retour du 6/12/2026), rendues en WAV pour les écouter hors du jeu.
//!
//! `cargo run --release --example audition_bases -- <dossier>` écrit, pour chaque candidate, une partie simulée
//! de 37 s au Pré : un premier geste à 1 s, 12 pièces posées (une toutes les 2,4 s, chacune avec sa note de
//! pose, la corde pincée du Pré), la victoire à 31 s (l'accord, puis la mélodie de la grille). La musique monte
//! comme dans `play.rs` : le bourdon au premier geste, la voix à la première pièce, le pouls au tiers, tout à
//! plein aux deux tiers. Les volumes sont ceux du jeu, « Ambiance » au 2e cran (sur 3). Il écrit aussi la
//! musique du Pré, pour comparer. Puis chaque musique seule (sans les poses, à plein, 35 s), plus forte, pour bien
//! l'entendre. Pour chaque musique, la graine est celle (parmi 30) qui laisse le moins de silence sur 35 s : en
//! partie, de longues pauses sont voulues, mais un extrait d'écoute ne doit pas tomber dessus.
//!
//! Rien de ce qui est écrit n'entre dans le dépôt.

use regions::ambiance::{
    bouquet, etage, figure_pouls, mesurer_audio, rendre_ambiance_seule, suivre_gain, Banque, Base, Pouls, Role, Sequenceur, Univers, FREQ_ECH,
    GAINS_ETAGES, GAIN_AMBIANCE, INDICE_TEXTURE_DEBUT, INDICE_VOIX1_DEBUT,
};
use std::path::Path;

const DUREE: f32 = 37.0;
const GESTE: f32 = 1.0;
const PREMIERE_POSE: f32 = 3.0;
const ECART_POSES: f32 = 2.4;
const POSES: u32 = 12;
const VICTOIRE: f32 = 31.0;
/// « Ambiance » au 2e cran sur 3 ; « Mélodie » à plein.
const AMB: f32 = 2.0 / 3.0;
const MELODIE: f32 = 1.0;

/// La corde pincée du Pré (`sfx.rs`, `synth_pluck`), recopiée : Karplus-Strong, 0,45 s.
fn corde_pincee(f: f32, dur: f32) -> Vec<f32> {
    let rate = FREQ_ECH as f32;
    let n = |s: f32| (s * rate) as usize;
    let len = ((rate / f).round() as usize).max(2);
    let mut graine = 1234u32 + f as u32;
    let mut bruit = || {
        graine ^= graine << 13;
        graine ^= graine >> 17;
        graine ^= graine << 5;
        (graine as f32 / u32::MAX as f32) * 2.0 - 1.0
    };
    let mut buf: Vec<f32> = (0..len).map(|i| if i < n(0.008).max(len) { bruit() } else { 0.0 }).collect();
    let decay = (0.001f32).powf(1.0 / (dur * f)).min(0.9995);
    let (mut out, mut idx, mut lp) = (Vec::with_capacity(n(dur)), 0usize, 0.0f32);
    for i in 0..n(dur) {
        let (a, b) = (buf[idx], buf[(idx + 1) % len]);
        buf[idx] = 0.5 * (a + b) * decay;
        idx = (idx + 1) % len;
        lp += (a - lp) * 0.6;
        let t = i as f32 / rate;
        let fade = if t > dur - 0.03 { ((dur - t) / 0.03).max(0.0) } else { 1.0 };
        out.push(lp * 0.55 * fade);
    }
    out
}

/// La note de pose d'une ligne (`degree`) au Pré : la pentatonique sur trois octaves depuis La 220 Hz.
fn note_pose(degree: usize) -> Vec<f32> {
    let pas = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26, 28, 31, 33];
    corde_pincee(220.0 * 2f32.powf(pas[degree.min(14)] as f32 / 12.0), 0.45)
}

struct Voix {
    son: Vec<f32>,
    pos: usize,
    vol: f32,
    /// Vrai pour le fond de l'ambiance (bourdons, textures, pouls), qui s'éteint en 1,5 s à la victoire.
    fond: bool,
}

/// Une partie simulée au Pré avec l'ambiance `banque` (et son séquenceur `seq`).
fn partie(banque: &Banque, mut seq: Sequenceur) -> Vec<f32> {
    let fps = 60.0f32;
    let dt = 1.0 / fps;
    let total = (DUREE * FREQ_ECH as f32) as usize;
    let mut mix = vec![0.0f32; total];
    let mut voix: Vec<Voix> = Vec::new();
    let pouls_son = figure_pouls(Univers::Pre.base_hz());
    let mut pouls = Pouls::new(7);
    let (mut gain, mut poses, mut fondu) = (0.0f32, 0u32, 1.0f32);
    // Les lignes des pièces posées : une suite fixe, comme une grille de 8 lignes.
    let lignes = [3usize, 0, 6, 2, 7, 4, 1, 5, 2, 6, 0, 4];
    let mut victoire = false;
    let mut trame = 0usize;
    let mut i0 = 0usize;
    while i0 < total {
        trame += 1;
        let t = trame as f32 * dt;
        let fin = ((t * FREQ_ECH as f32) as usize).min(total);
        // Les poses.
        while poses < POSES && t >= PREMIERE_POSE + poses as f32 * ECART_POSES {
            let l = lignes[poses as usize];
            seq.on_pose(l);
            voix.push(Voix { son: note_pose(l), pos: 0, vol: 0.7 * MELODIE, fond: false });
            poses += 1;
        }
        // La victoire : l'accord, puis la mélodie de la grille (une note par colonne).
        if !victoire && t >= VICTOIRE {
            victoire = true;
            seq.on_victoire();
            let vol = 0.45 * GAIN_AMBIANCE * gain.max(0.55) * AMB;
            for idx in bouquet(banque) {
                voix.push(Voix { son: banque.echantillons[idx].clone(), pos: 0, vol, fond: false });
            }
            for (c, &l) in [3usize, 5, 2, 7, 4, 6, 1, 0].iter().enumerate() {
                let mut son = vec![0.0f32; (c as f32 * 0.22 * FREQ_ECH as f32) as usize];
                son.extend(note_pose(l));
                voix.push(Voix { son, pos: 0, vol: 0.7 * MELODIE, fond: false });
            }
        }
        // La montée, comme `Play::ambient_tick`.
        if victoire {
            fondu = (fondu - dt / 1.5).max(0.0);
        } else {
            let e = etage(t >= GESTE, poses, POSES, t);
            gain = suivre_gain(gain, e, dt);
            if e > 0 {
                let g = GAIN_AMBIANCE * gain.max(GAINS_ETAGES[e as usize]) * AMB;
                for note in seq.avancer(dt) {
                    if e <= 1 && note.role != Role::Bourdon {
                        continue;
                    }
                    let fond = note.indice < INDICE_VOIX1_DEBUT || note.indice >= INDICE_TEXTURE_DEBUT;
                    voix.push(Voix { son: banque.echantillons[note.indice].clone(), pos: 0, vol: note.volume * g, fond });
                }
                if pouls.avancer(t, e >= 3) {
                    voix.push(Voix { son: pouls_son.clone(), pos: 0, vol: 0.9 * g * seq.gain_courant(), fond: true });
                }
            }
        }
        for v in &mut voix {
            let f = if v.fond { fondu } else { 1.0 };
            for s in &mut mix[i0..fin] {
                if v.pos < v.son.len() {
                    *s += v.son[v.pos] * v.vol * f;
                    v.pos += 1;
                }
            }
        }
        voix.retain(|v| v.pos < v.son.len());
        i0 = fin;
    }
    // Les 0,4 dernières secondes en fondu.
    let n = (0.4 * FREQ_ECH as f32) as usize;
    for k in 0..n {
        mix[total - 1 - k] *= k as f32 / n as f32;
    }
    mix
}

fn ecrire_wav(chemin: &Path, ech: &[f32]) {
    let data = (ech.len() * 2) as u32;
    let mut o = Vec::with_capacity(44 + data as usize);
    o.extend_from_slice(b"RIFF");
    o.extend_from_slice(&(36 + data).to_le_bytes());
    o.extend_from_slice(b"WAVEfmt ");
    o.extend_from_slice(&16u32.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&FREQ_ECH.to_le_bytes());
    o.extend_from_slice(&(FREQ_ECH * 2).to_le_bytes());
    o.extend_from_slice(&2u16.to_le_bytes());
    o.extend_from_slice(&16u16.to_le_bytes());
    o.extend_from_slice(b"data");
    o.extend_from_slice(&data.to_le_bytes());
    for &v in ech {
        o.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(chemin, o).expect("écriture du WAV");
}

/// Un extrait d'écoute ne doit pas tomber sur une longue pause (en partie, elles sont voulues) : parmi 30 graines,
/// celle dont la musique seule, sur 35 s, a le moins de secondes muettes.
fn graine_parlante(b: &Banque) -> u32 {
    (1..=30u32)
        .min_by(|&x, &y| {
            let sx = mesurer_audio(&rendre_ambiance_seule(b, 35.0, 60.0, x)).part_silence;
            let sy = mesurer_audio(&rendre_ambiance_seule(b, 35.0, 60.0, y)).part_silence;
            sx.partial_cmp(&sy).unwrap()
        })
        .unwrap()
}

fn main() {
    let dossier = std::env::args().nth(1).expect("usage : audition_bases <dossier>");
    let dossier = Path::new(&dossier);
    std::fs::create_dir_all(dossier).expect("dossier");
    let mut rendus: Vec<(String, Vec<f32>)> = Vec::new();
    let mut graines = Vec::new();
    for (k, base) in Base::TOUTES.into_iter().enumerate() {
        let b = Banque::de_base(base, Univers::Pre);
        let g = graine_parlante(&b);
        graines.push(g);
        eprintln!("{} : graine {g}", base.slug());
        rendus.push((format!("{}_base_{}", k + 1, base.slug()), partie(&b, Sequenceur::de_base(base, Univers::Pre, g))));
    }
    let pre = Banque::pour(Univers::Pre, false);
    let g_pre = graine_parlante(&pre);
    graines.push(g_pre);
    eprintln!("pre : graine {g_pre}");
    rendus.push(("4_comparaison_musique_du_pre".into(), partie(&pre, Sequenceur::pour(Univers::Pre, false, g_pre))));
    // La musique seule, à plein, 35 s, ramenée à une crête de 0,5 (pour bien l'entendre, sans les poses).
    let mut seules: Vec<(String, Vec<f32>)> = Base::TOUTES
        .into_iter()
        .enumerate()
        .map(|(k, base)| (format!("{}_seule_{}", k + 1, base.slug()), rendre_ambiance_seule(&Banque::de_base(base, Univers::Pre), 35.0, 60.0, graines[k])))
        .collect();
    seules.push(("4_seule_musique_du_pre".into(), rendre_ambiance_seule(&pre, 35.0, 60.0, g_pre)));
    for (_, ech) in &mut seules {
        let crete = ech.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        for v in ech.iter_mut() {
            *v *= 0.5 / crete.max(1e-6);
        }
        let n = (0.4 * FREQ_ECH as f32) as usize;
        let len = ech.len();
        for k in 0..n {
            ech[len - 1 - k] *= k as f32 / n as f32;
        }
    }
    rendus.extend(seules);
    for (nom, ech) in &rendus {
        let crete = ech.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let rms = (ech.iter().map(|v| (v * v) as f64).sum::<f64>() / ech.len() as f64).sqrt();
        eprintln!("{nom} : {:.1} s, crête {crete:.3}, RMS {:.1} dB", ech.len() as f32 / FREQ_ECH as f32, 20.0 * rms.log10());
        ecrire_wav(&dossier.join(format!("{nom}.wav")), ech);
    }
}
