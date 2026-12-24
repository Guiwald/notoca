//! Essai du son de la croix (fonctionnalité Cargo `croix-essai`, éteinte par défaut) : trois sons doux à comparer
//! en jouant, à côté du froissement de la v1.4.2, que le propriétaire trouve trop dur (« Il faut que ça soit doux »,
//! 22/12/2026).
//!
//! Doux par construction : une attaque en cosinus de 8 ms ou plus, presque rien au-dessus de 1,5 kHz, une fin qui
//! arrive à zéro sans claquer, et moins de 100 ms (le son est fini quand le second toucher pose une pièce).
//!
//! Les hauteurs : la et mi, les deux seules notes communes aux gammes des univers (la majeur pentatonique pour le
//! Pré et, à peu près, le Jardin ; do pour l'Atelier et la Flotte). La croix s'entend juste avant chaque note de
//! pose : elle est donc dans sa gamme, quel que soit l'univers.
//!
//! Leur niveau a doublé (+6 dB) le 24/12/2026 : on les entendait à peine derrière la musique.
//!
//! Sans dépendance : l'outil de mesure (hors du dépôt) inclut ce fichier tel quel.

const RATE: f32 = 22050.0;
const TAU: f32 = std::f32::consts::TAU;

const LA4: f32 = 440.0;
const LA5: f32 = 880.0;
const MI4: f32 = 329.63;
const MI5: f32 = 659.26;

/// Les choix du sélecteur, dans l'ordre : le son de la v1.4.2, puis les trois nouveaux.
pub const NOMS: [&str; 4] = ["Actuel", "Goutte", "Marimba", "Papier"];

/// Le son de la croix pour le choix `k` (1 à 3 ; 0 est le son de la v1.4.2, dans `sfx.rs`).
pub fn croix(k: usize) -> Vec<f32> {
    match k {
        1 => goutte(LA4, LA5, 0.095, 0.1860),
        2 => marimba(MI5, MI4, 0.14, 0.095, 0.1880),
        _ => papier(77, 1000.0, 0.095, 0.028, 1.34),
    }
}

/// Le son d'une croix qu'on enlève, assorti au choix `k` : le même geste à l'envers, un peu plus bas de niveau.
pub fn efface(k: usize) -> Vec<f32> {
    match k {
        1 => goutte(LA5, LA4, 0.085, 0.1360),
        2 => marimba(LA4, LA4 * 0.5, 0.65, 0.085, 0.1600),
        _ => papier(78, 800.0, 0.075, 0.020, 1.54),
    }
}

/// Une enveloppe sans angle : montée en cosinus pendant `attaque`, extinction exponentielle (`tau`), et les 25
/// dernières millisecondes en cosinus jusqu'à zéro.
fn enveloppe(t: f32, attaque: f32, tau: f32, dur: f32) -> f32 {
    let montee = if t < attaque { 0.5 - 0.5 * (TAU * 0.5 * t / attaque).cos() } else { 1.0 };
    let chute = if t < attaque { 1.0 } else { (-(t - attaque) / tau).exp() };
    let reste = ((dur - t) / 0.025).clamp(0.0, 1.0);
    montee * chute * (0.5 - 0.5 * (TAU * 0.5 * reste).cos())
}

fn echantillons(dur: f32) -> usize {
    (dur * RATE) as usize
}

/// Goutte feutrée : un sinus seul, qui glisse d'une octave en 45 ms (la bulle d'une goutte d'eau monte).
fn goutte(de: f32, a: f32, dur: f32, gain: f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    (0..echantillons(dur))
        .map(|i| {
            let t = i as f32 / RATE;
            let x = (t / 0.045).min(1.0);
            let x = x * x * (3.0 - 2.0 * x);
            ph = (ph + de * (a / de).powf(x) / RATE).fract();
            (ph * TAU).sin() * enveloppe(t, 0.012, 0.030, dur) * gain
        })
        .collect()
}

/// Marimba étouffée : la note `f`, une part `octave` de son octave, vite éteinte (le bois), et le corps `grave`
/// (qu'un petit haut-parleur ne rend presque pas).
fn marimba(f: f32, grave: f32, octave: f32, dur: f32, gain: f32) -> Vec<f32> {
    (0..echantillons(dur))
        .map(|i| {
            let t = i as f32 / RATE;
            let s = (TAU * f * t).sin() + octave * (TAU * 2.0 * f * t).sin() * (-t / 0.015).exp() + 0.35 * (TAU * grave * t).sin();
            s * enveloppe(t, 0.010, 0.024, dur) * gain
        })
        .collect()
}

/// Souffle de papier très sombre : du bruit dont il ne reste que le grave (passe-haut à 400 Hz, puis trois
/// passe-bas de suite à `haut`, soit 36 dB par octave), dans une enveloppe ronde.
fn papier(graine: u32, haut: f32, dur: f32, attaque: f32, gain: f32) -> Vec<f32> {
    let mut g = graine;
    let mut filtres = [Filtre::passe_haut(400.0), Filtre::passe_bas(haut), Filtre::passe_bas(haut), Filtre::passe_bas(haut)];
    let mut bruit = move || {
        g ^= g << 13;
        g ^= g >> 17;
        g ^= g << 5;
        let x = (g as f32 / u32::MAX as f32) * 2.0 - 1.0;
        filtres.iter_mut().fold(x, |x, f| f.passe(x))
    };
    // Les filtres se remplissent avant que le son commence.
    for _ in 0..echantillons(0.02) {
        bruit();
    }
    (0..echantillons(dur)).map(|i| bruit() * enveloppe(i as f32 / RATE, attaque, 0.030, dur) * gain).collect()
}

/// Filtre du 2e ordre (Butterworth).
struct Filtre {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

impl Filtre {
    fn passe_bas(f0: f32) -> Filtre {
        let c = (TAU * f0 / RATE).cos();
        Filtre::nouveau(f0, [(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0])
    }

    fn passe_haut(f0: f32) -> Filtre {
        let c = (TAU * f0 / RATE).cos();
        Filtre::nouveau(f0, [(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0])
    }

    fn nouveau(f0: f32, b: [f32; 3]) -> Filtre {
        let w = TAU * f0 / RATE;
        let al = w.sin() * std::f32::consts::FRAC_1_SQRT_2;
        let a0 = 1.0 + al;
        Filtre { b: b.map(|v| v / a0), a: [-2.0 * w.cos() / a0, (1.0 - al) / a0], x: [0.0; 2], y: [0.0; 2] }
    }

    fn passe(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1] - self.a[0] * self.y[0] - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}
