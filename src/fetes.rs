#![allow(dead_code)]
//! Les dessins du Calendrier vivant (`docs/idees/oeufs_de_paques.md`, §2 et §4, lot 1) :
//! neige fine, houx au cadre de la grille, grelots de victoire, bonhomme et poisson de papier,
//! douze raisins du 31 décembre, couronne et fève du 6 janvier, Befana sur son balai, moments rares,
//! et numéros brodés du Rideau du défi.
//!
//! Tout est dessiné par le code (formes de `macroquad` et `gfx.rs`, aucun texte hors le numéro brodé)
//! et rien n'a d'état : chaque fonction reçoit l'instant (ou l'âge de l'effet) et en tire tout,
//! hasard compris (un hachage déterministe des indices). Les dessins restent hors de la grille
//! (`board_rect() = Rect(24, 216, 672, 672)` dans `play.rs`) sauf indication contraire, n'emploient
//! jamais de rouge saturé qui clignote, et respectent le plafond de 3 éclats par seconde (WCAG 2.3.1).

use macroquad::prelude::*;

use crate::gfx::*;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;
const FRAC_PI_2: f32 = std::f32::consts::FRAC_PI_2;
const FRAC_PI_4: f32 = std::f32::consts::FRAC_PI_4;

/// Durée de l'animation des grelots de victoire (`draw_bells`), alignée sur `effects::VICTORY_SECS`.
pub const BELLS_SECS: f32 = 1.5;

/// Instant à partir duquel le bonhomme ou le poisson de papier (`draw_paper_figure`) se décolle
/// pour tomber en tournoyant. Avant cet instant, la figurine reste collée de travers.
pub const PAPER_PEEL_AT: f32 = 0.65;

/// Durée de la chute en tournoyant après [`PAPER_PEEL_AT`] (soit `1,5 s` au total en mode automatique).
pub const PAPER_FALL_SECS: f32 = 0.85;

/// Durée maximale d'un moment rare (`draw_rare_moment`), hors de la grille.
pub const RARE_SECS: f32 = 1.5;

/// Cycle de la gerbe douce des douze raisins (3 bouquets décalés de 0,5 s → 2 éclats/s, sous les 3/s).
const GRAPES_BURST_CYCLE: f32 = 1.5;

/// Hauteur maximale de la bande de ciel au-dessus du cadre de la grille (`board_rect().y - 10 = 206`).
const TOP_SKY_MAX: f32 = 196.0;

// ---------------------------------------------------------------------------------------------------
// Catalogue
// ---------------------------------------------------------------------------------------------------

/// Figurine de papier découpé collée dans le dos d'une pièce (Inocentada du 28/12 ou 1er avril).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    /// Le bonhomme de papier blanc (« monigote » / « llufa ») de l'Inocentada (28 décembre).
    Man,
    /// Le poisson de papier du 1er avril.
    Fish,
}

impl Paper {
    pub const ALL: [Paper; 2] = [Paper::Man, Paper::Fish];
}

/// Un petit événement rare qui traverse le haut de l'écran pendant [`RARE_SECS`] au plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rare {
    /// Un bébé hérisson qui trottine (clin d'œil au Pré).
    BabyHedgehog,
    /// Une comète lumineuse qui file dans le ciel (clin d'œil à Flotte).
    Comet,
    /// Une hirondelle qui plonge et remonte.
    Swallow,
    /// Une feuille d'érable qui plane en se balançant (clin d'œil au Jardin).
    MapleLeaf,
    /// Un petit poisson doré qui glisse entre quelques bulles.
    Fish,
}

impl Rare {
    pub const ALL: [Rare; 5] = [
        Rare::BabyHedgehog,
        Rare::Comet,
        Rare::Swallow,
        Rare::MapleLeaf,
        Rare::Fish,
    ];
}

// ---------------------------------------------------------------------------------------------------
// Couleurs nommées (aucun rouge saturé qui clignote)
// ---------------------------------------------------------------------------------------------------

// Neige
const SNOW_CORE: Color = rgb(255, 255, 255);
const SNOW_HALO: Color = rgb(138, 162, 192);

// Houx
const HOLLY_OUTLINE: Color = rgb(20, 48, 32);
const HOLLY_DARK: Color = rgb(30, 86, 52);
const HOLLY_LIGHT: Color = rgb(52, 124, 72);
const HOLLY_VEIN: Color = rgb(148, 196, 138);
const BERRY_RED: Color = rgb(184, 48, 56);
const BERRY_SHADE: Color = rgb(122, 26, 34);

// Or, laiton, ruban
const GOLD_BRIGHT: Color = rgb(252, 224, 118);
const GOLD: Color = rgb(232, 182, 54);
const GOLD_DEEP: Color = rgb(168, 118, 28);
const BRONZE_INK: Color = rgb(86, 58, 20);
const RIBBON_WINE: Color = rgb(156, 46, 58);

// Papier découpé
const PAPER_WHITE: Color = rgb(248, 245, 238);
const PAPER_EDGE: Color = rgb(142, 138, 130);
const PAPER_CREASE: Color = rgb(212, 206, 194);
const PAPER_PENCIL: Color = rgb(98, 102, 116);
const TAPE_CREAM: Color = Color::new(0.95, 0.90, 0.72, 0.72);

// Douze raisins et horloge
const CLOCK_FACE: Color = rgb(252, 247, 234);
const CLOCK_INK: Color = rgb(44, 48, 72);
const GRAPE_LIGHT: Color = rgb(158, 206, 98);
const GRAPE_MID: Color = rgb(116, 168, 64);
const GRAPE_DARK: Color = rgb(70, 112, 38);
const SPARK_CHAMPAGNE: Color = rgb(255, 236, 170);
const SPARK_ICE: Color = rgb(186, 228, 252);
const SPARK_LILAC: Color = rgb(216, 194, 246);

// Couronne et fève
const JEWEL_RUBY: Color = rgb(182, 52, 66);
const JEWEL_SAPPHIRE: Color = rgb(62, 124, 204);
const JEWEL_EMERALD: Color = rgb(54, 152, 92);
const FEVE_CREAM: Color = rgb(245, 232, 204);
const FEVE_GLAZE: Color = rgb(214, 178, 116);
const FEVE_HILUM: Color = rgb(116, 80, 44);

// Befana et balai
const WOOD_HANDLE: Color = rgb(128, 84, 48);
const STRAW_LIGHT: Color = rgb(224, 184, 96);
const STRAW_DARK: Color = rgb(174, 128, 56);
const CLOAK_NIGHT: Color = rgb(52, 46, 76);
const SHAWL_OCHRE: Color = rgb(192, 104, 66);
const SACK_LINEN: Color = rgb(176, 134, 88);
const BEFANA_SKIN: Color = rgb(236, 202, 174);

// Moments rares
const RIM_LIGHT: Color = Color::new(1.0, 0.973, 0.925, 0.62);
const HEDGE_BODY: Color = rgb(154, 114, 86);
const HEDGE_SPINE: Color = rgb(104, 72, 50);
const HEDGE_FACE: Color = rgb(236, 214, 184);
const HEDGE_INK: Color = rgb(42, 30, 24);
const HEDGE_CHEEK: Color = rgb(236, 146, 152);
const COMET_HALO: Color = rgb(255, 206, 112);
const COMET_CORE: Color = rgb(255, 252, 242);
const COMET_ION: Color = rgb(196, 234, 255);
const SWALLOW_BLUE: Color = rgb(42, 58, 98);
const SWALLOW_CREAM: Color = rgb(246, 242, 232);
const SWALLOW_THROAT: Color = rgb(188, 90, 68);
const MAPLE_RED: Color = rgb(198, 78, 52);
const KOI_CORAL: Color = rgb(232, 126, 76);
const KOI_CREAM: Color = rgb(252, 244, 228);
const KOI_FIN: Color = rgb(182, 76, 46);
const WATER_BUBBLE: Color = rgb(178, 218, 240);

// ---------------------------------------------------------------------------------------------------
// Outils (même style que `effects.rs`)
// ---------------------------------------------------------------------------------------------------

/// Hasard sans état : deux entiers hachés en une valeur de `[0, 1)`. Calcul en `u32`, identique
/// sur le web (`wasm32`) et sur Android.
fn rnd(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x68E3_1DA4;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x >> 8) as f32 / 16_777_216.0
}

