//! « La Savane » : la plaine en fin d'après-midi, quand tout vient boire. La surprise : un troupeau de gazelles
//! traverse l'horizon en bondissant, devant le soleil.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "La Savane",
    objets: [
        Objet { nom: "Le suricate", pluriel: false, l: 80.0, h: 142.0, x: 243.0, y: 787.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -50.0), dessin: suricate },
        Objet { nom: "Le flamant rose", pluriel: false, l: 104.0, h: 178.0, x: 580.0, y: 646.0, g: 1.0, pose: Pose::Air, numero: (6.0, -94.0), dessin: flamant },
        Objet { nom: "Le zèbre", pluriel: false, l: 172.0, h: 160.0, x: 370.0, y: 786.0, g: 1.0, pose: Pose::Sol, numero: (10.0, -76.0), dessin: zebre },
        Objet { nom: "Le vautour", pluriel: false, l: 116.0, h: 246.0, x: 300.0, y: 428.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -160.0), dessin: vautour },
        Objet { nom: "L'hippopotame", pluriel: false, l: 176.0, h: 116.0, x: 549.0, y: 772.0, g: 1.0, pose: Pose::Air, numero: (0.0, -40.0), dessin: hippopotame },
        Objet { nom: "Le lion", pluriel: false, l: 192.0, h: 140.0, x: 106.0, y: 782.0, g: 1.0, pose: Pose::Sol, numero: (-40.0, -36.0), dessin: lion },
        Objet { nom: "La girafe", pluriel: false, l: 166.0, h: 398.0, x: 556.0, y: 460.0, g: 1.0, pose: Pose::Sol, numero: (20.0, -150.0), dessin: girafe },
        Objet { nom: "L'éléphant", pluriel: false, l: 246.0, h: 216.0, x: 372.0, y: 606.0, g: 1.0, pose: Pose::Sol, numero: (-40.0, -90.0), dessin: elephant },
        Objet { nom: "Le baobab", pluriel: false, l: 226.0, h: 270.0, x: 122.0, y: 408.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -70.0), dessin: baobab },
        Objet { nom: "La jeep", pluriel: false, l: 216.0, h: 160.0, x: 120.0, y: 598.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -50.0), dessin: jeep },
    ],
    ordre: [8, 3, 6, 9, 7, 1, 5, 2, 4, 0],
    vide: [(0xFBEBCB, 0xA0694A), (0xFBE4DC, 0xA06078)],
    encre: 0x5A3420,
    ombre: (0x8A5068, 0.28),
    decor,
    devant,
};

// ----- Quelques outils de plus -----

/// Le contour `q` sans ses points presque alignés : l'œil n'y voit rien, et le téléphone dessine deux fois moins.
fn epure(q: Vec<Vec2>) -> Vec<Vec2> {
    let (n, mut g) = (q.len(), vec![0]);
    for i in 1..n.saturating_sub(1) {
        let d0 = g[g.len() - 1];
        let d = (q[i + 1] - q[d0]).normalize_or_zero();
        if d.dot(q[i] - q[d0]) < 0.0 || (d0 + 1..=i).any(|j| d.perp_dot(q[j] - q[d0]).abs() > 0.12) { g.push(i); }
    }
    g.push(n - 1);
    g.into_iter().map(|i| q[i]).collect()
}

/// Les courbes du crayon, épurées.
fn lisse(v: &[(f32, f32)]) -> Vec<Vec2> {
    epure(crate::plume::lisse(v))
}

fn courbe(v: &[(f32, f32)]) -> Vec<Vec2> {
    epure(crate::plume::courbe(v))
}

/// Beaucoup de petits détails en un seul maillage : l'herbe, les rayures, les plis de l'écorce.
struct Lot<'a> {
    p: &'a Plume,
    v: Vec<Vertex>,
    i: Vec<u16>,
}

/// Dessine un lot de détails ; rien hors des couleurs (la silhouette les ignore).
fn lot(p: &Plume, f: impl FnOnce(&mut Lot)) {
    if matches!(p.mode, Mode::Peint(_)) {
        let mut l = Lot { p, v: vec![], i: vec![] };
        f(&mut l);
        l.verse(usize::MAX / 2);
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
        (0..n * m).for_each(|a| { let (v, c) = f(a / m, a % m); self.sommet(v, c) });
        for i in 0..n as u16 - 1 { for a in k + i * m16..k + i * m16 + m16 - 1 { self.i.extend([a, a + 1, a + m16, a + 1, a + m16 + 1, a + m16]); } }
    }

    /// Une petite forme bombée, sans trait, en dégradé de haut en bas.
    fn plein(&mut self, q: &[Vec2], haut: Color, bas: Color) {
        self.verse(q.len() * 3);
        let k = self.v.len() as u16;
        let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        for (i, &v) in q.iter().enumerate() {
            self.sommet(v, mix4(haut, bas, (v.y - lo) / (hi - lo).max(0.01)));
            if i > 1 { self.i.extend([k, k + i as u16 - 1, k + i as u16]); }
        }
    }

    /// Un brin d'herbe : un seul triangle, de son pied à sa pointe.
    fn brin(&mut self, a: Vec2, b: Vec2, l: f32, c: Color, d: Color) {
        self.verse(3);
        let (n, k) = ((b - a).perp().normalize_or_zero() * l * 0.5, self.v.len() as u16);
        self.sommet(a - n, c);
        self.sommet(a + n, c);
        self.sommet(b, d);
        self.i.extend([k, k + 1, k + 2]);
    }

    /// Un fil dont l'épaisseur va selon `l(k)`, de 0 à son départ à 1 au bout.
    fn fil(&mut self, q: &[Vec2], l: impl Fn(f32) -> f32, c: Color) {
        let n = q.len();
        self.grille(n, 2, |i, j| {
            let d = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).normalize_or_zero();
            (q[i] + d.perp() * l(i as f32 / (n - 1) as f32) * (j as f32 - 0.5), c)
        });
    }

    /// Une nappe entre deux lignes d'horizon, de `x0` à `x1`.
    fn nappe(&mut self, x0: f32, x1: f32, n: usize, haut: impl Fn(f32) -> f32, bas: impl Fn(f32) -> f32, ca: Color, cb: Color) {
        self.grille(n + 1, 2, |i, j| {
            let x = x0 + (x1 - x0) * i as f32 / n as f32;
            if j == 0 { (vec2(x, haut(x)), ca) } else { (vec2(x, bas(x)), cb) }
        });
    }
}

