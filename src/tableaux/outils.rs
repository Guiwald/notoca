//! Ce que les tableaux ajoutent au crayon de `plume.rs` : des membres souples, des formes creuses, des corps soudés
//! sans trait intérieur, des lueurs. Tout suit le mode de la plume (silhouette, esquisse, couleurs, lueur).

use macroquad::prelude::*;

use crate::gfx::{alpha, mix, rgb};
use crate::plume::*;
/// La courbe fermée avec tous ses points, six par point donné : pour qui les prend par leur rang.
pub use crate::plume::lisse as lisse_fine;

pub const PI: f32 = std::f32::consts::PI;
pub const TAU: f32 = std::f32::consts::TAU;

/// Le trait d'une esquisse, comme dans `plume.rs`.
const TRAIT_PALE: Color = rgb(170, 157, 143);

/// Les rangs des points d'un contour qui comptent : ceux qui s'en écartent de moins de `tol` sont presque alignés, l'œil ne
/// les voit pas, et le téléphone dessine d'autant moins.
pub fn epure(q: &[Vec2], tol: f32) -> Vec<usize> {
    let mut g = Vec::with_capacity(q.len());
    let mut k = 0;
    for i in 0..q.len() {
        if i > 0 && i + 1 < q.len() {
            let d = (q[i + 1] - q[k]).normalize_or_zero();
            if d.dot(q[i] - q[k]) >= 0.0 && (k + 1..=i).all(|j| d.perp_dot(q[j] - q[k]).abs() < tol) {
                continue;
            }
        }
        g.push(i);
        k = i;
    }
    g
}

/// Un contour fermé sans ses points presque alignés, à une fraction de pixel près.
fn allege(q: Vec<Vec2>) -> Vec<Vec2> {
    let (lo, hi) = q.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    epure(&q, (0.004 * (hi - lo).max_element()).min(0.12)).into_iter().map(|i| q[i]).collect()
}

/// La courbe fermée de `plume.rs`, allégée : chaque forme se dessine jusqu'à quatre fois (sa lueur, son trait, son fond).
pub fn lisse(p: &[(f32, f32)]) -> Vec<Vec2> {
    allege(lisse_fine(p))
}

/// Le nuage de `plume.rs`, allégé de même.
pub fn bosses(cx: f32, cy: f32, rx: f32, ry: f32, n: usize, creux: f32, phase: f32) -> Vec<Vec2> {
    allege(crate::plume::bosses(cx, cy, rx, ry, n, creux, phase))
}

/// Une oscillation de -1 à 1, ou 0 quand l'objet pose.
pub fn onde(vie: Option<f32>, periode: f32, phase: f32) -> f32 {
    vie.map_or(0.0, |t| (t * TAU / periode + phase).sin())
}

/// Un petit geste qui revient toutes les `periode` secondes et dure `duree` : de 0 à 1 puis à 0.
pub fn geste(vie: Option<f32>, periode: f32, duree: f32, phase: f32) -> f32 {
    vie.map_or(0.0, |t| {
        let k = ((t + phase) / periode).fract() * periode / duree;
        if k < 1.0 { (k * PI).sin() } else { 0.0 }
    })
}

pub fn mele(a: u32, b: u32, k: f32) -> Color {
    mix(hex(a), hex(b), k.clamp(0.0, 1.0))
}

pub fn voile(c: u32, a: f32) -> Color {
    alpha(hex(c), a)
}

/// Une plume dont le trait est `encre`.
pub fn plume(o: Vec2, g: f32, mode: Mode, encre: u32) -> Plume {
    let mut p = Plume::new(o, g, mode);
    p.encre = hex(encre);
    p
}

/// L'échelle de la plume à l'écran.
fn grain(p: &Plume) -> f32 {
    p.p(1.0, 0.0).distance(p.p(0.0, 0.0)).max(p.p(0.0, 1.0).distance(p.p(0.0, 0.0)))
}

