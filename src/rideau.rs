//! Le rideau de musée qui cache un tableau tant que le joueur n'est pas arrivé à ses niveaux, et le cadre doré où il
//! pend. Un seul dessin pour tous les tableaux : rien n'y dit ce qu'il cache.
//!
//! Deux pans de velours à plis, un lambrequin, un galon et ses franges, un cordon à gland. Le tissu couvre tout ce que
//! le cadre entoure ; en s'ouvrant, les pans se serrent sur les côtés et passent derrière le cadre.

use macroquad::prelude::*;

use crate::anim::{part, ressort};
use crate::gfx::*;
use crate::plume::hex;

/// L'ouverture (s) ; et, mouvements réduits, le fondu.
pub const OUVRE: f32 = 1.5;
pub const FONDU: f32 = 0.8;

/// La marge blanche entre l'image et le cadre doré, et la largeur de ce cadre.
const MARGE: f32 = 10.0;
const DORURE: f32 = 17.0;

const VELOURS: [u32; 3] = [0x4E0F1C, 0x9C2438, 0xDA6373];
const OR: [u32; 3] = [0x8C5C1C, 0xDCA63E, 0xFFE9A6];

/// Les plis d'un pan, et les colonnes de points de chacun.
const PLIS: usize = 7;
const PAR_PLI: usize = 8;

/// Le rideau à cet instant.
#[derive(Clone, Copy, Default)]
pub struct Tissu {
    /// 0 fermé, 1 ouvert.
    pub ouvert: f32,
    /// Depuis quand on l'a touché (s) : il ondule un peu, et se calme.
    pub touche: Option<f32>,
    /// L'heure, quand il respire (0 : il pose).
    pub t: f32,
}

/// Ce que le cadre entoure : l'image de coin `c`, de taille `l` × `h`, et sa marge.
fn dedans(c: Vec2, l: f32, h: f32, g: f32) -> Rect {
    Rect::new(c.x - MARGE * g, c.y - MARGE * g, l + 2.0 * MARGE * g, h + 2.0 * MARGE * g)
}

fn point(p: Vec2, c: Color) -> Vertex {
    Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c)
}

