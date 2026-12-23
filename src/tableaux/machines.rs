//! « Les Machines volantes » : le ciel au lever du jour, sans sol ni horizon. Un embarcadère de bois et de cuivre, deux îles
//! qui flottent, des nuages dorés du côté du soleil et lilas de l'autre. La surprise : une patrouille de cinq petits
//! avions traverse le ciel et y laisse cinq rubans, qui ondulent.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Les Machines volantes",
    objets: [
        Objet { nom: "Les jumelles", pluriel: true, l: 134.0, h: 92.0, x: 83.0, y: 768.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -40.0), dessin: jumelles },
        Objet { nom: "La valise", pluriel: false, l: 172.0, h: 120.0, x: 382.0, y: 762.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -40.0), dessin: valise },
        Objet { nom: "Le casque d'aviateur", pluriel: false, l: 118.0, h: 140.0, x: 223.0, y: 738.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -80.0), dessin: casque },
        Objet { nom: "La manche à air", pluriel: false, l: 172.0, h: 256.0, x: 100.0, y: 692.0, g: 1.0, pose: Pose::Air, numero: (0.0, -200.0), dessin: manche },
        Objet { nom: "Le parachute", pluriel: false, l: 156.0, h: 224.0, x: 94.0, y: 244.0, g: 1.0, pose: Pose::Air, numero: (0.0, -160.0), dessin: parachute },
        Objet { nom: "Le deltaplane", pluriel: false, l: 238.0, h: 162.0, x: 512.0, y: 456.0, g: 1.0, pose: Pose::Air, numero: (0.0, -100.0), dessin: deltaplane },
        Objet { nom: "L'oiseau mécanique", pluriel: false, l: 214.0, h: 186.0, x: 308.0, y: 628.0, g: 1.0, pose: Pose::Air, numero: (0.0, -80.0), dessin: oiseau },
        Objet { nom: "L'hélicoptère", pluriel: false, l: 206.0, h: 156.0, x: 534.0, y: 640.0, g: 1.0, pose: Pose::Air, numero: (0.0, -80.0), dessin: helicoptere },
        Objet { nom: "Le biplan", pluriel: false, l: 240.0, h: 176.0, x: 264.0, y: 424.0, g: 1.0, pose: Pose::Air, numero: (0.0, -60.0), dessin: biplan },
        Objet { nom: "Le dirigeable", pluriel: false, l: 330.0, h: 252.0, x: 462.0, y: 268.0, g: 1.0, pose: Pose::Air, numero: (0.0, -170.0), dessin: dirigeable },
    ],
    ordre: [9, 4, 8, 5, 6, 7, 3, 2, 1, 0],
    vide: [(0xF8E6D6, 0x9A6252), (0xEDF1FA, 0x77699F)],
    encre: 0x553637, ombre: (0x7A4F5E, 0.3), decor, devant,
};

// ----- Quelques outils de plus -----

/// Beaucoup de petits détails en un seul maillage, posés dans l'ordre.
struct Lot<'a> { p: &'a Plume, v: Vec<Vertex>, i: Vec<u16> }

/// Vrai pour la silhouette et sa lueur, qui n'ont pas besoin des petites pièces.
fn muet(p: &Plume) -> bool { !matches!(p.mode, Mode::Peint(_)) }

/// Dessine un lot de détails ; rien hors des couleurs.
fn lot(p: &Plume, f: impl FnOnce(&mut Lot)) {
    if !muet(p) {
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

    /// Un éventail autour de `m`, dont chaque point a sa couleur.
    fn eventail(&mut self, m: Vec2, q: &[Vec2], f: impl Fn(Vec2) -> Color) {
        self.verse(q.len() * 3);
        let (k, n) = (self.v.len() as u16, q.len() as u16);
        self.sommet(m, f(m));
        for (i, &v) in q.iter().enumerate() { self.sommet(v, f(v)); self.i.extend([k, k + 1 + i as u16, k + 1 + (i as u16 + 1) % n]); }
    }

    /// Une petite forme bombée, en dégradé de haut en bas.
    fn plein(&mut self, q: &[Vec2], haut: Color, bas: Color) {
        self.verse(q.len() * 3);
        let k = self.v.len() as u16; let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        for (i, &v) in q.iter().enumerate() {
            self.sommet(v, nuance(haut, bas, (v.y - lo) / (hi - lo).max(0.01)));
            if i > 1 { self.i.extend([k, k + i as u16 - 1, k + i as u16]); }
        }
    }

    fn poly(&mut self, q: &[(f32, f32)], haut: u32, bas: u32) { self.plein(&poly(q), hex(haut), hex(bas)); }

    fn rond(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) { self.plein(&ellipse(x, y, rx, ry, 0.0, if rx > 5.0 { 14 } else if rx > 2.4 { 10 } else { 7 }), c, c); }

    /// Une lueur ronde, qui s'éteint vers son bord.
    fn halo(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        let m = vec2(x, y);
        self.eventail(m, &ellipse(x, y, rx, ry, 0.0, 18), |v| if v == m { c } else { alpha(c, 0.0) });
    }

    /// Une étoffe tendue entre deux lignes de même longueur, de la couleur `ca` à la couleur `cb`.
    fn etoffe(&mut self, a: &[Vec2], b: &[Vec2], ca: Color, cb: Color) {
        self.verse(a.len() * 6);
        let k = self.v.len() as u16;
        for (i, (&u, &v)) in a.iter().zip(b).enumerate() {
            self.sommet(u, ca);
            self.sommet(v, cb);
            if i > 0 { let j = k + 2 * i as u16; self.i.extend([j - 2, j - 1, j, j - 1, j + 1, j]); }
        }
    }

    /// Un fil dont l'épaisseur va selon `l(k)`, de 0 à son départ à 1 au bout.
    fn fil(&mut self, q: &[Vec2], l: impl Fn(f32) -> f32, c: Color) {
        let n = q.len() - 1;
        let bord = |s: f32| (0..=n).map(|i| q[i] + (q[(i + 1).min(n)] - q[i.saturating_sub(1)]).normalize_or_zero().perp() * l(i as f32 / n as f32) * s).collect::<Vec<_>>();
        self.etoffe(&bord(-0.5), &bord(0.5), c, c);
    }

    /// Un trait de crayon, à l'encre des contours : plusieurs n'en font qu'un seul maillage.
    fn crayon(&mut self, q: &[Vec2], ep: f32) {
        self.verse(q.len() * 6);
        let (d, k) = (self.v.len(), if let Mode::Peint(k) = self.p.mode { k } else { 1.0 });
        self.fil(q, |_| ep, WHITE);
        for v in &mut self.v[d..] { v.color = mix(hex(0xAA9D8F), self.p.encre, k).into(); }
    }

    fn brin(&mut self, a: (f32, f32), b: (f32, f32), ep: f32, c: Color) { self.fil(&[a.into(), b.into()], |_| ep, c); }
}

/// Un mélange de deux couleurs, leur transparence comprise.
fn nuance(a: Color, b: Color, k: f32) -> Color { Color { a: a.a + (b.a - a.a) * k, ..mix(a, b, k) } }

/// Une épaisseur nulle aux deux bouts : un pli, un reflet.
fn fuseau(e: f32) -> impl Fn(f32) -> f32 { move |k| 0.3 + e * (k * PI).sin() }

fn boite(x: f32, y: f32, l: f32, h: f32) -> Vec<Vec2> { poly(&[(x, y), (x + l, y), (x + l, y + h), (x, y + h)]) }

/// Une roue dentée vue de face, d'une seule pièce.
fn engrenage(x: f32, y: f32, r: f32, n: usize, a: f32) -> Vec<Vec2> {
    (0..4 * n).map(|i| vec2(x, y) + Vec2::from_angle(a + (i as f32 + if i % 4 == 0 || i % 4 == 2 { 0.12 } else { -0.12 }) * TAU / (4 * n) as f32) * if i % 4 < 2 { r } else { r * 0.78 }).collect()
}

// ----- Le décor -----

const SOLEIL: Vec2 = vec2(438.0, 438.0);
/// Les nuages, du plus loin au plus proche : côté soleil, cœur, côté nuit.
const LOIN: [u32; 3] = [0xFFE6CC, 0xF7D3DA, 0xD5C6EA];
const MILIEU: [u32; 3] = [0xFFEACB, 0xFBDCDD, 0xC9BCE8];
const PRES: [u32; 3] = [0xFFF1D2, 0xFFE8DF, 0xBFB2E6];

/// Un nuage posé sur la ligne `y` : trois rangs de bouffées en dôme, dorées vers le soleil, lilas de l'autre côté, et leurs
/// volutes ; le pied se fond dans l'air.
fn nuage(l: &mut Lot, (x, y, rx, h, n): (f32, f32, f32, f32, u32), sel: u32, [or, coeur, nuit]: [u32; 3]) {
    let vers = (SOLEIL - vec2(x, y - 0.4 * h)).normalize_or_zero(); let vers = vec2(vers.x * 0.9, -0.62).normalize();
    for k in 0..3 * n {
        let (rang, i, d) = ((k / n) as f32, (k % n) as f32, |s: u32| des(sel * 53 + k, s));
        let u = ((i + 0.5 + 0.5 * (d(1) - 0.5)) / n as f32 * 2.0 - 1.0) * (0.8 + 0.1 * rang); let dome = (1.0 - u * u).sqrt() * (0.7 + 0.42 * d(6));
        let r = (0.17 + 0.17 * dome) * h * (1.18 - 0.16 * rang) * (0.6 + 0.8 * d(2)) + 0.16 * rx / n as f32 * (1.0 + rang);
        let c = vec2(x + u * rx, y - (h * dome - r).max(0.24 * h) * (1.0 - 0.33 * rang));
        let teinte = |v: Vec2| {
            let k = 0.5 + 0.5 * (v - c).dot(vers) / r;
            alpha(if k < 0.5 { mele(nuit, coeur, k * 2.0) } else { mele(coeur, or, k * 2.0 - 1.0) }, ((y - v.y) / (0.5 * h)).clamp(0.0, 1.0))
        };
        l.eventail(c, &ellipse(c.x, c.y, r * 1.06, r * 0.96, d(4), if r > 13.0 { 18 } else { 13 }), teinte);
        if d(5) > 0.35 && r > 9.0 && c.y < y - 0.3 * h {
            let s = vers.x.signum();
            let v: Vec<Vec2> = (0..=12).map(|i| { let k = i as f32 / 12.0; c + Vec2::from_angle(-PI * 0.5 - s * (1.1 - 5.8 * k)) * r * (0.76 - 0.58 * k) }).collect();
            l.fil(&v, |k| 0.5 + 0.1 * r * (k * PI).sin(), alpha(mele(or, 0xFFFFFF, 0.7), 0.9));
        }
    }
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0x92B9E8), (120.0, 0xB3C6EE), (250.0, 0xD5C9EE), (360.0, 0xF3CBDC), (470.0, 0xFFD7C4), (590.0, 0xFFE9CC), (700.0, 0xD9EFE0), (800.0, 0xBFE3E2)]);
    lot(p, |l| {
        for (r, a) in [(420.0, 0.42), (250.0, 0.55), (150.0, 0.7)] { l.halo(SOLEIL.x, SOLEIL.y, r, r, voile(0xFFF0C8, a)); }
        // Les rayons, larges et doux, qui respirent.
        for k in 0..13 {
            let a = k as f32 * TAU / 13.0 + 0.012 * t + 0.1 * (k as f32 * 2.3).sin();
            let (e, g) = (0.055 + 0.05 * des(k, 11), 0.2 + 0.09 * (t * 0.4 + k as f32 * 1.9).sin()); let q = |a: f32, r: f32| SOLEIL + Vec2::from_angle(a) * r;
            l.etoffe(&[q(a - e, 72.0), q(a, 72.0), q(a + e, 72.0)], &[q(a - e, 520.0), q(a, 560.0), q(a + e, 520.0)], voile(0xFFF6DA, g * 1.5), voile(0xFFF6DA, 0.0));
        }
        l.eventail(SOLEIL, &ellipse(SOLEIL.x, SOLEIL.y, 80.0, 80.0, 0.0, 44), |v| mele(0xFFFDF0, 0xFFEBB0, (v.y - SOLEIL.y + 80.0) / 160.0));
        for (x, y, g, e) in [(420.0, 452.0, 190.0, 12.0), (470.0, 474.0, 150.0, 9.0), (396.0, 426.0, 120.0, 6.0), (450.0, 494.0, 210.0, 13.0)] {
            l.fil(&(0..=12).map(|i| { let u = i as f32 / 12.0 - 0.5; vec2(x + g * u + 7.0 * (t * 0.06 + y).sin(), y + 3.0 * (u * 9.0 + y).sin()) }).collect::<Vec<_>>(), fuseau(e), voile(0xFFDCCB, 0.7));
        }
        // Des filets de cirrus, tout en haut.
        for (k, (x, y, g)) in [(60.0f32, 40.0f32, 150.0f32), (250.0, 92.0, 120.0), (330.0, 24.0, 170.0), (560.0, 70.0, 150.0), (610.0, 300.0, 120.0), (150.0, 250.0, 130.0), (240.0, 196.0, 90.0)].into_iter().enumerate() {
            let x = x + 12.0 * (t * 0.05 + k as f32).sin();
            for j in 0..3 {
                let q: Vec<Vec2> = (0..=10).map(|i| { let u = i as f32 / 10.0 - 0.5; vec2(x + g * u * (1.0 - 0.2 * j as f32) + 9.0 * j as f32, y + 7.0 * j as f32 - 16.0 * u + 5.0 * (u * 7.0 + j as f32 + k as f32).sin()) }).collect();
                l.fil(&q, fuseau(6.0 - 1.4 * j as f32), voile(0xFFFFFF, 0.42));
            }
        }
    });
}

/// Tout en bas, entre les nuages, un bout de campagne en damier.
fn campagne(l: &mut Lot, t: f32) {
    let q = |i: f32, j: f32| vec2(352.0 + (i - 8.0) * (17.0 + 2.6 * j) + 5.0 * j, 596.0 + 9.0 * j + 0.75 * j * j + 1.6 * (i * 0.8).sin());
    let voir = |v: Vec2| (1.25 - vec2((v.x - 352.0) / 175.0, (v.y - 634.0) / 48.0).length() * 1.15).clamp(0.0, 1.0);
    for k in 0..96u32 {
        let (i, j) = ((k % 16) as f32, (k / 16) as f32); let c = [0xBFE3BE, 0xF6E3A6, 0xA6D6BC, 0xF3CFA8, 0xD2E8B4, 0xE6D6B0][(des(k, 21) * 5.99) as usize];
        let g = [q(i, j), q(i + 1.0, j), q(i + 1.0, j + 1.0), q(i, j + 1.0)]; l.eventail((g[0] + g[2]) * 0.5, &g, |v| alpha(mele(c, 0xFFE9DC, 0.18), voir(v)));
        if des(k, 22) > 0.55 {
            let m = q(i + 0.5, j + 0.6); let (c, d) = if des(k, 23) > 0.72 { (0xF2A48E, 0xFFF4E4) } else { (0x7DBFA2, 0x6CAE9C) };
            for n in 0..3 { l.plein(&ellipse(m.x - 5.0 + 5.0 * n as f32, m.y - 1.0 + 1.6 * (n % 2) as f32, 2.0, 1.8, 0.0, 6), alpha(hex(c), voir(m)), alpha(hex(d), voir(m))); }
        }
    }
    let r = courbe(&[(236.0, 606.0), (290.0, 618.0), (318.0, 610.0), (352.0, 622.0), (366.0, 638.0), (410.0, 640.0), (452.0, 660.0)]);
    l.fil(&r, |k| 2.0 + 3.6 * k, voile(0xA9DDEC, 0.95)); l.fil(&r, |k| 0.6 + 0.8 * (k * 21.0 + t).sin().abs(), voile(0xFFFFFF, 0.8));
}

