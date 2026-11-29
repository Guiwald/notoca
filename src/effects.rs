#![allow(dead_code)]
//! Les objets à collectionner du Sentier et des modes (verdict §4.3, §4.5, §6.4, §9.7) : les cadres de la
//! grille, les effets de victoire, l'effet de pose « Étincelles », la traînée « comète » du Chrono, et la
//! vignette de chacun pour la Vitrine.
//!
//! Tout est dessiné par le code et rien n'a d'état : chaque fonction reçoit l'instant (ou l'âge de l'effet)
//! et en tire le reste, hasard compris (un hachage des indices). L'appelant garde l'instant de départ.
//! Le coût reste de quelques centaines de triangles par image, pour les téléphones. Les dégradés passent par
//! des sommets colorés (`draw_mesh`), dans le même lot que les autres formes.

use macroquad::prelude::*;

use crate::gfx::*;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;
const FRAC_PI_2: f32 = std::f32::consts::FRAC_PI_2;
const FRAC_PI_4: f32 = std::f32::consts::FRAC_PI_4;

/// Durée maximale d'un effet de victoire (verdict §9.9) : après, il ne dessine plus rien.
pub const VICTORY_SECS: f32 = 1.5;
/// Durée de l'effet de pose « Étincelles ».
pub const SPARKLES_SECS: f32 = 0.5;
/// Âge au-delà duquel un point de la traînée « comète » n'est plus dessiné.
pub const COMET_SECS: f32 = 0.35;

// ---------------------------------------------------------------------------------------------------
// Catalogue
// ---------------------------------------------------------------------------------------------------

/// Cadre de la grille (le Sentier, §4.3). `Plain` est le cadre sombre d'origine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    Plain,
    /// « Bois » : quatre planches chaudes, veinées, coupées d'onglet aux coins.
    Wood,
    /// « Ardoise » : pierre gris sombre, mouchetée, aux coins ébréchés.
    Slate,
    /// « Laiton » : métal dégradé, biseauté, quatre rivets.
    Brass,
    /// « Néon » : cadre noir et tube lumineux qui grésille doucement.
    Neon,
}

impl Frame {
    pub const ALL: [Frame; 5] = [Frame::Plain, Frame::Wood, Frame::Slate, Frame::Brass, Frame::Neon];

    /// Identifiant stable (sauvegarde, Vitrine).
    pub fn id(self) -> &'static str {
        match self {
            Frame::Plain => "cadre:plain",
            Frame::Wood => "cadre:bois",
            Frame::Slate => "cadre:ardoise",
            Frame::Brass => "cadre:laiton",
            Frame::Neon => "cadre:neon",
        }
    }

    /// L'inverse de [`Frame::id`].
    pub fn from_id(id: &str) -> Option<Frame> {
        Frame::ALL.into_iter().find(|f| f.id() == id)
    }
}

/// Effet de victoire (le Sentier §4.3, Lucifer §4.5, Chrono §6.4). `Default` laisse la victoire de
/// l'univers (feuilles ou confettis) et ne dessine rien ici.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Victory {
    Default,
    /// « Kintsugi » : l'or coule le long des frontières.
    Kintsugi,
    /// « Feu d'artifice » : quatre gerbes au-dessus du plateau.
    Fireworks,
    /// « Constellation » : les pièces deviennent des étoiles, reliées dans l'ordre des lignes.
    Constellation,
    /// « Pluie d'étoiles » : de petites étoiles tombent sur le plateau.
    StarRain,
    /// « Photo-finish » : arrêt sur image, flash, pellicule et grain.
    PhotoFinish,
    /// « Aube » : une lueur chaude monte du bas de la grille avec l'étoile du matin.
    Dawn,
}

impl Victory {
    pub const ALL: [Victory; 7] = [
        Victory::Default,
        Victory::Kintsugi,
        Victory::Fireworks,
        Victory::Constellation,
        Victory::StarRain,
        Victory::PhotoFinish,
        Victory::Dawn,
    ];

    /// Identifiant stable (sauvegarde, Vitrine).
    pub fn id(self) -> &'static str {
        match self {
            Victory::Default => "fx:default",
            Victory::Kintsugi => "fx:kintsugi",
            Victory::Fireworks => "fx:feu",
            Victory::Constellation => "fx:constellation",
            Victory::StarRain => "fx:pluie",
            Victory::PhotoFinish => "fx:photo",
            Victory::Dawn => "fx:aube",
        }
    }

    /// L'inverse de [`Victory::id`].
    pub fn from_id(id: &str) -> Option<Victory> {
        Victory::ALL.into_iter().find(|v| v.id() == id)
    }
}

// ---------------------------------------------------------------------------------------------------
// Outils
// ---------------------------------------------------------------------------------------------------

/// Hasard sans état : deux entiers hachés en une valeur de [0, 1). Calcul en `u32`, identique sur le web
/// (wasm32) et sur Android.
fn rnd(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x68E3_1DA4;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x >> 8) as f32 / 16_777_216.0
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Extinction des effets de victoire : 1, puis 0 sur les 0,3 dernières secondes.
fn out_fade(age: f32) -> f32 {
    ((VICTORY_SECS - age) / 0.3).clamp(0.0, 1.0)
}

/// La lumière vient d'en haut à gauche : +1 pour une face tournée vers elle, −1 à l'opposé.
fn light(n: Vec2) -> f32 {
    -(n.x * 0.6 + n.y * 0.8)
}

/// Petit disque peu coûteux (8 côtés au lieu de 20).
fn dot(p: Vec2, r: f32, col: Color) {
    draw_poly(p.x, p.y, 8, r, 0.0, col);
}

/// Étincelle à quatre branches (un losange creusé), de rayon `r`, tournée de `rot`.
fn sparkle4(c: Vec2, r: f32, rot: f32, col: Color) {
    if r <= 0.2 || col.a <= 0.0 {
        return;
    }
    let pts: [Vec2; 8] = std::array::from_fn(|k| {
        let a = rot + k as f32 * FRAC_PI_4;
        c + vec2(a.cos(), a.sin()) * if k % 2 == 0 { r } else { r * 0.28 }
    });
    for k in 0..8 {
        draw_triangle(c, pts[k], pts[(k + 1) % 8], col);
    }
}

/// Étoile à cinq branches tournée de `rot`.
fn star5(c: Vec2, r: f32, rot: f32, col: Color) {
    if r <= 0.2 || col.a <= 0.0 {
        return;
    }
    let pts: [Vec2; 10] = std::array::from_fn(|k| {
        let a = rot - FRAC_PI_2 + k as f32 * PI / 5.0;
        c + vec2(a.cos(), a.sin()) * if k % 2 == 0 { r } else { r * 0.45 }
    });
    for k in 0..10 {
        draw_triangle(c, pts[k], pts[(k + 1) % 10], col);
    }
}

/// Voile sombre sur le plateau (pour que les lumières ressortent sur les couleurs des régions).
fn veil(r: Rect, a: f32) {
    if a > 0.0 {
        rrect(r.x, r.y, r.w, r.h, 20.0, Color::new(0.03, 0.04, 0.12, a));
    }
}

fn cell_center(r: Rect, n: usize, i: usize) -> Vec2 {
    let s = r.w / n as f32;
    vec2(r.x + ((i % n) as f32 + 0.5) * s, r.y + ((i / n) as f32 + 0.5) * s)
}

/// Tampon de triangles colorés sommet par sommet (les dégradés), dessiné d'un coup par [`Tris::flush`].
/// Il se vide de lui-même avant de dépasser la taille d'un appel de dessin de macroquad (5 000 indices).
struct Tris {
    v: Vec<Vertex>,
    i: Vec<u16>,
}

const MAX_INDICES: usize = 4800;

impl Tris {
    fn new() -> Tris {
        Tris { v: Vec::with_capacity(256), i: Vec::with_capacity(384) }
    }