/// Un détail de forme quelconque : comme `creux`, mais sans trait et absent de la silhouette.
fn pan(p: &Plume, v: &[(f32, f32)], haut: Color, bas: Color) {
    if matches!(p.mode, Mode::Peint(_)) { creux(&p.trait_de(0.0), &lisse(v), haut, bas); }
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

/// Le point d'une ligne à la fraction `k` de ses points, décalé de `d` vers sa gauche.
fn sur(q: &[Vec2], k: f32, d: f32) -> Vec2 {
    let v = k.clamp(0.0, 1.0) * (q.len() - 1) as f32;
    let i = (v as usize).min(q.len() - 2);
    q[i].lerp(q[i + 1], v - i as f32) + (q[i + 1] - q[i]).normalize_or_zero().perp() * d
}

/// Une épaisseur nulle aux deux bouts : un pli, un reflet, une plume.
fn fuseau(e: f32) -> impl Fn(f32) -> f32 {
    move |k| 0.4 + e * (k * PI).sin()
}

/// Un mélange de couleurs, transparence comprise.
fn mix4(a: Color, b: Color, k: f32) -> Color {
    Color { a: a.a + (b.a - a.a) * k, ..mix(a, b, k) }
}

// ----- Le décor -----

const HORIZON: f32 = 380.0;
/// Le soleil, à demi couché.
const SOLEIL: Vec2 = vec2(396.0, 366.0);

fn ciel(p: &Plume, t: f32, fete: f32) {
    degrade(p, 0.0, L, &[(0.0, 0xCFA3CC), (70.0, 0xE6B2C2), (190.0, 0xF8C8B0), (300.0, 0xFFDFA6), (HORIZON + 4.0, 0xFFEBBE)]);
    lot(p, |l| {
        // De grands bandeaux, comme des pans de soie : le bord du haut est net, le bas se fond.
        for (k, (y, a, h, c, f)) in [(34.0f32, 12.0f32, 90.0f32, 0xF0BBCAu32, 0.75f32), (92.0, 16.0, 90.0, 0xFACBB8, 0.7), (158.0, 13.0, 84.0, 0xFFDDB0, 0.7), (222.0, 11.0, 80.0, 0xFFE7B4, 0.75), (284.0, 8.0, 70.0, 0xFFF0C8, 0.7)].into_iter().enumerate() {
            let k = k as f32;
            let g = move |x: f32| y + a * (x * 0.0088 + k * 2.1 + t * 0.05).sin() + a * 0.4 * (x * 0.021 - k * 1.3 - t * 0.04).sin();
            l.nappe(0.0, L, 26, g, move |x| g(x) + h, voile(c, f), voile(c, 0.0));
        }
        // Les rayons, à peine visibles ; la surprise les éclaire.
        for k in 0..8 {
            let a = -PI * (0.07 + 0.124 * k as f32) + 0.03 * (t * 0.15 + k as f32 * 2.0).sin();
            let (e, r) = (0.04 + 0.03 * des(k, 11), 300.0 + 150.0 * des(k, 12));
            let c = 0.26 + 0.16 * fete + 0.07 * (t * 0.3 + k as f32 * 1.7).sin();
            l.grille(2, 2, |i, j| (SOLEIL + Vec2::from_angle(a + e * (2.0 * j as f32 - 1.0)) * if i == 0 { 96.0 } else { r }, voile(0xFFF6D2, if i == 0 { c } else { 0.0 })));
        }
    });
    lueur(p, SOLEIL.x, SOLEIL.y, 300.0, 230.0, voile(0xFFF3C4, 0.8));
    for (r, a) in [(124.0, 0.26), (106.0, 0.34)] { p.plein(&ellipse(SOLEIL.x, SOLEIL.y, r, r, 0.0, 44), voile(0xFFF6D6, a), voile(0xFFF6D6, a)); }
    p.plein(&ellipse(SOLEIL.x, SOLEIL.y, 90.0, 90.0, 0.0, 60), hex(0xFFFCEE), hex(0xFFE9A8));
    lot(p, |l| {
        // De longs nuages plats, dorés par-dessous.
        for (k, (x, y, w, h)) in [(96.0f32, 66.0f32, 96.0f32, 14.0f32), (250.0, 98.0, 120.0, 15.0), (420.0, 48.0, 130.0, 16.0), (330.0, 172.0, 74.0, 8.0), (470.0, 146.0, 90.0, 10.0), (20.0, 124.0, 80.0, 9.0), (610.0, 214.0, 90.0, 8.0), (300.0, 250.0, 84.0, 6.0), (470.0, 278.0, 96.0, 6.0), (20.0, 300.0, 90.0, 6.0)].into_iter().enumerate() {
            let x = x + (8.0 + h * 0.6) * (t * 0.06 + k as f32 * 1.9).sin();
            let s = if k % 3 == 1 { -1.0 } else { 1.0 };
            let q = [(-1.0f32, 0.1f32), (-0.62, -0.28), (-0.4, -0.34), (-0.28, -0.74), (-0.02, -1.0), (0.2, -0.72), (0.34, -0.36), (0.62, -0.26), (1.0, 0.1), (0.5, 0.42), (-0.2, 0.5)].map(|(a, b)| (x + s * a * w, y + b * h));
            l.plein(&lisse(&q), voile(0xFFF1EA, 0.66), voile(0xFFD9A8, 0.85));
        }
        // Quelques oiseaux, très haut.
        for (k, (x, y)) in [(336.0f32, 122.0f32), (356.0, 112.0), (378.0, 120.0), (404.0, 108.0), (392.0, 134.0)].into_iter().enumerate() {
            let (x, y, b) = (x + 14.0 * (t * 0.09).sin(), y + 3.0 * (t * 0.23 + k as f32).sin(), 2.6 * (t * 1.9 + k as f32 * 1.4).sin());
            l.fil(&courbe(&[(x - 8.0, y - 3.0 - b), (x - 3.6, y - 3.4 - b * 0.4), (x, y), (x + 3.6, y - 3.4 - b * 0.4), (x + 8.0, y - 3.0 - b)]), fuseau(1.8), voile(0x9A6A82, 0.75));
        }
    });
}

/// Un acacia en parasol : le tronc qui s'ouvre, ses plateaux de feuilles, et son ombre qui fuit le soleil.
fn acacia(l: &mut Lot, x: f32, y: f32, h: f32, s: f32, [tronc, haut, bas]: [u32; 3]) {
    let v = |a: f32, b: f32| (x + s * a * h, y - b * h);
    let d = (x - SOLEIL.x) * 0.0022;
    l.grille(2, 2, |i, j| (vec2(x + h * (d * i as f32 + (0.05 + 0.3 * i as f32) * (2.0 * j as f32 - 1.0)), y + h * 0.62 * i as f32), voile(0x9C6A78, 0.32 * (1.0 - i as f32))));
    for (q, e) in [(&[v(0.0, -0.03), v(0.02, 0.3), v(-0.05, 0.52), v(-0.2, 0.78)][..], 0.1), (&[v(0.0, 0.34), v(0.12, 0.56), v(0.3, 0.76)], 0.065), (&[v(-0.04, 0.5), v(0.02, 0.68), v(0.06, 0.86)], 0.045)] {
        l.fil(&courbe(q), |k| e * h * (1.0 - 0.6 * k), hex(tronc));
    }
    for (a, b, w, e) in [(0.3, 0.76, 0.44, 0.13), (-0.26, 0.8, 0.5, 0.15), (0.06, 0.92, 0.56, 0.17)] {
        let q = [(-1.0, 0.1), (-0.74, -0.5), (-0.4, -0.72), (-0.1, -1.0), (0.24, -0.84), (0.5, -0.62), (0.82, -0.42), (1.0, 0.12), (0.6, 0.34), (0.2, 0.2), (-0.2, 0.36), (-0.62, 0.22)].map(|(u, w2): (f32, f32)| v(a + u * w, b - w2 * e));
        l.plein(&lisse(&q), hex(haut), hex(bas));
    }
}

fn lointain(p: &Plume, t: f32) {
    lot(p, |l| {
        // La montagne plate, et sa petite sœur : des ravines d'ombre et de jour.
        for (x, y, w, h, c, d) in [(560.0f32, 383.0f32, 130.0f32, 46.0f32, 0xDDB4C0u32, 0xF6D0B4u32), (640.0, 383.0, 90.0, 66.0, 0xD0A6BE, 0xF3CAB4), (150.0, 384.0, 214.0, 88.0, 0xC79CBE, 0xF2C6B6)] {
            let q = [(-1.0, 0.0), (-0.78, 0.22), (-0.62, 0.5), (-0.56, 0.86), (-0.5, 0.95), (-0.2, 1.0), (0.12, 0.96), (0.42, 1.0), (0.52, 0.88), (0.58, 0.52), (0.74, 0.24), (1.0, 0.0)].map(|(a, b): (f32, f32)| vec2(x + a * w, y - b * h));
            l.plein(&q, hex(c), hex(d));
            for k in 0..9 {
                let a = -0.52 + 0.125 * k as f32 + 0.03 * des(k, 21);
                let b = a + 0.05 + 0.1 * (a + 0.02);
                l.plein(&[(a, 0.84), (a + 0.04, 0.88), (b + 0.05, 0.3), (b - 0.02, 0.18)].map(|(a, b)| vec2(x + a * w, y - b * h)), voile(if k % 3 == 1 { 0xFFE2CC } else { 0xA97BAC }, 0.34), voile(0xF2C6B6, 0.0));
            }
        }
        for (x, h, s) in [(62.0, 24.0, -1.0), (268.0, 22.0, -1.0), (352.0, 22.0, 1.0), (604.0, 26.0, 1.0), (520.0, 20.0, 1.0)] { acacia(l, x, HORIZON + 3.0, h, s, [0xCFA09A, 0xD9B49A, 0xCDA596]); }
        // La brume de chaleur, qui ondule au ras du sol.
        l.nappe(0.0, L, 12, |_| 336.0, |_| HORIZON + 6.0, voile(0xFFF2CE, 0.0), voile(0xFFF2CE, 0.72));
        for k in 0..7 {
            let (x, y) = (60.0 + 92.0 * k as f32 + 10.0 * (t * 0.3 + k as f32).sin(), 370.0 + 6.0 * des(k, 31));
            let (w, a) = (40.0 + 26.0 * des(k, 32), 0.4 + 0.2 * (t * 0.7 + k as f32 * 2.3).sin());
            l.plein(&ellipse(x, y, w, 1.7, 0.0, 10), voile(0xFFFBE8, a), voile(0xFFFBE8, a));
        }
    });
}

/// Les vagues de la plaine, du fond vers l'avant : hauteur, ampleur, couleurs de la crête et du creux.
const VAGUES: [(f32, f32, u32, u32); 6] = [
    (380.0, 0.6, 0xFCE8B4, 0xF7D89C), (400.0, 2.6, 0xF8DEA4, 0xEFCC8C), (438.0, 5.0, 0xF4D596, 0xE9C27C),
    (500.0, 7.0, 0xF0CD8C, 0xE4B876), (590.0, 8.0, 0xEEC888, 0xE1B074), (704.0, 7.0, 0xEAC084, 0xD69F6C),
];

fn crete(k: usize, x: f32) -> f32 {
    let (y, a, ..) = VAGUES[k];
    y + a * (x * 0.0094 + k as f32 * 1.9).sin() + a * 0.45 * (x * 0.024 + k as f32 * 4.1).sin()
}

fn plaine(p: &Plume, t: f32) {
    lot(p, |l| for (k, &(.., a, b)) in VAGUES.iter().enumerate() {
        l.nappe(0.0, L, 26, |x| crete(k, x), |_| VAGUES.get(k + 1).map_or(H, |v| v.0 + 16.0), hex(a), hex(b));
        // Le jour rase la crête.
        l.nappe(0.0, L, 26, |x| crete(k, x), |x| crete(k, x) + 5.0 + 2.0 * k as f32, voile(0xFFF4CC, 0.55), voile(0xFFF4CC, 0.0));
    });
    // La lumière au pied du soleil, l'herbe encore verte dans les creux, l'ombre des nuages.
    for (x, y, w, h, c, a) in [(396.0, 392.0, 250.0, 26.0, 0xFFF8D8, 0.8), (90.0, 432.0, 170.0, 13.0, 0xAFB468, 0.6), (430.0, 424.0, 130.0, 9.0, 0xB9BA74, 0.55), (590.0, 474.0, 120.0, 15.0, 0xA6B068, 0.65), (300.0, 634.0, 190.0, 24.0, 0xA9B06A, 0.6), (50.0, 652.0, 130.0, 20.0, 0xA5AC66, 0.6), (420.0, 540.0, 120.0, 18.0, 0xB4B46C, 0.4), (210.0, 748.0, 180.0, 26.0, 0xB4AC6C, 0.45), (150.0, 490.0, 190.0, 14.0, 0xB07A88, 0.22), (420.0, 716.0, 150.0, 18.0, 0xB07A88, 0.2)] {
        lueur(p, x + 5.0 * (t * 0.05 + x).sin(), y, w, h, voile(c, a));
    }
    // La piste de terre rouge : elle vient de la gauche, tourne, et file vers le soleil.
    let pres = crate::plume::courbe(&[(-12.0, 648.0), (70.0, 640.0), (166.0, 616.0), (228.0, 574.0), (258.0, 516.0), (284.0, 462.0), (322.0, 418.0), (346.0, 384.0)]);
    let loin = crate::plume::courbe(&[(-12.0, 562.0), (50.0, 556.0), (120.0, 540.0), (178.0, 510.0), (218.0, 472.0), (258.0, 436.0), (312.0, 406.0), (342.0, 384.0)]);
    lot(p, |l| {
        let n = pres.len();
        l.grille(n, 9, |i, j| {
            let c = [0xE8AE86u32, 0xE4A27C, 0xD68C6C, 0xE2A07A, 0xEAB08A, 0xE2A07A, 0xD2886A, 0xE09C78, 0xE6AA82][j];
            (loin[i].lerp(pres[i], j as f32 / 8.0), Color { a: if j % 8 == 0 { 0.0 } else { 1.0 }, ..mix(hex(c), hex(0xF8DCA6), 0.12 + 0.6 * i as f32 / (n - 1) as f32) })
        });
        // Des traces de pattes la traversent et vont boire.
        for k in 0..13 {
            let (x, y) = (60.0 + 29.0 * k as f32, 668.0 - 1.5 * k as f32 + if k % 2 == 0 { -5.0 } else { 5.0 } + 6.0 * (k as f32 * 0.6).sin());
            for (dx, dy, r) in [(0.0, 0.0, 3.6), (5.0, -2.8, 1.5), (6.4, 0.2, 1.5), (5.0, 3.0, 1.5)] { l.plein(&ellipse(x + dx, y + dy, r, r * 0.72, 0.0, 8), voile(0xB07452, 0.5), voile(0xB07452, 0.38)); }
        }
        for k in 0..18 {
            let i = (des(k, 41) * (n as f32 * 0.7)) as usize;
            let (q, r) = (loin[i].lerp(pres[i], 0.12 + 0.76 * des(k, 42)), 1.4 + 2.2 * des(k, 43));
            l.plein(&ellipse(q.x, q.y, r * 1.4, r, 0.0, 7), hex(0xF6D2B0), hex(0xBE7E64));
        }
    });
}

/// Le bord gauche de l'eau à la hauteur `y` : la mare sort du cadre à droite.
fn berge(y: f32) -> f32 {
    let k = ((y - 500.0) / 160.0).clamp(0.0, 1.0);
    if y < 500.0 { 2.0 * L } else { 640.0 - 190.0 * k.powf(0.42) + 9.0 * (y * 0.045).sin() + 0.1 * (y - 720.0).max(0.0) }
}

fn mare(p: &Plume, t: f32) {
    // La rive : la terre rouge, puis la boue sombre, d'épaisseur inégale ; l'eau, où descend le ciel.
    lot(p, |l| {
        let rang = |i: usize| 500.5 + 300.0 * (i as f32 / 40.0).powf(1.5);
        l.grille(41, 9, |i, j| {
            let y = rang(i);
            let (b, e) = (berge(y), 0.5 + 0.5 * i as f32 / 40.0 + 0.24 * (y * 0.071).sin());
            let (x, c) = [(b - 40.0 * e, voile(0xE4B084, 0.0)), (b - 20.0 * e, hex(0xE2A880)), (b - 7.0 * e, hex(0xC78C70)), (b - 1.6, hex(0xA87470)), (b + 1.6, hex(0xF7DDC6)), (b + 5.0, hex(0xE9C6B4)), (b + 26.0, hex(0xE9C6B4)), (b + 80.0, hex(0xE9C6B4)), (L + 40.0, hex(0xE9C6B4))][j];
            let k = ((y - 500.0) / 290.0).powf(0.8);
            let eau = if k < 0.5 { mele(0xFFE2B4, 0xEBBFC6, k * 2.0) } else { mele(0xEBBFC6, 0x86C3CC, k * 2.0 - 1.0) };
            (vec2(x.min(L + 40.0), y - if j < 4 { (4 - j) as f32 * 1.4 } else { 0.0 }), if j < 5 { c } else { mix(eau, hex(0x7FA9B4), if j == 5 { 0.35 } else if j == 6 { 0.12 } else { 0.0 }) })
        });
    });
    for (x, y, w, h, c, a) in [(604.0, 540.0, 76.0, 24.0, 0xFFF8DC, 0.85), (566.0, 700.0, 100.0, 36.0, 0xC6E6DC, 0.45)] { lueur(p, x, y, w, h, voile(c, a)); }
    lot(p, |l| {
        for k in 0..40 {
            let y = 514.0 + 282.0 * des(k, 51);
            let u = (y - 514.0) / 282.0;
            let w = (6.0 + 20.0 * des(k, 53)) * (0.5 + 0.8 * u);
            let x = berge(y) + w + 8.0 + (L - berge(y)) * des(k, 52) + 7.0 * (t * 0.5 + k as f32 * 1.7).sin();
            let a = 0.45 + 0.35 * (t * 0.8 + k as f32 * 2.4).sin();
            let c = if k % 4 == 0 { 0xFFFFFF } else if u < 0.45 { 0xFFF6D8 } else { 0xE6F6F0 };
            l.fil(&[vec2(x - w, y), vec2(x - w * 0.4, y + 1.0), vec2(x + w * 0.3, y - 0.8), vec2(x + w, y)], fuseau(2.4), voile(c, a));
        }
        // Des feuilles de nénuphar, une fleur.
        for (x, y, r) in [(500.0, 652.0, 13.0), (524.0, 664.0, 10.0), (512.0, 638.0, 8.0), (630.0, 662.0, 13.0), (612.0, 674.0, 9.0), (636.0, 588.0, 9.0)] {
            let y = y + 0.8 * (t * 0.9 + x).sin();
            l.plein(&ellipse(x, y + 1.6, r, r * 0.42, 0.0, 14), voile(0x5E8F96, 0.45), voile(0x5E8F96, 0.45));
            l.plein(&(0..13).map(|i| vec2(x, y) + Vec2::from_angle(0.5 + i as f32 * 0.46) * vec2(r, r * 0.42)).collect::<Vec<_>>(), hex(0xD2DCA2), hex(0x9DB884));
        }
        for k in 0..5 {
            let a = -PI * (0.14 + 0.18 * k as f32);
            l.plein(&ellipse(502.0 + 4.0 * a.cos(), 648.0 + 3.6 * a.sin(), 5.0, 2.2, a, 8), hex(0xFFEFF2), hex(0xF5B8C6));
        }
    });
}

/// Une touffe d'herbe : `n` brins en éventail, que le vent couche un peu.
fn touffe(l: &mut Lot, x: f32, y: f32, h: f32, n: u32, t: f32, c: u32, d: u32) {
    for k in 0..n {
        let u = (k as f32 + 0.5) / n as f32 - 0.5;
        let hh = h * (0.62 + 0.38 * des(k, x as u32 + 7));
        let b = vec2(x + u * h * 1.2 + h * 0.1 * (t * 0.9 + x * 0.013 + u).sin(), y - hh * (1.0 - 0.7 * u * u));
        l.brin(vec2(x + u * h * 0.34, y), b, h * 0.13 + 0.7, hex(c), hex(d));
    }
}

/// De hautes graminées, courbées sous leur épi ; `s` : de quel côté elles penchent.
fn epis(l: &mut Lot, x: f32, y: f32, h: f32, n: u32, s: f32, t: f32, [c, d]: [u32; 2]) {
    for k in 0..n {
        let (u, v) = (des(k, x.abs() as u32 + 201), des(k, x.abs() as u32 + 203));
        let (x0, hh) = (x + (u - 0.5) * h * 0.7, h * (0.55 + 0.45 * v));
        let b = hh * (0.16 + 0.22 * u) * s + hh * 0.05 * (t * 0.8 + u * 4.0 + x * 0.02).sin();
        let y = y + h * 0.12 * (des(k, x.abs() as u32 + 207) - 0.5);
        let q = [vec2(x0, y), vec2(x0 + b * 0.16, y - hh * 0.4), vec2(x0 + b * 0.5, y - hh * 0.76), vec2(x0 + b, y - hh)];
        l.fil(&q, |k| (0.6 + 4.0 * k).min(2.4) - 1.2 * k, mix(hex(c), hex(d), v));
        if k % 3 != 2 {
            let a = (q[3] - q[2]).to_angle();
            l.plein(&ellipse(q[3].x, q[3].y, h * 0.1 + 2.0, h * 0.024 + 1.2, a, 10), mix(hex(d), WHITE, 0.25), hex(d));
        }
    }
}

fn herbes(p: &Plume, t: f32) {
    // Au milieu de la plaine : des acacias, des termitières.
    lot(p, |l| {
        for (x, y, h, s) in [(22.0, 398.0, 62.0, 1.0), (236.0, 396.0, 52.0, -1.0), (464.0, 398.0, 74.0, 1.0), (644.0, 402.0, 66.0, -1.0)] { acacia(l, x, y, h, s, [0xB98C84, 0xC9BE86, 0xAFA27C]); }
        for (x, y, h) in [(222.0, 452.0, 38.0), (484.0, 440.0, 28.0), (20.0, 446.0, 26.0)] {
            l.grille(2, 2, |i, j| (vec2(x + h * (0.34 + 0.1 * i as f32) * (2.0 * j as f32 - 1.0), y - 2.0 + h * 0.6 * i as f32), voile(0x9C6A78, 0.3 * (1.0 - i as f32))));
            for (dx, w, k) in [(-0.26, 0.17, 0.62), (0.24, 0.18, 0.5), (0.0, 0.24, 1.0)] {
                l.plein(&lisse(&[(x + h * (dx - w), y), (x + h * (dx - w * 0.86), y - h * k * 0.44), (x + h * (dx - w * 0.44), y - h * k * 0.94), (x + h * (dx + w * 0.4), y - h * k * 0.96), (x + h * (dx + w * 0.88), y - h * k * 0.4), (x + h * (dx + w), y)]), hex(0xF0BE9C), hex(0xCE9276));
            }
        }
        // L'herbe rase des crêtes, serrée par endroits, puis les touffes, de plus en plus hautes vers l'avant.
        for k in 1..6 {
            for i in 0..[0, 190, 170, 150, 130, 110][k] {
                let x = L * des(i, 60 + k as u32);
                let dense = 0.5 + 0.5 * (x * 0.031 + k as f32 * 2.0).sin();
                let (y, h) = (crete(k, x) + 1.5 + 5.0 * des(i, 50 + k as u32), (3.0 + 2.2 * k as f32) * (0.4 + 0.5 * des(i, 70 + k as u32) + 0.5 * dense));
                if x < berge(y + 8.0) - 16.0 {
                    l.brin(vec2(x, y), vec2(x + h * (0.24 + 0.14 * (t * 0.9 + x * 0.02).sin()), y - h), 1.4 + 0.35 * k as f32, hex(VAGUES[k].2), if i % 5 == 0 { hex(0xC9C684) } else { mix(hex(VAGUES[k].2), hex(0xFFF6D4), 0.7) });
                }
            }
        }
        for k in 0..130 {
            let u = des(k, 81).powf(0.8);
            let (x, y, v) = (des(k, 82) * L, 408.0 + 388.0 * u, des(k, 83));
            // Rien sur la piste ni dans l'eau.
            let piste = y < 654.0 && (x - (346.0 - 1.02 * (y - 384.0)).min(250.0)).abs() < 34.0 || x < 230.0 && y > 545.0 && y < 640.0;
            if x < berge(y + 6.0) - 14.0 && !piste {
                let (c, d) = if v < 0.4 { (0xAEB26C, 0xDCDB9C) } else if v < 0.75 { (0xDDB06C, 0xFFEBB4) } else { (0xD0A062, 0xF7D894) };
                touffe(l, x, y, 6.0 + 13.0 * u, 6, t, c, d);
                // Une petite fleur pâle, parfois.
                if k % 5 == 0 && u > 0.3 {
                    (0..5).map(|i| Vec2::from_angle(i as f32 * TAU / 5.0) * 2.5).for_each(|d| l.plein(&ellipse(x + 9.0 + d.x, y - 4.0 + d.y, 2.0, 1.8, 0.0, 6), hex(0xFFF6F0), hex(0xFBD9DC)));
                    l.plein(&ellipse(x + 9.0, y - 4.0, 1.5, 1.5, 0.0, 6), hex(0xF2B45C), hex(0xF2B45C));
                }
            }
        }
        // Les roseaux de la rive.
        for (x, y, h, n, s) in [(640.0, 506.0, 46.0, 9, -1.0), (622.0, 503.0, 30.0, 6, 1.0), (470.0, 640.0, 40.0, 8, -0.6), (452.0, 668.0, 30.0, 6, -1.0)] { epis(l, x, y, h, n, s, t, [0xA6AC6E, 0xD2C48C]); }
    });
}

/// Une gazelle qui bondit : `u` dit où elle en est de son saut (0 au sol, 0,5 en plein vol).
fn gazelle(l: &mut Lot, x: f32, y: f32, g: f32, u: f32, a: f32) {
    let (vol, r) = ((u * PI).sin(), Vec2::from_angle(-0.2 * (u * PI).cos()));
    let v = |a: f32, b: f32| { let q = r.rotate(vec2(a, b + 15.0) * g); (x + q.x, y + q.y - 15.0 * g * (1.0 + vol)) };
    let rond = |q: &[(f32, f32)]| lisse(&q.iter().map(|&(a, b)| v(a, b)).collect::<Vec<_>>());
    let (dos, ventre, fonce, e) = (voile(0xC97F52, a), voile(0xFFF3DE, a), voile(0x84493F, a), 1.0 - 1.5 * vol);
    for (h, c) in [(1.6 + 4.0 * vol, voile(0xA4634A, a)), (0.0, dos)] {
        for (x0, y0, s) in [(13.0f32, -20.0, 1.0f32), (-14.0, -21.0, -1.0)] {
            l.fil(&courbe(&[v(x0, y0), v(x0 + s * (3.4 - 5.4 * e) - h * 0.5, -10.0 - 3.0 * vol), v(x0 + s * (12.0 - 14.0 * e) - h, -0.4 - 6.0 * vol)]), |k| (6.4 - 5.0 * k.powf(0.4)) * g, c);
        }
    }
    l.plein(&rond(&[(-19.0, -23.0), (-14.0, -27.6), (-2.0, -25.6), (10.0, -27.0), (17.0, -29.0), (20.0, -23.0), (15.0, -16.6), (4.0, -14.6), (-8.0, -16.6), (-16.0, -17.6)]), dos, ventre);
    l.fil(&courbe(&[v(-12.0, -18.6), v(2.0, -17.6), v(15.0, -20.0)]), |k| g * (0.4 + 2.4 * (k * PI).sin()), fonce);
    l.fil(&courbe(&[v(14.0, -22.0), v(19.0, -29.0), v(22.0, -38.0)]), |k| (11.0 - 6.4 * k.powf(0.7)) * g, dos);
    l.plein(&rond(&[(18.6, -39.6), (22.0, -42.6), (26.0, -41.4), (33.0, -36.8), (31.4, -34.6), (25.0, -35.0), (20.0, -36.0)]), dos, ventre);
    l.plein(&ellipse(v(25.0, -39.4).0, v(25.0, -39.4).1, 1.1 * g, 1.2 * g, 0.0, 7), fonce, fonce);
    for d in [0.0, 2.6] { l.fil(&courbe(&[v(22.0 + d, -41.4), v(18.6 + d, -47.0), v(20.6 + d, -53.0), v(19.0 + d, -58.0)]), |k| (2.4 - 1.6 * k) * g, fonce); }
    l.brin(v(20.4, -40.0).into(), v(12.6, -43.6).into(), 4.2 * g, dos, ventre);
    l.brin(v(-17.0, -25.0).into(), v(-25.0, -27.0 - 4.0 * vol).into(), 4.4 * g, ventre, fonce);
}

/// La surprise : le troupeau entre par la gauche et passe, bond après bond, dans la poussière dorée.
fn troupeau(p: &Plume, t: f32, a: f32) {
    for k in 0..6 {
        let x = (90.0 * k as f32 + 60.0 + t * 26.0) % 760.0 - 60.0;
        lueur(p, x - 700.0 * (1.0 - a), 392.0, 78.0, 17.0, voile(0xFFE2A0, 0.62 * a));
    }
    lot(p, |l| for k in 0..11u32 {
        let (y, g) = (396.0 + 9.0 * des(k, 191), 0.94 + 0.24 * des(k, 192));
        let x = (68.0 * k as f32 + 24.0 * des(k, 193) + 30.0 + t * 46.0) % 760.0 - 60.0 - 700.0 * (1.0 - a);
        let u = (t * 0.72 + des(k, 194)).fract();
        for i in 0..4 {
            let w = (u + 0.2 * i as f32).fract();
            l.plein(&ellipse(x - 14.0 - 22.0 * w - 4.0 * i as f32, y - 1.0 - 8.0 * w, 5.0 + 8.0 * w, 3.0 + 4.0 * w, 0.0, 9), voile(0xFFF2CC, 0.55 * a * (1.0 - w)), voile(0xEDBE8A, 0.5 * a * (1.0 - w)));
        }
        gazelle(l, x, y, g, u, a.min(1.0));
    });
}

fn decor(p: &Plume, e: &Etat) {
    let (t, fete) = (e.heure(), e.surprise());
    ciel(p, t, fete);
    lointain(p, t);
    plaine(p, t);
    mare(p, t);
    herbes(p, t);
    if fete > 0.0 { troupeau(p, t, fete); }
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    lot(p, |l| {
        // En haut à gauche, un acacia tout proche penche ses plateaux de feuilles.
        let b = 2.0 * (t * 0.5).sin();
        for (v, w) in [(&[(-10.0, 74.0), (30.0, 48.0 + b * 0.3), (84.0, 34.0 + b * 0.6), (150.0, 32.0 + b)][..], 9.0), (&[(26.0, 50.0 + b * 0.3), (52.0, 66.0 + b * 0.6), (92.0, 74.0 + b)], 5.0)] {
            l.fil(&courbe(v), |k| w * (1.0 - 0.7 * k), hex(0xB48C90));
        }
        for (k, (x, y, w, h)) in [(-6.0f32, 34.0f32, 56.0f32, 22.0f32), (64.0, 18.0, 62.0, 20.0), (140.0, 24.0, 56.0, 15.0), (92.0, 70.0, 38.0, 11.0), (10.0, 72.0, 34.0, 12.0)].into_iter().enumerate() {
            let y = y + b * (x * 0.008);
            l.plein(&epure(bosses(x, y, w, h, 11, 0.16, k as f32)), hex(0xD0CC9E), hex(0xB2B08A));
            for i in 0..22 {
                let (u, v) = (des(i, 210 + k as u32) * TAU, des(i, 220 + k as u32).sqrt());
                l.plein(&ellipse(x + u.cos() * w * v, y + u.sin() * h * v, 5.0, 2.0, 0.4 * u.sin(), 6), hex(if v < 0.7 { 0xE4E0B2 } else { 0xC2C096 }), hex(0xB2B08A));
            }
        }
        // Aux coins du bas, deux rochers de grès et de hautes herbes dorées.
        for (x, s) in [(652.0, -1.0), (-4.0, 0.7)] {
            let v = |q: &[(f32, f32)]| lisse(&q.iter().map(|&(a, b)| (x + s * a, 806.0 + b)).collect::<Vec<_>>());
            l.plein(&v(&[(-10.0, 0.0), (-10.0, -30.0), (4.0, -36.0), (22.0, -32.0), (34.0, -22.0), (48.0, -17.0), (58.0, 0.0)]), hex(0xF0CDB2), hex(0xC58E78));
            l.plein(&v(&[(-8.0, -28.0), (4.0, -34.0), (21.0, -30.0), (32.0, -21.0), (14.0, -23.0)]), voile(0xFFF0DA, 0.9), voile(0xFFF0DA, 0.35));
        }
        for (x, y, h, n, s) in [(0.0, 806.0, 74.0, 13, 0.4), (34.0, 806.0, 34.0, 9, 1.0), (650.0, 806.0, 62.0, 13, -0.4), (604.0, 806.0, 34.0, 9, -1.0), (560.0, 806.0, 22.0, 6, 1.0), (300.0, 808.0, 24.0, 7, 0.6), (190.0, 808.0, 22.0, 6, -0.8)] {
            epis(l, x, y, h, n, s, t, [0xCB9A5C, 0xFFE3A0]);
            touffe(l, x, y, h * 0.6, 9, t, 0xC4965A, 0xF8D890);
        }
        // Des graines dorées, qui dérivent.
        for k in 0..20 {
            let (x, y) = ((des(k, 231) * 700.0 + t * (5.0 + 6.0 * des(k, 232))) % 700.0 - 26.0, 330.0 + 440.0 * des(k, 233) + 9.0 * (t * 0.5 + k as f32).sin());
            let (r, a) = (1.2 + 1.5 * des(k, 234), 0.5 + 0.4 * (t * 0.9 + k as f32 * 2.1).sin());
            l.plein(&ellipse(x, y, r, r, 0.0, 8), voile(0xFFF8DC, a), voile(0xFFF0C0, a));
        }
    });
}

// ----- Les objets -----

/// Un bouquet de feuilles du baobab : une masse bosselée, éclairée d'en haut.
fn bouquet(p: &Plume, x: f32, y: f32, l: f32, h: f32, k: u32, fond: bool) {
    let (a, b) = if fond { (0xA9B669, 0x7A8F50) } else { (0xD3DB86, 0x8FA656) };
    p.forme(&epure(bosses(x, y, l, h, 8, 0.17, k as f32)), hex(a), hex(b));
    lot(p, |z| {
        if !fond { z.plein(&epure(bosses(x - l * 0.16, y - h * 0.28, l * 0.6, h * 0.5, 6, 0.14, k as f32 + 1.0)), voile(0xF0F0AE, 0.8), voile(0xF0F0AE, 0.12)); }
        for i in 0..9 {
            let (u, v) = (des(i, 100 + k) * TAU, des(i, 120 + k).sqrt() * 0.68);
            let (m, d) = (vec2(x + u.cos() * l * v, y + u.sin() * h * v), 0.4 + 2.2 * des(i, 140 + k));
            z.plein(&ellipse(m.x, m.y, 3.8, 1.7, d, 8), hex(if i % 3 == 0 { 0xEEF0B4 } else { 0x7C9450 }), hex(if i % 3 == 0 { 0xD8DE8E } else { 0x7C9450 }));
        }
    });
}

fn baobab(p: &Plume, vie: Option<f32>) {
    let vent = |k: f32| 2.6 * onde(vie, 4.6, k);
    // Le feuillage du fond.
    for (k, (x, y, l, h)) in [(-62.0f32, -190.0f32, 25.0f32, 15.0f32), (-18.0, -226.0, 27.0, 17.0), (38.0, -218.0, 27.0, 16.0), (74.0, -188.0, 24.0, 14.0)].into_iter().enumerate() {
        bouquet(p, x + vent(k as f32 + 2.0), y, l, h, k as u32, true);
    }
    // Le tronc et ses branches, comme des racines plantées dans le ciel.
    let (c, d) = (hex(0xDDB3A2), hex(0xA2736E));
    soude(p, |q| {
        for (v, l) in [
            (&[(-30.0, -140.0), (-50.0, -170.0), (-78.0, -184.0), (-90.0, -202.0)][..], 26.0),
            (&[(-14.0, -146.0), (-26.0, -188.0), (-42.0, -212.0), (-46.0, -230.0)], 23.0),
            (&[(6.0, -146.0), (12.0, -190.0), (4.0, -222.0), (12.0, -240.0)], 23.0),
            (&[(22.0, -146.0), (40.0, -186.0), (58.0, -206.0), (62.0, -224.0)], 23.0),
            (&[(32.0, -138.0), (58.0, -166.0), (82.0, -178.0), (92.0, -198.0)], 25.0),
        ] {
            membre(q, &courbe(v), |k| l * (1.0 - 0.68 * k), c, hex(0xC69C90));
        }
        q.forme(&lisse(&[(-74.0, 1.0), (-56.0, -12.0), (-51.0, -44.0), (-55.0, -90.0), (-47.0, -130.0), (-36.0, -158.0), (0.0, -166.0), (36.0, -158.0), (47.0, -130.0), (55.0, -90.0), (51.0, -44.0), (57.0, -12.0), (76.0, 1.0), (40.0, 3.0), (12.0, -2.0), (-16.0, 4.0), (-46.0, 1.0)]), c, d);
    });
    // L'écorce : l'ombre à droite, le jour à gauche, et de longs plis.
    pan(p, &[(20.0, -160.0), (36.0, -154.0), (45.0, -130.0), (53.0, -90.0), (49.0, -44.0), (55.0, -11.0), (66.0, -2.0), (40.0, 0.0), (26.0, -8.0), (28.0, -50.0), (34.0, -96.0), (28.0, -134.0)], voile(0x7A4A5C, 0.3), voile(0x7A4A5C, 0.36));
    pan(p, &[(-34.0, -152.0), (-24.0, -150.0), (-34.0, -124.0), (-42.0, -88.0), (-39.0, -46.0), (-44.0, -46.0), (-50.0, -90.0), (-44.0, -128.0)], voile(0xFFE9DC, 0.75), voile(0xFFE9DC, 0.3));
    lot(p, |l| {
        for (k, (x, a, b)) in [(-40.0f32, -40.0f32, -4.0f32), (-30.0, -134.0, -14.0), (-17.0, -150.0, -92.0), (-19.0, -66.0, -4.0), (-5.0, -154.0, -112.0), (-3.0, -44.0, -6.0), (12.0, -36.0, -6.0), (10.0, -152.0, -112.0), (27.0, -146.0, -88.0), (31.0, -66.0, -6.0), (42.0, -112.0, -30.0)].into_iter().enumerate() {
            let v: Vec<Vec2> = (0..8).map(|i| a + (b - a) * i as f32 / 7.0).map(|y| vec2(x * (1.0 + 0.24 * (y / 11.0).exp()) + 1.8 * (y * 0.07 + k as f32).sin(), y)).collect();
            l.fil(&v, fuseau(2.8), hex(0x8E5F60));
            l.fil(&v.iter().map(|v| *v + vec2(2.6, 0.0)).collect::<Vec<_>>(), fuseau(1.4), voile(0xFFE6DA, 0.5));
        }
        for (x, y, w) in [(-45.0, -66.0, 9.0), (-46.0, -104.0, 10.0), (38.0, -78.0, 9.0), (-38.0, -28.0, 9.0), (14.0, -128.0, 9.0), (-12.0, -80.0, 7.0)] {
            l.fil(&courbe(&[(x - w * 0.5, y), (x, y + 2.4), (x + w * 0.5, y)]), fuseau(2.0), hex(0x9A6A68));
        }
    });
    // Le creux, où brillent deux yeux ; de temps en temps, un petit singe vient voir.
    p.trait_de(3.8).forme(&lisse(&[(8.0, -104.0), (22.0, -95.0), (26.0, -74.0), (18.0, -55.0), (5.0, -50.0), (-9.0, -57.0), (-13.0, -76.0), (-6.0, -96.0)]), hex(0x5E3A44), hex(0x7C4F52));
    let k = geste(vie, 7.4, 4.2, 1.6).powf(0.35);
    if k < 0.3 {
        for x in [2.0, 12.0] { p.rond(x, -76.0, 2.2, voile(0xFFE9A8, 1.0 - k * 3.3)); }
    } else {
        let q = p.plie(vec2(7.0, -72.0), 0.09 * onde(vie, 2.1, 0.0), 1.12 * k, 1.12 * k).va(7.0 + 1.5 * onde(vie, 3.1, 0.0), -74.0).trait_de(3.2);
        for s in [-1.0f32, 1.0] { q.forme(&ellipse(s * 15.0, -2.0, 5.6, 6.4, 0.0, 16), hex(0xF3C4A6), hex(0xDDA088)); }
        q.forme(&ellipse(0.0, 0.0, 15.0, 15.0, 0.0, 26), hex(0xC9B28E), hex(0x9C8468));
        q.plein(&lisse(&[(0.0, -7.0), (7.0, -10.0), (12.0, -3.0), (9.0, 6.0), (6.0, 12.0), (-6.0, 12.0), (-9.0, 6.0), (-12.0, -3.0), (-7.0, -10.0)]), hex(0xFFE3CC), hex(0xF6C9AE));
        for x in [-5.0, 5.0] { oeil(&q, x, -1.0, 2.7, 1.0, vie, 2.7); }
        sourire(&q, 0.0, 6.0, 4.0, 2.0);
    }
    // Les fruits, au bout de leur fil, puis le feuillage de devant.
    for (k, (x, y, h)) in [(-70.0f32, -180.0f32, 20.0f32), (-30.0, -204.0, 18.0), (72.0, -172.0, 20.0), (32.0, -200.0, 16.0)].into_iter().enumerate() {
        let q = p.plie(vec2(x, y), 0.12 * onde(vie, 2.4, k as f32 * 1.7), 1.0, 1.0).trait_de(3.0);
        q.crayon(&poly(&[(x, y), (x, y + h)]), 2.8);
        q.forme(&ellipse(x, y + h + 6.0, 5.4, 8.4, 0.0, 16), hex(0xF1D79A), hex(0xC49A5C));
    }
    for (k, (x, y, l, h)) in [(-86.0f32, -208.0f32, 27.0f32, 16.0f32), (-48.0, -238.0, 30.0, 18.0), (92.0, -204.0, 23.0, 15.0), (60.0, -234.0, 28.0, 17.0), (8.0, -250.0, 31.0, 19.0)].into_iter().enumerate() {
        bouquet(p, x + vent(k as f32), y, l, h, 5 + k as u32, false);
    }
}

/// Une patte à sabot : la jambe suit `v`, d'épaisseur `a` en haut, `b` au genou et `c` à la cheville.
fn jambe(p: &Plume, v: &[(f32, f32)], [a, b, c]: [f32; 3], haut: Color, bas: Color) {
    membre(p, &courbe(v), |k| if k < 0.5 { a + (b - a) * (k * 2.0).powf(0.7) } else { b + (c - b) * ((k - 0.5) * 5.0).min(1.0) }, haut, bas);
}

fn sabot(p: &Plume, x: f32, l: f32, h: f32, haut: u32, bas: u32) {
    p.trait_de(3.6).forme(&poly(&[(x - l * 0.44, -h), (x + l * 0.4, -h), (x + l * 0.56, -1.0), (x + l * 0.4, 0.5), (x - l * 0.5, 0.5), (x - l * 0.6, -1.4)]), hex(haut), hex(bas));
    p.crayon(&poly(&[(x - l * 0.06, -h * 0.55), (x - l * 0.1, 0.0)]), 2.0);
}

fn girafe(p: &Plume, vie: Option<f32>) {
    let p = &p.va(8.0, 0.0);
    let (clair, dore, brun) = (hex(0xFFEBB4), hex(0xF6C878), hex(0xC27C48));
    // La queue, puis les pattes du fond.
    let q = p.trait_de(4.0).plie(vec2(56.0, -168.0), 0.12 * onde(vie, 2.2, 0.0), 1.0, 1.0);
    membre(&q, &courbe(&[(54.0, -168.0), (66.0, -156.0), (69.0, -130.0), (66.0, -108.0)]), |k| 7.5 - 2.0 * k, dore, dore);
    q.forme(&lisse(&[(62.0, -110.0), (70.0, -111.0), (74.0, -94.0), (67.0, -78.0), (59.0, -92.0)]), hex(0x9A6248), hex(0x6E4436));
    for (x, d) in [(4.0f32, -2.0f32), (57.0, 6.0)] {
        jambe(p, &[(x, -140.0), (x + d, -76.0), (x + d * 0.4, -8.0)], [24.0, 14.0, 11.5], hex(0xEDBE74), hex(0xE9C48C));
        sabot(p, x + d * 0.4, 16.0, 13.0, 0x8A6154, 0x64443E);
    }
    // Le cou se balance ; tout ce qu'il porte suit sa ligne.
    let b = 7.0 * onde(vie, 4.4, 0.0);
    let cou = crate::plume::courbe(&[(-4.0, -168.0), (-14.0, -218.0), (-21.0 + b * 0.35, -272.0), (-33.0 + b, -336.0)]);
    let l_cou = |k: f32| 58.0 - 33.0 * k.powf(0.62);
    // La crinière, en brosse derrière le cou.
    let mut brosse: Vec<Vec2> = (0..=16).map(|i| { let k = 0.1 + 0.84 * i as f32 / 16.0; sur(&cou, k, l_cou(k) * 0.5 + if i % 2 == 0 { 5.0 } else { 10.0 }) }).collect();
    brosse.extend([sur(&cou, 0.94, 0.0), sur(&cou, 0.5, 0.0), sur(&cou, 0.1, 0.0)]);
    creux(&p.trait_de(3.8), &brosse, hex(0xD08A58), hex(0xAC6A48));
    let tete = |p: &Plume| p.va(b, 0.0).plie(vec2(-40.0, -340.0), 0.05 * onde(vie, 4.4, -0.7), 1.0, 1.0);
    let t = tete(p);
    for (x, y) in [(-49.0, -386.0), (-34.0, -388.0)] {
        t.trait_de(4.0).tige(&poly(&[(x + 2.0, -362.0), (x, y + 2.0)]), 5.0, dore);
        t.trait_de(4.0).forme(&ellipse(x, y, 6.0, 5.6, 0.0, 16), hex(0xA0684C), hex(0x74463A));
    }
    soude(p, |q| {
        for (x, d) in [(-19.0f32, -4.0f32), (38.0, 3.0)] { jambe(q, &[(x, -140.0), (x + d, -74.0), (x + d * 0.4, -8.0)], [30.0, 16.0, 13.0], hex(0xF7CC7E), hex(0xFFEBC2)); }
        q.forme(&lisse(&[(-26.0, -196.0), (-6.0, -206.0), (18.0, -196.0), (42.0, -182.0), (58.0, -166.0), (61.0, -146.0), (54.0, -126.0), (32.0, -120.0), (4.0, -117.0), (-20.0, -122.0), (-34.0, -140.0), (-35.0, -170.0)]), hex(0xFFE4A2), dore);
        membre(q, &epure(cou.clone()), l_cou, hex(0xFFE0A0), clair);
        tete(q).forme(&lisse(&[(-22.0, -352.0), (-28.0, -366.0), (-44.0, -371.0), (-58.0, -364.0), (-72.0, -350.0), (-86.0, -340.0), (-92.0, -328.0), (-86.0, -317.0), (-70.0, -315.0), (-52.0, -319.0), (-34.0, -324.0), (-22.0, -336.0)]), hex(0xFFF0BE), hex(0xFBD78C));
    });
    // Les taches : des pavés arrondis, qui rapetissent vers la tête et vers les pattes.
    lot(p, |l| {
        let mut pave = |c: Vec2, r: f32, k: u32| {
            let v: Vec<(f32, f32)> = (0..6).map(|i| { let d = Vec2::from_angle(i as f32 * TAU / 6.0 + 0.7 * des(k, 150)) * r * (0.84 + 0.3 * des(k * 7 + i, 151)); (c.x + d.x, c.y + d.y * 1.08) }).collect();
            l.plein(&lisse(&v), hex(0xCF8A52), hex(0xB06C40));
        };
        for (k, (u, v, r)) in [(0.2f32, 0.2f32, 9.4f32), (0.28, -0.24, 8.0), (0.36, 0.22, 8.0), (0.45, -0.2, 7.0), (0.53, 0.22, 6.8), (0.62, -0.18, 6.2), (0.7, 0.22, 5.8), (0.79, -0.16, 5.2), (0.87, 0.24, 4.4)].into_iter().enumerate() {
            pave(sur(&cou, u, l_cou(u) * v), r, k as u32);
        }
        for (k, (x, y, r)) in [(-20.0, -174.0, 8.6), (-1.0, -184.0, 9.0), (-10.0, -156.0, 8.8), (-23.0, -142.0, 7.4), (10.0, -166.0, 9.6), (28.0, -176.0, 8.0), (4.0, -143.0, 8.6), (25.0, -152.0, 9.6), (44.0, -163.0, 8.6), (18.0, -132.0, 6.6), (43.0, -141.0, 8.4), (-10.0, -128.0, 5.6), (32.0, -127.0, 4.6), (-20.0, -116.0, 5.0), (41.0, -114.0, 5.4), (-19.0, -99.0, 3.8), (44.0, -97.0, 4.0)].into_iter().enumerate() {
            pave(vec2(x, y), r, 20 + k as u32);
        }
        l.fil(&courbe(&[(-31.0, -168.0), (-31.0, -148.0), (-24.0, -132.0)]), fuseau(3.4), voile(0xFFFFFF, 0.7));
        l.fil(&courbe(&[(6.0, -119.0), (24.0, -121.0), (46.0, -126.0), (56.0, -138.0)]), fuseau(6.0), voile(0xC07848, 0.4));
        l.fil(&(2..8).map(|i| 0.1 * i as f32).map(|k| sur(&cou, k, -l_cou(k) * 0.38)).collect::<Vec<_>>(), fuseau(3.4), voile(0xFFFFFF, 0.7));
    });
    for (x, d) in [(-19.0f32, -4.0f32), (38.0, 3.0)] {
        sabot(p, x + d * 0.4, 18.0, 14.0, 0x9C6E5C, 0x6E4A42);
        p.crayon(&courbe(&[(x + d - 5.0, -73.0), (x + d, -70.0), (x + d + 5.0, -73.0)]), 2.2);
    }
    // La tête : l'oreille, une branche d'acacia, le museau qui mâche.
    let o = t.plie(vec2(-24.0, -352.0), 0.24 * geste(vie, 3.7, 0.6, 0.0), 1.0, 1.0).trait_de(4.0);
    o.forme(&lisse(&[(-26.0, -358.0), (-14.0, -370.0), (4.0, -374.0), (2.0, -360.0), (-10.0, -350.0), (-22.0, -348.0)]), hex(0xFFE7A8), dore);
    o.plein(&lisse(&[(-18.0, -358.0), (-10.0, -366.0), (-1.0, -369.0), (-3.0, -361.0), (-11.0, -354.0)]), hex(0xF9B9A2), hex(0xEE9E8C));
    let m = 2.2 * onde(vie, 0.9, 0.0);
    let f = t.plie(vec2(-80.0, -318.0), 0.12 * onde(vie, 0.9, 0.8), 1.0, 1.0);
    f.trait_de(3.0).tige(&courbe(&[(-76.0, -318.0), (-82.0, -306.0), (-84.0, -292.0)]), 2.0, hex(0x9DB05A));
    for (x, y, a) in [(-80.0, -309.0, 2.7f32), (-80.0, -308.0, 0.5), (-83.0, -299.0, 2.5), (-83.0, -298.0, 0.7), (-84.0, -293.0, 1.6)] {
        let v = [(0.0, 0.0), (0.4, -0.34), (0.8, -0.26), (1.0, 0.0), (0.8, 0.26), (0.4, 0.34)].map(|(u, w): (f32, f32)| { let q = vec2(x, y) + Vec2::from_angle(a).rotate(vec2(u, w)) * 13.0; (q.x, q.y) });
        f.trait_de(2.8).forme(&lisse(&v), hex(0xC7DB7E), hex(0x88A851));
    }
    t.trait_de(3.8).forme(&lisse(&[(-70.0, -342.0), (-84.0, -343.0), (-94.0, -331.0), (-93.0 + m * 0.5, -319.0), (-84.0 + m, -311.0), (-70.0 + m * 0.6, -313.0), (-63.0, -326.0)]), hex(0xFFF8E4), hex(0xF8DDB4));
    t.plein(&ellipse(-87.0, -332.0, 2.2, 3.0, 0.5, 10), brun, brun);
    t.crayon(&courbe(&[(-90.0 + m * 0.6, -320.0), (-82.0 + m * 0.6, -317.0), (-72.0, -321.0)]), 2.6);
    joue(&t, -58.0, -330.0, 5.6, 0xF79A86);
    oeil(&t, -57.0, -346.0, 5.4, -1.0, vie, 4.1);
    for (x, y, d) in [(-51.8, -347.6, vec2(5.6, -0.8)), (-52.6, -350.4, vec2(5.2, -3.2))] { t.crayon(&[vec2(x, y), vec2(x, y) + d], 2.4); }
}

fn elephant(p: &Plume, vie: Option<f32>) {
    let p = &p.va(-4.0, 0.0);
    let (haut, bas) = (hex(0xCBD0EA), hex(0x959BC8));
    // La queue, les pattes du fond.
    let q = p.trait_de(4.0).plie(vec2(-98.0, -126.0), 0.16 * onde(vie, 2.0, 0.0), 1.0, 1.0);
    membre(&q, &courbe(&[(-94.0, -128.0), (-110.0, -112.0), (-114.0, -88.0), (-110.0, -70.0)]), |k| 9.0 - 4.0 * k, hex(0xB4B9DC), hex(0x9FA5CE));
    q.forme(&lisse(&[(-114.0, -72.0), (-107.0, -73.0), (-104.0, -58.0), (-111.0, -48.0), (-118.0, -58.0)]), hex(0x7C80AC), hex(0x5F618E));
    let pied = |x: f32, l: f32| lisse(&[(x - l, -84.0), (x - l * 0.94, -26.0), (x - l * 1.08, -4.0), (x - l * 0.8, 1.0), (x + l * 0.8, 1.0), (x + l * 1.08, -4.0), (x + l * 0.94, -26.0), (x + l, -84.0)]);
    let ongles = |x: f32, l: f32| {
        for x in [x - 0.6 * l, x, x + 0.6 * l] { p.trait_de(2.2).forme(&lisse(&[(x - 4.4, 0.0), (x - 3.6, -6.0), (x, -7.6), (x + 3.6, -6.0), (x + 4.4, 0.0)]), hex(0xFFF3EA), hex(0xE9D2D4)); }
    };
    for x in [-42.0, 44.0] {
        p.forme(&pied(x, 17.0), hex(0x9EA3CE), hex(0x7F84B4));
        ongles(x + 2.0, 15.0);
    }
    let souffle = |p: &Plume| p.plie(vec2(0.0, -20.0), 0.0, 1.0, 1.0 + 0.01 * onde(vie, 3.6, 0.0));
    // Le corps et les pattes de devant, d'une pièce.
    soude(p, |q| {
        for x in [-76.0, 14.0] { q.forme(&pied(x, 20.0), hex(0xB3B8DE), bas); }
        souffle(q).forme(&lisse(&[(-103.0, -88.0), (-101.0, -124.0), (-80.0, -152.0), (-40.0, -165.0), (6.0, -162.0), (44.0, -150.0), (58.0, -108.0), (48.0, -62.0), (18.0, -48.0), (-36.0, -44.0), (-84.0, -50.0)]), haut, bas);
    });
    let c = souffle(p);
    pan(&c, &[(-96.0, -70.0), (-60.0, -60.0), (-20.0, -60.0), (30.0, -66.0), (44.0, -62.0), (18.0, -50.0), (-36.0, -46.0), (-82.0, -52.0)], voile(0x6E6CA6, 0.04), voile(0x6E6CA6, 0.46));
    pan(&c, &[(-92.0, -122.0), (-74.0, -146.0), (-40.0, -158.0), (-14.0, -159.0), (-40.0, -151.0), (-70.0, -138.0), (-86.0, -116.0)], voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.3));
    c.crayon(&courbe(&[(-56.0, -84.0), (-54.0, -66.0), (-57.0, -52.0)]), 3.0);
    for x in [-76.0, 14.0] {
        ongles(x + 3.0, 18.0);
        for y in [-34.0, -27.0] { p.crayon(&courbe(&[(x - 9.0, y), (x, y + 2.4), (x + 9.0, y)]), 2.0); }
    }
    let h = c.plie(vec2(40.0, -120.0), 0.03 * onde(vie, 2.8, 0.5), 1.0, 1.0);
    // La trompe levée : l'eau en jaillit et retombe sur son dos.
    let b = onde(vie, 2.8, 0.0);
    let trompe = courbe(&[(74.0, -126.0), (98.0, -110.0), (116.0 + b, -122.0), (118.0 + 2.0 * b, -150.0), (108.0 + 3.0 * b, -178.0), (114.0 + 5.0 * b, -203.0 + b)]);
    let l_t = |k: f32| 44.0 - 28.0 * k.powf(0.7) + 30.0 * (k - 0.9).max(0.0);
    let jet = geste(vie, 5.2, 3.2, 0.0).powf(0.5);
    if let (Some(t), true) = (vie, jet > 0.02) {
        let o = vec2(114.0 + 5.0 * b, -212.0);
        lot(&h, |l| for k in 0..5 {
            let (vx, vy) = (-30.0 - 13.0 * k as f32, -66.0 - 6.0 * (k as f32 * 2.3).sin());
            let f = |u: f32| o + vec2(vx * u, vy * u + 46.0 * u * u);
            l.fil(&(0..9).map(|i| f(0.95 * jet * i as f32 / 8.0)).collect::<Vec<_>>(), |k| 6.4 * (1.0 - 0.8 * k), voile(if k % 2 == 0 { 0xE4F7FA } else { 0xA9DCE8 }, 0.9 * jet));
            for i in 0..4 {
                let u = (t * 0.9 + i as f32 * 0.25 + k as f32 * 0.13).fract();
                let (q, r) = (f(0.4 + 1.3 * u), (4.6 - 2.0 * u) * jet);
                l.plein(&ellipse(q.x, q.y, r, r * 1.2, 0.0, 9), voile(0xF2FCFF, 0.95 * (1.0 - u * u)), voile(0x8FCFE0, 0.95 * (1.0 - u * u)));
            }
        });
    }
    soude(&h, |q| {
        membre(q, &trompe, l_t, hex(0xB6BBE0), hex(0xC9CDE9));
        q.forme(&lisse(&[(56.0, -84.0), (68.0, -78.0), (80.0, -84.0), (84.0, -98.0), (60.0, -106.0)]), hex(0xA9AED6), bas);
        q.forme(&lisse(&[(22.0, -130.0), (28.0, -156.0), (48.0, -171.0), (70.0, -168.0), (86.0, -150.0), (92.0, -128.0), (84.0, -104.0), (64.0, -92.0), (40.0, -96.0), (26.0, -110.0)]), hex(0xD3D8F0), hex(0xA6ABD6));
    });
    // Les plis de la trompe, son bout rose.
    lot(&h, |l| {
        for i in 0..11 {
            let k = 0.2 + 0.068 * i as f32;
            let (a, z) = (sur(&trompe, k, -l_t(k) * 0.46), sur(&trompe, k, l_t(k) * 0.12));
            l.fil(&[a, a.lerp(z, 0.5) + (a - z).perp().normalize() * 2.0, z], |k| 0.5 + 2.0 * (1.0 - k), hex(0x7C80B0));
        }
        l.fil(&(0..9).map(|i| 0.34 + 0.06 * i as f32).map(|k| sur(&trompe, k, l_t(k) * 0.26)).collect::<Vec<_>>(), fuseau(4.0), voile(0xFFFFFF, 0.6));
    });
    let z = trompe[trompe.len() - 1];
    h.trait_de(3.0).forme(&ellipse(z.x + 1.0, z.y - 8.0, 8.4, 3.8, 0.12, 18), hex(0xF7BCC2), hex(0xDE929E));
    pan(&h, &[(34.0, -150.0), (48.0, -164.0), (66.0, -163.0), (56.0, -157.0), (42.0, -146.0)], voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.3));
    // La bouche, la défense, l'œil doux.
    h.crayon(&courbe(&[(64.0, -99.0), (72.0, -92.0), (82.0, -96.0)]), 3.0);
    h.trait_de(3.6).forme(&lisse(&[(76.0, -110.0), (84.0, -99.0), (98.0, -91.0), (112.0, -94.0), (105.0, -84.0), (90.0, -80.0), (76.0, -88.0), (69.0, -102.0)]), hex(0xFFFDF4), hex(0xEBD8C4));
    joue(&h, 58.0, -112.0, 7.0, 0xF2A0B4);
    oeil(&h, 67.0, -131.0, 5.6, 1.0, vie, 4.6);
    h.crayon(&courbe(&[(59.0, -143.0), (65.0, -146.4), (72.0, -145.6)]), 2.4);
    // L'oreille, en éventail : elle bat.
    let o = h.plie(vec2(36.0, -132.0), 0.05 * onde(vie, 1.9, 0.0), 1.0 - 0.1 * onde(vie, 1.9, 1.0).max(0.0), 1.0);
    o.forme(&lisse(&[(40.0, -152.0), (22.0, -170.0), (-6.0, -172.0), (-28.0, -152.0), (-33.0, -122.0), (-22.0, -94.0), (-4.0, -78.0), (12.0, -84.0), (24.0, -102.0), (36.0, -122.0)]), hex(0xC2C7E6), hex(0x8F95C4));
    o.plein(&lisse(&[(30.0, -148.0), (16.0, -160.0), (-6.0, -161.0), (-21.0, -145.0), (-24.0, -122.0), (-15.0, -100.0), (-3.0, -90.0), (7.0, -96.0), (17.0, -112.0), (27.0, -128.0)]), hex(0xF8CDD2), hex(0xD99FBC));
    lot(&o, |l| for v in [[(24.0, -138.0), (4.0, -146.0), (-12.0, -142.0)], [(22.0, -130.0), (2.0, -126.0), (-14.0, -116.0)], [(20.0, -122.0), (6.0, -112.0), (-2.0, -100.0)]] {
        l.fil(&courbe(&v), |k| 2.4 - 1.8 * k, hex(0xC98AAE));
    });
}

