//! Les univers : tout l'habillage d'une grille (fond, couleurs des régions, pièces, croix, sons,
//! animation de victoire). Les règles ne changent jamais.
//!
//! Un univers est une donnée ([`Universe`]) et un style de pièce ([`Piece`]) dessiné par le code.

use crate::gfx::*;
use crate::sfx::Timbre;
use macroquad::prelude::*;

/// Le style des pièces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Une gemme facettée.
    Gem,
    /// Un hérisson vu de profil.
    Hedgehog,
    /// Une petite fusée.
    Ship,
}

/// Le décor de fond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    /// Formes géométriques pâles qui dérivent.
    Shapes,
    /// Collines, herbes et fleurs.
    Meadow,
    /// Ciel étoilé, planète.
    Space,
}

#[derive(Clone, Copy, Debug)]
pub struct Universe {
    pub id: &'static str,
    pub backdrop: Backdrop,
    pub bg_top: Color,
    pub bg_bottom: Color,
    /// Fond du plateau, sous les régions.
    pub board: Color,
    /// Texte et icônes.
    pub ink: Color,
    /// Couleur d'accent (boutons principaux).
    pub accent: Color,
    /// Boutons secondaires, cartes, panneaux (le texte y est en `ink`).
    pub panel: Color,
    pub regions: [Color; 11],
    /// Traits entre régions.
    pub border: Color,
    pub cross: Color,
    pub piece: Piece,
    pub piece_color: Color,
    pub timbre: Timbre,
}

pub const UNIVERSES: [Universe; 3] = [Universe {
    id: "geo",
    backdrop: Backdrop::Shapes,
    bg_top: rgb(246, 241, 232),
    bg_bottom: rgb(226, 232, 240),
    board: rgb(60, 64, 82),
    ink: rgb(40, 44, 62),
    accent: rgb(238, 110, 84),
    panel: rgb(255, 255, 255),
    regions: [
        rgb(255, 190, 168), // corail clair
        rgb(170, 214, 245), // bleu ciel
        rgb(196, 232, 170), // vert tendre
        rgb(255, 226, 140), // jaune
        rgb(214, 190, 245), // lilas
        rgb(160, 230, 216), // menthe
        rgb(255, 196, 222), // rose
        rgb(222, 210, 190), // sable
        rgb(186, 198, 255), // pervenche
        rgb(244, 206, 160), // abricot
        rgb(200, 222, 210), // sauge
    ],
    border: rgb(54, 58, 78),
    cross: rgb(70, 76, 100),
    piece: Piece::Gem,
    piece_color: rgb(54, 58, 78),
    timbre: Timbre { wave: 3, base: 523.25, dur: 0.5 },
}, Universe {
    id: "pre",
    backdrop: Backdrop::Meadow,
    bg_top: rgb(228, 242, 214),
    bg_bottom: rgb(196, 226, 180),
    board: rgb(84, 70, 52),
    ink: rgb(62, 50, 38),
    accent: rgb(226, 120, 64),
    panel: rgb(255, 253, 246),
    regions: [
        rgb(186, 224, 140), // herbe
        rgb(250, 222, 132), // bouton d'or
        rgb(244, 184, 160), // églantine
        rgb(196, 214, 238), // ciel
        rgb(222, 200, 238), // lavande
        rgb(160, 214, 196), // menthe
        rgb(238, 206, 168), // blé
        rgb(255, 214, 224), // trèfle rose
        rgb(206, 230, 190), // pousse
        rgb(232, 190, 130), // feuille morte
        rgb(190, 202, 168), // mousse
    ],
    border: rgb(92, 74, 54),
    cross: rgb(112, 92, 70),
    piece: Piece::Hedgehog,
    piece_color: rgb(122, 86, 58),
    timbre: Timbre { wave: 1, base: 392.0, dur: 0.35 },
}, Universe {
    id: "flotte",
    backdrop: Backdrop::Space,
    bg_top: rgb(28, 30, 62),
    bg_bottom: rgb(52, 36, 86),
    board: rgb(14, 16, 34),
    ink: rgb(236, 238, 255),
    accent: rgb(255, 120, 150),
    panel: rgb(46, 50, 96),
    regions: [
        rgb(84, 104, 190),
        rgb(130, 82, 170),
        rgb(46, 130, 150),
        rgb(170, 84, 120),
        rgb(70, 150, 110),
        rgb(190, 130, 70),
        rgb(96, 70, 150),
        rgb(60, 110, 170),
        rgb(150, 96, 160),
        rgb(110, 140, 90),
        rgb(160, 110, 110),
    ],
    border: rgb(14, 16, 34),
    cross: rgb(200, 206, 240),
    piece: Piece::Ship,
    piece_color: rgb(236, 72, 96),
    timbre: Timbre { wave: 0, base: 659.25, dur: 0.6 },
}];

