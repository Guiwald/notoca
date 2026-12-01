//! Le mode « avec vies » (`docs/idees/vies.md`) : trois cœurs par grille, et une réserve d'ampoules qui
//! paient les indices. Ici, le compte (testé) et le dessin ; `play.rs` ne fait que les brancher.

use macroquad::prelude::*;

use regions::campaign::Skill;

use crate::gfx::*;
use crate::play::PlayKind;

/// Les cœurs d'une grille.
pub const HEARTS: u32 = 3;
/// La réserve d'ampoules, au plus.
pub const BULBS_MAX: u8 = 3;
/// Le rouge des cœurs.
pub const HEART: Color = rgb(226, 74, 92);

/// Les vies s'appliquent là où les erreurs sont seulement comptées : la campagne de Facile à Expert, la
/// réserve libre et les cartes postales. Pas au défi du jour, au Chrono, en Lucifer (ses flammes), à
/// l'Épreuve, à la Porte, ni au tutoriel.
pub fn applies(kind: PlayKind) -> bool {
    match kind {
        PlayKind::Campaign(s, _) => s != Skill::Lucifer,
        PlayKind::Reserve(..) | PlayKind::Postcard(_) => true,
        PlayKind::Tutorial(_) | PlayKind::Trial(_) | PlayKind::Gate(_) | PlayKind::Daily(_) | PlayKind::Chrono(..) => false,
    }
}

/// Les cœurs perdus : les poses refusées, et les indices qui n'étaient ni gratuits (Facile) ni payés par une
/// ampoule.
pub fn hearts_lost(errors: u32, hints: u32, bulb_hints: u32, hints_free: bool) -> u32 {
    errors.saturating_add(if hints_free { 0 } else { hints.saturating_sub(bulb_hints) })
}

/// Les cœurs qui restent.
pub fn hearts_left(errors: u32, hints: u32, bulb_hints: u32, hints_free: bool) -> u32 {
    HEARTS.saturating_sub(hearts_lost(errors, hints, bulb_hints, hints_free))
}

/// Un nouvel indice est permis : gratuit, payé par une ampoule, ou payé par un cœur qui n'est pas le dernier
/// (un indice ne fait jamais perdre la grille).
pub fn hint_ok(left: u32, bulbs: u8, hints_free: bool) -> bool {
    hints_free || bulbs > 0 || left > 1
}

/// Une grille gagnée avec les vies rapporte une ampoule si elle est sans faute : sans erreur, sans indice,
/// sans croix automatiques.
pub fn earns_bulb(errors: u32, hints: u32, wand: bool) -> bool {
    errors == 0 && hints == 0 && !wand
}

/// Un cœur de taille `s` (sa demi-largeur), pointe en bas.
pub fn draw_heart(c: Vec2, s: f32, col: Color) {
    let r = s * 0.52;
    draw_circle(c.x - s * 0.48, c.y - s * 0.22, r, col);
    draw_circle(c.x + s * 0.48, c.y - s * 0.22, r, col);
    draw_triangle(vec2(c.x - s * 0.98, c.y - s * 0.08), vec2(c.x + s * 0.98, c.y - s * 0.08), vec2(c.x, c.y + s * 0.92), col);
    // Comble le creux entre les deux lobes et le triangle.
    draw_circle(c.x, c.y + s * 0.05, s * 0.42, col);
}

/// Un cœur de l'en-tête : `life` de 1 (plein) à 0 (éteint) pendant qu'il rétrécit ; `beat` le fait battre
/// (le dernier cœur).
pub fn draw_life(c: Vec2, s: f32, life: f32, t: f32, beat: bool, ink: Color) {
    // La place du cœur reste marquée, pâle.
    draw_heart(c, s, alpha(ink, 0.14));
    if life <= 0.0 {
        return;
    }
    let pulse = if beat {
        // Deux battements rapprochés, puis un repos (environ 70 par minute).
        let p = (t * 1.15).fract();
        let bump = |at: f32| (-((p - at) / 0.06).powi(2)).exp();
        1.0 + 0.13 * bump(0.1) + 0.08 * bump(0.3)
    } else {
        1.0
    };
    let k = life * pulse;
    draw_heart(c, s * k, HEART);
    // Un reflet en haut à gauche.
    draw_circle(c.x - s * 0.5 * k, c.y - s * 0.34 * k, s * 0.16 * k, alpha(WHITE, 0.45));
}

/// La pastille du bouton de l'indice : le nombre d'ampoules, ou un petit cœur s'il n'en reste pas (l'indice
/// coûtera un cœur).
pub fn draw_bulb_badge(font: &Font, c: Vec2, bulbs: u8, accent: Color, on_accent: Color) {
    if bulbs > 0 {
        draw_circle(c.x, c.y, 17.0, accent);
        text_c(font, &bulbs.to_string(), c.x, c.y + 1.0, 26.0, on_accent);
    } else {
        draw_circle(c.x, c.y, 17.0, WHITE);
        draw_heart(c + vec2(0.0, -1.0), 10.0, HEART);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_lives_apply() {
        assert!(applies(PlayKind::Campaign(Skill::Easy, 0)));
        assert!(applies(PlayKind::Campaign(Skill::Expert, 3)));
        assert!(applies(PlayKind::Reserve(Skill::Hard, 2)));
        assert!(applies(PlayKind::Postcard(0)));
        assert!(!applies(PlayKind::Campaign(Skill::Lucifer, 0)));
        assert!(!applies(PlayKind::Daily(20_800)));
        assert!(!applies(PlayKind::Chrono(1, 0)));
        assert!(!applies(PlayKind::Trial(0)));
        assert!(!applies(PlayKind::Gate(0)));
        assert!(!applies(PlayKind::Tutorial(0)));
    }

    #[test]
    fn hearts_count_errors_and_paid_hints() {
        assert_eq!(hearts_left(0, 0, 0, false), 3);
        assert_eq!(hearts_left(1, 0, 0, false), 2);
        // Un indice payé par une ampoule ne coûte pas de cœur ; sans ampoule, il en coûte un.
        assert_eq!(hearts_left(0, 2, 1, false), 2);
        assert_eq!(hearts_left(1, 2, 2, false), 2);
        // En Facile, les indices sont gratuits.
        assert_eq!(hearts_left(1, 5, 0, true), 2);
        // Jamais moins de zéro.
        assert_eq!(hearts_left(4, 0, 0, false), 0);
    }

    #[test]
    fn a_hint_never_takes_the_last_heart() {
        assert!(hint_ok(3, 0, false));
        assert!(hint_ok(2, 0, false));
        assert!(!hint_ok(1, 0, false));
        assert!(hint_ok(1, 1, false));
        assert!(hint_ok(1, 0, true));
    }

    #[test]
    fn only_a_flawless_grid_earns_a_bulb() {
        assert!(earns_bulb(0, 0, false));
        assert!(!earns_bulb(1, 0, false));
        assert!(!earns_bulb(0, 1, false));
        assert!(!earns_bulb(0, 0, true));
    }
}
