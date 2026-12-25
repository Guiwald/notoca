//! module-retours : le bouton « Donner mon avis » de Notoca (module Retours, copié tel quel dans `src/retours/`,
//! sa version dans `mod.rs`). Il ouvre la page commune des retours avec la version, la plateforme, le commit et
//! l'écran où en est le joueur : sur le web, un calque par-dessus le jeu ; sous Android, un onglet Chrome partiel ;
//! sur ordinateur, le navigateur.
//!
//! Tout le branchement côté jeu tient dans ce fichier et dans `src/play/avis.rs` (la carte de pause d'une grille),
//! plus les lignes marquées `module-retours` ailleurs : `git grep -n module-retours` les liste toutes.
//! **Débrancher** : supprimer `src/retours/`, ces deux fichiers et `build.rs`, puis chaque ligne listée. Le jeu
//! revient alors exactement à ce qu'il était sans le bouton.
//!
//! Le bouton n'est que là où rien ne tourne : la carte de pause d'une grille et les Réglages. Le jeu y est déjà
//! arrêté, si bien qu'il reprend là où il était quand la page se referme.

use crate::gfx::{alpha, draw_text_left, fit_size, rrect, text_size, V_W};
use crate::i18n::{tr, Lang, T};
use crate::retours;
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::{self, Universe};
use crate::Ctx;
use macroquad::prelude::*;

/// La page parle français, espagnol et anglais ; dans une autre langue, elle suit le téléphone.
fn langue(l: Lang) -> &'static str {
    match l {
        Lang::Fr => "fr",
        Lang::Es => "es",
        Lang::En => "en",
        _ => "",
    }
}

/// Une couleur en six chiffres hexadécimaux, sans `#`.
fn teinte(c: Color) -> String {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("{:02X}{:02X}{:02X}", b(c.r), b(c.g), b(c.b))
}

/// Ouvre la page. `contexte` : une première ligne montrée au joueur (dans sa langue), puis le détail pour
/// l'auteur ; la langue du jeu y est ajoutée. `couleur` : la teinte de la page, et sous Android celle de la barre
/// du panneau. Le module met lui-même la plateforme et le commit (figé par `build.rs`).
pub fn ouvrir(lang: Lang, contexte: &str, couleur: Color) {
    let contexte = format!("{contexte}\nlangue du jeu : {}", lang.code());
    let couleur = teinte(couleur);
    retours::ouvrir(&retours::Avis {
        app: "notoca",
        nom: "Notoca",
        version: env!("CARGO_PKG_VERSION"),
        contexte: &contexte,
        langue: langue(lang),
        couleur: &couleur,
        ..Default::default()
    });
}

/// Vrai tant que la page est ouverte par-dessus le jeu (web), et encore une image après sa fermeture.
pub fn ouvert() -> bool {
    retours::ouvert()
}

/// Les gestes de l'image : aucun tant que la page est ouverte par-dessus le jeu (web). Le toucher qui la referme
/// ne revient pas dans le jeu.
pub fn gestes(inp: Input) -> Input {
    if ouvert() {
        Input { pressed: false, down: false, released: false, scroll: 0.0, ..inp }
    } else {
        inp
    }
}

/// Le lien discret du bas d'un panneau : une bulle et « Donner mon avis », sans fond. Rend vrai au toucher.
pub fn lien(inp: &Input, font: &Font, r: Rect, lang: Lang, ink: Color) -> bool {
    let texte = retours::libelle(lang.code());
    let p = ui::pressed_on(inp, r);
    let col = alpha(ink, if p { 1.0 } else { 0.72 });
    let size = fit_size(font, texte, 30.0, r.w - 70.0);
    let w = text_size(font, texte, size).x;
    let x0 = r.center().x - (w + 46.0) * 0.5;
    bulle(vec2(x0 + 16.0, r.center().y), 15.0, col);
    draw_text_left(font, texte, x0 + 46.0, r.center().y, size, col);
    // Le trait sous le texte dit que c'est un lien.
    let y = r.center().y + size * 0.48;
    draw_line(x0 + 46.0, y, x0 + 46.0 + w, y, 2.0, alpha(col, 0.5));
    ui::clicked(inp, r)
}

/// Une bulle de parole : un rectangle arrondi et sa pointe en bas à gauche.
fn bulle(c: Vec2, s: f32, col: Color) {
    rrect(c.x - s, c.y - 0.8 * s, 2.0 * s, 1.4 * s, 0.45 * s, col);
    draw_triangle(c + vec2(-0.55 * s, 0.5 * s), c + vec2(-0.05 * s, 0.5 * s), c + vec2(-0.75 * s, 1.05 * s), col);
}

/// Les Réglages : le lien, sous les boutons des écrans (`y` : le bas du dernier bouton). Rend le `y` suivant.
pub fn reglages(ctx: &mut Ctx, inp: &Input, u: &Universe, y: f32) -> f32 {
    let y = y + 112.0;
    let r = Rect::new(120.0, y, V_W - 240.0, 84.0);
    // Sous l'en-tête, la liste défile : un toucher là-haut n'est pas pour le lien.
    if lien(inp, &ctx.fonts.main, r, ctx.lang, u.ink) && inp.pos.y > 150.0 {
        ctx.audio.play(Sfx::Click);
        // Ce qui part avec l'avis : l'écran (montré au joueur), puis l'univers.
        let contexte = format!("{}\nréglages · univers {}", tr(ctx.lang, T::Settings), tr(Lang::Fr, univers::name(ctx.universe)));
        ouvrir(ctx.lang, &contexte, u.accent);
    }
    y
}