/// Nom affiché de l'univers `k`.
pub fn name(k: usize) -> crate::i18n::T {
    use crate::i18n::T;
    [T::UniGeo, T::UniPre, T::UniFlotte].get(k).copied().unwrap_or(T::UniGeo)
}

pub fn by_id(id: &str) -> usize {
    UNIVERSES.iter().position(|u| u.id == id).unwrap_or(0)
}

/// Fond de l'écran : un dégradé vertical et quelques formes douces qui dérivent.
pub fn draw_background(u: &Universe, view: Rect, t: f32) {
    let steps = 24;
    for i in 0..steps {
        let a = i as f32 / steps as f32;
        let b = (i + 1) as f32 / steps as f32;
        let y0 = view.y + view.h * a;
        let y1 = view.y + view.h * b;
        draw_rectangle(view.x, y0, view.w, y1 - y0 + 1.0, mix(u.bg_top, u.bg_bottom, (a + b) * 0.5));
    }
    match u.backdrop {
        Backdrop::Shapes => {
            for k in 0..7 {
                let fk = k as f32;
                let x = view.x + view.w * (0.1 + 0.8 * ((fk * 0.37 + t * 0.006 * (1.0 + fk * 0.1)).fract()));
                let y = view.y + view.h * (0.08 + 0.84 * ((fk * 0.61 + 0.13).fract()));
                let r = 40.0 + 25.0 * (fk * 1.7).sin().abs();
                let col = alpha(shade(u.regions[k % 11], 0.9), 0.35);
                match k % 3 {
                    0 => draw_circle(x, y, r, col),
                    1 => draw_poly(x, y, 3, r, t * 3.0 + fk * 40.0, col),
                    _ => draw_poly(x, y, 4, r * 0.9, t * -2.0 + fk * 25.0, col),
                }
            }
        }
        Backdrop::Meadow => {
            // Nuages qui passent.
            for k in 0..3 {
                let fk = k as f32;
                let x = view.x + ((fk * 260.0 + t * (8.0 + fk * 3.0)) % (view.w + 300.0)) - 150.0;
                let y = view.y + 60.0 + fk * 70.0;
                let col = alpha(WHITE, 0.7);
                draw_circle(x, y, 30.0, col);
                draw_circle(x + 34.0, y - 12.0, 38.0, col);
                draw_circle(x + 72.0, y, 28.0, col);
                draw_rectangle(x, y, 72.0, 28.0, col);
            }
            // Collines au pied de l'écran.
            let base = view.bottom();
            draw_circle(view.x + view.w * 0.2, base + 160.0, 330.0, shade(u.bg_bottom, 0.93));
            draw_circle(view.x + view.w * 0.85, base + 220.0, 360.0, shade(u.bg_bottom, 0.88));
            // Fleurs.
            for k in 0..14 {
                let fk = k as f32;
                let x = view.x + view.w * ((fk * 0.37 + 0.05).fract());
                let y = base - 40.0 - 120.0 * ((fk * 0.53).fract());
                let sway = (t * 1.5 + fk).sin() * 3.0;
                draw_line(x, y + 14.0, x + sway, y, 2.5, shade(u.bg_bottom, 0.7));
                let col = [rgb(255, 255, 255), rgb(255, 214, 90), rgb(246, 160, 180)][k % 3];
                for p in 0..5 {
                    let a = p as f32 * std::f32::consts::TAU / 5.0 + fk;
                    draw_circle(x + sway + a.cos() * 6.0, y + a.sin() * 6.0, 4.5, col);
                }
                draw_circle(x + sway, y, 3.5, rgb(250, 196, 60));
            }
        }
        Backdrop::Space => {
            // Étoiles fixes qui scintillent.
            for k in 0..90 {
                let fk = k as f32;
                let x = view.x + view.w * ((fk * 0.6180339).fract());
                let y = view.y + view.h * ((fk * 0.4142136 + fk * fk * 0.0007).fract());
                let tw = 0.45 + 0.55 * ((t * (0.8 + (k % 5) as f32 * 0.3) + fk).sin() * 0.5 + 0.5);
                let r = if k % 11 == 0 { 2.6 } else { 1.4 };
                draw_circle(x, y, r, alpha(WHITE, tw * 0.9));
            }
            // Une planète annelée.
            let p = vec2(view.x + view.w * 0.82, view.y + view.h * 0.86);
            draw_circle(p.x, p.y, 120.0, rgb(120, 82, 170));
            draw_circle(p.x - 30.0, p.y - 30.0, 80.0, alpha(rgb(170, 130, 220), 0.6));
            draw_ellipse_lines(p.x, p.y, 200.0, 42.0, -12.0, 8.0, alpha(rgb(255, 200, 230), 0.7));
            // Une étoile filante de temps en temps.
            let ph = (t * 0.13).fract();
            if ph < 0.08 {
                let k = ph / 0.08;
                let a = vec2(view.x + view.w * (0.1 + 0.6 * k), view.y + view.h * (0.1 + 0.15 * k));
                draw_line(a.x, a.y, a.x - 60.0, a.y - 15.0, 3.0, alpha(WHITE, 1.0 - k));
            }
        }
    }
}

