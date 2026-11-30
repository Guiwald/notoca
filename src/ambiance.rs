//! Ambiances musicales génératives : synthèse de la banque et séquenceur pur.
//!
//! Module indépendant du rendu et de l'horloge système.
//! Il ne connaît ni le plateau, ni la solution, ni la justesse des coups.
//! Le hasard est entièrement déterministe en `u32`, identique sur le web et Android.

use std::f32::consts::{PI, TAU};

/// Fréquence d'échantillonnage commune avec `sfx.rs` (22 050 Hz, mono).
pub const FREQ_ECH: u32 = 22_050;

/// Note de base (Hz) des univers existants, identique à `Timbre.base`.
pub const BASE_PRE: f32 = 220.0;
pub const BASE_ATELIER: f32 = 523.25;
pub const BASE_FLOTTE: f32 = 523.25;
pub const BASE_JARDIN: f32 = 225.0;

/// Plafond de durée totale d'une banque d'ambiance (secondes).
pub const PLAFOND_BANQUE_SECS: f32 = 30.0;

/// Gain général appliqué à l'ambiance (5 à 10 dB sous les poses).
pub const GAIN_AMBIANCE: f32 = 0.40;

/// Crête de référence d'une pose dans `sfx.rs` (`0.45 * 0.7`).
pub const CRETE_POSE_REF: f32 = 0.315;

/// Gamme pentatonique majeure des poses (demi-tons sur une octave).
pub const PENTATONIQUE: [i32; 5] = [0, 2, 4, 7, 9];

/// Les 15 degrés des poses sur trois octaves, identiques à `sfx.rs`.
pub const DEGRES_POSES: [i32; 15] = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26, 28, 31, 33];

/// Indices fixes dans la banque du Pré (et des futures ambiances à une voix).
pub const INDICE_BOURDON_I: usize = 0;
pub const INDICE_BOURDON_VI: usize = 1;
pub const INDICE_VOIX1_DEBUT: usize = 2;
pub const NB_NOTES_VOIX1: usize = 8;
pub const INDICE_TEXTURE_DEBUT: usize = INDICE_VOIX1_DEBUT + NB_NOTES_VOIX1;
pub const NB_TEXTURES: usize = 3;

/// Tessiture de la 1re voix du Pré (degrés pentatoniques 2 à 9 : Do♯4 à Fa♯5).
pub const DEGRE_VOIX1_MIN: i32 = 2;
pub const DEGRE_VOIX1_MAX: i32 = DEGRE_VOIX1_MIN + NB_NOTES_VOIX1 as i32 - 1;

/// Nombre maximal d'airs gagnés gardés en mémoire.
pub const MAX_AIRS_GAGNES: usize = 8;

/// Courtoisie : délai minimal après une pose avant la note suivante (secondes).
pub const COURTOISIE_SECS: f32 = 2.0;

/// Paramètres de l'écho rare sur une pose (3 poses sur 10, délai minimal 6 s, retard 1,5 s).
const PROBA_ECHO_POSE: f32 = 0.30;
const DELAI_ECHO_POSE_SECS: f32 = 6.0;
const RETARD_ECHO_POSE_SECS: f32 = 1.5;

/// Durées des fondus (secondes) : pause, victoire, reprise, changement d'accord.
const FONDU_PAUSE_SECS: f32 = 0.3;
const FONDU_VICTOIRE_SECS: f32 = 0.5;
const FONDU_REPRISE_SECS: f32 = 0.8;
const FONDU_ACCORD_SECS: f32 = 5.0;
const DUREE_BAISSE_INDICE_SECS: f32 = 2.0;

// ---------------------------------------------------------------------------------------------------
// Hasard déterministe en u32
// ---------------------------------------------------------------------------------------------------

/// Générateur pseudo-aléatoire en `u32`, identique sur le web et Android.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hasard {
    etat: u32,
}

impl Hasard {
    /// Initialise le générateur depuis une graine `u32`.
    pub fn new(graine: u32) -> Self {
        Self { etat: graine ^ 0x9E37_79B9 }
    }

    /// Entier pseudo-aléatoire sur 32 bits.
    pub fn next_u32(&mut self) -> u32 {
        self.etat = self.etat.wrapping_add(0x9E37_79B9);
        let mut z = self.etat;
        z = (z ^ (z >> 15)).wrapping_mul(0x85EB_CA6B);
        z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
        z ^ (z >> 16)
    }

    /// Flottant dans `[0.0, 1.0)`.
    pub fn unite(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Flottant dans `[-1.0, 1.0)`.
    pub fn signe(&mut self) -> f32 {
        self.unite() * 2.0 - 1.0
    }

    /// Flottant dans `[min, max)`.
    pub fn entre(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.unite()
    }

    /// Entier dans `[0, borne)` (`borne > 0`).
    pub fn indice(&mut self, borne: usize) -> usize {
        debug_assert!(borne > 0);
        (self.next_u32() % (borne as u32)) as usize
    }
}

// ---------------------------------------------------------------------------------------------------
// Gamme et accordage
// ---------------------------------------------------------------------------------------------------

/// Nombre d'échantillons correspondant à `secs` secondes.
pub fn n_ech(secs: f32) -> usize {
    (secs * FREQ_ECH as f32).round().max(0.0) as usize
}

/// Fréquence (Hz) du degré `degre` dans la pentatonique majeure issue de `base`.
/// Les degrés négatifs descendent d'une octave tous les cinq degrés.
pub fn degre_hz(base: f32, degre: i32) -> f32 {
    let oct = degre.div_euclid(5);
    let idx = degre.rem_euclid(5) as usize;
    let demi_tons = PENTATONIQUE[idx] + 12 * oct;
    base * 2.0f32.powf(demi_tons as f32 / 12.0)
}

/// Indique si `hz` appartient à la pentatonique majeure issue de `base`, à `tolerance_cents` près.
pub fn est_dans_gamme(base: f32, hz: f32, tolerance_cents: f32) -> bool {
    if base <= 0.0 || hz <= 0.0 || !base.is_finite() || !hz.is_finite() {
        return false;
    }
    let st = 12.0 * (hz / base).log2();
    let st_mod = st.rem_euclid(12.0);
    for &p in &PENTATONIQUE {
        let diff = (st_mod - p as f32).abs();
        let ecart = diff.min(12.0 - diff);
        if ecart * 100.0 <= tolerance_cents {
            return true;
        }
    }
    false
}

/// Ramène un degré quelconque dans sa classe de hauteur au sein de la 1re voix (`5..=9`).
fn plier_dans_tessiture(degre: i32) -> i32 {
    5 + degre.rem_euclid(5)
}

// ---------------------------------------------------------------------------------------------------
// Types publics : variante, voix, banque, événements
// ---------------------------------------------------------------------------------------------------

/// Les deux variantes comparées à l'étape 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variante {
    /// Bourdon bouclé (4 s) et phrases libres de la 1re voix.
    Boucle,
    /// Bourdon en vagues (7 à 8 s, sans boucle) et phrases qui montent puis redescendent.
    Vagues,
}

/// Voix mélodiques d'une ambiance (débloquées par la patine).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Voix {
    /// 1re voix (palier 10) : seule active à l'étape 0.
    Premiere = 0,
    /// 2e voix (palier 40) : prévue plus tard.
    Deuxieme = 1,
    /// 3e voix (palier 120) : prévue plus tard.
    Troisieme = 2,
}

/// Réglage des voix actives dans le séquenceur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoixActives {
    pub premiere: bool,
    pub deuxieme: bool,
    pub troisieme: bool,
    /// Version du soir (palier 320, prévue plus tard).
    pub nocturne: bool,
}

impl VoixActives {
    /// Configuration de l'étape 0 : 1re voix seulement.
    pub const PREMIERE: Self = Self {
        premiere: true,
        deuxieme: false,
        troisieme: false,
        nocturne: false,
    };

