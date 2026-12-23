//! « La Banquise » : le Grand Nord, juste avant l'aube, quand la mer est lisse entre les plaques de glace. La surprise :
//! une aurore boréale ondule dans tout le ciel, et jusque dans l'eau.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "La Banquise",
    objets: [
        Objet { nom: "Le pingouin", pluriel: false, l: 114.0, h: 152.0, x: 416.0, y: 777.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -52.0), dessin: pingouin },
        Objet { nom: "L'anorak", pluriel: false, l: 136.0, h: 196.0, x: 343.0, y: 412.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -90.0), dessin: anorak },
        Objet { nom: "La canne à pêche", pluriel: false, l: 150.0, h: 180.0, x: 283.0, y: 766.0, g: 1.0, pose: Pose::Sol, numero: (48.0, -51.0), dessin: canne },
        Objet { nom: "Le morse", pluriel: false, l: 200.0, h: 142.0, x: 106.0, y: 775.0, g: 1.0, pose: Pose::Sol, numero: (-10.0, -40.0), dessin: morse },
        Objet { nom: "Le narval", pluriel: false, l: 156.0, h: 178.0, x: 333.0, y: 590.0, g: 1.0, pose: Pose::Air, numero: (0.0, -50.0), dessin: narval },
        Objet { nom: "L'iceberg", pluriel: false, l: 224.0, h: 288.0, x: 531.0, y: 412.0, g: 1.0, pose: Pose::Air, numero: (20.0, -120.0), dessin: iceberg },
        Objet { nom: "L'igloo", pluriel: false, l: 224.0, h: 138.0, x: 530.0, y: 560.0, g: 1.0, pose: Pose::Sol, numero: (30.0, -60.0), dessin: igloo },
        Objet { nom: "L'ours polaire", pluriel: false, l: 162.0, h: 200.0, x: 557.0, y: 775.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -70.0), dessin: ours },
        Objet { nom: "La motoneige", pluriel: false, l: 236.0, h: 158.0, x: 130.0, y: 556.0, g: 1.0, pose: Pose::Sol, numero: (30.0, -58.0), dessin: motoneige },
        Objet { nom: "La station polaire", pluriel: false, l: 262.0, h: 340.0, x: 138.0, y: 384.0, g: 1.0, pose: Pose::Sol, numero: (10.0, -100.0), dessin: station },
    ],
    ordre: [9, 5, 1, 8, 6, 4, 2, 3, 7, 0],
    vide: [(0xE3E8F8, 0x6474AE), (0xC9D3F0, 0x5468A6)],
    encre: 0x37456E,
    ombre: (0x5A68A8, 0.26),
    decor,
    devant,
};

// ----- Quelques outils de plus -----

/// La courbe ouverte du crayon, sans ses points presque alignés.
fn courbe(v: &[(f32, f32)]) -> Vec<Vec2> {
    let q = crate::plume::courbe(v);
    epure(&q, 0.12).into_iter().map(|i| q[i]).collect()
}

/// Beaucoup de petits détails en un seul maillage : les facettes, les reflets, les poils.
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

    fn rond(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        self.plein(&ellipse(x, y, rx, ry, 0.0, if rx > 5.0 { 14 } else { 8 }), c, c);
    }

    /// Une lueur ronde, qui s'éteint vers son bord.
    fn flou(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        self.verse(42);
        let k = self.v.len() as u16;
        self.sommet(vec2(x, y), c);
        for i in 0..14u16 {
            let d = Vec2::from_angle(i as f32 / 14.0 * TAU);
            self.sommet(vec2(x + d.x * rx, y + d.y * ry), alpha(c, 0.0));
            self.i.extend([k, k + i + 1, k + (i + 1) % 14 + 1]);
        }
    }

    /// Un fil dont l'épaisseur va selon `l(k)`, de 0 à son départ à 1 au bout.
    fn fil(&mut self, q: &[Vec2], l: impl Fn(f32) -> f32, c: Color) {
        let n = q.len();
        self.grille(n, 2, |i, j| {
            let d = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).normalize_or_zero();
            (q[i] + d.perp() * l(i as f32 / (n - 1) as f32) * (j as f32 - 0.5), c)
        });
    }

    /// Un trait droit, de l'épaisseur `a` à l'épaisseur `b`.
    fn droit(&mut self, u: (f32, f32), v: (f32, f32), a: f32, b: f32, c: Color) {
        self.fil(&[u.into(), v.into()], |k| a + (b - a) * k, c);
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
    lot(p, |l| {
        l.plein(&ellipse(x, y, r, r * 1.16, 0.0, 14), p.encre, p.encre);
        l.rond(x + s * r * 0.32, y - r * 0.46, r * 0.38, r * 0.38, WHITE);
        l.rond(x - s * r * 0.3, y + r * 0.42, r * 0.2, r * 0.2, voile(0xFFFFFF, 0.7));
    });
}

fn joue(p: &Plume, x: f32, y: f32, r: f32, c: u32) {
    p.plein(&ellipse(x, y, r, r * 0.68, 0.0, 14), voile(c, 0.8), voile(c, 0.8));
}

/// Une épaisseur nulle aux deux bouts : un pli, un reflet, une ride de neige.
fn fuseau(e: f32) -> impl Fn(f32) -> f32 {
    move |k| 0.4 + e * (k * PI).sin()
}

/// Un mélange de couleurs, transparence comprise.
fn mix4(a: Color, b: Color, k: f32) -> Color {
    Color { a: a.a + (b.a - a.a) * k, ..mix(a, b, k) }
}

/// La hauteur de la ligne brisée `v` en `x`.
fn ligne_en(v: &[(f32, f32)], x: f32) -> f32 {
    let k = v.windows(2).find(|w| x <= w[1].0).unwrap_or(&v[v.len() - 2..]);
    k[0].1 + (k[1].1 - k[0].1) * ((x - k[0].0) / (k[1].0 - k[0].0).max(0.01)).clamp(0.0, 1.0)
}

// ----- Le décor -----

const HORIZON: f32 = 338.0;
/// Là où le soleil va se lever, juste sous l'horizon.
const AUBE: f32 = 402.0;

fn ciel(p: &Plume, t: f32, fete: f32) {
    degrade(p, 0.0, L, &[(0.0, 0x8F98D2), (84.0, 0xAEA6DA), (176.0, 0xD2B2DB), (258.0, 0xF3C4D3), (312.0, 0xFFDACF), (HORIZON + 4.0, 0xFFEBD6)]);
    lot(p, |l| {
        l.flou(AUBE, HORIZON, 330.0, 170.0, voile(0xFFE9CF, 0.75));
        l.flou(AUBE, HORIZON, 150.0, 74.0, voile(0xFFF6E2, 0.9));
        // Les étoiles s'éteignent, les plus basses d'abord ; l'aurore les ravive.
        for k in 0..46 {
            let (x, y) = (des(k, 1) * L, 4.0 + 236.0 * des(k, 2).powf(1.4));
            let a = ((0.9 - y / 230.0).max(0.0) + 0.5 * fete) * (0.7 + 0.3 * (t * (0.7 + des(k, 3)) + k as f32 * 2.0).sin());
            let r = 1.1 + 2.1 * des(k, 4).powi(3);
            for (u, v) in [(2.0, 0.55), (0.55, 2.0)] { l.plein(&[vec2(x - r * u, y), vec2(x, y - r * v), vec2(x + r * u, y), vec2(x, y + r * v)], voile(0xFFFFFF, a), voile(0xFFFFFF, a)); }
        }
    });
}

/// De longs nuages d'avant l'aube, effilés, roses par-dessous.
fn nuages(p: &Plume, t: f32, a: f32) {
    lot(p, |l| for (k, (x, y, w, h)) in [(330.0f32, 262.0f32, 104.0f32, 6.0f32), (120.0, 236.0, 150.0, 8.0), (420.0, 206.0, 120.0, 7.0), (600.0, 172.0, 120.0, 9.0), (330.0, 128.0, 92.0, 7.0), (30.0, 150.0, 110.0, 8.0), (560.0, 290.0, 130.0, 6.0), (230.0, 296.0, 90.0, 4.0)].into_iter().enumerate() {
        let x = x + 12.0 * (t * 0.05 + k as f32 * 1.9).sin();
        let s = if k % 2 == 1 { -1.0 } else { 1.0 };
        let q = [(-1.0f32, 0.1f32), (-0.6, -0.34), (-0.34, -0.5), (-0.1, -1.0), (0.2, -0.8), (0.44, -0.3), (1.0, 0.0), (0.5, 0.5), (-0.3, 0.6)].map(|(a, b)| (x + s * a * w, y + b * h));
        l.plein(&lisse(&q), voile(0xD9BCE2, 0.5 * a), voile(0xFFD9D2, 0.85 * a));
    });
}

/// Un rideau d'aurore, de `y` vers le haut (ou vers le bas dans l'eau, `s` = -1) : des plis qui glissent, des rayons.
fn rideau(l: &mut Lot, k: f32, t: f32, [y, h, am, a]: [f32; 4], [c, d, e]: [u32; 3], s: f32) {
    const N: usize = 74;
    l.grille(5, N, |i, j| {
        let u = -40.0 + (L + 80.0) * j as f32 / (N - 1) as f32;
        let x = u + 26.0 * (u * 0.017 + t * 0.17 + k * 1.7).sin();
        let b = y + am * (u * 0.0098 + k * 2.1 + t * 0.13).sin() + am * 0.45 * (u * 0.024 - k * 1.3 - t * 0.1).sin();
        let r = 0.6 + 0.24 * (u * 0.082 + t * 0.34 + k).sin() + 0.24 * (u * 0.23 - t * 0.27 + k * 3.0).sin();
        let bord = ((u + 40.0) / 120.0).min((L + 40.0 - u) / 120.0).clamp(0.25, 1.0);
        let (dy, c, v) = [(9.0, hex(c), 0.0), (0.0, mele(c, 0xFFFFFF, 0.3), 1.15), (-0.12 * h, hex(c), 0.95), (-0.42 * h * (0.7 + 0.5 * r), hex(d), 0.6), (-h * (0.6 + 0.7 * r), hex(e), 0.0)][i];
        let yy = b + dy;
        (vec2(x, if s > 0.0 { yy } else { HORIZON + (HORIZON - yy) * 0.62 }), alpha(c, (a * v * r * bord).clamp(0.0, 1.0)))
    });
}

const VERT: [u32; 3] = [0x86F7B4, 0x5FE6CB, 0x8E9BF2];
const ROSE: [u32; 3] = [0x7CF0D6, 0xB49CF4, 0xFA92D2];

fn aurore(p: &Plume, t: f32, a: f32, s: f32) {
    lot(p, |l| {
        if s > 0.0 { l.nappe(0.0, L, 1, |_| 0.0, |_| 320.0, voile(0x3D4794, 0.8 * a), voile(0x7D6CB4, 0.05 * a)); }
        for (k, v, c) in [(0.0, [104.0, 130.0, 24.0, 0.66], ROSE), (1.0, [168.0, 150.0, 30.0, 0.86], VERT), (4.1, [214.0, 190.0, 34.0, 0.55], ROSE), (2.6, [252.0, 150.0, 22.0, 0.9], VERT)] {
            rideau(l, k, t, [v[0], v[1], v[2], v[3] * a], c, s);
        }
    });
}

/// Des sternes, haut dans le ciel, qui planent en battant à peine des ailes.
fn sternes(p: &Plume, t: f32) {
    lot(p, |l| for (k, (x, y, r)) in [(352.0f32, 92.0f32, 11.0f32), (384.0, 74.0, 9.0), (412.0, 96.0, 8.0), (440.0, 62.0, 7.0), (330.0, 64.0, 7.0)].into_iter().enumerate() {
        let u = k as f32 * 1.7;
        let (x, y) = (x + 22.0 * (t * 0.09 + u * 0.2).sin(), y + 6.0 * (t * 0.21 + u).sin());
        let b = r * (0.34 + 0.3 * (t * 2.3 + u).sin());
        for s in [-1.0f32, 1.0] { l.fil(&courbe(&[(x, y), (x + s * r * 0.5, y - b), (x + s * r * 1.25, y - b * 0.3)]), |k| 3.0 - 2.4 * k, hex(0xF7F3FF)); }
        l.plein(&lisse(&[(x - r * 0.3, y + 1.0), (x, y - 1.6), (x + r * 0.5, y + 0.4), (x, y + 2.2)]), hex(0xFFFFFF), hex(0xC9CCEC));
    });
}

/// Une falaise de glace au loin, de `x0` à `x1` : des pans dressés, tour à tour clairs et dans l'ombre.
fn falaise(l: &mut Lot, x0: f32, x1: f32, y: f32, h: f32, sel: u32, [clair, sombre, pied]: [u32; 3]) {
    let (mut x, mut k) = (x0, 0);
    while x < x1 {
        let w = 9.0 + 17.0 * des(k, sel);
        let bout = ((x - x0) / 60.0).min((x1 - x) / 60.0).clamp(0.12, 1.0).powf(0.6);
        let (a, b) = (h * bout * (0.78 + 0.3 * des(k, sel + 1)), h * bout * (0.78 + 0.3 * des(k + 1, sel + 1)));
        let c = hex(if des(k, sel + 2) > 0.45 { clair } else { sombre });
        l.grille(2, 2, |i, j| (vec2(x + w * j as f32 + 0.4 * j as f32, if i == 0 { y - if j == 0 { a } else { b * 0.96 } } else { y }), if i == 0 { c } else { hex(pied) }));
        l.droit((x, y - a), (x + w, y - b * 0.96), 2.6, 2.6, voile(0xFFF6F4, 0.8));
        if k % 2 == 0 { l.droit((x + w * 0.5, y - a * 0.8), (x + w * 0.36, y - a * 0.2), 1.6, 0.4, voile(0x9AA0D6, 0.5)); }
        x += w;
        k += 1;
    }
}

