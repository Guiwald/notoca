//! L'aperçu d'une musique d'univers gagnée (retour du 6/12/2026) : un toucher sur la croche de la
//! cérémonie, ou dans la Vitrine quand on allume la musique, fait entendre la montée de cet univers à plein,
//! pendant quelques secondes, avec des poses simulées (chacune joue sa note, comme en partie).
//!
//! Rien n'est écrit dans la sauvegarde : le réglage « Ambiance » ne change pas. Pendant l'aperçu, la boucle
//! principale garde en mémoire la banque de cet univers, ne coupe pas l'ambiance hors d'une grille, et lui
//! prête un volume si « Ambiance » est éteint (`main.rs`).

use macroquad::prelude::*;
use regions::ambiance::{Base, Musique, Partie, Sequenceur, Univers, GAINS_CRANS};
use std::cell::RefCell;

use crate::sfx::Audio;

/// Durée de l'aperçu à plein (s), puis de son fondu.
const DUREE: f32 = 12.0;
const FONDU: f32 = 1.5;
/// Une pose simulée toutes les `POSE` secondes.
const POSE: f32 = 1.1;
/// Le volume prêté quand « Ambiance » est éteint (celui que « Essayer » allumerait : le 2e cran sur 3).
pub const VOLUME_PRETE: f32 = GAINS_CRANS[2];
/// Au-delà, la banque n'a pas pu se préparer : l'aperçu renonce (s).
const ATTENTE_MAX: f32 = 10.0;

struct Apercu {
    univers: usize,
    /// La musique de base (accordée sur l'univers), ou rien pour la musique de l'univers.
    base: Option<Base>,
    /// Les notes et mesures de pouls lancées (pour la vérification).
    notes: u32,
    musique: Musique,
    /// Temps écoulé depuis que la banque est prête.
    t: f32,
    attente: f32,
    pose: f32,
}