    fn quad(&mut self, p: [Vec2; 4], c: [Color; 4]) {
        if self.i.len() + 6 > MAX_INDICES {
            self.flush();
        }
        let b = self.v.len() as u16;
        for k in 0..4 {
            self.v.push(Vertex::new(p[k].x, p[k].y, 0.0, 0.0, 0.0, c[k]));
        }
        self.i.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }

    fn tri(&mut self, p: [Vec2; 3], c: [Color; 3]) {
        if self.i.len() + 3 > MAX_INDICES {
            self.flush();
        }
        let b = self.v.len() as u16;
        for k in 0..3 {
            self.v.push(Vertex::new(p[k].x, p[k].y, 0.0, 0.0, 0.0, c[k]));
        }
        self.i.extend_from_slice(&[b, b + 1, b + 2]);
    }

    fn flush(&mut self) {
        if self.i.is_empty() {
            return;
        }
        let mesh = Mesh { vertices: std::mem::take(&mut self.v), indices: std::mem::take(&mut self.i), texture: None };
        draw_mesh(&mesh);
    }
}

/// Pas d'un quart d'arrondi (pair : le point du milieu est la diagonale du coin).
const ARC: usize = 6;

/// Les centres des quatre arrondis d'un rectangle arrondi, rentrés de `inset` dans `r` : haut-gauche,
/// haut-droit, bas-droit, bas-gauche.
fn corners(r: Rect, inset: f32) -> [Vec2; 4] {
    let (x0, y0, x1, y1) = (r.x + inset, r.y + inset, r.right() - inset, r.bottom() - inset);
    [vec2(x0, y0), vec2(x1, y0), vec2(x1, y1), vec2(x0, y1)]
}

/// Normale extérieure de chaque côté : haut, droite, bas, gauche (le côté `k` va du coin `k` au coin `k+1`).
const SIDE_N: [Vec2; 4] = [vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0)];

/// Le squelette d'un contour arrondi, dans le sens des aiguilles d'une montre depuis le coin haut-gauche :
/// pour chaque point, le centre de son arrondi et la normale extérieure. Le point `c + n * rayon` est sur le
/// contour de ce rayon ; deux contours tirés du même squelette sont concentriques, et les quads entre eux
/// ne se chevauchent pas (pas de double transparence aux jointures). Chaque coin fait `ARC` pas, chaque côté
/// droit `edge` morceaux (pour les dégradés le long des côtés). Le coin `k` commence à l'indice
/// `k * (ARC + edge)`, sa diagonale est `ARC / 2` plus loin.
fn spine(r: Rect, inset: f32, edge: usize) -> Vec<(Vec2, Vec2)> {
    let c = corners(r, inset);
    let edge = edge.max(1);
    let mut out = Vec::with_capacity(4 * (ARC + edge));
    for k in 0..4 {
        let a0 = PI + k as f32 * FRAC_PI_2;
        for j in 0..=ARC {
            let a = a0 + FRAC_PI_2 * j as f32 / ARC as f32;
            out.push((c[k], vec2(a.cos(), a.sin())));
        }
        for j in 1..edge {
            out.push((c[k].lerp(c[(k + 1) % 4], j as f32 / edge as f32), SIDE_N[k]));
        }
    }
    out
}

/// Bande entre les contours de rayons `ra` (intérieur) et `rb` (extérieur), sur `segs` pas du squelette à
/// partir de `from` (le tour complet : `from = 0`, `segs = sp.len()`). La couleur est donnée par sommet :
/// `f(position, normale, rayon)`.
fn band(tr: &mut Tris, sp: &[(Vec2, Vec2)], from: usize, segs: usize, ra: f32, rb: f32, f: impl Fn(Vec2, Vec2, f32) -> Color) {
    let len = sp.len();
    for j in 0..segs {
        let (c0, n0) = sp[(from + j) % len];
        let (c1, n1) = sp[(from + j + 1) % len];
        let p = [c0 + n0 * ra, c0 + n0 * rb, c1 + n1 * rb, c1 + n1 * ra];
        tr.quad(p, [f(p[0], n0, ra), f(p[1], n0, rb), f(p[2], n1, rb), f(p[3], n1, ra)]);
    }
}

/// Un point du côté droit `k` (entre les centres des arrondis), à la fraction `u` de sa longueur et au rayon
/// `rr` (même repère que [`spine`]).
fn side_pt(r: Rect, inset: f32, k: usize, u: f32, rr: f32) -> Vec2 {
    let c = corners(r, inset);
    c[k].lerp(c[(k + 1) % 4], u) + SIDE_N[k] * rr
}

/// Rectangle arrondi plein, en dégradé vertical.
fn grad_rrect(r: Rect, rad: f32, top: Color, bottom: Color) {
    let sp = spine(r, rad, 2);
    let col = |p: Vec2| mix(top, bottom, ((p.y - r.y) / r.h).clamp(0.0, 1.0));
    let ctr = r.center();
    let mut tr = Tris::new();
    for j in 0..sp.len() {
        let (c0, n0) = sp[j];
        let (c1, n1) = sp[(j + 1) % sp.len()];
        let (a, b) = (c0 + n0 * rad, c1 + n1 * rad);
        tr.tri([ctr, a, b], [col(ctr), col(a), col(b)]);
    }
    tr.flush();
}

// ---------------------------------------------------------------------------------------------------
// Cadres
// ---------------------------------------------------------------------------------------------------

/// Le tube du cadre « Néon ».
const NEON: Color = rgb(255, 84, 178);

/// Dessine le cadre de la grille `r`, à la place de `rrect(r.x - 10, r.y - 10, r.w + 20, r.h + 20, 22, border)`
/// (même emprise, mêmes coins). À appeler avant les cases, comme le cadre d'origine : les cases recouvrent
/// l'intérieur. Un liseré de 3 px dans la couleur `border` borde toujours la grille, si bien que les cases du
/// bord gardent le même contraste qu'avec le cadre sombre ; la matière occupe les 7 px extérieurs (5 px aux
/// diagonales des coins). Seul le Néon dépend de `t` (son grésillement) ; son halo déborde d'environ 7 px
/// vers l'extérieur.
pub fn draw_frame(kind: Frame, r: Rect, border: Color, t: f32) {
    frame_at(kind, r, 10.0, 22.0, border, flicker(t), true);
}

/// Intensité du néon : une respiration lente, et de loin en loin une brève baisse (1/12 s, toutes les
/// quatre secondes environ).
fn flicker(t: f32) -> f32 {
    let slow = 0.94 + 0.04 * (t * 1.9).sin() + 0.02 * (t * 7.3).sin();
    let step = (t * 12.0).floor() as i32 as u32;
    if rnd(step, 31) < 0.02 {
        slow * 0.72
    } else {
        slow
    }
}

/// Le cadre à toute échelle : une bande de `w` autour de `r`, aux coins extérieurs de rayon `rad` (≥ `w`).
/// `glow` est l'intensité du néon ; `fine` choisit le détail (grille du jeu ou vignette).
fn frame_at(kind: Frame, r: Rect, w: f32, rad: f32, border: Color, glow: f32, fine: bool) {
    if kind == Frame::Plain {
        rrect(r.x - w, r.y - w, r.w + 2.0 * w, r.h + 2.0 * w, rad, border);
        return;
    }
    let sc = w / 10.0;
    // Les arrondis sont centrés à `ci` à l'intérieur de `r` ; le rayon `ci + o` est à la distance `o` de `r`.
    let ci = (rad - w).max(0.0);
    let lip = 0.3 * w;
    let (ra, rb) = (ci + lip, ci + w);
    // Le liseré a son propre arrondi, plus serré (`rl`), pour couvrir le coin carré du plateau, que play.rs
    // arrondit en `border` après le cadre ; sinon ce coin mordrait de 2 px dans la matière. Aux diagonales,
    // la matière commence donc à `diag_in` (du centre de son arrondi) au lieu de `ra`.
    let rl = 3.2 * lip;
    let li = rl - lip;
    let diag_in = (ci - li) * std::f32::consts::SQRT_2 + rl;
    match kind {
        Frame::Wood => wood(r, ci, ra, rb, sc, fine),
        Frame::Slate => slate(r, w, ci, ra, rb, sc, fine),
        Frame::Brass => brass(r, ci, ra, rb, diag_in, sc, fine),
        _ => neon(r, ci, ra, rb, sc, border, glow),
    }
    // Le liseré, posé en dernier : il recouvre ce qui déborde vers la grille et rejoint ses coins sombres.
    let sp = spine(r, li, 1);
    let mut tr = Tris::new();
    band(&mut tr, &sp, 0, sp.len(), (li - 0.2 * w).max(0.0), rl, |_, _, _| border);
    tr.flush();
}

