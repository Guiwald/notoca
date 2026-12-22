//! « Le Sous-bois » : une fin de matinée d'automne, sous les arbres. La surprise : un tourbillon de feuilles dorées monte
//! au milieu de la clairière et retombe, sans fin.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Le Sous-bois",
    objets: [
        Objet { nom: "Le gland", pluriel: false, l: 122.0, h: 134.0, x: 88.0, y: 789.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -44.0), dessin: gland },
        Objet { nom: "La feuille d'érable", pluriel: false, l: 134.0, h: 140.0, x: 382.0, y: 184.0, g: 1.0, pose: Pose::Air, numero: (0.0, -74.0), dessin: erable },
        Objet { nom: "La pomme de pin", pluriel: false, l: 112.0, h: 128.0, x: 244.0, y: 789.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -56.0), dessin: pomme },
        Objet { nom: "Le panier d'osier", pluriel: false, l: 196.0, h: 174.0, x: 478.0, y: 787.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -40.0), dessin: panier },
        Objet { nom: "L'écureuil", pluriel: false, l: 186.0, h: 190.0, x: 112.0, y: 637.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -44.0), dessin: ecureuil },
        Objet { nom: "Le pivert", pluriel: false, l: 142.0, h: 190.0, x: 548.0, y: 236.0, g: 1.0, pose: Pose::Air, numero: (37.0, -98.0), dessin: pivert },
        Objet { nom: "Le râteau", pluriel: false, l: 176.0, h: 208.0, x: 304.0, y: 655.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -26.0), dessin: rateau },
        Objet { nom: "La balançoire", pluriel: false, l: 128.0, h: 234.0, x: 368.0, y: 436.0, g: 1.0, pose: Pose::Air, numero: (0.0, -10.0), dessin: balancoire },
        Objet { nom: "Le cerf", pluriel: false, l: 192.0, h: 298.0, x: 543.0, y: 607.0, g: 0.97, pose: Pose::Sol, numero: (20.0, -112.0), dessin: cerf },
        Objet { nom: "La cabane dans l'arbre", pluriel: false, l: 260.0, h: 360.0, x: 166.0, y: 436.0, g: 1.0, pose: Pose::Sol, numero: (-14.0, -190.0), dessin: cabane },
    ],
    ordre: [9, 5, 1, 7, 8, 6, 4, 0, 2, 3],
    vide: [(0xF6E6C8, 0x9A6A50), (0xFFF4DC, 0xA8745A)],
    encre: 0x55301F,
    ombre: (0x6B4A6A, 0.24),
    decor,
    devant,
};

// ---------------------------------------------------------------------------------------------------
// Quelques outils de plus
// ---------------------------------------------------------------------------------------------------

/// Beaucoup de petits détails dans un seul maillage, posés dans l'ordre : des feuilles, des brins, des veines.
struct Lot<'a> {
    p: &'a Plume,
    v: Vec<Vertex>,
    i: Vec<u16>,
}

/// Dessine un lot de détails ; rien hors des couleurs (la silhouette les ignore).
fn lot(p: &Plume, f: impl FnOnce(&mut Lot)) {
    if matches!(p.mode, Mode::Peint(_)) {
        let mut l = Lot { p, v: Vec::new(), i: Vec::new() };
        f(&mut l);
        l.verse();
    }
}

impl Lot<'_> {
    fn verse(&mut self) {
        if !self.i.is_empty() {
            draw_mesh(&Mesh { vertices: std::mem::take(&mut self.v), indices: std::mem::take(&mut self.i), texture: None });
        }
    }

    fn sommet(&mut self, v: Vec2, c: Color) {
        let q = self.p.p(v.x, v.y);
        self.v.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, self.p.teinte(c)));
    }

    /// Un trait de crayon d'épaisseur `ep`, qui se referme ou non.
    fn trace(&mut self, q: &[Vec2], ep: f32, ferme: bool) {
        let q = &epure(q, 0.16).into_iter().map(|i| q[i]).collect::<Vec<_>>()[..];
        let (n, m) = (q.len(), q.len() + ferme as usize);
        let Mode::Peint(k) = self.p.mode else { return };
        if self.i.len() + m * 6 > 4800 {
            self.verse();
        }
        let (c, b) = (mix(hex(0xAA9D8F), self.p.encre, k), self.v.len() as u16);
        for i in 0..m {
            let (a, z) = if ferme { (q[(i + n - 1) % n], q[(i + 1) % n]) } else { (q[i.saturating_sub(1)], q[(i + 1).min(n - 1)]) };
            let d = (z - a).normalize_or_zero() * ep * 0.5;
            for s in [-1.0f32, 1.0] {
                let v = q[i % n] + vec2(-d.y, d.x) * s;
                let w = self.p.p(v.x, v.y);
                self.v.push(Vertex::new(w.x, w.y, 0.0, 0.0, 0.0, c));
            }
            if i > 0 {
                let j = b + i as u16 * 2;
                self.i.extend([j - 2, j - 1, j, j - 1, j + 1, j]);
            }
        }
    }

    /// Une petite forme cernée : un détail de la matière (une écaille, un brin d'osier, un bardeau).
    fn cerne(&mut self, q: &[Vec2], ep: f32, haut: Color, bas: Color) {
        self.plein(q, haut, bas);
        self.trace(q, ep, true);
    }

    /// Une grille de `n` lignes et `m` colonnes de points colorés : un tronc, un rayon, un chemin, un sol.
    fn grille(&mut self, n: usize, m: usize, f: impl Fn(usize, usize) -> (Vec2, Color)) {
        if self.i.len() + (n - 1) * (m - 1) * 6 > 4800 {
            self.verse();
        }
        let k = self.v.len() as u16;
        for i in 0..n {
            for j in 0..m {
                let (v, c) = f(i, j);
                self.sommet(v, c);
            }
        }
        let m16 = m as u16;
        for i in 0..n as u16 - 1 {
            for j in 0..m16 - 1 {
                let a = k + i * m16 + j;
                self.i.extend([a, a + 1, a + m16, a + 1, a + m16 + 1, a + m16]);
            }
        }
    }

    /// Une petite forme pleine, en éventail.
    fn plein(&mut self, q: &[Vec2], haut: Color, bas: Color) {
        // Jusqu'à huit points, ce sont des feuilles, des gouttes et des plaques, toutes bombées : pas besoin de centre.
        let bombe = q.len() <= 8;
        let q = &epure(q, 0.16).into_iter().map(|i| q[i]).collect::<Vec<_>>()[..];
        let n = q.len();
        if self.i.len() + n * 3 > 4800 {
            self.verse();
        }
        let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        let c = |v: Vec2| mix4(haut, bas, (v.y - lo) / (hi - lo).max(0.01));
        let m = q.iter().copied().sum::<Vec2>() / n as f32;
        let k = self.v.len() as u16;
        if bombe {
            for (i, &v) in q.iter().enumerate() {
                self.sommet(v, c(v));
                if i > 1 {
                    self.i.extend([k, k + i as u16 - 1, k + i as u16]);
                }
            }
            return;
        }
        self.sommet(m, c(m));
        for (i, &v) in q.iter().enumerate() {
            self.sommet(v, c(v));
            self.i.extend([k, k + 1 + i as u16, k + 1 + ((i + 1) % n) as u16]);
        }
    }

    /// Un fil qui s'amincit de `a` à `b`.
    fn fil(&mut self, q: &[Vec2], a: f32, b: f32, c: Color) {
        let (n, g) = (q.len(), epure(q, 0.16));
        self.grille(g.len(), 2, |i, j| {
            let i = g[i];
            let d = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).normalize_or_zero();
            let e = (a + (b - a) * i as f32 / (n - 1) as f32) * (j as f32 - 0.5);
            (q[i] + vec2(-d.y, d.x) * e, c)
        });
    }
}

/// Un mélange de couleurs, transparence comprise.
fn mix4(a: Color, b: Color, k: f32) -> Color {
    let m = |x: f32, y: f32| x + (y - x) * k;
    Color::new(m(a.r, b.r), m(a.g, b.g), m(a.b, b.b), m(a.a, b.a))
}

/// Un détail de forme quelconque : comme `creux`, mais sans trait et absent de la silhouette.
fn pan(p: &Plume, pts: &[Vec2], haut: Color, bas: Color) {
    if matches!(p.mode, Mode::Peint(_)) {
        creux(&p.trait_de(0.0), pts, haut, bas);
    }
}

/// Un œil rond et son éclat ; il cligne toutes les `per` secondes.
fn oeil(p: &Plume, x: f32, y: f32, r: f32, vie: Option<f32>, per: f32) {
    if vie.map_or(false, |t| (t / per).fract() > 0.95) {
        p.crayon(&courbe(&[(x - r, y), (x, y + r * 0.6), (x + r, y)]), 3.0);
    } else {
        p.plein(&ellipse(x, y, r, r * 1.16, 0.0, 16), p.encre, p.encre);
        p.rond(x - r * 0.32, y - r * 0.46, r * 0.37, WHITE);
        p.rond(x + r * 0.3, y + r * 0.4, r * 0.18, voile(0xFFFFFF, 0.7));
    }
}

/// Une feuille de chêne, de longueur `l`, posée par son pied à l'origine et couchée vers la droite.
fn chene(l: f32, e: f32) -> Vec<Vec2> {
    let w = |u: f32| e * (PI * u.powf(0.72)).sin().max(0.0).powf(0.7) * (0.56 + 0.44 * (u * PI * 3.5 + 0.2).sin().abs());
    let n = 24;
    (0..=n).map(|i| i as f32 / n as f32).map(|u| vec2(u * l, -w(u))).chain((1..n).rev().map(|i| i as f32 / n as f32).map(|u| vec2(u * l, w(u)))).collect()
}

/// Une amande : une petite feuille simple, de longueur `l`, posée par son pied en (x, y).
fn amande(x: f32, y: f32, l: f32, e: f32, a: f32) -> [Vec2; 6] {
    let r = Vec2::from_angle(a);
    [(0.0, 0.0), (0.27, -0.47), (0.66, -0.45), (1.0, 0.0), (0.66, 0.45), (0.27, 0.47)].map(|(u, v)| vec2(x, y) + r.rotate(vec2(u * l, v * e)))
}

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

/// Le cœur de la lumière : la brume, au bout du sentier.
const CLAIR: Vec2 = vec2(338.0, 346.0);
const BRUME: u32 = 0xFFF5DE;
/// Les teintes des feuilles tombées.
const ROUX: [u32; 7] = [0xF0A85A, 0xE5894C, 0xF7C66E, 0xD9704A, 0xFADB90, 0xC98A6C, 0xEDB24F];

/// L'axe d'un tronc à la hauteur `k` (0 au pied, 1 en haut) : son milieu et sa demi-largeur.
fn axe(x: f32, y: f32, d: f32, penche: f32, k: f32) -> (Vec2, f32) {
    let yy = y + (-30.0 - y) * k;
    (vec2(x + penche * k + 0.05 * d * (yy * 0.021 + x).sin(), yy), d * 0.5 * (1.0 - 0.2 * k + 0.75 * (-k * 26.0).exp()))
}

/// Un tronc : une grille dont les colonnes vont du côté du jour (`s` : -1 à gauche, 1 à droite) à l'ombre, et dont le pied
/// s'évase et se perd dans la brume.
#[allow(clippy::too_many_arguments)]
fn tronc(l: &mut Lot, x: f32, y: f32, d: f32, penche: f32, s: f32, c: [u32; 3], brume: f32) {
    const N: usize = 10;
    l.grille(N, 6, |i, j| {
        let k = (i as f32 / (N - 1) as f32).powf(1.6);
        let (m, e) = axe(x, y, d, penche, k);
        let u = [-1.0, -0.82, -0.4, 0.1, 0.6, 1.0][j];
        let teinte = [mele(c[0], c[1], 0.5), hex(c[0]), mele(c[0], c[1], 0.45), hex(c[1]), hex(c[2]), mele(c[2], c[1], 0.3)][j];
        let f = brume * (1.0 - k * 1.7).max(0.0).powf(1.4);
        let bombe = if i == 0 { 0.13 * d * (1.0 - u * u) } else { 0.0 };
        (m + vec2(s * u * e, bombe), mix(teinte, hex(BRUME), f.min(0.95)))
    });
}

/// L'écorce d'un tronc proche : des sillons qui suivent son fil, chacun doublé d'une arête claire.
#[allow(clippy::too_many_arguments)]
fn ecorce(l: &mut Lot, x: f32, y: f32, d: f32, penche: f32, n: u32, sel: u32, c: [u32; 2]) {
    for k in 0..n {
        let u = -0.86 + 1.72 * (k as f32 + des(k, sel)) / n as f32;
        let (k0, h) = (0.02 + 0.86 * des(k, sel + 1), 0.05 + 0.1 * des(k, sel + 2));
        let q: Vec<Vec2> = (0..=5).map(|i| {
            let k1 = k0 + h * i as f32 / 5.0;
            let (m, e) = axe(x, y, d, penche, k1);
            m + vec2(u * e + 1.6 * (i as f32 * 1.7 + k as f32).sin(), 0.0)
        }).collect();
        l.fil(&q.iter().map(|v| *v + vec2(2.0, 0.6)).collect::<Vec<_>>(), 2.4, 0.8, voile(c[1], 0.4));
        l.fil(&q, 3.4, 1.0, voile(c[0], 0.55));
    }
}

/// Des feuilles tombées, serrées le long d'une ligne : elles cachent un pied, bordent un chemin.
fn litiere(l: &mut Lot, n: u32, sel: u32, g: f32, f: impl Fn(f32, f32) -> (f32, f32)) {
    for k in 0..n {
        let (x, y) = f((k as f32 + des(k, sel)) / n as f32, des(k, sel + 1));
        let g = g * (0.7 + 0.6 * des(k, sel + 2));
        let c = hex(ROUX[(des(k, sel + 3) * 6.99) as usize]);
        let q = amande(0.0, 0.0, g, g * 0.62, des(k, sel + 4) * TAU).map(|v| vec2(x + v.x, y + v.y * 0.6));
        l.plein(&q.map(|v| v + vec2(0.6, 1.8)), voile(0x7A4A5A, 0.25), voile(0x7A4A5A, 0.25));
        l.plein(&q, mix(c, WHITE, 0.16), c);
    }
}

/// Un bandeau le long de `c` (x, y, demi-largeur), dont les bords se fondent ; `f` : sa couleur, de 0 à 1.
fn bandeau(p: &Plume, c: &[(f32, f32, f32)], flou: f32, f: impl Fn(f32) -> Color) {
    let q = courbe(&c.iter().map(|v| (v.0, v.1)).collect::<Vec<_>>());
    let e = courbe(&c.iter().map(|v| (v.2, 0.0)).collect::<Vec<_>>());
    let n = q.len();
    lot(p, |l| {
        l.grille(n, 4, |i, j| {
            let d = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).normalize_or_zero();
            let u = [-1.0 - flou, -1.0, 1.0, 1.0 + flou][j] * e[i].x;
            let c = f(i as f32 / (n - 1) as f32);
            (q[i] + vec2(-d.y, d.x) * vec2(1.0, 0.5) * u, if j == 0 || j == 3 { Color { a: 0.0, ..c } } else { c })
        });
    });
}

/// Une nappe d'un bord à l'autre, sous la ligne `f`, haute de `h`.
fn nappe(p: &Plume, f: impl Fn(f32) -> f32, h: f32, haut: Color, bas: Color) {
    lot(p, |l| {
        l.grille(2, 34, |i, j| {
            let x = L * j as f32 / 33.0;
            (vec2(x, f(x) + h * i as f32), if i == 0 { haut } else { bas })
        });
    });
}

/// Un bouquet de feuillage : sa masse, puis ses feuilles qui débordent, plus claires en haut.
#[allow(clippy::too_many_arguments)]
fn feuillage(p: &Plume, x: f32, y: f32, rx: f32, ry: f32, c: [u32; 3], n: u32, f: f32, t: f32) {
    let sel = (x * 3.0 + y * 7.0 + 900.0) as u32;
    let q = p.va(2.4 * (t * 0.6 + x * 0.02).sin(), 1.2 * (t * 0.8 + x * 0.03).sin());
    q.plein(&bosses(x, y, rx, ry, 9, 0.14, x), hex(c[1]), hex(c[2]));
    lot(&q, |l| {
        for k in 0..n {
            let a = des(k, sel) * TAU;
            let r = 0.45 + 0.6 * des(k, sel + 1).sqrt();
            let (px, py) = (x + rx * r * a.cos(), y + ry * r * a.sin());
            let u = (0.5 - 0.5 * a.sin() * r + 0.35 * (des(k, sel + 2) - 0.5)).clamp(0.0, 1.0);
            let teinte = if u > 0.5 { mele(c[1], c[0], u * 2.0 - 1.0) } else { mele(c[2], c[1], u * 2.0) };
            let g = f * (0.75 + 0.5 * des(k, sel + 3));
            l.plein(&amande(px, py, g, g * 0.62, 0.4 + 2.3 * des(k, sel + 4) + 0.1 * (t * 1.1 + k as f32).sin()), teinte, teinte);
        }
    });
}

/// Une touffe de fougère : des frondes qui retombent, leurs folioles par paires.
#[allow(clippy::too_many_arguments)]
fn fougere(l: &mut Lot, x: f32, y: f32, h: f32, angles: &[f32], c: [u32; 2], a: f32, t: f32) {
    for (k, &w) in angles.iter().enumerate() {
        let w = w + 0.03 * (t * 0.9 + x * 0.05 + k as f32).sin();
        let g = h * (1.0 - 0.12 * (k % 3) as f32);
        let tige = |u: f32| vec2(x + g * (w * u + 0.55 * w * u * u), y - g * (u - 0.42 * w.abs() * u * u));
        let q: Vec<Vec2> = (0..=8).map(|i| tige(i as f32 / 8.0)).collect();
        let coul = |u: f32| alpha(mele(c[0], c[1], u), a);
        l.fil(&q, h * 0.03, h * 0.008, coul(0.3));
        for i in 1..14 {
            let u = i as f32 / 14.0;
            let (b, d) = (tige(u), (tige(u + 0.05) - tige(u - 0.05)).normalize_or_zero());
            let long = h * 0.27 * ((1.0 - u).powf(0.8) + 0.08) * (u * 7.0).min(1.0);
            for s in [-1.0f32, 1.0] {
                let r = d.y.atan2(d.x) + s * 1.05;
                l.plein(&amande(b.x, b.y, long, h * 0.075, r), coul(u), coul(u));
            }
        }
    }
}

