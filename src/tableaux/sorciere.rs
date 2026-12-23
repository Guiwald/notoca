//! « L'Antre de la sorcière » : une cave ronde sous les racines d'un vieil arbre, où mijote une potion. La lumière vient
//! d'en bas : le vert du chaudron, l'orange des bougies. La surprise : un petit fantôme timide entre par la lucarne,
//! salue et rougit.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "L'Antre de la sorcière",
    objets: [
        Objet { nom: "Le chapeau pointu", pluriel: false, l: 154.0, h: 170.0, x: 561.0, y: 751.0, g: 1.0, pose: Pose::Sol, numero: (-4.0, -62.0), dessin: chapeau },
        Objet { nom: "La chauve-souris", pluriel: false, l: 156.0, h: 162.0, x: 96.0, y: 202.0, g: 1.0, pose: Pose::Air, numero: (0.0, -92.0), dessin: chauve_souris },
        Objet { nom: "L'araignée", pluriel: false, l: 124.0, h: 232.0, x: 564.0, y: 234.0, g: 1.0, pose: Pose::Air, numero: (0.0, -56.0), dessin: araignee },
        Objet { nom: "Le crapaud", pluriel: false, l: 154.0, h: 166.0, x: 89.0, y: 740.0, g: 1.0, pose: Pose::Sol, numero: (-10.0, -66.0), dessin: crapaud },
        Objet { nom: "Le grimoire", pluriel: false, l: 194.0, h: 122.0, x: 270.0, y: 788.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -50.0), dessin: grimoire },
        Objet { nom: "Le corbeau", pluriel: false, l: 150.0, h: 204.0, x: 92.0, y: 552.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -100.0), dessin: corbeau },
        Objet { nom: "Le balai volant", pluriel: false, l: 268.0, h: 140.0, x: 272.0, y: 348.0, g: 1.0, pose: Pose::Air, numero: (-78.0, -36.0), dessin: balai },
        Objet { nom: "La boule de cristal", pluriel: false, l: 112.0, h: 164.0, x: 433.0, y: 783.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -104.0), dessin: boule },
        Objet { nom: "L'alambic", pluriel: false, l: 206.0, h: 222.0, x: 535.0, y: 512.0, g: 1.0, pose: Pose::Sol, numero: (-50.0, -104.0), dessin: alambic },
        Objet { nom: "Le chaudron", pluriel: false, l: 230.0, h: 256.0, x: 308.0, y: 618.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -106.0), dessin: chaudron },
    ],
    ordre: [6, 1, 2, 8, 5, 9, 3, 0, 4, 7],
    vide: [(0xDACDF0, 0x54408A), (0xCDE4DC, 0x3C6A7C)],
    encre: 0x2A1B40,
    ombre: (0x2A1B52, 0.34),
    decor,
    devant,
};

// ----- Quelques outils de plus -----

/// Beaucoup de petits détails en un seul maillage, posés dans l'ordre : des pierres, des racines, des bulles.
struct Lot<'a> {
    p: &'a Plume,
    v: Vec<Vertex>,
    i: Vec<u16>,
}

/// Vrai quand on peint : la silhouette se passe de tout ce qui tient en entier au-dedans d'elle.
fn dedans(p: &Plume) -> bool { matches!(p.mode, Mode::Peint(_)) }

/// Dessine un lot de détails ; rien hors des couleurs.
fn lot(p: &Plume, f: impl FnOnce(&mut Lot)) {
    if dedans(p) {
        let mut l = Lot { p, v: vec![], i: vec![] };
        f(&mut l);
        l.verse(9999);
    }
}

impl Lot<'_> {
    /// Vide le lot sur l'écran quand `n` indices de plus n'y tiendraient pas.
    fn verse(&mut self, n: usize) {
        if self.i.len() + n > 4800 && !self.i.is_empty() { draw_mesh(&Mesh { vertices: std::mem::take(&mut self.v), indices: std::mem::take(&mut self.i), texture: None }); }
    }

    fn sommet(&mut self, v: Vec2, c: Color) {
        let q = self.p.p(v.x, v.y);
        self.v.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, self.p.teinte(c)));
    }

    /// Une grille de `n` lignes et `m` colonnes de points colorés.
    fn grille(&mut self, n: usize, m: usize, f: impl Fn(usize, usize) -> (Vec2, Color)) {
        self.verse((n - 1) * (m - 1) * 6);
        let (k, m16) = (self.v.len() as u16, m as u16);
        for a in 0..n * m { let (v, c) = f(a / m, a % m); self.sommet(v, c); }
        for i in 0..n as u16 - 1 { for a in k + i * m16..k + i * m16 + m16 - 1 { self.i.extend([a, a + 1, a + m16, a + 1, a + m16 + 1, a + m16]); } }
    }

    /// Une petite forme bombée, en éventail depuis son premier point, dont chaque point a sa couleur.
    fn facette(&mut self, q: &[Vec2], f: impl Fn(Vec2) -> Color) {
        self.verse(q.len() * 3);
        let k = self.v.len() as u16;
        for (i, &v) in q.iter().enumerate() { self.sommet(v, f(v)); if i > 1 { self.i.extend([k, k + i as u16 - 1, k + i as u16]); } }
    }

    /// La même, en dégradé de haut en bas.
    fn plein(&mut self, q: &[Vec2], haut: Color, bas: Color) {
        let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        self.facette(q, |v| mix(haut, bas, (v.y - lo) / (hi - lo).max(0.01)));
    }

    fn rond(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) { self.plein(&ellipse(x, y, rx, ry, 0.0, if rx > 5.0 { 14 } else if rx > 2.4 { 10 } else { 7 }), c, c); }

    /// Une lueur ronde, qui s'éteint vers son bord.
    fn halo(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        self.verse(60);
        let k = self.v.len() as u16;
        self.sommet(vec2(x, y), c);
        for i in 0..20u16 { let a = i as f32 / 20.0 * TAU; self.sommet(vec2(x + rx * a.cos(), y + ry * a.sin()), alpha(c, 0.0)); self.i.extend([k, k + i + 1, k + (i + 1) % 20 + 1]); }
    }

    /// Un fil dont l'épaisseur va selon `l(k)`, de 0 à son départ à 1 au bout.
    fn fil(&mut self, q: &[Vec2], l: impl Fn(f32) -> f32, c: Color) {
        let s = epure(q, 0.14);
        let g: Vec<usize> = (0..q.len()).filter(|i| i % 2 == 0 || s.contains(i) || i + 1 == q.len()).collect();
        self.grille(g.len(), 2, |i, j| (q[g[i]] + normale(q, g[i]) * l(g[i] as f32 / (q.len() - 1) as f32) * (j as f32 - 0.5), c));
    }

    /// Une feuille en amande : son pied, son angle, sa longueur, sa demi-largeur ; `c` au pied, `d` à la pointe.
    fn feuille(&mut self, o: Vec2, a: f32, g: f32, e: f32, c: Color, d: Color) {
        self.verse(12);
        let (u, k) = (Vec2::from_angle(a) * g, self.v.len() as u16);
        let n = u.perp() * e / g;
        for (v, c) in [(o, c), (o + u * 0.34 + n, c), (o + u * 0.34 - n, c), (o + u * 0.72 + n * 0.66, d), (o + u * 0.72 - n * 0.66, d), (o + u, d)] { self.sommet(v, c); }
        self.i.extend([0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4].map(|i| k + i));
    }

    /// Une étoile à `n` branches.
    fn etoile(&mut self, x: f32, y: f32, r: f32, creux: f32, n: usize, c: Color) {
        let q = etoile(x, y, r, creux, n, 0.0);
        for i in 0..q.len() { self.facette(&[vec2(x, y), q[i], q[(i + 1) % q.len()]], |_| c); }
    }
}

/// La normale au rang `i` d'une ligne.
fn normale(q: &[Vec2], i: usize) -> Vec2 { (q[(i + 1).min(q.len() - 1)] - q[i.saturating_sub(1)]).normalize_or_zero().perp() }

/// Une épaisseur nulle aux deux bouts : un pli, un reflet, une rayure.
fn fuseau(e: f32) -> impl Fn(f32) -> f32 { move |k| 0.4 + e * (k * PI).sin() }

/// Le contour symétrique et lisse dont on donne le côté droit, du bas vers le haut.
fn sym(q: &[(f32, f32)]) -> Vec<Vec2> { lisse(&symetrie(q)) }

/// Un contour aux coins francs : des courbes mises bout à bout.
fn bords(c: &[&[(f32, f32)]]) -> Vec<Vec2> {
    let mut o: Vec<Vec2> = c.iter().flat_map(|c| { let q = courbe(c); epure(&q, 0.12).into_iter().map(|i| q[i]).collect::<Vec<_>>() }).collect();
    o.dedup_by(|a, b| a.distance(*b) < 0.2);
    if o[0].distance(o[o.len() - 1]) < 0.2 { o.pop(); }
    o
}