    /// Nombre de voix mélodiques actives.
    pub fn compte(self) -> usize {
        self.premiere as usize + self.deuxieme as usize + self.troisieme as usize
    }
}

/// Rôle d'un échantillon dans la banque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Bourdon harmonique (bouclé ou en vague).
    Bourdon,
    /// Note d'une voix mélodique.
    Voix(Voix),
    /// Texture ponctuelle (oiseaux rares).
    Texture,
}

/// Métadonnées d'un échantillon de la banque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfoSon {
    pub role: Role,
    /// Vrai pour un bourdon lu en boucle continue.
    pub boucle: bool,
    /// Degré principal dans la gamme pentatonique.
    pub degre: i32,
    /// Fréquence fondamentale synthétisée (Hz).
    pub freq_hz: f32,
    /// Durée effective (secondes).
    pub duree: f32,
}

/// Banque de sons synthétisés pour une ambiance (au plus 30 s au total).
#[derive(Clone, Debug)]
pub struct Banque {
    pub base_hz: f32,
    pub variante: Variante,
    pub echantillons: Vec<Vec<f32>>,
    pub infos: Vec<InfoSon>,
}

impl Banque {
    /// Banque de l'univers « Le Pré » (La 220 Hz).
    pub fn pre(variante: Variante) -> Self {
        Self::construire(BASE_PRE, variante)
    }

    /// Synthétise la banque d'une ambiance accordée sur `base_hz`.
    pub fn construire(base_hz: f32, variante: Variante) -> Self {
        let mut echantillons = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);
        let mut infos = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);

        // Accords du bourdon : I (degré -5 : La2 + Mi3) et vi (degré -6 : Fa♯2 + Do♯3).
        let fond_i = degre_hz(base_hz, -5);
        let fond_vi = degre_hz(base_hz, -6);
        let quinte_i = fond_i * 1.5;
        let quinte_vi = fond_vi * 1.5;

        match variante {
            Variante::Boucle => {
                let (b0, f0) = synthetiser_bourdon_boucle(fond_i, quinte_i, 4.0, 101);
                let (b1, f1) = synthetiser_bourdon_boucle(fond_vi, quinte_vi, 4.0, 202);
                let d0 = b0.len() as f32 / FREQ_ECH as f32;
                let d1 = b1.len() as f32 / FREQ_ECH as f32;
                echantillons.push(b0);
                infos.push(InfoSon { role: Role::Bourdon, boucle: true, degre: -5, freq_hz: f0, duree: d0 });
                echantillons.push(b1);
                infos.push(InfoSon { role: Role::Bourdon, boucle: true, degre: -6, freq_hz: f1, duree: d1 });
            }
            Variante::Vagues => {
                let b0 = synthetiser_bourdon_vague(fond_i, quinte_i, 7.2, 2.0, 3.0, 101);
                let b1 = synthetiser_bourdon_vague(fond_vi, quinte_vi, 7.8, 2.1, 3.1, 202);
                let d0 = b0.len() as f32 / FREQ_ECH as f32;
                let d1 = b1.len() as f32 / FREQ_ECH as f32;
                echantillons.push(b0);
                infos.push(InfoSon { role: Role::Bourdon, boucle: false, degre: -5, freq_hz: fond_i, duree: d0 });
                echantillons.push(b1);
                infos.push(InfoSon { role: Role::Bourdon, boucle: false, degre: -6, freq_hz: fond_vi, duree: d1 });
            }
        }

        // 1re voix : ocarina, 8 notes pentatoniques (degrés 2 à 9, attaque lente de 90 ms).
        for d in DEGRE_VOIX1_MIN..=DEGRE_VOIX1_MAX {
            let hz = degre_hz(base_hz, d);
            let ech = synthetiser_ocarina(hz, 1.40, 300 + (d - DEGRE_VOIX1_MIN) as u32);
            let dur = ech.len() as f32 / FREQ_ECH as f32;
            echantillons.push(ech);
            infos.push(InfoSon { role: Role::Voix(Voix::Premiere), boucle: false, degre: d, freq_hz: hz, duree: dur });
        }

        // Texture : trois oiseaux rares, accordés sur des degrés aigus de la pentatonique.
        let motifs_oiseaux = [(16, 18), (17, 19), (19, 17)];
        for (k, &(d0, d1)) in motifs_oiseaux.iter().enumerate() {
            let f0 = limiter_aigu(degre_hz(base_hz, d0));
            let f1 = limiter_aigu(degre_hz(base_hz, d1));
            let ech = synthetiser_oiseau(f0, f1, 700 + k as u32);
            let dur = ech.len() as f32 / FREQ_ECH as f32;
            echantillons.push(ech);
            infos.push(InfoSon { role: Role::Texture, boucle: false, degre: d0, freq_hz: f0, duree: dur });
        }

        Self { base_hz, variante, echantillons, infos }
    }

    /// Durée cumulée de tous les sons de la banque (secondes).
    pub fn duree_totale(&self) -> f32 {
        self.echantillons.iter().map(|e| e.len() as f32 / FREQ_ECH as f32).sum()
    }

    /// Indice dans la banque d'une note de la 1re voix.
    pub fn indice_voix1(&self, degre: i32) -> usize {
        let d = degre.clamp(DEGRE_VOIX1_MIN, DEGRE_VOIX1_MAX);
        INDICE_VOIX1_DEBUT + (d - DEGRE_VOIX1_MIN) as usize
    }
}

/// Descend par octaves si une fréquence aiguë approche la moitié de la fréquence d'échantillonnage.
fn limiter_aigu(mut hz: f32) -> f32 {
    while hz > 4200.0 {
        hz *= 0.5;
    }
    hz
}

// ---------------------------------------------------------------------------------------------------
// Synthèse des sons (22 050 Hz, mono, f32)
// ---------------------------------------------------------------------------------------------------

/// Enveloppe de vague : attaque et extinction en cosinus doux, dérivée nulle aux bords.
fn env_vague(t: f32, attaque: f32, extinction: f32, duree: f32) -> f32 {
    if t <= 0.0 || t >= duree {
        0.0
    } else if t < attaque {
        let u = t / attaque;
        0.5 - 0.5 * (PI * u).cos()
    } else if t > duree - extinction {
        let u = (duree - t) / extinction;
        0.5 - 0.5 * (PI * u).cos()
    } else {
        1.0
    }
}

/// Bruit filtré doux entre 130 Hz et 480 Hz (souffle de brise sans composante continue).
fn bruit_brise(len: usize, graine: u32) -> Vec<f32> {
    let mut r = Hasard::new(graine);
    let a_hi = 1.0 - (-TAU * 480.0 / FREQ_ECH as f32).exp();
    let a_lo = 1.0 - (-TAU * 130.0 / FREQ_ECH as f32).exp();
    let (mut lp1, mut lp2, mut lp_lo) = (0.0f32, 0.0f32, 0.0f32);
    // Chauffe le filtre pour éviter un transitoire initial.
    for _ in 0..n_ech(0.25) {
        let x = r.signe();
        lp1 += (x - lp1) * a_hi;
        lp2 += (lp1 - lp2) * a_hi;
        lp_lo += (lp2 - lp_lo) * a_lo;
    }
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        let x = r.signe();
        lp1 += (x - lp1) * a_hi;
        lp2 += (lp1 - lp2) * a_hi;
        lp_lo += (lp2 - lp_lo) * a_lo;
        out.push(lp2 - lp_lo);
    }
    out
}

/// Supprime la composante continue sans déplacer les bords nuls (pondération par l'enveloppe).
fn centrer_avec_enveloppe(ech: &mut [f32], env: &[f32]) {
    let somme: f64 = ech.iter().map(|&v| v as f64).sum();
    let somme_env: f64 = env.iter().map(|&e| e as f64).sum();
    if somme_env > 1e-6 {
        let corr = (somme / somme_env) as f32;
        for (v, &e) in ech.iter_mut().zip(env.iter()) {
            *v -= corr * e;
        }
    }
}