/// Un petit caillou rond, sa mousse et son reflet.
fn caillou(l: &mut Lot, x: f32, y: f32, r: f32, mousse: bool) {
    l.plein(&ellipse(x + r * 0.12, y + r * 0.36, r * 1.12, r * 0.36, 0.0, 14), voile(0x6B5A78, 0.3), voile(0x6B5A78, 0.3));
    let v = lisse(&[(x - r, y + r * 0.3), (x - r * 0.86, y - r * 0.3), (x - r * 0.2, y - r * 0.66), (x + r * 0.6, y - r * 0.5), (x + r, y + r * 0.1), (x + r * 0.7, y + r * 0.42), (x - r * 0.5, y + r * 0.46)]);
    l.plein(&v, hex(0xDDD2DE), hex(0xA699B4));
    if mousse {
        l.plein(&lisse(&[(x - r * 0.84, y - r * 0.24), (x - r * 0.2, y - r * 0.68), (x + r * 0.6, y - r * 0.52), (x + r * 0.8, y - r * 0.2), (x + r * 0.3, y - r * 0.16), (x - r * 0.1, y - r * 0.02), (x - r * 0.5, y - r * 0.12)]), hex(0xC7CE8E), hex(0x9FAE6E));
    } else {
        l.plein(&ellipse(x - r * 0.24, y - r * 0.32, r * 0.42, r * 0.16, -0.2, 10), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.6));
    }
}

/// Un champignon minuscule.
fn champignon(l: &mut Lot, x: f32, y: f32, g: f32, c: u32, d: u32) {
    let v = |x0: f32, y0: f32| vec2(x + x0 * g, y + y0 * g);
    l.plein(&[v(-2.4, 0.0), v(-1.7, -8.0), v(1.7, -8.0), v(2.4, 0.0)], hex(0xFFF6E4), hex(0xE6D0BC));
    l.plein(&lisse(&[(-7.0, -7.0), (-5.6, -12.0), (0.0, -15.0), (5.6, -12.0), (7.0, -7.0), (0.0, -5.8)]).iter().map(|q| v(q.x, q.y)).collect::<Vec<_>>(), hex(c), hex(d));
    l.plein(&ellipse(x - 2.4 * g, y - 11.4 * g, 1.8 * g, 1.1 * g, -0.4, 8), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    futaie(p, t);
    clairiere(p, t);
    rayons(p, t);
    let fini = e.surprise();
    if fini > 0.0 {
        tourbillon(p, t, fini);
    }
    lisiere(p, t);
}

/// Les rangs de troncs, du plus pâle au plus proche, chacun dans sa brume.
fn futaie(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0xF6CF92), (110.0, 0xFBE2B0), (230.0, 0xFFF1D0), (350.0, 0xFFF8E6), (470.0, 0xFBEBC8)]);
    lueur(p, CLAIR.x, CLAIR.y - 30.0, 250.0, 230.0, voile(0xFFFDF2, 0.95));
    let rang = |n: u32, sel: u32, y: f32, d: (f32, f32), vide: f32, c: [u32; 3], brume: f32| {
        lot(p, |l| {
            for k in 0..n {
                let x = (k as f32 + 0.5 + 0.7 * (des(k, sel) - 0.5)) / n as f32 * (L + 40.0) - 20.0;
                if (x - CLAIR.x).abs() < vide {
                    continue;
                }
                let g = d.0 + (d.1 - d.0) * des(k, sel + 1);
                tronc(l, x, y + 10.0 * des(k, sel + 2), g, 22.0 * (des(k, sel + 3) - 0.5), if x < CLAIR.x { 1.0 } else { -1.0 }, c, brume);
                // Une ou deux branches fines, vers le haut.
                for b in 0..2 {
                    let s = if des(k, sel + 5 + b) > 0.5 { 1.0 } else { -1.0 };
                    let y0 = 110.0 + 150.0 * des(k, sel + 7 + b);
                    let r = g * (1.6 + 2.0 * des(k, sel + 9 + b));
                    l.fil(&courbe(&[(x, y0), (x + s * r * 0.5, y0 - r * 0.45), (x + s * r, y0 - r * 1.3)]), g * 0.3, g * 0.08, hex(c[1]));
                }
            }
        });
    };
    rang(19, 1, 384.0, (5.0, 9.0), 12.0, [0xFBEBD2, 0xF6E0C8, 0xF0D6C4], 0.9);
    voute(p, 0, t);
    lueur(p, CLAIR.x, CLAIR.y, 300.0, 120.0, voile(BRUME, 0.6));
    rang(14, 21, 392.0, (10.0, 16.0), 34.0, [0xF7DFC2, 0xEECDB4, 0xE2BDB0], 0.85);
    lueur(p, CLAIR.x, CLAIR.y + 20.0, 330.0, 110.0, voile(BRUME, 0.6));
    rang(10, 41, 404.0, (17.0, 25.0), 66.0, [0xF0CDAC, 0xDDB09C, 0xC99C9C], 0.8);
    voute(p, 1, t);
    // Des buissons pâles, au pied.
    for (k, (x, y, rx, ry)) in [(20.0f32, 398.0f32, 70.0f32, 24.0f32), (150.0, 402.0, 60.0, 18.0), (240.0, 400.0, 36.0, 12.0), (440.0, 402.0, 44.0, 15.0), (540.0, 398.0, 70.0, 22.0), (640.0, 396.0, 60.0, 30.0)].into_iter().enumerate() {
        feuillage(p, x, y, rx, ry, [[0xFBE7BC, 0xF4D6A4, 0xF3DDB8], [0xEDE3B4, 0xDFD3A2, 0xEADFBA]][k % 2], 18, 8.4, t);
    }
    lueur(p, CLAIR.x, CLAIR.y + 40.0, 360.0, 90.0, voile(BRUME, 0.75));
    lot(p, |l| {
        for (x, y, d, w, s) in [(96.0, 428.0, 34.0, 14.0, 1.0), (262.0, 414.0, 23.0, -6.0, 1.0), (446.0, 416.0, 26.0, 8.0, -1.0), (522.0, 430.0, 38.0, -10.0, -1.0)] {
            tronc(l, x, y, d, w, s, [0xE9BD98, 0xC79486, 0xA97F8E], 0.7);
        }
    });
}

/// La voûte : deux profondeurs de feuillage, de plus en plus rousses.
fn voute(p: &Plume, rang: u32, t: f32) {
    let c = [[0xFFF0C4u32, 0xFBDFA2, 0xF8D49A], [0xFCDD9A, 0xF2BC72, 0xE8A568]][rang as usize];
    let n = 8;
    for k in 0..n {
        let x = (k as f32 + 0.5) / n as f32 * (L + 80.0) - 40.0;
        let haut = (x - CLAIR.x).abs() / 340.0;
        let y = if rang == 0 { 66.0 } else { 22.0 } + 46.0 * haut * haut + 16.0 * des(k, 60 + rang);
        feuillage(p, x, y - 20.0, 62.0, 40.0 + 10.0 * des(k, 62 + rang), c, 28, 14.0 + 3.0 * rang as f32, t);
    }
}

fn clairiere(p: &Plume, t: f32) {
    // Le sol sort de la brume.
    nappe(p, |x| 392.0 + 4.0 * (x * 0.03).sin(), 70.0, voile(0xFBE8BE, 0.0), hex(0xF6DDA6));
    nappe(p, |x| 461.0 + 4.0 * (x * 0.03).sin(), H - 455.0, hex(0xF6DDA6), hex(0xDFA76C));
    // Des bosses de mousse, hautes sur les côtés, creuses au milieu.
    let creux_de = |x: f32| ((x - CLAIR.x).abs() / 330.0).powf(1.3);
    for (y, h, b, c, d) in [(446.0, 34.0, 60.0, 0xE3DBA0, 0xEBD7A0), (520.0, 54.0, 80.0, 0xD3D08E, 0xE6C88E), (614.0, 60.0, 96.0, 0xC4C480, 0xDDB47C), (716.0, 62.0, 110.0, 0xB2B472, 0xC99A66)] {
        let f = move |x: f32| y + h * 0.6 - h * creux_de(x) + 5.0 * (x * 0.021 + y).sin() + 2.0 * (x * 0.06 + y).sin();
        nappe(p, move |x| f(x) - 12.0, 12.0, voile(0x8D6E8C, 0.0), voile(0x8D6E8C, 0.2));
        nappe(p, f, b, voile(c, 0.95), voile(d, 0.0));
    }
    // L'ombre des troncs s'allonge vers nous, en éventail depuis la lumière.
    lot(p, |l| {
        for (x, y, d) in [(96.0f32, 430.0f32, 34.0f32), (262.0, 416.0, 22.0), (446.0, 418.0, 26.0), (522.0, 432.0, 38.0), (20.0, 520.0, 80.0), (190.0, 408.0, 18.0), (398.0, 408.0, 14.0), (625.0, 470.0, 90.0)] {
            let v = (vec2(x, y) - vec2(CLAIR.x, 330.0)).normalize();
            let long = 150.0 + d * 3.0;
            l.grille(4, 4, |i, j| {
                let k = i as f32 / 3.0;
                let e = d * (0.6 + 1.3 * k) * [-0.7, -0.4, 0.4, 0.7][j];
                (vec2(x, y) + v * long * k + vec2(e, 0.0), voile(0x7A5A86, if j == 0 || j == 3 { 0.0 } else { 0.24 * (1.0 - k).powf(1.2) }))
            });
        }
    });
    // Le sentier, qui serpente vers la lumière.
    let sentier = [(338.0, 392.0, 4.0), (348.0, 412.0, 8.0), (396.0, 446.0, 16.0), (434.0, 500.0, 27.0), (430.0, 566.0, 40.0), (378.0, 640.0, 53.0), (336.0, 712.0, 68.0), (330.0, 820.0, 92.0)];
    bandeau(p, &sentier.map(|(x, y, d)| (x, y + 3.0, d * 1.06)), 0.35, |k| voile(0xA97C66, 0.05 + 0.28 * k));
    bandeau(p, &sentier, 0.22, |k| alpha(mele(0xFFF7DE, 0xFBDFAC, k), (k * 8.0).min(1.0)));
    let (q, d) = (courbe(&sentier.map(|v| (v.0, v.1))), courbe(&sentier.map(|v| (v.2, 0.0))));
    lot(p, |l| {
        for (s, sel) in [(-1.0f32, 100), (1.0, 110)] {
            for (i0, n) in [(6usize, 26u32), (18, 34), (28, 40)] {
                litiere(l, n, sel + i0 as u32, 4.0 + 0.24 * i0 as f32, |a, b| {
                    let v = i0 as f32 + a * (q.len() - 2 - i0).min(13) as f32;
                    let (i, r) = (v as usize, v.fract());
                    let m = q[i].lerp(q[i + 1], r);
                    (m.x + s * (d[i].x + (d[i + 1].x - d[i].x) * r) * (1.24 - 0.34 * b * b), m.y + 6.0 * b)
                });
            }
        }
    });
    ruisseau(p, t);
    // Les feuilles tombées : petites et serrées au loin, larges devant.
    lot(p, |l| {
        for k in 0..280u32 {
            let u = (k as f32 + des(k, 71)) / 280.0;
            let y = 408.0 + 392.0 * u.powf(1.15);
            let x = des(k, 72) * (L + 20.0) - 10.0;
            let g = 3.4 + 11.0 * u * (0.7 + 0.6 * des(k, 73));
            let a = des(k, 74) * TAU;
            let c = hex(ROUX[(des(k, 75) * 6.99) as usize]);
            let f = 0.4 + 0.55 * u;
            let q = amande(0.0, 0.0, g, g * 0.6, a).map(|v| vec2(x + v.x, y + v.y * 0.55));
            if u > 0.3 {
                l.plein(&q.map(|v| v + vec2(0.5, 1.4)), voile(0x7A4A4A, 0.22 * f), voile(0x7A4A4A, 0.22 * f));
            }
            l.plein(&q, alpha(c, f), alpha(c, f));
        }
    });
}

/// Le ruisseau : ses rives, son eau où l'or se reflète, ses pierres.
fn ruisseau(p: &Plume, t: f32) {
    let c = [(318.0, 396.0, 2.0), (296.0, 412.0, 4.5), (262.0, 440.0, 8.0), (236.0, 486.0, 13.0), (232.0, 544.0, 19.0), (222.0, 602.0, 27.0), (176.0, 652.0, 34.0), (92.0, 682.0, 40.0), (-30.0, 690.0, 44.0)];
    bandeau(p, &c.map(|(x, y, d)| (x, y - 1.0, d * 1.24 + 1.0)), 0.2, |k| alpha(mele(0xE6D2A0, 0xA98A6A, k), (k * 9.0).min(1.0)));
    bandeau(p, &c.map(|(x, y, d)| (x, y + 1.0, d * 1.05)), 0.1, |k| alpha(mele(0xF2F4E6, 0x8DBFC6, 0.1 + k), (k * 9.0).min(1.0)));
    bandeau(p, &c.map(|(x, y, d)| (x + d * 0.2, y + d * 0.12, d * 0.55)), 0.5, |k| alpha(mele(0xFFFBEA, 0xBFE0DE, k), 0.7));
    let q = courbe(&c.map(|v| (v.0, v.1)));
    let e = courbe(&c.map(|v| (v.2, 0.0)));
    lot(p, |l| {
        for k in 0..30u32 {
            let u = (des(k, 81) + t * 0.012).fract();
            let i = ((u * (q.len() - 1) as f32) as usize).min(q.len() - 2);
            let m = q[i].lerp(q[i + 1], (u * (q.len() - 1) as f32).fract());
            let d = (q[i + 1] - q[i]).normalize_or_zero();
            let g = e[i].x;
            let b = m + vec2(-d.y, d.x) * vec2(1.0, 0.5) * g * 1.5 * (des(k, 82) - 0.5);
            let r = d * g * (0.35 + 0.4 * des(k, 83));
            let f = (u * PI).sin() * (0.55 + 0.35 * (t * 1.3 + k as f32 * 2.0).sin());
            l.fil(&[b - r, b - r * 0.3 + vec2(0.0, 0.8), b + r * 0.4, b + r], 1.0 + g * 0.05, 0.6, voile(if k % 4 == 0 { 0xFFE3A0 } else { 0xFFFFFF }, f.max(0.0)));
        }
        for (x, y, r, m) in [(278.0, 424.0, 5.0, false), (250.0, 466.0, 7.0, true), (222.0, 500.0, 8.0, false), (254.0, 522.0, 10.0, true), (212.0, 560.0, 11.0, true), (256.0, 586.0, 12.0, false), (248.0, 626.0, 15.0, true), (186.0, 622.0, 12.0, false), (196.0, 684.0, 17.0, false), (150.0, 700.0, 13.0, true), (120.0, 662.0, 11.0, false), (20.0, 662.0, 15.0, true), (60.0, 716.0, 18.0, true), (4.0, 722.0, 14.0, false)] {
            caillou(l, x, y, r, m);
        }
    });
}

/// De grands rayons obliques, et la poussière d'or qui flotte dedans.
fn rayons(p: &Plume, t: f32) {
    // L'ombre des côtés, d'où ils se détachent.
    for s in [0.0f32, 1.0] {
        lot(p, |l| l.grille(5, 5, |i, j| {
            let (k, y) = (j as f32 / 4.0, [-10.0, 200.0, 420.0, 560.0, 800.0][i]);
            (vec2(L * s + (1.0 - 2.0 * s) * 270.0 * k, y), voile(0x8E6296, [0.3, 0.42, 0.4, 0.2, 0.14][i] * (1.0 - k).powf(1.3)))
        }));
    }
    lot(p, |l| {
        for (k, (x, d, a)) in [(-190.0f32, 30.0f32, 0.5f32), (-96.0, 16.0, 0.4), (-20.0, 40.0, 0.62), (84.0, 17.0, 0.5), (150.0, 46.0, 0.7), (258.0, 20.0, 0.5), (330.0, 38.0, 0.6), (438.0, 18.0, 0.45), (500.0, 28.0, 0.5)].into_iter().enumerate() {
            let a = a * (0.85 + 0.15 * (t * 0.35 + k as f32 * 1.9).sin());
            let x = x + 5.0 * (t * 0.13 + k as f32).sin();
            l.grille(6, 5, |i, j| {
                let k = i as f32 / 5.0;
                let y = -20.0 + 690.0 * k;
                let e = d * (0.8 + 1.1 * k) * [-1.0, -0.5, 0.0, 0.5, 1.0][j];
                let v = [0.0, 0.7, 1.0, 0.7, 0.0][j] * (k * 5.0).min(1.0) * (1.0 - k).powf(0.8);
                (vec2(x + 0.5 * y + e, y), voile(0xFFF0B8, (1.25 * a * v).min(0.9)))
            });
        }
        for k in 0..46u32 {
            let (u, v) = (des(k, 91), des(k, 92));
            let x = 40.0 + 560.0 * u + 14.0 * (t * 0.21 + k as f32).sin();
            let y = 90.0 + 470.0 * (v - t * 0.006 * (0.5 + des(k, 93))).rem_euclid(1.0);
            let r = 1.0 + 1.6 * des(k, 94);
            let a = 0.35 + 0.5 * (t * (0.5 + 0.5 * des(k, 95)) + k as f32 * 2.3).sin().max(0.0);
            l.plein(&ellipse(x, y, r, r, 0.0, 8), voile(0xFFFDEC, a), voile(0xFFFDEC, a));
        }
    });
}

/// La surprise : les feuilles montent en spirale, puis retombent en gerbe.
fn tourbillon(p: &Plume, t: f32, fini: f32) {
    const PIED: Vec2 = vec2(376.0, 474.0);
    // Trois brins d'une même vis, étroite au sol, large sous la voûte ; elle tourne.
    let vis = |s: f32, brin: f32| {
        let a = s.powf(0.8) * TAU * 2.2 + brin * TAU / 3.0 - t * 0.7;
        let r = 10.0 + 146.0 * s.powf(1.1);
        (PIED + vec2(r * a.cos() + 12.0 * (s * 4.0 + t * 0.4).sin() * s, 0.22 * r * a.sin() - 400.0 * s), a)
    };
    lueur(p, PIED.x, 262.0, 190.0, 280.0, voile(0xFFCF5A, 0.5 * fini));
    lueur(p, PIED.x, PIED.y, 96.0, 26.0, voile(0xFFE894, 0.95 * fini));
    // Le souffle d'or : vif quand il passe devant, voilé quand il passe derrière.
    lot(p, |l| {
        for brin in 0..3 {
            l.grille(46, 5, |i, j| {
                let s = i as f32 / 45.0;
                let (v, a) = vis(s, brin as f32);
                let e = (4.0 + 15.0 * s) * (1.0 + 0.4 * a.sin()) * [-1.0, -0.5, 0.0, 0.5, 1.0][j];
                let f = fini * (0.56 + 0.4 * a.sin()) * (s * PI).sin().max(0.0).powf(0.5);
                let c = [0xFFAE34, 0xFFC352, 0xFFFBE2, 0xFFC352, 0xFFAE34][j];
                (v + vec2(0.0, e), voile(c, f * [0.0, 0.66, 1.0, 0.66, 0.0][j]))
            });
        }
    });
    lot(p, |l| {
        const N: u32 = 140;
        // D'abord les feuilles de derrière.
        for devant in [false, true] {
            for k in 0..N {
                let u = ((k as f32 + 0.6 * des(k, 120)) / N as f32 + t * 0.05).fract();
                let brin = (k % 3) as f32 + 0.34 * (des(k, 121) - 0.5);
                let (v, a, f) = if u < 0.74 {
                    let s = u / 0.74;
                    let (v, a) = vis(s, brin);
                    (v, a, (s * 9.0).min(1.0))
                } else {
                    // Elles s'écartent, planent et retombent en gerbe.
                    let w = (u - 0.74) / 0.26;
                    let (v, a) = vis(1.0, brin);
                    let s = if des(k, 122) > 0.45 { 1.0 } else { -1.0 };
                    (v + vec2(s * (30.0 + 100.0 * des(k, 123)) * w.sqrt() + 14.0 * (w * 9.0 + k as f32).sin() * w, 430.0 * w.powf(1.8) - 26.0 * (w * PI).sin()), a, (1.0 - w).powf(0.6))
                };
                if (a.sin() > 0.0) != devant {
                    continue;
                }
                let g = (20.5 + 5.0 * a.sin()) * (0.8 + 0.45 * des(k, 124)) * (0.6 + 0.55 * u.min(0.74));
                let r = a + 1.2 + t * 0.6 + 4.0 * des(k, 125);
                let e = g * (0.32 + 0.34 * (t * 1.1 + k as f32 * 1.7).sin().abs());
                let c = [0xFFC232u32, 0xFF9E2C, 0xFFD860, 0xF27C2C, 0xFFCB45][(des(k, 126) * 4.99) as usize];
                let f = fini * f * (0.86 + 0.14 * a.sin());
                let q = amande(v.x, v.y, g, e, r).map(|w| w - Vec2::from_angle(r) * g * 0.5);
                l.plein(&q, alpha(mix(hex(c), WHITE, 0.22), f), alpha(hex(c), f));
                l.fil(&[q[0], q[3]], 1.6, 0.6, voile(0xB9561E, 0.7 * f));
            }
        }
        // Des étincelles, dans le tourbillon.
        for k in 0..26u32 {
            let s = (des(k, 127) + t * 0.03).fract();
            let (v, _) = vis(s, 3.0 * des(k, 128));
            let r = 1.4 + 1.8 * des(k, 129);
            let f = fini * (s * PI).sin() * (0.5 + 0.5 * (t * 1.6 + k as f32 * 2.0).sin());
            l.plein(&ellipse(v.x, v.y, r, r, 0.0, 8), voile(0xFFFBE0, f), voile(0xFFFBE0, f));
        }
    });
}

