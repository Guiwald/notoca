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
    /// Le porc-épic, grand cousin du hérisson : les grilles « Piquants longs » du Pré.
    Porcupine,
}

/// Le dessin des croix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossStyle {
    Plain,
    /// Deux brindilles croisées.
    Twigs,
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
    /// Ordre de prise des couleurs quand la grille a moins de 11 régions (indices dans `regions`).
    pub order: [u8; 11],
    /// Traits entre régions.
    pub border: Color,
    pub cross: Color,
    pub piece: Piece,
    pub piece_color: Color,
    pub cross_style: CrossStyle,
    pub timbre: Timbre,
}

pub const UNIVERSES: [Universe; 3] = [Universe {
    id: "pre",
    backdrop: Backdrop::Meadow,
    bg_top: hex(0xDCEAF2),
    bg_bottom: hex(0xF4EEDC),
    board: hex(0x382C23),
    ink: hex(0x382C23),
    accent: hex(0xE0663E),
    panel: hex(0xFFFBF2),
    regions: [
        hex(0xF6CD97), // 1 miel
        hex(0xCFE5F4), // 2 ciel
        hex(0xE9E3D6), // 3 bouleau
        hex(0xC7CA62), // 4 pousse
        hex(0xE2A4B5), // 5 églantine
        hex(0xB4BAEE), // 6 lavande
        hex(0xC5913A), // 7 ocre
        hex(0x86B67A), // 8 mousse
        hex(0xBE6B4E), // 9 terre cuite
        hex(0x558279), // 10 sapin
        hex(0x8F70B0), // 11 bruyère
    ],
    order: [0, 10, 9, 1, 8, 7, 6, 5, 2, 4, 3],
    border: hex(0x382C23),
    cross: hex(0x382C23),
    piece: Piece::Hedgehog,
    piece_color: hex(0x8A6248),
    cross_style: CrossStyle::Twigs,
    timbre: Timbre { wave: 4, base: 220.0, dur: 0.45 },
}, Universe {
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
    order: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
    border: rgb(54, 58, 78),
    cross: rgb(70, 76, 100),
    piece: Piece::Gem,
    cross_style: CrossStyle::Plain,
    piece_color: rgb(54, 58, 78),
    timbre: Timbre { wave: 3, base: 523.25, dur: 0.5 },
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
    order: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
    border: rgb(14, 16, 34),
    cross: rgb(200, 206, 240),
    piece: Piece::Ship,
    cross_style: CrossStyle::Plain,
    piece_color: rgb(236, 72, 96),
    timbre: Timbre { wave: 0, base: 659.25, dur: 0.6 },
}];