/// La couleur du trait, plus pâle dans une esquisse.
fn encre(p: &Plume) -> Color {
    match p.mode {
        Mode::Peint(k) => mix(TRAIT_PALE, p.encre, k),
        _ => p.encre,
    }
}

fn sommet(p: Vec2, c: Color) -> Vertex {
    Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c)
}

/// Un membre souple le long de `pts` : une queue, un bras, une algue. `larg(k)` : son épaisseur de la racine (0) au
/// bout (1). Cerné, il compte dans la silhouette ; sa couleur va de `racine` à `bout`.
pub fn membre(p: &Plume, pts: &[Vec2], larg: impl Fn(f32) -> f32, racine: Color, bout: Color) {
    let q: Vec<Vec2> = pts.iter().map(|v| p.p(v.x, v.y)).collect();
    let g = grain(p);
    let l: Vec<f32> = (0..q.len()).map(|i| larg(i as f32 / (q.len() - 1).max(1) as f32) * g).collect();
    match p.mode {
        Mode::Peint(_) => {
            if p.ep > 0.0 {
                boudin(&q, &l, p.ep * g, encre(p), encre(p));
            }
            boudin(&q, &l, -p.ep * g, p.teinte(racine), p.teinte(bout));
        }
        Mode::Contour { ep, col, tirets: true } => bande(&tour(&q, &l), ep, col, Some((13.0, 9.0))),
        Mode::Contour { ep, col, .. } => boudin(&q, &l, ep, col, col),
        Mode::Aplat(c) => boudin(&q, &l, 0.0, c, c),
    }
}

/// Le tour d'un membre, pour ses tirets.
fn tour(q: &[Vec2], l: &[f32]) -> Vec<Vec2> {
    let n = q.len();
    let bord = |i: usize, s: f32| {
        let d = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).normalize_or_zero();
        q[i] + vec2(-d.y, d.x) * l[i] * 0.5 * s
    };
    let bout = |i: usize, sens: f32| {
        let d = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).normalize_or_zero() * sens;
        (1..6).map(move |k| q[i] + Vec2::from_angle(k as f32 / 6.0 * PI - PI * 0.5).rotate(d) * l[i] * 0.5)
    };
    (0..n).map(|i| bord(i, -1.0)).chain(bout(n - 1, 1.0)).chain((0..n).rev().map(|i| bord(i, 1.0))).chain(bout(0, -1.0)).collect()
}

