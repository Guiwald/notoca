//! Les trois volumes (effets, notes des pièces, musique), dans les Réglages et sur la carte de pause : les mêmes
//! rangées, les mêmes crans, la même sauvegarde. Un toucher baisse d'un cran (et du silence on revient au plein),
//! puis fait entendre un son de la famille au nouveau volume (retour du 24/12/2026 : on entendait l'ancien) : la
//! croix, une note de pièce, une courte phrase de la musique.

use std::cell::{Cell, RefCell};

use macroquad::prelude::*;
use regions::ambiance::GAINS_CRANS;

use crate::gfx::*;
use crate::i18n::{tr, T};
use crate::save::SaveData;
use crate::sfx::{Audio, Sfx};
use crate::univers::Universe;
use crate::Ctx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Volume {
    Effets,
    Notes,
    Musique,
}

/// Les rangées, dans l'ordre où on les voit.
pub const RANGEES: [Volume; 3] = [Volume::Musique, Volume::Effets, Volume::Notes];

impl Volume {
    fn nom(self) -> T {
        match self {
            Volume::Effets => T::VolEffects,
            Volume::Notes => T::VolMelody,
            Volume::Musique => T::VolAmbient,
        }
    }

    /// Le cran choisi, de 0 (coupé) à 3 (plein).
    pub fn cran(self, s: &SaveData) -> u8 {
        match self {
            Volume::Effets => 3 - s.fx_down.min(3),
            Volume::Notes => 3 - s.melody_down.min(3),
            Volume::Musique => s.ambient_level.min(3),
        }
    }

    /// Un cran de moins, et du silence on revient au plein.
    fn baisser(self, s: &mut SaveData) {
        let cran = (self.cran(s) + 3) % 4;
        match self {
            Volume::Effets => s.fx_down = 3 - cran,
            Volume::Notes => s.melody_down = 3 - cran,
            Volume::Musique => s.ambient_level = cran,
        }
    }
}

/// Une rangée, sans mots pour le niveau : trois points, pleins jusqu'au cran choisi.
pub fn dessiner(ctx: &Ctx, u: &Universe, r: Rect, fond: Color, v: Volume) {
    let f = &ctx.fonts.main;
    let k = if r.h < 100.0 { 0.86 } else { 1.0 };
    let (label, cran, cy) = (tr(ctx.lang, v.nom()), v.cran(&ctx.save), r.center().y);
    rrect(r.x, r.y, r.w, r.h, 26.0, fond);
    draw_text_left(f, label, r.x + 30.0 * k, cy, fit_size(f, label, 34.0 * k, r.w - 230.0 * k), u.ink);
    let pill = Rect::new(r.right() - 190.0 * k, cy - 25.0 * k, 160.0 * k, 50.0 * k);
    rrect(pill.x, pill.y, pill.w, pill.h, pill.h * 0.5, if cran > 0 { u.accent } else { rgb(200, 202, 212) });
    for i in 0..3u8 {
        let c = vec2(pill.center().x + (i as f32 - 1.0) * 36.0 * k, pill.center().y);
        if i < cran {
            draw_circle(c.x, c.y, 11.0 * k, u.on_accent);
        } else {
            draw_circle_lines(c.x, c.y, 10.0 * k, 3.0, if cran > 0 { u.on_accent } else { WHITE });
        }
    }
}

