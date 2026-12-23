//! « La Jungle perdue » : une cité cachée sous les feuilles, dans une lumière verte et humide. La surprise : la porte du
//! temple s'ouvre sur une lumière d'or, qui déborde en rayons et en lucioles.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "La Jungle perdue",
    objets: [
        Objet { nom: "Le papillon", pluriel: false, l: 142.0, h: 120.0, x: 290.0, y: 186.0, g: 1.1, pose: Pose::Air, numero: (0.0, -54.0), dessin: papillon },
        Objet { nom: "Le caméléon", pluriel: false, l: 190.0, h: 128.0, x: 500.0, y: 172.0, g: 1.0, pose: Pose::Air, numero: (0.0, -60.0), dessin: cameleon },
        Objet { nom: "Le paresseux", pluriel: false, l: 132.0, h: 188.0, x: 98.0, y: 246.0, g: 1.0, pose: Pose::Air, numero: (0.0, -50.0), dessin: paresseux },
        Objet { nom: "La plante carnivore", pluriel: false, l: 116.0, h: 194.0, x: 480.0, y: 787.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -30.0), dessin: plante },
        Objet { nom: "Le paon", pluriel: false, l: 246.0, h: 214.0, x: 134.0, y: 478.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -56.0), dessin: paon },
        Objet { nom: "Le crocodile", pluriel: false, l: 290.0, h: 112.0, x: 290.0, y: 586.0, g: 1.0, pose: Pose::Air, numero: (-20.0, -26.0), dessin: crocodile },
        Objet { nom: "Le tigre", pluriel: false, l: 218.0, h: 158.0, x: 302.0, y: 786.0, g: 1.0, pose: Pose::Sol, numero: (30.0, -84.0), dessin: tigre },
        Objet { nom: "Le gorille", pluriel: false, l: 166.0, h: 192.0, x: 96.0, y: 784.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -66.0), dessin: gorille },
        Objet { nom: "Le totem", pluriel: false, l: 88.0, h: 250.0, x: 592.0, y: 744.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -44.0), dessin: totem },
        Objet { nom: "Le temple", pluriel: false, l: 270.0, h: 286.0, x: TEMPLE.0, y: TEMPLE.1, g: 1.0, pose: Pose::Sol, numero: (0.0, -122.0), dessin: temple },
    ],
    ordre: [9, 4, 1, 2, 0, 5, 8, 7, 6, 3],
    vide: [(0xF4F8E4, 0x3C7A62), (0xEFF9EE, 0x3A7F78)],
    encre: 0x1F3B34,
    ombre: (0x1E4F48, 0.3),
    decor,
    devant,
};

/// Le pied du temple dans la scène : la porte, dans `devant`, s'y accroche.
const TEMPLE: (f32, f32) = (500.0, 480.0);

// ----- Quelques outils de plus -----

/// Beaucoup de petits détails en un seul maillage, posés dans l'ordre : des feuilles, des rayures, des lianes.
struct Lot<'a> {
    p: &'a Plume,
    v: Vec<Vertex>,
    i: Vec<u16>,
}

/// Vrai quand on peint : la silhouette se passe de tout ce qui tient en entier au-dedans d'elle.
fn dedans(p: &Plume) -> bool {
    matches!(p.mode, Mode::Peint(_))
}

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

    /// Une petite forme bombée, sans trait, en dégradé de haut en bas.
    fn plein(&mut self, q: &[Vec2], haut: Color, bas: Color) {
        self.verse(q.len() * 3);
        let k = self.v.len() as u16;
        let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        for (i, &v) in q.iter().enumerate() { self.sommet(v, mix4(haut, bas, (v.y - lo) / (hi - lo).max(0.01))); if i > 1 { self.i.extend([k, k + i as u16 - 1, k + i as u16]); } }
    }

    fn rond(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        self.plein(&ellipse(x, y, rx, ry, 0.0, if rx > 5.0 { 14 } else { 8 }), c, c);
    }

    /// Un fil dont l'épaisseur va selon `l(k)`, de 0 à son départ à 1 au bout.
    fn fil(&mut self, q: &[Vec2], l: impl Fn(f32) -> f32, c: Color) {
        let n = q.len();
        self.grille(n, 2, |i, j| (q[i] + normale(q, i) * l(i as f32 / (n - 1) as f32) * (j as f32 - 0.5), c));
    }

    /// Une feuille en amande : son pied, son angle, sa longueur, sa demi-largeur ; `c` au pied, `d` à la pointe.
    fn feuille(&mut self, o: Vec2, a: f32, g: f32, e: f32, c: Color, d: Color) {
        self.verse(12);
        let (u, k) = (Vec2::from_angle(a) * g, self.v.len() as u16);
        let n = u.perp() * e / g;
        for (v, c) in [(o, c), (o + u * 0.34 + n, c), (o + u * 0.34 - n, c), (o + u * 0.72 + n * 0.66, d), (o + u * 0.72 - n * 0.66, d), (o + u, d)] { self.sommet(v, c); }
        self.i.extend([0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4].map(|i| k + i));
    }

    /// Une palme le long de `q` : des folioles par paires, qui pendent un peu.
    fn palme(&mut self, q: &[Vec2], g: f32, n: usize, c: Color, d: Color) {
        self.fil(q, |k| 0.05 * g * (1.0 - 0.7 * k) + 0.6, c);
        for i in 0..2 * n {
            let k = 0.08 + 0.9 * (i / 2) as f32 / (n - 1) as f32;
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (o, a) = (sur(q, k, 0.0), pente(q, k));
            let (l, b) = (g * (0.35 + 0.65 * (k * 2.7 + 0.35).sin().max(0.0)), a + s * (1.15 - 0.65 * k));
            let u = Vec2::from_angle(b + 0.28 * b.cos()) * l;
            let m = o + u * 0.42;
            self.plein(&[o, m + u.perp().normalize() * g * 0.1, o + u, m - u.perp().normalize() * g * 0.1], if s > 0.0 { d } else { c }, mix4(c, d, 0.5));
        }
    }

    /// Une grande feuille de bananier le long de `q` : le jour d'un côté, l'ombre de l'autre, ses nervures en bandes.
    fn banane(&mut self, q: &[Vec2], g: f32, c: Color, d: Color) {
        let n = q.len();
        self.grille(n, 3, |i, j| {
            let k = i as f32 / (n - 1) as f32;
            let l = g * (k * PI).sin().max(0.0).powf(0.55) * (1.0 - 0.25 * k) * if i % 3 == 2 { 0.84 } else { 1.0 };
            let c = match j { 0 => c, 1 => mix4(c, d, 0.7), _ => mix4(c, d, 1.0 - 0.3 * k) };
            (q[i] + normale(q, i) * l * (j as f32 - 1.0), if i % 2 == 0 { c } else { mix4(c, d, 0.35) })
        });
        self.fil(q, |k| g * 0.13 * (1.0 - k) + 0.5, mix4(c, WHITE, 0.25));
    }

    /// Une feuille de monstera : un cœur découpé en doigts, posé par son pied.
    fn monstera(&mut self, o: Vec2, a: f32, g: f32, c: Color, d: Color) {
        let v = |x: f32, y: f32| o + Vec2::from_angle(a).rotate(vec2(x, y) * g);
        for s in [-1.0f32, 1.0] {
            let c = mix4(c, d, if s < 0.0 { 0.0 } else { 0.42 });
            self.grille(21, 2, |i, j| {
                let k = i as f32 / 20.0;
                let w = 0.64 * (PI * (0.2 + 0.8 * k.powf(0.8))).sin().max(0.0).powf(0.8) * [0.36, 0.9, 1.0, 0.86][i % 4];
                (v(k + if j == 1 { w * (0.95 * k - 0.38) } else { 0.0 }, s * w * j as f32), if j == 1 { mix4(c, d, 0.5) } else { c })
            });
        }
        self.fil(&[v(-0.3, 0.0), v(0.3, 0.0), v(0.98, 0.0)], |k| g * 0.05 * (1.0 - k) + 0.4, mix4(c, WHITE, 0.3));
    }

    /// Une mousse qui coule de `a` vers `b`, en gouttes longues de `g` au plus.
    fn mousse(&mut self, a: Vec2, b: Vec2, g: f32, n: usize) {
        self.grille(5 * n + 1, 3, |i, j| {
            let k = i as f32 / (5 * n) as f32;
            let d = [0.3, 0.8, 1.0, 1.0, 0.76][i % 5] * (0.5 + 0.5 * des((i / 5) as u32, (a.x + 300.0) as u32)) * (k * PI).sin().max(0.0).powf(0.35);
            (a.lerp(b, k) + vec2(0.0, [-2.4 * (k * PI).sin(), g * d * 0.45, g * d][j]), hex([0xDCF3A2, 0xACDA88, 0x76B96F][j]))
        });
    }

    /// Une liane et ses `n` feuilles, longues de `g`, qui frémissent.
    fn liane(&mut self, q: &[Vec2], n: u32, g: f32, vie: Option<f32>) {
        self.fil(q, |_| 3.8, hex(0x3F7F64));
        self.fil(q, |_| 1.2, hex(0xA5D48E));
        for i in 0..n {
            let a = if i % 2 == 0 { 0.65 } else { 2.4 } + 0.13 * onde(vie, 2.6, i as f32);
            self.feuille(sur(q, 0.05 + 0.95 * i as f32 / n as f32, 0.0), a, g * (0.9 + 0.3 * des(i, 95)), g * 0.36, hex(0x4B9670), hex(0xB8E48A));
        }
    }

    /// Une orchidée fuchsia, de face.
    fn orchidee(&mut self, x: f32, y: f32, r: f32, a: f32) {
        let o = vec2(x, y);
        for k in 0..5 { let e = if k % 2 == 0 { 0.36 } else { 0.24 }; self.feuille(o, a - PI * 0.5 + k as f32 * TAU / 5.0, r, r * e, hex(0xE0529E), hex(0xFFA9D2)); }
        self.feuille(o - vec2(0.0, r * 0.1), a + PI * 0.5, r * 0.62, r * 0.26, hex(0xFFF3C4), hex(0xB92E7E));
        self.rond(x, y, r * 0.15, r * 0.15, hex(0xFFE38C));
    }
}

/// La normale au rang `i` d'une ligne.
fn normale(q: &[Vec2], i: usize) -> Vec2 {
    (q[(i + 1).min(q.len() - 1)] - q[i.saturating_sub(1)]).normalize_or_zero().perp()
}

/// Le point d'une ligne à la fraction `k` de ses points, décalé de `d` vers sa gauche ; et sa pente.
fn sur(q: &[Vec2], k: f32, d: f32) -> Vec2 {
    let v = k.clamp(0.0, 1.0) * (q.len() - 1) as f32;
    let i = (v as usize).min(q.len() - 2);
    q[i].lerp(q[i + 1], v - i as f32) + (q[i + 1] - q[i]).normalize_or_zero().perp() * d
}

fn pente(q: &[Vec2], k: f32) -> f32 {
    let i = ((k.clamp(0.0, 1.0) * (q.len() - 1) as f32) as usize).min(q.len() - 2);
    (q[i + 1] - q[i]).to_angle()
}

/// Un arc de `n` points, de `a` à `b`, dont le milieu s'écarte de `f` vers le bas.
fn arc(a: Vec2, b: Vec2, f: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| i as f32 / (n - 1) as f32).map(|k| a.lerp(b, k) + vec2(0.0, 4.0 * f * k * (1.0 - k))).collect()
}

/// Une spirale de `n` points, du rayon `r` vers son cœur, aplatie de `e` ; `a` : l'angle du départ, `t` : ses tours.
fn spirale(x: f32, y: f32, r: f32, e: f32, a: f32, t: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| i as f32 / (n - 1) as f32).map(|k| vec2(x, y) + Vec2::from_angle(a + t * TAU * k) * vec2(1.0, e) * r * (1.0 - 0.9 * k)).collect()
}

/// Une épaisseur nulle aux deux bouts : un pli, un reflet, une rayure.
fn fuseau(e: f32) -> impl Fn(f32) -> f32 {
    move |k| 0.4 + e * (k * PI).sin()
}

/// Un mélange de couleurs, transparence comprise.
fn mix4(a: Color, b: Color, k: f32) -> Color {
    Color { a: a.a + (b.a - a.a) * k, ..mix(a, b, k) }
}

/// Un détail de forme quelconque : comme `creux`, mais sans trait et absent de la silhouette.
fn pan(p: &Plume, v: &[(f32, f32)], haut: Color, bas: Color) {
    if dedans(p) { creux(&p.trait_de(0.0), &lisse(v), haut, bas); }
}

/// Une feuille au trait et sa nervure : son pied, son angle, sa longueur, sa demi-largeur (en part de la longueur).
fn limbe(p: &Plume, o: Vec2, a: f32, g: f32, e: f32, haut: Color, bas: Color) {
    let r = |(u, v): (f32, f32)| { let w = o + Vec2::from_angle(a).rotate(vec2(u, v * e)) * g; (w.x, w.y) };
    p.trait_de(3.6).forme(&lisse(&[(0.0, 0.0), (0.36, -1.0), (0.76, -0.9), (1.04, 0.0), (0.76, 0.9), (0.36, 1.0)].map(r)), haut, bas);
    p.ligne(&poly(&[(0.3, 0.0), (0.84, 0.0)].map(r)), 2.2, voile_de(mix(bas, p.encre, 0.25), 0.8));
}