/// Une île qui flotte : la roche en pointe, l'herbe qui déborde, un arbre, un hangar rond, un filet d'eau qui tombe.
fn ile(l: &mut Lot, x: f32, y: f32, r: f32, t: f32, sel: u32, piste: bool) {
    let s = (SOLEIL.x - x).signum();
    // Des cailloux qui la suivent.
    for k in 0..4u32 {
        let (a, g) = (des(sel + k, 31), r * (0.05 + 0.05 * des(sel + k, 32)));
        let c = vec2(x + r * (1.6 * a - 0.8), y + r * (0.9 + 0.4 * des(sel + k, 33)) + 2.6 * (t * 0.7 + k as f32 * 1.7).sin());
        l.plein(&poly(&[(c.x - g, c.y - g * 0.4), (c.x + g * 0.2, c.y - g * 0.8), (c.x + g, c.y - g * 0.3), (c.x + g * 0.3, c.y + g), (c.x - g * 0.5, c.y + g * 0.6)]), hex(0xE3BFC6), hex(0xA596CC));
    }
    // La roche : des pans, des bords vers le milieu.
    for k in [0i32, 8, 1, 7, 2, 6, 3, 5, 4] {
        let (u, d) = (k as f32 / 4.0 - 1.0, des(sel * 7 + k as u32, 34)); let (a, b) = ((u - 0.2) * r * 0.93, (u + 0.2) * r * 0.93);
        let h = r * (0.26 + 1.02 * (1.0 - u.abs().powf(1.2)) * (0.72 + 0.4 * d)); let m = u * r * 0.62;
        let k = 0.5 + 0.5 * u * s; let (haut, bas) = (mele(0xB7A4D4, 0xF6CDBE, k), mele(0x8D80BE, 0xC79FBE, k));
        l.plein(&[vec2(x + a, y), vec2(x + b, y), vec2(x + b * 0.86, y + h * 0.5), vec2(x + m, y + h), vec2(x + a * 0.86, y + h * 0.44)], haut, bas);
        let clair = if s > 0.0 { (b, b * 0.86, 0.5) } else { (a, a * 0.86, 0.44) };
        l.plein(&[vec2(x + clair.0, y), vec2(x + clair.1, y + h * clair.2), vec2(x + m, y + h), vec2(x + (a + b) * 0.5 + s * r * 0.05, y + h * 0.3)], voile(0xFFE3C8, 0.5), voile(0xFFD9CC, 0.1));
    }
    // Le filet d'eau, du côté de l'ombre, et sa brume.
    let (fx, chute) = (x - s * r * 0.72, r * 1.5);
    let bord = |d: f32| -> Vec<Vec2> { (0..=6).map(|i| { let k = i as f32 / 6.0; vec2(fx - s * r * 0.14 * (k * 2.0).min(1.0).sqrt() + d * (1.0 + 0.7 * k), y + chute * k) }).collect() };
    for (a, b, c) in [(-0.05, 0.0, 0.9), (0.0, 0.05, 0.75)] {
        let (a, b) = (bord(a * r), bord(b * r));
        for i in 0..6 { l.etoffe(&[a[i], b[i]], &[a[i + 1], b[i + 1]], voile(0xD3F0F8, c * (1.0 - i as f32 / 6.0)), voile(0xD3F0F8, c * (1.0 - (i + 1) as f32 / 6.0))); }
    }
    for k in 0..5 {
        let u = (t * 0.32 + k as f32 / 5.0).fract(); let m = bord(r * 0.03 * ((k % 3) as f32 - 1.0))[(u * 5.99) as usize];
        l.brin((m.x, y + chute * u), (m.x, y + chute * u + r * 0.12), r * 0.018, voile(0xFFFFFF, 0.9 * (1.0 - u) * (u * 8.0).min(1.0)));
    }
    // L'herbe, qui pend en festons.
    for k in 0..11 {
        let u = k as f32 / 5.0 - 1.0;
        l.plein(&ellipse(x + u * r * 0.93, y + r * 0.1 * (1.0 - u * u) + r * 0.02, r * 0.12, r * (0.1 + 0.08 * des(sel + k, 35)), 0.0, 10), hex(0x9BD3B2), hex(0x6FB3A4));
    }
    l.plein(&ellipse(x, y, r * 1.02, r * 0.17, 0.0, 30), hex(0xD9F0C2), hex(0x9AD3AE));
    if piste { for (k, c) in [(1.0, 0xFFF8E6), (0.84, 0xF2B7A4), (0.7, 0xFFF3DE)] { l.plein(&ellipse(x - r * 0.3, y + r * 0.02, r * 0.42 * k, r * 0.085 * k, 0.0, 22), hex(c), hex(c)); } }
    // L'arbre, ses trois boules ; le hangar, son toit de cuivre, sa porte allumée.
    let (ax, o) = (x - s * r * if piste { -0.78 } else { 0.46 }, 0.02 * (t * 0.8 + x).sin());
    l.poly(&[(ax - r * 0.03, y), (ax - r * 0.02, y - r * 0.34), (ax + r * 0.02, y - r * 0.34), (ax + r * 0.035, y)], 0xC99A94, 0xA47C94);
    for (dx, dy, g) in [(-0.12, 0.36, 0.13), (0.13, 0.38, 0.14), (0.0, 0.5, 0.17)] {
        let c = vec2(ax + r * (dx + o * dy * 4.0), y - r * dy);
        l.eventail(c, &ellipse(c.x, c.y, r * g, r * g * 0.95, 0.0, 16), |v| { let k = 0.5 + 0.35 * s * (v.x - c.x) / (r * g) - 0.35 * (v.y - c.y) / (r * g); mele(0x78B8AE, 0xDDF2BA, k) });
    }
    let (hx, g) = (x + r * if piste { 0.42 } else { 0.26 }, r * 0.3);
    let arc = |k: f32, dx: f32| -> Vec<Vec2> { std::iter::once(vec2(hx + dx + g * k, y + r * 0.04)).chain((0..=10).map(|i| { let a = PI * i as f32 / 10.0; vec2(hx + dx + g * k * a.cos(), y - g * 0.34 - g * k * a.sin()) })).chain([vec2(hx + dx - g * k, y + r * 0.04)]).collect() };
    l.plein(&arc(1.0, -s * g * 0.5), hex(0xE9AE98), hex(0xB98AA4)); l.plein(&arc(1.0, 0.0), hex(0xF7C6A4), hex(0xD99E94));
    l.plein(&arc(0.84, 0.0), hex(0xFFF6E6), hex(0xF1DAD6)); l.plein(&arc(0.56, 0.0), hex(0xFFE7A8), hex(0xF7BC8E));
    l.brin((hx, y - g * 0.9), (hx, y + r * 0.04), r * 0.016, hex(0xE2A184)); l.brin((hx, y - g * 1.3), (hx, y - g * 1.75), r * 0.018, hex(0xB98AA4));
    let f = 0.05 * (t * 2.0 + x).sin(); l.poly(&[(hx, y - g * 1.75), (hx + g * 0.5, y - g * (1.62 + f)), (hx, y - g * 1.45)], 0xF29C98, 0xE58A92);
}

/// Le plancher : `u` le long de l'embarcadère, `v` de son bord du fond (0) à son bord de devant (1).
fn planche(u: f32, v: f32) -> Vec2 { vec2(-12.0 + 446.0 * u + v * (46.0 * u - 4.0), 672.0 + 96.0 * v) }

/// L'embarcadère de bois et de cuivre, son garde-corps, son mât et ses lampions.
fn embarcadere(p: &Plume, t: f32) {
    let uni = |l: &mut Lot, q: &[Vec2], c: u32| l.plein(q, hex(c), hex(c));
    lot(p, |l| {
        // Les jambes de force, sous le plancher.
        for x in [70.0f32, 230.0, 390.0] { l.poly(&[(x, 780.0), (x + 26.0, 780.0), (x - 30.0, 830.0), (x - 56.0, 830.0)], 0xB98299, 0x9C7296); }
        uni(l, &[planche(0.0, 0.0), planche(1.0, 0.0), planche(1.0, 1.0), planche(0.0, 1.0)], 0xB58496);
        for k in 0..27u32 {
            let (a, b, d) = (k as f32 / 27.0, (k as f32 + 0.93) / 27.0, des(k, 41)); let (h, c) = (mele(0xF7D3B0, 0xE9BC9E, d), mele(0xEBC0A0, 0xD6A290, d));
            l.plein(&[planche(a, 0.0), planche(b, 0.0), planche(b, 1.0), planche(a, 1.0)], h, c);
            // Une veine, un nœud, deux clous.
            let m = |u: f32, v: f32| planche(a + (b - a) * u, v); l.fil(&[m(0.4, 0.1 + 0.3 * d), m(0.55, 0.3 + 0.3 * d), m(0.42, 0.5 + 0.4 * d)], fuseau(1.2), voile(0xB47C78, 0.4));
            for v in [0.06, 0.94] { let c = m(0.5, v); l.rond(c.x, c.y, 1.5, 1.1, hex(0xB26F5E)); }
        }
        // Le jour rase le bout, l'ombre garde le coin.
        l.halo(430.0, 690.0, 190.0, 70.0, voile(0xFFF3CC, 0.55));
        l.eventail(vec2(-10.0, 770.0), &[vec2(-10.0, 672.0), vec2(200.0, 672.0), vec2(260.0, 768.0), vec2(-10.0, 768.0)], |v| voile(0x8E6CA8, if v.x < 0.0 { 0.3 } else { 0.0 }));
        // Le bandeau de cuivre, ses rivets, ses roues et ses vis gravées.
        l.plein(&[planche(0.0, 1.0), planche(1.0, 1.0), vec2(470.0, 794.0), vec2(-16.0, 794.0)], hex(0xEFA98A), hex(0xC27C78));
        l.plein(&[planche(1.0, 0.0), planche(1.0, 1.0), vec2(470.0, 794.0), vec2(432.0, 692.0)], hex(0xFFD3AE), hex(0xE09A88));
        l.fil(&[planche(0.0, 1.0), planche(1.0, 1.0), planche(1.0, 0.0)], |_| 4.0, hex(0xFFDDB8));
        for k in 0..9 {
            let x = 26.0 + 53.0 * k as f32;
            if k % 2 == 0 {
                l.eventail(vec2(x, 782.0), &engrenage(x, 782.0, 8.6, 8, 0.3 * k as f32), |_| hex(0xB46C6C)); l.rond(x, 782.0, 3.0, 3.0, hex(0xEFA98A));
            } else {
                l.rond(x, 782.0, 4.6, 4.6, hex(0xFFD0AC)); l.brin((x - 3.0, 784.0), (x + 3.0, 780.0), 1.5, hex(0xB46C6C));
            }
            l.rond(x + 26.5, 782.0, 1.7, 1.7, hex(0xFFD9B8));
        }
        // Le garde-corps du fond : des poteaux à boule, une corde qui pend.
        let tete = |k: usize| planche(0.05 + 0.19 * k as f32, 0.02) - vec2(0.0, 40.0);
        for k in 0..5 {
            let (a, b) = (tete(k), tete(k + 1));
            for d in [0.0, 17.0] {
                let q: Vec<Vec2> = (0..=8).map(|i| { let u = i as f32 / 8.0; a.lerp(b, u) + vec2(0.0, 6.0 + d + 26.0 * u * (1.0 - u)) }).collect();
                l.fil(&q, |_| 3.0, hex(0xF6E0C4)); l.fil(&q, |_| 1.0, hex(0xD3A79A));
            }
        }
        for k in 0..6 {
            let a = tete(k); l.plein(&boite(a.x - 3.6, a.y, 7.2, 42.0), hex(0xE9B498), hex(0xB88394)); l.plein(&boite(a.x - 3.6, a.y, 2.4, 42.0), hex(0xFFDDBE), hex(0xD9A598));
            l.rond(a.x, a.y - 3.0, 5.6, 5.6, hex(0xE79A78)); l.rond(a.x - 1.4, a.y - 4.6, 2.2, 2.0, hex(0xFFE9CC));
        }
        // Le mât du bout, sa crosse, et la guirlande de lampions.
        let m = planche(0.99, 0.12);
        l.plein(&boite(m.x - 4.0, 560.0, 8.0, m.y - 560.0), hex(0xEDB499), hex(0xB07C94)); l.plein(&boite(m.x + 1.0, 560.0, 3.0, m.y - 560.0), hex(0xFFE2C2), hex(0xDDA99C));
        l.poly(&[(m.x - 8.0, m.y + 3.0), (m.x - 5.0, m.y - 10.0), (m.x + 5.0, m.y - 10.0), (m.x + 8.0, m.y + 3.0)], 0xF2AE8C, 0xC07A78);
        l.rond(m.x, 556.0, 6.0, 6.0, hex(0xE79A78)); l.rond(m.x - 1.6, 554.4, 2.2, 2.0, hex(0xFFE9CC));
        let corde = |u: f32| vec2(m.x, 566.0).lerp(vec2(-10.0, 548.0), u) + vec2(0.0, 4.0 * (70.0 + 3.0 * (t * 0.6).sin()) * u * (1.0 - u));
        l.fil(&(0..=22).map(|i| corde(i as f32 / 22.0)).collect::<Vec<_>>(), |_| 1.8, hex(0xC99A98));
        for k in 0..11 {
            let c = corde((k as f32 + 0.8) / 11.6); let (x, y) = (c.x + 1.6 * (t * 1.1 + k as f32).sin(), c.y + 12.0);
            let (a, b) = [(0xFFE6A8, 0xF9B97E), (0xFFC9BC, 0xEE938E), (0xD6F0DC, 0x92CDB8), (0xF3E3FA, 0xBBA8E0)][k % 4];
            l.halo(x, y, 20.0, 20.0, voile(a, 0.5 + 0.12 * (t * 1.3 + k as f32 * 2.0).sin())); l.brin((c.x, c.y), (x, y - 7.0), 1.2, hex(0xC99A98));
            l.plein(&ellipse(x, y, 7.4, 8.4, 0.0, 14), hex(a), hex(b));
            for d in [-2.6, 2.6] { l.fil(&[vec2(x + d * 0.4, y - 8.0), vec2(x + d, y), vec2(x + d * 0.4, y + 8.0)], |_| 0.8, voile(0xFFFFFF, 0.6)); }
            l.plein(&boite(x - 3.4, y - 9.4, 6.8, 2.4), hex(0xC08080), hex(0xC08080)); l.plein(&boite(x - 3.0, y + 7.2, 6.0, 2.0), hex(0xC08080), hex(0xC08080));
        }
    });
}

/// Des oiseaux minuscules, au loin.
fn oiseaux(l: &mut Lot, t: f32) {
    for k in 0..9u32 {
        let (g, x, y) = (0.7 + 0.5 * des(k, 51), [212.0, 236.0, 252.0, 604.0, 624.0, 26.0, 190.0, 470.0, 420.0][k as usize], [226.0, 214.0, 232.0, 278.0, 290.0, 456.0, 452.0, 282.0, 300.0][k as usize]);
        let (x, y) = (x + 9.0 * (t * 0.17 + k as f32).sin(), y + 3.0 * (t * 0.4 + k as f32 * 1.4).sin()); let b = 2.4 * (t * 3.4 + k as f32 * 1.3).sin();
        l.fil(&courbe(&[(x - 7.0 * g, y - 1.0 - b), (x - 3.0 * g, y - 3.0 * g - 0.4 * b), (x, y), (x + 3.0 * g, y - 3.0 * g - 0.4 * b), (x + 7.0 * g, y - 1.0 - b)]), fuseau(1.7), voile(0x8C78B4, 0.75));
    }
}

