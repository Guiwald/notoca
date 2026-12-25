//! L'essai du son de la croix, côté jeu (fonctionnalité `croix-essai`) : les sons chargés et le sélecteur, une
//! rangée de quatre boutons en bas de la grille. Toucher un bouton choisit le son, le fait entendre, et le garde
//! pour les lancements suivants. La synthèse est dans `src/croix_essai.rs`.

use std::cell::Cell;

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
#[cfg(not(feature = "boites-essai"))]
use {
    crate::gfx::*,
    crate::ui::{self, Input},
    crate::univers::Universe,
    macroquad::prelude::*,
};

use crate::i18n::{tr, T};
use crate::sfx::Sfx;
use crate::{save, Ctx};
use regions::croix_essai::{croix, efface, NOMS};

/// Au premier lancement, le premier des trois nouveaux.
const DEPART: usize = 1;

#[derive(Default)]
pub struct Sons {
    choix: Cell<usize>,
    /// La croix et son effacement, pour les choix 1 à 3.
    sons: Vec<(Sound, Sound)>,
}

/// Synthétise et charge les trois paires de sons, et relit le choix.
pub async fn charger() -> Sons {
    let mut sons = Vec::new();
    for k in 1..NOMS.len() {
        let c = load_sound_from_bytes(&crate::sfx::wav(&croix(k))).await;
        let e = load_sound_from_bytes(&crate::sfx::wav(&efface(k))).await;
        if let (Ok(c), Ok(e)) = (c, e) {
            sons.push((c, e));
        }
    }
    let choix = save::essai_croix_lire().filter(|k| *k < NOMS.len()).unwrap_or(DEPART);
    note(&format!("{} paires chargées, choix {}", sons.len(), NOMS[choix]));
    Sons { choix: Cell::new(choix), sons }
}

impl Sons {
    /// Joue la croix (`met`) ou l'effacement du choix. Faux si le choix est le son de la v1.4.2 : à l'appelant de
    /// le jouer.
    pub fn jouer(&self, met: bool, volume: f32) -> bool {
        let k = self.choix.get();
        note(&format!("{} {}", if met { "croix" } else { "effacement" }, NOMS[k]));
        let Some((c, e)) = k.checked_sub(1).and_then(|k| self.sons.get(k)) else { return false };
        play_sound(if met { c } else { e }, PlaySoundParams { looped: false, volume });
        true
    }
}

#[cfg(not(feature = "boites-essai"))]
fn boutons() -> [Rect; 4] {
    // En bas de l'écran : sous les outils et l'indice, sous les messages courts.
    let bas = V_H * 0.5 + (V_W * screen_height() / screen_width()).max(V_H) * 0.5;
    let (w, g) = (160.0, 10.0);
    [0, 1, 2, 3].map(|k| Rect::new(25.0 + k as f32 * (w + g), bas - 86.0, w, 56.0))
}

#[cfg(not(feature = "boites-essai"))]
pub fn toucher(inp: &Input, ctx: &Ctx) {
    for (k, r) in boutons().into_iter().enumerate() {
        if ui::clicked(inp, r) {
            ctx.audio.essai.choix.set(k);
            save::essai_croix_ecrire(k);
            ctx.audio.play(Sfx::Cross);
        }
    }
}

/// Le nom d'un choix à l'écran (`NOMS` reste celui du journal).
fn libelle(ctx: &Ctx, k: usize) -> &'static str {
    tr(ctx.lang, [T::CroixActuel, T::CroixGoutte, T::CroixMarimba, T::CroixPapier][k.min(3)])
}

/// Le choix suivant, pour la ligne des réglages (l'essai des boîtes n'a pas de rangée sous la grille) ; et son nom.
#[cfg(feature = "boites-essai")]
pub fn suivant(ctx: &Ctx) {
    let k = (ctx.audio.essai.choix.get() + 1) % NOMS.len();
    ctx.audio.essai.choix.set(k);
    save::essai_croix_ecrire(k);
    ctx.audio.play(Sfx::Cross);
}

#[cfg(feature = "boites-essai")]
pub fn nom(ctx: &Ctx) -> &'static str {
    libelle(ctx, ctx.audio.essai.choix.get())
}

#[cfg(not(feature = "boites-essai"))]
pub fn dessiner(inp: &Input, ctx: &Ctx, u: &Universe) {
    let f = &ctx.fonts.main;
    for (k, r) in boutons().into_iter().enumerate() {
        let choisi = ctx.audio.essai.choix.get() == k;
        let fond = if choisi { u.accent } else { u.panel };
        rrect(r.x, r.y, r.w, r.h, r.h * 0.5, alpha(fond, if ui::pressed_on(inp, r) { 0.6 } else { 0.95 }));
        let nom = libelle(ctx, k);
        text_c(f, nom, r.center().x, r.center().y - 2.0, fit_size(f, nom, 25.0, r.w - 16.0), if choisi { u.on_accent } else { u.ink });
    }
}

/// Le journal de l'essai (logcat sous Android, étiquette SAPP) : quel son a été joué.
fn note(msg: &str) {
    #[cfg(target_os = "android")]
    macroquad::miniquad::info!("essai croix : {}", msg);
    #[cfg(not(target_os = "android"))]
    let _ = msg;
}
