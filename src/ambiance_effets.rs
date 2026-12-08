//! Les effets de la musique de base, cuits dans les sons au chargement de la banque.
//!
//! Le jeu n'a pas de bus d'effets en temps réel : chaque son est un tableau d'échantillons joué tel quel. La
//! réverbération, l'écho, le chorus et le trémolo se calculent donc ici, hors ligne et en mono, à `FREQ_ECH`.
//! La queue de réverbération allonge chaque son : c'est ce qui coûte (voir `PLAFOND_BANQUE_BASE_SECS`).
//!
//! Les réglages viennent des pratiques courantes de production (réverbération de salle avec pré-délai et
//! retour filtré dans le grave, écho filtré, chorus lent) : voir `docs/idees/musique_de_base.md`.

use super::FREQ_ECH;
use std::f32::consts::PI;

const FS: f32 = FREQ_ECH as f32;

// ---------------------------------------------------------------------------------------------------
// Filtres
// ---------------------------------------------------------------------------------------------------

/// Filtre biquadratique (formules RBJ), en forme directe transposée.
#[derive(Clone, Copy, Debug)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn normalise(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Self {
        Self { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: a1 / a0, a2: a2 / a0, z1: 0.0, z2: 0.0 }
    }

    fn w_alpha(fc: f32, q: f32) -> (f32, f32) {
        let w = 2.0 * PI * (fc / FS).min(0.49);
        (w, w.sin() / (2.0 * q))
    }

    /// Passe-haut de coupure `fc` (12 dB par octave).
    pub fn passe_haut(fc: f32, q: f32) -> Self {
        let (w, a) = Self::w_alpha(fc, q);
        let c = w.cos();
        Self::normalise((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }

    /// Passe-bas de coupure `fc` (12 dB par octave).
    pub fn passe_bas(fc: f32, q: f32) -> Self {
        let (w, a) = Self::w_alpha(fc, q);
        let c = w.cos();
        Self::normalise((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }

    /// Cloche (creux ou bosse de `gain_db`) centrée sur `fc`.
    pub fn cloche(fc: f32, q: f32, gain_db: f32) -> Self {
        let (w, a) = Self::w_alpha(fc, q);
        let c = w.cos();
        let g = 10f32.powf(gain_db / 40.0);
        Self::normalise(1.0 + a * g, -2.0 * c, 1.0 - a * g, 1.0 + a / g, -2.0 * c, 1.0 - a / g)
    }

    /// Filtre un échantillon.
    pub fn traiter(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    /// Filtre tout un son (en place).
    pub fn appliquer(mut self, ech: &mut [f32]) {
        for v in ech.iter_mut() {
            *v = self.traiter(*v);
        }
    }
}

/// Passe-bas à un pôle (l'amortissement des aigus dans la réverbération).
#[derive(Clone, Copy, Debug)]
struct PasseBas1 {
    a: f32,
    z: f32,
}

impl PasseBas1 {
    fn new(fc: f32) -> Self {
        Self { a: 1.0 - (-2.0 * PI * fc / FS).exp(), z: 0.0 }
    }

    fn traiter(&mut self, x: f32) -> f32 {
        self.z += self.a * (x - self.z);
        self.z
    }
}

/// Passe-tout de Schroeder : diffuse sans colorer.
struct PasseTout {
    buf: Vec<f32>,
    pos: usize,
    g: f32,
}

impl PasseTout {
    fn new(len: usize, g: f32) -> Self {
        Self { buf: vec![0.0; len.max(1)], pos: 0, g }
    }

    fn traiter(&mut self, x: f32) -> f32 {
        let d = self.buf[self.pos];
        let y = d - self.g * x;
        self.buf[self.pos] = x + self.g * y;
        self.pos = (self.pos + 1) % self.buf.len();
        y
    }
}

// ---------------------------------------------------------------------------------------------------
// Réverbération
// ---------------------------------------------------------------------------------------------------

/// Réglages d'une réverbération de salle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamsReverb {
    /// Temps de décroissance de 60 dB (s).
    pub rt60: f32,
    /// Pré-délai (s) : l'attaque reste nette, la salle arrive après.
    pub pre_delai: f32,
    /// Fréquence au-dessus de laquelle la queue s'éteint plus vite (Hz).
    pub amorti_hz: f32,
    /// Coupure du passe-haut à l'entrée : la queue ne bave pas dans le grave (Hz).
    pub passe_haut_hz: f32,
}

/// Longueurs des 8 lignes (nombres premiers, en échantillons à 22 050 Hz) : 16 202 au total, au-delà de
/// 0,15 × RT60 × FS pour un RT60 de 4,9 s (en dessous, la queue « sonne » sur quelques fréquences).
const LIGNES_FDN: [usize; 8] = [1303, 1493, 1723, 1931, 2131, 2341, 2539, 2741];

/// Diffuseurs d'entrée (ceux de la plaque de Dattorro, ramenés à 22 050 Hz) et leurs coefficients.
const DIFFUSEURS: [(usize, f32); 4] = [(105, 0.75), (79, 0.75), (281, 0.625), (205, 0.625)];

/// La part humide seule d'une réverbération de `entree`, sur `len` échantillons (la queue comprise) : quatre
/// diffuseurs, puis un réseau de 8 lignes à réinjection mêlées par une matrice de Hadamard, chacune amortie
/// dans l'aigu.
pub fn reverberer(entree: &[f32], p: &ParamsReverb, len: usize) -> Vec<f32> {
    let pre = (p.pre_delai * FS).round() as usize;
    let mut hp1 = Biquad::passe_haut(p.passe_haut_hz, 0.707);
    let mut hp2 = Biquad::passe_haut(p.passe_haut_hz, 0.707);
    let mut diff: Vec<PasseTout> = DIFFUSEURS.iter().map(|&(l, g)| PasseTout::new(l, g)).collect();
    let mut lignes: Vec<Vec<f32>> = LIGNES_FDN.iter().map(|&l| vec![0.0; l]).collect();
    let mut pos = [0usize; 8];
    let gains: [f32; 8] = LIGNES_FDN.map(|l| 10f32.powf(-3.0 * l as f32 / (p.rt60 * FS)));
    let mut amortis = [PasseBas1::new(p.amorti_hz); 8];
    let norme = 1.0 / 8f32.sqrt();
    let mut out = vec![0.0f32; len];
    for (i, o) in out.iter_mut().enumerate() {
        let x = if i >= pre && i - pre < entree.len() { entree[i - pre] } else { 0.0 };
        let mut d = hp2.traiter(hp1.traiter(x));
        for a in diff.iter_mut() {
            d = a.traiter(d);
        }
        // Sorties des lignes, amorties et atténuées.
        let mut v = [0.0f32; 8];
        let mut y = 0.0f32;
        for k in 0..8 {
            let s = lignes[k][pos[k]];
            y += if k % 2 == 0 { s } else { -s };
            v[k] = amortis[k].traiter(s) * gains[k];
        }
        // Matrice de Hadamard 8 × 8 (transformée rapide), normalisée : sans perte.
        let mut h = 1;
        while h < 8 {
            for i0 in (0..8).step_by(2 * h) {
                for j in i0..i0 + h {
                    let (a, b) = (v[j], v[j + h]);
                    v[j] = a + b;
                    v[j + h] = a - b;
                }
            }
            h *= 2;
        }
        for k in 0..8 {
            lignes[k][pos[k]] = v[k] * norme + d * 0.5;
            pos[k] = (pos[k] + 1) % LIGNES_FDN[k];
        }
        *o = y * 0.25;
    }
    out
}

// ---------------------------------------------------------------------------------------------------
// Écho, chorus, trémolo
// ---------------------------------------------------------------------------------------------------

/// Les répétitions seules d'un écho : retard `retard` (s), réinjection `reinjection`, chaque répétition filtrée
/// (plus sourde et sans grave, comme une bande), sur `len` échantillons.
pub fn echo(entree: &[f32], retard: f32, reinjection: f32, passe_bas_hz: f32, passe_haut_hz: f32, len: usize) -> Vec<f32> {
    let l = ((retard * FS).round() as usize).max(1);
    let mut ligne = vec![0.0f32; l];
    let mut pos = 0usize;
    let mut pb = Biquad::passe_bas(passe_bas_hz, 0.707);
    let mut ph = Biquad::passe_haut(passe_haut_hz, 0.707);
    let mut ph2 = Biquad::passe_haut(passe_haut_hz, 0.707);
    let mut out = vec![0.0f32; len];
    for (i, o) in out.iter_mut().enumerate() {
        let x = entree.get(i).copied().unwrap_or(0.0);
        let r = ph2.traiter(ph.traiter(pb.traiter(ligne[pos])));
        ligne[pos] = x + reinjection * r;
        pos = (pos + 1) % l;
        *o = r;
    }
    out
}

/// Chorus mono : deux copies retardées d'environ `retard_ms`, modulées de ± `profondeur_ms` à `vitesse_hz` en
/// opposition de phase, ajoutées au son à `melange`. Cela épaissit comme plusieurs instruments à l'unisson.
pub fn chorus(ech: &[f32], retard_ms: f32, profondeur_ms: f32, vitesse_hz: f32, melange: f32) -> Vec<f32> {
    let base = retard_ms * 0.001 * FS;
    let prof = profondeur_ms * 0.001 * FS;
    let lire = |pos: f32| -> f32 {
        if pos < 0.0 {
            return 0.0;
        }
        let i = pos.floor() as usize;
        let f = pos - i as f32;
        let a = ech.get(i).copied().unwrap_or(0.0);
        let b = ech.get(i + 1).copied().unwrap_or(0.0);
        a + (b - a) * f
    };
    ech.iter()
        .enumerate()
        .map(|(i, &x)| {
            let t = i as f32 / FS;
            let m = (2.0 * PI * vitesse_hz * t).sin();
            let c1 = lire(i as f32 - (base + prof * m));
            let c2 = lire(i as f32 - (base * 1.31 - prof * m));
            x + melange * 0.5 * (c1 + c2)
        })
        .collect()
}

/// Trémolo : le volume ondule de `profondeur` (0 à 1) à `vitesse_hz`.
pub fn tremolo(ech: &mut [f32], vitesse_hz: f32, profondeur: f32) {
    for (i, v) in ech.iter_mut().enumerate() {
        let t = i as f32 / FS;
        *v *= 1.0 - profondeur * 0.5 * (1.0 - (2.0 * PI * vitesse_hz * t).cos());
    }
}

/// Fondu de sortie en cosinus sur les `secs` dernières secondes (aucun clic à la coupe d'une queue).
pub fn fondu_sortie(ech: &mut [f32], secs: f32) {
    let n = ((secs * FS) as usize).min(ech.len());
    let len = ech.len();
    for k in 0..n {
        let x = k as f32 / n as f32;
        ech[len - 1 - k] *= 0.5 - 0.5 * (PI * x).cos();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_reverb_decroit_au_rythme_demande() {
        // Une impulsion, RT60 2 s : de la 0,5e à la 1,5e seconde, la queue perd environ 30 dB.
        let p = ParamsReverb { rt60: 2.0, pre_delai: 0.0, amorti_hz: 9000.0, passe_haut_hz: 40.0 };
        let mut imp = vec![0.0f32; 64];
        imp[0] = 1.0;
        let w = reverberer(&imp, &p, (2.5 * FS) as usize);
        let rms = |a: f32, b: f32| {
            let s = &w[(a * FS) as usize..(b * FS) as usize];
            (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt()
        };
        let chute = 20.0 * (rms(0.4, 0.6) / rms(1.4, 1.6)).log10();
        assert!((22.0..38.0).contains(&chute), "chute {chute:.1} dB");
        assert!(w.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn les_lignes_sont_premieres_entre_elles() {
        let pgcd = |mut a: usize, mut b: usize| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        for (i, &a) in LIGNES_FDN.iter().enumerate() {
            for &b in &LIGNES_FDN[i + 1..] {
                assert_eq!(pgcd(a, b), 1);
            }
        }
    }

    #[test]
    fn le_passe_haut_coupe_le_grave() {
        let sinus = |f: f32| -> Vec<f32> { (0..22050).map(|i| (2.0 * PI * f * i as f32 / FS).sin()).collect() };
        let niveau = |mut s: Vec<f32>| {
            Biquad::passe_haut(250.0, 0.707).appliquer(&mut s);
            s[11025..].iter().fold(0.0f32, |m, v| m.max(v.abs()))
        };
        assert!(niveau(sinus(60.0)) < 0.1);
        assert!(niveau(sinus(1000.0)) > 0.9);
    }
}