fn wood(r: Rect, ci: f32, ra: f32, rb: f32, sc: f32, fine: bool) {
    const TONES: [Color; 4] = [rgb(186, 128, 76), rgb(172, 114, 66), rgb(160, 104, 59), rgb(178, 120, 70)];
    let edge = 2;
    let sp = spine(r, ci, edge);
    let per = ARC + edge;
    let mut tr = Tris::new();
    // Quatre planches, de la diagonale d'un coin à la suivante (coupe d'onglet), chacune son ton : plus
    // claire vers le bord extérieur (planche bombée), plus claire en haut et à gauche (lumière).
    for k in 0..4 {
        let (tone, lit) = (TONES[k], light(SIDE_N[k]));
        band(&mut tr, &sp, k * per + ARC / 2, per, ra, rb, |_, _, rr| {
            let d = (rr - ra) / (rb - ra);
            shade(tone, 0.86 + 0.16 * d + 0.09 * lit)
        });
    }
    // Arête extérieure : un filet clair côté lumière, sombre à l'opposé.
    band(&mut tr, &sp, 0, sp.len(), rb - 0.9 * sc, rb, |_, n, _| {
        let l = light(n);
        if l >= 0.0 {
            Color::new(1.0, 0.94, 0.82, 0.3 * l)
        } else {
            Color::new(0.2, 0.1, 0.03, -0.35 * l)
        }
    });
    // Ombre au pied du liseré.
    let sh = 1.4 * sc;
    band(&mut tr, &sp, 0, sp.len(), ra, ra + sh, |_, _, rr| Color::new(0.16, 0.08, 0.02, 0.4 * (1.0 - (rr - ra) / sh)));
    tr.flush();
    // Les veines : trois par planche, ondulées, interrompues çà et là.
    let samples = if fine { 28 } else { 6 };
    for k in 0..4 {
        for g in 0..3u32 {
            let seed = k as u32 * 3 + g;
            let base = ra + (rb - ra) * (0.24 + 0.27 * g as f32);
            let ph = rnd(seed, 1) * TAU;
            let col = Color::new(0.4, 0.24, 0.12, 0.4 + 0.22 * rnd(seed, 2));
            // Un peu au-delà des centres des arrondis, sans sortir de la bande ni passer l'onglet.
            let len = if k % 2 == 0 { r.w - 2.0 * ci } else { r.h - 2.0 * ci };
            let (u0, u1) = (-(1.0 + 3.0 * rnd(seed, 3)) * sc / len, 1.0 + (1.0 + 3.0 * rnd(seed, 4)) * sc / len);
            let at = |j: usize| {
                let u = u0 + (u1 - u0) * j as f32 / samples as f32;
                side_pt(r, ci, k, u, base + 0.35 * sc * (j as f32 * 0.8 + ph).sin())
            };
            for j in 0..samples {
                if rnd(seed * 97 + j as u32, 5) < 0.2 {
                    continue;
                }
                let (a, b) = (at(j), at(j + 1));
                draw_line(a.x, a.y, b.x, b.y, 1.0 * sc, col);
            }
        }
    }
    // Un nœud sur deux des planches.
    for k in [0usize, 3] {
        let seed = 40 + k as u32;
        let p = side_pt(r, ci, k, 0.2 + 0.6 * rnd(seed, 6), (ra + rb) * 0.5);
        let rot = if k % 2 == 0 { 0.0 } else { 90.0 };
        draw_ellipse(p.x, p.y, 2.6 * sc, 1.3 * sc, rot, Color::new(0.33, 0.19, 0.09, 0.55));
        draw_ellipse(p.x, p.y, 1.2 * sc, 0.6 * sc, rot, Color::new(0.55, 0.34, 0.18, 0.8));
    }
    // Les joints d'onglet.
    for k in 0..4 {
        let (c, n) = sp[k * per + ARC / 2];
        let (a, b) = (c + n * ra, c + n * rb);
        draw_line(a.x, a.y, b.x, b.y, 1.1 * sc, Color::new(0.28, 0.15, 0.06, 0.75));
    }
}

fn slate(r: Rect, w: f32, ci: f32, ra: f32, rb: f32, sc: f32, fine: bool) {
    let base = rgb(82, 88, 97);
    let sp = spine(r, ci, if fine { 6 } else { 2 });
    let mut tr = Tris::new();
    // Pierre mate : un peu plus claire en haut à gauche, l'arête extérieure adoucie côté lumière.
    band(&mut tr, &sp, 0, sp.len(), ra, rb, |p, n, rr| {
        let q = ((p.x - r.x) + (p.y - r.y)) / (r.w + r.h);
        let d = (rr - ra) / (rb - ra);
        shade(base, 1.0 + 0.12 * (0.5 - q) + 0.12 * d * light(n))
    });
    band(&mut tr, &sp, 0, sp.len(), rb - 0.8 * sc, rb, |_, n, _| {
        let l = light(n);
        if l >= 0.0 {
            Color::new(0.85, 0.88, 0.92, 0.22 * l)
        } else {
            Color::new(0.0, 0.0, 0.02, -0.3 * l)
        }
    });
    tr.flush();
    // Les feuillets de l'ardoise : deux filets pâles, partiels, par côté.
    for k in 0..4 {
        for g in 0..2u32 {
            let seed = 60 + k as u32 * 2 + g;
            let rr = ra + (rb - ra) * (0.35 + 0.3 * g as f32);
            let u0 = 0.04 + 0.3 * rnd(seed, 1);
            let u1 = (u0 + 0.3 + 0.4 * rnd(seed, 2)).min(0.97);
            let (a, b) = (side_pt(r, ci, k, u0, rr), side_pt(r, ci, k, u1, rr));
            draw_line(a.x, a.y, b.x, b.y, 0.7 * sc, Color::new(0.8, 0.84, 0.9, 0.07));
        }
    }
    // Les mouchetures.
    let count = ((2.0 * (r.w + r.h) / (w * 3.0)) as usize).clamp(8, 120);
    for i in 0..count as u32 {
        let k = (i % 4) as usize;
        let rr = ra + 0.6 * sc + (rb - ra - 1.2 * sc) * rnd(i, 12);
        let p = side_pt(r, ci, k, 0.02 + 0.96 * rnd(i, 11), rr);
        let sz = (0.7 + 0.9 * rnd(i, 13)) * sc;
        let col = if rnd(i, 14) < 0.55 {
            Color::new(0.78, 0.81, 0.86, 0.18 + 0.2 * rnd(i, 15))
        } else {
            Color::new(0.07, 0.08, 0.1, 0.28 + 0.2 * rnd(i, 15))
        };
        draw_rectangle(p.x - sz * 0.5, p.y - sz * 0.5, sz, sz, col);
    }
    // Trois coins ébréchés : une facette claire de pierre fraîche, creusée vers l'intérieur.
    let cs = corners(r, ci);
    let mut tr = Tris::new();
    let mut edges = Vec::with_capacity(6);
    for k in [0usize, 1, 3] {
        let seed = 80 + k as u32;
        let a = PI + k as f32 * FRAC_PI_2 + FRAC_PI_4 + (rnd(seed, 1) - 0.5) * 0.5;
        let span = 0.22 + 0.1 * rnd(seed, 2);
        let dir = |a: f32| vec2(a.cos(), a.sin());
        let o1 = cs[k] + dir(a - span) * rb;
        let o2 = cs[k] + dir(a + span) * rb;
        let inner = cs[k] + dir(a + (rnd(seed, 3) - 0.5) * span) * (rb - (2.6 + 1.2 * rnd(seed, 4)) * sc);
        let fresh = rgb(160, 166, 175);
        tr.tri([o1, o2, inner], [fresh, shade(fresh, 1.08), shade(base, 0.72)]);
        edges.push((o1, inner));
        edges.push((inner, o2));
    }
    tr.flush();
    for (a, b) in edges {
        draw_line(a.x, a.y, b.x, b.y, 0.6 * sc, Color::new(0.1, 0.11, 0.13, 0.55));
    }
}