fn vautour(p: &Plume, vie: Option<f32>) {
    // L'arbre mort : un tronc tordu, deux bras nus, des brindilles.
    let (c, d) = (hex(0xE3CDC2), hex(0xA98A88));
    soude(&p.trait_de(4.0), |q| {
        membre(q, &courbe(&[(0.0, -6.0), (5.0, -44.0), (-3.0, -84.0), (2.0, -120.0)]), |k| 27.0 - 11.0 * k, hex(0xB59A96), c);
        q.forme(&lisse(&[(-26.0, 1.0), (-14.0, -8.0), (-10.0, -28.0), (14.0, -28.0), (17.0, -10.0), (30.0, 1.0), (12.0, 3.0), (0.0, -2.0), (-12.0, 4.0)]), hex(0xB79C97), d);
        membre(q, &courbe(&[(-54.0, -128.0), (-34.0, -118.0), (-6.0, -118.0), (22.0, -118.0), (42.0, -126.0), (56.0, -142.0)]), |k| 6.0 + 8.0 * (k * PI).sin(), c, c);
        for (v, e) in [([(3.0, -64.0), (22.0, -74.0), (32.0, -90.0)], 11.0), ([(24.0, -76.0), (36.0, -74.0), (44.0, -78.0)], 6.0), ([(-2.0, -86.0), (-18.0, -94.0), (-24.0, -104.0)], 9.0), ([(40.0, -124.0), (52.0, -122.0), (58.0, -116.0)], 6.0)] {
            membre(q, &courbe(&v), |k| e * (1.0 - 0.5 * k), c, c);
        }
    });
    lot(p, |l| {
        for v in [&[(-6.0, -10.0), (-2.0, -36.0), (-8.0, -72.0), (-4.0, -100.0)][..], &[(6.0, -14.0), (10.0, -40.0), (4.0, -62.0)], &[(3.0, -82.0), (6.0, -98.0), (4.0, -110.0)], &[(-40.0, -119.0), (-22.0, -115.0), (-8.0, -114.0)], &[(-15.0, -4.0), (-8.0, -14.0), (-6.0, -24.0)]] {
            l.fil(&courbe(v), fuseau(2.2), hex(0x8E6C70));
        }
        l.fil(&courbe(&[(-7.0, -30.0), (-3.0, -46.0), (-9.0, -80.0)]), fuseau(2.6), voile(0xFFFFFF, 0.6));
    });
    p.trait_de(2.6).forme(&ellipse(1.0, -52.0, 4.4, 6.4, 0.1, 14), hex(0x8E6C70), hex(0x6E4E54));
    // Il rentre la tête dans les épaules, d'un air vexé.
    let r = geste(vie, 6.2, 1.9, 0.6);
    let q = p.va(0.0, -122.0).plie(Vec2::ZERO, 0.02 * onde(vie, 5.0, 0.0), 1.0, 1.0 + 0.012 * onde(vie, 3.4, 0.0));
    let q4 = q.trait_de(4.0);
    // La queue, le ventre, puis la grande cape des ailes.
    q4.forme(&poly(&[(-13.0, -10.0), (13.0, -10.0), (16.0, 16.0), (9.0, 22.0), (3.0, 18.0), (-3.0, 23.0), (-9.0, 18.0), (-16.0, 20.0)]), hex(0x7E5E66), hex(0x5C424E));
    q.forme(&lisse(&[(-24.0, -76.0), (0.0, -84.0), (24.0, -76.0), (30.0, -40.0), (22.0, -8.0), (0.0, 0.0), (-22.0, -8.0), (-30.0, -40.0)]), hex(0xC9A58E), hex(0x9C7468));
    lot(&q, |l| for (k, (x, y)) in [(-9.0f32, -52.0f32), (4.0, -54.0), (-14.0, -40.0), (-2.0, -40.0), (10.0, -41.0), (-8.0, -28.0), (5.0, -28.0), (-13.0, -17.0), (-1.0, -16.0), (11.0, -17.0)].into_iter().enumerate() {
        l.fil(&courbe(&[(x - 4.6, y - 3.0), (x, y + 2.0), (x + 4.6, y - 3.0)]), fuseau(1.8), hex(if k % 2 == 0 { 0x7E5850 } else { 0xE9CDB6 }));
    });
    let e = 5.0 * r;
    for s in [-1.0f32, 1.0] {
        q.forme(&lisse(&[(s * 4.0, -84.0), (s * 18.0, -96.0 - e), (s * 34.0, -96.0 - e), (s * 45.0, -80.0 - e * 0.6), (s * 48.0, -52.0), (s * 42.0, -22.0), (s * 32.0, 2.0), (s * 24.0, 9.0), (s * 18.0, -4.0), (s * 14.0, -36.0)]), hex(0x9A7478), hex(0x644A56));
        lot(&q, |l| {
            for v in [[(40.0, -66.0), (38.0, -36.0), (27.0, 1.0)], [(31.0, -62.0), (30.0, -34.0), (22.0, -6.0)], [(23.0, -62.0), (22.0, -42.0), (18.0, -22.0)]] {
                l.fil(&courbe(&v.map(|(x, y)| (s * x, y))), |k| 1.0 + 1.6 * (1.0 - k), hex(0x4E3644));
            }
            for (x, y) in [(20.0, -80.0), (31.0, -82.0), (40.0, -74.0), (25.0, -70.0), (36.0, -68.0)] {
                l.fil(&courbe(&[(s * x - 5.0, y - 2.0 - e), (s * x, y + 3.0 - e), (s * x + 5.0, y - 2.0 - e)]), fuseau(1.8), hex(0xC7A09A));
            }
        });
    }
    // Les serres, bien accrochées.
    for x in [-18.4f32, -13.0, -7.6, 7.6, 13.0, 18.4] { p.trait_de(3.0).forme(&lisse(&[(x - 3.2, -126.0), (x + 3.2, -126.0), (x + 2.8, -115.0), (x, -110.0), (x - 2.8, -115.0)]), hex(0xE9D6C0), hex(0xB99A8C)); }
    // Le cou nu, la tête basse, puis la collerette par-dessus.
    let t = q.va(1.0 + 1.6 * onde(vie, 5.0, 1.0), -100.0 + 15.0 * r).plie(vec2(0.0, 6.0), 0.07 * onde(vie, 5.0, 0.6), 1.0, 1.0);
    soude(&t, |q| {
        membre(q, &courbe(&[(-1.0, 8.0), (0.0, 2.0), (2.0, -8.0)]), |_| 20.0, hex(0xEFA79C), hex(0xF7BDAE));
        q.forme(&lisse(&[(-19.0, -12.0), (-14.0, -26.0), (2.0, -32.0), (18.0, -26.0), (23.0, -12.0), (17.0, 2.0), (2.0, 7.0), (-13.0, 2.0)]), hex(0xFFD2C2), hex(0xEFA096));
    });
    for (x, a) in [(-3.0f32, -0.5f32), (2.0, 0.0), (7.0, 0.45)] { t.crayon(&[vec2(x, -31.0), vec2(x, -31.0) + Vec2::from_angle(a - PI * 0.5) * 9.0], 2.6); }
    // Le bec crochu.
    t.trait_de(3.6).forme(&lisse(&[(-3.0, -10.0), (6.0, -15.0), (15.0, -11.0), (20.0, 0.0), (17.0, 14.0), (12.0, 7.0), (3.0, 6.0), (-3.0, 0.0)]), hex(0xFFE3A6), hex(0xD9A06A));
    t.plein(&lisse(&[(18.6, 3.0), (16.6, 11.0), (12.6, 5.6)]), hex(0x9A6A58), hex(0x9A6A58));
    t.crayon(&courbe(&[(-1.0, 1.0), (6.0, 1.6), (13.0, 3.0)]), 2.4);
    joue(&t, -10.0, -3.0, 4.0, 0xF08A84);
    // Un sourcil de travers ; l'œil droit se ferme de temps en temps.
    for (x, ferme) in [(-6.0, false), (14.0, geste(vie, 4.9, 0.8, 0.0) > 0.25)] {
        if ferme {
            t.crayon(&courbe(&[(x - 5.0, -14.0), (x, -11.0), (x + 5.0, -14.0)]), 2.8);
        } else {
            t.trait_de(2.4).forme(&ellipse(x, -15.0, 6.0, 6.0, 0.0, 18), hex(0xFFFDF4), hex(0xF6E7DC));
            t.rond(x + 1.4, -13.6, 3.0, p.encre);
            t.rond(x + 2.4, -14.8, 1.0, WHITE);
        }
    }
    t.crayon(&courbe(&[(-14.0, -23.0), (-6.0, -20.0), (1.0, -16.6)]), 4.0);
    t.crayon(&courbe(&[(7.0, -17.0), (14.0, -20.0), (21.0, -22.0)]), 4.0);
    q4.forme(&epure(bosses(0.0, -72.0, 38.0, 15.0, 12, 0.2, 0.4)), hex(0xFFFBF2), hex(0xE6CFC2));
    lot(&q, |l| for k in 0..7 {
        let x = -27.0 + 9.0 * k as f32;
        l.fil(&courbe(&[(x * 0.8, -75.0), (x, -69.0), (x * 1.06, -63.0)]), fuseau(1.4), hex(0xC9A79E));
    });
}