/// Ramène `v` dans `[0, 1[`.
fn wrap(v: f32) -> f32 {
    v.rem_euclid(1.0)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Petit disque peu coûteux (8 côtés).
fn dot(p: Vec2, r: f32, col: Color) {
    if r > 0.15 && col.a > 0.005 {
        draw_poly(p.x, p.y, 8, r, 0.0, col);
    }
}

/// Étincelle à quatre branches, de rayon `r`, tournée de `rot` (radians).
fn sparkle4(c: Vec2, r: f32, rot: f32, col: Color) {
    if r <= 0.2 || col.a <= 0.005 {
        return;
    }
    let pts: [Vec2; 8] = std::array::from_fn(|k| {
        let a = rot + k as f32 * FRAC_PI_4;
        c + vec2(a.cos(), a.sin()) * if k % 2 == 0 { r } else { r * 0.26 }
    });
    for k in 0..8 {
        draw_triangle(c, pts[k], pts[(k + 1) % 8], col);
    }
}

/// Hauteur et échelle de la bande de ciel en haut de `view`, strictement au-dessus du plateau.
fn top_sky_band(view: Rect) -> (f32, f32) {
    let top_h = (view.h * 0.16).min(TOP_SKY_MAX).max(40.0);
    let sc = (top_h / TOP_SKY_MAX).clamp(0.45, 1.0);
    (top_h, sc)
}

/// Segment arrondi (trait + deux demi-disques aux bouts) dans un repère `Xf`.
fn capsule_xf(xf: &Xf, a: Vec2, b: Vec2, r: f32, col: Color) {
    let pa = xf.p(a.x, a.y);
    let pb = xf.p(b.x, b.y);
    let rs = r * xf.s;
    draw_line(pa.x, pa.y, pb.x, pb.y, rs * 2.0, col);
    draw_circle(pa.x, pa.y, rs, col);
    draw_circle(pb.x, pb.y, rs, col);
}

/// Arc de cercle dessiné par segments de droite (`a0` à `a1` en radians).
fn arc_line(c: Vec2, r: f32, a0: f32, a1: f32, steps: usize, th: f32, col: Color) {
    let n = steps.max(2);
    for i in 0..n {
        let t0 = a0 + (a1 - a0) * i as f32 / n as f32;
        let t1 = a0 + (a1 - a0) * (i + 1) as f32 / n as f32;
        draw_line(
            c.x + r * t0.cos(),
            c.y + r * t0.sin(),
            c.x + r * t1.cos(),
            c.y + r * t1.sin(),
            th,
            col,
        );
    }
}

// ---------------------------------------------------------------------------------------------------
// 1. Neige fine (Nadal, 24–26/12)
// ---------------------------------------------------------------------------------------------------

/// Neige fine qui tombe sur tout l'écran `view`, à dessiner derrière l'interface (juste après le fond).
///
/// Tous les flocons sont déterministes (tirés d'un hachage de leur indice, aucun aléa par image) et
/// s'enroulent continûment autour de `view`. Quand `calm` vaut `true` (Animations réduites), la neige
/// est figée sur une image calme et équilibrée, quel que soit `t`. Un léger halo gris-bleu sous les
/// plus gros flocons assure leur visibilité aussi bien sur les ciels clairs (Atelier, Jardin) que sur
/// les nuits (Flotte, Lucifer).
pub fn draw_snow(view: Rect, t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let time = if calm { 0.0 } else { t };
    let pad = 18.0;
    let w = view.w + 2.0 * pad;
    let h = view.h + 2.0 * pad;

    // 90 flocons en trois plans : lointains (0..42), intermédiaires (42..78), cristaux à 6 branches (78..90).
    // Assez gros, et cernés d'un halo gris-bleu, pour se voir sur les ciels clairs.
    for k in 0..90u32 {
        let layer = if k < 42 {
            0
        } else if k < 78 {
            1
        } else {
            2
        };
        let speed = match layer {
            0 => 0.020 + 0.014 * rnd(k, 1),
            1 => 0.034 + 0.020 * rnd(k, 1),
            _ => 0.044 + 0.022 * rnd(k, 1),
        };
        let drift = (rnd(k, 2) - 0.35) * 0.008;
        let sway_amp = match layer {
            0 => 6.0 + 4.0 * rnd(k, 3),
            1 => 10.0 + 6.0 * rnd(k, 3),
            _ => 12.0 + 8.0 * rnd(k, 3),
        };
        let sway_freq = 0.55 + 0.65 * rnd(k, 4);
        let phase = rnd(k, 5) * TAU;

        let fy = wrap(rnd(k, 6) + time * speed);
        let fx = wrap(rnd(k, 7) + time * drift);
        let x = view.x - pad + w * fx + sway_amp * (time * sway_freq + phase).sin();
        let y = view.y - pad + h * fy;

        match layer {
            0 => {
                let r = 2.4 + 1.4 * rnd(k, 8);
                let a = 0.42 + 0.18 * rnd(k, 9);
                draw_poly(x, y, 6, r + 0.6, 0.0, alpha(SNOW_HALO, 0.5 * a));
                draw_poly(x, y, 6, r, 0.0, alpha(SNOW_CORE, a));
            }
            1 => {
                let r = 3.8 + 2.2 * rnd(k, 8);
                let a = 0.62 + 0.22 * rnd(k, 9);
                draw_poly(x + 0.5, y + 0.8, 6, r + 0.85, 0.0, alpha(SNOW_HALO, 0.55 * a));
                draw_poly(x, y, 6, r, 0.0, alpha(SNOW_CORE, a));
            }
            _ => {
                let r = 7.0 + 3.0 * rnd(k, 8);
                let a = 0.56 + 0.22 * rnd(k, 9);
                let spin = if k % 2 == 0 { 0.42 } else { -0.42 };
                let rot = rnd(k, 10) * TAU + time * spin;
                let th = (r * 0.22).max(1.0);
                // Trois axes croisés à 60° (cristal à 6 branches), sur une ombre douce.
                for b in 0..3 {
                    let ang = rot + b as f32 * PI / 3.0;
                    let d = vec2(ang.cos(), ang.sin()) * r;
                    draw_line(
                        x - d.x + 0.6,
                        y - d.y + 0.9,
                        x + d.x + 0.6,
                        y + d.y + 0.9,
                        th + 0.8,
                        alpha(SNOW_HALO, 0.5 * a),
                    );
                    draw_line(x - d.x, y - d.y, x + d.x, y + d.y, th, alpha(SNOW_CORE, a));
                }
                dot(vec2(x, y), r * 0.24, alpha(SNOW_CORE, a));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 2. Houx aux quatre coins du cadre (Nadal, 24–26/12)
// ---------------------------------------------------------------------------------------------------

/// Houx (feuilles dentelées et bouquets de trois baies) aux quatre coins extérieurs du cadre de la
/// grille `r` (par exemple `board_rect()`).
///
/// Tous les sommets des feuilles, contours et baies restent strictement à l'extérieur du rectangle
/// ouvert `r` (avec une marge positive) : aucune case de la grille n'est jamais couverte, même au
/// plus fort du léger balancement donné par `t`. Passer `t = 0.0` pour une image fixe.
pub fn draw_holly(r: Rect, t: f32) {
    if r.w <= 0.0 || r.h <= 0.0 {
        return;
    }
    let sc = (r.w.min(r.h) / 672.0).clamp(0.35, 1.35);
    let corners = [
        (vec2(r.x, r.y), -1.0f32, -1.0f32, 0.0f32),
        (vec2(r.right(), r.y), 1.0, -1.0, 1.4),
        (vec2(r.x, r.bottom()), -1.0, 1.0, 2.7),
        (vec2(r.right(), r.bottom()), 1.0, 1.0, 4.1),
    ];

    for (corner, sx, sy, ph) in corners {
        // Balancement très lent et borné (<= 0,85 px à l'échelle 1) : ne rapproche jamais la feuille de `r`.
        let sway_h = 0.85 * sc * (t * 1.1 + ph).sin();
        let sway_v = 0.85 * sc * (t * 1.1 + ph + 1.2).sin();

        // 1. Petite feuille d'angle pointée en diagonale vers l'extérieur (strictement dans le quadrant extérieur).
        let d_diag = vec2(sx, sy).normalize_or_zero();
        let n_diag = vec2(-d_diag.y, d_diag.x);
        let base_d = corner + vec2(sx * 6.5, sy * 6.5) * sc;
        let tip_d = corner + vec2(sx * 18.2, sy * 18.2) * sc + n_diag * (0.5 * sway_h);
        draw_holly_leaf(base_d, tip_d, n_diag, 3.8 * sc, 3.8 * sc, sc);

        // 2. Feuille horizontale longeant le bord haut ou bas du cadre (strictement hors de `r` en `y`).
        let base_h = corner + vec2(sx * 4.0, sy * 10.6) * sc;
        let tip_h = corner + vec2(-sx * 31.0, sy * 12.2) * sc + vec2(0.0, sy * sway_h);
        draw_holly_leaf(base_h, tip_h, vec2(0.0, sy), 5.2 * sc, 7.2 * sc, sc);

        // 3. Feuille verticale longeant le bord gauche ou droit du cadre (strictement hors de `r` en `x`).
        let base_v = corner + vec2(sx * 10.6, sy * 4.0) * sc;
        let tip_v = corner + vec2(sx * 12.2, -sy * 31.0) * sc + vec2(sx * sway_v, 0.0);
        draw_holly_leaf(base_v, tip_v, vec2(sx, 0.0), 5.2 * sc, 7.2 * sc, sc);

        // 4. Bouquet de trois baies posées sur l'arrondi extérieur du cadre (jamais dans `r`).
        let berries = [
            (11.4, 8.6, 3.4),
            (8.6, 11.4, 3.4),
            (6.8, 6.8, 3.7),
        ];
        // Légère lueur douce de reflet (jamais clignotante).
        let glint_a = 0.62 + 0.12 * (t * 0.9 + ph).sin();
        for (bx, by, br) in berries {
            let p = corner + vec2(sx * bx, sy * by) * sc;
            let rad = br * sc;
            draw_circle(p.x, p.y, rad + 1.1 * sc, HOLLY_OUTLINE);
            draw_circle(p.x, p.y, rad, BERRY_SHADE);
            draw_circle(p.x - 0.14 * rad, p.y - 0.16 * rad, rad * 0.84, BERRY_RED);
            draw_circle(p.x - 0.34 * rad, p.y - 0.34 * rad, rad * 0.28, alpha(WHITE, glint_a));
        }
    }
}

/// Une feuille de houx dentelée de `base` à `tip`. `out_nrm` pointe vers l'extérieur (demi-largeur
/// `half_out`), `-out_nrm` vers l'intérieur (`half_in`, plus serrée pour ne jamais toucher la grille).
fn draw_holly_leaf(base: Vec2, tip: Vec2, out_nrm: Vec2, half_in: f32, half_out: f32, sc: f32) {
    const S: [f32; 8] = [0.0, 0.16, 0.28, 0.44, 0.58, 0.72, 0.84, 1.0];
    const W: [f32; 8] = [0.0, 0.72, 0.40, 1.00, 0.44, 0.82, 0.34, 0.0];

    let axis = tip - base;
    let dir = axis.normalize_or_zero();
    let nrm = out_nrm.normalize_or_zero();
    let ol = 1.25 * sc;

    // Passe 0 : contour sombre élargi ; Passe 1 : deux moitiés nuancées de part et d'autre de la nervure.
    for pass in 0..2 {
        let e = if pass == 0 { ol } else { 0.0 };
        let b0 = base - dir * e;
        let t0 = tip + dir * (e * 1.15);
        let pad = |idx: usize| {
            if idx == 7 {
                0.0
            } else if idx == 0 {
                e * 0.35
            } else {
                e
            }
        };
        for i in 0..7 {
            let m0 = b0.lerp(t0, S[i]);
            let m1 = b0.lerp(t0, S[i + 1]);
            let (e0, e1) = (pad(i), pad(i + 1));
            let o0 = m0 + nrm * (half_out * W[i] + e0);
            let o1 = m1 + nrm * (half_out * W[i + 1] + e1);
            let n0 = m0 - nrm * (half_in * W[i] + e0);
            let n1 = m1 - nrm * (half_in * W[i + 1] + e1);
            let (col_out, col_in) = if pass == 0 {
                (HOLLY_OUTLINE, HOLLY_OUTLINE)
            } else {
                (HOLLY_LIGHT, HOLLY_DARK)
            };
            // Côté extérieur (deux triangles formant un quad convexe entre la nervure et le bord).
            draw_triangle(m0, o0, o1, col_out);
            draw_triangle(m0, o1, m1, col_out);
            // Côté intérieur.
            draw_triangle(m0, m1, n1, col_in);
            draw_triangle(m0, n1, n0, col_in);
        }
    }

    // Nervure centrale et trois petites nervures latérales vers les pointes.
    let v_th = (0.9 * sc).max(0.8);
    draw_line(base.x, base.y, tip.x, tip.y, v_th, alpha(HOLLY_VEIN, 0.82));
    for idx in [1usize, 3, 5] {
        let m = base.lerp(tip, S[idx] - 0.06);
        let p_out = base.lerp(tip, S[idx]) + nrm * (half_out * W[idx] * 0.62);
        let p_in = base.lerp(tip, S[idx]) - nrm * (half_in * W[idx] * 0.62);
        draw_line(m.x, m.y, p_out.x, p_out.y, v_th * 0.75, alpha(HOLLY_VEIN, 0.55));
        draw_line(m.x, m.y, p_in.x, p_in.y, v_th * 0.75, alpha(HOLLY_VEIN, 0.45));
    }
}

// ---------------------------------------------------------------------------------------------------
// 3. Deux grelots qui se balancent (Nadal, victoire)
// ---------------------------------------------------------------------------------------------------

/// Deux grelots dorés noués sous un ruban qui se balancent en tintant (durée [`BELLS_SECS`]).
///
/// Dessinés dans un carré de côté `s` centré sur `c`, pour `t` dans `[0, BELLS_SECS[` ; ne dessine
/// rien avant `0` ni après [`BELLS_SECS`]. Deux légers arcs sonores sur les côtés servent
/// d'équivalent visuel au tintement (accessibilité §2.7).
pub fn draw_bells(c: Vec2, s: f32, t: f32) {
    if s <= 0.0 || !(0.0..BELLS_SECS).contains(&t) {
        return;
    }
    let pop = ease_out_back((t / 0.18).min(1.0));
    let fade = ((BELLS_SECS - t) / 0.28).clamp(0.0, 1.0);
    let sc = s * pop;
    let knot = c + vec2(0.0, -0.19 * sc);

    // Balancement amorti de la paire + léger entrechoquement en opposition de phase.
    let damp = (-2.2 * t).exp();
    let swing = 0.28 * damp * (t * 16.5).sin();
    let clink = 0.065 * (-2.6 * t).exp() * (t * 16.5 + 0.5).cos().abs();
    let arm = 0.34 * sc;
    let bell_r = 0.21 * sc;

    // Deux petites feuilles de sapin / houx derrière le nœud.
    for sx in [-1.0f32, 1.0] {
        let base = knot + vec2(sx * 0.03 * sc, -0.02 * sc);
        let tip = knot + vec2(sx * 0.31 * sc, -0.14 * sc + 0.02 * sc * swing * sx);
        let d = (tip - base).normalize_or_zero();
        let nrm = vec2(sx * d.y, -sx * d.x);
        let ol = (0.015 * sc).max(1.2);
        let mid = base.lerp(tip, 0.52);
        draw_triangle(
            base - nrm * ol,
            tip + d * ol,
            mid + nrm * (0.075 * sc + ol),
            alpha(HOLLY_OUTLINE, fade),
        );
        draw_triangle(
            base + nrm * ol,
            tip + d * ol,
            mid - nrm * (0.075 * sc + ol),
            alpha(HOLLY_OUTLINE, fade),
        );
        draw_triangle(base, tip, mid + nrm * (0.075 * sc), alpha(HOLLY_LIGHT, fade));
        draw_triangle(base, tip, mid - nrm * (0.075 * sc), alpha(HOLLY_DARK, fade));
    }

    // Les deux grelots (gauche puis droit).
    for (idx, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let ang = swing + side * (0.34 + clink);
        let dir = vec2(ang.sin(), ang.cos());
        let bc = knot + dir * arm;
        // Cordelette dorée reliant le nœud à l'anneau du grelot.
        let top_ring = knot + dir * (arm - bell_r * 0.92);
        draw_line(
            knot.x,
            knot.y,
            top_ring.x,
            top_ring.y,
            (0.024 * sc).max(1.5),
            alpha(BRONZE_INK, fade),
        );
        draw_single_bell(bc, bell_r, -ang, fade, idx == 0);
    }

    // Nœud de ruban bordeaux au sommet.
    let bow_xf = Xf::new(knot, swing * 0.35, sc);
    let ol = 0.018;
    for pass in 0..2 {
        let e = if pass == 0 { ol } else { 0.0 };
        let col = if pass == 0 {
            alpha(BRONZE_INK, fade)
        } else {
            alpha(RIBBON_WINE, fade)
        };
        for sx in [-1.0f32, 1.0] {
            // Boucle du ruban.
            let loop_pts = [
                bow_xf.p(0.0, 0.0),
                bow_xf.p(sx * (0.14 + e), -0.09 - e),
                bow_xf.p(sx * (0.17 + e), 0.03 + e * 0.6),
            ];
            fill_convex(&loop_pts, col);
            // Pan qui pend doucement.
            let tail_pts = [
                bow_xf.p(sx * 0.01, 0.01),
                bow_xf.p(sx * (0.08 + e * 0.6), 0.16 + e),
                bow_xf.p(sx * (0.03 - e * 0.4), 0.18 + e),
            ];
            fill_convex(&tail_pts, col);
        }
        circle_xf(&bow_xf, 0.0, 0.0, 0.045 + e, col);
    }
    circle_xf(&bow_xf, -0.012, -0.012, 0.016, alpha(mix(RIBBON_WINE, WHITE, 0.45), fade));

    // Équivalent visuel du tintement : deux petits arcs sonores amortis sur les flancs.
    if (0.06..1.05).contains(&t) {
        let ring_a = ((t - 0.06) / 0.12).min(1.0) * (-2.3 * (t - 0.06)).exp() * fade;
        let pulse = 0.04 * sc * (t * 8.0).sin().abs();
        let col = alpha(GOLD_BRIGHT, 0.85 * ring_a);
        let th = (0.022 * sc).max(1.5);
        for sx in [-1.0f32, 1.0] {
            let center = c + vec2(sx * 0.20 * sc, 0.12 * sc);
            let base_a = if sx < 0.0 { PI } else { 0.0 };
            for k in 0..2 {
                let rad = (0.28 + 0.09 * k as f32) * sc + pulse;
                arc_line(center, rad, base_a - 0.45, base_a + 0.45, 8, th * (1.0 - 0.25 * k as f32), col);
            }
        }
    }
}

/// Un grelot sphérique doré, centré en `c`, de rayon `r`, tourné de `rot` (radians).
fn draw_single_bell(c: Vec2, r: f32, rot: f32, fade: f32, front_light: bool) {
    let xf = Xf::new(c, rot, r);
    let ol = (r * 0.11).max(1.5);

    // Ombre portée douce.
    draw_circle(c.x + r * 0.12, c.y + r * 0.18, r + ol * 0.5, Color::new(0.04, 0.03, 0.08, 0.22 * fade));

    // Anneau supérieur.
    let ring_p = xf.p(0.0, -1.04);
    draw_circle_lines(ring_p.x, ring_p.y, r * 0.22, (r * 0.12).max(1.5), alpha(BRONZE_INK, fade));
    draw_circle_lines(ring_p.x, ring_p.y, r * 0.20, (r * 0.07).max(1.0), alpha(GOLD, fade));

    // Sphère du grelot : contour bronze, base dorée ombrée, cœur or vif.
    draw_circle(c.x, c.y, r + ol, alpha(BRONZE_INK, fade));
    draw_circle(c.x, c.y, r, alpha(GOLD_DEEP, fade));
    let lit = if front_light { -0.10 } else { -0.06 };
    let body = xf.p(lit, -0.10);
    draw_circle(body.x, body.y, r * 0.86, alpha(GOLD, fade));

    // Nervure équatoriale caractéristique du grelot.
    let eq_l = xf.p(-0.96, 0.04);
    let eq_r = xf.p(0.96, 0.04);
    let eq_l2 = xf.p(-0.94, -0.06);
    let eq_r2 = xf.p(0.94, -0.06);
    draw_line(eq_l.x, eq_l.y, eq_r.x, eq_r.y, (r * 0.13).max(1.5), alpha(BRONZE_INK, 0.65 * fade));
    draw_line(eq_l2.x, eq_l2.y, eq_r2.x, eq_r2.y, (r * 0.09).max(1.2), alpha(GOLD_BRIGHT, 0.85 * fade));

    // Fente en sourire et deux trous ronds sur la moitié inférieure (bouche du grelot).
    let slot_l = xf.p(-0.44, 0.42);
    let slot_m = xf.p(0.0, 0.54);
    let slot_r = xf.p(0.44, 0.42);
    let sl_th = (r * 0.13).max(1.5);
    draw_line(slot_l.x, slot_l.y, slot_m.x, slot_m.y, sl_th, alpha(BRONZE_INK, fade));
    draw_line(slot_m.x, slot_m.y, slot_r.x, slot_r.y, sl_th, alpha(BRONZE_INK, fade));
    draw_circle(slot_l.x, slot_l.y, r * 0.14, alpha(BRONZE_INK, fade));
    draw_circle(slot_r.x, slot_r.y, r * 0.14, alpha(BRONZE_INK, fade));

    // Reflet métallique en haut à gauche.
    let hi = xf.p(-0.34, -0.44);
    draw_circle(hi.x, hi.y, r * 0.25, alpha(GOLD_BRIGHT, 0.85 * fade));
    let gl = xf.p(-0.42, -0.52);
    draw_circle(gl.x, gl.y, r * 0.11, alpha(WHITE, 0.85 * fade));
}

// ---------------------------------------------------------------------------------------------------
// 4. Bonhomme de papier (28/12) et poisson de papier (1er avril)
// ---------------------------------------------------------------------------------------------------

/// Figurine de papier blanc découpé : bonhomme ([`Paper::Man`], Inocentada du 28 décembre) ou
/// poisson ([`Paper::Fish`], 1er avril), collée de travers en `c` à l'échelle `s`.
///
/// Tant que `t <= PAPER_PEEL_AT`, la figurine reste collée de travers avec son petit morceau de ruban
/// adhésif (pour un décollage au toucher, garder `t = 0.0` puis faire avancer `t` à partir de
/// [`PAPER_PEEL_AT`]). Dès que `t > PAPER_PEEL_AT`, elle se décolle et tombe en tournoyant sur
/// [`PAPER_FALL_SECS`] secondes, puis ne dessine plus rien.
pub fn draw_paper_figure(c: Vec2, s: f32, t: f32, kind: Paper) {
    if s <= 0.0 || t < 0.0 || t >= PAPER_PEEL_AT + PAPER_FALL_SECS {
        return;
    }
    let base_rot = match kind {
        Paper::Man => 0.24,
        Paper::Fish => -0.22,
    };

    let (pos, rot, flip_x, fade, tape_a, sh_off) = if t <= PAPER_PEEL_AT {
        // Collée de travers : un imperceptible frémissement si `t > 0`, immobile à `t == 0`.
        let flutter = if t > 0.0 { 0.02 * (t * 4.5).sin() } else { 0.0 };
        (c, base_rot + flutter, 1.0f32, 1.0f32, 1.0f32, vec2(0.035, 0.055) * s)
    } else {
        // Décollage puis chute en feuille morte qui tournoie.
        let p = ((t - PAPER_PEEL_AT) / PAPER_FALL_SECS).clamp(0.0, 1.0);
        let spin_dir = if kind == Paper::Man { 1.0 } else { -1.0 };
        let dx = s * (0.16 * p + 0.44 * p * (p * 5.2).sin());
        let dy = s * (-0.11 * (p * PI).sin().max(0.0) * (1.0 - p) + 2.15 * p * p + 0.34 * p);
        let rot = base_rot + spin_dir * (p * 4.5 + 0.32 * (p * 7.5).sin());
        // Léger raccourcissement horizontal pour évoquer le retournement de la feuille de papier.
        let flip_x = 0.68 + 0.32 * (p * 8.0).cos().abs();
        let fade = ((1.0 - p) / 0.32).clamp(0.0, 1.0);
        let tape_a = (1.0 - p / 0.18).clamp(0.0, 1.0);
        let lift = (p / 0.25).min(1.0);
        let sh = vec2(0.04 + 0.10 * lift, 0.06 + 0.14 * lift) * s;
        (c + vec2(dx, dy), rot, flip_x, fade, tape_a, sh)
    };

    let xf = Xf::new(pos, rot, s);
    let sh_xf = xf.shifted(sh_off);

    match kind {
        Paper::Man => draw_paper_man(&xf, &sh_xf, flip_x, fade, tape_a),
        Paper::Fish => draw_paper_fish(&xf, &sh_xf, flip_x, fade, tape_a),
    }
}

fn draw_paper_man(xf: &Xf, sh_xf: &Xf, fx: f32, fade: f32, tape_a: f32) {
    let px = |x: f32| x * fx;
    let ol = 0.024;
    let body_pass = |tr: &Xf, e: f32, col: Color| {
        // Tête (suit l'aplatissement horizontal `fx` pendant le tournoiement).
        let h = tr.p(0.0, -0.27);
        draw_ellipse(
            h.x,
            h.y,
            (0.115 + e) * tr.s * fx,
            (0.115 + e) * tr.s,
            tr.rot.to_degrees(),
            col,
        );
        // Cou et torse.
        let torso = [
            tr.p(px(-0.095 - e), -0.17 - e * 0.5),
            tr.p(px(0.095 + e), -0.17 - e * 0.5),
            tr.p(px(0.12 + e), 0.13 + e * 0.5),
            tr.p(px(-0.12 - e), 0.13 + e * 0.5),
        ];
        fill_convex(&torso, col);
        // Bras écartés.
        capsule_xf(tr, vec2(px(-0.32), -0.09), vec2(px(0.32), -0.09), 0.048 + e, col);
        // Deux jambes écartées.
        capsule_xf(tr, vec2(px(-0.065), 0.10), vec2(px(-0.17), 0.36), 0.052 + e, col);
        capsule_xf(tr, vec2(px(0.065), 0.10), vec2(px(0.17), 0.36), 0.052 + e, col);
    };

    // Ombre, bord découpé, puis papier blanc.
    body_pass(sh_xf, ol * 0.6, Color::new(0.05, 0.06, 0.12, 0.20 * fade));
    body_pass(xf, ol, alpha(PAPER_EDGE, fade));
    body_pass(xf, 0.0, alpha(PAPER_WHITE, fade));

    // Pli central discret (papier plié en deux avant découpe).
    let top_c = xf.p(0.0, -0.37);
    let bot_c = xf.p(0.0, 0.12);
    draw_line(top_c.x, top_c.y, bot_c.x, bot_c.y, (0.012 * xf.s).max(1.0), alpha(PAPER_CREASE, 0.85 * fade));

    // Visage malicieux au crayon gris.
    let pen = alpha(PAPER_PENCIL, 0.82 * fade);
    for sx in [-1.0f32, 1.0] {
        let e = xf.p(px(sx * 0.042), -0.29);
        draw_circle(e.x, e.y, (0.016 * xf.s).max(1.0), pen);
    }
    let m0 = xf.p(px(-0.042), -0.235);
    let m1 = xf.p(0.0, -0.215);
    let m2 = xf.p(px(0.042), -0.235);
    let mth = (0.014 * xf.s).max(1.0);
    draw_line(m0.x, m0.y, m1.x, m1.y, mth, pen);
    draw_line(m1.x, m1.y, m2.x, m2.y, mth, pen);

    // Petit bout de ruban adhésif translucide posé de biais en haut.
    if tape_a > 0.01 {
        let tape_xf = Xf::new(xf.p(px(0.02), -0.36), xf.rot - 0.32, xf.s);
        rrect_xf(&tape_xf, 0.0, 0.0, 0.22, 0.068, 0.012, alpha(TAPE_CREAM, tape_a * fade));
    }
}

fn draw_paper_fish(xf: &Xf, sh_xf: &Xf, fx: f32, fade: f32, tape_a: f32) {
    let px = |x: f32| x * fx;
    let ol = 0.024;
    // Profil convexe du corps du poisson (tête à droite, naissance de la queue à gauche).
    const BODY: [(f32, f32); 9] = [
        (0.36, 0.0),
        (0.26, -0.12),
        (0.08, -0.19),
        (-0.10, -0.14),
        (-0.22, -0.04),
        (-0.22, 0.04),
        (-0.10, 0.14),
        (0.08, 0.19),
        (0.26, 0.12),
    ];

    let fish_pass = |tr: &Xf, e: f32, col: Color| {
        // Queue fourchue (deux triangles partant du pédoncule).
        let t_up = [
            tr.p(px(-0.17 + e * 0.4), 0.0),
            tr.p(px(-0.41 - e), -0.19 - e),
            tr.p(px(-0.34 - e * 0.5), 0.0),
        ];
        let t_dn = [
            tr.p(px(-0.17 + e * 0.4), 0.0),
            tr.p(px(-0.34 - e * 0.5), 0.0),
            tr.p(px(-0.41 - e), 0.19 + e),
        ];
        fill_convex(&t_up, col);
        fill_convex(&t_dn, col);

        // Nageoires dorsale et ventrale.
        let dorsal = [
            tr.p(px(0.10 + e * 0.4), -0.16),
            tr.p(px(-0.08 - e * 0.6), -0.13),
            tr.p(px(-0.10 - e * 0.8), -0.28 - e),
        ];
        let ventral = [
            tr.p(px(0.08 + e * 0.4), 0.16),
            tr.p(px(-0.06 - e * 0.6), 0.14),
            tr.p(px(-0.08 - e * 0.8), 0.26 + e),
        ];
        fill_convex(&dorsal, col);
        fill_convex(&ventral, col);

        // Corps gonflé radialement de `e`.
        let pts: [Vec2; 9] = std::array::from_fn(|i| {
            let (x, y) = BODY[i];
            let dir = vec2(x - 0.06, y).normalize_or_zero();
            tr.p(px(x + dir.x * e), y + dir.y * e)
        });
        fill_convex(&pts, col);
    };

    fish_pass(sh_xf, ol * 0.6, Color::new(0.05, 0.06, 0.12, 0.20 * fade));
    fish_pass(xf, ol, alpha(PAPER_EDGE, fade));
    fish_pass(xf, 0.0, alpha(PAPER_WHITE, fade));

    // Pli horizontal discret.
    let l0 = xf.p(px(-0.20), 0.0);
    let l1 = xf.p(px(0.32), 0.0);
    draw_line(l0.x, l0.y, l1.x, l1.y, (0.011 * xf.s).max(1.0), alpha(PAPER_CREASE, 0.75 * fade));

    // Traits de crayon : œil, sourire, ouïe et trois petites écailles.
    let pen = alpha(PAPER_PENCIL, 0.82 * fade);
    let th = (0.014 * xf.s).max(1.0);
    let eye = xf.p(px(0.20), -0.045);
    draw_circle(eye.x, eye.y, (0.022 * xf.s).max(1.2), pen);

    // Ouïe courbe.
    let g0 = xf.p(px(0.11), -0.09);
    let g1 = xf.p(px(0.08), 0.0);
    let g2 = xf.p(px(0.11), 0.09);
    draw_line(g0.x, g0.y, g1.x, g1.y, th, pen);
    draw_line(g1.x, g1.y, g2.x, g2.y, th, pen);

    // Petit sourire près du museau.
    let sm0 = xf.p(px(0.32), 0.03);
    let sm1 = xf.p(px(0.25), 0.055);
    draw_line(sm0.x, sm0.y, sm1.x, sm1.y, th, pen);

    // Trois écailles en chevrons arrondis.
    for &(sx, sy) in &[(-0.02f32, -0.045f32), (-0.02, 0.045), (-0.11, 0.0)] {
        let a = xf.p(px(sx + 0.02), sy - 0.04);
        let b = xf.p(px(sx - 0.02), sy);
        let d = xf.p(px(sx + 0.02), sy + 0.04);
        draw_line(a.x, a.y, b.x, b.y, th * 0.85, alpha(PAPER_PENCIL, 0.6 * fade));
        draw_line(b.x, b.y, d.x, d.y, th * 0.85, alpha(PAPER_PENCIL, 0.6 * fade));
    }

    // Bout de ruban adhésif collé sur le dos.
    if tape_a > 0.01 {
        let tape_xf = Xf::new(xf.p(px(0.04), -0.18), xf.rot + 0.28, xf.s);
        rrect_xf(&tape_xf, 0.0, 0.0, 0.22, 0.068, 0.012, alpha(TAPE_CREAM, tape_a * fade));
    }
}

// ---------------------------------------------------------------------------------------------------
// 5. Les douze raisins du 31 décembre (23:59:48 → 00:00)
// ---------------------------------------------------------------------------------------------------

/// Les douze raisins du 31 décembre : un cadran d'horloge cerclé de douze grains en couronne,
/// dessiné en haut de `view` (strictement hors de la grille).
///
/// - `eaten` (`0..=12`) : nombre de grains déjà avalés (dans le sens des aiguilles, de 1 h à 12 h).
/// - Le dernier grain avalé (`eaten - 1`) disparaît avec un petit « pop » sur la fraction de seconde
///   `t.rem_euclid(1.0)` (ainsi la fonction marche aussi bien avec un `t` remis à `0` à chaque coup
///   qu'avec un `t` continu compté depuis 23:59:48).
/// - À `eaten == 12`, les aiguilles atteignent minuit et une gerbe douce célèbre la nouvelle année
///   à raison de 2 éclats par seconde (3 bouquets espacés de `0,5 s` sur un cycle de `1,5 s`,
///   strictement sous le plafond WCAG 2.3.1 de 3 éclats/s).
pub fn draw_grapes(view: Rect, eaten: u8, t: f32) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let eaten = eaten.min(12);
    let (top_h, sc) = top_sky_band(view);
    let r_ring = (top_h * 0.355).clamp(26.0, 70.0);
    let r_dial = r_ring * 0.70;
    let grape_r = r_ring * 0.145;
    let c = vec2(view.x + view.w * 0.5, view.y + top_h * 0.51);
    let sub = wrap(t);

    // À minuit (`eaten == 12`) : halo doré très doux et gerbe lente derrière le cadran.
    if eaten == 12 {
        let glow_a = 0.15 + 0.05 * (t * TAU / GRAPES_BURST_CYCLE).sin();
        draw_circle(c.x, c.y, r_ring * 1.18, alpha(GOLD_BRIGHT, glow_a));
        draw_grapes_burst(view, c, r_ring, top_h, sc, t);
    }

    // Cadran d'horloge.
    draw_circle(c.x + 1.5 * sc, c.y + 4.0 * sc, r_dial + 4.0 * sc, Color::new(0.03, 0.04, 0.10, 0.22));
    draw_circle(c.x, c.y, r_dial + 3.6 * sc, BRONZE_INK);
    draw_circle(c.x, c.y, r_dial + 2.0 * sc, GOLD);
    draw_circle_lines(c.x, c.y, r_dial + 0.6 * sc, (1.4 * sc).max(1.0), GOLD_BRIGHT);
    draw_circle(c.x, c.y, r_dial - 2.6 * sc, CLOCK_FACE);
    draw_circle_lines(c.x, c.y, r_dial - 5.2 * sc, (1.0 * sc).max(0.8), alpha(GOLD_DEEP, 0.35));

    // Douze graduations des heures.
    for h in 0..12 {
        let a = -FRAC_PI_2 + h as f32 * TAU / 12.0;
        let d = vec2(a.cos(), a.sin());
        let major = h % 3 == 0;
        let r0 = r_dial - (if major { 12.0 } else { 9.0 }) * sc;
        let r1 = r_dial - 4.8 * sc;
        let th = (if major { 2.4 } else { 1.4 }) * sc;
        draw_line(c.x + d.x * r0, c.y + d.y * r0, c.x + d.x * r1, c.y + d.y * r1, th.max(1.0), CLOCK_INK);
    }

    // Aiguilles : heures et minutes presque à minuit, trotteuse de 48 s (`eaten = 0`) à 00 s (`eaten = 12`).
    let rem = (12 - eaten) as f32;
    let a_hour = -FRAC_PI_2 - rem * 0.0018;
    let a_min = -FRAC_PI_2 - (rem / 12.0) * (TAU / 60.0 * 0.25);
    let sec = 48.0 + eaten as f32;
    let a_sec = -FRAC_PI_2 + (sec / 60.0) * TAU;

    let draw_hand = |ang: f32, len: f32, th: f32, col: Color| {
        let d = vec2(ang.cos(), ang.sin());
        let p0 = c - d * (len * 0.16);
        let p1 = c + d * len;
        draw_line(p0.x, p0.y, p1.x, p1.y, th.max(1.2), col);
    };
    draw_hand(a_hour, r_dial * 0.48, 3.4 * sc, CLOCK_INK);
    draw_hand(a_min, r_dial * 0.68, 2.5 * sc, CLOCK_INK);
    draw_hand(a_sec, r_dial * 0.74, 1.6 * sc, GOLD_DEEP);
    draw_circle(c.x, c.y, 3.2 * sc, BRONZE_INK);
    draw_circle(c.x, c.y, 2.0 * sc, GOLD_BRIGHT);

    // Douze grains de raisin en cercle (1 h → 12 h ; le douzième est au sommet, à minuit).
    for i in 0..12u8 {
        let a = -FRAC_PI_2 + (i as f32 + 1.0) * TAU / 12.0;
        let dir = vec2(a.cos(), a.sin());
        let p = c + dir * r_ring;

        if i < eaten {
            // Emplacement discret du grain avalé.
            draw_circle(p.x, p.y, grape_r * 0.24, alpha(GOLD_DEEP, 0.30));
            // Petit « pop » sur le dernier grain avalé.
            if i + 1 == eaten && sub < 0.36 {
                let k = sub / 0.36;
                let fade = (1.0 - k).powi(2);
                let pop_r = grape_r * (0.72 + 1.15 * ease_out(k));
                draw_circle_lines(p.x, p.y, pop_r, (2.2 * sc).max(1.2), alpha(GRAPE_LIGHT, 0.85 * fade));
                for d_idx in 0..5u32 {
                    let da = a + d_idx as f32 * TAU / 5.0 + 0.3;
                    let dp = p + vec2(da.cos(), da.sin()) * (grape_r * (0.45 + 1.35 * ease_out(k)));
                    let dcol = if d_idx % 2 == 0 { GRAPE_LIGHT } else { SPARK_CHAMPAGNE };
                    dot(dp, grape_r * 0.24 * (1.0 - k), alpha(dcol, fade));
                }
            }
        } else {
            // Légère respiration sur le prochain grain à avaler.
            let pulse = if i == eaten && eaten < 12 {
                1.0 + 0.06 * (sub * PI).sin()
            } else {
                1.0
            };
            let gr = grape_r * pulse;
            // Minuscule pédoncule tourné vers le centre.
            let stem0 = p - dir * (gr * 0.78);
            let stem1 = p - dir * (gr * 1.18);
            draw_line(stem0.x, stem0.y, stem1.x, stem1.y, (1.4 * sc).max(1.0), GRAPE_DARK);
            // Ombre, contour, corps vert muscat et reflet.
            draw_circle(p.x + 0.8 * sc, p.y + 1.6 * sc, gr + 0.6 * sc, Color::new(0.03, 0.05, 0.02, 0.18));
            draw_circle(p.x, p.y, gr + 1.2 * sc, GRAPE_DARK);
            draw_circle(p.x, p.y, gr, GRAPE_MID);
            draw_circle(p.x - gr * 0.15, p.y - gr * 0.15, gr * 0.72, GRAPE_LIGHT);
            draw_circle(p.x - gr * 0.34, p.y - gr * 0.34, gr * 0.25, alpha(WHITE, 0.72));
        }
    }
}

/// Gerbe douce autour du cadran à minuit : 3 bouquets sur un cycle de 1,5 s (= 2 éclats/s < 3/s),
/// contenus dans la bande supérieure au-dessus de la grille.
fn draw_grapes_burst(view: Rect, c: Vec2, r_ring: f32, top_h: f32, sc: f32, t: f32) {
    let bx = (r_ring * 1.88).min(view.w * 0.34);
    let max_rad = (top_h * 0.23).min(44.0 * sc);
    let y_min = view.y + 10.0 * sc;
    let y_max = view.y + top_h - 8.0 * sc;
    let spots = [
        (vec2(c.x - bx, c.y - r_ring * 0.06), SPARK_CHAMPAGNE, 0.0f32),
        (vec2(c.x + bx, c.y - r_ring * 0.06), SPARK_ICE, 0.5f32),
        (vec2(c.x, c.y - r_ring * 0.22), SPARK_LILAC, 1.0f32),
    ];
    let life = 0.85f32;
    let cycle_idx = (t / GRAPES_BURST_CYCLE).floor() as i32 as u32;
    let ph = t.rem_euclid(GRAPES_BURST_CYCLE);

    for (b, (mut o, col, t0)) in spots.into_iter().enumerate() {
        // Le troisième bouquet alterne doucement entre la gauche et la droite d'un cycle à l'autre.
        if b == 2 {
            let side = if cycle_idx % 2 == 0 { -1.0 } else { 1.0 };
            o = vec2(c.x + side * bx * 0.78, c.y - r_ring * 0.28);
        }
        if (0.0..GRAPES_BURST_CYCLE).contains(&t) && t < t0 {
            continue;
        }
        let mut age = ph - t0;
        if age < 0.0 {
            age += GRAPES_BURST_CYCLE;
        }
        if !(0.0..life).contains(&age) {
            continue;
        }
        let k = age / life;
        // Montée douce (pas d'éclair brusque) puis extinction progressive.
        let env = (k / 0.14).min(1.0) * (1.0 - k).powf(1.35);
        draw_circle(o.x, o.y, max_rad * 0.42 * (0.5 + 0.5 * k), alpha(col, 0.16 * env));

        let rays = 10u32;
        for p in 0..rays {
            let seed = b as u32 * 37 + p;
            let a = p as f32 / rays as f32 * TAU + 0.18 * (rnd(seed, 1) - 0.5);
            let sp = 0.74 + 0.26 * rnd(seed, 2);
            let dir = vec2(a.cos(), a.sin());
            let at = |u: f32| {
                let q = o + dir * (max_rad * sp * ease_out(u)) + vec2(0.0, 12.0 * sc * u * u);
                vec2(q.x, q.y.clamp(y_min, y_max))
            };
            let head = at(k);
            let tail = at((k - 0.22).max(0.0));
            draw_line(tail.x, tail.y, head.x, head.y, (2.2 * sc).max(1.2), alpha(col, 0.72 * env));
            if p % 3 == 0 {
                sparkle4(head, (4.8 * sc) * (1.0 - 0.3 * k), a, alpha(mix(col, WHITE, 0.55), 0.9 * env));
            } else {
                dot(head, 2.3 * sc, alpha(mix(col, WHITE, 0.5), 0.85 * env));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 6. Couronne de la galette et fève (6 janvier)
// ---------------------------------------------------------------------------------------------------

/// La couronne dorée de la galette des rois (6 janvier), centrée sur `c` à l'échelle `s`.
///
/// Conçue pour être posée juste au-dessus de la pièce tirée par la date (ou en icône). Silhouette
/// cernée de bronze sombre, cinq pointes (trois devant, deux derrière en relief), perles d'or aux
/// sommets et trois cabochons colorés sur le bandeau.
pub fn draw_crown(c: Vec2, s: f32) {
    if s <= 0.0 {
        return;
    }
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    let ol = (s * 0.036).max(1.5);

    // Ombre portée douce sous le bandeau.
    draw_ellipse(c.x, c.y + 0.24 * s, 0.37 * s, 0.075 * s, 0.0, Color::new(0.04, 0.03, 0.08, 0.22));

    // Deux pointes arrière (relief).
    let back_peaks = [
        [p(-0.24, 0.04), p(-0.04, 0.04), p(-0.16, -0.24)],
        [p(0.04, 0.04), p(0.24, 0.04), p(0.16, -0.24)],
    ];
    for tri in back_peaks {
        let ctr = (tri[0] + tri[1] + tri[2]) / 3.0;
        let grow = |q: Vec2| q + (q - ctr).normalize_or_zero() * ol * 1.25;
        draw_triangle(grow(tri[0]), grow(tri[1]), grow(tri[2]), BRONZE_INK);
    }
    for tri in back_peaks {
        draw_triangle(tri[0], tri[1], tri[2], GOLD_DEEP);
    }

    // Silhouette principale de devant : bandeau légèrement évasé et trois grandes pointes.
    let crown_pass = |e: f32, main_col: Color, band_col: Color| {
        let base = [
            p(-0.34, 0.22) + vec2(-e, e),
            p(0.34, 0.22) + vec2(e, e),
            p(0.38, -0.02) + vec2(e, -e * 0.4),
            p(-0.38, -0.02) + vec2(-e, -e * 0.4),
        ];
        fill_convex(&base, band_col);

        let peaks = [
            [p(-0.38, -0.01) + vec2(-e, e * 0.4), p(-0.10, 0.02) + vec2(e * 0.4, e * 0.4), p(-0.37, -0.27) + vec2(-e * 0.7, -e * 1.2)],
            [p(-0.18, 0.02) + vec2(-e * 0.4, e * 0.4), p(0.18, 0.02) + vec2(e * 0.4, e * 0.4), p(0.0, -0.34) + vec2(0.0, -e * 1.3)],
            [p(0.10, 0.02) + vec2(-e * 0.4, e * 0.4), p(0.38, -0.01) + vec2(e, e * 0.4), p(0.37, -0.27) + vec2(e * 0.7, -e * 1.2)],
        ];
        for tri in peaks {
            draw_triangle(tri[0], tri[1], tri[2], main_col);
        }
        // Trois perles d'or aux pointes.
        for &(tx, ty) in &[(-0.37f32, -0.28f32), (0.0, -0.35), (0.37, -0.28)] {
            let pt = p(tx, ty);
            draw_circle(pt.x, pt.y, 0.048 * s + e, main_col);
        }
    };

    crown_pass(ol, BRONZE_INK, BRONZE_INK);
    crown_pass(0.0, GOLD, GOLD);

    // Facettes claires et ombrées pour donner du volume métallique.
    draw_triangle(p(-0.16, 0.02), p(0.0, 0.02), p(0.0, -0.33), GOLD_BRIGHT);
    draw_triangle(p(0.0, 0.02), p(0.16, 0.02), p(0.0, -0.33), mix(GOLD, GOLD_DEEP, 0.35));
    draw_triangle(p(-0.37, -0.01), p(-0.24, 0.01), p(-0.36, -0.26), GOLD_BRIGHT);
    draw_triangle(p(0.24, 0.01), p(0.37, -0.01), p(0.36, -0.26), mix(GOLD, GOLD_DEEP, 0.35));

    // Bandeau inférieur mouluré.
    let strip = [p(-0.345, 0.05), p(0.345, 0.05), p(0.335, 0.21), p(-0.335, 0.21)];
    fill_convex(&strip, mix(GOLD, GOLD_DEEP, 0.42));
    draw_line(
        p(-0.35, 0.05).x,
        p(-0.35, 0.05).y,
        p(0.35, 0.05).x,
        p(0.35, 0.05).y,
        (s * 0.024).max(1.2),
        GOLD_BRIGHT,
    );
    draw_line(
        p(-0.33, 0.21).x,
        p(-0.33, 0.21).y,
        p(0.33, 0.21).x,
        p(0.33, 0.21).y,
        (s * 0.02).max(1.0),
        BRONZE_INK,
    );

    // Reflets sur les trois perles.
    for &(tx, ty) in &[(-0.37f32, -0.28f32), (0.0, -0.35), (0.37, -0.28)] {
        let pt = p(tx - 0.014, ty - 0.014);
        draw_circle(pt.x, pt.y, 0.018 * s, alpha(WHITE, 0.85));
    }

    // Trois cabochons sertis sur le bandeau (émeraude, rubis doux, saphir).
    for &(jx, jr, col) in &[(-0.20f32, 0.044f32, JEWEL_EMERALD), (0.0, 0.054, JEWEL_RUBY), (0.20, 0.044, JEWEL_SAPPHIRE)] {
        let jp = p(jx, 0.13);
        draw_circle(jp.x, jp.y, (jr + 0.014) * s, BRONZE_INK);
        draw_circle(jp.x, jp.y, jr * s, col);
        draw_circle(jp.x - jr * 0.30 * s, jp.y - jr * 0.30 * s, jr * 0.30 * s, alpha(WHITE, 0.78));
    }
}

/// La fève de la galette (6 janvier), centrée sur `c` à l'échelle `s`.
///
/// Petite fève en porcelaine crème émaillée d'or, inclinée de biais, reconnaissable à sa silhouette
/// de haricot incurvé, son hile sombre dans le creux et une minuscule étoile dorée peinte au centre.
pub fn draw_feve(c: Vec2, s: f32) {
    if s <= 0.0 {
        return;
    }
    let xf = Xf::new(c, -0.30, s);
    let ol = 0.042;

    // Ombre de contact douce.
    draw_ellipse(c.x + 0.02 * s, c.y + 0.08 * s, 0.29 * s, 0.16 * s, -17.0, Color::new(0.04, 0.03, 0.08, 0.22));

    // Silhouette incurvée de la fève (deux lobes + dos bombé), cernée de bronze.
    let bean_pass = |e: f32, col: Color| {
        circle_xf(&xf, -0.115, 0.015, 0.175 + e, col);
        circle_xf(&xf, 0.125, 0.025, 0.155 + e, col);
        // Dos supérieur bombé reliant les deux lobes.
        let arch = [
            xf.p(-0.18 - e * 0.5, -0.12 - e * 0.6),
            xf.p(0.0, -0.185 - e),
            xf.p(0.18 + e * 0.5, -0.10 - e * 0.6),
            xf.p(0.12, 0.10 + e * 0.6),
            xf.p(-0.11, 0.10 + e * 0.6),
        ];
        fill_convex(&arch, col);
    };

    bean_pass(ol, BRONZE_INK);
    bean_pass(0.0, FEVE_CREAM);

    // Ombrage d'émail doré dans le bas de la fève.
    circle_xf(&xf, -0.10, 0.055, 0.13, alpha(FEVE_GLAZE, 0.55));
    circle_xf(&xf, 0.11, 0.060, 0.115, alpha(FEVE_GLAZE, 0.55));
    circle_xf(&xf, -0.09, -0.015, 0.135, FEVE_CREAM);
    circle_xf(&xf, 0.10, -0.005, 0.118, FEVE_CREAM);

    // Hile sombre (« œil » de la fève) sur le creux inférieur.
    capsule_xf(&xf, vec2(-0.045, 0.115), vec2(0.055, 0.115), 0.022, FEVE_HILUM);

    // Petite étoile dorée peinte sur la porcelaine.
    let star_c = xf.p(0.0, -0.02);
    icon_star(star_c, 0.095 * s, GOLD_DEEP);
    icon_star(star_c, 0.075 * s, GOLD_BRIGHT);

    // Reflets glacés de la porcelaine.
    circle_xf(&xf, -0.13, -0.085, 0.042, alpha(WHITE, 0.85));
    circle_xf(&xf, -0.05, -0.125, 0.022, alpha(WHITE, 0.72));
}

// ---------------------------------------------------------------------------------------------------
// 7. La Befana sur son balai (6 janvier)
// ---------------------------------------------------------------------------------------------------

/// La Befana sur son balai qui traverse le ciel de `view` de gauche à droite pour `k` de `0.0` à `1.0`.
///
/// La trajectoire suit un léger arc dans la bande supérieure au-dessus de la grille (`y < 206` en
/// `720 × 1280`), sans jamais masquer une case. Ne dessine rien hors de `[0.0, 1.0]`.
pub fn draw_broom(view: Rect, k: f32) {
    if view.w <= 0.0 || view.h <= 0.0 || !(0.0..=1.0).contains(&k) {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let margin = 74.0 * sc;
    let span = view.w + 2.0 * margin;
    let x = view.x - margin + span * k;
    let base_y = view.y + top_h * 0.54;
    let y = base_y - 20.0 * sc * (k * PI).sin() - 5.0 * sc * (k * TAU * 3.0).sin();

    // Légère inclinaison suivant la pente du vol.
    let dy_dk = -20.0 * sc * PI * (k * PI).cos() - 5.0 * sc * TAU * 3.0 * (k * TAU * 3.0).cos();
    let tilt = (dy_dk / span).atan().clamp(-0.22, 0.22) - 0.05;

    // Traînée de poussière d'étoiles dorées derrière les brins du balai.
    for i in 0..8u32 {
        let f = (i as f32 + 1.0) / 8.0;
        let back = (42.0 + 96.0 * f) * sc;
        let jitter_y = (rnd(i, 11) - 0.5) * 20.0 * sc + 5.0 * sc * (k * TAU * 4.0 + i as f32).sin();
        let sp = vec2(x - back, (y + 10.0 * sc + jitter_y).clamp(view.y + 8.0 * sc, view.y + top_h - 8.0 * sc));
        let a = (1.0 - f) * (k / 0.1).min(1.0) * ((1.0 - k) / 0.1).min(1.0);
        if i % 2 == 0 {
            sparkle4(sp, (5.5 - 2.5 * f) * sc, k * 6.0 + i as f32, alpha(GOLD_BRIGHT, 0.9 * a));
        } else {
            dot(sp, (2.6 - 1.2 * f) * sc, alpha(SPARK_CHAMPAGNE, 0.78 * a));
        }
    }

    let xf = Xf::new(vec2(x, y), tilt, sc);

    // Doux liseré clair derrière la silhouette (lisibilité sur ciels nocturnes Flotte / Lucifer).
    draw_circle(xf.p(4.0, -4.0).x, xf.p(4.0, -4.0).y, 30.0 * sc, alpha(SPARK_CHAMPAGNE, 0.14));

    // Manche du balai (bois), de l'arrière gauche vers l'avant droit.
    let sh0 = xf.p(-26.0, 9.0);
    let sh1 = xf.p(46.0, 3.0);
    draw_line(sh0.x, sh0.y, sh1.x, sh1.y, 6.2 * sc, CLOAK_NIGHT);
    draw_line(sh0.x, sh0.y, sh1.x, sh1.y, 3.8 * sc, WOOD_HANDLE);
    draw_line(xf.p(-24.0, 8.0).x, xf.p(-24.0, 8.0).y, xf.p(45.0, 2.0).x, xf.p(45.0, 2.0).y, 1.3 * sc, STRAW_LIGHT);

    // Touffe de paille du balai (à l'arrière gauche).
    let bristles_back = [xf.p(-22.0, 9.0), xf.p(-58.0, -2.0), xf.p(-55.0, 22.0)];
    fill_convex(&bristles_back, STRAW_DARK);
    let bristles_front = [xf.p(-23.0, 9.0), xf.p(-55.0, 1.0), xf.p(-58.0, 11.0), xf.p(-52.0, 20.0)];
    fill_convex(&bristles_front, STRAW_LIGHT);
    for row in [-6.0f32, 2.0, 9.0, 16.0] {
        let a = xf.p(-25.0, 9.0);
        let b = xf.p(-55.0, row);
        draw_line(a.x, a.y, b.x, b.y, 1.2 * sc, alpha(WOOD_HANDLE, 0.75));
    }
    // Lien du balai.
    let bind0 = xf.p(-25.0, 4.5);
    let bind1 = xf.p(-24.0, 14.0);
    draw_line(bind0.x, bind0.y, bind1.x, bind1.y, 4.2 * sc, SHAWL_OCHRE);

    // Petit sac de friandises attaché derrière elle sur le manche.
    circle_xf(&xf, -13.0, -1.0, 10.5, CLOAK_NIGHT);
    circle_xf(&xf, -13.0, -1.0, 9.0, SACK_LINEN);
    circle_xf(&xf, -15.5, -3.5, 4.2, alpha(STRAW_LIGHT, 0.55));
    tri_xf(&xf, (-14.0, -9.0), (-9.0, -13.5), (-17.5, -13.0), SACK_LINEN);

    // Manteau / jupe sombre de la Befana qui flotte au vent.
    let cloak = [
        xf.p(11.0, -12.0),
        xf.p(16.0, 14.0),
        xf.p(0.0, 17.0),
        xf.p(-24.0, 14.0),
        xf.p(-6.0, -6.0),
    ];
    fill_convex(&cloak, CLOAK_NIGHT);
    // Pan supérieur éclairé (bord de lune).
    draw_line(xf.p(-6.0, -6.0).x, xf.p(-6.0, -6.0).y, xf.p(-23.0, 13.0).x, xf.p(-23.0, 13.0).y, 1.6 * sc, alpha(RIM_LIGHT, 0.65));

    // Châle chaud en ocre-terre cuite sur les épaules.
    let shawl = [
        xf.p(12.0, -13.0),
        xf.p(18.0, -4.0),
        xf.p(-1.0, 0.0),
        xf.p(-10.0, -7.0),
    ];
    fill_convex(&shawl, SHAWL_OCHRE);

    // Bras tendu tenant le manche.
    capsule_xf(&xf, vec2(12.0, -7.0), vec2(25.0, 4.0), 3.0, CLOAK_NIGHT);
    circle_xf(&xf, 25.5, 4.0, 3.0, BEFANA_SKIN);

    // Tête de profil tournée vers la droite.
    circle_xf(&xf, 12.0, -19.0, 7.6, CLOAK_NIGHT);
    circle_xf(&xf, 12.0, -19.0, 6.4, BEFANA_SKIN);
    // Petit nez de profil et œil rieur.
    tri_xf(&xf, (16.5, -20.5), (16.5, -16.5), (21.5, -17.5), BEFANA_SKIN);
    circle_xf(&xf, 14.5, -20.0, 1.3, CLOAK_NIGHT);

    // Foulard / capuchon traditionnel noué (« fazzoletto ») flottant en arrière.
    let kerchief = [
        xf.p(16.5, -25.0),
        xf.p(6.0, -27.5),
        xf.p(-7.0, -22.5),
        xf.p(4.0, -14.5),
        xf.p(13.0, -14.5),
    ];
    fill_convex(&kerchief, CLOAK_NIGHT);
    let kerchief_band = [
        xf.p(15.5, -24.5),
        xf.p(7.5, -26.2),
        xf.p(3.0, -16.0),
        xf.p(10.0, -15.5),
    ];
    fill_convex(&kerchief_band, SHAWL_OCHRE);
    // Pointe du foulard qui claque au vent.
    tri_xf(&xf, (4.0, -24.0), (-9.0, -25.0), (-5.0, -18.5), SHAWL_OCHRE);
}

// ---------------------------------------------------------------------------------------------------
// 8. Moments rares (1,5 s au plus, hors de la grille, haut de l'écran)
// ---------------------------------------------------------------------------------------------------

/// Petit moment rare de [`RARE_SECS`] (1,5 s) au plus, dessiné exclusivement dans la bande supérieure
/// de `view` (au-dessus du cadre de la grille : ne masque jamais une case).
///
/// Ne dessine rien pour `t < 0.0` ni pour `t >= RARE_SECS`. Sur les écrans larges (paysage web), le
/// parcours reste centré dans la largeur de jeu (`V_W`) pour demeurer sous le regard du joueur.
pub fn draw_rare_moment(kind: Rare, view: Rect, t: f32) {
    if view.w <= 0.0 || view.h <= 0.0 || !(0.0..RARE_SECS).contains(&t) {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;
    let k = t / RARE_SECS;
    let env = (k / 0.14).min(1.0) * ((1.0 - k) / 0.18).min(1.0);

    match kind {
        Rare::BabyHedgehog => rare_baby_hedgehog(left, span_w, view.y, top_h, sc, k, t, env),
        Rare::Comet => rare_comet(left, span_w, view.y, top_h, sc, k, env),
        Rare::Swallow => rare_swallow(left, span_w, view.y, top_h, sc, k, t, env),
        Rare::MapleLeaf => rare_maple_leaf(left, span_w, view.y, top_h, sc, k, env),
        Rare::Fish => rare_fish(left, span_w, view.y, top_h, sc, k, t, env),
    }
}

/// Bébé hérisson qui trottine de gauche à droite dans le style du Pré.
fn rare_baby_hedgehog(left: f32, span_w: f32, top_y: f32, top_h: f32, sc: f32, k: f32, t: f32, env: f32) {
    let x = left + span_w * (0.09 + 0.82 * k);
    let ground_y = top_y + top_h * 0.72;
    let hop = 5.0 * sc * (t * 21.0).sin().abs();
    let c = vec2(x, ground_y - 14.0 * sc - hop);
    let s = 44.0 * sc;

    // Petits nuages de poussière derrière les pattes.
    for i in 0..3u32 {
        let lag = (i as f32 + 1.0) * 14.0 * sc;
        let puff_k = wrap(t * 3.5 + i as f32 * 0.33);
        let p = vec2(x - lag - puff_k * 8.0 * sc, ground_y - 4.0 * sc - puff_k * 6.0 * sc);
        draw_circle(p.x, p.y, (3.6 - 1.8 * puff_k) * sc, Color::new(0.95, 0.92, 0.85, 0.42 * (1.0 - puff_k) * env));
    }

    // Ombre au sol (reste collée à la ligne de course).
    draw_ellipse(x, ground_y, s * 0.30, s * 0.06, 0.0, Color::new(0.05, 0.04, 0.08, 0.22 * env));

    // Géométrie bébé (plus rond, tête un peu plus grande, 7 petits piquants).
    let stride = (t * 21.0).sin() * s * 0.06;
    let base_y = c.y + s * 0.14;
    let bc = vec2(c.x - s * 0.07, base_y);
    let (brx, bry) = (s * 0.23, s * 0.23);
    let head = vec2(c.x + s * 0.15, c.y + s * 0.05);
    let (hrx, hry) = (s * 0.145, s * 0.12);
    let tip = vec2(c.x + s * 0.34, c.y + s * 0.09);
    let legs = [
        vec2(c.x - s * 0.15 + stride, base_y + s * 0.03),
        vec2(c.x + s * 0.05 - stride, base_y + s * 0.03),
    ];
    let spines: [[Vec2; 3]; 7] = std::array::from_fn(|i| {
        let a = PI * (0.95 - 0.60 * i as f32 / 6.0);
        let dir = vec2(a.cos(), -a.sin());
        let on = bc + vec2(dir.x * brx, dir.y * bry);
        let side = vec2(-dir.y, dir.x) * (s * 0.055);
        [on - side, on + side, on + dir * (s * 0.10)]
    });

    // Trois passes (liseré clair, trait sombre, couleurs) comme dans `univers.rs`.
    for pass in 0..3 {
        let e = [3.2 * sc, 1.8 * sc, 0.0][pass];
        let col = |base: Color| match pass {
            0 => alpha(RIM_LIGHT, env),
            1 => alpha(HEDGE_INK, env),
            _ => alpha(base, env),
        };
        for &l in &legs {
            draw_ellipse(l.x, l.y, s * 0.055 + e, s * 0.035 + e, 0.0, col(HEDGE_INK));
        }
        for sp in &spines {
            let m = (sp[0] + sp[1] + sp[2]) / 3.0;
            let grow = |p: Vec2| p + (p - m).normalize_or_zero() * e * 1.3;
            draw_triangle(grow(sp[0]), grow(sp[1]), grow(sp[2]), col(HEDGE_SPINE));
        }
        // Corps en demi-ellipse.
        let steps = 14;
        for j in 0..steps {
            let a0 = PI * j as f32 / steps as f32;
            let a1 = PI * (j + 1) as f32 / steps as f32;
            let p0 = bc + vec2(a0.cos() * (brx + e), -a0.sin() * (bry + e));
            let p1 = bc + vec2(a1.cos() * (brx + e), -a1.sin() * (bry + e));
            draw_triangle(vec2(bc.x, bc.y + e), p0, p1, col(HEDGE_BODY));
        }
        draw_ellipse(head.x, head.y, hrx + e, hry + e, 0.0, col(HEDGE_FACE));
        draw_triangle(
            vec2(head.x, head.y - hry - e * 0.5),
            vec2(head.x, head.y + hry + e * 0.5),
            tip + vec2(e * 1.1, 0.0),
            col(HEDGE_FACE),
        );
    }

    // Museau, grand œil vif et joue rosée.
    draw_circle(tip.x, tip.y, s * 0.038, alpha(HEDGE_INK, env));
    let eye = vec2(head.x + s * 0.035, head.y - s * 0.025);
    draw_circle(eye.x, eye.y, s * 0.038, alpha(HEDGE_INK, env));
    draw_circle(eye.x + s * 0.012, eye.y - s * 0.012, s * 0.014, alpha(WHITE, env));
    draw_circle(head.x - s * 0.01, head.y + s * 0.045, s * 0.03, alpha(HEDGE_CHEEK, 0.6 * env));
}

/// Comète lumineuse qui file dans le haut du ciel avec une double queue effilée.
fn rare_comet(left: f32, span_w: f32, top_y: f32, top_h: f32, sc: f32, k: f32, env: f32) {
    let pos_at = |u: f32| {
        let u = u.clamp(0.0, 1.0);
        let x = left + span_w * (0.08 + 0.84 * ease_out(u));
        let y = top_y + top_h * (0.24 + 0.42 * u - 0.11 * (u * PI).sin());
        vec2(x, y)
    };

    // Échantillonnage de la queue derrière la tête.
    let segs = 14usize;
    let tail_span = 0.34f32;
    let pts: [Vec2; 15] = std::array::from_fn(|i| {
        let frac = i as f32 / segs as f32;
        pos_at((k - tail_span * (1.0 - frac)).max(0.0))
    });

    // Double traînée effilée (halo doré + queue ionique bleu pâle), construite en paires de triangles.
    for i in 0..segs {
        let f0 = i as f32 / segs as f32;
        let f1 = (i + 1) as f32 / segs as f32;
        let (p0, p1) = (pts[i], pts[i + 1]);
        if p0.distance_squared(p1) < 1e-4 {
            continue;
        }
        let d = (p1 - p0).normalize_or_zero();
        let n = vec2(-d.y, d.x);
        for (hw, col, amax) in [(11.5 * sc, COMET_HALO, 0.32), (6.0 * sc, COMET_ION, 0.42), (3.0 * sc, COMET_CORE, 0.88)] {
            let w0 = n * (hw * f0);
            let w1 = n * (hw * f1);
            let c = alpha(col, amax * (0.5 * (f0 + f1)).powi(2) * env);
            draw_triangle(p0 + w0, p1 + w1, p1 - w1, c);
            draw_triangle(p0 + w0, p1 - w1, p0 - w0, c);
        }
    }

    // Poussière scintillante dans le sillage.
    for j in 0..8u32 {
        let f = 0.18 + 0.72 * rnd(j, 21);
        let base = pos_at((k - tail_span * (1.0 - f)).max(0.0));
        let off = vec2((rnd(j, 22) - 0.5) * 14.0, (rnd(j, 23) - 0.5) * 16.0) * sc;
        let sp = base + off;
        let a = f * env * (0.55 + 0.45 * (k * 12.0 + j as f32 * 1.9).sin());
        dot(sp, (1.4 + 1.4 * rnd(j, 24)) * sc, alpha(SPARK_CHAMPAGNE, a));
    }

    // Tête de la comète : halo doux et étoile vive.
    let head = pts[segs];
    draw_circle(head.x, head.y, 17.0 * sc, alpha(COMET_HALO, 0.24 * env));
    draw_circle(head.x, head.y, 8.5 * sc, alpha(COMET_ION, 0.42 * env));
    draw_circle(head.x, head.y, 4.8 * sc, alpha(COMET_CORE, 0.95 * env));
    sparkle4(head, 15.0 * sc, k * 3.2, alpha(COMET_CORE, 0.92 * env));
}

/// Hirondelle en vol gracieux, ailes battantes et queue en fourche.
fn rare_swallow(left: f32, span_w: f32, top_y: f32, top_h: f32, sc: f32, k: f32, t: f32, env: f32) {
    let x = left + span_w * (0.07 + 0.86 * k);
    let y = top_y + top_h * (0.52 - 0.16 * (k * PI).sin() + 0.08 * (k * TAU * 1.5).sin());
    let dy_dk = top_h * (-0.16 * PI * (k * PI).cos() + 0.08 * TAU * 1.5 * (k * TAU * 1.5).cos());
    let pitch = (dy_dk / (span_w * 0.86)).atan().clamp(-0.32, 0.32);

    let xf = Xf::new(vec2(x, y), pitch, sc);
    let flap = (t * 15.0).sin();
    let wing_y = -24.0 * flap;

    // Liseré clair subtil derrière les ailes et le corps (lisible sur ciels sombres).
    let draw_bird = |e: f32, blue: Color, cream: Color, throat: Color| {
        // Queue fourchue (deux longues plumes effilées vers l'arrière gauche).
        tri_xf(&xf, (-8.0, -2.0 - e), (-32.0 - e, -12.0 - e * 0.6), (-18.0, 0.0), blue);
        tri_xf(&xf, (-8.0, 2.0 + e), (-32.0 - e, 12.0 + e * 0.6), (-18.0, 0.0), blue);

        // Aile arrière (plus haut / plus bas selon le battement).
        tri_xf(&xf, (4.0, -3.0), (-11.0 - e, wing_y * 0.85 - 8.0 - e), (-7.0, 1.0), shade(blue, 0.85));

        // Corps fuselé.
        let body = [
            xf.p(17.0 + e, -1.0),
            xf.p(8.0, -6.5 - e),
            xf.p(-12.0 - e * 0.5, -3.5 - e * 0.5),
            xf.p(-12.0 - e * 0.5, 4.0 + e * 0.5),
            xf.p(6.0, 6.5 + e),
        ];
        fill_convex(&body, blue);

        // Poitrine crème et gorge rousse.
        let belly = [
            xf.p(12.0, 1.0),
            xf.p(4.0, 5.5),
            xf.p(-9.0, 3.2),
            xf.p(0.0, 0.5),
        ];
        fill_convex(&belly, cream);
        tri_xf(&xf, (15.5, -0.5), (10.5, 4.0), (10.0, -1.5), throat);

        // Petit bec.
        tri_xf(&xf, (16.0, -2.2), (22.0 + e, -0.8), (16.0, 0.6), blue);

        // Grande aile avant en faux.
        tri_xf(&xf, (6.0, -1.0), (-15.0 - e, wing_y - e * flap.signum()), (-7.0, 3.0), blue);
    };

    draw_bird(2.0, alpha(RIM_LIGHT, 0.75 * env), alpha(RIM_LIGHT, 0.75 * env), alpha(RIM_LIGHT, 0.75 * env));
    draw_bird(0.0, alpha(SWALLOW_BLUE, env), alpha(SWALLOW_CREAM, env), alpha(SWALLOW_THROAT, env));
    circle_xf(&xf, 13.0, -2.4, 1.3, alpha(WHITE, 0.9 * env));
}

/// Feuille d'érable à cinq lobes qui plane en se balançant doucement dans le haut du ciel.
fn rare_maple_leaf(left: f32, span_w: f32, top_y: f32, top_h: f32, sc: f32, k: f32, env: f32) {
    let x = left + span_w * (0.22 + 0.56 * k) + 38.0 * sc * (k * TAU * 1.6).sin();
    let y = top_y + top_h * (0.22 + 0.54 * k) - 9.0 * sc * (k * TAU * 3.2).cos();
    let rot = 0.58 * (k * TAU * 1.6).cos() + 0.25 * k;
    let c = vec2(x, y);
    let r = 21.0 * sc;

    let dir = |a: f32| vec2((a + rot).cos(), (a + rot).sin());
    let up = -FRAC_PI_2;
    let lobes = [(up, 1.0f32), (up + 0.95, 0.86), (up - 0.95, 0.86), (up + 1.95, 0.55), (up - 1.95, 0.55)];

    // Ombre légère + liseré clair discret pour les ciels sombres.
    for (pass, (off, grow, col)) in [
        (vec2(1.5, 3.0) * sc, 1.04f32, Color::new(0.05, 0.03, 0.06, 0.18 * env)),
        (vec2(0.0, 0.0), 1.09, alpha(RIM_LIGHT, 0.65 * env)),
        (vec2(0.0, 0.0), 1.0, alpha(MAPLE_RED, env)),
    ]
    .into_iter()
    .enumerate()
    {
        let o = c + off;
        let rr = r * grow;
        if pass == 2 {
            let st = o + dir(FRAC_PI_2) * (rr * 0.78);
            draw_line(o.x, o.y, st.x, st.y, (rr * 0.09).max(1.2), alpha(shade(MAPLE_RED, 0.68), env));
        }
        for (a, l) in lobes {
            let tip = o + dir(a) * (rr * l);
            fill_convex(
                &[
                    o,
                    o + dir(a - 0.42) * (rr * 0.36),
                    o + dir(a - 0.20) * (rr * l * 0.68),
                    tip,
                    o + dir(a + 0.20) * (rr * l * 0.68),
                    o + dir(a + 0.42) * (rr * 0.36),
                ],
                col,
            );
            if pass == 2 {
                draw_line(o.x, o.y, tip.x, tip.y, (rr * 0.045).max(0.9), alpha(shade(MAPLE_RED, 0.68), env));
            }
        }
        draw_circle(o.x, o.y, rr * 0.28, col);
    }
}

/// Petit poisson doré-corail qui glisse en ondulant entre quelques bulles translucides.
fn rare_fish(left: f32, span_w: f32, top_y: f32, top_h: f32, sc: f32, k: f32, t: f32, env: f32) {
    let x = left + span_w * (0.08 + 0.84 * k);
    let y = top_y + top_h * 0.52 + 12.0 * sc * (k * TAU * 1.8).sin();
    let dy_dk = 12.0 * sc * TAU * 1.8 * (k * TAU * 1.8).cos();
    let heading = (dy_dk / (span_w * 0.84)).atan().clamp(-0.26, 0.26);
    let wag = (t * 16.0).sin() * 5.0;

    // Quelques petites bulles translucides qui remontent doucement dans le sillage.
    for i in 0..4u32 {
        let lag = (22.0 + 18.0 * i as f32) * sc;
        let rise = wrap(t * 1.6 + i as f32 * 0.27) * 16.0 * sc;
        let bp = vec2(x - lag, (y - rise + (rnd(i, 31) - 0.5) * 10.0 * sc).max(top_y + 10.0 * sc));
        let br = (2.2 + 1.6 * rnd(i, 32)) * sc;
        draw_circle_lines(bp.x, bp.y, br, (1.2 * sc).max(1.0), alpha(WATER_BUBBLE, 0.72 * env));
        dot(bp - vec2(br * 0.3, br * 0.3), br * 0.25, alpha(WHITE, 0.7 * env));
    }

    let xf = Xf::new(vec2(x, y), heading, sc);
    let draw_koi = |e: f32, body_c: Color, fin_c: Color, cream_c: Color| {
        // Queue fourchue qui bat.
        tri_xf(&xf, (-11.0, 0.0), (-29.0 - e, -11.0 + wag - e), (-22.0 - e * 0.5, wag * 0.5), fin_c);
        tri_xf(&xf, (-11.0, 0.0), (-22.0 - e * 0.5, wag * 0.5), (-29.0 - e, 11.0 + wag + e), fin_c);
        // Nageoires dorsale et pectorale.
        tri_xf(&xf, (4.0, -8.5), (-7.0, -7.0), (-9.0 - e, -16.0 - e), fin_c);
        tri_xf(&xf, (4.0, 7.5), (-5.0, 6.5), (-7.0 - e, 14.5 + e), fin_c);
        // Corps galbé.
        let pts = [
            xf.p(21.0 + e, 0.0),
            xf.p(14.0, -7.5 - e),
            xf.p(1.0, -10.0 - e),
            xf.p(-13.0 - e * 0.5, -4.5 - e * 0.5),
            xf.p(-13.0 - e * 0.5, 4.5 + e * 0.5),
            xf.p(1.0, 10.0 + e),
            xf.p(14.0, 7.5 + e),
        ];
        fill_convex(&pts, body_c);
        // Taches crème sur le flanc (motif carpe koï).
        if e == 0.0 {
            circle_xf(&xf, 2.0, -1.5, 5.2, cream_c);
            circle_xf(&xf, -6.5, 2.0, 3.8, cream_c);
        }
    };

    draw_koi(2.8, alpha(RIM_LIGHT, 0.72 * env), alpha(RIM_LIGHT, 0.72 * env), alpha(RIM_LIGHT, 0.72 * env));
    draw_koi(1.4, alpha(HEDGE_INK, env), alpha(HEDGE_INK, env), alpha(HEDGE_INK, env));
    draw_koi(0.0, alpha(KOI_CORAL, env), alpha(KOI_FIN, env), alpha(KOI_CREAM, env));
    circle_xf(&xf, 13.0, -2.2, 2.0, alpha(HEDGE_INK, env));
    circle_xf(&xf, 13.6, -2.8, 0.8, alpha(WHITE, env));
}

// ---------------------------------------------------------------------------------------------------
// 9. Numéro brodé pour le Rideau du défi (#100, #365, #500, #1000, #1470…)
// ---------------------------------------------------------------------------------------------------

/// Numéro de défi brodé (`#100`, `#365`…) pour le Rideau du défi, centré en `c` à la taille `s`,
/// dans la couleur de fil `col` (par exemple doré ou crème sur le tissu du rideau).
///
/// Combine le chiffre tracé au point satin (épaisseur de fil, ombre d'aiguille et reflet soyeux)
/// avec un cartouche cousu au point arrière tout autour et des motifs de points de croix.
pub fn draw_embroidered_number(font: &Font, c: Vec2, n: u32, s: f32, col: Color) {
    if s <= 0.0 || col.a <= 0.005 {
        return;
    }
    let label = format!("#{n}");
    let measured = text_size(font, &label, s);
    let tw = measured.x.max(s * 0.58 * label.len() as f32);

    let pad_x = s * 0.66;
    let pad_y = s * 0.36;
    let w = tw + 2.0 * pad_x;
    let h = s * 1.12 + 2.0 * pad_y;
    let rad = (h * 0.36).min(w * 0.24);
    let rect = Rect::new(c.x - w * 0.5, c.y - h * 0.5, w, h);

    // Légère empreinte sombre du tissu sous la broderie (détache le fil sur les plis du rideau).
    rrect(rect.x, rect.y, rect.w, rect.h, rad, Color::new(0.02, 0.02, 0.06, 0.18 * col.a));

    // Contour cousu au point arrière (« backstitch ») le long du périmètre arrondi.
    let stitch_th = (s * 0.058).clamp(2.0, 4.4);
    let pitch = (s * 0.22).clamp(7.0, 14.0);
    draw_backstitch_rrect(rect, rad, pitch, stitch_th, col);

    // Frises de points de croix en haut et en bas du cartouche.
    let cross_half = (s * 0.072).clamp(2.6, 5.4);
    let cross_th = (s * 0.042).clamp(1.5, 3.2);
    let cross_step = cross_half * 3.1;
    let span_x = (tw * 0.88).max(cross_step);
    let count = ((span_x / cross_step).floor() as usize).clamp(3, 13);
    let count = if count % 2 == 0 { count + 1 } else { count };
    let x0 = c.x - (count as f32 - 1.0) * 0.5 * cross_step;
    for side in [-1.0f32, 1.0] {
        let y = c.y + side * (h * 0.5 - pad_y * 0.44);
        for i in 0..count {
            draw_cross_stitch(vec2(x0 + i as f32 * cross_step, y), cross_half, cross_th, col);
        }
    }

    // Deux petites rosaces brodées (étoile de points de croix) à gauche et à droite du numéro.
    let flank = tw * 0.5 + pad_x * 0.52;
    for sx in [-1.0f32, 1.0] {
        let f = vec2(c.x + sx * flank, c.y);
        draw_cross_stitch(f, cross_half * 1.15, cross_th, col);
        let d = cross_half * 2.1;
        for off in [vec2(0.0, -d), vec2(0.0, d), vec2(sx * d * 0.85, 0.0)] {
            draw_cross_stitch(f + off, cross_half * 0.65, cross_th * 0.85, alpha(col, 0.85));
        }
    }

    // Le numéro `#n` en relief de point satin : ombre portée, bourrelet de fil sombre, fil principal et reflet.
    let o = (s * 0.044).max(1.2);
    let deep = shade(col, 0.52);
    let sheen = alpha(shade(col, 1.55), 0.45);
    text_c(font, &label, c.x + o * 0.5, c.y + o * 1.35, s, Color::new(0.0, 0.0, 0.05, 0.34 * col.a));
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        text_c(font, &label, c.x + a.cos() * o, c.y + a.sin() * o, s, deep);
    }
    text_c(font, &label, c.x, c.y, s, col);
    text_c(font, &label, c.x - o * 0.32, c.y - o * 0.36, s, sheen);
}

/// Un point de croix brodé (`×`) centré en `p`, de demi-taille `half`, avec ombre d'aiguille et reflet.
fn draw_cross_stitch(p: Vec2, half: f32, th: f32, col: Color) {
    let sh = Color::new(0.0, 0.0, 0.05, 0.30 * col.a);
    let under = shade(col, 0.82);
    let hi = alpha(shade(col, 1.50), 0.55);
    // Trous d'aiguille aux quatre coins.
    let hole = Color::new(0.0, 0.0, 0.04, 0.32 * col.a);
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        dot(p + vec2(sx * half, sy * half), (th * 0.42).max(0.8), hole);
    }
    // Premier brin (`\`), dessous.
    draw_line(p.x - half, p.y - half + 1.1, p.x + half, p.y + half + 1.1, th, sh);
    draw_line(p.x - half, p.y - half, p.x + half, p.y + half, th, under);
    // Second brin (`/`), dessus, avec un filet de brillance au croisement.
    draw_line(p.x - half, p.y + half + 1.1, p.x + half, p.y - half + 1.1, th, sh);
    draw_line(p.x - half, p.y + half, p.x + half, p.y - half, th, col);
    draw_line(p.x - half * 0.45, p.y + half * 0.45, p.x + half * 0.45, p.y - half * 0.45, (th * 0.38).max(0.8), hi);
}

/// Périmètre d'un rectangle arrondi cousu au point arrière (petits points réguliers percés aux bouts).
fn draw_backstitch_rrect(r: Rect, rad: f32, pitch: f32, th: f32, col: Color) {
    let rad = rad.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
    let seg = 6usize;
    let corners = [
        (r.right() - rad, r.y + rad, -FRAC_PI_2),
        (r.right() - rad, r.bottom() - rad, 0.0),
        (r.x + rad, r.bottom() - rad, FRAC_PI_2),
        (r.x + rad, r.y + rad, PI),
    ];
    let mut pts = Vec::with_capacity(4 * (seg + 1) + 1);
    for (cx, cy, a0) in corners {
        for k in 0..=seg {
            let a = a0 + FRAC_PI_2 * k as f32 / seg as f32;
            pts.push(vec2(cx + rad * a.cos(), cy + rad * a.sin()));
        }
    }
    if pts.len() < 2 {
        return;
    }
    pts.push(pts[0]);

    // Longueur cumulée pour échantillonner des points réguliers tout autour du contour.
    let mut cum = Vec::with_capacity(pts.len());
    cum.push(0.0f32);
    let mut total = 0.0f32;
    for wnd in pts.windows(2) {
        total += wnd[0].distance(wnd[1]);
        cum.push(total);
    }
    if total <= 1.0 {
        return;
    }
    let sample = |d: f32| -> Vec2 {
        let d = d.rem_euclid(total);
        let idx = cum.partition_point(|&v| v <= d).saturating_sub(1).min(pts.len() - 2);
        let seg_len = (cum[idx + 1] - cum[idx]).max(1e-4);
        pts[idx].lerp(pts[idx + 1], ((d - cum[idx]) / seg_len).clamp(0.0, 1.0))
    };

    let n_stitches = (total / pitch).round().max(8.0) as usize;
    let step = total / n_stitches as f32;
    let sh = Color::new(0.0, 0.0, 0.05, 0.30 * col.a);
    let hole = Color::new(0.0, 0.0, 0.04, 0.34 * col.a);
    let hi = alpha(shade(col, 1.45), 0.52);

    for i in 0..n_stitches {
        let d0 = i as f32 * step + step * 0.14;
        let d1 = i as f32 * step + step * 0.86;
        let a = sample(d0);
        let b = sample(d1);
        dot(a, (th * 0.42).max(0.8), hole);
        dot(b, (th * 0.42).max(0.8), hole);
        draw_line(a.x, a.y + 1.2, b.x, b.y + 1.2, th, sh);
        draw_line(a.x, a.y, b.x, b.y, th, col);
        let m0 = a.lerp(b, 0.2);
        let m1 = a.lerp(b, 0.8);
        draw_line(m0.x, m0.y - 0.4, m1.x, m1.y - 0.4, (th * 0.35).max(0.8), hi);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les constantes respectent les plafonds du cahier des charges (§2.4 et WCAG 2.3.1).
    #[test]
    fn constantes_et_plafonds() {
        assert!(BELLS_SECS <= 1.5);
        assert!(RARE_SECS <= 1.5);
        assert!(PAPER_PEEL_AT > 0.0);
        assert!(PAPER_PEEL_AT + PAPER_FALL_SECS <= 1.5 + 1e-6);
        // 3 bouquets par cycle de `GRAPES_BURST_CYCLE` secondes → au plus 3 éclats/s (WCAG 2.3.1).
        let rate = 3.0 / GRAPES_BURST_CYCLE;
        assert!(rate <= 3.0, "fréquence de la gerbe trop élevée : {rate}/s");
    }

    /// La bande supérieure de ciel reste strictement au-dessus du cadre de la grille (`216 - 10 = 206`).
    #[test]
    fn bande_ciel_hors_grille() {
        let view = Rect::new(0.0, 0.0, V_W, V_H);
        let (top_h, sc) = top_sky_band(view);
        assert!(view.y + top_h < 206.0);
        assert!((sc - 1.0).abs() < 1e-6);
    }

    /// Le hachage déterministe renvoie toujours des valeurs dans `[0, 1)`.
    #[test]
    fn hasard_deterministe_borne() {
        for a in 0..200u32 {
            for b in 0..12u32 {
                let v = rnd(a, b);
                assert!((0.0..1.0).contains(&v), "rnd({a}, {b}) = {v}");
                assert_eq!(v, rnd(a, b));
            }
        }
    }
}