/// Les deux grands arbres des bords, et la voûte la plus proche.
fn lisiere(p: &Plume, t: f32) {
    let (bois, sillon) = ([0xDBAA8E, 0xAC7C7C, 0x866278], [0x64465F, 0xE3B79C]);
    lot(p, |l| {
        // À droite, la grosse branche, de la mousse sur le dos, ses rameaux.
        let b = courbe(&[(650.0, 282.0), (596.0, 254.0), (530.0, 241.0), (450.0, 235.0), (380.0, 233.0), (326.0, 227.0), (298.0, 208.0)]);
        let n = b.len();
        let bord = |i: usize, u: f32| {
            let k = i as f32 / (n - 1) as f32;
            let d = (b[(i + 1).min(n - 1)] - b[i.saturating_sub(1)]).normalize_or_zero();
            b[i] + vec2(-d.y, d.x) * (23.0 - 19.0 * k.powf(2.2) + 16.0 * (-k * 9.0).exp()) * u
        };
        for q in [&[(384.0f32, 222.0f32), (366.0, 210.0), (358.0, 198.0)][..], &[(330.0, 228.0), (306.0, 230.0), (298.0, 244.0)], &[(472.0, 226.0), (462.0, 208.0), (466.0, 192.0)]] {
            l.fil(&courbe(q), 6.0, 1.6, hex(bois[1]));
        }
        l.grille(n, 5, |i, j| (bord(i, [1.0, 0.7, 0.2, -0.5, -1.0][j]), [mele(bois[0], bois[1], 0.3), hex(bois[0]), hex(bois[1]), hex(bois[2]), mele(bois[2], bois[1], 0.35)][j]));
        for (i, m, u) in [(4usize, 5usize, 0.1f32), (9, 6, -0.4), (14, 5, 0.3), (17, 7, -0.2), (24, 5, 0.1), (11, 4, 0.5)] {
            l.fil(&(i..=(i + m).min(n - 1)).map(|i| bord(i, u)).collect::<Vec<_>>(), 2.6, 1.0, voile(sillon[0], 0.5));
        }
        l.grille(17, 3, |i, j| {
            let v = bord(5 + i, 1.0);
            let e = (i as f32 / 16.0 * PI).sin() * (4.0 + 2.4 * (i as f32 * 2.1).sin());
            (v + vec2(0.0, [-e * 0.7, 0.0, e * 1.3][j]), hex([0xD3D592, 0xB4BF78, 0x95A266][j]))
        });
        // À gauche, le tronc creux ; à droite, l'énorme tronc.
        for (x, y, d, w, s, sel) in [(2.0f32, 566.0f32, 98.0f32, -14.0f32, 1.0f32, 130u32), (652.0, 640.0, 122.0, 12.0, -1.0, 140)] {
            tronc(l, x, y, d, w, s, bois, 0.05);
            // Une racine qui court vers la clairière.
            l.fil(&courbe(&[(x + s * d * 0.5, y - 26.0), (x + s * d * 0.82, y - 4.0), (x + s * d * 1.14, y + 8.0)]), 22.0, 3.0, hex(bois[1]));
            ecorce(l, x, y, d, w, 22, sel, sillon);
        }
        // Le creux, sombre, sa lèvre claire.
        l.plein(&lisse(&[(6.0, 456.0), (22.0, 452.0), (34.0, 474.0), (35.0, 504.0), (26.0, 526.0), (8.0, 530.0), (-6.0, 508.0), (-6.0, 474.0)]), hex(0xD9A98E), hex(0xB98886));
        l.plein(&lisse(&[(7.0, 463.0), (19.0, 460.0), (28.0, 478.0), (29.0, 503.0), (21.0, 520.0), (7.0, 523.0), (-6.0, 504.0), (-6.0, 476.0)]), hex(0x4F3550), hex(0x7A5468));
        // La mousse, par coussins ; les champignons en console.
for (x, y, h, r, s) in [(43.0f32, 350.0f32, 84.0f32, 8.0f32, 1.0f32), (606.0, 338.0, 60.0, 7.0, -1.0), (603.0, 516.0, 96.0, 9.0, -1.0)] {
            for k in 0..8u32 {
                let u = k as f32 / 7.0;
                let g = r * (0.6 + 0.7 * des(k, y as u32)) * (0.5 + (u * PI).sin());
                let (cx, cy) = (x + s * (3.0 * u - g * 0.7), y + h * u);
                l.plein(&bosses(cx, cy, g, g * 1.1, 5, 0.2, k as f32), hex(0xC9CE8C), hex(0x9DAC70));
                l.plein(&ellipse(cx + s * g * 0.2, cy - g * 0.3, g * 0.4, g * 0.3, 0.0, 8), voile(0xEDEBB4, 0.7), voile(0xEDEBB4, 0.4));
            }
        }
        for (x, y, rx, ry) in [(48.0f32, 550.0f32, 18.0f32, 20.0f32), (22.0, 560.0, 26.0, 14.0), (598.0, 622.0, 24.0, 20.0), (622.0, 634.0, 30.0, 16.0)] {
            l.plein(&bosses(x, y, rx, ry, 7, 0.16, y), hex(0xC9CE8C), hex(0x93A268));
            for k in 0..9 {
                l.plein(&ellipse(x + rx * 1.3 * (des(k, x as u32) - 0.5), y + ry * 1.3 * (des(k, y as u32) - 0.6), 2.2, 1.7, 0.0, 6), voile(0xE9E8B0, 0.7), voile(0xE9E8B0, 0.7));
            }
        }
        for (x, y, r) in [(604.0, 470.0, 17.0), (608.0, 488.0, 13.0), (46.0, 300.0, 13.0), (45.0, 314.0, 10.0)] {
            l.plein(&lisse(&[(x - r, y), (x - r * 0.6, y - r * 0.44), (x + r * 0.6, y - r * 0.44), (x + r, y), (x, y + r * 0.3)]), hex(0xF7C98C), hex(0xD9885C));
            l.plein(&lisse(&[(x - r * 0.96, y + 0.6), (x, y - r * 0.02), (x + r * 0.96, y + 0.6), (x, y + r * 0.34)]), hex(0xFFF3DC), hex(0xFFF3DC));
        }
        // Le pied des deux arbres se perd dans les feuilles, les fougères et les petits champignons.
        fougere(l, 86.0, 566.0, 44.0, &[-0.7, -0.2, 0.35, 0.8], [0xB9A458, 0xDCCB7C], 1.0, t);
        fougere(l, 566.0, 648.0, 50.0, &[-0.9, -0.4, 0.1, 0.6], [0xB9A458, 0xDCCB7C], 1.0, t);
        litiere(l, 64, 150, 11.0, |a, b| (-6.0 + 116.0 * a, 566.0 + 12.0 * b + 6.0 * (a * 3.0).sin()));
        litiere(l, 76, 160, 12.0, |a, b| (528.0 + 126.0 * a, 641.0 + 14.0 * b + 8.0 * (a * 3.0).sin()));
        for (x, y, g, c, d) in [(98.0, 577.0, 0.9, 0xE98A6A, 0xC75B48), (108.0, 580.0, 0.7, 0xE98A6A, 0xC75B48), (552.0, 656.0, 1.1, 0xF2C27C, 0xD98E54), (540.0, 660.0, 0.8, 0xF2C27C, 0xD98E54), (268.0, 560.0, 0.8, 0xF2C27C, 0xD98E54), (276.0, 563.0, 0.6, 0xF2C27C, 0xD98E54), (600.0, 742.0, 1.3, 0xE98A6A, 0xC75B48), (612.0, 747.0, 0.9, 0xE98A6A, 0xC75B48), (164.0, 740.0, 0.9, 0xF2C27C, 0xD98E54), (156.0, 743.0, 0.7, 0xF2C27C, 0xD98E54)] {
            champignon(l, x, y, g, c, d);
        }
        // Un brin de pin, tombé là.
        for (x, y, a) in [(184.0f32, 781.0f32, 2.9f32), (186.0, 784.0, 3.3), (184.0, 787.0, 2.6), (188.0, 780.0, 3.7), (292.0, 786.0, 0.3), (294.0, 784.0, -0.2), (290.0, 788.0, 0.7)] {
            let v = vec2(a.cos(), a.sin() * 0.7);
            l.fil(&[vec2(x, y), vec2(x, y) + v * 17.0 + vec2(0.0, -1.4), vec2(x, y) + v * 34.0], 3.6, 1.2, hex(0x9DB06C));
        }
        // Les dernières feuilles des rameaux.
        for (k, (x, y)) in [(358.0f32, 198.0f32), (364.0, 208.0), (298.0, 244.0), (305.0, 231.0), (298.0, 206.0), (303.0, 215.0), (466.0, 192.0), (463.0, 206.0)].into_iter().enumerate() {
            let a = -0.6 + 3.6 * des(k as u32, 170) + 0.1 * (t * 1.2 + k as f32).sin();
            l.plein(&amande(x, y, 19.0, 11.0, a), hex(ROUX[k % 4]), hex(ROUX[(k + 1) % 4]));
        }
        // Quelques feuilles descendent, sans se presser.
        for k in 0..10u32 {
            let u = (des(k, 180) + t * (0.018 + 0.012 * des(k, 181))).fract();
            let (x, y) = (30.0 + 590.0 * des(k, 182) + 34.0 * (u * 15.0 + k as f32).sin(), 60.0 + 720.0 * u);
            let g = 12.0 + 6.0 * des(k, 183);
            let e = g * (0.34 + 0.3 * (u * 26.0 + k as f32).sin().abs());
            let a = (u * 8.0).min(1.0) * ((1.0 - u) * 8.0).min(1.0);
            let c = ROUX[(des(k, 184) * 4.99) as usize];
            l.plein(&amande(x, y, g, e, 0.9 + 0.9 * (u * 15.0 + 1.2 + k as f32).sin()), alpha(mix(hex(c), WHITE, 0.25), a), voile(c, a));
        }
    });
    for (x, y, rx, ry, c) in [(604.0, 2.0, 92.0, 54.0, 1), (40.0, -2.0, 98.0, 56.0, 0), (184.0, -18.0, 92.0, 42.0, 1), (474.0, -20.0, 80.0, 40.0, 0)] {
        feuillage(p, x, y, rx, ry, [[0xF5B467, 0xDD8A55, 0xBD6A4E], [0xF7C272, 0xE39C5A, 0xC67A54]][c], 52, 19.0, t);
    }
}

/// Au premier plan, dans les coins : des fougères rousses et des feuilles, un peu floues.
fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    lot(p, |l| {
        for (dx, dy, a) in [(-1.8, 0.8, 0.42), (0.0, 0.0, 0.74)] {
            fougere(l, -4.0 + dx, 812.0 + dy, 92.0, &[-0.3, 0.02, 0.3], [0x8E4F46, 0xDE955C], a, t);
            fougere(l, 8.0 + dx, 826.0 + dy, 72.0, &[0.5, 0.95], [0x8E4F46, 0xE3A263], a, t);
            fougere(l, 650.0 + dx, 814.0 + dy, 112.0, &[0.2, -0.08, -0.34], [0x8E4F46, 0xDE955C], a, t);
            fougere(l, 622.0 + dx, 828.0 + dy, 60.0, &[-0.4, 0.4], [0x8E4F46, 0xE3A263], a, t);
        }
    });
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

fn gland(p: &Plume, vie: Option<f32>) {
    // Un culbuto : il penche, se redresse.
    let q = p.plie(vec2(0.0, -40.0), 0.17 + 0.13 * onde(vie, 3.4, 0.0), 1.0, 1.0).va(-4.0, 0.0);
    // La queue et sa feuille de chêne.
    let f = q.va(-1.0, -119.0).plie(Vec2::ZERO, -0.12 + 0.09 * onde(vie, 2.3, 0.8), 1.0, 1.0);
    let feuille = chene(66.0, 19.0);
    creux(&f.trait_de(4.0), &feuille, hex(0xF6B65C), hex(0xDD7A3C));
    pan(&f, &feuille.iter().map(|v| vec2(v.x * 0.94 + 2.0, v.y.min(0.0) * 0.8)).collect::<Vec<_>>(), voile(0xFFE9A8, 0.6), voile(0xFFE9A8, 0.3));
    lot(&f, |l| {
        l.trace(&courbe(&[(2.0, 0.0), (30.0, -1.4), (55.0, 0.0)]), 2.6, false);
        for (x, d) in [(16.0f32, 10.0f32), (30.0, 11.0), (43.0, 8.0)] {
            for s in [-1.0, 1.0] {
                l.trace(&[vec2(x, -0.6), vec2(x + d * 0.7, s * d)], 2.0, false);
            }
        }
    });
    membre(&q.trait_de(4.0), &courbe(&[(0.0, -108.0), (0.0, -118.0), (-6.0, -129.0)]), |k| 11.0 + 2.0 * k, hex(0xB98250), hex(0xD9A56C));
    // La noix, luisante, ses fines rayures.
    let noix = lisse(&symetrie(&[(0.0, 1.0), (7.0, -4.0), (24.0, -12.0), (38.0, -30.0), (43.0, -52.0), (41.0, -78.0), (0.0, -84.0)]));
    q.forme(&noix, hex(0xF3E488), hex(0xB59A40));
    lot(&q, |l| {
        for u in [-0.72f32, -0.4, -0.05, 0.3, 0.62] {
            l.fil(&courbe(&[(u * 39.0, -66.0), (u * 41.0, -46.0), (u * 32.0, -24.0), (u * 14.0, -8.0)]), 2.2, 0.8, voile(0xA9692E, 0.4));
        }
    });
    q.plein(&lisse(&[(39.0, -66.0), (40.0, -48.0), (35.0, -30.0), (20.0, -12.0), (4.0, -4.0), (18.0, -20.0), (27.0, -40.0), (30.0, -66.0)]), voile(0x8A4A34, 0.32), voile(0x8A4A34, 0.32));
    q.plein(&lisse(&[(-34.0, -62.0), (-24.0, -62.0), (-25.0, -42.0), (-19.0, -26.0), (-24.0, -24.0), (-33.0, -40.0)]), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.35));
    q.rond(-15.0, -19.0, 2.6, voile(0xFFFFFF, 0.6));
    q.plein(&lisse(&[(-42.0, -70.0), (0.0, -62.0), (42.0, -70.0), (41.0, -56.0), (0.0, -51.0), (-41.0, -56.0)]), voile(0x7A3F2A, 0.42), voile(0x7A3F2A, 0.12));
    if let Some(t) = vie {
        // Une coccinelle se promène sur la noix.
        let a = t * 0.45;
        let c = q.va(3.0 + 17.0 * a.sin(), -35.0 + 8.0 * (a * 2.0).sin()).plie(Vec2::ZERO, if a.cos() > 0.0 { 1.3 } else { -1.3 } * (a.cos().abs() * 5.0).min(1.0), 1.0, 1.0).trait_de(2.2);
        c.forme(&ellipse(0.0, -6.0, 4.4, 3.6, 0.0, 12), c.encre, c.encre);
        c.forme(&ellipse(0.0, 0.0, 6.6, 7.4, 0.0, 18), hex(0xF9705A), hex(0xCF3B3C));
        lot(&c, |l| {
            l.trace(&[vec2(0.0, -7.0), vec2(0.0, 7.0)], 1.7, false);
            for (x, y) in [(-3.4, -2.4), (3.4, -2.4), (-3.0, 3.0), (3.0, 3.0)] {
                l.plein(&ellipse(x, y, 1.6, 1.6, 0.0, 8), c.encre, c.encre);
            }
        });
    }
    // Le chapeau : ses écailles, rang par rang, de plus en plus petites.
    let chapeau = lisse(&symetrie(&[(0.0, -61.0), (28.0, -63.0), (48.0, -68.0), (55.0, -78.0), (47.0, -97.0), (26.0, -111.0), (0.0, -115.0)]));
    q.forme(&chapeau, hex(0xC98A56), hex(0x8E5636));
    lot(&q, |l| {
        for r in 0..6 {
            let k = r as f32 / 6.0;
            let (y, w) = (-69.0 - 42.0 * k.powf(0.86), 51.0 * (1.0 - k * k * 0.86).sqrt());
            let n = 8 - r;
            for i in 0..n {
                let a = ((i as f32 + 0.5) / n as f32 - 0.5) * 2.9;
                let (x, e) = (w * a.sin() * 0.96, w * 2.0 / n as f32 * (0.32 + 0.44 * a.cos()));
                let (y, h) = (y + 5.0 * a.cos() * (1.0 - k), 12.0 - 5.0 * k);
                let clair = 0.5 - 0.42 * a.sin() + 0.2 * k;
                l.cerne(&lisse(&[(x - e, y - h * 0.6), (x - e * 0.8, y + h * 0.1), (x, y + h * 0.56), (x + e * 0.8, y + h * 0.1), (x + e, y - h * 0.6), (x, y - h)]), 2.2, mele(0xC07E50, 0xF2C48C, clair), mele(0x8F5636, 0xC98A58, clair));
            }
        }
    });
    cercle(&q, &chapeau, 4.5);
    q.plein(&ellipse(-27.0, -94.0, 9.0, 4.4, -0.62, 16), voile(0xFFFFFF, 0.55), voile(0xFFFFFF, 0.3));
}