fn brass(r: Rect, ci: f32, ra: f32, rb: f32, diag_in: f32, sc: f32, fine: bool) {
    let (dark, bright) = (rgb(138, 98, 38), rgb(240, 206, 120));
    // Le reflet du métal : des bandes larges, en biais, le long du cadre.
    let metal = |p: Vec2| {
        let q = ((p.x - r.x) + 0.6 * (p.y - r.y)) / (r.w + 0.6 * r.h);
        mix(dark, bright, 0.3 + 0.55 * (0.5 + 0.5 * (q * TAU * 2.0 + 0.8).cos()))
    };
    let edge = if fine { 12 } else { 3 };
    let sp = spine(r, ci, edge);
    let len = sp.len();
    let mid = (ra + rb) * 0.5;
    let mut tr = Tris::new();
    // Biseau en toit : la pente extérieure prend la lumière en haut à gauche, la pente intérieure à l'opposé.
    band(&mut tr, &sp, 0, len, mid, rb, |p, n, rr| shade(metal(p), 1.0 + 0.4 * (rr - mid) / (rb - mid) * light(n)));
    band(&mut tr, &sp, 0, len, ra, mid, |p, n, rr| shade(metal(p), 1.0 - 0.4 * (mid - rr) / (mid - ra) * light(n)));
    // Arête vive au sommet du biseau, et un trait sombre au bord.
    band(&mut tr, &sp, 0, len, mid - 0.45 * sc, mid + 0.45 * sc, |_, _, _| Color::new(1.0, 0.96, 0.8, 0.45));
    band(&mut tr, &sp, 0, len, rb - 0.7 * sc, rb, |_, _, _| Color::new(0.25, 0.16, 0.04, 0.45));
    tr.flush();
    // Quatre rivets, aux diagonales des coins, au milieu de ce que le liseré laisse voir.
    let per = ARC + edge;
    let rv = (2.4 * sc).min((rb - diag_in) * 0.45);
    for k in 0..4 {
        let (c, n) = sp[k * per + ARC / 2];
        let p = c + n * (diag_in + rb) * 0.5;
        draw_circle(p.x + 0.5 * sc, p.y + 0.7 * sc, rv * 1.05, Color::new(0.2, 0.12, 0.02, 0.5));
        draw_circle(p.x, p.y, rv, shade(metal(p), 0.82));
        draw_circle(p.x - 0.35 * rv, p.y - 0.35 * rv, rv * 0.45, Color::new(1.0, 0.97, 0.84, 0.85));
    }
}

fn neon(r: Rect, ci: f32, ra: f32, rb: f32, sc: f32, border: Color, k: f32) {
    let sp = spine(r, ci, 1);
    let len = sp.len();
    // Le tube, un peu vers l'extérieur : aux coins, le liseré mord sur l'intérieur de la bande.
    let mid = ra + 0.6 * (rb - ra);
    let hw = 1.25 * sc;
    let base = mix(border, BLACK, 0.4);
    let mut tr = Tris::new();
    // Le cadre noir mat, à peine éclairé sur l'arête.
    band(&mut tr, &sp, 0, len, ra, rb, |_, n, rr| shade(base, 1.0 + 0.12 * light(n).max(0.0) * (rr - ra) / (rb - ra)));
    // Les halos, en couches translucides : vers l'intérieur sur le cadre, vers l'extérieur sur le fond.
    band(&mut tr, &sp, 0, len, ra, mid, |_, _, rr| alpha(NEON, 0.35 * k * ((rr - ra) / (mid - ra)).powi(2)));
    let (h1, h2) = (10.0 * sc, 3.5 * sc);
    band(&mut tr, &sp, 0, len, mid, mid + h1, |_, _, rr| alpha(NEON, 0.28 * k * (1.0 - (rr - mid) / h1).powi(2)));
    band(&mut tr, &sp, 0, len, mid, mid + h2, |_, _, rr| alpha(NEON, 0.35 * k * (1.0 - (rr - mid) / h2)));
    // Le tube : bords saturés, cœur presque blanc.
    let core = mix(NEON, WHITE, 0.62);
    band(&mut tr, &sp, 0, len, mid - hw, mid, |_, _, rr| alpha(mix(NEON, core, (rr - mid + hw) / hw), k));
    band(&mut tr, &sp, 0, len, mid, mid + hw, |_, _, rr| alpha(mix(core, NEON, (rr - mid) / hw), k));
    tr.flush();
}

// ---------------------------------------------------------------------------------------------------
// Victoire
// ---------------------------------------------------------------------------------------------------

const GOLD: Color = rgb(222, 172, 60);
const PALE_GOLD: Color = rgb(255, 240, 178);

/// Dessine l'effet de victoire sur le plateau `r` (n×n cases), `age` secondes après la victoire ; rien
/// avant 0 ni après [`VICTORY_SECS`]. `regions` : la région de chaque case, ligne par ligne
/// (`board.g.region_of`) ; `stars` : les cases de la solution, dans n'importe quel ordre. À dessiner
/// par-dessus le plateau et ses pièces.
pub fn draw_victory(kind: Victory, r: Rect, n: usize, regions: &[u8], stars: &[usize], age: f32) {
    if n == 0 || !(0.0..VICTORY_SECS).contains(&age) {
        return;
    }
    match kind {
        Victory::Default => {}
        Victory::Kintsugi => {
            if regions.len() >= n * n {
                kintsugi(r, n, regions, age);
            }
        }
        Victory::Fireworks => fireworks(r, age),
        Victory::Constellation => constellation(r, n, stars, age),
        Victory::StarRain => star_rain(r, age),
        Victory::PhotoFinish => photo_finish(r, age),
        Victory::Dawn => dawn(r, age),
    }
}