fn suricate(p: &Plume, vie: Option<f32>) {
    // Sa butte de terre, et quelques brins.
    p.forme(&lisse(&[(-40.0, 0.0), (-35.0, -12.0), (-20.0, -23.0), (2.0, -27.0), (22.0, -22.0), (36.0, -11.0), (40.0, 0.0), (0.0, 3.0)]), hex(0xE8A680), hex(0xBC7256));
    lot(p, |l| {
        for (x, y, r) in [(-24.0, -10.0, 3.0), (-8.0, -6.0, 2.2), (14.0, -9.0, 3.2), (27.0, -5.0, 2.2), (4.0, -14.0, 2.0)] { l.plein(&ellipse(x, y, r * 1.5, r, 0.0, 9), hex(0xF6C6A2), hex(0xA96048)); }
        for (x, y, h) in [(-29.0, -4.0, 15.0), (32.0, -2.0, 13.0)] { touffe(l, x, y, h, 5, vie.unwrap_or(0.0), 0x9CA55A, 0xE0DC98); }
    });
    // Il se dresse, regarde d'un côté, puis de l'autre : `c` va de -1 à 1.
    let c = vie.map_or(0.8, |t| 0.85 * (2.6 * (t * 0.9 + 0.8).sin()).tanh());
    let haut = 1.0 + 0.05 * geste(vie, 5.4, 1.6, 0.0) + 0.006 * onde(vie, 2.2, 0.0);
    let (clair, roux, brun) = (hex(0xF6D3A4), hex(0xC98E62), hex(0x7A4C42));
    let q4 = p.trait_de(4.0);
    // La queue, qui sert de troisième pied.
    let b = 3.0 * onde(vie, 3.0, 0.0);
    let queue = courbe(&[(-10.0, -30.0), (-24.0, -28.0), (-33.0, -38.0 + b * 0.3), (-34.0 + b, -58.0), (-28.0 + b, -70.0)]);
    membre(&q4, &queue, |k| 9.0 - 3.0 * k, roux, brun);
    let q = p.plie(vec2(0.0, -24.0), 0.0, 1.0, haut);
    q.forme(&lisse(&[(-15.0, -22.0), (-22.0, -36.0), (-19.0, -58.0), (-15.0, -80.0), (-9.0, -96.0), (9.0, -96.0), (15.0, -80.0), (19.0, -58.0), (21.0, -36.0), (15.0, -22.0), (0.0, -20.0)]), hex(0xE9B988), roux);
    q.plein(&lisse(&[(2.0 * c - 8.0, -26.0), (2.0 * c - 12.0, -44.0), (2.0 * c - 9.0, -70.0), (2.0 * c - 5.0, -90.0), (2.0 * c + 7.0, -90.0), (2.0 * c + 11.0, -70.0), (2.0 * c + 13.0, -44.0), (2.0 * c + 9.0, -26.0)]), hex(0xFFF3DC), hex(0xF8DDB6));
    lot(&q, |l| for (s, y, w) in [(-1.0f32, -70.0, 5.0), (-1.0, -60.0, 7.0), (-1.0, -50.0, 8.0), (-1.0, -40.0, 8.0), (1.0, -50.0, 5.0), (1.0, -40.0, 5.0)] {
        l.fil(&courbe(&[(s * (22.0 - (-36.0 - y) * 0.16 - 0.6), y), (s * (17.0 - w * 0.5), y + 2.4), (s * (17.0 - w), y + 1.4)]), |k| 0.5 + 3.2 * (1.0 - k).powf(0.6), hex(0xA66C50));
    });
    // Les pieds, puis les petits bras pendus sur le ventre.
    for x in [-12.0, 11.0] {
        q4.trait_de(3.6).forme(&lisse(&[(x - 8.0, -20.0), (x - 6.0, -27.0), (x + 3.0, -29.0), (x + 9.0, -23.0), (x + 8.0, -18.0), (x, -17.0)]), clair, roux);
        for d in [1.0, 5.0] { p.crayon(&poly(&[(x + d, -22.0), (x + d, -18.8)]), 2.0); }
    }
    let main = 2.0 * onde(vie, 2.7, 0.8);
    for (s, x) in [(-1.0f32, 0.0f32), (1.0, 3.0)] {
        membre(&q.trait_de(3.8), &courbe(&[(s * 13.0, -80.0), (s * 17.0 + c * 3.0, -68.0), (s * 8.0 + x, -61.0), (s * 5.0 + x + c * 3.0, -53.0 + main * s)]), |k| 10.5 - 3.0 * k, hex(0xE2AE7E), clair);
    }
    // La tête : un crâne rond, un museau pointu qui passe d'un côté à l'autre.
    let t = q.plie(vec2(0.0, -98.0), 0.05 * c + 0.03 * onde(vie, 3.3, 0.0), 1.0, 1.0);
    for s in [-1.0f32, 1.0] {
        let x = s * 21.0 - 2.6 * c;
        t.trait_de(3.8).forme(&ellipse(x, -115.0, 5.6, 7.0, 0.0, 16), hex(0xB9805E), brun);
        t.plein(&ellipse(x + s * 0.4, -114.0, 2.4, 3.6, 0.0, 10), hex(0x6A4038), hex(0x6A4038));
    }
    let nez = vec2(23.0 * c, -104.0);
    soude(&t, |z| {
        z.forme(&ellipse(0.0, -114.0, 21.0, 20.0, 0.0, 30), hex(0xF8D9AC), hex(0xEDBE8C));
        membre(z, &[vec2(9.0 * c, -106.0), nez + vec2(7.0 * c, 0.0)], |k| 23.0 - 11.0 * k, hex(0xF3CB9A), hex(0xFFEBCB));
    });
    t.plein(&ellipse(nez.x * 0.86, -101.4, 9.4, 5.0, 0.0, 16), hex(0xFFF3DC), hex(0xFFE6C4));
    lot(&t, |l| l.fil(&courbe(&[(-12.0, -126.0), (-4.0, -130.6), (7.0, -129.6)]), fuseau(4.0), voile(0xFFFFFF, 0.8)));
    for (s, l) in [(-1.0f32, 1.0 - 0.3 * (-c).max(0.0)), (1.0, 1.0 - 0.3 * c.max(0.0))] {
        let x = 9.0 * c + s * 9.4 * l;
        t.plein(&ellipse(x, -114.0, 7.4 * l, 8.2, -0.3 * s, 18), hex(0x8E5C4C), hex(0x6E443C));
        if vie.is_some_and(|t| (t / 3.4).fract() > 0.95) {
            t.ligne(&courbe(&[(x - 4.0, -114.0), (x, -112.0), (x + 4.0, -114.0)]), 2.4, clair);
        } else {
            t.plein(&ellipse(x, -114.4, 4.5 * l, 5.0, 0.0, 14), hex(0x38211C), hex(0x38211C));
            t.rond(x + 1.4 * c, -116.6, 1.7, WHITE);
        }
    }
    let n = nez + vec2(10.0 * c, -3.4);
    t.plein(&ellipse(n.x, n.y, 4.4, 3.5, 0.0, 14), p.encre, p.encre);
    t.crayon(&courbe(&[(n.x - 3.0 * c, n.y + 6.4), (n.x - 8.0 * c, n.y + 8.6), (n.x - 14.0 * c, n.y + 6.6)]), 2.2);
}

