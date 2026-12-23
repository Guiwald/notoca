//! « Le Château fort » : la cour d'un royaume de conte, un matin de fête ; la herse est levée sur les collines. La
//! surprise : le dragon souffle des cœurs de feu, qui montent, grandissent et s'effacent en étincelles.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Le Château fort",
    objets: [
        Objet { nom: "La couronne", pluriel: false, l: 150.0, h: 124.0, x: 315.0, y: 772.0, g: 0.97, pose: Pose::Sol, numero: (0.0, -26.0), dessin: couronne },
        Objet { nom: "Le bouclier", pluriel: false, l: 108.0, h: 140.0, x: 580.0, y: 782.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -76.0), dessin: bouclier },
        Objet { nom: "L'épée dans la pierre", pluriel: false, l: 124.0, h: 172.0, x: 463.0, y: 788.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -30.0), dessin: epee },
        Objet { nom: "L'étendard", pluriel: false, l: 100.0, h: 238.0, x: 580.0, y: 616.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -150.0), dessin: etendard },
        Objet { nom: "Le trône", pluriel: false, l: 138.0, h: 204.0, x: 312.0, y: 594.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -60.0), dessin: trone },
        Objet { nom: "L'armure", pluriel: false, l: 114.0, h: 212.0, x: 450.0, y: 612.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -110.0), dessin: armure },
        Objet { nom: "La licorne", pluriel: false, l: 222.0, h: 226.0, x: 126.0, y: 786.0, g: 1.0, pose: Pose::Sol, numero: (10.0, -88.0), dessin: licorne },
        Objet { nom: "La catapulte", pluriel: false, l: 206.0, h: 152.0, x: 127.0, y: 546.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -50.0), dessin: catapulte },
        Objet { nom: "Le donjon", pluriel: false, l: 172.0, h: 344.0, x: 104.0, y: 376.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -110.0), dessin: donjon },
        Objet { nom: "Le dragon", pluriel: false, l: 264.0, h: 238.0, x: 504.0, y: 358.0, g: 1.0, pose: Pose::Sol, numero: (6.0, -80.0), dessin: dragon },
    ],
    ordre: [8, 9, 3, 7, 5, 4, 1, 2, 0, 6],
    vide: [(0xF7F0FA, 0x7F68A2), (0xEEF2FD, 0x6478AE)],
    encre: 0x46375A,
    ombre: (0x5C4A8C, 0.28),
    decor,
    devant,
};

// ----- Quelques outils de plus -----

/// Beaucoup de petits détails en un seul maillage, posés dans l'ordre : des pierres, des feuilles, des plis.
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

    /// Une petite forme bombée, sans trait, en dégradé de haut en bas.
    fn plein(&mut self, q: &[Vec2], haut: Color, bas: Color) {
        self.verse(q.len() * 3);
        let k = self.v.len() as u16;
        let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        for (i, &v) in q.iter().enumerate() { self.sommet(v, mix4(haut, bas, (v.y - lo) / (hi - lo).max(0.01))); if i > 1 { self.i.extend([k, k + i as u16 - 1, k + i as u16]); } }
    }

    fn rond(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) { self.plein(&ellipse(x, y, rx, ry, 0.0, if rx > 5.0 { 14 } else { 8 }), c, c); }

    fn quad(&mut self, q: [(f32, f32); 4], haut: Color, bas: Color) { self.plein(&poly(&q), haut, bas); }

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

    /// Une étoile à `n` branches, juste.
    fn etoile(&mut self, x: f32, y: f32, r: f32, creux: f32, n: usize, c: Color) {
        let q = etoile(x, y, r, creux, n, 0.0);
        for i in 0..q.len() { self.plein(&[vec2(x, y), q[i], q[(i + 1) % q.len()]], c, c); }
    }

    /// Un brin de lierre le long de `q` et ses `n` feuilles, longues de `g`.
    fn lierre(&mut self, q: &[Vec2], n: u32, g: f32, t: f32, c: u32, d: u32) {
        self.fil(q, |k| 2.6 - 1.4 * k, hex(c));
        for i in 0..n {
            let a = if i % 2 == 0 { 0.5 } else { 2.6 } + 0.12 * (t * 0.9 + i as f32).sin() + 0.5 * des(i, q[0].x as u32);
            self.feuille(sur(q, 0.04 + 0.96 * i as f32 / n as f32), a, g * (0.8 + 0.5 * des(i, 95)), g * 0.4, hex(c), hex(d));
        }
    }

    /// Une rose : une corolle ronde, des pétales qui s'enroulent.
    fn rose(&mut self, x: f32, y: f32, r: f32, c: u32, d: u32) {
        for k in 0..5 { let a = k as f32 * TAU / 5.0 - 0.3; self.plein(&ellipse(x + 0.42 * r * a.cos(), y + 0.42 * r * a.sin(), 0.62 * r, 0.62 * r, 0.0, 10), hex(c), hex(d)); }
        self.plein(&ellipse(x, y - 0.06 * r, 0.62 * r, 0.6 * r, 0.0, 12), mele(c, 0xFFFFFF, 0.35), hex(c));
        self.fil(&spirale(x, y - 0.06 * r, 0.52 * r, 1.0, 0.4, 1.6, 13), |k| r * 0.13 * (1.0 - 0.4 * k), hex(d));
    }
}

/// La normale au rang `i` d'une ligne.
fn normale(q: &[Vec2], i: usize) -> Vec2 { (q[(i + 1).min(q.len() - 1)] - q[i.saturating_sub(1)]).normalize_or_zero().perp() }

/// Le point d'une ligne à la fraction `k` de ses points.
fn sur(q: &[Vec2], k: f32) -> Vec2 {
    let v = k.clamp(0.0, 1.0) * (q.len() - 1) as f32;
    let i = (v as usize).min(q.len() - 2);
    q[i].lerp(q[i + 1], v - i as f32)
}

/// Une spirale de `n` points, du rayon `r` vers son cœur, aplatie de `e` ; `a` : l'angle du départ, `t` : ses tours.
fn spirale(x: f32, y: f32, r: f32, e: f32, a: f32, t: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| i as f32 / (n - 1) as f32).map(|k| vec2(x, y) + Vec2::from_angle(a + t * TAU * k) * vec2(1.0, e) * r * (1.0 - 0.86 * k)).collect()
}

/// Une épaisseur nulle aux deux bouts : un pli, un reflet, une rayure.
fn fuseau(e: f32) -> impl Fn(f32) -> f32 { move |k| 0.4 + e * (k * PI).sin() }

/// Un mélange de couleurs, transparence comprise.
fn mix4(a: Color, b: Color, k: f32) -> Color { Color { a: a.a + (b.a - a.a) * k, ..mix(a, b, k) } }

type Duo = (u32, u32);
const OR: Duo = (0xFFEC9E, 0xEDA347);
const BLEU: Duo = (0x92ACFA, 0x4A5FC6);
const FRAMBOISE: Duo = (0xFF9ABB, 0xCF4A7C);
const PIERRE: Duo = (0xFFF3EE, 0xD2B4CC);

/// Une forme cernée, d'un duo de couleurs.
fn f(p: &Plume, q: &[Vec2], c: Duo) { p.forme(q, hex(c.0), hex(c.1)); }

/// Le contour symétrique et lisse dont on donne le côté droit, du bas vers le haut.
fn sym(q: &[(f32, f32)]) -> Vec<Vec2> { lisse(&symetrie(q)) }

/// Un éclat à quatre branches, dans le dessin.
fn brille(p: &Plume, x: f32, y: f32, r: f32) { if r > 0.4 { p.plein(&etoile(x, y, r, 0.24, 4, 0.0), WHITE, hex(0xFFF7D0)); } }

/// Une pierre précieuse : sa sertissure, sa facette, son éclat.
fn gemme(p: &Plume, x: f32, y: f32, r: f32, e: f32, c: Duo) {
    p.trait_de(2.8).forme(&ellipse(x, y, r, r * e, 0.0, 16), hex(c.0), hex(c.1));
    p.plein(&ellipse(x - 0.3 * r, y - 0.36 * r * e, 0.32 * r, 0.26 * r, -0.5, 8), WHITE, WHITE);
}

/// Un gland de passementerie pendu en (x, y), tourné de `a`.
fn gland(p: &Plume, x: f32, y: f32, a: f32, g: f32) {
    let q = p.plie(vec2(x, y), a, 1.0, 1.0).va(x, y).trait_de(3.2);
    f(&q, &lisse(&[(-2.6 * g, 3.0 * g), (2.6 * g, 3.0 * g), (6.4 * g, 17.0 * g), (0.0, 18.6 * g), (-6.4 * g, 17.0 * g)]), OR);
    lot(&q, |l| for k in [-1.0f32, 0.0, 1.0] { l.fil(&[vec2(1.4 * k * g, 8.0 * g), vec2(3.0 * k * g, 16.0 * g)], |_| 1.5, hex(0xC67F38)); });
    f(&q, &ellipse(0.0, 1.0 * g, 4.6 * g, 4.4 * g, 0.0, 14), OR);
}

// ----- Le décor -----

/// Le point de fuite de la cour : tout y mène, par la porte ouverte.
const FUITE: Vec2 = vec2(312.0, 330.0);

/// L'abscisse, à la hauteur `y`, d'une ligne du sol qui passe par `x` au bas de l'image.
fn file(x: f32, y: f32) -> f32 {
    FUITE.x + (x - FUITE.x) * (y - FUITE.y) / (H - FUITE.y)
}

/// Un nuage de conte, le milieu de son ventre en (x, y) : des volutes serrées, blanches, roses au ventre.
fn nuage(l: &mut Lot, x: f32, y: f32, g: f32, s: f32, a: f32) {
    const V: [(f32, f32, f32); 8] = [(-66.0, -8.0, 17.0), (72.0, -7.0, 15.0), (-40.0, -20.0, 25.0), (46.0, -18.0, 24.0), (4.0, -34.0, 34.0), (-14.0, -8.0, 25.0), (24.0, -6.0, 22.0), (-92.0, -2.0, 9.0)];
    for (d, r, c, b) in [(3.0, 1.0, 0xE7C6EA, 0xF6BFD6), (-1.6, 0.94, 0xFFFFFF, 0xFFE4EC)] {
        for (u, v, w) in V { l.plein(&ellipse(x + s * u * g, y + (v + d) * g, w * r * g, w * r * g * 0.95, 0.0, if w > 22.0 { 26 } else { 18 }), voile(c, a), voile(b, a)); }
    }
    for (k, (u, v, w)) in V.into_iter().take(5).enumerate() {
        let q: Vec<Vec2> = spirale(0.0, 0.0, 0.7 * w * g, 0.94, -2.4 + 0.3 * k as f32, 1.5, 26).into_iter().map(|q| vec2(x + s * (u * g + q.x), y + (v + 1.0) * g + q.y)).collect();
        l.fil(&q, |k| (0.4 + 0.1 * w * (1.0 - 0.5 * k)) * g * (k * 9.0).min(1.0), voile(0xEDBFDF, 0.75 * a));
    }
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0x86B4EE), (90.0, 0xA9C8F8), (190.0, 0xDCD0F6), (270.0, 0xFFD6E2), (350.0, 0xFFEFD6)]);
    lueur(p, FUITE.x, 236.0, 270.0, 220.0, voile(0xFFF8DE, 0.95));
    lot(p, |l| {
        // Des rayons doux s'ouvrent derrière la porte.
        for k in 0..11u32 {
            let (b, e) = (PI * (1.04 + 0.092 * k as f32) + 0.02 * (t * 0.3 + k as f32).sin(), 0.05 + 0.03 * des(k, 3));
            l.grille(2, 3, |i, j| (vec2(FUITE.x, 300.0) + Vec2::from_angle(b + e * (j as f32 - 1.0)) * [60.0, 420.0][i], voile(0xFFFDEC, if i == 0 && j == 1 { 0.62 } else { 0.0 })));
        }
        for (k, (x, y, g, s, a)) in [(236.0f32, 214.0f32, 0.5f32, 1.0f32, 0.8f32), (396.0, 176.0, 0.62, -1.0, 0.85), (30.0, 250.0, 0.9, 1.0, 0.9), (632.0, 238.0, 0.9, -1.0, 0.9), (250.0, 132.0, 0.86, -1.0, 1.0), (560.0, 104.0, 1.24, 1.0, 1.0), (20.0, 116.0, 1.1, -1.0, 1.0)].into_iter().enumerate() {
            nuage(l, x + 7.0 * (t * 0.09 + k as f32 * 1.7).sin(), y + 1.5 * (t * 0.21 + k as f32).sin(), g, s, a);
        }
    });
}

/// Une colline ronde et ses champs en damier : son sommet, sa largeur, sa hauteur ; `c` : ses quatre verts.
fn colline(l: &mut Lot, x: f32, y: f32, rx: f32, h: f32, c: [u32; 4], brume: f32) {
    let v = |u: f32, k: f32| vec2(x + rx * (u * PI * 0.5).sin() * (0.94 + 0.06 * k) + 5.0 * k * u, y + h - h * (u * PI * 0.5).cos().powf(0.8) * (1.0 - k));
    for r in 0..5u32 {
        for i in 0..10u32 {
            let (a, k) = ([0.0, 0.14, 0.32, 0.55, 0.78][r as usize], [0.14, 0.32, 0.55, 0.78, 1.0][r as usize]);
            let e = des(i + 10 * r, x as u32);
            let t = mele(c[((i + r) % 2) as usize + if e > 0.72 { 2 } else { 0 }], 0xFFEFE4, brume);
            l.grille(2, 3, |m, n| (v(-1.0 + 0.2 * (i as f32 + 0.5 * n as f32), [a, k][m]), mix(t, hex(0xFFF3DC), if m == 0 { 0.12 } else { 0.0 })));
        }
    }
}

fn campagne(p: &Plume, t: f32) {
    // Des monts bleus tout au loin.
    lot(p, |l| for (x, y, w, h, c) in [(120.0f32, 336.0f32, 150.0f32, 96.0f32, 0xCFCBF0u32), (236.0, 336.0, 90.0, 62.0, 0xDAD0F0), (420.0, 336.0, 130.0, 84.0, 0xD2CDF1), (600.0, 336.0, 150.0, 104.0, 0xCBCBF0)] {
        let q: Vec<Vec2> = (0..=16).map(|i| { let u = i as f32 / 8.0 - 1.0; vec2(x + w * u, y - h * (1.0 - u * u).powf(1.6) - 3.0 * (u * 9.0).sin() * (1.0 - u * u)) }).collect();
        l.plein(&q, hex(c), hex(0xF6DDE8));
    });
    let (a, b) = ([0xB9E0B0, 0xCDEBB6, 0xF7E9A6, 0xF6C9CF], [0x9BD3A4, 0xB6E2AC, 0xF6E294, 0xF3B9C6]);
    lot(p, |l| {
        colline(l, 214.0, 268.0, 84.0, 74.0, a, 0.42);
        colline(l, 420.0, 262.0, 110.0, 80.0, a, 0.42);
        colline(l, 40.0, 262.0, 130.0, 100.0, b, 0.2);
        colline(l, 640.0, 250.0, 130.0, 110.0, b, 0.2);
        colline(l, 312.0, 286.0, 82.0, 58.0, b, 0.22);
        // Des arbres en boule au bord du lac.
        for k in 0..26u32 {
            let (x, r) = (196.0 + 9.2 * k as f32 + 5.0 * des(k, 7), 3.0 + 2.6 * des(k, 8));
            let y = 322.0 + 10.0 * des(k, 9);
            l.plein(&ellipse(x, y, r * 1.15, r, 0.0, 9), mele(0xBFE5B0, 0xA6DAB0, des(k, 6)), hex(0x7FC09E));
        }
    });
    // Le lac et ses reflets, entre ses rives.
    degrade(p, 0.0, L, &[(332.0, 0xA9DDB2), (466.0, 0xD6EDBC)]);
    p.plein(&lisse(&[(196.0, 344.0), (250.0, 332.0), (330.0, 331.0), (420.0, 340.0), (430.0, 372.0), (330.0, 392.0), (210.0, 384.0)]), hex(0xBDE2F8), hex(0x8FC9EE));
    lot(p, |l| {
        for k in 0..16u32 {
            let u = des(k, 13);
            l.rond(240.0 + 150.0 * des(k, 14) + 4.0 * (t * 0.4 + k as f32).sin(), 337.0 + 42.0 * u, 4.0 + 13.0 * u, 0.8 + 0.7 * u, voile(0xFFFFFF, 0.55 + 0.3 * (t * 0.8 + 2.0 * k as f32).sin()));
        }
        for (k, (x, y, s)) in [(286.0f32, 358.0f32, 1.0f32), (336.0, 366.0, -1.0), (270.0, 368.0, 1.0)].into_iter().enumerate() {
            // Des cygnes, minuscules, et leur sillage.
            let x = x + 5.0 * (t * 0.16 + k as f32 * 2.0).sin();
            l.rond(x - 3.0 * s, y + 2.4, 11.0, 1.4, voile(0xFFFFFF, 0.7));
            l.plein(&[vec2(x - 9.0 * s, y - 4.0), vec2(x + 5.0 * s, y - 3.0), vec2(x + 5.0 * s, y + 1.0), vec2(x, y + 2.6), vec2(x - 6.0 * s, y + 1.6)], WHITE, hex(0xE6E4F8));
            l.fil(&courbe(&[(x + 4.0 * s, y - 1.0), (x + 7.0 * s, y - 5.0), (x + 4.6 * s, y - 9.0), (x + 7.6 * s, y - 10.0)]), |_| 2.2, WHITE);
            l.quad([(x + 7.0 * s, y - 11.2), (x + 10.6 * s, y - 9.4), (x + 7.0 * s, y - 8.8), (x + 7.0 * s, y - 9.6)], hex(0xFFB46C), hex(0xFFB46C));
        }
        // Le pont de bois et ses planches.
        for k in 0..9 {
            let (y, z) = (386.0 + 8.0 * k as f32, 394.6 + 8.0 * k as f32);
            let (w, x) = (40.0 + 2.2 * k as f32, 42.2 + 2.2 * k as f32);
            l.quad([(312.0 - w, y), (312.0 + w, y), (312.0 + x, z), (312.0 - x, z)], mele(0xEBCDB4, 0xDDB8A6, des(k, 15)), hex(0xC79E9C));
        }
    });
}