/// La surprise : cinq petits avions en patrouille, et leurs cinq rubans. `a` : le chemin parcouru, de 0 à 1.
fn patrouille(l: &mut Lot, t: f32, a: f32) {
    let voie = courbe(&[(712.0, 618.0), (610.0, 664.0), (500.0, 658.0), (432.0, 596.0), (424.0, 508.0), (386.0, 446.0), (300.0, 430.0), (204.0, 434.0), (152.0, 376.0), (160.0, 290.0), (208.0, 214.0), (234.0, 136.0), (238.0, 60.0)]);
    let m = voie.len() - 1; let sur = |k: f32| { let k = k.clamp(0.0, 0.999) * m as f32; voie[k as usize].lerp(voie[k as usize + 1], k.fract()) };
    let cap = |k: f32| (sur(k + 0.02) - sur(k - 0.02)).normalize_or_zero();
    for (j, (c, d)) in [(0xF98FA4u32, 0xFFC3CC), (0xFFB27C, 0xFFDDB8), (0xFFDC7C, 0xFFF3C4), (0x86D8BC, 0xC9F3DE), (0x92B4F0, 0xCDDEFC)].into_iter().enumerate() {
        let (e, retard) = (j as f32 - 2.0, 0.022 * (j as f32 - 2.0).abs()); let fin = a - retard - 0.012;
        if fin > 0.02 {
            let bord = |s: f32| (0..=60).map(|i| {
                let u = i as f32 / 60.0; let calme = ((1.0 - u) * 9.0).min(1.0);
                sur(fin * u) + cap(fin * u).perp() * (e * 11.5 + calme * 3.4 * (u * 26.0 - t * 1.1 + 0.55 * e).sin() + s * calme.max(0.3) * (4.6 + 0.9 * (u * 17.0 - t * 0.8 + e).sin()))
            }).collect::<Vec<_>>();
            l.etoffe(&bord(-1.0), &bord(1.0), voile(c, 0.9), voile(d, 0.9));
        }
        // L'avion, vu de dessus.
        let (u, o) = (cap(a - retard), sur(a - retard) + cap(a - retard).perp() * e * 13.0 + vec2(1.4 * (t * 1.3 + e).sin(), 1.8 * (t * 1.7 + 2.0 * e).sin()));
        let q = |p: &[(f32, f32)]| p.iter().map(|&(x, y)| o + u * x + u.perp() * y).collect::<Vec<_>>();
        l.plein(&q(&[(3.0, -11.0), (5.0, -10.0), (6.4, 0.0), (5.0, 10.0), (3.0, 11.0), (0.0, 0.0)]), hex(c), hex(c));
        l.plein(&q(&[(-8.6, -4.6), (-6.4, 0.0), (-8.6, 4.6), (-10.4, 0.0)]), hex(c), hex(c));
        l.plein(&q(&[(12.0, 0.0), (9.0, 2.2), (0.0, 2.2), (-10.0, 0.9), (-10.0, -0.9), (0.0, -2.2), (9.0, -2.2)]), hex(0xFFFDF4), hex(0xF3E2E2)); let v = q(&[(3.0, 0.0), (12.6, 0.0)]);
        l.rond(v[0].x, v[0].y, 1.7, 1.7, hex(0x7C6C9C)); l.rond(v[1].x, v[1].y, 4.2, 4.2, voile(0xFFFFFF, 0.5));
    }
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    ciel(p, t);
    // Un étage de nuages : (x, pied, demi-largeur, hauteur, bouffées par rang), qui glisse de `a`.
    let etage = |l: &mut Lot, c: &[(f32, f32, f32, f32, u32)], a: f32, sel: u32, teintes| for (k, &(x, y, rx, h, n)) in c.iter().enumerate() { nuage(l, (x + a * (t * 0.05 + (sel + k as u32) as f32).sin(), y, rx, h, n), sel + k as u32, teintes); };
    lot(p, |l| etage(l, &[(70.0, 250.0, 100.0, 54.0, 6), (610.0, 344.0, 90.0, 92.0, 6), (384.0, 318.0, 100.0, 46.0, 6), (240.0, 500.0, 120.0, 76.0, 7), (606.0, 500.0, 90.0, 70.0, 6)], 8.0, 0, LOIN));
    lot(p, |l| campagne(l, t));
    lot(p, |l| {
        etage(l, &[(0.0, 312.0, 74.0, 92.0, 6), (150.0, 578.0, 110.0, 88.0, 7), (566.0, 616.0, 120.0, 92.0, 8), (650.0, 236.0, 66.0, 74.0, 5)], 11.0, 20, MILIEU);
        oiseaux(l, t);
        ile(l, 72.0, 332.0 + 3.0 * (t * 0.5).sin(), 62.0, t, 3, false);
        etage(l, &[(44.0, 446.0, 90.0, 54.0, 6), (500.0, 704.0, 110.0, 66.0, 7), (240.0, 700.0, 150.0, 52.0, 7)], 13.0, 30, PRES);
    });
    // La patrouille prend six secondes pour traverser tout le ciel.
    if e.surprise() > 0.0 {
        let k = e.depuis.iter().copied().fold(f32::MAX, f32::min);
        lot(p, |l| patrouille(l, t, if e.calme { 1.0 } else { sort(part(k, 0.5, 6.0)) }));
    }
    lot(p, |l| ile(l, 566.0, 716.0 + 2.4 * (t * 0.44 + 2.0).sin(), 78.0, t, 11, true));
    embarcadere(p, t);
}

fn devant(p: &Plume, e: &Etat) {
    let g = |a: f32, f: f32| a * (e.heure() * 0.05 + f).sin();
    lot(p, |l| for (k, (x, rx, h, n)) in [(612.0f32, 104.0f32, 62.0f32, 7u32), (476.0, 90.0, 42.0, 6), (16.0, 74.0, 38.0, 5)].into_iter().enumerate() { nuage(l, (x + g(9.0, k as f32), 820.0, rx, h, n), 61 + k as u32, PRES); });
}

// ----- Les objets -----

/// Une barre ronde et droite, d'épaisseur `ep` sans son trait.
fn barre(p: &Plume, a: (f32, f32), b: (f32, f32), ep: f32, c: u32, d: u32) { membre(p, &poly(&[a, b]), |_| ep + p.ep, hex(c), hex(d)); }

/// Un contour aux coins francs : des courbes mises bout à bout.
fn bords(c: &[&[(f32, f32)]]) -> Vec<Vec2> {
    let mut o: Vec<Vec2> = c.iter().flat_map(|c| { let q = courbe(c); epure(&q, 0.12).into_iter().map(|i| q[i]).collect::<Vec<_>>() }).collect();
    o.dedup_by(|a, b| a.distance(*b) < 0.2);
    if o[0].distance(o[o.len() - 1]) < 0.2 { o.pop(); }
    o
}

/// Un polygone aux coins rabotés, pour que son trait et sa lueur ne partent pas en pointe.
fn doux(p: &[(f32, f32)], r: f32) -> Vec<Vec2> {
    let n = p.len(); let at = |i: usize| vec2(p[i % n].0, p[i % n].1);
    (0..n).flat_map(|i| {
        let (a, b, c) = (at(i + n - 1), at(i), at(i + 1)); let vers = |v: Vec2| b + (v - b) * (r / v.distance(b)).min(0.45);
        [vers(a), (vers(a) + vers(c) + b * 2.0) * 0.25, vers(c)]
    }).collect()
}

/// Bouche un jour de la silhouette, qui n'y ferait que des miettes de tirets ; la lueur, elle, suit chaque pièce.
fn comble(p: &Plume, pts: &[(f32, f32)]) { if matches!(p.mode, Mode::Aplat(_) | Mode::Contour { tirets: true, .. }) { p.forme(&poly(pts), WHITE, WHITE); } }

/// Un verre rond : son dégradé, son croissant de jour, et un reflet en biais dont le milieu est en `d` (de -1 à 1).
fn verre(p: &Plume, x: f32, y: f32, rx: f32, ry: f32, d: f32, haut: Color, bas: Color) {
    lot(p, |l| {
        l.plein(&ellipse(x, y, rx, ry, 0.0, 24), haut, bas);
        let corde = |d: f32| { let (d, u) = (d.clamp(-0.98, 0.98), Vec2::from_angle(0.5)); let w = u.perp() * (1.0 - d * d).sqrt() * 0.96; [u * d - w, u * d + w].map(|v| vec2(x + v.x * rx, y + v.y * ry)) };
        for (a, b, f) in [(-0.2, 0.12, 0.62), (0.22, 0.32, 0.5)] {
            let q: Vec<[Vec2; 2]> = (0..=4).map(|i| corde(d + a + (b - a) * i as f32 / 4.0)).collect();
            l.etoffe(&q.iter().map(|q| q[0]).collect::<Vec<_>>(), &q.iter().map(|q| q[1]).collect::<Vec<_>>(), voile(0xFFFFFF, f), voile(0xFFFFFF, f * 0.5));
        }
        l.fil(&(0..=8).map(|i| { let v = Vec2::from_angle(0.5 + 0.2 * i as f32); vec2(x + v.x * rx * 0.78, y + v.y * ry * 0.78) }).collect::<Vec<_>>(), fuseau(rx * 0.12), voile(0xFFFFFF, 0.6));
    });
}

/// Où passe le reflet d'un verre : au repos, puis d'un bord à l'autre de temps en temps.
fn passage(vie: Option<f32>, per: f32, phase: f32) -> f32 {
    vie.map_or(-0.36, |t| { let k = ((t + phase) / per).fract() * per / 1.8; if k < 1.0 { -0.36 + 2.4 * k } else { (-2.4 + 2.04 * ((k - 1.0) * 1.8 / (per - 1.8) * 2.4).min(1.0)).min(-0.36) } })
}

/// Une petite tête d'animal, de rayon 20, le museau tourné vers `v` : 0 lapin, 1 ours, 2 panda, 3 hamster, 4 chat.
fn frimousse(p: &Plume, genre: usize, v: f32, vie: Option<f32>) {
    let (c, d) = [(0xFFFDF8, 0xEBDDE4), (0xE3AE80, 0xB97F5E), (0xFFFFFF, 0xE8E1EA), (0xFBD29A, 0xE8A66C), (0xB9C0DE, 0x8590BC)][genre];
    let (a, b, q) = (hex(c), hex(d), p.trait_de(p.ep * 0.72)); let nuit = [hex(0x6A4B56), hex(0x4C343F)];
    for s in [-1.0f32, 1.0] {
        match genre {
            0 => {}
            4 => { q.forme(&doux(&[(s * 5.0, -14.0), (s * 17.0, -27.0), (s * 19.6, -5.0)], 3.0), a, b); q.plein(&poly(&[(s * 9.0, -14.0), (s * 15.4, -21.0), (s * 17.0, -10.0)]), hex(0xF9B8B4), hex(0xF9B8B4)); }
            _ => {
                let (x, y, r) = if genre == 3 { (s * 13.6, -16.6, 6.2) } else { (s * 15.0, -14.0, 7.6) };
                q.forme(&ellipse(x, y, r, r, 0.0, 16), if genre == 2 { nuit[0] } else { a }, if genre == 2 { nuit[1] } else { b });
                if genre != 2 { q.rond(x, y, r * 0.5, hex(0xF9B8AC)); }
            }
        }
    }
    if genre == 3 { q.forme(&lisse(&symetrie(&[(0.0, 18.0), (13.0, 17.0), (24.0, 9.0), (21.0, -5.0), (12.0, -16.6), (0.0, -19.0)])), a, b); } else { q.forme(&ellipse(0.0, 0.0, 21.0, 18.4, 0.0, 28), a, b); }
    lot(&q, |l| {
        for s in [-1.0f32, 1.0] {
            if genre == 3 { l.plein(&ellipse(s * 13.0, 7.6, 8.6, 7.6, 0.0, 14), hex(0xFFF6E6), hex(0xFBE3CC)); }
            if genre == 2 { l.plein(&ellipse(s * 8.6 + v * 4.0, -1.2, 5.4, 6.4, s * 0.5, 14), nuit[0], nuit[1]); }
            if genre == 4 { for k in 0..2 { l.brin((s * 15.0, -1.0 + 5.0 * k as f32), (s * 19.6, -2.0 + 6.0 * k as f32), 1.6, hex(0x6B76A6)); } }
            l.rond(s * 13.0 + v * 3.4, 5.4, 4.0, 2.8, voile(0xFF9C98, 0.75));
        }
        l.plein(&ellipse(v * 5.4, 6.4, if genre == 3 { 9.4 } else { 7.8 }, 6.0, 0.0, 16), hex(0xFFFAF2), hex(0xFBEBDD));
        l.plein(&ellipse(v * 6.4, 2.8, 2.9, 2.1, 0.0, 10), hex(if genre % 3 == 0 || genre == 4 { 0xEF8A8A } else { 0x5A3C44 }), hex(if genre % 3 == 0 || genre == 4 { 0xD96C78 } else { 0x4A2F38 }));
    });
    if genre == 2 { for s in [-1.0f32, 1.0] { q.rond(s * 8.2 + v * 4.0, -1.4, 3.0, WHITE); } }
    yeux(&q, v * 4.0, -1.4, 8.2, if genre == 2 { 2.2 } else { 2.9 }, vie, 3.7);
    lot(&q, |l| for s in [-1.0f32, 1.0] { l.crayon(&(0..=6).map(|i| { let a = PI * i as f32 / 6.0; vec2(v * 6.3 + s * 2.1 + 2.2 * a.cos(), 6.8 + 2.6 * a.sin()) }).collect::<Vec<_>>(), 1.8); });
}

/// Un cuir : clair en haut, sombre en bas.
const CUIR: (u32, u32) = (0xD9986A, 0x94563F);
const LAITON: (u32, u32) = (0xFFE7A6, 0xDB9C50);
const CUIVRE: (u32, u32) = (0xFBC39A, 0xC2714F);
const BORDEAUX: (u32, u32) = (0xE07F86, 0xA2475C);
const CREME: (u32, u32) = (0xFFFAEC, 0xF1D9C2);
const MENTHE: (u32, u32) = (0xB4EBD6, 0x5DB3A6);

fn cousu(p: &Plume, q: &[Vec2], c: Color) {
    lot(p, |l| for w in q.windows(2).step_by(2) { l.fil(w, |_| 1.7, c); });
}

fn jumelles(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(3.6);
    // La courroie, qui traîne des deux côtés.
    let b = 1.6 * onde(vie, 3.4, 0.0);
    for c in [&[(-36.0, -62.0), (-52.0, -62.0 + b), (-62.0, -42.0), (-60.0, -14.0), (-42.0, -5.0), (-20.0, -6.0)], &[(38.0, -62.0), (54.0, -62.0 - b), (62.0, -44.0), (61.0, -16.0), (48.0, -5.0), (20.0, -6.0)]] {
        membre(&q, &courbe(c), |_| 10.5, hex(CUIR.0), hex(CUIR.1));
        cousu(p, &courbe(c), voile(0xFFE3BC, 0.85));
    }
    q.trait_de(2.8).forme(&arrondi(54.0, -40.0, 15.0, 12.0, 3.0), hex(LAITON.0), hex(LAITON.1));
    for s in [-1.0f32, 1.0] { comble(p, &[(s * 34.0, -62.0), (s * 53.0, -61.0), (s * 62.0, -42.0), (s * 60.0, -15.0), (s * 40.0, -6.0)]); }
    // Les deux tubes, des œilletons aux objectifs.
    for (ex, x) in [(-17.0f32, -29.0f32), (18.0, 30.0)] {
        let s = x.signum();
        p.forme(&bords(&[&[(ex - 12.0, -82.0), (ex - 13.0 - 1.5 * (1.0 - s), -62.0), (x - 25.0, -36.0)], &[(x + 25.0, -36.0), (ex + 13.0 + 1.5 * (1.0 + s), -62.0), (ex + 12.0, -82.0)]]), hex(0xB4606C), hex(0x70384C));
        lot(p, |l| {
            l.etoffe(&courbe(&[(ex - 7.0, -74.0), (ex - 9.0, -60.0), (x - 18.0, -44.0)]), &courbe(&[(ex - 2.0, -74.0), (ex - 3.0, -60.0), (x - 10.0, -46.0)]), voile(0xFFD9CC, 0.6), voile(0xFFD9CC, 0.15));
            for k in 0..10u32 { l.rond(ex + (x - ex) * 0.4 + 18.0 * des(k, 71) - 6.0, -72.0 + 26.0 * des(k, 72), 0.9, 0.9, voile(0x4E2436, 0.6)); }
        });
        q.forme(&doux(&[(ex - 14.5, -75.0), (ex - 13.0, -84.0), (ex + 13.0, -84.0), (ex + 14.5, -75.0)], 3.0), hex(LAITON.0), hex(LAITON.1));
        q.forme(&ellipse(ex, -85.0, 12.0, 5.4, 0.0, 20), hex(0x7C4658), hex(0x4E2A3C)); p.plein(&ellipse(ex, -85.4, 7.0, 2.8, 0.0, 14), hex(0xA7D8E8), hex(0x7DA6CC));
    }
    // Le pont et la molette.
    q.forme(&arrondi(-12.0, -72.0, 25.0, 20.0, 4.0), hex(LAITON.0), hex(LAITON.1)); q.forme(&arrondi(-6.5, -80.0 + 0.8 * onde(vie, 5.0, 0.0), 14.0, 14.0, 4.0), hex(CUIVRE.0), hex(CUIVRE.1));
    lot(p, |l| { for k in 0..4 { let x = -3.6 + 2.7 * k as f32 + 0.9 * onde(vie, 5.0, 0.0); l.brin((x, -76.0), (x, -69.0), 1.1, voile(0x7A3F38, 0.7)); } l.rond(0.4, -58.0, 2.6, 2.6, hex(0xB8743C)); });
    for (k, x) in [-29.0f32, 30.0].into_iter().enumerate() {
        p.forme(&ellipse(x, -29.0, 28.5, 28.5, 0.0, 34), hex(LAITON.0), hex(LAITON.1));
        lot(p, |l| { for j in 0..8 { let v = Vec2::from_angle(j as f32 * TAU / 8.0 + 0.4) * 24.8; l.rond(x + v.x, -29.0 + v.y, 1.4, 1.4, hex(0xB8743C)); } l.fil(&(0..=8).map(|i| vec2(x, -29.0) + Vec2::from_angle(-2.9 + 0.16 * i as f32) * 25.0).collect::<Vec<_>>(), fuseau(3.0), voile(0xFFFFFF, 0.9)); });
        q.forme(&ellipse(x, -29.0, 20.6, 20.6, 0.0, 28), hex(0x4E6FA8), hex(0x3E5088));
        verre(p, x, -29.0, 18.8, 18.8, passage(vie, 5.2, -0.35 * k as f32), hex(0x9FE0F2), hex(0x6C86CE));
        // Un nuage et le soleil s'y reflètent.
        lot(p, |l| { l.rond(x + 7.0, -21.0, 4.6, 4.6, voile(0xFFF1BE, 0.95)); for (dx, dy, r) in [(-9.0, 9.0, 4.0), (-4.0, 7.6, 5.0), (1.4, 9.4, 4.0)] { l.rond(x + dx, -29.0 + dy, r, r * 0.8, voile(0xFFFFFF, 0.75)); } });
    }
}