/// Un membre plié : de `a` à `c`, tiré vers `b`.
fn coude(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> Vec<Vec2> {
    let (a, b, c): (Vec2, Vec2, Vec2) = (a.into(), b.into(), c.into());
    (0..=10).map(|i| { let k = i as f32 / 10.0; a.lerp(b, k).lerp(b.lerp(c, k), k) }).collect()
}

/// Un œil rond, ses deux éclats ; il cligne toutes les `per` secondes.
fn oeil(p: &Plume, x: f32, y: f32, r: f32, vie: Option<f32>, per: f32) {
    if vie.map_or(false, |t| (t / per).fract() > 0.95) { return p.crayon(&coude((x - r, y), (x, y + r * 1.1), (x + r, y)), 3.0); }
    let e = p.encre;
    lot(p, |l| { l.plein(&ellipse(x, y, r, r * 1.16, 0.0, 16), e, e); l.rond(x - r * 0.3, y - r * 0.42, r * 0.38, r * 0.38, WHITE); l.rond(x + r * 0.32, y + r * 0.44, r * 0.2, r * 0.2, voile(0xFFFFFF, 0.8)); });
}

/// Un éclat à quatre branches, dans le dessin.
fn brille(p: &Plume, x: f32, y: f32, r: f32) { if r > 0.4 { p.plein(&etoile(x, y, r, 0.24, 4, 0.0), WHITE, hex(0xFFF7D0)); } }

type Duo = (u32, u32);
const OR: Duo = (0xFFEC9E, 0xE9A045);
const BOIS: Duo = (0xE2AC82, 0x9A6156);

/// Une forme cernée, d'un duo de couleurs.
fn f(p: &Plume, q: &[Vec2], c: Duo) { p.forme(q, hex(c.0), hex(c.1)); }

// ----- Le décor -----

/// Le chaudron éclaire toute la cave ; les murs tournent autour de lui, et le sol autour du cercle de craie.
const FOYER: Vec2 = vec2(312.0, 452.0);
const CERCLE: Vec2 = vec2(312.0, 606.0);
/// La lucarne, son rayon.
const LUCARNE: (f32, f32, f32) = (268.0, 112.0, 56.0);
/// Les bougies : leur flamme, la portée de leur lumière.
const BOUGIES: [(f32, f32, f32); 3] = [(108.0, 252.0, 120.0), (462.0, 566.0, 130.0), (628.0, 764.0, 110.0)];

/// Une couleur qui change avec la distance `d`.
fn rampe(d: f32, c: &[(f32, u32)]) -> Color {
    let i = c.iter().rposition(|c| c.0 <= d).unwrap_or(0).min(c.len() - 2);
    mele(c[i].1, c[i + 1].1, (d - c[i].0) / (c[i + 1].0 - c[i].0))
}

/// La couleur `c` au point `v`, réchauffée par les bougies voisines.
fn jour(v: Vec2, c: Color) -> Color {
    BOUGIES.iter().fold(c, |c, &(x, y, r)| { let k = (1.0 - v.distance(vec2(x, y)) / r).max(0.0); mix(c, Color { a: c.a, ..hex(0xFFC78E) }, 0.72 * k.powf(1.4)) })
}

fn mur(v: Vec2) -> Color {
    jour(v, rampe((v - FOYER).length(), &[(0.0, 0xDDF0C4), (120.0, 0xBCCFC9), (235.0, 0x9D93C6), (380.0, 0x7A64A8), (560.0, 0x554180)]))
}

fn dalle(v: Vec2) -> Color {
    jour(v, rampe(((v - CERCLE) * vec2(1.0, 2.7)).length(), &[(0.0, 0xE2F6C2), (170.0, 0xBFC2C4), (330.0, 0xA184B0), (540.0, 0x7A5A98), (780.0, 0x553E7A)]))
}

/// Le pied du mur : le sol est rond.
fn pied(x: f32) -> f32 { 640.0 - 122.0 * (1.0 - ((x - 312.0) / 400.0).powi(2)).max(0.0).sqrt() }

/// Une pierre taillée entre deux rayons et deux angles autour de `o`, aplatie de `e`, de la matière `m`.
fn bloc(l: &mut Lot, o: Vec2, e: f32, r: (f32, f32), a: (f32, f32), k: u32, m: fn(Vec2) -> Color) {
    let (r0, r1) = (r.0 + 1.6 + 2.0 * des(k, 1), r.1 - 1.6 - 2.0 * des(k, 2));
    let j = 2.0 / r.1;
    let (a0, a1) = (a.0 + j * (1.0 + des(k, 3)), a.1 - j * (1.0 + des(k, 4)));
    let v = |u: f32, w: f32| { let (a, r) = (a0 + (a1 - a0) * u, r0 + (r1 - r0) * w); o + vec2(a.cos(), a.sin() * e) * r };
    let (c, d) = (5.0 / ((a1 - a0) * r1), 0.16);
    let t = 0.2 * (des(k, 5) - 0.5);
    let ton = |v: Vec2| mix(m(v), if t > 0.0 { hex(0xF6E8F0) } else { hex(0x3A2866) }, t.abs() * 1.5);
    l.facette(&[v(0.5, 1.0), v(1.0 - c, 1.0), v(1.0, 1.0 - d), v(1.0, d), v(1.0 - c * 1.4, 0.0), v(0.5, 0.0), v(c * 1.4, 0.0), v(0.0, d), v(0.0, 1.0 - d), v(c, 1.0)], ton);
    // Le côté du feu est clair, l'autre est à l'ombre.
    l.facette(&[v(c * 1.4, 0.03), v(0.5, 0.03), v(1.0 - c * 1.4, 0.03), v(0.94, 0.18), v(0.5, 0.15), v(0.06, 0.18)], |_| voile(0xFFFBEA, 0.3));
    l.facette(&[v(c, 0.98), v(0.5, 0.98), v(1.0 - c, 0.98), v(0.97, 0.76), v(0.5, 0.8), v(0.03, 0.76)], |_| voile(0x3A2866, 0.16));
}

/// Le mur du fond, en rangs de pierres autour du feu ; la terre et ses cailloux, tout en haut.
fn murs(l: &mut Lot, t: f32) {
    l.grille(15, 13, |i, j| { let v = vec2(54.0 * j as f32, 44.0 * i as f32); (v, mix(mur(v), hex(0x3A2866), 0.42)) });
    let (mut r, mut k) = (62.0f32, 0u32);
    for i in 0..9 {
        let h = 39.0 + 1.2 * i as f32;
        let n = ((PI + 0.5) * (r + h * 0.5) / 60.0).round() as u32;
        for j in 0..n {
            let a = |j: f32| -PI - 0.25 + (PI + 0.5) * (j + 0.5 * (i % 2) as f32 - 0.25) / n as f32;
            let m = FOYER + Vec2::from_angle(a(j as f32 + 0.5)) * (r + h * 0.5);
            k += 1;
            if m.x > -30.0 && m.x < 678.0 && m.y > -20.0 && m.y < pied(m.x) + 14.0 && m.distance(vec2(LUCARNE.0, LUCARNE.1)) > 66.0 {
                bloc(l, FOYER, 1.0, (r, r + h), (a(j as f32), a(j as f32 + 1.0)), k, mur);
            }
        }
        r += h;
    }
    // La terre, au-dessus de la voûte.
    let arc = |i: usize| { let a = -PI * (0.02 + 0.96 * i as f32 / 40.0); FOYER + Vec2::from_angle(a) * (416.0 + 9.0 * (i as f32 * 1.7).sin() + 6.0 * (i as f32 * 0.8).cos()) };
    l.grille(41, 4, |i, j| { let v = arc(i); let d = (v - FOYER).normalize(); (v + d * [-16.0, 0.0, 26.0, 330.0][j], [voile(0x2E1F55, 0.0), hex(0x6E5180), hex(0x5A4072), hex(0x483264)][j]) });
    for k in 0..46u32 {
        let a = -PI * (0.05 + 0.9 * des(k, 11));
        let v = FOYER + Vec2::from_angle(a) * (438.0 + 120.0 * des(k, 12));
        let r = 3.0 + 7.0 * des(k, 13);
        l.plein(&ellipse(v.x, v.y, r * 1.25, r, des(k, 14) * 3.0, 8), hex(0x6B5287), hex(0x8E74A4));
    }
    let s = 0.5 + 0.5 * (t * 0.9).sin();
    l.halo(FOYER.x, FOYER.y + 20.0, 270.0, 250.0, voile(0xC6F58E, 0.4 + 0.08 * s));
}

/// La lucarne : la nuit verte, la lune pleine et ses branches, dans un rond de pierres.
fn lucarne(l: &mut Lot, t: f32) {
    let (x, y, r) = LUCARNE;
    l.halo(x, y, 130.0, 130.0, voile(0xC9F7D2, 0.55));
    l.plein(&ellipse(x, y, r + 3.0, r + 3.0, 0.0, 30), hex(0x2F7F8E), hex(0x8AD8B4));
    l.halo(x + 9.0, y - 7.0, 50.0, 50.0, voile(0xF2FFC8, 0.8));
    l.plein(&ellipse(x + 9.0, y - 7.0, 28.0, 28.0, 0.0, 26), hex(0xFBFFE0), hex(0xCDF3A6));
    for (a, b, c) in [(-4.0, -14.0, 6.0), (18.0, -4.0, 4.4), (4.0, 5.0, 3.6), (14.0, -20.0, 3.0)] { l.rond(x + a + 2.0, y + b, c, c * 0.9, voile(0xA9DB8E, 0.6)); }
    for k in 0..7u32 { let a = 2.0 + 0.62 * k as f32; let q = 30.0 + 20.0 * des(k, 21); l.etoile(x + q * a.cos() - 4.0, y + q * a.sin(), 1.6 + 2.0 * (0.5 + 0.5 * (t * 1.3 + k as f32 * 2.0).sin()), 0.3, 4, voile(0xFFFFFF, 0.9)); }
    // Un nuage qui passe, deux branches nues.
    let d = 12.0 * (t * 0.16).sin();
    for (a, b, c) in [(-20.0, 14.0, 17.0), (0.0, 17.0, 20.0), (18.0, 13.0, 13.0)] { l.rond(x + a + d, y + b, c, c * 0.3, voile(0xDDF6E4, 0.7)); }
    let v = 1.4 * (t * 0.7).sin();
    for (q, e) in [
        (vec![(54.0, 26.0), (34.0, 14.0 + v), (16.0, 12.0 + v), (-6.0, 2.0 + 2.0 * v)], 6.0f32), (vec![(32.0, 14.0 + v), (24.0, -2.0 + v), (26.0, -18.0 + v)], 3.6), (vec![(16.0, 12.0 + v), (6.0, 20.0 + v), (-8.0, 22.0 + v)], 3.0),
        (vec![(25.0, -4.0 + v), (14.0, -14.0 + v)], 2.6), (vec![(-50.0, -28.0), (-36.0, -24.0 - v), (-22.0, -28.0 - v)], 4.6), (vec![(-38.0, -24.0 - v), (-30.0, -12.0 - v)], 2.8),
    ] {
        let q: Vec<(f32, f32)> = q.into_iter().map(|(a, b)| (x + a, y + b)).collect();
        l.fil(&courbe(&q), |k| e * (1.0 - 0.75 * k), hex(0x2C5470));
    }
    for (a, b, c) in [(20.0, -6.0, 3.6), (-2.0, 1.0, 2.8), (2.0, 21.0, 0.6), (-26.0, -26.0, 0.8), (27.0, -14.0, 5.4)] { l.feuille(vec2(x + a, y + b + v), c, 9.0, 2.6, hex(0x3C7484), hex(0x3C7484)); }
    // Les claveaux.
    for k in 0..15u32 {
        let a = k as f32 * TAU / 15.0 + 0.1;
        bloc(l, vec2(x, y), 1.0, (r - 1.0, r + 19.0 + 3.0 * des(k, 23)), (a, a + TAU / 15.0), 400 + k, |v| mix(rampe(v.distance(vec2(LUCARNE.0, LUCARNE.1)), &[(56.0, 0xDDF3D8), (68.0, 0xB2AFD2), (80.0, 0x8672B2)]), hex(0x5A4686), 0.0));
    }
}

/// Une racine le long de `v`, d'épaisseur `e` : ronde, claire du côté du feu, l'écorce dans le fil.
fn racine(l: &mut Lot, v: &[(f32, f32)], e: impl Fn(f32) -> f32, s: f32) {
    let q = courbe(v);
    let g = epure(&q, 0.6);
    let m = (q.len() - 1) as f32;
    let en = |i: usize, w: f32| q[i] + normale(&q, i) * w * 0.5 * e(i as f32 / m) * (1.0 + 0.1 * (i as f32 * 0.9 + s).sin());
    l.grille(g.len(), 6, |i, j| {
        let (i, w) = (g[i], j as f32 / 2.5 - 1.0);
        let v = en(i, w);
        let u = 0.5 + 0.5 * w * normale(&q, i).dot((FOYER - q[i]).normalize_or_zero());
        let c = rampe(u, &[(0.0, 0x4A3262), (0.45, 0x7D5B80), (0.8, 0xB58F9C), (1.0, 0x9C7A98)]);
        (v, jour(v, mix(c, hex(0x4C3770), (0.1 + 0.62 * (v.distance(FOYER) - 200.0) / 400.0).clamp(0.0, 0.6))))
    });
    for (w, c, a) in [(-0.5f32, 0x3A2650, 0.4f32), (-0.06, 0x3A2650, 0.34), (0.42, 0x3A2650, 0.36), (0.2, 0xF3DCCB, 0.22), (-0.3, 0xF3DCCB, 0.18)] {
        let r: Vec<Vec2> = g.iter().map(|&i| en(i, w + 0.12 * (i as f32 * 0.45 + s + 4.0 * w).sin())).collect();
        if r.len() > 2 { l.fil(&r, fuseau(2.4), voile(c, a)); }
    }
}

/// Une radicelle qui pend, et se balance à peine.
fn radicelle(l: &mut Lot, x: f32, y: f32, h: f32, d: f32, t: f32) {
    let s = 0.04 * h * (t * 0.6 + x).sin();
    let q = courbe(&[(x, y), (x + d * 0.4, y + h * 0.35), (x - d * 0.2 + s * 0.5, y + h * 0.7), (x + d * 0.5 + s, y + h)]);
    l.fil(&q, |k| 4.4 * (1.0 - k) + 0.8, hex(0x6B4E7C));
    for k in [8usize, 12] { let v = q[k]; l.fil(&courbe(&[(v.x, v.y), (v.x + d * 0.5, v.y + h * 0.1), (v.x + d * 0.7, v.y + h * 0.24)]), |k| 2.2 * (1.0 - k) + 0.5, hex(0x6B4E7C)); }
}

/// Une toile en dentelle, tendue dans un coin : ses rayons de l'angle `a` à l'angle `b`, ses festons, sa rosée.
fn toile(l: &mut Lot, x: f32, y: f32, r: f32, a: f32, b: f32, n: usize) {
    let v = |i: usize, k: f32| vec2(x, y) + Vec2::from_angle(a + (b - a) * i as f32 / n as f32) * r * k * (0.86 + 0.14 * des(i as u32, x as u32));
    let c = voile(0xF1EAFB, 0.62);
    for i in 0..=n { l.fil(&[v(i, 0.0), v(i, 1.06)], |_| 1.5, c); }
    for (j, k) in [0.3f32, 0.52, 0.74, 0.96].into_iter().enumerate() {
        for i in 0..n {
            let (p, q) = (v(i, k), v(i + 1, k));
            let m = p.lerp(q, 0.5).lerp(vec2(x, y), 0.13);
            l.fil(&courbe(&[(p.x, p.y), (m.x, m.y), (q.x, q.y)]), |_| 1.4, c);
            if j % 2 == 1 { l.rond(m.x, m.y + 1.0, 1.9, 1.9, voile(0xFFFFFF, 0.85)); }
        }
    }
}

/// Une bougie de suif, ses coulures, sa flamme en `y`.
fn bougie(l: &mut Lot, x: f32, y: f32, e: f32, h: f32, t: f32) {
    let s = 1.6 * (t * 2.1 + x).sin() + 0.8 * (t * 3.7 + x).sin();
    l.rond(x, y + h, e * 1.5, e * 0.42, hex(0xF0C6A4));
    l.plein(&arrondi4(x - e, y + 9.0, 2.0 * e, h - 9.0, [e * 0.5, e * 0.5, 1.0, 1.0]), hex(0xFFF2CE), hex(0xE3A992));
    for (d, k) in [(-0.7, 0.5), (0.1, 0.34), (0.74, 0.62)] { l.plein(&arrondi(x + e * d - 2.0, y + 11.0, 4.6, (h - 10.0) * k, 2.2), hex(0xFFFBEA), hex(0xFFE2BC)); }
    l.halo(x, y, 44.0, 44.0, voile(0xFFD78A, 0.6 + 0.04 * s));
    l.plein(&[vec2(x + s, y - 13.0), vec2(x + 4.2, y - 2.0), vec2(x + 4.0, y + 4.0), vec2(x, y + 8.0), vec2(x - 4.0, y + 4.0), vec2(x - 4.2, y - 2.0)], hex(0xFFDF7E), hex(0xFF9A4E));
    l.rond(x, y + 3.0, 2.0, 3.6, hex(0xFFFDE6));
}

/// Un bocal qui luit, sans trait ; `k` : ce qu'il contient.
fn bocal(l: &mut Lot, x: f32, y: f32, w: f32, h: f32, c: u32, k: u32, t: f32) {
    l.halo(x, y - h * 0.45, w * 1.7, h * 1.1, voile(c, 0.4 + 0.06 * (t * 1.1 + x).sin()));
    let r = w * 0.26;
    l.plein(&arrondi(x - w * 0.5, y - h, w, h, r), voile(0xF2F6FF, 0.55), voile(0xD5DDF6, 0.7));
    l.plein(&arrondi4(x - w * 0.43, y - h * 0.76, w * 0.86, h * 0.72, [2.0, 2.0, r, r]), mele(c, 0xFFFFFF, 0.4), hex(c));
    l.rond(x, y - h * 0.76, w * 0.43, w * 0.09, mele(c, 0xFFFFFF, 0.7));
    for j in 0..4u32 {
        let (u, v) = ((des(j, x as u32) - 0.5) * w * 0.56, 0.16 + 0.15 * j as f32 + 0.03 * (t * 0.9 + j as f32 * 2.0 + x).sin());
        match k {
            0 => l.etoile(x + u, y - h * v, w * 0.13, 0.45, 5, hex(0xFFF7C8)),
            1 => l.feuille(vec2(x, y - h * (0.1 + 0.13 * j as f32)), if j % 2 == 0 { -0.5 } else { -2.64 }, w * 0.34, w * 0.1, mele(c, 0x2F5E6E, 0.55), mele(c, 0x2F5E6E, 0.35)),
            2 if j < 3 => { let (a, b, r) = (x + (j as f32 - 1.0) * w * 0.24, y - h * (0.2 + 0.2 * (j % 2) as f32), w * 0.17); l.rond(a, b, r, r, WHITE); l.rond(a + r * 0.2, b, r * 0.52, r * 0.52, hex(0x5E4686)); }
            _ => l.rond(x + u, y - h * v, w * 0.07, w * 0.07, voile(0xFFFFFF, 0.8)),
        }
    }
    l.plein(&arrondi(x - w * 0.36, y - h - 7.0, w * 0.72, 9.0, 2.6), hex(0xD9AE92), hex(0xA97B80));
    l.plein(&arrondi(x - w * 0.36, y - h * 0.86, w * 0.13, h * 0.6, w * 0.06), voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.35));
}

/// Une botte d'herbes qui sèche, pendue par son lien.
fn herbes(l: &mut Lot, x: f32, y: f32, h: f32, c: u32, d: u32, fleur: Option<u32>, t: f32) {
    let s = 0.05 * (t * 0.7 + x).sin();
    let o = vec2(x, y + h * 0.26);
    l.fil(&[vec2(x, y - 30.0), o], |_| 1.8, hex(0xD9BFA0));
    for i in 0..9u32 {
        let a = PI * 0.5 + 0.13 * (i as f32 - 4.0) + s;
        let g = h * (0.62 + 0.14 * des(i, 31));
        let m = o + Vec2::from_angle(a) * g;
        l.fil(&[o + Vec2::from_angle(a + PI) * h * 0.13, m], |_| 1.8, mele(c, d, 0.5));
        for j in 0..4u32 { let v = o.lerp(m, 0.34 + 0.2 * j as f32); l.feuille(v, a + if (i + j) % 2 == 0 { 0.7 } else { -0.7 }, h * 0.17, h * 0.045, hex(c), hex(d)); }
        if let Some(r) = fleur { for j in 0..3 { let v = o + (m - o) * (0.86 + 0.12 * j as f32); l.rond(v.x, v.y, 3.4 - 0.6 * j as f32, 3.4 - 0.6 * j as f32, mele(r, 0xFFFFFF, 0.18 * j as f32)); } }
    }
    l.plein(&arrondi(x - 7.0, o.y - 4.0, 14.0, 8.0, 3.0), hex(0xF1C993), hex(0xC78C7A));
}