/// Un ruban d'épaisseurs `l` (plus `marge`), aux deux bouts ronds.
fn boudin(q: &[Vec2], l: &[f32], marge: f32, a: Color, b: Color) {
    let n = q.len();
    if n < 2 {
        return;
    }
    let demi = |i: usize| ((l[i] + marge) * 0.5).max(0.4);
    let mut vertices = Vec::with_capacity(n * 2 + 26);
    let mut indices: Vec<u16> = Vec::with_capacity(n * 6 + 72);
    for i in 0..n {
        let d = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).normalize_or_zero();
        let m = vec2(-d.y, d.x) * demi(i);
        let c = mix(a, b, i as f32 / (n - 1) as f32);
        vertices.push(sommet(q[i] + m, c));
        vertices.push(sommet(q[i] - m, c));
        if i + 1 < n {
            let k = i as u16 * 2;
            indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
        }
    }
    for (i, c) in [(0, a), (n - 1, b)] {
        let r = demi(i);
        if r > 1.0 {
            let (k, m) = (vertices.len() as u16, if r > 9.0 { 22u16 } else { 12 });
            vertices.push(sommet(q[i], c));
            for j in 0..m {
                let (s, co) = (j as f32 / m as f32 * TAU).sin_cos();
                vertices.push(sommet(q[i] + vec2(co, s) * r, c));
                indices.extend([k, k + 1 + j, k + 1 + (j + 1) % m]);
            }
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Plusieurs formes qui n'en font qu'une : un seul trait en fait le tour, sans trait à l'intérieur.
pub fn soude(p: &Plume, f: impl Fn(&Plume)) {
    if let Mode::Peint(_) = p.mode {
        let mut bord = *p;
        bord.mode = Mode::Contour { ep: p.ep * grain(p) * 2.0, col: encre(p), tirets: false };
        f(&bord);
        f(&p.trait_de(0.0));
    } else {
        f(p);
    }
}

/// Une forme fermée quelconque (un croissant, une ancre) : découpée en triangles, elle ne déborde pas de ses creux.
pub fn creux(p: &Plume, pts: &[Vec2], haut: Color, bas: Color) {
    let q: Vec<Vec2> = pts.iter().map(|v| p.p(v.x, v.y)).collect();
    match p.mode {
        Mode::Peint(_) => {
            decoupe(&q, p.teinte(haut), p.teinte(bas));
            if p.ep > 0.0 {
                bande(&q, p.ep * grain(p), encre(p), None);
            }
        }
        Mode::Contour { ep, col, tirets } => bande(&q, ep, col, tirets.then_some((13.0, 9.0))),
        Mode::Aplat(c) => decoupe(&q, c, c),
    }
}

fn aire(q: &[Vec2]) -> f32 {
    (0..q.len()).map(|i| q[i].perp_dot(q[(i + 1) % q.len()])).sum::<f32>() * 0.5
}

/// Remplit un polygone simple, oreille par oreille.
fn decoupe(q: &[Vec2], haut: Color, bas: Color) {
    let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
    let vertices: Vec<Vertex> = q.iter().map(|&v| sommet(v, mix(haut, bas, (v.y - lo) / (hi - lo).max(0.01)))).collect();
    draw_mesh(&Mesh { vertices, indices: oreilles(q), texture: None });
}

pub fn oreilles(q: &[Vec2]) -> Vec<u16> {
    let mut reste: Vec<usize> = (0..q.len()).collect();
    if aire(q) < 0.0 {
        reste.reverse();
    }
    let mut out = Vec::with_capacity(q.len() * 3);
    while reste.len() > 2 {
        let n = reste.len();
        let coupe = (0..n).find(|&k| {
            let (a, b, c) = (q[reste[(k + n - 1) % n]], q[reste[k]], q[reste[(k + 1) % n]]);
            (b - a).perp_dot(c - b) > 0.0
                && !reste.iter().any(|&i| {
                    let v = q[i];
                    v != a && v != b && v != c && (b - a).perp_dot(v - a) >= 0.0 && (c - b).perp_dot(v - b) >= 0.0 && (a - c).perp_dot(v - c) >= 0.0
                })
        });
        // Plus d'oreille franche (des points alignés) : on enlève un point, sans triangle.
        let k = coupe.unwrap_or(0);
        if coupe.is_some() {
            out.extend([reste[(k + n - 1) % n] as u16, reste[k] as u16, reste[(k + 1) % n] as u16]);
        }
        reste.remove(k);
    }
    out
}

/// Un croissant : le disque de rayon `r` moins celui de rayon `r2`, décalé de `d`.
pub fn croissant(cx: f32, cy: f32, r: f32, d: Vec2, r2: f32) -> Vec<Vec2> {
    let (l, phi) = (d.length(), d.y.atan2(d.x));
    let a = ((r * r + l * l - r2 * r2) / (2.0 * r * l)).clamp(-1.0, 1.0).acos();
    let b = ((r * r - l * l - r2 * r2) / (2.0 * l * r2)).clamp(-1.0, 1.0).acos();
    let (n, m) = (30, 20);
    let c = vec2(cx, cy);
    let mut out = Vec::with_capacity(n + m);
    for i in 0..=n {
        let t = phi + a + (TAU - 2.0 * a) * i as f32 / n as f32;
        out.push(c + vec2(t.cos(), t.sin()) * r);
    }
    for i in 1..m {
        let t = phi + TAU - b - (TAU - 2.0 * b) * i as f32 / m as f32;
        out.push(c + d + vec2(t.cos(), t.sin()) * r2);
    }
    out
}

/// Une étoile à `n` branches, aux pointes à peine émoussées.
pub fn etoile(cx: f32, cy: f32, r: f32, creux: f32, n: usize, rot: f32) -> Vec<Vec2> {
    (0..2 * n)
        .map(|i| {
            let a = rot - PI * 0.5 + i as f32 * PI / n as f32;
            vec2(cx + a.cos() * if i % 2 == 0 { r } else { r * creux }, cy + a.sin() * if i % 2 == 0 { r } else { r * creux })
        })
        .collect()
}

/// Les mêmes points, en miroir de part et d'autre de x = 0 : on ne donne que le côté droit, du bas vers le haut.
pub fn symetrie(p: &[(f32, f32)]) -> Vec<(f32, f32)> {
    p.iter().copied().chain(p.iter().rev().filter(|q| q.0 != 0.0).map(|q| (-q.0, q.1))).collect()
}

/// Une lueur ronde, qui s'éteint vers son bord : absente de la silhouette.
pub fn lueur(p: &Plume, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
    if !matches!(p.mode, Mode::Peint(_)) {
        return;
    }
    let c = p.teinte(c);
    let mut vertices = vec![sommet(p.p(x, y), c)];
    let mut indices = Vec::with_capacity(72);
    for i in 0..24u16 {
        let (s, co) = (i as f32 / 24.0 * TAU).sin_cos();
        vertices.push(sommet(p.p(x + co * rx, y + s * ry), alpha(c, 0.0)));
        indices.extend([0, i + 1, (i + 1) % 24 + 1]);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Un aplat dégradé de haut en bas, pour un ciel ou un mur : `(y, couleur)` de haut en bas.
pub fn degrade(p: &Plume, x: f32, l: f32, arrets: &[(f32, u32)]) {
    for w in arrets.windows(2) {
        terrain(&[p.p(x, w[0].0), p.p(x + l, w[0].0)], p.p(x, w[1].0).y, hex(w[0].1), hex(w[1].1));
    }
}

/// Un sol sous une ligne d'horizon qui passe par `pts`.
pub fn sol(p: &Plume, pts: &[(f32, f32)], fond: f32, haut: u32, bas: u32) {
    let q: Vec<Vec2> = courbe(pts).into_iter().map(|v| p.p(v.x, v.y)).collect();
    terrain(&q, p.p(0.0, fond).y, hex(haut), hex(bas));
}

/// Un tour au crayon, fermé.
pub fn cercle(p: &Plume, pts: &[Vec2], ep: f32) {
    let mut v = pts.to_vec();
    v.extend(pts.iter().take(2));
    p.crayon(&v, ep);
}

/// Deux yeux ronds, qui clignent. `e` : l'écart ; `r` : le rayon ; `per` : le rythme du clin d'œil.
pub fn yeux(p: &Plume, x: f32, y: f32, e: f32, r: f32, vie: Option<f32>, per: f32) {
    let ferme = vie.map_or(false, |t| (t / per).fract() > 0.955);
    for s in [-1.0, 1.0] {
        let cx = x + s * e;
        if ferme {
            p.crayon(&courbe(&[(cx - r, y), (cx, y + r * 0.4), (cx + r, y)]), r * 0.62);
        } else {
            p.plein(&ellipse(cx, y, r, r * 1.16, 0.0, 14), p.encre, p.encre);
            p.plein(&ellipse(cx + r * 0.3, y - r * 0.45, r * 0.36, r * 0.36, 0.0, 8), WHITE, WHITE);
        }
    }
}

/// Un sourire, ou une bouche.
pub fn sourire(p: &Plume, x: f32, y: f32, l: f32, ep: f32) {
    p.crayon(&courbe(&[(x - l, y), (x, y + l * 0.62), (x + l, y)]), ep);
}

/// Un pseudo-hasard toujours pareil, de 0 à 1.
pub fn des(k: u32, sel: u32) -> f32 {
    let mut h = k.wrapping_mul(0x9E37_79B9) ^ sel.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0xC2B2_AE35);
    h = (h ^ (h >> 13)).wrapping_mul(0x27D4_EB2F);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}
