//! « Le Kiosque à musique » : un concert dans un parc, un soir d'été. La surprise : une portée dorée traverse le cadre,
//! et les notes s'y envolent.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Le Kiosque à musique",
    objets: [
        Objet { nom: "Les maracas", pluriel: true, l: 138.0, h: 128.0, x: 437.0, y: 783.0, g: 0.96, pose: Pose::Sol, numero: (-36.0, -92.0), dessin: maracas },
        Objet { nom: "La flûte de pan", pluriel: false, l: 122.0, h: 156.0, x: 574.0, y: 316.0, g: 0.96, pose: Pose::Air, numero: (8.0, -84.0), dessin: flute },
        Objet { nom: "Le métronome", pluriel: false, l: 100.0, h: 124.0, x: 214.0, y: 637.0, g: 0.9, pose: Pose::Sol, numero: (-4.0, -40.0), dessin: metronome },
        Objet { nom: "La trompette", pluriel: false, l: 184.0, h: 98.0, x: 373.0, y: 641.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -13.0), dessin: trompette },
        Objet { nom: "L'accordéon", pluriel: false, l: 208.0, h: 134.0, x: 265.0, y: 786.0, g: 0.92, pose: Pose::Sol, numero: (0.0, -60.0), dessin: accordeon },
        Objet { nom: "Le saxophone", pluriel: false, l: 142.0, h: 226.0, x: 568.0, y: 783.0, g: 0.97, pose: Pose::Sol, numero: (6.0, -38.0), dessin: saxophone },
        Objet { nom: "Le gramophone", pluriel: false, l: 160.0, h: 217.0, x: 93.0, y: 777.0, g: 0.98, pose: Pose::Sol, numero: (-6.0, -30.0), dessin: gramophone },
        Objet { nom: "La harpe", pluriel: false, l: 168.0, h: 311.0, x: 97.0, y: 522.0, g: 1.0, pose: Pose::Sol, numero: (-8.0, -52.0), dessin: harpe },
        Objet { nom: "La batterie", pluriel: false, l: 234.0, h: 207.0, x: 272.0, y: 510.0, g: 0.93, pose: Pose::Sol, numero: (0.0, -50.0), dessin: batterie },
        Objet { nom: "Le piano", pluriel: false, l: 252.0, h: 225.0, x: 511.0, y: 543.0, g: 1.0, pose: Pose::Sol, numero: (-12.0, -138.0), dessin: piano },
    ],
    ordre: [1, 8, 7, 9, 2, 3, 6, 5, 4, 0],
    vide: [(0xF1D3C4, 0x93604F), (0xF1D3C4, 0x93604F)],
    encre: 0x4B352A,
    ombre: (0x6B4630, 0.24),
    decor,
    devant,
};

/// Clair et foncé des couleurs du concert : laiton, crème, vert-de-gris, rose thé, acajou.
type Duo = (u32, u32);
const LAITON: Duo = (0xFFE9A2, 0xE9A544);
const CREME: Duo = (0xFFFBEE, 0xF0DDC0);
const VERDET: Duo = (0xB5E2CF, 0x78BBA7);
const ROSE: Duo = (0xFFCFC4, 0xEB9490);
const ACAJOU: Duo = (0xD98E62, 0xA45A40);

// ------ Quelques outils de plus -------------------------------------------------------------------

/// Des détails groupés en un seul envoi, sans trait, absents de la silhouette.
struct Lot<'a>(&'a Plume, Mesh);

fn lot(p: &Plume, f: impl FnOnce(&mut Lot)) {
    if matches!(p.mode, Mode::Peint(_)) {
        let mut l = Lot(p, Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None });
        f(&mut l);
        l.envoie();
    }
}

impl Lot<'_> {
    fn envoie(&mut self) {
        if !self.1.indices.is_empty() { draw_mesh(&self.1); }
        self.1.vertices.clear();
        self.1.indices.clear();
    }

    fn sommet(&mut self, v: Vec2, c: Color) {
        let q = self.0.p(v.x, v.y);
        self.1.vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, self.0.teinte(c)));
    }

    /// Une forme convexe, ou presque, de la couleur `a` en haut à `b` en bas.
    fn plein(&mut self, f: &[Vec2], a: Color, b: Color) {
        if self.1.indices.len() + 3 * f.len() > 4800 { self.envoie(); }
        let (y0, y1) = f.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        let k = self.1.vertices.len() as u16;
        for &v in f {
            let u = (v.y - y0) / (y1 - y0).max(0.01);
            self.sommet(v, Color { a: a.a + (b.a - a.a) * u, ..mix(a, b, u) });
        }
        self.1.indices.extend((1..f.len() as u16 - 1).flat_map(|i| [k, k + i, k + i + 1]));
    }

    fn uni(&mut self, f: &[Vec2], c: Color) { self.plein(f, c, c); }

    fn rond(&mut self, x: f32, y: f32, r: f32, c: Color) { self.uni(&ellipse(x, y, r, r, 0.0, if r > 5.0 { 20 } else { 12 }), c); }

    /// Une étoffe tendue entre deux lignes de même longueur, de la couleur `ca` à la couleur `cb`.
    fn bande(&mut self, a: &[Vec2], b: &[Vec2], ca: Color, cb: Color) {
        if self.1.indices.len() + 6 * a.len() > 4800 { self.envoie(); }
        for (i, (&u, &v)) in a.iter().zip(b).enumerate() {
            let k = self.1.vertices.len() as u16;
            self.sommet(u, ca);
            self.sommet(v, cb);
            if i > 0 { self.1.indices.extend([k - 2, k - 1, k, k - 1, k + 1, k]); }
        }
    }

    /// Un fil d'épaisseur `ep(k)`, de 0 à 1 le long de `q`.
    fn trait_(&mut self, q: &[Vec2], ep: impl Fn(f32) -> f32, c: Color) {
        let r = epure(q, 0.12);
        let q: Vec<(Vec2, f32)> = r.iter().map(|&i| (q[i], i as f32 / (q.len() - 1).max(1) as f32)).collect();
        let bord = |s: f32| -> Vec<Vec2> { (0..q.len()).map(|i| q[i].0 + (q[(i + 1).min(q.len() - 1)].0 - q[i.saturating_sub(1)].0).normalize_or_zero().perp() * (s * 0.5 * ep(q[i].1))).collect() };
        self.bande(&bord(1.0), &bord(-1.0), c, c);
    }

    fn fil(&mut self, q: &[Vec2], ep: f32, c: Color) { self.trait_(q, |_| ep, c); }

    /// Un reflet ou un pli : un trait qui s'effile à ses deux bouts.
    fn reflet(&mut self, q: &[(f32, f32)], ep: f32, c: Color) {
        let v = courbe(q);
        self.trait_(&v, |k| ep * (k * PI).sin().max(0.0).powf(0.5), c);
    }

    /// Une lueur ronde, éteinte à son bord.
    fn halo(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        if self.1.indices.len() > 4700 { self.envoie(); }
        let k = self.1.vertices.len() as u16;
        self.sommet(vec2(x, y), c);
        for i in 0..18u16 {
            let d = Vec2::from_angle(i as f32 / 18.0 * TAU);
            self.sommet(vec2(x + rx * d.x, y + ry * d.y), alpha(c, 0.0));
            self.1.indices.extend([k, k + 1 + i, k + 1 + (i + 1) % 18]);
        }
    }
}

fn seg(a: (f32, f32), b: (f32, f32)) -> [Vec2; 2] { [a.into(), b.into()] }

fn boite(x0: f32, y0: f32, x1: f32, y1: f32) -> [Vec2; 4] {
    [vec2(x0, y0), vec2(x1, y0), vec2(x1, y1), vec2(x0, y1)]
}

/// Une feuille ou un pétale, de `l` de long, tourné de `a`.
fn amande(x: f32, y: f32, l: f32, e: f32, a: f32) -> [Vec2; 6] {
    let r = Vec2::from_angle(a);
    [(0.0, 0.0), (0.27, -0.47), (0.66, -0.45), (1.0, 0.0), (0.66, 0.45), (0.27, 0.47)].map(|(u, v)| vec2(x, y) + r.rotate(vec2(u * l, v * e)))
}

/// Un polygone aux coins émoussés.
fn adouci(v: &[(f32, f32)], r: f32) -> Vec<Vec2> {
    let (q, n) = (poly(v), v.len());
    (0..n).flat_map(|i| {
        let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
        let (u, v) = (b + (a - b).normalize_or_zero() * r, b + (c - b).normalize_or_zero() * r);
        [u, b.lerp(u.lerp(v, 0.5), 0.55), v]
    }).collect()
}

// ------ Le décor ----------------------------------------------------------------------------------

/// L'axe du kiosque ; le soleil descend derrière, au bout de l'allée.
const CX: f32 = 324.0;
const SOLEIL: Vec2 = vec2(CX, 338.0);

/// Un point du plancher : `a`, l'angle depuis le fond (PI : devant) ; `k`, la part du rayon.
fn plancher(a: f32, k: f32) -> Vec2 {
    vec2(CX + 300.0 * k * a.sin(), 518.0 - 42.0 * k * a.cos())
}

/// Un point sous le toit, vu d'en bas : le fond est plus bas que le devant.
fn avancee(a: f32, k: f32) -> Vec2 {
    vec2(CX + 308.0 * k * a.sin(), 160.0 + 30.0 * k * a.cos())
}

/// Un arc de `a` à `b`, en `n` pas.
fn arc(f: impl Fn(f32) -> Vec2, a: f32, b: f32, n: usize) -> Vec<Vec2> {
    (0..=n).map(|i| f(a + (b - a) * i as f32 / n as f32)).collect()
}

fn bas(v: &[Vec2], d: f32) -> Vec<Vec2> {
    v.iter().map(|q| vec2(q.x, q.y + d)).collect()
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    ciel(p, t);
    parc(p, t);
    gravier(p, t);
    estrade(p, t);
    toit(p, t);
    if e.surprise() > 0.0 { portee(p, t, e.surprise()); }
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0xF3BFB4), (110.0, 0xF9D3B8), (240.0, 0xFFE8BE), (400.0, 0xFFF6D8)]);
    lot(p, |l| {
        for (k, (x, y, w, h, a)) in [(60.0f32, 44.0f32, 120.0f32, 17.0f32, 0.75f32), (590.0, 66.0, 130.0, 18.0, 0.75), (150.0, 20.0, 90.0, 9.0, 0.5), (500.0, 24.0, 100.0, 10.0, 0.5), (70.0, 236.0, 130.0, 13.0, 0.7), (560.0, 250.0, 140.0, 14.0, 0.7), (330.0, 226.0, 120.0, 8.0, 0.6)].into_iter().enumerate() {
            let x = x + (8.0 + h * 0.6) * (t * 0.07 + k as f32 * 1.9).sin();
            let s = if k % 2 == 0 { w } else { -w };
            let f: Vec<Vec2> = lisse(&[(1.0, 0.0), (0.5, 0.22), (-0.1, 0.3), (-0.6, 0.2), (-1.0, 0.0), (-0.72, -0.3), (-0.5, -0.42), (-0.36, -0.8), (-0.12, -1.0), (0.1, -0.84), (0.22, -0.56), (0.42, -0.6), (0.62, -0.3)]).iter().map(|v| vec2(x + v.x * s, y + v.y * h)).collect();
            l.plein(&f, voile(0xFFF6E6, a), voile(0xFFDCC8, a * 0.7));
        }
        // Quelques hirondelles, très haut.
        for (k, (x, y, r)) in [(150.0f32, 66.0f32, 8.0f32), (184.0, 44.0, 6.0), (118.0, 98.0, 6.5), (486.0, 52.0, 7.0), (520.0, 84.0, 8.0), (84.0, 214.0, 5.0), (560.0, 212.0, 5.0)].into_iter().enumerate() {
            let (x, y) = (x + 16.0 * (t * 0.16 + k as f32 * 2.0).sin(), y + 6.0 * (t * 0.23 + k as f32).cos());
            let b = r * (0.42 + 0.3 * (t * 2.6 + k as f32 * 1.7).sin());
            for s in [-1.0f32, 1.0] { l.trait_(&courbe(&[(x, y), (x + s * r * 0.5, y - b), (x + s * r * 1.3, y - b * 0.3)]), |u| 2.6 * (1.0 - u) + 0.6, voile(0x9E6A74, 0.62)); }
        }
        l.halo(SOLEIL.x, SOLEIL.y, 330.0, 210.0, voile(0xFFFBE2, 1.0));
        l.halo(SOLEIL.x, SOLEIL.y, 90.0, 84.0, voile(0xFFFFFF, 0.9));
    });
}

/// Un arbre rond d'une allée : `r`, son rayon ; `s`, le côté du soleil ; `v`, sa part de brume.
fn arbre(l: &mut Lot, x: f32, y: f32, r: f32, s: f32, v: f32) {
    let c = |c: u32| mele(c, 0xF6EDB8, v);
    let m = y - r * 1.55;
    l.plein(&[vec2(x - r * 0.09, m), vec2(x + r * 0.09, m), vec2(x + r * 0.12, y), vec2(x - r * 0.12, y)], c(0xA98262), c(0xB9906C));
    l.plein(&bosses(x, m, r, r * 0.98, 9, 0.09, x), c(0xA8CB86), c(0x6FA57C));
    l.plein(&bosses(x + s * r * 0.26, m - r * 0.24, r * 0.66, r * 0.6, 7, 0.12, x + 1.0), c(0xD3E296), voile(0xB9D788, 0.35));
    for k in 0..(r * 0.34) as u32 {
        let (a, d) = (des(k, x as u32) * TAU, des(k, 7).sqrt() * 0.84);
        let (u, w) = (x + r * d * a.cos(), m + r * d * a.sin());
        let clair = (u - x) * s - (w - m) > -r * 0.1;
        l.uni(&amande(u, w, r * 0.17, r * 0.1, a), if clair { voile(0xECEFAE, 0.75) } else { voile(0x5A9272, 0.45) });
    }
}

