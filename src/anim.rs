//! Les petites animations de la grille. Tout est du dessin : aucune de ces horloges ne retient un toucher, et rien
//! ici ne dépend de la solution (« zéro fuite »).

use macroquad::prelude::*;
use regions::puzzle::{bit, cells, Bits};

/// Dessine `f` étiré de `(sx, sy)` et tourné de `rot` autour de l'ancre `a`, puis décalé de `d`. Marche pour
/// n'importe quel dessin (une pièce, un bouton, un écran) sans toucher à sa fonction. Chaque appel coupe le lot
/// de triangles : à garder pour ce qui bouge vraiment.
pub fn deforme(a: Vec2, sx: f32, sy: f32, rot: f32, d: Vec2, f: impl FnOnce()) {
    if sx == 1.0 && sy == 1.0 && rot == 0.0 && d == Vec2::ZERO {
        return f();
    }
    let m = Mat4::from_translation(vec3(a.x + d.x, a.y + d.y, 0.0))
        * Mat4::from_rotation_z(rot)
        * Mat4::from_scale(vec3(sx, sy, 1.0))
        * Mat4::from_translation(vec3(-a.x, -a.y, 0.0));
    unsafe { get_internal_gl().quad_gl.push_model_matrix(m) };
    f();
    unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
}

/// Un ressort lâché à 1 : l'écart qui reste après `t` secondes. `z` : amortissement (1 : sans rebond), `k` : raideur.
pub fn ressort(t: f32, z: f32, k: f32) -> f32 {
    if t <= 0.0 {
        return 1.0;
    }
    let w = k.sqrt();
    let r = (1.0 - z * z).max(1e-4).sqrt();
    (-z * w * t).exp() * ((w * r * t).cos() + z / r * (w * r * t).sin())
}

/// L'avancement (0 à 1) d'un morceau qui commence à `t0` et dure `d`.
pub fn part(t: f32, t0: f32, d: f32) -> f32 {
    ((t - t0) / d).clamp(0.0, 1.0)
}

pub fn sort(k: f32) -> f32 {
    1.0 - (1.0 - k).powi(3)
}

const JAMAIS: f32 = -10.0;

/// L'histoire récente de chaque case, déduite des marques de la grille : ce qui vient d'apparaître ou de partir,
/// quel que soit le geste (toucher, glissé, annuler, croix automatiques).
pub struct Marques {
    croix: Bits,
    pieces: Bits,
    croix_a: Vec<f32>,
    /// Une croix partie, et si c'est une pièce qui l'a chassée.
    partie_a: Vec<(f32, bool)>,
    pub piece_a: Vec<f32>,
    pub retiree_a: Vec<f32>,
    /// La pièce posée en dernier.
    pub derniere: f32,
    /// La case qu'on vient de lâcher.
    pub lache: Option<(usize, f32)>,
}

impl Marques {
    pub fn new(cases: usize, pieces: Bits, croix: Bits) -> Marques {
        Marques {
            croix,
            pieces,
            croix_a: vec![JAMAIS; cases],
            partie_a: vec![(JAMAIS, false); cases],
            piece_a: vec![JAMAIS; cases],
            retiree_a: vec![JAMAIS; cases],
            derniere: JAMAIS,
            lache: None,
        }
    }

    /// À chaque image : note ce qui a changé. Les croix automatiques (`auto`) partent de la dernière pièce, en onde.
    pub fn suit(&mut self, t: f32, n: usize, pieces: Bits, croix: Bits, auto: Bits) {
        if pieces == self.pieces && croix == self.croix {
            return;
        }
        let neuves = pieces & !self.pieces;
        for i in cells(neuves) {
            self.piece_a[i] = t;
            self.derniere = t;
        }
        for i in cells(self.pieces & !pieces) {
            self.retiree_a[i] = t;
        }
        let source = cells(neuves).next();
        for i in cells(croix & !self.croix) {
            let loin = match source {
                Some(j) if auto & bit(i) != 0 => (i / n).abs_diff(j / n).max((i % n).abs_diff(j % n)) as f32,
                _ => 0.0,
            };
            self.croix_a[i] = t + loin * 0.02;
        }
        for i in cells(self.croix & !croix) {
            self.partie_a[i] = (t, neuves & bit(i) != 0);
        }
        self.pieces = pieces;
        self.croix = croix;
    }

    /// Les deux brindilles d'une croix qui se pose : l'une après l'autre, en 110 ms, visibles dès la première image.
    pub fn trace(&self, i: usize, t: f32) -> (f32, f32) {
        trace_croix(t - self.croix_a[i])
    }

    /// Une croix qui s'en va : son avancement, et si une pièce l'a chassée.
    pub fn depart(&self, i: usize, t: f32) -> Option<(f32, bool)> {
        let (t0, chassee) = self.partie_a[i];
        let k = (t - t0) / if chassee { 0.2 } else { 0.1 };
        (0.0..1.0).contains(&k).then_some((k, chassee))
    }
}

pub fn trace_croix(age: f32) -> (f32, f32) {
    if age < 0.0 {
        return (0.0, 0.0);
    }
    (0.35 + 0.65 * sort(part(age, 0.0, 0.06)), sort(part(age, 0.045, 0.065)))
}