/// L'or coule le long des frontières, de gauche à droite (un front en biais), puis un reflet le parcourt.
fn kintsugi(r: Rect, n: usize, regions: &[u8], age: f32) {
    let s = r.w / n as f32;
    // Les frontières exactes du plateau (play.rs) : même épaisseur, même débord aux bouts.
    let th = (s * 0.055).max(3.0);
    let span = r.w * 1.35;
    let val = |p: Vec2| ((p.x - r.x) + 0.35 * (p.y - r.y)) / span;
    let front = (age / 0.85).min(1.0) * 1.1 - 0.05;
    let sheen = (age - 0.7) / 0.6 * 1.4 - 0.2;
    let fade = out_fade(age);
    let mut segs: Vec<(Vec2, Vec2)> = Vec::with_capacity(2 * n * n);
    for row in 0..n {
        for c in 0..n {
            let i = row * n + c;
            let (x, y) = (r.x + c as f32 * s, r.y + row as f32 * s);
            if c + 1 < n && regions[i] != regions[i + 1] {
                segs.push((vec2(x + s, y - th * 0.5), vec2(x + s, y + s + th * 0.5)));
            }
            if row + 1 < n && regions[i] != regions[i + n] {
                segs.push((vec2(x - th * 0.5, y + s), vec2(x + s + th * 0.5, y + s)));
            }
        }
    }
    // L'or ne déborde pas sur le cadre (le débord des traits sombres s'y fond, pas celui de l'or).
    let clamp = |p: Vec2| vec2(p.x.clamp(r.x, r.right()), p.y.clamp(r.y, r.bottom()));
    for sg in segs.iter_mut() {
        *sg = (clamp(sg.0), clamp(sg.1));
    }
    // La part déjà coulée de chaque trait, son reflet, et s'il coule encore.
    let vis: Vec<(usize, Vec2, Vec2, f32, bool)> = segs
        .iter()
        .enumerate()
        .filter_map(|(j, &(a, b))| {
            let (va, vb) = (val(a), val(b));
            let f = ((front - va) / (vb - va).max(1e-4)).clamp(0.0, 1.0);
            if f <= 0.0 {
                return None;
            }
            let e = a.lerp(b, f);
            let m = (va + val(e)) * 0.5;
            Some((j, a, e, (-((m - sheen) / 0.07).powi(2)).exp(), f < 1.0))
        })
        .collect();
    // Par passes, pour que le bord sombre d'un trait ne mange pas l'or du voisin aux croisements.
    let deep = Color::new(0.55, 0.38, 0.1, fade);
    for &(_, a, e, _, _) in &vis {
        draw_line(a.x, a.y, e.x, e.y, th * 1.2, deep);
    }
    for &(_, a, e, w, _) in &vis {
        draw_line(a.x, a.y, e.x, e.y, th * 0.8, alpha(mix(GOLD, PALE_GOLD, w), fade));
    }
    for &(j, a, e, w, growing) in &vis {
        if growing {
            // La goutte d'or en tête du trait.
            dot(e, th * 1.7, alpha(GOLD, 0.25 * fade));
            dot(e, th * 0.7, alpha(PALE_GOLD, fade));
        } else if w > 0.2 && rnd(j as u32, 41) < 0.12 {
            sparkle4(a.lerp(e, 0.5), th * 2.4 * w, FRAC_PI_4 * 0.5, alpha(WHITE, w * fade));
        }
    }
}

/// Quatre gerbes au-dessus du plateau, à 0,22 s d'écart, sur un léger voile de nuit.
fn fireworks(r: Rect, age: f32) {
    const SPOTS: [(f32, f32); 4] = [(0.3, 0.26), (0.72, 0.18), (0.52, 0.46), (0.22, 0.6)];
    const COLS: [Color; 4] = [rgb(255, 214, 102), rgb(255, 120, 176), rgb(120, 222, 255), rgb(176, 255, 140)];
    veil(r, 0.4 * (age / 0.2).min(1.0) * out_fade(age));
    let life = 0.72;
    for b in 0..4u32 {
        let tb = age - (0.06 + b as f32 * 0.22);
        if !(0.0..life).contains(&tb) {
            continue;
        }
        let k = tb / life;
        let (fx, fy) = SPOTS[b as usize];
        let c = vec2(r.x + r.w * (fx + 0.06 * (rnd(b, 0) - 0.5)), r.y + r.h * (fy + 0.06 * (rnd(b, 1) - 0.5)));
        let col = COLS[b as usize];
        let radius = r.w * (0.18 + 0.06 * rnd(b, 2));
        // L'éclair du départ.
        if tb < 0.12 {
            let f = tb / 0.12;
            draw_circle(c.x, c.y, radius * 0.3 * f, Color::new(1.0, 1.0, 0.95, 0.65 * (1.0 - f)));
        }
        let count = 20u32;
        for p in 0..count {
            let seed = b * 31 + p;
            let a = p as f32 / count as f32 * TAU + 0.2 * rnd(seed, 3);
            let sp = 0.72 + 0.28 * rnd(seed, 4);
            let dir = vec2(a.cos(), a.sin());
            let pos = |tt: f32| c + dir * radius * sp * ease_out(tt) + vec2(0.0, r.h * 0.1 * tt * tt);
            let (head, tail) = (pos(k), pos((k - 0.2).max(0.0)));
            // Les étincelles crépitent en fin de course.
            let crackle = if k > 0.6 { 0.45 + 0.55 * rnd(seed, (age * 24.0) as u32) } else { 1.0 };
            let a = (1.0 - k).powf(0.7) * crackle;
            draw_line(tail.x, tail.y, head.x, head.y, 3.0, alpha(mix(col, WHITE, 0.2), 0.9 * a));
            dot(head, 2.8, alpha(mix(col, WHITE, 0.55), a));
        }
    }
}

/// Les pièces deviennent des étoiles, une à une dans l'ordre des lignes, reliées par un fil de lumière.
fn constellation(r: Rect, n: usize, stars: &[usize], age: f32) {
    let s = r.w / n as f32;
    let mut pts: Vec<usize> = stars.iter().copied().filter(|&i| i < n * n).collect();
    pts.sort_unstable();
    pts.dedup();
    let fade = out_fade(age);
    let a = (age / 0.25).min(1.0) * fade;
    veil(r, 0.6 * a);
    // Une poussière d'étoiles qui scintille sur le voile.
    for k in 0..24u32 {
        let p = vec2(r.x + r.w * rnd(k, 1), r.y + r.h * rnd(k, 2));
        let tw = 0.5 + 0.5 * (age * 7.0 + k as f32 * 1.7).sin();
        dot(p, 1.2 + rnd(k, 3), Color::new(0.85, 0.9, 1.0, 0.5 * tw * a));
    }
    let m = pts.len();
    if m == 0 {
        return;
    }
    let t_of = |i: usize| 0.15 + 0.7 * i as f32 / (m - 1).max(1) as f32;
    let line = Color::new(0.78, 0.86, 1.0, 0.8 * fade);
    for i in 0..m.saturating_sub(1) {
        let g = ((age - t_of(i)) / (t_of(i + 1) - t_of(i))).clamp(0.0, 1.0);
        if g > 0.0 {
            let (p0, p1) = (cell_center(r, n, pts[i]), cell_center(r, n, pts[i + 1]));
            let e = p0.lerp(p1, g);
            draw_line(p0.x, p0.y, e.x, e.y, 2.5, line);
        }
    }
    for (i, &cell) in pts.iter().enumerate() {
        let k = ((age - t_of(i)) / 0.18).clamp(0.0, 1.0);
        if k <= 0.0 {
            continue;
        }
        let c = cell_center(r, n, cell);
        let size = s * 0.22 * ease_out_back(k);
        draw_circle(c.x, c.y, size * 2.0, Color::new(0.7, 0.8, 1.0, 0.18 * fade));
        icon_star(c, size, Color::new(1.0, 0.98, 0.9, fade));
    }
}

/// Une quarantaine de petites étoiles tombent sur le plateau, chacune avec sa traînée.
fn star_rain(r: Rect, age: f32) {
    let mut tr = Tris::new();
    let mut heads = Vec::with_capacity(40);
    for k in 0..40u32 {
        let t0 = 0.75 * rnd(k, 0);
        let life = 0.55 + 0.2 * rnd(k, 1);
        let tt = (age - t0) / life;
        if !(0.0..1.0).contains(&tt) {
            continue;
        }
        let drift = r.w * 0.05 * (rnd(k, 5) - 0.5);
        let x = r.x + r.w * (0.04 + 0.92 * rnd(k, 2)) + drift * tt;
        let (y0, y1) = (r.y - 16.0, r.y + r.h * (0.55 + 0.45 * rnd(k, 3)));
        let y = y0 + (y1 - y0) * (0.6 * tt + 0.4 * tt * tt);
        let size = 7.0 + 6.0 * rnd(k, 4);
        let a = (tt / 0.15).min(1.0) * ((1.0 - tt) / 0.35).min(1.0);
        let col = if k % 3 == 0 { WHITE } else { rgb(255, 230, 140) };
        // La traînée : un fuseau qui s'efface vers le haut.
        let head = vec2(x, y);
        let tail = head - vec2(drift * 0.3, size * 5.0);
        let side = vec2(size * 0.22, 0.0);
        let clear = alpha(col, 0.0);
        tr.quad([tail, head + side, head - side, tail], [clear, alpha(col, 0.35 * a), alpha(col, 0.35 * a), clear]);
        heads.push((head, size, tt * 3.0 + k as f32, alpha(col, a)));
    }
    tr.flush();
    // Une ombre légère sous chaque étoile, pour qu'elle se détache aussi sur les cases claires.
    for &(p, size, rot, col) in &heads {
        star5(p + vec2(1.2, 1.8), size * 1.05, rot, Color::new(0.1, 0.08, 0.2, 0.25 * col.a));
    }
    for (p, size, rot, col) in heads {
        star5(p, size, rot, col);
    }
}