fn mer(p: &Plume, t: f32, fete: f32) {
    lot(p, |l| {
        falaise(l, -30.0, 372.0, HORIZON + 1.0, 30.0, 11, [0xE9CFE2, 0xCDB9DE, 0xF6DADF]);
        falaise(l, 430.0, 700.0, HORIZON + 1.0, 42.0, 21, [0xE6CCE2, 0xC3B4DE, 0xF2D6E0]);
    });
    degrade(p, 0.0, L, &[(HORIZON, 0xF9D9D6), (354.0, 0xD8C3E2), (396.0, 0xA8AEDD), (470.0, 0x8397CF), (600.0, 0x6985C2), (H, 0x5474B2)]);
    // Le reflet des falaises, celui de l'aube, tout droit, et l'aurore qui descend dans l'eau.
    lot(p, |l| {
        for (x0, x1, h) in [(-30.0, 372.0, 24.0), (430.0, 700.0, 34.0)] { l.nappe(x0, x1, 12, |_| HORIZON + 1.0, |x| HORIZON + h * (0.8 + 0.3 * (x * 0.13).sin()), voile(0xCDB9DE, 0.75), voile(0xCDB9DE, 0.0)); }
        l.flou(AUBE, HORIZON + 40.0, 74.0, 250.0, voile(0xFFDDD0, 0.62));
        l.flou(AUBE - 30.0, 560.0, 130.0, 130.0, voile(0xD9B4DC, 0.4));
    });
    if fete > 0.0 { aurore(p, t, 0.72 * fete, -1.0); }
    lot(p, |l| {
        for k in 0..44 {
            let u = (k as f32 + des(k, 41)) / 44.0;
            let y = HORIZON + 7.0 + 330.0 * u.powf(1.3);
            let x = AUBE - 40.0 * u + (des(k, 42) - 0.5) * (30.0 + 120.0 * u) + 3.0 * (t * 0.5 + k as f32).sin();
            let s = 0.5 + 0.5 * (t * (0.5 + 0.4 * des(k, 43)) + k as f32 * 2.4).sin();
            l.rond(x, y, (6.0 + 18.0 * u) * (0.7 + 0.4 * s), 0.8 + 1.1 * u, voile(0xFFF0E6, (0.24 + 0.4 * s) * (1.0 - 0.4 * u)));
        }
        // Des rides fines et plates, claires et sombres.
        for k in 0..58 {
            let u = (k as f32 + des(k, 51)) / 58.0;
            let (x, y, w) = (des(k, 52) * L + (3.0 + 8.0 * u) * (t * 0.25 + k as f32 * 1.3).sin(), HORIZON + 14.0 + 360.0 * u, 10.0 + 34.0 * u * (0.5 + des(k, 53)));
            let c = if k % 3 == 0 { voile(0x4D63A8, 0.32) } else { voile(0xEAF0FF, 0.26 + 0.16 * (t * 0.5 + k as f32).sin()) };
            l.plein(&[vec2(x - w, y), vec2(x - w * 0.3, y - 0.8 - u), vec2(x + w * 0.4, y - 0.7 - u), vec2(x + w, y), vec2(x + w * 0.2, y + 0.8 + u)], c, c);
        }
    });
}

/// Une plaque de glace : ce qu'on en voit sous l'eau, son bord épais et turquoise, puis son dessus, de la ligne du fond à
/// celle de devant. `e` : l'épaisseur du bord.
fn plaque(l: &mut Lot, fond: &[(f32, f32)], front: &[(f32, f32)], e: f32, sel: u32) {
    let (x0, x1) = (front[0].0, front[front.len() - 1].0);
    l.nappe(x0 + 4.0, x1 - 4.0, 16, |x| ligne_en(front, x) + e * 0.7, |x| ligne_en(front, x) + e * (2.1 + 0.5 * (x * 0.06).sin()), voile(0x86DCE4, 0.75), voile(0x6FC4DC, 0.0));
    // Le bord, taillé en facettes.
    for (k, w) in front.windows(2).enumerate() {
        let n = (((w[1].0 - w[0].0) / 17.0).round() as usize).max(1);
        for i in 0..n {
            let s = sel + 7 * k as u32 + i as u32;
            let v = |a: f32| { let u = (i as f32 + a) / n as f32; vec2(w[0].0 + (w[1].0 - w[0].0) * u, w[0].1 + (w[1].1 - w[0].1) * u) };
            let (a, b, h) = (v(0.0), v(1.0), |s: u32| e * (0.86 + 0.28 * des(s, 61)));
            let ombre = if w[1].1 > w[0].1 { 0.16 } else { 0.42 } + 0.3 * des(s, 62);
            l.grille(2, 2, |i, j| {
                let q = if j == 0 { a } else { b };
                (q + vec2(0.0, if i == 0 { 0.0 } else { h(s + j as u32) }), if i == 0 { mele(0xD6F6F3, 0x8FD2E2, ombre) } else { mele(0x7CCBDD, 0x4C96C4, ombre) })
            });
            if des(s, 63) > 0.5 { l.droit((a.x + 3.0, a.y + 2.0), (a.x + 1.0, a.y + e * 0.8), 1.8, 0.5, voile(0xFFFFFF, 0.6)); }
        }
    }
    // Le dessus : la neige, rose vers l'aube, bleue vers nous.
    let mut xs: Vec<f32> = fond.iter().chain(front).map(|v| v.0).filter(|&x| x >= x0 && x <= x1).collect();
    xs.sort_by(f32::total_cmp);
    xs.dedup();
    l.grille(xs.len(), 4, |i, j| {
        let (a, b, k) = (ligne_en(fond, xs[i]), ligne_en(front, xs[i]), [0.0, 0.3, 0.75, 1.0][j]);
        (vec2(xs[i], a + (b - a) * k), hex([0xF9E4EC, 0xEAE4F6, 0xD6DEF5, 0xE6EEFB][j]))
    });
    let bord = |v: &[(f32, f32)], dy: f32| v.iter().map(|&(x, y)| vec2(x, y + dy)).collect::<Vec<_>>();
    l.fil(&bord(fond, 0.6), |_| 1.8, voile(0xFFFFFF, 0.8));
    l.fil(&bord(front, 0.0), |_| 3.0, hex(0xFDFEFF));
    // Des fissures, turquoise, qui partent du bord.
    for k in 0..((x1 - x0) / 84.0) as u32 {
        let x = x0 + (x1 - x0) * (k as f32 + 0.3 + 0.5 * des(k, sel + 67)) / ((x1 - x0) / 84.0);
        let (y, h, s) = (ligne_en(front, x), (ligne_en(front, x) - ligne_en(fond, x)) * (0.3 + 0.25 * des(k, sel + 68)), if des(k, sel + 69) > 0.5 { 1.0 } else { -1.0 });
        let q = [vec2(x, y), vec2(x + s * h * 0.35, y - h * 0.3), vec2(x + s * h * 0.2, y - h * 0.55), vec2(x + s * h * 0.8, y - h)];
        l.fil(&q, |k| 4.0 - 3.6 * k, hex(0x9BD8E6));
        l.fil(&q.map(|v| v + vec2(-1.6, 0.6)), |k| 1.4 - 1.2 * k, voile(0xFFFFFF, 0.9));
        l.fil(&[q[1], q[1] + vec2(-s * h * 0.4, -h * 0.22)], |k| 2.4 - 2.0 * k, hex(0x9BD8E6));
    }
    // Les rides que le vent creuse dans la neige, et ses paillettes.
    let dedans = |k: u32, m: f32| { let x = x0 + (x1 - x0) * des(k, sel + 64); let (a, b) = (ligne_en(fond, x) + m, ligne_en(front, x) - m); (x, a + (b - a) * des(k, sel + 65), b > a) };
    let n = ((x1 - x0) * 0.11) as u32;
    for k in 0..n {
        let ((x, y, ok), w) = (dedans(k, 7.0), 9.0 + 20.0 * des(k, sel + 66));
        if ok {
            l.fil(&courbe(&[(x - w, y), (x - w * 0.3, y - 2.6), (x + w * 0.4, y - 0.6), (x + w, y - 2.4)]), fuseau(2.6), voile(0xA9B8E6, 0.5));
            l.fil(&courbe(&[(x - w * 0.9, y - 2.0), (x - w * 0.3, y - 4.4), (x + w * 0.4, y - 2.6)]), fuseau(1.6), voile(0xFFFFFF, 0.9));
        }
    }
}

/// Un glaçon qui dérive : son dessus, son flanc, son reflet.
fn glacon(l: &mut Lot, x: f32, y: f32, r: f32, sel: u32) {
    let q: Vec<Vec2> = (0..7).map(|i| vec2(x, y) + Vec2::from_angle(i as f32 * TAU / 7.0 + des(sel, 71)) * r * (0.78 + 0.3 * des(sel + i, 72)) * vec2(1.0, 0.36)).collect();
    let bas = |d: f32| q.iter().map(|v| *v + vec2(0.0, d)).collect::<Vec<_>>();
    l.flou(x, y + r * 0.5, r * 1.2, r * 0.7, voile(0x8FE0E6, 0.7));
    l.plein(&bas(r * 0.3), hex(0x9ADDE4), hex(0x5AA6CE));
    l.plein(&bas(r * 0.14), hex(0xB9ECEC), hex(0x74BCD8));
    l.plein(&q, hex(0xFBEFF5), hex(0xDDE6F8));
}

/// Une nappe de brume autour de la hauteur `y`, qui glisse et s'effiloche.
fn brume(l: &mut Lot, y: f32, h: f32, c: Color, t: f32, sel: f32) {
    l.grille(27, 3, |i, j| {
        let x = i as f32 / 26.0 * L;
        let u = x * 0.0105 + sel - t * 0.05;
        let d = (0.5 + 0.36 * u.sin() + 0.2 * (u * 2.3 + sel).sin()).clamp(0.0, 1.0);
        let m = y + 5.0 * (u * 1.7 + 1.0).sin();
        (vec2(x, [m - h * (0.5 + 0.5 * d), m, m + h * 0.6][j]), alpha(c, if j == 1 { c.a * d } else { 0.0 }))
    });
}

/// Les quatre plaques, du fond vers l'avant : la ligne du fond, celle de devant, l'épaisseur.
const PLAQUES: [(&[(f32, f32)], &[(f32, f32)], f32); 4] = [
    (&[(-10.0, 356.0), (110.0, 358.0), (230.0, 361.0), (330.0, 368.0), (396.0, 384.0), (420.0, 400.0)], &[(-10.0, 412.0), (56.0, 416.0), (120.0, 411.0), (206.0, 420.0), (262.0, 417.0), (330.0, 429.0), (392.0, 419.0), (420.0, 400.0)], 13.0),
    (&[(398.0, 550.0), (430.0, 526.0), (500.0, 514.0), (580.0, 510.0), (660.0, 514.0)], &[(398.0, 550.0), (424.0, 566.0), (486.0, 576.0), (536.0, 569.0), (604.0, 577.0), (660.0, 570.0)], 19.0),
    (&[(-10.0, 502.0), (70.0, 498.0), (160.0, 503.0), (226.0, 514.0), (268.0, 540.0)], &[(-10.0, 566.0), (48.0, 574.0), (112.0, 568.0), (188.0, 578.0), (240.0, 564.0), (268.0, 540.0)], 21.0),
    (&[(-10.0, 676.0), (60.0, 664.0), (150.0, 672.0), (224.0, 694.0), (300.0, 706.0), (372.0, 700.0), (440.0, 676.0), (520.0, 660.0), (600.0, 654.0), (660.0, 658.0)], &[(-10.0, 781.0), (80.0, 787.0), (180.0, 782.0), (270.0, 788.0), (350.0, 782.0), (430.0, 789.0), (520.0, 783.0), (600.0, 788.0), (660.0, 782.0)], 30.0),
];

fn decor(p: &Plume, e: &Etat) {
    let (t, fete) = (e.heure(), e.surprise());
    ciel(p, t, fete);
    if fete > 0.0 { aurore(p, t, fete, 1.0); }
    nuages(p, t, 1.0 - 0.55 * fete);
    sternes(p, t);
    mer(p, t, fete);
    lot(p, |l| {
        brume(l, HORIZON + 4.0, 26.0, voile(0xFFF1EC, 0.9), t, 0.6);
        for (k, (x, y, r)) in [(430.0, 366.0, 9.0), (404.0, 356.0, 6.0), (640.0, 372.0, 12.0), (300.0, 456.0, 12.0), (420.0, 452.0, 10.0), (268.0, 474.0, 8.0), (404.0, 486.0, 14.0), (642.0, 462.0, 16.0), (290.0, 640.0, 20.0), (404.0, 622.0, 17.0), (446.0, 636.0, 11.0), (34.0, 628.0, 22.0), (92.0, 640.0, 13.0), (212.0, 632.0, 12.0), (560.0, 624.0, 18.0), (626.0, 630.0, 12.0), (30.0, 460.0, 16.0)].into_iter().enumerate() {
            glacon(l, x + 5.0 * (t * 0.13 + k as f32 * 1.7).sin(), y + 1.2 * (t * 0.6 + k as f32).sin(), r, k as u32 * 9);
        }
        for (k, (fond, front, e)) in PLAQUES.iter().enumerate() {
            plaque(l, fond, front, *e, 100 * k as u32);
            // L'aurore verdit la neige.
            if fete > 0.0 { l.grille(25, 2, |i, j| {
                let x = (front[0].0 + (front[front.len() - 1].0 - front[0].0) * i as f32 / 24.0).clamp(-10.0, 660.0);
                let a = 0.3 + 0.24 * (x * 0.021 + t * 0.17 + k as f32).sin();
                (vec2(x, ligne_en(if j == 0 { fond } else { front }, x)), voile([0x7DF0C4, 0xB49CF4][j], a * fete * [1.0, 0.7][j]))
            }); }
            if k == 0 { brume(l, 430.0, 24.0, voile(0xF4E9F8, 0.55), t, 2.2); }
            if k == 2 { brume(l, 600.0, 34.0, voile(0xE6ECFC, 0.55), t, 4.0); }
        }
    });
}

/// Un éclat de glace dressé, pied en (`x`, `y`), haut de `h`, penché de `d` : une face au jour, une à l'ombre.
fn eclat(l: &mut Lot, x: f32, y: f32, w: f32, h: f32, d: f32) {
    let v = |a: f32, b: f32| vec2(x + a * w + d * b, y - h * b);
    l.plein(&[v(-0.5, 0.0), v(-0.42, 0.72), v(0.06, 1.0), v(0.12, 0.6), v(0.1, 0.0)], hex(0xF4FDFD), hex(0x9FE0E8));
    l.plein(&[v(0.1, 0.0), v(0.12, 0.6), v(0.06, 1.0), v(0.5, 0.64), v(0.5, 0.0)], hex(0xA9DDEC), hex(0x5C9ECB));
    l.fil(&[v(-0.42, 0.72), v(0.06, 1.0), v(0.5, 0.64)], |_| 1.8, WHITE);
    l.fil(&[v(0.06, 1.0), v(0.12, 0.6), v(0.1, 0.05)], |k| 1.8 - 1.2 * k, voile(0xFFFFFF, 0.9));
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    lot(p, |l| {
        // Deux bouquets de glace dressée ferment les coins.
        for (x, w, h, d) in [(30.0, 13.0, 20.0, 7.0), (4.0, 19.0, 54.0, -3.0), (18.0, 16.0, 36.0, 4.0), (44.0, 10.0, 12.0, 5.0), (616.0, 13.0, 18.0, -6.0), (644.0, 19.0, 52.0, 3.0), (630.0, 16.0, 34.0, -4.0), (602.0, 10.0, 11.0, -4.0)] { eclat(l, x, 803.0, w, h, d); }
        // Des grains de givre, qui dérivent et brillent à tour de rôle.
        for k in 0..34 {
            let (x, y) = ((des(k, 231) * 700.0 + t * (4.0 + 6.0 * des(k, 232))) % 700.0 - 26.0, (des(k, 233) * 820.0 + t * (3.0 + 4.0 * des(k, 235))) % 820.0 - 10.0);
            l.rond(x, y, 1.2 + 1.6 * des(k, 234), 1.2 + 1.6 * des(k, 234), voile(0xFFFFFF, 0.45 + 0.4 * (t * 0.9 + k as f32 * 2.1).sin()));
        }
    });
}

