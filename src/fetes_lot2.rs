#![allow(dead_code)]
//! Les dessins du Calendrier vivant pour les lots 2 et 3 (`docs/idees/oeufs_de_paques.md`, §2 et §4) :
//! croix de Brigid, crêpe qui saute, loups vénitiens, cœur de papier entre deux pièces, fumée de
//! mascletà, falla de gemmes et sa cremà sans scintillement, trèfles et harpe de Pádraig, cercle de π,
//! œufs de Pâques et hérissons nouveau-nés, cerfs-volants (cachirulos), chat noir et « toca madera »,
//! lune pleine, lucioles et hérissons noctambules, hérisson qui hiberne et éternue, feu de la
//! Saint-Jean, étoiles filantes, soleil noir cerclé d'or, mouchoir de la Mocadorà avec fruits de
//! massepain, navet de Samhain creusé, et bougie d'anniversaire sur le logo.
//!
//! Même style et mêmes garanties que `fetes.rs` : tout est dessiné par le code (primitives de
//! `macroquad` 0.4 et `gfx.rs`, aucun texte), sans état (hasard déterministe en `u32`, identique sur
//! le web et Android), hors de la grille (`board_rect() = Rect(24, 216, 672, 672)` dans `play.rs`)
//! sauf ce que le document autorise à la victoire, sans rouge saturé qui clignote, au plus 3 éclats
//! par seconde (WCAG 2.3.1), et avec un paramètre `calm` (Animations réduites) qui fige chaque dessin
//! sur une image complète et équilibrée.

use macroquad::prelude::*;

use crate::gfx::*;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;
const FRAC_PI_2: f32 = std::f32::consts::FRAC_PI_2;
const FRAC_PI_4: f32 = std::f32::consts::FRAC_PI_4;

/// Durée de l'envoi du cœur de papier entre deux pièces (14 février, §2.4 : 1,5 s au plus).
pub const HEART_SECS: f32 = 1.5;

/// Durée maximale de la salve de mascletà (1–19 mars à 14:00, §4 : 2 s au plus).
pub const MASCLETA_SECS: f32 = 2.0;

/// Durée de l'embrasement (cremà) de la falla à la victoire du 19 mars au soir (1,5 s au plus).
pub const FALLA_CREMA_SECS: f32 = 1.5;

/// Durée du tracé du cercle de π (14 mars, 1,5 s au plus).
pub const PI_CIRCLE_SECS: f32 = 1.5;

/// Durée du petit geste « toca madera / tocca ferro » à la victoire (1,5 s au plus).
pub const TOUCH_WOOD_SECS: f32 = 1.5;

/// Durée de l'éternuement du hérisson qui hiberne lorsqu'on le touche.
pub const SNEEZE_SECS: f32 = 1.2;

/// Cycle doux du saut de crêpe de la Chandeleur (en secondes).
const CREPE_CYCLE: f32 = 2.6;

/// Instants des 4 bouffées de la mascletà sur [`MASCLETA_SECS`] (écart `0,40 s` → 2,5 éclats/s ≤ 3/s).
const MASCLETA_T0: [f32; 4] = [0.05, 0.45, 0.85, 1.25];

/// Cycle des étoiles filantes des Perséides (4 météores espacés de `0,9 s` → 1,11/s ≤ 3/s).
const METEOR_CYCLE: f32 = 3.6;

/// Hauteur maximale de la bande de ciel au-dessus du cadre de la grille (`board_rect().y - 10 = 206`).
const TOP_SKY_MAX: f32 = 196.0;

// ---------------------------------------------------------------------------------------------------
// Couleurs nommées (jamais de rouge saturé qui clignote)
// ---------------------------------------------------------------------------------------------------

const RIM_LIGHT: Color = Color::new(1.0, 0.973, 0.925, 0.62);
const SHADOW_SOFT: Color = Color::new(0.04, 0.03, 0.08, 0.22);

// Or, bronze, papier
const GOLD_BRIGHT: Color = rgb(252, 226, 126);
const GOLD: Color = rgb(232, 182, 54);
const GOLD_DEEP: Color = rgb(166, 116, 28);
const BRONZE_INK: Color = rgb(78, 52, 22);
const PAPER_WHITE: Color = rgb(248, 245, 238);
const PAPER_EDGE: Color = rgb(146, 140, 132);
const PAPER_CREASE: Color = rgb(214, 208, 196);
const PAPER_ROSE: Color = rgb(228, 124, 136);
const PAPER_ROSE_DEEP: Color = rgb(192, 86, 102);

// Brigid (joncs tressés)
const RUSH_INK: Color = rgb(44, 56, 30);
const RUSH_DARK: Color = rgb(104, 126, 58);
const RUSH_MID: Color = rgb(156, 174, 82);
const RUSH_LIGHT: Color = rgb(212, 206, 118);
const TIE_OCHRE: Color = rgb(178, 92, 62);

// Chandeleur (poêle et crêpe)
const PAN_DARK: Color = rgb(48, 52, 64);
const PAN_MID: Color = rgb(76, 82, 98);
const PAN_RIM: Color = rgb(124, 130, 148);
const WOOD_HANDLE: Color = rgb(134, 88, 50);
const WOOD_LIGHT: Color = rgb(176, 124, 76);
const CREPE_GOLD: Color = rgb(242, 202, 108);
const CREPE_EDGE: Color = rgb(196, 136, 56);
const CREPE_SPOT: Color = rgb(164, 104, 44);
const STEAM_WHITE: Color = rgb(246, 248, 252);

// Carnaval (loups vénitiens)
const MASK_PLUM: Color = rgb(118, 56, 114);
const MASK_TEAL: Color = rgb(44, 124, 138);
const MASK_INK: Color = rgb(36, 28, 52);
const PLUME_LILAC: Color = rgb(196, 152, 222);
const PLUME_MINT: Color = rgb(126, 202, 188);

// Fallas (fumée, gemmes, flammes sans scintillement)
const SMOKE_LIGHT: Color = rgb(244, 246, 250);
const SMOKE_MID: Color = rgb(202, 210, 224);
const SMOKE_SHADOW: Color = rgb(142, 154, 174);
const FLAME_OUTER: Color = rgb(228, 128, 52);
const FLAME_MID: Color = rgb(246, 186, 68);
const FLAME_CORE: Color = rgb(255, 242, 184);
const FALLA_STONE: Color = rgb(224, 212, 192);
const FALLA_DRAPE: Color = rgb(178, 84, 72);
const GEM_LAPIS: Color = rgb(68, 126, 206);
const GEM_EMERALD: Color = rgb(62, 162, 108);
const GEM_AMETHYST: Color = rgb(148, 96, 198);
const GEM_TURQUOISE: Color = rgb(64, 184, 194);
const GEM_CORAL: Color = rgb(224, 116, 94);

// Pádraig (trèfles et harpe)
const SHAMROCK_INK: Color = rgb(22, 62, 36);
const SHAMROCK_DARK: Color = rgb(38, 118, 62);
const SHAMROCK_MID: Color = rgb(62, 158, 82);
const SHAMROCK_LIGHT: Color = rgb(116, 198, 106);
const HARP_WOOD: Color = rgb(146, 94, 46);
const HARP_STRING: Color = rgb(248, 238, 204);

// Jour de π (Atelier)
const PI_INK: Color = rgb(44, 52, 74);
const PI_ACCENT: Color = rgb(224, 106, 62);
const PI_RING: Color = rgb(98, 146, 208);

// Pâques & Hérissons (dans l'esprit du Pré)
const HEDGE_BODY: Color = rgb(154, 114, 86);
const HEDGE_SPINE: Color = rgb(104, 72, 50);
const HEDGE_BABY_BODY: Color = rgb(196, 160, 128);
const HEDGE_BABY_SPINE: Color = rgb(148, 112, 84);
const HEDGE_FACE: Color = rgb(238, 216, 186);
const HEDGE_INK: Color = rgb(42, 30, 24);
const HEDGE_CHEEK: Color = rgb(236, 146, 152);
const EGG_SKY: Color = rgb(156, 206, 236);
const EGG_BUTTER: Color = rgb(248, 222, 128);
const EGG_LILAC: Color = rgb(206, 178, 232);
const EGG_STRIPE: Color = rgb(252, 248, 238);
const GRASS_DARK: Color = rgb(64, 124, 62);
const GRASS_LIGHT: Color = rgb(112, 168, 86);

// Cachirulos (cerfs-volants)
const KITE_BLUE: Color = rgb(66, 142, 216);
const KITE_YELLOW: Color = rgb(248, 204, 72);
const KITE_CORAL: Color = rgb(224, 112, 86);
const KITE_MINT: Color = rgb(78, 182, 138);
const KITE_PLUM: Color = rgb(154, 96, 192);

// Chat noir & toca madera / tocca ferro
const CAT_BLACK: Color = rgb(30, 32, 46);
const CAT_EAR_IN: Color = rgb(124, 84, 96);
const IRON_DARK: Color = rgb(74, 82, 98);
const IRON_LIGHT: Color = rgb(162, 172, 190);

// Lune pleine, lucioles, étoiles filantes, éclipse
const MOON_CORE: Color = rgb(252, 248, 234);
const MOON_LIMB: Color = rgb(224, 228, 236);
const MOON_MARE: Color = rgb(186, 192, 208);
const MOON_HALO: Color = rgb(228, 236, 255);
const FIREFLY_CORE: Color = rgb(248, 252, 168);
const FIREFLY_HALO: Color = rgb(196, 232, 108);
const METEOR_CORE: Color = rgb(255, 252, 240);
const METEOR_ICE: Color = rgb(182, 224, 255);
const ECLIPSE_BLACK: Color = rgb(10, 13, 24);
const ECLIPSE_DIAMOND: Color = rgb(255, 244, 198);

// Hibernation (feuilles d'automne et crocus de printemps)
const LEAF_RUSSET: Color = rgb(186, 94, 52);
const LEAF_OCHRE: Color = rgb(214, 152, 58);
const LEAF_OLIVE: Color = rgb(134, 138, 66);
const CROCUS_PETAL: Color = rgb(174, 132, 224);

// Mocadorà (mouchoir de soie et fruits de massepain)
const SILK_CREAM: Color = rgb(250, 240, 214);
const SILK_GOLD: Color = rgb(236, 192, 98);
const SILK_BLUE: Color = rgb(58, 96, 162);
const MARZIPAN_ORANGE: Color = rgb(240, 152, 56);
const MARZIPAN_PEAR: Color = rgb(188, 202, 84);
const MARZIPAN_LEMON: Color = rgb(248, 220, 82);
const MARZIPAN_FIG: Color = rgb(138, 78, 126);
const MARZIPAN_BERRY: Color = rgb(212, 98, 92);

// Samhain (navet creusé)
const TURNIP_PURPLE: Color = rgb(134, 78, 132);
const TURNIP_CREAM: Color = rgb(236, 220, 186);
const TURNIP_SHADE: Color = rgb(194, 174, 138);
const TURNIP_INK: Color = rgb(54, 34, 58);

// Bougie d'anniversaire
const CANDLE_CREAM: Color = rgb(252, 246, 234);
const CANDLE_STRIPE_A: Color = rgb(228, 128, 108);
const CANDLE_STRIPE_B: Color = rgb(104, 168, 222);

// ---------------------------------------------------------------------------------------------------
// Outils (identiques à `fetes.rs`)
// ---------------------------------------------------------------------------------------------------

/// Hasard sans état : deux entiers hachés en `[0, 1)`. Calcul en `u32`, identique web et Android.
fn rnd(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x68E3_1DA4;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x >> 8) as f32 / 16_777_216.0
}