fn flamant(p: &Plume, vie: Option<f32>) {
    let (rose, vif, pale) = (hex(0xFFB3BC), hex(0xEE7F97), hex(0xFFD9DA));
    // Des ronds dans l'eau, autour de sa patte.
    for k in 0..3 {
        let u = vie.map_or(0.3 + 0.32 * k as f32, |t| (t * 0.28 + k as f32 / 3.0).fract());
        let mut o = ellipse(4.0, -1.0, 8.0 + 34.0 * u, 2.4 + 8.0 * u, 0.0, 22);
        o.push(o[0]);
        p.ligne(&o, 2.4 - 1.2 * u, voile(0xFFFFFF, 0.95 * (1.0 - u)));
    }
    let q = p.plie(vec2(4.0, 0.0), 0.018 * onde(vie, 4.2, 0.0), 1.0, 1.0);
    let q3 = q.trait_de(3.4);
    // La patte pliée, puis celle qui porte tout.
    membre(&q3, &courbe(&[(18.0, -78.0), (30.0, -60.0), (33.0, -50.0)]), |k| 10.0 - 4.0 * k, vif, vif);
    membre(&q3, &poly(&[(33.0, -50.0), (12.0, -46.0), (-6.0, -44.0)]), |_| 6.0, vif, hex(0xE06C88));
    q3.forme(&lisse(&[(-3.0, -48.0), (-13.0, -46.0), (-18.0, -34.0), (-9.0, -36.0), (-3.0, -40.0)]), hex(0xF08CA0), hex(0xCF5F7E));
    membre(&q3, &courbe(&[(8.0, -82.0), (5.0, -62.0), (4.0, -46.0), (5.0, -22.0), (4.0, -1.0)]), |k| 11.0 - 5.0 * (k * 3.0).min(1.0) + 3.6 * (1.0 - (k - 0.5).abs() * 12.0).max(0.0), vif, hex(0xE06C88));
    // Le cou en S, qui ondule.
    let (a, b) = (3.6 * onde(vie, 3.4, 0.0), 3.6 * onde(vie, 3.4, 1.4));
    let cou = courbe(&[(-8.0, -92.0), (-28.0, -90.0), (-39.0 + b * 0.3, -101.0), (-32.0 + b * 0.6, -117.0), (-17.0 + b, -130.0), (-13.0 + a, -147.0), (-23.0 + a, -161.0), (-36.0 + a, -158.0)]);
    let h = q.va(a, 0.0).plie(vec2(-30.0, -160.0), 0.09 * onde(vie, 3.4, -0.6), 1.0, 1.0);
    // Les plumes de la queue, le corps, la tête.
    q.trait_de(3.8).forme(&poly(&[(30.0, -104.0), (47.0, -100.0), (60.0, -88.0), (50.0, -87.0), (55.0, -78.0), (44.0, -80.0), (44.0, -72.0), (28.0, -78.0)]), hex(0xF48EA2), hex(0xD96A88));
    soude(&q, |z| {
        z.forme(&lisse(&[(-24.0, -92.0), (-16.0, -108.0), (6.0, -117.0), (28.0, -112.0), (44.0, -96.0), (42.0, -82.0), (24.0, -71.0), (2.0, -68.0), (-16.0, -76.0)]), pale, rose);
        membre(z, &cou, |k| 17.0 - 6.5 * (k * 1.6).min(1.0), rose, pale);
        z.va(a, 0.0).plie(vec2(-30.0, -160.0), 0.09 * onde(vie, 3.4, -0.6), 1.0, 1.0).forme(&ellipse(-34.0, -160.0, 14.0, 12.4, 0.0, 26), hex(0xFFE4E2), rose);
    });
    // L'aile repliée, plume à plume.
    let e = q.plie(vec2(0.0, -104.0), -0.05 * geste(vie, 5.0, 1.0, 0.0), 1.0, 1.0);
    e.trait_de(3.8).forme(&lisse(&[(-6.0, -98.0), (6.0, -109.0), (26.0, -106.0), (42.0, -94.0), (50.0, -80.0), (36.0, -80.0), (22.0, -78.0), (6.0, -82.0)]), hex(0xFF9FAF), hex(0xE77791));
    lot(&e, |l| {
        for v in [[(8.0, -90.0), (22.0, -88.0), (36.0, -82.0)], [(10.0, -98.0), (26.0, -96.0), (42.0, -86.0)]] { l.fil(&courbe(&v), fuseau(2.4), hex(0xC95878)); }
        for (x, y) in [(2.0, -98.0), (12.0, -103.0), (2.0, -90.0)] { l.fil(&courbe(&[(x - 3.0, y - 3.4), (x + 2.0, y), (x - 2.0, y + 4.0)]), fuseau(1.8), hex(0xFFDDE0)); }
        l.fil(&courbe(&[(-12.0, -104.0), (4.0, -112.6), (22.0, -110.0)]), fuseau(4.0), voile(0xFFFFFF, 0.85));
        l.fil(&courbe(&[(-14.0, -80.0), (4.0, -72.4), (26.0, -75.0)]), fuseau(5.0), voile(0xD25C82, 0.35));
    });
    // Le bec coudé, au bout noir.
    h.trait_de(3.6).forme(&lisse(&[(-44.0, -167.0), (-53.0, -164.0), (-60.0, -153.0), (-60.0, -141.0), (-55.0, -136.0), (-51.0, -145.0), (-44.0, -152.0)]), hex(0xFFF5E6), hex(0xF6D8C8));
    h.plein(&lisse(&[(-59.8, -151.0), (-60.0, -142.0), (-55.4, -138.0), (-52.6, -145.0), (-53.0, -150.0)]), p.encre, p.encre);
    h.crayon(&courbe(&[(-46.0, -157.0), (-53.0, -154.0), (-56.0, -148.0)]), 2.0);
    joue(&h, -31.0, -153.6, 4.0, 0xF27E92);
    oeil(&h, -36.0, -162.0, 3.8, -1.0, vie, 3.7);
}