// ----- Les objets -----

/// Les congères du pied : un petit tas de neige.
fn congere(p: &Plume, x: f32, l: f32, h: f32) {
    p.forme(&lisse(&[(x - l, 0.0), (x - l * 0.8, -h * 0.6), (x - l * 0.2, -h), (x + l * 0.45, -h * 0.8), (x + l * 0.86, -h * 0.42), (x + l, 0.0), (x, 3.0)]), hex(0xFFFDFB), hex(0xC9D5F2));
}

fn station(p: &Plume, vie: Option<f32>) {
    let (q4, q3) = (p.trait_de(4.0), p.trait_de(3.2));
    let (blanc, gris) = (hex(0xFFFAF4), hex(0xBAC4E4));
    let feu = 0.86 + 0.14 * onde(vie, 3.1, 0.0);
    // L'éolienne, sur le toit : son mât, son rotor.
    membre(&q4, &poly(&[(-85.0, -146.0), (-85.0, -288.0)]), |k| 15.0 - 5.0 * k, blanc, gris);
    let r = q3.va(-85.0, -288.0).plie(Vec2::ZERO, vie.unwrap_or(0.0) * 1.15, 0.88, 0.88);
    for k in 0..3 {
        let a = r.plie(Vec2::ZERO, k as f32 * TAU / 3.0, 1.0, 1.0);
        a.forme(&lisse(&[(-3.0, -4.0), (-7.0, -17.0), (-4.6, -38.0), (0.0, -49.0), (3.4, -36.0), (3.6, -4.0)]), hex(0xFFFDFA), hex(0xD5DCF2));
        a.plein(&poly(&[(-3.0, -36.0), (2.6, -36.0), (0.0, -46.0)]), hex(0xF58E66), hex(0xF58E66));
    }
    q3.forme(&ellipse(-85.0, -288.0, 7.0, 7.0, 0.0, 18), hex(0xFFB98A), hex(0xE27450));
    // L'antenne, son drapeau uni, ses haubans, sa lampe qui bat doucement.
    for x in [-34.0, 62.0] { p.crayon(&poly(&[(14.0, -286.0), (x, -200.0)]), 2.0); }
    membre(&q3, &poly(&[(14.0, -196.0), (14.0, -312.0)]), |k| 10.0 - 3.0 * k, hex(0xF4F6FE), hex(0xAFBADD));
    for (y, l) in [(-250.0, 13.0), (-266.0, 9.0)] { q3.tige(&poly(&[(14.0 - l, y), (14.0 + l, y)]), 2.2, hex(0xE4E9F8)); }
    let v = |u: f32| 4.0 * u * onde(vie, 1.5, -4.4 * u) - 7.0 * u * (1.0 - u);
    let bord = |y: f32, s: f32| (0..=6).map(move |i| if s > 0.0 { i } else { 6 - i } as f32 / 6.0).map(|u| vec2(17.0 + 45.0 * u, y + v(u))).collect::<Vec<_>>();
    q4.forme(&[bord(-308.0, 1.0), bord(-280.0, -1.0)].concat(), hex(0x8FE0D6), hex(0x4DB0BC));
    p.ligne(&(1..6).map(|i| i as f32 / 6.0).map(|u| vec2(17.0 + 45.0 * u, -302.0 + v(u))).collect::<Vec<_>>(), 2.6, voile(0xFFFFFF, 0.6));
    let b = 0.55 + 0.45 * onde(vie, 2.6, 0.0);
    lueur(p, 14.0, -316.0, 20.0, 20.0, voile(0xFF9A8A, 0.75 * b));
    q3.forme(&ellipse(14.0, -316.0, 5.6, 6.0, 0.0, 16), mele(0xF08A80, 0xFFD2C0, b), mele(0xD8504E, 0xFF8A78, b));
    // Le dôme du radar : une boule de triangles.
    q4.forme(&arrondi(60.0, -160.0, 52.0, 14.0, 4.0), hex(0xE9EDFA), hex(0xA9B5DC));
    let (c, m) = (vec2(86.0, -186.0), |i: i32, r: f32| vec2(86.0, -186.0) + Vec2::from_angle(i as f32 * TAU / 10.0 - PI * 0.5) * r);
    p.forme(&ellipse(c.x, c.y, 34.0, 34.0, 0.0, 34), hex(0xFFFDFA), hex(0xC0CBEC));
    lot(p, |l| {
        l.plein(&(0..12).map(|i| c + Vec2::from_angle(-0.5 + i as f32 * 0.21) * 31.4).collect::<Vec<_>>(), voile(0x8D9BD2, 0.05), voile(0x8D9BD2, 0.5));
        for i in 0..5 {
            for (a, b) in [(m(2 * i, 15.0), m(2 * i + 2, 15.0)), (m(2 * i, 15.0), m(2 * i, 31.6)), (m(2 * i, 15.0), m(2 * i + 1, 31.6)), (m(2 * i, 15.0), m(2 * i - 1, 31.6)), (c, m(2 * i, 15.0))] { l.droit((a.x, a.y), (b.x, b.y), 1.8, 1.8, hex(0x93A1D0)); }
        }
        l.fil(&(0..7).map(|i| c + Vec2::from_angle(-2.75 + 0.2 * i as f32) * 25.0).collect::<Vec<_>>(), fuseau(5.0), WHITE);
    });
    // La salle de veille, vitrée, où une chouette des neiges prend son quart.
    q4.forme(&poly(&[(-48.0, -146.0), (-56.0, -192.0), (-48.0, -200.0), (48.0, -200.0), (54.0, -192.0), (48.0, -146.0)]), hex(0xFFFBF6), hex(0xC8D1EC));
    q3.forme(&poly(&[(-42.0, -157.0), (-47.0, -188.0), (45.0, -188.0), (41.0, -157.0)]), mele(0xFFC987, 0xFFEFB4, feu), mele(0xF2A05E, 0xFFCB7E, feu));
    let o = q3.va(-1.0 + 1.6 * onde(vie, 5.6, 0.0), -157.0).plie(Vec2::ZERO, 0.08 * onde(vie, 5.6, 1.2), 1.0, 1.0).trait_de(2.8);
    o.forme(&lisse(&[(-14.0, 0.0), (-13.0, -15.0), (-8.0, -24.0), (0.0, -26.0), (8.0, -24.0), (13.0, -15.0), (14.0, 0.0)]), hex(0xFFFFFF), hex(0xDDE4F6));
    lot(&o, |l| {
        for x in [-5.4, 5.4] { l.rond(x, -15.0, 4.6, 4.8, hex(0xFFC95C)); l.rond(x, -15.0, 2.4, 2.8, p.encre); l.rond(x + 0.9, -16.4, 0.9, 0.9, WHITE); }
        l.plein(&poly(&[(-2.0, -12.0), (2.0, -12.0), (0.0, -7.4)]), hex(0x6E7BA8), hex(0x6E7BA8));
        for (x, y) in [(-7.0, -4.0), (0.0, -4.6), (7.0, -4.0)] { l.fil(&courbe(&[(x - 2.6, y), (x, y + 2.0), (x + 2.6, y)]), fuseau(1.2), hex(0x9AA6CC)); }
    });
    p.plein(&poly(&[(-40.0, -157.0), (-45.0, -188.0), (-32.0, -188.0), (-22.0, -157.0)]), voile(0xFFFFFF, 0.45), voile(0xFFFFFF, 0.1));
    for x in [-19.0, 17.0] { p.crayon(&poly(&[(x, -187.0), (x * 0.94, -158.0)]), 3.0); }
    q4.forme(&lisse(&[(-60.0, -195.0), (-52.0, -206.0), (-20.0, -210.0), (24.0, -207.0), (52.0, -205.0), (59.0, -195.0), (40.0, -192.0), (20.0, -196.0), (-6.0, -192.0), (-34.0, -196.0)]), hex(0xFFFFFF), hex(0xD5DFF6));
    // Les pieds et leurs croisillons, l'échelle.
    for (a, b) in [(-20.0, 46.0), (46.0, -20.0), (46.0, 104.0), (104.0, 46.0)] { q3.tige(&poly(&[(a, -62.0), (b, -12.0)]), 2.4, hex(0xA9B5DC)); }
    for x in [-104.0, -20.0, 46.0, 104.0] {
        membre(&q4, &poly(&[(x, -70.0), (x, -8.0)]), |_| 15.0, hex(0x9FACD6), hex(0xDCE3F6));
        q4.forme(&arrondi(x - 15.0, -10.0, 30.0, 10.0, 4.0), hex(0xF7A072), hex(0xCF5D48));
    }
    for x in [-74.0, -46.0] { q3.tige(&poly(&[(x, -64.0), (x, -3.0)]), 3.0, hex(0xE4E9F8)); }
    for k in 0..4 { q3.tige(&poly(&[(-73.0, -53.0 + 14.0 * k as f32), (-47.0, -53.0 + 14.0 * k as f32)]), 1.8, hex(0xE4E9F8)); }
    // Le grand module rouge : ses tôles, sa bande claire, ses rivets.
    p.forme(&arrondi4(-122.0, -150.0, 248.0, 88.0, [26.0, 26.0, 20.0, 20.0]), hex(0xFFA076), hex(0xCB4A46));
    lot(p, |l| {
        l.plein(&poly(&[(-119.6, -88.0), (123.6, -88.0), (123.6, -76.0), (-119.0, -76.0)]), hex(0xFFF6EA), hex(0xE9D3D4));
        l.plein(&arrondi4(-118.0, -73.0, 240.0, 8.6, [1.0, 1.0, 4.0, 4.0]), voile(0x8A2F48, 0.42), voile(0x8A2F48, 0.3));
        for x in [-30.0, 28.0, 86.0] { l.droit((x, -147.0), (x, -65.0), 2.6, 2.6, hex(0xB24446)); l.droit((x + 2.6, -145.0), (x + 2.6, -90.0), 1.4, 1.4, voile(0xFFD8C0, 0.7)); }
        for k in 0..16 { l.rond(-108.0 + 14.4 * k as f32, -69.0, 1.5, 1.5, voile(0xFFD0BC, 0.9)); }
        l.fil(&courbe(&[(-112.0, -112.0), (-112.0, -128.0), (-102.0, -138.0), (-84.0, -139.6)]), fuseau(4.4), voile(0xFFFFFF, 0.85));
        l.rond(-73.0, -139.6, 4.0, 2.0, voile(0xFFFFFF, 0.85));
    });
    // La porte, sa marche ; trois hublots, chauds.
    q4.forme(&arrondi4(-77.0, -130.0, 34.0, 65.0, [15.0, 15.0, 3.0, 3.0]), hex(0xFFFAF2), hex(0xC9D0EA));
    q3.forme(&ellipse(-60.0, -112.0, 8.0, 8.0, 0.0, 18), mele(0xFFC987, 0xFFF0B8, feu), mele(0xF2A05E, 0xFFCB7E, feu));
    p.crayon(&poly(&[(-51.0, -96.0), (-51.0, -88.0)]), 3.2);
    q4.forme(&arrondi(-84.0, -68.0, 48.0, 8.0, 3.0), hex(0xE9EDFA), hex(0xA9B5DC));
    for (k, x) in [-1.0f32, 57.0, 107.0].into_iter().enumerate() {
        let (r, f) = (if k == 2 { 11.0 } else { 17.0 }, 0.84 + 0.16 * onde(vie, 2.7, k as f32 * 2.1));
        if vie.is_some() { lueur(p, x, -114.0, r * 2.1, r * 2.1, voile(0xFFE9A0, 0.5 * f)); }
        q4.forme(&ellipse(x, -114.0, r + 3.0, r + 3.0, 0.0, 24), hex(0xFFFAF2), hex(0xC4CDEA));
        q3.forme(&ellipse(x, -114.0, r - 3.0, r - 3.0, 0.0, 20), mele(0xFFC987, 0xFFF4C2, f), mele(0xF2A05E, 0xFFC870, f));
        lot(p, |l| l.droit((x - r * 0.46, -110.0), (x + r * 0.16, -114.0 - r * 0.5), 3.4, 3.4, voile(0xFFFFFF, 0.75)));
    }
    // La neige sur le toit, ses glaçons.
    q4.forme(&lisse(&[(-116.0, -144.0), (-108.0, -155.0), (-86.0, -158.0), (-66.0, -155.0), (-58.0, -146.0), (-72.0, -143.0), (-84.0, -147.0), (-100.0, -141.0)]), hex(0xFFFFFF), hex(0xD5DFF6));
    lot(p, |l| for (x, h) in [(-86.0, 13.0), (-8.0, 9.0), (6.0, 15.0), (16.0, 8.0), (68.0, 14.0), (80.0, 9.0)] {
        l.plein(&poly(&[(x - 4.0, -60.0), (x + 4.0, -60.0), (x, -60.0 + h)]), hex(0xFFFFFF), hex(0x9CD4EC));
    });
}

/// Un trait de lumière qui court sur les arêtes `q` : `u` de 0 à 1.
fn eclair(l: &mut Lot, q: &[Vec2], u: f32, e: f32) {
    let v = |k: f32| { let k = k.clamp(0.0, 1.0) * (q.len() - 1) as f32; let i = (k as usize).min(q.len() - 2); q[i].lerp(q[i + 1], k - i as f32) };
    l.fil(&(0..9).map(|i| v(u - 0.12 + 0.03 * i as f32)).collect::<Vec<_>>(), |k| if (0.0..1.0).contains(&(u - 0.12 + 0.24 * k)) { fuseau(e)(k) } else { 0.0 }, voile(0xFFFFFF, 0.95));
}