/// Bourdon bouclable : quinte grave aux partiels arrondis à un nombre entier de cycles, plus souffle.
fn synthetiser_bourdon_boucle(fond: f32, quinte: f32, secs: f32, graine: u32) -> (Vec<f32>, f32) {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let quant = |f: f32| (f * duree_reelle).round() / duree_reelle;
    let f_fond = quant(fond);
    let f_quinte = quant(quinte);
    let partiels = [
        (f_fond, 0.52f32),
        (f_quinte, 0.34),
        (quant(fond * 2.0), 0.14),
        (quant(quinte * 2.0), 0.05),
    ];
    let lfo = 1.0f64 / duree_reelle as f64;

    // Souffle bouclé par fondu enchaîné en cosinus sur 0,5 s.
    let xf = n_ech(0.5).min(len / 2);
    let brut = bruit_brise(len + xf, graine);
    let mut souffle = brut[..len].to_vec();
    for i in 0..xf {
        let w = i as f32 / xf as f32;
        let c = 0.5 - 0.5 * (PI * w).cos();
        souffle[i] = brut[len + i] * (1.0 - c) + brut[i] * c;
    }

    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f64 / FREQ_ECH as f64;
        let mut s = 0.0f32;
        for (k, &(f, amp)) in partiels.iter().enumerate() {
            let ph = std::f64::consts::TAU * f as f64 * t;
            let resp = 0.78 + 0.22 * (std::f64::consts::TAU * lfo * t + k as f64 * 1.7).sin() as f32;
            s += (ph.sin() as f32) * amp * resp;
        }
        out.push(s * 0.15 + souffle[i] * 0.28);
    }

    // Supprime toute composante continue résiduelle sans altérer le raccord.
    let moy = (out.iter().map(|&v| v as f64).sum::<f64>() / out.len() as f64) as f32;
    for v in &mut out {
        *v -= moy;
    }
    (out, f_fond)
}