/// Le sol rond et ses dalles, le cercle de craie autour du chaudron.
fn sols(l: &mut Lot, t: f32) {
    l.grille(12, 19, |i, j| { let x = 36.0 * j as f32; let v = vec2(x, pied(x) + (H - pied(x)) * (i as f32 / 11.0)); (v, mix(dalle(v), hex(0x3A2458), 0.36)) });
    let (mut r, mut k) = (0.0f32, 600u32);
    for i in 0..11 {
        let h = if i == 0 { 70.0 } else { 46.0 + 2.4 * i as f32 };
        let n = (TAU * (r + h * 0.5) / 82.0).round().max(6.0) as u32;
        for j in 0..n {
            let a = |j: f32| TAU * (j + 0.37 * i as f32) / n as f32;
            let v = |a: f32, r: f32| CERCLE + vec2(a.cos(), a.sin() * 0.37) * r;
            let c = [v(a(j as f32), r + h), v(a(j as f32 + 1.0), r + h), v(a(j as f32 + 0.5), r + h), v(a(j as f32), r), v(a(j as f32 + 1.0), r)];
            k += 1;
            if c.iter().all(|c| c.y > pied(c.x) + 2.0) && c.iter().any(|c| c.x > 0.0 && c.x < L && c.y < H) { bloc(l, CERCLE, 0.37, (r, r + h), (a(j as f32), a(j as f32 + 1.0)), k, dalle); }
        }
        r += h;
    }
    // L'ombre au pied du mur, des éboulis.
    l.grille(25, 3, |i, j| { let x = 27.0 * i as f32; (vec2(x, pied(x) + [-10.0, 2.0, 30.0][j]), voile(0x35225C, [0.0, 0.42, 0.0][j])) });
    for k in 0..44u32 {
        let x = 654.0 * des(k, 41);
        let (y, r) = (pied(x) + 1.0 + 9.0 * des(k, 42), 2.6 + 5.4 * des(k, 43));
        let c = dalle(vec2(x, y));
        l.plein(&ellipse(x, y, r * 1.2, r * 0.86, 0.3 * des(k, 44), 8), mix(c, WHITE, 0.24), mix(c, hex(0x3A2458), 0.3));
    }
    // Le cercle : deux tours, des étoiles, des lunes, des points. Il respire.
    let s = 0.5 + 0.5 * (t * 1.2).sin();
    let e = |r: f32, a: f32| CERCLE + vec2(r * a.cos(), r * a.sin() * 0.33);
    l.halo(CERCLE.x, CERCLE.y, 236.0, 84.0, voile(0xD3FF9E, 0.5 + 0.12 * s));
    let c = voile(0xFBFFEC, 0.86 + 0.1 * s);
    for (r, w) in [(192.0f32, 3.0f32), (156.0, 2.2), (150.0, 1.4)] { l.grille(57, 2, |i, j| (e(r + w * (j as f32 - 0.5) * (1.0 + 0.4 * (i as f32 * 2.3).sin()), i as f32 / 56.0 * TAU), c)); }
    for k in 0..16u32 {
        let a = k as f32 * TAU / 16.0 + 0.2;
        let m = e(174.0, a);
        match k % 4 {
            0 => { let q = etoile(0.0, 0.0, 13.0, 0.42, 5, 0.0); for i in 0..10 { l.facette(&[m, m + q[i] * vec2(1.0, 0.5), m + q[(i + 1) % 10] * vec2(1.0, 0.5)], |_| c); } }
            2 => { let q: Vec<Vec2> = (0..=8).map(|i| { let a = 0.6 + 0.62 * i as f32; m + vec2(9.0 * a.cos(), 4.8 * a.sin()) }).collect(); l.fil(&q, fuseau(4.0), c); }
            _ => for d in [-7.0, 0.0, 7.0] { l.rond(m.x + d, m.y, 1.9, 1.3, c); },
        }
    }
}

/// La lumière de la lune tombe de la lucarne ; de la poussière y danse.
fn rayon(l: &mut Lot, t: f32) {
    let (x, y, r) = LUCARNE;
    let s = 0.3 + 0.03 * (t * 0.5).sin();
    l.grille(2, 4, |i, j| (vec2([x - r, x - r * 0.4, x + r * 0.4, x + r][j] * (1 - i) as f32 + [180.0, 250.0, 420.0, 520.0][j] * i as f32, [y, 560.0][i]), voile(0xDCFFD8, if i == 0 && j % 3 != 0 { s } else { 0.0 })));
}

/// La surprise : un petit fantôme, timide. `a` : de 0 à 1, de la lucarne à sa place.
fn fantome(p: &Plume, t: f32, a: f32) {
    let k = 0.2 + 0.8 * a;
    let (x, y) = (LUCARNE.0 + (383.0 - LUCARNE.0) * a + 5.0 * (t * 0.6).sin() * a, LUCARNE.1 + (190.0 - LUCARNE.1) * a - 34.0 * (a * PI).sin() + 5.0 * (t * 1.1).sin() * a);
    let o = (a * 4.0).min(1.0);
    let p = &p.va(x, y).echelle(k).trait_de(0.0);
    lot(p, |l| l.halo(0.0, -56.0, 92.0, 96.0, voile(0xEFFFF2, 0.75 * o)));
    let onde = |x: f32| 5.0 * (t * 2.0 + x * 0.09).sin();
    let corps = |d: f32| {
        let mut v = courbe(&[(-38.0 - d, -8.0), (-40.0 - d, -40.0), (-37.0 - d, -80.0), (-20.0, -108.0 - d), (4.0, -115.0 - d), (26.0, -106.0 - d), (39.0 + d, -78.0), (41.0 + d, -40.0), (44.0 + d, -6.0)]);
        v.extend((1..24).map(|i| { let u = i as f32 / 24.0; let x = 44.0 + d - (82.0 + 2.0 * d) * u; vec2(x, -4.0 + d + 9.0 * (u * PI * 4.0).sin().abs() + 0.5 * onde(x)) }));
        v
    };
    creux(p, &corps(3.0), voile(0xB9A8E6, 0.7 * o), voile(0x8FD3C8, 0.7 * o));
    creux(p, &corps(0.0), voile(0xFFFFFF, o), voile(0xDDF7EE, 0.94 * o));
    // Une main devant la bouche, l'autre qui salue.
    let salut = 0.5 * (t * 3.2).sin();
    let (c, d) = (voile(0xFFFFFF, o), voile(0xF4FCFA, o));
    let m = vec2(47.0, -62.0) + Vec2::from_angle(-1.15 + salut) * 25.0;
    membre(p, &courbe(&[(32.0, -58.0), (46.0, -61.0), (m.x, m.y)]), |k| 15.0 - 2.0 * k, d, c);
    lot(p, |l| {
        l.rond(-14.0, -80.0, 5.6, 7.2, voile(0x3A2A5C, o));
        l.rond(12.0, -80.0, 5.6, 7.2, voile(0x3A2A5C, o));
        for x in [-12.4, 13.6] { l.rond(x, -83.0, 2.1, 2.1, voile(0xFFFFFF, o)); }
        let r = 0.7 + 0.3 * (t * 0.9).sin();
        for x in [-26.0, 24.0] { l.rond(x, -69.0, 8.4, 5.4, voile(0xFF9DB4, 0.85 * r * o)); }
        l.fil(&courbe(&[(-6.0, -68.0), (-1.0, -64.6), (5.0, -68.0)]), |_| 2.6, voile(0x3A2A5C, o));
        l.fil(&courbe(&[(-28.0, -88.0), (-20.0, -101.0), (-6.0, -107.0)]), fuseau(5.0), voile(0xFFFFFF, 0.9 * o));
    });
    lot(p, |l| l.fil(&courbe(&[(-38.0, -40.0), (-28.0, -30.0), (-12.0, -37.0 + 2.0 * salut)]), fuseau(9.0), voile(0x9ED2CC, 0.6 * o)));
    membre(p, &courbe(&[(-31.0, -46.0), (-24.0, -39.0), (-13.0, -44.0 + 2.0 * salut)]), |k| 14.0 - 1.0 * k, voile(0xF0FBF8, o), c);
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    lot(p, |l| {
        murs(l, t);
        lucarne(l, t);
        for (x, y, h, d) in [(340.0, 10.0, 44.0, -8.0), (508.0, 6.0, 40.0, -9.0)] { radicelle(l, x, y, h, d, t); }
        sols(l, t);
        // Les deux grosses racines des côtés, leurs branches servent d'étagères.
        racine(l, &[(648.0, 330.0), (640.0, 420.0), (652.0, 520.0), (630.0, 600.0), (660.0, 700.0)], |k| 40.0 - 6.0 * k, 0.4);
        racine(l, &[(700.0, 486.0), (640.0, 520.0), (560.0, 530.0), (480.0, 526.0), (428.0, 516.0), (406.0, 498.0), (412.0, 484.0), (422.0, 488.0)], |k| 40.0 - 32.0 * k, 2.0);
        racine(l, &[(560.0, -30.0), (606.0, 34.0), (642.0, 130.0), (634.0, 240.0), (652.0, 360.0)], |k| 50.0 - 14.0 * k, 1.0);
        racine(l, &[(74.0, -30.0), (20.0, 60.0), (0.0, 180.0), (14.0, 300.0), (-2.0, 420.0), (10.0, 520.0), (-10.0, 640.0)], |k| 48.0 - 8.0 * k, 3.0);
        racine(l, &[(-20.0, 84.0), (40.0, 40.0), (100.0, 30.0), (160.0, 24.0), (212.0, -4.0), (240.0, -30.0)], |k| 28.0 - 6.0 * k, 4.0);
        racine(l, &[(300.0, -34.0), (346.0, 14.0), (404.0, 30.0), (470.0, 26.0), (530.0, -4.0), (560.0, -40.0)], |k| 20.0 + 6.0 * k, 8.0);
        racine(l, &[(392.0, 22.0), (420.0, 44.0), (446.0, 48.0), (456.0, 66.0), (448.0, 82.0), (436.0, 78.0)], |k| 13.0 - 10.0 * k, 9.0);
        racine(l, &[(150.0, 20.0), (182.0, 34.0), (190.0, 62.0), (178.0, 92.0), (188.0, 116.0)], |k| 14.0 - 12.0 * k, 1.5);
        racine(l, &[(-20.0, 286.0), (30.0, 308.0), (84.0, 308.0), (124.0, 298.0), (140.0, 280.0), (132.0, 270.0)], |k| 24.0 - 19.0 * k, 5.0);
        racine(l, &[(-20.0, 520.0), (40.0, 560.0), (110.0, 568.0), (168.0, 560.0), (192.0, 542.0), (186.0, 528.0), (176.0, 534.0)], |k| 38.0 - 30.0 * k, 6.0);
        herbes(l, 490.0, 42.0, 72.0, 0x9CC7A2, 0x5F8F94, Some(0xC79BF2), t);
        for (x, y, h, d) in [(60.0, 322.0, 26.0, -7.0), (150.0, 574.0, 24.0, 6.0), (468.0, 536.0, 28.0, -8.0), (600.0, 540.0, 40.0, 8.0), (16.0, 64.0, 60.0, 8.0)] { radicelle(l, x, y, h, d, t); }
        for (x, w, h, c, k) in [(34.0, 30.0, 46.0, 0x6FD8C8, 2), (72.0, 26.0, 36.0, 0xFF9EC0, 0)] { bocal(l, x, 298.0, w, h, c, k, t); }
        bougie(l, 108.0, 252.0, 7.0, 40.0, t);
        toile(l, 650.0, -2.0, 92.0, PI * 0.5 + 0.06, PI - 0.06, 5);
        racine(l, &[(670.0, 700.0), (610.0, 744.0), (540.0, 748.0), (486.0, 756.0), (468.0, 790.0), (440.0, 812.0)], |k| 46.0 - 26.0 * k, 7.0);
        // Les bougies du sol.
        for (x, y, e, h) in [(462.0, 566.0, 8.0, 44.0), (480.0, 584.0, 7.0, 30.0), (447.0, 590.0, 6.0, 24.0)] { bougie(l, x, y, e, h, t + x); }
        rayon(l, t);
    });
    let a = e.surprise();
    if a > 0.0 { fantome(p, t, a); }
}

/// Un champignon qui luit, sans trait.
fn champignon(l: &mut Lot, x: f32, y: f32, g: f32, d: f32, c: u32, t: f32) {
    let s = 0.5 + 0.5 * (t * 1.1 + x).sin();
    let (m, q) = (vec2(x + d, y - 34.0 * g), courbe(&[(x, y), (x + d * 0.2, y - 16.0 * g), (x + d, y - 34.0 * g)]));
    l.halo(m.x, m.y, 50.0 * g, 46.0 * g, voile(c, 0.4 + 0.14 * s));
    l.fil(&q, |k| (10.0 - 4.0 * k) * g, mele(c, 0xEADFF6, 0.7));
    l.plein(&ellipse(m.x, m.y + 1.0, 19.0 * g, 5.4 * g, 0.0, 14), mele(c, 0x3E2C68, 0.5), mele(c, 0xFFFFFF, 0.5));
    let v: Vec<Vec2> = (0..=12).map(|i| { let a = PI + PI * i as f32 / 12.0; m + vec2(21.0 * a.cos(), 19.0 * a.sin() + 1.0) * g }).chain([m + vec2(0.0, 4.6) * g]).collect();
    l.plein(&v, mele(c, 0xFFFFFF, 0.45), mele(c, 0x4A3A86, 0.3));
    for (a, b, r) in [(-9.0, -7.0, 2.6), (2.0, -12.0, 3.2), (11.0, -6.0, 2.2)] { l.rond(m.x + a * g, m.y + b * g, r * g, r * g * 0.8, voile(0xFFFFFF, 0.6 + 0.35 * s)); }
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    lot(p, |l| {
        // Des racines sombres et des champignons dans les coins.
        for (s, x) in [(1.0f32, 0.0f32), (-1.0, L)] {
            let q = courbe(&[(x - 20.0 * s, 742.0), (x + 18.0 * s, 768.0), (x + 62.0 * s, 784.0), (x + 118.0 * s, 804.0)]);
            l.grille(q.len(), 2, |i, j| if j == 0 { (q[i], hex(0x5C437F)) } else { (vec2(q[i].x, 812.0), hex(0x3A2860)) });
            l.fil(&q, fuseau(2.6), voile(0xC9B0E0, 0.6));
        }
        for (x, y, g, d, c) in [(26.0, 796.0, 0.9, -5.0, 0x5FE0CC), (52.0, 802.0, 0.62, 5.0, 0x5FE0CC), (8.0, 806.0, 0.6, 2.0, 0xC79BF2), (600.0, 803.0, 0.62, -5.0, 0xF29BD0), (634.0, 806.0, 0.5, 4.0, 0xF29BD0)] { champignon(l, x, y, g, d, c, t); }
        // Des bulles vertes et des étincelles qui montent.
        for k in 0..26u32 {
            let u = (des(k, 51) + t * (0.018 + 0.02 * des(k, 52))).fract();
            let a = (u * PI).sin().sqrt();
            let (x, y) = (60.0 + 530.0 * des(k, 53) + 12.0 * (t * 0.6 + k as f32).sin(), 640.0 - 600.0 * u);
            if k % 2 == 0 {
                let r = 3.0 + 4.4 * des(k, 54);
                l.rond(x, y, r, r, voile(0xCFFF9C, 0.3 * a));
                l.grille(15, 2, |i, j| (vec2(x, y) + Vec2::from_angle(i as f32 * TAU / 14.0) * (r - 1.3 * j as f32), voile(0xF0FFD8, 0.75 * a)));
                l.rond(x - r * 0.36, y - r * 0.4, r * 0.24, r * 0.24, voile(0xFFFFFF, 0.9 * a));
            } else { l.etoile(x, y, 4.6 * (0.5 + 0.5 * (t * 1.6 + k as f32).sin().abs()), 0.26, 4, voile(0xFFF6C8, 0.9 * a)); }
        }
    });
}

// ----- Les objets -----