/// Un flash blanc (l'arrêt sur image), puis la grille prise dans une pellicule, avec un grain léger.
/// Le plateau garde ses petites animations : l'effet pose son flash, sa pellicule et son grain par-dessus.
fn photo_finish(r: Rect, age: f32) {
    let k = ((age - 0.05) / 0.2).clamp(0.0, 1.0) * out_fade(age);
    if k > 0.0 {
        // Le tirage, un peu chaud.
        rrect(r.x, r.y, r.w, r.h, 20.0, Color::new(1.0, 0.9, 0.72, 0.14 * k));
        // Le grain, retiré 24 fois par seconde.
        let frame = (age * 24.0) as u32;
        for i in 0..140u32 {
            let h = frame.wrapping_mul(7919).wrapping_add(i);
            let p = vec2(r.x + r.w * rnd(h, 51), r.y + r.h * rnd(h, 52));
            let sz = 1.4 + 1.6 * rnd(h, 53);
            let col = if rnd(h, 54) < 0.5 { Color::new(1.0, 1.0, 1.0, 0.24 * k) } else { Color::new(0.05, 0.04, 0.03, 0.22 * k) };
            draw_rectangle(p.x, p.y, sz, sz, col);
        }
        // La pellicule : bandes perforées en haut et en bas, montants fins sur les côtés (sur le cadre).
        let film = Color::new(0.07, 0.065, 0.075, 0.94 * k);
        let bh = 22.0;
        let (x0, wf) = (r.x - 10.0, r.w + 20.0);
        draw_rectangle(x0, r.y - bh, wf, bh, film);
        draw_rectangle(x0, r.bottom(), wf, bh, film);
        draw_rectangle(x0, r.y, 10.0, r.h, film);
        draw_rectangle(r.right(), r.y, 10.0, r.h, film);
        let pitch = 26.0;
        let count = (wf / pitch) as usize;
        let start = x0 + (wf - count as f32 * pitch) * 0.5 + pitch * 0.5;
        let hole = Color::new(1.0, 0.98, 0.94, 0.85 * k);
        for j in 0..count {
            let x = start + j as f32 * pitch;
            for y in [r.y - bh * 0.5, r.bottom() + bh * 0.5] {
                rrect(x - 5.0, y - 3.5, 10.0, 7.0, 2.0, hole);
            }
        }
    }
    // Le flash, par-dessus tout, les 0,32 premières secondes.
    let fl = 1.0 - age / 0.32;
    if fl > 0.0 {
        rrect(r.x - 10.0, r.y - 10.0, r.w + 20.0, r.h + 20.0, 22.0, Color::new(1.0, 1.0, 1.0, 0.95 * fl * fl));
    }
}

/// Une lueur chaude monte du bas de la grille, et l'étoile du matin avec elle (comme l'aube de Lucifer).
fn dawn(r: Rect, age: f32) {
    use crate::lucifer::{draw_morning_star, DAWN};
    let rise = ease_in_out(age / 1.1);
    let a = (age / 0.2).min(1.0) * out_fade(age);
    let warm = rgb(255, 136, 96);
    let top = r.bottom() - r.h * (0.25 + 0.6 * rise);
    let ym = top + (r.bottom() - top) * 0.55;
    let (x0, x1) = (r.x, r.right());
    let (clear, peach, deep) = (alpha(DAWN, 0.0), alpha(DAWN, 0.32 * a), alpha(warm, 0.5 * a));
    let mut tr = Tris::new();
    tr.quad([vec2(x0, top), vec2(x1, top), vec2(x1, ym), vec2(x0, ym)], [clear, clear, peach, peach]);
    tr.quad([vec2(x0, ym), vec2(x1, ym), vec2(x1, r.bottom()), vec2(x0, r.bottom())], [peach, peach, deep, deep]);
    tr.flush();
    let c = vec2(r.center().x, r.bottom() - r.h * (0.08 + 0.5 * rise));
    draw_circle(c.x, c.y, 70.0 * (0.6 + 0.4 * rise), Color::new(1.0, 1.0, 1.0, 0.08 * a));
    draw_morning_star(c, 30.0 + 16.0 * rise, a);
}

// ---------------------------------------------------------------------------------------------------
// Pose et glisser
// ---------------------------------------------------------------------------------------------------

/// « Étincelles » : une gerbe de petites étincelles à quatre branches autour du centre `c` d'une case de
/// côté `s`, `age` secondes après la pose ; rien après [`SPARKLES_SECS`].
pub fn draw_sparkles(c: Vec2, s: f32, age: f32) {
    if !(0.0..SPARKLES_SECS).contains(&age) {
        return;
    }
    let k = age / SPARKLES_SECS;
    let grow = (k / 0.2).min(1.0) * (1.0 - k);
    for j in 0..12u32 {
        let inner = j >= 8;
        let a = if inner { (j - 8) as f32 * FRAC_PI_2 + FRAC_PI_4 } else { j as f32 * TAU / 8.0 } + 0.3 * (rnd(j, 7) - 0.5);
        let reach = s * if inner { 0.22 + 0.1 * rnd(j, 8) } else { 0.42 + 0.18 * rnd(j, 8) };
        let p = c + vec2(a.cos(), a.sin()) * (s * 0.18 + reach * ease_out(k));
        let size = s * if inner { 0.05 } else { 0.07 + 0.04 * rnd(j, 9) } * grow;
        let col = if j % 2 == 0 { WHITE } else { rgb(255, 228, 140) };
        let rot = if j % 2 == 0 { 0.0 } else { FRAC_PI_4 * 0.5 };
        let a = 1.0 - k * k;
        // Une ombre légère, pour les cases claires.
        sparkle4(p + vec2(0.8, 1.2), size * 1.1, rot, Color::new(0.1, 0.08, 0.2, 0.22 * a));
        sparkle4(p, size, rot, alpha(col, a));
    }
}

/// « Comète » (Chrono, palier 6) : une traînée effilée qui s'efface, par les positions récentes du doigt
/// (`points`, chacune à l'instant `times[i]`, dans l'ordre), à l'instant `now`. Seuls les points de moins
/// de [`COMET_SECS`] sont dessinés ; le bout de la queue est coupé net à cet âge.
pub fn draw_comet(points: &[Vec2], now: f32, times: &[f32]) {
    let m = points.len().min(times.len());
    let mut start = m;
    while start > 0 && now - times[start - 1] < COMET_SECS && m - start < 240 {
        start -= 1;
    }
    if start == m {
        return;
    }
    let mut pts: Vec<(Vec2, f32)> = Vec::with_capacity(m - start + 1);
    if start > 0 {
        let (ta, tb) = (times[start - 1], times[start]);
        let f = if tb > ta { ((now - COMET_SECS - ta) / (tb - ta)).clamp(0.0, 1.0) } else { 1.0 };
        pts.push((points[start - 1].lerp(points[start], f), COMET_SECS));
    }
    for i in start..m {
        pts.push((points[i], (now - times[i]).max(0.0)));
    }
    comet_strip(&pts, 1.0);
}