fn iceberg(p: &Plume, vie: Option<f32>) {
    let q = p.va(0.0, 3.0 * onde(vie, 4.8, 0.0)).plie(vec2(0.0, -62.0), 0.012 * onde(vie, 6.1, 1.0), 1.0, 1.0);
    // Sous l'eau : sombre, plus large, et ses pans qu'on devine.
    q.forme(&poly(&[(-104.0, -62.0), (106.0, -62.0), (102.0, -42.0), (76.0, -24.0), (50.0, -5.0), (18.0, 0.0), (-14.0, -12.0), (-48.0, -14.0), (-82.0, -34.0)]), hex(0x7DCBDC), hex(0x4672B8));
    lot(&q, |l| for (v, c) in [([(-100.0, -60.0), (-52.0, -60.0), (-40.0, -18.0), (-78.0, -36.0)], voile(0xC4F2F0, 0.42)), ([(14.0, -60.0), (62.0, -60.0), (46.0, -10.0), (18.0, -4.0)], voile(0xC4F2F0, 0.3)), ([(66.0, -60.0), (104.0, -60.0), (98.0, -43.0), (76.0, -28.0)], voile(0x2E5AA4, 0.35))] { l.plein(&poly(&v), c, alpha(c, 0.05)); });
    // Au jour : des pans francs, roses vers l'aube, bleus à l'opposé.
    let s = [(-104.0, -62.0), (-99.0, -90.0), (-85.0, -112.0), (-58.0, -119.0), (-38.0, -116.0), (-33.0, -150.0), (-18.0, -184.0), (-13.0, -214.0), (5.0, -232.0), (15.0, -264.0), (30.0, -286.0), (45.0, -268.0), (54.0, -236.0), (71.0, -206.0), (77.0, -170.0), (93.0, -140.0), (99.0, -104.0), (106.0, -62.0)];
    creux(&q, &poly(&s), hex(0xFFF1EE), hex(0xC3CDF0));
    lot(&q, |l| {
        for (v, a, b) in [
            (&[(30.0, -281.0), (36.0, -236.0), (20.0, -200.0), (7.0, -231.0), (17.0, -263.0)][..], 0xFFF6EE, 0xFFDFDC),
            (&[(30.0, -281.0), (44.0, -267.0), (52.0, -235.0), (69.0, -205.0), (44.0, -180.0), (36.0, -236.0)], 0xD9DCF8, 0xAFBBEA),
            (&[(6.0, -230.0), (20.0, -200.0), (-6.0, -150.0), (-31.0, -150.0), (-16.0, -184.0), (-11.0, -213.0)], 0xFFE9E6, 0xF6CFDC),
            (&[(20.0, -200.0), (36.0, -236.0), (44.0, -180.0), (24.0, -130.0), (-6.0, -150.0)], 0xF1E4F6, 0xD6CDF0),
            (&[(44.0, -180.0), (69.0, -205.0), (75.0, -170.0), (91.0, -139.0), (60.0, -120.0), (24.0, -130.0)], 0xB9C4EE, 0x97A8E0),
            (&[(60.0, -120.0), (91.0, -139.0), (97.0, -104.0), (103.0, -64.0), (66.0, -64.0)], 0x9FB0E4, 0x86B8DE),
            (&[(24.0, -130.0), (60.0, -120.0), (66.0, -64.0), (14.0, -64.0), (4.0, -96.0)], 0xCFD4F5, 0xA6D9E8),
            (&[(-31.0, -150.0), (-6.0, -150.0), (24.0, -130.0), (4.0, -96.0), (-20.0, -92.0), (-36.0, -116.0)], 0xF6D6E4, 0xDCC6EA),
            (&[(-83.0, -111.0), (-58.0, -117.0), (-36.0, -115.0), (-20.0, -92.0), (-60.0, -94.0), (-97.0, -90.0)], 0xFFFFFF, 0xFFF1F0),
            (&[(-97.0, -90.0), (-60.0, -94.0), (-52.0, -64.0), (-101.0, -64.0)], 0xF9DDE4, 0xCFE6F2),
            (&[(-60.0, -94.0), (-20.0, -92.0), (4.0, -96.0), (14.0, -64.0), (-52.0, -64.0)], 0xDCCDEE, 0xB2E2EA),
        ] { l.plein(&poly(v), hex(a), hex(b)); }
        for (a, b) in [((36.0, -236.0), (20.0, -200.0)), ((20.0, -200.0), (-6.0, -150.0)), ((44.0, -180.0), (24.0, -130.0)), ((24.0, -130.0), (4.0, -96.0)), ((60.0, -120.0), (66.0, -66.0)), ((-60.0, -94.0), (-20.0, -92.0)), ((-6.0, -150.0), (24.0, -130.0))] { l.droit(a, b, 2.6, 1.0, voile(0xFFFFFF, 0.85)); }
        for v in [[(46.0, -224.0), (50.0, -210.0), (46.0, -198.0)], [(66.0, -168.0), (62.0, -154.0), (68.0, -142.0)], [(36.0, -112.0), (32.0, -98.0), (38.0, -84.0)], [(0.0, -186.0), (-4.0, -174.0), (0.0, -164.0)]] { l.fil(&poly(&v), fuseau(2.0), voile(0x7F8FD0, 0.7)); }
        // Une grotte bleue, au ras de l'eau.
        l.plein(&lisse(&[(-34.0, -62.0), (-32.0, -76.0), (-20.0, -84.0), (-8.0, -78.0), (-3.0, -62.0)]), hex(0x5C9CCB), hex(0x3F78B4));
        if let Some(t) = vie { eclair(l, &poly(&[(33.0, -262.0), (36.0, -236.0), (20.0, -200.0), (-6.0, -150.0), (24.0, -130.0), (4.0, -96.0), (14.0, -66.0)]), (t / 4.4).fract() * 1.5 - 0.2, 7.0); }
    });
    // La ligne d'eau, et ses rides.
    lot(p, |l| for (y, w, e, a) in [(-62.0, 112.0, 6.0, 1.0), (-55.0, 122.0, 3.0, 0.55), (-47.0, 96.0, 2.2, 0.35)] {
        let w = w + 4.0 * onde(vie, 4.8, y);
        l.fil(&courbe(&[(-w, y - 1.0), (-w * 0.4, y + 2.0), (w * 0.3, y + 1.0), (w, y - 1.0)]), fuseau(e), voile(0xFFFFFF, a));
    });
    // Un petit phoque blanc fait la sieste sur la banquette.
    let r = q.va(-68.0, -107.0).plie(Vec2::ZERO, 0.0, 1.0, 1.0 + 0.03 * onde(vie, 2.6, 0.0)).trait_de(3.4);
    r.forme(&lisse(&[(16.0, -8.0), (28.0, -10.0), (38.0, -19.0), (41.0, -9.0), (34.0, -1.0), (18.0, 0.0)]), hex(0xE6E8F6), hex(0xB9C3E2));
    r.forme(&lisse(&[(-25.0, 0.0), (-28.0, -14.0), (-23.0, -27.0), (-10.0, -32.0), (3.0, -27.0), (10.0, -17.0), (24.0, -10.0), (27.0, -1.0), (0.0, 2.0)]), hex(0xFFFFFF), hex(0xD3DAF0));
    let h = r.plie(vec2(-8.0, -10.0), 0.1 * geste(vie, 5.2, 1.8, 0.0), 1.0, 1.0);
    for x in [-19.0, -5.0] { oeil(&h, x, -16.0, 3.3, 1.0, vie, 3.9); joue(&h, x + if x < -10.0 { -3.0 } else { 3.0 }, -9.6, 3.0, 0xF6A9B8); }
    h.plein(&ellipse(-12.0, -11.6, 2.8, 2.0, 0.0, 10), p.encre, p.encre);
    for s in [-1.0f32, 1.0] { h.crayon(&courbe(&[(-12.0, -10.0), (-12.0 + s * 2.4, -7.2), (-12.0 + s * 4.6, -8.4)]), 1.8); }
    r.trait_de(2.8).forme(&lisse(&[(2.0, -4.0), (12.0, -6.0), (18.0, 2.0), (8.0, 5.0)]), hex(0xF2F3FB), hex(0xC4CDE8));
}

fn anorak(p: &Plume, vie: Option<f32>) {
    let (q4, q3) = (p.trait_de(4.0), p.trait_de(3.2));
    let vent = |k: f32| onde(vie, 2.6, -k) + 0.4 * onde(vie, 1.1, -k * 2.0);
    let (clair, vif, fourrure, creme) = (hex(0xFFB878), hex(0xE56F42), hex(0xFFF8EC), hex(0xE4CDBE));
    // Le porte-manteau de bois, planté dans la neige.
    membre(&q4, &poly(&[(0.0, -4.0), (0.0, -186.0)]), |_| 13.0, hex(0xB98468), hex(0xE9BE94));
    q4.forme(&ellipse(0.0, -188.0, 9.0, 7.0, 0.0, 18), hex(0xF2CDA4), hex(0xC08A68));
    congere(&q4, 0.0, 38.0, 17.0);
    let c = p.plie(vec2(0.0, -142.0), 0.025 * vent(0.0), 1.0, 1.0);
    // Les manches, que le vent balance ; une moufle pend de chacune.
    for s in [-1.0f32, 1.0] {
        let b = 6.0 * vent(0.8 + 0.5 * s);
        let m = c.plie(vec2(s * 50.0, -76.0), 0.05 * b, 1.0, 1.0).va(b, 0.0);
        m.trait_de(3.8).forme(&lisse(&[(s * 43.0, -72.0), (s * 40.0, -52.0), (s * 43.0, -40.0), (s * 52.0, -36.0), (s * 59.0, -42.0), (s * 60.0, -58.0), (s * 57.0, -72.0)]), hex(0x86DCD2), hex(0x3F9FB0));
        m.trait_de(3.4).forme(&lisse(&[(s * 43.0, -66.0), (s * 35.0, -62.0), (s * 32.0, -52.0), (s * 37.0, -47.0), (s * 44.0, -53.0)]), hex(0x86DCD2), hex(0x4DAEB8));
        m.ligne(&courbe(&[(s * 50.0, -60.0), (s * 50.0 + 3.0, -51.0), (s * 50.0, -44.0)]), 2.6, voile(0xFFFFFF, 0.6));
        membre(&c, &courbe(&[(s * 26.0, -130.0), (s * 42.0, -114.0), (s * 50.0 + b * 0.5, -92.0), (s * 50.0 + b, -74.0)]), |k| 32.0 - 4.0 * k, clair, vif);
        c.crayon(&courbe(&[(s * 45.0, -104.0), (s * 51.0, -100.0), (s * 57.0, -101.0)]), 2.6);
        m.trait_de(3.8).forme(&bosses(s * 50.0, -73.0, 18.0, 10.0, 7, 0.12, 0.4), fourrure, creme);
    }
    // Le corps, droit et rond.
    let w = 3.0 * vent(1.6);
    c.forme(&lisse(&[(-22.0, -142.0), (0.0, -146.0), (22.0, -142.0), (35.0, -128.0), (36.0, -96.0), (39.0 + w, -48.0), (36.0 + w, -36.0), (w, -32.0), (-36.0 + w, -36.0), (-39.0 + w, -48.0), (-36.0, -96.0), (-35.0, -128.0)]), clair, vif);
    pan(&c, &[(18.0, -138.0), (32.0, -126.0), (34.0, -96.0), (37.0 + w, -48.0), (24.0 + w, -44.0), (24.0, -96.0)], voile(0xA83E44, 0.1), voile(0xA83E44, 0.42));
    lot(&c, |l| {
        l.fil(&courbe(&[(-27.0, -128.0), (-30.0, -112.0), (-29.0, -92.0)]), fuseau(5.0), voile(0xFFFFFF, 0.75));
        // Deux bandes qui brillent, les coutures.
        for (x, d) in [(-35.0f32, 0.0f32), (6.0, 0.0)] { l.plein(&poly(&[(x, -100.0), (x + 29.0, -100.0), (x + 29.6, -91.0), (x - 0.6 + d, -91.0)]), hex(0xFFFBEA), hex(0xF6E2B4)); }
        for v in [[(-34.0, -70.0), (-22.0, -66.0), (-12.0, -68.0)], [(34.0, -72.0), (22.0, -67.0), (12.0, -69.0)], [(-31.0, -120.0), (-20.0, -112.0), (-10.0, -112.0)]] { l.fil(&courbe(&v), fuseau(2.0), hex(0xB9493F)); }
    });
    // Les poches, le rabat du milieu et ses brandebourgs.
    for s in [-1.0f32, 1.0] {
        q3.plie(vec2(0.0, -142.0), 0.025 * vent(0.0), 1.0, 1.0).forme(&arrondi4(s * 22.0 - 11.0 + w * 0.7, -64.0, 22.0, 11.0, [2.0, 2.0, 5.0, 5.0]), hex(0xFFA066), hex(0xD8603C));
    }
    let r = c.trait_de(3.4);
    r.forme(&poly(&[(-6.0, -138.0), (6.0, -138.0), (6.0 + w, -40.0), (-6.0 + w, -40.0)]), hex(0xFFA469), hex(0xD9623E));
    for (k, y) in [-122.0f32, -106.0, -84.0, -66.0].into_iter().enumerate() {
        let x = w * k as f32 * 0.25;
        r.trait_de(2.4).tige(&poly(&[(x - 9.0, y), (x + 9.0, y)]), 3.4, hex(0xFFF1D6));
        r.trait_de(2.2).forme(&ellipse(x, y, 5.0, 2.8, 0.0, 12), hex(0xC58A66), hex(0x8E5B4C));
    }
    // Un écusson : un flocon.
    r.trait_de(2.6).forme(&ellipse(23.0, -116.0, 8.0, 8.0, 0.0, 20), hex(0x7FD6D2), hex(0x3F97B0));
    lot(&c, |l| for k in 0..3 { let d = Vec2::from_angle(k as f32 * PI / 3.0 + 0.5) * 5.4; l.droit((23.0 - d.x, -116.0 - d.y), (23.0 + d.x, -116.0 + d.y), 1.7, 1.7, WHITE); });
    r.forme(&bosses(w, -36.0, 43.0, 9.6, 11, 0.12, 0.3), fourrure, creme);
    // La capuche et son grand col de fourrure ; quelqu'un y a fait son nid.
    c.forme(&lisse(&[(-30.0, -138.0), (-36.0, -158.0), (-25.0, -177.0), (0.0, -184.0), (25.0, -177.0), (36.0, -158.0), (30.0, -138.0), (0.0, -130.0)]), hex(0xFFC184), hex(0xE8794A));
    let f = |k: f32| 1.0 + 0.02 * onde(vie, 0.9, k);
    r.forme(&bosses(0.0, -154.0, 30.0 * f(0.0), 26.0 * f(1.5), 13, 0.11, 0.3 * onde(vie, 1.3, 0.0)), fourrure, creme);
    lot(&c, |l| for i in 0..17 { let d = Vec2::from_angle(i as f32 * TAU / 17.0 + 0.1); l.droit((d.x * 20.0, -154.0 + d.y * 17.0), (d.x * 25.0 + 1.5 * vent(i as f32), -154.0 + d.y * 21.6), 1.4, 0.4, hex(0xC8A79C)); });
    q3.forme(&ellipse(0.0, -153.0, 18.0, 16.0, 0.0, 26), hex(0x55487E), hex(0x8B6C9E));
    let k = geste(vie, 7.6, 4.4, 1.0).powf(0.35);
    if k > 0.1 {
        let e = r.plie(vec2(0.0, -140.0), 0.08 * onde(vie, 2.3, 0.0), k, k).trait_de(2.8);
        for s in [-1.0f32, 1.0] { e.forme(&ellipse(s * 9.0, -161.0, 4.2, 4.6, 0.0, 12), hex(0xFFFFFF), hex(0xE9D6DC)); }
        e.forme(&lisse(&[(-13.0, -138.0), (-13.0, -152.0), (-7.0, -162.0), (0.0, -164.0), (7.0, -162.0), (13.0, -152.0), (13.0, -138.0)]), hex(0xFFFFFF), hex(0xDFE5F5));
        for s in [-1.0f32, 1.0] { oeil(&e, s * 5.4, -151.0, 2.6, 1.0, vie, 3.1); }
        e.plein(&ellipse(0.0, -146.4, 2.2, 1.6, 0.0, 8), hex(0xE98A98), hex(0xE98A98));
    }
}