/// Des merlons entre `a` et `b`, posés à la hauteur `y`.
fn creneaux(l: &mut Lot, a: f32, b: f32, y: f32, n: usize, h: f32, c: u32, d: u32) {
    let e = (b - a) / (n as f32 * 1.7 - 0.7);
    for k in 0..n {
        let x = a + 1.7 * e * k as f32;
        l.quad([(x, y - h), (x + e, y - h), (x + e, y + 0.5), (x, y + 0.5)], hex(c), hex(d));
        l.quad([(x - 1.0, y - h - 3.4), (x + e + 1.0, y - h - 3.4), (x + e + 1.0, y - h), (x - 1.0, y - h)], hex(0xFFF9F4), hex(0xFFEDE9));
    }
}

/// Le châtelet : deux tourelles, une arche, la herse levée.
fn chatelet(p: &Plume) {
    let (cx, r, y) = (FUITE.x, 62.0, 312.0);
    let arche = |r: f32| -> Vec<Vec2> { [vec2(cx - r, 462.0)].into_iter().chain((0..=20).map(|i| vec2(cx, y) + Vec2::from_angle(PI + PI * i as f32 / 20.0) * r)).chain([vec2(cx + r, 462.0)]).collect() };
    let (a, b, c) = (arche(r), arche(r - 9.0), arche(r + 9.0));
    lot(p, |l| {
        // La herse, au repos dans son fourreau.
        for k in 0..8 { let x = cx - 49.0 + 14.0 * k as f32; let h = 284.0 + if k % 2 == 0 { 2.0 } else { 0.0 }; l.plein(&poly(&[(x - 2.4, 240.0), (x + 2.4, 240.0), (x + 2.4, h), (x, h + 9.0), (x - 2.4, h)]), hex(0xA58CB8), hex(0xC0A3C2)); }
        for y in [262.0, 277.0] { l.quad([(cx - 58.0, y), (cx + 58.0, y), (cx + 58.0, y + 4.0), (cx - 58.0, y + 4.0)], hex(0xB79CC2), hex(0xA58CB8)); }
        // Le mur, l'épaisseur de l'arche, ses claveaux.
        l.grille(a.len(), 2, |i, j| { let u = i as f32 / (a.len() - 1) as f32; if j == 0 { (a[i], mele(0xF4D9E0, 0xE4C2D2, (a[i].y - 250.0) / 200.0)) } else { (vec2(cx - 108.0 + 216.0 * u, if i == 0 || i == a.len() - 1 { 462.0 } else { 226.0 }), hex(if i == 0 || i + 1 == a.len() { 0xDDBDD0 } else { 0xFBE8E8 })) } });
        l.grille(a.len(), 2, |i, j| ([b[i], a[i]][j], mele(0xB294C0, 0xE8C6D4, i as f32 / 22.0)));
        for i in 1..a.len() - 2 { let e = des(i as u32, 17); l.plein(&[a[i].lerp(a[i + 1], 0.08), a[i].lerp(a[i + 1], 0.92), c[i].lerp(c[i + 1], 0.92), c[i].lerp(c[i + 1], 0.08)], mele(0xFFF6F0, 0xF3D9DF, e), mele(0xF6E2E6, 0xE8CAD6, e)); }
        // Le parapet et les deux tourelles.
        l.quad([(cx - 70.0, 222.0), (cx + 70.0, 222.0), (cx + 70.0, 231.0), (cx - 70.0, 231.0)], hex(0xFFF6F2), hex(0xE9CCD8));
        creneaux(l, cx - 62.0, cx + 62.0, 222.0, 6, 13.0, 0xFBE9E8, 0xEBD0DA);
        for s in [-1.0f32, 1.0] {
            let x = cx + s * 88.0;
            l.grille(2, 5, |i, j| (vec2(x + 20.0 * (j as f32 / 2.0 - 1.0), [204.0, 466.0][i]), mix(hex([0xF6DDE2, 0xFFF4EE, 0xF8E2E4, 0xE6C8D6, 0xD2B0CA][if s < 0.0 { 4 - j } else { j }]), hex(0xC9A6C4), 0.3 * i as f32)));
            l.quad([(x - 25.0, 194.0), (x + 25.0, 194.0), (x + 21.0, 207.0), (x - 21.0, 207.0)], hex(0xFFF4F0), hex(0xDDBCCF));
            creneaux(l, x - 25.0, x + 25.0, 194.0, 3, 13.0, 0xFBE9E8, 0xEBD0DA);
            l.plein(&ellipse(x - s * 4.0, 250.0, 3.0, 11.0, 0.0, 10), hex(0x9C84B8), hex(0xB79AC4));
            // Une torche éteinte : c'est le matin.
            l.quad([(x - 3.0, 312.0), (x + 3.0, 312.0), (x + 1.6, 340.0), (x - 1.6, 340.0)], hex(0xD8AE9C), hex(0xB58A98));
            l.quad([(x - 7.0, 303.0), (x + 7.0, 303.0), (x + 4.0, 316.0), (x - 4.0, 316.0)], hex(0xA68CBC), hex(0x8D74A8));
            l.plein(&ellipse(x, 303.0, 7.0, 2.4, 0.0, 10), hex(0x7E659E), hex(0x7E659E));
        }
    });
}

/// Un bastion : sa terrasse (en `y`), sa face où pend le lierre, son retour vers la porte. `s` : -1 à gauche, 1 à droite.
fn bastion(p: &Plume, t: f32, s: f32, x: f32, y: f32) {
    let bord = if s < 0.0 { 0.0 } else { L };
    let (g, d) = (x.min(bord), x.max(bord));
    let fuit = |v: Vec2, k: f32| v.lerp(FUITE, k);
    lot(p, |l| {
        creneaux(l, g + 4.0, d - 4.0, y - 14.0, 9, 20.0, 0xF3DBE2, 0xDDBFD2);
        let (a, b) = (vec2(x, y + 6.0), vec2(x, 512.0));
        // Le retour, éclairé par la porte ; la terrasse ; la face.
        l.plein(&[a, fuit(a, 0.3), fuit(b, 0.3), b], hex(0xFFE9DC), hex(0xF2CDCF));
        l.quad([(g, y - 14.0), (d, y - 14.0), (d, y + 8.0), (g, y + 8.0)], hex(0xFFF3EC), hex(0xF6DFE0));
        l.grille(3, 3, |i, j| (vec2([g, (g + d) * 0.5, d][j], [y + 6.0, y + 60.0, 516.0][i]), mix(hex([0xF1D8E0, 0xE4C5D4, 0xCBA8C8][i]), hex(0xB18FC0), if (j as f32 - 1.0) * s > 0.0 { 0.42 } else { 0.0 })));
        l.quad([(g, y + 6.0), (d, y + 6.0), (d, y + 17.0), (g, y + 17.0)], hex(0xFFF5F0), hex(0xE9CEDA));
        l.quad([(g, y + 17.0), (d, y + 17.0), (d, y + 27.0), (g, y + 27.0)], voile(0x8E6FA8, 0.4), voile(0x8E6FA8, 0.0));
        // Quelques pierres, plus claires ou plus usées.
        for k in 0..26u32 {
            let (r, w) = ((des(k, 21) * 8.0).floor(), 17.0 + 12.0 * des(k, 22));
            let (u, v) = (g + (d - g - w) * des(k, 23), y + 32.0 + 13.5 * r);
            let c = if des(k, 24) > 0.45 { voile(0xFFF6F2, 0.5) } else { voile(0xA07CB0, 0.2) };
            l.plein(&arrondi(u, v, w, 10.6, 2.4).into_iter().step_by(3).collect::<Vec<_>>(), c, c);
        }
        // Deux meurtrières.
        for k in [0.24, 0.8] {
            let u = g + (d - g) * k;
            l.quad([(u - 4.6, y + 40.0), (u + 4.6, y + 40.0), (u + 4.6, y + 82.0), (u - 4.6, y + 82.0)], hex(0xFBE6E8), hex(0xE6C8D6));
            l.quad([(u - 1.9, y + 43.0), (u + 1.9, y + 43.0), (u + 1.9, y + 79.0), (u - 1.9, y + 79.0)], hex(0x7E659E), hex(0x9A7DB4));
            l.quad([(u - 7.0, y + 57.0), (u + 7.0, y + 57.0), (u + 7.0, y + 61.0), (u - 7.0, y + 61.0)], hex(0x7E659E), hex(0x8A6EA8));
        }
        // Le lierre déborde de la terrasse.
        for k in 0..7u32 {
            let (u, h) = (g + (d - g) * (k as f32 + 0.2 + 0.6 * des(k, 25)) / 7.0, 26.0 + 62.0 * des(k, 26));
            let b = 2.4 * (t * 0.5 + k as f32 * 1.3).sin();
            l.lierre(&courbe(&[(u, y + 4.0), (u + 5.0, y + 4.0 + h * 0.4), (u - 3.0 + b * 0.5, y + 4.0 + h * 0.75), (u + 2.0 + b, y + 4.0 + h)]), (h / 6.0) as u32, 10.0, t, 0x7DB892, 0xC4E6AC);
        }
    });
}

fn cour(p: &Plume) {
    sol(p, &[(0.0, 508.0), (190.0, 506.0), (236.0, 458.0), (388.0, 458.0), (420.0, 506.0), (648.0, 508.0)], H, 0xFFEDE6, 0xD9BFDC);
    lot(p, |l| {
        // De grandes dalles : des rangs qui s'élargissent, chacune sa teinte.
        const R: [f32; 9] = [458.0, 484.0, 512.0, 544.0, 582.0, 628.0, 682.0, 742.0, 812.0];
        for r in 0..8u32 {
            let (a, b) = (R[r as usize], R[r as usize + 1]);
            for c in -8..8i32 {
                let e = des((c + 9) as u32 + 20 * r, 31);
                let x = |k: f32, y: f32| file(FUITE.x + 104.0 * (c as f32 + k + 0.5 * (r % 2) as f32), y);
                if (r < 2 && !(-3..3).contains(&c)) || x(1.0, b) < 0.0 || x(0.0, a) > L { continue; }
                let (c, m) = (if e > 0.5 { voile(0xFFFDF6, 0.9 * (e - 0.4)) } else { voile(0xB78FC4, 0.42 * (0.55 - e)) }, 0.02);
                l.quad([(x(m, a + 1.0), a + 1.0), (x(1.0 - m, a + 1.0), a + 1.0), (x(1.0 - m, b), b), (x(m, b), b)], c, c);
                l.quad([(x(0.0, a), a), (x(0.0, a) + 1.4, a), (x(0.0, b) + 2.0, b), (x(0.0, b), b)], voile(0xB08CBC, 0.5), voile(0xB08CBC, 0.5));
            }
            l.quad([(0.0, b - 1.0), (L, b - 1.0), (L, b + 0.8), (0.0, b + 0.8)], voile(0xB08CBC, if b > 508.0 { 0.45 } else { 0.0 }), voile(0xB08CBC, if b > 508.0 { 0.45 } else { 0.0 }));
        }
    });
    // Le matin entre par la porte ; l'ombre mauve reste sur les côtés.
    for (x, y, rx, ry, c, a) in [(312.0, 520.0, 250.0, 110.0, 0xFFF6DA, 0.85), (312.0, 690.0, 220.0, 130.0, 0xFFF3DC, 0.55), (-10.0, 690.0, 190.0, 200.0, 0x9A78BE, 0.42), (658.0, 690.0, 190.0, 200.0, 0x9A78BE, 0.42), (324.0, 836.0, 480.0, 90.0, 0x9A78BE, 0.4)] { lueur(p, x, y, rx, ry, voile(c, a)); }
    // L'estrade : une grande marche, deux petites, et le tapis qui les monte.
    lot(p, |l| {
        l.quad([(204.0, 634.0), (520.0, 634.0), (540.0, 646.0), (190.0, 646.0)], voile(0x6E5298, 0.4), voile(0x6E5298, 0.0));
        // Le tapis : sa moitié large `m`, ses deux galons d'or.
        let tapis = |l: &mut Lot, y0: f32, y1: f32, droit: bool, c: u32, d: u32| for (m, g) in [(96.0, true), (89.0, false), (82.0, true), (79.0, false)] {
            let (a, b) = (file(FUITE.x - m, y0), file(FUITE.x - m, if droit { y0 } else { y1 }));
            let (e, h) = if g { (0xFFE3A0, 0xF3BE74) } else { (c, d) };
            l.quad([(a, y0), (2.0 * FUITE.x - a, y0), (2.0 * FUITE.x - b, y1), (b, y1)], hex(e), hex(h));
        };
        tapis(l, 635.0, H, false, 0x8FA6F2, 0x6076D4);
        for (a, b, y, h) in [(204.0f32, 520.0f32, 616.0f32, 19.0f32), (220.0, 404.0, 601.0, 11.0), (230.0, 394.0, 588.0, 11.0)] {
            let f = |x: f32, y0: f32| FUITE.x + (x - FUITE.x) * (y0 - FUITE.y) / (y - FUITE.y);
            l.quad([(a, y), (b, y), (b, y + h * 0.42), (a, y + h * 0.42)], hex(0xF0D5DE), hex(0xC9A7C8));
            l.quad([(f(a, y - 26.0), y - 26.0), (f(b, y - 26.0), y - 26.0), (b, y), (a, y)], hex(0xFFF9F2), hex(0xFFEBE4));
            l.quad([(a, y - 0.8), (b, y - 0.8), (b, y + 1.6), (a, y + 1.6)], hex(0xFFFFFF), hex(0xFFF6F0));
            tapis(l, y - 20.0, y, false, 0x9DB3F8, 0xA6BBFA);
            tapis(l, y, y + h, true, 0x6F85DE, 0x5B70CC);
        }
        // Un vieux bloc de pierre, où s'appuie le bouclier.
        l.quad([(536.0, 762.0), (L, 762.0), (L, 784.0), (526.0, 776.0)], voile(0x6E5298, 0.36), voile(0x6E5298, 0.0));
        l.quad([(540.0, 694.0), (L, 694.0), (L, 768.0), (540.0, 768.0)], hex(0xF1DBE4), hex(0xC7A6CA));
        l.quad([(552.0, 682.0), (L, 682.0), (L, 696.0), (538.0, 696.0)], hex(0xFFFAF5), hex(0xFFEDE8));
        for (x, y, w, c) in [(546.0, 742.0, 22.0, 0xFFF6F2), (600.0, 746.0, 26.0, 0xA07CB0), (622.0, 724.0, 24.0, 0xFFF6F2)] { l.plein(&arrondi(x, y, w, 10.0, 2.4).into_iter().step_by(3).collect::<Vec<_>>(), voile(c, 0.36), voile(c, 0.36)); }
    });
}