/// Bourdon en vague : montée lente (≥ 2 s) et extinction douce (≥ 3 s), meurt seul à l'arrêt.
fn synthetiser_bourdon_vague(
    fond: f32,
    quinte: f32,
    secs: f32,
    attaque: f32,
    extinction: f32,
    graine: u32,
) -> Vec<f32> {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let souffle = bruit_brise(len, graine);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let env = env_vague(t, attaque, extinction, duree_reelle);
        env_buf.push(env);

        let tau = std::f64::consts::TAU;
        let p0 = (tau * fond as f64 * t_f64).sin() as f32;
        // Léger battement chaud (0,14 Hz) sur la fondamentale.
        let p0b = (tau * (fond as f64 + 0.14) * t_f64).sin() as f32;
        let p5 = (tau * quinte as f64 * t_f64).sin() as f32;
        let p8 = (tau * (fond as f64 * 2.0) * t_f64).sin() as f32;
        let p12 = (tau * (quinte as f64 * 2.0) * t_f64).sin() as f32;

        // Les harmoniques supérieures s'ouvrent doucement au sommet de la vague.
        let s = p0 * 0.48 + p0b * 0.06 + p5 * 0.33 + p8 * 0.14 * env.sqrt() + p12 * 0.05 * env;
        out.push((s * 0.15 + souffle[i] * 0.26) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// 1re voix du Pré : ocarina doux, attaque de 90 ms (jamais confondu avec une pose), vibrato tardif.
fn synthetiser_ocarina(hz: f32, duree: f32, graine: u32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let souffle = bruit_brise(len, graine);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        // Attaque lente de 90 ms en cosinus doux.
        let att = if t < 0.09 { 0.5 - 0.5 * (PI * t / 0.09).cos() } else { 1.0 };
        let rel = (-(t - 0.09).max(0.0) * 2.15).exp();
        let fin = if t > duree_reelle - 0.08 {
            let u = ((duree_reelle - t) / 0.08).clamp(0.0, 1.0);
            0.5 - 0.5 * (PI * u).cos()
        } else {
            1.0
        };
        let env = att * rel * fin;
        env_buf.push(env);

        // Vibrato discret qui éclot après 280 ms.
        let prof_vib = ((t - 0.28) / 0.38).clamp(0.0, 1.0);
        let vib = 1.0 + 0.0035 * (TAU * 4.7 * t).sin() * prof_vib;
        ph += (hz as f64 * vib as f64) / FREQ_ECH as f64;

        let ang = std::f64::consts::TAU * ph;
        let ton = (ang.sin() as f32)
            + 0.14 * ((2.0 * ang).sin() as f32) * rel.sqrt()
            + 0.04 * ((3.0 * ang).sin() as f32) * rel;
        // Souffle discret à l'embouchure pendant le début de la note.
        let air = souffle[i] * 0.03 * (-t * 7.0).exp();
        out.push((ton * 0.20 + air) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Texture du Pré : deux petites notes d'oiseau lointain, accordées sur la pentatonique.
fn synthetiser_oiseau(f0: f32, f1: f32, graine: u32) -> Vec<f32> {
    let mut r = Hasard::new(graine);
    let duree = 0.24f32;
    let len = n_ech(duree);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;
    let deplace = r.entre(0.93, 0.96);

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let (f_cible, u, actif) = if t < 0.10 {
            (f0, t / 0.10, true)
        } else if t >= 0.12 && t < 0.235 {
            (f1, (t - 0.12) / 0.115, true)
        } else {
            (f0, 0.0, false)
        };
        if !actif {
            out.push(0.0);
            env_buf.push(0.0);
            continue;
        }
        // Petit glissé montant qui arrive sur la note juste de la gamme.
        let f = f_cible * (deplace + (1.0 - deplace) * u.sqrt());
        ph += f as f64 / FREQ_ECH as f64;
        let att = (u / 0.18).min(1.0);
        let env = (0.5 - 0.5 * (PI * att).cos()) * (1.0 - u).powf(1.8);
        env_buf.push(env);
        let ang = std::f64::consts::TAU * ph;
        let s = (ang + 0.30 * (2.0 * ang).sin()).sin() as f32;
        out.push(s * env * 0.055);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

// ---------------------------------------------------------------------------------------------------
// Séquenceur pur
// ---------------------------------------------------------------------------------------------------

/// Note ou texture à lancer à l'image courante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteJouee {
    /// Indice dans `Banque::echantillons`.
    pub indice: usize,
    /// Volume relatif dans `[0.0, 1.0]` (à multiplier par `GAIN_AMBIANCE` et le volume utilisateur).
    pub volume: f32,
    /// Rôle sonore.
    pub role: Role,
}

/// Air d'une grille déjà gagnée (jamais celle à l'écran).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AirGagne {
    /// Identifiant opaque de la grille (sert uniquement à exclure la grille en cours).
    pub id: u64,
    /// Suite de degrés de lignes joués lors de sa victoire.
    pub degres: Vec<u8>,
}

/// État interne d'une voix mélodique (extensible aux voix 2 et 3).
#[derive(Clone, Debug)]
struct EtatVoix {
    restantes: usize,
    longueur_phrase: usize,
    sommet: usize,
    arche: bool,
    prochaine_note: f32,
    degre: i32,
    silence_jusqua: f32,
    citation: Vec<i32>,
    index_citation: usize,
    phrases_sans_pause: u32,
    apres_grande_pause: bool,
}

impl EtatVoix {
    fn new(premier_silence: f32) -> Self {
        Self {
            restantes: 0,
            longueur_phrase: 0,
            sommet: 1,
            arche: true,
            prochaine_note: 0.0,
            degre: 5,
            silence_jusqua: premier_silence,
            citation: Vec::new(),
            index_citation: 0,
            phrases_sans_pause: 0,
            // Évite une grande pause dès la toute première phrase.
            apres_grande_pause: true,
        }
    }
}

/// Séquenceur pur d'une ambiance.
///
/// Appelé à chaque image via [`Sequenceur::avancer`]. Ne reçoit ni plateau ni solution.
#[derive(Clone, Debug)]
pub struct Sequenceur {
    variante: Variante,
    hasard: Hasard,
    voix: VoixActives,
    temps: f32,
    vol_bourdon: [f32; 2],
    cible_bourdon: [f32; 2],
    accord: usize,
    prochain_accord: f32,
    prochaine_vague: f32,
    grande_pause: bool,
    voix1: EtatVoix,
    prochain_oiseau: f32,
    differees: Vec<(f32, NoteJouee)>,
    derniere_reponse: f32,
    courtoisie_jusqua: f32,
    fondu: f32,
    cible_fondu: f32,
    vitesse_fondu: f32,
    en_pause: bool,
    en_victoire: bool,
    baisse_indice: f32,
    airs_gagnes: Vec<AirGagne>,
    citer_prochain: bool,
    phrases_jouees: u32,
}

impl Sequenceur {
    /// Crée un séquenceur avec la 1re voix seule (étape 0).
    pub fn new(variante: Variante, graine: u32) -> Self {
        Self::avec_voix(variante, graine, VoixActives::PREMIERE)
    }

    /// Crée un séquenceur avec un ensemble explicite de voix actives.
    pub fn avec_voix(variante: Variante, graine: u32, voix: VoixActives) -> Self {
        let mut hasard = Hasard::new(graine);
        let prochain_accord = hasard.entre(45.0, 95.0);
        let prochain_oiseau = hasard.entre(10.0, 18.0);
        let (cible_bourdon, premier_silence, prochaine_vague) = match variante {
            Variante::Boucle => ([1.0, 0.0], 2.8, 0.0),
            Variante::Vagues => ([0.0, 0.0], 2.6, 0.4),
        };
        Self {
            variante,
            hasard,
            voix,
            temps: 0.0,
            vol_bourdon: [0.0, 0.0],
            cible_bourdon,
            accord: 0,
            prochain_accord,
            prochaine_vague,
            grande_pause: false,
            voix1: EtatVoix::new(premier_silence),
            prochain_oiseau,
            differees: Vec::new(),
            derniere_reponse: -100.0,
            courtoisie_jusqua: 0.0,
            fondu: 1.0,
            cible_fondu: 1.0,
            vitesse_fondu: 1.0 / FONDU_REPRISE_SECS,
            en_pause: false,
            en_victoire: false,
            baisse_indice: 0.0,
            airs_gagnes: Vec::new(),
            citer_prochain: false,
            phrases_jouees: 0,
        }
    }

    /// Variante en cours (`Boucle` ou `Vagues`).
    pub fn variante(&self) -> Variante {
        self.variante
    }

    /// Voix actives configurées.
    pub fn voix_actives(&self) -> VoixActives {
        self.voix
    }

    /// Temps musical écoulé (secondes, figé en pause).
    pub fn temps(&self) -> f32 {
        self.temps
    }

    /// Nombre de phrases déjà lancées par la 1re voix.
    pub fn phrases_jouees(&self) -> u32 {
        self.phrases_jouees
    }

    /// Gain courant (fondu de pause/victoire × baisse d'indice de −6 dB).
    pub fn gain_courant(&self) -> f32 {
        let ind = if self.baisse_indice > 0.0 { 0.5 } else { 1.0 };
        self.fondu * ind
    }

    /// Volumes courants des deux bourdons bouclés (`[0.0, 0.0]` en variante `Vagues`).
    pub fn volumes_bourdon(&self) -> [f32; 2] {
        let g = self.gain_courant();
        [self.vol_bourdon[0] * g, self.vol_bourdon[1] * g]
    }

    /// Charge des airs déjà gagnés en excluant impérativement la grille à l'écran.
    pub fn charger_airs(&mut self, airs: &[AirGagne], id_grille_en_cours: Option<u64>) {
        self.airs_gagnes.clear();
        for a in airs {
            if Some(a.id) == id_grille_en_cours || a.degres.is_empty() {
                continue;
            }
            self.airs_gagnes.push(a.clone());
        }
        if self.airs_gagnes.len() > MAX_AIRS_GAGNES {
            let debut = self.airs_gagnes.len() - MAX_AIRS_GAGNES;
            self.airs_gagnes.drain(0..debut);
        }
    }

    /// Nombre d'airs gagnés retenus en mémoire.
    pub fn airs_retenus(&self) -> usize {
        self.airs_gagnes.len()
    }

    /// Indique si un air donné figure dans la mémoire du séquenceur.
    pub fn contient_air(&self, id: u64) -> bool {
        self.airs_gagnes.iter().any(|a| a.id == id)
    }

    /// Prépare le séquenceur pour une nouvelle grille (exclut son identifiant si présent).
    pub fn nouvelle_grille(&mut self, id_grille: Option<u64>) {
        if let Some(id) = id_grille {
            self.airs_gagnes.retain(|a| a.id != id);
        }
        self.en_victoire = false;
        self.cible_fondu = 1.0;
        self.vitesse_fondu = 1.0 / FONDU_REPRISE_SECS;
        self.citer_prochain = !self.airs_gagnes.is_empty();
        self.voix1.restantes = 0;
        self.voix1.silence_jusqua = self.temps + 2.5;
    }

    /// Met en pause ou reprend (arrêt en 0,3 s, aucune note émise en pause).
    pub fn on_pause(&mut self, pause: bool) {
        if pause == self.en_pause {
            return;
        }
        self.en_pause = pause;
        if pause {
            self.differees.clear();
            self.cible_fondu = 0.0;
            self.vitesse_fondu = 1.0 / FONDU_PAUSE_SECS;
        } else {
            self.cible_fondu = 1.0;
            self.vitesse_fondu = 1.0 / FONDU_REPRISE_SECS;
            let marge = self.temps + 1.0;
            if self.voix1.prochaine_note < marge {
                self.voix1.prochaine_note = marge;
            }
            if self.voix1.silence_jusqua < marge {
                self.voix1.silence_jusqua = marge;
            }
        }
    }

    /// Signale la victoire : l'ambiance s'efface en 0,5 s pour laisser la grille jouer seule.
    pub fn on_victoire(&mut self) {
        self.en_victoire = true;
        self.differees.clear();
        self.voix1.restantes = 0;
        self.cible_fondu = 0.0;
        self.vitesse_fondu = 1.0 / FONDU_VICTOIRE_SECS;
    }

    /// Signale un indice : baisse l'ambiance de 6 dB pendant 2 s.
    pub fn on_indice(&mut self) {
        self.baisse_indice = DUREE_BAISSE_INDICE_SECS;
    }

    /// Signale une pose sur la ligne `degre` (jamais la justesse).
    ///
    /// Applique la courtoisie (repousse la note suivante de 2 s) et l'écho rare
    /// (3 poses sur 10, jamais deux fois en 6 s, retour 1,5 s plus tard).
    pub fn on_pose(&mut self, degre: usize) {
        if self.en_pause || self.en_victoire {
            return;
        }
        let limite = self.temps + COURTOISIE_SECS;
        if limite > self.courtoisie_jusqua {
            self.courtoisie_jusqua = limite;
        }
        if self.voix1.restantes > 0 && self.voix1.prochaine_note < limite {
            self.voix1.prochaine_note = limite;
        }
        if self.voix1.restantes == 0 && self.voix1.silence_jusqua < limite {
            self.voix1.silence_jusqua = limite;
        }

        // Écho rare : ne dépend que du geste, jamais de la justesse.
        if self.voix.premiere
            && self.voix1.restantes == 0
            && self.temps - self.derniere_reponse >= DELAI_ECHO_POSE_SECS
            && self.hasard.unite() < PROBA_ECHO_POSE
        {
            self.derniere_reponse = self.temps;
            let d = plier_dans_tessiture(degre as i32);
            let indice = INDICE_VOIX1_DEBUT + (d - DEGRE_VOIX1_MIN) as usize;
            self.differees.push((
                self.temps + RETARD_ECHO_POSE_SECS,
                NoteJouee {
                    indice,
                    volume: 0.48,
                    role: Role::Voix(Voix::Premiere),
                },
            ));
            let apres_echo = self.temps + RETARD_ECHO_POSE_SECS + COURTOISIE_SECS;
            if self.voix1.silence_jusqua < apres_echo {
                self.voix1.silence_jusqua = apres_echo;
            }
        }
    }

    /// Fait avancer le séquenceur de `dt` secondes et renvoie les notes à lancer.
    pub fn avancer(&mut self, dt: f32) -> Vec<NoteJouee> {
        if dt <= 0.0 || !dt.is_finite() {
            return Vec::new();
        }

        // Mise à jour du fondu global (pause, victoire, reprise).
        let pas_fondu = self.vitesse_fondu * dt;
        let ecart = self.cible_fondu - self.fondu;
        self.fondu += ecart.clamp(-pas_fondu, pas_fondu);

        if self.baisse_indice > 0.0 {
            self.baisse_indice = (self.baisse_indice - dt).max(0.0);
        }

        // Aucune note émise en pause ou pendant la mélodie de victoire.
        if self.en_pause || self.en_victoire {
            return Vec::new();
        }

        self.temps += dt;
        let now = self.temps;
        let gain_global = self.gain_courant();
        let mut out = Vec::new();

        // 1. Notes différées (écho final de phrase, réponse à une pose, second chant d'oiseau).
        let mut restantes_diff = Vec::new();
        for (t, mut ev) in self.differees.drain(..) {
            if t <= now {
                ev.volume *= gain_global;
                out.push(ev);
            } else {
                restantes_diff.push((t, ev));
            }
        }
        self.differees = restantes_diff;

        // 2. Harmonie et bourdon : accord nouveau toutes les 45 à 110 s.
        if now >= self.prochain_accord && !self.grande_pause {
            self.accord = 1 - self.accord;
            if self.variante == Variante::Boucle {
                self.cible_bourdon = if self.accord == 0 { [1.0, 0.0] } else { [0.0, 1.0] };
            }
            self.prochain_accord = now + self.hasard.entre(45.0, 110.0);
        }

        match self.variante {
            Variante::Boucle => {
                let pas = dt / FONDU_ACCORD_SECS;
                for k in 0..2 {
                    let d = self.cible_bourdon[k] - self.vol_bourdon[k];
                    self.vol_bourdon[k] += d.clamp(-pas, pas);
                }
            }
            Variante::Vagues => {
                self.vol_bourdon = [0.0, 0.0];
                if !self.grande_pause && now >= self.prochaine_vague {
                    let vol = self.hasard.entre(0.75, 0.90) * gain_global;
                    out.push(NoteJouee {
                        indice: self.accord,
                        volume: vol,
                        role: Role::Bourdon,
                    });
                    // Horloge sans commune mesure avec les phrases (8,8 à 13,2 s).
                    self.prochaine_vague = now + self.hasard.entre(8.8, 13.2);
                }
            }
        }

        // 3. 1re voix (ocarina) : phrases espacées sans battue, entrecoupées de silences.
        if self.voix.premiere {
            if self.voix1.restantes == 0 {
                if now >= self.voix1.silence_jusqua && now >= self.courtoisie_jusqua {
                    self.demarrer_phrase_voix1(now);
                }
            } else if now >= self.voix1.prochaine_note && now >= self.courtoisie_jusqua {
                self.jouer_note_voix1(now, gain_global, &mut out);
            }
        }

        // 4. Texture : oiseaux rares sur une horloge indépendante, hors phrase et hors pose.
        if now >= self.prochain_oiseau {
            if !self.grande_pause && self.voix1.restantes == 0 && now >= self.courtoisie_jusqua {
                let k = self.hasard.indice(NB_TEXTURES);
                let vol = self.hasard.entre(0.65, 0.85) * gain_global;
                out.push(NoteJouee {
                    indice: INDICE_TEXTURE_DEBUT + k,
                    volume: vol,
                    role: Role::Texture,
                });
                if self.hasard.unite() < 0.35 {
                    let k2 = (k + 1) % NB_TEXTURES;
                    self.differees.push((
                        now + 0.38,
                        NoteJouee {
                            indice: INDICE_TEXTURE_DEBUT + k2,
                            volume: 0.55,
                            role: Role::Texture,
                        },
                    ));
                }
            }
            self.prochain_oiseau = now + 23.9 * self.hasard.entre(0.7, 1.3);
        }

        out
    }

    /// Lance une nouvelle phrase de la 1re voix (générée ou citant un air déjà gagné).
    fn demarrer_phrase_voix1(&mut self, now: f32) {
        if self.grande_pause {
            self.grande_pause = false;
            match self.variante {
                Variante::Boucle => {
                    self.cible_bourdon[self.accord] = 1.0;
                }
                Variante::Vagues => {
                    self.prochaine_vague = now + self.hasard.entre(0.5, 2.2);
                }
            }
        }

        // Une phrase sur trois (ou la première après une victoire) cite un air déjà gagné.
        let doit_citer = !self.airs_gagnes.is_empty()
            && (self.citer_prochain || self.hasard.unite() < (1.0 / 3.0));
        if doit_citer {
            let idx_air = if self.citer_prochain {
                self.airs_gagnes.len() - 1
            } else {
                self.hasard.indice(self.airs_gagnes.len())
            };
            self.citer_prochain = false;
            let nb_cible = 4 + self.hasard.indice(3); // 4 à 6 notes
            let degres_air = &self.airs_gagnes[idx_air].degres;
            let len_cit = nb_cible.min(degres_air.len());
            let max_dep = degres_air.len().saturating_sub(len_cit);
            let dep = if max_dep > 0 { self.hasard.indice(max_dep + 1) } else { 0 };

            self.voix1.citation.clear();
            for &d in &degres_air[dep..dep + len_cit] {
                self.voix1.citation.push(plier_dans_tessiture(d as i32));
            }
            self.voix1.index_citation = 0;
            self.voix1.longueur_phrase = len_cit;
            self.voix1.restantes = len_cit;
            self.voix1.sommet = len_cit / 2;
            self.voix1.arche = true;
            self.voix1.prochaine_note = now;
            self.phrases_jouees += 1;
            return;
        }

        let len = 3 + self.hasard.indice(5); // 3 à 7 notes
        self.voix1.citation.clear();
        self.voix1.index_citation = 0;
        self.voix1.longueur_phrase = len;
        self.voix1.restantes = len;
        if self.variante == Variante::Vagues {
            self.voix1.arche = self.hasard.unite() < 0.75;
            self.voix1.sommet = if len <= 3 { 1 } else { 1 + self.hasard.indice(len - 2) };
            self.voix1.degre = if self.voix1.arche {
                DEGRE_VOIX1_MIN + self.hasard.indice(6) as i32
            } else {
                5 + self.hasard.indice(5) as i32
            };
        }
        self.voix1.prochaine_note = now;
        self.phrases_jouees += 1;
    }

    /// Joue la note courante de la phrase et prépare la suivante ou le silence.
    fn jouer_note_voix1(&mut self, now: f32, gain_global: f32, out: &mut Vec<NoteJouee>) {
        let idx_note = self.voix1.longueur_phrase - self.voix1.restantes;
        let est_derniere = self.voix1.restantes == 1;
        let en_citation = self.voix1.index_citation < self.voix1.citation.len();

        if en_citation {
            self.voix1.degre = self.voix1.citation[self.voix1.index_citation];
            self.voix1.index_citation += 1;
        } else {
            self.choisir_degre_voix1(idx_note, est_derniere);
        }

        let vol_base = self.hasard.entre(0.55, 0.78);
        let vol = match self.variante {
            Variante::Boucle => vol_base,
            Variante::Vagues => {
                // Courbe en vague : plus présent près du sommet, plus doux aux bords.
                let denom = self.voix1.longueur_phrase.max(2) as f32;
                let dist = (idx_note as f32 - self.voix1.sommet as f32).abs() / denom;
                vol_base * (1.0 - 0.30 * dist.clamp(0.0, 1.0))
            }
        };

        let indice = INDICE_VOIX1_DEBUT + (self.voix1.degre - DEGRE_VOIX1_MIN) as usize;
        out.push(NoteJouee {
            indice,
            volume: vol * gain_global,
            role: Role::Voix(Voix::Premiere),
        });

        self.voix1.restantes -= 1;
        if self.voix1.restantes == 0 {
            // Un seul écho discret en fin de phrase pour qu'elle se fonde dans le silence.
            self.differees.push((
                now + 0.90,
                NoteJouee {
                    indice,
                    volume: vol * 0.28,
                    role: Role::Voix(Voix::Premiere),
                },
            ));
            self.planifier_silence(now);
        } else {
            let delai = if en_citation {
                self.hasard.entre(1.10, 1.85)
            } else {
                match self.variante {
                    Variante::Boucle => self.hasard.entre(1.00, 1.75),
                    Variante::Vagues => {
                        let base = self.hasard.entre(1.10, 1.90);
                        if idx_note == self.voix1.sommet { base + 0.18 } else { base }
                    }
                }
            };
            self.voix1.prochaine_note = now + delai;
        }
    }

    /// Choisit le prochain degré de la 1re voix, toujours dans `DEGRE_VOIX1_MIN..=DEGRE_VOIX1_MAX`.
    fn choisir_degre_voix1(&mut self, idx_note: usize, est_derniere: bool) {
        match self.variante {
            Variante::Boucle => {
                let pas_possibles = [-3, -2, -1, -1, 1, 1, 2, 3];
                let pas = pas_possibles[self.hasard.indice(pas_possibles.len())];
                let cand = (self.voix1.degre + pas).clamp(DEGRE_VOIX1_MIN, DEGRE_VOIX1_MAX);
                self.voix1.degre = if cand == self.voix1.degre {
                    // Rebond doux aux bords de la tessiture.
                    (self.voix1.degre - pas).clamp(DEGRE_VOIX1_MIN, DEGRE_VOIX1_MAX)
                } else {
                    cand
                };
                if est_derniere && self.hasard.unite() < 0.65 {
                    // Fin stable sur tonique (La4 = 5) ou quinte (Mi4 = 3, Mi5 = 8), ou Fa♯4 (4) sur vi.
                    let cibles = if self.accord == 0 { [5, 8, 3] } else { [4, 5, 8] };
                    self.voix1.degre = cibles[self.hasard.indice(cibles.len())];
                }
            }
            Variante::Vagues => {
                if idx_note > 0 {
                    let pas_possibles = if self.voix1.arche {
                        if idx_note <= self.voix1.sommet {
                            [1, 2, 3, -1]
                        } else {
                            [-1, -2, -3, 1]
                        }
                    } else {
                        [-1, -2, -3, 1]
                    };
                    let pas = pas_possibles[self.hasard.indice(pas_possibles.len())];
                    let cand = (self.voix1.degre + pas).clamp(DEGRE_VOIX1_MIN, DEGRE_VOIX1_MAX);
                    self.voix1.degre = if cand == self.voix1.degre {
                        (self.voix1.degre - pas.signum()).clamp(DEGRE_VOIX1_MIN, DEGRE_VOIX1_MAX)
                    } else {
                        cand
                    };
                }
                if est_derniere && self.hasard.unite() < 0.55 {
                    let cibles = if self.accord == 0 { [2, 3, 5, 8] } else { [4, 5, 7, 9] };
                    self.voix1.degre = cibles[self.hasard.indice(cibles.len())];
                }
            }
        }
    }

    /// Choisit un silence court ou une grande pause après la fin d'une phrase.
    fn planifier_silence(&mut self, now: f32) {
        self.voix1.phrases_sans_pause += 1;
        let faire_grande_pause = match self.variante {
            Variante::Boucle => {
                !self.voix1.apres_grande_pause
                    && (self.voix1.phrases_sans_pause >= 5 || self.hasard.unite() < 0.36)
            }
            Variante::Vagues => {
                !self.voix1.apres_grande_pause
                    && (self.voix1.phrases_sans_pause >= 6 || self.hasard.unite() < 0.30)
            }
        };

        if faire_grande_pause {
            self.grande_pause = true;
            self.voix1.phrases_sans_pause = 0;
            self.voix1.apres_grande_pause = true;
            match self.variante {
                Variante::Boucle => {
                    self.cible_bourdon = [0.0, 0.0];
                    self.voix1.silence_jusqua = now + self.hasard.entre(32.0, 66.0);
                }
                Variante::Vagues => {
                    self.voix1.silence_jusqua = now + self.hasard.entre(20.0, 40.0);
                }
            }
        } else {
            self.voix1.apres_grande_pause = false;
            match self.variante {
                Variante::Boucle => {
                    self.voix1.silence_jusqua = now + self.hasard.entre(6.0, 20.0);
                }
                Variante::Vagues => {
                    self.voix1.silence_jusqua = now + self.hasard.entre(7.0, 18.0);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Outils purs de mesure et de rendu hors jeu
// ---------------------------------------------------------------------------------------------------

/// Mesures objectives sur un tampon audio mono.
#[derive(Clone, Copy, Debug)]
pub struct MesuresAudio {
    pub crete: f32,
    pub rms_db: f32,
    pub composante_continue: f32,
    /// Part des fenêtres de 1 s sous −50 dBFS.
    pub part_silence: f32,
    pub a_nan: bool,
}

/// Mesure la crête, le niveau RMS, la composante continue, le silence et la validité numérique.
pub fn mesurer_audio(echantillons: &[f32]) -> MesuresAudio {
    if echantillons.is_empty() {
        return MesuresAudio {
            crete: 0.0,
            rms_db: -120.0,
            composante_continue: 0.0,
            part_silence: 1.0,
            a_nan: false,
        };
    }
    let mut crete = 0.0f32;
    let mut somme = 0.0f64;
    let mut somme_carre = 0.0f64;
    let mut a_nan = false;
    for &v in echantillons {
        if !v.is_finite() {
            a_nan = true;
            continue;
        }
        let av = v.abs();
        if av > crete {
            crete = av;
        }
        let vd = v as f64;
        somme += vd;
        somme_carre += vd * vd;
    }
    let n = echantillons.len() as f64;
    let rms = (somme_carre / n).sqrt();
    let rms_db = if rms > 1e-12 { 20.0 * (rms as f32).log10() } else { -120.0 };
    let dc = (somme / n) as f32;

    // Fenêtres d'une seconde : silence sous −50 dBFS.
    let seuil = 10.0f64.powf(-50.0 / 20.0);
    let fen = FREQ_ECH as usize;
    let mut total_fen = 0usize;
    let mut silencieuses = 0usize;
    for bloc in echantillons.chunks(fen) {
        total_fen += 1;
        let sc: f64 = bloc.iter().map(|&v| (v as f64) * (v as f64)).sum();
        let r = (sc / bloc.len() as f64).sqrt();
        if r < seuil {
            silencieuses += 1;
        }
    }
    let part_silence = silencieuses as f32 / total_fen.max(1) as f32;

    MesuresAudio {
        crete,
        rms_db,
        composante_continue: dc,
        part_silence,
        a_nan,
    }
}

/// Raccord d'une boucle : `(saut entre fin et début, plus grand pas interne)`.
pub fn raccord_boucle(ech: &[f32]) -> (f32, f32) {
    if ech.len() < 2 {
        return (0.0, 0.0);
    }
    let saut = (ech[0] - ech[ech.len() - 1]).abs();
    let max_pas = ech.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    (saut, max_pas)
}

/// Rend l'ambiance seule sur `secs` secondes (à `fps` images par seconde), pour tests ou mesures.
pub fn rendre_ambiance_seule(banque: &Banque, secs: f32, fps: f32, graine: u32) -> Vec<f32> {
    let len = n_ech(secs);
    let mut mix = vec![0.0f32; len];
    let mut seq = Sequenceur::new(banque.variante, graine);
    let mut actives: Vec<(usize, usize, f32)> = Vec::new();
    let mut pos_bourdon = [0usize; 2];
    let mut i0 = 0usize;
    let mut trame = 0usize;

    while i0 < len {
        trame += 1;
        let fin = (((trame as f64) * (FREQ_ECH as f64) / (fps as f64)).round() as usize).min(len);
        let dt = (fin - i0) as f32 / FREQ_ECH as f32;
        for ev in seq.avancer(dt) {
            if ev.indice < banque.echantillons.len() {
                actives.push((ev.indice, 0, ev.volume));
            }
        }
        let vols_b = seq.volumes_bourdon();
        for k in 0..2 {
            let v = vols_b[k] * 0.9;
            let d = &banque.echantillons[k];
            for sample in &mut mix[i0..fin] {
                if v > 0.0 {
                    *sample += d[pos_bourdon[k]] * v;
                }
                pos_bourdon[k] = (pos_bourdon[k] + 1) % d.len();
            }
        }
        for voix in &mut actives {
            let s = &banque.echantillons[voix.0];
            for sample in &mut mix[i0..fin] {
                if voix.1 < s.len() {
                    *sample += s[voix.1] * voix.2;
                    voix.1 += 1;
                }
            }
        }
        actives.retain(|v| v.1 < banque.echantillons[v.0].len());
        i0 = fin;
    }

    for v in &mut mix {
        *v *= GAIN_AMBIANCE;
    }
    mix
}

// ---------------------------------------------------------------------------------------------------
// Tests unitaires
// ---------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Simule `secs` secondes de séquenceur et mesure la part de silence sur des tranches de 0,25 s.
    fn simuler_part_silence(banque: &Banque, secs: f32, graine: u32) -> f32 {
        let pas_grille = 0.25f32;
        let nb_cases = (secs / pas_grille).ceil() as usize;
        let mut audible = vec![false; nb_cases];
        let mut seq = Sequenceur::new(banque.variante, graine);
        let dt = 1.0 / 60.0;
        let trames = (secs * 60.0) as usize;

        for _ in 0..trames {
            let t0 = seq.temps();
            let notes = seq.avancer(dt);
            let vols = seq.volumes_bourdon();
            // Le bourdon bouclé franchit −50 dBFS au-delà de ~0,15 de volume.
            if vols[0] > 0.15 || vols[1] > 0.15 {
                let c = (t0 / pas_grille) as usize;
                if c < nb_cases {
                    audible[c] = true;
                }
            }
            for ev in notes {
                if ev.volume < 0.08 {
                    continue;
                }
                let dur = banque.infos[ev.indice].duree;
                let (deb, fin) = match ev.role {
                    Role::Bourdon => (t0 + 0.50, t0 + (dur - 0.75).max(0.50)),
                    Role::Voix(_) => (t0 + 0.05, t0 + (dur - 0.15).max(0.05)),
                    Role::Texture => (t0, t0 + dur),
                };
                let c0 = (deb / pas_grille).floor().max(0.0) as usize;
                let c1 = (fin / pas_grille).ceil().max(0.0) as usize;
                for c in c0..c1.min(nb_cases) {
                    audible[c] = true;
                }
            }
        }
        let sil = audible.iter().filter(|&&a| !a).count();
        sil as f32 / nb_cases as f32
    }

    #[test]
    fn determinisme_meme_graine_meme_suite() {
        for variante in [Variante::Boucle, Variante::Vagues] {
            for graine in [0u32, 42, 1337] {
                let mut a = Sequenceur::new(variante, graine);
                let mut b = Sequenceur::new(variante, graine);
                let mut c = Sequenceur::new(variante, graine.wrapping_add(1));
                let dt = 1.0 / 60.0;
                let mut diff_autre_graine = false;

                for k in 0..18_000 {
                    if k == 600 || k == 2400 {
                        let deg = (k / 600) % 8;
                        a.on_pose(deg);
                        b.on_pose(deg);
                        c.on_pose(deg);
                    }
                    let ea = a.avancer(dt);
                    let eb = b.avancer(dt);
                    let ec = c.avancer(dt);
                    assert_eq!(ea, eb, "divergence pour {variante:?}, graine {graine}, trame {k}");
                    assert_eq!(a.volumes_bourdon(), b.volumes_bourdon());
                    if ea != ec {
                        diff_autre_graine = true;
                    }
                }
                assert!(diff_autre_graine, "deux graines distinctes doivent diverger");
            }
        }
    }

    #[test]
    fn proportion_de_silence() {
        for variante in [Variante::Boucle, Variante::Vagues] {
            let banque = Banque::pre(variante);
            for graine in [1u32, 2, 3, 7] {
                let part = simuler_part_silence(&banque, 1800.0, graine);
                assert!(
                    (0.30..=0.60).contains(&part),
                    "silence hors [30%, 60%] pour {variante:?} (graine {graine}) : {:.1}%",
                    part * 100.0
                );
            }
        }
    }

    #[test]
    fn aucune_note_hors_de_la_gamme() {
        for base in [BASE_PRE, BASE_JARDIN, BASE_ATELIER] {
            for variante in [Variante::Boucle, Variante::Vagues] {
                let banque = Banque::construire(base, variante);
                assert_eq!(banque.echantillons.len(), banque.infos.len());
                for (idx, info) in banque.infos.iter().enumerate() {
                    assert!(
                        est_dans_gamme(base, info.freq_hz, 5.0),
                        "échantillon {idx} ({:?}, {:.2} Hz) hors gamme de {base} Hz",
                        info.role,
                        info.freq_hz
                    );
                }

                // Vérifie toutes les notes émises sur 30 min, avec poses et airs gagnés.
                let mut seq = Sequenceur::new(variante, 99);
                let airs = [AirGagne { id: 1, degres: vec![0, 3, 6, 1, 4, 7, 2, 5] }];
                seq.charger_airs(&airs, Some(2));
                let dt = 1.0 / 60.0;
                let mut total_emises = 0usize;
                for k in 0..108_000 {
                    if k % 420 == 200 {
                        seq.on_pose((k / 420) % 11);
                    }
                    for ev in seq.avancer(dt) {
                        assert!(ev.indice < banque.infos.len());
                        let hz = banque.infos[ev.indice].freq_hz;
                        assert!(
                            est_dans_gamme(base, hz, 5.0),
                            "note émise {:.2} Hz hors gamme de {base} Hz",
                            hz
                        );
                        total_emises += 1;
                    }
                }
                assert!(total_emises > 50, "trop peu de notes émises");
            }
        }
    }

    #[test]
    fn volume_crete_sous_pose() {
        for variante in [Variante::Boucle, Variante::Vagues] {
            let banque = Banque::pre(variante);
            assert!(
                banque.duree_totale() <= PLAFOND_BANQUE_SECS,
                "banque {variante:?} trop longue : {:.2} s",
                banque.duree_totale()
            );
            let mix = rendre_ambiance_seule(&banque, 180.0, 60.0, 7);
            let m = mesurer_audio(&mix);
            assert!(!m.a_nan, "NaN ou Inf détecté pour {variante:?}");
            assert!(
                m.crete < CRETE_POSE_REF,
                "crête {:?} ({:.3}) >= pose ({:.3})",
                variante,
                m.crete,
                CRETE_POSE_REF
            );
            assert!(
                m.crete < 0.25,
                "crête {variante:?} ({:.3}) >= 0,25",
                m.crete
            );
            assert!(
                m.crete > 0.03,
                "signal {variante:?} quasi muet ({:.4})",
                m.crete
            );
            assert!(
                m.composante_continue.abs() < 1e-3,
                "composante continue trop forte pour {variante:?} : {:.6}",
                m.composante_continue
            );
        }
    }

    #[test]
    fn raccords_et_enveloppes() {
        let b_boucle = Banque::pre(Variante::Boucle);
        assert!(b_boucle.duree_totale() <= 20.0);
        for k in [INDICE_BOURDON_I, INDICE_BOURDON_VI] {
            assert!(b_boucle.infos[k].boucle);
            let (saut, max_pas) = raccord_boucle(&b_boucle.echantillons[k]);
            assert!(
                saut <= max_pas * 1.1,
                "raccord brusque sur bourdon {k} : saut {saut:.5} > pas max {max_pas:.5}"
            );
            let m = mesurer_audio(&b_boucle.echantillons[k]);
            assert!(!m.a_nan && m.composante_continue.abs() < 1e-3);
        }

        let b_vagues = Banque::pre(Variante::Vagues);
        assert!(b_vagues.duree_totale() <= PLAFOND_BANQUE_SECS);
        for k in [INDICE_BOURDON_I, INDICE_BOURDON_VI] {
            assert!(!b_vagues.infos[k].boucle);
            let dur = b_vagues.infos[k].duree;
            assert!((7.0..=11.0).contains(&dur), "vague {k} hors [7, 11] s : {dur:.2}");
            let ech = &b_vagues.echantillons[k];
            assert!(ech[0].abs() < 1e-4, "début de vague non nul");
            assert!(ech[ech.len() - 1].abs() < 1e-4, "fin de vague non nulle");
            let m = mesurer_audio(ech);
            assert!(!m.a_nan && m.composante_continue.abs() < 1e-3);
        }
    }

    #[test]
    fn rien_en_pause_et_effacement_victoire() {
        for variante in [Variante::Boucle, Variante::Vagues] {
            let mut seq = Sequenceur::new(variante, 5);
            let dt = 1.0 / 60.0;
            for _ in 0..600 {
                seq.avancer(dt);
            }
            seq.on_pause(true);
            for _ in 0..300 {
                assert!(seq.avancer(dt).is_empty(), "note émise pendant la pause");
            }
            assert!(seq.gain_courant() <= 1e-5, "fondu de pause incomplet");

            seq.on_pause(false);
            for _ in 0..120 {
                seq.avancer(dt);
            }
            assert!(seq.gain_courant() > 0.95);

            seq.on_victoire();
            for _ in 0..35 {
                assert!(seq.avancer(dt).is_empty(), "note émise après victoire");
            }
            assert!(seq.gain_courant() <= 1e-5, "effacement de victoire > 0,5 s");
        }
    }

    #[test]
    fn courtoisie_et_echo_pose() {
        let dt = 1.0 / 60.0;
        let indice_mi5 = INDICE_VOIX1_DEBUT + (8 - DEGRE_VOIX1_MIN) as usize;
        let mut echos_declenches = 0usize;

        for graine in 0..30u32 {
            let mut seq = Sequenceur::new(Variante::Boucle, graine);
            // Avance juste avant le début de la 1re phrase (2,8 s).
            for _ in 0..150 {
                seq.avancer(dt);
            }
            let t_pose = seq.temps();
            seq.on_pose(3);
            let mut t_phrase = None;
            let mut echo_vu = false;
            for _ in 0..360 {
                for ev in seq.avancer(dt) {
                    if ev.role == Role::Voix(Voix::Premiere) {
                        if (seq.temps() - t_pose - RETARD_ECHO_POSE_SECS).abs() < 0.05 {
                            assert_eq!(ev.indice, indice_mi5);
                            echo_vu = true;
                        } else if t_phrase.is_none() {
                            t_phrase = Some(seq.temps());
                        }
                    }
                }
            }
            if echo_vu {
                echos_declenches += 1;
            }
            let tp = t_phrase.expect("la phrase doit démarrer après la courtoisie");
            assert!(
                tp - t_pose >= COURTOISIE_SECS - 0.03,
                "courtoisie non respectée : écart {:.2} s",
                tp - t_pose
            );
        }
        // Environ 30 % sur 30 essais : au moins quelques échos, jamais systématique.
        assert!(
            (2..=18).contains(&echos_declenches),
            "taux d'écho inhabituel : {echos_declenches}/30"
        );
    }

    #[test]
    fn jamais_air_grille_en_cours() {
        let air_courant = AirGagne { id: 42, degres: vec![0, 2, 4, 1, 3] };
        let air_ancien = AirGagne { id: 99, degres: vec![4, 1, 3, 0, 2] };

        let mut seq = Sequenceur::new(Variante::Boucle, 7);
        seq.charger_airs(&[air_courant.clone(), air_ancien.clone()], Some(42));
        assert!(!seq.contient_air(42));
        assert!(seq.contient_air(99));
        assert_eq!(seq.airs_retenus(), 1);

        // Si seul l'air de la grille en cours est fourni, aucun air n'est conservé.
        seq.charger_airs(&[air_courant], Some(42));
        assert_eq!(seq.airs_retenus(), 0);

        // `nouvelle_grille` retire également un identifiant déjà présent.
        seq.charger_airs(&[air_ancien], None);
        assert!(seq.contient_air(99));
        seq.nouvelle_grille(Some(99));
        assert!(!seq.contient_air(99));
    }

    #[test]
    fn variete_suites_cinq_notes() {
        for variante in [Variante::Boucle, Variante::Vagues] {
            let mut seq = Sequenceur::new(variante, 21);
            let dt = 1.0 / 60.0;
            let mut notes = Vec::new();
            for _ in 0..108_000 {
                for ev in seq.avancer(dt) {
                    // Ignore l'écho final plus bas (vol < 0,35) pour compter les notes de phrases.
                    if ev.role == Role::Voix(Voix::Premiere) && ev.volume >= 0.35 {
                        notes.push(ev.indice);
                    }
                }
            }
            let total = notes.len().saturating_sub(4);
            assert!(total >= 150, "trop peu de notes sur 30 min pour {variante:?} : {total}");
            let mut uniques = HashSet::new();
            for w in notes.windows(5) {
                uniques.insert([w[0], w[1], w[2], w[3], w[4]]);
            }
            let ratio = uniques.len() as f32 / total as f32;
            assert!(
                ratio > 0.85,
                "variété trop faible pour {variante:?} : {:.1}% ({}/{})",
                ratio * 100.0,
                uniques.len(),
                total
            );
        }
    }

    #[test]
    fn baisse_indice_et_polyphonie() {
        let banque = Banque::pre(Variante::Vagues);
        let mut seq = Sequenceur::new(Variante::Vagues, 15);
        assert_eq!(seq.voix_actives().compte(), 1);

        let dt = 1.0 / 60.0;
        seq.on_indice();
        seq.avancer(dt);
        assert!((seq.gain_courant() - 0.5).abs() < 1e-4, "baisse d'indice attendue à −6 dB");
        for _ in 0..130 {
            seq.avancer(dt);
        }
        assert!((seq.gain_courant() - 1.0).abs() < 1e-4, "retour après 2 s attendu");

        // Vérifie la polyphonie maximale de la 1re voix sur 10 minutes.
        let mut fin_notes: Vec<f32> = Vec::new();
        let mut max_simultanee = 0usize;
        for _ in 0..36_000 {
            let notes = seq.avancer(dt);
            let now = seq.temps();
            fin_notes.retain(|&t_fin| t_fin > now);
            for ev in notes {
                if matches!(ev.role, Role::Voix(_)) {
                    fin_notes.push(now + banque.infos[ev.indice].duree);
                }
            }
            max_simultanee = max_simultanee.max(fin_notes.len());
        }
        assert!(
            max_simultanee <= 2,
            "polyphonie de la 1re voix dépassée : {max_simultanee}"
        );
    }
}