/// Un toucher sur une rangée : le nouveau cran, sauvegardé et entendu. `univers` donne le timbre des pièces.
pub fn toucher(ctx: &mut Ctx, v: Volume, univers: usize) {
    v.baisser(&mut ctx.save);
    ctx.save.store();
    ctx.audio.configure(ctx.save.sound, ctx.save.fx_down, ctx.save.melody_down);
    ctx.audio.amb = GAINS_CRANS[Volume::Musique.cran(&ctx.save) as usize];
    match v {
        Volume::Effets => ctx.audio.play(Sfx::Cross),
        Volume::Notes => ctx.audio.place(univers, 3),
        Volume::Musique => {
            DERNIER.with(|d| d.set(get_time()));
            EXTRAIT.with(|e| *e.borrow_mut() = Some(Extrait { t: -FONDU, coupe: false, jouees: 0, attente: 0.0 }));
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// L'extrait de la musique
// ---------------------------------------------------------------------------------------------------

/// La phrase : `(instant en s, note de l'accord)`, au volume moyen d'une note en partie.
const PHRASE: [(f32, usize); 4] = [(0.0, 0), (0.32, 1), (0.64, 2), (1.15, 1)];
const VOLUME: f32 = 0.65;
/// Ce qui sonnait à l'ancien volume s'efface d'abord (s).
const FONDU: f32 = 0.08;
/// La phrase et la résonance de sa dernière note (s) : pendant ce temps, rien ne la coupe.
const DUREE: f32 = 4.6;
/// Au-delà, la musique n'a pas pu se préparer : l'extrait renonce (s).
const ATTENTE_MAX: f32 = 10.0;
/// La musique coupée, ses sons restent prêts ce temps-là : on revient souvent au plein tout de suite (s).
const GARDE: f64 = 30.0;

struct Extrait {
    t: f32,
    coupe: bool,
    jouees: usize,
    attente: f32,
}

thread_local! {
    static EXTRAIT: RefCell<Option<Extrait>> = const { RefCell::new(None) };
    /// L'heure du dernier toucher sur le volume de la musique.
    static DERNIER: Cell<f64> = const { Cell::new(f64::NEG_INFINITY) };
}

/// Un extrait joue ou attend : la boucle principale ne fait pas taire la musique.
pub fn actif() -> bool {
    EXTRAIT.with(|e| e.borrow().is_some())
}

/// La musique vient d'être coupée : garder ses sons prêts.
pub fn garde_la_musique() -> bool {
    DERNIER.with(|d| get_time() - d.get() < GARDE)
}

/// Plus aucune note de l'extrait (la partie reprend) ; celles qui sonnent finissent.
pub fn lacher() {
    EXTRAIT.with(|e| *e.borrow_mut() = None);
}

/// L'extrait se tait tout de suite (on change d'écran).
pub fn arreter(audio: &Audio) {
    if EXTRAIT.with(|e| e.borrow_mut().take()).is_some() {
        audio.ambient_stop();
    }
}

/// À chaque image, une fois les sons prêts.
pub fn image(audio: &Audio) {
    let dt = get_frame_time().clamp(0.0, 0.1);
    EXTRAIT.with(|cell| {
        let mut cell = cell.borrow_mut();
        let Some(e) = cell.as_mut() else { return };
        let Some(banque) = audio.ambient.as_ref() else {
            e.attente += dt;
            if e.attente > ATTENTE_MAX || audio.amb <= 0.0 {
                *cell = None;
            }
            return;
        };
        e.t += dt;
        if !e.coupe {
            let f = (-e.t / FONDU).max(0.0);
            audio.ambient_voix_fade(f);
            e.coupe = f <= 0.0;
            return;
        }
        while let Some(&(_, note)) = PHRASE.get(e.jouees).filter(|p| p.0 <= e.t) {
            audio.ambient_note(banque.bouquet[note], VOLUME);
            e.jouees += 1;
        }
        if e.t > DUREE || audio.amb <= 0.0 {
            *cell = None;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les valeurs sauvegardées gardent leur sens : on descend de 3 à 0, puis on revient au plein.
    #[test]
    fn un_toucher_baisse_d_un_cran() {
        let mut s = SaveData::default();
        assert_eq!(RANGEES.map(|v| v.cran(&s)), RANGEES.map(|v| if v == Volume::Musique { 2 } else { 3 }));
        s.ambient_level = 3;
        for v in RANGEES {
            for attendu in [2, 1, 0, 3] {
                v.baisser(&mut s);
                assert_eq!(v.cran(&s), attendu, "{v:?}");
            }
        }
        assert_eq!((s.fx_down, s.melody_down, s.ambient_level), (0, 0, 3));
    }
}