/// La feuille d'érable : ses pointes et ses creux, à droite de la nervure, du pied à la cime.
const ERABLE: [(f32, f32); 14] = [(3.0, -37.0), (15.0, -41.0), (31.0, -33.0), (28.0, -46.0), (57.0, -58.0), (50.0, -68.0), (69.0, -90.0), (50.0, -87.0), (44.0, -101.0), (22.0, -81.0), (33.0, -113.0), (20.0, -110.0), (16.0, -126.0), (0.0, -146.0)];

fn erable(p: &Plume, vie: Option<f32>) {
    // Elle se balance, se présente de biais, revient.
    let d = onde(vie, 5.2, 0.0);
    let q = p.va(5.0 * d, 3.0 * onde(vie, 2.6, 0.5)).plie(vec2(0.0, -76.0), -0.3 + 0.3 * d, 1.0 - 0.36 * onde(vie, 6.6, 1.0).powi(2), 1.0);
    membre(&q.trait_de(3.8), &courbe(&[(0.0, -44.0), (2.0, -26.0), (10.0, -10.0), (22.0, -2.0)]), |k| 7.0 + 2.6 * k, hex(0xE9A050), hex(0xC96A3C));
    // Le contour : entre deux points, le bord se creuse un peu vers le cœur.
    let tour: Vec<(f32, f32)> = ERABLE.iter().copied().chain(ERABLE.iter().rev().skip(1).map(|v| (-v.0, v.1))).collect();
    let n = tour.len();
    let coeur = vec2(0.0, -72.0);
    let contour: Vec<Vec2> = (0..n).flat_map(|i| {
        let (a, b) = (Vec2::from(tour[i]), Vec2::from(tour[(i + 1) % n]));
        [a, a.lerp(b, 0.34).lerp(coeur, 0.045), a.lerp(b, 0.67).lerp(coeur, 0.045)]
    }).collect();
    creux(&q, &contour, hex(0xF98A5C), hex(0xCB3D3E));
    // L'or, au cœur et le long des nervures ; la moitié droite dans l'ombre.
    let dans = |k: f32| -> Vec<Vec2> { contour.iter().map(|v| coeur.lerp(*v, k)).collect() };
    pan(&q, &dans(0.8), voile(0xFFA45C, 0.7), voile(0xEE6A44, 0.6));
    pan(&q, &dans(0.6), voile(0xFFC864, 0.75), voile(0xF9964A, 0.7));
    pan(&q, &dans(0.36), voile(0xFFE58E, 0.8), voile(0xFFC05A, 0.7));
    let droite: Vec<Vec2> = contour.iter().map(|v| coeur.lerp(*v, 0.97)).filter(|v| v.x >= -0.1).collect();
    pan(&q, &droite, voile(0x9A2A44, 0.16), voile(0x9A2A44, 0.2));
    // Les nervures : une par lobe, chacune avec ses barbes.
    lot(&q, |l| {
        for (x, y, m) in [(0.0f32, -136.0f32, 4), (60.0, -86.0, 3), (-60.0, -86.0, 3), (26.0, -37.0, 1), (-26.0, -37.0, 1)] {
            let (a, b) = (vec2(0.0, -46.0), vec2(x, y));
            l.fil(&[a, a.lerp(b, 0.5) + vec2(0.0, -x.abs() * 0.03), b], 3.6, 1.2, hex(0xA9323A));
            for k in 1..=m {
                let c = a.lerp(b, 0.16 + 0.66 * k as f32 / (m + 1) as f32 + 0.06);
                let v = (b - a).normalize();
                let e = if m == 1 { 6.0 } else { 14.0 - 1.6 * k as f32 };
                for s in [-1.0f32, 1.0] {
                    l.fil(&[c, c + (v * 0.8 + vec2(-v.y, v.x) * s * 0.8) * e], 2.2, 0.8, voile(0xA9323A, 0.85));
                }
            }
        }
        for (x, y, r) in [(-38.0, -76.0, 2.2), (-14.0, -104.0, 1.8), (30.0, -66.0, 2.0), (12.0, -88.0, 1.6), (-24.0, -58.0, 1.7)] {
            l.plein(&ellipse(x, y, r, r, 0.0, 8), voile(0xB03A3C, 0.6), voile(0xB03A3C, 0.6));
        }
    });
    q.plein(&poly(&[(-7.0, -122.0), (-3.4, -127.0), (-3.4, -100.0), (-7.0, -98.0)]), voile(0xFFFFFF, 0.5), voile(0xFFFFFF, 0.1));
    q.plein(&poly(&[(-58.0, -84.0), (-48.0, -83.0), (-30.0, -68.0), (-36.0, -70.0)]), voile(0xFFFFFF, 0.5), voile(0xFFFFFF, 0.1));
}

/// Une écaille de pomme de pin, posée par son pied à l'origine : large, pointue, sa lèvre claire.
fn ecaille(p: &Plume, g: f32, k: f32, saillie: bool) {
    let v = |pts: &[(f32, f32)]| -> Vec<Vec2> { lisse(pts).into_iter().map(|v| v * g).collect() };
    let bord = v(&[(-15.0, 5.0), (-19.0, -4.0), (-12.0, -12.0), (-3.0, -16.0), (0.0, -20.0), (3.0, -16.0), (12.0, -12.0), (19.0, -4.0), (15.0, 5.0), (0.0, 9.0)]);
    // Seules les écailles du bord dépassent du fruit : les autres ne comptent pas dans la silhouette ni dans la lueur.
    if saillie && !matches!(p.mode, Mode::Peint(_)) {
        p.forme(&bord, WHITE, WHITE);
    }
    lot(p, |l| {
        l.cerne(&bord, p.ep, mele(0xD99E6C, 0xB4764F, k), mele(0x8E5640, 0x6B3C32, k));
        l.plein(&v(&[(-16.4, -4.4), (-11.0, -10.4), (0.0, -15.6), (11.0, -10.4), (16.4, -4.4), (9.0, -6.6), (0.0, -9.6), (-9.0, -6.6)]), mele(0xFFEBC8, 0xEDC598, k), mele(0xF7D2A2, 0xD9A67A, k));
        l.fil(&[vec2(0.0, -7.6) * g, vec2(0.0, 1.0) * g], 2.6, 1.0, voile(0x5A2E26, 0.5));
    });
}

fn pomme(p: &Plume, vie: Option<f32>) {
    // Elle roule un peu sur son assise.
    let r = 0.09 + 0.08 * onde(vie, 3.9, 0.0);
    let q = p.va(12.0 * (r - 0.09), 0.0).plie(vec2(0.0, -30.0), r, 1.0, 1.0);
    q.forme(&lisse(&[(-24.0, -2.0), (-38.0, -30.0), (-32.0, -64.0), (-12.0, -100.0), (0.0, -108.0), (12.0, -100.0), (32.0, -64.0), (38.0, -30.0), (24.0, -2.0), (0.0, 1.0)]), hex(0x7A4838), hex(0x5E342C));
    let ouvre = geste(vie, 5.2, 2.6, 0.6);
    // Du haut vers le bas, chaque rang couvre le pied du précédent : (hauteur, demi-largeur, écailles, taille).
    for (r, (y, w, n, g)) in [(-104.0f32, 0.0f32, 1usize, 0.66f32), (-94.0, 9.0, 2, 0.74), (-83.0, 18.0, 3, 0.8), (-71.0, 25.0, 4, 0.84), (-59.0, 32.0, 3, 0.98), (-46.0, 36.0, 4, 1.0), (-33.0, 38.0, 5, 0.98), (-20.0, 34.0, 4, 1.0), (-6.0, 26.0, 4, 0.82)].into_iter().enumerate() {
        // Les bords d'abord, le milieu par-dessus.
        let mut rang: Vec<usize> = (0..n).collect();
        rang.sort_by_key(|&i| std::cmp::Reverse((2 * i as i32 - n as i32 + 1).abs()));
        for i in rang {
            let u = if n == 1 { 0.0 } else { 2.0 * i as f32 / (n - 1) as f32 - 1.0 };
            let libre = if r == 4 && i == n - 1 { ouvre } else { 0.0 };
            let e = q.va(u * w, y + 3.4 * (1.0 - u * u)).plie(Vec2::ZERO, u * (0.62 + 0.04 * r as f32) + 0.55 * libre, 1.0 - 0.14 * u.abs(), 1.0 + 0.2 * libre).trait_de(3.0);
            ecaille(&e, g, (0.34 + 0.4 * u + 0.03 * r as f32).clamp(0.0, 1.0), u.abs() > 0.9 || n < 3);
        }
    }
    // La goutte de résine : elle s'étire, brille.
    let k = 3.0 * geste(vie, 4.6, 2.4, 0.0);
    q.trait_de(2.8).forme(&lisse(&[(-15.0, -50.0), (-9.0, -39.0), (-9.6, -29.0 + k), (-16.0, -24.0 + k * 1.3), (-22.4, -29.0 + k), (-22.0, -39.0)]), hex(0xFFDF84), hex(0xF29A34));
    q.plein(&ellipse(-18.4, -35.0, 1.9, 4.2, 0.1, 10), voile(0xFFFFFF, 0.95), voile(0xFFFFFF, 0.7));
    q.rond(-13.0, -28.4, 1.4, voile(0xFFFFFF, 0.7));
    if let Some(t) = vie {
        // Une graine ailée s'échappe de l'écaille ouverte, et tournoie.
        let u = ((t + 0.6) / 5.2 - 0.24).rem_euclid(1.0) * 5.2 / 3.0;
        if u < 1.0 {
            let c = q.va(40.0 + 13.0 * u + 4.0 * (u * 9.0).sin(), -66.0 - 40.0 * (u * PI).sin() + 40.0 * u * u).plie(Vec2::ZERO, u * 13.0, 1.0, 1.0);
            let f = (u * 9.0).min(1.0) * ((1.0 - u) * 5.0).min(1.0);
            lot(&c, |l| {
                l.plein(&amande(0.0, 0.0, 17.0, 7.0, 0.0), voile(0xFFE9BE, f), voile(0xE9B47A, f));
                l.fil(&[vec2(0.0, 0.0), vec2(15.0, -1.0)], 1.4, 0.6, voile(0xA9683E, f));
                l.plein(&ellipse(0.0, 0.0, 3.4, 2.8, 0.0, 10), voile(0x7A4A34, f), voile(0x7A4A34, f));
            });
        }
    }
}

/// Un cèpe : son pied ventru, son chapeau luisant.
fn cepe(p: &Plume, g: f32) {
    let q = p.echelle(g);
    q.forme(&lisse(&symetrie(&[(0.0, 4.0), (13.0, 2.0), (17.0, -9.0), (12.0, -24.0), (10.0, -34.0), (0.0, -35.0)])), hex(0xFFF3DC), hex(0xE6C9A4));
    q.plein(&lisse(&[(5.0, -30.0), (10.0, -28.0), (14.0, -10.0), (11.0, 0.0), (5.0, 0.0), (8.0, -14.0)]), voile(0xB98462, 0.35), voile(0xB98462, 0.35));
    q.forme(&lisse(&symetrie(&[(0.0, -22.0), (18.0, -23.0), (31.0, -27.0), (34.0, -35.0), (27.0, -50.0), (12.0, -60.0), (0.0, -62.0)])), hex(0xD99A62), hex(0x8E4F34));
    q.plein(&lisse(&symetrie(&[(0.0, -23.6), (18.0, -24.4), (30.0, -28.4), (17.0, -30.0), (0.0, -30.4)])), hex(0xFFEFC8), hex(0xEBD09A));
    q.plein(&ellipse(-13.0, -48.0, 9.4, 5.0, -0.55, 18), voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.4));
    q.rond(-25.0, -38.0, 2.2, voile(0xFFFFFF, 0.6));
}

/// Une châtaigne, brune et vernie.
fn chataigne(p: &Plume, g: f32) {
    let q = p.echelle(g);
    q.forme(&lisse(&[(0.0, 1.0), (13.0, -1.0), (19.0, -10.0), (13.0, -21.0), (4.0, -25.0), (0.0, -31.0), (-4.0, -25.0), (-13.0, -21.0), (-19.0, -10.0), (-13.0, -1.0)]), hex(0xB0643E), hex(0x6B3226));
    q.plein(&lisse(&[(-13.0, -3.0), (0.0, -7.0), (13.0, -3.0), (8.0, -0.4), (0.0, 0.4), (-8.0, -0.4)]), hex(0xF3D3A4), hex(0xDDB07C));
    q.plein(&ellipse(-7.4, -16.0, 3.0, 5.6, 0.55, 14), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.35));
}

fn panier(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    // Un point du panier : `a` tourne autour, `v` descend du bord (0) au fond (1).
    let pt = |a: f32, v: f32| {
        let r = 86.0 - 22.0 * v.powf(1.5);
        vec2(r * a.sin(), -76.0 + 66.0 * v + (17.0 - 6.0 * v) * a.cos())
    };
    // L'intérieur, dans l'ombre ; l'anse, qui bascule.
    p.forme(&ellipse(0.0, -76.0, 86.0, 17.0, 0.0, 44), hex(0x7A4A34), hex(0x9A6442));
    let a = p.plie(vec2(0.0, -78.0), 0.035 * onde(vie, 3.1, 0.0), 1.0, 1.0 - 0.07 * geste(vie, 6.0, 2.4, 0.0));
    let arc: Vec<Vec2> = (0..=28).map(|i| { let f = PI * i as f32 / 28.0; vec2(-83.0 * f.cos(), -76.0 - 86.0 * f.sin().powf(0.82)) }).collect();
    membre(&a, &arc, |_| 13.0, hex(0xE9B878), hex(0xD39A5E));
    lot(&a, |l| {
        for w in arc.windows(2) {
            let (m, d) = ((w[0] + w[1]) * 0.5, (w[1] - w[0]).normalize_or_zero());
            let e = vec2(-d.y, d.x);
            l.fil(&[m + e * 5.0 - d * 2.6, m - e * 5.0 + d * 2.6], 2.2, 2.2, hex(0x9A6038));
            l.fil(&[m + e * 4.0 - d * 0.2, m - e * 1.0 + d * 2.0], 1.8, 1.4, voile(0xFFF0C8, 0.7));
        }
    });
    // La récolte.
    cepe(&p.va(-44.0, -82.0).plie(Vec2::ZERO, -0.42, 1.0, 1.0), 0.86);
    cepe(&p.va(46.0, -80.0).plie(Vec2::ZERO, 0.46 + 0.02 * onde(vie, 2.2, 0.0), 1.0, 1.0), 0.8);
    // Une chenille monte voir, entre les cèpes.
    let c = geste(vie, 7.0, 3.6, 1.4).powf(0.45);
    if c > 0.0 {
        let q = p.va(35.0 + 1.6 * (t * 2.4).sin(), -88.0 - 46.0 * c).trait_de(3.0);
        for (k, (x, y)) in [(4.0f32, 32.0f32), (5.0, 21.0), (2.0, 11.0)].into_iter().enumerate() {
            q.forme(&ellipse(x + 1.6 * (t * 2.4 + k as f32).sin(), y, 9.6, 8.4, 0.0, 18), hex(0xD6E58A), hex(0x93BC5E));
        }
        for s in [-1.0f32, 1.0] {
            q.crayon(&courbe(&[(s * 3.4, -8.0), (s * 5.0, -15.0), (s * 8.4, -18.0)]), 2.4);
            q.plein(&ellipse(s * 8.6, -18.6, 2.4, 2.4, 0.0, 10), hex(0xF2805E), hex(0xF2805E));
        }
        q.forme(&ellipse(0.0, 0.0, 11.4, 10.6, 0.0, 22), hex(0xE4EF9C), hex(0xA3C868));
        yeux(&q, -1.0, -1.0, 4.6, 2.3, vie, 2.9);
        for x in [-8.0, 6.4] {
            q.rond(x, 3.2, 2.0, voile(0xF59A84, 0.8));
        }
        sourire(&q, -1.0, 3.2, 2.6, 1.8);
    }
    cepe(&p.va(-2.0, -80.0 - 2.4 * onde(vie, 3.7, 0.4).max(0.0)).plie(Vec2::ZERO, 0.04, 1.0, 1.0), 1.08);
    // Une bogue entrouverte, et des châtaignes.
    let b = p.va(-24.0, -76.0).trait_de(3.0);
    b.forme(&etoile(0.0, -4.0, 25.0, 0.74, 15, 0.1), hex(0xDDDC8E), hex(0x9DAE5A));
    lot(&b, |l| {
        for k in 0..13 {
            let a = k as f32 * 2.4;
            let r = 5.0 + k as f32;
            let m = vec2(r * a.cos(), -4.0 + r * a.sin());
            l.fil(&[m, m + vec2(a.cos(), a.sin()) * 5.0], 1.8, 0.8, voile(0x6E7F3A, 0.8));
        }
    });
    b.forme(&lisse(&[(-13.0, 2.0), (-12.0, -10.0), (0.0, -17.0), (12.0, -10.0), (13.0, 2.0)]), hex(0xB0643E), hex(0x6B3226));
    b.plein(&ellipse(-5.0, -8.6, 2.2, 3.6, 0.6, 10), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.5));
    chataigne(&p.va(22.0, -66.0).plie(Vec2::ZERO, 0.3, 1.0, 1.0).trait_de(3.6), 0.86);
    chataigne(&p.va(-60.0, -70.0).plie(Vec2::ZERO, -0.35, 1.0, 1.0).trait_de(3.6), 0.72);
    // Le ventre du panier : des montants, et l'osier qui passe devant un sur deux.
    let bord = |v: f32, s: f32| -> Vec<Vec2> { (0..=20).map(|i| pt(s * (PI * 0.5 - PI * i as f32 / 20.0), v)).collect() };
    let mut ventre = bord(0.0, -1.0);
    ventre.extend((1..5).map(|i| pt(PI * 0.5, i as f32 / 5.0)));
    ventre.extend(bord(1.0, 1.0));
    ventre.extend((1..5).rev().map(|i| pt(-PI * 0.5, i as f32 / 5.0)));
    creux(p, &ventre, hex(0xA9713F), hex(0x7A4A30));
    lot(p, |l| {
        const N: i32 = 15;
        let pas = PI / N as f32;
        for i in 0..N {
            let a = (i as f32 + 0.5) * pas - PI * 0.5;
            l.fil(&(0..=5).map(|j| pt(a, 0.04 + 0.92 * j as f32 / 5.0)).collect::<Vec<_>>(), 6.4 * a.cos() + 1.6, 5.0 * a.cos() + 1.4, hex(0xD9A062));
        }
        for r in 0..7 {
            let v = 0.1 + 0.875 * (r as f32 + 0.5) / 7.0;
            for i in 0..N {
                if (i + r) % 2 == 0 {
                    continue;
                }
                let a = (i as f32 + 0.5) * pas - PI * 0.5;
                let brin: Vec<Vec2> = (0..8).map(|j| { let f = (j as f32 + 0.5) / 8.0 * TAU; pt((a + 1.04 * pas * f.cos()).clamp(-1.52, 1.52), v + 0.068 * f.sin() * (1.0 - 0.25 * f.cos().powi(4))) }).collect();
                let k = (0.62 - 0.5 * a.sin() - 0.12 * v).clamp(0.0, 1.0);
                l.cerne(&brin, 1.9, mele(0xCF9658, 0xFFE3AC, k), mele(0xA86C3C, 0xE3AC6A, k));
            }
        }
    });
    p.plein(&poly(&[(-80.0, -66.0), (0.0, -54.0), (80.0, -66.0), (79.0, -56.0), (0.0, -42.0), (-79.0, -56.0)]), voile(0x6B3A24, 0.34), voile(0x6B3A24, 0.0));
    // Le bord tressé.
    let bourrelet: Vec<Vec2> = (0..=30).map(|i| pt(-PI * 0.5 + PI * i as f32 / 30.0, 0.0)).collect();
    membre(p, &bourrelet, |_| 15.0, hex(0xE9B878), hex(0xD39A5E));
    lot(p, |l| {
        for i in 0..19 {
            let a = -PI * 0.5 + PI * (i as f32 + 0.5) / 19.0;
            let m = pt(a, 0.0);
            let e = 3.0 + 4.4 * a.cos();
            l.cerne(&ellipse(m.x, m.y, e + 2.5, 4.4, -0.5 - 0.5 * a.sin(), 8), 1.9, mele(0xF0C083, 0xFFEBBE, 0.5 - 0.5 * a.sin()), mele(0xBD8048, 0xE0A562, 0.5 - 0.5 * a.sin()));
        }
    });
    // Une châtaigne a roulé.
    chataigne(&p.va(-82.0, 0.0).plie(vec2(0.0, -10.0), -0.5 + 0.12 * onde(vie, 2.9, 0.0), 1.0, 1.0).trait_de(3.8), 0.9);
}