fn valise(p: &Plume, vie: Option<f32>) {
    let (q, k) = (p.trait_de(3.4), geste(vie, 6.2, 3.2, 0.0)); let couvercle = p.plie(vec2(60.0, -60.0), 0.15 * k, 1.0, 1.0);
    // Le dedans, et deux yeux qui guettent.
    p.forme(&doux(&[(-66.0, -84.0), (58.0, -84.0), (72.0, -56.0), (-66.0, -50.0)], 5.0), hex(0x7A4552), hex(0x5A2F40));
    if k > 0.35 { let o = ((k - 0.35) * 3.0).min(1.0); yeux(&p.va(-22.0, -65.5 - 4.0 * k).plie(Vec2::ZERO, 0.0, 1.0, o), 0.0, 0.0, 6.4, 3.0, vie, 2.9); p.rond(-25.4, -66.6 - 4.0 * k, 1.0, WHITE); }
    // Le côté, la face, ses coins de laiton.
    let (cuir, nuit) = (hex(0xEDB07C), hex(0xB87150)); p.forme(&doux(&[(54.0, -62.0), (74.0, -70.0), (76.0, -12.0), (56.0, -1.0)], 5.0), hex(0xB06A50), hex(0x84483E));
    p.forme(&arrondi4(-74.0, -62.0, 134.0, 62.0, [4.0, 4.0, 9.0, 9.0]), cuir, nuit);
    cousu(p, &(0..=40).map(|i| vec2(-68.0 + 3.05 * i as f32, -5.6)).collect::<Vec<_>>(), voile(0xFFE8C4, 0.8));
    p.plein(&poly(&[(-70.0, -58.0), (56.0, -58.0), (56.0, -52.0), (-70.0, -52.0)]), voile(0x7A3F38, 0.32), voile(0x7A3F38, 0.0));
    for (x, s) in [(-74.0f32, 1.0f32), (60.0, -1.0)] {
        q.trait_de(2.8).forme(&bords(&[&[(x, -20.0), (x + s * 9.0, -19.0), (x + s * 18.0, -9.0), (x + s * 19.0, 0.0)], &[(x + s * 19.0, 0.0), (x + s * 8.0, 0.0), (x + s * 2.4, -3.0), (x, -9.0), (x, -20.0)]]), hex(LAITON.0), hex(LAITON.1));
        p.rond(x + s * 7.0, -7.6, 1.8, hex(0xB8743C));
    }
    // Les étiquettes des voyages : un ballon au soleil, une montagne, une étoile.
    lot(p, |l| {
        l.rond(-7.0, -31.0, 20.4, 20.4, hex(0xFFFBEF)); l.plein(&ellipse(-7.0, -31.0, 17.4, 17.4, 0.0, 24), hex(0x9CCBF0), hex(0xE7F3E8));
        l.rond(1.4, -37.0, 5.0, 5.0, hex(0xFFE39A)); l.plein(&ellipse(-11.0, -34.0, 7.4, 8.4, 0.0, 16), hex(0xF79A92), hex(0xE07078));
        l.plein(&ellipse(-11.0, -34.0, 2.8, 8.4, 0.0, 12), hex(0xFFF6E2), hex(0xFFE4C8)); l.poly(&[(-13.4, -22.6), (-8.6, -22.6), (-9.2, -18.6), (-12.8, -18.6)], 0xC98A5E, 0xA86A4C);
        for (x, y, r) in [(-20.0, -19.0, 3.6), (-1.0, -17.6, 5.0), (4.6, -19.4, 3.8)] { l.rond(x, y, r, r * 0.7, WHITE); }
    });
    let e = p.plie(vec2(-59.0, -36.0), -0.16, 1.0, 1.0);
    lot(&e, |l| {
        l.poly(&[(-70.0, -47.0), (-48.5, -47.0), (-48.5, -25.0), (-70.0, -25.0)], 0xFFFBEF, 0xF4E4D4);
        l.poly(&[(-68.0, -45.0), (-50.5, -45.0), (-50.5, -27.0), (-68.0, -27.0)], 0xFBD0BC, 0xFFEBC4);
        l.poly(&[(-68.0, -27.0), (-61.0, -39.0), (-54.0, -27.0)], 0x8E86C4, 0xA9A0D6); l.poly(&[(-60.0, -27.0), (-55.0, -34.0), (-50.5, -27.0)], 0x7DBFA8, 0x68AD9E);
    });
    lot(p, |l| { let q = etoile(46.5, -36.0, 10.0, 0.52, 5, 0.2); l.eventail(vec2(46.5, -36.0), &etoile(46.5, -36.0, 13.0, 0.56, 5, 0.2), |_| hex(0xFFFBEF)); l.eventail(vec2(46.5, -36.0), &q, |v| mele(0x8FDCC8, 0x55AFA6, (v.y + 46.0) / 20.0)); });
    // Le couvercle, sa poignée, ses courroies.
    let c = &couvercle; let poignee = courbe(&[(-26.0, -90.0), (-24.0, -107.0), (-10.0, -114.0), (12.0, -114.0), (26.0, -107.0), (28.0, -90.0)]);
    membre(&c.trait_de(3.6), &poignee, |_| 12.0, hex(CUIR.0), hex(CUIR.0));
    cousu(c, &poignee, voile(0xFFE8C4, 0.8)); c.forme(&doux(&[(-72.0, -82.0), (-54.0, -95.0), (74.0, -95.0), (76.0, -70.0), (58.0, -62.0)], 6.0), hex(0xD89468), hex(0xA2604A));
    c.forme(&arrondi4(-76.0, -87.0, 138.0, 27.0, [10.0, 10.0, 4.0, 4.0]), hex(0xFAC48E), hex(0xCF8A5E));
    c.ligne(&poly(&[(-62.0, -80.0), (-50.0, -80.0)]), 4.0, voile(0xFFFFFF, 0.65)); c.ligne(&poly(&[(-42.0, -80.0), (-39.0, -80.0)]), 4.0, voile(0xFFFFFF, 0.6));
    for x in [-37.0f32, 26.0] {
        q.forme(&poly(&[(x - 6.5, -58.0), (x + 6.5, -58.0), (x + 6.5, 0.0), (x - 6.5, 0.0)]), hex(0x9A4F56), hex(0x74384A));
        c.trait_de(3.4).forme(&doux(&[(x - 6.5, -87.0), (x + 6.5, -87.0), (x + 6.5, -49.0), (x, -43.0), (x - 6.5, -49.0)], 2.0), hex(0xBC626A), hex(0x8E4454));
        c.trait_de(2.8).forme(&arrondi(x - 9.5, -68.0, 19.0, 14.0, 3.0), hex(LAITON.0), hex(LAITON.1));
        c.trait_de(2.0).forme(&arrondi(x - 4.6, -64.4, 9.2, 7.0, 1.6), hex(0xBC626A), hex(0x9A4F56)); c.crayon(&poly(&[(x, -65.0), (x, -57.0)]), 1.8);
    }
    // Un bout d'écharpe s'échappe.
    let o = |k: f32| (3.0 + 5.0 * k) * onde(vie, 2.1, -2.4 * k);
    let e = courbe(&[(-52.0, -61.0), (-68.0, -62.0 + 0.3 * o(0.3)), (-80.0 + 0.4 * o(0.4), -48.0 + 0.4 * o(0.4)), (-82.0 + o(0.7), -32.0), (-90.0 + o(1.0), -14.0 - 0.4 * o(1.0))]);
    comble(&q, &[(-72.0, -56.0), (-83.0, -32.0), (-89.0, -15.0), (-70.0, -12.0)]);
    echarpe(&q, &e, 11.0, 18.0, MENTHE, 4);
}

fn casque(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(3.4);
    // Le pied de bois tourné ; les brides, leur boucle.
    p.forme(&doux(&[(-12.0, -34.0), (12.0, -34.0), (9.0, -22.0), (15.0, -8.0), (-15.0, -8.0), (-9.0, -22.0)], 3.0), hex(0xE9B488), hex(0xB07458));
    p.forme(&arrondi(-37.0, -13.0, 74.0, 13.0, 6.0), hex(0xF9D3A4), hex(0xC48A66)); p.ligne(&poly(&[(-28.0, -8.6), (-6.0, -8.6)]), 2.6, voile(0xFFFFFF, 0.6));
    for s in [-1.0f32, 1.0] {
        let b = 2.6 * onde(vie, 2.8, s); let c = courbe(&[(s * 40.0, -40.0), (s * 47.0, -30.0), (s * 48.0 + b, -18.0), (s * 53.0 + 1.6 * b, -7.0)]);
        membre(&q, &c, |_| 10.0, hex(CUIR.0), hex(CUIR.1)); q.trait_de(2.6).forme(&arrondi(s * 48.0 + b - 7.0, -25.0, 14.0, 9.0, 2.6), hex(LAITON.0), hex(LAITON.1));
    }
    // La coiffe et ses oreillettes, d'une pièce.
    let cote = [(0.0, -136.0), (20.0, -133.0), (39.0, -117.0), (48.0, -92.0), (51.0, -66.0), (49.0, -44.0), (36.0, -30.0), (22.0, -32.0), (12.0, -40.0), (0.0, -42.0)];
    let tour = lisse(&symetrie(&cote)); p.forme(&tour, hex(0xE4A372), hex(0x935341));
    lot(p, |l| {
        // L'ombre à droite, le jour à gauche, les coutures.
        l.etoffe(&courbe(&[(16.0, -131.0), (34.0, -112.0), (41.0, -88.0), (43.0, -60.0)]), &courbe(&[(20.0, -130.6), (37.0, -115.0), (45.6, -90.0), (48.4, -60.0)]), voile(0x6E3540, 0.0), voile(0x6E3540, 0.5));
        l.fil(&courbe(&[(-38.0, -98.0), (-31.0, -114.0), (-17.0, -125.0)]), fuseau(6.0), voile(0xFFF1DC, 0.7));
    });
    q.crayon(&courbe(&[(-15.0, -133.0), (-19.0, -112.0), (-20.0, -94.0)]), 2.2); q.crayon(&courbe(&[(15.0, -133.0), (19.0, -112.0), (20.0, -94.0)]), 2.2);
    for s in [-1.0f32, 1.0] { cousu(p, &(0..=16).map(|i| { let k = i as f32 / 16.0; vec2(s * (11.0 + 5.4 * k), -132.0 + 38.0 * k) }).collect::<Vec<_>>(), voile(0xFFE3BC, 0.9)); }
    // La laine du bord, puis la tête de bois, qui sourit.
    q.forme(&bosses(0.0, -60.0, 36.5, 34.5, 18, 0.08, 0.0), hex(0xFFFBF0), hex(0xF0DCCB)); q.forme(&ellipse(0.0, -61.0, 29.0, 29.0, 0.0, 30), hex(0xFFE3B8), hex(0xE8B083));
    lot(p, |l| {
        for (y, a) in [(-79.0f32, 17.0f32), (-36.5, 9.0)] { l.fil(&courbe(&[(-a, y), (-a * 0.3, y + 2.6), (a * 0.4, y - 1.0), (a, y + 1.4)]), fuseau(1.4), voile(0xC98A5E, 0.6)); }
        for s in [-1.0f32, 1.0] { l.rond(s * 18.0, -54.0, 5.0, 3.6, voile(0xFF9A8C, 0.75)); }
    });
    yeux(p, 0.0, -63.0, 11.0, 3.8, vie, 4.3); sourire(p, 0.0, -53.6, 5.6, 2.6);
    // Les écouteurs.
    for s in [-1.0f32, 1.0] {
        q.forme(&ellipse(s * 45.0, -61.0, 12.0, 15.0, 0.0, 22), hex(CUIVRE.0), hex(CUIVRE.1));
        q.trait_de(2.4).forme(&ellipse(s * 46.0, -61.0, 7.0, 9.4, 0.0, 18), hex(0x7C4658), hex(0x5A2F40));
        lot(p, |l| for (x, y) in [(0.0, 0.0), (-3.0, -3.4), (3.0, -3.4), (-3.0, 3.4), (3.0, 3.4)] { l.rond(s * 46.0 + x, -61.0 + y, 1.1, 1.1, hex(0xFBC39A)); });
    }
    // Les lunettes : elles descendent sur les yeux, puis remontent.
    let k = vie.map_or(0.0, |t| { let u = 0.5 - 1.1 * (t * TAU / 7.0).cos(); let u = u.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) });
    let d = 40.0 * k;
    q.forme(&bords(&[&[(-48.5, -96.0 + 0.85 * d), (-30.0, -106.0 + d), (0.0, -109.0 + d), (30.0, -106.0 + d), (48.5, -96.0 + 0.85 * d)], &[(50.0, -86.0 + 0.85 * d), (30.0, -95.0 + d), (0.0, -98.0 + d), (-30.0, -95.0 + d), (-50.0, -86.0 + 0.85 * d)]]), hex(0x8E4C58), hex(0x6A3446));
    let g = p.va(0.0, d); q.va(0.0, d).forme(&arrondi(-6.0, -107.0, 12.0, 8.0, 3.0), hex(LAITON.0), hex(LAITON.1));
    for s in [-1.0f32, 1.0] {
        g.trait_de(3.8).forme(&ellipse(s * 18.0, -103.0, 17.6, 15.6, s * 0.12, 28), hex(LAITON.0), hex(LAITON.1));
        g.trait_de(2.6).forme(&ellipse(s * 18.0, -103.0, 12.8, 11.0, s * 0.12, 24), hex(0x5F7FB4), hex(0x4C6098));
        if k > 0.9 { g.rond(s * 12.0, -103.0, 4.4, p.encre); }
        verre(&g, s * 18.0, -103.0, 11.4, 9.8, passage(vie, 7.0, 3.6 - 0.15 * s), voile(0xA8E6F2, 0.92 - 0.3 * k), voile(0x7E9ADA, 0.92 - 0.3 * k));
    }
}