/// Des guirlandes de fanions bleus et or, d'un mur à l'autre.
fn fanions(p: &Plume, t: f32) {
    lot(p, |l| for (k, (a, b, f)) in [(vec2(-10.0, 62.0), vec2(330.0, 10.0), 46.0f32), (vec2(330.0, 10.0), vec2(660.0, 54.0), 44.0)].into_iter().enumerate() {
        let q: Vec<Vec2> = (0..=24).map(|i| i as f32 / 24.0).map(|u| a.lerp(b, u) + vec2(0.0, (4.0 * f + 5.0 * (t * 0.6 + k as f32).sin()) * u * (1.0 - u))).collect();
        l.fil(&q, |_| 1.8, hex(0xFFF7E8));
        for i in 0..12 {
            let (u, v) = (sur(&q, 0.02 + i as f32 / 12.0), sur(&q, 0.074 + i as f32 / 12.0));
            let m = (u + v) * 0.5 + vec2(3.0 * (t * 1.3 + i as f32 * 0.9).sin(), 25.0);
            let c = [(0x7F9BEA, 0x9DB6F6), (0xFFD98C, 0xFFEBB8), (0xF7A9C4, 0xFFCBDA)][(i + k) % 3];
            l.plein(&[u, v, m], hex(c.0), hex(c.1));
        }
    });
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    ciel(p, t);
    campagne(p, t);
    fanions(p, t);
    chatelet(p);
    cour(p);
    bastion(p, t, -1.0, 206.0, 372.0);
    bastion(p, t, 1.0, 410.0, 354.0);
    lot(p, |l| {
        // Des pétales passent, portés par le matin.
        for k in 0..14u32 {
            let u = (t * (0.028 + 0.02 * des(k, 81)) + des(k, 82)).fract();
            let v = vec2(20.0 + 640.0 * des(k, 83) + 34.0 * (u * 9.0 + k as f32).sin(), -10.0 + 820.0 * u);
            l.feuille(v, u * 14.0 + k as f32, 12.0, 5.0, hex(0xFFA9C6), hex(0xFFE8EF));
        }
    });
}

/// La gueule du dragon, dans son propre repère.
const GUEULE: (f32, f32) = (-114.0, -158.0);

/// Un cœur de feu, le milieu en (x, y) ; des flammes le coiffent. `a` : ce qu'il en reste.
fn coeur(p: &Plume, x: f32, y: f32, r: f32, t: f32, a: f32) {
    let v = |b: f32, g: f32| vec2(x, y) + vec2(b.sin().powi(3), -(13.0 * b.cos() - 5.0 * (2.0 * b).cos() - 2.0 * (3.0 * b).cos() - (4.0 * b).cos()) / 16.0 + 0.1 * (1.0 - g)) * r * g;
    lueur(p, x, y, 2.4 * r, 2.3 * r, voile(0xFFC65E, 0.8 * a));
    lot(p, |l| {
        // Les flammèches, plus longues au milieu de chaque lobe ; elles penchent et se redressent.
        for (g, c, d) in [(1.0f32, 0xFF6F7Eu32, 0xFFB05Eu32), (0.62, 0xFFB24E, 0xFFEFA0)] {
            for k in 0..9 {
                let b = 1.75 * (k as f32 / 4.0 - 1.0);
                let h = r * g * (0.4 + 0.3 * (b.abs() * 1.7).sin().max(0.0) + 0.14 * (t * 3.0 + k as f32 * 2.1).sin());
                l.feuille(v(b, 0.86), -PI * 0.5 + 0.34 * b.sin() + 0.2 * (t * 2.1 + k as f32).sin(), h, r * 0.25 * g, voile(c, a), voile(d, 0.9 * a));
            }
        }
        for (g, c, d) in [(1.0, 0xFF8FA6, 0xEE3E66), (0.8, 0xFFA868, 0xFF6F4C), (0.58, 0xFFE28A, 0xFFB040), (0.32, 0xFFFFF4, 0xFFF0A8)] {
            let (o, w) = (v(0.0, 0.0), |i: usize| v(i as f32 / 32.0 * TAU, g * (1.0 + 0.02 * (t * 3.0 + g * 9.0).sin())));
            l.grille(33, 2, |i, j| { let u = [o, w(i)][j]; (u, Color { a, ..mele(c, d, (u.y - y) / r * 0.6 + 0.4) }) });
        }
        l.plein(&ellipse(x - 0.5 * r, y - 0.42 * r, 0.2 * r, 0.12 * r, -0.7, 12), voile(0xFFFFFF, 0.85 * a), voile(0xFFFFFF, 0.5 * a));
    });
}

fn devant(p: &Plume, e: &Etat) {
    let (t, fete) = (e.heure(), e.surprise());
    if fete > 0.0 {
        let o = &SCENE.objets[9];
        let g = vec2(o.x + GUEULE.0 * o.g, o.y + GUEULE.1 * o.g);
        // Deux cœurs se suivent : l'un naît dans une langue de feu quand l'autre finit en étincelles.
        for k in 0..2u32 {
            let u = (t / 7.4 + 0.56 + 0.5 * k as f32).fract();
            let m = sort((u * 1.15).min(1.0));
            let v = g + vec2(-104.0 * m + 9.0 * (t * 0.8 + k as f32 * 3.0).sin() * m, -96.0 * m * m - 22.0 * m);
            let a = fete * (u * 14.0).min(1.0) * (1.0 - ((u - 0.7) / 0.14).clamp(0.0, 1.0));
            let r = 7.0 + 39.0 * m;
            if u < 0.2 { lueur(p, g.x, g.y, 34.0, 26.0, voile(0xFFC65E, 0.9 * fete * (1.0 - u * 5.0))); }
            if a > 0.01 { coeur(p, v.x, v.y, r, t, a); }
            lot(p, |l| for i in 0..18u32 {
                // Les étincelles : quelques-unes le suivent, toutes s'envolent à la fin.
                let (b, d) = (TAU * des(i, 71 + k), des(i, 73));
                let w = ((u - 0.7) / 0.3).clamp(0.0, 1.0);
                let q = v + Vec2::from_angle(b) * r * (0.8 + 0.4 * d + 1.5 * sort(w) * (0.4 + d)) + vec2(0.0, -16.0 * w);
                let f = fete * if w > 0.0 { (w * 6.0).min(1.0) * (1.0 - w) } else { 0.5 * a * (0.5 + 0.5 * (t * 2.2 + i as f32).sin()) };
                l.rond(q.x, q.y, 7.0 + 3.0 * d, 7.0 + 3.0 * d, voile(0xFFC65E, 0.28 * f));
                l.etoile(q.x, q.y, 5.0 + 5.0 * d, 0.3, 4, voile(if i % 3 == 0 { 0xFF8FA8 } else { 0xFFF3B0 }, f));
            });
        }
    }
    lot(p, |l| {
        // Les rosiers grimpants des coins, un bout de créneau dessous.
        for (x, y, s) in [(0.0f32, 776.0f32, 1.0f32), (L, 776.0, -1.0)] {
            l.quad([(x, y), (x + 30.0 * s, y + 3.0), (x + 32.0 * s, H), (x, H)], hex(0xF7E3EA), hex(0xC3A2CC));
            l.quad([(x, y - 7.0), (x + 34.0 * s, y - 4.0), (x + 34.0 * s, y + 4.0), (x, y + 1.0)], hex(0xFFFBF6), hex(0xFBE6EA));
        }
        for (k, (v, n)) in [(&[(-8.0, 676.0), (10.0, 654.0), (2.0, 622.0), (11.0, 590.0), (4.0, 560.0)][..], 11), (&[(656.0, 700.0), (645.0, 676.0), (649.0, 650.0), (642.0, 628.0)], 8), (&[(-8.0, 40.0), (14.0, 14.0), (46.0, 9.0), (78.0, 14.0)], 10), (&[(656.0, 40.0), (634.0, 14.0), (602.0, 9.0), (566.0, 15.0)], 10)].into_iter().enumerate() {
            l.lierre(&courbe(v), n, 15.0, t + k as f32, 0x5FA97E, 0xB4E09A);
        }
        for (k, (x, y, r)) in [(7.0f32, 648.0f32, 11.0f32), (9.0, 606.0, 9.0), (5.0, 568.0, 8.0), (10.0, 790.0, 9.0), (638.0, 790.0, 9.0), (646.0, 676.0, 8.6), (643.0, 636.0, 9.6), (18.0, 14.0, 11.0), (52.0, 10.0, 8.6), (6.0, 38.0, 8.0), (630.0, 15.0, 11.0), (594.0, 10.0, 8.6), (643.0, 40.0, 8.0)].into_iter().enumerate() {
            let (c, d) = [(0xFF9DBE, 0xDE5F92), (0xFFD9E4, 0xF08FB2)][k % 2];
            l.rose(x, y + 0.8 * (t * 0.7 + k as f32).sin(), r, c, d);
        }
    });
}

// ----- Les objets -----

fn couronne(p: &Plume, vie: Option<f32>) {
    let b = onde(vie, 3.6, 0.0);
    for s in [-1.0f32, 1.0] { gland(p, 63.0 * s, -6.0, -s * (0.62 + 0.1 * onde(vie, 2.4, s)), 0.92); }
    // Le coussin, creusé par le poids de l'or.
    f(p, &lisse(&[(-66.0, -40.0), (-36.0, -43.0), (0.0, -41.0), (36.0, -43.0), (66.0, -40.0), (61.0, -22.0), (67.0, -3.0), (34.0, 0.0), (0.0, 1.4), (-34.0, 0.0), (-67.0, -3.0), (-61.0, -22.0)]), (0xC9B0FA, 0x7A5CC4));
    p.plein(&lisse(&[(-60.0, -36.0), (-30.0, -39.6), (30.0, -39.6), (60.0, -36.0), (30.0, -27.0), (-30.0, -27.0)]), voile(0xFFFFFF, 0.42), voile(0xFFFFFF, 0.0));
    lot(p, |l| {
        l.plein(&ellipse(0.0, -36.0, 46.0, 7.0, 0.0, 20), voile(0x4E3590, 0.5), voile(0x4E3590, 0.12));
        l.fil(&courbe(&[(-60.0, -21.0), (-30.0, -13.0), (0.0, -11.0), (30.0, -13.0), (60.0, -21.0)]), |_| 3.8, hex(0xE29B45));
        l.fil(&courbe(&[(-60.0, -21.6), (-30.0, -13.8), (0.0, -11.8), (30.0, -13.8), (60.0, -21.6)]), |_| 2.0, hex(0xFFF0A8));
        for s in [-1.0f32, 1.0] { for (u, v) in [((60.0, -32.0), (42.0, -28.0)), ((61.0, -8.0), (44.0, -7.0)), ((60.0, -14.0), (48.0, -14.0))] { l.fil(&[vec2(s * u.0, u.1), vec2(s * v.0, v.1)], |k| 2.8 * (1.0 - k) + 0.3, voile(0x4E3590, 0.55)); } }
    });
    // La couronne, posée un peu de travers.
    let c = p.plie(vec2(0.0, -40.0), -0.05 + 0.014 * b, 1.0, 1.0);
    c.forme(&ellipse(0.0, -62.0, 40.0, 8.0, 0.0, 26), hex(0xD98F42), hex(0x9C5B3C));
    f(&c, &sym(&[(0.0, -54.0), (30.0, -60.0), (33.0, -78.0), (24.0, -95.0), (0.0, -102.0)]), FRAMBOISE);
    lot(&c, |l| {
        for s in [-1.0f32, 1.0] { l.fil(&courbe(&[(6.0 * s, -99.0), (17.0 * s, -88.0), (19.0 * s, -70.0)]), fuseau(3.0), voile(0x8E2A62, 0.6)); }
        l.fil(&courbe(&[(-22.0, -92.0), (-12.0, -97.0), (2.0, -98.6)]), fuseau(4.0), voile(0xFFFFFF, 0.6));
    });
    let q: Vec<Vec2> = courbe(&[(-42.0, -50.0), (-22.0, -41.6), (0.0, -39.0), (22.0, -41.6), (42.0, -50.0)]).into_iter().chain(poly(&[(46.0, -68.0), (54.0, -96.0), (37.0, -80.0), (29.0, -106.0), (14.0, -80.0), (0.0, -112.0), (-14.0, -80.0), (-29.0, -106.0), (-37.0, -80.0), (-54.0, -96.0), (-46.0, -68.0)])).collect();
    creux(&c, &q, hex(0xFFF0A6), hex(0xEFA544));
    lot(&c, |l| {
        // L'or : ses pans à l'ombre, son bandeau et ses deux filets.
        for (x, y, w) in [(54.0, -91.0, 1.0), (29.0, -102.0, 13.0), (0.0, -107.0, 12.0), (-29.0, -102.0, 13.0), (-54.0, -93.0, 13.0)] { let m = x * 0.84; l.plein(&poly(&[(x, y), (m + w * 0.86, -76.0), (m + 2.0, -68.0), (m + 1.0, -74.0)]), voile(0xD9883A, 0.6), voile(0xD9883A, 0.12)); }
        for (y, c) in [(-64.0, 0xC97C36), (-65.6, 0xFFF9D4), (-49.0, 0xC97C36), (-50.6, 0xFFF9D4)] { let e = if y < -60.0 { 45.0 } else { 41.0 }; l.fil(&courbe(&[(-e, y - 1.0), (-e * 0.5, y + 7.0), (0.0, y + 9.4), (e * 0.5, y + 7.0), (e, y - 1.0)]), |_| 2.0, hex(c)); }
        l.fil(&courbe(&[(-41.0, -80.0), (-39.0, -66.0), (-38.0, -56.0)]), fuseau(4.4), voile(0xFFFFFF, 0.85));
    });
    const P: [(f32, f32, f32, f32, Duo); 7] = [(-31.0, -53.6, 5.0, 1.1, (0xA6F0CC, 0x3FAE8C)), (-16.6, -49.4, 3.2, 1.0, (0xFFFFFF, 0xE4D4F0)), (0.0, -48.6, 7.4, 0.96, (0xFF9FB6, 0xD23C6E)), (16.6, -49.4, 3.2, 1.0, (0xFFFFFF, 0xE4D4F0)), (31.0, -53.6, 5.0, 1.1, (0xA8C8FF, 0x4B66D6)), (-28.0, -84.0, 3.6, 1.3, (0xA8C8FF, 0x4B66D6)), (28.0, -84.0, 3.6, 1.3, (0xA6F0CC, 0x3FAE8C))];
    for (x, y) in [(-54.0, -99.0), (-29.0, -109.0), (0.0, -116.0), (29.0, -109.0), (54.0, -99.0)] { f(&c.trait_de(3.6), &ellipse(x, y, 5.6, 5.6, 0.0, 16), (0xFFFFFF, 0xF3CDE0)); }
    if !dedans(p) { return; }
    for (x, y, r, e, d) in P { gemme(&c, x, y, r, e, d); }
    gemme(&c, 0.0, -85.0, 5.0, 1.4, (0xFF9FB6, 0xD23C6E));
    // L'éclat passe de pierre en pierre.
    if let Some(t) = vie { let (k, u) = ((t / 0.9) as usize % 5, (t / 0.9).fract()); brille(&c, P[k].0, P[k].1 - 3.0, 15.0 * (u * PI).sin()); }
}

/// Le contour de l'écu, à l'échelle `k` autour de son milieu ; et sa demi-largeur à la hauteur `y`.
fn ecu(k: f32) -> Vec<Vec2> {
    let c = courbe(&[(0.0, -1.0), (19.0, -16.0), (38.0, -44.0), (48.0, -82.0), (49.0, -127.0)]);
    let h = courbe(&[(49.0, -127.0), (25.0, -124.0), (0.0, -134.0), (-25.0, -124.0), (-49.0, -127.0)]);
    let q: Vec<Vec2> = c.iter().copied().chain(h[1..h.len() - 1].iter().copied()).chain(c[1..].iter().rev().map(|v| vec2(-v.x, v.y))).map(|v| vec2(0.0, -76.0) + (v - vec2(0.0, -76.0)) * k).collect();
    epure(&q, 0.12).into_iter().map(|i| q[i]).collect()
}