fn ecureuil(p: &Plume, vie: Option<f32>) {
    let (haut, bas) = (hex(0xF69A52), hex(0xD9652F));
    // Il grignote par petites reprises ; son souffle.
    let miam = geste(vie, 4.4, 2.2, 0.0).powf(0.6) * onde(vie, 0.62, 0.0);
    let s = onde(vie, 2.9, 0.0);
    // La queue : une onde la parcourt du pied à la crosse.
    let w = |x: f32, y: f32| {
        let k = (-y / 180.0).max(0.0).powf(1.5);
        (x + 8.0 * k * onde(vie, 3.3, -k * 1.5), y + 3.0 * k * onde(vie, 3.3, 1.2 - k))
    };
    let queue = lisse(&[(0.0, -5.0), (-34.0, 0.0), (-66.0, -10.0), (-86.0, -34.0), (-89.0, -56.0), (-94.0, -66.0), (-87.0, -76.0), (-81.0, -98.0), (-84.0, -112.0), (-77.0, -120.0), (-90.0, -124.0), (-99.0, -139.0), (-95.0, -166.0), (-73.0, -186.0), (-44.0, -183.0), (-23.0, -163.0), (-16.0, -140.0), (-19.0, -118.0), (-25.0, -98.0), (-29.0, -70.0), (-21.0, -44.0), (0.0, -30.0)].map(|v| w(v.0, v.1)));
    creux(p, &queue, hex(0xF9AC62), hex(0xCF5F30));
    let coeur = courbe(&[(-24.0, -14.0), (-50.0, -26.0), (-60.0, -56.0), (-54.0, -92.0), (-50.0, -126.0), (-58.0, -152.0), (-76.0, -154.0)].map(|v| w(v.0, v.1)));
membre(&p.trait_de(0.0), &coeur, |k| 8.0 + 26.0 * (k * PI).sin().powf(0.7) - 5.0 * k, hex(0xE88548), hex(0xFFDDA6));
    lot(p, |l| {
        // Les poils : de longues mèches qui suivent le mouvement.
        for (x, y, dx, dy) in [(-74.0f32, -20.0f32, -9.0f32, -24.0f32), (-81.0, -52.0, -1.0, -24.0), (-76.0, -86.0, 1.0, -20.0), (-36.0, -40.0, -3.0, -24.0), (-36.0, -78.0, 4.0, -24.0), (-29.0, -112.0, 4.0, -24.0), (-29.0, -146.0, -5.0, -18.0), (-46.0, -172.0, -18.0, -3.0), (-86.0, -164.0, -4.0, 18.0), (-46.0, -8.0, -20.0, -6.0), (-58.0, -30.0, -8.0, -22.0), (-58.0, -70.0, 2.0, -24.0), (-50.0, -110.0, 0.0, -22.0), (-60.0, -140.0, -12.0, -7.0)] {
            let v = |x: f32, y: f32| Vec2::from(w(x, y));
            l.fil(&[v(x, y), v(x + dx * 0.4 - dy * 0.1, y + dy * 0.5), v(x + dx, y + dy)], 4.0, 0.6, voile(0xB9502C, 0.36));
        }
    });
    let q = p.plie(vec2(0.0, 0.0), 0.0, 1.0 - 0.01 * s, 1.0 + 0.014 * s);
    // Le corps, le ventre clair.
    q.forme(&lisse(&[(-26.0, -1.0), (-41.0, -22.0), (-39.0, -50.0), (-24.0, -78.0), (-4.0, -98.0), (24.0, -100.0), (37.0, -80.0), (39.0, -50.0), (37.0, -20.0), (28.0, -2.0), (0.0, 2.0)]), haut, bas);
    q.plein(&lisse(&[(12.0, -92.0), (28.0, -90.0), (34.6, -70.0), (36.0, -44.0), (33.0, -16.0), (24.0, -6.0), (12.0, -12.0), (7.0, -40.0), (8.0, -68.0)]), hex(0xFFF6E2), hex(0xF9DDB8));
    // La main du fond, la noisette, puis la main de devant.
    let bras = q.va(0.6 * miam, -1.6 * miam);
    membre(&bras.trait_de(3.8), &courbe(&[(34.0, -63.0), (48.0, -62.0), (64.0, -72.0)]), |k| 14.0 - 3.0 * k, hex(0xDB6D36), hex(0xE98243));
    let n = bras.va(66.0, -80.0).plie(Vec2::ZERO, -0.35 + 0.04 * miam, 1.0, 1.0).trait_de(3.8);
    n.forme(&lisse(&[(0.0, -16.0), (12.0, -11.0), (16.0, 1.0), (10.0, 12.0), (0.0, 15.0), (-10.0, 12.0), (-16.0, 1.0), (-12.0, -11.0)]), hex(0xE9A862), hex(0xA9643A));
    n.plein(&ellipse(-5.6, -4.0, 3.0, 5.4, 0.4, 14), voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.4));
    n.trait_de(3.2).forme(&lisse(&[(-15.0, 2.0), (-10.0, 6.0), (-5.0, 3.0), (0.0, 7.0), (5.0, 3.0), (10.0, 6.0), (15.0, 2.0), (12.0, 13.0), (0.0, 19.0), (-12.0, 13.0)]), hex(0xC9D07C), hex(0x8FA052));
    // La cuisse et le grand pied.
    q.trait_de(4.0).forme(&lisse(&[(-20.0, 1.0), (-18.0, -8.0), (6.0, -12.0), (32.0, -11.0), (44.0, -5.0), (40.0, 1.0), (12.0, 3.0)]), hex(0xF7A768), hex(0xDE7039));
    q.plein(&lisse(&[(-37.0, -22.0), (-34.0, -42.0), (-16.0, -54.0), (6.0, -48.0), (17.0, -30.0), (12.0, -12.0), (-6.0, -8.0), (-28.0, -7.0)]), hex(0xF9A660), hex(0xE2743A));
    q.crayon(&courbe(&[(-26.0, -48.0), (-8.0, -55.0), (10.0, -46.0), (18.0, -29.0), (12.0, -12.0)]), 3.6);
    for x in [31.0f32, 37.4] {
        q.crayon(&courbe(&[(x, -8.4), (x + 2.6, -5.0), (x + 2.0, -1.6)]), 2.2);
    }
    // La tête : une oreille derrière, l'autre devant, leurs pinceaux.
    let t = q.plie(vec2(14.0, -98.0), 0.03 * onde(vie, 4.6, 0.3) + 0.025 * miam, 1.0, 1.0);
    let o = geste(vie, 5.1, 0.35, 1.7);
    for (x, y, g, a) in [(34.0f32, -148.0f32, 0.86f32, 0.24f32), (6.0, -146.0, 1.0, -0.12 - 0.3 * o)] {
        let e = t.va(x, y).plie(Vec2::ZERO, a, g, g);
        if x < 20.0 {
            t.forme(&lisse(&[(-8.0, -112.0), (-9.0, -134.0), (6.0, -152.0), (30.0, -157.0), (52.0, -147.0), (66.0, -131.0), (77.0, -119.0), (73.0, -106.0), (56.0, -97.0), (30.0, -92.0), (6.0, -96.0)]), hex(0xFBAA5E), hex(0xE87B3C));
        }
        e.trait_de(4.0).forme(&lisse(&[(-13.0, 4.0), (-14.0, -12.0), (-10.0, -26.0), (-5.0, -40.0), (4.0, -28.0), (12.0, -14.0), (12.0, 3.0), (0.0, 8.0)]), hex(0xC2522C), hex(0xF39A52));
        e.plein(&lisse(&[(-7.0, 2.0), (-7.6, -10.0), (-3.6, -20.0), (4.0, -11.0), (6.0, 1.0)]), hex(0xFFD2B0), hex(0xF7AE8A));
    }
    t.plein(&lisse(&[(74.0, -115.0), (70.0, -106.6), (55.0, -99.6), (34.0, -95.4), (22.0, -101.0), (30.0, -111.0), (46.0, -111.0), (60.0, -119.0)]), hex(0xFFF6E2), hex(0xFBE3C2));
    t.plein(&lisse(&[(24.0, -152.0), (34.0, -152.6), (48.0, -146.0), (59.0, -134.6), (47.0, -141.0), (34.0, -147.0)]), voile(0xFFFFFF, 0.45), voile(0xFFFFFF, 0.15));
    t.plein(&ellipse(43.0, -127.0, 10.6, 11.4, 0.0, 20), hex(0xFFE3BC), hex(0xFFD29C));
    oeil(&t, 44.4, -126.6, 6.6, vie, 4.2);
    t.plein(&ellipse(28.0, -110.0, 7.4, 5.0, 0.0, 14), hex(0xF9927C), hex(0xF9927C));
    t.plein(&lisse(&[(69.0, -122.0), (76.0, -123.0), (80.0, -118.0), (75.0, -113.0), (69.0, -115.0)]), p.encre, p.encre);
    t.rond(73.0, -120.0, 1.4, voile(0xFFFFFF, 0.8));
    t.crayon(&courbe(&[(72.0, -112.0), (66.0, -105.0 + miam.max(0.0)), (57.0, -105.6)]), 2.8);
    lot(&t, |l| {
        for (y, d) in [(-112.0, -1.0), (-108.6, 3.0)] {
            l.fil(&[vec2(54.0, y), vec2(42.0, y + d), vec2(31.0, y + d * 1.4 - 1.0)], 1.5, 0.7, voile(0x8A4A34, 0.55));
        }
    });
    membre(&bras.trait_de(4.0), &courbe(&[(4.0, -82.0), (14.0, -66.0), (34.0, -62.0), (54.0, -74.0)]), |k| 19.0 - 6.0 * k, hex(0xF19049), hex(0xF9AA66));
    bras.trait_de(3.0).forme(&ellipse(57.0, -76.0, 7.6, 6.6, -0.4, 16), hex(0xFFBE80), hex(0xF29B55));
    bras.crayon(&poly(&[(59.0, -79.0), (63.0, -77.0)]), 1.8);
    if let Some(t) = vie {
        // Des miettes tombent.
        let f = geste(vie, 4.4, 2.2, 0.0);
        lot(p, |l| {
            for k in 0..4u32 {
                let u = (t * 0.9 + k as f32 * 0.27).fract();
                let (x, y) = (72.0 + 12.0 * (des(k, 201) - 0.3) * u, -88.0 + 56.0 * u * u);
                l.plein(&ellipse(x, y, 2.0, 1.7, 0.0, 8), voile(0xFFE3B0, f * (1.0 - u)), voile(0xE9B070, f * (1.0 - u)));
            }
        });
    }
}

fn pivert(p: &Plume, vie: Option<f32>) {
    // Trois coups de bec, puis il regarde autour de lui.
    let coups = vie.map_or(0.0, |t| {
        let k = (t / 4.4).fract() * 4.4 / 1.35;
        if k < 1.0 { (0.5 - 0.5 * (k * 3.0 * TAU).cos()).powf(0.7) } else { 0.0 }
    });
    let guette = geste(vie, 4.4, 1.7, 2.2);
    // Le chicot de bouleau : son écorce blanche, ses lenticelles, sa cime brisée.
    let bord = |k: f32, s: f32| vec2(37.0 + 2.0 * (k * 4.0).sin() + s * (23.0 + 5.0 * (-k * 9.0).exp()), 3.0 - 160.0 * k);
    let mut fut: Vec<Vec2> = (0..=10).map(|i| bord(i as f32 / 10.0, -1.0)).collect();
    fut.extend(poly(&[(19.0, -172.0), (27.0, -161.0), (37.0, -182.0), (46.0, -165.0), (54.0, -172.0)]));
    fut.extend((0..=10).rev().map(|i| bord(i as f32 / 10.0, 1.0)));
    creux(p, &fut, hex(0xFFF8EC), hex(0xEBD8CC));
    lot(p, |l| {
        // Le côté de l'ombre, l'éclat du bois à la cassure.
        l.grille(11, 3, |i, j| (bord(i as f32 / 10.0, [0.1, 0.5, 0.91][j]), voile(0xA97C96, [0.0, 0.22, 0.42][j])));
        l.plein(&poly(&[(20.0, -168.0), (27.0, -157.0), (37.0, -177.0), (46.0, -161.0), (54.0, -168.0), (53.0, -158.0), (36.0, -152.0), (20.0, -157.0)]), hex(0xFFE2AC), hex(0xE9B478));
        for (y, a, b) in [(-142.0f32, 0.3f32, 0.86f32), (-132.0, -0.8, -0.2), (-118.0, 0.1, 0.5), (-96.0, 0.4, 0.9), (-84.0, -0.3, 0.3), (-24.0, -0.84, -0.3), (-34.0, 0.3, 0.88), (-18.0, 0.0, 0.5), (-104.0, -0.86, -0.5)] {
            let k = (3.0 - y) / 160.0;
            let (u, v) = (bord(k, a), bord(k, b));
            l.plein(&lisse(&[(u.x, u.y), ((u.x + v.x) * 0.5, u.y - 2.2), (v.x, v.y + 0.6), ((u.x + v.x) * 0.5, u.y + 3.0)]), hex(0x8A6070), hex(0x6B4858));
        }
        // Le trou du nid, ourlé.
        l.cerne(&ellipse(39.0, -58.0, 14.0, 16.6, 0.0, 26), 2.6, hex(0xF2CB98), hex(0xC78E66));
        l.cerne(&ellipse(39.6, -57.0, 10.0, 12.6, 0.0, 24), 2.4, hex(0x4B2F3C), hex(0x7F5450));
        // La marque des coups.
        l.plein(&lisse(&[(13.0, -146.0), (20.0, -145.0), (23.0, -139.0), (19.0, -133.0), (13.0, -134.0)]), hex(0xC98E62), hex(0x9A5E44));
    });
    // Un coussin de mousse au pied, sur la branche.
    p.trait_de(3.8).forme(&lisse(&[(-3.0, 4.0), (3.0, -8.0), (15.0, -11.0), (26.0, -16.0), (40.0, -12.0), (54.0, -15.0), (67.0, -8.0), (74.0, 4.0), (54.0, 8.0), (20.0, 8.0)]), hex(0xD3D987), hex(0x93A860));
    lot(p, |l| {
        for k in 0..12u32 {
            l.plein(&ellipse(6.0 + 60.0 * des(k, 211), 2.0 - 9.0 * des(k, 212), 2.0, 1.6, 0.0, 6), voile(0xF3F2B8, 0.8), voile(0xF3F2B8, 0.8));
        }
    });
    // L'oiseau : la queue raide, appuyée au tronc.
    let q4 = p.trait_de(4.0);
    q4.forme(&lisse(&[(-26.0, -66.0), (-10.0, -60.0), (4.0, -38.0), (13.0, -18.0), (7.0, -15.0), (-6.0, -24.0), (-20.0, -44.0)]), hex(0x6F8A4A), hex(0x465A3A));
    lot(p, |l| {
        for (x, y) in [(-12.0f32, -48.0f32), (-5.0, -38.0), (2.0, -28.0)] {
            l.fil(&[vec2(x - 5.0, y + 3.4), vec2(x + 6.0, y - 3.0)], 2.6, 2.6, voile(0xE9E9B4, 0.8));
        }
    });
    let q = p.plie(vec2(4.0, -90.0), 0.02 * onde(vie, 3.0, 0.0) - 0.05 * coups, 1.0, 1.0);
    let tete = |q: &Plume| q.plie(vec2(-24.0, -122.0), -0.42 * coups - 0.22 * guette, 1.0, 1.0);
    let c = tete(&q);
    // Le bec, sous la tête ; la huppe derrière elle.
    c.trait_de(3.4).forme(&lisse(&[(-8.0, -152.0), (4.0, -148.0), (16.4, -140.4), (4.0, -138.6), (-8.0, -138.0)]), hex(0xB9B4C4), hex(0x6F6780));
    c.crayon(&poly(&[(-6.0, -144.6), (8.0, -142.4)]), 1.8);
    let h = c.plie(vec2(-24.0, -154.0), -0.12 * guette + 0.05 * onde(vie, 2.1, 0.0), 1.0, 1.0);
    creux(&h, &lisse(&[(-6.0, -152.0), (-12.0, -167.0), (-28.0, -178.0), (-54.0, -186.0), (-46.0, -173.0), (-64.0, -170.0), (-52.0, -159.0), (-61.0, -150.0), (-44.0, -143.0), (-26.0, -146.0)]), hex(0xFF7B62), hex(0xD23A40));
    soude(&q, |q| {
        q.forme(&lisse(&[(0.0, -126.0), (8.0, -108.0), (9.0, -86.0), (2.0, -66.0), (-12.0, -54.0), (-26.0, -62.0), (-40.0, -86.0), (-44.0, -112.0), (-38.0, -130.0), (-18.0, -138.0)]), hex(0xA9C766), hex(0x7D9E4E));
        let c = tete(q);
        c.forme(&ellipse(-26.0, -143.0, 22.0, 21.0, 0.0, 30), hex(0xB7D272), hex(0xA9C766));
    });
    q.plein(&lisse(&[(-2.0, -124.0), (5.0, -108.0), (6.4, -88.0), (0.0, -69.0), (-10.0, -60.0), (-17.0, -76.0), (-16.0, -100.0), (-12.0, -120.0)]), hex(0xFFFAE0), hex(0xEFE3A8));
    lot(&q, |l| {
        for (x, y) in [(-2.0f32, -104.0f32), (-8.0, -94.0), (1.0, -91.0), (-6.0, -82.0), (-3.0, -72.0)] {
            l.fil(&courbe(&[(x - 3.6, y - 1.6), (x, y + 2.0), (x + 3.6, y - 1.6)]), 2.0, 2.0, voile(0x8FA052, 0.8));
        }
    });
    // L'aile repliée, sa pointe tachetée.
    let a = q.plie(vec2(-32.0, -118.0), 0.05 * coups, 1.0, 1.0);
    a.trait_de(4.0).forme(&lisse(&[(-38.0, -124.0), (-22.0, -122.0), (-13.0, -104.0), (-12.0, -80.0), (-16.0, -54.0), (-22.0, -44.0), (-32.0, -62.0), (-43.0, -88.0), (-46.0, -110.0)]), hex(0x8FB456), hex(0x54733C));
    lot(&a, |l| {
        l.plein(&lisse(&[(-31.0, -66.0), (-15.0, -72.0), (-17.0, -56.0), (-22.0, -48.0)]), hex(0x4B5440), hex(0x3C4238));
        for (x, y) in [(-26.0, -66.0), (-19.6, -68.0), (-23.0, -58.6), (-18.6, -60.6)] {
            l.plein(&ellipse(x, y, 2.0, 1.6, 0.3, 8), hex(0xFFFBE6), hex(0xFFFBE6));
        }
        for (x, y) in [(-33.0f32, -104.0f32), (-22.0, -102.0), (-34.0, -88.0), (-23.0, -86.0)] {
            l.trace(&courbe(&[(x - 5.0, y - 3.4), (x, y + 2.4), (x + 5.4, y - 3.4)]), 2.2, false);
        }
        l.plein(&lisse(&[(-39.0, -116.0), (-32.0, -120.0), (-37.0, -104.0), (-40.0, -94.0), (-43.0, -106.0)]), voile(0xFFFFFF, 0.4), voile(0xFFFFFF, 0.1));
    });
    // Les griffes, sur l'écorce.
    for y in [-92.0f32, -76.0] {
        membre(&q.trait_de(2.8), &courbe(&[(4.0, y + 4.0), (12.0, y), (19.0, y - 1.0)]), |k| 6.0 - 2.0 * k, hex(0xC9B49A), hex(0xA9917E));
        membre(&q.trait_de(2.8), &courbe(&[(6.0, y + 5.0), (13.0, y + 5.4), (18.0, y + 6.4)]), |k| 5.6 - 2.0 * k, hex(0xC9B49A), hex(0xA9917E));
    }
    // La joue pâle, la calotte, l'œil.
    c.plein(&lisse(&[(-10.0, -138.0), (-20.0, -127.0), (-36.0, -127.0), (-45.0, -138.0), (-38.0, -149.0), (-22.0, -152.0)]), hex(0xFFFDEC), hex(0xEEF0C8));
    c.rond(-32.0, -140.0, 3.6, voile(0xF9A088, 0.7));
    c.plein(&lisse(&[(-9.0, -154.0), (-14.0, -163.0), (-30.0, -165.0), (-43.0, -157.0), (-32.0, -156.0), (-20.0, -154.0)]), hex(0xFF7B62), hex(0xE54B48));
    oeil(&c, -22.0, -145.4, 5.0, vie, 3.7);
    if let Some(t) = vie {
        // Trois éclats de bois à chaque coup.
        let k = (t / 4.4).fract() * 4.4;
        lot(p, |l| {
            for j in 0..9u32 {
                let u = (k - 0.45 * (1 + j / 3) as f32) / 0.8;
                if (0.0..1.0).contains(&u) {
                    let d = 14.0 + 20.0 * des(j, 221);
                    let (x, y) = (14.0 - d * u, -142.0 - 26.0 * des(j, 222) * u + 70.0 * u * u);
                    l.plein(&amande(x, y, 7.0, 3.6, u * 9.0 + j as f32), voile(0xFFE0A6, 1.0 - u * u), voile(0xDDA66C, 1.0 - u * u));
                }
            }
        });
    }
}