fn parc(p: &Plume, t: f32) {
    // Les collines et les bois du lointain, puis la pelouse et l'allée qui mène au jet d'eau.
    sol(p, &[(0.0, 352.0), (90.0, 338.0), (190.0, 358.0), (324.0, 374.0), (458.0, 358.0), (558.0, 338.0), (648.0, 352.0)], 420.0, 0xE3DFB0, 0xF2EBC0);
    degrade(p, 0.0, L, &[(388.0, 0xDDE3A2), (430.0, 0xC3D78F), (520.0, 0xA5C584)]);
    lot(p, |l| {
        for k in 0..15 {
            let x = 24.0 + 43.0 * k as f32;
            l.plein(&bosses(x, 384.0, 25.0, 11.0 + 12.0 * ((x - CX) / 324.0).abs(), 6, 0.14, x), hex(0xCFD69C), hex(0xDDDFA6));
        }
        l.plein(&[vec2(CX - 13.0, 390.0), vec2(CX + 13.0, 390.0), vec2(CX + 122.0, 500.0), vec2(CX - 122.0, 500.0)], hex(0xFFF3CE), hex(0xF7E0B4));
        for s in [-1.0f32, 1.0] {
            // L'ombre des troncs s'allonge vers nous ; puis les arbres en rang, du plus loin au plus près.
            let rang = [(46.0f32, 396.0f32, 13.0f32, 0.55f32), (72.0, 401.0, 19.0, 0.44), (108.0, 408.0, 27.0, 0.33), (156.0, 418.0, 38.0, 0.2), (222.0, 432.0, 53.0, 0.1), (306.0, 452.0, 74.0, 0.0)];
            for &(d, y, r, _) in &rang {
                let (x, k) = (CX + s * d, r * 0.1);
                l.plein(&[vec2(x - k, y), vec2(x + k, y), vec2(x + s * r * 1.4 + k * 3.0, y + r), vec2(x + s * r * 1.4 - k * 3.0, y + r)], voile(0x6E9A68, 0.45), voile(0x6E9A68, 0.0));
            }
            for (d, y, r, v) in rang { arbre(l, CX + s * d, y, r, -s, v); }
        }
        // Le jet d'eau : son bassin, sa gerbe, ses gouttes qui retombent.
        l.plein(&ellipse(CX, 424.0, 58.0, 10.0, 0.0, 28), hex(0xFFF7E4), hex(0xE3CDAE));
        l.plein(&ellipse(CX, 422.0, 50.0, 7.0, 0.0, 28), hex(0xBFE3DC), hex(0xE4F5EC));
        for k in 0..8 {
            let (s, u) = (if k % 2 == 0 { -1.0 } else { 1.0 }, (k / 2) as f32 / 3.0);
            let (d, h) = (18.0 + 30.0 * u, 128.0 - 62.0 * u + 3.0 * (t * 1.1 + k as f32).sin());
            let v: Vec<Vec2> = (0..=10).map(|i| { let k = i as f32 / 10.0; vec2(CX + s * d * k, 421.0 - 4.0 * h * k * (1.0 - k) * (1.25 - 0.5 * k)) }).collect();
            l.fil(&v, 3.6, voile(0xBFE6E2, 0.55));
            l.fil(&v, 1.8, voile(0xFFFFFF, 0.9));
        }
        for (h, w, a) in [(178.0f32, 13.0f32, 0.55f32), (150.0, 20.0, 0.4)] {
            let b = |s: f32| arc(|k| vec2(CX + s * (1.2 + w * k * k * (1.0 - 0.97 * k.powi(5))), 422.0 - h * k), 0.0, 1.0, 10);
            l.bande(&b(-1.0), &b(1.0), voile(0xFFFFFF, a), voile(0xE4F7F4, a));
        }
        for k in 0..44u32 {
            let u = (des(k, 21) + t * (0.34 + 0.1 * des(k, 22))).fract();
            let (d, h) = ((des(k, 23) - 0.5) * 84.0, 120.0 + 64.0 * des(k, 24));
            let (x, y) = (CX + d * u, 420.0 - 4.0 * h * u * (1.0 - u) * if u < 0.5 { 1.0 } else { 0.98 });
            l.uni(&amande(x, y, 5.6, 3.0, PI * 0.5), voile(if k % 3 == 0 { 0xB4E0DE } else { 0xFFFFFF }, 0.95 - 0.4 * u));
        }
        l.halo(CX, 420.0, 70.0, 26.0, voile(0xFFFFFF, 0.5));
        // Les haies taillées et leurs boules, les rosiers.
        for s in [-1.0f32, 1.0] {
            let x = |d: f32| CX + s * d;
            l.plein(&poly(&[(x(128.0), 446.0), (x(134.0), 438.0), (x(330.0), 446.0), (x(330.0), 520.0), (x(128.0), 520.0)]), hex(0xB4D08A), hex(0x7FAE7E));
            l.plein(&poly(&[(x(130.0), 442.0), (x(134.0), 436.0), (x(330.0), 440.0), (x(330.0), 450.0)]), hex(0xDCE6A0), hex(0xC4D991));
            for (d, r) in [(136.0f32, 17.0f32), (318.0, 24.0)] {
                l.plein(&bosses(x(d), 432.0 - r * 0.4, r, r, 8, 0.05, 0.4), hex(0xCBDD93), hex(0x7DAE7C));
                l.plein(&ellipse(x(d) - s * r * 0.3, 432.0 - r * 0.8, r * 0.5, r * 0.4, 0.0, 12), voile(0xF0F2B4, 0.8), voile(0xDDE89E, 0.2));
            }
            for k in 0..16u32 { rose(l, x(150.0 + 160.0 * des(k, 31)), 446.0 + 26.0 * des(k, 32), 3.4 + 2.0 * des(k, 33), k); }
        }
        // Les rayons du couchant passent entre les arbres.
        for (k, a) in [-2.62f32, -2.2, -1.86, -1.28, -0.94, -0.52].into_iter().enumerate() {
            let (d, n) = (Vec2::from_angle(a), 0.05 + 0.012 * (t * 0.3 + k as f32 * 2.0).sin());
            let (u, v) = (SOLEIL + Vec2::from_angle(a - n).rotate(vec2(340.0, 0.0)), SOLEIL + Vec2::from_angle(a + n).rotate(vec2(340.0, 0.0)));
            l.bande(&[SOLEIL + d * 40.0 + d.perp() * 3.0, SOLEIL + d * 40.0 - d.perp() * 3.0], &[v, u], voile(0xFFFBE0, 0.5), voile(0xFFFBE0, 0.0));
        }
    });
}

/// Une petite rose, vue de loin.
fn rose(l: &mut Lot, x: f32, y: f32, r: f32, k: u32) {
    let c = [ROSE, (0xFFE6DA, 0xF6BDB0), (0xF9B4AE, 0xDB7D80)][k as usize % 3];
    l.plein(&ellipse(x, y, r, r * 0.92, 0.0, 9), hex(c.0), hex(c.1));
    l.uni(&ellipse(x + r * 0.1, y - r * 0.1, r * 0.55, r * 0.5, 0.0, 7), hex(c.1));
    l.uni(&ellipse(x - r * 0.05, y - r * 0.2, r * 0.32, r * 0.28, 0.0, 6), hex(c.0));
}

fn gravier(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(520.0, 0xF1DDB0), (610.0, 0xFDF0D2), (700.0, 0xF7DFBC), (H, 0xE2B998)]);
    lot(p, |l| {
        // Le couchant étire l'ombre des colonnes vers nous.
        for d in [-1.0f32, -0.62, -0.24, 0.24, 0.62, 1.0] {
            let (a, b) = (CX + 296.0 * d, CX + 560.0 * d);
            l.bande(&[vec2(a - 8.0, 560.0), vec2(a + 8.0, 560.0)], &[vec2(b - 26.0, H), vec2(b + 26.0, H)], voile(0xA97884, 0.42), voile(0xA97884, 0.12));
        }
        l.halo(CX, 690.0, 250.0, 84.0, voile(0xFFFBE8, 0.75));
        for k in 0..150u32 {
            let u = des(k, 61).powf(0.8);
            let (x, y, r) = (des(k, 62) * L, 600.0 + 204.0 * u, 1.1 + 2.1 * u);
            let c = [0xDDB98A, 0xFFF8E6, 0xCFA67A, 0xE9C99C][k as usize % 4];
            l.uni(&[vec2(x - r, y), vec2(x, y - r * 0.62), vec2(x + r, y), vec2(x, y + r * 0.62)], voile(c, 0.8));
        }
        for (x, y, g) in [(604.0, 664.0, 0.84), (506.0, 696.0, 0.94)] { chaise(l, x, y, g); }
        // L'ombre d'un feuillage, qu'un peu d'air remue.
        for k in 0..64u32 {
            let (s, u) = (if k % 2 == 0 { 0.0 } else { 1.0 }, des(k, 64));
            let d = 210.0 * des(k, 63).powf(1.5);
            let x = (L * s + if s > 0.0 { -d } else { d }) + 2.4 * (t * 0.7 + k as f32 * 0.4).sin();
            l.uni(&amande(x, 640.0 + 156.0 * u, 13.0 + 12.0 * u, 7.0 + 5.0 * u, des(k, 65) * 1.4 - 0.7), voile(0x9E6E74, 0.17));
        }
    });
}

/// Une spirale de fer forgé.
fn boucle(x: f32, y: f32, r: f32, a0: f32, s: f32) -> Vec<Vec2> {
    (0..=14).map(|i| { let k = i as f32 / 14.0; vec2(x, y) + Vec2::from_angle(a0 + s * k * 5.2) * r * (1.0 - 0.8 * k) }).collect()
}

/// Le devant d'un disque vu d'en haut : son bord avant passe à `y` au milieu.
fn galbe(y: f32, rx: f32, ry: f32, a: f32, b: f32, n: usize) -> Vec<Vec2> {
    arc(|k| vec2(CX + rx * k.sin(), y - ry * (1.0 - k.cos())), a, b, n)
}

const QUART: f32 = PI * 0.5;

/// Une chaise de jardin, si pâle qu'elle se fond dans le gravier.
fn chaise(l: &mut Lot, x: f32, y: f32, g: f32) {
    let v = |a: f32, b: f32| vec2(x + a * g, y + b * g);
    let (a, b) = (hex(0xFFF7E8), hex(0xE3C8AC));
    l.halo(x, y, 34.0 * g, 9.0 * g, voile(0x8E5F68, 0.4));
    for (u, w) in [(-17.0, -20.0), (17.0, 20.0), (-10.0, -12.0), (10.0, 12.0)] { l.fil(&[v(u, -34.0), v(w, if w * w > 200.0 { 0.0 } else { -7.0 })], 2.8 * g, b); }
    let dos: Vec<Vec2> = courbe(&[(-18.0, -34.0), (-20.0, -62.0), (-13.0, -80.0), (0.0, -86.0), (13.0, -80.0), (20.0, -62.0), (18.0, -34.0)]).iter().map(|q| v(q.x, q.y)).collect();
    for k in -2..=2 { let u = 6.4 * k as f32; l.fil(&[v(u, -36.0), v(u * 0.94, -83.0 + 0.055 * u * u)], 2.0 * g, a); }
    l.fil(&dos, 3.6 * g, a);
    l.plein(&ellipse(x, y - 33.0 * g, 23.0 * g, 6.4 * g, 0.0, 20), b, b);
    l.plein(&ellipse(x, y - 35.0 * g, 23.0 * g, 6.0 * g, 0.0, 20), a, hex(0xF6E3CB));
}

/// Un panier de roses, suspendu à l'avancée.
fn panier(l: &mut Lot, h: Vec2, t: f32, s: f32) {
    let r = Vec2::from_angle(0.035 * (t * 0.8 + s).sin());
    let v = |x: f32, y: f32| h + r.rotate(vec2(x, y));
    for x in [-15.0, 0.0, 15.0] { l.fil(&[v(0.0, 0.0), v(x, 30.0)], 1.5, hex(0xE0BD8E)); }
    let f = |q: Vec<Vec2>| -> Vec<Vec2> { q.iter().map(|w| v(w.x, w.y)).collect() };
    l.plein(&f(arc(|a| vec2(17.0 * a.cos(), 31.0 + 15.0 * a.sin()), 0.0, PI, 12)), hex(0xF6DDB4), hex(0xD9AE7C));
    for k in 0..9u32 { let a = PI * (k as f32 + 0.5) / 9.0; let q = v(-19.0 * a.cos(), 32.0); l.plein(&amande(q.x, q.y, 11.0 + 9.0 * des(k, 77), 7.0, PI * 0.5 + 0.7 * a.cos()), hex(0xB4D48C), hex(0x7DB07F)); }
    l.plein(&f(bosses(0.0, 27.0, 23.0, 10.0, 8, 0.16, 0.6)), hex(0xC4DC94), hex(0x86B884));
    for k in 0..8u32 { let q = v(-19.0 + 5.4 * k as f32, 26.0 + 7.0 * (des(k, 78) - 0.5)); rose(l, q.x, q.y, 4.2 + 1.2 * des(k, 79), k); }
    l.halo(h.x, h.y + 29.0, 50.0, 36.0, voile(0xFFEFCF, 0.6));
}