fn bouclier(p: &Plume, vie: Option<f32>) {
    // Appuyé sur sa pointe, un peu penché.
    let q = p.plie(Vec2::ZERO, 0.05, 1.0, 1.0);
    f(&q, &ecu(1.0), OR);
    if !dedans(p) { return; }
    let champ = ecu(0.8);
    for (s, c) in [(-1.0f32, BLEU), (1.0, FRAMBOISE)] {
        let m: Vec<Vec2> = champ.iter().copied().filter(|v| v.x * s > 0.5).collect();
        let (a, b) = (vec2(0.0, -122.4), vec2(0.0, -16.0));
        let m: Vec<Vec2> = if s > 0.0 { [b].into_iter().chain(m).chain([a]).collect() } else { [a].into_iter().chain(m).chain([b]).collect() };
        q.plein(&m, hex(c.0), hex(c.1));
    }
    cercle(&q, &champ, 3.2);
    lot(&q, |l| {
        l.fil(&[vec2(0.0, -120.0), vec2(0.0, -20.0)], |_| 3.6, hex(0xFFE9A0));
        // Les rivets du bord, le jour sur l'or.
        let b = ecu(0.9);
        for i in 0..14 { let v = sur(&b, (i as f32 + 0.4) / 14.0); l.rond(v.x, v.y + 0.8, 2.6, 2.6, hex(0xB9702F)); l.rond(v.x - 0.4, v.y - 0.2, 1.9, 1.9, hex(0xFFFBE0)); }
        l.fil(&courbe(&[(-44.6, -118.0), (-43.6, -84.0), (-35.0, -50.0)]), fuseau(3.2), voile(0xFFFFFF, 0.9));
        // Un semis de petites étoiles, puis le hérisson couronné.
        for (x, y) in [(-22.0, -108.0), (22.0, -108.0), (-14.0, -42.0), (14.0, -42.0)] { l.etoile(x, y, 5.0, 0.5, 5, hex(0xFFEBA8)); }
        let (o, r) = (vec2(3.0, -66.0), 27.0);
        for (d, c, e) in [(3.0f32, 0x5A3C74u32, 0x5A3C74u32), (0.0, 0xFFF3B4, 0xF0A94A)] {
            for i in 0..11 { let a = -PI * 0.98 + 0.094 * PI * i as f32; let n = Vec2::from_angle(a + PI * 0.5) * (4.8 + d * 0.5); let u = Vec2::from_angle(a + 0.12) * (r + 7.0 + d); l.plein(&[o + Vec2::from_angle(a) * r * 0.7 - n, o + u, o + Vec2::from_angle(a) * r * 0.7 + n], hex(c), hex(e)); }
            l.plein(&(0..=16).map(|i| o + Vec2::from_angle(-PI * i as f32 / 16.0) * (r - 1.0 + d)).chain([o + vec2(-r - d, d)]).collect::<Vec<_>>(), hex(c), hex(e));
        }
        for (d, c) in [(2.6f32, 0x5A3C74u32), (0.0, 0xFFF8E8)] {
            l.plein(&lisse(&[(-13.0, -84.0 - d), (-22.0, -78.0 - d), (-33.0 - d * 1.2, -67.0), (-25.0, -62.0 + d), (-8.0, -61.0 + d), (-3.0 + d, -70.0)]), hex(c), hex(c));
            for x in [-11.0, 14.0] { l.rond(x, -63.0 + d, 5.6 + d * 0.5, 3.8, hex(c)); }
        }
        l.rond(-32.6, -67.6, 2.8, 2.6, hex(0x5A3C74));
        l.rond(-19.0, -73.6, 2.2, 2.6, hex(0x5A3C74));
        l.rond(-15.0, -67.0, 3.0, 2.0, hex(0xFFA9B8));
        for i in 0..5 { let a = -PI * (0.2 + 0.13 * i as f32); l.fil(&[o + Vec2::from_angle(a) * 12.0, o + Vec2::from_angle(a) * 19.0], |k| 3.0 * (1.0 - k) + 0.4, hex(0xC97F38)); }
    });
    // Un reflet glisse sur l'écu.
    let k = vie.map_or(0.36, |t| (t / 4.4).fract() * 1.9);
    let c = courbe(&[(0.0, -4.0), (19.0, -18.0), (38.0, -46.0), (46.6, -82.0), (47.0, -124.0)]);
    let large = |y: f32| c.windows(2).find(|w| w[1].y <= y).map_or(47.0, |w| w[0].x + (w[1].x - w[0].x) * (y - w[0].y) / (w[1].y - w[0].y).min(-0.01));
    lot(&q, |l| for (d, e, a) in [(0.0, 15.0, 0.4), (21.0, 5.0, 0.34)] {
        l.grille(12, 2, |i, j| { let y = -122.0 + 10.4 * i as f32; let w = large(y); (vec2((-106.0 + 130.0 * k - d - 0.6 * (y + 76.0) + e * j as f32).clamp(-w, w), y), voile(0xFFFFFF, a)) });
    });
}

fn epee(p: &Plume, vie: Option<f32>) {
    // La petite fleur du rocher se balance.
    let q = p.plie(vec2(-46.0, -22.0), 0.12 * onde(vie, 2.8, 0.0), 1.0, 1.0);
    q.trait_de(3.0).tige(&courbe(&[(-44.0, -26.0), (-48.0, -44.0), (-44.0, -58.0)]), 2.6, hex(0x7CC38A));
    for k in 0..5 { let a = -PI * 0.5 + k as f32 * TAU / 5.0; f(&q.trait_de(3.0), &ellipse(-44.0 + 7.0 * a.cos(), -64.0 + 7.0 * a.sin(), 5.6, 5.6, 0.0, 12), (0xFFFFFF, 0xFFD0E0)); }
    q.plein(&ellipse(-44.0, -64.0, 7.0, 7.0, 0.0, 12), WHITE, hex(0xFFE4EC));
    q.rond(-44.0, -64.0, 4.0, hex(0xFFCB5E));
    // Le rocher : ses pans clairs, ses pans à l'ombre, ses fentes.
    f(p, &lisse(&[(-56.0, 0.0), (-61.0, -16.0), (-50.0, -34.0), (-30.0, -42.0), (-14.0, -54.0), (14.0, -55.0), (32.0, -46.0), (50.0, -34.0), (60.0, -14.0), (55.0, 0.0), (0.0, 2.0)]), (0xDCD6F2, 0x8E80B8));
    lot(p, |l| {
        l.plein(&poly(&[(-54.0, -26.0), (-46.0, -34.0), (-28.0, -40.0), (-18.0, -24.0), (-36.0, -12.0), (-55.0, -12.0)]), voile(0xFFFFFF, 0.5), voile(0xFFFFFF, 0.12));
        l.plein(&poly(&[(16.0, -30.0), (34.0, -42.0), (49.0, -31.0), (57.0, -14.0), (52.0, -2.0), (22.0, -1.0)]), voile(0x5B4790, 0.16), voile(0x5B4790, 0.36));
        for v in [&[(-18.0, -24.0), (-8.0, -12.0), (-12.0, -1.0)][..], &[(16.0, -30.0), (24.0, -16.0), (20.0, -4.0)], &[(24.0, -16.0), (38.0, -12.0)]] { l.fil(&poly(v), |k| 2.8 - 1.8 * k, voile(0x54417E, 0.75)); }
        l.plein(&ellipse(0.0, -50.0, 15.0, 5.0, 0.0, 16), hex(0x5A4884), hex(0x6E5B9A));
    });
    // La lame, un pan au jour, l'autre à l'ombre, et la lueur qui y monte.
    p.trait_de(4.0).forme(&poly(&[(-8.6, -48.0), (-8.6, -112.0), (8.6, -112.0), (8.6, -48.0)]), hex(0xF6FAFF), hex(0xD5DEF8));
    p.plein(&poly(&[(0.4, -48.0), (0.4, -111.0), (6.8, -111.0), (6.8, -48.0)]), hex(0xB4C2EC), hex(0x98A8DE));
    p.ligne(&poly(&[(-4.4, -106.0), (-4.4, -58.0)]), 1.8, WHITE);
    if let Some(t) = vie {
        let u = (t / 3.2).fract();
        let (y, a) = (-50.0 - 62.0 * u, (u * PI).sin());
        lueur(p, 0.0, y, 34.0, 30.0, voile(0xBFE6FF, 0.85 * a));
        lot(p, |l| {
            l.grille(5, 2, |i, j| (vec2(6.8 * (2.0 * j as f32 - 1.0), (y - 13.0 + 6.5 * i as f32).clamp(-111.0, -48.0)), voile(0xFFFFFF, a * [0.0, 0.7, 1.0, 0.7, 0.0][i])));
            for k in 0..5u32 { let v = (u + 0.2 * k as f32).fract(); l.etoile(26.0 * (des(k, 41) - 0.5) + 6.0 * (v * 7.0 + k as f32).sin(), -54.0 - 74.0 * v, 5.4 * (v * PI).sin(), 0.28, 4, WHITE); }
        });
    }
    // La mousse du rocher, qui passe devant la lame.
    lot(p, |l| {
        for (k, (x, y, w, h)) in [(-34.0f32, -41.0f32, 17.0f32, 12.0f32), (4.0, -50.0, 25.0, 13.0), (41.0, -36.0, 14.0, 13.0), (-54.0, -18.0, 7.0, 12.0)].into_iter().enumerate() {
            l.grille(13, 3, |i, j| { let u = i as f32 / 6.0 - 1.0; let g = (1.0 - u * u).max(0.0).powf(0.4); (vec2(x + w * u, y + [-4.6 * g, 1.0, h * g * [0.4, 0.95, 0.62][(i + k) % 3]][j] + [0.24, 0.0, 0.46, 0.0][k] * w * u), hex([0xD9F2A8, 0xA4D98C, 0x6CB878][j])) });
        }
        for (x, a) in [(-58.0f32, -2.0f32), (-54.0, -1.5), (-49.0, -1.2), (47.0, -1.9), (52.0, -1.5), (57.0, -1.1)] { l.feuille(vec2(x, 1.0), a + 0.06 * onde(vie, 2.6, x), 15.0, 2.6, hex(0x5FAE7C), hex(0xBCE69A)); }
    });
    // La garde, la fusée tressée, le pommeau et son rubis.
    f(&p.trait_de(4.0), &arrondi(-6.6, -146.0, 13.2, 34.0, 4.0), BLEU);
    lot(p, |l| for k in 0..4 { let y = -122.0 - 6.4 * k as f32; l.fil(&[vec2(-5.4, y), vec2(5.4, y - 4.0)], |_| 2.4, hex(0xFFE08E)); });
    membre(&p.trait_de(4.0), &courbe(&[(-33.0, -101.0), (-22.0, -111.0), (0.0, -115.0), (22.0, -111.0), (33.0, -101.0)]), |k| 13.0 - 5.0 * (2.0 * k - 1.0).abs(), hex(0xFFE793), hex(0xF3B354));
    p.ligne(&courbe(&[(-26.0, -110.0), (-12.0, -116.0), (0.0, -117.4)]), 2.2, voile(0xFFFFFF, 0.85));
    for s in [-1.0f32, 1.0] { f(&p.trait_de(3.6), &ellipse(34.0 * s, -98.0, 6.0, 6.0, 0.0, 16), OR); }
    f(&p.trait_de(4.0), &ellipse(0.0, -155.0, 11.4, 11.0, 0.0, 20), OR);
    if dedans(p) { gemme(p, 0.0, -155.0, 5.6, 1.0, (0xFF9FB6, 0xD23C6E)); gemme(p, 0.0, -114.0, 4.6, 1.0, (0xA8C8FF, 0x4B66D6)); }
}

fn etendard(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    // Un point de l'étoffe : `u` d'un bord à l'autre (-1 à 1), `v` de haut en bas ; elle ondule de plus en plus bas.
    let v2 = |u: f32, v: f32| vec2(40.0 * u + 4.6 * v * (v * 4.2 - t * 1.5).sin() + 1.4 * v, -204.0 + 128.0 * v + 3.0 * (u * 2.6 + 0.6 + t * 1.1).sin() * v);
    // Le pied, la hampe à ruban.
    f(p, &lisse(&[(-27.0, 0.0), (-25.0, -9.0), (-12.0, -13.0), (-8.0, -22.0), (8.0, -22.0), (12.0, -13.0), (25.0, -9.0), (27.0, 0.0), (0.0, 1.4)]), PIERRE);
    p.ligne(&courbe(&[(-20.0, -6.4), (0.0, -4.4), (20.0, -6.4)]), 2.4, voile(0x9C78A8, 0.6));
    p.tige(&poly(&[(0.0, -20.0), (0.0, -222.0)]), 5.6, hex(0xF6DCC0));
    lot(p, |l| for k in 0..7 { let y = -26.0 - 9.0 * k as f32; l.fil(&[vec2(-2.8, y), vec2(2.8, y - 5.0)], |_| 3.6, hex(0xE88FB0)); });
    f(&p.trait_de(3.8), &sym(&[(0.0, -218.0), (6.4, -221.0), (8.6, -227.0), (4.0, -232.0), (0.0, -241.0)]), OR);
    p.crayon(&poly(&[(-42.0, -210.0), (0.0, -222.0), (42.0, -210.0)]), 2.2);
    membre(p, &poly(&[(-45.0, -208.0), (45.0, -208.0)]), |_| 9.6, hex(0xF0C79C), hex(0xD79F78));
    for s in [-1.0f32, 1.0] { f(&p.trait_de(3.8), &ellipse(45.0 * s, -208.0, 6.4, 6.4, 0.0, 16), OR); gland(p, 45.0 * s, -199.0, 0.1 * onde(vie, 2.1, s), 0.8); }
    // La frange d'or, puis l'étoffe et ses deux pointes.
    let bord = |d: f32, e: f32| -> Vec<Vec2> {
        let bas = [(1.0, 0.84), (0.5, 1.0), (0.0, 0.86), (-0.5, 1.0), (-1.0, 0.84)].map(|(u, v): (f32, f32)| v2(u * e, v) + vec2(0.0, d));
        (0..=6).map(|i| v2(-e + e * i as f32 / 3.0, if d == 0.0 && e < 1.0 { 0.05 } else { 0.0 })).chain((1..9).map(|i| v2(e, 0.84 * i as f32 / 9.0))).chain(bas).chain((1..9).rev().map(|i| v2(-e, 0.84 * i as f32 / 9.0))).collect()
    };
    f(p, &bord(11.0, 1.0), OR);
    lot(p, |l| for i in 0..20 { let u = -0.95 + 0.1 * i as f32; let w = 0.84 + 0.16 * (1.0 - (u.abs() - 0.5).abs() * 2.0); l.fil(&[v2(u, w), v2(u, w) + vec2(0.0, 8.4)], |_| 1.6, hex(0xC67F38)); });
    f(&p.trait_de(3.6), &bord(0.0, 1.0), BLEU);
    lot(p, |l| {
        // Les plis : le jour et l'ombre suivent l'onde.
        l.grille(9, 9, |i, j| { let (u, v) = (-0.95 + 0.2375 * j as f32, 0.02 + 0.1 * i as f32); let k = (u * 4.4 + v * 2.2 - t * 1.5 + 0.8).sin() * (0.4 + 0.6 * v) * ((0.82 - v) * 5.0).min(1.0); (v2(u, v), if k > 0.0 { voile(0xFFFFFF, 0.3 * k) } else { voile(0x26307E, -0.34 * k) }) });
        let b: Vec<Vec2> = bord(0.0, 0.86).into_iter().map(|v| v + vec2(0.0, -5.0)).collect();
        l.fil(&b[7..].iter().copied().collect::<Vec<_>>(), |_| 2.4, hex(0xFFE08E));
        // Le soleil d'or du royaume, une petite couronne au-dessus.
        let c = |x: f32, y: f32| v2(x / 40.0, 0.5 + y / 128.0);
        for (n, r, e, a, b) in [(8, 27.0, 0.62, 0xFFD877u32, 0xF0A548u32), (8, 19.0, 0.7, 0xFFF6CC, 0xFFE28E)] { let q: Vec<Vec2> = etoile(0.0, 0.0, r, e, n, 0.0).into_iter().map(|v| c(v.x, v.y)).collect(); let o = c(0.0, 0.0); for i in 0..q.len() { l.plein(&[o, q[i], q[(i + 1) % q.len()]], hex(a), hex(b)); } }
        l.plein(&ellipse(0.0, 0.0, 9.0, 9.0, 0.0, 16).into_iter().map(|v| c(v.x, v.y)).collect::<Vec<_>>(), hex(0xFFB9CE), hex(0xE0608E));
        for (x, y) in [(-26.0, -46.0), (0.0, -48.0), (26.0, -46.0), (-24.0, 38.0), (24.0, 38.0)] { let o = c(x, y); l.etoile(o.x, o.y, 5.6, 0.46, 5, hex(0xFFEBA8)); }
    });
}