fn rateau(p: &Plume, vie: Option<f32>) {
    // Le râteau, planté dans le tas par son manche : son éventail, ses dents recourbées.
    let q = p.plie(vec2(6.0, -30.0), 0.15 + 0.016 * onde(vie, 3.6, 0.0), 1.0, 1.0);
    membre(&q.trait_de(4.0), &poly(&[(2.0, -34.0), (2.0, -90.0), (2.0, -138.0)]), |_| 12.0, hex(0xC98A56), hex(0xF2C68C));
    lot(&q, |l| {
        l.fil(&[vec2(0.0, -60.0), vec2(0.0, -124.0)], 2.4, 2.4, voile(0xFFF3D2, 0.75));
        l.fil(&courbe(&[(4.4, -74.0), (3.4, -88.0), (4.4, -100.0)]), 1.8, 0.8, voile(0x7A4A34, 0.6));
    });
    let v = |a: f32, r: f32| vec2(2.0 + r * a.sin(), -134.0 - r * a.cos());
    const DENTS: usize = 8;
    let pas = 1.76 / (2 * DENTS - 1) as f32;
    let mut peigne = vec![v(-0.6, 6.0), v(-0.88, 40.0)];
    for i in 0..DENTS {
        let (a, b) = (-0.88 + pas * 2.0 * i as f32, -0.88 + pas * (2 * i + 1) as f32);
        peigne.extend([v(a, 54.0), v(a, 65.0), v((a + b) * 0.5, 69.0), v(b, 65.0), v(b, 54.0)]);
        if i + 1 < DENTS {
            peigne.push(v(b + pas * 0.5, 50.0));
        }
    }
    peigne.extend([v(0.88, 40.0), v(0.6, 6.0)]);
    creux(&q.trait_de(3.6), &peigne, hex(0xA6DCC4), hex(0x4F9E94));
    lot(&q, |l| {
        for i in 0..DENTS - 1 {
            let a = -0.88 + pas * (2 * i + 1) as f32 + pas * 0.5;
            l.fil(&[v(a, 51.0), v(a, 20.0)], 3.4, 1.4, hex(0x3F7F80));
        }
        for i in 0..DENTS {
            let a = -0.88 + pas * (2.0 * i as f32 + 0.34);
            l.fil(&[v(a, 62.0), v(a, 26.0)], 2.2, 0.8, voile(0xFFFFFF, 0.65));
        }
        // La traverse, la douille et sa vis.
        let arc = |r0: f32, r1: f32| -> Vec<Vec2> { (0..=10).map(|i| v(-0.86 + 0.172 * i as f32, r0)).chain((0..=10).rev().map(|i| v(-0.86 + 0.172 * i as f32, r1))).collect() };
        l.grille(11, 2, |i, j| (v(-0.86 + 0.172 * i as f32, 36.0 + 7.0 * j as f32), [hex(0x5FAEA2), hex(0x8FD0BC)][j]));
        l.trace(&arc(36.0, 43.0), 2.4, true);
    });
    q.trait_de(3.6).forme(&lisse(&[(-9.0, -124.0), (-11.0, -140.0), (-6.0, -150.0), (2.0, -153.0), (10.0, -150.0), (15.0, -140.0), (13.0, -124.0), (2.0, -121.0)]), hex(0x8FD0BC), hex(0x4F9E94));
    q.plein(&ellipse(2.0, -137.0, 3.6, 3.6, 0.0, 14), hex(0xFFF3D2), hex(0xD9B98C));
    q.crayon(&poly(&[(0.0, -138.6), (4.0, -135.4)]), 1.6);
    // Le tas : des feuilles dépassent du bord, puis la masse, puis les feuilles du dessus.
    let r = 1.0 + 0.02 * onde(vie, 2.8, 0.0);
    let tas = p.plie(Vec2::ZERO, 0.0, 1.0, r);
    let feuille = |q: &Plume, x: f32, y: f32, g: f32, a: f32, c: u32, sorte: usize| {
        let f = q.va(x, y).plie(Vec2::ZERO, a, 1.0, 1.0).trait_de(2.8);
        let (h, b) = (mix(hex(c), WHITE, 0.26), hex(c));
        if sorte == 0 {
            creux(&f, &chene(g * 1.15, g * 0.36), h, b);
        } else {
            f.forme(&lisse(&[(0.0, 0.0), (g * 0.3, -g * 0.3), (g * 0.66, -g * 0.27), (g, 0.0), (g * 0.66, g * 0.27), (g * 0.3, g * 0.3)]), h, b);
        }
        lot(&f, |l| {
            l.trace(&[vec2(-g * 0.12, 0.0), vec2(g * 0.84, 0.0)], 2.0, false);
            for k in [0.3f32, 0.52] {
                for s in [-1.0, 1.0] {
                    l.trace(&[vec2(g * k, 0.0), vec2(g * (k + 0.14), s * g * 0.17)], 1.5, false);
                }
            }
        });
    };
    for (x, y, g, a, c, s) in [(-54.0f32, -14.0f32, 30.0f32, 3.3f32, 0xE9764Au32, 1usize), (-46.0, -30.0, 30.0, 3.9, 0xF2B04E, 0), (-20.0, -46.0, 28.0, 4.2, 0xDB5B44, 1), (28.0, -46.0, 28.0, 5.4, 0xF2B04E, 0), (50.0, -28.0, 30.0, 5.9, 0xDB5B44, 1), (54.0, -12.0, 30.0, 6.2, 0xF6C764, 0)] {
        feuille(&tas, x, y, g, a, c, s);
    }
    tas.forme(&lisse(&[(-74.0, 1.0), (-72.0, -12.0), (-58.0, -26.0), (-40.0, -44.0), (-14.0, -57.0), (12.0, -58.0), (38.0, -46.0), (56.0, -27.0), (71.0, -12.0), (74.0, 1.0), (40.0, 4.0), (-40.0, 4.0)]), hex(0xF6BC62), hex(0xB95A3A));
    lot(&tas, |l| {
        // Du haut vers le bas, de plus en plus grandes.
        for k in 0..64u32 {
            let v = (k as f32 + des(k, 231)) / 64.0;
            let y = -48.0 + 41.0 * v;
            let e = 24.0 + 47.0 * v.powf(0.7);
            let x = e * (2.0 * (k as f32 * 0.618 + 0.16 * des(k, 232)).fract() - 1.0);
            let g = 20.0 + 8.0 * des(k, 233);
            let a = PI * (0.15 + 0.7 * des(k, 234)) + if x < 0.0 { 0.35 } else { -0.35 };
            let c = hex([0xF7C564u32, 0xE9764A, 0xF2A24C, 0xDB5B44, 0xFADB8A, 0xC96A44][(des(k, 235) * 5.99) as usize]);
            let q = amande(x, y - 7.0, g, g * 0.66, a);
            l.cerne(&q, 1.9, mix(c, WHITE, 0.3), mix(c, WHITE, 0.04));
            l.fil(&[q[0], q[0].lerp(q[3], 0.8)], 1.7, 0.8, voile(0x8A4030, 0.6));
        }
    });
    for (x, y, g, a, c, s) in [(-30.0f32, -24.0f32, 32.0f32, 2.6f32, 0xF2A24Cu32, 0usize), (14.0, -34.0, 31.0, 0.5, 0xDB5B44, 1), (34.0, -14.0, 31.0, 0.24, 0xF6C764, 0), (-24.0, -10.0, 28.0, 2.9, 0xE9764A, 1)] {
        feuille(&tas, x, y, g, a, c, s);
    }
    if let Some(t) = vie {
        // Deux feuilles s'envolent du tas, tournent autour du manche et se reposent.
        for (k, c) in [(0.0f32, 0xF9B94Eu32), (0.5, 0xE9664A)] {
            let u = (t * 0.19 + k).fract();
            let h = (u * PI).sin();
            let (x, y) = (-34.0 + 74.0 * u + 9.0 * (u * 14.0).sin(), -38.0 - 58.0 * h.powf(1.2));
            let f = (u * 12.0).min(1.0) * ((1.0 - u) * 12.0).min(1.0);
            feuille(&p.va(x, y).plie(Vec2::ZERO, 0.0, f.max(0.05), f.max(0.05)), -10.0, 0.0, 22.0, 0.9 * (u * 14.0).cos() + 0.2, c, 1);
        }
    }
}

fn balancoire(p: &Plume, vie: Option<f32>) {
    // Les tours de corde sur la branche : eux ne bougent pas.
let p3 = p.trait_de(3.2);
    for (x, y, h) in [(-42.0f32, -209.0f32, 13.0f32), (42.0, -204.0, 16.0)] {
        membre(&p3, &poly(&[(x, y + h - 4.0), (x, -184.0)]), |_| 10.0, hex(0xE3BE8C), hex(0xF6DDAE));
        // Quatre tours serrés, d'un seul contour, et le tors de la corde.
        p.trait_de(3.8).forme(&lisse(&[(x - 14.6, y - h + 1.0), (x - 8.0, y - h - 3.0), (x + 8.0, y - h - 3.0), (x + 14.6, y - h + 1.0), (x + 16.4, y), (x + 14.6, y + h - 1.0), (x + 8.0, y + h + 3.0), (x - 8.0, y + h + 3.0), (x - 14.6, y + h - 1.0), (x - 16.4, y)]), hex(0xFFF0CC), hex(0xDDB07A));
        lot(p, |l| {
            for k in 0..3 {
                let d = -7.6 + 7.6 * k as f32;
                l.fil(&courbe(&[(x + d - 2.6, y - h - 1.0), (x + d + 0.6, y), (x + d + 2.6, y + h + 1.0)]), 2.2, 2.2, hex(0x9A6438));
            }
            for k in 0..4 {
                for i in 0..4 {
                    let (cx, cy) = (x - 11.4 + 7.6 * k as f32, y + (h - 2.0) * (i as f32 / 1.5 - 1.0) * 0.86);
                    l.fil(&[vec2(cx - 2.2, cy + 2.0), vec2(cx + 2.4, cy - 2.0)], 1.5, 1.5, voile(0xA9713F, 0.7));
                }
            }
            l.fil(&courbe(&[(x - 11.0, y - h + 3.0), (x, y - h + 0.6), (x + 10.0, y - h + 3.0)]), 2.6, 1.0, voile(0xFFFFFF, 0.7));
        });
    }
        let q = p.plie(vec2(0.0, -186.0), 0.07 * onde(vie, 3.8, 0.0), 1.0, 1.0);
    let q3 = q.trait_de(3.2);
    let corde = |x: f32| courbe(&[(x, -186.0), (x + 0.6, -120.0), (x - 0.6, -70.0), (x, -24.0)]);
    // Le dessus de la planche, puis les cordes, puis son chant.
    q.trait_de(4.0).forme(&poly(&[(-50.0, -35.0), (50.0, -35.0), (58.0, -21.0), (-58.0, -21.0)]), hex(0xF9CE92), hex(0xE9AC6A));
    lot(&q, |l| {
        for (y, a, b) in [(-31.0, -30.0, 6.0), (-27.0, -46.0, -8.0), (-25.4, 14.0, 44.0)] {
            l.fil(&[vec2(a, y), vec2((a + b) * 0.5, y + 0.8), vec2(b, y)], 1.8, 0.8, voile(0xA9683E, 0.7));
        }
    });
    for x in [-42.0f32, 42.0] {
        membre(&q3, &corde(x), |_| 10.0, hex(0xF6DDAE), hex(0xE9C592));
        lot(&q, |l| {
            for k in 0..17 {
                let y = -174.0 + 8.8 * k as f32;
                l.fil(&[vec2(x - 3.2, y + 2.4), vec2(x + 3.2, y - 2.4)], 1.8, 1.8, voile(0xA9713F, 0.75));
            }
        });
        q3.forme(&ellipse(x, -183.0, 9.4, 7.6, 0.0, 18), hex(0xFFF0CC), hex(0xD9AE78));
        q3.crayon(&courbe(&[(x - 7.0, -180.0), (x - 1.0, -182.0), (x + 4.0, -188.4)]), 1.8);
        q3.crayon(&courbe(&[(x - 1.0, -178.0), (x + 4.0, -180.4), (x + 7.6, -184.6)]), 1.8);
        q3.forme(&lisse(&[(x - 5.6, -10.0), (x + 5.6, -10.0), (x + 6.6, -3.0), (x + 2.0, 3.6), (x - 2.6, 3.6), (x - 6.6, -3.0)]), hex(0xFFE9BE), hex(0xD9AE78));
    }
    q.trait_de(4.0).forme(&arrondi(-59.0, -22.0, 118.0, 13.0, 4.0), hex(0xE59C5C), hex(0xB0653C));
    q.ligne(&poly(&[(-52.0, -18.4), (52.0, -18.4)]), 2.0, voile(0xFFE3B0, 0.7));
    // Un plaid à carreaux, jeté sur la planche ; ses franges.
    let (a, b) = (-24.0f32, 24.0f32);
    let onde_bas = |x: f32| 2.0 + 1.8 * (x * 0.16 + 1.8 * onde(vie, 3.8, -0.9)).sin();
    let mut drap = poly(&[(a + 4.0, -37.0), (b - 4.0, -37.0), (b, -24.0)]);
    drap.extend((0..=10).rev().map(|i| { let x = a + (b - a) * i as f32 / 10.0; vec2(x * 1.04, onde_bas(x)) }));
    drap.push(vec2(a, -24.0));
    lot(&q, |l| {
        for k in 0..9 {
            let x = a + 2.0 + 5.5 * k as f32;
            l.fil(&[vec2(x * 1.04, onde_bas(x)), vec2(x * 1.06, onde_bas(x) + 7.0)], 3.0, 2.0, hex(0xE9695A));
        }
    });
    q.trait_de(3.8).forme(&drap, hex(0xFF9C84), hex(0xE25E54));
    lot(&q, |l| {
        let y = |x: f32, k: f32| if k < 0.34 { -36.0 + 36.0 * k } else { -24.0 + (onde_bas(x) + 22.6) * (k - 0.34) / 0.66 };
        for (u, e) in [(-15.0f32, 5.0f32), (0.0, 2.2), (15.0, 5.0)] {
            l.grille(4, 2, |i, j| { let k = i as f32 / 3.0; let x = u + e * (j as f32 - 0.5); (vec2(x * (0.88 + 0.14 * k), y(x, k)), voile(0xFFF6E2, 0.8)) });
        }
        for (k, e) in [(0.2f32, 0.09f32), (0.5, 0.05), (0.76, 0.12)] {
            l.grille(2, 9, |i, j| { let x = (a + 2.6) + (b - a - 5.2) * j as f32 / 8.0; (vec2(x, y(x, k + e * i as f32)), voile(0xFFF6E2, 0.62)) });
        }
        l.grille(2, 2, |i, j| (vec2(a + 2.0 + (b - a - 4.0) * j as f32, -23.0 + 7.0 * i as f32), voile(0x8A2F3C, [0.3, 0.0][i])));
    });
    // Un lierre grimpe à la corde de gauche.
    let tige: Vec<Vec2> = (0..=26).map(|i| { let k = i as f32 / 26.0; vec2(-42.0 + 8.0 * (k * 13.0).sin(), -30.0 - 116.0 * k) }).collect();
    lot(&q, |l| l.fil(&tige, 3.4, 1.8, hex(0x7F8F4C)));
    for (k, i) in [1usize, 4, 7, 10, 13, 16, 19, 22, 26].into_iter().enumerate() {
        let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
        let g = 1.04 - 0.045 * k as f32;
        let f = q.va(tige[i].x, tige[i].y).plie(Vec2::ZERO, s * (1.1 + 0.3 * des(k as u32, 241)) + 0.12 * onde(vie, 2.4, k as f32), g, g).trait_de(2.6);
        let c = [(0xDDE08A, 0x8FAA58), (0xFFC98A, 0xE0704A), (0xF6D77E, 0xD99A44)][k % 3];
        f.forme(&lisse(&[(0.0, 1.0), (-7.0, 1.0), (-10.0, -6.0), (-6.0, -11.0), (0.0, -20.0), (6.0, -11.0), (10.0, -6.0), (7.0, 1.0)]), hex(c.0), hex(c.1));
        f.crayon(&poly(&[(0.0, -1.0), (0.0, -13.0)]), 1.6);
    }
}