fn estrade(p: &Plume, t: f32) {
    lot(p, |l| {
        // Le plafond, dans l'ombre dorée : ses nervures et sa lanterne.
        l.uni(&arc(|a| avancee(a, 1.0), 0.0, TAU, 40), hex(0xE6C3A0));
        l.halo(CX, 172.0, 260.0, 26.0, voile(0xFFF3CE, 0.95));
        for k in 0..18 {
            let a = (k as f32 + 0.5) * TAU / 18.0;
            l.fil(&[avancee(a, 0.12), avancee(a, 1.0)], 2.6, voile(0xC99C78, 0.6));
        }
        l.fil(&arc(|a| avancee(a, 0.55), 0.0, TAU, 32), 2.0, voile(0xC99C78, 0.55));
        // Le plancher, ses lames, le soleil entre les colonnes.
        l.plein(&arc(|a| plancher(a, 1.0), 0.0, TAU, 44), hex(0xEFC28C), hex(0xF9DDB0));
        let dans = |d: f32| {
            let x = |y: f32| CX + d * (y - 370.0) / 148.0;
            let q: Vec<f32> = (0..=42).map(|i| 476.0 + 2.0 * i as f32).filter(|&y| ((x(y) - CX) / 300.0).powi(2) + ((y - 518.0) / 42.0).powi(2) < 1.0).collect();
            (vec2(x(q[0]), q[0]), vec2(x(q[q.len() - 1]), q[q.len() - 1]))
        };
        for (a, b) in [(-250.0f32, -196.0f32), (-150.0, -84.0), (-52.0, 52.0), (84.0, 150.0), (196.0, 250.0)] {
            let (u, v) = (dans(a), dans(b));
            l.bande(&[u.0, v.0], &[u.1, v.1], voile(0xFFFBE4, 0.85), voile(0xFFF4CE, 0.25));
        }
        for k in -9..=9 {
            let (a, b) = dans(k as f32 * 29.0 + 14.0);
            l.fil(&[a, b], 1.5, voile(0xC48E5E, 0.55));
        }
        // Le soubassement : des panneaux ajourés, entre des piliers clairs.
        let devant = |d: f32, a: f32, b: f32, n: usize| bas(&arc(|a| plancher(a, 1.0), a, b, n), d);
        l.bande(&devant(50.0, QUART, 3.0 * QUART, 30), &devant(84.0, QUART, 3.0 * QUART, 30), voile(0x8E5F68, 0.46), voile(0x8E5F68, 0.0));
        l.bande(&devant(0.0, QUART, 3.0 * QUART, 30), &devant(56.0, QUART, 3.0 * QUART, 30), hex(0xFFF3DE), hex(0xE3C5A2));
        for k in 0..16 {
            let (a, b) = (QUART + PI * (k as f32 + 0.14) / 16.0, QUART + PI * (k as f32 + 0.86) / 16.0);
            let (u, v) = (devant(17.0, a, b, 4), devant(48.0, a, b, 4));
            l.bande(&u, &v, hex(0x8EBFAB), hex(0xA9D3BE));
            for (i, j) in [(0, 2), (2, 4), (2, 0), (4, 2)] { l.fil(&[u[i], v[j]], 1.8, hex(0xFFF3DE)); }
        }
        for (a, b, c) in [(-1.0, 8.4, 0xFFFAEC), (8.4, 11.0, 0xD8B48E)] { l.bande(&devant(a, QUART, 3.0 * QUART, 30), &devant(b, QUART, 3.0 * QUART, 30), hex(c), hex(c)); }
        // Au pied, un massif de roses de chaque côté des marches.
        for k in 0..26u32 {
            let s = if k % 2 == 0 { -1.0 } else { 1.0 };
            let (d, r) = (188.0 + 12.0 * (k / 2) as f32, 11.0 + 8.0 * des(k, 71));
            let y = 574.0 + 42.0 * (1.0 - (d / 302.0).powi(2)).max(0.0).sqrt();
            l.plein(&bosses(CX + s * d, y - r * 0.4, r * 1.2, r, 7, 0.14, k as f32), hex(0xB9D48E), hex(0x74A878));
            for j in 0..2 { rose(l, CX + s * (d + 16.0 * des(k * 5 + j, 72) - 8.0), y - r * (0.2 + 0.9 * des(k * 5 + j, 73)), 3.6 + 1.8 * des(k * 5 + j, 74), k + j); }
        }
        // Trois marches et leur tapis, de la plus basse à la plus haute.
        for (y, rx, ry) in [(650.0f32, 172.0f32, 40.0f32), (619.0, 142.0, 34.0), (589.0, 112.0, 28.0)] {
            let g = |d: f32, m: f32| galbe(y + d, rx, ry, -m, m, 24);
            l.bande(&g(14.0, QUART), &g(30.0, QUART), voile(0x8E5F68, 0.36), voile(0x8E5F68, 0.0));
            l.plein(&galbe(y, rx, ry, -QUART, QUART, 24), hex(0xF4DDBB), hex(0xFFF7E4));
            l.bande(&g(0.0, QUART), &g(16.0, QUART), hex(0xE9CDA9), hex(0xD3AE88));
            let m = (36.0 / rx).asin();
            l.bande(&bas(&g(0.0, m), -15.0), &g(0.0, m), hex(0xF0AFA6), hex(0xF9C9BE));
            l.bande(&g(0.0, m), &g(16.0, m), hex(0xE79A94), hex(0xD98482));
            for s in [-0.82f32, 0.82] { let v = vec2(CX + s * 36.0, y); l.fil(&[v - vec2(0.0, 15.0), v, v + vec2(0.0, 16.0)], 2.0, hex(0xFFE3A6)); }
            l.fil(&g(1.0, QUART), 2.6, voile(0xFFFFFF, 0.8));
        }
        balustrade(l);
        for s in [-1.0f32, 1.0] { panier(l, avancee(s * 0.58, 0.9), t, s); }
        for a in [0.95f32, 0.55, 0.19] { for s in [-1.0f32, 1.0] { colonne(l, s * a * QUART, 0.72 + 0.4 * a); } }
    });
}

fn balustrade(l: &mut Lot) {
    let rampe = |d: f32| bas(&arc(|a| plancher(a, 0.96), -QUART, QUART, 36), d);
    for k in 0..=48 {
        let v = plancher(QUART * (k as f32 / 24.0 - 1.0), 0.96);
        l.fil(&[vec2(v.x, v.y - 3.0), vec2(v.x, v.y - 42.0)], 2.6, hex(0xF6E4C8));
        if k < 48 {
            let w = plancher(QUART * ((k as f32 + 0.5) / 24.0 - 1.0), 0.96);
            let r = ((w.x - v.x).abs() * 0.8).min(5.0);
            l.fil(&(0..=10).map(|i| vec2(w.x, w.y - 33.0) + Vec2::from_angle(i as f32 * TAU / 10.0) * vec2(r, 5.0)).collect::<Vec<_>>(), 1.8, hex(0xF6E4C8));
        }
    }
    for (d, e, c) in [(-4.0, 5.0, 0xF3DDBD), (-24.0, 2.0, 0xF6E4C8), (-43.0, 6.5, 0xFFF9EA), (-40.0, 1.6, 0xDDBB96)] { l.fil(&rampe(d), e, hex(c)); }
}

/// Une colonne de fonte et ses volutes. `a` : sa place sur le cercle ; `g` : sa taille.
fn colonne(l: &mut Lot, a: f32, g: f32) {
    let (b, h, w) = (plancher(a, 0.96), avancee(a, 0.95), 11.0 * g);
    let s = if a < 0.0 { 1.0 } else { -1.0 };
    let t = |y0: f32, y1: f32, u0: f32, u1: f32| boite(b.x + w * u0, y0, b.x + w * u1, y1);
    l.uni(&ellipse(b.x, b.y + 1.0, w * 1.5, 3.4, 0.0, 14), voile(0x9A6E48, 0.4));
    l.plein(&t(h.y, b.y, -0.5, 0.5), hex(0xF4E0C4), hex(0xFFF6E4));
    l.plein(&t(h.y, b.y, -0.5 * s, -0.2 * s), hex(0xD3AE8A), hex(0xE3C6A4));
    l.plein(&t(h.y, b.y, 0.22 * s, 0.38 * s), voile(0xFFFFFF, 0.9), voile(0xFFFFFF, 0.9));
    let y1 = b.y - 74.0 * g;
    for (y, e, d) in [(b.y - 6.0, 7.0, 1.1), (b.y - 14.0, 4.0, 0.8), (y1, 5.0, 0.85), (h.y + 50.0 * g, 5.0, 0.85), (h.y + 14.0, 6.0, 1.2)] { l.plein(&t(y, y + e, -d, d), hex(0xFFF9EC), hex(0xE6C9A6)); }
    l.plein(&t(y1 + 5.0, y1 + 7.0, -0.7, 0.7), hex(0xE8B65E), hex(0xE8B65E));
    for s in [-1.0f32, 1.0] {
        let o = |x: f32, y: f32| vec2(b.x + s * x * g, h.y + y * g);
        l.fil(&courbe(&[(4.0, 50.0), (10.0, 34.0), (22.0, 22.0), (40.0, 17.0)].map(|(x, y)| o(x, y).into())), 3.4 * g, hex(0xFFF3DC));
        for (x, y, r, a0, d) in [(33.0, 26.0, 9.0, -1.4, 1.0), (11.0, 25.0, 9.5, 1.2, 1.0)] { l.fil(&boucle(0.0, 0.0, r, a0, d).iter().map(|q| o(x + q.x, y + q.y)).collect::<Vec<_>>(), 2.6 * g, hex(0xFFF3DC)); }
    }
}

/// La coupole : (rayon, hauteur) de l'avancée au lanternon.
const COUPOLE: [(f32, f32); 9] = [(308.0, 0.0), (286.0, 8.0), (256.0, 22.0), (222.0, 42.0), (180.0, 64.0), (132.0, 84.0), (82.0, 97.0), (44.0, 103.0), (26.0, 105.0)];

fn coupole(a: f32, k: usize) -> Vec2 {
    let (r, h) = COUPOLE[k];
    vec2(CX + r * a.sin(), 160.0 - h - 30.0 * r / 308.0 * a.cos())
}

fn toit(p: &Plume, t: f32) {
    lot(p, |l| {
        let fuseau = |a: f32| -> Vec<Vec2> { (0..9).map(|k| coupole(a, k)).collect() };
        let n = 14;
        for k in 0..n {
            let (a, b) = (QUART * (2.0 * k as f32 / n as f32 - 1.0), QUART * (2.0 * (k + 1) as f32 / n as f32 - 1.0));
            let j = 1.0 - ((k as f32 - 4.6).abs() / 9.0).min(1.0);
            let c = |d: f32| mele(0x74B5A2, 0xBFE8D4, j * 0.85 + d);
            l.bande(&fuseau(a), &fuseau(b), c(if k % 2 == 0 { 0.12 } else { 0.0 }), c(-0.1));
        }
        // Les joints des plaques de cuivre, la patine, les nervures.
        for k in [2usize, 4, 6] { l.fil(&arc(|a| coupole(a, k), -QUART, QUART, 32), 1.6, voile(0x4E9484, 0.4)); }
        l.bande(&arc(|a| coupole(a, 0), -QUART, QUART, 30), &arc(|a| coupole(a, 3), -QUART, QUART, 30), voile(0x3F8576, 0.42), voile(0x3F8576, 0.0));
        for k in 0..=n { l.fil(&fuseau(QUART * (2.0 * k as f32 / n as f32 - 1.0)), 2.6, voile(0xE9F7E6, 0.85)); }
        l.reflet(&[2, 3, 4, 5, 6].map(|k| coupole(-0.62 + 0.03 * k as f32, k).into()), 13.0, voile(0xFFFFFF, 0.55));
        // Le lanternon et sa flèche.
        l.plein(&boite(CX - 21.0, 34.0, CX + 21.0, 53.0), hex(0xFFF0C4), hex(0xF6D79C));
        for k in 0..5 { let x = CX - 20.0 + 10.0 * k as f32; l.fil(&seg((x, 33.0), (x, 53.0)), 3.4, hex(0xFFF9EC)); }
        l.plein(&arrondi(CX - 29.0, 50.0, 58.0, 7.0, 3.0), hex(0xFFF9EC), hex(0xE3C5A2));
        l.plein(&lisse(&symetrie(&[(0.0, 35.0), (28.0, 34.0), (22.0, 26.0), (12.0, 18.0), (0.0, 14.0)])).iter().map(|v| *v + vec2(CX, 0.0)).collect::<Vec<_>>(), hex(0xC4EAD8), hex(0x79BAA7));
        l.plein(&[vec2(CX, -2.0), vec2(CX + 2.6, 15.0), vec2(CX - 2.6, 15.0)], hex(0xFFE9A2), hex(0xE9A544));
        l.rond(CX, 12.0, 4.4, hex(0xF6C868));
        // La frise et ses festons de fer, comme une dentelle.
        let bord = |d: f32, a: f32, b: f32, n: usize| bas(&arc(|a| coupole(a, 0), a, b, n), d);
        let m = 26;
        for k in 0..m {
            let (a, b) = (QUART * (2.0 * k as f32 / m as f32 - 1.0), QUART * (2.0 * (k + 1) as f32 / m as f32 - 1.0));
            let (u, v) = (coupole(a, 0), coupole(b, 0));
            let (c, r) = ((u + v) * 0.5 + vec2(0.0, 15.0), (v.x - u.x) * 0.5);
            let f: Vec<Vec2> = (0..=8).map(|i| c + Vec2::from_angle(PI * i as f32 / 8.0) * vec2(r, 19.0)).collect();
            l.plein(&f, hex(0xFFF6E2), hex(0xF1D9B8));
            l.fil(&f, 2.0, hex(0xE3B870));
            l.uni(&ellipse(c.x, c.y + 7.0, r * 0.36, 4.6, 0.0, 10), hex(0xDDB890));
        }
        l.bande(&bord(-3.0, -QUART, QUART, 34), &bord(16.0, -QUART, QUART, 34), hex(0xFFFCF2), hex(0xF3DCBC));
        for (d, e, c) in [(-3.0, 3.6, 0xEFC877), (16.0, 2.6, 0xE3B870)] { l.fil(&bord(d, -QUART, QUART, 34), e, hex(c)); }
        // Les ampoules respirent, chacune à son tour.
        for k in 0..m {
            let v = coupole(QUART * ((2 * k + 1) as f32 / m as f32 - 1.0), 0) + vec2(0.0, 6.5);
            let f = 0.75 + 0.25 * (t * 1.5 + k as f32 * 2.1).sin();
            l.halo(v.x, v.y, 21.0, 21.0, voile(0xFFE08A, 0.75 * f));
            l.rond(v.x, v.y, 4.3, hex(0xFFD56E));
            l.rond(v.x - 0.6, v.y - 0.8, 2.6, hex(0xFFFDEB));
        }
    });
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    lot(p, |l| {
        for s in [-1.0f32, 1.0] {
            let x = |d: f32| CX + s * (CX - d);
            // Une branche en haut, un massif flou en bas.
            for k in 0..34u32 {
                let (u, a) = (des(k, 81).powf(1.4), 1.2 + 1.1 * des(k, 83) + 0.05 * (t * 0.8 + k as f32).sin());
                let (d, y) = (96.0 * u - 6.0, (1.0 - u) * 88.0 * des(k, 82) - 8.0);
                l.plein(&amande(x(d), y, 26.0, 13.0, if s > 0.0 { a } else { PI - a }), mele(0xC9DE94, 0x7DB07C, des(k, 84)), mele(0x9CC586, 0x5F9A76, des(k, 84)));
            }
            for k in 0..9u32 {
                let (d, y, r) = (46.0 * des(k, 86) - 16.0, H + 12.0 - 24.0 * des(k, 87), 15.0 + 9.0 * des(k, 88));
                l.halo(x(d), y, r * 1.5, r * 1.5, voile(if k % 2 == 0 { 0x6FA574 } else { 0x9CC486 }, 0.8));
            }
            for (d, y, r) in [(4.0, 789.0, 17.0), (31.0, 800.0, 15.0), (0.0, 768.0, 10.0)] {
                l.halo(x(d), y + 2.0 * (t * 0.6 + d).sin(), r * 1.3, r * 1.3, voile(0xF0989A, 0.95));
                l.halo(x(d + 3.0), y - 3.0, r * 0.6, r * 0.6, voile(0xFFE3DA, 0.9));
            }
        }
        // Des pétales passent.
        for k in 0..13u32 {
            let u = (des(k, 91) + t * (0.026 + 0.02 * des(k, 92))).fract();
            let (x, y) = (des(k, 93) * 760.0 - 90.0 + 90.0 * u + 14.0 * (t * 0.7 + k as f32).sin(), 830.0 * u - 16.0);
            l.plein(&amande(x, y, 10.0, 7.0 * (0.45 + 0.55 * (t * 1.1 + k as f32).cos().abs()), t * 0.6 + k as f32), hex(0xFFDAD0), hex(0xF3A6A2));
        }
    });
}