/// Un chaton de cour, sa petite couronne de travers : il dort en rond, puis s'étire et bâille.
fn chaton(p: &Plume, vie: Option<f32>) {
    let k = geste(vie, 6.0, 3.0, 0.0);
    let (haut, bas) = (hex(0xFFF8EC), hex(0xF6CFB4));
    let q = p.trait_de(3.4);
    membre(&q, &courbe(&[(24.0, -82.0), (37.0, -76.0), (35.0 + 2.0 * onde(vie, 2.2, 0.0), -58.0), (28.0 + 5.0 * onde(vie, 2.2, 0.6), -46.0)]), |k| 10.0 - 2.0 * k, haut, bas);
    q.plie(vec2(0.0, -76.0), 0.0, 1.0, 1.0 + 0.03 * onde(vie, 2.6, 0.0) + 0.12 * k).forme(&lisse(&[(-26.0, -78.0), (-20.0, -92.0), (2.0, -99.0), (24.0, -95.0), (32.0, -82.0), (24.0, -75.0), (-16.0, -74.0)]), haut, bas);
    for x in [-22.0, -9.0] { membre(&q, &poly(&[(x + 5.0, -82.0), (x - 8.0 * k, -77.0 + 2.0 * k)]), |_| 11.0, haut, haut); }
    let h = q.plie(vec2(-14.0, -88.0), -0.16 * k, 1.0, 1.0).va(-2.0 * k, -7.0 * k);
    for s in [-1.0f32, 1.0] {
        f(&h, &poly(&[(-16.0 + 18.0 * s, -100.0), (-16.0 + 17.0 * s, -119.0), (-16.0 + 5.0 * s, -110.0)]), (0xFFF3E2, 0xF6CFB4));
        h.plein(&poly(&[(-16.0 + 15.0 * s, -104.0), (-16.0 + 15.0 * s, -113.0), (-16.0 + 8.0 * s, -108.0)]), hex(0xFFB4C4), hex(0xFF9DB4));
    }
    h.forme(&ellipse(-16.0, -97.0, 19.0, 15.4, 0.0, 24), haut, hex(0xFBE0C8));
    for s in [-1.0f32, 1.0] {
        h.crayon(&courbe(&[(-16.0 + s * 12.0, -98.0), (-16.0 + s * 8.5, -95.6), (-16.0 + s * 5.0, -98.0)]), 2.4);
        h.plein(&ellipse(-16.0 + s * 12.0, -92.0, 3.4, 2.2, 0.0, 10), voile(0xFF9DB4, 0.8), voile(0xFF9DB4, 0.8));
    }
    h.plein(&ellipse(-16.0, -90.0 + k, 2.2 + 1.6 * k, 0.6 + 5.0 * k, 0.0, 12), hex(0xD8567E), hex(0xF58CA6));
    h.plein(&ellipse(-16.0, -94.0, 2.4, 1.8, 0.0, 10), hex(0xF57F98), hex(0xF57F98));
    f(&h.plie(vec2(-14.0, -111.0), 0.12, 1.0, 1.0).trait_de(2.8), &poly(&[(-22.0, -110.0), (-24.0, -121.0), (-18.4, -116.6), (-14.0, -124.0), (-9.6, -116.6), (-4.0, -121.0), (-6.0, -110.0)]), OR);
}

fn trone(p: &Plume, vie: Option<f32>) {
    let fonce = (0xE0A052, 0xA8663C);
    // Les pieds du fond, puis le haut dossier et sa couronne de bois doré.
    for s in [-1.0f32, 1.0] { f(p, &poly(&[(26.0 * s, -44.0), (38.0 * s, -44.0), (36.0 * s, -12.0), (29.0 * s, -12.0)]), fonce); }
    for s in [-1.0f32, 1.0] { f(p, &ellipse(45.0 * s, -169.0, 7.6, 7.6, 0.0, 18), OR); }
    f(p, &sym(&[(0.0, -182.0), (15.0, -181.0), (20.0, -189.0), (11.0, -192.0), (8.0, -199.0), (0.0, -204.0)]), OR);
    f(p, &sym(&[(0.0, -56.0), (43.0, -56.0), (43.0, -110.0), (47.0, -156.0), (38.0, -168.0), (22.0, -176.0), (0.0, -186.0)]), OR);
    if dedans(p) {
        f(&p.trait_de(3.4), &sym(&[(0.0, -62.0), (33.0, -62.0), (33.0, -110.0), (36.0, -150.0), (24.0, -164.0), (0.0, -173.0)]), FRAMBOISE);
        lot(p, |l| {
            // Le capiton : ses losanges creusés, ses boutons d'or.
            for r in 0..5 { for c in 0..3 - r % 2 {
                let (x, y) = (-20.0 + 20.0 * c as f32 + 10.0 * (r % 2) as f32, -152.0 + 13.0 * r as f32);
                for (u, v) in [(-10.0, 13.0), (10.0, 13.0), (10.0, -13.0), (-10.0, -13.0)] { if (x + u).abs() < 29.0 && y + v > -164.0 { l.fil(&[vec2(x, y), vec2(x + u, y + v)], |_| 2.0, voile(0x8E2A62, 0.42)); } }
                l.plein(&ellipse(x + 1.0, y - 5.0, 6.0, 3.4, 0.0, 10), voile(0xFFFFFF, 0.3), voile(0xFFFFFF, 0.05));
            } }
            for r in 0..5 { for c in 0..3 - r % 2 { let (x, y) = (-20.0 + 20.0 * c as f32 + 10.0 * (r % 2) as f32, -152.0 + 13.0 * r as f32); l.rond(x, y + 0.8, 2.9, 2.9, hex(0x8E2A62)); l.rond(x, y, 2.3, 2.3, hex(0xFFE9A0)); } }
            l.fil(&courbe(&[(-38.0, -74.0), (-39.0, -110.0), (-41.6, -152.0), (-30.0, -165.0), (-14.0, -173.0)]), fuseau(3.4), voile(0xFFFFFF, 0.85));
            l.fil(&courbe(&[(38.6, -74.0), (38.6, -110.0), (41.8, -150.0)]), fuseau(3.4), voile(0xB5652F, 0.6));
        });
        gemme(p, 0.0, -190.0, 5.0, 1.1, (0xA8C8FF, 0x4B66D6));
    }
    // Le coussin bleu, debout contre le dossier.
    let c = p.plie(vec2(8.0, -80.0), 0.1, 1.0, 1.0).trait_de(3.8);
    if dedans(p) {
        f(&c, &lisse(&[(-20.0, -116.0), (8.0, -113.0), (36.0, -116.0), (33.0, -96.0), (36.0, -74.0), (8.0, -72.0), (-20.0, -74.0), (-17.0, -96.0)]), BLEU);
        c.ligne(&courbe(&[(-14.0, -111.0), (6.0, -109.0), (22.0, -111.0)]), 2.6, voile(0xFFFFFF, 0.6));
        lot(&c, |l| { let (x, r) = if vie.is_some() { (24.0, 7.6) } else { (8.0, 11.0) }; l.etoile(x, -98.0, r, 0.48, 5, hex(0xFFE08E)); l.etoile(x - 0.6, -98.8, r * 0.62, 0.48, 5, hex(0xFFF6CC)); });
    }
    // L'assise, sa ceinture sculptée et ses pierres.
    f(p, &lisse(&[(-46.0, -56.0), (-49.0, -70.0), (-38.0, -80.0), (0.0, -83.0), (38.0, -80.0), (49.0, -70.0), (46.0, -56.0), (0.0, -52.0)]), FRAMBOISE);
    p.ligne(&courbe(&[(-37.0, -74.0), (-10.0, -78.0), (18.0, -77.6)]), 3.4, voile(0xFFFFFF, 0.5));
    if vie.is_some() { chaton(p, vie); }
    f(p, &lisse(&[(-52.0, -60.0), (0.0, -58.0), (52.0, -60.0), (52.0, -44.0), (30.0, -38.0), (16.0, -40.0), (0.0, -31.0), (-16.0, -40.0), (-30.0, -38.0), (-52.0, -44.0)]), OR);
    if dedans(p) { for (x, y, r, d) in [(0.0, -46.0, 5.4, (0xFF9FB6, 0xD23C6E)), (-23.0, -49.0, 3.8, (0xA6F0CC, 0x3FAE8C)), (23.0, -49.0, 3.8, (0xA6F0CC, 0x3FAE8C))] { gemme(p, x, y, r, 1.0, d); } }
    // Les accotoirs, leur volute, et les pattes de lion.
    for s in [-1.0f32, 1.0] {
        let x = |v: f32| s * v;
        f(p, &lisse(&[(x(48.0), -44.0), (x(47.0), -92.0), (x(62.0), -92.0), (x(63.0), -44.0), (x(59.0), -26.0), (x(61.0), -11.0), (x(47.0), -11.0), (x(50.0), -26.0)]), OR);
        f(p, &lisse(&[(x(42.0), 0.0), (x(41.0), -9.0), (x(48.0), -16.0), (x(60.0), -16.0), (x(67.0), -9.0), (x(66.0), 0.0), (x(54.0), 1.4)]), OR);
        for d in [50.0, 58.0] { p.crayon(&courbe(&[(x(d), -8.0), (x(d), -3.0), (x(d), 0.0)]), 2.4); }
        f(p, &ellipse(x(54.0), -98.0, 13.6, 13.0, 0.0, 24), OR);
        lot(p, |l| {
            l.fil(&spirale(x(54.0), -98.0, 8.8, 1.0, if s > 0.0 { 0.5 } else { 2.6 }, 1.4 * s, 18), |_| 2.6, hex(0xB5652F));
            l.fil(&courbe(&[(x(52.4), -82.0), (x(52.0), -62.0), (x(53.0), -42.0)]), fuseau(3.0), voile(0xFFFFFF, 0.75));
            for y in [-76.0, -50.0] { l.fil(&[vec2(x(49.0), y), vec2(x(60.4), y)], |_| 2.0, voile(0xB5652F, 0.7)); }
        });
    }
}

fn armure(p: &Plume, vie: Option<f32>) {
    const ACIER: Duo = (0xF7F9FF, 0x98A6D8);
    let p = &p.va(8.0, 0.0);
    let trois = p.trait_de(3.8);
    // La hallebarde de parade : fer rond, ruban, bout doré ; le gantelet la tient bien droite.
    let h = p.plie(vec2(-48.0, 0.0), 0.012 * onde(vie, 3.0, 0.0), 1.0, 1.0);
    h.tige(&poly(&[(-48.0, -2.0), (-48.0, -186.0)]), 5.0, hex(0xE9B98C));
    f(&h.trait_de(3.8), &lisse(&[(-46.0, -186.0), (-34.0, -184.0), (-32.0, -174.0), (-46.0, -170.0), (-52.0, -168.0), (-62.0, -160.0), (-65.0, -176.0), (-62.0, -192.0), (-52.0, -184.0)]), ACIER);
    f(&h.trait_de(3.8), &lisse(&[(-52.0, -188.0), (-55.0, -198.0), (-48.0, -211.0), (-41.0, -198.0), (-44.0, -188.0)]), OR);
    let r = 3.0 * onde(vie, 2.0, 0.0);
    f(&h.trait_de(3.2), &lisse(&[(-48.0, -164.0), (-55.0, -150.0), (-60.0 + r, -140.0), (-54.0 + r, -138.0), (-47.0, -152.0), (-40.0 + r, -136.0), (-35.0 + r, -140.0), (-42.0, -152.0)]), FRAMBOISE);
    f(&h.trait_de(3.2), &ellipse(-48.0, -163.0, 5.0, 4.4, 0.0, 12), OR);
    // Les jambes : cuissots, genouillères d'or, solerets.
    for s in [-1.0f32, 1.0] {
        membre(p, &poly(&[(15.0 * s, -66.0), (17.0 * s, -10.0)]), |k| 24.0 - 3.0 * k, hex(0xDDE4FA), hex(0x98A6D8));
        f(p, &lisse(&[(7.0 * s, 0.0), (7.0 * s, -11.0), (18.0 * s, -17.0), (30.0 * s, -12.0), (38.0 * s, -3.0), (34.0 * s, 0.0), (20.0 * s, 1.4)]), ACIER);
        lot(p, |l| for x in [18.0, 26.0] { l.fil(&courbe(&[(s * (x - 1.0), -14.0), (s * (x + 2.0), -7.0), (s * x, -0.6)]), |_| 2.0, voile(0x46375A, 0.7)); });
        f(&trois, &lisse(&[(5.0 * s, -40.0), (16.0 * s, -48.0), (28.0 * s, -40.0), (24.0 * s, -30.0), (16.0 * s, -28.0), (8.0 * s, -30.0)]), OR);
    }
    // La jupe de lames, la cuirasse.
    f(p, &sym(&[(0.0, -54.0), (20.0, -52.0), (33.0, -57.0), (30.0, -74.0), (24.0, -88.0)]), ACIER);
    lot(p, |l| for (y, e) in [(-64.0, 31.0), (-73.0, 28.0)] { l.fil(&courbe(&[(-e, y - 3.0), (0.0, y + 3.0), (e, y - 3.0)]), |_| 2.2, voile(0x46375A, 0.75)); });
    f(p, &sym(&[(0.0, -80.0), (22.0, -84.0), (31.0, -102.0), (34.0, -126.0), (22.0, -139.0), (0.0, -141.0)]), ACIER);
    lot(p, |l| {
        l.plein(&lisse(&[(2.0, -84.0), (20.0, -87.0), (28.4, -103.0), (31.0, -125.0), (20.0, -136.0), (12.0, -118.0), (3.0, -104.0)]), voile(0x6F7EC0, 0.36), voile(0x6F7EC0, 0.5));
        l.fil(&courbe(&[(-26.0, -124.0), (-25.0, -108.0), (-18.0, -92.0)]), fuseau(4.6), voile(0xFFFFFF, 0.95));
        l.fil(&poly(&[(0.0, -136.0), (0.0, -86.0)]), |_| 2.0, voile(0x46375A, 0.6));
        l.fil(&courbe(&[(-22.0, -87.0), (0.0, -82.4), (22.0, -87.0)]), |_| 5.0, hex(0xFFD680));
        l.etoile(0.0, -112.0, 10.6, 0.5, 5, hex(0xC67F38));
        l.etoile(0.0, -113.0, 8.8, 0.5, 5, hex(0xFFE796));
    });
    // Les bras : l'un tient la hampe, l'autre se pose sur la hanche.
    let acier = [hex(0xE6EBFC), hex(0x98A6D8)];
    membre(p, &courbe(&[(-36.0, -124.0), (-50.0, -112.0), (-47.0, -98.0)]), |_| 19.0, acier[0], acier[1]);
    membre(p, &courbe(&[(36.0, -124.0), (49.0, -106.0), (32.0, -86.0)]), |_| 19.0, acier[0], acier[1]);
    f(&trois, &ellipse(49.0, -105.0, 7.4, 7.0, 0.0, 16), OR);
    for (x, y) in [(-48.0, -95.0), (28.0, -84.0)] {
        f(&trois, &ellipse(x, y, 11.6, 9.6, 0.0, 20), (0xFFFFFF, 0xAAB6E0));
        for d in [-4.0, 0.6, 5.2] { p.crayon(&poly(&[(x + d, y + 1.0), (x + d, y + 7.6)]), 1.8); }
    }
    for s in [-1.0f32, 1.0] {
        f(p, &lisse(&[(20.0 * s, -132.0), (30.0 * s, -146.0), (45.0 * s, -141.0), (52.0 * s, -126.0), (48.0 * s, -114.0), (32.0 * s, -116.0)]), ACIER);
        lot(p, |l| { l.fil(&courbe(&[(29.0 * s, -124.0), (40.0 * s, -130.0), (49.0 * s, -122.0)]), |_| 2.0, voile(0x46375A, 0.7)); l.fil(&courbe(&[(28.0 * s, -138.0), (36.0 * s, -141.0), (43.0 * s, -136.0)]), fuseau(3.0), WHITE); });
    }
    // Le heaume : quand la visière se lève, deux yeux timides regardent.
    let k = vie.map_or(0.0, |t| { let u = (t / 6.5).fract() * 6.5; (u.min(3.6 - u) * 2.4).clamp(0.0, 1.0) });
    let q = p.plie(vec2(0.0, -140.0), 0.03 * onde(vie, 3.4, 1.0), 1.0, 1.0);
    let v = onde(vie, 2.3, 0.0);
    f(&q, &lisse(&[(-2.0, -190.0), (-10.0, -202.0), (0.0, -212.0), (18.0, -212.0), (36.0, -202.0), (46.0 + v, -184.0 + v), (47.0 + 2.0 * v, -162.0 + v), (39.0 + v, -170.0), (31.0, -184.0), (18.0, -193.0)]), FRAMBOISE);
    lot(&q, |l| for (a, b, c) in [((4.0, -204.0), (26.0, -200.0), (39.0, -180.0)), ((0.0, -198.0), (20.0, -198.0), (32.0, -186.0))] { l.fil(&courbe(&[a, b, c]), fuseau(2.6), voile(0xFFFFFF, 0.6)); });
    f(&q, &sym(&[(0.0, -134.0), (17.0, -136.0), (27.0, -146.0), (29.0, -166.0), (22.0, -184.0), (0.0, -193.0)]), ACIER);
    lot(&q, |l| { l.plein(&lisse(&[(12.0, -138.0), (24.0, -147.0), (26.4, -166.0), (20.0, -181.0), (10.0, -187.0), (16.0, -168.0)]), voile(0x6F7EC0, 0.34), voile(0x6F7EC0, 0.5)); l.fil(&courbe(&[(-20.0, -174.0), (-14.0, -183.0), (-5.0, -188.0)]), fuseau(4.6), WHITE); });
    f(&trois, &sym(&[(0.0, -146.0), (16.0, -148.0), (22.0, -156.0), (20.0, -170.0), (0.0, -173.0)]), (0x4C3F78, 0x6B5C9E));
    if k > 0.02 {
        let g = 2.2 * onde(vie, 2.9, 0.0);
        for s in [-1.0f32, 1.0] { q.plein(&ellipse(9.0 * s, -157.0, 5.4, 6.2, 0.0, 14), WHITE, hex(0xE6EEFF)); q.plein(&ellipse(9.0 * s + g, -156.6, 3.2, 3.9, 0.0, 12), hex(0x46375A), hex(0x46375A)); q.rond(9.0 * s + g - 1.2, -158.4, 1.2, WHITE); }
        for s in [-1.0f32, 1.0] { q.plein(&ellipse(13.0 * s, -149.6, 3.4, 1.9, 0.0, 10), hex(0xFF9DB4), hex(0xFF9DB4)); }
    }
    // La visière et ses fentes ; elle pivote sur ses deux boutons d'or.
    let (y, e) = (-20.0 * k, 1.0 - 0.42 * k);
    let w = |x: f32, u: f32| (x, -160.0 + y + (u + 160.0) * e);
    f(&trois, &sym(&[w(0.0, -141.0), w(17.0, -146.0), w(30.0, -158.0), w(29.0, -170.0), w(16.0, -175.0), w(0.0, -177.0)]), (0xFFFFFF, 0xB4C0E8));
    lot(&q, |l| {
        for x in [-19.0f32, -11.5, 4.0, 11.5] { for u in [-164.0f32, -156.0] { let (a, b) = (w(x, u), w(x + 7.5, u + 0.3 * (x + 3.7).abs() * 0.1)); l.fil(&[a.into(), b.into()], |_| 3.4 * e, hex(0x4C3F78)); } }
        l.fil(&[w(0.0, -175.0).into(), w(0.0, -143.0).into()], |_| 2.4, voile(0x46375A, 0.6));
    });
    if dedans(p) { for s in [-1.0f32, 1.0] { f(&q.trait_de(3.0), &ellipse(28.0 * s, -164.0, 4.6, 4.6, 0.0, 12), OR); } }
}