fn cerf(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.4, 0.0);
    let (clair, robe, sombre) = (hex(0xE5AE78), hex(0xCB8A56), hex(0x9C5F40));
    let creme = (hex(0xFFF8E8), hex(0xF6E0C2));
    let sabot = |q: &Plume, x: f32, y: f32, g: f32| {
        q.trait_de(3.4).forme(&lisse(&[(x - 7.0 * g, y - 9.0), (x + 6.0 * g, y - 9.0), (x + 7.6 * g, y - 1.0), (x + 3.0, y + 1.0), (x - 8.0 * g, y + 1.0), (x - 9.6 * g, y - 2.0)]), hex(0x8A5E58), hex(0x5E3C40));
    };
    // Les pattes du fond, plus sombres.
    for (pts, x, y) in [([(6.0f32, -92.0f32), (3.0, -64.0), (5.0, -44.0), (2.0, -9.0)], 2.0f32, -5.0f32), ([(56.0, -96.0), (46.0, -66.0), (57.0, -42.0), (52.0, -9.0)], 52.0, -5.0)] {
        membre(p, &courbe(&pts), |k| 21.0 - 9.0 * (k * 2.0).min(1.0) + 1.4 * k, hex(0xB0734A), sombre);
        sabot(p, x, y, 0.9);
    }
    // La queue, qui frétille.
    let k = p.plie(vec2(82.0, -132.0), 0.3 * geste(vie, 4.9, 0.9, 0.0) * onde(vie, 0.3, 0.0), 1.0, 1.0);
    k.trait_de(4.0).forme(&lisse(&[(74.0, -138.0), (88.0, -136.0), (95.0, -122.0), (92.0, -106.0), (84.0, -110.0), (77.0, -122.0)]), clair, creme.1);
    let q = p.plie(vec2(0.0, -80.0), 0.0, 1.0, 1.0 + 0.012 * s);
    soude(p, |p| {
        let q = p.plie(vec2(0.0, -80.0), 0.0, 1.0, 1.0 + 0.012 * s);
        q.forme(&lisse(&[(-48.0, -112.0), (-46.0, -138.0), (-26.0, -153.0), (6.0, -150.0), (36.0, -147.0), (62.0, -149.0), (80.0, -138.0), (86.0, -116.0), (80.0, -94.0), (58.0, -80.0), (22.0, -76.0), (-14.0, -76.0), (-38.0, -88.0)]), clair, robe);
        membre(&q, &courbe(&[(-20.0, -116.0), (-30.0, -144.0), (-40.0, -178.0)]), |k| 54.0 - 21.0 * k, robe, clair);
        membre(p, &courbe(&[(-26.0, -96.0), (-28.0, -64.0), (-26.0, -44.0), (-29.0, -9.0)]), |k| 27.0 - 14.0 * (k * 2.0).min(1.0) + 1.0 * k, robe, sombre);
        membre(p, &courbe(&[(67.0, -106.0), (63.0, -78.0), (66.0, -58.0), (77.0, -42.0), (73.0, -9.0)]), |k| 38.0 - 25.0 * (k * 1.7).min(1.0) + 1.0 * k, robe, sombre);
    });
    sabot(p, -29.0, -5.0, 1.0);
    sabot(p, 73.0, -5.0, 1.0);
    // L'ombre du ventre, la croupe, les taches claires du dos.
    q.plein(&lisse(&[(-12.0, -84.0), (20.0, -86.0), (50.0, -90.0), (46.0, -80.0), (20.0, -78.4), (-8.0, -78.6)]), voile(0x7A3F38, 0.28), voile(0x7A3F38, 0.28));
    q.crayon(&courbe(&[(50.0, -126.0), (46.0, -106.0), (52.0, -88.0)]), 3.0);
    q.crayon(&courbe(&[(-8.0, -104.0), (-11.0, -92.0), (-10.0, -82.0)]), 2.6);
    lot(&q, |l| {
        l.plein(&lisse(&[(-4.0, -147.0), (34.0, -143.6), (62.0, -145.6), (76.0, -136.0), (60.0, -139.0), (34.0, -138.0), (4.0, -141.0)]), voile(0xFFE9C0, 0.55), voile(0xFFE9C0, 0.1));
        for (x, y, r) in [(6.0, -132.0, 4.2), (20.0, -127.0, 4.8), (34.0, -132.0, 4.2), (47.0, -136.0, 4.0), (60.0, -132.0, 4.6), (12.0, -116.0, 3.8), (28.0, -113.0, 4.4), (40.0, -119.0, 3.6), (62.0, -117.0, 4.2), (72.0, -124.0, 3.6), (18.0, -103.0, 3.2), (34.0, -101.0, 3.4), (68.0, -103.0, 3.4)] {
            l.plein(&ellipse(x, y, r, r * 0.82, -0.2, 12), hex(0xFFF3DA), hex(0xFBDDB4));
        }
    });
    // Le plastron clair, en mèches.
    q.plein(&lisse(&[(-52.0, -168.0), (-30.0, -162.0), (-14.0, -138.0), (-13.0, -118.0), (-20.0, -108.0), (-23.0, -97.0), (-29.0, -107.0), (-34.0, -92.0), (-39.0, -107.0), (-45.0, -101.0), (-46.6, -118.0), (-46.0, -136.0), (-52.0, -150.0)]), creme.0, creme.1);
    lot(&q, |l| {
        for (x, y) in [(-37.0f32, -138.0f32), (-24.0, -130.0), (-33.0, -122.0), (-41.0, -124.0), (-26.0, -114.0)] {
            l.fil(&courbe(&[(x + 2.0, y - 9.0), (x - 0.6, y), (x + 1.0, y + 7.0)]), 2.4, 0.8, voile(0xC98F62, 0.7));
        }
    });
    // La tête, tournée vers nous ; les bois, puis les oreilles.
    let t = q.plie(vec2(-38.0, -170.0), 0.035 * onde(vie, 5.6, 0.4) - 0.05 * geste(vie, 7.4, 2.8, 1.0), 1.0, 1.0);
    let (bois, pointe) = (hex(0xB98660), hex(0xF9E6C4));
    soude(&t.trait_de(4.0), |q| {
        for s in [-1.0f32, 1.0] {
            let v = |pts: &[(f32, f32)]| courbe(&pts.iter().map(|&(x, y)| (-46.0 + s * x, y)).collect::<Vec<_>>());
            membre(q, &v(&[(9.0, -206.0), (15.0, -222.0), (30.0, -236.0), (39.0, -254.0), (33.0, -276.0)]), |k| 10.4 - 4.6 * k, bois, pointe);
            membre(q, &v(&[(15.0, -221.0), (13.0, -234.0), (6.0, -243.0)]), |k| 7.6 - 2.6 * k, bois, pointe);
            membre(q, &v(&[(30.0, -236.0), (26.0, -250.0), (17.0, -261.0)]), |k| 7.6 - 2.6 * k, bois, pointe);
            membre(q, &v(&[(37.0, -247.0), (48.0, -254.0), (54.0, -266.0)]), |k| 7.4 - 2.6 * k, bois, pointe);
        }
    });
    lot(&t, |l| {
        for s in [-1.0f32, 1.0] {
            l.fil(&courbe(&[(-46.0 + s * 9.6 - 1.6, -212.0), (-46.0 + s * 16.0 - 1.4, -224.0), (-46.0 + s * 29.0 - 1.4, -237.0), (-46.0 + s * 36.0 - 1.4, -250.0)]), 2.4, 0.8, voile(0xFFF6DE, 0.7));
        }
    });
    let o = [geste(vie, 4.3, 0.36, 0.0), geste(vie, 5.9, 0.36, 2.4)];
    for (s, k) in [(-1.0f32, o[0]), (1.0, o[1])] {
        let e = t.plie(vec2(-46.0 + s * 22.0, -200.0), s * (0.1 + 0.34 * k), 1.0, 1.0);
        let v = |pts: &[(f32, f32)]| lisse(&pts.iter().map(|&(x, y)| (-46.0 + s * x, y)).collect::<Vec<_>>());
        e.trait_de(4.0).forme(&v(&[(16.0, -204.0), (28.0, -217.0), (46.0, -221.0), (56.0, -217.0), (50.0, -203.0), (34.0, -193.0), (20.0, -192.0)]), clair, robe);
        e.plein(&v(&[(23.0, -202.0), (32.0, -211.0), (45.0, -215.0), (50.0, -213.0), (44.0, -203.0), (32.0, -197.0)]), hex(0xFFE3CC), hex(0xF6B8A0));
    }
    t.forme(&lisse(&[(-46.0, -213.0), (-28.0, -209.0), (-20.0, -194.0), (-25.0, -178.0), (-34.0, -164.0), (-37.0, -152.0), (-48.0, -145.0), (-60.0, -147.0), (-67.0, -156.0), (-68.0, -170.0), (-73.0, -184.0), (-71.0, -200.0), (-62.0, -210.0)]), hex(0xEDB882), robe);
    // Le chanfrein plus sombre, le tour des yeux et le museau clairs.
    t.plein(&lisse(&[(-47.0, -210.0), (-37.0, -204.0), (-42.0, -188.0), (-46.0, -172.0), (-55.0, -172.0), (-55.0, -188.0), (-58.0, -204.0)]), voile(0x9C5F40, 0.4), voile(0x9C5F40, 0.12));
    for (x, r) in [(-63.6f32, 0.9f32), (-32.0, 1.0)] {
        t.plein(&ellipse(x, -187.0, 9.8 * r, 11.6, 0.0, 20), hex(0xFFF0D6), hex(0xFBD9B0));
        // De temps en temps, un clin d'œil, à nous.
        if x > -46.0 && geste(vie, 9.4, 0.8, 3.0) > 0.35 {
            t.crayon(&courbe(&[(x - 6.4, -185.0), (x, -190.0), (x + 6.4, -185.0)]), 3.2);
        } else {
            oeil(&t, x, -186.4, 6.0 * r, vie, 4.7);
        }
    }
    t.plein(&lisse(&[(-38.0, -160.0), (-40.0, -152.0), (-49.0, -147.4), (-60.0, -149.6), (-65.4, -157.0), (-64.4, -167.0), (-53.0, -171.0), (-42.0, -168.0)]), creme.0, creme.1);
    t.plein(&lisse(&[(-60.6, -168.0), (-52.0, -170.0), (-45.6, -166.6), (-47.6, -161.0), (-53.6, -158.0), (-59.6, -161.6)]), p.encre, p.encre);
    t.plein(&ellipse(-55.4, -166.6, 2.6, 1.3, -0.1, 10), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.8));
    t.crayon(&courbe(&[(-60.0, -153.6), (-54.0, -151.6), (-52.8, -157.0), (-51.0, -152.0), (-44.6, -154.4)]), 2.4);
    for (x, y) in [(-69.0, -174.6), (-27.6, -174.0)] {
        t.plein(&ellipse(x + 1.6, y, 5.0, 3.6, 0.0, 12), voile(0xF58C72, 0.75), voile(0xF58C72, 0.75));
    }
    // Un petit oiseau, sur un andouiller : il sautille, tourne la tête.
    let saut = geste(vie, 3.7, 0.4, 0.5) + geste(vie, 3.7, 0.4, 0.05);
    let b = t.va(8.6, -267.0 - 5.0 * saut).trait_de(3.2);
    for x in [-2.6, 2.8] {
        b.crayon(&poly(&[(x, -4.0), (x - 0.6, 2.4 + 4.0 * saut)]), 2.2);
    }
    b.forme(&lisse(&[(8.0, -10.0), (24.0, -4.0), (22.0, 1.0), (6.0, -3.0)]), hex(0x8FB2CE), hex(0x5F84AC));
    b.forme(&lisse(&[(-13.0, -16.0), (-9.0, -26.0), (1.0, -29.0), (10.0, -23.0), (13.0, -12.0), (8.0, -3.0), (-2.0, -1.0), (-11.0, -6.0)]), hex(0xA9CBE2), hex(0x7CA2C6));
    b.plein(&lisse(&[(-11.4, -16.0), (-5.0, -18.0), (1.0, -10.0), (-1.0, -3.4), (-8.6, -6.0)]), hex(0xFFB07A), hex(0xF08A52));
    b.trait_de(2.4).forme(&lisse(&[(1.0, -15.0), (9.0, -16.0), (14.0, -7.0), (8.0, -5.0), (3.0, -8.0)]), hex(0x86AACB), hex(0x5F84AC));
    b.trait_de(2.2).forme(&poly(&[(-11.4, -21.0), (-19.0, -18.4), (-12.0, -16.4)]), hex(0xFFD37A), hex(0xF2A645));
    oeil(&b, -6.0, -20.6, 2.3, vie, 2.9);
    if vie.is_some() {
        // La vapeur de son souffle.
        for k in 0..3 {
            let u = vie.map_or(0.0, |t| ((t - 0.34 * k as f32) / 4.2).fract() * 4.2 / 2.2);
            if u < 1.0 {
                let a = 0.62 * (u * PI).sin();
                lueur(&t, -66.0 - (26.0 + 5.0 * k as f32) * u, -158.0 + 9.0 * u - 7.0 * u * u * k as f32, 6.0 + 15.0 * u, 5.0 + 11.0 * u, voile(0xFFFFFF, a));
            }
        }
    }
}