/// Une pièce, centrée en `c`, dans une case de côté `s`. `pop` va de 0 à 1 pendant l'apparition.
pub fn draw_piece(u: &Universe, c: Vec2, s: f32, pop: f32, t: f32) {
    let k = if pop < 1.0 { ease_out_back(pop.clamp(0.0, 1.0)) } else { 1.0 };
    let r = s * 0.34 * k;
    if r <= 0.5 {
        return;
    }
    match u.piece {
        Piece::Gem => draw_gem(c, r, u.piece_color, t),
        Piece::Hedgehog => draw_hedgehog(c, r, u.piece_color, t),
        Piece::Ship => draw_ship(c, r, u.piece_color, t),
    }
}

fn draw_gem(c: Vec2, r: f32, col: Color, t: f32) {
    // Ombre.
    draw_poly(c.x + r * 0.08, c.y + r * 0.14, 6, r * 1.02, 30.0, Color::new(0.0, 0.0, 0.1, 0.18));
    // Corps hexagonal, facettes claires et sombres.
    draw_poly(c.x, c.y, 6, r, 30.0, col);
    let top = shade(col, 1.55);
    let mid = shade(col, 1.25);
    let pts: Vec<Vec2> = (0..6).map(|i| {
        let a = (30.0 + 60.0 * i as f32).to_radians();
        c + vec2(a.cos(), a.sin()) * r
    }).collect();
    let inner: Vec<Vec2> = (0..6).map(|i| {
        let a = (30.0 + 60.0 * i as f32).to_radians();
        c + vec2(a.cos(), a.sin()) * r * 0.52
    }).collect();
    for i in 0..6 {
        let j = (i + 1) % 6;
        let shade_f = [0.85, 0.7, 0.8, 1.0, 1.35, 1.15][i];
        fill_convex(&[pts[i], pts[j], inner[j], inner[i]], shade(col, shade_f));
    }
    fill_convex(&inner, mid);
    // Reflet qui passe lentement.
    let glint = ((t * 0.6).sin() * 0.5 + 0.5) * 0.5 + 0.2;
    draw_triangle(inner[3], inner[4], c, alpha(top, glint));
}