/// Nom affiché de l'univers `k`.
pub fn name(k: usize) -> crate::i18n::T {
    use crate::i18n::T;
    [T::UniPre, T::UniGeo, T::UniFlotte].get(k).copied().unwrap_or(T::UniGeo)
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
                let col = mix(u.bg_top, WHITE, 0.75);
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

/// Effets passagers sur une pièce.
#[derive(Clone, Copy, Debug, Default)]
pub struct PieceFx {
    /// 0 à 1 : piquants hérissés (refus).
    pub bristle: f32,
    /// Décalage vertical en fraction de case (sursaut, saut de victoire), vers le haut.
    pub lift: f32,
}

/// Une pièce, centrée en `c`, dans une case de côté `s`. `pop` va de 0 à 1 pendant l'apparition.
pub fn draw_piece(u: &Universe, c: Vec2, s: f32, pop: f32, t: f32) {
    draw_piece_fx(u, c, s, pop, t, PieceFx::default());
}

pub fn draw_piece_fx(u: &Universe, c: Vec2, s: f32, pop: f32, t: f32, fx: PieceFx) {
    let k = if pop < 1.0 { ease_out_back(pop.clamp(0.0, 1.0)) } else { 1.0 };
    if s * k <= 1.0 {
        return;
    }
    let c = vec2(c.x, c.y - fx.lift * s);
    match u.piece {
        Piece::Gem => draw_gem(c, s * 0.34 * k, u.piece_color, t),
        Piece::Hedgehog => draw_hedgehog(u, c, s * k, t, fx.bristle, false),
        Piece::Porcupine => draw_hedgehog(u, c, s * k, t, fx.bristle, true),
        Piece::Ship => draw_ship(c, s * 0.34 * k, u.piece_color, t),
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

/// Une croix dans une case de côté `s`. `faint` pour les croix automatiques, `wrong` pour une pièce refusée.
pub fn draw_cross(u: &Universe, c: Vec2, s: f32, faint: bool, wrong: bool) {
    let base = if wrong { rgb(214, 48, 49) } else { u.cross };
    let a = if wrong { 1.0 } else if faint { 0.32 } else { 0.75 };
    let col = alpha(base, a);
    match u.cross_style {
        CrossStyle::Plain => {
            let d = s * 0.16;
            let th = (s * 0.07).max(2.5);
            draw_line(c.x - d, c.y - d, c.x + d, c.y + d, th, col);
            draw_line(c.x - d, c.y + d, c.x + d, c.y - d, th, col);
        }
        CrossStyle::Twigs => {
            // Deux brindilles de 0,5 case, bouts arrondis, avec une petite fourche.
            let half = s * 0.25 * std::f32::consts::FRAC_1_SQRT_2;
            let th = (s * 0.065).max(2.5);
            for (sx, tilt) in [(1.0f32, 0.0f32), (-1.0, 0.08)] {
                let p0 = vec2(c.x - half * sx, c.y - half + tilt * s);
                let p1 = vec2(c.x + half * sx, c.y + half - tilt * s * 0.5);
                draw_line(p0.x, p0.y, p1.x, p1.y, th, col);
                draw_circle(p0.x, p0.y, th * 0.5, col);
                draw_circle(p1.x, p1.y, th * 0.5, col);
            }
            // Fourche sur la première brindille.
            let f0 = vec2(c.x + half * 0.35, c.y + half * 0.35);
            let f1 = vec2(f0.x + s * 0.11, f0.y - s * 0.02);
            draw_line(f0.x, f0.y, f1.x, f1.y, th * 0.6, col);
        }
    }
}

/// Motif n° `kind` (0 à 10, celui de la couleur de même numéro) dans la case de coin `(x, y)` et de côté
/// `s`. Les motifs sont des carreaux : ils se raccordent d'une case à l'autre.
pub fn draw_pattern(kind: usize, x: f32, y: f32, s: f32, col: Color, opacity: f32) {
    let col = alpha(col, opacity);
    let th = (s * 0.035).max(1.2);
    let sp = s / 3.0;
    let seg = |x0: f32, y0: f32, x1: f32, y1: f32| draw_line(x + x0 * s, y + y0 * s, x + x1 * s, y + y1 * s, th, col);
    match kind % 11 {
        0 => {}
        1 => {
            for i in 0..3 {
                for j in 0..3 {
                    draw_circle(x + (i as f32 + 0.5) * sp, y + (j as f32 + 0.5) * sp, s * 0.035, col);
                }
            }
        }
        2 => {
            // Obliques « / » : x + y = constante.
            for k in 1..6 {
                let d = k as f32 / 3.0;
                if d <= 1.0 {
                    seg(0.0, d, d, 0.0);
                } else {
                    seg(d - 1.0, 1.0, 1.0, d - 1.0);
                }
            }
        }
        3 => {
            for k in 0..3 {
                let v = (k as f32 + 0.5) / 3.0;
                seg(0.0, v, 1.0, v);
            }
        }
        4 => {
            for k in 0..3 {
                let v = (k as f32 + 0.5) / 3.0;
                seg(0.0, v, 1.0, v);
                seg(v, 0.0, v, 1.0);
            }
        }
        5 => {
            // Chevrons.
            for k in 0..3 {
                let v = (k as f32 + 0.35) / 3.0;
                for h in 0..3 {
                    let x0 = h as f32 / 3.0;
                    seg(x0, v + 0.1, x0 + 1.0 / 6.0, v);
                    seg(x0 + 1.0 / 6.0, v, x0 + 1.0 / 3.0, v + 0.1);
                }
            }
        }
        6 => {
            // Vagues.
            for k in 0..3 {
                let v = (k as f32 + 0.5) / 3.0;
                let steps = 12;
                for i in 0..steps {
                    let a = i as f32 / steps as f32;
                    let b2 = (i + 1) as f32 / steps as f32;
                    let ya = v + 0.05 * (a * std::f32::consts::TAU * 2.0).sin();
                    let yb = v + 0.05 * (b2 * std::f32::consts::TAU * 2.0).sin();
                    seg(a, ya, b2, yb);
                }
            }
        }
        7 => {
            for i in 0..2 {
                for j in 0..2 {
                    draw_circle_lines(x + (i as f32 + 0.5) * s * 0.5, y + (j as f32 + 0.5) * s * 0.5, s * 0.1, th, col);
                }
            }
        }
        8 => {
            // Obliques « \ » : x - y = constante.
            for k in -2..3 {
                let d = k as f32 / 3.0;
                let (x0, y0) = if d >= 0.0 { (d, 0.0) } else { (0.0, -d) };
                let (x1, y1) = if d >= 0.0 { (1.0, 1.0 - d) } else { (1.0 + d, 1.0) };
                seg(x0, y0, x1, y1);
            }
        }
        9 => {
            // Damier fin.
            let q = s / 4.0;
            for i in 0..4 {
                for j in 0..4 {
                    if (i + j) % 2 == 0 {
                        draw_rectangle(x + i as f32 * q + q * 0.25, y + j as f32 * q + q * 0.25, q * 0.5, q * 0.5, col);
                    }
                }
            }
        }
        _ => {
            // Tirets verticaux.
            for i in 0..3 {
                for j in 0..3 {
                    let xv = (i as f32 + 0.5) / 3.0;
                    let y0 = j as f32 / 3.0 + 0.08;
                    seg(xv, y0, xv, y0 + 0.17);
                }
            }
        }
    }
}

/// Un hérisson de profil, tourné vers la droite, dans une case de côté `s` (il tient dans 70 % de la case).
/// Cerné du trait (et d'un liseré clair à l'extérieur) pour se détacher de toutes les couleurs.
/// Le hérisson ; `long` en fait le porc-épic (corps allongé, 7 piquants de 0,30c).
fn draw_hedgehog(u: &Universe, c: Vec2, s: f32, t: f32, bristle: f32, long: bool) {
    // Respiration (période 4 s) et clignement (toutes les 4 à 7 s selon la pièce).
    let breathe = 1.0 + 0.02 * (t * std::f32::consts::TAU / 4.0).sin();
    let period = 4.0 + 3.0 * ((t.floor() * 0.618).fract());
    let blink = (t / period).fract() > 1.0 - 0.13 / period;
    let body_c = if long { hex(0x6E5240) } else { u.piece_color };
    let spine_c = if long { hex(0x3E2A1E) } else { hex(0x5A3E2B) };
    let face_c = hex(0xE9D2B0);
    let ink = hex(0x2A1E18);
    let stroke = u.border;
    let light = Color::new(1.0, 0.973, 0.925, 0.6);
    // Géométrie, en fractions de case.
    let base_y = c.y + s * 0.16;
    let bc = vec2(c.x - s * if long { 0.08 } else { 0.06 }, base_y);
    let (brx, bry) = if long { (s * 0.25, s * 0.17 * breathe) } else { (s * 0.22, s * 0.25 * breathe) };
    let spine_len = s * if long { 0.19 } else { 0.12 } * (1.0 + 0.3 * bristle);
    let nsp = if long { 7 } else { 9 };
    let spine_w = s * if long { 0.035 } else { 0.055 };
    let head = vec2(c.x + s * 0.15, c.y + s * 0.07);
    let (hrx, hry) = (s * 0.13, s * 0.10);
    let tip = vec2(c.x + s * 0.33, c.y + s * 0.11);
    let legs = [vec2(c.x - s * 0.15, base_y + s * 0.02), vec2(c.x + s * 0.04, base_y + s * 0.02)];
    // Piquants : triangles posés sur le bord du dos, de l'arrière (gauche) au sommet.
    let spines: Vec<[Vec2; 3]> = (0..nsp)
        .map(|i| {
            let a = std::f32::consts::PI * (0.97 - if long { 0.55 } else { 0.62 } * i as f32 / (nsp - 1) as f32);
            let dir = vec2(a.cos(), -a.sin());
            let on = bc + vec2(dir.x * brx, dir.y * bry);
            let side = vec2(-dir.y, dir.x) * spine_w;
            [on - side, on + side, on + dir * spine_len]
        })
        .collect();
    // Trois passes : liseré clair, trait, puis couleurs.
    for pass in 0..3 {
        let e = [3.4, 2.0, 0.0][pass];
        let col = |c: Color| if pass == 0 { light } else if pass == 1 { stroke } else { c };
        for &l in &legs {
            draw_ellipse(l.x, l.y, s * 0.05 + e, s * 0.03 + e, 0.0, col(ink));
        }
        for sp in &spines {
            let m = (sp[0] + sp[1] + sp[2]) / 3.0;
            let grow = |p: Vec2| p + (p - m).normalize_or_zero() * e * 1.4;
            draw_triangle(grow(sp[0]), grow(sp[1]), grow(sp[2]), col(spine_c));
        }
        // Corps : demi-ellipse (le haut d'une ellipse, coupée à la base).
        let steps = 20;
        for k in 0..steps {
            let a0 = std::f32::consts::PI * k as f32 / steps as f32;
            let a1 = std::f32::consts::PI * (k + 1) as f32 / steps as f32;
            let p0 = bc + vec2(a0.cos() * (brx + e), -a0.sin() * (bry + e));
            let p1 = bc + vec2(a1.cos() * (brx + e), -a1.sin() * (bry + e));
            draw_triangle(vec2(bc.x, bc.y + e), p0, p1, col(body_c));
        }
        draw_rectangle(bc.x - brx - e, bc.y - 0.5, 2.0 * (brx + e), e + 0.5, col(body_c));
        // Tête et museau.
        draw_ellipse(head.x, head.y, hrx + e, hry + e, 0.0, col(face_c));
        let te = tip + vec2(e * 1.2, 0.0);
        draw_triangle(vec2(head.x, head.y - hry - e * 0.6), vec2(head.x, head.y + hry + e * 0.6), te, col(face_c));
    }
    // Détails.
    draw_circle(tip.x, tip.y, s * 0.035, ink);
    let eye = vec2(head.x + s * 0.03, head.y - s * 0.025);
    if blink {
        draw_line(eye.x - s * 0.03, eye.y, eye.x + s * 0.03, eye.y, (s * 0.012).max(1.0), ink);
    } else {
        draw_circle(eye.x, eye.y, s * 0.03, ink);
        draw_circle(eye.x + s * 0.01, eye.y - s * 0.01, s * 0.01, WHITE);
    }
    draw_circle(head.x - s * 0.02, head.y + s * 0.04, s * 0.025, rgba(236, 140, 140, 0.55));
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

pub const fn hex(v: u32) -> Color {
    rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

// ---------------------------------------------------------------------------------------------------
// Couleurs des régions d'une grille
// ---------------------------------------------------------------------------------------------------

fn lin(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Couleur vue par un deutéranope (matrice de Machado 2009, sévérité maximale), en Lab.
fn deutan_lab(c: Color) -> [f32; 3] {
    let (r, g, b) = (lin(c.r), lin(c.g), lin(c.b));
    let dr = (0.367322 * r + 0.860646 * g - 0.227968 * b).clamp(0.0, 1.0);
    let dg = (0.280085 * r + 0.672501 * g + 0.047413 * b).clamp(0.0, 1.0);
    let db = (-0.011820 * r + 0.042940 * g + 0.968881 * b).clamp(0.0, 1.0);
    lab(dr, dg, db)
}

/// sRGB linéaire → CIE Lab (D65).
fn lab(r: f32, g: f32, b: f32) -> [f32; 3] {
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Couleur de chaque région (indice dans `u.regions`) : on prend les `n` premières couleurs de `u.order`,
/// puis coloriage glouton, la région la plus entourée d'abord, chacune recevant la couleur la plus éloignée
/// (vue par un deutéranope) de ses voisines déjà colorées. Déterministe.
pub fn assign_colors(regions: &[u8], n: usize, u: &Universe) -> Vec<usize> {
    let count = regions.iter().map(|&r| r as usize + 1).max().unwrap_or(0);
    let mut adj = vec![0u32; count];
    for i in 0..n * n {
        let (r, c) = (i / n, i % n);
        for j in [if c + 1 < n { Some(i + 1) } else { None }, if r + 1 < n { Some(i + n) } else { None }].into_iter().flatten() {
            let (a, b) = (regions[i] as usize, regions[j] as usize);
            if a != b {
                adj[a] |= 1 << b;
                adj[b] |= 1 << a;
            }
        }
    }
    let palette: Vec<usize> = u.order.iter().take(count.min(11)).map(|&k| k as usize).collect();
    let labs: Vec<[f32; 3]> = u.regions.iter().map(|&c| deutan_lab(c)).collect();
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&g| (std::cmp::Reverse(adj[g].count_ones()), g));
    let mut out = vec![usize::MAX; count];
    let mut used = vec![false; palette.len()];
    for &g in &order {
        let mut best = None;
        let mut best_d = -1.0f32;
        for (pi, &col) in palette.iter().enumerate() {
            if used[pi] {
                continue;
            }
            let mut d = f32::MAX;
            for h in 0..count {
                if adj[g] & (1 << h) != 0 && out[h] != usize::MAX {
                    d = d.min(dist(labs[col], labs[out[h]]));
                }
            }
            if d > best_d + 0.01 {
                best_d = d;
                best = Some(pi);
            }
        }
        let pi = best.unwrap_or(0);
        used[pi] = true;
        out[g] = palette[pi];
    }
    out
}
