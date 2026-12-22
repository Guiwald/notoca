//! Un petit crayon pour les dessins des boîtes et du tableau : des formes fermées et lisses, remplies d'un dégradé et
//! cernées d'un seul trait. Le même dessin sert de quatre façons (voir [`Mode`]) : une silhouette en pointillés, une
//! esquisse pâle, l'objet en couleurs, et sa lueur.

use macroquad::prelude::*;

use crate::gfx::*;

/// Le papier d'une esquisse, et son trait.
const PAPIER: Color = rgb(250, 245, 234);
const TRAIT_PALE: Color = rgb(170, 157, 143);
/// Le trait d'un dessin en couleurs.
pub const TRAIT: Color = rgb(86, 61, 46);

pub const fn hex(v: u32) -> Color {
    rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Comment une même suite de formes se dessine.
#[derive(Clone, Copy)]
pub enum Mode {
    /// En couleurs : 0, une esquisse pâle ; 1, toutes les couleurs.
    Peint(f32),
    /// Seulement le bord des formes (en tirets ou non). Sous un [`Mode::Aplat`], il n'en reste que le contour de
    /// l'ensemble.
    Contour { ep: f32, col: Color, tirets: bool },
    /// Toutes les formes remplies d'une même couleur, opaque.
    Aplat(Color),
}

/// Un tissu : sa face à la lumière, son ombre, et le fil de couleur le long de ses bords, s'il en a un.
#[derive(Clone, Copy)]
pub struct Tissu {
    pub clair: Color,
    pub ombre: Color,
    pub lisere: Option<Color>,
}

impl Tissu {
    pub fn milieu(&self) -> Color {
        mix(self.clair, self.ombre, 0.55)
    }
}

/// Un point d'une bande de tissu : son milieu, sa demi-largeur, et le jour qu'elle prend (0 : à l'ombre).
pub struct Pli {
    pub p: Vec2,
    pub l: f32,
    pub jour: f32,
}

#[derive(Clone, Copy)]
pub struct Plume {
    m: Affine2,
    g: f32,
    pub mode: Mode,
    /// Épaisseur du trait, dans les unités du dessin, et sa couleur.
    pub ep: f32,
    pub encre: Color,
}

impl Plume {
    /// Un dessin dont l'origine (le milieu de son pied) est en `o`, à l'échelle `g`.
    pub fn new(o: Vec2, g: f32, mode: Mode) -> Plume {
        Plume { m: Affine2::from_scale_angle_translation(Vec2::splat(g), 0.0, o), g, mode, ep: 4.5, encre: TRAIT }
    }

    /// La même, dont le trait est `encre` : chaque tableau a la sienne.
    pub fn a_l_encre(self, encre: Color) -> Plume {
        Plume { encre, ..self }
    }

    /// La suite est tournée de `rot` et étirée autour de `pivot`.
    pub fn plie(&self, pivot: Vec2, rot: f32, sx: f32, sy: f32) -> Plume {
        let m = Affine2::from_translation(pivot) * Affine2::from_scale_angle_translation(vec2(sx, sy), rot, Vec2::ZERO) * Affine2::from_translation(-pivot);
        Plume { m: self.m * m, ..*self }
    }

    pub fn va(&self, x: f32, y: f32) -> Plume {
        Plume { m: self.m * Affine2::from_translation(vec2(x, y)), ..*self }
    }

    pub fn echelle(&self, g: f32) -> Plume {
        Plume { m: self.m * Affine2::from_scale(Vec2::splat(g)), g: self.g * g, ep: self.ep / g.max(0.01), ..*self }
    }

    pub fn trait_de(&self, ep: f32) -> Plume {
        Plume { ep, ..*self }
    }

    /// Le point du dessin, à l'écran.
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        self.m.transform_point2(vec2(x, y))
    }

    fn peint(&self) -> Option<f32> {
        match self.mode {
            Mode::Peint(k) => Some(k),
            _ => None,
        }
    }

    pub fn teinte(&self, c: Color) -> Color {
        let k = self.peint().unwrap_or(1.0);
        let pale = mix(PAPIER, c, 0.2);
        Color { a: c.a, ..mix(Color { a: 1.0, ..pale }, Color { a: 1.0, ..c }, k) }
    }

    fn encre(&self) -> Color {
        mix(TRAIT_PALE, self.encre, self.peint().unwrap_or(1.0))
    }

    /// Une forme fermée, cernée : elle compte dans la silhouette. Dégradé de `haut` à `bas`.
    pub fn forme(&self, pts: &[Vec2], haut: Color, bas: Color) {
        let q: Vec<Vec2> = pts.iter().map(|&p| self.m.transform_point2(p)).collect();
        match self.mode {
            Mode::Peint(_) => {
                remplis(&q, self.teinte(haut), self.teinte(bas));
                bande(&q, self.ep * self.g, self.encre(), None);
            }
            Mode::Contour { ep, col, tirets } => bande(&q, ep, col, tirets.then_some((13.0, 9.0))),
            Mode::Aplat(c) => remplis(&q, c, c),
        }
    }

    /// Un détail sans trait, absent de la silhouette.
    pub fn plein(&self, pts: &[Vec2], haut: Color, bas: Color) {
        if self.peint().is_some() {
            let q: Vec<Vec2> = pts.iter().map(|&p| self.m.transform_point2(p)).collect();
            remplis(&q, self.teinte(haut), self.teinte(bas));
        }
    }

    pub fn rond(&self, x: f32, y: f32, r: f32, c: Color) {
        self.plein(&ellipse(x, y, r, r, 0.0, 16), c, c);
    }

    /// Une ligne ouverte, aux bouts ronds, de la couleur `c` ; un détail.
    pub fn ligne(&self, pts: &[Vec2], ep: f32, c: Color) {
        if self.peint().is_some() {
            self.fil(pts, ep, self.teinte(c));
        }
    }

    /// Un trait de crayon : la ligne des contours, pour un détail (une bouche, une nervure).
    pub fn crayon(&self, pts: &[Vec2], ep: f32) {
        if self.peint().is_some() {
            self.fil(pts, ep, self.encre());
        }
    }

    /// Une tige : cernée, elle compte dans la silhouette.
    pub fn tige(&self, pts: &[Vec2], ep: f32, c: Color) {
        match self.mode {
            Mode::Peint(_) => {
                self.fil(pts, ep + 2.0 * self.ep, self.encre());
                self.fil(pts, ep, self.teinte(c));
            }
            Mode::Contour { ep: e, col, .. } => self.fil(pts, ep + e / self.g, col),
            Mode::Aplat(c) => self.fil(pts, ep, c),
        }
    }

    /// Une bande de tissu cernée, à deux tons, avec un reflet ; elle suit n'importe quelle courbe. `fourche` : son
    /// premier bout est coupé en V. `a` : son opacité. (Seulement en couleurs : absente d'une silhouette.)
    pub fn etoffe(&self, plis: &[Pli], t: &Tissu, fourche: bool, a: f32) {
        let n = plis.len();
        if n < 2 || self.peint().is_none() {
            return;
        }
        // À chaque pli, le point de la bande à `x` de son milieu (de -1 à 1).
        let en = |i: usize, x: f32| {
            let s = (plis[(i + 1).min(n - 1)].p - plis[i.saturating_sub(1)].p).normalize_or_zero();
            let v = if i == 0 && fourche { 1.1 * x.abs() - 0.5 } else { 0.0 };
            self.m.transform_point2(plis[i].p + (vec2(-s.y, s.x) * x - s * v) * plis[i].l)
        };
        let bandes = |x0: f32, x1: f32, c: &dyn Fn(f32) -> Color| {
            let mut vertices = Vec::with_capacity(n * 2);
            let mut indices = Vec::with_capacity(n * 6);
            for i in 0..n {
                let c = alpha(self.teinte(c(plis[i].jour)), a);
                vertices.extend([sommet(en(i, x0), c), sommet(en(i, x1), c)]);
                if i + 1 < n {
                    let k = i as u16 * 2;
                    indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
                }
            }
            draw_mesh(&Mesh { vertices, indices, texture: None });
        };
        let (clair, ombre) = (t.clair, t.ombre);
        let bord = |j: f32| mix(shade(ombre, 0.86), mix(clair, ombre, 0.62), j);
        let face = |j: f32| mix(ombre, clair, j);
        for (x0, x1) in [(-1.0, -0.56), (0.56, 1.0)] {
            bandes(x0, x1, &|j| bord(j));
        }
        // (Coupé au milieu : la fourche a son creux là.)
        bandes(-0.56, 0.0, &|j| face(j));
        bandes(0.0, 0.56, &|j| face(j));
        if let Some(fil) = t.lisere {
            for x in [-0.66f32, 0.66] {
                bandes(x - 0.09, x + 0.09, &|j| mix(shade(fil, 0.72), fil, j));
            }
        }
        let reflet = if t.lisere.is_some() { 0.3 } else { 0.75 };
        bandes(-0.34, -0.14, &|j| Color { a: reflet * j * j, ..WHITE });
        let mut tour: Vec<Vec2> = (0..n).map(|i| en(i, 1.0)).collect();
        tour.extend((0..n).rev().map(|i| en(i, -1.0)));
        if fourche {
            tour.push(en(0, 0.0));
        }
        bande(&tour, self.ep * self.g, alpha(self.encre(), a), None);
    }

    fn fil(&self, pts: &[Vec2], ep: f32, c: Color) {
        let q: Vec<Vec2> = pts.iter().map(|&p| self.m.transform_point2(p)).collect();
        let e = ep * self.g;
        if q.len() < 2 {
            return;
        }
        ligne(&q, e, c);
        if e > 2.0 {
            for b in [q[0], q[q.len() - 1]] {
                remplis(&ellipse(b.x, b.y, e * 0.5, e * 0.5, 0.0, 12), c, c);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Les formes, dans le repère du dessin
// ---------------------------------------------------------------------------------------------------

/// Une courbe fermée et lisse qui passe par les points (Catmull-Rom).
pub fn lisse(p: &[(f32, f32)]) -> Vec<Vec2> {
    let n = p.len();
    let at = |i: usize| vec2(p[i % n].0, p[i % n].1);
    let mut out = Vec::with_capacity(n * 6);
    for i in 0..n {
        courbe_entre(at(i + n - 1), at(i), at(i + 1), at(i + 2), &mut out);
    }
    out
}

/// La même, ouverte.
pub fn courbe(p: &[(f32, f32)]) -> Vec<Vec2> {
    let n = p.len();
    let at = |i: isize| {
        let q = p[i.clamp(0, n as isize - 1) as usize];
        vec2(q.0, q.1)
    };
    let mut out = Vec::with_capacity(n * 6);
    for i in 0..n as isize - 1 {
        courbe_entre(at(i - 1), at(i), at(i + 1), at(i + 2), &mut out);
    }
    out.push(at(n as isize - 1));
    out
}

fn courbe_entre(a: Vec2, b: Vec2, c: Vec2, d: Vec2, out: &mut Vec<Vec2>) {
    const PAS: usize = 6;
    for k in 0..PAS {
        let t = k as f32 / PAS as f32;
        let (t2, t3) = (t * t, t * t * t);
        out.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3));
    }
}

pub fn poly(p: &[(f32, f32)]) -> Vec<Vec2> {
    p.iter().map(|&(x, y)| vec2(x, y)).collect()
}

pub fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, n: usize) -> Vec<Vec2> {
    let (s, c) = rot.sin_cos();
    (0..n)
        .map(|i| {
            let (y, x) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            vec2(cx + x * rx * c - y * ry * s, cy + x * rx * s + y * ry * c)
        })
        .collect()
}

pub fn arrondi(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Vec2> {
    arrondi4(x, y, w, h, [r; 4])
}

/// Un rectangle aux quatre coins réglés : haut gauche, haut droit, bas droit, bas gauche.
pub fn arrondi4(x: f32, y: f32, w: f32, h: f32, r: [f32; 4]) -> Vec<Vec2> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let mut out = Vec::with_capacity(28);
    for (k, (cx, cy, a0)) in [(x + r[0], y + r[0], PI), (x + w - r[1], y + r[1], PI + FRAC_PI_2), (x + w - r[2], y + h - r[2], 0.0), (x + r[3], y + h - r[3], FRAC_PI_2)].into_iter().enumerate() {
        for i in 0..=6 {
            let a = a0 + FRAC_PI_2 * i as f32 / 6.0;
            out.push(vec2(cx + r[k] * a.cos(), cy + r[k] * a.sin()));
        }
    }
    out
}

/// Un nuage ou un feuillage : une ellipse à `n` bosses.
pub fn bosses(cx: f32, cy: f32, rx: f32, ry: f32, n: usize, creux: f32, phase: f32) -> Vec<Vec2> {
    let m = n * 7;
    (0..m)
        .map(|i| {
            let a = i as f32 / m as f32 * std::f32::consts::TAU;
            let r = 1.0 - creux + creux * (a * n as f32 * 0.5 + phase).sin().abs();
            vec2(cx + a.cos() * rx * r, cy + a.sin() * ry * r)
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------
// À l'écran
// ---------------------------------------------------------------------------------------------------

fn sommet(p: Vec2, c: Color) -> Vertex {
    Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c)
}

/// Remplit une forme étoilée autour du milieu de ses points, en dégradé vertical.
pub fn remplis(q: &[Vec2], haut: Color, bas: Color) {
    let n = q.len();
    if n < 3 {
        return;
    }
    let (mut lo, mut hi, mut m) = (f32::MAX, f32::MIN, Vec2::ZERO);
    for p in q {
        lo = lo.min(p.y);
        hi = hi.max(p.y);
        m += *p / n as f32;
    }
    let teinte = |p: Vec2| mix(haut, bas, (p.y - lo) / (hi - lo).max(0.01));
    let mut vertices = Vec::with_capacity(n + 1);
    let mut indices = Vec::with_capacity(n * 3);
    vertices.push(sommet(m, teinte(m)));
    for (i, p) in q.iter().enumerate() {
        vertices.push(sommet(*p, teinte(*p)));
        indices.extend([0u16, i as u16 + 1, ((i + 1) % n) as u16 + 1]);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Le terrain sous une ligne d'horizon, jusqu'à `fond` : dégradé de `haut` (sur la ligne) à `bas`.
pub fn terrain(ligne: &[Vec2], fond: f32, haut: Color, bas: Color) {
    let mut vertices = Vec::with_capacity(ligne.len() * 2);
    let mut indices = Vec::with_capacity(ligne.len() * 6);
    for (i, &p) in ligne.iter().enumerate() {
        vertices.push(sommet(p, haut));
        vertices.push(sommet(vec2(p.x, fond), bas));
        if i + 1 < ligne.len() {
            let k = i as u16 * 2;
            indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Des quadrilatères bout à bout : `v` alterne le bord gauche et le bord droit.
pub fn ruban(v: &[Vec2], c: Color) {
    let vertices: Vec<Vertex> = v.iter().map(|&p| sommet(p, c)).collect();
    let mut indices = Vec::with_capacity(v.len() * 3);
    for i in 0..(v.len() / 2).saturating_sub(1) as u16 {
        let k = i * 2;
        indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Le bord d'une forme fermée, d'épaisseur `ep`, d'une seule pièce ; `tirets` : (plein, vide).
pub fn bande(q: &[Vec2], ep: f32, c: Color, tirets: Option<(f32, f32)>) {
    // Sans les points confondus : leur normale n'existe pas.
    let mut p: Vec<Vec2> = Vec::with_capacity(q.len());
    for &a in q {
        if p.last().map_or(true, |b| b.distance_squared(a) > 0.04) {
            p.push(a);
        }
    }
    while p.len() > 1 && p[0].distance_squared(p[p.len() - 1]) <= 0.04 {
        p.pop();
    }
    let n = p.len();
    if n < 3 {
        return;
    }
    let normale = |i: usize| {
        let a = (p[i] - p[(i + n - 1) % n]).normalize_or_zero();
        let b = (p[(i + 1) % n] - p[i]).normalize_or_zero();
        let m = (a + b).normalize_or_zero();
        // L'onglet, borné pour ne pas partir en pointe.
        vec2(-m.y, m.x) * (ep * 0.5 / a.dot(m).max(0.5))
    };
    let mut v = Vec::with_capacity(n * 2 + 2);
    match tirets {
        None => {
            for i in 0..=n {
                let k = i % n;
                let d = normale(k);
                v.push(p[k] + d);
                v.push(p[k] - d);
            }
            ruban(&v, c);
        }
        Some((plein, vide)) => {
            // Un nombre entier de tirets : le dernier ne colle pas au premier. Chacun suit la forme d'une seule pièce,
            // pour ne pas s'effilocher dans les petits virages.
            let tour: f32 = (0..n).map(|i| p[i].distance(p[(i + 1) % n])).sum();
            let g = tour / (tour / (plein + vide)).round().max(3.0) / (plein + vide);
            let (plein, pas) = (plein * g, (plein + vide) * g);
            let mut s = 0.0;
            let mut tiret: Vec<Vec2> = Vec::new();
            for i in 0..n {
                let (a, b) = (p[i], p[(i + 1) % n]);
                let l = a.distance(b);
                let mut x = 0.0;
                while x < l - 1e-3 {
                    let dans = (s + x) % pas;
                    let trace = dans < plein;
                    let y = (x + if trace { plein - dans } else { pas - dans }.max(0.05)).min(l);
                    if trace {
                        if tiret.is_empty() {
                            tiret.push(a.lerp(b, x / l));
                        }
                        tiret.push(a.lerp(b, y / l));
                    } else {
                        ligne(&tiret, ep, c);
                        tiret.clear();
                    }
                    x = y;
                }
                s += l;
            }
            ligne(&tiret, ep, c);
        }
    }
}

/// Une ligne ouverte d'épaisseur `ep`, d'une seule pièce.
fn ligne(q: &[Vec2], ep: f32, c: Color) {
    if q.len() < 2 {
        return;
    }
    let mut v = Vec::with_capacity(q.len() * 2);
    for i in 0..q.len() {
        let d = (q[(i + 1).min(q.len() - 1)] - q[i.saturating_sub(1)]).normalize_or_zero();
        let n = vec2(-d.y, d.x) * ep * 0.5;
        v.push(q[i] + n);
        v.push(q[i] - n);
    }
    ruban(&v, c);
}

/// Un éclat à quatre branches.
pub fn eclat(c: Vec2, r: f32, col: Color) {
    let q: Vec<Vec2> = (0..8)
        .map(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4 - std::f32::consts::FRAC_PI_2;
            c + vec2(a.cos(), a.sin()) * if i % 2 == 0 { r } else { r * 0.26 }
        })
        .collect();
    remplis(&q, col, col);
}