/// Une croix dans une case de côté `s`. `faint` pour les croix automatiques.
pub fn draw_cross(u: &Universe, c: Vec2, s: f32, faint: bool, wrong: bool) {
    let d = s * 0.16;
    let th = (s * 0.07).max(2.5);
    let col = if wrong { rgb(214, 48, 49) } else if faint { alpha(u.cross, 0.35) } else { alpha(u.cross, 0.8) };
    draw_line(c.x - d, c.y - d, c.x + d, c.y + d, th, col);
    draw_line(c.x - d, c.y + d, c.x + d, c.y - d, th, col);
}

/// Motif d'une région (aide aux daltoniens), dessiné dans la case de coin `(x, y)`.
pub fn draw_pattern(kind: usize, x: f32, y: f32, s: f32, col: Color) {
    let col = alpha(col, 0.28);
    let th = (s * 0.04).max(1.5);
    match kind % 11 {
        0 => draw_circle(x + s * 0.5, y + s * 0.5, s * 0.08, col),
        1 => draw_line(x, y + s, x + s, y, th, col),
        2 => draw_line(x, y, x + s, y + s, th, col),
        3 => draw_line(x, y + s * 0.5, x + s, y + s * 0.5, th, col),
        4 => draw_line(x + s * 0.5, y, x + s * 0.5, y + s, th, col),
        5 => {
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                draw_circle(x + s * dx, y + s * dy, s * 0.05, col);
            }
        }
        6 => draw_circle_lines(x + s * 0.5, y + s * 0.5, s * 0.18, th, col),
        7 => {
            draw_line(x, y + s, x + s, y, th, col);
            draw_line(x, y, x + s, y + s, th, col);
        }
        8 => draw_poly_lines(x + s * 0.5, y + s * 0.52, 3, s * 0.2, -90.0, th, col),
        9 => draw_rectangle_lines(x + s * 0.32, y + s * 0.32, s * 0.36, s * 0.36, th, col),
        _ => {
            draw_line(x, y + s * 0.33, x + s, y + s * 0.33, th, col);
            draw_line(x, y + s * 0.66, x + s, y + s * 0.66, th, col);
        }
    }
}

/// Un hérisson de profil, tourné vers la droite : dos hérissé de piquants, museau pointu.
fn draw_hedgehog(c: Vec2, r: f32, spines: Color, t: f32) {
    let breathe = 1.0 + 0.025 * (t * 2.2).sin();
    let r = r * 1.12;
    let body = rgb(236, 206, 160);
    let face = rgb(248, 226, 190);
    let ink = rgb(46, 36, 32);
    // Ombre au sol.
    draw_ellipse(c.x, c.y + r * 0.62, r * 0.95, r * 0.16, 0.0, Color::new(0.0, 0.0, 0.1, 0.18));
    // Pattes.
    draw_ellipse(c.x - r * 0.35, c.y + r * 0.52, r * 0.16, r * 0.1, 0.0, ink);
    draw_ellipse(c.x + r * 0.25, c.y + r * 0.52, r * 0.16, r * 0.1, 0.0, ink);
    // Piquants : un éventail de triangles sur le dos.
    let back = vec2(c.x - r * 0.12, c.y + r * 0.12);
    let k = 13;
    for i in 0..k {
        let a = std::f32::consts::PI * (0.98 + 0.9 * i as f32 / (k - 1) as f32);
        let d = vec2(a.cos(), a.sin());
        let len = r * (0.92 + 0.06 * ((i * 7) % 3) as f32) * breathe;
        let tip = back + d * len;
        let side = vec2(-d.y, d.x) * r * 0.17;
        let base = back + d * r * 0.45;
        let col = if i % 2 == 0 { spines } else { shade(spines, 0.8) };
        draw_triangle(base - side, base + side, tip, col);
    }
    draw_ellipse(back.x, back.y, r * 0.62 * breathe, r * 0.5 * breathe, 0.0, shade(spines, 0.9));
    // Corps et tête.
    draw_ellipse(c.x + r * 0.08, c.y + r * 0.22, r * 0.62, r * 0.36, 0.0, body);
    let head = vec2(c.x + r * 0.42, c.y + r * 0.05);
    draw_ellipse(head.x, head.y, r * 0.36, r * 0.3, 0.0, face);
    let snout_tip = vec2(c.x + r * 0.98, c.y + r * 0.16);
    draw_triangle(vec2(head.x + r * 0.05, head.y - r * 0.22), vec2(head.x + r * 0.05, head.y + r * 0.27), snout_tip, face);
    draw_circle(snout_tip.x, snout_tip.y, r * 0.09, ink);
    // Œil qui cligne de temps en temps.
    let blink = ((t * 0.7).fract() > 0.96) as i32 as f32;
    let eye = vec2(head.x + r * 0.16, head.y - r * 0.06);
    if blink > 0.0 {
        draw_line(eye.x - r * 0.06, eye.y, eye.x + r * 0.06, eye.y, r * 0.04, ink);
    } else {
        draw_circle(eye.x, eye.y, r * 0.07, ink);
        draw_circle(eye.x + r * 0.025, eye.y - r * 0.025, r * 0.025, WHITE);
    }
    draw_circle(head.x + r * 0.05, head.y + r * 0.12, r * 0.07, rgba(240, 140, 140, 0.55));
}