fn narval(p: &Plume, vie: Option<f32>) {
    let (haut, bas, tache) = (hex(0xE4E0F6), hex(0x9AA0D8), hex(0x7F82C2));
    // Il monte et descend ; l'eau, elle, reste où elle est.
    let m = onde(vie, 4.2, 0.0);
    let c = p.plie(vec2(0.0, -8.0), 0.025 * onde(vie, 4.2, 1.2), 1.0, 1.0 + 0.045 * m);
    // La queue sort plus loin, et bat l'eau.
    let k = p.trait_de(4.0).plie(vec2(-48.0, -8.0), 0.12 * onde(vie, 2.1, 0.4) - 0.06, 1.0, 1.0 + 0.06 * onde(vie, 4.2, -1.0));
    soude(&k, |q| {
        q.forme(&lisse(&[(-52.0, -34.0), (-56.0, -18.0), (-52.0, -5.0), (-42.0, -5.0), (-38.0, -18.0), (-45.0, -34.0)]), hex(0xC4C4EA), bas);
        q.forme(&lisse(&[(-50.0, -28.0), (-62.0, -32.0), (-70.0, -46.0), (-71.0, -58.0), (-58.0, -54.0), (-49.0, -45.0)]), haut, hex(0xB4B6E4));
        q.forme(&lisse(&[(-49.0, -28.0), (-38.0, -32.0), (-29.0, -44.0), (-26.0, -57.0), (-39.0, -54.0), (-49.0, -45.0)]), haut, hex(0xB4B6E4));
    });
    // La corne torsadée, plantée sur la lèvre.
    let (a, b) = (vec2(37.0, -84.0), vec2(69.0, -166.0));
    let n = (b - a).normalize().perp();
    c.trait_de(3.8).forme(&[a - n * 9.4, b - n * 3.0, b + (b - a) * 0.045, b + n * 3.0, a + n * 9.4], hex(0xFFFDF2), hex(0xF3D8C8));
    lot(&c, |l| for i in 0..8 {
        let (u, e) = (0.12 + 0.11 * i as f32, 6.8 - 0.68 * i as f32);
        l.fil(&[a + (b - a) * u - n * e, a + (b - a) * (u + 0.045) + n * e * 0.1, a + (b - a) * (u + 0.06) + n * e], |_| 2.6, hex(0xD9A49E));
    });
    // Le corps, dodu, la tête ronde levée vers l'aube.
    let corps = lisse(&[(-38.0, -4.0), (-43.0, -34.0), (-36.0, -64.0), (-16.0, -88.0), (12.0, -99.0), (37.0, -94.0), (53.0, -78.0), (57.0, -60.0), (50.0, -42.0), (50.0, -22.0), (56.0, -4.0), (10.0, 0.0)]);
    c.forme(&corps, haut, bas);
    pan(&c, &[(53.0, -58.0), (36.0, -48.0), (24.0, -28.0), (20.0, -4.0), (52.0, -4.0), (47.0, -24.0), (48.0, -42.0)], hex(0xFFFDFB), hex(0xE3E6F8));
    lot(&c, |l| {
        for (x, y, r) in [(-24.0, -68.0, 6.4), (-10.0, -80.0, 4.6), (-32.0, -48.0, 5.0), (-14.0, -58.0, 4.4), (6.0, -90.0, 4.0), (-24.0, -30.0, 5.6), (-4.0, -70.0, 3.4), (-34.0, -26.0, 3.2), (-10.0, -40.0, 3.6), (18.0, -84.0, 3.0), (-16.0, -16.0, 3.8), (2.0, -54.0, 2.6)] { l.plein(&ellipse(x, y, r, r * 0.8, 0.6, 12), tache, tache); }
        l.fil(&courbe(&[(-33.0, -58.0), (-18.0, -80.0), (6.0, -92.0), (24.0, -91.0)]).iter().map(|v| *v + vec2(2.0, 3.0)).collect::<Vec<_>>(), fuseau(4.6), voile(0xFFFFFF, 0.8));
    });
    c.crayon(&courbe(&[(55.0, -62.0), (46.0, -55.0), (36.0, -55.0), (31.0, -60.0)]), 3.2);
    joue(&c, 25.0, -53.0, 6.4, 0xF59FB6);
    oeil(&c, 28.0, -70.0, 5.4, 1.0, vie, 4.3);
    // Sa nageoire salue.
    let f = c.trait_de(4.0).plie(vec2(2.0, -30.0), 0.3 * geste(vie, 4.2, 2.4, 0.0) + 0.05 * m, 1.0, 1.0);
    f.forme(&lisse(&[(12.0, -34.0), (-2.0, -36.0), (-18.0, -26.0), (-28.0, -10.0), (-14.0, -10.0), (2.0, -16.0), (12.0, -24.0)]), hex(0xD5D3F2), hex(0x8C90CC));
    // La mer monte jusqu'à lui : son voile, l'écume, les ronds, quelques gouttes.
    pan(p, &[(-60.0, -12.0), (-20.0, -17.0), (20.0, -17.0), (60.0, -11.0), (62.0, 1.0), (0.0, 5.0), (-60.0, 1.0)], voile(0x8FA3DA, 0.45), voile(0x6C87C6, 0.96));
    lot(p, |l| {
        for (r, h, a) in [(0.0, 5.0, 1.0), (9.0, 3.0, 0.6), (19.0, 2.4, 0.4)] {
            let w = 52.0 + r + 3.0 * onde(vie, 2.1, -r * 0.2);
            l.fil(&courbe(&[(6.0 - w, -13.0 + r * 0.3), (6.0 - w * 0.5, -8.0 + r * 0.6), (6.0 + w * 0.4, -7.6 + r * 0.6), (6.0 + w, -13.0 + r * 0.3)]), fuseau(h), voile(0xFFFFFF, a));
        }
        l.fil(&courbe(&[(-66.0, -10.0), (-48.0, -5.0), (-30.0, -9.0)]), fuseau(4.0), voile(0xFFFFFF, 0.95));
        if let Some(t) = vie {
            for i in 0..5 {
                let u = (t * 0.55 + 0.2 * i as f32).fract();
                let (x, y) = ([-66.0, -34.0, 60.0, 66.0, -56.0][i] + 3.0 * u, [-44.0, -44.0, -140.0, -156.0, -30.0][i]);
                l.plein(&ellipse(x, y + (-10.0 - y) * u * u, 1.8, 2.8, 0.0, 8), voile(0xFFFFFF, 1.0 - u), voile(0xC6DEF6, 1.0 - u));
            }
        }
    });
}

fn igloo(p: &Plume, vie: Option<f32>) {
    let (q4, q3) = (p.trait_de(4.0), p.trait_de(3.2));
    let feu = 0.86 + 0.09 * onde(vie, 1.7, 0.0) + 0.05 * onde(vie, 0.73, 1.0);
    // Le tuyau du poêle et sa fumée fine.
    if let Some(t) = vie {
        lot(p, |l| for k in 0..8 {
            let u = (t * 0.16 + k as f32 / 8.0).fract();
            l.flou(52.0 + 5.0 * (u * 7.0 - t).sin() * u + 16.0 * u, -136.0 - 42.0 * u, 5.0 + 11.0 * u, 5.0 + 9.0 * u, voile(0xFFFFFF, 0.85 * (1.0 - u) * (u * 8.0).min(1.0)));
        });
    }
    membre(&q4, &poly(&[(50.0, -88.0), (50.0, -122.0)]), |_| 15.0, hex(0x8C97C6), hex(0xB9C3E4));
    q3.forme(&poly(&[(38.0, -122.0), (62.0, -122.0), (54.0, -132.0), (46.0, -132.0)]), hex(0xFFB088), hex(0xDB6A4E));
    // Une pelle, plantée derrière.
    let s = q4.plie(vec2(94.0, 0.0), 0.12, 1.0, 1.0);
    s.tige(&poly(&[(94.0, -30.0), (94.0, -78.0)]), 3.6, hex(0xE6B388));
    s.trait_de(3.4).tige(&poly(&[(87.0, -80.0), (101.0, -80.0)]), 3.6, hex(0xF6CFA2));
    s.forme(&lisse(&[(83.0, -32.0), (94.0, -36.0), (105.0, -32.0), (105.0, -12.0), (94.0, 0.0), (83.0, -12.0)]), hex(0x8FE0D6), hex(0x45A5B8));
    // Le dôme : `sur(a, b)`, le point de longitude `a` et de latitude `b`. Des rangs de blocs, chacun sa teinte.
    let sur = |a: f32, b: f32| vec2(18.0 + 82.0 * b.cos() * a.sin(), -10.0 - 110.0 * b.sin() + 12.0 * b.cos() * a.cos());
    let mut tour: Vec<Vec2> = (0..=26).map(|i| i as f32 * PI / 26.0).map(|b| vec2(18.0 + 82.0 * b.cos(), -10.0 - 110.0 * b.sin())).collect();
    tour.extend((1..8).map(|i| sur(-PI * 0.5 + PI * i as f32 / 8.0, 0.0)));
    p.forme(&tour, hex(0xFFFDFA), hex(0xCFD8F3));
    lot(p, |l| {
        let lat = [0.02, 0.27, 0.52, 0.77, 1.02, 1.26];
        for r in 0..5 {
            let n = [9, 8, 7, 6, 4][r];
            for i in 0..n {
                let bord = |j: usize| (-0.485 * PI + 0.97 * PI * (j as f32 - if r % 2 == 1 { 0.0 } else { 0.4 }) / n as f32).clamp(-0.485 * PI, 0.485 * PI);
                let (a0, a1) = (bord(i), if i + 1 == n { 0.485 * PI } else { bord(i + 1) });
                let k = 0.5 + 0.34 * ((a0 + a1) * 0.5).sin() + 0.3 * (des((r * 10 + i) as u32, 301) - 0.5);
                let c = mix(mele(0xFFF3EE, 0xDCD9F4, k * 1.5), hex(0xB7C3EC), (k * 1.4 - 0.7).clamp(0.0, 1.0));
                l.grille(2, 4, |y, x| (sur(a0 + (a1 - a0) * x as f32 / 3.0, if y == 0 { lat[r + 1] } else { lat[r] }), if y == 0 { mix(c, WHITE, 0.5) } else { c }));
                if i > 0 { l.fil(&[sur(a0, lat[r]), sur(a0, (lat[r] + lat[r + 1]) * 0.5), sur(a0, lat[r + 1])], |_| 2.2, hex(0x8D9CD0)); }
            }
            l.fil(&(0..=12).map(|i| sur(-0.49 * PI + 0.98 * PI * i as f32 / 12.0, lat[r + 1])).collect::<Vec<_>>(), |_| 2.2, hex(0x8D9CD0));
        }
        l.fil(&(0..8).map(|i| sur(-1.05, 0.5 + 0.09 * i as f32)).collect::<Vec<_>>(), fuseau(6.0), voile(0xFFFFFF, 0.95));
        l.flou(74.0, -26.0, 40.0, 44.0, voile(0x7E8CCB, 0.34));
    });
    // Le tunnel : son dos, puis son arche de blocs.
    let arc = |x: f32, y: f32, rx: f32, h: f32, a: f32, b: f32, n: usize| (0..=n).map(move |i| a + (b - a) * i as f32 / n as f32).map(move |a| vec2(x + rx * a.cos(), y - h * a.sin().max(0.0).powf(0.8))).collect::<Vec<_>>();
    p.forme(&[arc(-56.0, 2.0, 41.0, 74.0, PI, 1.4, 9), arc(-22.0, -4.0, 41.0, 72.0, 1.4, 0.0, 9)].concat(), hex(0xFBF3F6), hex(0xB4C1EA));
    lot(p, |l| for a in [0.5f32, 0.95] {
        let (u, v) = (arc(-56.0, 2.0, 41.0, 74.0, a, a, 1)[0], arc(-22.0, -4.0, 41.0, 72.0, a, a, 1)[0]);
        l.droit((u.x, u.y), (v.x, v.y), 2.2, 2.2, hex(0x8D9CD0));
    });
    p.forme(&arc(-56.0, 2.0, 41.0, 74.0, PI, 0.0, 22), hex(0xFFFDFA), hex(0xD3DCF5));
    lot(p, |l| for k in 1..8 {
        let a = PI * k as f32 / 8.0;
        let (u, v) = (arc(-56.0, 2.0, 40.0, 73.0, a, a, 1)[0], arc(-56.0, 2.0, 26.0, 53.0, a, a, 1)[0]);
        l.droit((u.x, u.y), (v.x, v.y), 2.2, 2.2, hex(0x8D9CD0));
    });
    q4.forme(&arc(-56.0, 2.0, 26.0, 53.0, PI, 0.0, 18), mele(0xE88A5C, 0xFFAE6C, feu), mele(0xFFD070, 0xFFF0B4, feu));
    lueur(p, -56.0, -12.0, 24.0, 32.0, voile(0xFFF8D8, 0.8 * feu));
    // De temps en temps, un chiot husky passe la tête.
    let k = geste(vie, 8.2, 5.0, 2.0).powf(0.35);
    if k > 0.1 {
        let h = p.plie(vec2(-56.0, 0.0), 0.06 * onde(vie, 2.2, 0.0), k, k).va(-56.0, 0.0).trait_de(3.0);
        for s in [-1.0f32, 1.0] { h.forme(&poly(&[(s * 16.0, -24.0), (s * 15.0, -42.0), (s * 4.0, -32.0)]), hex(0x8E9BC6), hex(0x6A78AC)); }
        h.forme(&lisse(&[(-19.0, -14.0), (-15.0, -30.0), (0.0, -35.0), (15.0, -30.0), (19.0, -14.0), (10.0, 0.0), (-10.0, 0.0)]), hex(0x98A5CF), hex(0x7885B8));
        h.plein(&lisse(&[(0.0, -26.0), (6.0, -29.0), (13.0, -24.0), (15.0, -13.0), (9.0, -2.0), (-9.0, -2.0), (-15.0, -13.0), (-13.0, -24.0), (-6.0, -29.0)]), WHITE, hex(0xF0F1FB));
        for x in [-7.0, 7.0] { oeil(&h, x, -18.0, 3.0, 1.0, vie, 2.9); }
        h.plein(&ellipse(0.0, -12.0, 3.4, 2.4, 0.0, 10), p.encre, p.encre);
        h.plein(&lisse(&[(-2.6, -7.0), (2.6, -7.0), (2.4, 0.0), (0.0, 2.0), (-2.4, 0.0)]), hex(0xF79AA4), hex(0xE77C8C));
        sourire(&h, 0.0, -8.0, 5.0, 2.0);
    }
    // La lumière sur le seuil, la neige au pied des murs.
    for (x, l, h) in [(-94.0, 13.0, 10.0), (4.0, 24.0, 11.0), (78.0, 26.0, 12.0)] { congere(&q4.va(0.0, 2.0), x, l, h); }
    lueur(p, -56.0, 4.0, 32.0, 7.0, voile(0xFFE29A, 0.85 * feu));
}