/// Une note : 0, une noire ; 1, une croche ; 2, deux croches liées. L'origine est au milieu.
fn note(l: &mut Lot, v: Vec2, g: f32, rot: f32, genre: u32, c: Color) {
    let r = Vec2::from_angle(rot) * g;
    let q = |x: f32, y: f32| v + r.rotate(vec2(x, y));
    let f = |f: &[Vec2]| -> Vec<Vec2> { f.iter().map(|w| q(w.x, w.y)).collect() };
    let tetes: &[(f32, f32)] = if genre == 2 { &[(-10.0, 12.0), (9.0, 8.0)] } else { &[(-3.0, 11.0)] };
    for &(x, y) in tetes {
        l.uni(&f(&ellipse(x, y, 6.6, 4.9, -0.4, 12)), c);
        l.uni(&f(&boite(x + 3.8, y - 27.0, x + 6.4, y - 1.0)), c);
    }
    match genre {
        1 => l.trait_(&f(&courbe(&[(2.0, -13.0), (6.0, -7.0), (11.5, -2.0), (9.6, 6.0)])), |k| (7.0 - 6.0 * k) * g, c),
        2 => l.uni(&f(&poly(&[(-6.2, -16.0), (15.4, -20.0), (15.4, -13.0), (-6.2, -9.0)])), c),
        _ => {}
    }
}

/// La portée : le milieu du ruban de musique, d'un bord à l'autre du cadre.
fn portee(p: &Plume, t: f32, fini: f32) {
    let axe = |u: f32| vec2(-24.0 + 700.0 * u, 150.0 + 86.0 * (u * 7.4 - 0.9).sin() - 30.0 * u + 5.0 * (t * 0.9 - u * 8.0).sin());
    let nor = |u: f32| (axe(u + 0.01) - axe(u - 0.01)).normalize_or_zero().perp();
    let long = |d: f32| -> Vec<Vec2> { (0..=44).map(|i| { let u = i as f32 / 44.0 * fini; axe(u) + nor(u) * d * (1.0 + 0.14 * (t * 0.7 + u * 11.0).sin()) }).collect() };
    lot(p, |l| {
        for (d, a) in [(52.0, 0.0), (22.0, 0.55), (-22.0, 0.55)].windows(2).map(|w| (w[0], w[1])) { l.bande(&long(d.0), &long(a.0), voile(0xFFF3BE, d.1), voile(0xFFF3BE, a.1)); }
        l.bande(&long(-22.0), &long(-52.0), voile(0xFFF3BE, 0.55), voile(0xFFF3BE, 0.0));
        for j in -2..=2 {
            let v = long(j as f32 * 9.6);
            l.fil(&v, 4.2, voile(0xB06E22, 0.55));
            l.fil(&v, 2.4, hex(0xFFD35C));
        }
        for k in 0..9u32 {
            let u = (k as f32 / 9.0 + t * 0.034 + 0.03).fract();
            let v = axe(u) + nor(u) * (9.6 * ((k * 5 % 5) as f32 - 2.0 + (k % 3) as f32)) + vec2(0.0, 3.0 * (t * 1.6 + k as f32 * 1.9).sin());
            let a = ((fini - u) * 9.0).clamp(0.0, 1.0) * (u * 14.0).min(1.0);
            note(l, v, 1.12, 0.18 * (t * 1.2 + k as f32).sin(), k * 2 % 5 % 3, voile([0xC4566A, 0x3F8F80, 0x9A5A2A][k as usize % 3], a));
        }
    });
}

// ------ Les objets --------------------------------------------------------------------------------

/// Une petite barre ronde. Dans la silhouette, son bord est plein : trop fine pour des tirets.
fn barre(p: &Plume, pts: &[(f32, f32)], ep: f32, c: Duo) {
    let v = if pts.len() > 2 { courbe(pts) } else { poly(pts) };
    let v: Vec<Vec2> = epure(&v, 0.1).into_iter().map(|i| v[i]).collect();
    if matches!(p.mode, Mode::Contour { tirets: true, .. }) { p.tige(&v, ep + p.ep, WHITE) } else { membre(p, &v, |_| ep + p.ep, hex(c.0), hex(c.1)) }
}

fn harpe(p: &Plume, vie: Option<f32>) {
    let p = &p.va(-4.0, 0.0);
    let q = p.trait_de(4.0);
    // La caisse de résonance, penchée ; `w` : son point à la hauteur `k`, à `d` du bord des cordes.
    let (a, n) = (vec2(-40.0, -24.0), vec2(0.918, 0.398));
    let w = |k: f32, d: f32| a + vec2(92.0, -212.0) * k + n * d;
    let caisse: Vec<Vec2> = [w(0.0, 0.0), w(1.0, 0.0)].into_iter().chain((0..=8).rev().map(|i| { let k = i as f32 / 8.0; w(k, 46.0 - 24.0 * k + 9.0 * (k * PI).sin()) })).collect();
    p.forme(&caisse, hex(0xF9C98C), hex(0xC67A50));
    lot(p, |l| {
        let bord = |d: f32| [w(0.02, d), w(0.98, d * 0.9)];
        l.bande(&bord(2.0), &bord(12.0), hex(0xFFE9BE), hex(0xF6CF96));
        l.fil(&bord(12.5), 2.0, voile(0x8A4C34, 0.7));
        for k in 0..4 { let v = w(0.28 + 0.17 * k as f32, 29.0 - 3.0 * k as f32); l.uni(&ellipse(v.x, v.y, 9.6 - k as f32, 4.0 - 0.3 * k as f32, -1.16, 14), hex(0x8A4C34)); }
        l.trait_(&(0..=8).map(|i| { let k = 0.12 + 0.76 * i as f32 / 8.0; w(k, 40.0 - 24.0 * k + 9.0 * (k * PI).sin()) }).collect::<Vec<_>>(), |k| 4.0 * (k * PI).sin().max(0.0).sqrt(), voile(0xFFF6E0, 0.7));
        // Les cordes ; un arpège les fait vibrer l'une après l'autre.
        for k in 0..13 {
            let x = -37.0 + 6.9 * k as f32;
            let (y0, y1) = (a.y - (x - a.x) * 212.0 / 92.0 - 2.0, -262.0 + 30.0 * ((x + 44.0) / 56.0).min(1.0));
            let g = vie.map_or(0.0, |t| { let u = (t * 0.36 - k as f32 * 0.045).rem_euclid(1.0); if u < 0.3 { (1.0 - u / 0.3).powi(2) * (u * 40.0).min(1.0) } else { 0.0 } });
            let c = if k % 7 == 1 { 0xD85F62 } else if k % 7 == 4 { 0x4F86B4 } else { 0xA8743C };
            if g > 0.02 {
                let v = |s: f32| (0..=8).map(|i| { let u = i as f32 / 8.0; vec2(x + s * 3.4 * g * (u * PI).sin(), y0 + (y1 - y0) * u) }).collect::<Vec<_>>();
                l.bande(&v(-1.0), &v(1.0), voile(0xFFF1B0, 0.95), voile(0xFFF1B0, 0.95));
            }
            l.fil(&seg((x, y0), (x, y1)), 1.7, hex(c));
        }
    });
    // La console en col de cygne, sa volute sculptée, les chevilles.
    creux(p, &lisse(&[(-60.0, -248.0), (-62.0, -268.0), (-46.0, -276.0), (-24.0, -262.0), (0.0, -246.0), (24.0, -245.0), (44.0, -258.0), (64.0, -268.0), (82.0, -260.0), (86.0, -242.0), (76.0, -227.0), (58.0, -226.0), (38.0, -229.0), (14.0, -224.0), (-12.0, -233.0), (-34.0, -249.0)]), hex(LAITON.0), hex(0xE59E40));
    lot(p, |l| {
        l.fil(&boucle(69.0, -246.0, 14.0, 2.4, 1.5), 3.2, p.encre);
        l.reflet(&[(-52.0, -267.0), (-26.0, -256.0), (0.0, -240.0), (24.0, -239.0), (46.0, -251.0)], 4.2, voile(0xFFFFFF, 0.85));
        for k in 0..9 { let x = -34.0 + 9.4 * k as f32; l.rond(x, -243.0 + 13.0 * ((x + 34.0) / 46.0).min(1.0), 2.2, hex(0x9C5F30)); }
    });
    // Le socle et ses griffes.
    for x in [-66.0, 16.0] { q.forme(&ellipse(x, -6.0, 9.0, 7.0, 0.0, 18), hex(LAITON.0), hex(0xD98F38)); }
    q.forme(&arrondi(-76.0, -20.0, 104.0, 14.0, 5.0), hex(LAITON.0), hex(LAITON.1));
    q.forme(&adouci(&[(-72.0, -20.0), (-70.0, -30.0), (-62.0, -37.0), (4.0, -37.0), (17.0, -30.0), (22.0, -20.0)], 3.0), hex(0xFFF0B8), hex(0xEFB252));
    // La colonne cannelée, sa couronne ; un reflet la descend.
    p.forme(&arrondi(-66.0, -266.0, 20.0, 226.0, 4.0), hex(0xFFE796), hex(0xEBA848));
    lot(p, |l| {
        l.bande(&seg((-49.0, -250.0), (-49.0, -48.0)), &seg((-53.5, -250.0), (-53.5, -48.0)), voile(0xB8682A, 0.55), voile(0xB8682A, 0.2));
        l.fil(&seg((-60.6, -250.0), (-60.6, -48.0)), 3.0, voile(0xFFFFFF, 0.8));
        for k in 0..8 { let y = -52.0 - 25.0 * k as f32; for (d, c) in [(0.0, 0xB8702E), (3.0, 0xFFF3C4)] { l.fil(&courbe(&[(-63.6, y + d), (-56.0, y - 8.0 + d), (-48.4, y - 12.0 + d)]), 2.4, voile(c, 0.85)); } }
        if let Some(t) = vie {
            let u = (t / 3.6).fract() * 1.4;
            if u < 1.0 { l.halo(-56.0, -256.0 + 214.0 * u, 11.0, 26.0, voile(0xFFFFFF, 0.95 * (u * PI).sin())); }
        }
    });
    for (y, h) in [(-46.0, 11.0), (-264.0, 10.0)] { q.trait_de(3.4).forme(&arrondi(-71.0, y, 30.0, h, 4.0), hex(0xFFF3C0), hex(0xE9A544)); }
    q.forme(&adouci(&[(-68.0, -264.0), (-77.0, -289.0), (-65.0, -281.0), (-56.0, -299.0), (-47.0, -281.0), (-35.0, -289.0), (-44.0, -264.0)], 3.0), hex(0xFFF0B0), hex(0xEBA848));
    q.trait_de(3.0).forme(&ellipse(-56.0, -301.0, 5.0, 5.0, 0.0, 14), hex(0xFF9E9A), hex(0xD9606A));
    lot(p, |l| for x in [-65.0, -56.0, -47.0] { l.rond(x, -271.0, 2.6, hex(if x == -56.0 { 0x6FB8A8 } else { 0xE27A7E })); });
}

/// Un tambour : sa peau en haut, au milieu de `(x, y)`, ses tirants de laiton.
fn tambour(p: &Plume, x: f32, y: f32, l: f32, h: f32, rot: f32) {
    let q = p.va(x, y).plie(Vec2::ZERO, rot, 1.0, 1.0);
    let (r, e) = (l * 0.5, l * 0.15);
    let fond = |d: f32, a: f32, b: f32| arc(|k| vec2(r * k.cos(), d + e * k.sin()), a, b, 14);
    let mut corps = vec![vec2(-r, 0.0), vec2(r, 0.0)];
    corps.extend(fond(h, 0.0, PI));
    q.forme(&corps, hex(0xF28D90), hex(0xB9445A));
    lot(&q, |l| {
        l.bande(&seg((-r + 4.0, 4.0), (-r + 4.0, h + 2.0)), &seg((-r + 10.0, 5.0), (-r + 10.0, h + 5.0)), voile(0xFFFFFF, 0.55), voile(0xFFFFFF, 0.25));
        l.fil(&fond(h - 4.6, 0.05, PI - 0.05), 6.4, hex(0xF6C868));
        for (d, e) in [(0.0, q.ep), (-8.6, 2.2)] { l.fil(&fond(h + d, 0.0, PI), e, p.encre); }
        for k in 1..5 { let a = PI * k as f32 / 5.0; let v = vec2(r * a.cos(), e * a.sin()); l.fil(&[v + vec2(0.0, 5.0), v + vec2(0.0, h - 9.0)], 1.8, hex(0xF6CC74)); l.plein(&boite(v.x - 2.6, v.y + h * 0.36, v.x + 2.6, v.y + h * 0.66), hex(0xFFEBAE), hex(0xE09A3E)); }
    });
    q.forme(&ellipse(0.0, 0.0, r + 1.0, e + 1.0, 0.0, 26), hex(0xFFE9A6), hex(0xE9A544));
    q.plein(&ellipse(0.0, 0.0, r - 5.0, e - 2.6, 0.0, 22), hex(0xF8E8D2), hex(0xFFFDF4));
}