fn zebre(p: &Plume, vie: Option<f32>) {
    let p = &p.va(6.0, 0.0);
    let (blanc, gris, noir) = (hex(0xFFFDF8), hex(0xEFE0DC), hex(0x5E4048));
    // La queue bat ; les pattes du fond.
    let q = p.trait_de(4.0).plie(vec2(60.0, -92.0), 0.08 * onde(vie, 1.7, 0.0) - 0.1 * geste(vie, 4.6, 0.9, 0.0), 1.0, 1.0);
    membre(&q, &courbe(&[(58.0, -94.0), (70.0, -88.0), (73.0, -72.0), (71.0, -58.0)]), |k| 7.0 - 1.6 * k, blanc, gris);
    q.forme(&lisse(&[(68.0, -60.0), (74.0, -60.0), (79.0, -46.0), (73.0, -30.0), (66.0, -44.0)]), hex(0x7E5A60), noir);
    for (x, d) in [(-14.0f32, 3.0f32), (30.0, 6.0)] {
        jambe(p, &[(x, -60.0), (x + d, -34.0), (x + d * 0.5, -8.0)], [20.0, 12.0, 10.0], hex(0xDCC8C8), hex(0xD6C2C4));
        lot(p, |l| (0..4).for_each(|k| { let y = -44.0 + 9.0 * k as f32; l.fil(&[vec2(x + d - 6.0, y), vec2(x + d + 4.6, y + 1.6)], |k| 4.4 - 2.6 * k, hex(0x785860)); }));
        sabot(p, x + d * 0.5, 14.0, 11.0, 0x7A5C60, 0x553C42);
    }
    // La crinière en brosse, une mèche claire, une mèche sombre.
    let cou = crate::plume::courbe(&[(-24.0, -82.0), (-38.0, -104.0), (-48.0, -124.0)]);
    let l_c = |k: f32| 46.0 - 17.0 * k;
    let brosse = |k: f32, e: f32| if k < 0.8 { sur(&cou, k, l_c(k) * 0.5 + e) } else { let a = -0.5 - (k - 0.8) * 6.0; vec2(-48.0, -124.0) + Vec2::from_angle(a) * (15.0 + e * (1.0 - 3.4 * (k - 0.8))) };
    let hoche = |p: &Plume| p.plie(vec2(-44.0, -122.0), 0.07 * onde(vie, 2.6, 0.0) - 0.14 * geste(vie, 5.8, 1.5, 0.0), 1.0, 1.0);
    let mut c: Vec<Vec2> = (0..=14).map(|i| brosse(0.12 + 0.88 * i as f32 / 14.0, 15.0 + 1.8 * (i % 2) as f32)).collect();
    c.extend([vec2(-50.0, -126.0), sur(&cou, 0.5, 0.0), sur(&cou, 0.16, 0.0)]);
    creux(p, &c, blanc, gris);
    lot(p, |l| (0..7).for_each(|i| { let k = 0.2 + 0.125 * i as f32; l.grille(2, 2, |a, b| (brosse(k + 0.062 * a as f32, 14.6 * b as f32), noir)); }));
    // Le corps, le cou, la tête et les pattes de devant, d'une pièce.
    let face = lisse(&[(-38.0, -128.0), (-46.0, -140.0), (-59.0, -139.0), (-71.0, -124.0), (-84.0, -110.0), (-90.0, -98.0), (-85.0, -88.0), (-74.0, -87.0), (-62.0, -96.0), (-50.0, -103.0), (-40.0, -114.0)]);
    let t = hoche(p);
    t.trait_de(3.8).forme(&lisse(&[(-52.0, -134.0), (-60.0, -146.0), (-60.0, -158.0), (-50.0, -152.0), (-45.0, -138.0)]), gris, hex(0xD9C4C4));
    soude(p, |q| {
        jambe(q, &[(-31.0, -64.0), (-32.0, -36.0), (-31.0, -8.0)], [27.0, 13.5, 11.0], blanc, gris);
        jambe(q, &[(47.0, -72.0), (52.0, -36.0), (47.0, -8.0)], [36.0, 14.0, 11.5], blanc, gris);
        q.forme(&lisse(&[(-34.0, -102.0), (-8.0, -101.0), (22.0, -105.0), (46.0, -105.0), (61.0, -92.0), (63.0, -70.0), (50.0, -54.0), (20.0, -47.0), (-12.0, -48.0), (-36.0, -56.0), (-46.0, -76.0), (-44.0, -94.0)]), blanc, gris);
        membre(q, &epure(cou.clone()), l_c, blanc, blanc);
        hoche(q).forme(&face, blanc, hex(0xF6EAE4));
    });
    // Les rayures : larges au dos, en pointe au ventre ; couchées sur la croupe, en anneaux sur les pattes.
    lot(p, |l| {
        for (v, e) in [
            (&[(-20.0, -103.0), (-24.0, -84.0), (-22.0, -62.0)][..], 7.0), (&[(-5.0, -102.0), (-8.0, -80.0), (-5.0, -56.0)], 7.6), (&[(10.0, -104.0), (8.0, -82.0), (13.0, -58.0)], 7.6),
            (&[(24.0, -106.0), (24.0, -84.0), (34.0, -66.0), (44.0, -60.0)], 7.6), (&[(37.0, -106.5), (40.0, -90.0), (50.0, -80.0), (62.0, -77.0)], 7.0), (&[(50.0, -104.5), (53.0, -96.0), (62.0, -91.0)], 5.6),
            (&[(-14.0, -48.0), (-14.0, -58.0), (-15.0, -70.0)], 5.0), (&[(3.0, -47.0), (3.0, -58.0), (1.0, -72.0)], 5.4), (&[(22.0, -48.0), (20.0, -58.0), (16.0, -72.0)], 5.4),
            (&[(-46.0, -80.0), (-38.0, -78.0), (-30.0, -84.0)], 5.6), (&[(-43.0, -66.0), (-36.0, -65.0), (-28.0, -69.0)], 5.4),
            (&[(64.0, -66.0), (52.0, -65.0), (38.0, -56.0)], 6.0), (&[(60.0, -55.0), (50.0, -53.0), (40.0, -47.0)], 5.4), (&[(59.0, -45.0), (51.0, -43.0), (44.0, -39.0)], 5.0),
        ] {
            l.fil(&courbe(v), |k| 0.6 + e * (1.0 - k).powf(0.62), noir);
        }
        for (x, y0, n) in [(-32.0f32, -54.0f32, 5), (51.0, -35.0, 3)] {
            for k in 0..n {
                let (y, w) = (y0 + 9.0 * k as f32, 7.6 - 0.35 * k as f32);
                l.fil(&courbe(&[(x - w, y), (x, y + 1.8), (x + w * 0.5, y + 0.4)]), |k| 0.6 + 4.4 * (1.0 - k).powf(0.6), noir);
            }
        }
        for k in 0..4 {
            let (u, s) = (0.26 + 0.2 * k as f32, if k % 2 == 0 { 1.0 } else { -1.0 });
            let w = l_c(u) * 0.52;
            l.fil(&[sur(&cou, u, s * w), sur(&cou, u - 0.03, 0.0), sur(&cou, u - 0.02, -s * w * 0.7)], |k| 0.6 + 6.0 * (1.0 - k).powf(0.6), noir);
        }
        l.fil(&courbe(&[(-34.0, -60.0), (-10.0, -51.0), (20.0, -50.5), (46.0, -57.0)]), fuseau(4.0), voile(0xB58A98, 0.35));
    });
    for (x, l) in [(-31.0f32, 15.0f32), (47.0, 15.5)] { sabot(p, x, l, 12.0, 0x8A6A6C, 0x5E444A); }
    // La tête : les rayures du front, le bout du nez sombre.
    let o = t.plie(vec2(-42.0, -134.0), 0.26 * geste(vie, 3.9, 0.6, 1.0), 1.0, 1.0).trait_de(4.0);
    lot(&t, |l| for (v, e) in [([(-44.0, -138.0), (-46.0, -130.0), (-44.0, -121.0)], 4.6), ([(-60.0, -138.0), (-63.0, -130.0), (-62.0, -125.0)], 3.6), ([(-70.0, -126.0), (-71.0, -119.0), (-68.0, -115.0)], 3.6), ([(-49.0, -103.0), (-54.0, -105.0), (-59.0, -109.0)], 4.0), ([(-61.0, -95.5), (-64.0, -99.0), (-68.0, -106.0)], 3.8)] {
        l.fil(&courbe(&v), |k| 0.6 + e * (1.0 - k).powf(0.6), noir);
    });
    t.plein(&lisse(&[(-80.0, -113.0), (-86.0, -106.0), (-88.6, -98.0), (-84.4, -89.8), (-75.0, -88.6), (-71.0, -94.0), (-74.0, -103.0)]), hex(0xA98086), hex(0x7C5860));
    t.plein(&ellipse(-82.0, -102.0, 1.9, 2.6, 0.5, 10), p.encre, p.encre);
    t.crayon(&courbe(&[(-86.0, -94.0), (-80.0, -94.0), (-74.0, -97.0)]), 2.2);
    joue(&t, -58.0, -113.0, 5.0, 0xF7A49C);
    oeil(&t, -57.0, -124.0, 4.6, -1.0, vie, 4.4);
    o.forme(&lisse(&[(-47.0, -134.0), (-51.0, -146.0), (-45.0, -158.0), (-37.0, -148.0), (-35.0, -134.0)]), blanc, gris);
    o.plein(&lisse(&[(-44.0, -136.0), (-46.6, -145.0), (-44.0, -152.0), (-40.0, -146.0), (-39.0, -137.0)]), hex(0xF6BDB6), hex(0xE59E9E));
}