fn motoneige(p: &Plume, vie: Option<f32>) {
    // La neige vole derrière la chenille.
    if let Some(t) = vie {
        lot(p, |l| for k in 0..16 {
            let u = (t * 0.9 + k as f32 * 0.0625).fract();
            let (x, y, r) = (-92.0 - 32.0 * u, -4.0 - (34.0 * des(k, 311) + 10.0) * (u * 2.6).sin().max(0.0), 2.0 + 5.0 * u);
            l.rond(x, y, r, r, voile(0xFFFFFF, 0.95 * (1.0 - u)));
        });
    }
    let q = p.va(0.5 * onde(vie, 0.19, 0.0), 0.9 * onde(vie, 0.23, 0.0)).plie(vec2(-30.0, -20.0), 0.012 * onde(vie, 1.4, 0.0), 1.0, 1.0);
    let (q4, q3) = (q.trait_de(4.0), q.trait_de(3.2));
    let (orange, brique, blanc, bleu) = (hex(0xFFB077), hex(0xE2643F), hex(0xFFFBF4), hex(0xCAD3EE));
    // Le ski et son bras à ressort.
    q3.tige(&poly(&[(50.0, -44.0), (70.0, -10.0)]), 4.0, hex(0xB6C0E2));
    q3.tige(&poly(&[(82.0, -42.0), (72.0, -10.0)]), 7.0, hex(0xFFD28C));
    lot(&q, |l| for k in 0..4 { let y = -34.0 + 6.0 * k as f32; l.droit((75.6 - 1.8 * k as f32, y), (83.6 - 1.8 * k as f32, y + 2.0), 2.2, 2.2, hex(0xB9704E)); });
    membre(&q4, &courbe(&[(34.0, -5.0), (66.0, -4.0), (94.0, -5.0), (108.0, -13.0), (113.0, -25.0)]), |k| 13.0 - 3.0 * k, orange, brique);
    // La chenille : sa bande crantée, ses galets.
    p.forme(&lisse(&[(-86.0, -1.0), (-101.0, -9.0), (-103.0, -26.0), (-90.0, -38.0), (-40.0, -41.0), (10.0, -38.0), (25.0, -26.0), (22.0, -8.0), (8.0, -1.0), (-40.0, 0.0)]), hex(0x7480AE), hex(0x46517F));
    let d = vie.unwrap_or(0.0) * 1.6;
    lot(p, |l| {
        for k in 0..13 { let x = -92.0 + 8.4 * (k as f32 + (d * 2.0).fract()); l.droit((x, -5.6), (x - 2.0, 0.2), 3.6, 3.6, hex(0xB6C0E2)); }
        l.plein(&lisse(&[(-84.0, -8.0), (-94.0, -14.0), (-95.0, -24.0), (-86.0, -31.0), (-40.0, -34.0), (6.0, -31.0), (17.0, -23.0), (15.0, -12.0), (6.0, -8.0)]), hex(0x36416B), hex(0x55618F));
    });
    for x in [-80.0f32, -53.0, -26.0, 2.0] {
        p.trait_de(2.8).forme(&ellipse(x, -19.0, 10.4, 10.4, 0.0, 20), hex(0xE9EDFA), hex(0xA6B2DA));
        lot(p, |l| for i in 0..5 { let v = Vec2::from_angle(d * 3.0 + i as f32 * TAU / 5.0) * 5.4; l.rond(x + v.x, -19.0 + v.y, 1.8, 1.8, hex(0x6A78AC)); });
    }
    // Le bagage : une malle de bois, une couverture roulée.
    q4.forme(&arrondi(-114.0, -88.0, 38.0, 28.0, 4.0), hex(0xEDBE92), hex(0xB87C5E));
    lot(&q, |l| for x in [-104.0, -86.0] { l.droit((x, -86.0), (x, -62.0), 4.4, 4.4, hex(0xFFE4BC)); });
    q4.forme(&arrondi(-112.0, -104.0, 36.0, 17.0, 8.0), hex(0x8FE0D6), hex(0x45A5B8));
    q3.forme(&ellipse(-108.0, -95.6, 5.6, 8.0, 0.0, 16), hex(0xC9F3EC), hex(0x7CCBC8));
    q.ligne(&poly(&[(-88.0, -102.0), (-88.0, -89.0)]), 4.0, hex(0xFFE4BC));
    // Le pare-brise, le guidon.
    q4.forme(&lisse(&[(26.0, -86.0), (14.0, -112.0), (12.0, -130.0), (24.0, -128.0), (42.0, -112.0), (62.0, -86.0)]), hex(0xD9F6F6), hex(0x8CCFE2));
    lot(&q, |l| { l.droit((24.0, -120.0), (40.0, -94.0), 6.0, 4.0, voile(0xFFFFFF, 0.8)); l.droit((34.0, -114.0), (50.0, -92.0), 2.6, 2.0, voile(0xFFFFFF, 0.7)); });
    q3.tige(&poly(&[(14.0, -80.0), (4.0, -99.0)]), 3.4, hex(0xB6C0E2));
    // Un renard polaire conduit ; son écharpe vole.
    let e = q3.va(0.0, 1.2 * onde(vie, 0.46, 0.0));
    let v = |u: f32| 5.0 * u * onde(vie, 0.9, -5.0 * u);
    for (dy, l) in [(9.0, 0.8), (0.0, 1.0)] {
        membre(&e, &(0..7).map(|i| i as f32 / 6.0).map(|u| vec2(-40.0 - 36.0 * l * u, -101.0 + dy - 12.0 * u + v(u + dy * 0.02))).collect::<Vec<_>>(), |k| 11.0 + 3.0 * k, hex(0xF79AA4), hex(0xDD6A82));
    }
    e.forme(&lisse(&[(-52.0, -74.0), (-53.0, -90.0), (-44.0, -103.0), (-26.0, -104.0), (-14.0, -92.0), (-10.0, -74.0)]), blanc, bleu);
    // Le siège, puis le carénage orange et blanc, d'une pièce.
    q4.forme(&lisse(&[(-76.0, -58.0), (-76.0, -74.0), (-64.0, -80.0), (-34.0, -76.0), (-6.0, -78.0), (6.0, -68.0), (4.0, -56.0), (-40.0, -52.0)]), hex(0x7C86B4), hex(0x4B5687));
    q.ligne(&courbe(&[(-66.0, -74.0), (-40.0, -71.0), (-12.0, -73.0)]), 2.8, voile(0xFFFFFF, 0.45));
    let coque = [(-114.0, -60.0), (-60.0, -62.0), (-14.0, -60.0), (6.0, -68.0), (20.0, -84.0), (40.0, -92.0), (64.0, -89.0), (88.0, -75.0), (103.0, -54.0), (98.0, -40.0), (76.0, -32.0), (30.0, -30.0), (0.0, -34.0), (-40.0, -42.0), (-108.0, -46.0)];
    creux(&q, &lisse(&coque), orange, brique);
    pan(&q, &[(-108.0, -55.0), (-30.0, -54.0), (10.0, -53.0), (44.0, -60.0), (98.0, -56.0), (99.0, -51.0), (50.0, -49.0), (12.0, -43.0), (-30.0, -46.0), (-108.0, -50.0)], blanc, hex(0xF1DCD6));
    pan(&q, &[(-34.0, -43.0), (10.0, -40.0), (60.0, -44.0), (98.0, -47.0), (94.0, -41.0), (74.0, -34.0), (30.0, -32.0), (0.0, -36.0)], voile(0x9A2F4C, 0.1), voile(0x9A2F4C, 0.42));
    lot(&q, |l| {
        l.fil(&courbe(&[(16.0, -75.0), (30.0, -85.0), (48.0, -87.0), (66.0, -83.0)]), fuseau(4.6), voile(0xFFFFFF, 0.85));
        for k in 0..3 { let x = 26.0 + 9.0 * k as f32; l.droit((x, -73.0), (x + 5.0, -65.0), 3.2, 3.2, hex(0xA9433E)); }
    });
    q.crayon(&courbe(&[(56.0, -89.0), (60.0, -72.0), (54.0, -50.0), (44.0, -33.0)]), 2.8);
    // Le phare.
    if vie.is_some() { lueur(&q, 98.0, -64.0, 34.0, 24.0, voile(0xFFF2B0, 0.75 + 0.1 * onde(vie, 2.1, 0.0))); }
    q3.forme(&ellipse(87.0, -65.0, 7.6, 10.0, -0.5, 20), hex(0xFFFDEC), hex(0xFFDC8E));
    // Sa patte sur le guidon, sa tête, ses lunettes.
    membre(&e, &courbe(&[(-28.0, -92.0), (-12.0, -90.0), (3.0, -98.0)]), |_| 13.0, hex(0xF3F2FB), blanc);
    q3.tige(&poly(&[(-1.0, -104.0), (9.0, -96.0)]), 3.6, hex(0x55618F));
    let h = e.plie(vec2(-32.0, -104.0), 0.05 * onde(vie, 2.8, 0.6), 1.0, 1.0);
    h.forme(&lisse(&[(-54.0, -120.0), (-59.0, -138.0), (-57.0, -150.0), (-46.0, -144.0), (-36.0, -134.0)]), hex(0xF3F2FB), bleu);
    h.forme(&lisse(&[(-55.0, -116.0), (-50.0, -131.0), (-36.0, -138.0), (-21.0, -133.0), (-14.0, -121.0), (0.0, -116.0), (1.0, -110.0), (-16.0, -103.0), (-34.0, -98.0), (-46.0, -100.0), (-58.0, -101.0), (-54.0, -108.0)]), WHITE, hex(0xDDE3F6));
    h.forme(&lisse(&[(-41.0, -132.0), (-41.0, -146.0), (-34.0, -158.0), (-24.0, -147.0), (-19.0, -130.0)]), WHITE, hex(0xE3E7F7));
    h.plein(&lisse(&[(-36.0, -133.0), (-36.0, -144.0), (-33.0, -150.0), (-27.0, -143.0), (-24.0, -133.0)]), hex(0xF9C0C6), hex(0xF3A9B4));
    h.trait_de(3.0).forme(&lisse(&[(-52.0, -124.0), (-36.0, -130.0), (-20.0, -127.0), (-17.0, -132.0), (-34.0, -137.0), (-52.0, -130.0)]), hex(0x6A78AC), hex(0x55618F));
    h.trait_de(3.0).forme(&lisse(&[(-34.0, -126.0), (-33.0, -137.0), (-20.0, -138.0), (-14.0, -130.0), (-17.0, -124.0)]), hex(0xFFD9A0), hex(0xF59A5E));
    h.plein(&ellipse(-0.6, -114.0, 3.8, 3.2, 0.3, 12), p.encre, p.encre);
    oeil(&h, -20.0, -117.0, 3.6, 1.0, vie, 3.7);
    joue(&h, -28.0, -109.0, 4.6, 0xF6A9B8);
    h.crayon(&courbe(&[(-3.0, -109.0), (-10.0, -106.6), (-16.0, -109.0)]), 2.4);
}