fn batterie(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(3.8);
    let fer: Duo = (0xF5E6CC, 0xC9A886);
    // Les pieds, puis les cymbales qui oscillent.
    for (s, h, x) in [(-1.0f32, -172.0f32, 72.0f32), (1.0, -182.0, 74.0)] {
        for d in [-16.0, 16.0] { barre(&q.trait_de(3.0), &[(s * x, -26.0), (s * x + d, -3.0)], 1.6, fer); }
        barre(&q.trait_de(3.0), &[(s * x, -8.0), (s * x, h - 8.0)], 3.2, fer);
        let c = q.va(s * x, h).plie(Vec2::ZERO, s * 0.17 + 0.11 * onde(vie, 1.7, s) + 0.03 * onde(vie, 0.61, s), 1.0, 1.0);
        c.forme(&lisse(&[(-42.0, 1.0), (-24.0, -5.0), (-11.0, -8.0), (-7.0, -14.0), (7.0, -14.0), (11.0, -8.0), (24.0, -5.0), (42.0, 1.0), (22.0, 5.0), (0.0, 6.0), (-22.0, 5.0)]), hex(0xFFF0AE), hex(0xE79F3E));
        lot(&c, |l| {
            l.reflet(&[(-34.0, -0.6), (-16.0, -3.6), (6.0, -4.0)], 2.6, voile(0xFFFFFF, 0.9));
            l.reflet(&[(-30.0, 2.6), (0.0, 3.8), (32.0, 1.6)], 1.6, voile(0xA8622A, 0.6));
        });
        c.trait_de(2.8).forme(&ellipse(0.0, -17.0, 4.0, 4.0, 0.0, 12), hex(CREME.0), hex(0xD9A860));
    }
    // La grosse caisse : le cercle, la peau, une étoile ; la peau frémit à chaque coup.
    let coup = geste(vie, 1.4, 0.34, 0.0);
    for s in [-1.0f32, 1.0] { barre(&q.trait_de(3.0), &[(s * 40.0, -30.0), (s * 59.0, -3.0)], 2.2, fer); }
    p.forme(&ellipse(0.0, -54.0, 52.0, 52.0, 0.0, 44), hex(0xF28D90), hex(0xB03E56));
    q.trait_de(3.2).forme(&ellipse(0.0, -54.0, 41.0, 41.0, 0.0, 36), hex(0xFFFDF4), hex(0xF6E2C6));
    lot(p, |l| {
        for k in 0..10 { let d = Vec2::from_angle(TAU * (k as f32 + 0.5) / 10.0); let v = vec2(0.0, -54.0) + d * 47.0; l.uni(&[v + d * 5.0 + d.perp() * 3.4, v + d * 5.0 - d.perp() * 3.4, v - d * 5.6 - d.perp() * 3.4, v - d * 5.6 + d.perp() * 3.4], hex(0xFFDF92)); }
        l.reflet(&[(-46.0, -66.0), (-38.0, -84.0), (-22.0, -97.0)], 5.0, voile(0xFFFFFF, 0.8));
        for (r, a) in [(36.0f32, 0.5f32), (31.0, 0.35)] { l.fil(&arc(|a| vec2(0.0, -54.0) + Vec2::from_angle(a) * r * (1.0 + 0.05 * coup), 0.0, TAU, 28), 1.6, voile(0xDDA66A, a)); }
        for i in 0..5 { let a = TAU * i as f32 / 5.0 - QUART; let v = |a: f32, r: f32| vec2(0.0, -56.0) + Vec2::from_angle(a) * r * (1.0 + 0.1 * coup); for s in [-1.0, 1.0] { l.uni(&[v(0.0, 0.0), v(a, 24.0), v(a + s * PI * 0.2, 11.5)], hex(if s > 0.0 { 0xEBA548 } else { 0xFFD982 })); } }
    });
    // La pédale et sa mailloche.
    let b = vec2(0.0, -10.0) + Vec2::from_angle(-1.15 - 0.36 * coup) * vec2(30.0, 34.0);
    barre(&q.trait_de(2.8), &[(0.0, -10.0), (b.x, b.y)], 1.6, fer);
    q.trait_de(3.0).forme(&ellipse(b.x, b.y, 7.0, 6.0, -0.4, 16), hex(0xFFFDF4), hex(0xE9C8A8));
    q.trait_de(3.2).forme(&poly(&[(-7.0, -13.0 + 3.0 * coup), (7.0, -13.0 + 3.0 * coup), (12.0, -1.0), (-12.0, -1.0)]), hex(0xFFEDB4), hex(0xDC9A40));
    // Deux toms perchés, la caisse claire sur son trépied, le grand tom sur ses pattes.
    barre(&q, &[(0.0, -100.0), (0.0, -128.0)], 5.0, fer);
    for s in [-1.0f32, 1.0] { tambour(&q, 27.0 * s, -141.0 - s * 1.2 * onde(vie, 0.7, 0.0), 49.0 + s, 31.0 + s, 0.13 * s); }
    for d in [-20.0, 0.0, 20.0] { barre(&q.trait_de(3.0), &[(-74.0, -40.0), (-74.0 + d, -3.0)], 1.8, fer); }
    tambour(&q, -74.0, -84.0, 62.0, 24.0, -0.03);
    for d in [-26.0, 26.0] { barre(&q.trait_de(3.0), &[(77.0 + d, -40.0), (77.0 + d * 1.08, -3.0)], 1.8, fer); }
    tambour(&q, 77.0, -84.0, 60.0, 52.0, 0.0);
    // Les baguettes roulent sur la caisse claire.
    for (s, x) in [(1.0f32, -104.0f32), (-1.0, -46.0)] {
        let y = -88.0 - 9.0 * vie.map_or(0.0, |t| (t * 9.0 + s).sin().max(0.0) * geste(vie, 2.8, 1.5, 0.0));
        barre(&q.trait_de(2.6), &[(x, y - 13.0), (x + s * 42.0, y + 3.0)], 2.2, (0xFFE3B0, 0xE0A66A));
    }
}

/// Un oiseau qui marche : ses pattes trottent, il hoche la tête. `s` : le côté où il va.
fn oiseau(p: &Plume, x: f32, y: f32, s: f32, t: f32) {
    let q = p.va(x, y - 1.6 * (t * 9.0).sin().abs()).plie(Vec2::ZERO, 0.0, s, 1.0).trait_de(3.0);
    for k in [0.0, PI] { q.crayon(&seg((-1.0, -7.0), (-1.0 + 4.0 * (t * 9.0 + k).sin(), 0.0)), 2.0); }
    q.forme(&lisse(&[(-20.0, -17.0), (-9.0, -15.0), (0.0, -21.0), (3.0, -27.0), (11.0, -28.0), (15.0, -21.0), (12.0, -11.0), (3.0, -5.0), (-7.0, -7.0)]), hex(0xA8DDF0), hex(0x5AA6CC));
    lot(&q, |l| {
        l.plein(&ellipse(8.0, -12.5, 5.6, 5.0, -0.5, 14), hex(0xFFF3DC), hex(0xFFDDB0));
        l.plein(&lisse(&[(-9.0, -14.0), (0.0, -17.0), (3.0, -12.0), (-4.0, -9.0)]), hex(0x6FB4D8), hex(0x3F86B0));
        l.uni(&poly(&[(14.6, -23.6), (21.0, -20.6), (14.6, -18.6)]), hex(0xF09A3E));
        l.rond(9.6, -22.4, 1.9, q.encre);
        l.rond(12.0, -18.6, 1.7, voile(0xF08C8C, 0.8));
    });
}

fn piano(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(4.0);
    const LAQUE: Duo = (0x8E7099, 0x4E3A62);
    // Le meuble vu d'en haut : `u` le long du clavier, `v` vers la queue, `z` la hauteur ; et le même point du couvercle ouvert.
    let m = |u: f32, v: f32, z: f32| vec2(-122.0 + 124.0 * u + 196.0 * v, -102.0 - 48.0 * v - z);
    let c = |u: f32, v: f32| vec2(-122.0 + 52.0 * u + 196.0 * v, -102.0 - 48.0 * v - 106.0 * u);
    let flanc = [(1.0f32, 0.0f32), (1.0, 0.2), (0.97, 0.34), (0.86, 0.49), (0.69, 0.63), (0.57, 0.77), (0.5, 0.9), (0.37, 0.99), (0.2, 1.0), (0.05, 0.96), (0.0, 0.88)];
    let tour = |f: &dyn Fn(f32, f32) -> Vec2, n: usize| -> Vec<Vec2> { courbe(&flanc[..n].iter().map(|&(u, v)| f(u, v).into()).collect::<Vec<_>>()) };
    lot(p, |l| l.halo(-4.0, -20.0, 130.0, 30.0, voile(0x5A3A30, 0.4)));
    // Le couvercle, sa béquille, les reflets de la laque.
    let aile: Vec<Vec2> = [c(0.0, 0.0)].into_iter().chain(tour(&c, 11)).collect();
    p.forme(&aile, hex(0x7E628C), hex(0xA584A8));
    lot(p, |l| {
        for (a, b, d, e) in [(0.1, 0.05, 0.17, 0.24), (0.29, 0.22, 0.26, 0.33)] { l.uni(&[c(0.06, a), c(0.93, b), c(0.93, d), c(0.06, e)], voile(0xFFF1F4, 0.32)); }
        l.bande(&[c(0.02, 0.05), c(0.02, 0.86)], &[c(0.3, 0.05), c(0.3, 0.86)], voile(0xFFC98A, 0.6), voile(0xFFC98A, 0.0));
        let bord: Vec<Vec2> = aile[1..].iter().take(46).map(|v| *v + (vec2(-10.0, -140.0) - *v) * 0.07).collect();
        l.trait_(&bord, |_| 2.4, voile(0xE9D2EC, 0.6));
    });
    // Les pieds et la lyre des pédales.
    for (x, y0, y1) in [(84.0, -112.0, -50.0), (-100.0, -72.0, -12.0), (12.0, -72.0, -12.0)] {
        q.forme(&lisse(&[(x - 9.0, y0), (x + 9.0, y0), (x + 9.0, y0 + 14.0), (x + 5.0, y0 + 26.0), (x + 5.0, y1 - 6.0), (x + 3.0, y1), (x - 3.0, y1), (x - 5.0, y1 - 6.0), (x - 5.0, y0 + 26.0), (x - 9.0, y0 + 14.0)]), hex(LAQUE.0), hex(LAQUE.1));
        q.trait_de(2.8).forme(&ellipse(x, y1 + 2.0, 5.0, 4.4, 0.0, 14), hex(LAITON.0), hex(LAITON.1));
    }
    for x in [-23.0, -7.0] { barre(&q.trait_de(3.0), &[(x, -72.0), (x + (x + 15.0) * -0.3, -22.0)], 2.4, LAITON); }
    q.trait_de(3.2).forme(&arrondi(-28.0, -26.0, 26.0, 9.0, 3.0), hex(LAQUE.0), hex(LAQUE.1));
    lot(p, |l| for x in [-23.0, -15.0, -7.0] { l.plein(&arrondi(x - 2.6, -19.0, 5.2, 9.0, 2.4), hex(0xFFE9A2), hex(0xE09A3E)); });
    // Le meuble : la ceinture galbée, puis la table d'harmonie dorée et ses cordes.
    let mut ceinture = vec![m(0.0, 0.0, -34.0), m(0.0, 0.0, 0.0)];
    ceinture.extend(tour(&|u, v| m(u, v, 0.0), 11).into_iter().skip(40).collect::<Vec<_>>().into_iter().rev());
    ceinture.extend(tour(&|u, v| m(u, v, -34.0), 8).into_iter().rev());
    creux(p, &ceinture, hex(LAQUE.0), hex(LAQUE.1));
    lot(p, |l| {
        let mut table: Vec<Vec2> = vec![m(0.03, 0.18, -1.0), m(0.03, 0.86, -1.0)];
        table.extend(tour(&|u, v| m(u * 0.93, v * 0.965, -1.0), 10).into_iter().rev().step_by(2));
        *table.last_mut().unwrap() = m(0.94, 0.18, -1.0);
        l.plein(&table, hex(0xFFDF9A), hex(0xE7A650));
        for k in 0..9 { let u = 0.1 + 0.09 * k as f32; l.fil(&[m(u, 0.2, -1.0), m(u * 0.7 + 0.02, 0.92 - 0.42 * u * u, -1.0)], 1.3, voile(0x9A5A2C, 0.7)); }
        l.fil(&tour(&|u, v| m(u, v, 0.0), 8), 3.0, p.encre);
        let f = tour(&|u, v| m(u, v, -8.0), 7);
        l.trait_(&f, |k| 4.0 * (k * PI).sin().max(0.0).sqrt(), voile(0xF3E2F4, 0.65));
    });
    barre(&q.trait_de(3.0), &[(m(0.97, 0.3, 0.0).x, m(0.97, 0.3, 0.0).y), (c(0.86, 0.36).x, c(0.86, 0.36).y)], 2.6, LAITON);
    // Le pupitre et sa partition blanche : des portées, sans une note.
    q.forme(&poly(&[(-74.0, -112.0), (-70.0, -148.0), (6.0, -148.0), (10.0, -112.0)]), hex(0xA98BB0), hex(0x6A5080));
    let page = |s: f32| poly(&[(-32.0, -114.0), (-32.0, -156.0), (-32.0 + s * 18.0, -160.0), (-32.0 + s * 33.0, -157.0), (-32.0 + s * 33.0, -116.0), (-32.0 + s * 16.0, -118.0)]);
    for s in [-1.0, 1.0] { q.trait_de(3.0).forme(&page(s), hex(0xFFFFFA), hex(0xF3E6D4)); }
    lot(p, |l| for s in [-1.0f32, 1.0] { for j in 0..3 { for i in 0..3 { let y = -150.0 + 11.0 * j as f32 + 2.6 * i as f32; l.fil(&courbe(&[(-32.0 + s * 5.0, y + 1.0), (-32.0 + s * 16.0, y - 2.0), (-32.0 + s * 28.0, y)]), 1.0, voile(0xA58A78, 0.85)); } } });
    // Le clavier : une vague passe sur les touches.
    let touche = |u: f32, k: f32| vec2(-116.0 + 112.0 * u + 24.0 * k, -76.0 - 26.0 * k);
    q.forme(&[touche(-0.05, -0.12), touche(-0.05, 1.06), touche(1.05, 1.06), touche(1.05, -0.12), touche(1.05, -0.12) + vec2(0.0, 13.0), touche(-0.05, -0.12) + vec2(0.0, 13.0)], hex(0xA384AC), hex(LAQUE.1));
    lot(p, |l| {
        let n = 14;
        let creux_ = |k: f32| vie.map_or(0.0, |t| (1.0 - ((t * 6.5 - k).rem_euclid(26.0) - 2.0).abs() * 0.5).max(0.0));
        l.uni(&[touche(0.0, 0.0), touche(0.0, 1.0), touche(1.0, 1.0), touche(1.0, 0.0)], p.encre);
        for k in 0..n {
            let (a, b, d) = (k as f32 / n as f32 + 0.004, (k + 1) as f32 / n as f32 - 0.006, vec2(0.0, 4.4 * creux_(k as f32)));
            l.plein(&[touche(a, 0.98), touche(b, 0.98), touche(b, 0.06) + d, touche(a, 0.06) + d], mele(0xF3E6D8, 0xFFE28A, d.y * 0.2), hex(0xFFFEF8));
        }
        for k in 0..n { if ![2, 6, 9, 13].contains(&k) {
            let (u, d) = ((k + 1) as f32 / n as f32, vec2(0.0, 2.6 * creux_(k as f32 + 0.5)));
            l.uni(&[touche(u - 0.022, 1.0), touche(u + 0.022, 1.0), touche(u + 0.022, 0.42) + d, touche(u - 0.022, 0.42) + d], hex(0x4B3550));
        } }
    });
    // Le tabouret capitonné.
    for d in [-19.0f32, 19.0] { barre(&q.trait_de(3.4), &[(-62.0 + d * 0.8, -26.0), (-62.0 + d, -3.0)], 3.4, LAITON); }
    q.forme(&lisse(&[(-92.0, -34.0), (-88.0, -43.0), (-62.0, -46.0), (-36.0, -43.0), (-32.0, -34.0), (-38.0, -26.0), (-62.0, -24.0), (-86.0, -26.0)]), hex(ROSE.0), hex(0xDB7D80));
    lot(p, |l| { for x in [-76.0, -62.0, -48.0] { l.rond(x, -36.0, 1.9, hex(0xB85A66)); } l.reflet(&[(-84.0, -38.0), (-70.0, -41.5), (-52.0, -42.0)], 2.6, voile(0xFFFFFF, 0.85)); });
    // Un petit oiseau se promène sur le couvercle.
    if let Some(t) = vie {
        let k = (t * 0.09).fract() * 2.0;
        let (u, s) = if k < 1.0 { (k, 1.0) } else { (2.0 - k, -1.0) };
        let bord = tour(&c, 7);
        let v = bord[(1.0 + u * 33.0) as usize].lerp(bord[(2.0 + u * 33.0) as usize], (u * 33.0).fract());
        oiseau(p, v.x, v.y - 1.0, s * (u.min(1.0 - u) * 30.0).clamp(0.1, 1.0), t);
    }
}