/// Un œil rond et ses deux éclats, `s` vers où il regarde ; il cligne toutes les `per` secondes.
fn oeil(p: &Plume, x: f32, y: f32, r: f32, s: f32, vie: Option<f32>, per: f32) {
    if vie.is_some_and(|t| (t / per).fract() > 0.95) { return p.crayon(&courbe(&[(x - r, y), (x, y + r * 0.6), (x + r, y)]), 3.0); }
    p.plein(&ellipse(x, y, r, r * 1.16, 0.0, 16), p.encre, p.encre);
    p.plein(&ellipse(x + s * r * 0.32, y - r * 0.46, r * 0.38, r * 0.38, 0.0, 10), WHITE, WHITE);
    p.plein(&ellipse(x - s * r * 0.3, y + r * 0.42, r * 0.2, r * 0.2, 0.0, 6), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
}

fn joue(p: &Plume, x: f32, y: f32, r: f32, c: u32) {
    p.plein(&ellipse(x, y, r, r * 0.68, 0.0, 14), voile(c, 0.8), voile(c, 0.8));
}

// ----- Le décor -----

/// La trouée de lumière : tout le feuillage s'ouvre autour d'elle.
const TROUEE: Vec2 = vec2(306.0, 236.0);

fn fond(p: &Plume) {
    degrade(p, 0.0, L, &[(0.0, 0xD3EFD6), (120.0, 0xF4FBE2), (260.0, 0xE6F7E4), (420.0, 0xBFE6D6), (470.0, 0xB4DFCF)]);
    lueur(p, 312.0, 110.0, 260.0, 210.0, voile(0xFFFEEC, 0.95));
    lot(p, |l| {
        // Tout au loin, des arbres courbes et leurs plateaux de feuilles, à peine plus sombres que la brume.
        for (x, y, h, s) in [(214.0f32, 470.0f32, 330.0f32, 1.0f32), (408.0, 470.0, 300.0, -1.0), (168.0, 470.0, 280.0, -1.0), (446.0, 470.0, 352.0, 1.0), (372.0, 470.0, 230.0, 1.0)] {
            let q = [vec2(x, y), vec2(x + s * h * 0.04, y - h * 0.4), vec2(x + s * h * 0.1, y - h * 0.72), vec2(x + s * h * 0.04, y - h)];
            l.fil(&courbe(&q.map(|v| (v.x, v.y))), |k| h * 0.06 * (1.0 - 0.6 * k), hex(0xD0EBD8));
            for (dx, dy, w) in [(-0.12, 0.0, 0.2), (0.14, 0.05, 0.18), (0.0, -0.06, 0.24), (0.1, 0.34, 0.12)] {
                l.plein(&bosses(q[3].x + dx * h, q[3].y + dy * h, w * h, w * h * 0.42, 6, 0.14, x).into_iter().step_by(2).collect::<Vec<_>>(), hex(0xDCF2DB), hex(0xC4E5D2));
            }
        }
    });
}

/// Les rideaux de feuillage, du plus lointain au plus proche : l'ouverture, puis leurs verts, du bord vers le fond.
const RIDEAUX: [(f32, f32, u32, u32, u32); 4] =
    [(150.0, 186.0, 0xC2E6CC, 0xA6D8C0, 0xD6F1D2), (206.0, 226.0, 0x9BD3B2, 0x78BD9F, 0xBCE4BA), (262.0, 262.0, 0x66B092, 0x458E78, 0x92CD9E), (330.0, 268.0, 0x34806C, 0x1F5A4F, 0x58A886)];

/// Le bord du rideau `k` à l'angle `a`, vu de la trouée.
fn lisiere(k: usize, a: f32) -> Vec2 {
    let (rx, ry, ..) = RIDEAUX[k];
    let r = 1.0 + 0.08 * (a * 5.0 + k as f32 * 1.7).sin() + 0.05 * (a * 11.0 + k as f32 * 4.0).sin();
    // Le dernier plan épouse le cadre : il longe les bords au lieu de se refermer.
    let v = if k < 3 { Vec2::from_angle(a) } else { let u = Vec2::from_angle(a); u / (u.x.abs().powi(4) + u.y.abs().powi(4)).powf(0.25) };
    TROUEE + v * vec2(rx, ry) * r * if k == 3 && v.x > 0.0 { vec2(1.03, 1.0) } else { Vec2::ONE }
}

fn rideau(l: &mut Lot, k: usize, t: f32) {
    let (.., c, d, vif) = RIDEAUX[k];
    let an = |i: usize, n: usize| PI * 0.6 + PI * 1.8 * i as f32 / n as f32;
    l.grille(41, 3, |i, j| {
        let v = lisiere(k, an(i, 40));
        (v + (v - TROUEE) * [0.0, 0.3, 3.0][j], hex([c, d, d][j]))
    });
    let (n, g) = ([120, 130, 120, 104][k], [13.0, 17.0, 21.0, 26.0][k]);
    // Un fouillis de feuilles en plusieurs rangs : le jour sur celles du bord, l'ombre derrière.
    for i in 0..n {
        let (u, f) = (des(i as u32, 21 + k as u32), 2.0 - (i * 3 / n) as f32);
        let v = lisiere(k, an(i * 3 % n, n) + 0.05 * u);
        let (o, a) = (v + (v - TROUEE).normalize() * g * (f * 1.2 + 0.5 * u - 0.2), (TROUEE - v).to_angle() + 2.4 * (u - 0.5) + 0.05 * (t * 0.6 + i as f32).sin());
        let e = mele(d, vif, 0.25 + 0.75 * des(i as u32, 27) * (1.0 - 0.3 * f));
        l.feuille(o, a, g * (0.9 + 0.8 * des(i as u32, 24)), g * 0.32, mix(e, hex(d), 0.45), e);
    }
    // De longues palmes, des feuilles de bananier et de monstera passent la lisière.
    let m = [9, 11, 12, 13][k];
    for i in 0..m {
        let v = lisiere(k, PI * (0.72 + 1.56 * i as f32 / (m - 1) as f32));
        let s = if v.x < TROUEE.x { 1.0 } else { -1.0 };
        let (e, vent) = (des(i as u32, 15 + k as u32), 3.0 * (t * 0.5 + i as f32 * 1.9 + k as f32).sin());
        let w = g * (3.0 + 1.4 * des(i as u32, 11 + k as u32));
        let q = arc(v + vec2(-s * w * 0.6, w * 0.1), v + vec2(s * w * 0.5, w * (0.15 + 0.6 * e) + vent), -w * 0.28, 9);
        match (i + k) % 3 {
            0 => l.palme(&q, w * 0.38, 9, hex(c), hex(vif)),
            1 => l.banane(&q, w * 0.17, hex(vif), hex(d)),
            _ => l.monstera(v, if s > 0.0 { 0.5 } else { PI - 0.5 } + 0.02 * vent, w * 0.46, hex(vif), hex(d)),
        }
    }
}

/// La falaise et sa cascade : des nappes d'eau qui glissent, des marches de pierre moussue, l'écume et la brume.
fn cascade(p: &Plume, t: f32) {
    lot(p, |l| {
        l.plein(&lisse(&[(190.0, 470.0), (200.0, 330.0), (212.0, 252.0), (226.0, 206.0), (250.0, 186.0), (300.0, 184.0), (352.0, 190.0), (378.0, 214.0), (392.0, 280.0), (400.0, 370.0), (408.0, 470.0)]), hex(0xCFE5D6), hex(0x8FC0BA));
        // Des blocs taillés, chacun sa mousse : la falaise fut un mur.
        for (k, (x, y, w, h)) in [(246.0f32, 214.0f32, 34.0f32, 30.0f32), (214.0, 246.0, 40.0, 34.0), (246.0, 252.0, 26.0, 40.0), (204.0, 290.0, 44.0, 44.0), (240.0, 306.0, 30.0, 52.0), (214.0, 348.0, 50.0, 48.0),
            (196.0, 402.0, 42.0, 52.0), (236.0, 408.0, 34.0, 62.0), (358.0, 212.0, 30.0, 32.0), (366.0, 254.0, 34.0, 42.0), (366.0, 306.0, 40.0, 50.0), (372.0, 364.0, 44.0, 54.0), (376.0, 424.0, 50.0, 56.0)].into_iter().enumerate() {
            let e = 3.0 * des(k as u32, 31);
            let (g, d) = (x - w * 0.5, x + w * 0.5);
            l.plein(&poly(&[(g, y + h * 0.5), (g + 1.0, y - h * 0.38), (g + 6.0, y - h * 0.5 + e), (d - 5.0, y - h * 0.5), (d, y - h * 0.36), (d - 1.0, y + h * 0.5)]), hex(0xE3EFE0), hex(0x9CC8BF));
            l.plein(&poly(&[(g - 1.0, y - h * 0.2), (g, y - h * 0.44), (g + 6.0, y - h * 0.5 + e - 3.0), (d - 5.0, y - h * 0.5 - 3.0), (d + 1.0, y - h * 0.4), (d + 1.0, y - h * 0.24), (x + w * 0.2, y - h * 0.33), (x - w * 0.12, y - h * 0.18)]), hex(0xCBE9AE), hex(0x9BD0A2));
        }
        // La nappe d'eau, bleue dans ses plis, blanche sur ses bosses.
        let bord = |k: f32, u: f32| vec2(302.0 + (u - 0.5) * (76.0 + 24.0 * k * k + 5.0 * (k * 9.0).sin()) + 3.0 * (k * 5.0).sin(), 190.0 + 256.0 * k);
        l.grille(13, 10, |i, j| {
            let (k, c) = (i as f32 / 12.0, [0xDDF6F4u32, 0xFFFFFF, 0xA9E2E6, 0xF4FDFB, 0x8FD6DF, 0xE4F8F6, 0xB2E6E8, 0xFFFFFF, 0x9CDCE2, 0xE6F8F6][j]);
            (bord(k, j as f32 / 9.0) + vec2(0.0, if i == 0 { 3.0 * (j as f32 * 1.7).sin() } else { 0.0 }), mix(hex(c), WHITE, 0.55 * k * k))
        });
        for i in 0..34 {
            let (u, v) = (des(i, 41), (des(i, 42) + t * (0.16 + 0.08 * des(i, 43))).fract());
            let h = 0.08 + 0.1 * des(i, 44);
            let q: Vec<Vec2> = (0..5).map(|j| bord((v + h * j as f32 / 4.0).min(1.0), 0.04 + 0.92 * u)).collect();
            l.fil(&q, fuseau(1.6 + 3.0 * des(i, 45)), voile(if i % 4 == 0 { 0x7CCBD8 } else { 0xFFFFFF }, 0.85 * (v * 7.0).min(1.0)));
        }
        // Un arc-en-ciel dans les embruns.
        for (k, c) in [0xFF9FC0u32, 0xFFD79A, 0xFFF6A8, 0xA6EFC0, 0x9AD8F5].into_iter().enumerate() {
            let r = 104.0 - 5.0 * k as f32;
            let q: Vec<Vec2> = (0..15).map(|i| vec2(300.0, 448.0) + Vec2::from_angle(-PI * (0.04 + 0.92 * i as f32 / 14.0)) * r * vec2(1.0, 0.8)).collect();
            l.fil(&q, fuseau(5.6), voile(c, 0.42 + 0.06 * (t * 0.5).sin()));
        }
    });
    for (x, y, rx, ry, a) in [(262.0, 442.0, 70.0, 26.0, 0.9), (340.0, 444.0, 74.0, 26.0, 0.9), (302.0, 436.0, 96.0, 44.0, 0.8)] { lueur(p, x + 6.0 * (t * 0.3 + x).sin(), y, rx, ry, voile(0xFFFFFF, a)); }
}

/// Les deux rives du bassin à la hauteur `y`.
fn rives(y: f32) -> (f32, f32) {
    let k = ((y - 436.0) / 172.0).clamp(0.0, 1.0);
    (212.0 - 176.0 * (k * 1.25).min(1.0).powf(0.8) + 7.0 * (y * 0.09).sin(), 384.0 + 100.0 * (k * 1.4).min(1.0).powf(0.7) - 34.0 * (k - 0.8).max(0.0) * 5.0 + 6.0 * (y * 0.11).sin())
}

fn pierre(l: &mut Lot, x: f32, y: f32, r: f32) {
    let v = |q: &[(f32, f32)]| lisse(&q.iter().map(|&(a, b)| (x + a * r, y + b * r)).collect::<Vec<_>>()).into_iter().step_by(2).collect::<Vec<_>>();
    l.rond(x, y + r * 0.18, r * 1.25, r * 0.36, voile(0x2A6A62, 0.35));
    l.plein(&v(&[(-1.0, 0.16), (-0.9, -0.34), (-0.3, -0.66), (0.5, -0.56), (0.96, -0.16), (1.0, 0.2), (0.0, 0.36)]), hex(0xF3E3DC), hex(0xB59FA6));
    l.plein(&v(&[(-0.96, -0.2), (-0.7, -0.56), (-0.2, -0.72), (0.5, -0.6), (0.84, -0.3), (0.3, -0.3), (-0.2, -0.1), (-0.6, -0.24)]), hex(0xC9E69A), hex(0x86BC7E));
}

/// Une touffe de fougère : `n` crosses en éventail.
fn fougere(l: &mut Lot, x: f32, y: f32, g: f32, n: u32, t: f32, c: u32, d: u32) {
    for k in 0..n {
        let u = (k as f32 + 0.5) / n as f32 * 2.0 - 1.0;
        let b = vec2(x + g * u * 1.05 + 0.04 * g * (t * 0.7 + x + u).sin(), y - g * (0.86 - 0.55 * u * u) * (0.84 + 0.3 * des(k, x as u32 & 255)));
        l.palme(&arc(vec2(x + u * g * 0.1, y), b, -g * 0.2, 5), g * 0.34, 6, hex(c), hex(d));
    }
}

fn sol_et_bassin(p: &Plume, t: f32) {
    // La mousse, d'un vert tendre au loin, profonde devant.
    sol(p, &[(-10.0, 446.0), (60.0, 438.0), (130.0, 446.0), (210.0, 452.0), (300.0, 446.0), (380.0, 454.0), (460.0, 448.0), (560.0, 452.0), (660.0, 440.0)], 620.0, 0xC9E6AA, 0x8CC48C);
    degrade(p, 0.0, L, &[(620.0, 0x8CC48C), (700.0, 0x6BAE82), (H, 0x47876C)]);
    for (x, y, w, h, c, a) in [(560.0, 520.0, 150.0, 40.0, 0xF3F9C8, 0.7), (120.0, 486.0, 130.0, 24.0, 0xF3F9C8, 0.6), (470.0, 660.0, 150.0, 60.0, 0xE9F6BC, 0.6), (280.0, 760.0, 170.0, 40.0, 0xD8F0AE, 0.45), (40.0, 660.0, 150.0, 70.0, 0x2F7565, 0.45), (640.0, 640.0, 110.0, 130.0, 0x2F7565, 0.4), (330.0, 820.0, 420.0, 70.0, 0x2A6A5C, 0.5)] {
        lueur(p, x, y, w, h, voile(c, a));
    }
    lot(p, |l| {
        // L'eau : la cascade l'éclaire au loin, elle est profonde devant.
        l.grille(18, 8, |i, j| {
            let k = i as f32 / 17.0;
            let y = 438.0 + 172.0 * k;
            let ((a, b), u) = (rives(y), [-0.03, 0.0, 0.05, 0.28, 0.6, 0.94, 1.0, 1.03][j]);
            let eau = if k < 0.45 { mele(0xD9F8F0, 0x7DDAD4, k / 0.45) } else { mele(0x7DDAD4, 0x35A8AE, (k - 0.45) / 0.55) };
            let c = match j { 0 | 7 => voile(0x5E9A7C, 0.0), 1 | 6 => hex(0x6FA98C), 2 | 5 => mix(eau, WHITE, 0.45), _ => eau };
            (vec2(a + (b - a) * u, y), c)
        });
        for k in 0..46 {
            let u = des(k, 51);
            let y = 448.0 + 152.0 * u;
            let (a, b) = rives(y);
            let w = (5.0 + 20.0 * des(k, 53)) * (0.5 + 0.7 * u);
            let x = a + 20.0 + w + (b - a - 40.0 - 2.0 * w) * des(k, 52) + 6.0 * (t * 0.5 + k as f32 * 1.7).sin();
            let c = if k % 4 == 1 { 0x2C949E } else { 0xFFFFFF };
            l.fil(&[vec2(x - w, y), vec2(x - w * 0.3, y + 1.2), vec2(x + w * 0.3, y - 0.8), vec2(x + w, y)], fuseau(2.4), voile(c, 0.4 + 0.3 * (t * 0.8 + k as f32 * 2.4).sin()));
        }
        for k in 0..9 { let x = 246.0 + 14.0 * k as f32; l.rond(x, 440.0 + 2.0 * (t * 1.6 + x).sin(), 11.0 + 6.0 * des(k, 54), 6.0 + 4.0 * des(k, 55), voile(0xFFFFFF, 0.9)); }
        // Des ronds d'écume qui s'éloignent, des nénuphars géants au bord relevé.
        for k in 0..3 {
            let u = (t * 0.16 + k as f32 / 3.0).fract();
            let q: Vec<Vec2> = (0..=14).map(|i| vec2(302.0, 450.0) + Vec2::from_angle(PI * (0.02 + 0.96 * i as f32 / 14.0)) * vec2(54.0 + 50.0 * u, 6.0 + 26.0 * u)).collect();
            l.fil(&q, fuseau(3.0), voile(0xFFFFFF, 0.8 * (1.0 - u)));
        }
        for (x, y, r) in [(76.0f32, 566.0f32, 23.0f32), (112.0, 545.0, 17.0), (60.0, 546.0, 12.0), (446.0, 542.0, 20.0), (424.0, 520.0, 13.0), (232.0, 474.0, 9.0), (378.0, 484.0, 10.0)] {
            let y = y + 0.8 * (t * 0.9 + x).sin();
            l.rond(x + 2.0, y + r * 0.2, r * 1.04, r * 0.42, voile(0x1F7F88, 0.4));
            l.plein(&ellipse(x, y + 1.6, r, r * 0.4, 0.0, 18), hex(0xE58AAF), hex(0x8E8A78));
            l.plein(&ellipse(x, y, r * 0.93, r * 0.34, 0.0, 18), hex(0xD4ECA0), hex(0x7DBB7A));
            for i in 0..7 { l.feuille(vec2(x, y), i as f32 * 0.9 + 0.3, r * 0.3, 0.5, voile(0x5E9E70, 0.7), voile(0x5E9E70, 0.7)); }
        }
        for (x, y) in [(82.0, 560.0), (440.0, 537.0)] { for k in 0..7 { l.feuille(vec2(x, y), -PI * (0.08 + 0.14 * k as f32), 11.0 - 3.0 * (k % 2) as f32, 3.0, hex(0xF58FBF), hex(0xFFE4F0)); } }
        // Les pierres des rives.
        for (x, y, r) in [(208.0, 460.0, 9.0), (188.0, 476.0, 13.0), (164.0, 490.0, 9.0), (92.0, 514.0, 12.0), (66.0, 528.0, 8.0), (34.0, 556.0, 15.0), (22.0, 578.0, 9.0), (392.0, 462.0, 9.0), (412.0, 480.0, 12.0), (450.0, 496.0, 9.0), (474.0, 520.0, 13.0), (488.0, 546.0, 10.0), (482.0, 574.0, 15.0)] { pierre(l, x, y, r); }
    });
    lueur(p, 302.0, 444.0, 96.0, 20.0, voile(0xFFFFFF, 0.95));
}

/// Une vieille dalle gravée d'une spirale, à demi mangée par la mousse.
fn dalle(l: &mut Lot, x: f32, y: f32, r: f32, a: f32) {
    let q = |d: f32, e: f32| -> Vec<Vec2> { (0..9).map(|i| { let b = a + i as f32 * TAU / 9.0; vec2(x + r * e * b.cos() * (0.94 + 0.12 * des(i, x as u32)), y + d + r * e * 0.4 * b.sin()) }).collect() };
    l.rond(x, y + r * 0.16, r * 1.12, r * 0.44, voile(0x2A6A56, 0.35));
    l.plein(&q(r * 0.12, 1.0), hex(0xB79CA2), hex(0x9A8290));
    l.plein(&q(0.0, 1.0), hex(0xFAEBE2), hex(0xD9C2C0));
    l.fil(&spirale(x, y, r * 0.66, 0.4, a, 2.2, 26), |_| r * 0.075, hex(0xB79AA0));
    for k in 0..6 { let b = a + 2.0 + 0.36 * k as f32; l.rond(x + r * 0.98 * b.cos(), y + r * 0.4 * b.sin(), r * 0.2, r * 0.1, mele(0xB9DD8C, 0x86BE7A, des(k, 61))); }
}

fn ruines(p: &Plume, t: f32) {
    lot(p, |l| {
        // La terrasse du temple et ses marches moussues, puis le chemin de dalles.
        for (k, (y, g, d, h)) in [(478.0f32, 392.0f32, 662.0f32, 12.0f32), (491.0, 414.0, 640.0, 12.0), (504.0, 436.0, 604.0, 13.0)].into_iter().enumerate() {
            l.plein(&poly(&[(g, y - 7.0), (d, y - 7.0), (d + 6.0, y + 3.0), (g - 6.0, y + 3.0)]), hex(0xF6E6DE), hex(0xE6D0CC));
            l.plein(&poly(&[(g - 6.0, y + 3.0), (d + 6.0, y + 3.0), (d + 5.0, y + h), (g - 5.0, y + h)]), hex(0xC4ABB0), hex(0x9F8896));
            for i in 0..3 { let x = g + (d - g) * (0.02 + 0.32 * i as f32); l.mousse(vec2(x, y + 1.0), vec2(x + 34.0 + 30.0 * des(i, 63 + k as u32), y + 1.0), 10.0, 3); }
        }
        for (x, y, r, a) in [(520.0, 540.0, 24.0, 0.4), (508.0, 574.0, 28.0, 2.0), (446.0, 632.0, 27.0, 1.0), (524.0, 640.0, 32.0, 3.0), (592.0, 742.0, 58.0, 0.7), (400.0, 700.0, 20.0, 2.0), (212.0, 700.0, 26.0, 4.0)] { dalle(l, x, y, r, a); }
    });
    lueur(p, 306.0, 640.0, 200.0, 26.0, voile(0x245F54, 0.45));
    lot(p, |l| {
        // La grosse racine couchée, qui retient l'eau : son écorce, sa mousse, ses orchidées.
        let q = crate::plume::courbe(&[(-20.0, 588.0), (50.0, 604.0), (150.0, 616.0), (260.0, 622.0), (360.0, 615.0), (436.0, 600.0), (490.0, 606.0), (530.0, 628.0)]);
        let e = |k: f32| 21.0 - 9.0 * k + 2.4 * (k * 26.0).sin();
        l.grille(q.len(), 5, |i, j| {
            let k = i as f32 / (q.len() - 1) as f32;
            (q[i] + normale(&q, i) * e(k) * [-1.0, -0.55, 0.0, 0.6, 1.0][j], hex([0xE4F0B4u32, 0xA9CF86, 0xB99E92, 0x8A7480, 0x5E5668][j]))
        });
        for v in [&[(188.0, 622.0), (176.0, 640.0), (186.0, 656.0)][..], &[(352.0, 620.0), (372.0, 634.0), (366.0, 650.0)], &[(70.0, 612.0), (52.0, 626.0), (56.0, 640.0)]] { l.fil(&courbe(v), |k| 12.0 * (1.0 - 0.85 * k), hex(0x8A7480)); }
        for k in 0..22 {
            let (u, d) = (0.04 + 0.9 * des(k, 71), -0.1 + 0.8 * des(k, 72));
            let v: Vec<Vec2> = (0..4).map(|i| u + 0.02 * i as f32).map(|u| sur(&q, u, d * e(u))).collect();
            l.fil(&v, fuseau(2.0), voile(if k % 3 == 0 { 0xE6CDBE } else { 0x5E4E62 }, 0.7));
        }
        for k in 0..7 { let u = 0.02 + 0.13 * k as f32; l.mousse(sur(&q, u, -e(u) * 0.86), sur(&q, u + 0.12, -e(u + 0.12) * 0.86), 14.0, 3); }
        for (x, y, g, n) in [(212.0, 612.0, 26.0, 5), (424.0, 602.0, 24.0, 5), (6.0, 600.0, 30.0, 5), (640.0, 520.0, 36.0, 6), (538.0, 560.0, 20.0, 5), (536.0, 690.0, 26.0, 5), (200.0, 740.0, 30.0, 5), (420.0, 760.0, 26.0, 5)] { fougere(l, x, y, g, n, t, 0x4E9A78, 0xA8D98C); }
        for (x, y, r, a) in [(196.0, 604.0, 10.0, -0.3), (212.0, 598.0, 12.0, 0.2), (228.0, 606.0, 9.0, 0.5), (412.0, 594.0, 11.0, 0.2), (430.0, 588.0, 12.0, -0.2), (634.0, 508.0, 11.0, -0.3), (622.0, 516.0, 9.0, 0.3), (6.0, 506.0, 12.0, 0.3), (14.0, 522.0, 9.0, -0.2), (542.0, 552.0, 8.0, 0.2)] { l.orchidee(x, y, r, a + 0.06 * (t * 0.7 + x).sin()); }
        // Des pétales tombés sur la mousse, des brins.
        for k in 0..64 {
            let (x, y) = (L * des(k, 81), 626.0 + 170.0 * des(k, 82).powf(0.8));
            if k % 6 == 0 { l.feuille(vec2(x, y), 6.0 * des(k, 83), 6.0, 2.2, hex(0xF277B2), hex(0xFFC1DE)); } else {
                let g = 6.0 + 8.0 * (y - 620.0) / 180.0;
                for i in 0..3 { l.feuille(vec2(x + 2.0 * i as f32, y), -PI * 0.5 + 0.5 * (i as f32 - 1.0) + 0.08 * (t + x).sin(), g, 1.5, voile(0x4F9474, 0.9), voile(0xB9E08E, 0.9)); }
            }
        }
    });
}

/// La grande branche du haut (le paresseux s'y pend), le tronc de droite, leurs lianes en boucles.
fn branches(p: &Plume, t: f32) {
    lot(p, |l| {
        let mut bois = |v: &[(f32, f32)], a: f32, b: f32, n: u32| {
            let q = crate::plume::courbe(v);
            let e = |k: f32| (a + (b - a) * k) * (1.0 + 0.07 * (k * 23.0).sin());
            l.grille(q.len(), 5, |i, j| {
                let k = i as f32 / (q.len() - 1) as f32;
                (q[i] + normale(&q, i) * e(k) * [-1.0, -0.5, 0.0, 0.6, 1.0][j], hex([0xB9DB92u32, 0x86B585, 0x7F8A80, 0x566A6C, 0x35504F][j]))
            });
            for k in 0..n { let (u, d) = (k as f32 / n as f32, 0.9 / n as f32); l.mousse(sur(&q, u, -e(u) * 0.9), sur(&q, u + d, -e(u + d) * 0.9), b.abs() * 0.8, 3); }
        };
        bois(&[(668.0, 470.0), (640.0, 380.0), (646.0, 290.0), (628.0, 210.0), (640.0, 120.0), (630.0, -20.0)], -22.0, -30.0, 0);
        bois(&[(640.0, 190.0), (616.0, 164.0), (590.0, 154.0), (570.0, 155.0)], 13.0, 8.0, 1);
        bois(&[(-20.0, 92.0), (40.0, 72.0), (110.0, 68.0), (170.0, 58.0), (226.0, 34.0), (270.0, -14.0)], 17.0, 9.0, 5);
        bois(&[(176.0, 58.0), (204.0, 66.0), (230.0, 60.0), (250.0, 66.0)], 6.0, 2.0, 0);
        // Des lianes en boucles, leurs petites feuilles.
        for (k, (a, b, f)) in [(vec2(150.0, 62.0), vec2(214.0, 44.0), 62.0f32), (vec2(20.0, 82.0), vec2(-10.0, 210.0), 40.0), (vec2(240.0, 20.0), vec2(420.0, -10.0), 44.0), (vec2(396.0, -10.0), vec2(626.0, 26.0), 40.0), (vec2(618.0, 200.0), vec2(652.0, 330.0), 40.0), (vec2(622.0, 60.0), vec2(610.0, 170.0), 26.0)].into_iter().enumerate() {
            l.liane(&arc(a, b, f + 2.5 * (t * 0.5 + k as f32 * 1.4).sin(), 17), 11, 12.6, Some(t));
        }
        for (x, y, r, a) in [(26.0, 66.0, 11.0, -0.2), (12.0, 78.0, 9.0, 0.3), (196.0, 42.0, 11.0, 0.2), (210.0, 34.0, 9.0, -0.2), (632.0, 236.0, 12.0, -0.3), (640.0, 254.0, 10.0, 0.2), (624.0, 252.0, 8.0, 0.4)] { l.orchidee(x, y, r, a + 0.06 * (t * 0.7 + x).sin()); }
        for (x, y, g) in [(624.0, 300.0, 24.0), (150.0, 60.0, 16.0), (634.0, 172.0, 22.0)] { fougere(l, x, y, g, 5, t, 0x3F8A6E, 0xA0D58C); }
    });
}

/// Les rais de lumière qui tombent de la trouée, et des nappes de brume.
fn brume(p: &Plume, t: f32) {
    lot(p, |l| for k in 0..6u32 {
        let (x, d) = (250.0 + 38.0 * k as f32, -120.0 + 62.0 * k as f32 + 8.0 * (t * 0.2 + k as f32).sin());
        let (w, a) = (10.0 + 9.0 * des(k, 101), 0.3 + 0.08 * (t * 0.35 + k as f32 * 2.1).sin());
        l.grille(3, 3, |i, j| { let u = i as f32 * 0.5; (vec2(x + d * u + (j as f32 - 1.0) * w * (1.0 + 2.4 * u), -10.0 + 560.0 * u), voile(0xFFFFE6, if j == 1 { a * (1.0 - u) } else { 0.0 })) });
    });
    lot(p, |l| {
        for k in 0..26u32 {
            let (u, v) = (des(k, 104), (des(k, 105) - t * 0.012 * (1.0 + des(k, 106))).rem_euclid(1.0));
            l.rond(180.0 + 270.0 * u + 9.0 * (t * 0.4 + k as f32).sin(), 40.0 + 400.0 * v, 1.0 + 1.3 * des(k, 107), 1.0 + 1.3 * des(k, 107), voile(0xFFFFF2, 0.85 * (v * PI).sin()));
        }
        // Trois perroquets traversent la trouée, tout petits.
        for (k, (x, y, g)) in [(394.0f32, 226.0f32, 18.0f32), (420.0, 206.0, 15.0), (416.0, 246.0, 13.0)].into_iter().enumerate() {
            let (o, b) = (vec2(x + 7.0 * (t * 0.35 + k as f32).sin(), y + 5.0 * (t * 0.5 + k as f32 * 2.0).sin()), 0.5 * (t * 5.0 + k as f32 * 2.2).sin());
            let (c, d) = [(0xE8507F, 0xFF9A7A), (0x2E9FB8, 0x7BE0D4), (0xF08A4A, 0xFFD36E)][k];
            l.feuille(o, 0.42, g * 1.25, g * 0.13, hex(c), hex(0x3C7FC0));
            for (a, e) in [(-0.95 + b, 0.9), (-2.0 - b, 1.1)] { l.feuille(o - vec2(g * 0.22, 0.0), a, g * e, g * 0.24, hex(c), hex(0x3FA8C8)); }
            l.feuille(o + vec2(g * 0.2, g * 0.1), PI + 0.3, g * 0.85, g * 0.2, hex(c), hex(d));
        }
    });
    for (x, y, rx, ry, a) in [(120.0, 452.0, 200.0, 26.0, 0.5), (520.0, 470.0, 200.0, 24.0, 0.45), (330.0, 470.0, 160.0, 20.0, 0.4), (60.0, 330.0, 150.0, 40.0, 0.22), (600.0, 330.0, 150.0, 50.0, 0.22)] {
        lueur(p, x + 16.0 * (t * 0.12 + y + x).sin(), y, rx, ry, voile(0xF6FFF4, a));
    }
}

/// La surprise, derrière les objets : la porte ouverte lance ses rayons d'or dans toute la jungle.
fn rayons(p: &Plume, t: f32, a: f32) {
    let o = vec2(TEMPLE.0, TEMPLE.1 - 56.0);
    lueur(p, o.x, o.y, 320.0 * a, 300.0 * a, voile(0xFFDB7A, 0.7 * a));
    lot(p, |l| for k in 0..16u32 {
        let b = k as f32 * TAU / 16.0 + 0.05 * t + 0.12 * des(k, 111);
        let (e, g) = (0.06 + 0.06 * des(k, 112), (380.0 + 260.0 * des(k, 113)) * a);
        let c = (0.62 + 0.2 * (t * 0.8 + k as f32 * 2.3).sin()) * a;
        l.grille(3, 4, |i, j| { let u = [0.1, 0.5, 1.0][i]; (o + Vec2::from_angle(b + e * [-1.0, -0.5, 0.5, 1.0][j]) * g * u, voile(if k % 2 == 0 { 0xFFFCE2 } else { 0xFFE588 }, if j % 3 == 0 { 0.0 } else { c * (1.0 - u) })) });
    });
}

fn decor(p: &Plume, e: &Etat) {
    let (t, fete) = (e.heure(), e.surprise());
    fond(p);
    lot(p, |l| rideau(l, 0, t));
    cascade(p, t);
    lot(p, |l| (1..4).for_each(|k| rideau(l, k, t)));
    sol_et_bassin(p, t);
    ruines(p, t);
    branches(p, t);
    brume(p, t);
    if fete > 0.0 { rayons(p, t, fete); }
}

fn devant(p: &Plume, e: &Etat) {
    let (t, fete) = (e.heure(), e.surprise());
    if fete > 0.0 {
        // La porte s'ouvre, exactement sur celle du temple ; la lumière coule sur les marches.
        let q = p.va(TEMPLE.0, TEMPLE.1);
        porte(&q, fete, t);
        lueur(&q, 0.0, -50.0, 104.0, 104.0, voile(0xFFCF52, (0.5 + 0.08 * (t * 1.3).sin()) * fete));
        lot(&q, |l| for k in 0..9 {
            let b = PI * (0.1 + 0.1 * k as f32) + 0.05 * (t * 0.6 + k as f32 * 1.7).sin();
            l.grille(2, 3, |i, j| (vec2(4.0 * (4.0 - k as f32), -34.0) + Vec2::from_angle(b + 0.07 * (j as f32 - 1.0)) * [14.0, 104.0 + 20.0 * des(k, 120)][i], voile(0xFFF3B4, if i == 0 && j == 1 { 0.75 * fete } else { 0.0 })));
        });
        lot(p, |l| for k in 0..40u32 {
            // Les lucioles d'or sortent en volutes et se dispersent.
            let u = (t * (0.05 + 0.03 * des(k, 121)) + des(k, 122)).fract();
            let b = PI * (1.02 + 0.96 * des(k, 123)) + 0.5 * (u * 5.0 + k as f32).sin();
            let v = vec2(TEMPLE.0, TEMPLE.1 - 50.0) + Vec2::from_angle(b) * vec2(520.0, 460.0) * u * (0.4 + 0.6 * des(k, 124)) + vec2(0.0, 150.0 * u * u * des(k, 125));
            let (f, g) = (fete * (u * 9.0).min(1.0) * (1.0 - u * u), 2.0 + 1.8 * des(k, 126));
            for (e, c, a) in [(3.4, 0xFFC23A, 0.3), (2.0, 0xFFB52A, 0.6), (1.0, 0xFFFBD8, 1.0)] { l.rond(v.x, v.y, g * e, g * e, voile(c, a * f)); }
        });
    }
    lot(p, |l| {
        // Aux coins, de grandes feuilles à contre-jour, qui remuent lentement.
        let v = |k: f32| 0.04 * (t * 0.45 + k * 1.9).sin();
        let (c, d) = (hex(0x3B8A70), hex(0x15463F));
        for (k, (x, y, a, g)) in [(-18.0f32, 826.0f32, -0.8f32, 60.0f32), (664.0, 816.0, PI + 0.85, 70.0), (-14.0, -6.0, 0.6, 84.0), (660.0, -10.0, 2.5, 84.0)].into_iter().enumerate() { l.monstera(vec2(x, y), a + v(k as f32), g, c, d); }
        for (k, (a, b, f, g)) in [((40.0f32, 816.0f32), (112.0f32, 789.0f32), -14.0f32, 10.0f32), ((612.0, 816.0), (540.0, 790.0), -13.0, 10.0), ((-12.0, 772.0), (13.0, 700.0), -8.0, 9.0), ((660.0, 780.0), (640.0, 690.0), -8.0, 9.0), ((40.0, -14.0), (120.0, 26.0), -10.0, 10.0), ((610.0, -14.0), (528.0, 22.0), -10.0, 10.0)].into_iter().enumerate() {
            l.banane(&arc(vec2(a.0, a.1), vec2(b.0, b.1 + 70.0 * v(k as f32 + 5.0)), f, 9), g, c, d);
        }
    });
}

// ----- Les objets -----

fn papillon(p: &Plume, vie: Option<f32>) {
    // Il flotte, un peu de biais ; ses ailes se rapprochent et s'ouvrent.
    let bat = vie.map_or(0.0, |t| 0.5 - 0.5 * (t * TAU / 1.9).cos());
    let q = p.va(4.0 * onde(vie, 5.2, 0.0), -5.0 * onde(vie, 3.4, 0.0)).plie(vec2(0.0, -58.0), 0.1 + 0.05 * onde(vie, 4.3, 1.0), 1.0, 1.0);
    let basse = [(5.0, -54.0), (24.0, -61.0), (46.0, -54.0), (58.0, -39.0), (54.0, -23.0), (43.0, -17.0), (40.0, -4.0), (32.0, 1.0), (27.0, -8.0), (24.0, -18.0), (13.0, -28.0), (6.0, -42.0)];
    let haute = [(4.0, -62.0), (11.0, -84.0), (27.0, -105.0), (48.0, -117.0), (65.0, -116.0), (71.0, -102.0), (66.0, -84.0), (55.0, -68.0), (38.0, -56.0), (18.0, -51.0), (6.0, -54.0)];
    // La même aile, resserrée autour de (x, y) : ce qui reste fait son bord sombre.
    let dans = |v: &[(f32, f32)], x: f32, y: f32, k: f32| lisse(&v.iter().map(|&(a, b)| (x + (a - x) * k, y + (b - y) * k)).collect::<Vec<_>>());
    for s in [-1.0f32, 1.0] {
        let a = q.plie(vec2(0.0, -58.0), s * 0.1 * bat, s * (1.0 - 0.5 * bat), 1.0);
        a.forme(&lisse(&basse), hex(0x8E3C9C), hex(0x5A2A7C));
        a.plein(&dans(&basse[..5].iter().chain(&basse[9..]).copied().collect::<Vec<_>>(), 22.0, -42.0, 0.8), hex(0xFFA6D4), hex(0xE2489C));
        a.forme(&lisse(&haute), hex(0x3A4FA6), hex(0x2C3A86));
        a.plein(&dans(&haute, 26.0, -72.0, 0.8), hex(0x9DEBFA), hex(0x3E8BE4));
        lot(&a, |l| {
            // Les nervures, les ocelles, les perles du bord.
            for (x, y) in [(20.0, -98.0), (38.0, -108.0), (56.0, -104.0), (60.0, -86.0), (48.0, -68.0)] { l.fil(&[vec2(7.0, -60.0), vec2(x * 0.5 + 5.0, y * 0.5 - 33.0), vec2(x, y)], |k| 2.6 - 1.4 * k, voile(0x2C3A86, 0.75)); }
            for (x, y) in [(44.0, -48.0), (50.0, -32.0), (34.0, -18.0)] { l.fil(&[vec2(8.0, -52.0), vec2(x * 0.5 + 2.0, y * 0.5 - 28.0), vec2(x, y)], |k| 2.2 - 1.2 * k, voile(0x7A2A80, 0.7)); }
            for (x, y, r, c) in [(47.0, -94.0, 11.0, [0x2C3A86u32, 0xFF6FB5, 0xFFE9A0]), (26.0, -78.0, 6.4, [0x2C3A86, 0xFF8CC6, 0xFFE9A0]), (40.0, -37.0, 9.4, [0x6A2A7C, 0x63DDE6, 0xFFF6C8])] {
                for (k, e) in [1.0f32, 0.74, 0.36].into_iter().enumerate() { l.plein(&ellipse(x, y, r * e, r * e * 1.1, 0.0, 14), hex(c[k]), hex(c[k])); }
            }
            for (x, y) in [(35.0, -106.6), (48.0, -112.4), (61.0, -111.4), (66.6, -101.0), (63.4, -87.0), (55.0, -73.6), (53.4, -40.0), (50.4, -26.0), (34.0, -7.0)] { l.rond(x, y, 2.3, 2.3, hex(0xFFF7E0)); }
            l.fil(&courbe(&[(12.0, -78.0), (24.0, -96.0), (40.0, -106.0)]), fuseau(3.6), voile(0xFFFFFF, 0.75));
        });
    }
    // Le corps de velours, la tête et ses antennes en crosse.
    for s in [-1.0f32, 1.0] { membre(&q.trait_de(0.0), &courbe(&[(s * 3.0, -95.0), (s * 6.0, -108.0), (s * 12.0, -118.0), (s * 21.0, -120.0), (s * 24.0, -113.0), (s * 18.0, -111.0)]), |k| 4.2 - 0.8 * k, q.encre, q.encre); }
    membre(&q.trait_de(3.8), &courbe(&[(0.0, -78.0), (0.0, -58.0), (0.0, -28.0)]), |k| 13.0 + 4.0 * (k * PI).sin() - 5.0 * k, hex(0xA58BE0), hex(0x5E4AA0));
    lot(&q, |l| (0..4).for_each(|k| { let y = -56.0 + 7.4 * k as f32; l.fil(&[vec2(-6.0 + 0.5 * k as f32, y), vec2(0.0, y + 2.0), vec2(6.0 - 0.5 * k as f32, y)], |_| 2.4, hex(0xD9C8FF)); }));
    q.trait_de(3.8).forme(&ellipse(0.0, -87.0, 12.6, 11.6, 0.0, 24), hex(0xC9B4F4), hex(0x8E74CE));
    for x in [-8.0, 8.0] { joue(&q, x, -83.0, 2.8, 0xFF8CBC); }
    yeux(&q, 0.0, -88.0, 5.0, 2.8, vie, 3.9);
    sourire(&q, 0.0, -83.4, 2.8, 1.8);
}

fn cameleon(p: &Plume, vie: Option<f32>) {
    // Sa branche, un bout de mousse, deux feuilles.
    for (x, y, a, g) in [(-78.0f32, -16.0f32, 2.5f32, 22.0f32), (-70.0, -8.0, 1.9, 20.0), (84.0, -30.0, -0.8, 22.0)] { limbe(p, vec2(x, y), a + 0.08 * onde(vie, 3.0, x), g, 0.28, hex(0xC6EA8C), hex(0x5FA86A)); }
    membre(p, &courbe(&[(-92.0, -8.0), (-50.0, -15.0), (0.0, -11.0), (50.0, -15.0), (90.0, -24.0)]), |k| 19.0 - 3.0 * (k * 9.0).sin(), hex(0xC4A896), hex(0xA08890));
    lot(p, |l| {
        for (x, y) in [(-66.0, -10.0), (-30.0, -8.0), (10.0, -5.0), (58.0, -11.0)] { l.fil(&[vec2(x - 13.0, y + 1.0), vec2(x, y), vec2(x + 13.0, y - 1.0)], fuseau(2.0), hex(0x7E666E)); }
        l.plein(&lisse(&[(-60.0, -20.0), (-46.0, -23.0), (-8.0, -20.0), (24.0, -20.0), (30.0, -16.0), (10.0, -14.0), (-6.0, -16.0), (-22.0, -12.0), (-44.0, -15.0)]), hex(0xD0EC9A), hex(0x8CC47C));
    });
    // Sa peau change doucement : du citron vert au lagon.
    let k = vie.map_or(0.0, |t| 0.5 - 0.5 * (t * TAU / 11.0).cos());
    let peau = |a: u32, b: u32| mele(a, b, k);
    let (haut, bas, raie) = (peau(0xF1F584, 0xA6F0EC), peau(0x7ACB58, 0x5C9FE6), peau(0x2FA88E, 0xD85CB4));
    let q = p.plie(vec2(0.0, -20.0), 0.0, 1.0, 1.0 + 0.015 * onde(vie, 3.2, 0.0));
    // Les pattes du fond, la crête, la queue en spirale.
    let (q4, sombre) = (q.trait_de(4.0), mix(bas, hex(0x2F7F68), 0.4));
    for (x, d) in [(-4.0, 8.0), (18.0, -6.0)] { membre(&q4, &courbe(&[(x, -44.0), (x + d, -34.0), (x + 1.0, -22.0)]), |k| 14.0 - 4.0 * k, sombre, sombre); q4.trait_de(3.4).forme(&ellipse(x, -19.0, 9.0, 6.4, 0.0, 16), sombre, sombre); }
    let dos = crate::plume::courbe(&[(-24.0, -104.0), (-6.0, -101.0), (18.0, -98.0), (38.0, -88.0), (50.0, -74.0)]);
    let mut crete: Vec<Vec2> = (0..=14).map(|i| sur(&dos, i as f32 / 14.0, if i % 2 == 0 { -3.0 } else { -12.0 })).collect();
    crete.extend([sur(&dos, 1.0, 10.0), sur(&dos, 0.5, 12.0), sur(&dos, 0.0, 10.0)]);
    creux(&q4.trait_de(3.6), &crete, peau(0xFFC98C, 0xFFE08C), peau(0xF08A5C, 0xF29A6C));
    let mut queue = vec![vec2(34.0, -66.0)];
    queue.extend(spirale(68.0, -54.0, 24.0 + 1.6 * onde(vie, 2.7, 0.0), 1.0, -2.5, 1.5 + 0.05 * onde(vie, 2.7, 0.0), 30));
    membre(&q, &queue, |k| 24.0 - 15.0 * k.powf(0.7), bas, haut);
    // Le corps et la tête casquée, d'une pièce.
    let t = |p: &Plume| p.plie(vec2(-36.0, -70.0), 0.035 * onde(vie, 4.1, 0.6), 1.0, 1.0);
    soude(&q, |z| {
        z.forme(&lisse(&[(-40.0, -74.0), (-24.0, -96.0), (4.0, -101.0), (30.0, -92.0), (48.0, -76.0), (54.0, -60.0), (46.0, -44.0), (22.0, -35.0), (-6.0, -33.0), (-30.0, -40.0), (-44.0, -56.0)]), haut, bas);
        t(z).forme(&lisse(&[(-34.0, -52.0), (-22.0, -72.0), (-19.0, -98.0), (-20.0, -120.0), (-27.0, -126.0), (-42.0, -117.0), (-60.0, -106.0), (-78.0, -93.0), (-91.0, -77.0), (-91.0, -65.0), (-78.0, -57.0), (-56.0, -51.0)]), haut, bas);
    });
    lot(&q, |l| {
        for (v, e) in [([(-16.0, -97.0), (-12.0, -74.0), (-20.0, -46.0)], 8.0), ([(2.0, -99.0), (7.0, -74.0), (0.0, -42.0)], 9.0), ([(21.0, -95.0), (26.0, -72.0), (19.0, -43.0)], 8.4), ([(38.0, -85.0), (42.0, -68.0), (36.0, -48.0)], 7.0)] { l.fil(&courbe(&v), fuseau(e), voile_de(raie, 0.8)); }
        for (x, y, r) in [(-4.0, -66.0, 3.4), (15.0, -70.0, 3.8), (33.0, -66.0, 3.0), (12.0, -52.0, 2.6), (-7.0, -82.0, 2.6), (30.0, -54.0, 2.4), (13.0, -86.0, 2.8)] { l.rond(x, y, r, r, peau(0xFF86BC, 0xFFF0A6)); }
        l.fil(&courbe(&[(-20.0, -88.0), (4.0, -95.0), (26.0, -89.0)]), fuseau(4.4), voile(0xFFFFFF, 0.7));
        l.fil(&courbe(&[(-26.0, -42.0), (4.0, -36.0), (34.0, -41.0)]), fuseau(7.0), voile(0xFFFDE4, 0.55));
        for i in 0..5 { let v = sur(&queue, 0.2 + 0.13 * i as f32, 0.0); l.rond(v.x, v.y, 3.2 - 0.36 * i as f32, 3.2 - 0.36 * i as f32, raie); }
    });
    // Les pattes de devant : des pinces, bien serrées sur l'écorce.
    for (v, x) in [([(-22.0, -50.0), (-37.0, -38.0), (-29.0, -23.0)], -29.0), ([(34.0, -52.0), (49.0, -38.0), (38.0, -23.0)], 38.0)] {
        membre(&q4, &courbe(&v), |k| 17.0 - 6.0 * k, mix(haut, bas, 0.55), mix(haut, bas, 0.4));
        for (d, r) in [(6.0, -0.25), (-6.0, 0.25)] { p.trait_de(3.4).forme(&ellipse(x + d, -17.0, 7.0, 8.4, r, 16), haut, bas); }
    }
    // La tête : le bord du casque, la bouche, la langue, et l'œil en cône qui regarde partout.
    let h = t(&q);
    h.ligne(&courbe(&[(-24.0, -119.0), (-24.0, -96.0), (-28.0, -78.0)]), 4.0, raie);
    h.ligne(&courbe(&[(-31.0, -119.0), (-48.0, -109.0), (-64.0, -99.0)]), 3.0, voile(0xFFFFFF, 0.7));
    let langue = geste(vie, 7.3, 0.9, 2.0);
    if langue > 0.03 {
        let b = vec2(-88.0 - 40.0 * langue, -72.0 - 6.0 * langue);
        membre(&h.trait_de(3.2), &[vec2(-84.0, -68.0), b], |_| 7.0, hex(0xFF9CC0), hex(0xF9699F));
        h.trait_de(3.2).forme(&ellipse(b.x, b.y, 7.4, 7.0, 0.0, 16), hex(0xFFB0CC), hex(0xEE5490));
    }
    h.crayon(&courbe(&[(-90.0, -70.0), (-76.0, -66.0), (-56.0, -65.0), (-42.0, -72.0), (-38.0, -79.0)]), 3.2);
    h.plein(&ellipse(-86.0, -80.0, 1.6, 2.2, 0.6, 8), p.encre, p.encre);
    joue(&h, -44.0, -62.0, 5.4, 0xFF8FA8);
    let (a, r) = vie.map_or((2.9, 5.0), |t| (2.9 + 2.2 * (t * 0.9).sin() + 0.9 * (t * 2.1).sin(), 5.0));
    let o = vec2(-56.0, -88.0);
    if dedans(&h) { h.trait_de(3.8).forme(&ellipse(o.x, o.y, 17.0, 16.4, 0.0, 28), haut, raie); }
    for (d, e, c) in [(0.5, 12.4, mix(haut, bas, 0.55)), (0.5, 9.6, mix(haut, bas, 0.1)), (1.0, 7.4, hex(0xFFFCF0)), (1.3, 5.0, p.encre)] {
        let v = o + Vec2::from_angle(a) * r * d;
        h.plein(&ellipse(v.x, v.y, e, e, 0.0, 18), c, c);
        if d > 1.2 { h.rond(v.x + 1.2, v.y - 1.8, 1.7, WHITE); }
    }
}

/// La couleur `c`, à moitié transparente.
fn voile_de(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

fn paresseux(p: &Plume, vie: Option<f32>) {
    // Sa branche ; il se balance dessous, pendu par ses longs bras.
    membre(p, &courbe(&[(-62.0, -172.0), (-20.0, -178.0), (24.0, -177.0), (62.0, -181.0)]), |k| 18.0 - 2.0 * (k * 8.0).sin(), hex(0xC4A896), hex(0xA08890));
    lot(p, |l| {
        for (x, y) in [(-50.0, -171.0), (4.0, -174.0), (52.0, -176.0)] { l.fil(&[vec2(x - 10.0, y + 1.0), vec2(x, y), vec2(x + 10.0, y)], fuseau(2.0), hex(0x7E666E)); }
        l.plein(&ellipse(-8.0, -182.0, 24.0, 3.4, -0.04, 14), hex(0xD0EC9A), hex(0x9CCF80));
    });
    let q = p.plie(vec2(2.0, -178.0), 0.05 + 0.06 * onde(vie, 5.6, 0.0), 1.0, 1.0);
    let (clair, brun, fonce, creme) = (hex(0xE3C6A0), hex(0xA9846A), hex(0x8A6858), hex(0xFFF0D2));
    let griffes = |p: &Plume, x: f32, y: f32, a: f32| for k in 0..3 {
        let c = vec2(x, y) + Vec2::from_angle(a).rotate(vec2(8.4 * (k as f32 - 1.0), -3.0 * (1.0 - (k as f32 - 1.0).abs())));
        p.trait_de(3.0).forme(&ellipse(c.x, c.y, 3.9, 10.0, a, 14), hex(0xFFF6E2), hex(0xE2C9A8));
    };
    // Une jambe qui pend, l'autre qui se replie ; elles se balancent en retard sur le corps.
    let j = q.plie(vec2(0.0, -40.0), 0.07 * onde(vie, 5.6, -0.9), 1.0, 1.0);
    membre(&j, &courbe(&[(-20.0, -40.0), (-36.0, -26.0), (-30.0, -10.0)]), |k| 29.0 - 5.0 * k, brun, clair);
    griffes(&j, -30.0, -4.0, 0.15);
    membre(&j, &courbe(&[(20.0, -36.0), (42.0, -26.0), (53.0, -42.0)]), |k| 29.0 - 5.0 * k, brun, clair);
    griffes(&j, 58.0, -52.0, 0.4);
    // Le corps, en poire, le ventre clair, le poil.
    q.forme(&lisse(&[(-30.0, -112.0), (-41.0, -84.0), (-44.0, -54.0), (-36.0, -30.0), (-18.0, -17.0), (4.0, -15.0), (26.0, -20.0), (40.0, -36.0), (44.0, -58.0), (39.0, -86.0), (28.0, -112.0)]), clair, brun);
    q.plein(&lisse(&[(-20.0, -88.0), (-27.0, -60.0), (-20.0, -36.0), (2.0, -26.0), (22.0, -36.0), (28.0, -60.0), (20.0, -88.0)]), hex(0xFFEFD0), hex(0xDDBE98));
    lot(&q, |l| {
        for k in 0..20u32 {
            let (s, u) = (if k % 2 == 0 { 1.0 } else { -1.0 }, (k / 2) as f32 / 9.0);
            let (x, y) = (s * (37.5 - 10.0 * (2.0 * u - 1.1).powi(2)), -90.0 + 46.0 * u);
            l.fil(&[vec2(x, y), vec2(x - s * 4.0, y + 6.0), vec2(x - s * 5.0, y + 13.0)], |k| 3.0 * (1.0 - k) + 0.4, voile(if k % 3 == 0 { 0xFFF0D0 } else { 0x86624E }, 0.75));
        }
        for (x, y) in [(-8.0, -56.0), (8.0, -60.0), (0.0, -44.0), (-12.0, -42.0), (14.0, -46.0)] { l.fil(&[vec2(x - 3.0, y - 4.0), vec2(x, y + 2.0), vec2(x + 3.0, y - 4.0)], fuseau(1.8), hex(0xC49C7C)); }
    });
    // Les bras, un voile d'algues vertes aux épaules, les griffes par-dessus la branche.
    for (s, v) in [(-1.0f32, [(-24.0, -104.0), (-47.0, -128.0), (-40.0, -178.0)]), (1.0, [(24.0, -104.0), (48.0, -130.0), (40.0, -178.0)])] {
        let v = courbe(&v);
        membre(&q, &v, |k| 28.0 - 6.0 * k, brun, clair);
        lot(&q, |l| for i in 0..7 {
            let (u, d) = (0.16 + 0.12 * i as f32, if i % 2 == 0 { 7.0 } else { -7.0 });
            l.fil(&[sur(&v, u, d), sur(&v, u - 0.06, d * 0.8), sur(&v, u - 0.14, d * 1.1)], |k| 3.0 * (1.0 - k) + 0.4, voile(if i % 3 == 0 { 0xFFF0D0 } else { 0x86624E }, 0.7));
        });
        griffes(&q, s * 40.0, -183.0, s * 0.1);
    }
    // La tête penchée, son masque clair, et le plus tranquille des sourires.
    let h = q.plie(vec2(0.0, -100.0), -0.1 + 0.05 * onde(vie, 5.6, -0.7), 1.0, 1.0);
    h.forme(&lisse(&[(-38.0, -118.0), (-33.0, -140.0), (-14.0, -153.0), (8.0, -154.0), (29.0, -143.0), (38.0, -121.0), (33.0, -100.0), (14.0, -87.0), (-12.0, -87.0), (-32.0, -99.0)]), clair, brun);
    h.plein(&lisse(&[(-30.0, -117.0), (-25.0, -133.0), (-9.0, -139.0), (0.0, -135.0), (9.0, -139.0), (25.0, -133.0), (30.0, -117.0), (24.0, -101.0), (8.0, -92.0), (-8.0, -92.0), (-24.0, -101.0)]), creme, hex(0xF8DCB0));
    let ferme = geste(vie, 6.4, 2.6, 0.0).min(0.92);
    for s in [-1.0f32, 1.0] {
        h.plein(&ellipse(s * 16.0, -115.0, 12.4, 7.6, s * 0.5, 18), fonce, hex(0x6E5046));
        let r = 4.6 * (1.0 - ferme);
        if r > 1.2 {
            h.plein(&ellipse(s * 13.4, -117.0, 4.5, r * 1.1, 0.0, 14), hex(0x2E2430), hex(0x2E2430));
            h.plein(&ellipse(s * 13.4 + 1.4, -117.0 - r * 0.4, 1.7, r * 0.36, 0.0, 8), WHITE, WHITE);
        } else {
            h.ligne(&courbe(&[(s * 13.4 - 5.0, -117.0), (s * 13.4, -114.6), (s * 13.4 + 5.0, -117.0)]), 2.4, creme);
        }
        joue(&h, s * 21.0, -103.0, 5.4, 0xF99A92);
    }
    h.plein(&lisse(&[(-7.0, -113.0), (0.0, -115.0), (7.0, -113.0), (5.0, -107.0), (0.0, -104.6), (-5.0, -107.0)]), hex(0x6A4C48), p.encre);
    h.plein(&ellipse(-2.0, -112.0, 2.0, 1.1, 0.0, 8), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
    h.crayon(&courbe(&[(-15.0, -104.0), (-8.0, -98.6), (0.0, -97.0), (8.0, -98.6), (15.0, -104.0)]), 2.8);
    lot(&h, |l| {
        for (x, a) in [(-8.0, -5.0), (0.0, 0.0), (8.0, 5.0)] { l.fil(&courbe(&[(x * 0.5, -152.0), (x + a * 0.4, -146.0), (x + a, -139.0)]), |k| 5.0 * (1.0 - k) + 0.6, fonce); }
        l.fil(&courbe(&[(-30.0, -128.0), (-22.0, -142.0), (-8.0, -148.0)]), fuseau(4.0), voile(0xFFFFFF, 0.6));
        l.orchidee(28.0, -141.0, 13.0, 0.4);
    });
}

fn plante(p: &Plume, vie: Option<f32>) {
    let (vert, sapin) = (hex(0xE0F487), hex(0x52AC72));
    // Un bourgeon tout neuf, des feuilles, puis la tige en S.
    let b = 2.0 * onde(vie, 3.1, 0.0);
    membre(&p.trait_de(3.8), &courbe(&[(14.0, -48.0), (32.0, -56.0), (39.0 + b, -72.0)]), |_| 9.0, sapin, vert);
    let c = p.va(40.0 + b, -68.0).plie(Vec2::ZERO, 0.05 * b, 1.0, 1.0).trait_de(3.6);
    c.forme(&lisse(&[(0.0, 2.0), (-11.0, -6.0), (-10.0, -19.0), (0.0, -28.0), (10.0, -19.0), (11.0, -6.0)]), vert, sapin);
    c.plein(&lisse(&[(-3.0, 0.0), (-4.6, -12.0), (0.0, -25.0), (4.6, -12.0), (3.0, 0.0)]), hex(0xFF9CCB), hex(0xE0509A));
    for (a, g) in [(-2.7f32, 50.0f32), (-0.34, 48.0)] { limbe(p, vec2(0.0, -46.0), a + 0.04 * onde(vie, 3.6, a), g, 0.22, vert, sapin); }
    let s = 3.0 * onde(vie, 4.2, 0.0);
    let tige = courbe(&[(0.0, -44.0), (16.0, -60.0), (15.0, -78.0), (4.0 + s * 0.4, -92.0), (s, -112.0)]);
    membre(p, &tige, |k| 18.0 - 3.0 * k, sapin, vert);
    // La tête : une collerette de pétales, deux lobes grands ouverts, des dents toutes rondes ; elle mâche sans hâte.
    let (c, h) = (vec2(-4.0, -138.0), p.va(s, 0.0).plie(vec2(0.0, -104.0), 0.06 * onde(vie, 4.2, 0.7) - 0.05, 1.0, 1.0));
    let croque = vie.map_or(0.0, |t| { let u = (t / 5.4).fract() * 5.4; if u < 3.2 { (u * PI * 2.5).sin().abs() * (u * PI / 3.2).sin().powf(0.4) } else { 0.0 } });
    let petale = |a: f32, r: f32| c + Vec2::from_angle(a) * vec2(r, r * 0.96);
    h.forme(&(0..108).map(|i| { let a = i as f32 * TAU / 108.0; petale(a, 40.0 + 15.0 * (a * 4.5).sin().abs().powf(0.55)) }).collect::<Vec<_>>(), hex(0xFFB9DA), hex(0xE0559C));
    lot(&h, |l| for k in 0..9 {
        let a = k as f32 * TAU / 9.0;
        l.fil(&[petale(a, 30.0), petale(a, 41.0)], |_| 2.8, hex(0xB93A80));
        for d in [0.22, 0.35, 0.48] { l.fil(&[petale(a + d, 34.0), petale(a + d, 41.0), petale(a + d, 48.0)], fuseau(2.0), voile(0xFFFFFF, 0.6)); }
    });
    if dedans(&h) {
        let h = h.plie(c, 0.0, 0.84, 0.84);
        let (sup, inf) = (h.va(0.0, 5.0 * croque), h.va(0.0, 4.0 - 17.0 * croque));
        h.trait_de(4.0).forme(&ellipse(c.x, -131.0, 38.0, 28.0, 0.0, 30), hex(0xA82C74), hex(0xF277AE));
        h.plein(&ellipse(-3.0, -117.0, 19.0, 11.0, 0.0, 20), hex(0xFFBAD6), hex(0xF58AB4));
        let dent = |p: &Plume, x: f32, y: f32| p.trait_de(2.8).forme(&ellipse(x, y, 6.2, 8.0, 0.0, 14), hex(0xFFFEF6), hex(0xFFEAD2));
        for x in [-28.0, -12.0, 4.0, 20.0] { dent(&sup, x, -141.0); }
        for x in [-22.0, 14.0] { dent(&inf, x, -119.0); }
        creux(&inf, &lisse(&[(-46.0, -135.0), (-42.0, -115.0), (-27.0, -99.0), (-4.0, -94.0), (19.0, -99.0), (34.0, -115.0), (38.0, -135.0), (24.0, -122.0), (10.0, -116.0), (-4.0, -114.0), (-18.0, -116.0), (-32.0, -122.0)]), vert, sapin);
        sup.forme(&lisse(&[(-47.0, -139.0), (-43.0, -163.0), (-26.0, -180.0), (-4.0, -185.0), (18.0, -180.0), (35.0, -163.0), (39.0, -139.0), (30.0, -143.0), (12.0, -146.0), (-4.0, -147.0), (-20.0, -146.0), (-38.0, -143.0)]), vert, sapin);
        lot(&sup, |l| {
            for x in [-15.0f32, 0.0, 15.0] { l.fil(&[vec2(x - 4.0, -182.0 + 0.012 * x * x), vec2(x * 0.88 - 4.0, -175.0), vec2(x * 0.84 - 4.0, -168.0)], fuseau(5.0), voile(0x2C9C8C, 0.65)); }
            l.fil(&courbe(&[(-41.0, -156.0), (-34.0, -169.0), (-23.0, -176.0)]), fuseau(4.6), voile(0xFFFFFF, 0.8));
        });
        lot(&inf, |l| for x in [-20.0f32, 0.0, 20.0] { l.fil(&[vec2(x * 0.9 - 4.0, -97.0 - 0.008 * x * x), vec2(x * 0.94 - 4.0, -103.0), vec2(x - 4.0, -110.0)], fuseau(5.0), voile(0x2C9C8C, 0.6)); });
        for s in [-1.0f32, 1.0] { oeil(&sup, c.x + s * 14.0, -159.0, 5.4, -1.0, vie, 4.3); joue(&sup, c.x + s * 28.0, -151.0, 5.0, 0xFF8FA0); }
    }
    // Le vieux pot de pierre, sa spirale, la mousse qui déborde.
    p.forme(&lisse(&[(-30.0, -44.0), (-35.0, -28.0), (-28.0, -8.0), (-20.0, 0.0), (0.0, 1.0), (20.0, 0.0), (28.0, -8.0), (35.0, -28.0), (30.0, -44.0)]), hex(0xF6DCD2), hex(0xB58E9A));
    p.forme(&arrondi(-37.0, -53.0, 74.0, 14.0, 6.0), hex(0xFFEEE4), hex(0xD9B6B4));
    // La mouche, qui n'a rien compris.
    let a = vie.map_or(2.6, |t| t * 1.7);
    let m = vec2(49.0, -186.0) + vec2(8.0 * a.cos(), 7.0 * (a * 2.0).sin());
    lot(p, |l| {
        l.fil(&spirale(0.0, -19.0, 12.0, 0.9, 0.4, 1.9, 22), |_| 3.0, hex(0xA87E8E));
        l.fil(&courbe(&[(-29.0, -32.0), (-27.0, -20.0), (-22.0, -9.0)]), fuseau(3.6), voile(0xFFFFFF, 0.7));
        l.mousse(vec2(-36.0, -52.0), vec2(36.0, -52.0), 21.0, 5);
        for s in [-1.0f32, 1.0] { l.feuille(m, -PI * 0.5 + s * (0.8 + 0.5 * onde(vie, 0.23, 0.0)), 8.0, 2.8, voile(0xFFFFFF, 0.95), voile(0xBFE8F2, 0.95)); }
        l.rond(m.x, m.y, 3.6, 3.0, hex(0x3F4A5C));
    });
}

fn paon(p: &Plume, vie: Option<f32>) {
    // La roue : une seule grande forme festonnée, qui frémit par bouffées.
    let (c, fremit) = (vec2(2.0, -62.0), geste(vie, 4.6, 1.6, 0.0) * onde(vie, 0.21, 0.0));
    let f = p.plie(c, 0.025 * onde(vie, 5.4, 0.0), 1.0 + 0.012 * onde(vie, 2.8, 0.0), 1.0 + 0.012 * onde(vie, 2.8, 0.0));
    let (n, a0, a1) = (15usize, -PI - 0.32, 0.32);
    let rayon = |a: f32, r: f32| c + Vec2::from_angle(a) * vec2(r * 0.8, r);
    let mut roue: Vec<Vec2> = (0..=n * 6).map(|i| { let u = i as f32 / 6.0; rayon(a0 + (a1 - a0) * u / n as f32, 139.0 + 11.0 * (u * PI).sin().abs().sqrt()) }).collect();
    roue.extend([vec2(34.0, -26.0), vec2(-30.0, -26.0)]);
    f.forme(&roue, hex(0x6FD9A8), hex(0x1F8A84));
    lot(&f, |l| {
        // Trois rangs de plumes : la tige, ses barbes claires, l'ocelle au bout.
        for (k, (m, r, e, d)) in [(15, 125.0f32, 11.4f32, 0.0f32), (14, 95.0, 9.4, 0.5), (11, 67.0, 7.4, 0.0)].into_iter().enumerate() {
            for i in 0..m {
                let u = if k == 1 { (i as f32 + 1.0) / 15.0 } else { (i as f32 + 0.5) / m as f32 };
                let a = a0 + (a1 - a0) * u + 0.02 * fremit * if i % 2 == 0 { 1.0 } else { -1.0 };
                let r = r + 2.4 * onde(vie, 1.9, i as f32 * 0.9 + k as f32) + d;
                let (o, z) = (rayon(a, r), rayon(a, 24.0));
                let b = (o - z).to_angle();
                if k == 0 { for s in [-1.0f32, 1.0] { l.fil(&[rayon(a, 40.0), rayon(a + s * 0.03, 90.0), rayon(a + s * 0.075, 136.0)], |k| 0.6 + 2.0 * k, voile(0xD6F7A6, 0.5)); } }
                l.fil(&[rayon(a, 40.0), rayon(a, r)], |_| 2.0, hex(0xE9F3A2));
                for (g, c, d) in [(1.0f32, 0xFFE888u32, 0xE0B24A), (0.76, 0x7BEBDD, 0x2FB4C0), (0.46, 0x3A4FB4, 0x2A2F7C)] { l.plein(&ellipse(o.x, o.y, e * g * 1.2, e * g, b, 11), hex(c), hex(d)); }
                l.rond(o.x - 1.4, o.y - 1.6, e * 0.13, e * 0.13, WHITE);
            }
        }
    });
    // Les pattes, les ailes rousses, puis le corps bleu.
    let q = p.plie(vec2(0.0, -16.0), 0.0, 1.0, 1.0 + 0.014 * onde(vie, 3.0, 0.0));
    for s in [-1.0f32, 1.0] {
        p.trait_de(3.4).tige(&poly(&[(s * 11.0, -22.0), (s * 13.0, -3.0)]), 4.0, hex(0xF2B98A));
        for d in [-7.0, 0.0, 7.0] { p.trait_de(3.0).tige(&poly(&[(s * 13.0, -4.0), (s * 13.0 + d, 0.5)]), 3.0, hex(0xF2B98A)); }
        if !dedans(p) { continue; }
        let e = q.plie(vec2(s * 20.0, -70.0), -s * 0.05 * onde(vie, 3.0, 0.6), 1.0, 1.0);
        e.trait_de(4.0).forme(&lisse(&[(s * 18.0, -74.0), (s * 36.0, -66.0), (s * 47.0, -46.0), (s * 46.0, -32.0), (s * 37.0, -26.0), (s * 22.0, -32.0)]), hex(0xFFE0B4), hex(0xC98A62));
        lot(&e, |l| for (y, w) in [(-59.0, 9.0), (-50.0, 11.0), (-41.0, 11.0), (-33.0, 8.0)] { l.fil(&courbe(&[(s * 31.0, y - 1.0), (s * 37.0, y + 2.0), (s * (33.0 + w), y - 2.0)]), fuseau(3.4), hex(0x8E5A58)); });
    }
    // Il tourne la tête : `k` va de -1 à 1.
    let k = vie.map_or(-1.0, |t| (2.8 * (t * 0.7 + 3.6).sin()).tanh());
    let (haut, bas) = (hex(0x7FC4FF), hex(0x2F55C4));
    let tx = 5.0 * k;
    let cou = courbe(&[(2.0, -70.0), (3.0 - tx * 0.5, -96.0), (tx * 0.6, -116.0), (tx, -136.0)]);
    for i in 0..if dedans(p) { 5 } else { 0 } {
        let a = -PI * 0.5 + 0.34 * (i as f32 - 2.0) - 0.12 * k + 0.05 * onde(vie, 1.7, i as f32);
        let (o, z) = (vec2(tx, -146.0), vec2(tx, -146.0) + Vec2::from_angle(a) * 29.0);
        q.trait_de(2.6).tige(&[o, z], 1.6, bas);
        q.trait_de(2.8).forme(&ellipse(z.x, z.y, 4.6, 4.2, a, 12), hex(0x8FF0E2), hex(0x2FA6C0));
    }
    soude(&q, |z| {
        if !dedans(p) { return z.forme(&ellipse(0.0, -40.0, 34.0, 26.0, 0.0, 24), haut, bas); }
        membre(z, &cou, |k| 42.0 - 21.0 * k.powf(0.7), hex(0x5C9AF0), haut);
        z.forme(&lisse(&[(-14.0, -14.0), (-28.0, -26.0), (-33.0, -48.0), (-26.0, -72.0), (-10.0, -88.0), (12.0, -88.0), (28.0, -72.0), (35.0, -48.0), (30.0, -26.0), (16.0, -14.0)]), hex(0x69A9F6), bas);
        z.forme(&ellipse(tx, -139.0, 16.0, 14.4, 0.0, 26), haut, hex(0x5C9AF0));
    });
    lot(&q, |l| {
        for (j, (y, m, e)) in [(-68.0f32, 3, 11.0f32), (-57.0, 4, 11.0), (-46.0, 5, 10.6), (-35.0, 4, 10.6), (-25.0, 3, 10.0)].into_iter().enumerate() {
            for i in 0..m { let x = 1.0 + e * (i as f32 - (m - 1) as f32 * 0.5); l.fil(&[vec2(x - 4.4, y - 3.0), vec2(x, y + 1.6), vec2(x + 4.4, y - 3.0)], fuseau(2.0), voile(if j % 2 == 0 { 0x9FE6FF } else { 0x233E9E }, 0.85)); }
        }
        l.fil(&courbe(&[(-24.0, -44.0), (-20.0, -64.0), (-9.0, -80.0)]), fuseau(5.0), voile(0xFFFFFF, 0.6));
        l.fil(&courbe(&[(28.0, -44.0), (24.0, -27.0), (8.0, -18.0)]), fuseau(6.0), voile(0x1E2F86, 0.45));
    });
    let x = tx + 7.0 * k;
    q.plein(&ellipse(x, -141.0, 10.4, 6.8, 0.0, 18), hex(0xFFFFFF), hex(0xE6F2FF));
    if dedans(p) { q.trait_de(3.2).forme(&lisse(&[(tx + 10.0 * k, -143.0), (tx + 20.0 * k, -141.0), (tx + 29.0 * k, -133.0), (tx + 18.0 * k, -132.0), (tx + 9.0 * k, -134.0)]), hex(0xFFE3A0), hex(0xE8A05C)); }
    oeil(&q, x - k * 0.6, -141.6, 4.4, k, vie, 4.0);
    joue(&q, tx - 1.0 * k, -132.0, 4.4, 0xFF94B8);
}

fn crocodile(p: &Plume, vie: Option<f32>) {
    let q = p.va(0.0, 1.4 * onde(vie, 4.2, 0.0));
    let (haut, bas, creme) = (hex(0xCDEB7C), hex(0x55A85E), hex(0xFFF4C4));
    // La queue sort de l'eau et ondule, sa crête par derrière.
    let b = onde(vie, 2.9, 0.0);
    let queue = crate::plume::courbe(&[(-66.0, -18.0), (-96.0, -8.0), (-120.0 - b, -22.0), (-130.0 - 2.0 * b, -48.0 + b), (-118.0 - 5.0 * b, -74.0 + 2.0 * b)]);
    let l_q = |k: f32| 40.0 - 31.0 * k;
    let dents = |l: &[Vec2], a: f32, z: f32, m: usize, h: f32, fond: f32| -> Vec<Vec2> {
        let mut v: Vec<Vec2> = (0..=2 * m).map(|i| { let k = i as f32 / (2 * m) as f32; sur(l, a + (z - a) * k, if i % 2 == 0 { 0.0 } else { h * (1.0 - 0.3 * k) } + fond) }).collect();
        v.extend([z, (a + z) * 0.5, a].map(|k| sur(l, k, -h * 0.8)));
        v
    };
    let q4 = q.trait_de(3.8);
    let bord: Vec<Vec2> = (0..queue.len()).map(|i| queue[i] + normale(&queue, i) * l_q(i as f32 / (queue.len() - 1) as f32) * 0.46).collect();
    creux(&q.trait_de(3.2), &dents(&bord, 0.36, 0.98, 4, 9.0, 0.0), hex(0x8CCB64), hex(0x3F8E56));
    membre(&q, &queue, l_q, hex(0x74BE62), hex(0xB6DE74));
    // Le dos et ses écailles rondes.
    let dos = crate::plume::courbe(&[(-88.0, -24.0), (-62.0, -42.0), (-24.0, -52.0), (16.0, -52.0), (44.0, -48.0)]);
    creux(&q4, &dents(&dos, 0.02, 0.96, 7, -10.0, 0.0), hex(0x9AD568), hex(0x4C9C58));
    q.forme(&lisse(&[(-94.0, 2.0), (-88.0, -22.0), (-62.0, -42.0), (-24.0, -51.0), (16.0, -51.0), (46.0, -46.0), (62.0, -26.0), (60.0, 2.0), (0.0, 4.0)]), haut, bas);
    lot(&q, |l| {
        for (x, y, r) in [(-60.0, -28.0, 5.4), (-44.0, -35.0, 5.0), (-46.0, -20.0, 4.4), (-28.0, -28.0, 5.6), (-30.0, -41.0, 4.0), (-10.0, -36.0, 5.0), (-14.0, -21.0, 4.6), (8.0, -28.0, 5.0), (10.0, -42.0, 3.8), (-68.0, -14.0, 4.2)] { l.plein(&ellipse(x, y, r * 1.2, r, 0.0, 9), hex(0x7CC363), hex(0x4A9A58)); }
        l.fil(&courbe(&[(-78.0, -30.0), (-50.0, -43.0), (-20.0, -47.0), (12.0, -46.0)]), fuseau(4.6), voile(0xFFFFFF, 0.7));
        for i in 0..5 { let k = 0.36 + 0.12 * i as f32; let e = l_q(k) * 0.34; l.fil(&[sur(&queue, k, -e), sur(&queue, k + 0.02, 0.0), sur(&queue, k, e)], fuseau(2.6), voile(0x3F8E56, 0.7)); }
    });
    // La gueule : elle bâille en grand, puis se referme sur un sourire.
    let baille = geste(vie, 6.2, 2.4, 0.4);
    let h = q.plie(vec2(44.0, -30.0), -0.02 - 0.06 * baille, 1.0, 1.0);
    let m = h.plie(vec2(46.0, -32.0), -0.13 - 0.36 * baille, 1.0, 1.0);
    h.forme(&lisse(&[(40.0, -40.0), (80.0, -40.0 - 18.0 * baille), (112.0, -38.0 - 26.0 * baille), (110.0, -24.0), (60.0, -20.0)]), hex(0xC84A7A), hex(0xFF9FB8));
    h.plein(&lisse(&[(66.0, -26.0), (88.0, -31.0 - 5.0 * baille), (112.0, -29.0 - 3.0 * baille), (122.0, -22.0), (90.0, -18.0)]), hex(0xFFC0CE), hex(0xF48AA4));
    let dent = |p: &Plume, x: f32, y: f32, g: f32| p.trait_de(2.8).forme(&lisse(&[(x - 5.0, y), (x - 4.0, y + g * 0.7), (x, y + g), (x + 4.0, y + g * 0.7), (x + 5.0, y)]), hex(0xFFFDF2), hex(0xF6E4C8));
    for x in [124.0, 104.0, 84.0].into_iter().take(if dedans(p) { 3 } else { 1 }) { dent(&h, x, -21.0, -10.0); }
    h.forme(&lisse(&[(38.0, -24.0), (66.0, -23.0), (100.0, -23.0), (132.0, -25.0), (145.0, -18.0), (142.0, -6.0), (124.0, 1.0), (80.0, 4.0), (40.0, 4.0)]), creme, hex(0xC9D98A));
    for x in [133.0, 114.0, 95.0, 76.0].into_iter().take(if dedans(p) { 4 } else { 1 }) { dent(&m, x, -37.0, 10.0); }
    m.forme(&lisse(&[(25.0, -28.0), (24.0, -50.0), (31.0, -70.0), (47.0, -79.0), (63.0, -74.0), (74.0, -62.0), (98.0, -58.0), (122.0, -60.0), (134.0, -66.0), (147.0, -59.0), (150.0, -46.0), (140.0, -36.0), (108.0, -35.0), (76.0, -35.0), (63.0, -28.0), (54.0, -13.0), (40.0, -8.0), (29.0, -14.0)]), haut, bas);
    lot(&m, |l| {
        l.fil(&courbe(&[(74.0, -56.0), (98.0, -52.0), (124.0, -54.0)]), fuseau(4.4), voile(0xFFFFFF, 0.7));
        l.fil(&courbe(&[(66.0, -38.0), (100.0, -39.0), (142.0, -41.0)]), fuseau(4.0), voile(0xFFF4C4, 0.8));
        for (x, y) in [(84.0, -46.0), (98.0, -45.0), (112.0, -47.0), (36.0, -46.0), (40.0, -37.0)] { l.rond(x, y, 2.2, 1.8, hex(0x4A9A58)); }
        l.rond(139.0, -57.0, 3.0, 2.2, hex(0x2F6A4C));
    });
    if dedans(p) { m.trait_de(3.4).forme(&ellipse(48.0, -65.0, 11.6, 11.6, 0.0, 22), hex(0xFFFDF0), hex(0xEAF2C4)); }
    oeil(&m, 51.0, -64.0, 6.4, 1.0, vie, 4.7);
    m.crayon(&courbe(&[(35.0, -70.0), (44.0, -78.4), (58.0, -76.0)]), 4.2);
    joue(&m, 62.0, -47.0, 6.4, 0xFF9A8C);
    // Une patte posée au bord de l'eau, ses trois griffes rondes.
    if dedans(p) { membre(&q4, &courbe(&[(8.0, -26.0), (0.0, -12.0), (14.0, -3.0)]), |k| 21.0 - 5.0 * k, hex(0x9AD568), hex(0x74BE62)); }
    for x in [12.0, 19.0, 26.0].into_iter().filter(|_| dedans(p)) { q.trait_de(2.8).forme(&ellipse(x, -1.0, 4.2, 4.6, 0.0, 12), hex(0xFFFDF2), hex(0xF1DDB4)); }
    // L'oiseau fuchsia, qui voyage sur son dos.
    let o = q.va(-34.0, -56.0 - 5.0 * geste(vie, 3.3, 0.5, 0.0)).plie(Vec2::ZERO, 0.4 * geste(vie, 3.3, 0.8, 1.5), 1.0, 1.0).trait_de(3.2);
    for x in [-3.0, 3.0] { o.crayon(&poly(&[(x, -6.0), (x, 3.0)]), 2.4); }
    o.forme(&lisse(&[(-9.0, -16.0), (-20.0, -22.0), (-27.0, -19.0), (-20.0, -11.0), (-9.0, -8.0)]), hex(0xE85A9E), hex(0xB93A86));
    o.forme(&lisse(&[(-13.0, -10.0), (-9.0, -20.0), (0.0, -31.0), (10.0, -31.0), (15.0, -22.0), (12.0, -10.0), (3.0, -4.0), (-7.0, -4.0)]), hex(0xFFA2CB), hex(0xF05FA2));
    o.trait_de(2.8).forme(&lisse(&[(-11.0, -16.0), (0.0, -18.0), (4.0, -11.0), (-5.0, -7.0)]), hex(0xF26CAA), hex(0xC43E8C));
    o.trait_de(2.6).forme(&poly(&[(14.0, -26.0), (24.0, -21.0), (13.0, -18.0)]), hex(0xFFE08C), hex(0xF2A24C));
    oeil(&o, 7.6, -23.0, 2.7, 1.0, vie, 2.9);
    // La ligne d'eau et ses rides.
    q.plein(&lisse(&[(-128.0, -6.0), (-60.0, -8.0), (20.0, -5.0), (100.0, -5.0), (144.0, -4.0), (146.0, 3.0), (60.0, 8.0), (-60.0, 8.0), (-126.0, 3.0)]), voile(0x8FE3DE, 0.45), voile(0x4FBDC0, 0.95));
    for (k, (x, y, l)) in [(-92.0f32, -3.0f32, 38.0f32), (-8.0, 3.0, 40.0), (70.0, -2.0, 36.0), (118.0, 3.0, 26.0), (-50.0, 9.0, 30.0), (40.0, 9.0, 28.0)].into_iter().enumerate() {
        let x = x + 3.0 * onde(vie, 3.2, k as f32 * 1.9);
        p.ligne(&poly(&[(x - l, y), (x - l * 0.45, y + 1.8), (x + l * 0.1, y - 1.2), (x + l * 0.55, y + 1.4), (x + l, y - 0.6)]), 2.8, voile(0xFFFFFF, 0.9));
    }
}

fn tigre(p: &Plume, vie: Option<f32>) {
    let (haut, bas, blanc, noir) = (hex(0xFFD07A), hex(0xF08E42), hex(0xFFF8EA), hex(0x4E3440));
    // La queue ondule derrière lui.
    let b = onde(vie, 2.6, 0.0);
    let queue = crate::plume::courbe(&[(72.0, -92.0), (92.0, -86.0), (102.0 + b, -104.0), (92.0 + 4.0 * b, -126.0), (99.0 + 8.0 * b, -148.0)]);
    membre(p, &queue, |k| 18.0 - 3.0 * k, bas, haut);
    lot(p, |l| {
        for i in 0..4 { let k = 0.3 + 0.15 * i as f32; l.fil(&[sur(&queue, k, -7.0), sur(&queue, k + 0.02, 0.0), sur(&queue, k, 7.0)], |_| 5.6, noir); }
        l.fil(&(0..5).map(|i| sur(&queue, 0.9 + 0.025 * i as f32, 0.0)).collect::<Vec<_>>(), |k| 13.4 - 3.0 * k, noir);
    });
    let patte = |p: &Plume, v: &[(f32, f32)], a: f32, b: f32, c: Color, d: Color| membre(p, &courbe(v), |k| a + (b - a) * k.powf(0.6), c, d);
    let pied = |p: &Plume, x: f32, y: f32, c: Color| {
        p.forme(&lisse(&[(x - 20.0, y), (x - 21.0, y - 9.0), (x - 13.0, y - 17.0), (x + 4.0, y - 18.0), (x + 15.0, y - 11.0), (x + 16.0, y), (x, y + 1.6)]), blanc, c);
        for d in [-12.0, -4.0] { p.crayon(&courbe(&[(x + d, y - 7.0), (x + d - 1.6, y - 3.0), (x + d, y)]), 2.2); }
    };
    // Les pattes du fond : il avance à pas de velours.
    let sombre = hex(0xDB7A3C);
    patte(p, &[(-44.0, -62.0), (-68.0, -36.0), (-76.0, -14.0)], 34.0, 25.0, sombre, sombre);
    pied(p, -80.0, -3.0, hex(0xE9CDB4));
    patte(p, &[(46.0, -62.0), (30.0, -40.0), (28.0, -12.0)], 38.0, 25.0, sombre, sombre);
    pied(p, 24.0, -3.0, hex(0xE9CDB4));
    let q = p.plie(vec2(0.0, -20.0), 0.0, 1.0, 1.0 + 0.012 * onde(vie, 3.2, 0.0));
    soude(p, |z| {
        patte(z, &[(-36.0, -66.0), (-42.0, -38.0), (-40.0, -14.0)], 42.0, 27.0, haut, bas);
        patte(z, &[(58.0, -74.0), (72.0, -42.0), (64.0, -14.0)], 54.0, 26.0, haut, bas);
        z.plie(vec2(0.0, -20.0), 0.0, 1.0, 1.0 + 0.012 * onde(vie, 3.2, 0.0)).forme(&lisse(&[(-62.0, -92.0), (-46.0, -114.0), (-14.0, -118.0), (16.0, -112.0), (44.0, -115.0), (70.0, -106.0), (86.0, -86.0), (84.0, -62.0), (62.0, -48.0), (20.0, -42.0), (-22.0, -42.0), (-52.0, -52.0), (-64.0, -70.0)]), haut, bas);
    });
    pan(&q, &[(-54.0, -62.0), (-22.0, -61.0), (16.0, -61.0), (48.0, -60.0), (42.0, -48.4), (20.0, -44.4), (-22.0, -44.4), (-46.0, -52.4)], voile(0xFFF8EA, 0.0), blanc);
    lot(&q, |l| {
        // Les rayures partent du dos, larges, et finissent en pointe ; elles restent dans le corps.
        for (v, e) in [([(-18.0, -115.4), (-22.0, -96.0), (-17.0, -76.0)], 8.0), ([(0.0, -114.0), (-5.0, -94.0), (2.0, -70.0)], 8.6), ([(18.0, -110.0), (15.0, -92.0), (24.0, -72.0)], 8.6),
            ([(36.0, -111.6), (35.0, -94.0), (46.0, -78.0)], 8.4), ([(54.0, -110.6), (56.0, -96.0), (66.0, -84.0)], 7.6), ([(70.0, -103.6), (74.0, -93.0), (80.0, -86.0)], 6.0),
            ([(-8.0, -55.0), (-9.0, -63.0), (-14.0, -72.0)], 5.0), ([(12.0, -54.0), (12.0, -62.0), (9.0, -70.0)], 5.0), ([(82.0, -72.0), (70.0, -73.0), (56.0, -68.0)], 6.0), ([(80.0, -58.0), (68.0, -60.0), (56.0, -56.0)], 5.6)] {
            l.fil(&courbe(&v), |k| 0.6 + e * (1.0 - k).powf(0.6), noir);
        }
        for (x, y, w) in [(83.0f32, -46.0f32, 20.0f32), (80.0, -35.0, 17.0), (76.0, -25.0, 15.0), (-25.0, -46.0, 14.0), (-27.4, -35.0, 14.0), (-27.0, -25.0, 13.0)] { l.fil(&courbe(&[(x, y), (x - w * 0.5, y + 2.4), (x - w, y + 1.0)]), |k| 0.6 + 4.6 * (1.0 - k).powf(0.6), noir); }
        l.fil(&courbe(&[(-26.0, -113.0), (0.0, -110.0), (24.0, -107.4), (50.0, -108.0)]), fuseau(3.6), voile(0xFFFFFF, 0.65));
    });
    for x in [-45.0, 59.0] { pied(p, x, 0.0, hex(0xFFE3C4)); }
    // La tête, ronde, tournée vers nous ; une oreille bouge.
    let h = q.plie(vec2(-56.0, -90.0), 0.04 * onde(vie, 4.4, 0.0) - 0.03, 1.0, 1.0);
    for (s, x, k) in [(-1.0f32, -88.0f32, 0.0), (1.0, -32.0, geste(vie, 3.4, 0.6, 0.0))] {
        let o = h.plie(vec2(x, -138.0), s * 0.3 * k, 1.0, 1.0);
        o.forme(&ellipse(x, -143.0, 14.0, 14.0, 0.0, 22), haut, bas);
        o.plein(&ellipse(x - s * 1.0, -141.0, 8.0, 8.4, 0.0, 16), hex(0xFFE2D4), hex(0xF5A59A));
    }
    h.forme(&lisse(&[(-60.0, -152.0), (-36.0, -147.0), (-21.0, -130.0), (-17.0, -110.0), (-20.0, -96.0), (-34.0, -82.0), (-60.0, -77.0), (-86.0, -82.0), (-100.0, -96.0), (-103.0, -110.0), (-99.0, -130.0), (-84.0, -147.0)]), haut, bas);
    for s in [-1.0f32, 1.0] {
        // Le blanc des joues et des sourcils, puis les rayures de la face.
        h.plein(&lisse(&[(-60.0 + s * 4.0, -98.0), (-60.0 + s * 22.0, -104.0), (-60.0 + s * 39.0, -102.0), (-60.0 + s * 34.0, -89.0), (-60.0 + s * 20.0, -81.0), (-60.0 + s * 4.0, -80.0)]), blanc, hex(0xFFEBD2));
        h.plein(&ellipse(-60.0 + s * 18.0, -127.0, 10.4, 6.0, s * 0.2, 16), blanc, hex(0xFFE9CC));
        lot(&h, |l| for (v, e) in [([(40.4, -118.0), (32.0, -115.6), (27.0, -117.0)], 6.0), ([(41.0, -106.0), (33.0, -104.6), (27.0, -107.0)], 5.4), ([(30.0, -138.6), (25.0, -134.0), (18.0, -134.6)], 5.4), ([(12.0, -149.0), (9.0, -141.0), (4.0, -137.0)], 5.0)] {
            l.fil(&courbe(&v.map(|(x, y): (f32, f32)| (-60.0 + s * x, y))), |k| 0.6 + e * (1.0 - k).powf(0.6), noir);
        });
        joue(&h, -60.0 + s * 28.0, -97.0, 5.6, 0xFF9A8E);
        oeil(&h, -60.0 + s * 17.0, -114.0, 5.4, -1.0, vie, 4.2);
    }
    lot(&h, |l| {
        l.fil(&[vec2(-60.0, -150.4), vec2(-60.0, -140.0), vec2(-60.0, -131.0)], |k| 0.6 + 5.6 * (1.0 - k), noir);
        for s in [-1.0f32, 1.0] { for (x, y) in [(11.0, -92.0), (16.0, -90.0), (13.0, -87.0)] { l.rond(-60.0 + s * x, y, 1.2, 1.2, noir); } }
    });
    h.plein(&lisse(&[(-68.0, -105.0), (-60.0, -107.0), (-52.0, -105.0), (-55.0, -99.0), (-60.0, -96.0), (-65.0, -99.0)]), hex(0xFF9FB0), hex(0xDE5F86));
    h.crayon(&courbe(&[(-70.0, -91.0), (-65.0, -88.6), (-60.0, -92.0), (-55.0, -88.6), (-50.0, -91.0)]), 2.8);
    h.crayon(&poly(&[(-60.0, -97.0), (-60.0, -92.0)]), 2.4);
}

fn gorille(p: &Plume, vie: Option<f32>) {
    let (haut, bas, peau, ombre) = (hex(0x9FA6C6), hex(0x545C82), hex(0xD9CCD6), hex(0xA08EA8));
    // Il mâche, se penche un peu, et parfois se gratte le ventre.
    let mache = onde(vie, 0.95, 0.0);
    let gratte = vie.map_or(0.0, |t| { let u = (t / 7.0).fract() * 7.0; (u.min(3.2 - u) * 2.2).clamp(0.0, 1.0) });
    let q = p.plie(vec2(0.0, -6.0), 0.014 * onde(vie, 4.6, 0.0), 1.0, 1.0 + 0.01 * onde(vie, 3.4, 0.0));
    // Le corps, large d'épaules.
    q.forme(&lisse(&[(-22.0, -146.0), (-50.0, -134.0), (-64.0, -108.0), (-60.0, -66.0), (-52.0, -28.0), (-30.0, -8.0), (0.0, -4.0), (30.0, -8.0), (52.0, -28.0), (60.0, -66.0), (64.0, -108.0), (50.0, -134.0), (22.0, -146.0)]), haut, bas);
    q.plein(&lisse(&[(-34.0, -104.0), (-38.0, -80.0), (-32.0, -46.0), (-16.0, -30.0), (12.0, -30.0), (32.0, -46.0), (38.0, -80.0), (34.0, -104.0), (0.0, -112.0)]), hex(0xC6BCCE), hex(0x968AAA));
    q.crayon(&courbe(&[(-26.0, -82.0), (-14.0, -76.0), (0.0, -80.0), (14.0, -76.0), (26.0, -82.0)]), 2.6);
    q.crayon(&courbe(&[(-3.0, -48.0), (0.0, -45.0), (3.0, -48.0)]), 2.6);
    let poils = |l: &mut Lot, v: &[(f32, f32, f32)]| for (k, &(x, y, s)) in v.iter().enumerate() { l.fil(&[vec2(x, y), vec2(x + s * 2.0, y + 6.0), vec2(x + s * 6.0, y + 11.0)], |k| 3.0 * (1.0 - k) + 0.4, voile(if k % 2 == 0 { 0xC9CEE6 } else { 0x434A70 }, 0.75)); };
    lot(&q, |l| poils(l, &[(-46.0, -58.0, 1.0), (-50.0, -72.0, 1.0), (-42.0, -40.0, 1.0), (46.0, -58.0, -1.0), (50.0, -70.0, -1.0), (42.0, -40.0, -1.0)]));
    // Les jambes repliées, la plante des pieds vers nous.
    for s in [-1.0f32, 1.0] {
        membre(p, &courbe(&[(s * 26.0, -30.0), (s * 48.0, -36.0), (s * 46.0, -16.0)]), |k| 34.0 - 8.0 * k, hex(0x7C84AA), bas);
        let f = p.plie(vec2(s * 40.0, -2.0), s * (0.12 + 0.05 * onde(vie, 2.3, s)), 1.0, 1.0);
        for (k, (x, y)) in [(-15.0f32, -21.0f32), (-6.0, -26.0), (4.0, -27.0), (13.0, -24.0)].into_iter().enumerate().filter(|_| dedans(p)) { f.trait_de(3.2).forme(&ellipse(s * (40.0 - x), y, 5.6 + if k == 0 { 1.4 } else { 0.0 }, 6.4, 0.0, 14), peau, ombre); }
        f.trait_de(4.0).forme(&lisse(&[(s * 24.0, -10.0), (s * 28.0, -21.0), (s * 40.0, -24.0), (s * 53.0, -20.0), (s * 57.0, -9.0), (s * 48.0, 1.0), (s * 32.0, 1.0)]), peau, ombre);
        f.plein(&ellipse(s * 41.0, -10.0, 9.0, 6.0, 0.0, 14), voile(0xF7D9DE, 0.8), voile(0xF7D9DE, 0.4));
    }
    // Le bras de gauche : le poing au sol, ou sur le ventre quand ça gratte.
    let v = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * gratte, a.1 + (b.1 - a.1) * gratte);
    let (g, main) = (gratte * 5.0 * onde(vie, 0.42, 0.0), v((-62.0, -22.0), (-24.0, -62.0)));
    let bras = courbe(&[(-48.0, -120.0), v((-68.0, -76.0), (-70.0, -78.0)), (main.0 + g, main.1 + g * 0.4)]);
    let poing = |p: &Plume, x: f32, y: f32, a: f32| {
        let f = p.plie(vec2(x, y), a, 1.0, 1.0).trait_de(3.8);
        f.forme(&ellipse(x, y, 16.0, 14.0, 0.0, 22), peau, ombre);
        for d in [-6.0, 0.0, 6.0] { f.crayon(&courbe(&[(x + d, y + 12.0), (x + d - 0.6, y + 6.0), (x + d, y + 1.0)]), 2.4); }
    };
    membre(&q, &bras, |k| 40.0 - 8.0 * (k * PI).sin() - 8.0 * k, mix(haut, bas, 0.42), bas);
    lot(&q, |l| { poils(l, &[(-56.0, -112.0, -0.4), (-64.0, -94.0, -0.2), (-52.0, -92.0, 0.4)]); l.fil(&courbe(&[(-61.0, -118.0), (-73.0, -98.0), (-77.0, -80.0)]), fuseau(4.4), voile(0xFFFFFF, 0.5)); });
    poing(&q, main.0 + g, main.1 + 6.0 + g * 0.4, 0.5 * gratte);
    // La tête : la crête, les oreilles, la face douce.
    let h = q.plie(vec2(0.0, -118.0), 0.035 * onde(vie, 4.6, 0.8), 1.0, 1.0).va(-2.0, 0.0);
    for s in [-1.0f32, 1.0] { h.trait_de(3.8).forme(&ellipse(s * 37.0, -144.0, 7.6, 9.4, 0.0, 18), peau, ombre); }
    h.forme(&lisse(&[(0.0, -191.0), (-18.0, -185.0), (-32.0, -167.0), (-37.0, -145.0), (-31.0, -122.0), (-14.0, -109.0), (14.0, -109.0), (31.0, -122.0), (37.0, -145.0), (32.0, -167.0), (18.0, -185.0)]), haut, hex(0x646C94));
    h.plein(&lisse(&[(0.0, -157.0), (-10.0, -164.0), (-23.0, -161.0), (-29.0, -148.0), (-26.0, -134.0), (-25.0, -120.0), (-12.0, -112.0), (12.0, -112.0), (25.0, -120.0), (26.0, -134.0), (29.0, -148.0), (23.0, -161.0), (10.0, -164.0)]), peau, hex(0xB9A6B8));
    lot(&h, |l| {
        poils(l, &[(-8.0, -186.0, -0.3), (0.0, -188.0, 0.0), (8.0, -186.0, 0.3), (-20.0, -176.0, -0.4), (20.0, -176.0, 0.4)]);
        l.fil(&courbe(&[(-29.0, -158.0), (-22.0, -174.0), (-9.0, -183.0)]), fuseau(4.4), voile(0xFFFFFF, 0.6));
        l.fil(&courbe(&[(-25.0, -154.0), (-13.0, -158.6), (0.0, -153.0), (13.0, -158.6), (25.0, -154.0)]), |_| 4.4, hex(0x8E7C98));
    });
    for s in [-1.0f32, 1.0] { oeil(&h, s * 13.0, -147.0, 4.8, 1.0, vie, 4.5); joue(&h, s * 21.0, -130.0, 5.0, 0xFF93A4); }
    let y = 1.4 * mache;
    h.plein(&lisse(&[(0.0, -140.0), (-13.0, -136.0), (-20.0, -126.0), (-14.0, -114.0 + y), (0.0, -111.0 + y), (14.0, -114.0 + y), (20.0, -126.0), (13.0, -136.0)]), hex(0xF0E4EA), hex(0xCDBBCB));
    for s in [-1.0f32, 1.0] { h.plein(&ellipse(s * 5.0, -132.0, 3.6, 2.6, s * 0.4, 12), hex(0x5E5070), hex(0x5E5070)); }
    h.crayon(&courbe(&[(-11.0, -123.0 + y * 0.6), (-2.0, -118.6 + y), (8.0, -120.0 + y)]), 3.0);
    // La banane, à moitié pelée, et la main qui la tient.
    let (b, bras) = (q.plie(vec2(60.0, -76.0), 0.05 * mache, 1.0, 1.0), courbe(&[(50.0, -120.0), (62.0, -104.0), (65.0, -86.0), (56.0, -76.0), (36.0, -82.0)]));
    membre(&b, &bras, |k| 40.0 - 8.0 * (k * PI).sin() - 8.0 * k, mix(haut, bas, 0.42), bas);
    lot(&b, |l| poils(l, &[(58.0, -110.0, 0.4), (66.0, -96.0, 0.2), (56.0, -92.0, -0.4)]));
    if !dedans(p) { return; }
    let t = b.trait_de(3.6);
    membre(&t, &courbe(&[(32.0, -80.0), (29.0, -100.0), (20.0, -118.0)]), |k| 17.0 - 3.0 * k, hex(0xFFF6D6), hex(0xFFFBEA));
    for (v, c) in [([(26.0, -98.0), (10.0, -102.0), (5.0, -88.0), (14.0, -91.0), (24.0, -84.0)], 0xFFE27A), ([(34.0, -98.0), (48.0, -106.0), (56.0, -95.0), (46.0, -94.0), (38.0, -84.0)], 0xFFD45E)] { t.forme(&lisse(&v), hex(c), hex(0xF2B23E)); }
    poing(&b, 33.0, -82.0, 0.2);
}

fn totem(p: &Plume, vie: Option<f32>) {
    // Trois têtes de pierre peinte : la feuille, la lune et la montagne. Leurs yeux s'éclairent l'un après l'autre.
    let eveil = |k: f32| geste(vie, 6.6, 2.8, 5.0 - 2.0 * k).powf(0.6);
    let grave = |l: &mut Lot, v: &[(f32, f32)], e: f32, c: u32| for s in [-1.0f32, 1.0] { l.fil(&courbe(&v.iter().map(|&(x, y)| (s * x, y)).collect::<Vec<_>>()), |_| e, hex(c)); };
    let bandeau = |p: &Plume, y: f32, l: f32| {
        p.trait_de(4.0).forme(&arrondi(-l, y - 10.0, 2.0 * l, 11.0, 4.0), hex(0xFFF1E6), hex(0xCFAFB2));
        lot(p, |z| (0..7).for_each(|k| z.rond((k as f32 - 3.0) * l * 0.27, y - 4.6, 2.3, 2.3, hex([0xE0529E, 0x4FB8B4][k % 2]))));
    };
    p.forme(&arrondi(-43.0, -15.0, 86.0, 16.0, 5.0), hex(0xF1DCD4), hex(0xAE909C));
    // En haut, la feuille : une coiffe de cinq feuilles, un visage en bouclier.
    for (a, c, d) in [(-1.15f32, 0xD6F29A, 0x55A874), (1.15, 0xD6F29A, 0x55A874), (-0.6, 0xFFB3D2, 0xDE5A98), (0.6, 0xFFB3D2, 0xDE5A98), (0.0, 0xD6F29A, 0x55A874)] {
        limbe(p, vec2(0.0, -204.0), a - PI * 0.5 + 0.03 * onde(vie, 3.0, a), 44.0, 0.23, hex(c), hex(d));
    }
    p.forme(&lisse(&[(0.0, -166.0), (-16.0, -168.0), (-29.0, -182.0), (-31.0, -204.0), (-20.0, -216.0), (0.0, -219.0), (20.0, -216.0), (31.0, -204.0), (29.0, -182.0), (16.0, -168.0)]), hex(0xB4F0E2), hex(0x43A3A6));
    // Au milieu, la lune, ses oreilles en spirale.
    for s in [-1.0f32, 1.0] {
        p.trait_de(4.0).forme(&ellipse(s * 34.0, -128.0, 11.0, 13.0, 0.0, 22), hex(0xFFE6A8), hex(0xD79A5E));
        lot(p, |l| l.fil(&spirale(s * 35.6, -128.0, 6.6, 1.2, if s > 0.0 { 0.0 } else { PI }, 1.4, 14), |_| 2.2, hex(0xA8683F)));
    }
    p.forme(&lisse(&[(-28.0, -94.0), (-33.0, -112.0), (-33.0, -138.0), (-27.0, -157.0), (0.0, -160.0), (27.0, -157.0), (33.0, -138.0), (33.0, -112.0), (28.0, -94.0), (0.0, -92.0)]), hex(0xFFC9BA), hex(0xD9708A));
    // En bas, la montagne : une large mâchoire, un sourire à belles dents.
    p.forme(&lisse(&[(-37.0, -15.0), (-41.0, -36.0), (-39.0, -66.0), (-32.0, -85.0), (0.0, -88.0), (32.0, -85.0), (39.0, -66.0), (41.0, -36.0), (37.0, -15.0), (0.0, -13.0)]), hex(0xFFE0A2), hex(0xCE8B62));
    for (y, l) in [(-156.0, 35.0), (-82.0, 41.0)] { bandeau(p, y, l); }
    lot(p, |l| {
        // Les visages gravés : sourcils, nez, joues, rayons.
        grave(l, &[(6.0, -202.0), (14.0, -206.0), (24.0, -200.0)], 3.4, 0x1F6E78);
        grave(l, &[(0.0, -196.0), (3.4, -186.0), (0.0, -183.0)], 3.0, 0x1F6E78);
        grave(l, &[(0.0, -174.0), (8.0, -175.0), (14.0, -180.0)], 3.2, 0x1F6E78);
        grave(l, &[(6.0, -142.0), (15.0, -148.0), (26.0, -142.0)], 3.4, 0x9E3F62);
        grave(l, &[(0.0, -138.0), (4.6, -118.0), (0.0, -115.0)], 3.2, 0x9E3F62);
        for y in [-112.0, -106.0] { grave(l, &[(22.0, y), (28.0, y - 1.0)], 2.6, 0x9E3F62); }
        grave(l, &[(5.0, -75.0), (16.0, -79.0), (28.0, -72.0)], 3.6, 0x94523E);
        grave(l, &[(0.0, -62.0), (7.0, -50.0), (0.0, -47.0)], 3.4, 0x94523E);
        for (x, y) in [(31.0, -46.0), (34.0, -52.0), (34.0, -40.0)] { for s in [-1.0f32, 1.0] { l.rond(s * x, y, 1.9, 1.9, hex(0x94523E)); } }
        l.plein(&lisse(&[(-15.0, -111.0), (0.0, -107.0), (15.0, -111.0), (9.0, -101.0), (0.0, -98.0), (-9.0, -101.0)]), hex(0x9E3F62), hex(0x7C2F50));
        for (v, e) in [(&[(-27.0, -186.0), (-24.0, -204.0), (-12.0, -213.0)][..], 4.0), (&[(-29.0, -112.0), (-29.0, -134.0), (-24.0, -148.0)], 4.4), (&[(-36.0, -34.0), (-35.0, -58.0), (-30.0, -72.0)], 4.8)] { l.fil(&courbe(v), fuseau(e), voile(0xFFFFFF, 0.65)); }
    });
    if dedans(p) { p.trait_de(3.0).forme(&lisse(&[(-29.0, -43.0), (-14.0, -40.0), (0.0, -39.0), (14.0, -40.0), (29.0, -43.0), (25.0, -30.0), (12.0, -21.0), (0.0, -19.0), (-12.0, -21.0), (-25.0, -30.0)]), hex(0x7C3E44), hex(0xB4625C)); }
    lot(p, |l| (0..5).for_each(|k| l.plein(&arrondi4(-22.6 + 9.2 * k as f32, -37.6 - 0.5 * (k as f32 - 2.0).powi(2), 8.0, if k % 2 == 0 { 8.6 } else { 7.0 }, [1.0, 1.0, 3.4, 3.4]), hex(0xFFFDF2), hex(0xF6E2C6))));
    // Les yeux : des amandes, des demi-lunes, des ronds ; puis la braise qui s'y allume.
    for s in [-1.0f32, 1.0].into_iter().filter(|_| dedans(p)) {
        p.trait_de(2.8).forme(&lisse(&[(s * 6.0, -191.0), (s * 14.0, -197.0), (s * 22.0, -191.0), (s * 14.0, -186.0)]), hex(0xFFF9EE), hex(0xF1D9D0));
        p.trait_de(2.8).forme(&lisse(&[(s * 6.0, -123.0), (s * 9.0, -131.0), (s * 15.5, -134.6), (s * 22.0, -131.0), (s * 25.0, -123.0), (s * 15.5, -120.6)]), hex(0xFFF9EE), hex(0xF6DDD6));
        p.trait_de(3.0).forme(&ellipse(s * 16.0, -61.0, 9.6, 9.6, 0.0, 20), hex(0xFFF9EE), hex(0xF1DEC4));
        for (x, y, r, k) in [(14.0, -191.0, 3.0, 0.0), (15.5, -127.0, 3.8, 1.0), (16.0, -61.0, 4.8, 2.0)] {
            p.rond(s * x, y, r, p.encre);
            let (e, k) = (r * 1.7, eveil(k));
            lueur(p, s * x, y, e * 2.6, e * 2.6, voile(0xFFE27A, 0.85 * k));
            p.plein(&ellipse(s * x, y, e, e, 0.0, 16), voile(0xFFFBD2, k), voile(0xFFC94E, k));
        }
    }
    // La mousse, une liane qui s'enroule, une orchidée.
    lot(p, |l| { l.mousse(vec2(-41.0, -14.0), vec2(16.0, -14.0), 15.0, 5); l.mousse(vec2(8.0, -92.0), vec2(41.0, -92.0), 17.0, 3); });
    let liane = courbe(&[(-33.0, -166.0), (-41.0, -146.0), (-39.0, -110.0), (-44.0, -86.0), (-39.0, -62.0)]);
    membre(&p.trait_de(2.4), &liane, |_| 4.6, hex(0x9CD47C), hex(0x5FA86A));
    lot(p, |l| {
        for i in 0..7 { l.feuille(sur(&liane, 0.1 + 0.145 * i as f32, 0.0), if i % 2 == 0 { 0.5 } else { 2.5 } + 0.12 * onde(vie, 2.6, i as f32), 11.0, 4.0, hex(0x4FA06C), hex(0xCBEF94)); }
        l.orchidee(34.0, -92.0, 11.0, 0.2);
    });
}

/// La porte du temple, dans le repère du temple : `k` va de 0 (close) à 1 (ouverte sur la lumière).
fn porte(p: &Plume, k: f32, t: f32) {
    let (q, cadre) = (p.trait_de(3.6), [(-29.0, -14.0), (-25.0, -92.0), (25.0, -92.0), (29.0, -14.0)]);
    if k > 0.0 {
        q.plein(&poly(&cadre), hex(0xFFE693), hex(0xFFB638));
        for (r, c) in [(1.0, 0xFFE27A), (0.74, 0xFFF1AE), (0.46, 0xFFFEEE)] { q.plein(&ellipse(0.0, -44.0, 23.0 * r, 38.0 * r, 0.0, 22), voile(c, 0.8), voile(c, 0.8)); }
        lot(&q, |l| for i in 0..7 {
            let a = -PI * 0.5 + 0.2 * (i as f32 - 3.0) + 0.04 * (t * 0.7 + i as f32 * 1.6).sin();
            l.grille(2, 2, |r, j| (vec2(0.0, -8.0) + Vec2::from_angle(a + 0.05 * (2.0 * j as f32 - 1.0)) * [16.0, 80.0][r], voile(0xFFFFFF, 0.8 * (1.0 - r as f32))));
        });
    }
    // Deux battants de jade, une demi-spirale sur chacun ; ouverts, ils fuient vers le fond.
    for s in [-1.0f32, 1.0] {
        let v = |x: f32, y: f32| { let f = 1.0 - 0.84 * k; let b = 29.0 + (-14.0 - y) / 78.0 * -4.0; (s * (b - (b - x) * f), y + (y + 53.0) * -0.16 * k * (1.0 - x / b)) };
        q.trait_de(3.0).forme(&poly(&[v(0.0, -14.0), v(0.0, -92.0), v(25.0, -92.0), v(29.0, -14.0)]), hex(0xB6EADA), hex(0x4FA3A0));
        lot(&q, |l| {
            let trace = |a: f32, b: f32, r: f32| -> Vec<Vec2> { (0..9).map(|i| { let w = a + (b - a) * i as f32 / 8.0; let (x, y) = v(r * w.cos().max(0.0), -54.0 + r * w.sin()); vec2(x, y) }).collect() };
            for r in [20.0, 12.4, 5.0] { l.fil(&trace(-PI * 0.5, PI * 0.5, r), |_| 2.8 - 1.4 * k, hex(0x2F7F84)); }
            for y in [-84.0, -23.0] { let (a, b) = (v(5.0, y), v(21.0, y)); l.fil(&[a.into(), b.into()], |_| 2.8, hex(0x2F7F84)); }
        });
    }
}

fn temple(p: &Plume, vie: Option<f32>) {
    let (haut, bas, joint, rose) = (hex(0xFFF1E8), hex(0xDDBBBC), hex(0xB08A98), [hex(0xF08AB4), hex(0xD05E94)]);
    // Un degré : ses rangs de blocs, certains plus clairs ou plus usés, le jour à gauche ; puis sa corniche.
    let assise = |y: f32, h: f32, a: f32, b: f32, c: f32| {
        p.forme(&poly(&[(-a, y), (-b, y - h), (b, y - h), (a, y)]), hex(0xF8E3DB), hex(0xCFAAB2));
        lot(p, |l| {
            let n = (h / 11.0) as usize;
            for r in 0..n {
                let (v, e, w) = (y - h * r as f32 / n as f32, h / n as f32, a + (b - a) * (r as f32 + 0.5) / n as f32 - 2.6);
                l.fil(&[vec2(-w, v), vec2(w, v)], |_| 1.5, voile_de(joint, 0.55));
                let d = 2.0 * w / (w / 10.0).floor();
                for i in 0..(w / 10.0) as u32 {
                    let (x, u) = (-w + d * (i as f32 + 0.5 * (r % 2) as f32), des(i + 31 * r as u32, y.abs() as u32));
                    if u > 0.66 && x + d < w { l.plein(&poly(&[(x, v), (x + d, v), (x + d, v - e), (x, v - e)]), if u > 0.83 { voile(0xFFFFFF, 0.4) } else { voile(0xA06C88, 0.22) }, voile(0xA06C88, 0.1)); }
                    l.fil(&[vec2(x, v), vec2(x, v - e)], |_| 1.5, voile_de(joint, 0.55));
                }
            }
            l.grille(3, 3, |i, j| (vec2(([a, b, b][i] - 2.4) * [-1.0, 0.3, 1.0][j], y - [0.0, h - 13.0, h][i]), if i == 2 { voile(0x7A5470, 0.42) } else { [voile(0xFFFBEA, 0.4), voile(0x7A5470, 0.0), voile(0x7A5470, 0.34)][j] }));
        });
        p.forme(&arrondi(-c, y - h - 9.0, 2.0 * c, 12.0, 4.0), haut, bas);
    };
    // Le faîte et sa spirale, le petit sanctuaire, puis les degrés, du plus haut au plus large.
    p.trait_de(4.0).forme(&poly(&[(-31.0, -246.0), (-34.0, -262.0), (-22.0, -263.0), (-19.0, -275.0), (-9.0, -277.0), (0.0, -285.0), (9.0, -277.0), (19.0, -275.0), (22.0, -263.0), (34.0, -262.0), (31.0, -246.0)]), haut, bas);
    lot(p, |l| l.fil(&spirale(0.0, -262.0, 9.6, 0.95, 0.6, 1.8, 20), |_| 2.8, joint));
    for (y, h, a, b, c) in [(-202.0, 39.0, 36.0, 32.0, 40.0), (-160.0, 39.0, 66.0, 60.0, 67.0), (-114.0, 41.0, 97.0, 90.0, 97.0), (-13.0, 98.0, 126.0, 116.0, 124.0)] { assise(y, h, a, b, c); }
    p.forme(&arrondi(-135.0, -15.0, 270.0, 16.0, 5.0), hex(0xF6E2DA), hex(0xB593A0));
    for (k, (x, y, l, h)) in [(-101.0f32, -128.0f32, 23.0f32, 13.0f32), (77.0, -172.0, 20.0, 12.0), (-50.0, -214.0, 17.0, 11.0), (112.0, -124.0, 15.0, 10.0)].into_iter().enumerate() {
        p.trait_de(3.8).forme(&bosses(x, y, l, h, 6, 0.16, k as f32), hex(0xD2F094), hex(0x5DAA66));
        lot(p, |z| for i in 0..7 { let a = i as f32 * TAU / 7.0; z.feuille(vec2(x + 0.36 * l * a.cos(), y + 0.32 * h * a.sin()), a, 6.4, 2.4, hex(0x74BA68), hex(0xE8F9B4)); });
    }
    if !dedans(p) { return; }
    p.trait_de(3.6).forme(&lisse(&[(-11.0, -205.0), (-11.0, -222.0), (0.0, -232.0), (11.0, -222.0), (11.0, -205.0)]), hex(0x6E4C66), hex(0x94687C));
    // Le porche, son linteau, son soleil gravé ; la porte close.
    p.forme(&poly(&[(-46.0, -14.0), (-41.0, -102.0), (41.0, -102.0), (46.0, -14.0)]), haut, bas);
    p.forme(&ellipse(0.0, -124.0, 21.0, 20.0, 0.0, 30), hex(0xFFE9A8), hex(0xE0A066));
    lot(p, |l| {
        for k in 0..12 { let a = k as f32 * TAU / 12.0; l.feuille(vec2(0.0, -124.0) + Vec2::from_angle(a) * 10.0, a, 7.0, 2.2, hex(0xB56C4C), hex(0xB56C4C)); }
        l.fil(&spirale(0.0, -124.0, 8.0, 1.0, 0.0, 1.6, 16), |_| 2.4, hex(0xB56C4C));
        // Les frises : des dents, des disques de jade, des losanges.
        for k in 0..5 { let x = -44.0 + 22.0 * k as f32; l.plein(&poly(&[(x - 7.0, -170.0), (x, -183.0), (x + 7.0, -170.0)]), rose[0], rose[1]); }
        for s in [-1.0f32, 1.0] {
            for x in [36.0, 57.0, 78.0] { l.rond(s * x, -132.0, 7.4, 7.4, hex(0x5EBDB6)); l.rond(s * x, -132.0, 3.6, 3.6, hex(0xFFE9A8)); }
            for (x, y) in [(36.0, -26.0), (36.8, -44.0), (37.6, -62.0), (38.4, -80.0), (56.0, -99.0), (72.0, -99.0), (104.0, -99.0)] { let x = s * if x < 40.0 { 72.4 - x } else { x }; l.plein(&poly(&[(x, y - 5.4), (x + 3.6, y), (x, y + 5.4), (x - 3.6, y)]), rose[0], rose[1]); }
        }
    });
    p.forme(&arrondi(-51.0, -109.0, 102.0, 15.0, 5.0), haut, bas);
    porte(p, 0.0, 0.0);
    for (l, y) in [(41.0, -15.0), (50.0, -7.0)] { p.trait_de(3.8).forme(&arrondi(-l, y, 2.0 * l, 8.0, 3.0), haut, bas); }
    // La mousse des corniches et les lianes ; l'une d'elles se balance.
    let b = 5.0 * onde(vie, 3.8, 0.0);
    lot(p, |l| {
        for (x, y, d, g, n) in [(-36.0, -207.0, 40.0, 13.0, 3), (4.0, -249.0, 35.0, 14.0, 3), (-46.0, -163.0, 74.0, 13.0, 6), (28.0, -119.0, 62.0, 15.0, 5), (-120.0, -119.0, 52.0, 13.0, 4), (-133.0, -14.0, 40.0, 13.0, 3), (98.0, -14.0, 34.0, 11.0, 3)] { l.mousse(vec2(x, y), vec2(x + d, y), g, n); }
        for (k, v) in [&[(-92.0, -152.0), (-86.0, -128.0), (-93.0 + b * 0.3, -100.0), (-104.0 + b, -70.0)][..], &[(56.0, -204.0), (62.0, -184.0), (57.0 + b * 0.2, -164.0), (64.0 + b * 0.5, -142.0)], &[(104.0, -118.0), (110.0, -98.0), (104.0 - b * 0.4, -78.0), (109.0 - b, -58.0)], &[(-38.0, -204.0), (-46.0, -186.0), (-42.0, -170.0)]].into_iter().enumerate() {
            let q = courbe(v);
            l.liane(&q, 8, 12.4, vie);
            if k != 1 { l.orchidee(q[q.len() - 1].x, q[q.len() - 1].y, 10.0, 0.0); }
        }
    });
    // Les vasques, et leurs flammes qui dansent.
    for s in [-1.0f32, 1.0] {
        let x = s * 88.0;
        lueur(p, x, -64.0, 40.0 + 3.0 * onde(vie, 1.1, s), 40.0, voile(0xFFE08A, 0.7));
        for (r, k, e, a, b) in [(1.0, 0.0, 3.8, 0xFFC04E, 0xFF7E5E), (0.62, 1.0, 0.0, 0xFFF9C4, 0xFFD25C)] {
            let (d, m) = (3.4 * onde(vie, 0.9, k + s), 4.0 * onde(vie, 0.7, k * 2.0 + s));
            let v = lisse(&[(-12.0, -48.0), (-14.0, -60.0), (-7.0 + d * 0.4, -70.0), (-3.0 + d, -86.0 - m), (4.0 + d * 0.5, -72.0), (9.0 - d * 0.3, -76.0 + m * 0.5), (14.0, -60.0), (12.0, -48.0)].map(|(u, w): (f32, f32)| (x + u * r, -46.0 + (w + 46.0) * r)));
            if e > 0.0 { p.trait_de(e).forme(&v, hex(a), hex(b)); } else { p.plein(&v, hex(a), hex(b)); }
        }
        p.trait_de(4.0).forme(&poly(&[(x - 9.0, 0.0), (x - 6.0, -32.0), (x + 6.0, -32.0), (x + 9.0, 0.0)]), haut, bas);
        p.trait_de(4.0).forme(&lisse(&[(x - 21.0, -49.0), (x - 17.0, -37.0), (x - 7.0, -29.0), (x + 7.0, -29.0), (x + 17.0, -37.0), (x + 21.0, -49.0), (x, -51.0)]), hex(0xB6EADA), hex(0x4FA3A0));
        lot(p, |l| for k in 0..3 { l.rond(x + 9.0 * (k as f32 - 1.0), -41.0, 2.2, 2.2, hex(0xFFE9A8)); });
    }
}