fn morse(p: &Plume, vie: Option<f32>) {
    let (haut, bas, ombre) = (hex(0xE2B7A8), hex(0x9A6F80), hex(0x7E566E));
    let q4 = p.trait_de(4.0);
    let s = onde(vie, 3.6, 0.0);
    // Les palmes de derrière, en éventail.
    let r = q4.plie(vec2(-70.0, -12.0), 0.1 * onde(vie, 3.6, 1.4), 1.0, 1.0);
    for (v, a, b) in [([(-64.0, -6.0), (-80.0, -18.0), (-95.0, -38.0), (-97.0, -24.0), (-91.0, -16.0), (-90.0, -3.0), (-74.0, 0.0)], 0xC79488u32, 0x8A6074u32), ([(-60.0, -14.0), (-76.0, -30.0), (-81.0, -52.0), (-71.0, -47.0), (-60.0, -50.0), (-54.0, -34.0), (-50.0, -20.0)], 0xD6A698, 0x966A7C)] { r.forme(&lisse(&v), hex(a), hex(b)); }
    // La nageoire du fond, sur laquelle il s'appuie.
    q4.forme(&lisse(&[(44.0, -30.0), (62.0, -22.0), (80.0, -14.0), (90.0, -4.0), (82.0, 1.0), (60.0, 0.0), (40.0, -6.0)]), hex(0xB98578), hex(0x855C72));
    // Le corps, comme un gros coussin ; il respire.
    let c = p.plie(vec2(0.0, 0.0), 0.0, 1.0 + 0.006 * s, 1.0 + 0.014 * s);
    c.forme(&lisse(&[(-84.0, -2.0), (-83.0, -20.0), (-68.0, -45.0), (-44.0, -68.0), (-16.0, -87.0), (10.0, -102.0), (50.0, -104.0), (68.0, -76.0), (68.0, -46.0), (62.0, -16.0), (50.0, 0.0), (0.0, 2.0), (-60.0, 2.0)]), haut, bas);
    pan(&c, &[(-80.0, -6.0), (-50.0, -14.0), (0.0, -12.0), (40.0, -18.0), (62.0, -34.0), (60.0, -14.0), (48.0, -2.0), (0.0, 0.0), (-60.0, 0.0)], voile(0x6A4468, 0.05), voile(0x6A4468, 0.5));
    lot(&c, |l| {
        l.fil(&courbe(&[(-70.0, -36.0), (-48.0, -59.0), (-18.0, -79.0), (0.0, -89.0)]), fuseau(6.0), voile(0xFFFFFF, 0.6));
        for (v, e) in [([(-52.0, -57.0), (-44.0, -40.0), (-46.0, -24.0)], 2.8), ([(-30.0, -70.0), (-22.0, -54.0), (-22.0, -42.0)], 2.4), ([(-68.0, -36.0), (-62.0, -26.0), (-64.0, -16.0)], 2.2), ([(18.0, -58.0), (32.0, -50.0), (50.0, -52.0)], 2.8), ([(22.0, -47.0), (34.0, -41.0), (48.0, -43.0)], 2.2), ([(-14.0, -72.0), (-2.0, -62.0), (4.0, -50.0)], 2.2)] { l.fil(&courbe(&v), fuseau(e), ombre); }
        for (x, y, r) in [(-58.0, -30.0, 2.2), (-36.0, -30.0, 2.8), (-28.0, -22.0, 1.8), (-60.0, -44.0, 1.8), (-10.0, -52.0, 2.4), (-36.0, -52.0, 1.8), (-16.0, -34.0, 2.2)] { l.plein(&ellipse(x, y, r, r * 0.8, 0.0, 8), voile(0x8A5C70, 0.7), voile(0x8A5C70, 0.7)); }
    });
    // La nageoire de devant se lève et retombe.
    let n = geste(vie, 5.0, 2.2, 0.0);
    let f = c.trait_de(4.0).plie(vec2(10.0, -32.0), 0.62 * n, 1.0, 1.0);
    f.forme(&lisse(&[(12.0, -42.0), (22.0, -26.0), (12.0, -10.0), (-8.0, -1.0), (-30.0, 0.0), (-34.0, -7.0), (-20.0, -14.0), (-8.0, -26.0), (-2.0, -40.0)]), hex(0xD9A99C), hex(0x8E647A));
    for x in [-26.0, -18.0, -10.0] { f.crayon(&courbe(&[(x, -5.6 - (x + 26.0) * 0.12), (x + 7.0, -9.0 - (x + 26.0) * 0.3)]), 2.2); }
    // La tête, tournée vers le large : elle hoche quand il souffle.
    let h = c.va(0.0, 1.5 * s).plie(vec2(46.0, -90.0), 0.035 * onde(vie, 3.6, 0.9), 1.0, 1.0);
    h.forme(&lisse(&[(4.0, -96.0), (8.0, -119.0), (24.0, -135.0), (46.0, -140.0), (67.0, -134.0), (80.0, -118.0), (84.0, -98.0), (74.0, -76.0), (46.0, -68.0), (16.0, -75.0)]), hex(0xEBC3B2), hex(0xB5838A));
    lot(&h, |l| {
        l.fil(&courbe(&[(14.0, -108.0), (24.0, -126.0), (42.0, -133.0), (54.0, -132.0)]), fuseau(5.4), voile(0xFFFFFF, 0.65));
        for v in [[(44.0, -129.0), (52.0, -127.0), (60.0, -129.0)], [(47.0, -123.6), (52.0, -122.4), (57.0, -123.6)]] { l.fil(&courbe(&v), fuseau(2.2), ombre); }
    });
    // Les défenses, puis les deux joues de la moustache.
    for (x, d) in [(43.0f32, -4.0f32), (76.0, 3.0)] {
        h.trait_de(3.6).forme(&lisse(&[(x - 7.4, -80.0), (x - 6.4 + d * 0.4, -56.0), (x - 1.0 + d, -31.0), (x + 3.0 + d, -32.0), (x + 6.4 + d * 0.5, -56.0), (x + 7.4, -80.0)]), hex(0xFFFDF0), hex(0xEBD6C2));
        h.ligne(&courbe(&[(x - 2.0, -68.0), (x - 1.6 + d * 0.4, -54.0), (x + d * 0.9, -41.0)]), 2.2, voile(0xFFFFFF, 0.9));
    }
    let g = 0.04 * onde(vie, 0.9, 0.0) + 0.1 * geste(vie, 3.6, 0.9, 0.6);
    h.trait_de(3.0).forme(&lisse(&[(52.0, -78.0), (60.0, -82.0), (68.0, -78.0), (66.0, -67.0), (60.0, -63.0), (54.0, -67.0)]), hex(0xB75E72), hex(0x8E4260));
    for s in [-1.0f32, 1.0] {
        let m = h.trait_de(4.0).plie(vec2(60.0, -92.0), -s * g, 1.0, 1.0);
        let k = if s > 0.0 { 0.92 } else { 1.04 };
        let v = |x: f32, y: f32| (60.0 + s * k * x, y);
        m.forme(&lisse(&[v(0.0, -97.0), v(12.0, -104.0), v(27.0, -98.0), v(33.0, -84.0), v(26.0, -71.0), v(11.0, -70.0), v(1.0, -80.0)]), hex(0xFFE9DC), hex(0xE4B8AC));
        lot(&m, |l| {
            for (x, y) in [(10.0, -93.0), (18.0, -90.0), (10.0, -84.0), (18.0, -81.0), (25.0, -87.0)] { l.rond(v(x, y).0, y, 1.5, 1.5, hex(0xA96F78)); }
            for (x, y, a, b) in [(27.0, -92.0, 17.0, -6.0), (28.0, -86.0, 18.0, 1.0), (26.0, -80.0, 16.0, 7.0), (20.0, -76.0, 10.0, 12.0)] { l.fil(&courbe(&[v(x, y), v(x + a * 0.6, y + b * 0.3), v(x + a, y + b)]), |k| 2.8 - 1.8 * k, p.encre); }
        });
    }
    h.plein(&lisse(&[(51.0, -104.0), (60.0, -107.0), (69.0, -104.0), (65.0, -96.0), (60.0, -93.0), (55.0, -96.0)]), p.encre, p.encre);
    h.plein(&ellipse(57.4, -103.0, 2.6, 1.6, -0.3, 8), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
    for x in [30.0, 69.0] { oeil(&h, x, -113.0, 4.6, 1.0, vie, 4.9); }
    joue(&h, 20.0, -101.0, 5.4, 0xF08E94);
    // Son souffle fait un petit nuage.
    if let Some(t) = vie {
        let u = (t / 3.6 + 0.1).fract();
        lot(&h, |l| for s in [-1.0f32, 1.0] { l.flou(60.0 + s * (16.0 + 30.0 * u), -66.0 + 6.0 * u, 6.0 + 14.0 * u, 5.0 + 9.0 * u, voile(0xFFFFFF, 0.8 * (1.0 - u) * (u * 6.0).min(1.0))); });
    }
}

fn canne(p: &Plume, vie: Option<f32>) {
    let (q4, q3) = (p.trait_de(4.0), p.trait_de(3.2));
    // Ça mord : le fil tire par petits coups, le bouchon plonge.
    let mord = geste(vie, 4.8, 1.8, 0.0);
    let tire = mord * (0.75 + 0.25 * onde(vie, 0.42, 0.0));
    // Le trou dans la glace, son bourrelet de neige, l'eau sombre.
    p.forme(&lisse(&[(-73.0, -10.0), (-65.0, -21.0), (-42.0, -26.0), (-18.0, -23.0), (-4.0, -13.0), (-6.0, -3.0), (-24.0, 2.0), (-46.0, 3.0), (-67.0, -1.0)]), hex(0xFFFDFB), hex(0xC3D0F0));
    q4.forme(&ellipse(-39.0, -13.0, 25.0, 8.2, 0.0, 26), hex(0x3F5E9E), hex(0x6FA4D2));
    lot(p, |l| {
        for k in 0..2 {
            let u = vie.map_or(0.35 + 0.35 * k as f32, |t| (t * 0.42 + 0.5 * k as f32).fract());
            let v: Vec<Vec2> = (0..=16).map(|i| vec2(-41.0, -11.6) + Vec2::from_angle(i as f32 * TAU / 16.0) * vec2(5.0 + 14.0 * u, 1.8 + 4.0 * u)).collect();
            l.fil(&v, |_| 1.7, voile(0xE6F6FF, 0.9 * (1.0 - u)));
        }
        for (x, y) in [(-62.0, -4.0), (-30.0, -1.4), (-12.0, -7.0)] { l.fil(&courbe(&[(x - 6.0, y), (x, y - 1.6), (x + 6.0, y)]), fuseau(1.8), voile(0x8FA0D6, 0.7)); }
    });
    // Le tabouret de bois, le plaid jeté dessus, une bouteille qui fume.
    for (a, b) in [(34.0, 27.0), (61.0, 67.0)] { q3.tige(&poly(&[(a, -58.0), (b, -3.0)]), 5.0, hex(0xD9A47E)); }
    q3.tige(&poly(&[(31.0, -20.0), (64.0, -20.0)]), 3.4, hex(0xC08A68));
    if let Some(t) = vie {
        lot(p, |l| for k in 0..5 {
            let u = (t * 0.3 + 0.2 * k as f32).fract();
            l.flou(55.0 + 3.0 * (u * 6.0 + t).sin(), -98.0 - 26.0 * u, 3.0 + 6.0 * u, 4.0 + 6.0 * u, voile(0xFFFFFF, 0.8 * (1.0 - u) * (u * 6.0).min(1.0)));
        });
    }
    q3.forme(&arrondi4(48.0, -93.0, 14.0, 26.0, [4.0, 4.0, 2.0, 2.0]), hex(0x8FE0D6), hex(0x3F9FB4));
    q3.forme(&arrondi4(50.0, -100.0, 10.0, 8.0, [3.0, 3.0, 1.0, 1.0]), hex(0xFFFAF2), hex(0xC9D3EE));
    p.ligne(&poly(&[(52.0, -87.0), (52.0, -74.0)]), 2.4, voile(0xFFFFFF, 0.7));
    q4.forme(&arrondi(24.0, -68.0, 46.0, 12.0, 5.0), hex(0xF0C79A), hex(0xB9805F));
    q4.forme(&lisse(&[(32.0, -69.0), (50.0, -71.0), (64.0, -69.0), (66.0, -52.0), (65.0, -32.0), (50.0, -29.0), (31.0, -32.0), (30.0, -52.0)]), hex(0xFFA684), hex(0xD8584E));
    lot(p, |l| {
        for x in [36.6, 47.6, 58.6] { l.droit((x, -68.0), (x, -31.0), 3.4, 3.4, voile(0xFFF0DA, 0.75)); }
        for y in [-60.0, -48.0, -37.0] { l.droit((32.0, y), (64.4, y), 3.0, 3.0, voile(0x9C3350, 0.45)); }
        for k in 0..8 { let x = 33.4 + 4.2 * k as f32; l.droit((x, -29.0), (x + 0.6 * onde(vie, 1.7, k as f32), -24.0), 2.4, 1.6, hex(0xFFD9B8)); }
    });
    // La canne, plantée dans son tas de neige, ploie quand ça mord.
    let f = 9.0 * tire;
    let bois = courbe(&[(10.0, -8.0), (8.0, -56.0), (0.0, -106.0 + f * 0.3), (-16.0 - f * 0.3, -146.0 + f * 0.7), (-39.0 - f * 0.2, -170.0 + 1.6 * f)]);
    let z = bois[bois.len() - 1];
    let eau = -15.0 + 6.0 * mord + 0.8 * onde(vie, 1.6, 0.0);
    p.ligne(&courbe(&[(z.x, z.y), (z.x - 3.0 * (1.0 - tire), (z.y + eau) * 0.5), (-41.0, eau - 10.0)]), 2.0, voile(0x5E6EA6, 0.95));
    membre(&q3, &bois, |k| 10.0 - 4.4 * k, hex(0x9C6A5C), hex(0xF0C08E));
    membre(&q3, &poly(&[(10.6, -14.0), (9.0, -42.0)]), |_| 13.0, hex(0x5F9FB6), hex(0x86D6D0));
    lot(p, |l| for (k, a) in [(0.36, 9.0), (0.62, 7.4), (0.84, 6.0)] { let v = bois[(k * (bois.len() - 1) as f32) as usize]; l.rond(v.x - a * 0.4, v.y, 2.4, 2.4, hex(0x55618F)); });
    q3.forme(&ellipse(1.0, -52.0, 8.4, 8.4, 0.0, 20), hex(0xF4F6FE), hex(0xA2AFDA));
    let m = vec2(1.0, -52.0) + Vec2::from_angle(2.2 - 3.0 * tire) * 9.0;
    q3.tige(&[vec2(1.0, -52.0), m], 1.6, hex(0xD5DCF2));
    q3.forme(&ellipse(m.x, m.y, 3.0, 3.0, 0.0, 10), hex(0xFFB088), hex(0xDB6A4E));
    congere(&q4, 8.0, 16.0, 13.0);
    // Le bouchon.
    let b = q3.va(-41.0, eau).plie(Vec2::ZERO, 0.14 * onde(vie, 1.6, 0.7), 1.0, 1.0 - 0.55 * mord);
    b.trait_de(2.8).forme(&ellipse(0.0, -5.0, 5.4, 6.6, 0.0, 16), hex(0xFFFDF6), hex(0xF3DCD6));
    b.plein(&(0..=9).map(|i| vec2(0.0, -5.4) + Vec2::from_angle(-PI * i as f32 / 9.0) * vec2(4.0, 5.0)).collect::<Vec<_>>(), hex(0xF58070), hex(0xE05A56));
    // Le seau ; un poisson y barbote.
    let o = q3.plie(vec2(37.0, -22.0), 0.12 * onde(vie, 0.8, 0.0) * (1.0 + geste(vie, 3.1, 1.0, 0.0)), 1.0, 1.0);
    o.forme(&lisse(&[(33.0, -20.0), (34.0, -34.0), (27.0, -45.0), (36.0, -45.0), (40.0, -40.0), (46.0, -45.0), (53.0, -42.0), (44.0, -33.0), (44.0, -20.0)]), hex(0xBFEDEA), hex(0x5FB6C8));
    for x in [36.4, 41.0] { o.crayon(&poly(&[(x, -39.0), (x + 0.4, -33.0)]), 1.8); }
    q4.forme(&poly(&[(20.0, -28.0), (56.0, -28.0), (52.0, -1.0), (48.0, 1.6), (28.0, 1.6), (24.0, -1.0)]), hex(0xDCE4F8), hex(0x8E9CCC));
    q4.forme(&arrondi(17.0, -31.0, 42.0, 6.6, 3.2), hex(0xF8FAFF), hex(0xB4C0E4));
    lot(p, |l| {
        l.droit((28.0, -22.0), (30.6, -3.0), 4.4, 3.0, voile(0xFFFFFF, 0.75));
        l.plein(&poly(&[(44.0, -23.0), (53.4, -23.0), (50.0, -1.0), (43.0, 0.0)]), voile(0x55659E, 0.24), voile(0x55659E, 0.4));
        l.fil(&courbe(&[(22.6, -15.0), (38.0, -12.6), (53.4, -15.0)]), |_| 2.2, hex(0x6E7DB4));
    });
}

fn pingouin(p: &Plume, vie: Option<f32>) {
    let (haut, bas) = (hex(0x7586C4), hex(0x46549A));
    // Il se dandine d'un pied sur l'autre.
    let s = onde(vie, 1.7, 0.0);
    let q = p.plie(vec2(0.0, -6.0), 0.06 + 0.055 * s, 1.0, 1.0);
    // La queue, l'aileron du fond qui salue.
    q.trait_de(4.0).forme(&lisse(&[(26.0, -28.0), (42.0, -16.0), (46.0, -7.0), (33.0, -8.0), (18.0, -12.0)]), haut, bas);
    let a = q.plie(vec2(-33.0, -80.0), 0.14 + 0.13 * onde(vie, 0.85, 0.0), 1.0, 1.0);
    a.trait_de(4.0).forme(&lisse(&[(-30.0, -86.0), (-41.0, -74.0), (-47.0, -54.0), (-45.0, -42.0), (-38.0, -45.0), (-28.0, -58.0), (-24.0, -76.0)]), haut, bas);
    // Le corps d'une pièce, le ventre et la figure en crème.
    q.forme(&lisse(&[(-4.0, -146.0), (18.0, -141.0), (31.0, -124.0), (33.0, -104.0), (38.0, -82.0), (43.0, -54.0), (40.0, -28.0), (24.0, -11.0), (0.0, -7.0), (-24.0, -11.0), (-40.0, -28.0), (-43.0, -54.0), (-38.0, -82.0), (-35.0, -104.0), (-35.0, -124.0), (-24.0, -141.0)]), haut, bas);
    lot(&q, |l| l.plein(&lisse(&[(14.0, -120.0), (25.0, -108.0), (25.0, -94.0), (14.0, -84.0), (0.0, -88.0), (4.0, -106.0)]), hex(0xFFE09A), hex(0xFFBE6C)));
    pan(&q, &[(-14.0, -98.0), (6.0, -92.0), (22.0, -76.0), (28.0, -50.0), (22.0, -26.0), (2.0, -13.0), (-18.0, -15.0), (-33.0, -29.0), (-37.0, -52.0), (-32.0, -80.0)], hex(0xFFFDF8), hex(0xDFE3F6));
    pan(&q, &[(-6.0, -128.0), (5.0, -134.0), (17.0, -127.0), (20.0, -112.0), (13.0, -98.0), (-4.0, -92.0), (-22.0, -96.0), (-31.0, -108.0), (-30.0, -124.0), (-18.0, -133.0)], hex(0xFFFDF8), hex(0xFFF2E4));
    lot(&q, |l| {
        for (x, y) in [(-10.0, -62.0), (4.0, -60.0), (-20.0, -48.0), (-6.0, -46.0), (9.0, -45.0), (-12.0, -32.0), (3.0, -31.0)] { l.fil(&courbe(&[(x - 4.0, y - 2.0), (x, y + 1.6), (x + 4.0, y - 2.0)]), fuseau(1.8), hex(0xBCC6E8)); }
        l.fil(&courbe(&[(-14.0, -139.0), (0.0, -141.6), (14.0, -137.0)]), fuseau(3.4), voile(0xFFFFFF, 0.5));
    });
    // Les pieds palmés, l'un après l'autre.
    for x in [-19.0f32, 15.0] {
        let l = 3.4 * (s * x.signum()).max(0.0);
        p.trait_de(3.6).forme(&lisse(&[(x - 7.0, -13.0 - l), (x + 7.0, -13.0 - l), (x + 13.0, -3.0 - l), (x + 7.0, 1.0 - l), (x + 2.0, -0.8 - l), (x - 4.0, 1.4 - l), (x - 9.0, -0.6 - l), (x - 15.0, 0.6 - l), (x - 16.0, -5.0 - l)]), hex(0xFFC27A), hex(0xE98250));
        for d in [-4.0, 3.0] { p.crayon(&poly(&[(x + d, -8.0 - l), (x + d * 1.6 - 1.0, -3.6 - l)]), 1.8); }
    }
    // Le bec, les yeux.
    for x in [-20.0, 6.0] { oeil(&q, x, -114.0, 5.2, -1.0, vie, 3.4); }
    joue(&q, -26.0, -103.0, 4.6, 0xF7A0AC);
    joue(&q, 11.0, -103.0, 5.4, 0xF7A0AC);
    q.trait_de(3.2).forme(&lisse(&[(-17.0, -107.0), (-9.0, -112.0), (-1.0, -107.0), (-5.0, -101.0), (-10.0, -95.0), (-14.0, -101.0)]), hex(0xFFC27A), hex(0xE98250));
    q.crayon(&courbe(&[(-15.0, -105.0), (-9.0, -103.0), (-3.0, -105.0)]), 1.8);
    // Le cache-oreilles, deux gros pompons.
    membre(&q.trait_de(3.4), &(0..=18).map(|i| -PI * (0.05 + 0.05 * i as f32)).map(|a| vec2(-2.0 + 35.0 * a.cos(), -117.0 + 31.4 * a.sin())).collect::<Vec<_>>(), |_| 8.0, hex(0xFFE9DC), hex(0xFFE9DC));
    for (x, r) in [(-38.0, 10.0), (33.0, 13.0)] {
        q.trait_de(3.6).forme(&crate::plume::bosses(x, -113.0, r, r * 1.16, 11, 0.05, 0.3 * onde(vie, 1.7, x)), hex(0xFFAEB4), hex(0xE26A86));
        q.plein(&ellipse(x - r * 0.24, -117.6, r * 0.34, r * 0.4, 0.4, 10), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.2));
    }
    // L'aileron de devant bat contre le flanc.
    let a = q.plie(vec2(34.0, -80.0), -0.06 - 0.2 * onde(vie, 0.85, 0.6).max(-0.3), 1.0, 1.0);
    a.trait_de(4.0).forme(&lisse(&[(27.0, -84.0), (38.0, -78.0), (47.0, -56.0), (48.0, -38.0), (40.0, -36.0), (30.0, -50.0), (24.0, -70.0)]), haut, bas);
    a.ligne(&courbe(&[(36.0, -72.0), (41.0, -58.0), (43.0, -47.0)]), 2.8, voile(0xFFFFFF, 0.4));
}