/// Une roue de bois cerclée, à huit rayons.
fn roue(p: &Plume, x: f32, y: f32, r: f32, a: f32) {
    f(p, &ellipse(x, y, r, r, 0.0, 30), (0xF2C594, 0xB47A56));
    p.trait_de(3.0).forme(&ellipse(x, y, r * 0.7, r * 0.7, 0.0, 26), hex(0x8E5F58), hex(0x6E4852));
    lot(p, |l| {
        for k in 0..4 { let d = Vec2::from_angle(a + k as f32 * PI / 4.0) * r * 0.72; for (e, c) in [(7.6, p.encre), (4.0, hex(0xF6CFA0))] { l.fil(&[vec2(x, y) - d, vec2(x, y) + d], |_| e, c); } }
        for k in 0..8 { let d = vec2(x, y) + Vec2::from_angle(a + (k as f32 + 0.5) * PI / 4.0) * r * 0.85; l.rond(d.x, d.y, 1.9, 1.9, hex(0x7E5148)); }
        l.fil(&(0..9).map(|i| vec2(x, y) + Vec2::from_angle(-PI * (0.5 + 0.055 * i as f32)) * r * 0.86).collect::<Vec<_>>(), fuseau(3.0), voile(0xFFFFFF, 0.7));
    });
    f(&p.trait_de(3.4), &ellipse(x, y, r * 0.27, r * 0.27, 0.0, 16), OR);
}

fn catapulte(p: &Plume, vie: Option<f32>) {
    let p = &p.va(4.0, 0.0);
    let (clair, bois) = (hex(0xF7CD9A), hex(0xC58A5E));
    let poutre = |p: &Plume, a: (f32, f32), b: (f32, f32), e: f32| {
        membre(p, &poly(&[a, b]), |_| e, clair, bois);
        lot(p, |l| { let (a, b) = (Vec2::from(a), Vec2::from(b)); let n = (b - a).normalize().perp() * e * 0.16; for (u, v, s) in [(0.08, 0.5, 1.0), (0.44, 0.92, -1.0)] { l.fil(&[a.lerp(b, u) + n * s, a.lerp(b, (u + v) * 0.5) + n * s * 0.6, a.lerp(b, v) + n * s], |_| 1.7, voile(0x9A5F48, 0.6)); } });
    };
    // Le bras se tend, tremble, puis se relâche : la citrouille retient son souffle.
    let u = vie.map_or(0.0, |t| (t / 5.2).fract() * 5.2);
    let tend = if u < 2.6 { sort(u / 2.6) } else { (-(u - 2.6) * 2.2).exp() * ((u - 2.6) * 15.0).cos() * if u > 5.0 { (5.2 - u) * 5.0 } else { 1.0 } };
    let a = -0.12 * tend + if u > 1.6 && u < 2.6 { 0.012 * (u * 46.0).sin() } else { 0.0 };
    // Les montants du fond, la traverse capitonnée.
    poutre(p, (72.0, -34.0), (44.0, -112.0), 14.0);
    let q = p.plie(vec2(20.0, -40.0), a, 1.0, 1.0);
    // La cuillère et sa citrouille enrubannée.
    f(&q, &lisse(&[(-100.0, -96.0), (-96.0, -80.0), (-78.0, -72.0), (-58.0, -78.0), (-50.0, -92.0), (-76.0, -88.0)]), (0xE2AC7C, 0xA86C50));
    let c = q.plie(vec2(-76.0, -92.0), -0.06 + 0.4 * a, 1.0, 1.0);
    f(&c.trait_de(3.6), &lisse(&[(-80.0, -134.0), (-83.0, -146.0), (-74.0, -152.0), (-70.0, -147.0), (-73.0, -134.0)]), (0xA6D98E, 0x5E9E6C));
    let o = |x: f32, rx: f32, c1: u32, c2: u32, p: &Plume| p.forme(&ellipse(-76.0 + x, -112.0, rx, 24.0, 0.0, 26), hex(c1), hex(c2));
    soude(&c, |z| for (x, rx) in [(-15.0, 15.0), (15.0, 15.0), (0.0, 17.0)] { o(x, rx, 0xFFC46C, 0xF08A48, z); });
    lot(&c, |l| {
        for (x, b) in [(-9.0, -7.0), (9.0, 7.0), (-21.0, -10.0), (21.0, 10.0)] { l.fil(&courbe(&[(-76.0 + x * 0.6, -133.0), (-76.0 + x + b * 0.4, -112.0), (-76.0 + x * 0.6, -91.0)]), fuseau(2.6), voile(0xB9572E, 0.7)); }
        l.fil(&courbe(&[(-97.0, -122.0), (-101.0, -112.0), (-98.0, -103.0)]), fuseau(4.4), voile(0xFFFFFF, 0.8));
    });
    if dedans(p) {
        // Elle sourit, les yeux fermés ; tendue à fond, elle les ouvre tout ronds.
        for s in [-1.0f32, 1.0] {
            if tend > 0.82 { c.plein(&ellipse(-76.0 + 9.0 * s, -114.0, 3.6, 4.4, 0.0, 12), p.encre, p.encre); c.rond(-77.0 + 9.0 * s, -116.0, 1.4, WHITE); } else { c.crayon(&courbe(&[(-76.0 + 9.0 * s - 4.4, -113.0), (-76.0 + 9.0 * s, -110.0), (-76.0 + 9.0 * s + 4.4, -113.0)]), 2.6); }
            c.plein(&ellipse(-76.0 + 16.0 * s, -106.0, 3.8, 2.6, 0.0, 10), voile(0xFF7E7E, 0.7), voile(0xFF7E7E, 0.7));
        }
        sourire(&c, -76.0, -106.0, 3.6, 2.4);
    }
    // Le bras et ses liens de corde.
    poutre(&q, (-62.0, -80.0), (22.0, -40.0), 14.0);
    lot(&q, |l| for x in [-37.0f32, -33.0, -29.0] { l.fil(&[vec2(x - 3.6, -58.0 + 0.47 * (x + 33.0)), vec2(x + 3.6, -73.0 + 0.47 * (x + 33.0))], |_| 3.0, hex(0xFFF0CE)); });
    // Le châssis, les montants de devant, l'écheveau de cordes.
    f(p, &arrondi(-96.0, -48.0, 190.0, 20.0, 6.0), (0xF7CD9A, 0xBE835A));
    lot(p, |l| {
        l.fil(&poly(&[(-88.0, -43.0), (84.0, -43.0)]), |_| 2.4, voile(0xFFFFFF, 0.55));
        for (a, b, y) in [(-86.0, -52.0, -36.0), (-30.0, 6.0, -34.0), (28.0, 78.0, -36.0)] { l.fil(&poly(&[(a, y), ((a + b) * 0.5, y + 1.6), (b, y)]), |_| 1.7, voile(0x9A5F48, 0.6)); }
        for x in [-90.0, 88.0] { l.rond(x, -38.0, 2.4, 2.4, hex(0x7E5148)); }
    });
    f(&p.trait_de(3.8), &ellipse(20.0, -42.0, 13.0, 15.0, 0.0, 22), (0xFFF4D8, 0xDDB288));
    lot(p, |l| for k in 0..5 { let x = 11.0 + 4.5 * k as f32; l.fil(&courbe(&[(x + 1.0, -54.0 + 1.4 * (k as f32 - 2.0).abs()), (x - 1.6, -42.0), (x + 1.0, -30.0 - 1.4 * (k as f32 - 2.0).abs())]), |_| 1.8, voile(0xA6704E, 0.8)); });
    poutre(p, (50.0, -38.0), (44.0, -110.0), 15.0);
    f(p, &arrondi(23.0, -128.0, 44.0, 24.0, 11.0), FRAMBOISE);
    lot(p, |l| { for x in [38.0, 45.0, 52.0] { l.fil(&courbe(&[(x, -126.0), (x - 2.0, -116.0), (x, -106.0)]), |_| 2.0, voile(0x8E2A62, 0.5)); } l.fil(&poly(&[(34.0, -122.0), (54.0, -122.0)]), fuseau(4.0), voile(0xFFFFFF, 0.7)); });
    // Un petit écu bleu sur le châssis, les roues.
    if dedans(p) { f(&p.trait_de(3.0), &sym(&[(0.0, -26.0), (8.0, -34.0), (10.0, -50.0), (0.0, -52.0)]).into_iter().map(|v| v + vec2(-10.0, 1.0)).collect::<Vec<_>>(), BLEU); lot(p, |l| l.etoile(-10.0, -40.0, 5.6, 0.48, 5, hex(0xFFE796))); }
    for (x, k) in [(-62.0, 0.2), (68.0, 0.5)] { roue(p, x, -27.0, 27.0, k + 0.05 * tend); }
}

/// Un toit pointu de tuiles bleues, son égout en festons ; sa pointe en (x, y).
fn pointe(p: &Plume, x: f32, y: f32, l: f32, h: f32) {
    let bord = |u: f32, k: f32| vec2(x + u * l * (0.16 * k + 0.84 * k.powf(1.35)), y + h * k + 0.1 * l * k * (1.0 - u * u));
    let q: Vec<Vec2> = (0..=5).map(|i| bord(1.0, i as f32 / 5.0)).chain((0..=8).map(|i| bord(1.0 - 0.25 * i as f32, 1.0) + vec2(0.0, if i % 2 == 1 { 3.4 } else { 0.0 }))).chain((1..5).rev().map(|i| bord(-1.0, i as f32 / 5.0))).collect();
    f(p, &q, (0x9DB4FC, 0x4C62CA));
    lot(p, |z| {
        z.grille(5, 3, |i, j| (bord(0.25 + 0.34 * j as f32, 0.12 + 0.2 * i as f32), voile(0x26307E, 0.1 + 0.12 * j as f32)));
        for r in 1..4 { let k = 0.22 + 0.2 * r as f32; let v: Vec<Vec2> = (0..=4 * r + 4).map(|i| { let n = (4 * r + 4) as f32; bord(-0.94 + 1.88 * i as f32 / n, k) + vec2(0.0, if i % 2 == 1 { 2.6 } else { 0.0 }) }).collect(); z.fil(&v, |_| 1.9, voile(0x34429A, 0.7)); }
        z.fil(&[bord(-0.5, 0.16), bord(-0.62, 0.5), bord(-0.66, 0.84)], fuseau(0.08 * l + 1.0), voile(0xFFFFFF, 0.6));
    });
}

/// Une fenêtre en ogive ; allumée, elle est d'or.
fn ogive(p: &Plume, x: f32, y: f32, l: f32, h: f32, c: Duo) {
    f(p, &lisse_fine(&[(x + l, y), (x + l, y - h * 0.55), (x, y - h), (x - l, y - h * 0.55), (x - l, y)]).into_iter().filter(|v| v.y <= y).collect::<Vec<_>>(), c);
}

/// Une tourterelle qui plane.
fn colombe(p: &Plume, x: f32, y: f32, s: f32, b: f32) {
    let q = p.va(x, y).plie(Vec2::ZERO, 0.0, s, 1.0);
    q.plein(&lisse(&[(12.0, -1.0), (6.0, -5.0), (-3.0, -2.0), (-14.0, -4.0), (-12.0, 2.0), (2.0, 5.0)]), WHITE, hex(0xE0DCF4));
    q.plein(&poly(&[(2.0, -2.0), (-3.0, -12.0 * b), (-9.0, -14.0 * b), (-6.0, 0.0)]), WHITE, hex(0xD5D2F0));
    q.plein(&poly(&[(11.0, -2.6), (16.0, -0.6), (11.0, 0.6)]), hex(0xFFC46C), hex(0xF3954E));
}