fn manche(p: &Plume, vie: Option<f32>) {
    let (q, t) = (p.trait_de(3.4), vie.unwrap_or(0.0));
    lueur(p, -46.0, -1.0, 46.0, 9.0, voile(0x6A4058, 0.42));
    // Le socle, le mât cerclé.
    barre(p, (-52.0, -20.0), (-52.0, -236.0), 7.0, CUIVRE.0, CUIVRE.1);
    p.ligne(&poly(&[(-54.0, -30.0), (-54.0, -230.0)]), 2.0, voile(0xFFFFFF, 0.55)); p.forme(&arrondi(-80.0, -13.0, 56.0, 13.0, 5.0), hex(0xF2BE94), hex(0xB87A62));
    p.forme(&arrondi(-70.0, -27.0, 36.0, 15.0, 5.0), hex(CUIVRE.0), hex(CUIVRE.1));
    lot(p, |l| for x in [-72.0, -52.0, -32.0] { l.rond(x, -6.4, 2.0, 2.0, hex(0xFFE0BC)); });
    for y in [-52.0, -86.0, -160.0, -186.0] { q.forme(&arrondi(-59.5, y, 15.0, 7.0, 3.0), hex(LAITON.0), hex(LAITON.1)); }
    // Le cadran du vent, sans chiffres.
    p.forme(&ellipse(-52.0, -122.0, 21.0, 21.0, 0.0, 28), hex(LAITON.0), hex(LAITON.1)); q.trait_de(2.4).forme(&ellipse(-52.0, -122.0, 15.4, 15.4, 0.0, 24), hex(0xFFFDF4), hex(0xEBDDE0));
    lot(p, |l| {
        for k in 0..7 { let v = Vec2::from_angle(-PI + k as f32 * PI / 6.0); l.rond(-52.0 + 11.4 * v.x, -120.0 + 11.4 * v.y, 1.3, 1.3, [hex(0x7CC4B2), hex(0xF0B35E), hex(0xE07078)][k / 3]); }
        let v = Vec2::from_angle(-1.15 + 0.5 * onde(vie, 3.6, 0.0) + 0.14 * onde(vie, 0.9, 0.0));
        l.brin((-52.0 - 3.0 * v.x, -119.0 - 3.0 * v.y), (-52.0 + 10.0 * v.x, -119.0 + 10.0 * v.y), 2.2, hex(0xC25562)); l.rond(-52.0, -119.0, 2.8, 2.8, p.encre);
    });
    // Le moulinet à trois coupelles.
    let a = 0.5 + t * 1.9; let mut c: Vec<f32> = (0..3).map(|k| a + k as f32 * TAU / 3.0).collect();
    c.sort_by(|a, b| a.sin().total_cmp(&b.sin()));
    for a in c {
        let (x, y) = (-52.0 + 21.0 * a.cos(), -246.0 + 3.0 * a.sin()); q.tige(&poly(&[(-52.0, -246.0), (x, y)]), 0.6, hex(LAITON.0));
        // Une demi-boule creuse : son ventre d'un côté, son ouverture de l'autre, vue plus ou moins de face.
        let (s, o) = (-a.sin().signum(), a.cos().abs());
        q.forme(&(0..18).map(|j| { let v = Vec2::from_angle(j as f32 * TAU / 18.0); vec2(x - s * 7.6 * v.x * if v.x > 0.0 { 1.0 } else { o }, y + 7.6 * v.y) }).collect::<Vec<_>>(), hex(BORDEAUX.0), hex(BORDEAUX.1));
        if a.cos() > 0.0 { q.plein(&ellipse(x, y, 5.0 * o, 5.0, 0.0, 14), hex(0x6E3044), hex(0x8E4454)); }
    }
    q.forme(&ellipse(-52.0, -246.0, 6.0, 6.0, 0.0, 16), hex(LAITON.0), hex(LAITON.1));
    // La manche : son axe ondule, son ventre se gonfle.
    let axe: Vec<Vec2> = (0..=20).map(|i| {
        let k = i as f32 / 20.0;
        vec2(-37.0 + 117.0 * k, -211.0 - 8.0 * k + 34.0 * k * k + 9.0 * k * onde(vie, 1.9, -5.2 * k) + 5.0 * k * onde(vie, 4.3, 0.0))
    }).collect();
    let point = |i: usize, f: f32| {
        let d = (axe[(i + 1).min(20)] - axe[i.saturating_sub(1)]).normalize_or_zero(); let k = i as f32 / 20.0;
        let r = (31.0 - 17.0 * k) * (1.0 + 0.07 * onde(vie, 1.9, 1.0 - 6.0 * k));
        axe[i] + d.perp() * r * f.sin() + d * r * 0.3 * f.cos()
    };
    let h = PI * 0.5;
    let tour: Vec<Vec2> = (0..=20).map(|i| point(i, -h)).chain((1..8).map(|j| point(20, -h + j as f32 * PI / 8.0))).chain((0..=20).rev().map(|i| point(i, h))).chain((1..8).map(|j| point(0, h + j as f32 * PI / 8.0))).collect();
    q.forme(&arrondi(-61.0, -217.0, 20.0, 12.0, 4.0), hex(LAITON.0), hex(LAITON.1));
    creux(p, &tour, WHITE, WHITE);
    lot(p, |l| {
        for b in 0..5 {
            let (c, d) = if b % 2 == 0 { (0xFF9A7E, 0xE0606A) } else { (0xFFFDF2, 0xF0D8CC) };
            for i in 4 * b..4 * b + 4 {
                for j in 0..6 {
                    let (f, g) = (-h + j as f32 * PI / 6.0, -h + (j + 1) as f32 * PI / 6.0); let u = |j: i32| mele(c, d, (j as f32 / 6.0).powf(1.5));
                    l.etoffe(&[point(i, f), point(i + 1, f)], &[point(i, g), point(i + 1, g)], u(j), u(j + 1));
                }
            }
        }
        l.fil(&(3..15).map(|i| point(i, -0.75)).collect::<Vec<_>>(), fuseau(4.6), voile(0xFFFFFF, 0.6));
    });
    lot(p, |l| for b in 1..5 { l.crayon(&(0..=8).map(|j| point(4 * b, -h + j as f32 * PI / 8.0)).collect::<Vec<_>>(), 2.0); });
    cercle(p, &tour, 4.5);
    q.forme(&(0..24).map(|j| point(0, j as f32 * TAU / 24.0)).collect::<Vec<_>>(), hex(0xB4505E), hex(0x7C3448));
    q.ligne(&(0..=8).map(|j| point(0, PI * 0.6 + j as f32 * 0.24)).collect::<Vec<_>>(), 2.4, hex(LAITON.0));
}

/// Une écharpe le long de `axe`, à raies claires, un bout à franges.
fn echarpe(p: &Plume, axe: &[Vec2], l0: f32, l1: f32, (c, d): (u32, u32), n: usize) {
    let m = axe.len() - 1; let dir = |i: usize| (axe[(i + 1).min(m)] - axe[i.saturating_sub(1)]).normalize_or_zero();
    let at = |i: usize, s: f32| axe[i] + dir(i).perp() * s * 0.5 * (l0 + (l1 - l0) * i as f32 / m as f32);
    for j in 0..4 {
        let b = at(m, -0.75 + 0.5 * j as f32); let e = b + dir(m) * 6.5; barre(p, (b.x, b.y), (e.x, e.y), 1.6, c, c);
    }
    creux(p, &(0..=m).map(|i| at(i, -1.0)).chain((0..=m).rev().map(|i| at(i, 1.0))).collect::<Vec<_>>(), hex(c), hex(d));
    lot(p, |l| for k in 1..=n { let i = k * m / (n + 1); l.fil(&[at(i, -0.7), at(i, 0.7)], |_| 3.4, hex(0xFFF9E8)); });
}

/// Une hélice : `u`, son grand rayon ; `w`, l'autre axe de son disque vu de biais. Deux pales nettes au repos, un disque
/// flou où elles passent quand elle tourne.
fn helice(p: &Plume, o: Vec2, u: Vec2, w: Vec2, e: f32, (c, d): (u32, u32), vie: Option<f32>, per: f32) {
    let pale = |a: f32| -> Vec<Vec2> {
        let b = u * a.cos() + w * a.sin(); let n = b.normalize_or_zero().perp() * e * (0.45 + 0.55 * a.cos().abs());
        [(0.0, -0.3), (0.3, -0.9), (0.62, -1.0), (0.9, -0.8), (1.0, 0.0), (0.9, 0.55), (0.5, 0.5), (0.0, 0.3)].iter().map(|&(x, y)| o + b * x + n * y * 0.5).collect()
    };
    let Some(t) = vie else {
        for a in [0.0, PI] { p.forme(&pale(a), hex(c), hex(d)); lot(p, |l| { let q = pale(a); l.fil(&[q[2].lerp(q[6], 0.24), q[3].lerp(q[5], 0.24)], |_| 1.8, voile(0xFFFFFF, 0.6)); }); }
        return;
    };
    let disque: Vec<Vec2> = (0..24).map(|i| { let a = i as f32 / 24.0 * TAU; o + u * a.cos() + w * a.sin() }).collect();
    if muet(p) { p.forme(&disque, WHITE, WHITE); return; }
    lot(p, |l| {
        l.eventail(o, &disque, |v| if v == o { voile(0xFFF6E4, 0.2) } else { voile(0xFFF6E4, 0.62) });
        for k in 0..4 { for s in [0.0, PI] { l.plein(&pale(t * TAU / per - 0.24 * k as f32 + s), voile(c, 0.85 - 0.2 * k as f32), voile(d, 0.85 - 0.2 * k as f32)); } }
        let mut q = disque.clone(); q.push(disque[0]); l.fil(&q, |_| 2.0, voile(0xFFFFFF, 0.8));
    });
}

/// Des lunettes d'aviateur sur le front d'une frimousse.
fn lunettes(p: &Plume, v: f32, c: (u32, u32)) {
    let q = p.trait_de(p.ep * 0.6);
    q.forme(&bords(&[&[(-20.6, -5.0), (-12.0, -13.6), (0.0, -15.6), (12.0, -13.6), (20.6, -5.0)], &[(20.0, -10.0), (12.0, -18.4), (0.0, -20.6), (-12.0, -18.4), (-20.0, -10.0)]]), hex(c.0), hex(c.1));
    for s in [-1.0f32, 1.0] {
        let x = s * 7.4 + v * 3.6;
        q.forme(&ellipse(x, -14.4, 7.6, 6.6, 0.0, 18), hex(LAITON.0), hex(LAITON.1));
        lot(p, |l| { l.plein(&ellipse(x, -14.4, 4.6, 3.8, 0.0, 14), hex(0xB4ECF4), hex(0x6F8FD2)); l.rond(x - 1.4, -15.6, 1.4, 1.1, WHITE); });
    }
}

fn parachute(p: &Plume, vie: Option<f32>) {
    let b = p.plie(vec2(0.0, -222.0), 0.045 * onde(vie, 4.8, 0.0), 1.0, 1.0); let q = b.trait_de(3.4);
    let (r, gonfle) = (Vec2::from_angle(-0.1 + 0.03 * onde(vie, 4.8, 0.8)), 1.0 + 0.02 * onde(vie, 2.4, 0.0));
    // Un point de la coupole : `u` d'un fuseau à l'autre (0 à 7), `v` du sommet au bord, qui remonte entre deux suspentes.
    let at = |u: f32, v: f32| {
        let (a, s) = (u * PI / 7.0 - PI * 0.5, (v * PI * 0.5).sin_cos());
        let q = vec2(75.0 * gonfle * a.sin() * s.0, -72.0 + (74.0 + 13.0 * a.cos()) * (1.0 - s.1) - 9.0 * (u.fract() * PI).sin() * v * v * v);
        r.rotate(q) + vec2(0.0, -148.0)
    };
    let main = |k: usize| vec2(if k < 4 { -24.0 } else { 24.0 }, -66.0); let (g, d) = (at(0.0, 1.0), at(6.999, 1.0));
    comble(&b, &[(g.x + 4.0, g.y - 4.0), (-30.0, -190.0), (30.0, -190.0), (d.x - 4.0, d.y - 4.0), (18.0, -50.0), (-18.0, -50.0)]);
    lot(&b, |l| for k in 1..7 { l.crayon(&[at(k as f32, 1.0), main(k)], 2.0); });
    let tour: Vec<Vec2> = (1..42).map(|i| at(i as f32 / 6.0, 1.0)).chain((1..24).map(|i| { let v = 1.0 - i as f32 / 12.0; at(if v > 0.0 { 6.999 } else { 0.0 }, v.abs()) })).collect();
    b.forme(&tour, WHITE, WHITE);
    lot(&b, |l| {
        for k in 0..7 {
            let (c, d) = [(0xFF9C98, 0xDE6878), (0xFFFCF0, 0xEFD6CE), (0xFFD894, 0xF0A45E), (0xFFFCF0, 0xEFD6CE)][k % 4];
            let bande = |u: f32| (0..=8).map(|i| at((k as f32 + u).min(k as f32 + 0.999), i as f32 / 8.0)).collect::<Vec<_>>();
            let (o, j) = (0.1 * k as f32, mele(c, d, 0.1 * k as f32));
            l.etoffe(&bande(0.0), &bande(0.45), mele(c, d, 0.5 + 0.5 * o), j); l.etoffe(&bande(0.45), &bande(1.0), j, mele(c, d, 0.6 + 0.5 * o));
        }
        l.fil(&(2..7).map(|i| at(1.45, i as f32 / 9.0)).collect::<Vec<_>>(), fuseau(6.0), voile(0xFFFFFF, 0.8));
        l.fil(&(3..8).map(|i| at(0.62, i as f32 / 9.0)).collect::<Vec<_>>(), fuseau(3.0), voile(0xFFFFFF, 0.6));
        for u in 1..=41 { let u = u as f32 / 6.0; l.fil(&[at(u - 0.1, 0.94), at(u, 0.94)], |_| 1.3, voile(0xA24E5C, 0.45)); }
    });
    lot(&b, |l| for k in 1..7 { l.crayon(&(1..=8).map(|i| at(k as f32, i as f32 / 8.0)).collect::<Vec<_>>(), 2.0); });
    cercle(&b, &tour, 4.5);
    let s = at(0.0, 0.0);
    q.forme(&ellipse(s.x, s.y + 1.0, 11.0, 4.6, -0.1, 16), hex(LAITON.0), hex(LAITON.1));
    // Le hamster : ses pattes qui pédalent, son harnais, son petit colis.
    let h = b.plie(vec2(0.0, -62.0), -0.06 * onde(vie, 4.8, -0.9), 1.0, 1.0); let qh = h.trait_de(3.4);
    let (poil, roux) = (hex(0xFBD29A), hex(0xE3A06A));
    for s in [-1.0f32, 1.0] {
        let k = 2.6 * onde(vie, 1.6, if s > 0.0 { 0.0 } else { PI });
        qh.forme(&ellipse(s * 10.0 + 0.4 * k, -4.8 + k, 7.4, 5.0, s * 0.3, 16), hex(0xFFC9B4), hex(0xEE9A8E));
        membre(&qh, &courbe(&[(s * 14.0, -27.0), (s * 27.0, -36.0), (s * 29.0, -50.0), (s * 24.0, -64.0)]), |_| 11.5, roux, poil);
    }
    h.trait_de(4.0).forme(&lisse(&symetrie(&[(0.0, -3.0), (15.0, -6.0), (21.0, -18.0), (17.0, -36.0), (0.0, -42.0)])), poil, roux);
    h.plein(&ellipse(0.0, -16.0, 13.0, 11.0, 0.0, 18), hex(0xFFF6E6), hex(0xFFE9D2));
    for s in [-1.0f32, 1.0] { h.ligne(&courbe(&[(s * 15.0, -34.0), (s * 9.0, -22.0), (s * 13.0, -8.0)]), 4.4, hex(0xB4505E)); }
    frimousse(&h.va(0.0, -42.0).echelle(0.98), 3, 0.25 * onde(vie, 5.4, 0.0), vie); lunettes(&h.va(0.0, -42.0).echelle(0.98), 0.25 * onde(vie, 5.4, 0.0), BORDEAUX);
    qh.trait_de(2.8).forme(&arrondi(-10.0, -22.0, 20.0, 15.0, 2.4), hex(0xF3C798), hex(0xCF9168));
    lot(&h, |l| {
        l.plein(&boite(-2.0, -21.0, 4.0, 13.0), hex(0x7FD0C0), hex(0x56AFA6)); l.plein(&ellipse(-3.4, -22.6, 3.8, 2.2, 0.5, 10), hex(0x9FE2D2), hex(0x56AFA6));
        l.plein(&ellipse(3.4, -22.6, 3.8, 2.2, -0.5, 10), hex(0x9FE2D2), hex(0x56AFA6));
    });
}