fn wrap(v: f32) -> f32 {
    v.rem_euclid(1.0)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn dot(p: Vec2, r: f32, col: Color) {
    if r > 0.15 && col.a > 0.005 {
        draw_poly(p.x, p.y, 8, r, 0.0, col);
    }
}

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

/// Hauteur et échelle de la bande de ciel strictement au-dessus du cadre de la grille.
fn top_sky_band(view: Rect) -> (f32, f32) {
    let top_h = (view.h * 0.16).min(TOP_SKY_MAX).max(40.0);
    let sc = (top_h / TOP_SKY_MAX).clamp(0.45, 1.0);
    (top_h, sc)
}

fn capsule_xf(xf: &Xf, a: Vec2, b: Vec2, r: f32, col: Color) {
    let pa = xf.p(a.x, a.y);
    let pb = xf.p(b.x, b.y);
    let rs = r * xf.s;
    draw_line(pa.x, pa.y, pb.x, pb.y, rs * 2.0, col);
    draw_circle(pa.x, pa.y, rs, col);
    draw_circle(pb.x, pb.y, rs, col);
}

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

/// Flamme douce et laminaire (aucun scintillement haute fréquence, aucun rouge saturé).
/// Ancrée par sa base `base`, de demi-largeur `w` et hauteur `h`, légèrement inclinée par `sway`.
fn draw_soft_flame(base: Vec2, w: f32, h: f32, sway: f32, fade: f32) {
    if w <= 0.2 || h <= 0.2 || fade <= 0.005 {
        return;
    }
    let tip = vec2(base.x + sway, base.y - h);
    let mid_l = vec2(base.x - w + sway * 0.25, base.y - h * 0.36);
    let mid_r = vec2(base.x + w + sway * 0.25, base.y - h * 0.36);
    let bot_l = vec2(base.x - w * 0.72, base.y);
    let bot_r = vec2(base.x + w * 0.72, base.y);

    // Enveloppe extérieure ambre.
    draw_circle(base.x, base.y - h * 0.18, w * 0.88, alpha(FLAME_OUTER, 0.92 * fade));
    fill_convex(&[bot_l, mid_l, tip, mid_r, bot_r], alpha(FLAME_OUTER, 0.92 * fade));

    // Couche intermédiaire or chaud.
    let tip2 = vec2(base.x + sway * 0.72, base.y - h * 0.76);
    let m2_l = vec2(base.x - w * 0.62 + sway * 0.18, base.y - h * 0.30);
    let m2_r = vec2(base.x + w * 0.62 + sway * 0.18, base.y - h * 0.30);
    draw_circle(base.x, base.y - h * 0.16, w * 0.56, alpha(FLAME_MID, 0.95 * fade));
    fill_convex(
        &[vec2(base.x - w * 0.45, base.y - h * 0.04), m2_l, tip2, m2_r, vec2(base.x + w * 0.45, base.y - h * 0.04)],
        alpha(FLAME_MID, 0.95 * fade),
    );

    // Cœur crème lumineux.
    let tip3 = vec2(base.x + sway * 0.38, base.y - h * 0.48);
    draw_circle(base.x, base.y - h * 0.14, w * 0.30, alpha(FLAME_CORE, 0.95 * fade));
    draw_triangle(
        vec2(base.x - w * 0.28, base.y - h * 0.14),
        vec2(base.x + w * 0.28, base.y - h * 0.14),
        tip3,
        alpha(FLAME_CORE, 0.95 * fade),
    );
}

/// Gemme hexagonale facettée dans le style d'Atelier (`univers.rs`), de rayon `r` centrée en `c`.
fn draw_faceted_gem(c: Vec2, r: f32, base: Color, ink: Color, fade: f32) {
    if r <= 0.5 || fade <= 0.005 {
        return;
    }
    let pts: [Vec2; 6] = std::array::from_fn(|i| {
        let a = (-90.0 + 60.0 * i as f32).to_radians();
        c + vec2(a.cos(), a.sin()) * r
    });
    let ol = (r * 0.14).clamp(1.2, 2.8);
    draw_poly(c.x, c.y, 6, r + ol, 30.0, alpha(ink, fade));
    let faces = [
        mix(base, WHITE, 0.22),
        base,
        shade(base, 0.72),
        shade(base, 0.84),
        mix(base, WHITE, 0.08),
        mix(base, WHITE, 0.42),
    ];
    for i in 0..6 {
        draw_triangle(c, pts[i], pts[(i + 1) % 6], alpha(faces[i], fade));
    }
    // Petit losange de reflet.
    let g = c + vec2(-0.26, -0.44) * r;
    let (gh, gw) = (r * 0.18, r * 0.11);
    let gc = alpha(WHITE, 0.85 * fade);
    draw_triangle(g + vec2(0.0, -gh), g + vec2(gw, 0.0), g + vec2(0.0, gh), gc);
    draw_triangle(g + vec2(0.0, -gh), g + vec2(0.0, gh), g + vec2(-gw, 0.0), gc);
}

// ---------------------------------------------------------------------------------------------------
// 1. Croix de Brigid (1er février)
// ---------------------------------------------------------------------------------------------------

/// Croix de Sainte Brigide (*Cros Bhríde*) en joncs tressés, centrée en `c` dans un carré de côté `s`.
///
/// Quatre bras rayonnant en moulinet depuis un carré central tressé, noués de liens ocre-lin.
/// Légère oscillation douce si `!calm`, immobile si `calm`.
pub fn draw_brigid_cross(c: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let rot = if calm { 0.0 } else { 0.045 * (t * 0.9).sin() };
    let xf = Xf::new(c, rot, s);
    let sh = xf.shifted(vec2(0.025, 0.045) * s);

    // Discret halo clair derrière le tressage pour la lisibilité sur ciels sombres.
    draw_circle(c.x, c.y, s * 0.44, alpha(RIM_LIGHT, 0.16));

    // Quatre bras en symétrie d'ordre 4 : chaque bras naît tangentiellement d'un bord du carré central.
    let draw_arms = |tr: &Xf, e: f32, body_c: Color, stripe_c: Color, tip_c: Color, details: bool| {
        for k in 0..4 {
            let a = tr.rot + k as f32 * FRAC_PI_2;
            let arm = Xf::new(tr.o, a, tr.s);
            // Bras principal (joncs groupés) partant de x = -0.14 à x = +0.44, décalé sur y = -0.075.
            rrect_xf(&arm, 0.145, -0.075, 0.57 + 2.0 * e, 0.135 + 2.0 * e, 0.022 + e, body_c);
            if details {
                // Brins de joncs parallèles (3 bandes nuancées).
                rrect_xf(&arm, 0.15, -0.105, 0.55, 0.036, 0.01, RUSH_LIGHT);
                rrect_xf(&arm, 0.15, -0.042, 0.55, 0.034, 0.01, RUSH_DARK);
                // Fines stries entre joncs.
                let th = (0.010 * tr.s).max(0.9);
                for dy in [-0.088f32, -0.058] {
                    let p0 = arm.p(-0.12, dy);
                    let p1 = arm.p(0.41, dy);
                    draw_line(p0.x, p0.y, p1.x, p1.y, th, alpha(RUSH_INK, 0.55));
                }
                // Petits brins coupés en éventail à l'extrémité.
                for j in -1i32..=1 {
                    let y0 = -0.075 + j as f32 * 0.034;
                    let p0 = arm.p(0.41, y0);
                    let p1 = arm.p(0.465, y0 + j as f32 * 0.018);
                    draw_line(p0.x, p0.y, p1.x, p1.y, (0.018 * tr.s).max(1.2), tip_c);
                }
                // Lien noué près du bout du bras.
                rrect_xf(&arm, 0.355, -0.075, 0.048, 0.162, 0.018, RUSH_INK);
                rrect_xf(&arm, 0.355, -0.075, 0.032, 0.146, 0.012, stripe_c);
            }
        }
    };

    draw_arms(&sh, 0.016, SHADOW_SOFT, SHADOW_SOFT, SHADOW_SOFT, false);
    draw_arms(&xf, 0.020, RUSH_INK, RUSH_INK, RUSH_INK, false);
    draw_arms(&xf, 0.0, RUSH_MID, TIE_OCHRE, RUSH_LIGHT, true);

    // Carré central tressé (dessus/dessous en chevauchement).
    rrect_xf(&xf, 0.0, 0.0, 0.29, 0.29, 0.025, RUSH_INK);
    rrect_xf(&xf, 0.0, 0.0, 0.255, 0.255, 0.018, RUSH_DARK);
    // Quatre bandes tressées autour du losange central.
    for k in 0..4 {
        let arm = Xf::new(xf.o, xf.rot + k as f32 * FRAC_PI_2, xf.s);
        let col = if k % 2 == 0 { RUSH_LIGHT } else { RUSH_MID };
        rrect_xf(&arm, 0.04, -0.075, 0.19, 0.088, 0.012, col);
        let a0 = arm.p(-0.05, -0.03);
        let a1 = arm.p(0.13, -0.03);
        draw_line(a0.x, a0.y, a1.x, a1.y, (0.012 * s).max(1.0), alpha(RUSH_INK, 0.65));
    }
    // Petit cœur central carré.
    rrect_xf(&xf, 0.0, 0.0, 0.072, 0.072, 0.01, RUSH_INK);
    rrect_xf(&xf, 0.0, 0.0, 0.046, 0.046, 0.006, GOLD_BRIGHT);
}

// ---------------------------------------------------------------------------------------------------
// 2. Crêpe qui saute (Chandeleur, 2 février)
// ---------------------------------------------------------------------------------------------------

/// Poêle en fonte qui fait sauter une crêpe dorée en arc de cercle (Chandeleur, 2 février),
/// centrée en `c` dans un carré de côté `s`.
///
/// En Animations réduites (`calm == true`), la crêpe est figée en plein vol au-dessus de la poêle.
pub fn draw_crepe(c: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let ph = if calm { 0.44 } else { wrap(t / CREPE_CYCLE) };

    // Mouvement de la poêle : petit élan vers le bas puis coup de poignet vers le haut.
    let (pan_dy, pan_rot) = if ph < 0.16 {
        let k = (ph / 0.16 * PI).sin();
        (0.045 * k, 0.12 * k)
    } else if ph < 0.30 {
        let k = ((ph - 0.16) / 0.14 * PI).sin();
        (-0.035 * k, -0.14 * k)
    } else if ph > 0.82 {
        // Petite réception élastique quand la crêpe retombe.
        let k = ((ph - 0.82) / 0.18 * PI).sin();
        (0.03 * k, 0.06 * k)
    } else {
        (0.0, 0.0)
    };

    let pan_c = c + vec2(-0.08 * s, (0.23 + pan_dy) * s);
    let pan_xf = Xf::new(pan_c, pan_rot, s);

    // Ombre au sol sous la poêle.
    draw_ellipse(c.x - 0.06 * s, c.y + 0.34 * s, 0.32 * s, 0.055 * s, 0.0, SHADOW_SOFT);

    // Manche en bois à droite + poêle en fonte.
    let draw_pan = |e: f32, metal: Color, rim: Color, wood: Color| {
        capsule_xf(&pan_xf, vec2(0.22, -0.01), vec2(0.50, -0.07), 0.032 + e, wood);
        let p = pan_xf.p(0.0, 0.0);
        // Fond de la poêle.
        draw_ellipse(p.x, p.y + 0.04 * s, (0.27 + e) * s, (0.085 + e) * s, pan_rot.to_degrees(), metal);
        // Rebord supérieur.
        draw_ellipse(p.x, p.y, (0.29 + e) * s, (0.088 + e) * s, pan_rot.to_degrees(), rim);
    };
    draw_pan(0.018, HEDGE_INK, HEDGE_INK, HEDGE_INK);
    draw_pan(0.0, PAN_DARK, PAN_MID, WOOD_HANDLE);
    // Intérieur de la poêle et reflet métallique.
    let p_in = pan_xf.p(0.0, -0.005);
    draw_ellipse(p_in.x, p_in.y, 0.255 * s, 0.066 * s, pan_rot.to_degrees(), PAN_DARK);
    draw_ellipse_lines(p_in.x, p_in.y, 0.285 * s, 0.084 * s, pan_rot.to_degrees(), (0.014 * s).max(1.0), PAN_RIM);
    // Rivet et reflet du manche.
    circle_xf(&pan_xf, 0.26, -0.02, 0.014, PAN_RIM);
    let h0 = pan_xf.p(0.28, -0.032);
    let h1 = pan_xf.p(0.47, -0.074);
    draw_line(h0.x, h0.y, h1.x, h1.y, (0.014 * s).max(1.0), alpha(WOOD_LIGHT, 0.75));

    // Trois volutes de vapeur douce au-dessus de la poêle.
    for i in 0..3u32 {
        let base_x = pan_c.x + (i as f32 - 1.0) * 0.11 * s;
        let drift = if calm { 0.35 + 0.22 * i as f32 } else { wrap(t * 0.45 + i as f32 * 0.33) };
        let sy = pan_c.y - (0.08 + 0.20 * drift) * s;
        let sx = base_x + 0.022 * s * (drift * TAU + i as f32).sin();
        let a = (drift * PI).sin().max(0.0) * 0.42;
        draw_circle(sx, sy, (0.024 + 0.016 * drift) * s, alpha(STEAM_WHITE, a));
    }

    // Trajectoire parabolique et retournement de la crêpe entre ph = 0.16 et ph = 0.84.
    let (crepe_p, crepe_rot, flat_y, in_air) = if (0.16..=0.84).contains(&ph) {
        let u = (ph - 0.16) / 0.68;
        let arc = 4.0 * u * (1.0 - u); // 0 → 1 → 0
        let pos = vec2(pan_c.x + 0.03 * s * (u * PI).sin(), pan_c.y - 0.02 * s - 0.48 * s * arc);
        let flip = (u * PI).cos().abs().clamp(0.18, 1.0);
        let rot = -0.22 * (u * TAU).sin();
        (pos, rot, 0.068 * flip + 0.016, true)
    } else {
        (pan_c + vec2(0.0, -0.015 * s), pan_rot, 0.062, false)
    };

    // Crêpe dorée : contour, tranche caramélisée, face dorée et petites taches de cuisson.
    let rx = 0.225 * s;
    let ry = flat_y * s;
    let deg = crepe_rot.to_degrees();
    let ol = (0.016 * s).max(1.2);
    draw_ellipse(crepe_p.x, crepe_p.y + 0.008 * s, rx + ol, ry + ol, deg, BRONZE_INK);
    draw_ellipse(crepe_p.x, crepe_p.y + 0.008 * s, rx, ry, deg, CREPE_EDGE);
    draw_ellipse(crepe_p.x, crepe_p.y, rx * 0.96, ry * 0.88, deg, CREPE_GOLD);

    // Petites taches de cuisson dentelées (visibles quand la face n'est pas vue par la tranche).
    if flat_y > 0.035 {
        let cxf = Xf::new(crepe_p, crepe_rot, s);
        let spots = [(-0.09f32, -0.012f32, 0.028f32), (0.04, 0.012, 0.032), (0.11, -0.010, 0.022), (-0.01, -0.018, 0.020)];
        for (sx, sy, sr) in spots {
            let p = cxf.p(sx, sy * (flat_y / 0.075));
            draw_ellipse(p.x, p.y, sr * s, sr * s * (flat_y / 0.085).clamp(0.25, 0.7), deg, alpha(CREPE_SPOT, 0.65));
        }
    }

    // Clin d'œil à la pièce d'or de la Chandeleur : un petit éclat discret près de la crêpe en vol.
    if in_air {
        let coin = crepe_p + vec2(0.24 * s, -0.08 * s);
        draw_circle(coin.x, coin.y, 0.034 * s, BRONZE_INK);
        draw_circle(coin.x, coin.y, 0.026 * s, GOLD);
        draw_circle(coin.x - 0.007 * s, coin.y - 0.007 * s, 0.010 * s, GOLD_BRIGHT);
    }
}

// ---------------------------------------------------------------------------------------------------
// 3. Loups vénitiens (Carnaval, Mardi gras = Pâques − 47)
// ---------------------------------------------------------------------------------------------------

/// Un loup vénitien (*colombina*) orné d'or et de plumes, centré en `c`, de largeur `s`, tourné de
/// `rot` radians. Réutilisable seul dans l'Almanach ou en paire dans [`draw_carnival_masks`].
pub fn draw_venetian_mask(c: Vec2, s: f32, rot: f32, accent: Color, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let sway = if calm { 0.0 } else { 0.05 * (t * 1.1).sin() };
    let xf = Xf::new(c, rot + sway, s);
    let sh = xf.shifted(vec2(0.018, 0.032) * s);

    // Trois plumes en éventail à la tempe droite.
    let plume_cols = [PLUME_LILAC, PLUME_MINT, GOLD_BRIGHT];
    for (i, &pcol) in plume_cols.iter().enumerate() {
        let fi = i as f32;
        let a = -0.95 - 0.28 * fi + if calm { 0.0 } else { 0.04 * (t * 1.4 + fi).sin() };
        let base = xf.p(0.32, -0.08);
        let dir = vec2((a + xf.rot).cos(), (a + xf.rot).sin());
        let nrm = vec2(-dir.y, dir.x);
        let len = (0.34 - 0.04 * fi) * s;
        let tip = base + dir * len;
        let mid = base + dir * (len * 0.56);
        let w = (0.048 - 0.006 * fi) * s;
        fill_convex(&[base, mid + nrm * w, tip, mid - nrm * w], MASK_INK);
        fill_convex(&[base, mid + nrm * (w * 0.78), tip, mid - nrm * (w * 0.78)], pcol);
        draw_line(base.x, base.y, tip.x, tip.y, (0.010 * s).max(1.0), alpha(GOLD_BRIGHT, 0.75));
    }

    // Petit bâton doré de maintien (à gauche).
    let st0 = xf.p(-0.34, 0.06);
    let st1 = xf.p(-0.46, 0.42);
    draw_line(st0.x, st0.y, st1.x, st1.y, (0.030 * s).max(1.8), MASK_INK);
    draw_line(st0.x, st0.y, st1.x, st1.y, (0.016 * s).max(1.1), GOLD);

    // Silhouette en aile de papillon du loup (deux lobes convexes + pont nasal).
    let mask_pass = |tr: &Xf, e: f32, col: Color| {
        for sx in [-1.0f32, 1.0] {
            let wing = [
                tr.p(0.0, -0.10 - e),
                tr.p(sx * (0.18 + e * 0.4), -0.17 - e),
                tr.p(sx * (0.43 + e), -0.14 - e),
                tr.p(sx * (0.39 + e), 0.06 + e * 0.6),
                tr.p(sx * (0.19 + e * 0.4), 0.14 + e),
                tr.p(0.0, 0.07 + e),
            ];
            fill_convex(&wing, col);
        }
        // Pointe centrale du nez.
        tri_xf(tr, (-0.07, 0.04), (0.07, 0.04), (0.0, 0.15 + e), col);
    };

    mask_pass(&sh, 0.016, SHADOW_SOFT);
    mask_pass(&xf, 0.028, alpha(RIM_LIGHT, 0.75));
    mask_pass(&xf, 0.018, MASK_INK);
    mask_pass(&xf, 0.008, GOLD);
    mask_pass(&xf, 0.0, accent);

    // Ornements dorés sur le front et les tempes.
    let brow = [xf.p(0.0, -0.14), xf.p(0.045, -0.06), xf.p(0.0, 0.02), xf.p(-0.045, -0.06)];
    fill_convex(&brow, GOLD_BRIGHT);
    circle_xf(&xf, 0.0, -0.06, 0.018, WHITE);

    // Deux ouvertures d'yeux en amande, cerclées d'or.
    for sx in [-1.0f32, 1.0] {
        let ec = xf.p(sx * 0.185, -0.02);
        let deg = (xf.rot - sx * 0.14).to_degrees();
        draw_ellipse(ec.x, ec.y, 0.105 * s, 0.056 * s, deg, GOLD_BRIGHT);
        draw_ellipse(ec.x, ec.y, 0.088 * s, 0.043 * s, deg, MASK_INK);
        // Petit éclat vénitien sous le coin externe.
        circle_xf(&xf, sx * 0.31, -0.05, 0.018, GOLD_BRIGHT);
    }
}

/// Deux loups vénitiens et quelques serpentins pastel qui flottent dans la bande supérieure de `view`
/// (strictement au-dessus du cadre de la grille).
pub fn draw_carnival_masks(view: Rect, t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;
    let time = if calm { 0.0 } else { t };

    // Quelques serpentins doux dans le haut du ciel (jamais sur la grille).
    let ribbon_cols = [GOLD, PLUME_LILAC, PLUME_MINT, PAPER_ROSE];
    for k in 0..8u32 {
        let fx = 0.06 + 0.88 * rnd(k, 1);
        let fy = 0.14 + 0.62 * rnd(k, 2);
        let p = vec2(
            left + span_w * fx + 6.0 * sc * (time * 0.8 + k as f32).sin(),
            view.y + top_h * fy + 4.0 * sc * (time * 0.6 + k as f32 * 1.3).cos(),
        );
        let a = rnd(k, 3) * PI + time * 0.5;
        let d = vec2(a.cos(), a.sin()) * (8.0 * sc);
        draw_line(p.x - d.x, p.y - d.y, p.x + d.x, p.y + d.y, (3.2 * sc).max(1.5), alpha(ribbon_cols[k as usize % 4], 0.72));
    }

    let bob_l = 5.0 * sc * (time * 1.1).sin();
    let bob_r = 5.0 * sc * (time * 1.1 + 2.2).sin();
    let mask_s = 104.0 * sc;
    let cy = view.y + top_h * 0.50;

    draw_venetian_mask(vec2(left + span_w * 0.18, cy + bob_l), mask_s, -0.14, MASK_PLUM, t, calm);
    draw_venetian_mask(vec2(left + span_w * 0.82, cy + bob_r), mask_s, 0.14, MASK_TEAL, t + 1.5, calm);
}

// ---------------------------------------------------------------------------------------------------
// 4. Cœur de papier entre deux pièces (14 février, « Le cœur qui ne touche pas »)
// ---------------------------------------------------------------------------------------------------

/// Renvoie les deux points les plus proches parmi `pts` (utile pour choisir les deux pièces qui
/// s'envoient le cœur de papier le 14 février). Renvoie `None` si `pts.len() < 2`.
pub fn closest_pair(pts: &[Vec2]) -> Option<(Vec2, Vec2)> {
    if pts.len() < 2 {
        return None;
    }
    let mut best = (pts[0], pts[1]);
    let mut best_d2 = pts[0].distance_squared(pts[1]);
    for i in 0..pts.len() {
        for j in (i + 1)..pts.len() {
            let d2 = pts[i].distance_squared(pts[j]);
            if d2 < best_d2 {
                best_d2 = d2;
                best = (pts[i], pts[j]);
            }
        }
    }
    Some(best)
}

/// Un cœur de papier plié envoyé de la pièce `a` vers la pièce `b` sans toucher ni l'une ni l'autre
/// (14 février, écran de fin ; durée [`HEART_SECS`] = 1,5 s).
///
/// `s` est la taille d'une case (échelle du cœur). En Animations réduites (`calm == true`), le cœur
/// reste sagement suspendu à mi-chemin entre `a` et `b` avec un discret arc en pointillés.
pub fn draw_paper_heart(a: Vec2, b: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    if !calm && !(0.0..HEART_SECS).contains(&t) {
        return;
    }
    let span = b - a;
    let dist = span.length();
    if dist < 1.0 {
        return;
    }
    let dir = span / dist;
    // Normale orientée vers le haut de l'écran pour un arc gracieux.
    let mut up = vec2(-dir.y, dir.x);
    if up.y > 0.0 {
        up = -up;
    }

    // Marges autour de `a` et `b` : le cœur ne touche jamais aucune des deux pièces.
    let margin = (s * 0.42).min(dist * 0.34);
    let p_start = a + dir * margin;
    let p_end = b - dir * margin;
    let lift = (dist * 0.24).clamp(s * 0.28, s * 0.95);
    let arc_pt = |u: f32| p_start.lerp(p_end, u) + up * (lift * (u * PI).sin());

    let (u, fade, rot, pop) = if calm {
        (0.5, 1.0, 0.0, 1.0)
    } else {
        let k = t / HEART_SECS;
        let travel = ease_in_out((k / 0.78).min(1.0));
        let pop = ease_out_back((k / 0.16).min(1.0));
        let fade = ((1.0 - k) / 0.22).clamp(0.0, 1.0);
        let flutter = 0.16 * (k * TAU * 2.0).sin() * (1.0 - travel * 0.5);
        (travel, fade, flutter, pop)
    };

    // Discret sillage en pointillés entre les deux pièces (ne touche pas `a` ni `b`).
    let dots = 7usize;
    for i in 0..=dots {
        let f = i as f32 / dots as f32;
        if calm || f <= u {
            let p = arc_pt(f);
            let da = if calm { 0.55 } else { (1.0 - (u - f) * 1.4).clamp(0.18, 0.72) };
            dot(p, (s * 0.032).max(1.8), alpha(PAPER_ROSE, da * fade));
        }
    }

    // Cœur de papier plié en deux (pli central et bord blanc découpé).
    let pos = arc_pt(u);
    let hs = s * 0.34 * pop;
    let xf = Xf::new(pos, rot, hs);
    let sh = xf.shifted(vec2(0.08, 0.14) * hs);

    let draw_origami_heart = |tr: &Xf, e: f32, left_c: Color, right_c: Color| {
        // Deux moitiés symétriques (pli de papier au centre).
        let left_half = [
            tr.p(0.0, -0.30 - e * 0.5),
            tr.p(-0.46 - e, -0.78 - e),
            tr.p(-0.96 - e, -0.26 - e * 0.3),
            tr.p(-0.78 - e, 0.28 + e * 0.4),
            tr.p(0.0, 1.04 + e),
        ];
        let right_half = [
            tr.p(0.0, -0.30 - e * 0.5),
            tr.p(0.0, 1.04 + e),
            tr.p(0.78 + e, 0.28 + e * 0.4),
            tr.p(0.96 + e, -0.26 - e * 0.3),
            tr.p(0.46 + e, -0.78 - e),
        ];
        fill_convex(&left_half, left_c);
        fill_convex(&right_half, right_c);
    };

    draw_origami_heart(&sh, 0.08, alpha(SHADOW_SOFT, fade), alpha(SHADOW_SOFT, fade));
    draw_origami_heart(&xf, 0.14, alpha(PAPER_EDGE, fade), alpha(PAPER_EDGE, fade));
    draw_origami_heart(&xf, 0.07, alpha(PAPER_WHITE, fade), alpha(PAPER_WHITE, fade));
    draw_origami_heart(&xf, 0.0, alpha(PAPER_ROSE, fade), alpha(PAPER_ROSE_DEEP, fade));

    // Pli vertical du papier au centre (ombre de pli + arête claire).
    let top_c = xf.p(0.0, -0.28);
    let bot_c = xf.p(0.0, 0.98);
    draw_line(top_c.x + 1.0, top_c.y, bot_c.x + 1.0, bot_c.y, (0.06 * hs).max(1.0), alpha(PAPER_CREASE, 0.55 * fade));
    draw_line(top_c.x, top_c.y, bot_c.x, bot_c.y, (0.05 * hs).max(1.0), alpha(PAPER_WHITE, 0.65 * fade));
}

// ---------------------------------------------------------------------------------------------------
// 5. Fumée de mascletà (Fallas, 1–19 mars, 14:00–14:15, 2 s au plus)
// ---------------------------------------------------------------------------------------------------

/// Salve de mascletà valencienne (1–19 mars à 14:00) dans la bande supérieure de `view`, strictement
/// hors de la grille (`MASCLETA_SECS` = 2,0 s au plus).
///
/// Quatre bouffées de fumée blanche espacées de `0,40 s` (2,5 éclats/s ≤ 3/s WCAG 2.3.1), avec
/// anneaux d'onde sonore concentriques comme équivalent visuel du fracas (§2.7) et aucun rouge saturé.
pub fn draw_mascleta(view: Rect, t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    if !calm && !(0.0..MASCLETA_SECS).contains(&t) {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;
    let fade_all = if calm {
        1.0
    } else {
        (t / 0.12).min(1.0) * ((MASCLETA_SECS - t) / 0.30).clamp(0.0, 1.0)
    };

    // Cordelette de la traca tendue en léger arc dans le haut du ciel.
    let segs = 12usize;
    let wire_pt = |u: f32| {
        vec2(
            left + span_w * (0.06 + 0.88 * u),
            view.y + top_h * (0.34 + 0.14 * (u * PI).sin()),
        )
    };
    for i in 0..segs {
        let a = wire_pt(i as f32 / segs as f32);
        let b = wire_pt((i + 1) as f32 / segs as f32);
        draw_line(a.x, a.y, b.x, b.y, (2.0 * sc).max(1.2), alpha(BRONZE_INK, 0.55 * fade_all));
    }

    // Petits pétards en papier vert/ocre suspendus à la corde tant que la bouffée n'a pas éclaté.
    let spots_u = [0.20f32, 0.42, 0.64, 0.82];
    for (idx, (&u, &t0)) in spots_u.iter().zip(MASCLETA_T0.iter()).enumerate() {
        let anchor = wire_pt(u);
        let age = if calm { 0.42 } else { t - t0 };
        if age < 0.0 {
            let p_bot = anchor + vec2(0.0, 14.0 * sc);
            draw_line(anchor.x, anchor.y, p_bot.x, p_bot.y, (5.5 * sc).max(3.0), alpha(SHAMROCK_MID, fade_all));
            draw_line(anchor.x, anchor.y, p_bot.x, p_bot.y, (2.2 * sc).max(1.2), alpha(GOLD_BRIGHT, fade_all));
            continue;
        }
        let life = 0.95;
        let k = (age / life).clamp(0.0, 1.0);
        if !calm && age >= life {
            continue;
        }
        let env = (k / 0.12).min(1.0) * (1.0 - k).powf(0.85) * fade_all;

        // Anneaux d'onde sonore (équivalent visuel du coup de canon rythmique, sans flash agressif).
        for ring in 0..2 {
            let rk = ((k - ring as f32 * 0.10) / 0.65).clamp(0.0, 1.0);
            if rk > 0.0 && rk < 1.0 {
                let rad = (10.0 + 36.0 * ease_out(rk)) * sc;
                let ra = (1.0 - rk) * 0.55 * fade_all;
                draw_circle_lines(anchor.x, anchor.y, rad, (2.2 * sc).max(1.2), alpha(GOLD_BRIGHT, ra));
            }
        }

        // Lueur champagne très douce au tout début de la bouffée (jamais de rouge saturé).
        if k < 0.25 {
            let g = 1.0 - k / 0.25;
            draw_circle(anchor.x, anchor.y, (18.0 + 12.0 * k) * sc, alpha(FLAME_CORE, 0.48 * g * fade_all));
        }

        // Panache de fumée blanche à 5 lobes qui monte doucement en restant dans la bande de ciel.
        for lobe in 0..5u32 {
            let seed = idx as u32 * 19 + lobe;
            let ang = lobe as f32 * TAU / 5.0 + rnd(seed, 1) * 0.6;
            let spread = (8.0 + 20.0 * ease_out(k)) * sc;
            let rise = (6.0 + 18.0 * k) * sc;
            let p = vec2(
                anchor.x + ang.cos() * spread,
                (anchor.y + ang.sin() * spread * 0.65 - rise).clamp(view.y + 16.0 * sc, view.y + top_h - 32.0 * sc),
            );
            let r = (12.0 + 11.0 * rnd(seed, 2)) * (0.65 + 0.55 * ease_out(k)) * sc;
            draw_circle(p.x + 1.5 * sc, p.y + 2.5 * sc, r, alpha(SMOKE_SHADOW, 0.26 * env));
            draw_circle(p.x, p.y, r, alpha(SMOKE_MID, 0.55 * env));
            draw_circle(p.x - r * 0.18, p.y - r * 0.18, r * 0.72, alpha(SMOKE_LIGHT, 0.78 * env));
        }

        // Quelques confettis de papier doré et ocre retombant dans la bande haute.
        for c_idx in 0..4u32 {
            let seed = idx as u32 * 29 + c_idx;
            let dx = (rnd(seed, 3) - 0.5) * 54.0 * sc * ease_out(k);
            let dy = (rnd(seed, 4) - 0.4) * 32.0 * sc * k + 14.0 * sc * k * k;
            let cp = vec2(anchor.x + dx, (anchor.y + dy).clamp(view.y + 8.0 * sc, view.y + top_h - 8.0 * sc));
            let col = if c_idx % 2 == 0 { GOLD } else { TIE_OCHRE };
            dot(cp, 2.6 * sc * (1.0 - 0.4 * k), alpha(col, 0.8 * env));
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 6. Falla de gemmes qui grandit + cremà sans scintillement (Fallas, 1–19 mars)
// ---------------------------------------------------------------------------------------------------

/// Une falla construite en gemmes facettées d'Atelier, posée sur `base` (milieu de la base) avec
/// une hauteur totale de `s`.
///
/// - `growth` (`0.0..=1.0`, fourni par `calendrier::fallas_progression`) fait pousser le monument
///   du 1er au 15 mars (plantà achevée à `1.0`).
/// - `burn`: `None` hors cremà ; `Some(age)` (`0.0..=FALLA_CREMA_SECS`) pendant la cremà du 19 mars
///   au soir, avec des flammes ambre/or **sans scintillement** (ondulation lente et laminaire).
pub fn draw_falla(base: Vec2, s: f32, growth: f32, burn: Option<f32>, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let g = growth.clamp(0.0, 1.0);
    let burn_k = burn.map(|age| if calm { 0.38 } else { (age / FALLA_CREMA_SECS).clamp(0.0, 1.0) });

    // Affaissement progressif du monument pendant la cremà.
    let collapse = burn_k.map_or(1.0, |k| (1.0 - ((k - 0.25) / 0.65).clamp(0.0, 1.0) * 0.78).max(0.22));
    let gem_fade = burn_k.map_or(1.0, |k| (1.0 - ((k - 0.45) / 0.45).clamp(0.0, 1.0)).max(0.0));
    let time = if calm { 0.0 } else { t };

    // Ombre portée au pied du socle.
    draw_ellipse(base.x, base.y + 0.02 * s, 0.34 * s, 0.055 * s, 0.0, SHADOW_SOFT);

    // 1. Socle en pierre sculptée et draperie valencienne (toujours présent dès `growth > 0`).
    let ped_h = 0.14 * s;
    let ped_w = 0.56 * s;
    rrect(base.x - ped_w * 0.5 - 2.0, base.y - ped_h - 2.0, ped_w + 4.0, ped_h + 4.0, 0.03 * s, BRONZE_INK);
    rrect(base.x - ped_w * 0.5, base.y - ped_h, ped_w, ped_h, 0.025 * s, FALLA_STONE);
    rrect(base.x - ped_w * 0.44, base.y - ped_h * 0.72, ped_w * 0.88, ped_h * 0.42, 0.015 * s, FALLA_DRAPE);
    draw_line(
        base.x - ped_w * 0.46,
        base.y - ped_h + 2.0,
        base.x + ped_w * 0.46,
        base.y - ped_h + 2.0,
        (0.018 * s).max(1.2),
        GOLD_BRIGHT,
    );

    // 2. Étages de gemmes qui poussent avec `growth` (et s'affaissent doucement durant la cremà).
    let stage = |start: f32, span: f32| ease_out(((g - start) / span).clamp(0.0, 1.0));
    let top_ped = base.y - ped_h;
    let y_of = |dy: f32| top_ped - dy * s * collapse;

    if gem_fade > 0.01 {
        // Étage 1 : base de 3 gemmes (lapis, émeraude, améthyste).
        let s1 = stage(0.0, 0.30);
        if s1 > 0.01 {
            let r = 0.105 * s * s1;
            draw_faceted_gem(vec2(base.x - 0.16 * s, y_of(0.11 * s1)), r * 0.86, GEM_LAPIS, INK, gem_fade);
            draw_faceted_gem(vec2(base.x + 0.16 * s, y_of(0.11 * s1)), r * 0.86, GEM_AMETHYST, INK, gem_fade);
            draw_faceted_gem(vec2(base.x, y_of(0.13 * s1)), r * 1.05, GEM_EMERALD, INK, gem_fade);
        }

        // Étage 2 : arche centrale de deux gemmes (turquoise et corail doux).
        let s2 = stage(0.28, 0.34);
        if s2 > 0.01 {
            let r = 0.095 * s * s2;
            draw_faceted_gem(vec2(base.x - 0.095 * s, y_of(0.32 * s2)), r, GEM_TURQUOISE, INK, gem_fade);
            draw_faceted_gem(vec2(base.x + 0.095 * s, y_of(0.32 * s2)), r, GEM_CORAL, INK, gem_fade);
        }

        // Étage 3 : couronnement (remate) — grande gemme d'or et deux fanions de fête.
        let s3 = stage(0.62, 0.38);
        if s3 > 0.01 {
            let crown_c = vec2(base.x, y_of(0.54 * s3));
            let r = 0.135 * s * s3;
            // Deux petits fanions qui ondulent doucement.
            for sx in [-1.0f32, 1.0] {
                let mast0 = vec2(base.x + sx * 0.14 * s, y_of(0.36 * s3));
                let mast1 = vec2(base.x + sx * 0.17 * s, y_of(0.56 * s3));
                draw_line(mast0.x, mast0.y, mast1.x, mast1.y, (0.015 * s).max(1.2), alpha(GOLD_DEEP, gem_fade));
                let wave = 0.025 * s * (time * 1.6 + sx).sin();
                draw_triangle(
                    mast1,
                    mast1 + vec2(0.0, 0.065 * s),
                    mast1 + vec2(sx * 0.11 * s, 0.032 * s + wave),
                    alpha(if sx < 0.0 { GOLD } else { FALLA_DRAPE }, gem_fade),
                );
            }
            draw_faceted_gem(crown_c, r, GOLD, BRONZE_INK, gem_fade);
            sparkle4(crown_c + vec2(0.0, -r * 1.15), 0.055 * s * s3, time * 0.5, alpha(GOLD_BRIGHT, 0.85 * gem_fade));
        }
    }

    // 3. Cremà : flammes douces, amples et laminaires (strictement sans scintillement).
    if let Some(k) = burn_k {
        let flame_env = (k / 0.18).min(1.0) * ((1.0 - k) / 0.24).clamp(0.0, 1.0);
        // Lueur chaude douce derrière les flammes.
        draw_circle(
            base.x,
            top_ped - 0.26 * s,
            0.38 * s * (0.7 + 0.3 * flame_env),
            alpha(FLAME_MID, 0.22 * flame_env),
        );
        // Cinq langues de feu à ondulation très lente (< 0,3 Hz).
        let tongues = [
            (-0.19f32, 0.095f32, 0.28f32, 0.0f32),
            (-0.09, 0.115, 0.44, 1.1),
            (0.0, 0.135, 0.58, 2.2),
            (0.09, 0.115, 0.42, 3.3),
            (0.19, 0.095, 0.26, 4.4),
        ];
        for (ox, w, h, ph) in tongues {
            let sway = 0.032 * s * (time * 1.6 + ph).sin();
            let fb = vec2(base.x + ox * s, top_ped + 0.02 * s);
            draw_soft_flame(fb, w * s * (0.75 + 0.25 * flame_env), h * s * (0.55 + 0.45 * flame_env), sway, flame_env);
        }
        // Braises calmes qui montent doucement.
        for i in 0..7u32 {
            let u = if calm { 0.22 + 0.11 * i as f32 } else { wrap(k * 1.1 + rnd(i, 5)) };
            let ex = base.x + (rnd(i, 6) - 0.5) * 0.44 * s + 0.03 * s * (u * TAU + i as f32).sin();
            let ey = top_ped - (0.12 + 0.68 * u) * s;
            let ea = (u * PI).sin().max(0.0) * flame_env;
            dot(vec2(ex, ey), (0.018 + 0.010 * rnd(i, 7)) * s, alpha(FLAME_CORE, ea));
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 7. Pádraig : trèfles (1–17 mars) et harpe celtique (17 mars)
// ---------------------------------------------------------------------------------------------------

/// Un trèfle irlandais à trois folioles (*seamróg*), centré en `c` à l'échelle `s` et tourné de `rot`
/// radians. Utilisé dans [`draw_shamrocks`] et réutilisable dans l'Almanach.
pub fn draw_shamrock(c: Vec2, s: f32, rot: f32) {
    if s <= 0.0 {
        return;
    }
    let xf = Xf::new(c, rot, s);
    let ol = 0.042;

    // Tige courbe vers le bas.
    let draw_stem = |e: f32, col: Color| {
        let p0 = xf.p(0.0, 0.02);
        let p1 = xf.p(-0.04, 0.22);
        let p2 = xf.p(-0.15, 0.44);
        let th = (0.068 + 2.0 * e) * s;
        draw_line(p0.x, p0.y, p1.x, p1.y, th, col);
        draw_line(p1.x, p1.y, p2.x, p2.y, th * 0.9, col);
        draw_circle(p2.x, p2.y, th * 0.45, col);
    };

    // Trois folioles en cœur orientées à -90°, +30°, +150° (jamais 4).
    let leaf_angles = [-FRAC_PI_2, -FRAC_PI_2 + TAU / 3.0, -FRAC_PI_2 + 2.0 * TAU / 3.0];
    let draw_leaflets = |e: f32, col_a: Color, col_b: Color, veins: bool| {
        for (i, &ang) in leaf_angles.iter().enumerate() {
            let lf = Xf::new(xf.o, xf.rot + ang, xf.s);
            // Deux lobes ronds + pointe vers le centre (forme de cœur renversé).
            circle_xf(&lf, 0.22, -0.095, 0.145 + e, col_a);
            circle_xf(&lf, 0.22, 0.095, 0.145 + e, col_b);
            tri_xf(&lf, (0.0, 0.0), (0.20, -0.21 - e * 0.6), (0.20, 0.21 + e * 0.6), col_a);
            if veins {
                let v0 = lf.p(0.04, 0.0);
                let v1 = lf.p(0.24, 0.0);
                let vc = if i == 0 { SHAMROCK_LIGHT } else { mix(SHAMROCK_LIGHT, SHAMROCK_MID, 0.4) };
                draw_line(v0.x, v0.y, v1.x, v1.y, (0.022 * s).max(1.0), alpha(vc, 0.85));
            }
        }
    };

    draw_stem(ol, SHAMROCK_INK);
    draw_leaflets(ol, SHAMROCK_INK, SHAMROCK_INK, false);
    draw_stem(0.0, SHAMROCK_DARK);
    draw_leaflets(0.0, SHAMROCK_MID, SHAMROCK_DARK, true);
    circle_xf(&xf, 0.0, 0.0, 0.048, SHAMROCK_LIGHT);
}

/// Guirlande légère de trèfles dans la bande supérieure de `view` (1–17 mars, strictement hors de la
/// grille). Immobile en Animations réduites (`calm == true`).
pub fn draw_shamrocks(view: Rect, t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;
    let time = if calm { 0.0 } else { t };

    let spots = [
        (0.08f32, 0.34f32, 34.0f32, -0.35f32),
        (0.16, 0.64, 28.0, 0.28),
        (0.27, 0.26, 26.0, -0.18),
        (0.73, 0.26, 26.0, 0.22),
        (0.84, 0.64, 28.0, -0.30),
        (0.92, 0.34, 34.0, 0.38),
    ];
    for (i, (fx, fy, sz, base_rot)) in spots.into_iter().enumerate() {
        let sway = 0.08 * (time * 1.1 + i as f32 * 1.3).sin();
        let dy = 3.0 * sc * (time * 0.9 + i as f32).cos();
        let c = vec2(left + span_w * fx, view.y + top_h * fy + dy);
        draw_shamrock(c, sz * sc, base_rot + sway);
    }
}

/// Harpe celtique dorée (*Cláirseach*) du 17 mars, centrée en `c` dans un carré de côté `s`.
///
/// Lorsque `!calm`, une douce vibration parcourt les cordes avec deux arcs sonores discrets.
pub fn draw_harp(c: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let xf = Xf::new(c, 0.0, s);
    let time = if calm { 0.0 } else { t };

    // Ombre portée sous le socle.
    draw_ellipse(c.x, c.y + 0.41 * s, 0.24 * s, 0.048 * s, 0.0, SHADOW_SOFT);

    // 7 cordes tendues entre le col harmonique (en haut) et la caisse de résonance (à droite).
    let n_strings = 7usize;
    for i in 0..n_strings {
        let u = i as f32 / (n_strings - 1) as f32;
        let top = xf.p(-0.18 + 0.34 * u, -0.30 + 0.14 * (u * PI).sin() + 0.08 * u);
        let bot = xf.p(-0.08 + 0.22 * u, 0.27 - 0.18 * u);
        let vib = if calm {
            0.0
        } else {
            0.008 * s * (time * 6.0 - i as f32 * 0.8).sin() * (0.5 + 0.5 * (time * 1.2 + i as f32 * 0.4).sin())
        };
        let mid = top.lerp(bot, 0.5) + vec2(vib, 0.0);
        let th = (0.013 * s).max(1.0);
        draw_line(top.x, top.y, mid.x, mid.y, th, HARP_STRING);
        draw_line(mid.x, mid.y, bot.x, bot.y, th, HARP_STRING);
    }

    // Cadre de la harpe : colonne avant courbe (gauche), col en S (haut), caisse (droite) et pied.
    let harp_frame = |e: f32, col_gold: Color, col_wood: Color| {
        // Pied trapézoïdal.
        let foot = [
            xf.p(-0.16 - e, 0.39 + e),
            xf.p(0.10 + e, 0.39 + e),
            xf.p(0.06 + e, 0.27 - e * 0.3),
            xf.p(-0.12 - e, 0.27 - e * 0.3),
        ];
        fill_convex(&foot, col_gold);

        // Colonne avant arquée (3 segments arrondis).
        let pillar = [vec2(-0.12, 0.29), vec2(-0.29, 0.06), vec2(-0.31, -0.18), vec2(-0.21, -0.37)];
        for w in pillar.windows(2) {
            capsule_xf(&xf, w[0], w[1], 0.036 + e, col_gold);
        }

        // Col harmonique en S reliant le sommet de la colonne à la pointe de la caisse.
        let neck = [vec2(-0.21, -0.37), vec2(-0.04, -0.25), vec2(0.11, -0.22), vec2(0.24, -0.31)];
        for w in neck.windows(2) {
            capsule_xf(&xf, w[0], w[1], 0.034 + e, col_gold);
        }

        // Caisse de résonance inclinée (bois chaud encadré d'or).
        let box_pts = [
            xf.p(0.23 + e, -0.31 - e * 0.6),
            xf.p(0.27 + e, -0.25),
            xf.p(0.07 + e, 0.33 + e * 0.5),
            xf.p(-0.08 - e * 0.5, 0.29 + e * 0.4),
        ];
        fill_convex(&box_pts, col_wood);
        // Petite volute dorée au sommet gauche.
        circle_xf(&xf, -0.22, -0.37, 0.052 + e, col_gold);
    };

    harp_frame(0.024, alpha(RIM_LIGHT, 0.72), alpha(RIM_LIGHT, 0.72));
    harp_frame(0.015, BRONZE_INK, BRONZE_INK);
    harp_frame(0.0, GOLD, HARP_WOOD);

    // Reflets dorés sur la colonne et la caisse.
    let b0 = xf.p(0.22, -0.26);
    let b1 = xf.p(0.02, 0.26);
    draw_line(b0.x, b0.y, b1.x, b1.y, (0.018 * s).max(1.2), GOLD_BRIGHT);
    circle_xf(&xf, -0.22, -0.37, 0.022, GOLD_BRIGHT);

    // Deux petits arcs sonores discrets (équivalent visuel d'un arpège doux).
    if !calm {
        let wave_a = 0.22 + 0.22 * (time * 1.4).sin().abs();
        let rc = xf.p(0.24, 0.0);
        arc_line(rc, 0.14 * s, -0.5, 0.5, 8, (0.016 * s).max(1.1), alpha(GOLD_BRIGHT, wave_a));
        arc_line(rc, 0.21 * s, -0.45, 0.45, 8, (0.012 * s).max(0.9), alpha(GOLD_BRIGHT, wave_a * 0.65));
    }
}

// ---------------------------------------------------------------------------------------------------
// 8. Cercle de π (14 mars, « L'onde d'Atelier trace un cercle »)
// ---------------------------------------------------------------------------------------------------

/// L'onde géométrique d'Atelier qui trace un cercle parfait de rayon `r` centré en `c` (14 mars,
/// durée [`PI_CIRCLE_SECS`] = 1,5 s).
///
/// Sans un seul chiffre (§2.8) : le demi-cercle supérieur porte 3 graduations de `1 rad` chacune,
/// laissant apparaître en couleur d'accent le petit arc restant de `0,14159… rad` qui complète `π`.
/// En Animations réduites (`calm == true`), le cercle complet et ses repères sont figés.
pub fn draw_pi_circle(c: Vec2, r: f32, t: f32, calm: bool) {
    if r <= 1.0 {
        return;
    }
    if !calm && !(0.0..PI_CIRCLE_SECS).contains(&t) {
        return;
    }
    let (sweep, fade, pulse) = if calm {
        (1.0f32, 1.0f32, 1.0f32)
    } else {
        let k = t / PI_CIRCLE_SECS;
        let sweep = ease_in_out((k / 0.72).min(1.0));
        let fade = ((1.0 - k) / 0.22).clamp(0.0, 1.0);
        let pulse = ((k - 0.62) / 0.18).clamp(0.0, 1.0);
        (sweep, fade, pulse)
    };

    let th = (r * 0.055).clamp(2.2, 5.0);
    let a_start = PI; // départ à gauche (9 h), sens horaire sur le demi-cercle supérieur (π → 2π → 3π).
    let a_end = a_start + TAU * sweep;

    // Cercle de guidage très discret façon planche d'Atelier.
    draw_circle_lines(c.x, c.y, r, (th * 0.45).max(1.0), alpha(PI_INK, 0.16 * fade));

    // Onde principale tracée au compas.
    let steps = ((48.0 * sweep).ceil() as usize).max(2);
    arc_line(c, r, a_start, a_end, steps, th * 1.45, alpha(RIM_LIGHT, 0.55 * fade));
    arc_line(c, r, a_start, a_end, steps, th, alpha(PI_RING, 0.92 * fade));

    // Diamètre horizontal de référence (longueur `2r`).
    let dl = vec2(c.x - r, c.y);
    let dr = vec2(c.x + r, c.y);
    draw_line(dl.x, dl.y, dr.x, dr.y, (th * 0.5).max(1.2), alpha(PI_INK, 0.32 * fade));

    // Trois graduations de 1 radian sur le demi-cercle supérieur, puis le reste 0,14159… en accent.
    for rad_i in 1..=3 {
        let ang = a_start + rad_i as f32;
        if ang <= a_end {
            let d = vec2(ang.cos(), ang.sin());
            let p0 = c + d * (r - th * 2.1);
            let p1 = c + d * (r + th * 2.1);
            draw_line(p0.x, p0.y, p1.x, p1.y, (th * 0.75).max(1.6), alpha(PI_INK, 0.85 * fade));
            dot(c + d * r, th * 0.85, alpha(PI_RING, fade));
        }
    }

    // L'arc résiduel `π - 3 ≈ 0,14159 rad` mis en lumière en corail d'Atelier.
    let a_rem0 = a_start + 3.0;
    let a_rem1 = a_start + PI;
    if a_end > a_rem0 {
        let to = a_end.min(a_rem1);
        arc_line(c, r, a_rem0, to, 6, th * 1.35, alpha(PI_ACCENT, fade));
        if a_end >= a_rem1 {
            dot(c + vec2(a_rem1.cos(), a_rem1.sin()) * r, th * 1.1, alpha(PI_ACCENT, fade));
        }
    }

    // Rayon tournant (bras du compas) et pointe lumineuse en tête du tracé.
    let head = c + vec2(a_end.cos(), a_end.sin()) * r;
    if !calm && sweep < 0.99 {
        draw_line(c.x, c.y, head.x, head.y, (th * 0.55).max(1.4), alpha(PI_INK, 0.55 * fade));
        draw_circle(head.x, head.y, th * 1.5, alpha(PI_ACCENT, 0.35 * fade));
        draw_circle(head.x, head.y, th * 0.9, alpha(PI_ACCENT, fade));
    } else if pulse > 0.01 {
        // Double onde calme quand le cercle se ferme.
        let rr = r * (1.0 + 0.12 * pulse);
        draw_circle_lines(c.x, c.y, rr, (th * 0.55).max(1.2), alpha(PI_RING, 0.45 * (1.0 - pulse) * fade));
    }
    draw_circle(c.x, c.y, (th * 0.85).max(2.5), alpha(PI_INK, 0.85 * fade));
    draw_circle(c.x, c.y, (th * 0.42).max(1.2), alpha(PAPER_WHITE, fade));
}

// ---------------------------------------------------------------------------------------------------
// 9. Œufs de Pâques avec hérissons nouveau-nés (Pâques et sa veille)
// ---------------------------------------------------------------------------------------------------

/// Emplacements déterministes des trois œufs de Pâques cachés dans `view`, strictement hors du cadre
/// de la grille (`Rect(14, 206, 692, 692)` en `720 × 1280`) et sous les boutons du bas.
pub fn easter_egg_spots(view: Rect) -> [Vec2; 3] {
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;
    let bot_y = (view.bottom() - 74.0 * sc).max(view.y + top_h + 12.0);
    [
        vec2(left + span_w * 0.12, view.y + top_h * 0.68),
        vec2(left + span_w * 0.88, view.y + top_h * 0.68),
        vec2(left + span_w * 0.14, bot_y),
    ]
}

/// Un œuf de Pâques peint (motif `pattern % 3`), centré en `c` à l'échelle `s`.
///
/// - `open == 0.0` : œuf entier blotti dans l'herbe (léger frémissement si `!calm`).
/// - `open` de `0.0` à `1.0` : la coquille se fend en zigzag, le chapeau s'ouvre et un hérisson
///   nouveau-né passe la tête !
pub fn draw_easter_egg(c: Vec2, s: f32, open: f32, pattern: u8, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let op = open.clamp(0.0, 1.0);
    let wobble = if calm || op > 0.05 { 0.0 } else { 0.07 * (t * 2.2 + pattern as f32 * 1.9).sin() };
    let base_col = match pattern % 3 {
        0 => EGG_SKY,
        1 => EGG_BUTTER,
        _ => EGG_LILAC,
    };
    let deco_col = match pattern % 3 {
        0 => EGG_BUTTER,
        1 => PAPER_ROSE,
        _ => EGG_STRIPE,
    };

    // Ombre et petite touffe d'herbe au pied de l'œuf.
    draw_ellipse(c.x, c.y + 0.36 * s, 0.30 * s, 0.065 * s, 0.0, SHADOW_SOFT);
    for (ox, h, tilt, col) in [
        (-0.22f32, 0.17f32, -0.09f32, GRASS_DARK),
        (-0.12, 0.21, -0.04, GRASS_LIGHT),
        (0.14, 0.20, 0.05, GRASS_DARK),
        (0.23, 0.16, 0.09, GRASS_LIGHT),
    ] {
        let bx = c.x + ox * s;
        let by = c.y + 0.35 * s;
        draw_triangle(
            vec2(bx - 0.035 * s, by),
            vec2(bx + 0.035 * s, by),
            vec2(bx + tilt * s, by - h * s),
            col,
        );
    }

    let xf = Xf::new(c, wobble, s);
    let ol = 0.034;

    // 1. Hérisson nouveau-né (apparaît dès `open > 0.02`, entre l'arrière de la coquille et le devant).
    if op > 0.02 {
        let pop = ease_out_back(op);
        let hc = xf.p(0.0, 0.08 - 0.22 * pop);
        draw_newborn_hedgehog(hc, s * 0.72 * (0.55 + 0.45 * pop));
    }

    // 2. Coquille inférieure (toujours visible ; en forme de coupe à bord zigzag si ouverte).
    let bot_shell = |e: f32, col: Color| {
        // Moitié inférieure ovale.
        let steps = 14;
        let rx = 0.275 + e;
        let ry = 0.355 + e;
        let cy_off = 0.02;
        for i in 0..steps {
            let a0 = PI * i as f32 / steps as f32;
            let a1 = PI * (i + 1) as f32 / steps as f32;
            let p0 = xf.p(a0.cos() * rx, cy_off + a0.sin() * ry);
            let p1 = xf.p(a1.cos() * rx, cy_off + a1.sin() * ry);
            draw_triangle(xf.p(0.0, cy_off), p0, p1, col);
        }
        // Dents en zigzag de la cassure sur le bord supérieur.
        let zig = [(-0.275f32, 0.02f32), (-0.16, -0.05), (-0.05, 0.04), (0.06, -0.05), (0.17, 0.04), (0.275, 0.02)];
        for w in zig.windows(2) {
            tri_xf(&xf, (0.0, 0.07), (w[0].0, w[0].1 - e * 0.6), (w[1].0, w[1].1 - e * 0.6), col);
        }
    };

    // 3. Chapeau supérieur de la coquille (fermé si `open == 0`, soulevé et basculé sur le côté sinon).
    let cap_lift = ease_out(op);
    let cap_xf = Xf::new(
        xf.p(0.18 * cap_lift, -0.26 * cap_lift),
        xf.rot + 0.68 * cap_lift,
        s,
    );
    let top_shell = |tr: &Xf, e: f32, col: Color| {
        let steps = 14;
        let rx = 0.275 + e;
        let ry = 0.37 + e;
        let cy_off = 0.02;
        for i in 0..steps {
            let a0 = PI + PI * i as f32 / steps as f32;
            let a1 = PI + PI * (i + 1) as f32 / steps as f32;
            let p0 = tr.p(a0.cos() * rx, cy_off + a0.sin() * ry);
            let p1 = tr.p(a1.cos() * rx, cy_off + a1.sin() * ry);
            draw_triangle(tr.p(0.0, cy_off), p0, p1, col);
        }
    };

    // Chapeau d'abord si ouvert (pour qu'il passe un peu en arrière-plan du museau), sinon ensemble.
    if op > 0.02 {
        top_shell(&cap_xf, ol, HEDGE_INK);
        top_shell(&cap_xf, 0.0, base_col);
    }

    bot_shell(ol, HEDGE_INK);
    bot_shell(0.0, base_col);

    if op <= 0.02 {
        top_shell(&xf, ol, HEDGE_INK);
        top_shell(&xf, 0.0, base_col);
        // Décor peint sur l'œuf fermé (bandes, pois ou chevrons).
        match pattern % 3 {
            0 => {
                let p0 = xf.p(-0.24, 0.04);
                let p1 = xf.p(0.24, 0.04);
                draw_line(p0.x, p0.y, p1.x, p1.y, (0.055 * s).max(2.0), deco_col);
                let q0 = xf.p(-0.20, -0.10);
                let q1 = xf.p(0.20, -0.10);
                draw_line(q0.x, q0.y, q1.x, q1.y, (0.036 * s).max(1.5), EGG_STRIPE);
            }
            1 => {
                for &(dx, dy) in &[(-0.11f32, -0.06f32), (0.09, -0.12), (0.0, 0.08), (-0.12, 0.16), (0.12, 0.14)] {
                    circle_xf(&xf, dx, dy, 0.042, deco_col);
                }
            }
            _ => {
                let pts = [(-0.22f32, 0.04f32), (-0.11, -0.05), (0.0, 0.04), (0.11, -0.05), (0.22, 0.04)];
                for w in pts.windows(2) {
                    let a = xf.p(w[0].0, w[0].1);
                    let b = xf.p(w[1].0, w[1].1);
                    draw_line(a.x, a.y, b.x, b.y, (0.038 * s).max(1.5), deco_col);
                }
            }
        }
        // Reflet doux sur la coquille.
        let gl = xf.p(-0.10, -0.16);
        draw_ellipse(gl.x, gl.y, 0.045 * s, 0.09 * s, (xf.rot - 0.35).to_degrees(), alpha(WHITE, 0.55));
    } else {
        // Petite frise de points sur la demi-coquille inférieure.
        for dx in [-0.14f32, 0.0, 0.14] {
            circle_xf(&xf, dx, 0.16, 0.035, deco_col);
        }
    }
}

/// Petit hérisson nouveau-né (corps rond, piquants doux, grands yeux curieux) qui sort de son œuf.
fn draw_newborn_hedgehog(c: Vec2, s: f32) {
    let r = 0.25 * s;
    let ol = (0.038 * s).max(1.4);
    // Couronne de 7 petits piquants tendres autour de la tête.
    let spines: [[Vec2; 3]; 7] = std::array::from_fn(|i| {
        let a = PI + PI * (0.12 + 0.76 * i as f32 / 6.0);
        let dir = vec2(a.cos(), a.sin());
        let on = c + dir * (r * 0.88);
        let side = vec2(-dir.y, dir.x) * (r * 0.28);
        [on - side, on + side, on + dir * (r * 0.48)]
    });
    for pass in 0..2 {
        let e = if pass == 0 { ol } else { 0.0 };
        let col = |base: Color| if pass == 0 { HEDGE_INK } else { base };
        for sp in &spines {
            let m = (sp[0] + sp[1] + sp[2]) / 3.0;
            let grow = |p: Vec2| p + (p - m).normalize_or_zero() * e * 1.25;
            draw_triangle(grow(sp[0]), grow(sp[1]), grow(sp[2]), col(HEDGE_BABY_SPINE));
        }
        draw_circle(c.x, c.y, r + e, col(HEDGE_BABY_BODY));
        // Deux petites oreilles rondes.
        for sx in [-1.0f32, 1.0] {
            draw_circle(c.x + sx * r * 0.72, c.y - r * 0.55, r * 0.26 + e, col(HEDGE_BABY_BODY));
        }
    }
    // Visage crème, deux grands yeux vifs, petit museau et joues rosées.
    draw_ellipse(c.x, c.y + r * 0.10, r * 0.76, r * 0.64, 0.0, HEDGE_FACE);
    for sx in [-1.0f32, 1.0] {
        let ex = c.x + sx * r * 0.30;
        let ey = c.y - r * 0.04;
        draw_circle(ex, ey, r * 0.16, HEDGE_INK);
        draw_circle(ex + r * 0.04, ey - r * 0.05, r * 0.055, WHITE);
        draw_circle(c.x + sx * r * 0.46, c.y + r * 0.20, r * 0.13, alpha(HEDGE_CHEEK, 0.62));
    }
    draw_circle(c.x, c.y + r * 0.20, r * 0.13, HEDGE_INK);
}

/// Dessine les trois œufs de Pâques cachés hors grille dans `view`, avec leur état d'ouverture
/// individuel `open: [f32; 3]` (`0.0` fermé → `1.0` ouvert sur un hérisson nouveau-né).
pub fn draw_easter_eggs(view: Rect, open: [f32; 3], t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let (_, sc) = top_sky_band(view);
    let spots = easter_egg_spots(view);
    for i in 0..3 {
        draw_easter_egg(spots[i], 58.0 * sc, open[i], i as u8, t, calm);
    }
}

// ---------------------------------------------------------------------------------------------------
// 10. Cerfs-volants / Cachirulos (lundi de Pâques)
// ---------------------------------------------------------------------------------------------------

/// Un *cachirulo* valencien (cerf-volant hexagonal à six panneaux, franges et queue à nœuds), centré
/// en `c` à l'échelle `s` et incliné de `tilt` radians.
pub fn draw_cachirulo(c: Vec2, s: f32, tilt: f32, primary: Color, secondary: Color, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let time = if calm { 0.0 } else { t };
    let sway = tilt + 0.08 * (time * 1.3).sin();
    let xf = Xf::new(c, sway, s);

    // Queue souple à nœuds de papier flottant sous le cerf-volant.
    let mut prev = xf.p(0.0, 0.36);
    for seg in 1..=6 {
        let f = seg as f32 / 6.0;
        let wave = 0.12 * s * f * (time * 2.4 - f * 4.2 + tilt * 3.0).sin();
        let next = xf.p(0.0, 0.36) + vec2(wave - 0.14 * s * f, 0.56 * s * f);
        draw_line(prev.x, prev.y, next.x, next.y, (0.022 * s).max(1.2), alpha(BRONZE_INK, 0.78));
        if seg % 2 == 1 {
            // Petit nœud papillon en papier sur la queue.
            let bcol = if seg == 3 { primary } else { secondary };
            draw_triangle(next, next + vec2(-0.075 * s, -0.04 * s), next + vec2(-0.075 * s, 0.04 * s), bcol);
            draw_triangle(next, next + vec2(0.075 * s, -0.04 * s), next + vec2(0.075 * s, 0.04 * s), bcol);
        }
        prev = next;
    }

    // Hexagone du cachirulo (6 panneaux triangulaires alternés, bord sombre + franges latérales).
    let r = 0.36;
    let verts: [Vec2; 6] = std::array::from_fn(|i| {
        let a = -FRAC_PI_2 + i as f32 * TAU / 6.0;
        xf.p(a.cos() * r, a.sin() * r)
    });
    let verts_out: [Vec2; 6] = std::array::from_fn(|i| {
        let a = -FRAC_PI_2 + i as f32 * TAU / 6.0;
        xf.p(a.cos() * (r + 0.035), a.sin() * (r + 0.035))
    });
    fill_convex(&verts_out, MASK_INK);
    let ctr = xf.p(0.0, 0.0);
    for i in 0..6 {
        let col = if i % 2 == 0 { primary } else { secondary };
        draw_triangle(ctr, verts[i], verts[(i + 1) % 6], col);
    }
    // Trois baguettes de bambou croisées.
    let spar_th = (0.018 * s).max(1.0);
    for i in 0..3 {
        draw_line(verts[i].x, verts[i].y, verts[i + 3].x, verts[i + 3].y, spar_th, alpha(BRONZE_INK, 0.72));
    }
    circle_xf(&xf, 0.0, 0.0, 0.036, PAPER_WHITE);
}

/// Trois *cachirulos* qui dansent dans le haut du ciel de `view` (lundi de Pâques, strictement hors
/// de la grille : les fils sortent par les bords latéraux de la bande haute).
pub fn draw_cachirulos(view: Rect, t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;
    let time = if calm { 0.0 } else { t };

    let kites = [
        (0.18f32, 0.34f32, 62.0f32, -0.18f32, KITE_BLUE, KITE_YELLOW, true),
        (0.50, 0.28, 54.0, 0.12, KITE_CORAL, PAPER_WHITE, false),
        (0.82, 0.36, 62.0, 0.20, KITE_MINT, KITE_PLUM, false),
    ];

    for (i, (fx, fy, sz, tilt, c1, c2, anchor_left)) in kites.into_iter().enumerate() {
        let fi = i as f32;
        let dx = 12.0 * sc * (time * 0.75 + fi * 2.1).sin();
        let dy = 7.0 * sc * (time * 1.15 + fi * 1.4).cos();
        let pos = vec2(left + span_w * fx + dx, view.y + top_h * fy + dy);

        // Fil tendu qui sort doucement vers le bord gauche ou droit de la bande haute (jamais sur la grille).
        let edge = vec2(
            if anchor_left { view.x } else { view.right() },
            view.y + top_h * 0.92,
        );
        let mid = pos.lerp(edge, 0.5) + vec2(0.0, 14.0 * sc);
        draw_line(pos.x, pos.y, mid.x, mid.y, (1.4 * sc).max(1.0), alpha(PAPER_WHITE, 0.55));
        draw_line(mid.x, mid.y, edge.x, edge.y, (1.4 * sc).max(1.0), alpha(PAPER_WHITE, 0.45));

        draw_cachirulo(pos, sz * sc, tilt, c1, c2, t + fi, calm);
    }
}

// ---------------------------------------------------------------------------------------------------
// 11. Chat noir qui passe & Toca madera / Tocca ferro (mardi 13, vendredi 13, vendredi 17)
// ---------------------------------------------------------------------------------------------------

/// Un chat noir aux yeux dorés qui traverse la bande haute de `view` de gauche à droite pour `k`
/// dans `[0.0, 1.0]` (strictement hors de la grille).
///
/// En Animations réduites (`calm == true`), le chat est sagement assis de profil à droite de la bande
/// haute, la queue enroulée autour des pattes.
pub fn draw_black_cat(view: Rect, k: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    if !calm && !(0.0..=1.0).contains(&k) {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;
    let ground_y = view.y + top_h * 0.80;

    if calm {
        // Pose assise statique, parfaitement lisible sur ciel clair ou nuit.
        let p = vec2(left + span_w * 0.82, ground_y - 24.0 * sc);
        let s = 54.0 * sc;
        let xf = Xf::new(p, 0.0, s);
        draw_ellipse(p.x, ground_y, 0.34 * s, 0.06 * s, 0.0, SHADOW_SOFT);
        let sit_pass = |e: f32, col: Color| {
            // Queue enroulée vers la gauche.
            capsule_xf(&xf, vec2(-0.10, 0.36), vec2(-0.36, 0.24), 0.055 + e, col);
            capsule_xf(&xf, vec2(-0.36, 0.24), vec2(-0.38, 0.02), 0.048 + e, col);
            // Corps assis en poire.
            let body = xf.p(0.0, 0.14);
            draw_ellipse(body.x, body.y, (0.20 + e) * s, (0.28 + e) * s, 0.0, col);
            // Tête et deux oreilles pointues.
            circle_xf(&xf, 0.04, -0.22, 0.16 + e, col);
            tri_xf(&xf, (-0.08 - e * 0.5, -0.30), (0.01, -0.34), (-0.09 - e, -0.49 - e), col);
            tri_xf(&xf, (0.07, -0.34), (0.17 + e * 0.5, -0.29), (0.17 + e, -0.49 - e), col);
        };
        sit_pass(0.042, alpha(RIM_LIGHT, 0.78));
        sit_pass(0.0, CAT_BLACK);
        // Yeux dorés et petites moustaches.
        circle_xf(&xf, -0.02, -0.24, 0.032, GOLD_BRIGHT);
        circle_xf(&xf, 0.10, -0.24, 0.032, GOLD_BRIGHT);
        circle_xf(&xf, -0.02, -0.24, 0.012, CAT_BLACK);
        circle_xf(&xf, 0.10, -0.24, 0.012, CAT_BLACK);
        return;
    }

    let margin = 58.0 * sc;
    let x = left - margin + (span_w + 2.0 * margin) * k;
    let step = k * TAU * 10.0;
    let bounce = 2.6 * sc * step.sin().abs();
    let s = 54.0 * sc;
    let c = vec2(x, ground_y - 22.0 * sc - bounce);
    let xf = Xf::new(c, 0.0, s);
    let stride = 0.14 * step.sin();
    let tail_sway = 0.09 * (k * TAU * 4.0).sin();

    draw_ellipse(x, ground_y, 0.42 * s, 0.055 * s, 0.0, SHADOW_SOFT);

    let cat_pass = |e: f32, col: Color| {
        // Queue dressée en S à l'arrière gauche.
        capsule_xf(&xf, vec2(-0.32, 0.02), vec2(-0.48, -0.16 + tail_sway), 0.046 + e, col);
        capsule_xf(&xf, vec2(-0.48, -0.16 + tail_sway), vec2(-0.42, -0.36 + tail_sway), 0.042 + e, col);
        // Quatre pattes en mouvement.
        capsule_xf(&xf, vec2(-0.22, 0.12), vec2(-0.26 + stride, 0.40), 0.046 + e, col);
        capsule_xf(&xf, vec2(-0.12, 0.12), vec2(-0.10 - stride, 0.40), 0.044 + e, col);
        capsule_xf(&xf, vec2(0.14, 0.12), vec2(0.18 - stride, 0.40), 0.046 + e, col);
        capsule_xf(&xf, vec2(0.24, 0.12), vec2(0.24 + stride, 0.40), 0.044 + e, col);
        // Corps souple allongé.
        let body = xf.p(0.0, 0.04);
        draw_ellipse(body.x, body.y, (0.34 + e) * s, (0.145 + e) * s, -4.0, col);
        // Tête et deux oreilles pointues.
        circle_xf(&xf, 0.34, -0.12, 0.15 + e, col);
        tri_xf(&xf, (0.24 - e * 0.4, -0.21), (0.33, -0.25), (0.25 - e * 0.4, -0.40 - e), col);
        tri_xf(&xf, (0.34, -0.24), (0.43 + e * 0.4, -0.19), (0.43 + e * 0.4, -0.39 - e), col);
    };

    cat_pass(0.040, alpha(RIM_LIGHT, 0.78));
    cat_pass(0.0, CAT_BLACK);

    // Intérieur d'oreille, œil ambre vif et moustaches fines.
    tri_xf(&xf, (0.36, -0.24), (0.41, -0.21), (0.41, -0.33), CAT_EAR_IN);
    circle_xf(&xf, 0.40, -0.14, 0.035, GOLD_BRIGHT);
    circle_xf(&xf, 0.41, -0.14, 0.014, CAT_BLACK);
    let w_th = (0.012 * s).max(0.9);
    for dy in [-0.03f32, 0.02] {
        let a = xf.p(0.46, -0.08 + dy);
        let b = xf.p(0.58, -0.09 + dy * 1.8);
        draw_line(a.x, a.y, b.x, b.y, w_th, alpha(RIM_LIGHT, 0.72));
    }
}

/// Petit geste « toca madera » (`iron == false`) ou « tocca ferro » en italien (`iron == true`) à la
/// victoire sur une pièce centrée en `c` (taille de case `s`, durée [`TOUCH_WOOD_SECS`] = 1,5 s).
pub fn draw_touch_wood(c: Vec2, s: f32, t: f32, iron: bool, calm: bool) {
    if s <= 0.0 {
        return;
    }
    if !calm && !(0.0..TOUCH_WOOD_SECS).contains(&t) {
        return;
    }
    let (pop, knock, fade) = if calm {
        (1.0f32, 0.0f32, 1.0f32)
    } else {
        let k = t / TOUCH_WOOD_SECS;
        let pop = ease_out_back((k / 0.18).min(1.0));
        // Deux petits coups calmes à 0,25 s et 0,65 s (≤ 2,5/s).
        let tap1 = (-(t - 0.25).powi(2) / 0.008).exp();
        let tap2 = (-(t - 0.65).powi(2) / 0.008).exp();
        let fade = ((1.0 - k) / 0.24).clamp(0.0, 1.0);
        (pop, (tap1 + tap2).min(1.0), fade)
    };

    let p = c + vec2(0.0, 0.30 * s + 0.04 * s * knock);
    let bw = 0.56 * s * pop;
    let bh = 0.16 * s * pop;

    if iron {
        // Barre de fer forgé brossé (« tocca ferro »).
        rrect(p.x - bw * 0.5 - 1.8, p.y - bh * 0.5 - 1.8, bw + 3.6, bh + 3.6, bh * 0.32, alpha(CAT_BLACK, fade));
        rrect(p.x - bw * 0.5, p.y - bh * 0.5, bw, bh, bh * 0.28, alpha(IRON_DARK, fade));
        rrect(p.x - bw * 0.44, p.y - bh * 0.36, bw * 0.88, bh * 0.34, bh * 0.14, alpha(IRON_LIGHT, 0.72 * fade));
        for sx in [-0.34f32, 0.34] {
            draw_circle(p.x + sx * bw, p.y, bh * 0.16, alpha(CAT_BLACK, 0.75 * fade));
        }
    } else {
        // Planchette de bois chaud veiné (« toca madera »).
        rrect(p.x - bw * 0.5 - 1.8, p.y - bh * 0.5 - 1.8, bw + 3.6, bh + 3.6, bh * 0.32, alpha(BRONZE_INK, fade));
        rrect(p.x - bw * 0.5, p.y - bh * 0.5, bw, bh, bh * 0.28, alpha(WOOD_HANDLE, fade));
        draw_line(p.x - bw * 0.40, p.y - bh * 0.16, p.x + bw * 0.40, p.y - bh * 0.16, (bh * 0.16).max(1.0), alpha(WOOD_LIGHT, 0.75 * fade));
        draw_line(p.x - bw * 0.34, p.y + bh * 0.18, p.x + bw * 0.36, p.y + bh * 0.18, (bh * 0.12).max(1.0), alpha(BRONZE_INK, 0.45 * fade));
    }

    // Ondes visuelles du petit coup frappé (§2.7).
    if knock > 0.08 {
        let r_arc = (0.14 + 0.16 * (1.0 - knock)) * s;
        let col = alpha(if iron { IRON_LIGHT } else { GOLD_BRIGHT }, 0.8 * knock * fade);
        arc_line(p, r_arc, PI + 0.4, TAU - 0.4, 8, (0.024 * s).max(1.3), col);
    }
}

// ---------------------------------------------------------------------------------------------------
// 12. Lune pleine (fenêtre de 3 jours autour de la pleine lune)
// ---------------------------------------------------------------------------------------------------

/// Disque de pleine lune nacrée avec ses mers lunaires et son halo doux, centré en `c` de rayon `r`.
pub fn draw_moon_disc(c: Vec2, r: f32, t: f32, calm: bool) {
    if r <= 0.5 {
        return;
    }
    let breath = if calm { 1.0 } else { 1.0 + 0.04 * (t * 0.85).sin() };

    // Halo atmosphérique multicouche (lente respiration).
    draw_circle(c.x, c.y, r * 1.95 * breath, alpha(MOON_HALO, 0.09));
    draw_circle(c.x, c.y, r * 1.48 * breath, alpha(MOON_HALO, 0.16));
    draw_circle(c.x, c.y, r * 1.18 * breath, alpha(MOON_CORE, 0.26));

    // Fin contour gris-indigo discret pour rester lisible sur ciels très clairs.
    draw_circle(c.x, c.y, r + 1.4, alpha(PI_INK, 0.22));
    draw_circle(c.x, c.y, r, MOON_LIMB);
    draw_circle(c.x - r * 0.06, c.y - r * 0.06, r * 0.93, MOON_CORE);

    // Mers lunaires et cratères doux.
    let maria = [
        (-0.24f32, -0.18f32, 0.28f32, 0.22f32, -18.0f32),
        (0.22, -0.22, 0.20, 0.17, 14.0),
        (0.18, 0.16, 0.25, 0.19, -10.0),
        (-0.30, 0.24, 0.15, 0.12, 22.0),
        (-0.02, 0.02, 0.14, 0.11, 5.0),
    ];
    for (mx, my, rx, ry, rot) in maria {
        draw_ellipse(c.x + mx * r, c.y + my * r, rx * r, ry * r, rot, alpha(MOON_MARE, 0.42));
    }
    // Petit cratère Tycho en bas avec reflet clair.
    draw_circle(c.x - 0.12 * r, c.y + 0.52 * r, 0.09 * r, alpha(MOON_MARE, 0.48));
    draw_circle(c.x - 0.14 * r, c.y + 0.50 * r, 0.045 * r, alpha(WHITE, 0.55));
}

/// Pleine lune posée dans le haut droit de la bande de ciel de `view` (strictement hors de la grille),
/// accompagnée de quelques étoiles calmes.
pub fn draw_full_moon(view: Rect, t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;
    let r = (34.0 * sc).min(top_h * 0.26);
    let c = vec2(left + span_w * 0.84, view.y + top_h * 0.44);

    // Cinq petites étoiles calmes dans la bande supérieure.
    for k in 0..5u32 {
        let sx = left + span_w * (0.12 + 0.56 * rnd(k, 41));
        let sy = view.y + top_h * (0.18 + 0.52 * rnd(k, 42));
        let tw = if calm { 0.78 } else { 0.55 + 0.45 * (t * 1.1 + k as f32 * 1.7).sin() };
        sparkle4(vec2(sx, sy), (4.5 + 2.5 * rnd(k, 43)) * sc, 0.0, alpha(MOON_CORE, 0.72 * tw));
    }

    draw_moon_disc(c, r, t, calm);
}

// ---------------------------------------------------------------------------------------------------
// 13. Lucioles et hérissons noctambules (22:00–06:00)
// ---------------------------------------------------------------------------------------------------

/// Lucioles douces qui dérivent dans la bande supérieure et la bande inférieure de `view`
/// (strictement hors de la grille ; respiration très lente < 0,5 Hz).
pub fn draw_fireflies(view: Rect, t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let bot_top = (view.bottom() - 210.0 * sc).max(view.y + view.h * 0.80);
    let bot_h = (view.bottom() - bot_top - 16.0 * sc).max(20.0);
    let time = if calm { 0.0 } else { t };

    for k in 0..18u32 {
        let in_top = k < 10;
        let bx = view.x + view.w * (0.06 + 0.88 * rnd(k, 51));
        let by = if in_top {
            view.y + 16.0 * sc + (top_h - 32.0 * sc).max(8.0) * rnd(k, 52)
        } else {
            bot_top + bot_h * rnd(k, 52)
        };
        let speed = 0.45 + 0.35 * rnd(k, 53);
        let ph = rnd(k, 54) * TAU;
        let x = bx + 18.0 * sc * (time * speed + ph).sin();
        let y = by + 9.0 * sc * (time * speed * 1.3 + ph * 0.7).cos();

        // Lueur lente (période 2,5 à 4 s → 0,25 à 0,4 Hz, jamais de clignotement).
        let glow_freq = 1.6 + 0.9 * rnd(k, 55);
        let glow = if calm {
            0.78
        } else {
            0.28 + 0.72 * (0.5 + 0.5 * (time * glow_freq + ph).cos())
        };
        let r = (2.2 + 1.4 * rnd(k, 56)) * sc;
        draw_circle(x, y, r * 4.2, alpha(FIREFLY_HALO, 0.14 * glow));
        draw_circle(x, y, r * 2.1, alpha(FIREFLY_HALO, 0.32 * glow));
        draw_circle(x, y, r, alpha(FIREFLY_CORE, 0.95 * glow));
    }
}

/// Un hérisson noctambule (style du Pré) assis qui lève le museau vers le ciel étoilé, accompagné de
/// deux petites lucioles, centré en `c` dans un carré de côté `s`.
pub fn draw_night_hedgehog(c: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let time = if calm { 0.0 } else { t };
    let sniff = 0.035 * (time * 3.0).sin(); // petit frémissement doux du museau
    let base_y = c.y + s * 0.22;
    let bc = vec2(c.x - s * 0.07, base_y);
    let (brx, bry) = (s * 0.25, s * 0.24);

    draw_ellipse(c.x, base_y + s * 0.04, s * 0.33, s * 0.06, 0.0, SHADOW_SOFT);

    // Tête levée vers le ciel (+28° vers le haut-droite).
    let head_xf = Xf::new(vec2(c.x + s * 0.13, c.y + s * 0.05), -0.48 + sniff, s);
    let tip = head_xf.p(0.24, 0.02);

    let spines: [[Vec2; 3]; 8] = std::array::from_fn(|i| {
        let a = PI * (0.96 - 0.58 * i as f32 / 7.0);
        let dir = vec2(a.cos(), -a.sin());
        let on = bc + vec2(dir.x * brx, dir.y * bry);
        let side = vec2(-dir.y, dir.x) * (s * 0.055);
        [on - side, on + side, on + dir * (s * 0.115)]
    });

    for pass in 0..3 {
        let e = [s * 0.046, s * 0.026, 0.0][pass];
        let col = |base: Color| match pass {
            0 => RIM_LIGHT,
            1 => HEDGE_INK,
            _ => base,
        };
        for sx in [-0.15f32, 0.05] {
            draw_ellipse(c.x + sx * s, base_y + s * 0.02, s * 0.055 + e, s * 0.035 + e, 0.0, col(HEDGE_INK));
        }
        for sp in &spines {
            let m = (sp[0] + sp[1] + sp[2]) / 3.0;
            let grow = |p: Vec2| p + (p - m).normalize_or_zero() * e * 1.3;
            draw_triangle(grow(sp[0]), grow(sp[1]), grow(sp[2]), col(HEDGE_SPINE));
        }
        let steps = 16;
        for k in 0..steps {
            let a0 = PI * k as f32 / steps as f32;
            let a1 = PI * (k + 1) as f32 / steps as f32;
            let p0 = bc + vec2(a0.cos() * (brx + e), -a0.sin() * (bry + e));
            let p1 = bc + vec2(a1.cos() * (brx + e), -a1.sin() * (bry + e));
            draw_triangle(vec2(bc.x, bc.y + e), p0, p1, col(HEDGE_BODY));
        }
        let hc = head_xf.p(0.0, 0.0);
        let hdeg = head_xf.rot.to_degrees();
        draw_ellipse(hc.x, hc.y, s * 0.145 + e, s * 0.115 + e, hdeg, col(HEDGE_FACE));
        draw_triangle(
            head_xf.p(0.0, -0.11 - e / s * 0.6),
            head_xf.p(0.0, 0.11 + e / s * 0.6),
            tip + vec2(head_xf.rot.cos(), head_xf.rot.sin()) * (e * 1.2),
            col(HEDGE_FACE),
        );
    }

    // Museau levé, œil brillant tourné vers les étoiles et joue rosée.
    draw_circle(tip.x, tip.y, s * 0.038, HEDGE_INK);
    let eye = head_xf.p(0.04, -0.025);
    draw_circle(eye.x, eye.y, s * 0.036, HEDGE_INK);
    draw_circle(eye.x + s * 0.012, eye.y - s * 0.012, s * 0.015, WHITE);
    let cheek = head_xf.p(-0.01, 0.045);
    draw_circle(cheek.x, cheek.y, s * 0.028, alpha(HEDGE_CHEEK, 0.6));

    // Deux lucioles douces au-dessus du museau levé.
    for i in 0..2u32 {
        let fi = i as f32;
        let fp = vec2(
            c.x + (0.28 + 0.14 * fi) * s + 0.035 * s * (time * 1.1 + fi * 2.0).sin(),
            c.y - (0.24 + 0.10 * fi) * s + 0.025 * s * (time * 1.4 + fi).cos(),
        );
        let g = if calm { 0.85 } else { 0.45 + 0.55 * (0.5 + 0.5 * (time * 1.8 + fi * 2.4).cos()) };
        draw_circle(fp.x, fp.y, 0.065 * s, alpha(FIREFLY_HALO, 0.24 * g));
        draw_circle(fp.x, fp.y, 0.026 * s, alpha(FIREFLY_CORE, 0.95 * g));
    }
}

// ---------------------------------------------------------------------------------------------------
// 14. Hérisson qui dort sous les feuilles, éternue au toucher et s'étire au printemps (Hibernation)
// ---------------------------------------------------------------------------------------------------

/// Petite feuille d'automne ovale et nerveuse pour le nid d'hibernation.
fn draw_mini_leaf(c: Vec2, r: f32, rot: f32, col: Color, fade: f32) {
    let xf = Xf::new(c, rot, r);
    let ol = 0.12;
    let leaf_pts = |e: f32| {
        [
            xf.p(-1.0 - e, 0.0),
            xf.p(-0.25, -0.58 - e),
            xf.p(0.45, -0.44 - e * 0.7),
            xf.p(1.08 + e, 0.0),
            xf.p(0.45, 0.44 + e * 0.7),
            xf.p(-0.25, 0.58 + e),
        ]
    };
    fill_convex(&leaf_pts(ol), alpha(HEDGE_INK, 0.85 * fade));
    fill_convex(&leaf_pts(0.0), alpha(col, fade));
    let a = xf.p(-0.85, 0.0);
    let b = xf.p(0.88, 0.0);
    draw_line(a.x, a.y, b.x, b.y, (0.11 * r).max(1.0), alpha(shade(col, 0.68), fade));
}

/// Hérisson qui hiberne sous un tapis de feuilles d'automne (accueil, du 1er novembre à l'équinoxe
/// de mars), centré en `c` à l'échelle `s`.
///
/// - `sneeze`: `None` en temps normal ; `Some(age)` (`0.0..SNEEZE_SECS`) après un toucher : le
///   hérisson éternue en soulevant brièvement les feuilles (avec trois petits arcs sonores visuels).
/// - `waking`: `true` le jour de l'équinoxe de mars : les feuilles s'écartent, un crocus éclot et
///   le hérisson s'étire au soleil du printemps.
pub fn draw_hibernation(c: Vec2, s: f32, sneeze: Option<f32>, waking: bool, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let time = if calm { 0.0 } else { t };
    let base_y = c.y + 0.20 * s;

    // Ombre du nid au sol.
    draw_ellipse(c.x, base_y + 0.05 * s, 0.42 * s, 0.07 * s, 0.0, SHADOW_SOFT);

    if waking {
        // --- Équinoxe de printemps : il s'étire avec un petit crocus à ses côtés ---
        let stretch = if calm { 1.0 } else { 0.72 + 0.28 * (time * 1.2).sin().abs() };
        let bc = vec2(c.x - 0.06 * s, base_y);
        let (brx, bry) = (0.28 * s * (1.0 + 0.08 * stretch), 0.20 * s);
        let head = vec2(c.x + (0.18 + 0.03 * stretch) * s, base_y - 0.07 * s);
        let tip = head + vec2(0.18 * s, 0.02 * s);

        // Quelques feuilles écartées derrière lui.
        draw_mini_leaf(vec2(c.x - 0.34 * s, base_y - 0.04 * s), 0.11 * s, -0.6, LEAF_OCHRE, 0.9);
        draw_mini_leaf(vec2(c.x - 0.26 * s, base_y + 0.02 * s), 0.10 * s, 0.4, LEAF_OLIVE, 0.9);

        let spines: [[Vec2; 3]; 7] = std::array::from_fn(|i| {
            let a = PI * (0.94 - 0.56 * i as f32 / 6.0);
            let dir = vec2(a.cos(), -a.sin());
            let on = bc + vec2(dir.x * brx, dir.y * bry);
            let side = vec2(-dir.y, dir.x) * (s * 0.05);
            [on - side, on + side, on + dir * (s * 0.10)]
        });
        for pass in 0..3 {
            let e = [s * 0.042, s * 0.022, 0.0][pass];
            let col = |base: Color| match pass {
                0 => RIM_LIGHT,
                1 => HEDGE_INK,
                _ => base,
            };
            // Patte avant tendue loin devant pour s'étirer.
            let paw = vec2(c.x + (0.26 + 0.07 * stretch) * s, base_y + 0.01 * s);
            draw_ellipse(paw.x, paw.y, 0.075 * s + e, 0.034 * s + e, 0.0, col(HEDGE_INK));
            draw_ellipse(c.x - 0.18 * s, base_y + 0.02 * s, 0.06 * s + e, 0.035 * s + e, 0.0, col(HEDGE_INK));
            for sp in &spines {
                let m = (sp[0] + sp[1] + sp[2]) / 3.0;
                let grow = |p: Vec2| p + (p - m).normalize_or_zero() * e * 1.25;
                draw_triangle(grow(sp[0]), grow(sp[1]), grow(sp[2]), col(HEDGE_SPINE));
            }
            let steps = 14;
            for k in 0..steps {
                let a0 = PI * k as f32 / steps as f32;
                let a1 = PI * (k + 1) as f32 / steps as f32;
                let p0 = bc + vec2(a0.cos() * (brx + e), -a0.sin() * (bry + e));
                let p1 = bc + vec2(a1.cos() * (brx + e), -a1.sin() * (bry + e));
                draw_triangle(vec2(bc.x, bc.y + e), p0, p1, col(HEDGE_BODY));
            }
            draw_ellipse(head.x, head.y, 0.13 * s + e, 0.095 * s + e, 0.0, col(HEDGE_FACE));
            draw_triangle(
                vec2(head.x, head.y - 0.09 * s - e * 0.5),
                vec2(head.x, head.y + 0.09 * s + e * 0.5),
                tip + vec2(e, 0.0),
                col(HEDGE_FACE),
            );
        }
        draw_circle(tip.x, tip.y, 0.034 * s, HEDGE_INK);
        draw_circle(head.x + 0.03 * s, head.y - 0.02 * s, 0.032 * s, HEDGE_INK);
        draw_circle(head.x + 0.04 * s, head.y - 0.03 * s, 0.012 * s, WHITE);
        draw_circle(head.x - 0.01 * s, head.y + 0.035 * s, 0.025 * s, alpha(HEDGE_CHEEK, 0.65));

        // Petit crocus de printemps à droite.
        let fl = vec2(c.x + 0.40 * s, base_y - 0.14 * s);
        draw_line(fl.x, base_y + 0.02 * s, fl.x, fl.y, (0.024 * s).max(1.4), GRASS_DARK);
        for ang in [-0.45f32, 0.0, 0.45] {
            let pf = Xf::new(fl, ang, s);
            let p = pf.p(0.0, -0.055);
            draw_ellipse(p.x, p.y, 0.035 * s, 0.068 * s, ang.to_degrees(), CROCUS_PETAL);
        }
        draw_circle(fl.x, fl.y - 0.03 * s, 0.022 * s, GOLD_BRIGHT);
        return;
    }

    // --- Sommeil sous les feuilles (avec éternuement si `sneeze = Some(age)`) ---
    let sn_k = sneeze.and_then(|age| {
        if !(0.0..SNEEZE_SECS).contains(&age) {
            None
        } else if calm {
            Some(0.42)
        } else {
            Some(age / SNEEZE_SECS)
        }
    });

    // Phase d'éternuement : inspiration (0..0.24), « atchoum ! » (0.24..0.62), retour au calme.
    let (hop, leaf_burst, puff_a) = match sn_k {
        Some(k) if k < 0.24 => (-0.025 * s * (k / 0.24), 0.10 * (k / 0.24), 0.0),
        Some(k) if k < 0.65 => {
            let u = (k - 0.24) / 0.41;
            let b = (u * PI).sin();
            (0.085 * s * b, b, b)
        }
        Some(k) => {
            let u = (k - 0.65) / 0.35;
            (0.0, (1.0 - u) * 0.25, 0.0)
        }
        None => (0.0, 0.0, 0.0),
    };

    let breathe = if sn_k.is_some() { 1.0 } else { 1.0 + 0.035 * (time * 2.2).sin() };
    let bc = vec2(c.x - 0.03 * s, base_y - hop);
    let (brx, bry) = (0.27 * s, 0.22 * s * breathe);
    let head = vec2(c.x + 0.16 * s, base_y - 0.06 * s - hop);
    let tip = vec2(c.x + 0.30 * s, base_y - 0.03 * s - hop);

    // Corps roulé en boule.
    for pass in 0..3 {
        let e = [s * 0.042, s * 0.022, 0.0][pass];
        let col = |base: Color| match pass {
            0 => RIM_LIGHT,
            1 => HEDGE_INK,
            _ => base,
        };
        let steps = 16;
        for k in 0..steps {
            let a0 = PI * k as f32 / steps as f32;
            let a1 = PI * (k + 1) as f32 / steps as f32;
            let p0 = bc + vec2(a0.cos() * (brx + e), -a0.sin() * (bry + e));
            let p1 = bc + vec2(a1.cos() * (brx + e), -a1.sin() * (bry + e));
            draw_triangle(vec2(bc.x, bc.y + e), p0, p1, col(HEDGE_BODY));
        }
        draw_ellipse(head.x, head.y, 0.12 * s + e, 0.09 * s + e, 0.0, col(HEDGE_FACE));
        draw_triangle(
            vec2(head.x, head.y - 0.08 * s - e * 0.4),
            vec2(head.x, head.y + 0.08 * s + e * 0.4),
            tip + vec2(e, 0.0),
            col(HEDGE_FACE),
        );
    }

    // Œil fermé endormi (ou plissé en « > » pendant l'éternuement), museau et joue.
    draw_circle(tip.x, tip.y, 0.034 * s, HEDGE_INK);
    let eye = head + vec2(0.03 * s, -0.015 * s);
    let eth = (0.018 * s).max(1.2);
    if puff_a > 0.15 {
        draw_line(eye.x - 0.025 * s, eye.y - 0.02 * s, eye.x + 0.02 * s, eye.y, eth, HEDGE_INK);
        draw_line(eye.x + 0.02 * s, eye.y, eye.x - 0.025 * s, eye.y + 0.02 * s, eth, HEDGE_INK);
    } else {
        arc_line(eye, 0.032 * s, 0.15, PI - 0.15, 6, eth, HEDGE_INK);
    }
    draw_circle(head.x - 0.01 * s, head.y + 0.035 * s, 0.025 * s, alpha(HEDGE_CHEEK, 0.6));

    // Couverture de 5 feuilles d'automne sur son dos (qui s'envolent un instant à l'éternuement).
    let leaves = [
        (-0.22f32, -0.05f32, 0.13f32, -0.45f32, LEAF_RUSSET, -0.14f32, -0.22f32),
        (-0.08, -0.14, 0.14, 0.18, LEAF_OCHRE, -0.04, -0.32),
        (0.06, -0.11, 0.13, 0.55, LEAF_OLIVE, 0.10, -0.26),
        (-0.15, 0.01, 0.12, 0.30, LEAF_OCHRE, -0.10, -0.14),
        (0.01, -0.01, 0.12, -0.25, LEAF_RUSSET, 0.06, -0.18),
    ];
    for (lx, ly, lr, lrot, lcol, bx, by) in leaves {
        let lp = vec2(bc.x + (lx + bx * leaf_burst) * s, bc.y + (ly + by * leaf_burst) * s);
        draw_mini_leaf(lp, lr * s, lrot + 0.7 * leaf_burst * lx.signum(), lcol, 1.0);
    }

    // Petits souffles visuels : soit le souffle d'éternuement, soit des bulles de sommeil sans lettres (§2.8).
    if puff_a > 0.05 {
        let p0 = tip + vec2(0.05 * s, -0.02 * s);
        for i in 0..3 {
            let rad = (0.06 + 0.045 * i as f32) * s * (0.6 + 0.5 * puff_a);
            arc_line(p0, rad, -0.55, 0.45, 7, (0.018 * s).max(1.2), alpha(STEAM_WHITE, 0.85 * puff_a));
        }
    } else {
        for i in 0..3u32 {
            let u = if calm { 0.25 + 0.28 * i as f32 } else { wrap(time * 0.32 + i as f32 * 0.33) };
            let bp = tip + vec2((0.05 + 0.10 * u) * s, -(0.06 + 0.24 * u) * s);
            let a = (u * PI).sin().max(0.0) * 0.55;
            draw_circle_lines(bp.x, bp.y, (0.020 + 0.022 * u) * s, (0.013 * s).max(1.0), alpha(STEAM_WHITE, a));
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 15. Feu de la Saint-Jean (Sant Joan, 23 juin 21:00 → 24 juin 06:00)
// ---------------------------------------------------------------------------------------------------

/// Feu de joie de la nuit de Sant Joan (bûches croisées, flammes douces sans scintillement et
/// escarbilles montantes), posé sur son centre `c` à l'échelle `s`.
pub fn draw_sant_joan_fire(c: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let time = if calm { 0.0 } else { t };
    let base = vec2(c.x, c.y + 0.26 * s);

    // Halo nocturne chaud autour du foyer (respiration très lente).
    let breath = 1.0 + 0.04 * (time * 1.1).sin();
    draw_circle(c.x, c.y - 0.02 * s, 0.52 * s * breath, alpha(FLAME_MID, 0.14));
    draw_circle(c.x, c.y + 0.04 * s, 0.36 * s * breath, alpha(FLAME_OUTER, 0.16));

    // Ombre et lit de braises sous les bûches.
    draw_ellipse(base.x, base.y + 0.06 * s, 0.38 * s, 0.075 * s, 0.0, SHADOW_SOFT);
    draw_ellipse(base.x, base.y + 0.02 * s, 0.26 * s, 0.06 * s, 0.0, alpha(FLAME_OUTER, 0.72));

    // Bûches croisées en bois chaud.
    let xf = Xf::new(base, 0.0, s);
    for pass in 0..2 {
        let e = if pass == 0 { 0.018 } else { 0.0 };
        let col_a = if pass == 0 { BRONZE_INK } else { WOOD_HANDLE };
        let col_b = if pass == 0 { BRONZE_INK } else { shade(WOOD_HANDLE, 0.82) };
        capsule_xf(&xf, vec2(-0.30, 0.07), vec2(0.26, -0.05), 0.052 + e, col_b);
        capsule_xf(&xf, vec2(-0.26, -0.05), vec2(0.30, 0.07), 0.052 + e, col_a);
        capsule_xf(&xf, vec2(-0.22, 0.08), vec2(0.22, 0.08), 0.046 + e, col_a);
    }
    // Tranche claire au bout d'une bûche.
    circle_xf(&xf, 0.30, 0.07, 0.036, WOOD_LIGHT);
    circle_xf(&xf, -0.30, 0.07, 0.032, WOOD_LIGHT);

    // Trois langues de feu douces et sculptées (ondulation lente < 0,35 Hz, aucun scintillement).
    let tongues = [
        (-0.14f32, 0.13f32, 0.38f32, 0.0f32),
        (0.14, 0.13, 0.36, 2.3),
        (0.0, 0.19, 0.56, 1.1),
    ];
    for (ox, w, h, ph) in tongues {
        let sway = 0.038 * s * (time * 1.7 + ph).sin();
        draw_soft_flame(vec2(base.x + ox * s, base.y - 0.02 * s), w * s, h * s, sway, 1.0);
    }

    // Huit escarbilles dorées qui s'élèvent calmement dans la nuit d'été.
    for i in 0..8u32 {
        let u = if calm { 0.15 + 0.10 * i as f32 } else { wrap(time * 0.32 + rnd(i, 61)) };
        let ex = base.x + (rnd(i, 62) - 0.5) * 0.48 * s + 0.045 * s * (u * TAU + i as f32).sin();
        let ey = base.y - (0.24 + 0.58 * u) * s;
        let a = (u * PI).sin().max(0.0) * 0.90;
        dot(vec2(ex, ey), (0.018 + 0.012 * rnd(i, 63)) * s * (1.0 - 0.35 * u), alpha(FLAME_CORE, a));
    }
}

// ---------------------------------------------------------------------------------------------------
// 16. Étoiles filantes (Perséides, 10–13 août)
// ---------------------------------------------------------------------------------------------------

/// Pluie d'étoiles filantes des Perséides dans la bande supérieure de `view` (strictement hors de la
/// grille ; 4 météores espacés de `0,9 s` → 1,11/s ≤ 3/s WCAG 2.3.1).
pub fn draw_shooting_stars(view: Rect, t: f32, calm: bool) {
    if view.w <= 0.0 || view.h <= 0.0 {
        return;
    }
    let (top_h, sc) = top_sky_band(view);
    let span_w = view.w.min(V_W);
    let left = view.x + (view.w - span_w) * 0.5;

    let draw_meteor = |p0: Vec2, p1: Vec2, k: f32, env: f32| {
        let head = p0.lerp(p1, ease_out(k));
        let tail = p0.lerp(p1, ease_out((k - 0.38).max(0.0)));
        if head.distance_squared(tail) < 1.0 {
            return;
        }
        let d = (head - tail).normalize_or_zero();
        let n = vec2(-d.y, d.x);
        // Subtil voile indigo derrière la traînée pour la lisibilité sur ciels clairs.
        draw_triangle(tail, head + n * (5.5 * sc), head - n * (5.5 * sc), alpha(PI_INK, 0.22 * env));
        draw_triangle(tail, head + n * (4.2 * sc), head - n * (4.2 * sc), alpha(METEOR_ICE, 0.55 * env));
        draw_triangle(tail, head + n * (2.0 * sc), head - n * (2.0 * sc), alpha(METEOR_CORE, 0.95 * env));
        sparkle4(head, 9.5 * sc * env, k * 2.5, alpha(METEOR_CORE, 0.95 * env));
    };

    if calm {
        let static_trails = [
            (0.38f32, 0.14f32, 0.16f32, 0.56f32, 0.72f32),
            (0.76, 0.18, 0.52, 0.62, 0.65),
            (0.92, 0.28, 0.72, 0.72, 0.58),
        ];
        for (x0, y0, x1, y1, k) in static_trails {
            let p0 = vec2(left + span_w * x0, view.y + top_h * y0);
            let p1 = vec2(left + span_w * x1, view.y + top_h * y1);
            draw_meteor(p0, p1, k, 0.92);
        }
        return;
    }

    let ph = t.rem_euclid(METEOR_CYCLE);
    let cycle = (t / METEOR_CYCLE).floor() as i32 as u32;
    let life = 0.78f32;

    for m in 0..4u32 {
        let t0 = m as f32 * (METEOR_CYCLE / 4.0);
        let mut age = ph - t0;
        if age < 0.0 {
            age += METEOR_CYCLE;
        }
        if !(0.0..life).contains(&age) {
            continue;
        }
        let seed = cycle.wrapping_mul(17).wrapping_add(m * 7);
        let x0 = left + span_w * (0.28 + 0.68 * rnd(seed, 71));
        let y0 = view.y + top_h * (0.10 + 0.30 * rnd(seed, 72));
        let ang = 2.48 + 0.24 * (rnd(seed, 74) - 0.5); // vers le bas-gauche (radiant des Perséides)
        // La traînée ne sort pas par la gauche de `view` (une case de l'Almanach).
        let len = ((110.0 + 75.0 * rnd(seed, 73)) * sc).min((x0 - left - 10.0 * sc).max(0.0) / (-ang.cos()).max(0.1));
        let p0 = vec2(x0, y0);
        let p1 = vec2(
            x0 + ang.cos() * len,
            (y0 + ang.sin() * len).min(view.y + top_h - 10.0 * sc),
        );
        let k = age / life;
        let env = (k / 0.14).min(1.0) * ((1.0 - k) / 0.25).min(1.0);
        draw_meteor(p0, p1, k, env);
    }
}

// ---------------------------------------------------------------------------------------------------
// 17. Soleil noir cerclé d'or (Éclipses : 2/8/2027, 26/1/2028, 31/12/2028)
// ---------------------------------------------------------------------------------------------------

/// Soleil noir cerclé d'or avec sa couronne rayonnante et son effet « bague de diamant », centré en
/// `c` de rayon `r` (pour la bande haute, l'accueil ou l'Almanach).
pub fn draw_eclipse(c: Vec2, r: f32, t: f32, calm: bool) {
    if r <= 0.5 {
        return;
    }
    let time = if calm { 0.0 } else { t };

    // Voile de pénombre discret pour détacher la couronne d'or sur les ciels clairs.
    draw_circle(c.x, c.y, r * 2.15, alpha(ECLIPSE_BLACK, 0.12));

    // Halo doré concentrique.
    for (k, a) in [(2.05f32, 0.06f32), (1.60, 0.11), (1.30, 0.20), (1.13, 0.38)] {
        draw_poly(c.x, c.y, 40, r * k, 0.0, alpha(GOLD, a));
    }

    // Seize jets de couronne solaire en lente rotation.
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU + time * 0.04;
        let amp = if i % 2 == 0 { 1.65 } else { 1.38 };
        let len = r * (amp + 0.16 * (time * 0.65 + i as f32 * 1.1).sin());
        let d = vec2(a.cos(), a.sin());
        let side = vec2(-d.y, d.x) * (r * 0.065);
        draw_triangle(c + d * (r * 0.96) - side, c + d * (r * 0.96) + side, c + d * len, alpha(GOLD_BRIGHT, 0.20));
    }

    // Disque noir occultant et anneau d'or vif.
    draw_poly(c.x, c.y, 40, r, 0.0, ECLIPSE_BLACK);
    draw_arc(c.x, c.y, 40, r - (r * 0.035).max(1.0), 0.0, (r * 0.075).max(2.2), 360.0, alpha(GOLD_BRIGHT, 0.96));

    // Effet « bague de diamant » sur le limbe haut-droit (lente respiration, pas de flash).
    let da = -0.76f32;
    let q = c + vec2(da.cos(), da.sin()) * (r + 0.5);
    let tw = 0.84 + 0.16 * (time * 1.6).sin();
    draw_circle(q.x, q.y, r * 0.22 * tw, alpha(GOLD_BRIGHT, 0.36));
    draw_circle(q.x, q.y, r * 0.10 * tw, alpha(ECLIPSE_DIAMOND, 0.96));
    sparkle4(q, r * 0.34 * tw, 0.0, alpha(ECLIPSE_DIAMOND, 0.92));
}

// ---------------------------------------------------------------------------------------------------
// 18. Mouchoir de la Mocadorà avec fruits de massepain (9 octobre)
// ---------------------------------------------------------------------------------------------------

/// Le mouchoir de soie de la *Mocadorà* de Sant Donís (9 octobre) ouvert en losange et garni de
/// petits fruits de massepain brillants, centré en `c` dans un carré de côté `s`.
pub fn draw_mocadora(c: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let time = if calm { 0.0 } else { t };
    let flutter = 0.018 * (time * 1.4).sin();
    let xf = Xf::new(c, 0.0, s);
    let sh = xf.shifted(vec2(0.02, 0.04) * s);

    // Mouchoir de soie déployé en losange souple avec liseré brodé bleu et or.
    let cloth = |tr: &Xf, e: f32, col: Color| {
        let pts = [
            tr.p(0.0, -0.40 - e + flutter),
            tr.p(0.45 + e, 0.02 - flutter),
            tr.p(0.0, 0.42 + e),
            tr.p(-0.45 - e, 0.02 + flutter),
        ];
        fill_convex(&pts, col);
    };

    cloth(&sh, 0.018, SHADOW_SOFT);
    cloth(&xf, 0.022, BRONZE_INK);
    cloth(&xf, 0.0, SILK_GOLD);
    // Intérieur crème + fine bordure bleue valencienne.
    let inner = [xf.p(0.0, -0.34 + flutter), xf.p(0.38, 0.02 - flutter), xf.p(0.0, 0.35), xf.p(-0.38, 0.02 + flutter)];
    fill_convex(&inner, SILK_BLUE);
    let cream = [xf.p(0.0, -0.31 + flutter), xf.p(0.35, 0.02 - flutter), xf.p(0.0, 0.32), xf.p(-0.35, 0.02 + flutter)];
    fill_convex(&cream, SILK_CREAM);

    // Petit nœud de soie noué au sommet.
    for sx in [-1.0f32, 1.0] {
        tri_xf(&xf, (0.0, -0.36 + flutter), (sx * 0.11, -0.45 + flutter), (sx * 0.08, -0.32 + flutter), SILK_BLUE);
    }
    circle_xf(&xf, 0.0, -0.36 + flutter, 0.036, BRONZE_INK);
    circle_xf(&xf, 0.0, -0.36 + flutter, 0.026, SILK_GOLD);

    // Cinq fruits de massepain miniatures au creux du mouchoir :
    // 1. Mandarine / orange (centre-gauche).
    let p_or = xf.p(-0.11, -0.02);
    draw_circle(p_or.x, p_or.y, 0.105 * s, BRONZE_INK);
    draw_circle(p_or.x, p_or.y, 0.090 * s, MARZIPAN_ORANGE);
    draw_circle(p_or.x - 0.028 * s, p_or.y - 0.032 * s, 0.026 * s, alpha(WHITE, 0.62));
    draw_ellipse(p_or.x + 0.04 * s, p_or.y - 0.09 * s, 0.045 * s, 0.022 * s, -24.0, SHAMROCK_MID);

    // 2. Poire en massepain (haut-droit).
    let p_pr = xf.p(0.11, -0.07);
    draw_circle(p_pr.x, p_pr.y + 0.03 * s, 0.082 * s, BRONZE_INK);
    draw_circle(p_pr.x, p_pr.y - 0.04 * s, 0.055 * s, BRONZE_INK);
    draw_circle(p_pr.x, p_pr.y + 0.03 * s, 0.068 * s, MARZIPAN_PEAR);
    draw_circle(p_pr.x, p_pr.y - 0.04 * s, 0.044 * s, MARZIPAN_PEAR);
    draw_line(p_pr.x, p_pr.y - 0.08 * s, p_pr.x + 0.02 * s, p_pr.y - 0.13 * s, (0.016 * s).max(1.2), BRONZE_INK);
    draw_circle(p_pr.x - 0.02 * s, p_pr.y + 0.01 * s, 0.018 * s, alpha(WHITE, 0.58));

    // 3. Figue violette (bas-gauche).
    let p_fg = xf.p(-0.07, 0.13);
    draw_circle(p_fg.x, p_fg.y, 0.078 * s, BRONZE_INK);
    draw_circle(p_fg.x, p_fg.y, 0.065 * s, MARZIPAN_FIG);
    draw_circle(p_fg.x - 0.02 * s, p_fg.y - 0.02 * s, 0.018 * s, alpha(WHITE, 0.5));

    // 4. Citron jaune (droite).
    let p_lm = xf.p(0.14, 0.09);
    draw_ellipse(p_lm.x, p_lm.y, 0.095 * s, 0.068 * s, -22.0, BRONZE_INK);
    draw_ellipse(p_lm.x, p_lm.y, 0.080 * s, 0.054 * s, -22.0, MARZIPAN_LEMON);
    draw_circle(p_lm.x - 0.024 * s, p_lm.y - 0.016 * s, 0.016 * s, alpha(WHITE, 0.65));

    // 5. Fraise de massepain (centre-bas).
    let p_st = xf.p(0.03, 0.14);
    let st_xf = Xf::new(p_st, 0.18, s);
    tri_xf(&st_xf, (-0.068, -0.03), (0.068, -0.03), (0.0, 0.09), BRONZE_INK);
    circle_xf(&st_xf, 0.0, -0.025, 0.064, BRONZE_INK);
    tri_xf(&st_xf, (-0.056, -0.025), (0.056, -0.025), (0.0, 0.076), MARZIPAN_BERRY);
    circle_xf(&st_xf, 0.0, -0.025, 0.052, MARZIPAN_BERRY);
    tri_xf(&st_xf, (-0.045, -0.065), (0.045, -0.065), (0.0, -0.025), SHAMROCK_MID);
    circle_xf(&st_xf, -0.015, 0.005, 0.009, GOLD_BRIGHT);
    circle_xf(&st_xf, 0.018, 0.012, 0.009, GOLD_BRIGHT);
}

// ---------------------------------------------------------------------------------------------------
// 19. Navet de Samhain creusé (31 octobre – 2 novembre)
// ---------------------------------------------------------------------------------------------------

/// Navet celtique de Samhain creusé et éclairé d'une braise douce à l'intérieur, centré en `c` dans
/// un carré de côté `s`. Lueur chaude respirante sans scintillement ; immobile si `calm`.
pub fn draw_samhain_turnip(c: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let time = if calm { 0.0 } else { t };
    let glow = 0.90 + 0.10 * (time * 1.5).sin(); // respiration lente (< 0,25 Hz)
    let xf = Xf::new(c, 0.0, s);

    // Doux halo de lanterne autour du navet.
    draw_circle(c.x, c.y + 0.05 * s, 0.48 * s, alpha(FLAME_MID, 0.15 * glow));
    draw_ellipse(c.x, c.y + 0.42 * s, 0.25 * s, 0.055 * s, 0.0, SHADOW_SOFT);

    // Anse de ficelle arquée au-dessus du chapeau.
    arc_line(c + vec2(0.0, -0.14 * s), 0.26 * s, PI + 0.25, TAU - 0.25, 12, (0.018 * s).max(1.2), alpha(BRONZE_INK, 0.72));

    // Trois feuilles de fane de navet au sommet.
    let fanes = [(-0.08f32, -0.27f32, -0.55f32, 0.16f32), (0.0, -0.30, 0.0, 0.19), (0.08, -0.27, 0.55, 0.16)];
    for (fx, fy, frot, flen) in fanes {
        let lf = Xf::new(xf.p(fx, fy), frot, s);
        let p = lf.p(0.0, -flen * 0.55);
        draw_ellipse(p.x, p.y, 0.052 * s, flen * 0.62 * s, frot.to_degrees(), SHAMROCK_INK);
        draw_ellipse(p.x, p.y, 0.038 * s, flen * 0.50 * s, frot.to_degrees(), SHAMROCK_DARK);
    }

    // Bulbe du navet : épaules pourpres, ventre crème et pointe de racine en bas.
    let turnip_pass = |e: f32, top_c: Color, bot_c: Color| {
        // Racine effilée en bas.
        tri_xf(&xf, (-0.10 - e * 0.4, 0.22), (0.10 + e * 0.4, 0.22), (0.0, 0.44 + e), bot_c);
        // Corps principal arrondi-ovale.
        let body = xf.p(0.0, 0.04);
        draw_ellipse(body.x, body.y, (0.31 + e) * s, (0.28 + e) * s, 0.0, bot_c);
        // Épaules violettes du navet (demi-ellipse supérieure).
        let steps = 14;
        for i in 0..steps {
            let a0 = PI + PI * i as f32 / steps as f32;
            let a1 = PI + PI * (i + 1) as f32 / steps as f32;
            let p0 = xf.p(a0.cos() * (0.31 + e), 0.02 + a0.sin() * (0.26 + e));
            let p1 = xf.p(a1.cos() * (0.31 + e), 0.02 + a1.sin() * (0.26 + e));
            draw_triangle(xf.p(0.0, 0.02), p0, p1, top_c);
        }
    };

    turnip_pass(0.032, alpha(RIM_LIGHT, 0.68), alpha(RIM_LIGHT, 0.68));
    turnip_pass(0.020, TURNIP_INK, TURNIP_INK);
    turnip_pass(0.0, TURNIP_PURPLE, TURNIP_CREAM);

    // Ombrage discret sur la base.
    draw_ellipse(c.x + 0.07 * s, c.y + 0.16 * s, 0.18 * s, 0.11 * s, -12.0, alpha(TURNIP_SHADE, 0.42));

    // Visage sculpté au couteau, illuminé de l'intérieur en or chaud (aucun rouge saturé).
    let inner_col = mix(FLAME_MID, FLAME_CORE, 0.45 * glow);
    // Deux yeux triangulaires un peu malicieux.
    for sx in [-1.0f32, 1.0] {
        tri_xf(&xf, (sx * 0.05, -0.02), (sx * 0.18, -0.05), (sx * 0.12, -0.14), TURNIP_INK);
        tri_xf(&xf, (sx * 0.065, -0.03), (sx * 0.165, -0.052), (sx * 0.118, -0.12), inner_col);
    }
    // Petit nez triangulaire.
    tri_xf(&xf, (-0.03, 0.06), (0.03, 0.06), (0.0, 0.00), TURNIP_INK);
    tri_xf(&xf, (-0.02, 0.052), (0.02, 0.052), (0.0, 0.012), inner_col);

    // Sourire cranté rustique (trois morceaux convexes pour préserver la courbe du sourire).
    let smile_band = |x0: f32, y0: f32, xm: f32, ym_top: f32, ym_bot: f32, col: Color| {
        tri_xf(&xf, (-x0, y0), (-xm, ym_bot), (-xm, ym_top), col);
        fill_convex(&[xf.p(-xm, ym_top), xf.p(xm, ym_top), xf.p(xm, ym_bot), xf.p(-xm, ym_bot)], col);
        tri_xf(&xf, (xm, ym_top), (xm, ym_bot), (x0, y0), col);
    };
    smile_band(0.18, 0.11, 0.085, 0.135, 0.185, TURNIP_INK);
    smile_band(0.155, 0.118, 0.075, 0.142, 0.172, inner_col);
    // Deux petites dents rustiques laissées dans la chair du navet.
    rrect_xf(&xf, -0.046, 0.146, 0.032, 0.026, 0.004, TURNIP_CREAM);
    rrect_xf(&xf, 0.046, 0.146, 0.032, 0.026, 0.004, TURNIP_CREAM);
}

// ---------------------------------------------------------------------------------------------------
// 20. Bougie d'anniversaire sur le logo (30 novembre, défi #366 en 2027)
// ---------------------------------------------------------------------------------------------------

/// Bougie d'anniversaire rayée posée sur `base` (par exemple le milieu du bord supérieur de la
/// petite grille 4×4 du logo `title_logo`, `vec2(V_W * 0.5, 147.0)`), de hauteur totale `s`.
///
/// Flamme chaude et calme (ondulation douce sans scintillement) et trois petites étincelles dorées.
pub fn draw_birthday_candle(base: Vec2, s: f32, t: f32, calm: bool) {
    if s <= 0.0 {
        return;
    }
    let time = if calm { 0.0 } else { t };
    let w = 0.24 * s;
    let body_h = 0.56 * s;
    let top_y = base.y - body_h;
    let ol = (0.024 * s).max(1.4);

    // Petite collerette dorée (porte-bougie) posée sur le logo.
    draw_ellipse(base.x, base.y + 0.01 * s, w * 0.92 + ol, 0.065 * s + ol, 0.0, BRONZE_INK);
    draw_ellipse(base.x, base.y, w * 0.90, 0.058 * s, 0.0, GOLD);
    draw_ellipse(base.x, base.y - 0.01 * s, w * 0.66, 0.036 * s, 0.0, GOLD_BRIGHT);

    // Corps cylindrique de la bougie crème + rayures en spirale festive.
    rrect(base.x - w * 0.5 - ol, top_y - ol, w + 2.0 * ol, body_h + ol, 0.04 * s, BRONZE_INK);
    rrect(base.x - w * 0.5, top_y, w, body_h, 0.035 * s, CANDLE_CREAM);

    // Quatre rayures obliques alternant corail doux et bleu ciel.
    for i in 0..4 {
        let y0 = top_y + body_h * (0.14 + 0.22 * i as f32);
        let y1 = (y0 + body_h * 0.11).min(base.y - 0.02 * s);
        let col = if i % 2 == 0 { CANDLE_STRIPE_A } else { CANDLE_STRIPE_B };
        fill_convex(
            &[
                vec2(base.x - w * 0.48, y0 + 0.04 * s),
                vec2(base.x + w * 0.48, y0 - 0.02 * s),
                vec2(base.x + w * 0.48, y1 - 0.02 * s),
                vec2(base.x - w * 0.48, y1 + 0.04 * s),
            ],
            col,
        );
    }

    // Petite goutte de cire fondue sur le rebord supérieur.
    draw_ellipse(base.x, top_y + 0.01 * s, w * 0.50, 0.032 * s, 0.0, PAPER_WHITE);
    draw_circle(base.x + w * 0.30, top_y + 0.08 * s, 0.036 * s, CANDLE_CREAM);
    draw_line(
        base.x + w * 0.30,
        top_y + 0.01 * s,
        base.x + w * 0.30,
        top_y + 0.08 * s,
        0.055 * s,
        CANDLE_CREAM,
    );

    // Mèche tressée sombre.
    let wick_top = vec2(base.x, top_y - 0.08 * s);
    draw_line(base.x, top_y, wick_top.x, wick_top.y, (0.026 * s).max(1.4), BRONZE_INK);

    // Halo doux et flamme en goutte (sans scintillement).
    let flame_base = wick_top + vec2(0.0, 0.02 * s);
    let sway = 0.035 * s * (time * 1.8).sin();
    let glow = 0.90 + 0.10 * (time * 1.4).cos();
    draw_circle(flame_base.x + sway * 0.4, flame_base.y - 0.16 * s, 0.32 * s * glow, alpha(FLAME_MID, 0.20));
    draw_circle(flame_base.x + sway * 0.4, flame_base.y - 0.16 * s, 0.20 * s * glow, alpha(FLAME_CORE, 0.30));
    draw_soft_flame(flame_base, 0.105 * s, 0.32 * s, sway, 1.0);

    // Trois petites étincelles festives calmes autour de la flamme.
    for (i, (ox, oy, sr)) in [(-0.26f32, -0.22f32, 0.048f32), (0.28, -0.26, 0.052), (0.04, -0.44, 0.042)]
        .into_iter()
        .enumerate()
    {
        let p = flame_base + vec2(ox * s, oy * s);
        let a = if calm { 0.78 } else { 0.48 + 0.42 * (0.5 + 0.5 * (time * 1.5 + i as f32 * 2.1).sin()) };
        sparkle4(p, sr * s, time * 0.4 + i as f32, alpha(GOLD_BRIGHT, a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toutes les durées et fréquences d'éclats respectent le cahier des charges (§2.4 et WCAG 2.3.1).
    #[test]
    fn constantes_et_plafonds() {
        assert!(HEART_SECS <= 1.5);
        assert!(MASCLETA_SECS <= 2.0);
        assert!(FALLA_CREMA_SECS <= 1.5);
        assert!(PI_CIRCLE_SECS <= 1.5);
        assert!(TOUCH_WOOD_SECS <= 1.5);
        assert!(SNEEZE_SECS <= 1.5);

        // Mascletà : 4 bouffées espacées régulièrement sur MASCLETA_SECS → ≤ 3 éclats/s.
        let mascleta_rate = MASCLETA_T0.len() as f32 / MASCLETA_SECS;
        assert!(mascleta_rate <= 3.0, "fréquence mascletà trop élevée : {mascleta_rate}/s");
        for w in MASCLETA_T0.windows(2) {
            assert!(w[1] - w[0] >= 1.0 / 3.0, "écart trop court entre bouffées : {}", w[1] - w[0]);
        }

        // Perséides : 4 météores par cycle METEOR_CYCLE → ≤ 3 éclats/s.
        let meteor_rate = 4.0 / METEOR_CYCLE;
        assert!(meteor_rate <= 3.0, "fréquence étoiles filantes trop élevée : {meteor_rate}/s");
    }

    /// Bande de ciel et emplacements des œufs de Pâques strictement hors du cadre de la grille
    /// (`Rect(14, 206, 692, 692)` en portrait `720 × 1280`).
    #[test]
    fn zones_hors_grille() {
        let view = Rect::new(0.0, 0.0, V_W, V_H);
        let (top_h, sc) = top_sky_band(view);
        assert!(view.y + top_h < 206.0);
        assert!((sc - 1.0).abs() < 1e-6);

        let frame = Rect::new(14.0, 206.0, 692.0, 692.0);
        let egg_r = 28.0;
        for p in easter_egg_spots(view) {
            let outside_y = p.y + egg_r < frame.y || p.y - egg_r > frame.bottom();
            let outside_x = p.x + egg_r < frame.x || p.x - egg_r > frame.right();
            assert!(outside_x || outside_y, "œuf de Pâques empiète sur le cadre : {p:?}");
        }
    }

    /// `closest_pair` retrouve la paire la plus proche et gère les tranches trop courtes.
    #[test]
    fn paire_la_plus_proche() {
        assert_eq!(closest_pair(&[]), None);
        assert_eq!(closest_pair(&[vec2(10.0, 20.0)]), None);
        let pts = [vec2(0.0, 0.0), vec2(100.0, 100.0), vec2(115.0, 108.0), vec2(300.0, 10.0)];
        assert_eq!(closest_pair(&pts), Some((vec2(100.0, 100.0), vec2(115.0, 108.0))));
    }

    /// Le hachage déterministe reste borné dans `[0, 1)`.
    #[test]
    fn hasard_deterministe_borne() {
        for a in 0..120u32 {
            for b in 0..10u32 {
                let v = rnd(a, b);
                assert!((0.0..1.0).contains(&v), "rnd({a}, {b}) = {v}");
                assert_eq!(v, rnd(a, b));
            }
        }
    }
}