fn donjon(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    let vol = |p: &Plume, devant: bool| if vie.is_some() && dedans(p) {
        for k in 0..2 { let a = t * 0.7 + k as f32 * PI; if (a.sin() > 0.0) == devant { colombe(p, 62.0 * a.cos(), -262.0 + 18.0 * a.sin() - 12.0 * k as f32, if a.sin() > 0.0 { -1.0 } else { 1.0 }, (t * 5.0 + k as f32).sin()); } }
    };
    vol(p, false);
    let pierres = |x: f32, v: &[(f32, f32)]| lot(p, |l| for (k, &(u, y)) in v.iter().enumerate() { let c = if k % 3 == 1 { voile(0xFFFFFF, 0.75) } else { voile(0xB288B4, 0.4) }; l.plein(&arrondi(x + u, y, 11.0 + 3.0 * (k % 2) as f32, 6.6, 2.0).into_iter().step_by(3).collect::<Vec<_>>(), c, c); });
    // Un pan de jour et d'ombre sur une tour ronde.
    let rond = |x: f32, l: f32, a: f32, b: f32| lot(p, |z| z.grille(3, 5, |i, j| { let k = [1.0, 0.9, 0.0][i]; (vec2(x + l * [-0.96, -0.5, 0.1, 0.6, 0.96][j], [a, a + 0.7 * (b - a), b][i]), [voile(0xFFFFFF, 0.1 * k), voile(0xFFFFFF, 0.55 * k), voile(0x8A62A6, 0.0), voile(0x8A62A6, 0.22 * k), voile(0x7A5298, 0.46 * k)][j]) }));
    // La tour de l'escalier, à gauche.
    f(p, &poly(&[(-78.0, 0.0), (-75.0, -118.0), (-37.0, -118.0), (-34.0, 0.0)]), PIERRE);
    rond(-56.0, 18.0, -116.0, -2.0);
    pierres(-56.0, &[(-14.0, -30.0), (-6.0, -62.0), (-15.0, -96.0)]);
    f(p, &arrondi(-80.0, -128.0, 48.0, 12.0, 4.0), (0xFFF8F2, 0xDDC0D2));
    pointe(p, -56.0, -190.0, 29.0, 62.0);
    f(&p.trait_de(3.0), &ellipse(-56.0, -192.0, 4.4, 4.4, 0.0, 12), OR);
    // Le cul-de-lampe de l'échauguette, puis le corps de la grande tour.
    f(p, &courbe(&[(80.0, -124.0), (77.0, -113.0), (64.0, -105.0), (56.0, -94.0), (40.0, -84.0)]).into_iter().chain([vec2(34.0, -90.0), vec2(34.0, -124.0)]).collect::<Vec<_>>(), (0xEAD0DE, 0xB797C0));
    f(p, &sym(&[(0.0, 1.4), (56.0, 0.0), (52.0, -16.0), (46.0, -44.0), (43.0, -110.0), (42.0, -196.0), (0.0, -200.0)]), PIERRE);
    rond(0.0, 40.6, -199.0, -22.0);
    pierres(0.0, &[(-34.0, -44.0), (22.0, -58.0), (-36.0, -84.0), (16.0, -98.0), (-32.0, -176.0), (20.0, -170.0), (28.0, -24.0), (-44.0, -16.0)]);
    // L'échauguette de droite.
    f(p, &poly(&[(42.0, -160.0), (78.0, -160.0), (78.0, -122.0), (42.0, -122.0)]), PIERRE);
    rond(60.0, 17.0, -158.0, -122.0);
    if dedans(p) { ogive(&p.trait_de(3.0), 60.0, -130.0, 5.4, 19.0, (0xFFF0AE, 0xFFB767)); }
    pointe(p, 60.0, -214.0, 27.0, 56.0);
    f(&p.trait_de(3.0), &ellipse(60.0, -216.0, 4.2, 4.2, 0.0, 12), OR);
    // Le tambour du haut, le grand toit, le fanion.
    let b = 3.0 * onde(vie, 1.5, 0.0);
    p.tige(&poly(&[(0.0, -300.0), (0.0, -338.0)]), 2.6, hex(0xFFE28C));
    f(&p.trait_de(3.8), &lisse(&[(2.0, -341.0), (14.0, -343.0 + b * 0.6), (26.0, -338.0 + b), (42.0, -336.0 - b), (30.0, -329.0 - b * 0.6), (41.0, -322.0 - b), (26.0, -322.0 + b), (12.0, -326.0 + b * 0.5), (2.0, -323.0)]), FRAMBOISE);
    f(p, &poly(&[(-31.0, -262.0), (31.0, -262.0), (31.0, -222.0), (-31.0, -222.0)]), PIERRE);
    rond(0.0, 30.0, -260.0, -224.0);
    if dedans(p) { for x in [-12.0, 12.0] { ogive(&p.trait_de(2.8), x, -226.0, 4.2, 24.0, (0xFFF0AE, 0xFFB767)); } }
    pointe(p, 0.0, -322.0, 46.0, 66.0);
    // La galerie : ses merlons, ses corbeaux.
    let mut q = vec![vec2(-46.0, -200.0), vec2(-54.0, -210.0)];
    for k in 0..5 { let x = -54.0 + 24.0 * k as f32; q.extend(poly(&[(x, -240.0), (x + 12.0, -240.0)])); if k < 4 { q.extend(poly(&[(x + 12.0, -228.0), (x + 24.0, -228.0)])); } }
    q.extend(poly(&[(54.0, -210.0), (46.0, -200.0)]));
    creux(p, &q, hex(0xFFF8F2), hex(0xE2C6D6));
    lot(p, |l| {
        l.quad([(-52.0, -217.0), (52.0, -217.0), (52.0, -214.6), (-52.0, -214.6)], voile(0x9C78A8, 0.7), voile(0x9C78A8, 0.7));
        l.grille(2, 3, |i, j| (vec2([6.0, 30.0, 51.8][j], [-227.0, -209.0][i]), voile(0x8A62A6, 0.2 * j as f32)));
        for k in 0..6 { let x = -40.0 + 16.0 * k as f32; l.plein(&(0..=6).map(|i| vec2(x, -199.0) + Vec2::from_angle(-PI * i as f32 / 6.0) * vec2(5.4, 9.0)).collect::<Vec<_>>(), hex(0xA07DB0), hex(0xBE9BC4)); }
    });
    if !dedans(p) { return; }
    // La grande fenêtre : la lumière y va et vient ; son balcon fleuri.
    let feu = 0.5 + 0.5 * onde(vie, 2.7, 0.0);
    lueur(p, 0.0, -142.0, 38.0 + 8.0 * feu, 46.0 + 8.0 * feu, voile(0xFFDF7C, 0.45 + 0.4 * feu));
    ogive(&p.trait_de(3.8), 0.0, -118.0, 17.0, 54.0, (0xFFFBEA, 0xEBD2DC));
    ogive(&p.trait_de(3.0), 0.0, -118.0, 11.0, 42.0, (0xFFF4B8, 0xFFB05E));
    lueur(p, 0.0, -134.0, 9.0, 18.0, voile(0xFFFFF0, 0.4 + 0.5 * feu));
    p.crayon(&poly(&[(0.0, -157.0), (0.0, -118.0)]), 2.2);
    p.crayon(&poly(&[(-10.0, -138.0), (10.0, -138.0)]), 2.2);
    f(&p.trait_de(3.6), &lisse(&[(-26.0, -102.0), (26.0, -102.0), (16.0, -92.0), (0.0, -86.0), (-16.0, -92.0)]), (0xEAD0DE, 0xB797C0));
    f(&p.trait_de(3.6), &arrondi(-28.0, -120.0, 56.0, 18.0, 4.0), PIERRE);
    lot(p, |l| {
        for k in 0..6 { l.plein(&ellipse(-20.0 + 8.0 * k as f32, -110.0, 2.2, 5.0, 0.0, 8), hex(0x9C78A8), hex(0xB592BC)); }
        for k in 0..11u32 { let x = -27.0 + 5.4 * k as f32; l.feuille(vec2(x, -119.0), 1.2 + 0.8 * des(k, 61), 10.0, 3.4, hex(0x67B181), hex(0xB6E69C)); }
        for (k, x) in [-24.0f32, -13.0, -2.0, 10.0, 22.0].into_iter().enumerate() { l.rond(x, -119.0, 4.0, 4.0, hex([0xF16E9A, 0xFFF4F8][k % 2])); l.rond(x, -119.0, 1.6, 1.6, hex([0xFFC4D8, 0xFFCB5E][k % 2])); }
    });
    // La porte, sa marche, et le lierre qui grimpe.
    ogive(&p.trait_de(3.8), 6.0, -4.0, 20.0, 60.0, (0xFFF8F2, 0xDDC0D2));
    ogive(&p.trait_de(3.2), 6.0, -4.0, 13.6, 48.0, (0xD9925E, 0x935A52));
    lot(p, |l| {
        for x in [1.0, 11.0] { l.fil(&poly(&[(x, -44.0), (x, -7.0)]), |_| 1.8, voile(0x5E3448, 0.7)); }
        for y in [-34.0, -16.0] { l.fil(&poly(&[(-6.4, y), (5.0, y)]), |k| 3.4 - 2.0 * k, hex(0x5E4478)); }
        l.rond(15.0, -23.0, 2.4, 2.4, hex(0xFFE28C));
        let b = 1.6 * onde(vie, 3.6, 0.0);
        l.lierre(&courbe(&[(-40.0, 0.0), (-30.0, -28.0), (-38.0, -62.0), (-30.0, -92.0), (-36.0 + b, -122.0)]), 17, 12.0, t, 0x58A878, 0xBCE89A);
        l.lierre(&courbe(&[(-34.0, -40.0), (-22.0, -58.0), (-20.0 + b, -76.0)]), 6, 11.0, t, 0x58A878, 0xBCE89A);
        l.lierre(&courbe(&[(46.0, 0.0), (40.0, -20.0), (44.0, -42.0), (36.0 + b, -62.0)]), 9, 11.0, t, 0x58A878, 0xBCE89A);
    });
    f(&p.trait_de(3.8), &arrondi(-20.0, -7.0, 52.0, 8.0, 3.0), (0xFFF8F2, 0xDDC0D2));
    vol(p, true);
}

/// Un œil rond et ses deux éclats, `s` vers où il regarde ; il cligne toutes les `per` secondes.
fn oeil(p: &Plume, x: f32, y: f32, r: f32, s: f32, vie: Option<f32>, per: f32) {
    if vie.is_some_and(|t| (t / per).fract() > 0.95) { return p.crayon(&courbe(&[(x - r, y), (x, y + r * 0.6), (x + r, y)]), 3.0); }
    p.plein(&ellipse(x, y, r, r * 1.2, 0.0, 18), p.encre, p.encre);
    p.plein(&ellipse(x + s * r * 0.3, y - r * 0.5, r * 0.4, r * 0.4, 0.0, 10), WHITE, WHITE);
    p.plein(&ellipse(x - s * r * 0.3, y + r * 0.5, r * 0.22, r * 0.22, 0.0, 8), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.8));
}