/// Une petite fusée qui flotte, flamme animée.
fn draw_ship(c: Vec2, r: f32, hull: Color, t: f32) {
    let bob = (t * 2.5).sin() * r * 0.05;
    let c = vec2(c.x, c.y + bob);
    let white = rgb(240, 244, 250);
    let r = r * 1.05;
    // Flamme.
    let fl = 0.75 + 0.25 * (t * 23.0).sin().abs();
    draw_triangle(vec2(c.x - r * 0.22, c.y + r * 0.55), vec2(c.x + r * 0.22, c.y + r * 0.55), vec2(c.x, c.y + r * (0.55 + 0.55 * fl)), rgb(255, 170, 60));
    draw_triangle(vec2(c.x - r * 0.12, c.y + r * 0.55), vec2(c.x + r * 0.12, c.y + r * 0.55), vec2(c.x, c.y + r * (0.55 + 0.32 * fl)), rgb(255, 236, 140));
    // Ailerons.
    draw_triangle(vec2(c.x - r * 0.3, c.y + r * 0.05), vec2(c.x - r * 0.62, c.y + r * 0.62), vec2(c.x - r * 0.22, c.y + r * 0.5), hull);
    draw_triangle(vec2(c.x + r * 0.3, c.y + r * 0.05), vec2(c.x + r * 0.62, c.y + r * 0.62), vec2(c.x + r * 0.22, c.y + r * 0.5), hull);
    // Fuselage : un fuseau.
    draw_ellipse(c.x, c.y, r * 0.34, r * 0.72, 0.0, white);
    draw_ellipse(c.x + r * 0.1, c.y, r * 0.18, r * 0.62, 0.0, shade(white, 0.9));
    // Nez coloré.
    draw_triangle(vec2(c.x - r * 0.25, c.y - r * 0.45), vec2(c.x + r * 0.25, c.y - r * 0.45), vec2(c.x, c.y - r * 0.8), hull);
    draw_ellipse(c.x, c.y - r * 0.45, r * 0.25, r * 0.08, 0.0, hull);
    // Hublot.
    draw_circle(c.x, c.y - r * 0.08, r * 0.17, shade(hull, 0.7));
    draw_circle(c.x, c.y - r * 0.08, r * 0.12, rgb(140, 210, 255));
    draw_circle(c.x - r * 0.04, c.y - r * 0.12, r * 0.04, alpha(WHITE, 0.8));
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}