/// Deux rangées de points de même longueur, reliées.
fn bandes(vertices: Vec<Vertex>, colonnes: usize, rangees: usize) {
    let mut indices = Vec::with_capacity(6 * colonnes * rangees);
    for paire in 0..rangees / 2 {
        let base = 2 * paire * colonnes;
        for j in 0..colonnes - 1 {
            let (a, b) = ((base + j) as u16, (base + colonnes + j) as u16);
            indices.extend([a, b, a + 1, b, b + 1, a + 1]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Le fond blanc derrière l'image, et l'ombre du cadre sur le mur. À dessiner d'abord.
pub fn fond(c: Vec2, l: f32, h: f32, g: f32) {
    let r = dedans(c, l, h, g);
    let d = DORURE * g;
    for k in 0..3 {
        let e = (2.0 + 3.0 * k as f32) * g;
        rrect(r.x - d - e, r.y - d + 5.0 * g - e * 0.4, r.w + 2.0 * (d + e), r.h + 2.0 * d + 3.0 * g + 1.4 * e, 10.0 * g, Color::new(0.0, 0.0, 0.1, 0.07));
    }
    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
}

/// Le cadre doré : une moulure (un listel, une gorge, un jonc) éclairée d'en haut à gauche, et ses quatre rosaces. À
/// dessiner en dernier : le tissu passe derrière.
pub fn dorure(c: Vec2, l: f32, h: f32, g: f32) {
    let r = dedans(c, l, h, g);
    // (Distance au bord du dedans, teinte.)
    const PROFIL: [(f32, f32); 7] = [(1.0, 0.25), (0.86, 0.95), (0.7, 0.55), (0.45, 0.12), (0.26, 0.6), (0.12, 1.0), (0.0, 0.2)];
    let or = |v: f32| if v < 0.5 { mix(hex(OR[0]), hex(OR[1]), v * 2.0) } else { mix(hex(OR[1]), hex(OR[2]), v * 2.0 - 1.0) };
    // Haut, droite, bas, gauche : la lumière tourne.
    for (cote, jour) in [(0usize, 0.12f32), (1, -0.1), (2, -0.16), (3, 0.04)] {
        let mut v = Vec::with_capacity(4 * PROFIL.len());
        for w in PROFIL.windows(2) {
            for (d, teinte) in w {
                let e = d * DORURE * g;
                let (x0, y0, x1, y1) = (r.x - e, r.y - e, r.right() + e, r.bottom() + e);
                let (a, b) = [(vec2(x0, y0), vec2(x1, y0)), (vec2(x1, y0), vec2(x1, y1)), (vec2(x1, y1), vec2(x0, y1)), (vec2(x0, y1), vec2(x0, y0))][cote];
                let col = or((teinte + jour).clamp(0.0, 1.0));
                v.extend([point(a, col), point(b, col)]);
            }
        }
        bandes(v, 2, 2 * (PROFIL.len() - 1));
    }
    let e = DORURE * g * 0.5;
    for (x, y) in [(r.x - e, r.y - e), (r.right() + e, r.y - e), (r.x - e, r.bottom() + e), (r.right() + e, r.bottom() + e)] {
        let rr = DORURE * g * 0.72;
        draw_circle(x, y + 1.5 * g, rr, hex(OR[0]));
        draw_circle(x, y, rr * 0.92, hex(OR[1]));
        for k in 0..6 {
            let a = k as f32 * std::f32::consts::TAU / 6.0 + 0.5;
            draw_circle(x + a.cos() * rr * 0.55, y + a.sin() * rr * 0.55, rr * 0.27, hex(OR[2]));
        }
        draw_circle(x, y, rr * 0.3, hex(OR[0]));
    }
}

/// Le rideau, dans son cadre. Fermé, il couvre tout ce que le cadre entoure.
pub fn dessine(c: Vec2, l: f32, h: f32, g: f32, tissu: Tissu) {
    if tissu.ouvert >= 1.0 {
        return;
    }
    let r = dedans(c, l, h, g);
    for cote in [-1.0f32, 1.0] {
        pan(r, g, cote, &tissu);
    }
    cordon(r, g, &tissu);
    lambrequin(r, g, &tissu);
}

/// L'ondulation : combien le tissu s'écarte, à la hauteur `v` (0 en haut).
fn onde(tissu: &Tissu, v: f32) -> f32 {
    let toucher = tissu.touche.map_or(0.0, |t| 11.0 * (-2.4 * t).exp() * (9.0 * t - 1.6 * v).sin() * part(t, 0.0, 0.08));
    let souffle = if tissu.t > 0.0 { 1.6 * (tissu.t * 1.1 - 1.3 * v).sin() } else { 0.0 };
    v * (toucher + souffle)
}

/// Un pan, du bord (`cote` : -1 à gauche, 1 à droite) au milieu, un peu au-delà pour ne laisser aucun jour.
fn pan(r: Rect, g: f32, cote: f32, tissu: &Tissu) {
    let colonnes = PLIS * PAR_PLI + 1;
    let bord = if cote < 0.0 { r.x } else { r.right() };
    let large = r.w * 0.5 + 5.0 * g;
    // Les hauteurs : le velours, le galon, les franges.
    let (galon, frange) = (1.0 - 44.0 * g / r.h, 1.0 - 24.0 * g / r.h);
    let mut hauteurs: Vec<(f32, f32, u8)> = Vec::new();
    let marches = [0.0, 0.06, 0.12, 0.18, 0.28, 0.4, 0.54, 0.68, 0.82, galon];
    hauteurs.extend(marches.windows(2).map(|w| (w[0], w[1], 0)));
    hauteurs.extend([(galon, (galon + frange) * 0.5, 1), ((galon + frange) * 0.5, frange, 2), (frange, 1.0, 3)]);
    let mut points = Vec::with_capacity(2 * hauteurs.len() * colonnes);
    for &(haut, bas, sorte) in &hauteurs {
        for (rang, v) in [haut, bas].into_iter().enumerate() {
            // Le haut part d'abord, le bas suit.
            let k = ease_in_out(part(tissu.ouvert, 0.14 * v, 0.86));
            let w = large * (1.0 - k);
            for j in 0..colonnes {
                let s = j as f32 / (colonnes - 1) as f32;
                let phase = std::f32::consts::TAU * PLIS as f32 * s + 1.5 * s * (1.0 - s) * (3.0 * v + 9.0 * s).sin();
                let x = w * s + 0.11 * w / PLIS as f32 * phase.sin();
                let p = vec2(bord - cote * x + s * onde(tissu, v) * g, r.y + v * r.h);
                // Le creux d'un pli est sombre, son dos clair ; serrés, ils se creusent.
                let dos = 0.5 - 0.5 * phase.cos();
                let reflet = (0.5 - 0.5 * (phase - 0.55 * cote).cos()).powi(5);
                let col = match sorte {
                    0 => {
                        let jour = (0.5 + 0.5 * part(v, 0.06, 0.12)) * (1.0 - 0.16 * v) * (1.0 - 0.18 * k);
                        shade(mix(mix(hex(VELOURS[0]), hex(VELOURS[1]), dos), hex(VELOURS[2]), 0.42 * reflet), jour)
                    }
                    1 | 2 => {
                        let clair = if (sorte == 1) == (rang == 1) { 0.85 } else { 0.25 };
                        shade(mix(hex(OR[0]), mix(hex(OR[1]), hex(OR[2]), clair), 0.35 + 0.65 * dos), 1.0 - 0.18 * k)
                    }
                    // Les fils des franges, un sur deux dans l'ombre.
                    _ => shade(mix(hex(OR[0]), hex(OR[1]), 0.3 + 0.7 * dos), if j % 2 == 0 { 0.72 } else { 1.08 }),
                };
                points.push(point(p, col));
            }
        }
    }
    bandes(points, colonnes, 2 * hauteurs.len());
}

/// Le lambrequin : la bande festonnée du haut, qui remonte à la fin.
fn lambrequin(r: Rect, g: f32, tissu: &Tissu) {
    const FESTONS: usize = 6;
    const PAS: usize = 10;
    let k = ease_in_out(part(tissu.ouvert, 0.5, 0.42));
    let haut = 92.0 * g * (1.0 - k);
    if haut < 1.0 {
        return;
    }
    let colonnes = FESTONS * PAS + 1;
    let ligne = |part_de_haut: f32, plus: f32| -> Vec<Vec2> {
        (0..colonnes)
            .map(|j| {
                let s = j as f32 / (colonnes - 1) as f32;
                let feston = (std::f32::consts::PI * FESTONS as f32 * s).sin().abs();
                vec2(r.x + s * r.w, r.y + (haut * (0.6 + 0.4 * feston) + plus * (1.0 - k)) * part_de_haut)
            })
            .collect()
    };
    let mut points = Vec::new();
    // (De la hauteur `a` à la hauteur `b`, et les teintes de l'une à l'autre.)
    let bas = |j: usize| 0.5 - 0.5 * (std::f32::consts::TAU * j as f32 / PAS as f32).cos();
    // Le velours, puis le galon. (Son ombre est dans les teintes des pans : rien n'est transparent ici.)
    for (a, b, velours) in [(ligne(0.0, 0.0), ligne(1.0, 0.0), true), (ligne(1.0, -2.0 * g), ligne(1.0, 9.0 * g), false)] {
        for (rang, l) in [a, b].into_iter().enumerate() {
            for (j, p) in l.into_iter().enumerate() {
                let col = match (velours, rang) {
                    (true, 0) => shade(hex(VELOURS[0]), 0.9),
                    (true, _) => mix(shade(hex(VELOURS[1]), 0.8), hex(VELOURS[2]), 0.35 * bas(j)),
                    (_, 0) => hex(OR[2]),
                    _ => mix(hex(OR[0]), hex(OR[1]), 0.4),
                };
                points.push(point(p, col));
            }
        }
    }
    bandes(points, colonnes, 4);
}

/// Le cordon, à droite : on le devine tiré, puis il remonte.
fn cordon(r: Rect, g: f32, tissu: &Tissu) {
    let k = tissu.ouvert;
    let tire = 26.0 * g * (part(k, 0.0, 0.1) - part(k, 0.1, 0.12));
    let reste = 1.0 - ease_in_out(part(k, 0.16, 0.34));
    if reste <= 0.0 {
        return;
    }
    let long = 0.56 * r.h * reste + tire;
    let x0 = r.right() - 0.13 * r.w;
    let balance = onde(tissu, 1.0) * 1.7 * g * reste;
    let pas = 26;
    let fil = |i: usize| {
        let v = i as f32 / pas as f32;
        vec2(x0 + balance * v * v, r.y + long * v)
    };
    for (dx, ep, col) in [(1.4, 7.6, shade(hex(VELOURS[0]), 0.5)), (0.0, 7.0, hex(OR[0])), (-0.6, 4.6, hex(OR[1]))] {
        for i in 0..pas {
            let (a, b) = (fil(i) + vec2(dx * g, 0.0), fil(i + 1) + vec2(dx * g, 0.0));
            draw_line(a.x, a.y, b.x, b.y, ep * g, col);
        }
    }
    // Les brins, en biais.
    for i in 0..pas {
        let a = fil(i);
        draw_line(a.x - 2.4 * g, a.y + 3.5 * g, a.x + 2.0 * g, a.y - 1.0 * g, 1.6 * g, hex(OR[2]));
    }
    // Le gland : une boule, un collier, une jupe de fils.
    let t = reste.max(0.25);
    let p = fil(pas);
    let e = |v: f32| v * g * t;
    let jupe: Vec<Vertex> = [(20.0, 9.0), (62.0, 16.0)]
        .into_iter()
        .flat_map(|(y, large)| (0..=12).map(move |j| (y, large, j)))
        .map(|(y, large, j)| {
            let s = j as f32 / 6.0 - 1.0;
            let col = shade(mix(hex(OR[1]), hex(OR[0]), s.abs() * 0.8), if j % 2 == 0 { 0.8 } else { 1.1 });
            point(p + vec2(e(s * large), e(y + if y > 30.0 { 3.0 * (1.0 - s * s) } else { 0.0 })), col)
        })
        .collect();
    bandes(jupe, 13, 2);
    draw_circle(p.x, p.y + e(8.0), e(12.0), hex(OR[0]));
    draw_circle(p.x - e(0.8), p.y + e(7.0), e(10.4), hex(OR[1]));
    draw_circle(p.x - e(3.6), p.y + e(3.6), e(3.4), hex(OR[2]));
    rrect(p.x - e(10.5), p.y + e(17.0), e(21.0), e(7.0), e(3.0), hex(OR[2]));
}

/// La petite étiquette de musée, sous le tableau : un carton crème, deux clous.
pub fn etiquette(f: &Font, r: Rect, texte: &str, taille: f32) {
    rrect(r.x + 1.0, r.y + 4.0, r.w, r.h, 9.0, Color::new(0.0, 0.0, 0.1, 0.16));
    rrect(r.x, r.y, r.w, r.h, 9.0, hex(0xD9C79C));
    rrect(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, 7.5, hex(0xFFF9EA));
    for x in [r.x + 15.0, r.right() - 15.0] {
        draw_circle(x, r.center().y, 4.2, hex(OR[0]));
        draw_circle(x - 0.8, r.center().y - 0.8, 2.8, hex(OR[2]));
    }
    text_c(f, texte, r.center().x, r.center().y, fit_size(f, texte, taille, r.w - 60.0), hex(0x4A3A2A));
}

/// Le voile du fondu (mouvements réduits) : le rideau s'efface derrière lui, puis le tableau en sort. `k` de 0 à 1.
pub fn voile(c: Vec2, l: f32, h: f32, g: f32, k: f32) {
    let r = dedans(c, l, h, g);
    let a = 1.0 - (2.0 * k - 1.0).abs();
    draw_rectangle(r.x, r.y, r.w, r.h, alpha(hex(0xFFF9EA), a.clamp(0.0, 1.0)));
}

/// Le léger rebond de l'étiquette, au toucher d'un tableau encore caché.
pub fn sursaut(depuis: f32) -> f32 {
    if depuis < 0.6 { 5.0 * ressort(depuis, 0.3, 300.0) * part(depuis, 0.0, 0.05) } else { 0.0 }
}