fn maracas(p: &Plume, vie: Option<f32>) {
    // Elles se secouent par petites salves.
    let salve = geste(vie, 3.0, 1.5, 0.0);
    let demi = |y: f32| 27.0 * (1.0 - ((y + 98.0) / 33.0).powi(2)).max(0.0).sqrt() * (1.0 - 0.1 * (y + 98.0) / 33.0);
    for (s, haut, bas_, c, d) in [(1.0f32, 0x9FE0D4u32, 0x3E9C98u32, 0xFFE08Au32, 0xF08A7Eu32), (-1.0, 0xFFA892, 0xD9544F, 0xFFF3DC, 0x4FA9A0)] {
        let q = p.plie(vec2(0.0, -28.0), s * (0.52 + 0.1 * salve * vie.map_or(0.0, |t| (t * 21.0 + s).sin())), 1.0, 1.0);
        q.trait_de(4.0).forme(&lisse(&symetrie(&[(0.0, 2.0), (5.5, 0.0), (6.5, -6.0), (4.6, -14.0), (5.0, -40.0), (6.5, -64.0)])), hex(0xF2C08A), hex(0xC07C4E));
        q.forme(&lisse(&symetrie(&[(0.0, -64.0), (10.0, -67.0), (22.0, -79.0), (28.0, -98.0), (24.0, -117.0), (12.0, -129.0), (0.0, -132.0)])), hex(haut), hex(bas_));
        lot(&q, |l| {
            // Les motifs suivent la courge : une bande, ses dents, des pois.
            let v = |u: f32, y: f32| vec2(u * (demi(y) - 2.4), y + 4.5 * (1.0 - u * u));
            let rang = |y: f32| (0..=10).map(|i| v(i as f32 / 5.0 - 1.0, y)).collect::<Vec<_>>();
            l.bande(&rang(-109.0), &rang(-90.0), hex(c), mele(c, 0xD9A060, 0.35));
            for k in 0..6 { let u = -0.83 + 0.332 * k as f32; l.uni(&[v(u - 0.14, -92.0), v(u, -107.0), v(u + 0.14, -92.0)], hex(d)); }
            for y in [-111.5, -87.0] { l.fil(&rang(y), 2.4, q.encre); }
            for k in 0..5 { let u = -0.72 + 0.36 * k as f32; let w = v(u, -79.0); l.rond(w.x, w.y, 2.5, hex(c)); if k < 4 { let w = v(u * 0.8 + 0.14, -120.0); l.rond(w.x, w.y, 2.5, hex(c)); } }
            l.reflet(&[(-18.0, -91.0), (-19.0, -105.0), (-11.0, -120.0)], 5.0, voile(0xFFFFFF, 0.8));
        });
        q.trait_de(3.4).forme(&arrondi(-9.5, -70.0, 19.0, 8.0, 3.5), hex(LAITON.0), hex(LAITON.1));
        lot(&q, |l| for k in 0..3 {
            let (y, e) = (-80.0 - 18.0 * k as f32, 36.0 + 3.0 * k as f32);
            l.reflet(&[(s * e, y + 6.0), (s * (e + 4.0), y - 2.0), (s * (e + 4.0), y - 9.0)], 3.4, voile(0xC4764A, 0.9 * salve));
        });
    }
    // Un ruban les noue.
    let q = p.trait_de(3.2);
    for s in [-1.0f32, 1.0] {
        let b = 1.4 * onde(vie, 1.9, s);
        q.forme(&lisse(&[(s * 2.0, -26.0), (s * 9.0, -16.0), (s * 14.0, -4.0 + b), (s * 21.0, -8.0 + b), (s * 13.0, -22.0)]), hex(0xFFF3C4), hex(0xF0B958));
        q.forme(&lisse(&[(s * 2.0, -29.0), (s * 13.0, -39.0 - b), (s * 24.0, -36.0 - b), (s * 23.0, -25.0), (s * 12.0, -23.0)]), hex(0xFFF3C4), hex(0xF5C468));
    }
    q.forme(&arrondi(-6.0, -34.0, 12.0, 12.0, 4.5), hex(0xFFF6D0), hex(0xF2BC58));
}

fn flute(p: &Plume, vie: Option<f32>) {
    let p = &p.plie(vec2(0.0, -152.0), -0.05 + 0.07 * onde(vie, 3.6, 0.0), 1.0, 1.0);
    let q = p.trait_de(3.6);
    // La cordelette passe à un crochet.
    for s in [-1.0f32, 1.0] { barre(&q.trait_de(2.6), &[(s * 47.0, -106.0), (s * 26.0, -124.0), (0.0, -149.0)], 1.8, (0xF6B9A8, 0xD9736E)); }
    // Une note monte du tuyau qui sonne.
    if let Some(t) = vie {
        lot(p, |l| for k in 0..2u32 {
            let u = (t * 0.2 + 0.5 * k as f32).fract();
            let x = [-28.0f32, 22.0][k as usize];
            note(l, vec2(x + 12.0 * (u * 6.0).sin(), -118.0 - 44.0 * u), 0.72, 0.2 * (t * 2.0).sin(), 1 + k, voile([0x3F8F80, 0xC4566A][k as usize], (u * 6.0).min(1.0) * (1.0 - u * u)));
        });
    }
    let bout = |k: usize| -116.0 + 50.0 + 8.4 * k as f32;
    for k in 0..8 {
        let (x, y) = (-45.5 + 13.0 * k as f32, bout(k));
        q.forme(&[vec2(x - 6.8, -114.0), vec2(x - 5.0, -117.0), vec2(x + 5.0, -117.0), vec2(x + 6.8, -114.0), vec2(x + 6.8, y - 4.0), vec2(x + 5.4, y - 1.2), vec2(x + 2.6, y), vec2(x - 2.6, y), vec2(x - 5.4, y - 1.2), vec2(x - 6.8, y - 4.0)], hex(0xFBE7A6), hex(0xD3A85C));
    }
    lot(p, |l| {
        for k in 0..8 {
            let (x, y) = (-45.5 + 13.0 * k as f32, bout(k));
            l.uni(&ellipse(x, -113.4, 3.6, 1.9, 0.0, 10), hex(0x8A5A34));
            l.fil(&seg((x - 2.4, -107.0), (x - 2.4, y - 7.0)), 2.2, voile(0xFFFFFF, 0.75));
            l.fil(&seg((x + 3.2, -107.0), (x + 3.2, y - 5.0)), 1.6, voile(0xA9743C, 0.5));
            if y > -52.0 { l.fil(&courbe(&[(x - 4.4, y - 13.0), (x, y - 11.6), (x + 4.4, y - 13.0)]), 2.0, voile(0x9A6A38, 0.8)); }
        }
    });
    // Deux liens tissés.
    for (y, c, d) in [(-101.0f32, 0xF2938Cu32, 0xFFE59Au32), (-81.0, 0x6FC0AE, 0xFFF3DC)] {
        q.trait_de(3.2).forme(&arrondi(-54.5, y, 109.0, 11.0, 3.5), mele(c, 0xFFFFFF, 0.2), mele(c, 0x6A3A40, 0.16));
        lot(p, |l| for k in 0..13 { let x = -48.0 + 8.0 * k as f32; l.uni(&[vec2(x - 3.4, y + 5.5), vec2(x, y + 2.4), vec2(x + 3.4, y + 5.5), vec2(x, y + 8.6)], hex(if k % 2 == 0 { d } else { 0xFFFFFF })); });
    }
    // Des perles et une plume pendent du petit côté.
    let r = q.plie(vec2(-47.0, -72.0), 0.05 + 0.13 * onde(vie, 2.3, 1.0), 1.0, 1.0).trait_de(2.8);
    barre(&r.trait_de(2.0), &[(-47.0, -70.0), (-47.0, -54.0)], 1.4, (0xD9736E, 0xD9736E));
    r.forme(&lisse(&[(-47.0, -51.0), (-40.0, -41.0), (-41.0, -30.0), (-47.0, -21.0), (-52.0, -31.0), (-53.0, -41.0)]), hex(0xBFE8DC), hex(0x5DAE9E));
    r.crayon(&seg((-47.0, -49.0), (-47.0, -28.0)), 1.8);
    r.forme(&ellipse(-47.0, -55.0, 5.0, 4.6, 0.0, 14), hex(LAITON.0), hex(LAITON.1));
}