fn deltaplane(p: &Plume, vie: Option<f32>) {
    let q = p.va(3.0 * onde(vie, 7.0, 0.0), 3.4 * onde(vie, 3.8, 0.0)).plie(vec2(0.0, -110.0), 0.04 * onde(vie, 5.2, 0.6), 1.0, 1.0); let q3 = q.trait_de(3.4);
    let g = 1.8 * onde(vie, 0.9, 0.0) * vie.map_or(0.0, |_| 1.0);
    // La voile : du nez aux six creux de son bord de fuite.
    let nez = (34.0, -160.0); let fuite = [(117.0f32, -106.0f32), (82.0, -95.0), (40.0, -88.0), (-6.0, -82.0), (-48.0, -84.0), (-86.0, -88.0), (-117.0, -94.0)];
    let creuse = |i: usize| { let (a, b) = (fuite[i], fuite[i + 1]); [a, ((a.0 + b.0) * 0.5 + 1.0, (a.1 + b.1) * 0.5 - 6.0 + if i % 2 == 0 { g } else { -g }), b] };
    let mut c: Vec<Vec<(f32, f32)>> = vec![vec![nez, (84.0, -141.0), fuite[0]]];
    c.extend((0..6).map(|i| creuse(i).to_vec())); c.push(vec![fuite[6], (-54.0, -139.0), nez]);
    let voilure = bords(&c.iter().map(|v| &v[..]).collect::<Vec<_>>());
    comble(&q, &[(-44.0, -100.0), (44.0, -104.0), (64.0, -32.0), (-30.0, -36.0)]);
    creux(&q, &voilure, hex(0xFF9A8E), hex(0xFFD894));
    lot(&q, |l| {
        for i in 0..6 {
            let (a, b) = [(0xF07F84, 0xFFB49C), (0xFFC67A, 0xFFE9A6), (0xFFF6E2, 0xFFFFFA), (0xF6E6E0, 0xFFF9EC), (0xEEAA66, 0xFFD694), (0xD9666F, 0xF79A8C)][i];
            let mut t = vec![vec2(nez.0, nez.1 + 2.0)];
            t.extend(courbe(&creuse(i)).into_iter().step_by(2).map(|v| v - vec2(0.0, 1.0)));
            l.plein(&t, hex(a), hex(b));
        }
        for (a, m, b) in [((37.0, -153.6), (81.0, -134.6), (107.0, -107.6)), ((31.0, -153.6), (-52.0, -131.6), (-104.0, -97.6))] { l.fil(&courbe(&[a, m, b]), |k| 8.0 - 5.0 * k, hex(0x7CCBBE)); }
        l.fil(&courbe(&[(10.0, -141.0), (-32.0, -125.0), (-76.0, -106.0)]), fuseau(4.0), voile(0xFFFFFF, 0.75));
        // Une hirondelle de toile, sur chaque aile.
        for (x, y, s) in [(-56.0f32, -106.0f32, 1.0f32), (82.0, -114.0, -0.9)] { l.fil(&courbe(&[(x - 11.0 * s, y - 2.0), (x - 4.0 * s, y - 5.0), (x, y), (x + 5.0 * s, y - 5.4), (x + 11.0 * s, y - 4.0)]), fuseau(3.8), voile(0xFFFFFF, 0.92)); }
    });
    lot(&q, |l| for f in &fuite[1..6] { l.crayon(&poly(&[nez, *f]), if f.0 == -6.0 { 4.0 } else { 1.8 }); });
    cercle(&q, &voilure, 4.5);
    // Les haubans, le trapèze ; la sangle du pilote.
    lot(&q, |l| for (a, b, e) in [((-100.0, -91.0), (2.0, -27.0), 1.5), ((104.0, -102.0), (64.0, -35.0), 1.5), ((32.0, -150.0), (64.0, -35.0), 1.5), ((-2.0, -98.0), (-20.0, -58.0), 3.0)] { l.crayon(&poly(&[a, b]), e); });
    barre(&q3, (12.0, -122.0), (64.0, -34.0), 3.6, LAITON.0, LAITON.1);
    // Le lapin dans son sac de vol.
    let k = q.plie(vec2(-2.0, -98.0), 0.05 * onde(vie, 5.2, -0.8), 1.0, 1.0); let k3 = k.trait_de(3.4);
    for (c, f) in [(&[(28.0, -72.0), (18.0, -88.0), (-2.0, -95.0)], 0.0), (&[(18.0, -68.0), (4.0, -79.0), (-17.0, -80.0)], 0.7)] {
        let mut c = c.to_vec();
        c[2].1 += 4.0 * onde(vie, 1.3, f);
        c[1].1 += 1.6 * onde(vie, 1.3, f + 0.8);
        let c = courbe(&c);
        membre(&k3, &c, |u| 13.0 + 3.0 * (u * PI).sin(), hex(0xFFFDF8), hex(0xEBDDE4));
        k.ligne(&c[2..c.len() - 1], 4.2, hex(0xF9B8B4));
    }
    let sac = courbe(&[(-90.0, -30.0), (-62.0, -36.0), (-26.0, -44.0), (6.0, -49.0)]);
    membre(&k, &sac, |u| 13.0 + 25.0 * u.powf(0.6), hex(0x8E9FE0), hex(0x7280CC));
    lot(&k, |l| {
        l.fil(&sac[2..].iter().map(|v| *v + vec2(-2.0, 9.0)).collect::<Vec<_>>(), fuseau(7.0), voile(0x3E3A7C, 0.3));
        l.fil(&sac[5..].iter().map(|v| *v - vec2(3.0, 9.0)).collect::<Vec<_>>(), fuseau(3.4), voile(0xFFFFFF, 0.65));
        for (i, r) in [(5usize, 9.6f32), (10, 12.6), (14, 14.4)] { let n = (sac[i + 1] - sac[i - 1]).normalize().perp() * r; l.fil(&[sac[i] - n, sac[i] + n], |_| 4.6, hex(0xFFE3A0)); }
    });
    membre(&k3, &courbe(&[(4.0, -42.0), (14.0, -30.0), (26.0, -31.0)]), |_| 10.5, hex(0xFFFDF8), hex(0xEBDDE4));
    frimousse(&k.va(26.0, -59.0), 0, 1.0, vie); lunettes(&k.va(26.0, -59.0), 1.0, BORDEAUX); barre(&q3, (12.0, -122.0), (2.0, -26.0), 3.6, LAITON.0, LAITON.1);
    barre(&q3, (0.0, -26.0), (66.0, -35.0), 4.4, CUIVRE.0, CUIVRE.1);
    for (x, y) in [(29.0f32, -31.0f32), (50.0, -34.0)] { q3.trait_de(2.8).forme(&ellipse(x, y, 6.4, 5.4, 0.0, 14), hex(0xFFFDF8), hex(0xEBDDE4)); }
}

/// Une plume de métal : son limbe rond, sa nervure et son rivet.
fn penne(p: &Plume, o: (f32, f32), a: f32, l: f32, e: f32, (c, d): (u32, u32)) {
    let (u, o) = (Vec2::from_angle(a), vec2(o.0, o.1)); let at = |x: f32, y: f32| o + u * x * l + u.perp() * y * e;
    p.forme(&[at(0.0, -0.22), at(0.3, -0.42), at(0.6, -0.5), at(0.82, -0.44), at(0.95, -0.25), at(1.0, 0.0), at(0.95, 0.25), at(0.82, 0.44), at(0.6, 0.5), at(0.3, 0.42), at(0.0, 0.22)], hex(c), hex(d));
    lot(p, |l| {
        l.fil(&[at(0.3, 0.0), at(0.76, 0.0)], |_| 1.6, voile(0x6A3438, 0.6)); l.fil(&[at(0.4, -0.27), at(0.62, -0.32), at(0.82, -0.26)], fuseau(2.4), voile(0xFFFFFF, 0.7));
        let v = at(0.86, 0.0);
        l.rond(v.x, v.y, 1.6, 1.6, voile(0x6A3438, 0.75));
    });
}

fn oiseau(p: &Plume, vie: Option<f32>) {
    let (b, t) = (onde(vie, 2.6, 0.0), vie.unwrap_or(0.0));
    let q = p.va(0.0, -3.4 * onde(vie, 2.6, -0.9)).plie(vec2(0.0, -62.0), 0.03 * onde(vie, 5.2, 0.0), 1.0, 1.0);
    let q3 = q.trait_de(3.4); let or = (0xFFE3A0, 0xE0A152);
    // L'aile du fond, la queue en éventail, les pattes repliées.
    let f = q3.plie(vec2(22.0, -84.0), 0.22 * b + 0.05 * b * b, 1.0, 1.0 - 0.16 * b);
    for k in 0..4 { let u = k as f32 / 3.0; penne(&f, (16.0, -84.0), -1.5 + 0.5 * u, 98.0 - 26.0 * u, 22.0, (0xDFA08A, 0x9C5A62)); }
    for k in 0..4 { let u = k as f32 / 3.0; penne(&q3.plie(vec2(-36.0, -54.0), 0.06 * onde(vie, 2.6, 0.7), 1.0, 1.0), (-34.0, -56.0), PI + 0.26 - 0.72 * u, 62.0 + 8.0 * (u * PI).sin(), 21.0, if k % 2 == 0 { MENTHE } else { CUIVRE }); }
    for (x, d) in [(-6.0f32, 0.0f32), (14.0, 0.8)] {
        let k = q3.plie(vec2(x, -30.0), 0.12 * onde(vie, 2.6, d), 1.0, 1.0);
        barre(&k, (x, -32.0), (x - 9.0, -16.0), 3.4, LAITON.0, LAITON.1);
        for a in [-13.0f32, -3.0, 7.0] { barre(&k, (x - 9.0, -14.0), (x - 9.0 + a, -5.0 + 0.2 * a.abs()), 2.6, CUIVRE.0, CUIVRE.1); }
        k.trait_de(2.6).forme(&ellipse(x - 9.0, -15.0, 4.0, 4.0, 0.0, 12), hex(LAITON.0), hex(LAITON.1));
    }
    // La clé de son dos, qui tourne.
    let s = vie.map_or(1.0, |t| (t * TAU / 3.4).cos()); let k = q3.plie(vec2(-40.0, -74.0), -0.8, 1.0, 1.0);
    barre(&k, (-40.0, -66.0), (-40.0, -100.0), 4.6, LAITON.0, LAITON.1);
    let e = 0.24 + 0.76 * s.abs();
    for d in [-1.0f32, 1.0] {
        k.forme(&ellipse(-40.0 + d * 11.0 * e, -110.0, 11.6 * e, 11.0, 0.0, 20), hex(LAITON.0), hex(LAITON.1));
        k.trait_de(2.6).forme(&ellipse(-40.0 + d * 12.0 * e, -110.0, 5.0 * e, 4.8, 0.0, 14), hex(0xE8C2C6), hex(0xE8C2C6));
    }
    // Le corps de cuivre : ses tôles, ses rivets, son ventre crème.
    let h = q.plie(vec2(46.0, -78.0), 0.07 * onde(vie, 5.2, 0.8), 1.0, 1.0);
    soude(&q, |q| {
        q.forme(&lisse(&[(-48.0, -62.0), (-34.0, -84.0), (-4.0, -96.0), (28.0, -94.0), (52.0, -78.0), (52.0, -52.0), (32.0, -32.0), (0.0, -25.0), (-30.0, -36.0)]), hex(0xFFC79C), hex(0xBE6E50));
        membre(q, &courbe(&[(28.0, -68.0), (50.0, -78.0), (70.0, -94.0)]), |k| 46.0 - 8.0 * k, hex(0xF6B68C), hex(0xF9BF94));
        h.trait_de(q.ep).forme(&ellipse(73.0, -99.0, 24.0, 22.6, 0.0, 30), hex(0xFFCBA0), hex(0xE39A72));
    });
    lot(&q, |l| {
        l.plein(&lisse(&[(46.0, -76.0), (51.0, -54.0), (34.0, -35.0), (2.0, -28.0), (-24.0, -36.0), (4.0, -42.0), (30.0, -54.0)]), hex(0xFFF3DC), hex(0xF0CDA8));
        l.fil(&courbe(&[(-34.0, -80.0), (-12.0, -91.0), (6.0, -93.6)]), fuseau(4.0), voile(0xFFFFFF, 0.65));
        for k in 0..6 { let u = k as f32 / 5.0; l.rond(-20.0 + 60.0 * u, -39.0 - 12.0 * u * u, 1.7, 1.7, voile(0x8E4A40, 0.7)); }
    });
    lot(&q, |l| for c in [&[(-26.0, -84.0), (-31.0, -62.0), (-24.0, -38.0)], &[(34.0, -88.0), (39.0, -72.0), (31.0, -55.0)]] { l.crayon(&courbe(c), 2.2); });
    // Le hublot de son cœur : trois roues s'y entraînent.
    q3.forme(&ellipse(4.0, -56.0, 20.0, 20.0, 0.0, 28), hex(LAITON.0), hex(LAITON.1)); q3.trait_de(2.4).forme(&ellipse(4.0, -56.0, 15.4, 15.4, 0.0, 24), hex(0x7C4256), hex(0x54293E));
    lot(&q, |l| {
        for (x, y, r, n, a, c) in [(-1.6f32, -59.6f32, 8.6f32, 9usize, t * 0.9, 0xFFD27E), (10.2, -52.0, 6.0, 7, 0.2 - t * 0.9 * 9.0 / 7.0, 0x86D8C6), (0.0, -46.4, 4.6, 6, 0.4 - t * 0.9 * 9.0 / 6.0, 0xFBB494)] {
            l.eventail(vec2(x, y), &engrenage(x, y, r, n, a), |_| hex(c)); l.rond(x, y, r * 0.34, r * 0.34, hex(0x54293E));
        }
        l.fil(&(0..=7).map(|i| vec2(4.0, -56.0) + Vec2::from_angle(-2.9 + 0.2 * i as f32) * 12.4).collect::<Vec<_>>(), fuseau(2.6), voile(0xFFFFFF, 0.7));
    });
    // L'aile de devant : de longues pennes, des couvertes, une épaule boulonnée.
    let a = q3.plie(vec2(4.0, -80.0), -0.02 - 0.32 * b - 0.13 * b * b, 1.0, 1.0 - 0.2 * b);
    for k in 0..6 { let u = k as f32 / 5.0; penne(&a, (4.0, -84.0), -2.42 + 0.88 * u, 62.0 + 42.0 * u.powf(0.7), 24.0, if k % 2 == 0 { or } else { CUIVRE }); }
    for k in 0..4 { let u = k as f32 / 3.0; penne(&a, (4.0, -82.0), -2.36 + 0.82 * u, 42.0 + 17.0 * u, 23.0, MENTHE); }
    a.forme(&ellipse(5.0, -83.0, 15.0, 14.0, 0.0, 22), hex(CUIVRE.0), hex(CUIVRE.1));
    lot(&a, |l| { l.eventail(vec2(5.0, -83.0), &engrenage(5.0, -83.0, 9.4, 8, 0.0), |_| hex(LAITON.0)); l.rond(5.0, -83.0, 3.4, 3.4, hex(0xB4605A)); });
    let h = h.va(9.0, 5.0);
    // La tête : une huppe de ressorts, le bec de laiton, l'œil à diaphragme.
    for (k, d) in [0.0f32, 1.0, 2.0].into_iter().enumerate() {
        let c = courbe(&[(70.0 - 7.0 * d, -124.0 + 1.6 * d), (69.0 - 9.0 * d, -134.0 + 2.6 * d + onde(vie, 1.3, k as f32)), (62.0 - 9.6 * d, -141.0 + 4.6 * d + 2.0 * onde(vie, 1.3, k as f32))]);
        membre(&h.trait_de(3.0), &c, |u| 6.0 + 4.0 * u, hex(MENTHE.0), hex(MENTHE.1));
    }
    let bec = 0.12 * geste(vie, 3.9, 0.9, 0.0);
    h.trait_de(3.4).plie(vec2(82.0, -98.0), bec, 1.0, 1.0).forme(&lisse(&[(80.0, -99.0), (94.0, -97.0), (90.0, -90.0), (79.0, -89.0)]), hex(0xF0B45E), hex(0xC98446));
    h.trait_de(3.4).plie(vec2(82.0, -100.0), -bec, 1.0, 1.0).forme(&bords(&[&[(80.0, -112.0), (92.0, -108.0), (103.0, -96.0)], &[(103.0, -96.0), (92.0, -96.0), (80.0, -96.0)], &[(80.0, -96.0), (78.0, -104.0), (80.0, -112.0)]]), hex(LAITON.0), hex(LAITON.1));
    h.plein(&ellipse(66.0, -91.0, 6.0, 4.0, 0.0, 14), voile(0xFF8F88, 0.8), voile(0xFF8F88, 0.8));
    h.trait_de(3.2).forme(&ellipse(66.0, -107.0, 12.0, 12.0, 0.0, 22), hex(LAITON.0), hex(LAITON.1));
    lot(&h, |l| { l.plein(&ellipse(66.0, -107.0, 8.6, 8.6, 0.0, 20), hex(0xFFFDF4), hex(0xE4F1F2)); });
    if vie.map_or(false, |t| (t / 4.7).fract() > 0.95) { h.crayon(&courbe(&[(59.0, -107.0), (66.0, -104.0), (73.0, -107.0)]), 3.0); } else {
        h.rond(67.6, -106.6, 5.6, p.encre); h.rond(69.6, -109.0, 2.1, WHITE); h.rond(65.6, -104.0, 1.1, WHITE);
    }
}