fn chapeau(p: &Plume, vie: Option<f32>) {
    const VELOURS: Duo = (0xB18CF4, 0x5A34A8);
    // De temps en temps il se soulève : deux yeux brillent dessous.
    let m = geste(vie, 6.4, 3.2, 1.0).powf(0.6);
    if m > 0.02 {
        p.plein(&ellipse(0.0, -21.0, 48.0, 22.0, 0.0, 30), hex(0x4A3480), hex(0x24163C));
        for s in [-1.0f32, 1.0] { p.plein(&ellipse(16.0 * s + 2.0 * onde(vie, 1.7, 0.0), -13.0, 8.0, 7.4 * m, 0.0, 18), hex(0xFFF7A8), hex(0xFFD04E)); p.plein(&ellipse(16.0 * s + 3.4 * onde(vie, 1.7, 0.0), -13.0, 2.6, 5.6 * m, 0.0, 10), hex(0x2A1B40), hex(0x2A1B40)); }
    }
    let q = &p.va(0.0, -23.0 * m).plie(vec2(-60.0, -14.0), -0.05 * m, 1.0, 1.0);
    f(q, &lisse(&[(-77.0, -13.0), (-68.0, -26.0), (-34.0, -37.0), (10.0, -39.0), (50.0, -36.0), (74.0, -28.0), (76.0, -17.0), (56.0, -5.0), (18.0, 1.0), (-26.0, 1.0), (-62.0, -3.0)]), VELOURS);
    lot(q, |l| { l.fil(&courbe(&[(-70.0, -13.0), (-48.0, -5.0), (-10.0, -2.0), (30.0, -4.0), (62.0, -12.0), (72.0, -20.0)]), fuseau(3.6), voile(0xE3D2FF, 0.65)); l.halo(0.0, -20.0, 62.0, 15.0, voile(0x2E1660, 0.75)); });
    // Le cône cabossé ; sa pointe se redresse et retombe.
    let g = 0.16 * onde(vie, 3.2, 0.0) - 0.05 * m;
    let plie = |v: Vec2| { let k = ((-108.0 - v.y) / 36.0).max((v.x - 44.0) / 14.0).clamp(0.0, 1.0); let o = vec2(8.0, -112.0); if v.y > -100.0 { v } else { o + Vec2::from_angle(-g * k).rotate(v - o) } };
    let cone: Vec<Vec2> = bords(&[&[(-49.0, -24.0), (-44.0, -46.0), (-41.0, -62.0)], &[(-41.0, -62.0), (-45.0, -70.0), (-34.0, -92.0), (-24.0, -112.0)], &[(-24.0, -112.0), (-27.0, -120.0), (-10.0, -145.0), (18.0, -162.0), (44.0, -161.0), (59.0, -147.0), (64.0, -122.0)], &[(64.0, -122.0), (55.0, -132.0), (48.0, -136.0), (34.0, -129.0), (31.0, -112.0)], &[(31.0, -112.0), (37.0, -104.0), (38.0, -84.0), (45.0, -66.0)], &[(45.0, -66.0), (51.0, -60.0), (50.0, -42.0), (55.0, -24.0)], &[(55.0, -24.0), (28.0, -15.0), (0.0, -13.0), (-28.0, -15.0), (-49.0, -24.0)]]).into_iter().map(plie).collect();
    creux(q, &cone, hex(VELOURS.0), hex(VELOURS.1));
    let c = |v: &[(f32, f32)]| -> Vec<Vec2> { courbe(v).into_iter().map(plie).collect() };
    lot(q, |l| {
        for v in [[(40.0, -62.0), (20.0, -70.0), (-8.0, -66.0)], [(28.0, -110.0), (10.0, -116.0), (-8.0, -110.0)], [(33.0, -128.0), (18.0, -138.0), (4.0, -136.0)], [(-40.0, -64.0), (-24.0, -58.0), (-10.0, -60.0)]] { l.fil(&c(&v), |k| 4.4 - 3.4 * k, hex(0x43247F)); }
        l.fil(&c(&[(30.0, -104.0), (30.0, -84.0), (40.0, -58.0), (44.0, -40.0)]), fuseau(9.0), voile(0x2E1660, 0.3));
        l.fil(&c(&[(-34.0, -76.0), (-26.0, -94.0), (-16.0, -110.0)]), fuseau(5.6), voile(0xFFFFFF, 0.6));
        l.fil(&c(&[(-14.0, -128.0), (2.0, -146.0), (24.0, -153.0)]), fuseau(5.0), voile(0xFFFFFF, 0.6));
        for (x, y, r) in [(-20.0, -76.0, 6.4), (4.0, -98.0, 4.6), (-8.0, -122.0, 4.0), (34.0, -147.0, 4.4), (-32.0, -52.0, 3.6), (30.0, -50.0, 3.4)] { let v = plie(vec2(x, y)); l.etoile(v.x, v.y, r, 0.45, 5, hex(0xFFE58A)); }
    });
    // Une pièce cousue.
    let r = &q.plie(vec2(16.0, -82.0), 0.2, 1.0, 1.0);
    if dedans(p) { r.trait_de(2.4).forme(&arrondi(6.0, -92.0, 21.0, 19.0, 3.0), hex(0x8FEBDC), hex(0x3FA0AC)); }
    lot(r, |l| for (x, y, d) in [(6.0, -87.0, 0.0), (6.0, -79.0, 0.0), (27.0, -87.0, 0.0), (27.0, -79.0, 0.0), (12.0, -92.0, 1.5), (21.0, -92.0, 1.5), (12.0, -73.0, 1.5), (21.0, -73.0, 1.5)] { let d = d * PI / 3.0; l.fil(&[vec2(x, y) - Vec2::from_angle(d) * 3.4, vec2(x, y) + Vec2::from_angle(d) * 3.4], |_| 1.7, hex(0xFFF1D4)); });
    // Le ruban et sa boucle.
    f(&q.trait_de(3.8), &bords(&[&[(-46.0, -46.0), (-20.0, -37.0), (4.0, -35.0), (28.0, -37.0), (50.0, -46.0)], &[(50.0, -46.0), (56.0, -23.0)], &[(56.0, -23.0), (30.0, -13.0), (2.0, -11.0), (-28.0, -13.0), (-51.0, -23.0)], &[(-51.0, -23.0), (-46.0, -46.0)]]), (0xFFC877, 0xE8703E));
    lot(q, |l| l.fil(&courbe(&[(-43.0, -38.0), (-30.0, -33.0), (-18.0, -31.0)]), fuseau(3.4), voile(0xFFFFFF, 0.7)));
    f(&q.trait_de(3.4), &arrondi(-13.0, -39.0, 32.0, 30.0, 6.0), OR);
    if dedans(p) { q.trait_de(2.8).forme(&arrondi(-5.0, -31.0, 16.0, 14.0, 2.6), hex(0xE8803E), hex(0xD0562E)); }
    membre(&q.trait_de(2.4), &poly(&[(-10.0, -24.0), (17.0, -24.0)]), |_| 7.0, hex(0xFFF6C4), hex(0xFFDC84));
    // Une étoile pend à la pointe.
    let v = plie(vec2(62.0, -124.0));
    let e = &q.plie(v, 0.3 * onde(vie, 2.1, 0.8), 1.0, 1.0).va(v.x, v.y);
    e.trait_de(2.0).tige(&poly(&[(0.0, 0.0), (0.0, 9.0)]), 1.4, hex(0xFFE58A));
    f(&e.trait_de(3.2), &etoile(0.0, 19.0, 11.5, 0.52, 5, 0.0), OR);
}
fn chauve_souris(p: &Plume, vie: Option<f32>) {
    // Dessinée debout, puis retournée : elle dort la tête en bas, et se balance par les pieds.
    let q = &p.plie(vec2(0.0, -162.0), 0.045 * onde(vie, 3.6, 0.0), 1.0, 1.0).plie(vec2(0.0, -81.0), 0.0, 1.0, -1.0);
    const FUR: Duo = (0xB06AA6, 0xF3B4CC);
    let ouvre = geste(vie, 5.2, 3.4, 0.0).powf(0.7);
    for (s, k) in [(-1.0f32, 0.16 * ouvre), (1.0, ouvre)] {
        let a = q.plie(Vec2::ZERO, 0.0, s, 1.0).plie(vec2(20.0, -88.0), -0.16 * k, 1.0 + 0.34 * k, 1.0);
        let m = bords(&[&[(14.0, -96.0), (34.0, -118.0), (56.0, -128.0)], &[(56.0, -128.0), (74.0, -108.0), (78.0, -76.0)], &[(78.0, -76.0), (68.0, -70.0), (60.0, -42.0)], &[(60.0, -42.0), (50.0, -47.0), (38.0, -22.0)], &[(38.0, -22.0), (28.0, -36.0), (10.0, -34.0)]]);
        creux(&a, &m, hex(0x7E4A9A), hex(0xC77CC0));
        lot(&a, |l| {
            for (x, y) in [(77.0, -77.0), (60.0, -45.0), (39.0, -26.0)] { l.fil(&coude((55.0, -126.0), ((55.0 + x) * 0.5 + 5.0, (y - 126.0) * 0.5), (x - 1.0, y - 2.0)), |k| 4.6 - 2.4 * k, hex(0x6A3C88)); }
            l.fil(&courbe(&[(22.0, -100.0), (36.0, -114.0), (54.0, -122.0)]), fuseau(3.0), voile(0xFFDDF0, 0.55));
        });
        f(&a.trait_de(3.0), &poly(&[(52.0, -124.0), (54.0, -140.0), (62.0, -126.0)]), (0xE8CDB4, 0xFFF4DE));
    }
    // Les pieds, agrippés à la racine.
    for x in [-14.0f32, 14.0] {
        membre(&q.trait_de(3.8), &poly(&[(x * 0.9, -26.0), (x, -8.0)]), |_| 13.0, hex(0xB06AA6), hex(0xB06AA6));
        for d in [-6.4, 0.0, 6.4] { f(&q.trait_de(2.8), &ellipse(x + d, -4.6, 3.9, 6.0, 0.0, 10), (0xF3A6B8, 0xFFD6D2)); }
    }
    f(q, &sym(&[(0.0, -10.0), (22.0, -15.0), (35.0, -36.0), (36.0, -62.0), (26.0, -90.0), (0.0, -100.0)]), FUR);
    q.plein(&sym(&[(0.0, -18.0), (15.0, -22.0), (23.0, -40.0), (22.0, -62.0), (0.0, -76.0)]), hex(0xF1BFD6), hex(0xFFE3E6));
    lot(q, |l| for (x, y, h) in [(-7.0, -40.0, 9.0), (0.0, -43.0, 12.0), (7.0, -40.0, 9.0)] { l.fil(&coude((x, y), (x + 1.6, y + h * 0.5), (x, y + h)), fuseau(2.4), voile(0xC777A8, 0.75)); });
    // Les grandes oreilles, puis la tête ronde.
    let r = 0.1 * geste(vie, 3.1, 0.5, 0.4);
    for s in [-1.0f32, 1.0] {
        let o = q.plie(Vec2::ZERO, 0.0, s, 1.0).plie(vec2(22.0, -132.0), r, 1.0, 1.0);
        f(&o, &lisse(&[(4.0, -130.0), (12.0, -152.0), (30.0, -162.0), (42.0, -148.0), (40.0, -120.0)]), FUR);
        o.plein(&lisse(&[(14.0, -134.0), (19.0, -149.0), (30.0, -154.0), (35.0, -144.0), (33.0, -126.0)]), hex(0xFF9FBE), hex(0xF77FA6));
    }
    f(q, &sym(&[(0.0, -74.0), (24.0, -78.0), (41.0, -94.0), (43.0, -114.0), (30.0, -132.0), (10.0, -139.0), (0.0, -146.0)]), FUR);
    q.plein(&sym(&[(0.0, -80.0), (16.0, -83.0), (22.0, -94.0), (10.0, -104.0), (0.0, -103.0)]), hex(0xFFD8E2), hex(0xFFECEC));
    lot(q, |l| { l.fil(&courbe(&[(-35.0, -106.0), (-31.0, -120.0), (-19.0, -130.0)]), fuseau(4.6), voile(0xFFFFFF, 0.5)); for x in [-31.0, 31.0] { l.rond(x, -93.0, 7.4, 5.0, voile(0xFF6F9A, 0.65)); } });
    oeil(q, -17.0, -107.0, 7.0, vie, 3.7);
    oeil(q, 17.0, -107.0, 7.0, vie, 3.7);
    if !dedans(q) { return; }
    // Le museau, le sourire et son unique dent.
    q.plein(&lisse(&[(-5.0, -102.0), (5.0, -102.0), (0.0, -95.0)]), hex(0x8C3E78), hex(0x8C3E78));
    q.crayon(&courbe(&[(-14.0, -93.0), (-7.0, -88.4), (0.0, -91.0), (7.0, -88.4), (14.0, -93.0)]), 2.8);
    q.trait_de(2.0).forme(&lisse_fine(&[(3.0, -89.4), (11.6, -89.8), (10.0, -83.0), (7.4, -79.0), (4.8, -83.0)]), WHITE, WHITE);
}
fn araignee(p: &Plume, vie: Option<f32>) {
    // Elle monte et descend au bout de son fil ; ses pattes du haut le tiennent.
    let y = 13.0 * onde(vie, 4.6, 0.0);
    let q = &p.va(0.0, y).plie(vec2(0.0, -240.0), 0.03 * onde(vie, 3.7, 1.0), 1.0, 1.0);
    q.trait_de(1.8).tige(&poly(&[(0.0, -260.0), (0.0, -96.0)]), 1.8, WHITE);
    let patte = |a: (f32, f32), b: (f32, f32), c: (f32, f32), k: f32, j: usize| for s in [-1.0f32, 1.0] {
        let d = 3.0 * onde(vie, 1.5, k + s);
        let v = coude((a.0 * s, a.1), (b.0 * s, b.1 + d), (c.0 * s, c.1 + d));
        membre(&q.trait_de(4.0), &v, |k| 13.0 - 2.4 * k, hex(0x55B8BC), hex(0x3E98A8));
        // Les chaussettes à rayures.
        lot(q, |l| for (n, w) in v[j..].windows(2).enumerate() { l.fil(w, |_| 8.4, hex(if n % 2 == 0 { 0xFF9A7E } else { 0xFFF1D4 })); });
    };
    patte((12.0, -88.0), (52.0, -132.0), (5.0, -150.0), 0.0, 5);
    patte((30.0, -74.0), (66.0, -112.0), (57.0, -62.0), 1.0, 4);
    patte((32.0, -54.0), (72.0, -66.0), (55.0, -20.0), 2.2, 4);
    patte((22.0, -36.0), (50.0, -34.0), (33.0, -4.0), 3.4, 4);
    f(q, &bosses(0.0, -60.0, 45.0, 43.0, 20, 0.08, 0.0), (0xB4F8E8, 0x3A9CB0));
    let g = |x: f32, y: f32| vec2(x, y - 60.0);
    lot(q, |l| {
        for k in 0..26u32 { let (a, r) = (TAU * des(k, 71), 20.0 + 18.0 * des(k, 72)); let v = g(r * a.cos(), r * a.sin()); l.fil(&[v, v + Vec2::from_angle(a) * 6.0], |k| 2.4 - 1.8 * k, if a.sin() < 0.1 { voile(0xFFFFFF, 0.5) } else { voile(0x1F6E8A, 0.5) }); }
        l.fil(&courbe(&[(-31.0, -70.0), (-25.0, -86.0), (-9.0, -95.0)]), fuseau(5.0), voile(0xFFFFFF, 0.75));
        for x in [-29.0, 29.0] { l.rond(x, -50.0, 7.4, 5.0, voile(0xFF8FA8, 0.8)); }
    });
    for s in [-1.0f32, 1.0] {
        oeil(q, 14.0 * s, -63.0, 9.4, vie, 4.3);
        oeil(q, 29.0 * s, -72.0, 4.2, vie, 4.3);
        oeil(q, 9.0 * s, -82.0, 3.4, vie, 3.1);
        if dedans(q) { q.plein(&poly(&[(3.0 * s - 3.0, -48.0), (3.0 * s + 3.0, -48.0), (3.0 * s, -41.0)]), WHITE, WHITE); }
    }
    q.crayon(&coude((-9.0, -50.0), (0.0, -42.0), (9.0, -50.0)), 2.8);
    // Le nœud papillon.
    for s in [-1.0f32, 1.0] { f(&q.trait_de(3.2), &lisse(&[(2.0 * s, -26.0), (17.0 * s, -36.0), (21.0 * s, -26.0), (17.0 * s, -16.0)]), (0xFFB4D0, 0xE8609A)); }
    f(&q.trait_de(3.0), &ellipse(0.0, -26.0, 5.6, 6.4, 0.0, 14), (0xFFD0E0, 0xF07FAE));
}
fn crapaud(p: &Plume, vie: Option<f32>) {
    const PEAU: Duo = (0xDDF59A, 0x62A85C);
    let (g, ep) = (onde(vie, 2.6, 0.0), p.trait_de(3.8));
    // Sa pierre plate et sa mousse.
    f(p, &lisse(&[(-66.0, 0.0), (-76.0, -11.0), (-68.0, -27.0), (-20.0, -34.0), (38.0, -33.0), (68.0, -25.0), (76.0, -9.0), (64.0, 0.0), (0.0, 1.0)]), (0xD9CDEB, 0x8872B4));
    lot(p, |l| {
        l.facette(&poly(&[(-62.0, -24.0), (-20.0, -30.0), (20.0, -30.0), (4.0, -17.0), (-44.0, -13.0)]), |_| voile(0xFFFFFF, 0.36));
        l.facette(&poly(&[(24.0, -3.0), (34.0, -18.0), (66.0, -20.0), (74.0, -9.0), (62.0, -3.0)]), |_| voile(0x4A3484, 0.28));
        for (x, r) in [(-66.0, 7.0), (-57.0, 9.0), (-46.0, 7.0), (68.0, 5.0), (61.0, 7.0)] { l.plein(&ellipse(x, -20.0 + 0.08 * f32::abs(x), r, r * 0.6, 0.0, 10), hex(0xA6E6B4), hex(0x55A88E)); }
    });
    let q = &p.va(0.0, -29.0).plie(vec2(0.0, 0.0), 0.0, 1.0 - 0.012 * g, 1.0 + 0.016 * g);
    // La patte du fond, le corps, la tête et ses deux gros yeux d'une seule pièce.
    membre(&ep.va(0.0, -29.0), &courbe(&[(50.0, -30.0), (58.0, -14.0), (60.0, -4.0)]), |_| 16.0, hex(0x8CCB72), hex(0x6DB468));
    soude(q, |z| {
        z.forme(&lisse(&[(-62.0, -12.0), (-66.0, -36.0), (-50.0, -64.0), (-22.0, -82.0), (10.0, -88.0), (44.0, -84.0), (68.0, -66.0), (70.0, -48.0), (56.0, -28.0), (44.0, -6.0), (0.0, 1.0), (-40.0, 0.0)]), hex(PEAU.0), hex(PEAU.1));
        z.forme(&ellipse(28.0, -90.0, 20.0, 12.0, 0.0, 16), hex(PEAU.0), hex(0xC3E888));
        for (x, r) in [(6.0, 18.0), (50.0, 16.0)] { z.forme(&ellipse(x, -88.0, r, r, 0.0, 22), hex(PEAU.0), hex(0xC3E888)); }
    });
    // Le ventre, et la gorge qui gonfle.
    let e = 0.5 + 0.5 * g;
    q.plein(&lisse(&[(8.0, -42.0), (34.0, -36.0), (56.0, -40.0), (48.0, -14.0), (34.0, -4.0), (6.0, -4.0), (0.0, -20.0)]), hex(0xFFFBD8), hex(0xF1E3A4));
    if dedans(p) { q.trait_de(2.8).forme(&lisse(&[(8.0, -50.0), (36.0, -44.0), (64.0, -52.0), (66.0 + 5.0 * e, -38.0), (54.0 + 3.0 * e, -23.0 + 5.0 * e), (34.0, -17.0 + 7.0 * e), (15.0 - 2.0 * e, -24.0 + 5.0 * e), (5.0 - 3.0 * e, -38.0)]), hex(0xFFFDE4), hex(0xF6E2A0)); }
    lot(q, |l| {
        l.fil(&courbe(&[(18.0, -36.0), (24.0, -30.0), (32.0, -28.0)]), fuseau(3.4), voile(0xFFFFFF, 0.9));
        for (x, y, r) in [(-44.0, -52.0, 6.0), (-30.0, -66.0, 5.0), (-52.0, -36.0, 4.6), (-28.0, -46.0, 4.6), (-12.0, -72.0, 4.4), (-14.0, -52.0, 3.6), (-38.0, -28.0, 3.4)] { l.rond(x, y + 1.2, r * 1.14, r, voile(0x3C8456, 0.6)); l.plein(&ellipse(x, y, r, r * 0.86, 0.0, 12), hex(0xF2FFBE), hex(0xA6DB7C)); }
        l.fil(&courbe(&[(-58.0, -42.0), (-46.0, -62.0), (-26.0, -75.0)]), fuseau(4.4), voile(0xFFFFFF, 0.7));
    });
    // La cuisse repliée, les pieds palmés, le bras.
    let pied = |x: f32, y: f32, g: f32| for d in [9.0, 0.0, -9.0f32] { f(&p.va(0.0, -29.0).trait_de(3.2), &lisse(&[(x - 5.0, y - 5.0), (x + d * 0.6 + 10.0 * g, y - 5.0 + 0.1 * d.abs()), (x + d + 15.0 * g, y + 1.0), (x + d + 6.0 * g, y + 4.4), (x - 4.0, y + 4.0)]), PEAU); };
    pied(56.0, -2.0, 0.6);
    pied(-24.0, -1.0, 1.0);
    f(&p.va(0.0, -29.0), &lisse(&[(-20.0, 1.0), (-58.0, 2.0), (-68.0, -14.0), (-58.0, -36.0), (-34.0, -42.0), (-14.0, -28.0), (-12.0, -10.0)]), (0xCFF08E, 0x5EA45A));
    lot(p, |l| { l.fil(&courbe(&[(-61.0, -44.0), (-54.0, -60.0), (-38.0, -65.0)]), fuseau(4.4), voile(0xFFFFFF, 0.6)); for (x, y, r) in [(-34.0, -52.0, 4.6), (-46.0, -42.0, 3.4), (-26.0, -41.0, 3.4)] { l.rond(x, y + 1.0, r * 1.1, r, voile(0x3C8456, 0.55)); l.rond(x, y, r, r * 0.84, hex(0xE4FBAE)); } });
    membre(&ep.va(0.0, -29.0), &courbe(&[(6.0, -34.0), (2.0, -18.0), (12.0, -4.0)]), |k| 18.0 - 3.0 * k, hex(0xCFF08E), hex(0x7DBE6A));
    pied(14.0, 0.0, 0.7);
    // Un champignon lui sert de chapeau.
    let c = &q.va(-1.0, 9.0).plie(vec2(28.0, -100.0), 0.1 + 0.06 * onde(vie, 3.3, 1.0), 1.0, 1.0);
    f(c, &bords(&[&[(-4.0, -104.0), (2.0, -123.0), (18.0, -136.0), (36.0, -137.0), (54.0, -125.0), (62.0, -106.0)], &[(62.0, -106.0), (46.0, -101.0), (28.0, -99.5), (10.0, -101.0), (-4.0, -104.0)]]), (0xFF8F80, 0xCC3A5A));
    lot(c, |l| { for (x, y, a, b) in [(14.0, -119.0, 6.0, 5.0), (34.0, -127.0, 6.6, 5.0), (47.0, -112.0, 5.4, 5.0), (28.0, -109.0, 4.4, 3.4), (4.0, -108.0, 3.0, 3.0)] { l.plein(&ellipse(x, y, a, b, 0.2, 14), WHITE, hex(0xFFE4DC)); } l.fil(&courbe(&[(3.0, -116.0), (10.0, -127.0), (20.0, -132.0)]), fuseau(3.6), voile(0xFFFFFF, 0.8)); });
    if !dedans(p) { return; }
    for (x, r, d) in [(6.0f32, 12.6f32, 3.9f32), (50.0, 11.2, 3.9)] {
        q.trait_de(3.0).forme(&ellipse(x + 2.0, -89.0, r, r, 0.0, 20), hex(0xFFF8C0), hex(0xFFD062));
        oeil(q, x + 4.0, -88.0, r * 0.6, vie, d);
    }
    q.crayon(&courbe(&[(-8.0, -60.0), (2.0, -53.0), (22.0, -48.0), (44.0, -48.0), (62.0, -55.0), (69.0, -64.0)]), 3.4);
    lot(q, |l| { for x in [30.0, 40.0] { l.rond(x, -70.0, 2.2, 1.7, hex(0x3C7A50)); } for (x, y) in [(-4.0, -65.0), (62.0, -66.0)] { l.rond(x, y, 7.0, 4.6, voile(0xFF9A80, 0.8)); } });
    // Une luciole lui tourne autour.
    if let Some(t) = vie { let (x, y) = (30.0 + 46.0 * (t * 0.9).cos(), -152.0 + 11.0 * (t * 1.8).sin()); lueur(p, x, y, 15.0, 15.0, voile(0xFFF6A0, 0.9)); p.rond(x, y, 3.2, hex(0xFFFBD0)); }
}
fn grimoire(p: &Plume, vie: Option<f32>) {
    if vie.is_some() { lueur(p, 0.0, -74.0, 104.0, 74.0, voile(0xFFF3B0, 0.55 + 0.1 * onde(vie, 2.2, 0.0))); }
    // Les onglets, la couverture de cuir et ses coins d'or.
    for (x, y, c) in [(90.0, -88.0, (0x9FF2E2, 0x3FA6AC)), (94.0, -44.0, (0xC9A8FF, 0x8058CC))] { f(&p.trait_de(3.2), &arrondi(x - 12.0, y - 7.0, 17.0, 14.0, 4.0), c); }
    let bas = |s: f32| [(95.0 * s, -14.0), (52.0 * s, -8.0), (9.0 * s, 0.0)];
    let (g, d) = (bas(-1.0), bas(1.0));
    f(p, &bords(&[&[(-87.0, -106.0), (-44.0, -110.0), (0.0, -96.0), (44.0, -110.0), (87.0, -106.0)], &[(87.0, -106.0), d[0]], &d, &[d[2], g[2]], &[g[2], g[1], g[0]], &[g[0], (-87.0, -106.0)]]), (0xF07F86, 0x9A2C54));
    for s in [-1.0f32, 1.0] { if dedans(p) { p.trait_de(2.8).forme(&poly(&[(94.0 * s, -15.0), (93.0 * s, -33.0), (72.0 * s, -12.0)]), hex(OR.0), hex(OR.1)); } }
    // Les deux tranches épaisses, puis les pages du dessus, bombées.
    for (k, dy) in [(0, 9.0f32), (1, 0.0)] { for s in [-1.0f32, 1.0] {
        let page = bords(&[&[(0.0, -100.0 + dy), (14.0 * s, -113.0 + dy), (44.0 * s, -120.0 + dy), (80.0 * s, -112.0 + dy)], &[(80.0 * s, -112.0 + dy), (87.0 * s, -27.0 + dy)], &[(87.0 * s, -27.0 + dy), (48.0 * s, -33.0 + dy), (15.0 * s, -26.0 + dy), (0.0, -13.0 + dy)], &[(0.0, -13.0 + dy), (0.0, -100.0 + dy)]]);
        f(&p.trait_de(3.8), &page, if k == 0 { (0xF3D9AE, 0xD9A880) } else { (0xFFFDEE, 0xF8E3BC) });
        if k == 1 { lot(p, |l| {
            for j in 0..3 { let y = 2.4 * j as f32 + 0.6; l.fil(&courbe(&[(85.0 * s, -22.0 + y), (48.0 * s, -28.0 + y), (16.0 * s, -21.0 + y), (3.0 * s, -10.0 + y)]), |_| 1.3, voile(0x9A5C50, 0.6)); }
            l.facette(&poly(&[(1.0 * s, -99.0), (15.0 * s, -112.0), (22.0 * s, -114.0), (22.0 * s, -28.0), (14.0 * s, -26.0), (1.0 * s, -15.0)]), |v| voile(0xB5784E, 0.42 * (1.0 - v.x.abs() / 22.0)));
        }); }
    } }
    let (e, n) = (hex(0x7A4668), hex(0xC4577E));
    // À gauche, un œil dessiné qui regarde autour de lui et cligne.
    let gauche = |p: &Plume| {
        let o = vec2(-47.0, -72.0);
        lot(p, |l| {
            for k in 0..12 { let a = k as f32 * TAU / 12.0; let r = Vec2::from_angle(a) * vec2(1.0, 0.92); l.fil(&[o + r * 27.0, o + r * if k % 2 == 0 { 36.0 } else { 32.0 }], |k| 3.0 - 1.8 * k, hex(0xEBA23E)); }
            for (x, y, r) in [(-74.0, -103.0, 4.0), (-20.0, -40.0, 4.0), (-76.0, -40.0, 3.4)] { l.etoile(x, y, r, 0.4, 5, n); }
        });
        let ferme = 1.0 - geste(vie, 4.6, 0.5, 0.3);
        let am = |h: f32| lisse(&[(o.x - 23.0, o.y), (o.x - 11.0, o.y - 13.0 * h), (o.x + 4.0, o.y - 15.0 * h), (o.x + 23.0, o.y), (o.x + 9.0, o.y + 12.0 * h), (o.x - 9.0, o.y + 12.0 * h)]);
        if dedans(p) {
            let r = o.x + 6.0 * onde(vie, 5.3, 0.0);
            let k = ferme.max(0.12);
            p.plein(&am(k), WHITE, hex(0xE6F4F4));
            if k > 0.3 { p.plein(&ellipse(r, o.y - 0.6, 10.4, 11.4 * k, 0.0, 20), hex(0x7FE6D4), hex(0x2F97A8)); p.plein(&ellipse(r, o.y - 0.6, 4.4, 7.4 * k, 0.0, 14), p.encre, p.encre); p.rond(r - 3.4, o.y - 4.6 * k, 2.6, WHITE); }
            cercle(p, &am(k), 3.0);
        }
    };
    // À droite, les lunes d'un sortilège, un flacon et des gribouillis.
    let droite = |p: &Plume| lot(p, |l| {
        for (k, x) in [28.0f32, 42.0, 56.0, 70.0].into_iter().enumerate() { let y = -99.0 - 3.0 * (k as f32 * 1.2).sin(); l.rond(x, y, 5.0, 5.0, e); if k != 1 { l.rond(x + [2.6, 0.0, -1.8, -3.0][k], y - 0.6, 4.4, 4.6, hex(0xFFF6DC)); } }
        for (j, w) in [30.0f32, 24.0, 28.0].into_iter().enumerate() { let y = -83.0 + 9.0 * j as f32; l.fil(&(0..=20).map(|i| vec2(24.0 + w * i as f32 / 20.0, y + 2.0 * (i as f32 * 1.05 + j as f32).sin())).collect::<Vec<_>>(), |_| 2.2, voile(0x7A4668, 0.75)); }
        for (j, w) in [46.0f32, 34.0].into_iter().enumerate() { let y = -54.0 + 9.0 * j as f32; l.fil(&(0..=26).map(|i| vec2(24.0 + w * i as f32 / 26.0, y + 2.0 * (i as f32 * 1.1 + j as f32).sin())).collect::<Vec<_>>(), |_| 2.2, voile(0x7A4668, 0.75)); }
        l.plein(&ellipse(70.0, -71.0, 9.0, 8.6, 0.0, 16), hex(0xB6F08A), hex(0x5FBF7A));
        l.plein(&poly(&[(67.0, -88.0), (73.0, -88.0), (73.0, -78.0), (67.0, -78.0)]), hex(0xD9F6C0), hex(0xB6F08A));
        l.rond(67.0, -74.0, 2.2, 2.2, WHITE);
        l.etoile(68.0, -41.0, 5.0, 0.4, 5, hex(0xEBA23E));
    });
    gauche(p);
    droite(p);
    // Le fermoir d'or, ouvert, au bord de la couverture.
    f(&p.trait_de(3.2), &lisse(&[(79.0, -53.0), (90.0, -58.0), (98.0, -56.0), (98.0, -32.0), (90.0, -30.0), (80.0, -35.0)]), OR);
    lot(p, |l| { l.rond(90.0, -47.0, 3.2, 3.2, p.encre); l.plein(&poly(&[(88.6, -47.0), (91.4, -47.0), (92.2, -38.0), (87.8, -38.0)]), p.encre, p.encre); l.fil(&courbe(&[(83.0, -51.0), (88.0, -54.0), (94.0, -53.6)]), fuseau(2.6), voile(0xFFFFFF, 0.85)); });
    // Le signet de soie.
    membre(&p.trait_de(3.0), &courbe(&[(1.0, -96.0), (7.0, -60.0), (3.0, -26.0), (10.0, -1.0 + 1.6 * onde(vie, 2.4, 0.0))]), |_| 9.0, hex(0xFF9FC4), hex(0xE0508E));
    let Some(t) = vie else { return };
    // Une page se tourne toute seule ; des étincelles s'en échappent.
    let u = (t / 5.0).fract() * 2.2;
    if u < 1.0 {
        let a = PI * (0.5 - 0.5 * (u * PI).cos());
        let (x, h) = (82.0 * a.cos(), 34.0 * a.sin());
        let q = bords(&[&[(0.0, -100.0), (x * 0.4, -114.0 - h * 0.8), (x, -112.0 - h)], &[(x, -112.0 - h), (x * 1.06, -27.0 - h)], &[(x * 1.06, -27.0 - h), (x * 0.45, -31.0 - h * 0.7), (0.0, -14.0)], &[(0.0, -14.0), (0.0, -100.0)]]);
        if x.abs() > 3.0 {
            creux(&p.trait_de(3.4), &q, hex(0xFFFFFA), hex(0xF6DDB4));
            let r = &p.va(0.0, -0.62 * h).plie(Vec2::ZERO, 0.0, x.abs() / 82.0, 1.0);
            if x > 0.0 { droite(r) } else { gauche(r) }
        }
    }
    lot(p, |l| for k in 0..11u32 {
        let u = (t * 0.3 + k as f32 / 11.0).fract();
        l.etoile((des(k, 81) - 0.5) * 130.0 * (0.5 + 0.5 * u), -80.0 - 62.0 * u, 7.5 * (u * PI).sin() * (0.6 + 0.6 * des(k, 82)), 0.36, if k % 3 == 0 { 5 } else { 4 }, voile([0xFFD65A, 0xFFFFFF, 0xFFA6D0][k as usize % 3], 1.0 - u * u));
    });
}
fn corbeau(p: &Plume, vie: Option<f32>) {
    // La pile de livres : un dos, une tranche, un dos.
    let b = |x: f32, y: f32, l: f32, h: f32, c: Duo, d: u32| {
        f(p, &arrondi4(x, y, l, h, [7.0, 3.0, 3.0, 7.0]), c);
        lot(p, |l_| { for u in [0.12, 0.2, 0.8, 0.88] { l_.plein(&arrondi(x + l * u - 2.0, y + 2.4, 4.0, h - 4.8, 0.5), hex(d), mele(d, 0x7A3A58, 0.3)); } l_.fil(&poly(&[(x + 7.0, y + 6.0), (x + l - 8.0, y + 6.0)]), fuseau(2.6), voile(0xFFFFFF, 0.6)); l_.etoile(x + l * 0.5, y + h * 0.54, h * 0.32, 0.45, 5, hex(d)); });
    };
    b(-68.0, -25.0, 134.0, 25.0, (0x7FE0D0, 0x2F8E9C), 0xFFE08A);
    f(p, &arrondi4(-58.0, -46.0, 128.0, 21.0, [3.0, 7.0, 7.0, 3.0]), (0xFFAE72, 0xD9603E));
    f(&p.trait_de(2.8), &arrondi(-60.0, -41.0, 119.0, 11.0, 3.0), (0xFFF6DC, 0xEBC9A4));
    lot(p, |l| for y in [-37.4, -34.2] { l.fil(&poly(&[(-54.0, y), (54.0, y + 0.6)]), |_| 1.2, voile(0xB07A5C, 0.7)); });
    b(-64.0, -67.0, 118.0, 21.0, (0xFF9FC0, 0xC04A80), 0xFFF0C0);
    const NOIR: Duo = (0x8FA0F0, 0x343A84);
    // Les pattes, la queue, le corps.
    for x in [-14.0f32, 12.0] {
        membre(&p.trait_de(3.4), &poly(&[(x - 2.0, -84.0), (x, -70.0)]), |_| 8.4, hex(0xC9A7B8), hex(0xC9A7B8));
        for d in [-7.0, 0.0, 7.0] { f(&p.trait_de(2.6), &ellipse(x + 2.0 + d, -68.6, 4.4, 3.4, 0.0, 10), (0xE6C4C8, 0xB98CA6)); }
    }
    let bat = geste(vie, 6.0, 1.6, 2.0);
    let tete = |p: &Plume| p.plie(vec2(6.0, -136.0), 0.13 * onde(vie, 3.4, 0.0) + 0.02, 1.0, 1.0);
    for (k, (x, y)) in [(-74.0f32, -80.0f32), (-70.0, -69.0)].into_iter().enumerate() { f(&p.plie(vec2(-34.0, -96.0), 0.06 * onde(vie, 2.6, k as f32), 1.0, 1.0), &lisse(&[(-26.0, -108.0), (x + 12.0, y - 9.0), (x, y - 2.0), (x + 8.0, y + 5.0), (-24.0, -80.0 + 3.0 * k as f32)]), (0x6470CC, 0x2C3074)); }
    soude(p, |z| {
        z.forme(&lisse(&[(2.0, -146.0), (28.0, -134.0), (38.0, -110.0), (32.0, -86.0), (10.0, -75.0), (-18.0, -76.0), (-38.0, -88.0), (-42.0, -108.0), (-28.0, -132.0)]), hex(0x7484DE), hex(NOIR.1));
        let h = tete(z);
        for (x, y, d) in [(-2.0f32, -196.0f32, -7.0f32), (12.0, -203.0, 2.0), (25.0, -198.0, 10.0)] { h.forme(&lisse(&[(x + 13.0 - d, -178.0), (x + 4.0, y + 8.0), (x - 1.0, y), (x - 5.0, y + 7.0), (x - d, -176.0)]), hex(NOIR.0), hex(0x7C8CE6)); }
        h.forme(&lisse(&[(16.0, -192.0), (40.0, -184.0), (51.0, -162.0), (45.0, -140.0), (22.0, -128.0), (-6.0, -132.0), (-20.0, -152.0), (-14.0, -178.0)]), hex(NOIR.0), hex(0x6E7ED8));
    });
    lot(p, |l| for (x, y) in [(16.0, -114.0), (28.0, -106.0), (10.0, -102.0), (22.0, -95.0), (8.0, -90.0)] { l.fil(&coude((x - 5.0, y), (x, y + 7.0), (x + 5.0, y)), fuseau(2.4), voile(0xB9C6FF, 0.6)); });
    // L'aile repliée, ses plumes.
    let a = p.plie(vec2(-14.0, -124.0), 0.34 * bat, 1.0, 1.0);
    f(&a, &bords(&[&[(-24.0, -128.0), (-4.0, -124.0), (6.0, -106.0), (-4.0, -90.0)], &[(-4.0, -90.0), (-14.0, -90.0), (-20.0, -82.0)], &[(-20.0, -82.0), (-31.0, -84.0), (-38.0, -76.0)], &[(-38.0, -76.0), (-48.0, -80.0), (-62.0, -74.0)], &[(-62.0, -74.0), (-52.0, -92.0), (-42.0, -116.0), (-24.0, -128.0)]]), (0x9DB0FF, 0x434CA8));
    lot(&a, |l| { for (x, y) in [(-20.0, -82.0), (-38.0, -76.0)] { l.fil(&courbe(&[(x, y), (x + 5.0, y - 13.0), (x + 16.0, y - 22.0)]), |k| 2.8 - 1.8 * k, hex(0x2C3074)); } l.fil(&courbe(&[(-38.0, -108.0), (-30.0, -120.0), (-17.0, -121.0)]), fuseau(4.4), voile(0xFFFFFF, 0.6)); });
    // Le nœud, le bec, qui s'ouvre parfois.
    for s in [-1.0f32, 1.0] { f(&p.trait_de(3.0), &lisse(&[(20.0 + 2.0 * s, -127.0), (20.0 + 15.0 * s, -135.0), (20.0 + 18.0 * s, -126.0), (20.0 + 14.0 * s, -118.0)]), (0xFFC27A, 0xEE7A48)); }
    f(&p.trait_de(2.8), &ellipse(20.0, -127.0, 4.8, 5.4, 0.0, 12), (0xFFDDA0, 0xF39A55));
    let h = tete(p);
    let o = geste(vie, 4.4, 0.9, 1.2);
    f(&h.plie(vec2(42.0, -152.0), 0.42 * o, 1.0, 1.0).trait_de(3.8), &lisse(&[(38.0, -156.0), (56.0, -153.0), (68.0, -147.0), (54.0, -142.0), (40.0, -144.0)]), (0xA59CCB, 0x6A5F98));
    f(&h.plie(vec2(42.0, -156.0), -0.12 * o, 1.0, 1.0).trait_de(4.0), &bords(&[&[(38.0, -170.0), (56.0, -171.0), (70.0, -164.0), (77.0, -148.0)], &[(77.0, -148.0), (62.0, -152.0), (38.0, -151.0)], &[(38.0, -151.0), (35.0, -160.0), (38.0, -170.0)]]), (0xE2DCF4, 0x8E84B6));
    if !dedans(p) { return; }
    // Les lunettes rondes, les yeux derrière.
    h.crayon(&poly(&[(-2.0, -166.0), (-18.0, -170.0)]), 3.4);
    for (x, y, r) in [(33.0f32, -168.0f32, 11.6f32), (8.0, -165.0, 14.4)] {
        h.trait_de(6.4).forme(&ellipse(x, y, r, r, 0.0, 24), hex(0xFFFFFF), hex(0xE2EBFF));
        cercle(&h, &ellipse(x, y, r, r, 0.0, 24), 6.4);
        lot(&h, |l| l.grille(25, 2, |i, j| (vec2(x, y) + Vec2::from_angle(i as f32 * TAU / 24.0) * (r - 1.3 + 2.6 * j as f32), hex(0xFFD87A))));
        oeil(&h, x + 2.4, y + 1.0, r * 0.46, vie, 4.1);
    }
    lot(&h, |l| l.fil(&courbe(&[(-13.0, -176.0), (-2.0, -187.0), (13.0, -188.0)]), fuseau(4.4), voile(0xFFFFFF, 0.6)));
}
fn balai(p: &Plume, vie: Option<f32>) {
    let q = &p.va(0.0, -70.0 + 6.0 * onde(vie, 3.8, 0.0)).plie(Vec2::ZERO, -0.33 + 0.03 * onde(vie, 5.2, 1.0), 1.0, 1.0);
    // La traînée d'étoiles, derrière la paille.
    if let Some(t) = vie { lot(q, |l| for k in 0..14u32 {
        let u = (t * 0.34 + k as f32 / 14.0).fract();
        l.etoile(-116.0 - 66.0 * u, (des(k, 74) - 0.5) * (40.0 + 44.0 * u), 8.5 * (u * PI).sin() * (0.6 + 0.6 * des(k, 75)), 0.4, 5, voile([0xFFE58A, 0xFFFFFF, 0xB8F5E0][k as usize % 3], 1.0 - u * u));
    }); }
    // Le manche tordu, ses nœuds.
    let m = courbe(&[(-50.0, 3.0), (-14.0, -3.0), (24.0, 4.0), (62.0, -3.0), (100.0, 2.0), (132.0, -5.0)]);
    membre(q, &m, |k| 21.0 - 3.0 * k + 1.6 * (k * 19.0).sin(), hex(0xC98A66), hex(0xE9B68A));
    lot(q, |l| {
        l.fil(&m[4..29].iter().map(|v| *v + vec2(0.0, -3.4)).collect::<Vec<_>>(), fuseau(2.8), voile(0xFFF0D0, 0.8));
        l.fil(&m[8..30].iter().map(|v| *v + vec2(0.0, 3.0)).collect::<Vec<_>>(), fuseau(2.6), voile(0x6E3A40, 0.55));
        for x in [6.0, 92.0] { l.rond(x, 1.0, 4.4, 2.8, hex(0x8A5048)); l.rond(x, 1.0, 2.2, 1.2, hex(0xD9A07A)); }
    });
    // La paille, en éventail.
    let v = 1.6 * onde(vie, 1.3, 0.0);
    let paille = bords(&[&[(-42.0, -12.0), (-60.0, -21.0), (-84.0, -36.0), (-122.0, -42.0 + v)], &[(-122.0, -42.0 + v), (-114.0, -31.0)], &[(-114.0, -31.0), (-134.0, -27.0 + v)], &[(-134.0, -27.0 + v), (-120.0, -14.0)], &[(-120.0, -14.0), (-140.0, -6.0 + v)], &[(-140.0, -6.0 + v), (-122.0, 5.0)], &[(-122.0, 5.0), (-138.0, 15.0 + v)], &[(-138.0, 15.0 + v), (-116.0, 23.0)], &[(-116.0, 23.0), (-124.0, 38.0 + v)], &[(-124.0, 38.0 + v), (-84.0, 33.0), (-60.0, 20.0), (-42.0, 13.0)]]);
    creux(q, &paille, hex(0xFFE59A), hex(0xE59A4A));
    lot(q, |l| {
        for (a, b, c, w) in [(-10.0, -26.0, -34.0, 0u32), (-6.0, -16.0, -21.0, 1), (-2.0, -6.0, -8.0, 0), (3.0, 5.0, 5.0, 1), (6.0, 14.0, 17.0, 0), (10.0, 23.0, 29.0, 1)] { l.fil(&courbe(&[(-62.0, a), (-90.0, b), (-119.0, c + v)]), fuseau(3.2), if w == 0 { voile(0xB5663A, 0.7) } else { voile(0xFFF8D8, 0.8) }); }
        l.fil(&courbe(&[(-64.0, -15.0), (-84.0, -28.0), (-106.0, -35.0)]), fuseau(4.6), voile(0xFFFFFF, 0.7));
    });
    for (x, h) in [(-49.0f32, 16.0f32), (-61.0, 21.0)] { membre(&q.trait_de(3.4), &coude((x, -h), (x - 5.0, 0.0), (x, h)), |_| 9.6, hex(0x9FF2E2), hex(0x3FA6AC)); }
    // Un coussin sanglé pour les longs voyages.
    f(&q.trait_de(4.0), &bords(&[&[(6.0, -7.0), (11.0, -19.0), (3.0, -33.0)], &[(3.0, -33.0), (20.0, -31.0), (42.0, -34.0), (62.0, -31.0), (79.0, -33.0)], &[(79.0, -33.0), (72.0, -20.0), (77.0, -7.0)], &[(77.0, -7.0), (42.0, -3.0), (6.0, -7.0)]]), (0xFFAECB, 0xC64E86));
    lot(q, |l| { l.fil(&courbe(&[(14.0, -26.0), (28.0, -27.0), (42.0, -29.0)]), fuseau(4.0), voile(0xFFFFFF, 0.75)); l.fil(&courbe(&[(12.0, -9.0), (42.0, -6.0), (70.0, -9.0)]), fuseau(3.0), voile(0x7A2460, 0.4)); l.etoile(41.0, -18.0, 7.6, 0.46, 5, hex(0xFFE58A)); });
    for (x, y) in [(4.0, -34.0), (78.0, -34.0)] { f(&q.trait_de(2.8), &ellipse(x, y, 4.6, 4.6, 0.0, 12), OR); }
    // La lanterne pend droite, au bout du manche.
    let o = Vec2::from_angle(-0.33).rotate(vec2(112.0, 6.0));
    let c = &p.va(o.x, o.y - 70.0 + 6.0 * onde(vie, 3.8, 0.0)).plie(Vec2::ZERO, 0.16 * onde(vie, 2.3, 0.6), 1.22, 1.22);
    if vie.is_some() { lueur(c, 0.0, 36.0, 60.0, 60.0, voile(0xFFD98A, 0.6 + 0.1 * onde(vie, 1.1, 0.0))); }
    c.trait_de(2.6).tige(&poly(&[(0.0, -2.0), (0.0, 12.0)]), 1.8, hex(0xFFE08A));
    f(&c.trait_de(3.6), &lisse(&[(-13.0, 21.0), (-8.0, 13.0), (0.0, 10.0), (8.0, 13.0), (13.0, 21.0), (0.0, 23.0)]), OR);
    f(&c.trait_de(3.6), &poly(&[(-10.0, 22.0), (10.0, 22.0), (14.0, 47.0), (-14.0, 47.0)]), (0xFFF6CC, 0xFFC56E));
    f(&c.trait_de(3.6), &arrondi(-16.0, 46.0, 32.0, 8.0, 3.0), OR);
    let s = 1.2 * onde(vie, 0.9, 0.0);
    c.plein(&lisse(&[(s, 26.0), (5.0, 37.0), (0.0, 44.0), (-5.0, 37.0)]), hex(0xFF9A4E), hex(0xF2643E));
    c.plein(&ellipse(0.0, 40.0, 2.2, 3.4, 0.0, 10), hex(0xFFF7C8), hex(0xFFF7C8));
}
fn boule(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    if vie.is_some() { lueur(p, 0.0, -106.0, 92.0, 92.0, voile(0xBFF7F0, 0.6 + 0.12 * onde(vie, 2.8, 0.0))); }
    // Le pied d'or, ses trois griffes posées.
    let q = &p.trait_de(4.0);
    for s in [-1.0f32, 1.0] {
        membre(q, &courbe(&[(4.0 * s, -40.0), (17.0 * s, -31.0), (25.0 * s, -17.0), (38.0 * s, -10.0)]), |k| 21.0 - 6.0 * k, hex(0xFFE08A), hex(0xE39A4C));
        f(q, &lisse(&[(30.0 * s, -17.0), (42.0 * s, -18.0), (54.0 * s, -8.0), (54.0 * s, 0.5), (32.0 * s, 0.5), (28.0 * s, -8.0)]), OR);
        lot(p, |l| for x in [39.0, 46.5] { l.fil(&poly(&[(x * s, -8.0), ((x + 1.0) * s, -1.0)]), |_| 2.4, p.encre); });
    }
    f(q, &sym(&[(0.0, 1.0), (11.0, 0.5), (15.0, -7.0), (12.0, -18.0), (14.0, -34.0), (20.0, -46.0), (0.0, -50.0)]), OR);
    lot(p, |l| { for x in [-4.4, 4.4] { l.fil(&poly(&[(x, -8.0), (x * 1.1, -1.0)]), |_| 2.4, p.encre); } l.fil(&courbe(&[(-9.0, -36.0), (-7.0, -26.0), (-8.0, -14.0)]), fuseau(3.4), voile(0xFFFFFF, 0.7)); });
    // Le verre, et dedans une colline la nuit, une maison de guingois, des étoiles.
    let (o, r) = (vec2(0.0, -107.0), 54.0);
    f(p, &ellipse(o.x, o.y, r, r, 0.0, 52), (0x9FEBEA, 0xB184E4));
    lot(p, |l| {
        l.halo(-8.0, -122.0, 44.0, 42.0, voile(0xF4FFF2, 0.85));
        l.fil(&(0..=12).map(|i| vec2(18.0, -131.0) + Vec2::from_angle(0.5 + 0.3 * i as f32) * 8.0).collect::<Vec<_>>(), fuseau(7.0), hex(0xFFF7C6));
        // Deux collines, bornées par le verre.
        for (c, d, h, s) in [(0xA377D6, 0x8A5CC4, 22.0f32, 1.2f32), (0x7B4DB4, 0x57349A, 30.0, 3.6)] {
            l.grille(27, 2, |i, j| { let x = (PI * (i as f32 / 26.0 - 0.5)).sin(); let bas = (1.0 - x * x).max(0.0).sqrt() * (r - 2.0); let y = (h - 9.0 * (x * 2.0 + s).sin()).min(bas); (o + vec2(x * (r - 2.0), if j == 0 { y - 6.0 } else { bas }), hex(if j == 0 { c } else { d })) });
        }
        l.plein(&poly(&[(-21.0, -86.0), (-18.0, -103.0), (-2.0, -102.0), (-3.0, -84.0)]), hex(0x6A3FA2), hex(0x4C2C88));
        l.plein(&poly(&[(-24.0, -101.0), (-8.0, -119.0), (3.0, -100.0)]), hex(0xFF9AB8), hex(0xD9609A));
        l.plein(&poly(&[(-15.0, -98.0), (-9.0, -98.0), (-9.0, -90.0), (-15.0, -90.0)]), hex(0xFFF0A0), hex(0xFFC45A));
        for (x, h) in [(18.0, 17.0), (28.0, 12.0)] { l.plein(&poly(&[(x - 6.0, -82.0), (x, -84.0 - h), (x + 6.0, -82.0)]), hex(0x5FB8B4), hex(0x3E7E9C)); }
        // La brume s'enroule et tourne.
        for k in 0..3 {
            let a0 = k as f32 * TAU / 3.0 + t * 0.5;
            let v: Vec<Vec2> = (0..=16).map(|i| { let u = i as f32 / 16.0; let a = a0 + 2.5 * u; o + vec2(a.cos(), a.sin() * 0.8) * (44.0 - 26.0 * u) + vec2(0.0, 4.0) }).collect();
            l.fil(&v, fuseau(9.0), voile(0xFFFFFF, 0.42));
        }
        for (k, (x, y)) in [(-28.0f32, -126.0f32), (-6.0, -140.0), (34.0, -112.0)].into_iter().enumerate() { l.etoile(x, y, 3.8 + 1.2 * (t * 1.9 + k as f32 * 2.0).sin(), 0.34, 4, WHITE); }
        // Le bord du verre, ses reflets.
        l.grille(29, 2, |i, j| (o + Vec2::from_angle(-0.6 + i as f32 / 28.0 * 2.6) * (r - 2.0 - 9.0 * j as f32 * (i as f32 / 28.0 * PI).sin()), voile(0x5E2FA8, if j == 0 { 0.36 } else { 0.0 })));
        l.fil(&(0..=10).map(|i| o + Vec2::from_angle(3.4 + 0.1 * i as f32) * (r - 10.0)).collect::<Vec<_>>(), fuseau(7.0), voile(0xFFFFFF, 0.95));
        l.rond(o.x - 11.0, o.y - 45.0, 3.8, 2.6, WHITE);
        l.fil(&(0..=8).map(|i| o + Vec2::from_angle(0.5 + 0.09 * i as f32) * (r - 8.0)).collect::<Vec<_>>(), fuseau(3.6), voile(0xFFFFFF, 0.7));
    });
    let e = geste(vie, 4.8, 2.6, 0.0);
    brille(p, 6.0, -114.0, 24.0 * e);
    // Trois griffes tiennent la boule.
    for (x, d) in [(-33.0f32, -9.0f32), (33.0, 9.0), (0.0, 0.0)] { f(q, &lisse(&[(x * 0.8 - 8.0, -47.0), (x + d * 0.6 - 7.0, -60.0 - 0.1 * x.abs()), (x + d, -74.0 - 0.24 * x.abs()), (x + d * 0.6 + 7.0, -60.0 - 0.1 * x.abs()), (x * 0.8 + 8.0, -47.0)]), OR); }
    f(q, &sym(&[(0.0, -40.0), (24.0, -42.0), (34.0, -47.0), (24.0, -53.0), (0.0, -52.0)]), OR);
    lot(p, |l| { l.fil(&courbe(&[(-26.0, -47.6), (-14.0, -48.6), (-4.0, -49.0)]), fuseau(3.0), voile(0xFFFFFF, 0.8)); for x in [-16.0, 0.0, 16.0] { l.rond(x, -45.6, 2.6, 2.4, hex(0xE0508E)); } });
}
fn alambic(p: &Plume, vie: Option<f32>) {
    const VERRE: Duo = (0xF2FBFF, 0xBFD3F2);
    const CUIVRE: Duo = (0xFFCFA0, 0xBE6650);
    let (t, q) = (vie.unwrap_or(0.3), &p.trait_de(4.0));
    // La planche, le trépied, la lampe.
    f(p, &arrondi(-101.0, -15.0, 204.0, 15.0, 6.0), BOIS);
    lot(p, |l| { l.fil(&poly(&[(-96.0, -10.0), (94.0, -10.0)]), fuseau(2.6), voile(0xFFF0D0, 0.8)); for (a, b, y) in [(-80.0, -44.0, -5.6), (0.0, 40.0, -5.0), (60.0, 88.0, -6.0)] { l.fil(&poly(&[(a, y), (b, y - 0.6)]), fuseau(2.2), voile(0x6E3A40, 0.6)); } });
    for (a, b) in [(-85.0, -92.0), (-23.0, -16.0)] { membre(&q.trait_de(3.4), &poly(&[(a, -66.0), (b, -18.0)]), |_| 9.0, hex(CUIVRE.0), hex(CUIVRE.1)); }
    f(&q.trait_de(3.6), &lisse(&[(-70.0, -14.0), (-75.0, -24.0), (-66.0, -33.0), (-54.0, -35.0), (-42.0, -33.0), (-33.0, -24.0), (-38.0, -14.0)]), (0xBFA8FF, 0x6A48B8));
    f(&q.trait_de(3.0), &arrondi(-62.0, -39.0, 16.0, 8.0, 2.6), OR);
    p.ligne(&courbe(&[(-68.0, -25.0), (-63.0, -30.0), (-56.0, -31.0)]), 3.0, voile(0xFFFFFF, 0.8));
    if vie.is_some() { lueur(p, -54.0, -48.0, 40.0, 34.0, voile(0xFFC46A, 0.7)); }
    let (s, h) = (2.6 * (t * 5.0).sin() * vie.is_some() as i32 as f32, 24.0 + 2.6 * onde(vie, 0.7, 0.0));
    f(&q.trait_de(3.0), &lisse(&[(-54.0 + s, -40.0 - h), (-44.0, -49.0), (-46.0, -40.0), (-54.0, -37.0), (-62.0, -40.0), (-64.0, -49.0)]), (0xFFDF7E, 0xFF8B4A));
    p.plein(&lisse(&[(-54.0 + s * 0.5, -40.0 - h * 0.55), (-49.0, -44.0), (-54.0, -39.0), (-59.0, -44.0)]), hex(0xFFFDE0), hex(0xFFE9A0));
    // Le tuyau de verre, du ballon à la colonne ; la potion y file.
    let v = courbe(&[(-54.0, -188.0), (-46.0, -206.0), (-20.0, -213.0), (14.0, -211.0), (38.0, -200.0), (46.0, -180.0)]);
    membre(q, &v, |_| 17.0, hex(VERRE.0), hex(0xCFE2F6));
    lot(p, |l| {
        l.fil(&v, |_| 6.0, voile(0xFF8FC0, 0.85));
        l.fil(&v[v.len() / 6..v.len() * 5 / 6].iter().map(|v| *v + vec2(0.0, -4.4)).collect::<Vec<_>>(), fuseau(2.8), WHITE);
        if vie.is_some() { for k in 0..4 { let u = (t * 0.22 + k as f32 / 4.0).fract() * (v.len() - 1) as f32; let i = (u as usize).min(v.len() - 2); let c = v[i].lerp(v[i + 1], u - i as f32); l.rond(c.x, c.y, 3.2, 3.2, WHITE); } }
    });
    // Le ballon, sa potion rose qui bout.
    let (c, r) = (vec2(-54.0, -106.0), 40.0);
    let ballon: Vec<Vec2> = [vec2(-65.0, -172.0), vec2(-43.0, -172.0)].into_iter().chain((0..=30).map(|i| c + Vec2::from_angle(-1.29 + (TAU - 0.56) * i as f32 / 30.0) * r)).collect();
    f(p, &ballon, VERRE);
    let niveau = |x: f32| -11.0 + 1.8 * (x * 0.16 + t * 2.0).sin();
    lot(p, |l| {
        l.grille(15, 3, |i, j| { let x = -34.5 + 69.0 * i as f32 / 14.0; let b = (36.6f32 * 36.6 - x * x).max(0.0).sqrt(); let y = niveau(x).min(b); (c + vec2(x, y + (b - y) * j as f32 / 2.0), hex([0xFFB9DA, 0xF673AE, 0xC43C8C][j])) });
        l.fil(&(0..=10).map(|i| { let x = -33.0 + 6.6 * i as f32; c + vec2(x, niveau(x)) }).collect::<Vec<_>>(), fuseau(3.6), hex(0xFFE2F0));
        for k in 0..8u32 {
            let u = (t * 0.36 + k as f32 * 0.37).fract();
            let x = (des(k, 91) - 0.5) * 44.0;
            l.rond(c.x + x + 2.0 * (u * 9.0).sin(), c.y + 27.0 - 36.0 * u, 2.0 + 2.6 * u, 2.0 + 2.6 * u, voile(0xFFFFFF, 0.75 * (u * PI).sin()));
        }
        l.fil(&(0..=9).map(|i| c + Vec2::from_angle(3.3 + 0.13 * i as f32) * 31.0).collect::<Vec<_>>(), fuseau(6.4), voile(0xFFFFFF, 0.95));
        l.fil(&(0..=8).map(|i| c + Vec2::from_angle(0.2 + 0.12 * i as f32) * 32.5).collect::<Vec<_>>(), fuseau(3.6), voile(0xFFFFFF, 0.6));
        l.fil(&poly(&[(-60.0, -164.0), (-60.0, -150.0)]), |_| 3.4, WHITE);
    });
    for (y, l) in [(-151.0f32, 15.0f32), (-67.0, 34.0)] { membre(&q.trait_de(3.4), &coude((c.x - l, y - 1.0), (c.x, y + 3.0), (c.x + l, y - 1.0)), |_| 10.0, hex(CUIVRE.0), hex(0xE08E68)); }
    f(q, &lisse(&[(-73.0, -170.0), (-70.0, -184.0), (-54.0, -196.0), (-38.0, -184.0), (-35.0, -170.0), (-54.0, -166.0)]), CUIVRE);
    p.ligne(&courbe(&[(-64.0, -180.0), (-59.0, -186.0), (-53.0, -188.0)]), 3.4, voile(0xFFFFFF, 0.85));
    // Le récipient, sa liqueur dorée, la goutte qui tombe.
    f(q, &bords(&[&[(38.0, -58.0), (39.0, -46.0), (21.0, -22.0), (24.0, -14.0)], &[(24.0, -14.0), (68.0, -14.0)], &[(68.0, -14.0), (71.0, -22.0), (53.0, -46.0), (54.0, -58.0)], &[(54.0, -58.0), (38.0, -58.0)]]), VERRE);
    lot(p, |l| { l.plein(&poly(&[(32.0, -33.0), (60.0, -33.0), (67.0, -22.0), (65.0, -17.0), (27.0, -17.0), (25.0, -22.0)]), hex(0xFFE48A), hex(0xF59A3E)); l.rond(46.0, -33.0, 14.0, 2.2, hex(0xFFF6C4)); l.fil(&poly(&[(42.0, -45.0), (33.0, -31.0)]), fuseau(3.2), WHITE); });
    if vie.is_some() { let u = (t / 1.8).fract(); let y = -66.0 + if u < 0.5 { 6.0 * u } else { 3.0 + 28.0 * (u * 2.0 - 1.0).powi(2) }; let g = (u * 3.0).min(1.0); p.plein(&lisse(&[(46.0, y - 6.0 * g), (46.0 + 3.6 * g, y), (46.0, y + 4.0 * g), (46.0 - 3.6 * g, y)]), hex(0xFFE48A), hex(0xF59A3E)); }
    // La colonne et son serpentin.
    membre(&q.trait_de(3.4), &poly(&[(46.0, -88.0), (46.0, -72.0)]), |_| 11.0, hex(VERRE.1), hex(VERRE.0));
    f(p, &arrondi(16.0, -178.0, 60.0, 92.0, 12.0), (0xDDF7F4, 0x86C6DC));
    let tour = |a: f32| vec2(46.0 + 18.0 * a.cos(), -170.0 + 11.6 * a / TAU * 1.75 + 5.0 * a.sin());
    let devant = |k: usize| -> Vec<Vec2> { (0..=8).map(|i| tour(k as f32 * TAU + PI * i as f32 / 8.0)).collect() };
    lot(p, |l| {
        for k in 0..3 { let v: Vec<Vec2> = (0..=8).map(|i| tour(k as f32 * TAU + PI + PI * i as f32 / 8.0)).collect(); l.fil(&v, |_| 10.0, hex(0x4A5C96)); l.fil(&v, |_| 6.4, mele(0xB07AB8, 0xB09A8C, k as f32 / 2.0)); }
        for k in 0..4 { let v = devant(k); l.fil(&v, |_| 11.6, p.encre); for q in [v[0], v[8]] { l.rond(q.x, q.y, 5.8, 5.8, p.encre); } }
        for k in 0..4 { let v = devant(k); let c = mele(0xFF8FC0, 0xFFC65E, k as f32 / 3.0); l.fil(&v, |_| 7.0, c); for q in [v[0], v[8]] { l.rond(q.x, q.y, 3.5, 3.5, c); } l.fil(&v[2..7].iter().map(|v| *v + vec2(0.0, -1.6)).collect::<Vec<_>>(), fuseau(2.2), voile(0xFFFFFF, 0.9)); }
        l.fil(&poly(&[(23.0, -164.0), (23.0, -104.0)]), fuseau(5.0), voile(0xFFFFFF, 0.9));
        if vie.is_some() { for k in 0..5u32 { let u = (t * 0.3 + des(k, 93)).fract(); l.rond(26.0 + 40.0 * des(k, 94), -92.0 - 74.0 * u, 2.4, 2.4, voile(0xFFFFFF, 0.85 * (u * PI).sin())); } }
    });
    for y in [-184.0f32, -92.0] { f(q, &arrondi(11.0, y, 70.0, 12.0, 5.0), CUIVRE); lot(p, |l| { l.fil(&poly(&[(17.0, y + 3.6), (56.0, y + 3.6)]), fuseau(2.8), voile(0xFFFFFF, 0.85)); for x in [24.0, 46.0, 68.0] { l.rond(x, y + 7.4, 1.9, 1.9, hex(0x8E4650)); } }); }
    // Un petit flacon vert, au bout de la planche.
    f(&q.trait_de(3.4), &lisse(&[(84.0, -14.0), (78.0, -26.0), (84.0, -38.0), (86.0, -48.0), (95.0, -48.0), (97.0, -38.0), (103.0, -26.0), (97.0, -14.0)]), (0xD6FBC0, 0x4FBF82));
    f(&q.trait_de(3.0), &arrondi(84.0, -56.0, 13.0, 9.0, 3.0), BOIS);
    lot(p, |l| { l.fil(&courbe(&[(84.0, -24.0), (84.0, -31.0), (88.0, -37.0)]), fuseau(3.0), WHITE); l.etoile(92.0, -25.0, 5.6, 0.45, 5, hex(0xFFF6B8)); });
}
fn chaudron(p: &Plume, vie: Option<f32>) {
    const FER: Duo = (0x8D8FC4, 0x322C5C);
    let (t, q) = (vie.unwrap_or(0.35), &p.trait_de(4.0));
    if vie.is_some() { lueur(p, 0.0, -176.0, 128.0, 74.0, voile(0xD0FF8A, 0.55 + 0.1 * onde(vie, 2.0, 0.0))); }
    // Les anses, les pieds.
    for s in [-1.0f32, 1.0] { membre(q, &courbe(&[(84.0 * s, -152.0), (102.0 * s, -150.0), (107.0 * s, -131.0), (98.0 * s, -115.0), (86.0 * s, -121.0)]), |_| 14.0, hex(0xA9A6D6), hex(0x5C5690)); }
    f(p, &arrondi(-64.0, -50.0, 128.0, 34.0, 4.0), (0x8A2F4E, 0xFF9A4E));
    for x in [-58.0f32, 58.0] { membre(p, &courbe(&[(x, -60.0), (x * 1.16, -28.0), (x * 1.1, -6.0)]), |k| 27.0 - 10.0 * (k * PI).sin(), hex(0x5C5690), hex(0x413A74)); }
    // Le feu : les flammes, les braises, deux bûches croisées.
    let flamme = |x: f32, h: f32, l: f32, k: f32| {
        let s = 4.0 * (onde(vie, 0.9, k) + 0.5 * onde(vie, 0.53, k * 2.0));
        let h = h * (1.0 + 0.09 * onde(vie, 0.61, k));
        let c = if x < 0.0 { 4.0 } else { -4.0 };
        let g = |m: f32| lisse(&[(x + s - c * m, -12.0 - h * m), (x + (l * 0.42 + c * 0.6) * m + s * 0.4, -12.0 - h * 0.66 * m), (x + l * m, -12.0 - h * 0.3 * m), (x + l * 0.8 * m, -11.0), (x, -8.0), (x - l * 0.8 * m, -11.0), (x - l * m, -12.0 - h * 0.3 * m), (x - (l * 0.42 - c * 0.6) * m + s * 0.4, -12.0 - h * 0.66 * m)]);
        f(&q.trait_de(3.6), &g(1.0), (0xFFCB6A, 0xF2643E));
        p.plein(&g(0.56), hex(0xFFFBD0), hex(0xFFD56A));
    };
    for (x, h, l, k) in [(-46.0, 40.0, 13.0, 0.0), (46.0, 42.0, 13.0, 1.7), (-93.0, 54.0, 13.0, 4.2), (94.0, 48.0, 13.0, 5.3), (-18.0, 34.0, 13.0, 3.1), (18.0, 36.0, 13.0, 2.2)] { flamme(x, h, l, k); }
    for (a, s) in [(0.16f32, 1.0f32), (-0.16, -1.0)] {
        let b = &p.plie(vec2(0.0, -12.0), a, s, 1.0);
        f(&b.trait_de(4.0), &arrondi(-94.0, -23.0, 184.0, 20.0, 8.0), BOIS);
        lot(b, |l| {
            for (x, y, w) in [(-60.0, -16.0, 40.0), (0.0, -9.0, 34.0), (44.0, -17.0, 30.0)] { l.fil(&courbe(&[(x, y), (x + w * 0.5, y + 1.4), (x + w, y)]), fuseau(4.2), hex(0x6E3A44)); l.fil(&courbe(&[(x + 6.0, y), (x + w * 0.5, y + 1.2), (x + w - 6.0, y)]), fuseau(2.2), mele(0xFF7A3E, 0xFFD36A, 0.5 + 0.5 * onde(vie, 1.7, x))); }
            l.fil(&poly(&[(-76.0, -19.6), (70.0, -19.6)]), fuseau(2.6), voile(0xFFE9C0, 0.8));
        });
        f(&b.trait_de(3.2), &ellipse(-90.0, -13.0, 8.0, 10.0, 0.0, 18), (0xFFE4B4, 0xE0A878));
        if dedans(p) { cercle(b, &ellipse(-90.0, -13.0, 3.6, 5.0, 0.0, 12), 2.0); }
    }
    // Le troisième pied, devant.
    membre(p, &courbe(&[(0.0, -52.0), (0.0, -26.0), (0.0, -9.0)]), |k| 29.0 - 10.0 * (k * PI).sin(), hex(0x7A74B4), hex(0x4A437E));
    p.ligne(&courbe(&[(-5.0, -30.0), (-4.6, -20.0), (-6.6, -9.0)]), 3.0, voile(0xFFFFFF, 0.45));
    // La panse : ronde, froide en haut, réchauffée par les flammes.
    let sol = p;
    let (p, q) = (&p.va(0.0, -12.0), &q.va(0.0, -12.0));
    f(p, &sym(&[(0.0, -24.0), (38.0, -28.0), (74.0, -48.0), (95.0, -84.0), (96.0, -118.0), (84.0, -146.0), (76.0, -166.0), (0.0, -172.0)]), FER);
    lot(p, |l| {
        l.halo(0.0, -42.0, 74.0, 24.0, voile(0xFF9A5E, 0.75));
        l.grille(17, 2, |i, j| { let k = i as f32 / 16.0; let a = -0.75 + 2.3 * k; let d = vec2(a.cos() * 93.0, a.sin() * 72.0) * if j == 0 { 1.0 } else { 0.7 }; (vec2(0.0, -100.0) + d, voile(0x1E1746, if j == 0 { 0.55 * (k * PI).sin() } else { 0.0 })) });
        l.fil(&courbe(&[(-84.0, -96.0), (-83.0, -118.0), (-72.0, -140.0)]), fuseau(10.0), voile(0xFFFFFF, 0.5));
        l.rond(-81.0, -78.0, 3.4, 5.4, voile(0xFFFFFF, 0.45));
        for k in 0..9 { let u = -1.2 + 0.3 * k as f32; l.rond(80.0 * u.sin(), -146.0 + 14.0 * u.cos(), 3.4, 3.2, hex(0xC3C4EC)); l.rond(80.0 * u.sin() + 0.8, -145.0 + 14.0 * u.cos(), 2.2, 2.0, hex(0x6A66A4)); }
    });
    // Une lune et ses étoiles, en laiton.
    if dedans(p) { creux(&p.trait_de(3.0), &croissant(-4.0, -92.0, 24.0, vec2(11.0, -5.0), 19.0), hex(OR.0), hex(OR.1)); for (x, y, r) in [(16.0, -100.0, 10.0), (32.0, -82.0, 6.6)] { p.trait_de(2.6).forme(&etoile(x, y, r, 0.5, 5, 0.1 * onde(vie, 3.0, x)), hex(OR.0), hex(OR.1)); } }
    // Le bord, la potion.
    f(p, &ellipse(0.0, -168.0, 90.0, 21.0, 0.0, 40), (0xB9BAEA, 0x5A5492));
    lot(p, |l| l.fil(&(0..=14).map(|i| { let a = 1.75 + 0.1 * i as f32; vec2(83.0 * a.cos(), -167.0 + 17.4 * a.sin()) }).collect::<Vec<_>>(), fuseau(4.4), voile(0xFFFFFF, 0.8)));
    f(&q.trait_de(3.6), &ellipse(0.0, -171.0, 77.0, 14.4, 0.0, 34), (0x7FD66A, 0xD8FF8E));
    // La mousse qui déborde et coule.
    let d = |x: f32, k: f32| x + 2.6 * onde(vie, 3.1, k);
    let coule = bords(&[&[(-70.0, -166.0), (-58.0, -160.0), (-36.0, -157.4), (-8.0, -156.6), (8.0, -157.0), (14.0, -163.0)], &[(14.0, -163.0), (13.0, -152.0), (8.0, d(-140.0, 0.0)), (0.0, d(-137.0, 0.0)), (-7.0, d(-142.0, 0.0)), (-12.0, -147.0), (-18.0, -146.0), (-23.0, d(-126.0, 1.6)), (-31.0, d(-120.0, 1.6)), (-39.0, d(-127.0, 1.6)), (-43.0, -145.0), (-49.0, -148.0), (-54.0, d(-138.0, 3.0)), (-61.0, d(-138.0, 3.0)), (-65.0, -150.0), (-70.0, -166.0)]]);
    if dedans(p) { creux(&q.trait_de(3.6), &coule, hex(0xD6FF90), hex(0x62C264)); }
    p.plein(&ellipse(0.0, -171.0, 74.6, 12.2, 0.0, 30), hex(0x7FD66A), hex(0xD8FF8E));
    lot(p, |l| for (x, y, h) in [(-35.0, -146.0, 17.0), (-59.0, -152.0, 8.0), (-4.0, -152.0, 7.0)] { l.fil(&poly(&[(x, y), (x + 0.6, y + h)]), fuseau(3.6), voile(0xFFFFFF, 0.85)); });
    // La vapeur ondule en montant.
    if vie.is_some() { lot(sol, |l| for k in 0..4u32 {
        let u = (t * 0.13 + k as f32 / 4.0).fract();
        let v: Vec<Vec2> = (0..=12).map(|i| { let w = i as f32 / 12.0; vec2(-44.0 + 27.0 * k as f32 + (4.0 + 11.0 * w) * (w * 5.0 - t * 1.2 + k as f32 * 1.9).sin(), -192.0 - 26.0 * u - 62.0 * w) }).collect();
        for (e, c) in [(17.0, 0xD8FFB0), (7.0, 0xFFFFFF)] { l.fil(&v, fuseau(e), voile(c, 0.4 * (u * PI).sin())); }
    }); }
    // La cuillère de bois tourne toute seule.
    let a = vie.map_or(0.9, |t| t * 1.1);
    let (b, h) = (vec2(30.0 * a.cos(), -170.0 + 6.0 * a.sin()), vec2(44.0 + 20.0 * a.cos(), -232.0 + 5.0 * a.sin()));
    lot(p, |l| for k in 0..3 { let v: Vec<Vec2> = (0..=12).map(|i| { let u = i as f32 / 12.0; let w = a - 0.4 - 2.4 * u + 2.09 * k as f32; vec2(w.cos() * (66.0 - 30.0 * u), -171.0 + w.sin() * (11.4 - 5.0 * u)) }).collect(); l.fil(&v, fuseau(3.4), voile(0xF6FFD0, 0.85)); });
    membre(q, &[b, b.lerp(h, 0.34), b.lerp(h, 0.67), h], |k| 12.0 + 7.0 * k * k, hex(0xB87358), hex(0xEDBB8E));
    p.ligne(&[b.lerp(h, 0.3) - vec2(2.0, 0.0), h - vec2(3.4, -2.0)], 2.8, voile(0xFFF0D0, 0.85));
    p.rond(h.x, h.y - 1.0, 3.0, hex(0x8A4E46));
    lot(p, |l| l.rond(b.x, b.y + 1.0, 11.0, 2.8, voile(0xF6FFD0, 0.8)));
    // Les grosses bulles : elles gonflent, puis éclatent.
    for (k, (x, y, r)) in [(-46.0f32, -174.0f32, 15.0f32), (-14.0, -178.0, 20.0), (52.0, -172.0, 11.0), (-66.0, -170.0, 8.0), (-30.0, -196.0, 10.0)].into_iter().enumerate() {
        let u = vie.map_or(0.6, |t| (t / (2.4 + 0.5 * k as f32) + 0.23 * k as f32).fract());
        if u < 0.86 {
            let r = r * (u / 0.6).min(1.0).powf(0.6) * (1.0 + 0.04 * onde(vie, 0.7, k as f32));
            let c = vec2(x, y - 0.2 * r);
            f(&q.trait_de(3.4), &ellipse(c.x, c.y, r, r, 0.0, 22), (0xF4FFC8, 0x86DB74));
            lot(p, |l| { l.fil(&(0..=8).map(|i| c + Vec2::from_angle(3.3 + 0.15 * i as f32) * r * 0.66).collect::<Vec<_>>(), fuseau(0.2 * r), WHITE); l.rond(c.x + r * 0.36, c.y + r * 0.36, r * 0.14, r * 0.14, voile(0xFFFFFF, 0.9)); });
        } else { let e = (u - 0.86) / 0.14; lot(p, |l| for j in 0..7 { let a = Vec2::from_angle(j as f32 * TAU / 7.0); l.rond(x + a.x * r * (1.0 + e), y - r * 0.2 + a.y * r * (1.0 + e), 2.8 * (1.0 - e), 2.8 * (1.0 - e), hex(0xD8FF8E)); }); }
    }
}