thread_local! {
    static APERCU: RefCell<Option<Apercu>> = const { RefCell::new(None) };
    /// `NOTOCA_APERCU=<univers 0 à 3>` (ordinateur seulement) : au lancement, l'aperçu de cet univers, à -60 dB
    /// et sans notes de pièces ; chaque étape s'écrit sur la sortie d'erreur, puis le jeu se ferme.
    /// `NOTOCA_APERCU=base` : de même pour la musique de base (`collection::base_choisie`), au Pré.
    /// `NOTOCA_ECOUTE=base` (ou `=<univers>`) : le même aperçu au lancement, mais audible, sans fermer le jeu.
    static VERIF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// La vérification sans écoute (voir `VERIF`), demandée au lancement.
#[cfg(not(target_arch = "wasm32"))]
pub fn verification_demandee() {
    // `NOTOCA_ECOUTE=base` (ou un univers) : le même aperçu, mais qu'on entend, et le jeu continue ensuite.
    if let Ok(v) = std::env::var("NOTOCA_ECOUTE") {
        match v.as_str() {
            "base" => lancer_avec(0, Some(crate::collection::base_choisie())),
            _ => lancer(v.parse::<usize>().unwrap_or(0)),
        }
        return;
    }
    let Ok(v) = std::env::var("NOTOCA_APERCU") else { return };
    if v == "base" {
        VERIF.with(|v| v.set(true));
        let b = crate::collection::base_choisie();
        eprintln!("aperçu : vérification, musique de base {}", b.slug());
        lancer_avec(0, Some(b));
    } else if let Ok(k) = v.parse::<usize>() {
        VERIF.with(|v| v.set(true));
        eprintln!("aperçu : vérification, univers {k}");
        lancer(k);
    }
}

#[cfg(target_arch = "wasm32")]
pub fn verification_demandee() {}

fn verif() -> bool {
    VERIF.with(|v| v.get())
}

/// Lance l'aperçu de la musique de l'univers `k` (0 à 3).
pub fn lancer(k: usize) {
    lancer_avec(k, None);
}

/// Lance l'aperçu de la musique de base `base` (accordée sur l'univers `k`), ou de celle de l'univers.
fn lancer_avec(k: usize, base: Option<Base>) {
    let graine = rand::gen_range(1u32, u32::MAX);
    let u = Univers::TOUS[k.min(3)];
    let seq = match base {
        Some(b) => Sequenceur::de_base(b, u, graine),
        None => Sequenceur::pour(u, false, graine),
    };
    APERCU.with(|a| {
        *a.borrow_mut() = Some(Apercu { univers: k.min(3), base, notes: 0, musique: Musique::new(seq, graine), t: 0.0, attente: 0.0, pose: 0.3 });
    });
}

/// Arrête l'aperçu tout de suite (une grille commence, on change d'écran, la cérémonie se ferme).
pub fn arreter(audio: &Audio) {
    if APERCU.with(|a| a.borrow_mut().take()).is_some() {
        audio.ambient_stop();
    }
}

/// Un toucher : lance l'aperçu de `k`, ou l'arrête s'il joue déjà.
pub fn basculer(k: usize, audio: &Audio) {
    if banque() == Some((k, None)) {
        arreter(audio);
    } else {
        arreter(audio);
        lancer(k);
    }
}

/// L'univers dont l'aperçu joue (ou attend sa banque).
pub fn univers() -> Option<usize> {
    APERCU.with(|a| a.borrow().as_ref().map(|a| a.univers))
}

/// La banque voulue par l'aperçu : son univers, et la musique de base s'il en joue une.
pub fn banque() -> Option<(usize, Option<Base>)> {
    APERCU.with(|a| a.borrow().as_ref().map(|a| (a.univers, a.base)))
}

pub fn actif() -> bool {
    univers().is_some()
}

/// À chaque image, une fois les sons prêts.
pub fn image(audio: &Audio) {
    let dt = get_frame_time().clamp(0.0, 0.1);
    let fini = APERCU.with(|cell| {
        let mut cell = cell.borrow_mut();
        let Some(a) = cell.as_mut() else { return false };
        let pret = audio.ambient.as_ref().is_some_and(|b| b.universe == a.univers && b.base == a.base);
        if !pret {
            a.attente += dt;
            return a.attente > ATTENTE_MAX;
        }
        if a.t == 0.0 && verif() {
            eprintln!("aperçu : banque prête après {:.2} s", a.attente);
        }
        a.t += dt;
        if a.t >= DUREE {
            // Le fond (bourdons, textures, pouls) descend, puis tout se tait.
            let f = 1.0 - (a.t - DUREE) / FONDU;
            audio.ambient_fade(f.max(0.0));
            if f <= 0.0 && verif() {
                eprintln!("aperçu : fini, {} sons lancés en {:.1} s", a.notes, DUREE);
            }
            return f <= 0.0;
        }
        // Les poses simulées : une note de pièce, et la mélodie qui y répond.
        if a.t >= a.pose {
            let degre = rand::gen_range(0usize, 8);
            a.musique.seq.on_pose(degre);
            if !verif() {
                audio.place(a.univers, degre);
            }
            a.pose += POSE;
        }
        // La montée est à son sommet : comme une grille dont toutes les pièces sont posées.
        let mut image = a.musique.image(dt, Partie { geste: true, poses: 1, total: 1, secs: a.t, t: a.t, prete: true, ..Default::default() });
        a.notes += image.notes.len() as u32 + image.pouls.is_some() as u32;
        if verif() {
            image.notes.iter_mut().map(|n| &mut n.1).chain(image.pouls.as_mut()).for_each(|v| *v *= 0.001);
        }
        audio.musique(&image);
        false
    });
    if fini {
        let renonce = APERCU.with(|a| a.borrow().as_ref().is_some_and(|a| a.t == 0.0));
        arreter(audio);
        if verif() {
            if renonce {
                eprintln!("aperçu : la banque ne s'est pas préparée");
            }
            std::process::exit(if renonce { 1 } else { 0 });
        }
    }
}