fn hippopotame(p: &Plume, vie: Option<f32>) {
    let q = p.va(0.0, 1.6 * onde(vie, 3.8, 0.0));
    let (haut, bas) = (hex(0xE3BFD0), hex(0xA581A8));
    // Le dos, qui sort de l'eau.
    q.forme(&lisse(&[(-26.0, 0.0), (-10.0, -40.0), (16.0, -62.0), (48.0, -66.0), (74.0, -50.0), (86.0, -22.0), (87.0, 0.0), (30.0, 3.0)]), hex(0xD3AEC6), hex(0x957199));
    pan(&q, &[(14.0, -54.0), (44.0, -59.0), (66.0, -48.0), (76.0, -30.0), (62.0, -43.0), (42.0, -51.0)], voile(0xFFFFFF, 0.65), voile(0xFFFFFF, 0.3));
    q.crayon(&courbe(&[(26.0, -40.0), (34.0, -28.0), (34.0, -14.0)]), 3.0);
    // Les oreilles, qui chassent les gouttes.
    let h = q.plie(vec2(-34.0, -30.0), 0.03 * onde(vie, 5.2, 0.0), 1.0, 1.0);
    for (s, x) in [(-1.0f32, -64.0f32), (1.0, 0.0)] {
        let o = h.plie(vec2(x, -88.0), s * 0.5 * geste(vie, 3.6, 0.7, s) * onde(vie, 0.35, 0.0), 1.0, 1.0).trait_de(4.0);
        o.forme(&lisse(&[(x - s * 5.0, -84.0), (x - s * 3.0, -97.0), (x + s * 7.0, -103.0), (x + s * 13.0, -94.0), (x + s * 8.0, -83.0)]), hex(0xD9B2C8), hex(0xAD88AC));
        o.plein(&lisse(&[(x + s * 0.4, -87.0), (x + s * 1.0, -95.0), (x + s * 6.4, -98.0), (x + s * 9.0, -93.0), (x + s * 6.0, -86.0)]), hex(0xF8BCC4), hex(0xE696A8));
    }
    // La mâchoire du bas, la bouche entrouverte, deux grosses dents.
    let m = 2.6 * geste(vie, 4.8, 1.8, 0.0);
    h.va(0.0, m).forme(&lisse(&[(-76.0, -24.0), (-74.0, -6.0), (-56.0, 3.0), (-32.0, 4.0), (-8.0, 3.0), (8.0, -6.0), (10.0, -24.0), (-32.0, -28.0)]), hex(0xD79AB0), hex(0xB07C9C));
    h.plein(&lisse(&[(-70.0, -24.0), (-66.0, -12.0 + m), (-32.0, -7.0 + m), (0.0, -12.0 + m), (4.0, -24.0)]), hex(0x8C4A60), hex(0xD8778A));
    for x in [-57.0, -9.0] { h.va(0.0, m).trait_de(3.2).forme(&arrondi4(x - 5.0, -23.0, 10.0, 15.0, [5.0, 5.0, 2.0, 2.0]), hex(0xFFFDF4), hex(0xF1E0CC)); }
    soude(&h, |z| {
        for x in [-52.0, -12.0] { z.forme(&ellipse(x, -88.0, 13.0, 13.0, 0.0, 22), haut, haut); }
        z.forme(&lisse(&[(-60.0, -48.0), (-62.0, -76.0), (-48.0, -92.0), (-32.0, -94.0), (-16.0, -92.0), (-2.0, -76.0), (-4.0, -48.0)]), haut, hex(0xCDA7C2));
        z.forme(&lisse(&[(-84.0, -24.0), (-86.0, -42.0), (-74.0, -56.0), (-52.0, -61.0), (-32.0, -57.0), (-12.0, -61.0), (10.0, -56.0), (22.0, -42.0), (20.0, -24.0), (4.0, -17.0), (-32.0, -22.0), (-68.0, -17.0)]), hex(0xDDB6CC), bas);
    });
    pan(&h, &[(-78.0, -40.0), (-66.0, -52.0), (-48.0, -55.0), (-40.0, -53.0), (-58.0, -48.0), (-72.0, -36.0)], voile(0xFFFFFF, 0.65), voile(0xFFFFFF, 0.35));
    h.crayon(&courbe(&[(-79.0, -21.0), (-68.0, -17.0), (-50.0, -19.0), (-32.0, -22.0), (-14.0, -19.0), (4.0, -17.0), (15.0, -21.0)]), 3.4);
    for x in [-53.0, -11.0] {
        h.plein(&ellipse(x, -48.0, 6.4, 4.6, 0.0, 16), hex(0x8E6488), hex(0x6E4668));
        h.plein(&ellipse(x, -46.6, 4.4, 2.4, 0.0, 12), hex(0xB989A8), hex(0xB989A8));
    }
    for x in [-72.0, 8.0] { joue(&h, x, -29.0, 6.0, 0xF58FA2); }
    lot(&h, |l| for (x, y) in [(-40.0, -36.0), (-32.0, -33.0), (-24.0, -36.0), (-34.0, -41.0)] { l.plein(&ellipse(x, y, 1.4, 1.4, 0.0, 7), hex(0x94688E), hex(0x94688E)); });
    for x in [-50.0, -14.0] {
        oeil(&h, x, -85.0, 5.0, -1.0, vie, 4.2);
        h.crayon(&courbe(&[(x - 5.4, -93.0), (x, -95.6), (x + 5.4, -93.0)]), 2.2);
    }
    // Le petit oiseau, sur la tête : il sautille et picore.
    let (saut, pique) = (geste(vie, 2.9, 0.5, 0.0), geste(vie, 2.9, 0.7, 1.4));
    let o = h.va(-33.0, -94.0 - 5.0 * saut).plie(Vec2::ZERO, -0.45 * pique, 1.0, 1.0).trait_de(3.2);
    for x in [-3.0, 2.0] { o.crayon(&poly(&[(x, -5.0), (x, 1.0)]), 2.2); }
    o.forme(&lisse(&[(8.0, -12.0), (17.0, -12.0), (24.0, -8.0), (15.0, -5.0), (7.0, -6.0)]), hex(0x9C7A6E), hex(0x755650));
    o.forme(&lisse(&[(-10.0, -21.0), (-3.0, -26.0), (4.0, -22.0), (7.0, -15.0), (12.0, -9.0), (5.0, -3.0), (-4.0, -3.0), (-10.0, -10.0)]), hex(0xB99484), hex(0xF6DDB4));
    o.forme(&lisse(&[(-1.0, -14.0), (8.0, -13.0), (13.0, -7.0), (4.0, -6.0)]), hex(0x8C685E), hex(0x755650));
    o.trait_de(2.6).forme(&poly(&[(-9.0, -20.0), (-19.0, -15.6), (-9.0, -13.6)]), hex(0xFFC35C), hex(0xE8604C));
    o.plein(&ellipse(-4.6, -18.6, 2.0, 2.3, 0.0, 10), p.encre, p.encre);
    o.rond(-5.2, -19.4, 0.7, WHITE);
    // La ligne d'eau, ses rides, et des bulles au coin de la bouche.
    q.plein(&lisse(&[(-84.0, -6.0), (-40.0, -9.0), (20.0, -8.0), (86.0, -8.0), (89.0, 1.0), (40.0, 5.0), (-30.0, 7.0), (-80.0, 4.0)]), voile(0x8CC9CC, 0.5), voile(0x7DBCC6, 0.95));
    for (k, (x, y, l)) in [(-62.0f32, -3.0f32, 30.0f32), (0.0, 2.0, 34.0), (58.0, -4.0, 32.0), (-26.0, 7.0, 26.0), (40.0, 8.0, 22.0)].into_iter().enumerate() {
        let x = x + 3.0 * onde(vie, 3.2, k as f32 * 1.9);
        p.ligne(&courbe(&[(x - l, y), (x - l * 0.45, y + 1.8), (x + l * 0.1, y - 1.2), (x + l * 0.55, y + 1.4), (x + l, y - 0.6)]), 2.8, voile(0xFFFFFF, 0.9));
    }
    for k in 0..if vie.is_some() { 6 } else { 0 } {
        let u = (vie.unwrap_or(0.0) * 0.5 + des(k, 170)).fract();
        let (x, r) = (-80.0 + 36.0 * des(k, 171) + 3.0 * (u * 7.0 + k as f32).sin(), (2.4 + 3.6 * des(k, 172)) * (u * PI).sin().max(0.0).powf(0.5));
        p.plein(&ellipse(x, 2.0 - 26.0 * u, r, r, 0.0, 14), voile(0xFFFFFF, 0.35), voile(0xD8F4F4, 0.75));
        p.rond(x - r * 0.3, 2.0 - 26.0 * u - r * 0.3, r * 0.3, WHITE);
    }
}

/// La crinière : des flammes rondes, toutes couchées du même côté.
fn flammes(x: f32, y: f32, r: f32, n: usize, pointe: f32, rot: f32) -> Vec<Vec2> {
    let v: Vec<(f32, f32)> = (0..n * 4).map(|i| {
        let (a, d) = [(0.0, 1.0 - pointe), (0.3, 1.0 - pointe * 0.2), (0.66, 1.0 + pointe * 0.42), (0.93, 1.0 + pointe * 0.2)][i % 4];
        let u = Vec2::from_angle(rot + ((i / 4) as f32 + a) * TAU / n as f32) * r * d;
        (x + u.x, y + u.y)
    }).collect();
    lisse(&v)
}