fn metronome(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(4.0);
    for x in [-34.0, 24.0, 38.0] { q.trait_de(3.2).forme(&ellipse(x, -3.0, 5.4, 4.0, 0.0, 14), hex(LAITON.0), hex(LAITON.1)); }
    // La clé du ressort, sur le côté.
    let k = q.va(42.0, -48.0).trait_de(3.0);
    let e = 0.6 + 0.4 * vie.map_or(1.0, |t| (t * 0.9).cos());
    barre(&k, &[(-10.0, 0.0), (0.0, 0.0)], 2.0, LAITON);
    for s in [-1.0f32, 1.0] { k.forme(&ellipse(3.0, s * 6.0 * e, 4.0, 1.5 + 5.0 * e, 0.0, 14), hex(LAITON.0), hex(LAITON.1)); }
    // La pyramide : la face, puis le flanc dans l'ombre.
    q.trait_de(3.4).forme(&adouci(&[(-14.0, -106.0), (-11.0, -116.0), (4.0, -118.0), (9.0, -108.0)], 3.0), hex(LAITON.0), hex(LAITON.1));
    p.forme(&adouci(&[(-41.0, -16.0), (-20.0, -106.0), (13.0, -109.0), (40.0, -22.0), (28.0, -16.0)], 3.4), hex(0xE59A6C), hex(0xA65B40));
    lot(p, |l| {
        l.uni(&poly(&[(6.0, -105.0), (11.6, -106.5), (37.4, -23.0), (28.4, -18.5)]), voile(0x6E3226, 0.42));
        l.fil(&seg((5.0, -104.0), (27.6, -18.0)), 2.6, p.encre);
        for (x, y, h) in [(-33.0, -24.0, 40.0), (20.6, -22.0, 26.0)] { l.reflet(&[(x, y), (x + 2.0, y - h * 0.5), (x + if x < 0.0 { 9.0 } else { -7.0 }, y - h)], 1.8, voile(0x7E3E2E, 0.5)); }
    });
    // La plaque crème et ses graduations, sans un chiffre.
    q.trait_de(3.0).forme(&poly(&[(-27.0, -26.0), (-13.0, -95.0), (0.0, -96.0), (16.0, -26.0)]), hex(0xFFFBEE), hex(0xF6DFBC));
    lot(p, |l| {
        for k in 0..10 { let y = -88.0 + 6.2 * k as f32; let w = 3.4 + 0.75 * k as f32; for s in [-1.0f32, 1.0] { l.fil(&seg((-6.2 + s * 3.4, y), (-6.2 + s * (3.4 + if k % 3 == 0 { w } else { w * 0.6 }), y)), 1.7, hex(if k % 3 == 0 { 0xC4574E } else { 0x9A7050 })); } }
        l.fil(&seg((-6.0, -92.0), (-6.0, -30.0)), 3.4, voile(0xB98A62, 0.6));
    });
    // Le balancier bat, un coup à gauche, un coup à droite.
    let b = p.plie(vec2(-6.0, -28.0), 0.4 * vie.map_or(1.0, |t| (t * TAU / 2.0).cos()), 1.0, 1.0);
    barre(&b.trait_de(3.0), &[(-6.0, -30.0), (-6.0, -122.0)], 2.2, (0xFFF6DC, 0xE9C79A));
    b.trait_de(3.2).forme(&poly(&[(-15.0, -96.0), (3.0, -96.0), (-0.5, -80.0), (-11.5, -80.0)]), hex(0xFFEDB0), hex(0xE09A3C));
    lot(&b, |l| l.fil(&seg((-10.6, -93.0), (-9.0, -84.0)), 2.2, voile(0xFFFFFF, 0.9)));
    q.trait_de(3.0).forme(&ellipse(-6.0, -27.0, 5.0, 5.0, 0.0, 16), hex(LAITON.0), hex(LAITON.1));
    // Le socle mouluré.
    q.forme(&adouci(&[(-46.0, -5.0), (-46.0, -15.0), (-41.0, -20.0), (29.0, -20.0), (42.0, -27.0), (47.0, -21.0), (47.0, -11.0), (32.0, -5.0)], 2.4), hex(0xDB8D62), hex(0x8E4A36));
    lot(p, |l| { l.uni(&poly(&[(30.0, -18.0), (44.6, -24.0), (44.6, -12.4), (31.6, -7.0)]), voile(0x5E2A22, 0.4)); l.fil(&seg((-41.0, -15.0), (22.0, -15.0)), 2.4, voile(0xFFE0B8, 0.8)); });
}

fn trompette(p: &Plume, vie: Option<f32>) {
    let p = &p.va(-5.0, 0.0);
    // Le coussin de velours et ses glands.
    for s in [-1.0f32, 1.0] {
        let b = 1.2 * onde(vie, 2.1, s);
        p.trait_de(3.0).forme(&lisse(&[(4.0 + s * 64.0, -14.0), (4.0 + s * 72.0, -11.0), (4.0 + s * 77.0 + b, -1.0), (4.0 + s * 65.0 + b, -1.0)]), hex(LAITON.0), hex(LAITON.1));
    }
    p.forme(&lisse(&[(-60.0, -3.0), (-66.0, -14.0), (-58.0, -27.0), (-26.0, -24.0), (4.0, -21.0), (34.0, -24.0), (66.0, -27.0), (74.0, -14.0), (68.0, -3.0), (36.0, 0.0), (4.0, 1.0), (-30.0, 0.0)]), hex(0xF59E98), hex(0xBF5264));
    lot(p, |l| {
        l.fil(&courbe(&[(-61.0, -13.0), (-24.0, -8.5), (4.0, -7.5), (34.0, -8.5), (69.0, -13.0)]), 2.6, hex(0xFFDC8C));
        l.reflet(&[(-54.0, -20.0), (-40.0, -19.0), (-26.0, -17.0)], 3.4, voile(0xFFFFFF, 0.6));
    });
    let q = p.plie(vec2(0.0, -40.0), 0.05, 1.0, 1.0).trait_de(3.8);
    let c = |k: usize| geste(vie, 2.7, 0.8, -0.62 * k as f32);
    let g = c(0).max(c(1)).max(c(2));
    // La coulisse en boucle, puis le corps qui s'évase jusqu'au pavillon.
    let mut boucle_ = arrondi(-44.0, -63.0, 100.0, 27.0, 13.0);
    boucle_.rotate_left(21);
    boucle_.insert(0, vec2(3.0, -36.0));
    boucle_.push(vec2(3.0, -36.0));
    membre(&q, &boucle_, |_| 11.0, hex(0xF6C35E), hex(0xF6C35E));
    let f = 1.0 + 0.07 * g;
    let haut = [(84.0f32, 3.6f32), (30.0, 4.4), (-20.0, 5.6), (-44.0, 8.0), (-58.0, 12.5), (-68.0, 19.0), (-76.0, 27.0)];
    let bord = |s: f32| courbe(&haut.map(|(x, e)| (x, -63.0 + s * e * if x < -30.0 { f } else { 1.0 })));
    let mut corps = bord(-1.0);
    corps.extend(poly(&[(-81.0, -76.0), (-83.0, -63.0), (-81.0, -50.0)]));
    corps.extend(bord(1.0).into_iter().rev());
    let corps: Vec<Vec2> = epure(&corps, 0.1).into_iter().map(|i| corps[i]).collect();
    creux(&q, &corps, hex(0xFFF0AC), hex(0xE39A3A));
    q.forme(&ellipse(-77.0, -63.0, 7.5, 28.0 * f, 0.0, 28), hex(0xFFE796), hex(0xF0B04C));
    lot(&q, |l| {
        l.plein(&ellipse(-77.6, -63.0, 4.0, 22.0 * f, 0.0, 20), hex(0xA9622E), hex(0xDB9440));
        l.fil(&seg((66.0, -65.0), (-16.0, -66.0)), 2.4, voile(0xFFFFFF, 0.85));
        l.reflet(&[(-22.0, -66.0), (-50.0, -70.0), (-66.0, -80.0)], 4.0, voile(0xFFFFFF, 0.9));
        l.reflet(&[(-34.0, -58.5), (-54.0, -55.0), (-66.0, -46.0)], 3.4, voile(0xA8602A, 0.5));
        for y in [-38.0] { l.fil(&seg((-28.0, y), (42.0, y)), 2.0, voile(0xFFFFFF, 0.8)); }
        for x in [-30.0, 40.0] { l.plein(&boite(x - 3.0, -42.5, x + 3.0, -31.0), hex(0xFFF6D0), hex(0xD98F38)); l.fil(&seg((x - 3.4, -42.0), (x - 3.4, -31.0)), 1.6, q.encre); l.fil(&seg((x + 3.4, -42.0), (x + 3.4, -31.0)), 1.6, q.encre); }
    });
    // L'embouchure, puis les trois pistons, qui descendent chacun à son tour.
    q.trait_de(3.2).forme(&adouci(&[(74.0, -66.5), (84.0, -68.0), (91.0, -71.0), (91.0, -55.0), (84.0, -58.0), (74.0, -59.5)], 2.6), hex(0xFFFBEE), hex(0xDDB98C));
    for k in 0..3 {
        let (x, d) = (-15.0 + 18.0 * k as f32, 8.0 * c(k));
        barre(&q.trait_de(2.8), &[(x, -72.0), (x, -86.0 + d)], 2.0, (0xFFFBEE, 0xDDB98C));
        q.trait_de(3.0).forme(&arrondi(x - 6.0, -92.0 + d, 12.0, 6.5, 3.0), hex(0xFFFFFF), hex(0xF3C9BE));
        q.trait_de(3.2).forme(&arrondi(x - 7.0, -77.0, 14.0, 48.0, 4.0), hex(0xFFF0AC), hex(0xE39A3A));
        lot(&q, |l| { l.fil(&seg((x - 3.0, -70.0), (x - 3.0, -35.0)), 2.6, voile(0xFFFFFF, 0.85)); for y in [-70.0, -36.0] { l.fil(&seg((x - 5.4, y), (x + 5.4, y)), 1.8, voile(0x9A5A2A, 0.75)); } });
    }
}

fn accordeon(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(4.0);
    // Tout tient dans un éventail : `s` le côté (-1 à 1), `r` la distance au pivot, `w` l'épaisseur de la caisse.
    let a = 0.47 + 0.1 * onde(vie, 3.4, 0.0);
    let y0 = 44.0 * a.cos() - 37.0 * a.sin() - 1.0;
    let v = |s: f32, r: f32, w: f32| { let d = Vec2::from_angle(s * a - QUART); vec2(0.0, y0) + d * r + d.perp() * w };
    // Le soufflet et ses plis.
    let n = 14;
    let pli = |k: usize, r0: f32, r1: f32| v(k as f32 * 2.0 / n as f32 - 1.0, if k % 2 == 0 { r0 } else { r1 }, 0.0);
    let (dessus, dessous) = ((0..=n).map(|k| pli(k, 140.0, 149.0)).collect::<Vec<_>>(), (0..=n).map(|k| pli(k, 53.0, 47.0)).collect::<Vec<_>>());
    creux(&q, &dessus.iter().copied().chain(dessous.iter().rev().copied()).collect::<Vec<_>>(), hex(0xFFF6E2), hex(0xF0CDB0));
    lot(p, |l| {
        for k in 0..n {
            let (a, b, c, d) = (dessus[k], dessus[k + 1], dessous[k + 1], dessous[k]);
            if k % 2 == 0 { l.uni(&[a, b, c, d], voile(0xC9756A, 0.4)); }
            l.fil(&[a.lerp(d, 0.12), b.lerp(c, 0.12)], 2.6, voile(0xD9605E, 0.7));
            l.fil(&[a.lerp(d, 0.84), b.lerp(c, 0.84)], 2.4, voile(0xD9605E, 0.7));
            if k > 0 { l.fil(&[a, d], 2.4, p.encre); }
        }
        for k in (1..n).step_by(2) { let u = dessus[k]; l.rond(u.x, u.y + 2.0, 2.4, hex(0xF3BE5E)); }
    });
    // Les deux caisses laquées, leur filet de laiton.
    for s in [-1.0f32, 1.0] {
        let c = |r: f32, w: f32| v(s, r, s * w);
        p.forme(&adouci(&[c(42.0, 0.0), c(154.0, 0.0), c(154.0, 24.0), c(151.0, 34.0), c(143.0, 38.0), c(53.0, 38.0), c(45.0, 34.0), c(42.0, 24.0)].map(|v| v.into()), 2.8), hex(0x8FDCCB), hex(0x2F8C8A));
        lot(p, |l| {
            l.fil(&[c(48.0, 5.0), c(148.0, 5.0)], 2.6, hex(0xF6CC74));
            l.fil(&[c(148.0, 5.0), c(148.0, 28.0)], 2.6, hex(0xF6CC74));
            if s < 0.0 {
                // Le clavier : les touches blanches, les noires entre elles.
                l.uni(&[c(56.0, 13.0), c(143.0, 13.0), c(143.0, 34.5), c(56.0, 34.5)], p.encre);
                for k in 0..9 {
                    let (r, d) = (57.6 + 9.4 * k as f32, 2.4 * geste(vie, 2.6, 0.5, -0.27 * ((k * 4) % 9) as f32));
                    l.uni(&[c(r, 14.6 + d), c(r + 7.8, 14.6 + d), c(r + 7.8, 33.0), c(r, 33.0)], mele(0xFFFDF4, 0xFFE28A, d * 0.4));
                }
                for k in [0, 1, 3, 4, 5, 7] { let r = 63.4 + 9.4 * k as f32; l.uni(&[c(r, 14.0), c(r + 5.4, 14.0), c(r + 5.4, 25.0), c(r, 25.0)], p.encre); }
            } else {
                for k in 0..24 {
                    let o = c(58.0 + 11.4 * (k / 3) as f32 + 2.4 * (k % 3) as f32, 13.0 + 8.4 * (k % 3) as f32);
                    let d = geste(vie, 3.1, 0.5, -0.4 * ((k * 5) % 8) as f32);
                    l.rond(o.x, o.y + 1.0, 3.5, hex(0x24666A));
                    l.rond(o.x, o.y + 0.8 * d, 2.9, mele([0xFFFDF4, 0xFFB9A8, 0xFFFDF4][k % 3], 0xFFD25E, d));
                }
            }
        });
    }
}