fn ours(p: &Plume, vie: Option<f32>) {
    let (haut, bas, pli) = (hex(0xFFFCF4), hex(0xCBD2EE), hex(0xA2AEDA));
    let (q4, s) = (p.trait_de(4.0), onde(vie, 3.8, 0.0));
    // La petite queue, puis le corps assis, en poire, et son long cou.
    q4.forme(&ellipse(68.0, -26.0, 12.0, 11.0, 0.3, 20), haut, bas);
    let c = p.plie(Vec2::ZERO, 0.0, 1.0 + 0.008 * s, 1.0 + 0.012 * s);
    c.forme(&lisse(&[(-34.0, -4.0), (-50.0, -30.0), (-46.0, -66.0), (-34.0, -98.0), (-22.0, -132.0), (18.0, -146.0), (44.0, -122.0), (62.0, -86.0), (72.0, -44.0), (64.0, -10.0), (40.0, 0.0), (0.0, 1.0)]), haut, bas);
    pan(&c, &[(44.0, -114.0), (60.0, -82.0), (69.0, -44.0), (62.0, -11.0), (38.0, -2.0), (0.0, -2.0), (34.0, -18.0), (50.0, -50.0), (50.0, -84.0)], voile(0x7F8CC8, 0.05), voile(0x7F8CC8, 0.4));
    lot(&c, |l| {
        l.plein(&lisse(&[(-30.0, -56.0), (-6.0, -64.0), (18.0, -56.0), (26.0, -34.0), (12.0, -12.0), (-18.0, -10.0), (-38.0, -30.0)]), voile(0xFFFFFF, 0.9), voile(0xFFF3EE, 0.75));
        for (x, y) in [(26.0, -112.0), (38.0, -122.0), (62.0, -58.0), (62.0, -40.0)] { l.fil(&courbe(&[(x - 4.0, y - 4.0), (x, y + 1.0), (x + 5.0, y + 1.0)]), fuseau(2.0), pli); }
    });
    // Les pattes de derrière, plante en avant.
    for (x, r) in [(-46.0f32, -0.16f32), (46.0, 0.16)] {
        let b = c.plie(vec2(x, -6.0), r + 0.05 * onde(vie, 3.8, x * 0.03), 1.0, 1.0);
        b.forme(&ellipse(x, -21.0, 25.0, 22.0, 0.0, 30), haut, hex(0xD4DAF1));
        lot(&b, |l| {
            l.plein(&lisse(&[(x - 11.0, -15.0), (x - 8.0, -23.0), (x, -25.0), (x + 8.0, -23.0), (x + 11.0, -15.0), (x + 5.0, -7.0), (x - 5.0, -7.0)]), hex(0x8391C6), hex(0x6574AE));
            for (dx, dy) in [(-14.0, -29.0), (-5.0, -34.6), (5.0, -34.6), (14.0, -29.0)] { l.plein(&ellipse(x + dx, dy, 4.0, 4.4, dx * 0.03, 12), hex(0x8391C6), hex(0x6574AE)); }
        });
    }
    // Ses deux bras passent derrière son poisson, qu'il tient à deux pattes et qui frétille.
    let g = 0.04 * onde(vie, 1.9, 0.0);
    let bras = [([(-30.0, -112.0), (-51.0, -94.0), (-54.0, -70.0), (-36.0, -57.0)], 24.0), ([(42.0, -112.0), (61.0, -90.0), (55.0, -64.0), (28.0, -55.0)], 27.0)].map(|(v, e)| (c.plie(v[0].into(), g * (v[0].0 as f32).signum(), 1.0, 1.0), v, e));
    for (a, v, e) in &bras { membre(a, &courbe(v), |k| e + 1.0 - 3.0 * k, hex(0xEEF0FB), hex(0xFFFDF8)); }
    let f = c.va(0.0, 1.5 * onde(vie, 3.8, 0.4)).plie(vec2(0.0, -76.0), -0.12 + 0.05 * onde(vie, 0.7, 0.0), 1.0, 1.0).trait_de(4.0);
    let b = f.plie(vec2(34.0, -78.0), 0.24 * onde(vie, 0.7, 0.6), 1.0, 1.0);
    b.forme(&lisse(&[(30.0, -78.0), (46.0, -94.0), (60.0, -99.0), (54.0, -78.0), (60.0, -58.0), (46.0, -63.0)]), hex(0xFFB98A), hex(0xE27058));
    f.trait_de(3.4).forme(&lisse(&[(-20.0, -94.0), (-10.0, -106.0), (12.0, -103.0), (20.0, -90.0)]), hex(0xFFB98A), hex(0xE27058));
    f.forme(&lisse(&[(-64.0, -76.0), (-52.0, -91.0), (-28.0, -99.0), (4.0, -96.0), (30.0, -84.0), (41.0, -78.0), (30.0, -71.0), (4.0, -58.0), (-28.0, -55.0), (-52.0, -63.0)]), hex(0xFFCFA2), hex(0xF08A70));
    pan(&f, &[(-58.0, -70.0), (-28.0, -68.0), (4.0, -71.0), (32.0, -76.0), (4.0, -61.0), (-28.0, -57.0), (-50.0, -64.0)], hex(0xFFF3E6), hex(0xFFE1D2));
    lot(&f, |l| {
        l.fil(&courbe(&[(-37.0, -94.0), (-30.0, -78.0), (-38.0, -60.0)]), fuseau(3.0), hex(0xC9604F));
        for (x, y) in [(-19.0, -84.0), (-7.0, -88.0), (-9.0, -77.0), (4.0, -82.0), (15.0, -80.0), (-20.0, -73.0)] { l.fil(&courbe(&[(x - 1.0, y - 4.4), (x + 2.8, y), (x - 1.0, y + 4.4)]), fuseau(2.2), hex(0xD8705A)); }
        l.fil(&courbe(&[(-50.0, -86.0), (-28.0, -94.0), (0.0, -92.0)]), fuseau(3.0), voile(0xFFFFFF, 0.8));
        l.rond(-49.0, -80.0, 5.2, 5.6, WHITE);
        l.rond(-50.0, -79.6, 2.9, 3.3, p.encre);
        l.rond(-49.0, -81.0, 1.0, 1.0, WHITE);
    });
    f.crayon(&courbe(&[(-61.0, -72.0), (-55.0, -70.0), (-51.0, -71.6)]), 2.2);
    for (a, v, _) in &bras {
        let (x, y) = v[3];
        a.forme(&ellipse(x, y, 13.4, 12.4, 0.0, 24), hex(0xFFFDF8), hex(0xE3E7F6));
        for u in [-5.0, 0.0, 5.0] { a.crayon(&poly(&[(x + u, y - 9.6), (x + u * 0.9, y - 4.6)]), 2.4); }
    }
    // La tête longue, au museau busqué ; elle renifle.
    let n = geste(vie, 4.4, 1.6, 0.0) * onde(vie, 0.36, 0.0);
    let h = c.plie(vec2(4.0, -130.0), 0.05 * onde(vie, 3.8, 0.8), 1.0, 1.0);
    for (x, y) in [(-24.0, -185.0), (29.0, -183.0)] {
        h.trait_de(4.2).forme(&ellipse(x, y, 11.0, 11.0, 0.0, 22), haut, hex(0xDDE2F5));
        h.plein(&ellipse(x - 0.5, y + 1.0, 5.8, 5.8, 0.0, 14), hex(0xF8C6CC), hex(0xE9A2B4));
    }
    h.forme(&lisse(&[(-40.0, -152.0), (-35.0, -172.0), (-20.0, -187.0), (3.0, -193.0), (26.0, -186.0), (40.0, -168.0), (43.0, -146.0), (35.0, -126.0), (14.0, -114.0), (-12.0, -113.0), (-32.0, -124.0)]), haut, hex(0xDCE1F5));
    lot(&h, |l| {
        l.fil(&courbe(&[(-31.0, -166.0), (-18.0, -180.0), (2.0, -187.0), (14.0, -185.0)]), fuseau(5.0), WHITE);
        l.flou(28.0, -134.0, 18.0, 22.0, voile(0x8A97D0, 0.3));
    });
    let m = h.va(-0.8 * n, 1.6 * n);
    m.forme(&lisse(&[(-57.0, -136.0), (-53.0, -148.0), (-39.0, -157.0), (-19.0, -156.0), (-4.0, -146.0), (0.0, -131.0), (-9.0, -119.0), (-29.0, -114.0), (-48.0, -121.0)]), WHITE, hex(0xE2E6F7));
    m.plein(&lisse(&[(-55.0, -147.0), (-46.0, -154.0), (-32.0, -152.0), (-32.0, -144.0), (-42.0, -138.0), (-51.0, -140.0)]), p.encre, p.encre);
    m.plein(&ellipse(-46.0, -149.6, 3.8, 1.9, -0.2, 8), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
    m.crayon(&courbe(&[(-42.0, -139.0), (-40.0, -132.0), (-31.0, -126.6), (-20.0, -127.4), (-14.0, -132.0)]), 3.0);
    m.crayon(&courbe(&[(-40.0, -132.0), (-46.0, -128.0), (-50.0, -129.6)]), 2.8);
    for (x, s) in [(-29.0, -0.4), (9.0, 1.0)] { oeil(&h, x, -165.0, 4.8, -1.0, vie, 4.1); if s > 0.0 { joue(&h, x + 9.0, -150.0, 6.0, 0xF7A8B8); } }
}