fn helicoptere(p: &Plume, vie: Option<f32>) {
    let q = p.va(2.6 * onde(vie, 6.2, 0.0), 3.6 * onde(vie, 3.1, 0.0)).plie(vec2(-20.0, -80.0), 0.035 * onde(vie, 6.2, 1.2), 1.0, 1.0); let q3 = q.trait_de(3.4);
    // Les patins et leurs jambes.
    for (a, b) in [((-46.0, -28.0), (-58.0, -7.0)), ((8.0, -28.0), (16.0, -7.0))] { barre(&q3, a, b, 3.6, LAITON.0, LAITON.1); }
    membre(&q3, &courbe(&[(-94.0, -17.0), (-86.0, -7.0), (-70.0, -5.0), (-20.0, -5.0), (34.0, -5.0)]), |_| 9.0, hex(CUIVRE.0), hex(CUIVRE.1));
    // La poutre de queue, l'empennage, le petit rotor.
    q.forme(&bords(&[&[(66.0, -92.0), (78.0, -118.0), (88.0, -128.0), (98.0, -126.0)], &[(98.0, -126.0), (97.0, -108.0), (92.0, -82.0)], &[(92.0, -82.0), (98.0, -66.0), (90.0, -62.0), (76.0, -76.0), (66.0, -92.0)]]), hex(BORDEAUX.0), hex(BORDEAUX.1));
    q.forme(&bords(&[&[(16.0, -98.0), (50.0, -96.0), (88.0, -98.0)], &[(88.0, -98.0), (91.0, -90.0), (88.0, -82.0)], &[(88.0, -82.0), (52.0, -68.0), (16.0, -52.0)]]), hex(MENTHE.0), hex(MENTHE.1));
    lot(&q, |l| {
        l.fil(&poly(&[(30.0, -92.0), (82.0, -93.6)]), |_| 3.0, voile(0xFFFFFF, 0.6));
        for k in 0..3 { let x = 42.0 + 14.0 * k as f32; l.fil(&courbe(&[(x, -95.0), (x + 1.6, -82.0), (x, -71.0 - 4.6 * k as f32)]), |_| 1.8, voile(0x2F6E70, 0.55)); }
        l.brin((71.0, -96.0), (76.0, -75.0), 5.0, hex(0xFFF6E2));
    });
    helice(&q3, vec2(92.0, -96.0), vec2(4.0, -25.0), vec2(12.0, 2.0), 11.0, CREME, vie, 0.8);
    q3.forme(&ellipse(92.0, -96.0, 5.4, 5.4, 0.0, 14), hex(LAITON.0), hex(LAITON.1));
    // Le mât, puis la cabine : le capot du moteur et le ventre d'une pièce.
    barre(&q3, (-14.0, -106.0), (-14.0, -138.0), 6.0, LAITON.0, LAITON.1);
    q.forme(&bords(&[&[(-34.0, -112.0), (-6.0, -118.0), (22.0, -108.0), (36.0, -86.0), (34.0, -56.0), (16.0, -32.0), (-14.0, -21.0), (-48.0, -21.0), (-66.0, -28.0), (-75.0, -42.0)], &[(-75.0, -42.0), (-60.0, -80.0), (-34.0, -112.0)]]), hex(MENTHE.0), hex(MENTHE.1));
    lot(&q, |l| {
        l.plein(&lisse(&[(-72.0, -44.0), (-40.0, -40.0), (10.0, -48.0), (32.0, -58.0), (15.0, -34.0), (-14.0, -23.4), (-48.0, -23.4), (-64.0, -30.0)]), hex(0xFFFAEC), hex(0xEBCDB8));
        l.fil(&courbe(&[(-2.0, -115.0), (16.0, -108.0), (28.0, -94.0)]), fuseau(4.0), voile(0xFFFFFF, 0.7));
        for k in 0..4 { l.brin((16.0 + 0.6 * k as f32, -88.0 + 6.4 * k as f32), (29.0, -86.0 + 6.4 * k as f32), 2.6, voile(0x2F6E70, 0.6)); }
        for k in 0..5 { l.rond(-46.0 + 14.0 * k as f32, -28.4 - if k == 4 { 2.6 } else { 0.0 }, 1.6, 1.6, voile(0xB46C5C, 0.9)); }
    });
    // La bulle : le ciel au travers, le siège, le panda et son casque, puis le verre.
    let (bx, by, r) = (-46.0f32, -69.0f32, 40.0f32);
    q.forme(&ellipse(bx, by, r, r, 0.0, 40), hex(0xE6F7FA), hex(0xA9D3EC));
    let k = q.plie(vec2(bx, -34.0), 0.04 * onde(vie, 3.1, 0.7), 1.0, 1.0); let k3 = k.trait_de(3.0);
    if !muet(&k) {
        k3.forme(&arrondi(-34.0, -80.0, 15.0, 42.0, 6.0), hex(0xC96C70), hex(0x94465A));
        k3.forme(&lisse(&[(-66.0, -37.0), (-62.0, -49.0), (-50.0, -55.0), (-38.0, -49.0), (-32.0, -38.0), (-48.0, -32.0)]), hex(0xFFE09A), hex(0xE9A862));
        let tete = k.va(-50.0, -69.0).echelle(0.94);
        frimousse(&tete, 2, -0.8 + 0.3 * onde(vie, 6.2, 0.0), vie);
        let s = tete.trait_de(3.0);
        membre(&s, &courbe(&[(-13.0, -15.6), (0.0, -21.0), (13.0, -15.6), (19.0, -6.0)]), |_| 7.0, hex(0xF08A84), hex(0xD0606E));
        s.forme(&ellipse(19.0, -1.0, 5.6, 8.0, 0.0, 16), hex(0xFFA79A), hex(0xD0606E));
        s.crayon(&courbe(&[(18.0, 6.0), (10.0, 14.0), (0.0, 14.0)]), 2.2);
        s.rond(-1.0, 13.6, 2.6, hex(0xD0606E));
        barre(&k3, (-74.0, -34.0), (-70.0, -48.0), 3.0, 0xA97A80, 0x7C4658); k3.forme(&ellipse(-69.0, -49.0, 5.6, 4.6, 0.0, 14), hex(0x6A4B56), hex(0x4C343F));
    }
    lot(&q, |l| {
        l.eventail(vec2(bx, by), &ellipse(bx, by, r - 2.0, r - 2.0, 0.0, 30), |v| { let d = (v - vec2(bx, by)).length() / r; voile(0x9CCBF0, 0.36 * d) });
        let arc = |a: f32, b: f32, g: f32| (0..=10).map(|i| vec2(bx, by) + Vec2::from_angle(a + (b - a) * i as f32 / 10.0) * r * g).collect::<Vec<_>>();
        l.fil(&arc(3.4, 4.5, 0.8), fuseau(7.0), voile(0xFFFFFF, 0.85)); l.fil(&arc(4.66, 4.94, 0.8), fuseau(4.4), voile(0xFFFFFF, 0.85));
        l.fil(&arc(0.5, 1.5, 0.84), fuseau(4.0), voile(0xFFFFFF, 0.45));
    });
    cercle(&q, &ellipse(bx, by, r, r, 0.0, 40), 4.5);
    let cadre = |g: f32| (0..=12).map(|i| { let a = -1.02 + 1.75 * i as f32 / 12.0; vec2(bx, by) + Vec2::from_angle(a) * (r + g) }).collect::<Vec<_>>();
    q.crayon(&cadre(0.0), 10.0); q.ligne(&cadre(0.0), 4.4, hex(0xF7C878));
    // Le grand rotor, sa tête de laiton ; un fanion à la poutre.
    helice(&q, vec2(-14.0, -141.0), vec2(90.0, 3.0), vec2(6.0, 13.0), 13.0, CREME, vie, 1.5);
    q3.forme(&arrondi(-23.0, -146.0, 18.0, 11.0, 4.6), hex(LAITON.0), hex(LAITON.1)); q3.forme(&ellipse(-14.0, -149.0, 5.4, 4.6, 0.0, 14), hex(BORDEAUX.0), hex(BORDEAUX.1));
}

fn biplan(p: &Plume, vie: Option<f32>) {
    let q = p.va(0.0, 4.6 * onde(vie, 4.4, 0.0)).plie(vec2(0.0, -70.0), -0.07 + 0.045 * onde(vie, 4.4, 1.3), 1.0, 1.0);
    let q3 = q.trait_de(3.4); let (toile, bois) = ((0xFFFBEE, 0xF3DAC2), (0xF3BE92, 0xC07C5E));
    // Les roues et leur jambe.
    barre(&q3, (28.0, -40.0), (46.0, -12.0), 3.6, bois.0, bois.1); barre(&q3, (66.0, -42.0), (50.0, -12.0), 3.6, bois.0, bois.1);
    for (x, y, r) in [(66.0f32, -13.0f32, 10.0f32), (48.0, -10.0, 13.0)] {
        q.forme(&ellipse(x, y, r, r, 0.0, 22), hex(0x86626E), hex(0x583A48)); q.trait_de(2.4).forme(&ellipse(x, y, r * 0.52, r * 0.52, 0.0, 16), hex(LAITON.0), hex(LAITON.1));
    }
    // L'empennage du fond, le fuselage, la dérive.
    q.forme(&doux(&[(-84.0, -76.0), (-112.0, -76.0), (-104.0, -90.0), (-82.0, -90.0)], 6.0), hex(toile.0), hex(toile.1));
    let ventre = [(74.0, -36.0), (34.0, -31.0), (-10.0, -36.0), (-60.0, -53.0), (-112.0, -66.0)];
    q.forme(&bords(&[&[(-112.0, -66.0), (-116.0, -73.0), (-110.0, -80.0)], &[(-110.0, -80.0), (-60.0, -86.0), (0.0, -92.0), (40.0, -94.0), (74.0, -90.0)], &[(74.0, -90.0), (78.0, -63.0), (74.0, -36.0)], &ventre]), hex(0xF08C8C), hex(0xA2435A));
    lot(&q, |l| {
        l.etoffe(&courbe(&[(-112.0, -72.0), (-60.0, -68.0), (-6.0, -58.0), (34.0, -53.0), (73.0, -56.0)]), &courbe(&[(-112.0, -69.0), (-60.0, -61.0), (-6.0, -49.0), (34.0, -43.0), (73.0, -46.0)]), hex(0xFFFAEC), hex(0xF1D9C2));
        l.fil(&courbe(&[(-96.0, -78.0), (-76.0, -81.0), (-60.0, -83.0)]), fuseau(4.0), voile(0xFFFFFF, 0.7));
        for k in 0..5 { let x = -88.0 + 17.0 * k as f32; l.fil(&courbe(&[(x, -80.0 - 0.08 * (x + 88.0)), (x + 2.0, -70.0), (x + 1.0, -62.0 + 0.16 * (x + 88.0))]), |_| 1.5, voile(0x7A2C44, 0.4)); }
    });
    let g = q.plie(vec2(-90.0, -80.0), 0.03 * onde(vie, 2.2, 0.0), 1.0, 1.0);
    g.forme(&bords(&[&[(-78.0, -83.0), (-92.0, -104.0), (-106.0, -120.0), (-120.0, -122.0)], &[(-120.0, -122.0), (-125.0, -102.0), (-118.0, -78.0), (-108.0, -72.0)], &[(-108.0, -72.0), (-78.0, -83.0)]]), hex(toile.0), hex(toile.1));
    g.crayon(&courbe(&[(-104.0, -117.0), (-109.0, -98.0), (-106.0, -80.0)]), 2.0);
    lot(&g, |l| { let q = etoile(-97.0, -93.0, 8.0, 0.5, 5, 0.1); l.eventail(vec2(-97.0, -93.0), &q, |_| hex(0xE07F86)); });
    q3.forme(&doux(&[(-76.0, -66.0), (-104.0, -68.0), (-124.0, -52.0), (-120.0, -46.0), (-90.0, -46.0)], 6.0), hex(toile.0), hex(toile.1));
    // Le capot de cuivre, ses ouïes.
    q.forme(&bords(&[&[(66.0, -94.0), (84.0, -92.0), (94.0, -84.0), (97.0, -63.0), (94.0, -44.0), (84.0, -34.0), (66.0, -32.0)], &[(66.0, -32.0), (70.0, -63.0), (66.0, -94.0)]]), hex(0xFFD2A6), hex(0xC0704E));
    lot(&q, |l| {
        for k in 0..4 { let y = -82.0 + 12.0 * k as f32; l.fil(&courbe(&[(74.0, y), (80.0, y + 1.0), (86.0, y + 0.6)]), |_| 3.0, voile(0x7A3A3C, 0.6)); }
        l.fil(&courbe(&[(72.0, -88.0), (82.0, -87.4), (89.0, -82.0)]), fuseau(4.4), voile(0xFFFFFF, 0.8));
    });
    // Le pilote : un ours, son écharpe au vent, son pare-brise.
    let (q, q3) = (&q.va(-12.0, 1.0), &q3.va(-12.0, 1.0));
    q3.forme(&lisse(&[(-62.0, -84.0), (-54.0, -94.0), (-38.0, -97.0), (-20.0, -95.0), (-12.0, -89.0), (-36.0, -84.0)]), hex(0x8E4C58), hex(0x6A3446));
    let v = |k: f32| 7.0 * k * onde(vie, 1.5, -4.0 * k);
    let axe = courbe(&[(-44.0, -98.0), (-60.0, -106.0 + v(0.3)), (-74.0, -112.0 + v(0.55)), (-86.0, -126.0 + v(0.8)), (-106.0, -138.0 + v(1.0))]);
    echarpe(q3, &axe, 11.0, 17.0, (0xFFDD8C, 0xF0AE5E), 5);
    let ours = q.plie(vec2(-38.0, -92.0), 0.05 * onde(vie, 4.4, 2.4), 1.0, 1.0);
    q3.forme(&lisse(&[(-56.0, -89.0), (-54.0, -100.0), (-38.0, -105.0), (-22.0, -99.0), (-19.0, -90.0), (-36.0, -87.0)]), hex(0xFFDD8C), hex(0xF0AE5E));
    let tete = ours.va(-38.0, -114.0).echelle(0.98);
    frimousse(&tete, 1, 0.9, vie); lunettes(&tete, 0.9, CUIR);
    q3.forme(&bords(&[&[(-14.0, -91.0), (-8.0, -104.0), (-1.0, -109.0)], &[(-1.0, -109.0), (3.0, -100.0), (2.0, -92.0), (-14.0, -91.0)]]), hex(0xDDF5FA), hex(0x9CCBE8));
    let (q, q3) = (&q.va(12.0, -1.0), &q3.va(12.0, -1.0));
    // Les ailes, vues un peu d'en haut, le bout rond : `s` le long de l'envergure, `c` dans la corde (de -1 à 1).
    let aile = |p: &Plume, a: (f32, f32), b: (f32, f32), haute: bool| {
        let large = |s: f32| (1.0 - ((s - 0.5).abs() * 2.0).powi(if haute || s > 0.5 { 5 } else { 30 })).max(0.0).sqrt();
        let at = |s: f32, c: f32| Vec2::from(a).lerp(b.into(), s) + vec2(33.0, 2.0) * c * large(s);
        let tour: Vec<Vec2> = [0.0, 0.006, 0.03, 0.07, 0.13, 0.21, 0.32, 0.68, 0.79, 0.87, 0.93, 0.97, 0.994, 1.0].iter().map(|&s| at(s, 1.0)).chain([0.994, 0.97, 0.93, 0.87, 0.79, 0.68, 0.32, 0.21, 0.13, 0.07, 0.03, 0.006].iter().map(|&s| at(s, -1.0))).collect();
        p.va(0.0, 6.4).trait_de(3.4).forme(&tour, hex(bois.0), hex(bois.1)); p.trait_de(3.4).forme(&tour, hex(toile.0), hex(toile.1));
        lot(p, |l| {
            for (a, b) in [(0.76, 0.88), (0.12, 0.24)] { if a > 0.5 || haute { l.etoffe(&[at(a, 0.95), at(b, 0.95)], &[at(a, -0.95), at(b, -0.95)], hex(0xF08C8C), hex(0xD96A76)); } }
            for k in 1..8 { let s = k as f32 / 8.0; l.fil(&[at(s, -0.9), at(s, 0.9)], |_| 1.3, voile(0xA8705E, 0.36)); }
            l.fil(&[0.16, 0.24, 0.5, 0.76, 0.84].map(|s| at(s, 0.8)), fuseau(4.0), voile(0xFFFFFF, 0.95));
            if haute { let m = at(0.5, -0.06); l.plein(&ellipse(m.x, m.y, 15.0, 12.0, 0.0, 22), hex(0x86D6C6), hex(0x55AFA6)); }
        });
    };
    let mat = |a: (f32, f32), b: (f32, f32)| barre(q3, a, b, 3.4, bois.0, bois.1);
    mat((30.0, -88.0), (34.0, -128.0)); mat((68.0, -86.0), (74.0, -132.0));
    aile(q, (40.0, -54.0), (0.0, -14.0), false);
    comble(q, &[(-4.0, -116.0), (48.0, -112.0), (28.0, -22.0), (-22.0, -24.0)]);
    lot(q, |l| for (a, b) in [((2.0, -104.0), (22.0, -24.0)), ((40.0, -100.0), (-14.0, -28.0))] { l.crayon(&poly(&[a, b]), 1.6); });
    mat((-1.0, -102.0), (-15.0, -26.0)); mat((40.0, -98.0), (24.0, -22.0));
    aile(q, (80.0, -165.0), (16.0, -99.0), true);
    // L'hélice et sa casserole.
    helice(q3, vec2(104.0, -64.0), vec2(1.0, -40.0), vec2(9.0, 0.0), 13.0, bois, vie, 0.7);
    q3.forme(&bords(&[&[(97.0, -74.0), (108.0, -72.0), (116.0, -64.0), (108.0, -56.0), (97.0, -54.0)], &[(97.0, -54.0), (99.0, -64.0), (97.0, -74.0)]]), hex(LAITON.0), hex(LAITON.1));
}