fn saxophone(p: &Plume, vie: Option<f32>) {
    let p = &p.va(-19.0, 0.0);
    // Son pied : trois pattes, une fourche.
    let r = p.trait_de(3.2);
    for (x, y) in [(-30.0, -3.0), (58.0, -3.0), (14.0, 0.0)] { barre(&r, &[(6.0, -24.0), (x, y)], 3.0, (0xC9AE98, 0x8E6E5E)); }
    barre(&r, &[(6.0, -20.0), (4.0, -76.0)], 3.0, (0xC9AE98, 0x8E6E5E));
    let q = &p.plie(vec2(6.0, 0.0), 0.05 + 0.04 * onde(vie, 3.3, 0.0), 1.0, 1.0);
    if let Some(t) = vie {
        lot(q, |l| for k in 0..2u32 {
            let u = (t * 0.17 + 0.5 * k as f32).fract();
            note(l, vec2(48.0 + 12.0 * (u * 5.0 + k as f32).sin(), -132.0 - 82.0 * u), 0.95, 0.24 * (t * 1.7).sin(), 1 + k, voile([0xC4566A, 0x3F8F80][k as usize], (u * 6.0).min(1.0) * (1.0 - u * u)));
        });
    }
    // Le bec d'ébène, le bocal, le corps conique, la culasse et le pavillon : un seul contour.
    let pas = [(-34.0f32, -207.0f32, 9.5f32), (-22.0, -216.0, 9.8), (-8.0, -214.0, 10.6), (-1.0, -200.0, 12.0), (-1.0, -170.0, 14.5), (-1.0, -120.0, 20.0), (1.0, -72.0, 25.0), (6.0, -44.0, 28.0), (20.0, -27.0, 31.0), (38.0, -29.0, 34.0), (48.0, -46.0, 34.0), (50.0, -70.0, 32.0)];
    let trace = courbe(&pas.map(|v| (v.0, v.1)));
    let rang = epure(&trace, 0.1);
    let axe: Vec<Vec2> = rang.iter().map(|&i| trace[i]).collect();
    let large = |k: f32| { let u = rang[(k * (rang.len() - 1) as f32).round() as usize] as f32 / 6.0; let i = (u as usize).min(10); pas[i].2 + (pas[i + 1].2 - pas[i].2) * (u - i as f32) };
    q.trait_de(3.8).forme(&lisse(&[(-56.0, -189.0), (-50.0, -198.0), (-39.0, -209.0), (-31.0, -211.0), (-28.0, -203.0), (-35.0, -196.0), (-47.0, -188.0)]), hex(0x7C6478), hex(0x4B3550));
    soude(q, |q| {
        membre(q, &axe, large, hex(0xFFE796), hex(0xF0B450));
        q.forme(&lisse(&[(34.0, -52.0), (35.0, -84.0), (31.0, -106.0), (21.0, -124.0), (50.0, -132.0), (80.0, -124.0), (70.0, -106.0), (66.0, -84.0), (65.0, -54.0), (50.0, -42.0)]), hex(0xFFEDA6), hex(0xF0B450));
    });
    q.trait_de(3.8).forme(&ellipse(50.5, -127.0, 31.0, 10.0, 0.0, 32), hex(0xFFF3BC), hex(0xF3BE5E));
    lot(q, |l| {
        // Les reflets et l'ombre du tube.
        l.reflet(&[(-28.0, -213.0), (-14.0, -218.0), (-6.0, -212.0)], 3.0, voile(0xFFFFFF, 0.9));
        l.reflet(&[(-4.6, -190.0), (-6.0, -140.0), (-7.0, -80.0), (-3.0, -46.0)], 4.0, voile(0xFFFFFF, 0.8));
        for (d, x, c) in [(40.0, 36.0, voile(0xFFFFFF, 0.85)), (61.0, 66.0, voile(0xB8682A, 0.42))] { l.reflet(&[(d, -56.0), (d + 0.6, -85.0), (x, -108.0)], 5.0, c); }
        for (x, y, r, a, d) in [(47.0, -106.0, 6.0, 2.8, 1.4), (56.0, -104.0, 6.0, 0.3, -1.4)] { l.fil(&boucle(x, y, r, a, d), 1.6, voile(0x9A5628, 0.65)); }
        l.reflet(&[(4.0, -34.0), (20.0, -16.0), (40.0, -18.0), (57.0, -36.0)], 5.0, voile(0xB8682A, 0.42));
        for (x, y, w) in [(-1.0, -188.0, 7.0), (2.0, -66.0, 13.0)] { l.fil(&courbe(&[(x - w, y), (x, y + 2.4), (x + w, y)]), 5.0, hex(0xFFF6D0)); l.fil(&courbe(&[(x - w, y + 3.0), (x, y + 5.4), (x + w, y + 3.0)]), 1.8, voile(0x9A5628, 0.8)); }
        // La tringle et les clés de nacre.
        for (e, c) in [(3.0, p.encre), (1.2, hex(LAITON.0))] { l.fil(&seg((9.0, -176.0), (15.0, -72.0)), e, c); }
    });
    // Une souris sort la tête du pavillon, écoute un peu, puis redescend.
    q.plein(&ellipse(50.5, -126.0, 24.5, 6.4, 0.0, 24), hex(0x9A5628), hex(0xD98F3C));
    let (h, m) = ((1.5 * geste(vie, 8.0, 4.4, 1.0)).min(1.0), q.trait_de(3.0));
    if h > 0.02 {
        let (x, y) = (50.5 + 1.6 * onde(vie, 1.3, 0.0), -106.0 - 37.0 * h * h * (3.0 - 2.0 * h));
        let coupe = |f: Vec<Vec2>| -> Vec<Vec2> { f.iter().map(|v| vec2(v.x, v.y.min(-126.0 + 6.4 * (1.0 - ((v.x - 50.5) / 24.5).powi(2)).max(0.0).sqrt()))).collect() };
        for s in [-1.0f32, 1.0] {
            m.forme(&coupe(ellipse(x + s * 11.5, y - 10.0, 7.6, 7.6, 0.0, 18)), hex(0xE9E0EA), hex(0xBBAAC4));
            m.plein(&coupe(ellipse(x + s * 11.5, y - 9.4, 4.0, 4.0, 0.0, 12)), hex(0xF9BDBB), hex(0xF09CA0));
        }
        m.forme(&coupe(lisse(&[(x - 13.0, y + 2.0), (x - 9.0, y - 9.0), (x, y - 12.0), (x + 9.0, y - 9.0), (x + 13.0, y + 2.0), (x + 11.0, y + 26.0), (x - 11.0, y + 26.0)])), hex(0xF6F0F4), hex(0xC9B9D0));
        lot(&m, |l| {
            for (d, e, r, c) in [(-5.4, -1.0, 2.1, 0x4B352A), (5.4, -1.0, 2.1, 0x4B352A), (0.0, 4.4, 2.3, 0xE9797E), (-9.0, 4.6, 2.6, 0xF7B4B4), (9.0, 4.6, 2.6, 0xF7B4B4)] { l.uni(&coupe(ellipse(x + d, y + e, r, r, 0.0, 12)), hex(c)); }
            for s in [-1.0f32, 1.0] { l.uni(&coupe(ellipse(x + s * 5.4 + 0.7, y - 1.9, 0.8, 0.8, 0.0, 8)), WHITE); }
        });
    }
    for k in 0..6 {
        let (x, y) = (1.0 + 0.4 * k as f32 + 1.6 * geste(vie, 2.4, 0.6, -0.37 * k as f32), -172.0 + 17.0 * k as f32 + if k > 2 { 6.0 } else { 0.0 });
        q.trait_de(2.8).forme(&ellipse(x, y, 6.6, 6.0, 0.0, 16), hex(0xFFE9A2), hex(0xE39A3A));
        q.plein(&ellipse(x, y, 3.6, 3.2, 0.0, 12), hex(0xFFFFFF), hex(0xFBD9D0));
    }
    for (x, y, r) in [(22.0, -31.0, 9.0), (50.0, -62.0, 9.5), (50.5, -86.0, 8.0)] {
        q.trait_de(2.8).forme(&ellipse(x, y, r, r, 0.0, 20), hex(0xFFF0B4), hex(0xE9A544));
        lot(q, |l| { l.rond(x, y, r * 0.5, hex(0xD98F38)); l.rond(x - r * 0.12, y - r * 0.14, r * 0.34, hex(0xFFF6D0)); });
    }
}

fn gramophone(p: &Plume, vie: Option<f32>) {
    let p = &p.va(-6.0, 0.0);
    let q = p.trait_de(4.0);
    // La manivelle.
    let m = vie.map_or(0.9, |t| t * 1.3);
    let w = vec2(70.0, -40.0) + vec2(3.0 * m.cos(), 15.0 * m.sin());
    for (a, b) in [(vec2(58.0, -40.0), vec2(70.0, -40.0)), (vec2(70.0, -40.0), w)] { barre(&q.trait_de(3.0), &[a.into(), b.into()], 2.6, LAITON); }
    q.trait_de(3.0).forme(&arrondi(w.x - 2.0, w.y - 4.0, 13.0, 8.0, 3.5), hex(0xD98E62), hex(0x8E4A36));
    // Le bras de laiton, derrière, et le cornet du pavillon.
    membre(&q, &courbe(&[(46.0, -78.0), (62.0, -92.0), (66.0, -116.0), (56.0, -138.0), (36.0, -146.0)]), |k| 15.0 + 5.0 * k, hex(0xEBA848), hex(0xFFE796));
    let s = 0.018 * onde(vie, 0.9, 0.0) + 0.02 * onde(vie, 2.7, 1.0);
    let c = p.plie(vec2(46.0, -142.0), 0.025 * onde(vie, 3.9, 0.0), 1.0 + s, 1.0 + s);
    c.forme(&lisse(&[(50.0, -152.0), (50.0, -134.0), (28.0, -118.0), (0.0, -96.0), (-6.0, -150.0), (0.0, -204.0), (30.0, -170.0)]), hex(0x9DB2EC), hex(0x5C6FC0));
    // La fleur : ses pétales, ses nervures, sa gorge dorée.
    let o = vec2(-14.0, -150.0);
    let fleur = |k: f32, a: f32| { let r = 1.0 - 0.13 + 0.13 * (a * 4.0).sin().abs(); vec2(o.x + 9.0 * (1.0 - k), o.y + 2.0 * (1.0 - k)) + Vec2::from_angle(a) * vec2(57.0, 59.0) * r * k };
    let tour = |k: f32| arc(|a| fleur(k, a), 0.0, TAU, 72);
    c.forme(&tour(1.0)[1..], hex(0xC9D6FA), hex(0x7F93DC));
    lot(&c, |l| {
        l.bande(&tour(0.93), &tour(0.42), hex(0xBCCBF8), hex(0x6F82D2));
        l.bande(&tour(0.42), &tour(0.13), hex(0x7F8AD0), hex(0xF6C468));
        l.uni(&tour(0.13), hex(0x8A4A2C));
        l.rond(o.x + 8.4, o.y + 1.8, 3.4, hex(0x5E2E26));
        for k in 0..8 {
            let a = k as f32 * PI / 4.0;
            l.fil(&[fleur(0.2, a), fleur(0.6, a), fleur(0.97, a)], 2.6, p.encre);
            l.reflet(&[0.4f32, 0.62, 0.84].map(|r| fleur(r, a + 0.39).into()), 6.0, voile(0xFFFFFF, if (3..7).contains(&k) { 0.6 } else { 0.25 }));
        }
        l.fil(&tour(0.955), 2.6, hex(0xFFE59A));
    });
    // La caisse : le dessus, le flanc, la face et son médaillon.
    q.forme(&adouci(&[(-72.0, 0.0), (-72.0, -14.0), (-64.0, -18.0), (52.0, -18.0), (66.0, -34.0), (72.0, -30.0), (72.0, -18.0), (58.0, 0.0)], 3.4), hex(0xDB8D62), hex(0x8E4A36));
    p.forme(&adouci(&[(-62.0, -16.0), (-62.0, -58.0), (-44.0, -82.0), (62.0, -82.0), (62.0, -34.0), (48.0, -16.0)], 3.0), hex(0xF0B07E), hex(0xA65B40));
    lot(p, |l| {
        l.plein(&poly(&[(-60.0, -59.0), (-43.0, -80.0), (59.6, -80.0), (47.4, -59.0)]), hex(0xF9CC98), hex(0xEBA878));
        l.uni(&poly(&[(48.0, -57.0), (60.0, -78.0), (60.0, -34.4), (48.0, -18.0)]), voile(0x6E3226, 0.4));
        l.fil(&poly(&[(-62.0, -58.0), (48.0, -58.0), (62.0, -82.0)]), 3.0, p.encre);
        l.fil(&seg((48.0, -58.0), (48.0, -17.0)), 3.0, p.encre);
        for (y, a) in [(-50.0, 0.4), (-24.0, 0.45)] { l.reflet(&[(-55.0, y), (-30.0, y + 1.6), (-6.0, y - 1.0)], 1.8, voile(0x7E3E2E, a)); }
        // Le disque tourne : son étiquette et ses reflets font le tour.
        let e = |r: f32, a: f32| vec2(-2.0, -70.5) + Vec2::from_angle(a) * vec2(r, r * 0.2);
        for (r, d, c) in [(46.0, 1.8, p.encre), (44.0, 0.0, hex(0x5E4666))] { l.uni(&arc(|a| e(r, a) + vec2(0.0, d), 0.0, TAU, 30), c); }
        for r in [37.0, 30.0, 23.0] { l.fil(&arc(|a| e(r, a), 0.0, TAU, 26), 0.9, voile(0xC9A8C8, 0.6)); }
        for k in 0..2 { let a = 0.5 + PI * k as f32; l.uni(&[e(14.0, a - 0.1), e(43.0, a - 0.22), e(43.0, a + 0.22), e(14.0, a + 0.1)], voile(0xFFFFFF, 0.4)); }
        l.uni(&arc(|a| e(14.0, a), 0.0, TAU, 18), hex(0xF08E8A));
        let a = vie.map_or(0.6, |t| t * 2.6);
        l.uni(&[e(3.0, a - 0.9), e(13.0, a - 0.5), e(13.0, a + 0.5), e(3.0, a + 0.9)], hex(0xFFE59A));
    });
    q.trait_de(3.0).forme(&arrondi(-36.0, -47.0, 60.0, 20.0, 10.0), hex(LAITON.0), hex(LAITON.1));
    lot(p, |l| for (k, x) in [-24.0f32, -6.0, 12.0].into_iter().enumerate() { if k == 1 { for i in 0..6 { let v = Vec2::from_angle(i as f32 * TAU / 6.0) * 5.0; l.rond(x + v.x, -37.0 + v.y, 3.0, hex(0xD9606A)); } l.rond(x, -37.0, 2.6, hex(0xFFF6D0)); } else { let s = k as f32 - 1.0; l.uni(&amande(x - s * 5.0, -37.0, 13.0, 7.0, if s > 0.0 { 0.0 } else { PI }), hex(0x6FA87E)); } });
    // Le bras de lecture, posé sur le disque.
    barre(&q.trait_de(3.0), &[(47.0, -82.0), (40.0, -92.0), (24.0, -84.0)], 3.4, LAITON);
    q.trait_de(3.0).forme(&ellipse(22.0, -79.0, 7.0, 6.5, 0.0, 18), hex(0xFFF6D0), hex(0xE9A544));
}