fn lion(p: &Plume, vie: Option<f32>) {
    let (clair, roux) = (hex(0xFFDC9A), hex(0xE9A75E));
    let q = p.plie(vec2(-20.0, 0.0), 0.0, 1.0, 1.0 + 0.014 * onde(vie, 3.8, 0.0));
    let p4 = p.trait_de(4.0);
    // La queue bat, avec son pinceau.
    let b = onde(vie, 1.9, 0.0).max(0.3 * onde(vie, 1.9, 0.0));
    let queue = courbe(&[(-70.0, -14.0), (-86.0, -20.0), (-90.0 + 2.0 * b, -40.0), (-82.0 + 5.0 * b, -58.0), (-85.0 + 9.0 * b, -74.0)]);
    let z = queue[queue.len() - 1];
    membre(&p4, &queue, |k| 9.0 - 2.0 * k, roux, clair);
    p4.plie(z, 0.12 * b, 1.0, 1.0).forme(&lisse(&[(z.x - 6.0, z.y + 4.0), (z.x - 10.0, z.y - 8.0), (z.x - 4.0, z.y - 16.0), (z.x + 1.0, z.y - 25.0), (z.x + 9.0, z.y - 13.0), (z.x + 6.0, z.y + 3.0)]), hex(0xD8784A), hex(0xA9502F));
    // Le corps allongé, la cuisse, les pattes de devant.
    q.forme(&lisse(&[(-80.0, -8.0), (-84.0, -34.0), (-72.0, -58.0), (-44.0, -68.0), (0.0, -66.0), (40.0, -60.0), (56.0, -30.0), (50.0, -5.0), (0.0, -3.0), (-60.0, -3.0)]), clair, roux);
    pan(&q, &[(-74.0, -40.0), (-62.0, -56.0), (-40.0, -61.0), (-16.0, -61.0), (-40.0, -54.0), (-62.0, -44.0)], voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.3));
    pan(&q, &[(-24.0, -8.0), (0.0, -14.0), (40.0, -14.0), (50.0, -6.0), (0.0, -2.0), (-30.0, -2.0)], voile(0xB4603C, 0.25), voile(0xB4603C, 0.3));
    q.crayon(&courbe(&[(-34.0, -46.0), (-24.0, -32.0), (-26.0, -14.0)]), 3.4);
    let patte = |p: &Plume, v: &[(f32, f32)], c: Color, d: Color| {
        membre(p, &courbe(v), |k| 21.0 - 2.0 * k + 5.0 * (k - 0.8).max(0.0) * 4.0, c, d);
        let (x, y) = v[v.len() - 1];
        for i in [-1.0f32, 3.6] { p.crayon(&courbe(&[(x + i + 1.0, y - 3.6), (x + i + 3.0, y + 1.0), (x + i + 1.6, y + 5.6)]), 2.2); }
    };
    patte(&p4, &[(26.0, -20.0), (56.0, -15.0), (80.0, -12.0)], hex(0xF0B46C), hex(0xF7C684));
    patte(p, &[(-58.0, -14.0), (-40.0, -11.0), (-24.0, -11.0)], roux, clair);
    patte(p, &[(2.0, -22.0), (30.0, -13.0), (58.0, -11.0)], hex(0xF7C684), hex(0xFFE3A8));
    // La crinière en flammes rondes, puis les oreilles.
    let h = q.va(34.0, -80.0).plie(vec2(0.0, 24.0), 0.04 * onde(vie, 4.6, 0.8), 1.0, 1.0);
    let v = 0.035 * onde(vie, 2.7, 0.0);
    h.forme(&flammes(0.0, 0.0, 51.0, 11, 0.18, 0.2 + v), hex(0xEE9450), hex(0xB24F34));
    h.plein(&flammes(0.0, 1.0, 41.0, 10, 0.16, 0.5 - v), hex(0xF8B262), hex(0xD9703F));
    lot(&h, |l| for k in 0..11 {
        let a = 0.36 + v + k as f32 * TAU / 11.0;
        l.fil(&[Vec2::from_angle(a) * 37.0, Vec2::from_angle(a + 0.1) * 42.0, Vec2::from_angle(a + 0.24) * 47.0], fuseau(2.6), if k > 5 { hex(0xFFD08C) } else { hex(0x963F2C) });
    });
    for (s, g) in [(-1.0f32, geste(vie, 4.1, 0.5, 0.0)), (1.0, geste(vie, 5.3, 0.5, 2.0))] {
        let o = h.plie(vec2(s * 22.0, -22.0), s * 0.3 * g, 1.0, 1.0).trait_de(4.0);
        o.forme(&ellipse(s * 25.0, -28.0, 9.4, 9.0, 0.0, 20), clair, roux);
        o.plein(&ellipse(s * 25.0, -27.0, 5.0, 5.0, 0.0, 14), hex(0xF39A84), hex(0xE07C6C));
    }
    // La face ; de temps en temps, un grand bâillement.
    let g = geste(vie, 7.2, 2.4, 0.4).powf(0.7);
    h.forme(&lisse(&[(0.0, -29.0), (18.0, -26.0), (29.0, -10.0), (28.0, 8.0), (17.0, 22.0), (0.0, 27.0 + 5.0 * g), (-17.0, 22.0), (-28.0, 8.0), (-29.0, -10.0), (-18.0, -26.0)]), hex(0xFFE5AC), hex(0xF6BE74));
    h.plein(&lisse(&[(-12.0, -23.0), (0.0, -26.0), (12.0, -23.0), (8.0, -12.0), (0.0, -9.0), (-8.0, -12.0)]), voile(0xFFFFFF, 0.55), voile(0xFFFFFF, 0.0));
    if g > 0.05 {
        h.trait_de(3.2).forme(&lisse(&[(-10.0, 12.0), (0.0, 10.0), (10.0, 12.0), (10.0, 14.0 + 9.0 * g), (0.0, 16.0 + 13.0 * g), (-10.0, 14.0 + 9.0 * g)]), hex(0x9C4650), hex(0x7C3440));
        h.plein(&ellipse(0.0, 14.0 + 10.0 * g, 6.4, 4.0 * g, 0.0, 16), hex(0xF99AA0), hex(0xEE7C88));
        for x in [-5.0, 5.0] { h.plein(&poly(&[(x - 2.0, 12.0), (x + 2.0, 12.0), (x, 12.0 + 6.0 * g)]), WHITE, WHITE); }
    }
    for s in [-1.0f32, 1.0] {
        h.plein(&ellipse(s * 7.4, 10.0 - 1.4 * g, 9.4, 7.4, s * 0.2, 20), hex(0xFFFAEE), hex(0xFFEBCF));
        joue(&h, s * 20.0, 6.0, 5.4, 0xF79478);
        lot(&h, |l| for (x, y) in [(7.0, 8.0), (11.0, 10.4), (6.4, 12.4)] { l.plein(&ellipse(s * x, y, 1.1, 1.1, 0.0, 6), hex(0xC98860), hex(0xC98860)); });
        if g > 0.3 {
            h.crayon(&courbe(&[(s * 7.0, -6.0), (s * 12.0, -9.0), (s * 18.0, -5.0)]), 3.0);
        } else {
            oeil(&h, s * 12.0, -6.0, 4.6, 1.0, vie, 4.9);
        }
        h.crayon(&courbe(&[(s * 7.4, -16.2), (s * 12.0, -18.6), (s * 16.8, -16.4)]), 2.4);
    }
    h.plein(&lisse(&[(-7.0, -1.0), (0.0, -2.6), (7.0, -1.0), (4.0, 4.0), (0.0, 6.4), (-4.0, 4.0)]), hex(0xA9544C), hex(0x7E3A3A));
    if g <= 0.05 { h.crayon(&courbe(&[(-9.0, 11.6), (-4.0, 14.4), (0.0, 10.4), (4.0, 14.4), (9.0, 11.6)]), 2.8); }
    h.crayon(&poly(&[(0.0, 5.0), (0.0, 10.4)]), 2.4);
}

/// Une roue tout-terrain : le pneu et ses crampons, la jante, les boulons.
fn roue(p: &Plume, x: f32, r: f32, rot: f32) {
    let c = vec2(x, -r);
    p.forme(&ellipse(x, -r, r, r, 0.0, 28), hex(0x8A7478), hex(0x54424C));
    lot(p, |l| for k in 0..14 {
        let a = rot + k as f32 * TAU / 14.0;
        l.fil(&[c + Vec2::from_angle(a) * r * 0.78, c + Vec2::from_angle(a + 0.09) * r * 0.98], |_| 3.4, hex(0x43323C));
    });
    p.trait_de(3.6).forme(&ellipse(x, -r, r * 0.6, r * 0.6, 0.0, 24), hex(0xFFF3D8), hex(0xD9BE94));
    lot(p, |l| {
        for k in 0..5 {
            let d = Vec2::from_angle(rot + k as f32 * TAU / 5.0);
            l.plein(&ellipse(x + d.x * r * 0.39, -r + d.y * r * 0.39, r * 0.1, r * 0.1, 0.0, 10), hex(0x8A6A5A), hex(0x8A6A5A));
        }
        l.fil(&(0..7).map(|k| c + Vec2::from_angle(-2.6 + 0.17 * k as f32) * r * 0.88).collect::<Vec<_>>(), fuseau(3.0), voile(0xFFFFFF, 0.55));
    });
    p.trait_de(2.8).forme(&ellipse(x, -r, r * 0.19, r * 0.19, 0.0, 14), hex(0xF2A070), hex(0xCB6A4C));
}

fn jeep(p: &Plume, vie: Option<f32>) {
    // La poussière de la piste, derrière les roues.
    if let Some(t) = vie {
        for k in 0..10 {
            let u = (t * 0.5 + k as f32 * 0.1).fract();
            let x = if k % 2 == 0 { -84.0 } else { 44.0 } - (if k % 2 == 0 { 26.0 } else { 34.0 }) * u;
            let (r, a) = (5.0 + 13.0 * u, 0.75 * (u * PI).sin());
            p.plein(&epure(bosses(x, -4.0 - 16.0 * u * des(k, 181), r, r * 0.7, 6, 0.14, k as f32)), voile(0xFFE9C6, a), voile(0xE9B48C, a));
        }
    }
    let q = p.va(0.4 * onde(vie, 0.21, 0.0), 0.9 * onde(vie, 0.27, 0.0)).plie(vec2(0.0, -30.0), 0.008 * onde(vie, 1.3, 0.0), 1.0, 1.0);
    let (q4, q3, beige, sable, olive, mousse) = (q.trait_de(4.0), q.trait_de(3.4), hex(0xFFF0CC), hex(0xE3C08A), hex(0xBCC27A), hex(0x838B52));
    // L'antenne et son fanion.
    let a = 5.0 * onde(vie, 1.1, 0.0);
    let mat = courbe(&[(-88.0, -80.0), (-91.0, -112.0), (-94.0 - a * 0.4, -138.0), (-97.0 - a, -156.0)]);
    let z = mat[mat.len() - 1];
    q3.tige(&mat, 1.6, hex(0xB79A86));
    q3.forme(&poly(&[(z.x, z.y), (z.x + 21.0, z.y + 5.0 + a * 0.5), (z.x + 1.6, z.y + 12.0)]), hex(0xF7A072), hex(0xD96E50));
    // Les montants, les sièges, le volant.
    for v in [[(-76.0, -78.0), (-76.0, -122.0)], [(-24.0, -78.0), (-24.0, -122.0)], [(34.0, -78.0), (24.0, -122.0)]] { q4.tige(&poly(&v), 4.0, sable); }
    q.plein(&poly(&[(-20.0, -79.0), (30.0, -79.0), (21.0, -118.0), (-20.0, -118.0)]), voile(0xDDF1EE, 0.5), voile(0xFFFFFF, 0.2));
    for x in [-62.0, -10.0] {
        q4.forme(&lisse(&[(x - 9.0, -74.0), (x - 11.0, -98.0), (x - 4.0, -106.0), (x + 4.0, -103.0), (x + 7.0, -88.0), (x + 9.0, -74.0)]), hex(0xDB8E6A), hex(0xAC5E48));
        q.ligne(&courbe(&[(x - 5.0, -84.0), (x - 5.0, -96.0), (x - 2.0, -101.0)]), 2.6, voile(0xFFD9BC, 0.8));
    }
    q3.tige(&poly(&[(8.0, -96.0), (18.0, -80.0)]), 3.0, hex(0x7A5F5C));
    // La galerie et son chargement : une malle, une couverture roulée, un bidon.
    q4.forme(&arrondi(-20.0, -146.0, 40.0, 24.0, 4.0), hex(0xD79A6C), hex(0xA9684A));
    q3.forme(&arrondi(-6.0, -151.0, 12.0, 6.0, 3.0), hex(0xE9BE92), hex(0xB97F58));
    lot(&q, |l| {
        for x in [-12.0, 12.0] { l.fil(&[vec2(x, -144.0), vec2(x, -124.0)], |_| 5.0, hex(0xF2CF98)); }
        l.fil(&[vec2(-17.0, -141.0), vec2(17.0, -141.0)], fuseau(1.8), voile(0xFFFFFF, 0.5));
    });
    q4.forme(&arrondi(-72.0, -142.0, 47.0, 20.0, 9.0), hex(0xF7A98C), hex(0xCF6C58));
    q3.forme(&ellipse(-66.0, -132.0, 7.4, 9.6, 0.0, 20), hex(0xFFD2B4), hex(0xEE9A7C));
    q.crayon(&courbe(&[(-66.0, -132.0), (-63.0, -134.0), (-64.0, -137.0), (-69.0, -135.0), (-69.0, -128.0), (-65.0, -126.0)]), 2.0);
    for x in [-50.0, -36.0] { q.ligne(&poly(&[(x, -140.0), (x, -124.0)]), 4.0, hex(0xFFE4B8)); }
    q4.forme(&arrondi4(-95.0, -140.0, 18.0, 18.0, [3.0, 6.0, 2.0, 2.0]), olive, mousse);
    for x in [-91.0, -81.0] { q.crayon(&poly(&[(x, -136.0), (-172.0 - x, -126.0)]), 2.0); }
    q4.forme(&arrondi(-100.0, -125.0, 130.0, 8.0, 4.0), beige, sable);
    // La roue de secours, puis la caisse, d'une pièce, et ses passages de roue.
    q4.forme(&arrondi(-109.0, -90.0, 15.0, 44.0, 6.0), hex(0x8A7478), hex(0x54424C));
    for y in [-82.0, -74.0, -66.0, -58.0] { q.ligne(&poly(&[(-105.0, y), (-99.0, y)]), 2.4, hex(0xB49C98)); }
    let caisse = lisse2(&[&[(-97.0, -80.0), (34.0, -80.0)], &[(38.0, -76.0), (70.0, -75.0), (94.0, -70.0), (99.0, -62.0)], &[(100.0, -34.0), (-97.0, -34.0)]]);
    creux(&q, &caisse, beige, sable);
    q.plein(&poly(&[(-95.0, -54.0), (98.0, -54.0), (98.0, -36.0), (-95.0, -36.0)]), olive, mousse);
    q.ligne(&poly(&[(-94.0, -56.0), (97.0, -56.0)]), 3.0, hex(0xFFFDF2));
    q.ligne(&courbe(&[(42.0, -72.0), (66.0, -71.0), (86.0, -67.4)]), 3.2, voile(0xFFFFFF, 0.9));
    q.ligne(&poly(&[(-90.0, -75.6), (28.0, -75.6)]), 3.0, voile(0xFFFFFF, 0.8));
    for x in [-64.0, 66.0] {
        let arc = |r: f32| (0..=14).map(|k| vec2(x, -27.0) + Vec2::from_angle(-PI * k as f32 / 14.0) * r).collect::<Vec<_>>();
        q.plein(&arc(32.0), hex(0x5E444A), hex(0x7A5A58));
        membre(&q4, &arc(33.0), |_| 9.0, olive, olive);
    }
    // La portière, sa poignée, une empreinte de lion.
    q.crayon(&courbe(&[(-26.0, -79.0), (-26.0, -44.0), (-20.0, -37.0), (20.0, -37.0), (28.0, -46.0), (30.0, -79.0)]), 3.0);
    q3.forme(&arrondi(-20.0, -70.0, 13.0, 5.0, 2.4), hex(0xFFFDF4), hex(0xCBB39C));
    lot(&q, |l| for (x, y, a, b) in [(8.0, -61.0, 5.4, 4.4), (0.6, -67.0, 2.3, 2.8), (5.4, -70.4, 2.3, 2.9), (11.0, -70.4, 2.3, 2.9), (15.6, -67.0, 2.3, 2.8)] {
        l.plein(&ellipse(x, y, a, b, 0.0, 12), hex(0xC9784E), hex(0xC9784E));
    });
    // L'avant : le pare-chocs, le phare, les ouïes, et les jumelles posées sur le capot.
    lot(&q, |l| (0..3).for_each(|k| { let x = 44.0 + 7.0 * k as f32; l.fil(&[vec2(x, -69.0), vec2(x + 2.0, -61.0)], |_| 3.0, hex(0xB08A64)); }));
    if vie.is_some() { lueur(&q, 100.0, -64.0, 26.0, 20.0, voile(0xFFF4B8, 0.7 + 0.12 * onde(vie, 2.1, 0.0))); }
    q3.forme(&ellipse(94.0, -63.0, 7.6, 8.4, 0.0, 20), hex(0xFFFDEC), hex(0xFFD88C));
    q4.forme(&arrondi(82.0, -46.0, 26.0, 10.0, 4.0), hex(0xFFFDF4), hex(0xBFA893));
    let j = q3.va(56.0, -78.0).plie(Vec2::ZERO, 0.03 * onde(vie, 0.54, 0.0), 1.0, 1.0);
    for x in [-13.0, 2.0] {
        j.forme(&arrondi4(x, -21.0, 11.0, 9.0, [3.0, 3.0, 1.0, 1.0]), hex(0x9C7A6E), hex(0x6E504C));
        j.forme(&arrondi4(x - 1.5, -13.0, 14.0, 14.0, [2.0, 2.0, 3.0, 3.0]), hex(0x8A685E), hex(0x5C4242));
        j.ligne(&poly(&[(x + 2.0, -10.0), (x + 2.0, -2.0)]), 2.2, voile(0xFFE6D2, 0.7));
    }
    for x in [-64.0, 66.0] { roue(p, x, 27.0, vie.unwrap_or(0.0) * 2.2 + x); }
}

/// Un contour aux coins francs : des courbes mises bout à bout.
fn lisse2(c: &[&[(f32, f32)]]) -> Vec<Vec2> {
    c.iter().flat_map(|c| if c.len() == 2 { poly(c) } else { courbe(c) }).collect()
}