fn licorne(p: &Plume, vie: Option<f32>) {
    const M: [Duo; 5] = [(0xFFC2DA, 0xF58CB8), (0xDCC8FF, 0xAA8CEB), (0xBFE3FF, 0x82B4F2), (0xC9F5E2, 0x86D6BC), (0xFFE7B4, 0xFFC27E)];
    let (blanc, nacre, ombre) = (hex(0xFFFFFF), hex(0xE6D9F5), hex(0xCFBFE8));
    let sabot = |p: &Plume, x: f32, y: f32, a: f32| f(&p.plie(vec2(x, y), a, 1.0, 1.0), &lisse(&[(x - 8.6, y - 4.0), (x + 8.6, y - 4.0), (x + 12.6, y + 10.0), (x, y + 11.4), (x - 11.0, y + 10.0)]), OR);
    // Une mèche : elle ondule, large au milieu, en pointe au bout.
    let meche = |p: &Plume, v: [(f32, f32); 4], e: f32, k: f32, c: Duo| {
        let (a, b) = (3.0 * onde(vie, 3.0, k), 6.0 * onde(vie, 3.0, k - 0.9));
        membre(&p.trait_de(4.0), &courbe(&[v[0], (v[1].0 + a * 0.4, v[1].1 + a * 0.5), (v[2].0 + a, v[2].1 + b * 0.5), (v[3].0 + b, v[3].1 - a)]), |k| e * (0.72 + 0.5 * (k * PI).sin()) * (1.0 - k.powi(3) * 0.8), hex(c.0), hex(c.1));
        p.ligne(&courbe(&[(v[0].0 * 0.6 + v[1].0 * 0.4, v[0].1 * 0.6 + v[1].1 * 0.4), (v[1].0 + a * 0.4, v[1].1 + a * 0.5 - 1.0), (v[2].0 + a, v[2].1 + b * 0.5)]), 2.2, voile(0xFFFFFF, 0.6));
    };
    let jambe = |p: &Plume, v: &[(f32, f32)], a: f32, b: f32, c: Color, d: Color| membre(p, &courbe(v), |k| a + (b - a) * k.powf(0.55), c, d);
    // La queue en longues mèches.
    for (k, v, e) in [(3, [(-68.0, -98.0), (-92.0, -104.0), (-104.0, -78.0), (-94.0, -52.0)], 17.0), (2, [(-66.0, -96.0), (-86.0, -88.0), (-90.0, -56.0), (-80.0, -30.0)], 17.0), (1, [(-66.0, -94.0), (-86.0, -84.0), (-102.0, -48.0), (-98.0, -18.0)], 17.0)] { meche(p, v, e, k as f32 * 0.8, M[k]); }
    meche(p, [(-64.0, -100.0), (-84.0, -96.0), (-93.0, -62.0), (-86.0, -40.0)], 15.0, 0.0, M[0]);
    // Les jambes du fond ; celle de devant gratte le sol.
    let g = vie.map_or(0.0, |t| { let u = (t / 5.0).fract() * 5.0; if u < 2.4 { (u / 2.4 * PI).sin() * (u * 7.0).sin() } else { 0.0 } });
    jambe(p, &[(-34.0, -66.0), (-27.0, -38.0), (-32.0, -12.0)], 34.0, 17.0, ombre, ombre);
    sabot(p, -32.0, -11.0, 0.0);
    let leve = p.plie(vec2(40.0, -66.0), 0.13 * g, 1.0, 1.0);
    let bas = leve.plie(vec2(68.0, -56.0), 0.34 * g, 1.0, 1.0);
    jambe(&bas, &[(67.0, -58.0), (68.0, -44.0), (62.0, -30.0)], 19.0, 15.0, ombre, ombre);
    sabot(&bas, 61.0, -27.0, 0.45);
    jambe(&leve, &[(36.0, -76.0), (56.0, -72.0), (67.0, -59.0)], 34.0, 19.0, ombre, ombre);
    // La crinière tombe derrière le cou, mèche après mèche.
    let hoche = |p: &Plume| p.plie(vec2(40.0, -130.0), 0.045 * onde(vie, 3.6, 0.0) + 0.09 * geste(vie, 5.0, 2.4, 0.0), 1.0, 1.0);
    let t = hoche(p);
    for (k, v, e) in [(3, [(24.0, -122.0), (0.0, -126.0), (-20.0, -106.0), (-44.0, -118.0)], 25.0), (2, [(32.0, -142.0), (2.0, -152.0), (-20.0, -130.0), (-48.0, -142.0)], 27.0), (1, [(38.0, -160.0), (10.0, -176.0), (-14.0, -156.0), (-42.0, -168.0)], 27.0), (0, [(46.0, -174.0), (24.0, -197.0), (0.0, -182.0), (-26.0, -195.0)], 25.0)] { meche(&t, v, e, k as f32, M[k]); }
    // Le corps, le cou, la tête et les jambes de devant, d'une pièce.
    soude(p, |z| {
        membre(z, &courbe(&[(24.0, -92.0), (38.0, -114.0), (48.0, -146.0)]), |k| 54.0 - 14.0 * k, blanc, blanc);
        jambe(z, &[(-50.0, -76.0), (-65.0, -42.0), (-59.0, -18.0)], 48.0, 17.0, blanc, nacre);
        jambe(z, &[(26.0, -76.0), (21.0, -42.0), (19.0, -18.0)], 38.0, 16.0, blanc, nacre);
        z.plie(vec2(0.0, -40.0), 0.0, 1.0, 1.0 + 0.012 * onde(vie, 3.2, 0.0)).forme(&lisse(&[(-60.0, -110.0), (-36.0, -114.0), (0.0, -108.0), (28.0, -114.0), (50.0, -98.0), (50.0, -72.0), (30.0, -54.0), (-10.0, -48.0), (-46.0, -52.0), (-72.0, -68.0), (-76.0, -92.0)]), blanc, nacre);
        hoche(z).forme(&lisse(&[(28.0, -160.0), (38.0, -182.0), (58.0, -190.0), (76.0, -182.0), (88.0, -166.0), (103.0, -156.0), (108.0, -144.0), (102.0, -133.0), (86.0, -130.0), (68.0, -128.0), (46.0, -126.0), (32.0, -138.0)]), blanc, hex(0xF6F0FC));
    });
    for x in [-59.0, 19.0] { sabot(p, x, -11.0, 0.0); }
    lot(p, |l| {
        // Le jour sur le dos, l'ombre du ventre, l'étoile d'or de la croupe.
        l.fil(&courbe(&[(-60.0, -58.0), (-30.0, -51.6), (4.0, -51.6), (32.0, -58.0)]), fuseau(5.0), voile(0xA98CD4, 0.4));
        l.fil(&courbe(&[(46.0, -98.0), (44.0, -84.0), (34.0, -72.0)]), fuseau(4.0), voile(0xA98CD4, 0.36));
        for (x, y, r, c) in [(-52.0, -86.0, 11.0, 0xEFA548), (-52.0, -87.0, 8.6, 0xFFE796), (-34.0, -98.0, 5.0, 0xFFD27A), (-37.0, -74.0, 4.0, 0xFFD27A)] { l.etoile(x, y, r, 0.48, 5, hex(c)); }
    });
    // Deux mèches retombent sur le cou.
    meche(&t, [(40.0, -182.0), (18.0, -166.0), (20.0, -136.0), (4.0, -112.0)], 21.0, 3.2, M[0]);
    meche(&t, [(46.0, -180.0), (32.0, -160.0), (36.0, -134.0), (24.0, -110.0)], 16.0, 2.4, M[1]);
    // La corne torsadée, l'oreille, le toupet.
    f(&t.trait_de(3.8), &poly(&[(61.0, -187.0), (70.0, -178.0), (80.0, -176.0), (100.0, -222.0), (97.0, -224.0)]), OR);
    lot(&t, |l| for k in 0..4 { let u = 0.12 + 0.2 * k as f32; let (a, b) = (vec2(64.0, -186.0).lerp(vec2(96.0, -221.0), u + 0.1), vec2(79.0, -178.0).lerp(vec2(98.0, -221.0), u)); l.fil(&[a, b], |_| 2.4, hex(0xC67F38)); });
    let o = t.plie(vec2(46.0, -182.0), 0.3 * geste(vie, 3.7, 0.6, 0.0), 1.0, 1.0).trait_de(4.0);
    f(&o, &lisse(&[(37.0, -178.0), (30.0, -196.0), (33.0, -215.0), (47.0, -203.0), (54.0, -184.0)]), (0xFFFFFF, 0xF1E6FA));
    o.plein(&lisse(&[(41.0, -182.0), (36.0, -195.0), (37.0, -207.0), (45.0, -198.0), (49.0, -185.0)]), hex(0xFFC4D6), hex(0xF99DBC));
    meche(&t, [(52.0, -190.0), (68.0, -190.0), (74.0, -176.0), (66.0, -162.0)], 13.0, 2.0, M[0]);
    if !dedans(p) { return; }
    // La face : grand œil à cils, joue rose, naseau, sourire.
    oeil(&t, 70.0, -154.0, 6.4, 1.0, vie, 4.1);
    t.crayon(&courbe(&[(65.0, -160.0), (60.0, -163.0), (57.0, -167.0)]), 2.6);
    t.crayon(&courbe(&[(64.0, -156.0), (59.0, -157.0), (55.0, -160.0)]), 2.6);
    t.plein(&ellipse(66.0, -139.0, 7.0, 4.6, 0.0, 14), voile(0xFF9DB8, 0.85), voile(0xFF9DB8, 0.85));
    t.plein(&ellipse(101.0, -148.0, 2.2, 3.0, 0.3, 10), hex(0xB18BB8), hex(0xB18BB8));
    t.crayon(&courbe(&[(100.0, -137.0), (92.0, -135.0), (84.0, -139.0)]), 2.8);
    // Trois roses piquées dans la crinière.
    lot(&t, |l| for (k, (x, y, r)) in [(23.0f32, -176.0f32, 8.6f32), (12.0, -162.0, 7.0), (4.0, -148.0, 5.8)].into_iter().enumerate() { l.feuille(vec2(x, y), 2.4 + k as f32, 14.0, 4.0, hex(0x5FA97E), hex(0xB4E09A)); l.rond(x, y, r + 2.4, r + 2.4, p.encre); l.rose(x, y, r, 0xFF9DBE, 0xDE5F92); });
}
fn dragon(p: &Plume, vie: Option<f32>) {
    const VERT: Duo = (0xB4F5DA, 0x3FA79C);
    const CORAIL: Duo = (0xFFC3A4, 0xEE7280);
    const CREME: Duo = (0xFFFAE2, 0xF4D3A0);
    let (haut, bas) = (hex(VERT.0), hex(VERT.1));
    let q4 = p.trait_de(4.0);
    // La queue bat doucement, sa pointe en cœur.
    let b = onde(vie, 2.4, 0.0);
    let queue = crate::plume::courbe(&[(44.0, -24.0), (84.0, -14.0), (108.0, -34.0 + b), (104.0 + 1.6 * b, -66.0), (109.0 + 4.0 * b, -92.0)]);
    let n = queue.len() - 1;
    let bout = p.plie(queue[n], 0.16 * b, 1.0, 1.0).va(queue[n].x, queue[n].y);
    f(&q4, &poly(&[(100.0, -30.0), (118.0, -30.0), (112.0, -46.0)]), CORAIL);
    // Les ailes : trois doigts, une peau tendue en festons.
    let aile = |p: &Plume, k: f32, c: Duo, os: Duo| {
        let q = p.plie(vec2(32.0, -116.0), 0.1 * onde(vie, 1.9, k) - 0.02, 1.1 + 0.05 * onde(vie, 1.9, k + 0.8), 1.12);
        let mut m: Vec<Vec2> = courbe(&[(28.0, -112.0), (38.0, -152.0), (62.0, -192.0)]).into_iter().chain(courbe(&[(62.0, -192.0), (78.0, -172.0), (100.0, -172.0)])).chain(courbe(&[(100.0, -172.0), (96.0, -152.0), (105.0, -136.0)])).chain(courbe(&[(105.0, -136.0), (90.0, -126.0), (84.0, -108.0)])).chain(courbe(&[(84.0, -108.0), (60.0, -106.0), (40.0, -92.0)])).collect();
        m.dedup_by(|a, b| a.distance(*b) < 0.5);
        creux(&q, &m, hex(c.0), hex(c.1));
        lot(&q, |l| for v in [[(34.0, -118.0), (62.0, -136.0), (97.0, -168.0)], [(36.0, -112.0), (68.0, -124.0), (99.0, -137.0)]] { l.fil(&courbe(&v), |k| 5.4 - 3.4 * k, voile(0xB8486A, 0.75)); });
        membre(&q.trait_de(3.8), &courbe(&[(30.0, -108.0), (37.0, -150.0), (62.0, -194.0)]), |k| 13.0 - 5.0 * k, hex(os.0), hex(os.1));
    };
    aile(&p.va(-6.0, -14.0).plie(vec2(32.0, -116.0), -0.4, 0.92, 0.92), 0.5, (0xF7A79C, 0xD8627C), (0x86D8C4, 0x4FAFA2));
    // La crête, de la nuque au bas du dos.
    for (x, y, a, g) in [(-14.0f32, -214.0f32, 0.35f32, 10.0f32), (3.0, -196.0, 0.9, 10.0), (12.0, -152.0, 1.2, 11.0), (24.0, -131.0, 1.0, 12.0)] { let d = Vec2::from_angle(a - PI * 0.5); let n = d.perp() * g * 0.9; let o = vec2(x, y); f(&q4, &[o - n - d * 4.0, o + d * g * 1.35, o + n - d * 4.0], CORAIL); }
    // Le pied du fond, puis la queue, le corps et la tête d'une seule pièce.
    let pied = |p: &Plume, x: f32, l: f32, c: Color| {
        p.forme(&lisse(&[(x + l, -2.0), (x + l * 0.8, -20.0), (x - l * 0.2, -22.0), (x - l * 0.95, -15.0), (x - l * 1.05, -3.0), (x - l * 0.4, 0.6), (x + l * 0.5, 0.6)]), haut, c);
        for k in 0..3 { let u = x - l * (0.98 - 0.36 * k as f32); f(&p.trait_de(3.0), &lisse(&[(u - 5.0, 0.4), (u - 5.4, -6.4), (u, -10.0), (u + 5.0, -6.4), (u + 5.0, 0.4)]), CREME); }
    };
    pied(p, -46.0, 25.0, bas);
    let hoche = |p: &Plume| p.plie(vec2(-24.0, -140.0), 0.014 * onde(vie, 3.8, 0.0), 1.0, 1.0);
    let souffle = |p: &Plume| p.plie(vec2(0.0, 0.0), 0.0, 1.0 + 0.012 * onde(vie, 3.4, 0.0), 1.0 + 0.012 * onde(vie, 3.4, 0.6));
    let h = hoche(p);
    for (x, y, d) in [(-64.0f32, -212.0f32, -5.0f32), (-34.0, -214.0, 7.0)] {
        membre(&h.trait_de(4.0), &courbe(&[(x, y), (x + d * 0.4, y - 13.0), (x + d + 4.0, y - 25.0)]), |k| 16.0 - 9.0 * k, hex(CREME.0), hex(CREME.1));
    }
    soude(p, |z| {
        membre(z, &queue, |k| 50.0 - 38.0 * k.powf(0.7), bas, hex(0x7FDCC2));
        souffle(z).forme(&lisse(&[(-20.0, -146.0), (14.0, -138.0), (44.0, -104.0), (62.0, -62.0), (64.0, -24.0), (48.0, -3.0), (0.0, 0.0), (-44.0, -4.0), (-60.0, -30.0), (-58.0, -72.0), (-46.0, -110.0)]), haut, bas);
        membre(z, &courbe(&[(-6.0, -100.0), (-14.0, -130.0), (-28.0, -166.0)]), |k| 78.0 - 14.0 * k, haut, haut);
        hoche(z).forme(&lisse(&[(-36.0, -222.0), (-64.0, -221.0), (-87.0, -207.0), (-98.0, -188.0), (-111.0, -182.0), (-120.0, -171.0), (-118.0, -156.0), (-105.0, -145.0), (-80.0, -136.0), (-48.0, -132.0), (-18.0, -142.0), (-2.0, -168.0), (-7.0, -202.0)]), haut, hex(0x86DCC4));
    });
    f(&bout, &lisse_fine(&[(0.0, 7.0), (-12.0, -6.0), (-15.0, -19.0), (-7.0, -26.0), (0.0, -19.0), (7.0, -26.0), (15.0, -19.0), (12.0, -6.0)]), CORAIL);
    bout.ligne(&courbe(&[(-10.0, -14.0), (-9.6, -19.0), (-6.0, -21.6)]), 2.6, voile(0xFFFFFF, 0.8));
    // Le ventre clair et ses plaques.
    let v = souffle(p);
    v.plein(&lisse(&[(-42.0, -126.0), (-24.0, -126.0), (-6.0, -96.0), (4.0, -56.0), (-2.0, -20.0), (-22.0, -5.0), (-44.0, -8.0), (-56.0, -32.0), (-53.0, -74.0)]), hex(CREME.0), hex(CREME.1));
    lot(&v, |l| {
        for (y, a, c) in [(-112.0, -45.0, -17.0), (-94.0, -51.0, -7.0), (-76.0, -53.6, -1.6), (-58.0, -55.0, 2.0), (-40.0, -55.0, 2.4), (-22.0, -50.0, -2.0)] { l.fil(&courbe(&[(a, y), ((a + c) * 0.5, y + 5.4), (c, y - 1.0)]), fuseau(2.4), hex(0xD99A6C)); }
        // Des écailles semées sur le dos, le jour qui le borde.
        for (x, y, r) in [(26.0, -108.0, 5.0), (36.0, -90.0, 6.0), (20.0, -88.0, 4.6), (50.0, -74.0, 5.0), (12.0, -118.0, 4.0), (84.0, -20.0, 4.4), (98.0, -26.0, 3.6)] { l.plein(&ellipse(x, y, r, r * 0.8, 0.5, 12), voile(0x2C8C8C, 0.42), voile(0x2C8C8C, 0.42)); }
        l.fil(&courbe(&[(16.0, -130.0), (38.0, -106.0), (52.0, -76.0)]), fuseau(5.0), voile(0xFFFFFF, 0.6));
        l.fil(&courbe(&[(74.0, -28.0), (96.0, -32.0), (106.0, -50.0)]), fuseau(4.0), voile(0xFFFFFF, 0.5));
    });
    // La grosse cuisse, son pied ; les deux petits bras posés sur le ventre.
    f(p, &lisse(&[(8.0, -6.0), (4.0, -34.0), (18.0, -58.0), (42.0, -62.0), (62.0, -46.0), (66.0, -20.0), (54.0, -2.0), (28.0, 0.0)]), (0xA6EED2, 0x46AE9F));
    lot(p, |l| { l.fil(&courbe(&[(13.0, -36.0), (24.0, -52.0), (42.0, -56.0)]), fuseau(5.0), voile(0xFFFFFF, 0.6)); for (x, y, r) in [(46.0, -40.0, 5.6), (54.0, -26.0, 4.4), (38.0, -26.0, 4.0)] { l.plein(&ellipse(x, y, r, r * 0.8, 0.5, 12), voile(0x2C8C8C, 0.42), voile(0x2C8C8C, 0.42)); } });
    pied(p, 24.0, 30.0, bas);
    let bras = |p: &Plume, v: [(f32, f32); 3]| {
        let q = p.plie(v[0].into(), 0.05 * onde(vie, 3.4, v[0].0), 1.0, 1.0);
        membre(&q, &courbe(&v), |k| 25.0 - 7.0 * k, haut, hex(0x6CC9B4));
        for d in [-6.0, 0.0, 6.0] { f(&q.trait_de(2.8), &ellipse(v[2].0 - 6.0, v[2].1 + d, 4.4, 3.6, 0.0, 10), CREME); }
    };
    bras(p, [(-50.0, -98.0), (-62.0, -82.0), (-48.0, -70.0)]);
    bras(p, [(10.0, -102.0), (6.0, -78.0), (-16.0, -70.0)]);
    aile(p, 0.0, CORAIL, VERT);
    // L'oreille en nageoire.
    f(&h.trait_de(4.0), &lisse(&[(-18.0, -176.0), (-8.0, -192.0), (12.0, -196.0), (8.0, -183.0), (15.0, -172.0), (4.0, -167.0), (0.0, -157.0), (-14.0, -163.0)]), CORAIL);
    lot(&h, |l| for (x, y) in [(7.0, -191.0), (8.0, -173.0)] { l.fil(&[vec2(-12.0, -172.0), vec2(x, y)], |k| 3.0 - 2.0 * k, voile(0xB8486A, 0.75)); });
    if !dedans(p) { return; }
    // Le museau clair, le grand sourire et ses deux quenottes.
    h.plein(&lisse(&[(-98.0, -181.0), (-110.0, -179.0), (-117.4, -170.0), (-115.6, -157.0), (-103.0, -147.6), (-79.0, -139.0), (-52.0, -137.0), (-58.0, -152.0), (-78.0, -166.0)]), hex(0xE2FCEF), hex(0xB4EBD6));
    h.crayon(&courbe(&[(-112.0, -160.0), (-102.0, -154.0), (-84.0, -151.0), (-64.0, -154.0), (-50.0, -165.0)]), 3.4);
    h.trait_de(2.4).forme(&poly(&[(-93.0, -152.4), (-85.0, -151.0), (-89.4, -144.0)]), WHITE, WHITE);
    for (x, y) in [(-111.0, -173.0), (-100.0, -175.0)] { h.plein(&ellipse(x, y, 3.2, 2.4, -0.3, 10), hex(0x3A7C80), hex(0x3A7C80)); }
    oeil(&h, -59.0, -183.0, 9.8, -1.0, vie, 3.9);
    oeil(&h, -87.0, -187.0, 7.0, -1.0, vie, 3.9);
    h.crayon(&courbe(&[(-64.0, -203.0), (-56.0, -205.0), (-49.0, -201.0)]), 2.8);
    h.plein(&ellipse(-38.0, -165.0, 8.6, 5.8, 0.0, 14), voile(0xFF8FA0, 0.8), voile(0xFF8FA0, 0.8));
    lot(&h, |l| {
        l.fil(&courbe(&[(-72.0, -212.0), (-52.0, -217.0), (-32.0, -216.0)]), fuseau(5.0), voile(0xFFFFFF, 0.8));
        for (x, y, r) in [(-26.0, -196.0, 4.6), (-18.0, -184.0, 3.4), (-36.0, -201.0, 3.0)] { l.plein(&ellipse(x, y, r, r * 0.8, 0.5, 12), voile(0x2C8C8C, 0.4), voile(0x2C8C8C, 0.4)); }
        for (x, y) in [(-63.0, -235.0), (-27.0, -235.0)] { for k in 0..2 { l.fil(&[vec2(x - 3.0 - k as f32, y + 8.0 * k as f32 + 4.0), vec2(x + 3.0 + k as f32, y + 8.0 * k as f32 + 5.4)], |_| 1.8, voile(0xC98A5C, 0.7)); } }
        // Un peu de fumée monte des naseaux.
        if let Some(t) = vie { for k in 0..5u32 {
            let u = (t * 0.26 + 0.2 * k as f32).fract();
            let (x, y) = (-109.0 + 5.0 * (k % 2) as f32 + 5.0 * (u * 5.0 + k as f32).sin() * u + 8.0 * u, -176.0 - 44.0 * u);
            let r = 2.6 + 7.0 * u;
            l.plein(&ellipse(x, y, r, r, 0.0, 14), voile(0xFFFFFF, 0.8 * (1.0 - u) * (u * 8.0).min(1.0)), voile(0xE4D2F0, 0.7 * (1.0 - u) * (u * 8.0).min(1.0)));
        } }
    });
}