/// Le chat du dirigeable, sa veste et sa casquette.
fn capitaine(q: &Plume, vie: Option<f32>) {
    let chat = q.va(-50.0, -92.0 + 0.8 * onde(vie, 2.4, 0.0)).plie(vec2(0.0, 14.0), 0.05 * onde(vie, 5.4, 0.0), 1.0, 1.0).echelle(0.82);
    chat.trait_de(3.4).forme(&lisse(&[(-20.0, 32.0), (-16.0, 16.0), (0.0, 10.0), (16.0, 16.0), (20.0, 32.0)]), hex(0x7C8CD8), hex(0x5866B0)); frimousse(&chat, 4, -0.9, vie);
    chat.trait_de(3.4).forme(&bords(&[&[(-18.0, -11.0), (-19.0, -21.0), (0.0, -27.0), (19.0, -21.0), (15.0, -10.0)], &[(15.0, -10.0), (-2.0, -13.0), (-18.0, -11.0)]]), hex(0xFFFDF2), hex(0xE6DCEA));
    chat.trait_de(3.0).forme(&bords(&[&[(-23.0, -8.0), (-18.0, -13.0), (0.0, -15.6), (15.0, -12.0)], &[(15.0, -12.0), (0.0, -9.6), (-12.0, -7.0), (-23.0, -8.0)]]), hex(0x5866B0), hex(0x3F4A8C));
    chat.rond(-3.0, -18.0, 2.6, hex(0xF6C878));
}

/// Une vitre allumée, dont la flamme respire : son haut, son bas.
fn fenetre(vie: Option<f32>, k: f32) -> (Color, Color) { let a = 0.75 + 0.25 * onde(vie, 3.0, k); (mele(0xFFF6C4, 0xFFE58E, a), mele(0xFFD07A, 0xF9AE58, a)) }

/// La coque du dirigeable : ses virures, son liston de laiton, ses hublots allumés.
fn coque(q: &Plume, vie: Option<f32>) {
    let q3 = q.trait_de(3.4);
    let pont = [(-108.0, -94.0), (-92.0, -79.0), (-58.0, -73.0), (0.0, -71.0), (52.0, -73.0), (86.0, -86.0)];
    q.forme(&bords(&[&pont, &[(86.0, -86.0), (84.0, -62.0), (68.0, -40.0)], &[(68.0, -40.0), (24.0, -28.0), (-36.0, -28.0), (-76.0, -44.0), (-98.0, -68.0), (-108.0, -94.0)]]), hex(0xF2B688), hex(0xA9624E));
    lot(q, |l| {
        l.etoffe(&courbe(&[(-85.0, -55.0), (-50.0, -44.0), (0.0, -41.0), (46.0, -43.0), (74.0, -50.0)]), &courbe(&[(-76.0, -46.0), (-46.0, -33.0), (0.0, -29.6), (40.0, -33.0), (67.0, -41.0)]), hex(0xC4606E), hex(0x9A4358));
        l.fil(&courbe(&[(-86.0, -56.0), (-50.0, -45.0), (0.0, -42.0), (46.0, -44.0), (75.0, -51.0)]), |_| 2.4, hex(0xFFEFD0));
        l.fil(&courbe(&[(-96.0, -69.0), (-56.0, -61.0), (0.0, -58.0), (50.0, -60.0), (82.0, -68.0)]), |_| 1.5, voile(0x7A3C3C, 0.45));
    });
    let liston: Vec<Vec2> = courbe(&pont).into_iter().map(|v| v + vec2(0.0, 1.0)).collect();
    membre(&q3, &liston, |_| 9.6, hex(LAITON.0), hex(LAITON.1));
    for (k, x) in [-62.0f32, -31.0, 0.0, 31.0, 60.0].into_iter().enumerate() {
        let y = -56.6 - 0.0011 * x * x;
        q3.forme(&ellipse(x, y, 9.4, 9.4, 0.0, 16), hex(LAITON.0), hex(LAITON.1));
        let (a, b) = fenetre(vie, k as f32 * 1.3);
        q3.trait_de(2.2).forme(&ellipse(x, y, 6.2, 6.2, 0.0, 12), a, b);
    }
    lot(q, |l| for x in [-62.0f32, -31.0, 0.0, 31.0, 60.0] { l.rond(x - 2.0, -59.0 - 0.0011 * x * x, 1.8, 1.4, voile(0xFFFFFF, 0.85)); });
}

fn dirigeable(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0); let q = p.va(2.0 * onde(vie, 9.0, 0.0), 3.4 * onde(vie, 6.0, 0.0)).plie(vec2(0.0, -178.0), 0.018 * onde(vie, 7.4, 0.8), 1.0, 1.0);
    let q3 = q.trait_de(3.4);
    // L'enveloppe : `v` du nez (0) à la queue (1), `f` tout autour (de -PI/2, le dessus, à PI/2, le dessous).
    let rayon = |v: f32| 68.0 * (PI * v.powf(0.8)).sin().max(0.0).powf(0.5 + 0.42 * v);
    let at = |v: f32, f: f32| { let r = rayon(v); vec2(-160.0 + 302.0 * v - 0.2 * r * f.cos() * (1.0 - 1.6 * v), -178.0 + r * f.sin()) };
    let ligne = |f: f32, a: f32, b: f32, n: usize| (0..=n).map(|i| at(a + (b - a) * (i as f32 / n as f32).powf(if a == 0.0 { 1.8 } else { 1.0 }), f)).collect::<Vec<_>>();
    let anneau = |v: f32| (0..=8).map(|i| at(v, -PI * 0.5 + PI * i as f32 / 8.0)).collect::<Vec<_>>();
    // Les gouvernes de la queue, dessus et dessous.
    let g = 0.03 * onde(vie, 5.0, 0.0);
    for s in [-1.0f32, 1.0] {
        let y = |d: f32| -178.0 + s * d; let k = q.plie(vec2(100.0, y(40.0)), g * s, 1.0, 1.0);
        k.forme(&bords(&[&[(78.0, y(44.0)), (98.0, y(66.0)), (122.0, y(74.0)), (148.0, y(72.0))], &[(148.0, y(72.0)), (153.0, y(50.0)), (143.0, y(18.0))], &[(143.0, y(18.0)), (110.0, y(20.0)), (78.0, y(44.0))]]), hex(BORDEAUX.0), hex(BORDEAUX.1));
        lot(&k, |l| {
            for x in [112.0f32, 128.0] { l.crayon(&courbe(&[(x - 4.0, y(28.0)), (x + 1.0, y(48.0)), (x + 2.0, y(70.0))]), 2.2); }
            l.fil(&courbe(&[(104.0, y(64.0)), (122.0, y(69.0)), (142.0, y(67.6))]), fuseau(3.4), voile(0xFFFFFF, if s < 0.0 { 0.7 } else { 0.25 }));
        });
    }
    comble(&q, &[(-88.0, -145.0), (60.0, -145.0), (70.0, -66.0), (-84.0, -66.0)]);
    let mut tour = ligne(-PI * 0.5, 0.0, 1.0, 30);
    tour.extend(ligne(PI * 0.5, 0.0, 1.0, 30).into_iter().rev().skip(1));
    let tour: Vec<Vec2> = epure(&tour, 0.16).into_iter().map(|i| tour[i]).collect();
    q.forme(&tour, WHITE, WHITE);
    lot(&q, |l| {
        for k in 0..7 {
            let (c, d) = [(0xA6E2D2, 0x7CC9BC), (0xFFFDF2, 0xFFF3DC), (0xFFB0A2, 0xF08A8A), (0xFFF9E6, 0xFBE6CC), (0x9FDCCC, 0x68BBB0), (0xF9E4CC, 0xEBC8B8), (0xD87C82, 0xB25A6E)][k];
            let (a, b) = (-PI * 0.5 + PI * k as f32 / 7.0, -PI * 0.5 + PI * (k + 1) as f32 / 7.0);
            l.etoffe(&ligne(a, 0.0, 1.0, 13), &ligne(b, 0.0, 1.0, 13), hex(c), hex(d));
        }
        // Les coutures, l'ombre du ventre et de la queue, le grand reflet.
        for k in 1..7 { l.fil(&ligne(-PI * 0.5 + PI * k as f32 / 7.0, 0.05, 0.97, 8), |_| 1.5, voile(0x6A3C44, 0.55)); }
        l.etoffe(&ligne(0.3, 0.04, 1.0, 12), &ligne(1.52, 0.04, 1.0, 12), voile(0x6A4A94, 0.0), voile(0x6A4A94, 0.42));
        l.fil(&ligne(-0.92, 0.12, 0.42, 12), fuseau(9.0), voile(0xFFFFFF, 0.8)); l.fil(&ligne(-0.92, 0.46, 0.51, 3), |_| 6.0, voile(0xFFFFFF, 0.7));
        // Le nez et la queue de laiton.
        for (a, b) in [(0.0, 0.055), (0.955, 1.0)] { for k in 0..6 { let (f, g) = (-PI * 0.5 + PI * k as f32 / 6.0, -PI * 0.5 + PI * (k + 1) as f32 / 6.0); l.etoffe(&ligne(f, a, b, 4), &ligne(g, a, b, 4), mele(0xFFE7A6, 0xD8954C, k as f32 / 6.0), mele(0xFFE7A6, 0xD8954C, (k + 1) as f32 / 6.0)); } }
    });
    lot(&q, |l| for v in [0.055, 0.24, 0.52, 0.78, 0.955] {
        let large = v > 0.1 && v < 0.9;
        l.fil(&anneau(v), |_| if large { 7.0 } else { 4.0 }, p.encre);
        if large { l.fil(&anneau(v), |_| 3.2, hex(0xF6C878)); }
    });
    cercle(&q, &tour, 4.5);
    // Le médaillon : un soleil denté, qui tourne à peine.
    q3.forme(&ellipse(-51.0, -180.0, 25.0, 25.0, 0.0, 26), hex(LAITON.0), hex(LAITON.1)); q3.trait_de(2.6).forme(&ellipse(-51.0, -180.0, 19.6, 19.6, 0.0, 22), hex(0x8FA8E6), hex(0x6B78C4));
    lot(&q, |l| {
        l.eventail(vec2(-51.0, -180.0), &engrenage(-51.0, -180.0, 14.6, 10, 0.25 * t), |v| mele(0xFFF3C0, 0xF6BC62, (v.y + 195.0) / 30.0)); l.rond(-51.0, -180.0, 7.6, 7.6, hex(0x7886CE));
        let e = etoile(-51.0, -180.0, 6.4, 0.48, 5, 0.0);
        l.eventail(vec2(-51.0, -180.0), &e, |_| hex(0xFFF9E4));
    });
    // Les cordages : des festons sous le ventre, des suspentes jusqu'au pont.
    let bas = |k: usize| at(0.2 + 0.1 * k as f32, 0.95);
    lot(&q, |l| for (k, x) in [(0usize, -92.0f32), (1, -66.0), (2, -34.0), (3, 0.0), (4, 30.0), (5, 62.0), (5, 76.0)] {
        l.fil(&[bas(k), vec2(x, if x > 70.0 { -82.0 } else { -76.0 })], |_| 2.2, p.encre);
        if x > 70.0 { break; }
        let (a, b) = (at(0.15 + 0.1 * k as f32, 0.42), at(0.25 + 0.1 * k as f32, 0.42));
        l.fil(&(0..=6).map(|i| { let u = i as f32 / 6.0; a.lerp(b, u) + vec2(0.0, (bas(k).y - a.y) * 4.0 * u * (1.0 - u)) }).collect::<Vec<_>>(), |_| 2.0, hex(0x7A4C4C));
        for v in [if k == 5 { b } else { bas(k) }, a] { l.rond(v.x, v.y, 2.8, 2.8, hex(0xF6C878)); }
    });
    // Le moteur sous la quille, la grande hélice de poupe.
    barre(&q3, (-14.0, -30.0), (-14.0, -16.0), 5.0, LAITON.0, LAITON.1);
    helice(&q3, vec2(14.0, -12.0), vec2(0.6, -15.0), vec2(4.4, 0.0), 8.0, LAITON, vie, 0.7);
    q3.forme(&lisse(&[(-38.0, -12.0), (-28.0, -20.0), (-4.0, -20.0), (13.0, -15.0), (13.0, -9.0), (-4.0, -4.0), (-28.0, -4.0)]), hex(CUIVRE.0), hex(CUIVRE.1));
    q.ligne(&courbe(&[(-28.0, -16.0), (-16.0, -17.4), (-4.0, -16.6)]), 2.4, voile(0xFFFFFF, 0.7)); barre(&q3, (76.0, -58.0), (102.0, -58.0), 5.0, LAITON.0, LAITON.1);
    // La cabine et sa cheminée ; le chat capitaine à la barre.
    barre(&q3, (55.0, -98.0), (55.0, -114.0), 6.0, CUIVRE.0, CUIVRE.1); q3.forme(&boite(22.0, -98.0, 44.0, 30.0), hex(0xFFF9E8), hex(0xEFD2BC));
    q3.forme(&doux(&[(16.0, -96.0), (24.0, -107.0), (64.0, -107.0), (72.0, -96.0)], 4.0), hex(BORDEAUX.0), hex(BORDEAUX.1));
    for x in [28.0, 46.0] { q3.trait_de(2.4).forme(&arrondi(x, -91.0, 13.0, 12.0, 3.0), fenetre(vie, x).0, fenetre(vie, x).1); }
    capitaine(&q, vie);
    let a = 0.4 * onde(vie, 5.4, 0.0);
    lot(&q, |l| for k in 0..4 { let v = Vec2::from_angle(a + k as f32 * PI / 4.0) * 12.6; l.fil(&[vec2(-80.0, -86.0) - v, vec2(-80.0, -86.0) + v], |_| 2.6, hex(0x9A5A4C)); });
    cercle(&q, &ellipse(-80.0, -86.0, 9.0, 9.0, 0.0, 18), 5.6);
    q.ligne(&{ let mut e = ellipse(-80.0, -86.0, 9.0, 9.0, 0.0, 18); e.push(e[0]); e }, 2.4, hex(0xF0B888));
    coque(&q, vie);
    helice(&q3, vec2(103.0, -58.0), vec2(1.0, -31.0), vec2(8.0, 0.0), 12.0, CREME, vie, 0.9);
    q3.forme(&ellipse(104.0, -58.0, 5.6, 5.6, 0.0, 14), hex(BORDEAUX.0), hex(BORDEAUX.1));
    // Les lanternes, à la proue et à la poupe.
    for (x, y, s) in [(-116.0f32, -88.0f32, 1.0f32), (92.0, -101.0, -1.0)] {
        q.crayon(&courbe(&[(x + s * 9.0, y - 6.0), (x + s * 6.0, y - 14.0), (x, y - 13.0)]), 3.0);
        let k = q3.plie(vec2(x, y - 12.0), 0.12 * onde(vie, 2.7, x), 1.0, 1.0);
        lueur(&k, x, y, 24.0, 24.0, voile(0xFFE08A, 0.56 + 0.19 * onde(vie, 3.0, x)));
        k.trait_de(2.8).forme(&ellipse(x, y, 7.4, 8.6, 0.0, 16), hex(0xFFF6C8), hex(0xFFBE62));
        k.trait_de(2.4).forme(&arrondi(x - 5.0, y - 12.0, 10.0, 4.6, 1.8), hex(CUIVRE.0), hex(CUIVRE.1));
    }
}