/// La traînée : un halo chaud et un cœur blanc, en bandes continues (sans jointures), effilés et effacés
/// selon l'âge de chaque point ; une tête lumineuse au dernier point. `ws` met les largeurs à l'échelle.
fn comet_strip(pts: &[(Vec2, f32)], ws: f32) {
    let mut q: Vec<(Vec2, f32)> = Vec::with_capacity(pts.len());
    for &(p, a) in pts {
        match q.last_mut() {
            Some(last) if last.0.distance_squared(p) < 0.25 => last.1 = a,
            _ => q.push((p, a)),
        }
    }
    let k = |a: f32| (1.0 - a / COMET_SECS).clamp(0.0, 1.0);
    let (halo, core) = (rgb(255, 196, 96), rgb(255, 250, 236));
    if q.len() >= 2 {
        let nrm: Vec<Vec2> = (0..q.len())
            .map(|i| {
                let d = (q[(i + 1).min(q.len() - 1)].0 - q[i.saturating_sub(1)].0).normalize_or_zero();
                vec2(-d.y, d.x)
            })
            .collect();
        let mut tr = Tris::new();
        for (hw, col, amax) in [(9.0 * ws, halo, 0.35), (2.8 * ws, core, 0.95)] {
            for i in 0..q.len() - 1 {
                let ((p0, a0), (p1, a1)) = (q[i], q[i + 1]);
                let (k0, k1) = (k(a0), k(a1));
                let (w0, w1) = (nrm[i] * hw * k0, nrm[i + 1] * hw * k1);
                let (c0, c1) = (alpha(col, amax * k0 * k0), alpha(col, amax * k1 * k1));
                tr.quad([p0 + w0, p1 + w1, p1 - w1, p0 - w0], [c0, c1, c1, c0]);
            }
        }
        tr.flush();
    }
    if let Some(&(p, a)) = q.last() {
        let kk = k(a);
        if kk > 0.0 {
            draw_poly(p.x, p.y, 16, 12.0 * ws * kk, 0.0, alpha(halo, 0.28 * kk));
            draw_poly(p.x, p.y, 12, 4.5 * ws * kk, 0.0, alpha(core, 0.95 * kk));
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Vignettes de la Vitrine (dans un carré de côté `size` centré sur `c`)
// ---------------------------------------------------------------------------------------------------

/// Le trait sombre des vignettes (le cadre d'origine, les frontières des mini-grilles).
const THUMB_INK: Color = rgb(52, 46, 58);

/// Une mini-grille 3×3 à trois régions, aux couleurs pastel.
fn mini_board(r: Rect) {
    const REG: [usize; 9] = [0, 0, 1, 2, 0, 1, 2, 2, 1];
    const COLS: [Color; 3] = [rgb(246, 200, 120), rgb(150, 198, 232), rgb(178, 216, 150)];
    let s = r.w / 3.0;
    for i in 0..9 {
        draw_rectangle(r.x + (i % 3) as f32 * s, r.y + (i / 3) as f32 * s, s + 0.5, s + 0.5, COLS[REG[i]]);
    }
    for k in 1..3 {
        let o = k as f32 * s;
        draw_line(r.x + o, r.y, r.x + o, r.bottom(), 1.0, alpha(THUMB_INK, 0.18));
        draw_line(r.x, r.y + o, r.right(), r.y + o, 1.0, alpha(THUMB_INK, 0.18));
    }
    let th = (s * 0.08).max(1.5);
    for row in 0..3 {
        for c in 0..3 {
            let i = row * 3 + c;
            let (x, y) = (r.x + c as f32 * s, r.y + row as f32 * s);
            if c < 2 && REG[i] != REG[i + 1] {
                draw_line(x + s, y - th * 0.5, x + s, y + s + th * 0.5, th, THUMB_INK);
            }
            if row < 2 && REG[i] != REG[i + 3] {
                draw_line(x - th * 0.5, y + s, x + s + th * 0.5, y + s, th, THUMB_INK);
            }
        }
    }
}

/// Le carré de la vignette, en dégradé vertical ; renvoie son rectangle.
fn tile(c: Vec2, size: f32, top: Color, bottom: Color) -> Rect {
    let r = Rect::new(c.x - size * 0.5, c.y - size * 0.5, size, size);
    grad_rrect(r, size * 0.18, top, bottom);
    r
}

/// Vignette d'un cadre : une mini-grille dans ce cadre, à l'échelle.
pub fn draw_frame_thumb(kind: Frame, c: Vec2, size: f32) {
    let w = size * 0.1;
    let half = size * 0.44 - w;
    let r = Rect::new(c.x - half, c.y - half, 2.0 * half, 2.0 * half);
    rrect(r.x - w + size * 0.015, r.y - w + size * 0.035, r.w + 2.0 * w, r.h + 2.0 * w, size * 0.16, Color::new(0.0, 0.0, 0.1, 0.16));
    frame_at(kind, r, w, size * 0.16, THUMB_INK, 1.0, false);
    mini_board(r);
}

/// Vignette d'un effet de victoire : une miniature qui l'évoque. `t` ne fait que l'animer doucement
/// (scintillement, reflet) : à tout instant, `t = 0` compris, l'image est complète.
pub fn draw_victory_thumb(kind: Victory, c: Vec2, size: f32, t: f32) {
    let s = size;
    let at = |x: f32, y: f32| c + vec2(x, y) * s;
    match kind {
        Victory::Default => {
            tile(c, s, rgb(252, 246, 232), rgb(236, 224, 200));
            let b = Rect::new(c.x - s * 0.22, c.y - s * 0.1, s * 0.44, s * 0.44);
            frame_at(Frame::Plain, b, s * 0.035, s * 0.07, THUMB_INK, 1.0, false);
            mini_board(b);
            // Quelques confettis au-dessus de la grille.
            for k in 0..7u32 {
                let p = at(-0.36 + 0.12 * k as f32, -0.3 + 0.12 * rnd(k, 1) + 0.015 * (t * 3.0 + k as f32).sin());
                let rot = rnd(k, 2) * PI + t * 0.8;
                let d = vec2(rot.cos(), rot.sin()) * s * 0.035;
                let e = vec2(-d.y, d.x) * 0.5;
                let col = palette(k as u8);
                draw_triangle(p - d - e, p + d - e, p + d + e, col);
                draw_triangle(p - d - e, p + d + e, p - d + e, col);
            }
        }
        Victory::Kintsugi => {
            tile(c, s, rgb(46, 54, 78), rgb(26, 30, 46));
            // Le vernis de la céramique.
            draw_ellipse(c.x - s * 0.16, c.y - s * 0.2, s * 0.2, s * 0.09, -25.0, Color::new(1.0, 1.0, 1.0, 0.07));
            const CRACKS: [&[(f32, f32)]; 4] = [
                &[(-0.44, -0.1), (-0.3, -0.13), (-0.18, -0.04), (-0.1, -0.12), (-0.03, -0.17), (0.06, -0.06), (0.14, -0.03), (0.27, 0.05), (0.44, 0.03)],
                &[(-0.03, -0.17), (-0.06, -0.28), (0.02, -0.34), (0.0, -0.44)],
                &[(0.14, -0.03), (0.1, 0.1), (0.17, 0.2), (0.13, 0.31), (0.2, 0.44)],
                &[(-0.18, -0.04), (-0.22, 0.08), (-0.3, 0.17), (-0.27, 0.3)],
            ];
            let sheen = -0.7 + 1.4 * (t * 0.35).fract();
            for pass in 0..2 {
                for crack in CRACKS {
                    for wnd in crack.windows(2) {
                        let (a, b) = (at(wnd[0].0, wnd[0].1), at(wnd[1].0, wnd[1].1));
                        if pass == 0 {
                            draw_line(a.x, a.y, b.x, b.y, s * 0.036, rgb(150, 104, 28));
                        } else {
                            let m = (wnd[0].0 + wnd[1].0) * 0.5;
                            let w = (-((m - sheen) / 0.15).powi(2)).exp();
                            draw_line(a.x, a.y, b.x, b.y, s * 0.02, mix(GOLD, PALE_GOLD, w));
                        }
                    }
                    // Les jointures, arrondies.
                    for &(x, y) in crack.iter() {
                        dot(at(x, y), s * if pass == 0 { 0.018 } else { 0.01 }, if pass == 0 { rgb(150, 104, 28) } else { GOLD });
                    }
                }
            }
        }
        Victory::Fireworks => {
            tile(c, s, rgb(30, 32, 78), rgb(14, 14, 40));
            for k in 0..6u32 {
                dot(at(-0.4 + 0.8 * rnd(k, 1), -0.4 + 0.8 * rnd(k, 2)), s * 0.008, Color::new(1.0, 1.0, 1.0, 0.5));
            }
            for (b, (x, y, rad, col, rays)) in [(-0.13, -0.1, 0.25, rgb(255, 214, 102), 12u32), (0.2, 0.16, 0.17, rgb(255, 120, 176), 10)].into_iter().enumerate() {
                let o = at(x, y);
                for p in 0..rays {
                    let a = p as f32 / rays as f32 * TAU + b as f32 * 0.3;
                    let d = vec2(a.cos(), a.sin()) * rad * s;
                    let tw = 0.75 + 0.25 * (t * 5.0 + p as f32 * 1.3 + b as f32).sin();
                    let (p0, p1) = (o + d * 0.35, o + d);
                    draw_line(p0.x, p0.y, p1.x, p1.y, s * 0.022, alpha(col, 0.85 * tw));
                    dot(p1, s * 0.02, alpha(mix(col, WHITE, 0.5), tw));
                }
                dot(o, s * 0.03, alpha(WHITE, 0.8));
            }
        }
        Victory::Constellation => {
            tile(c, s, rgb(22, 28, 64), rgb(38, 46, 98));
            for k in 0..8u32 {
                dot(at(-0.4 + 0.8 * rnd(k, 3), -0.4 + 0.8 * rnd(k, 4)), s * 0.008, Color::new(0.85, 0.9, 1.0, 0.45));
            }
            const PTS: [(f32, f32); 5] = [(-0.3, -0.3), (0.1, -0.18), (-0.18, 0.0), (0.28, 0.1), (-0.02, 0.3)];
            for wnd in PTS.windows(2) {
                let (a, b) = (at(wnd[0].0, wnd[0].1), at(wnd[1].0, wnd[1].1));
                draw_line(a.x, a.y, b.x, b.y, (s * 0.015).max(1.0), Color::new(0.78, 0.86, 1.0, 0.75));
            }
            for (k, &(x, y)) in PTS.iter().enumerate() {
                let p = at(x, y);
                let tw = 0.85 + 0.15 * (t * 3.0 + k as f32 * 2.1).sin();
                draw_circle(p.x, p.y, s * 0.11 * tw, Color::new(0.7, 0.8, 1.0, 0.14));
                icon_star(p, s * 0.065 * tw, Color::new(1.0, 0.98, 0.9, 1.0));
            }
        }
        Victory::StarRain => {
            tile(c, s, rgb(38, 44, 96), rgb(110, 86, 150));
            let mut tr = Tris::new();
            let mut heads = Vec::with_capacity(7);
            for k in 0..7u32 {
                let f = (rnd(k, 1) + t * 0.35).fract();
                let p = at(-0.36 + 0.12 * k as f32, -0.38 + 0.72 * f);
                let a = (PI * f).sin().min(1.0).max(0.0).sqrt();
                let size = s * (0.035 + 0.025 * rnd(k, 2));
                let col = if k % 3 == 0 { WHITE } else { rgb(255, 230, 140) };
                let tail = p - vec2(0.0, size * 4.0);
                let side = vec2(size * 0.22, 0.0);
                tr.quad([tail, p + side, p - side, tail], [alpha(col, 0.0), alpha(col, 0.4 * a), alpha(col, 0.4 * a), alpha(col, 0.0)]);
                heads.push((p, size, f * 3.0 + k as f32, alpha(col, a)));
            }
            tr.flush();
            for (p, size, rot, col) in heads {
                star5(p, size, rot, col);
            }
        }
        Victory::PhotoFinish => {
            let r = tile(c, s, rgb(34, 32, 36), rgb(20, 18, 22));
            // Les perforations de la pellicule.
            for y in [-0.4f32, 0.4] {
                for k in 0..5 {
                    let p = at(-0.32 + 0.16 * k as f32, y);
                    rrect(p.x - s * 0.04, p.y - s * 0.028, s * 0.08, s * 0.056, s * 0.015, rgb(240, 236, 226));
                }
            }
            // L'image, éclairée au flash.
            let img = Rect::new(r.x + s * 0.1, r.y + s * 0.2, s * 0.8, s * 0.6);
            draw_rectangle(img.x, img.y, img.w, img.h, rgb(232, 226, 212));
            for (k, rad) in [0.3f32, 0.2, 0.11].into_iter().enumerate() {
                draw_circle(c.x, c.y, s * rad, Color::new(1.0, 1.0, 1.0, 0.25 + 0.2 * k as f32));
            }
            sparkle4(c, s * (0.15 + 0.01 * (t * 4.0).sin()), 0.0, WHITE);
            let frame = (t * 10.0).max(0.0) as u32;
            for i in 0..16u32 {
                let h = frame.wrapping_mul(7919).wrapping_add(i);
                let p = vec2(img.x + img.w * rnd(h, 1), img.y + img.h * rnd(h, 2));
                draw_rectangle(p.x, p.y, s * 0.012, s * 0.012, Color::new(0.1, 0.08, 0.06, 0.25));
            }
        }
        Victory::Dawn => {
            tile(c, s, rgb(28, 34, 82), crate::lucifer::DAWN);
            let tw = 1.0 + 0.05 * (t * 3.0).sin();
            crate::lucifer::draw_morning_star(at(0.0, -0.04), s * 0.3 * tw, 1.0);
        }
    }
}

/// Vignette de l'effet de pose « Étincelles » : une pièce dorée et ses étincelles qui scintillent.
pub fn draw_sparkles_thumb(c: Vec2, size: f32, t: f32) {
    let s = size;
    tile(c, s, rgb(40, 62, 104), rgb(28, 40, 74));
    draw_circle(c.x, c.y + s * 0.02, s * 0.14, Color::new(0.0, 0.0, 0.1, 0.25));
    draw_circle(c.x, c.y, s * 0.13, rgb(246, 196, 72));
    draw_circle(c.x, c.y, s * 0.09, rgb(252, 216, 110));
    dot(c - vec2(s * 0.04, s * 0.04), s * 0.03, alpha(WHITE, 0.8));
    for j in 0..6 {
        let a = j as f32 * TAU / 6.0 + 0.3;
        let p = c + vec2(a.cos(), a.sin()) * s * (0.29 + 0.04 * (j % 2) as f32);
        let k = 0.7 + 0.3 * (t * 4.0 + j as f32 * 1.7).sin();
        let col = if j % 2 == 0 { WHITE } else { rgb(255, 228, 140) };
        sparkle4(p, s * (0.06 + 0.025 * (j % 2) as f32) * k, if j % 2 == 0 { 0.0 } else { FRAC_PI_4 * 0.5 }, col);
    }
}

/// Vignette de la traînée « comète » : un arc effilé et sa tête lumineuse.
pub fn draw_comet_thumb(c: Vec2, size: f32, t: f32) {
    let s = size;
    tile(c, s, rgb(24, 30, 70), rgb(40, 34, 90));
    for k in 0..6u32 {
        dot(c + vec2(-0.4 + 0.8 * rnd(k, 5), -0.4 + 0.8 * rnd(k, 6)) * s, s * 0.008, Color::new(1.0, 1.0, 1.0, 0.4));
    }
    let pts: Vec<(Vec2, f32)> = (0..14)
        .map(|j| {
            let f = j as f32 / 13.0;
            let p = c + vec2(-0.34 + 0.64 * f, 0.26 - 0.5 * f - 0.12 * (f * PI).sin()) * s;
            (p, COMET_SECS * (1.0 - f) * 0.98)
        })
        .collect();
    comet_strip(&pts, s / 90.0);
    if let Some(&(p, _)) = pts.last() {
        sparkle4(p, s * (0.08 + 0.015 * (t * 5.0).sin()), FRAC_PI_4 * 0.5, alpha(WHITE, 0.9));
    }
}