fn cabane(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    let (p4, p3) = (p.trait_de(4.0), p.trait_de(3.2));
    // La ramure, derrière : une seule masse, puis ses feuilles.
    let vent = |k: f32| 1.8 * onde(vie, 4.3, k);
    let touffes = [(-4.0f32, -312.0f32, 40.0f32, 28.0f32), (34.0, -322.0, 46.0, 30.0), (74.0, -304.0, 44.0, 36.0), (94.0, -266.0, 37.0, 36.0), (60.0, -270.0, 40.0, 40.0)];
    soude(p, |q| {
        for (k, (x, y, rx, ry)) in touffes.into_iter().enumerate() {
            q.forme(&bosses(x + vent(k as f32), y, rx, ry, 8, 0.12, x), hex(0xFCC468), hex(0xE07F44));
        }
    });
    lot(p, |l| {
        for k in 0..100u32 {
            let (x, y, rx, ry) = touffes[(k % 5) as usize];
            let (a, r) = (des(k, 251) * TAU, 0.88 * des(k, 252).sqrt());
            let (px, py) = (x + vent((k % 5) as f32) + rx * r * a.cos(), y + ry * r * a.sin());
            let u = (0.5 - 0.42 * r * a.sin() + 0.4 * (des(k, 253) - 0.5)).clamp(0.0, 1.0);
            let c = if u > 0.5 { mele(0xF2A24E, 0xFFE79C, u * 2.0 - 1.0) } else { mele(0xC65A38, 0xF2A24E, u * 2.0) };
            let q = amande(px, py, 15.0, 9.4, 0.5 + 2.2 * des(k, 254) + 0.08 * onde(vie, 2.1, k as f32));
            l.plein(&q, c, c);
        }
    });
    // Le tronc et sa fourche.
    creux(p, &lisse(&[(-50.0, 3.0), (-31.0, -8.0), (-24.0, -32.0), (-23.0, -72.0), (-36.0, -102.0), (-70.0, -134.0), (-66.0, -148.0), (-44.0, -146.0), (-18.0, -122.0), (1.0, -108.0), (20.0, -122.0), (44.0, -146.0), (68.0, -148.0), (72.0, -134.0), (38.0, -102.0), (25.0, -72.0), (26.0, -32.0), (33.0, -8.0), (52.0, 3.0), (30.0, 5.0), (14.0, 0.0), (0.0, 6.0), (-16.0, 0.0), (-32.0, 5.0)]), hex(0xC48F68), hex(0x8E5B48));
    lot(p, |l| {
        l.plein(&lisse(&[(24.0, -98.0), (38.0, -112.0), (58.0, -130.0), (36.0, -106.0), (23.0, -72.0), (23.6, -32.0), (30.0, -6.0), (14.0, -5.0), (8.0, -32.0), (10.0, -72.0)]), voile(0x5A2E3A, 0.3), voile(0x5A2E3A, 0.3));
        l.fil(&courbe(&[(-56.0, -136.0), (-28.0, -104.0), (-17.0, -72.0), (-18.0, -34.0), (-26.0, -8.0)]), 5.0, 3.0, voile(0xFFE3B8, 0.5));
        for q in [&[(-8.0f32, -96.0f32), (-6.0, -74.0), (-9.0, -52.0)][..], &[(4.0, -60.0), (2.0, -36.0), (6.0, -12.0)], &[(-10.0, -34.0), (-13.0, -18.0), (-22.0, -4.0)], &[(14.0, -100.0), (12.0, -84.0), (14.0, -68.0)], &[(16.0, -30.0), (18.0, -14.0), (28.0, -3.0)]] {
            l.trace(&courbe(q), 2.4, false);
        }
        // Un nœud du bois.
        l.cerne(&ellipse(1.0, -78.0, 7.6, 9.6, 0.1, 20), 2.4, hex(0x7A4A3E), hex(0x5E3632));
        l.trace(&ellipse(1.0, -78.0, 3.0, 4.6, 0.1, 14), 1.6, true);
        // La mousse des racines.
        for (x, y, rx, ry) in [(-34.0, -3.0, 11.0, 5.4), (-25.0, -16.0, 6.0, 9.0), (36.0, -2.0, 11.0, 4.6)] {
            l.plein(&bosses(x, y, rx, ry, 5, 0.18, x), hex(0xCFD686), hex(0x95A862));
        }
    });
    // Le seau et sa poulie, à droite.
    let se = p.plie(vec2(104.0, -140.0), 0.07 * onde(vie, 3.1, 1.2), 1.0, 1.0);
    membre(&se.trait_de(2.8), &poly(&[(104.0, -140.0), (104.0, -98.0)]), |_| 5.4, hex(0xF6DDAE), hex(0xE9C592));
    let s3 = se.trait_de(3.2);
    membre(&s3.trait_de(2.6), &courbe(&[(91.0, -78.0), (94.0, -92.0), (104.0, -98.0), (114.0, -92.0), (117.0, -78.0)]), |_| 5.0, hex(0xC9C2D0), hex(0xC9C2D0));
    for (x, y, c, d) in [(97.0, -80.0, 0xFF8A6E, 0xD9484A), (110.0, -81.0, 0xFFD070, 0xEE9A45)] {
        s3.forme(&ellipse(x, y, 7.4, 7.0, 0.0, 18), hex(c), hex(d));
        s3.rond(x - 2.4, y - 2.6, 1.7, voile(0xFFFFFF, 0.8));
    }
    s3.trait_de(3.6).forme(&poly(&[(89.0, -78.0), (119.0, -78.0), (115.0, -52.0), (93.0, -52.0)]), hex(0xE9AE72), hex(0xB06E46));
    lot(&se, |l| {
        for x in [97.6f32, 104.0, 110.4] {
            l.trace(&[vec2(x, -76.0), vec2(104.0 + (x - 104.0) * 0.8, -54.0)], 1.8, false);
        }
        for y in [-72.0, -58.0] {
            l.grille(2, 2, |i, j| (vec2(104.0 + (j as f32 * 2.0 - 1.0) * (12.6 + (-y - 55.0) * 0.09), y + 3.4 * i as f32), hex(0x9A93AC)));
        }
    });
    // La terrasse : le dessus, puis le chant des planches, et ses deux poutres.
    for x in [-86.0f32, 70.0] {
        p4.forme(&arrondi(x, -142.0, 18.0, 16.0, 4.0), hex(0xA9704C), hex(0x7E4E3C));
    }
    p4.forme(&poly(&[(-110.0, -163.0), (112.0, -163.0), (121.0, -150.0), (-121.0, -150.0)]), hex(0xF2C68C), hex(0xE0A468));
    p4.forme(&arrondi(-123.0, -152.0, 246.0, 14.0, 4.0), hex(0xD9975E), hex(0xA9663F));
    lot(p, |l| {
        for k in 1..12 {
            let x = -123.0 + 20.5 * k as f32;
            l.trace(&[vec2(x, -149.6), vec2(x, -140.4)], 2.2, false);
            l.plein(&ellipse(x - 10.0, -145.4, 1.4, 1.4, 0.0, 8), hex(0x6B3A30), hex(0x6B3A30));
        }
        l.fil(&[vec2(-118.0, -149.0), vec2(118.0, -149.0)], 1.8, 1.8, voile(0xFFE9BE, 0.7));
    });
    // Le mur, ses planches et leurs clous.
    p.forme(&poly(&[(-82.0, -156.0), (-77.0, -236.0), (50.0, -240.0), (55.0, -156.0)]), hex(0xFBDCA6), hex(0xE2A970));
    lot(p, |l| {
        l.grille(2, 2, |i, j| (vec2(-76.0 + 125.0 * j as f32, -236.0 + 24.0 * i as f32), voile(0x7A3F3A, [0.42, 0.0][i])));
        for k in 0..5 {
            let y = -169.0 - 13.4 * k as f32;
            l.fil(&courbe(&[(-79.0, y), (-20.0, y + 1.2), (53.0, y - 0.6)]), 2.2, 2.2, voile(0x8A5034, 0.8));
            for x in [-74.0, 48.0] {
                l.plein(&ellipse(x, y - 6.4, 1.5, 1.5, 0.0, 8), hex(0x8A5034), hex(0x8A5034));
            }
        }
        for (x, y, d) in [(-24.0, -162.0, 14.0), (38.0, -176.0, 9.0), (-20.0, -216.0, 12.0), (30.0, -161.0, 12.0)] {
            l.fil(&courbe(&[(x, y), (x + d * 0.5, y - 1.6), (x + d, y)]), 1.8, 0.8, voile(0xA9683E, 0.7));
        }
    });
    // La porte, son cœur découpé, sa poignée.
    let porte = [&courbe(&[(-68.0, -156.0), (-67.0, -196.0), (-60.0, -209.0), (-50.0, -213.0), (-40.0, -209.0), (-33.0, -196.0), (-32.0, -156.0)])[..]].concat();
    p4.forme(&porte, hex(0xF0907A), hex(0xC75A54));
    lot(p, |l| {
        for x in [-56.0f32, -44.0] {
            l.trace(&[vec2(x, -157.6), vec2(x, -206.0)], 2.2, false);
        }
        l.plein(&poly(&[(-65.0, -160.0), (-64.4, -194.0), (-60.6, -201.0), (-61.0, -160.0)]), voile(0xFFFFFF, 0.36), voile(0xFFFFFF, 0.12));
        l.cerne(&lisse(&[(-50.0, -185.0), (-56.0, -192.0), (-54.4, -197.0), (-50.0, -194.6), (-45.6, -197.0), (-44.0, -192.0)]), 2.0, hex(0xFFF2B0), hex(0xFFD070));
    });
    p.trait_de(2.4).forme(&ellipse(-37.6, -178.0, 3.0, 3.0, 0.0, 12), hex(0xFFE39A), hex(0xE9A848));
    // La fenêtre ronde : sa lumière vacille ; quelqu'un y passe la tête.
    let feu = 0.5 + 0.28 * onde(vie, 1.9, 0.0) + 0.22 * onde(vie, 0.83, 1.0);
    let (fx, fy) = (12.0f32, -194.0f32);
    if vie.is_some() {
        lueur(p, fx, fy, 50.0, 46.0, voile(0xFFE58E, 0.5 + 0.25 * feu));
    }
    p4.forme(&ellipse(fx, fy, 24.0, 24.0, 0.0, 34), hex(0xD9935E), hex(0xA9663F));
    p3.forme(&ellipse(fx, fy, 17.6, 17.6, 0.0, 30), mele(0xFFE07E, 0xFFF6C0, feu), mele(0xFFB650, 0xFFD078, feu));
    lot(p, |l| {
        for s in [-1.0f32, 1.0] {
            l.plein(&lisse(&[(fx + s * 15.6, fy - 7.0), (fx + s * 8.0, fy - 14.6), (fx + s * 2.0, fy - 15.6), (fx + s * 7.0, fy - 6.0), (fx + s * 12.0, fy + 1.0), (fx + s * 14.0, fy + 9.0), (fx + s * 16.0, fy + 2.0)]), hex(0xFFFBEE), hex(0xF6DDC8));
        }
    });
    p.crayon(&poly(&[(fx, fy - 17.0), (fx, fy + 17.0)]), 3.0);
    p.crayon(&poly(&[(fx - 17.0, fy), (fx + 17.0, fy)]), 3.0);
    // Le visiteur se hisse derrière les fleurs, regarde, redescend.
    let k = (2.4 * geste(vie, 8.0, 4.0, 2.0)).min(1.0);
    let k = k * k * (3.0 - 2.0 * k);
    if k > 0.01 {
        blaireau(&p.va(fx, fy + 17.0 - 12.0 * k).plie(vec2(0.0, 7.0), 0.0, 0.8 + 0.2 * k, k), vie);
    }
    // L'appui et sa jardinière.
    p3.forme(&arrondi(fx - 27.0, fy + 18.0, 54.0, 11.0, 3.0), hex(0xE9AE72), hex(0xB06E46));
    lot(p, |l| {
        for (k, (x, c)) in [(-20.0f32, 0xFF8A7Au32), (-10.0, 0xFFF3DC), (0.0, 0xFFC95E), (10.0, 0xFF8A7A), (20.0, 0xFFF3DC)].into_iter().enumerate() {
            let y = fy + 17.0 - 2.0 * (k % 2) as f32;
            l.plein(&bosses(fx + x, y + 1.6, 6.6, 4.0, 5, 0.2, 0.0), hex(0xA9C06C), hex(0x7F9A50));
            l.cerne(&bosses(fx + x, y - 1.6, 4.6, 4.4, 5, 0.24, 0.4), 1.8, hex(c), hex(c));
            l.plein(&ellipse(fx + x, y - 1.6, 1.5, 1.5, 0.0, 8), hex(0xF2A03C), hex(0xF2A03C));
        }
    });
    // Un tuyau de poêle, sa fumée.
    p4.forme(&poly(&[(22.0, -290.0), (22.0, -322.0), (36.0, -322.0), (36.0, -290.0)]), hex(0xB9B2C8), hex(0x857C9C));
    p4.forme(&lisse(&[(15.0, -321.0), (22.0, -330.0), (29.0, -333.0), (36.0, -330.0), (43.0, -321.0), (29.0, -319.0)]), hex(0xD3CCDE), hex(0x958CAC));
    if vie.is_some() {
        lot(p, |l| for k in 0..4 {
            let u = (t * 0.16 + k as f32 * 0.25).fract();
            let r = 4.0 + 9.0 * u;
            l.plein(&ellipse(36.0 + 26.0 * u + 4.0 * (u * 7.0 + k as f32).sin(), -334.0 - 22.0 * u, r, r * 0.9, 0.0, 16), voile(0xFFFFFF, 0.6 * (1.0 - u)), voile(0xF3E6EE, 0.5 * (1.0 - u)));
        });
    }
    // Le mât et son fanion.
    membre(&p3, &poly(&[(-58.0, -292.0), (-58.0, -343.0)]), |_| 7.0, hex(0xC98A56), hex(0xF2C68C));
    let f = |k: f32, e: f32| (-55.0 + 42.0 * k, -331.0 + e * (10.0 - 7.0 * k) + 3.4 * k.sqrt() * (vie.map_or(0.7, |t| t * 3.6) - k * 4.6).sin());
    let fanion: Vec<Vec2> = courbe(&[f(0.0, -1.0), f(0.35, -1.0), f(0.7, -1.0), f(1.0, 0.0)]).into_iter().chain(courbe(&[f(1.0, 0.0), f(0.7, 1.0), f(0.35, 1.0), f(0.0, 1.0)]).into_iter().skip(1)).collect();
    creux(&p.trait_de(3.8), &fanion, hex(0xFF8F7C), hex(0xE0504E));
    lot(p, |l| l.grille(5, 2, |i, j| { let k = 0.16 + 0.05 * i as f32; let v = f(k, [-0.78, 0.78][j]); (vec2(v.0, v.1), hex(0xFFF3DC)) }));
    // Le toit : une forme un peu cambrée, puis ses bardeaux, du bas vers le haut.
    let toit = |u: f32, v: f32| {
        let (a, b) = (vec2(-66.0, -296.0).lerp(vec2(-100.0, -229.0), v), vec2(44.0, -302.0).lerp(vec2(74.0, -233.0), v));
        a.lerp(b, u) + vec2(0.0, 7.0 * (u * PI).sin() * (1.0 - 0.5 * v) + 4.0 * (v * PI).sin())
    };
    let ligne = |v: f32| -> Vec<Vec2> { (0..=12).map(|i| toit(i as f32 / 12.0, v)).collect() };
    let mut tour = ligne(0.0);
    tour.extend((1..6).map(|i| toit(1.0, i as f32 / 6.0)));
    tour.extend(ligne(1.0).into_iter().rev());
    tour.extend((1..6).rev().map(|i| toit(0.0, i as f32 / 6.0)));
    creux(p, &tour, hex(0x8FC0A8), hex(0x4F8478));
    lot(p, |l| {
        for r in (0..5).rev() {
            let (v0, v1) = (r as f32 / 5.0, (r + 1) as f32 / 5.0);
            for i in 0..10 {
                let d = if r % 2 == 0 { 0.0 } else { 0.5 };
                let (u0, u1) = (((i as f32 - d) / 9.5).clamp(0.0, 1.0), ((i as f32 + 1.0 - d) / 9.5).clamp(0.0, 1.0));
                if u1 - u0 < 0.02 {
                    continue;
                }
                let k = r * 10 + i;
                let v2 = v1 + if r == 4 { 0.03 } else { 0.035 } + 0.03 * des(k, 261);
                let m = (u0 + u1) * 0.5;
                let q = [toit(u0, v0), toit(u1, v0), toit(u1, v2 - 0.05), toit(u1 - 0.012, v2 - 0.01), toit(m, v2), toit(u0 + 0.012, v2 - 0.01), toit(u0, v2 - 0.05)];
                let c = (0.62 - 0.3 * m + 0.4 * (des(k, 262) - 0.5)).clamp(0.0, 1.0);
                l.cerne(&q, 2.1, mele(0x74AD98, 0xC4E3C2, c), mele(0x4C8478, 0x86B9A0, c));
            }
        }
        // Un peu de mousse et quelques feuilles posées dessus.
        for (u, v, r) in [(0.1f32, 0.92f32, 9.0f32), (0.2, 0.98, 7.0), (0.78, 0.5, 7.0)] {
            let m = toit(u, v);
            l.plein(&bosses(m.x, m.y, r, r * 0.6, 5, 0.2, u), hex(0xD9DE8C), hex(0xA3B464));
        }
        for (u, v, a, c) in [(0.34f32, 0.7f32, 0.5f32, 0xF9A24Eu32), (0.62, 0.3, 2.4, 0xFFD070), (0.86, 0.84, 0.9, 0xF07A4C), (0.5, 0.94, 2.8, 0xFFD070)] {
            let m = toit(u, v);
            l.cerne(&amande(m.x, m.y, 13.0, 8.0, a), 1.8, hex(c), hex(c));
        }
    });
    p3.forme(&{ let mut v: Vec<Vec2> = ligne(0.0).iter().map(|q| *q + vec2((q.x + 10.0) * 0.05, -5.0)).collect(); v.extend(ligne(0.0).iter().rev().map(|q| *q + vec2((q.x + 10.0) * 0.05, 4.6))); v }, hex(0xA9704C), hex(0x7E4E3C));
    // La lanterne, sous le bord du toit.
    let la = p.plie(vec2(64.0, -230.0), 0.12 * onde(vie, 2.6, 0.5), 1.0, 1.0);
    if vie.is_some() {
        lueur(&la, 64.0, -207.0, 27.0, 27.0, voile(0xFFE79A, 0.55 + 0.25 * feu));
    }
    la.crayon(&poly(&[(64.0, -231.0), (64.0, -219.0)]), 2.8);
    la.trait_de(3.0).forme(&arrondi(57.0, -215.0, 14.0, 17.0, 4.0), hex(0xFFF3B0), hex(0xFFBE58));
    la.trait_de(3.0).forme(&poly(&[(54.6, -214.0), (64.0, -222.0), (73.4, -214.0)]), hex(0xA79FBC), hex(0x7A7094));
    la.trait_de(3.0).forme(&arrondi(55.6, -200.0, 16.8, 5.0, 2.0), hex(0xA79FBC), hex(0x7A7094));
    // La rambarde et la longue-vue.
    for x in [80.0, 114.0] {
        p3.forme(&arrondi(x - 4.0, -186.0, 8.0, 34.0, 2.6), hex(0xE9AE72), hex(0xB06E46));
    }
    membre(&p3, &poly(&[(66.0, -168.0), (120.0, -168.0)]), |_| 7.4, hex(0xF2C68C), hex(0xD9975E));
membre(&p3, &poly(&[(66.0, -184.0), (120.0, -184.0)]), |_| 8.0, hex(0xF9D6A0), hex(0xE0A468));
    membre(&p3, &poly(&[(95.0, -186.0), (95.0, -196.0)]), |_| 8.0, hex(0xA79FBC), hex(0x7A7094));
    let lv = p.plie(vec2(95.0, -199.0), -0.42 + 0.14 * onde(vie, 6.2, 0.0), 1.0, 1.0).trait_de(3.2);
    lv.forme(&arrondi(69.0, -204.0, 11.0, 11.0, 2.6), hex(0x9A8FB4), hex(0x6E6390));
    lv.forme(&arrondi(78.0, -206.0, 20.0, 15.0, 2.6), hex(0xFFDF92), hex(0xDD9A44));
    lv.forme(&arrondi(96.0, -208.5, 25.0, 20.0, 3.0), hex(0xFFE9A8), hex(0xE5A54C));
    lv.forme(&arrondi(118.0, -210.0, 7.0, 23.0, 3.0), hex(0x9A8FB4), hex(0x6E6390));
    lv.plein(&arrondi(81.0, -203.6, 34.0, 3.0, 1.5), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
    // L'échelle de corde, qui se balance.
    let e = |x: f32, k: f32| { let d = onde(vie, 3.6, -k * 1.1) * 9.0 * k * k; vec2(-99.0 + x + d, -142.0 + 128.0 * k) };
    for x in [-14.0f32, 14.0] {
        membre(&p.trait_de(2.8), &(0..=10).map(|i| e(x, i as f32 / 10.0)).collect::<Vec<_>>(), |_| 6.0, hex(0xF6DDAE), hex(0xE3BE8C));
    }
    for i in 0..6 {
        let k = 0.12 + 0.165 * i as f32;
        membre(&p.trait_de(2.8), &[e(-19.0, k), e(19.0, k)], |_| 8.0, hex(0xF2C68C), hex(0xC98A56));
    }
    // Quelques feuilles devant la fourche.
    let r = p.plie(vec2(52.0, -132.0), 0.05 * onde(vie, 2.7, 0.0), 1.0, 1.0).trait_de(2.8);
    for (x, y, a, c, d) in [(48.0f32, -126.0f32, 0.9f32, 0xFFD070u32, 0xE9984A), (56.0, -124.0, 1.9, 0xF9A24E, 0xD9643E), (-46.0, -124.0, 2.1, 0xFFD070, 0xE9984A)] {
        r.forme(&lisse(&amande(x, y, 22.0, 13.0, a).map(|v| (v.x, v.y))), hex(c), hex(d));
        r.crayon(&[vec2(x, y), vec2(x + 15.0 * a.cos(), y + 15.0 * a.sin())], 1.6);
    }
}

/// Un petit blaireau, à la fenêtre.
fn blaireau(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(2.6);
    for x in [-9.0, 9.0] {
        q.forme(&ellipse(x, -12.0, 4.0, 4.0, 0.0, 12), hex(0x6B5A68), hex(0x4B3E50));
    }
    q.forme(&lisse(&[(-12.6, 4.0), (-13.0, -6.0), (-7.0, -14.0), (0.0, -15.6), (7.0, -14.0), (13.0, -6.0), (12.6, 4.0), (0.0, 7.0)]), hex(0xFFFDF6), hex(0xEDE3EA));
    for s in [-1.0f32, 1.0] {
        q.plein(&lisse(&[(s * 3.0, -13.6), (s * 7.4, -12.0), (s * 10.0, -5.0), (s * 7.6, 1.0), (s * 4.0, -1.0), (s * 3.0, -7.0)]), hex(0x5E4C60), hex(0x4B3E50));
        q.rond(s * 9.4, 1.6, 2.0, voile(0xF59A84, 0.8));
    }
    if vie.map_or(true, |t| (t / 2.7).fract() < 0.94) {
        for s in [-1.0f32, 1.0] {
            q.rond(s * 6.0, -4.6, 2.1, WHITE);
            q.rond(s * 5.8, -4.4, 1.3, hex(0x2E2030));
        }
    }
    q.plein(&ellipse(0.0, -0.6, 3.0, 2.2, 0.0, 12), p.encre, p.encre);
}
