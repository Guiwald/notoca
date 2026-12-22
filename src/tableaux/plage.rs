//! « La Plage » : un matin d'été au bord de l'eau. La surprise : un dauphin saute au large, devant le soleil.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "La Plage",
    objets: [
        Objet { nom: "Le cornet de glace", pluriel: false, l: 86.0, h: 198.0, x: 388.0, y: 663.0, g: 0.93, pose: Pose::Sol, numero: (0.0, -100.0), dessin: cornet },
        Objet { nom: "Le ballon", pluriel: false, l: 112.0, h: 112.0, x: 577.0, y: 738.0, g: 0.97, pose: Pose::Sol, numero: (0.0, -56.0), dessin: ballon },
        Objet { nom: "Le seau de plage", pluriel: false, l: 152.0, h: 146.0, x: 274.0, y: 788.0, g: 0.93, pose: Pose::Sol, numero: (-20.0, -44.0), dessin: seau },
        Objet { nom: "La bouée", pluriel: false, l: 160.0, h: 166.0, x: 398.0, y: 462.0, g: 0.94, pose: Pose::Air, numero: (0.0, -30.0), dessin: bouee },
        Objet { nom: "Le masque de plongée", pluriel: false, l: 160.0, h: 120.0, x: 432.0, y: 787.0, g: 0.93, pose: Pose::Sol, numero: (-14.0, -44.0), dessin: masque },
        Objet { nom: "Le crabe", pluriel: false, l: 186.0, h: 126.0, x: 102.0, y: 769.0, g: 0.91, pose: Pose::Sol, numero: (0.0, -42.0), dessin: crabe },
        Objet { nom: "La mouette", pluriel: false, l: 172.0, h: 250.0, x: 550.0, y: 406.0, g: 1.0, pose: Pose::Air, numero: (0.0, -170.0), dessin: mouette },
        Objet { nom: "Le transat", pluriel: false, l: 194.0, h: 206.0, x: 530.0, y: 630.0, g: 1.0, pose: Pose::Sol, numero: (4.0, -84.0), dessin: transat },
        Objet { nom: "Le voilier", pluriel: false, l: 206.0, h: 254.0, x: 192.0, y: 357.0, g: 1.04, pose: Pose::Air, numero: (-38.0, -118.0), dessin: voilier },
        Objet { nom: "Le château de sable", pluriel: false, l: 290.0, h: 250.0, x: 188.0, y: 625.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -110.0), dessin: chateau },
    ],
    ordre: [8, 6, 3, 7, 9, 0, 1, 2, 4, 5],
    vide: [(0xEAD6C2, 0x9C7468), (0xDDF1EE, 0x4C90A6)],
    encre: 0x5A4350,
    ombre: (0x8A6A78, 0.26),
    decor,
    devant,
};

// ---------------------------------------------------------------------------------------------------
// Quelques outils de plus
// ---------------------------------------------------------------------------------------------------

/// Une étoffe tendue entre deux lignes de même longueur, de la couleur `ca` à la couleur `cb` : un détail, sans trait.
fn etoffe(p: &Plume, a: &[Vec2], b: &[Vec2], ca: Color, cb: Color) {
    if !matches!(p.mode, Mode::Peint(_)) {
        return;
    }
    let (ca, cb) = (p.teinte(ca), p.teinte(cb));
    let mut vertices = Vec::with_capacity(a.len() * 2);
    let mut indices = Vec::with_capacity(a.len() * 6);
    for (i, (u, v)) in a.iter().zip(b).enumerate() {
        for (w, c) in [(u, ca), (v, cb)] {
            let q = p.p(w.x, w.y);
            vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, c));
        }
        if i > 0 {
            let k = i as u16 * 2;
            indices.extend([k - 2, k - 1, k, k - 1, k + 1, k]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// La même, entre deux lignes d'horizon, de `x0` à `x1`.
fn nappe(p: &Plume, x0: f32, x1: f32, haut: impl Fn(f32) -> f32, bas: impl Fn(f32) -> f32, ca: Color, cb: Color) {
    let n = ((x1 - x0) / 7.0).ceil().max(2.0);
    let bord = |f: &dyn Fn(f32) -> f32| -> Vec<Vec2> { (0..=n as usize).map(|i| x0 + (x1 - x0) * i as f32 / n).map(|x| vec2(x, f(x))).collect() };
    etoffe(p, &bord(&haut), &bord(&bas), ca, cb);
}

/// Un contour aux coins francs : des courbes mises bout à bout.
fn bords(c: &[&[(f32, f32)]]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = c.iter().flat_map(|c| courbe(c)).collect();
    out.dedup();
    if out.first() == out.last() {
        out.pop();
    }
    out
}

/// Une barre ronde et droite, d'épaisseur `ep` sans son trait.
fn barre(p: &Plume, a: Vec2, b: Vec2, ep: f32, c: Color, d: Color) {
    membre(p, &[a, b], |_| ep + p.ep, c, d);
}

/// Un détail de forme quelconque : comme `creux`, mais sans trait et absent de la silhouette.
fn pan(p: &Plume, pts: &[Vec2], haut: Color, bas: Color) {
    if matches!(p.mode, Mode::Peint(_)) {
        creux(&p.trait_de(0.0), pts, haut, bas);
    }
}

/// Des grains de sable ; `f` place deux hasards de 0 à 1.
fn grains(p: &Plume, n: u32, sel: u32, f: impl Fn(f32, f32) -> (f32, f32)) {
    for k in 0..n {
        let (x, y) = f(des(k, sel), des(k, sel + 1));
        p.rond(x, y, 1.3, if k % 3 == 0 { voile(0xFFFFFF, 0.88) } else { voile(0xCB925D, 0.8) });
    }
}

/// Des rides d'écume qui glissent : (x, y, demi-longueur).
fn rides(p: &Plume, vie: Option<f32>, ep: f32, l: &[(f32, f32, f32)]) {
    for (k, &(x, y, l)) in l.iter().enumerate() {
        let x = x + l * 0.09 * (vie.unwrap_or(0.0) * 1.2 + k as f32 * 1.8).sin();
        p.ligne(&courbe(&[(x - l, y), (x - l * 0.48, y + l * 0.05), (x + l * 0.04, y - l * 0.04), (x + l * 0.5, y + l * 0.04), (x + l, y - l * 0.02)]), ep, voile(0xFFFFFF, 0.92));
    }
}

/// Un œil rond, son éclat ; il cligne toutes les `per` secondes.
fn oeil(p: &Plume, x: f32, y: f32, r: f32, vie: Option<f32>, per: f32) {
    if vie.map_or(false, |t| (t / per).fract() > 0.95) {
        p.crayon(&courbe(&[(x - r, y), (x, y + r * 0.6), (x + r, y)]), 3.2);
    } else {
        p.plein(&ellipse(x, y, r, r * 1.16, 0.0, 16), p.encre, p.encre);
        p.rond(x - r * 0.35, y - r * 0.46, r * 0.37, WHITE);
    }
}

/// Le point d'une ligne à la fraction `k` de ses points.
fn sur(l: &[Vec2], k: f32) -> Vec2 {
    let v = k.clamp(0.0, 1.0) * (l.len() - 1) as f32;
    let i = (v as usize).min(l.len() - 2);
    l[i].lerp(l[i + 1], v - i as f32)
}

/// La part d'une forme qui tient dans un contour convexe : une rayure, un reflet, sans jamais déborder.
fn coupe(forme: &[Vec2], convexe: &[Vec2]) -> Vec<Vec2> {
    let n = convexe.len();
    let sens = (0..n).map(|i| convexe[i].perp_dot(convexe[(i + 1) % n])).sum::<f32>().signum();
    let mut out = forme.to_vec();
    for i in 0..n {
        let (a, b) = (convexe[i], convexe[(i + 1) % n]);
        let d = |v: Vec2| (b - a).perp_dot(v - a) * sens;
        let q = std::mem::take(&mut out);
        for (k, &v) in q.iter().enumerate() {
            let w = q[(k + 1) % q.len()];
            let (dv, dw) = (d(v), d(w));
            if dv >= 0.0 {
                out.push(v);
            }
            if (dv >= 0.0) != (dw >= 0.0) {
                out.push(v.lerp(w, dv / (dv - dw)));
            }
        }
    }
    out
}

fn bande_h(y0: f32, y1: f32) -> Vec<Vec2> {
    poly(&[(-400.0, y0), (400.0, y0), (400.0, y1), (-400.0, y1)])
}

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

const HORIZON: f32 = 290.0;
/// Le soleil, bas sur l'eau.
const SOLEIL: (f32, f32) = (398.0, 206.0);

/// De 0 (à gauche, tout près) à 1 (à droite, au loin).
fn loin(x: f32) -> f32 {
    let v = (x / L).clamp(0.0, 1.0).powf(1.35);
    v * v * (3.0 - 2.0 * v)
}

/// Où l'eau s'arrête, au repos : le rivage descend en diagonale, de la droite vers la gauche.
fn rivage(x: f32) -> f32 {
    524.0 - 142.0 * loin(x) + 4.0 * (x * 0.021 + 0.6).sin()
}

/// Le bord de l'eau, qui va et vient.
fn bord(x: f32, t: f32) -> f32 {
    rivage(x) + (1.0 - 0.55 * loin(x)) * (8.0 * (t * 0.8 - x * 0.004).sin() + 3.4 * (x * 0.045 + t * 0.35).sin() + 2.0 * (x * 0.103 - t * 0.2).sin())
}

/// Un long nuage mince, plat dessous.
fn nuage(p: &Plume, x: f32, y: f32, l: f32, h: f32, haut: Color, bas: Color) {
    let s = if (l * 7.0 + h) as i32 % 3 == 0 { -1.0 } else { 1.0 };
    let q = p.va(x, y).plie(Vec2::ZERO, 0.0, l * s, h);
    q.plein(&lisse(&[(-1.0, 0.0), (-0.66, -0.36), (-0.46, -0.4), (-0.34, -0.74), (-0.2, -0.78), (-0.06, -1.0), (0.12, -0.96), (0.24, -0.62), (0.4, -0.58), (0.56, -0.28), (1.0, 0.0), (0.5, 0.26), (-0.1, 0.34), (-0.6, 0.22)]), haut, bas);
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0xA8D2EE), (90.0, 0xC3E0F1), (165.0, 0xE9E6E6), (225.0, 0xFFE0CC), (HORIZON + 2.0, 0xFFD2BC)]);
    let (sx, sy) = SOLEIL;
    lueur(p, sx, sy + 20.0, 330.0, 190.0, voile(0xFFF0C8, 0.85));
    // Les rayons, à peine visibles.
    for k in 0..9 {
        let a = -PI * (0.06 + 0.11 * k as f32) + 0.03 * (t * 0.17 + k as f32 * 2.0).sin();
        let l = 0.035 + 0.03 * des(k, 11);
        let (r0, r1) = (40.0, 330.0 + 120.0 * des(k, 12));
        let d = |a: f32, r: f32| vec2(sx + r * a.cos(), sy + r * a.sin());
        let v = |a: f32| [d(a, r0), d(a, r1)];
        let (c, z) = (voile(0xFFF8E0, 0.2 + 0.07 * (t * 0.31 + k as f32 * 1.7).sin()), voile(0xFFF8E0, 0.0));
        let (g, m) = (v(a - l), v(a + l));
        etoffe(p, &[g[0], m[0]], &[g[1], m[1]], c, z);
    }
    for (r, a) in [(62.0, 0.3), (45.0, 0.42)] {
        p.rond(sx, sy, r, voile(0xFFF6DA, a));
    }
    p.plein(&ellipse(sx, sy, 32.0, 32.0, 0.0, 40), hex(0xFFFCEC), hex(0xFFEFC4));
    // De longs nuages roses : larges en haut, minces et serrés vers l'horizon.
    let (rose, clair) = (0xFFC9C4u32, 0xFFF6F2u32);
    for (k, (x, y, l, h, a)) in [
        (96.0f32, 52.0f32, 150.0f32, 22.0f32, 0.75f32), (190.0, 74.0, 130.0, 15.0, 0.6), (30.0, 92.0, 110.0, 12.0, 0.5),
        (520.0, 60.0, 170.0, 24.0, 0.8), (420.0, 88.0, 120.0, 13.0, 0.6), (618.0, 104.0, 120.0, 15.0, 0.65), (330.0, 34.0, 90.0, 11.0, 0.5),
        (330.0, 148.0, 128.0, 11.0, 0.65), (470.0, 170.0, 110.0, 9.0, 0.7), (70.0, 158.0, 120.0, 10.0, 0.6), (600.0, 192.0, 100.0, 8.0, 0.6),
        (440.0, 226.0, 120.0, 7.0, 0.75), (330.0, 246.0, 90.0, 5.0, 0.6), (520.0, 258.0, 110.0, 5.0, 0.6), (180.0, 214.0, 100.0, 7.0, 0.5),
    ].into_iter().enumerate() {
        let x = x + (6.0 + h * 0.7) * (t * 0.07 + k as f32 * 1.9).sin();
        nuage(p, x, y, l, h, voile(clair, a), voile(rose, a));
    }
}

/// Une petite maison au loin : ses murs, son toit, une fenêtre.
fn maison(p: &Plume, x: f32, y: f32, l: f32, h: f32, toit: u32) {
    p.plein(&poly(&[(x, y - h), (x + l, y - h), (x + l, y + 3.0), (x, y + 3.0)]), hex(0xFFFAF6), hex(0xF3E9EA));
    p.plein(&poly(&[(x + l * 0.62, y - h), (x + l, y - h), (x + l, y + 3.0), (x + l * 0.62, y + 3.0)]), hex(0xE9E0EA), hex(0xE2DCE8));
    p.plein(&poly(&[(x - 1.4, y - h + 0.4), (x + l * 0.3, y - h - 4.6), (x + l * 0.78, y - h - 4.6), (x + l + 1.4, y - h + 0.4)]), hex(toit), hex(toit));
    p.plein(&poly(&[(x + l * 0.2, y - h * 0.7), (x + l * 0.38, y - h * 0.7), (x + l * 0.38, y - h * 0.38), (x + l * 0.2, y - h * 0.38)]), hex(0xB9C6DA), hex(0xB9C6DA));
}

fn lointain(p: &Plume) {
    // À droite, des îlots dans la brume.
    for (x, l, h, c) in [(612.0, 74.0, 30.0, 0xDCD5E2u32), (486.0, 40.0, 15.0, 0xE2D8E0), (548.0, 34.0, 20.0, 0xD3D2E2), (640.0, 40.0, 18.0, 0xCBD0E2)] {
        let y = HORIZON + 1.0;
        p.plein(&lisse(&[(x - l, y), (x - l * 0.6, y - h * 0.5), (x - l * 0.2, y - h), (x + l * 0.2, y - h * 0.82), (x + l * 0.6, y - h * 0.5), (x + l, y), (x, y + 1.0)]), hex(c), hex(0xF3DDD6));
    }
    // À gauche, le cap et son village blanc.
    sol(p, &[(-6.0, 214.0), (40.0, 222.0), (96.0, 236.0), (150.0, 258.0), (210.0, 270.0), (262.0, 291.0)], HORIZON + 1.0, 0xCAD6E8, 0xE4DEE4);
    let toits = [0xF3C0B2u32, 0xEFCDBD, 0xEBB9B4];
    for (k, (x, y, l, h)) in [(6.0f32, 236.0f32, 13.0f32, 12.0f32), (24.0, 238.0, 11.0, 15.0), (58.0, 246.0, 13.0, 12.0), (76.0, 252.0, 12.0, 10.0), (-4.0, 251.0, 14.0, 12.0), (14.0, 254.0, 15.0, 13.0), (34.0, 256.0, 13.0, 15.0), (52.0, 260.0, 15.0, 12.0), (72.0, 265.0, 12.0, 11.0), (90.0, 268.0, 13.0, 10.0)].into_iter().enumerate() {
        if k == 4 {
            // Le clocher.
            p.plein(&poly(&[(41.0, 214.0), (50.0, 214.0), (50.0, 250.0), (41.0, 250.0)]), hex(0xFFFAF6), hex(0xF0E6EA));
            p.plein(&poly(&[(47.0, 214.0), (50.0, 214.0), (50.0, 250.0), (47.0, 250.0)]), hex(0xE6DEEA), hex(0xE2DCE8));
            p.plein(&poly(&[(39.6, 214.6), (45.5, 200.0), (51.4, 214.6)]), hex(toits[0]), hex(toits[2]));
            p.rond(45.0, 222.0, 1.9, hex(0xB9C6DA));
        }
        maison(p, x, y, l, h, toits[k % 3]);
    }
    for (x, y, r) in [(4.0, 262.0, 9.0), (30.0, 266.0, 8.0), (62.0, 272.0, 9.0), (104.0, 270.0, 8.0), (122.0, 268.0, 7.0), (88.0, 246.0, 6.0)] {
        p.plein(&bosses(x, y, r * 1.4, r, 6, 0.2, 0.4), hex(0xBCD6CF), hex(0xC6D9D8));
    }
    sol(p, &[(-6.0, 262.0), (50.0, 272.0), (110.0, 272.0), (160.0, 280.0), (232.0, 291.0)], HORIZON + 1.0, 0xBDD3D8, 0xD6DEDF);
}

/// Le dauphin de la surprise : son corps suit l'arc de son saut. `u` : de 0 (il sort de l'eau) à 1 (il y rentre).
fn dauphin(p: &Plume, u: f32, a: f32) {
    let th = PI * (1.12 - 1.24 * u);
    let (x, y) = (385.0 + 72.0 * th.cos(), 336.0 - 128.0 * th.sin());
    let q = p.va(x, y).plie(Vec2::ZERO, (128.0 * th.cos()).atan2(72.0 * th.sin()), 0.94, 0.94).trait_de(0.0);
    // Du corps droit (`s` le long, `h` en travers) au corps cambré.
    let c = |pts: &[(f32, f32)]| -> Vec<Vec2> {
        const R: f32 = 128.0;
        lisse_fine(pts).into_iter().map(|v| vec2((R + v.y) * (v.x / R).sin(), R - (R + v.y) * (v.x / R).cos())).collect()
    };
    let (dos, flanc, ventre) = (voile(0x5F8DBC, a), voile(0x86B4D4, a), voile(0xEAF4F6, a));
    for pts in [
        &[(-56.0f32, 3.0f32), (-70.0, 9.0), (-84.0, 20.0), (-90.0, 17.0), (-82.0, 4.0), (-66.0, -3.0)][..],
        &[(-56.0, 1.0), (-68.0, -4.0), (-80.0, -14.0), (-87.0, -14.0), (-80.0, 0.0), (-66.0, 4.0)],
        &[(16.0, 17.0), (4.0, 30.0), (-10.0, 38.0), (-14.0, 35.0), (-8.0, 24.0), (-10.0, 15.0)],
    ] {
        q.plein(&c(pts), dos, dos);
    }
    q.plein(&c(&[(70.0, -3.0), (60.0, 2.6), (51.0, 6.0), (43.0, 14.0), (26.0, 19.0), (4.0, 20.0), (-20.0, 16.0), (-42.0, 8.0), (-62.0, 4.0), (-62.0, -2.0), (-40.0, -6.0), (-16.0, -13.0), (10.0, -17.0), (34.0, -14.0), (50.0, -8.0), (62.0, -8.0)]), dos, flanc);
    q.plein(&c(&[(66.0, -5.4), (50.0, -3.0), (30.0, -4.0), (4.0, -8.0), (-24.0, -7.6), (-44.0, -4.0), (-20.0, -12.0), (8.0, -16.4), (34.0, -13.4), (50.0, -7.6), (60.0, -7.8)]), ventre, ventre);
    q.plein(&c(&[(28.0, -8.0), (18.0, -22.0), (4.0, -31.0), (0.0, -28.0), (7.0, -17.0), (13.0, -8.0)]), voile(0x4F7DAE, a), dos);
    q.ligne(&c(&[(66.0, -3.0), (56.0, -2.4), (45.0, -0.6), (44.0, -0.8), (56.0, -2.6)])[..18], 1.8, voile(0x3F6592, a));
    let o = c(&[(40.0, 4.4), (40.1, 4.4), (40.0, 4.5)])[0];
    q.rond(o.x, o.y, 2.7, voile(0x34486E, a));
    q.rond(o.x + 0.8, o.y - 0.9, 0.9, voile(0xFFFFFF, a));
    q.ligne(&c(&[(30.0, 15.0), (10.0, 17.0), (-14.0, 14.0), (-12.0, 14.0)])[..14], 2.6, voile(0xFFFFFF, 0.45 * a));
}

/// Une gerbe d'éclaboussures à la surface ; `u` : son âge, de 0 à 1.
fn gerbe(p: &Plume, x: f32, y: f32, u: f32, a: f32) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let f = a * (1.0 - u) * (u * 9.0).min(1.0);
    for k in 0..15u32 {
        let s = (des(k, 21) - 0.5) * 2.0;
        let h = (52.0 - 26.0 * s.abs()) * (0.6 + 0.4 * des(k, 22));
        let (dx, dy) = (s * 44.0 * u.powf(0.7), -h * 4.0 * u * (1.0 - u));
        let r = (3.8 - 2.0 * u) * (0.6 + 0.6 * des(k, 23));
        p.plein(&ellipse(x + dx, y + dy, r, r * 1.2, 0.0, 10), voile(0xFFFFFF, f), voile(0xD9F3F4, f));
    }
    for k in 0..2 {
        let r = 14.0 + 46.0 * u + 18.0 * k as f32;
        let c = ellipse(x, y + 5.0, r, r * 0.2, 0.0, 30);
        p.ligne(&c.iter().copied().chain(c.iter().take(2).copied()).collect::<Vec<_>>(), 2.4, voile(0xFFFFFF, 0.8 * f));
    }
}

fn mer(p: &Plume, t: f32) {
    // Des bandes de turquoise, d'abord serrées, puis larges.
    for (k, (y, c)) in [(308.0f32, 0x9BDBDEu32), (326.0, 0x83D2D8), (350.0, 0x70C8D2), (382.0, 0x66C3CE), (420.0, 0x70CBCF), (462.0, 0x86D6D2)].into_iter().enumerate() {
        let k = k as f32;
        let f = move |x: f32| y + (1.0 + k * 0.9) * (x * (0.03 - 0.003 * k) + t * 0.4 + k * 2.0).sin() + (0.6 + 0.5 * k) * (x * 0.071 - t * 0.3 + k).sin();
        nappe(p, 0.0, L, f, |_| 540.0, hex(c), hex(0xA6E6DA));
    }
    // De petites vagues, plus longues vers nous.
    for k in 0..64u32 {
        let u = (k as f32 + des(k, 31)) / 64.0;
        let y = HORIZON + 6.0 + 210.0 * u.powf(1.5);
        let x = des(k, 32) * (L + 80.0) - 40.0 + (4.0 + 12.0 * u) * (t * 0.35 + k as f32 * 1.3).sin();
        let (l, h) = (7.0 + 26.0 * u, 0.8 + 3.0 * u);
        let c = if k % 3 == 0 { voile(0x4FB2C2, 0.42) } else { voile(0xE9FBF8, 0.5 + 0.2 * (t * 0.7 + k as f32).sin()) };
        p.ligne(&courbe(&[(x - l, y), (x - l * 0.45, y - h), (x, y + h * 0.3), (x + l * 0.5, y - h), (x + l, y)]), 1.2 + 1.3 * u, c);
    }
    // Le chemin du soleil sur l'eau : il scintille.
    lueur(p, SOLEIL.0, HORIZON + 8.0, 150.0, 70.0, voile(0xFFF0D0, 0.7));
    for k in 0..70u32 {
        let u = des(k, 41).powf(1.3);
        let y = HORIZON + 3.0 + 160.0 * u;
        let x = SOLEIL.0 + (des(k, 42) - 0.5) * (56.0 + 170.0 * u);
        let s = 0.5 + 0.5 * (t * (0.7 + 0.6 * des(k, 43)) + k as f32 * 2.4).sin();
        let l = (4.0 + 11.0 * u) * (0.6 + 0.5 * s);
        p.plein(&ellipse(x, y, l, 0.9 + 1.7 * u, 0.0, 12), voile(0xFFFDF0, 0.25 + 0.65 * s), voile(0xFFF0CC, 0.25 + 0.65 * s));
    }
}

/// Une ligne d'écume le long du rivage, à `d` de lui : festonnée, avec ses trous.
fn ecume(p: &Plume, t: f32, d: f32, e: f32, a: f32, sel: f32) {
    let f = move |x: f32| 1.0 - 0.55 * loin(x);
    let haut = move |x: f32| bord(x, t) - (d + e * (0.7 + 0.5 * (x * 0.037 + sel).sin() + 0.3 * (x * 0.09 - sel).sin())) * f(x);
    let bas = move |x: f32| bord(x, t) - (d - 2.4 * (x * 0.085 + sel * 2.0).sin().abs() - 1.4) * f(x);
    nappe(p, 0.0, L, haut, bas, voile(0xFFFFFF, a * 0.55), voile(0xFFFFFF, a));
}

fn plage(p: &Plume, t: f32) {
    // L'eau devient claire au-dessus du sable.
    let f = |x: f32| 1.0 - 0.55 * loin(x);
    nappe(p, 0.0, L, |x| bord(x, t) - 74.0 * f(x), |x| bord(x, t) + 2.0, voile(0xC9F0E2, 0.0), voile(0xE4F3DC, 0.9));
    // Deux vagues viennent mourir au bord, chacune à son tour.
    for k in 0..3 {
        let u = (t * 0.075 + 0.16 + k as f32 / 3.0).fract();
        ecume(p, t, 96.0 * (1.0 - u).powf(1.2) + 6.0, 4.0 + 7.0 * u, 0.85 * (u * PI).sin().powf(0.7), k as f32 * 2.1 + 1.0);
    }
    // Le sable sec, puis le sable mouillé, plus foncé, où le ciel se reflète.
    nappe(p, 0.0, L, |x| bord(x, t), |_| 640.0, hex(0xFDEFD2), hex(0xFBE6C0));
    nappe(p, 0.0, L, |_| 639.5, |_| H, hex(0xFBE6C0), hex(0xF3D2A0));
    let laisse = |x: f32| rivage(x) + (40.0 + 5.0 * (x * 0.024 + 1.0).sin() + 3.0 * (x * 0.067).sin()) * f(x);
    nappe(p, 0.0, L, |x| bord(x, t), |x| laisse(x) + 7.0 * f(x), voile(0xE2C096, 0.5), voile(0xE8C79C, 0.4));
    nappe(p, 0.0, L, |x| bord(x, t), laisse, voile(0xC9A583, 0.75), voile(0xDDB88E, 0.7));
    nappe(p, 0.0, L, |x| bord(x, t), |x| laisse(x) - 10.0 * f(x), voile(0xFFE3DA, 0.75), voile(0xFFDCD2, 0.0));
    for k in 0..12u32 {
        let x = (k as f32 + des(k, 51)) / 12.0 * L;
        let g = f(x);
        lueur(p, x, rivage(x) + (16.0 + 14.0 * des(k, 52)) * g, 34.0 * g + 8.0, 3.4 * g, voile(0xFFFBF2, 0.7 + 0.2 * (t * 0.6 + k as f32 * 1.7).sin()));
    }
    ecume(p, t, 5.0, 8.0, 0.95, 0.4);
    // Quelques bulles d'écume laissées sur le sable.
    for k in 0..26u32 {
        let x = des(k, 53) * L;
        let g = f(x);
        p.rond(x, bord(x, t) + (3.0 + 9.0 * des(k, 54)) * g, (1.2 + 1.6 * des(k, 55)) * g, voile(0xFFFFFF, 0.8));
    }
    // De larges ondulations, puis des rides fines, selon la pente.
    for (y, h, a) in [(566.0f32, 40.0f32, 0.35f32), (650.0, 46.0, 0.4), (728.0, 50.0, 0.4)] {
        let l = move |x: f32| y - 34.0 * loin(x) + 9.0 * (x * 0.013 + y).sin() + 3.0 * (x * 0.034 + y).sin();
        nappe(p, 0.0, L, l, move |x| l(x) + h, voile(0xE9BE86, a), voile(0xE9BE86, 0.0));
        nappe(p, 0.0, L, move |x| l(x) - 16.0, l, voile(0xFFFAE8, 0.0), voile(0xFFFAE8, a * 1.6));
    }
    for k in 0..40u32 {
        let u = (k as f32 + des(k, 61)) / 40.0;
        let x = des(k, 62) * L;
        let y = laisse(x) + 16.0 + (H - 20.0 - laisse(x)) * u;
        let l = 12.0 + 30.0 * u * (0.5 + des(k, 63));
        let v = courbe(&[(x - l, y + l * 0.05), (x - l * 0.4, y - 2.0 - 2.0 * u), (x + l * 0.2, y + 1.0), (x + l, y - 2.4 - l * 0.05)]);
        p.va(0.0, 1.9).ligne(&v, 1.4 + 1.2 * u, voile(0xFFFBEE, 0.8));
        p.ligne(&v, 1.4 + 1.2 * u, voile(0xE3BA84, 0.75));
    }
    for k in 0..90u32 {
        let x = des(k, 64) * L;
        let y = laisse(x) + 8.0 + (H - laisse(x)) * des(k, 65);
        p.rond(x, y, 0.9 + 1.1 * des(k, 66) * (y / H), if k % 3 == 0 { voile(0xFFFFFF, 0.9) } else { voile(0xDDB07C, 0.8) });
    }
}

/// Un coquillage minuscule, en éventail.
fn coquille(p: &Plume, x: f32, y: f32, g: f32, rot: f32, c: u32, d: u32) {
    let q = p.va(x, y).plie(Vec2::ZERO, rot, g, g);
    p.plein(&ellipse(x + 1.0, y + 1.4 * g, 7.0 * g, 2.6 * g, 0.0, 14), voile(0xC79A72, 0.45), voile(0xC79A72, 0.45));
    q.plein(&lisse(&[(0.0, 2.0), (-6.4, -2.4), (-5.6, -7.6), (0.0, -9.8), (5.6, -7.6), (6.4, -2.4)]), hex(c), hex(d));
    for a in [-3.4, 0.0, 3.4] {
        q.ligne(&poly(&[(a * 0.15, 0.0), (a, -7.4)]), 1.0, voile(0xFFFFFF, 0.8));
    }
}

/// Des traces de pas : le talon, la plante, les doigts.
fn pas(p: &Plume, x: f32, y: f32, g: f32, rot: f32, cote: f32) {
    let q = p.va(x, y).plie(Vec2::ZERO, 0.0, g, g * 0.62).plie(Vec2::ZERO, rot, cote, 1.0);
    for (dy, c) in [(1.8, voile(0xFFFBEC, 0.85)), (0.0, voile(0xDDB07C, 0.8))] {
        let q = q.va(0.0, dy);
        q.plein(&lisse(&[(-4.4, 12.0), (0.0, 16.0), (4.4, 12.0), (3.6, 2.0), (6.4, -8.0), (3.0, -14.0), (-4.6, -13.0), (-6.6, -6.0), (-3.4, 2.0)]), c, c);
        for (x, y, r) in [(-4.6, -18.4, 2.7), (0.2, -19.6, 2.2), (3.9, -18.0, 1.9), (6.8, -14.6, 1.6)] {
            q.rond(x, y, r, c);
        }
    }
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    ciel(p, t);
    lointain(p);
    degrade(p, 0.0, L, &[(HORIZON, 0xC9E9E6), (322.0, 0xA2DEE0), (540.0, 0xA6E6DA)]);
    // Le tableau fini : le dauphin saute devant le soleil, encore et encore.
    let fini = e.surprise();
    if fini > 0.0 {
        let k = if e.calme { 0.5 } else { ((t - 1.7) / 7.4).rem_euclid(1.0) * 7.4 / 3.4 };
        if k < 1.0 {
            dauphin(p, k, fini);
        }
        mer(p, t);
        gerbe(p, 316.0, 334.0, k / 0.42 - 0.12, fini);
        gerbe(p, 461.0, 334.0, k / 0.5 - 1.66, fini);
    } else {
        mer(p, t);
    }
    plage(p, t);
    serviette(p);
    // Au bout de la plage, une dune et ses herbes.
    oyats(p, 640.0, 398.0, 34.0, 9, -0.5, t, 0xA9C6A2, 0xD5DDB2);
    oyats(p, 616.0, 402.0, 22.0, 6, 0.4, t, 0xB4CDA8, 0xDCE2BA);
    for (x, y, g, r, c, d) in [(346.0, 742.0, 1.2, -0.3, 0xFFD9CCu32, 0xF2A79Au32), (30.0, 640.0, 1.0, 0.4, 0xFFF3E2, 0xEBC9B0), (632.0, 500.0, 0.8, -0.2, 0xFFE3D6, 0xF0B4A4), (470.0, 560.0, 0.8, 0.5, 0xE9DCF2, 0xC3ABDC), (180.0, 786.0, 1.1, 0.2, 0xE9DCF2, 0xC3ABDC), (520.0, 700.0, 1.0, 0.3, 0xFFF3E2, 0xEBC9B0), (24.0, 572.0, 0.8, -0.4, 0xFFD9CC, 0xF2A79A)] {
        coquille(p, x, y, g, r, c, d);
    }
    for k in 0..7 {
        let u = k as f32 / 6.0;
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        pas(p, 356.0 + 66.0 * u * u + s * (9.0 - 3.0 * u), 786.0 - 270.0 * u, 1.0 - 0.45 * u, 0.1 + 0.2 * u, s);
    }
}

/// La serviette, posée en perspective : ses rayures fuient, ses franges dépassent.
fn serviette(p: &Plume) {
    let (a, b, c, d) = (vec2(474.0, 646.0), vec2(640.0, 632.0), vec2(676.0, 702.0), vec2(456.0, 722.0));
    let v = |u: f32, k: f32| a.lerp(b, u).lerp(d.lerp(c, u), k) + vec2(0.0, 2.2 * (u * 13.0 + k * 3.0).sin() * (0.4 + k));
    let l = |k: f32| -> Vec<Vec2> { (0..=24).map(|i| v(i as f32 / 24.0, k)).collect() };
    etoffe(p, &l(1.0).iter().map(|v| *v + vec2(-3.0, 0.0)).collect::<Vec<_>>(), &l(1.0).iter().map(|v| *v + vec2(-4.0, 8.0)).collect::<Vec<_>>(), voile(0xA8765C, 0.4), voile(0xA8765C, 0.0));
    let teintes = [0xFFF6E6u32, 0xF9BDB0, 0xFFF6E6, 0xB4E2DC, 0xFFF6E6, 0xF9BDB0, 0xFFF6E6, 0xFBDDA2, 0xFFF6E6];
    let n = teintes.len() as f32;
    for (k, c) in teintes.into_iter().enumerate() {
        etoffe(p, &l(k as f32 / n), &l((k + 1) as f32 / n + 0.004), hex(c), hex(c));
    }
    for k in 0..22 {
        let w = v(0.0, (k as f32 + 0.5) / 22.0);
        p.ligne(&[w, w + vec2(-6.0 - 2.0 * des(k, 14), 1.6)], 1.6, hex(0xFFF1DC));
    }
    // Un pli, l'ombre des creux.
    for (u, w) in [(0.2f32, 0.07f32), (0.52, 0.09)] {
        let f = |u: f32| -> Vec<Vec2> { (0..=8).map(|i| v(u + 0.05 * i as f32 / 8.0, i as f32 / 8.0)).collect() };
        etoffe(p, &f(u), &f(u + w), voile(0xB58A86, 0.32), voile(0xB58A86, 0.0));
        etoffe(p, &f(u - w * 0.6), &f(u), voile(0xFFFFFF, 0.0), voile(0xFFFFFF, 0.5));
    }
}

/// Une touffe d'oyats : de longues feuilles qui ploient dans le vent.
fn oyats(p: &Plume, x: f32, y: f32, h: f32, n: u32, sens: f32, t: f32, bas: u32, haut: u32) {
    let q = p.trait_de(0.0);
    for k in 0..n {
        let (a, l) = (des(k, x.abs() as u32 + 3), h * (0.55 + 0.45 * des(k, x.abs() as u32 + 5)));
        let pied = x + (a - 0.5) * h * 0.42;
        let w = sens * (0.22 + 0.5 * des(k, 17)) + 0.5 * (a - 0.5) + 0.05 * (t * 1.1 + pied * 0.03 + a * 2.0).sin();
        membre(&q, &courbe(&[(pied, y), (pied + w * l * 0.22, y - l * 0.5), (pied + w * l * 0.62, y - l * 0.86), (pied + w * l * 1.02, y - l * 0.98)]), |k| h * 0.05 * (1.0 - 0.86 * k), hex(bas), mele(haut, 0xFFF0C0, 0.4 * a));
    }
}

/// Un liseron de dune : une corolle rose, rayée de blanc, à demi tournée.
fn liseron(p: &Plume, x: f32, y: f32, r: f32, rot: f32, t: f32) {
    let q = p.va(x, y).plie(Vec2::ZERO, rot + 0.06 * (t * 0.9 + x).sin(), r / 16.0, r / 16.0 * 0.86);
    q.plein(&(0..40).map(|i| { let a = i as f32 / 40.0 * TAU; let r = 15.0 + 1.2 * (a * 2.5).sin().abs(); vec2(r * a.cos(), r * a.sin()) }).collect::<Vec<_>>(), hex(0xFBC6CC), hex(0xF09FB0));
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU + 0.3;
        q.plein(&poly(&[(2.0 * (a + 1.4).cos(), 2.0 * (a + 1.4).sin()), (14.4 * (a - 0.13).cos(), 14.4 * (a - 0.13).sin()), (14.4 * (a + 0.13).cos(), 14.4 * (a + 0.13).sin())]), voile(0xFFFFFF, 0.85), voile(0xFFFFFF, 0.85));
    }
    q.rond(0.0, 0.0, 4.6, hex(0xFFF7E4));
    q.rond(0.0, 0.6, 2.0, hex(0xF7CE74));
}

/// Une feuille en cœur, charnue.
fn feuille(p: &Plume, x: f32, y: f32, r: f32, rot: f32) {
    let q = p.va(x, y).plie(Vec2::ZERO, rot, r / 10.0, r / 10.0);
    q.plein(&lisse(&[(0.0, 3.0), (-6.0, 6.0), (-10.0, 0.0), (-6.0, -8.0), (0.0, -12.0), (6.0, -8.0), (10.0, 0.0), (6.0, 6.0)]), hex(0xA9CFA0), hex(0x7FB08C));
    q.ligne(&poly(&[(0.0, 2.0), (0.0, -9.0)]), 1.2, voile(0xE6F4D2, 0.8));
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    // Deux coins de dune : du sable, des oyats, un liseron qui rampe.
    for s in [0.0f32, 1.0] {
        let m = |x: f32| if s > 0.5 { L - x } else { x };
        nappe(p, m(0.0).min(m(120.0)), m(0.0).max(m(120.0)), |x| H - 26.0 * (1.0 - m(x) / 120.0).max(0.0).powf(1.4), |_| H + 2.0, hex(0xF9E0B4), hex(0xEBC48E));
    }
    oyats(p, 2.0, H + 4.0, 66.0, 12, 0.5, t, 0x7FA88A, 0xBFD3A0);
    oyats(p, L - 2.0, H + 4.0, 68.0, 13, -0.5, t, 0x7FA88A, 0xBFD3A0);
    for (pts, f) in [
        (&[(4.0f32, 792.0f32), (34.0, 786.0), (62.0, 793.0), (92.0, 791.0)][..], [(24.0f32, 784.0f32, 8.0f32, -0.7f32), (52.0, 786.0, 7.0, 0.5), (80.0, 788.0, 6.4, 0.9)]),
        (&[(646.0, 786.0), (616.0, 780.0), (584.0, 790.0), (556.0, 790.0)], [(628.0, 776.0, 8.4, 0.5), (598.0, 780.0, 7.6, -0.6), (566.0, 785.0, 6.6, -0.9)]),
    ] {
        p.ligne(&courbe(pts), 2.6, hex(0x8FB58C));
        for (x, y, r, a) in f {
            feuille(p, x, y, r, a);
        }
    }
    liseron(p, 40.0, 780.0, 9.0, -0.2, t);
    liseron(p, 612.0, 773.0, 11.0, 0.2, t);
    liseron(p, 580.0, 785.0, 8.0, 0.5, t);
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

/// Le bois flotté, clair et foncé.
const BOIS: (u32, u32) = (0xEBC79C, 0xC4946C);

fn cornet(p: &Plume, vie: Option<f32>) {
    // Il se tasse et rebondit.
    let g = geste(vie, 4.4, 1.3, 0.0) - 0.5 * geste(vie, 4.4, 0.9, 3.1);
    let q = p.plie(vec2(0.0, -28.0), 0.02 * onde(vie, 3.1, 0.0), 1.0 + 0.05 * g, 1.0 - 0.06 * g);
    // La gaufre et son quadrillage.
    let l = |y: f32| 28.0 * (-16.0 - y) / 80.0;
    let gaufre = poly(&[(-l(-24.0), -24.0), (-28.0, -96.0), (28.0, -96.0), (l(-24.0), -24.0)]);
    q.forme(&gaufre, hex(0xFFD795), hex(0xE8A45E));
    let dedans: Vec<Vec2> = poly(&[(0.0, -20.0), (-25.4, -96.0), (25.4, -96.0)]);
    for k in 0..8 {
        let y = -118.0 + 15.0 * k as f32;
        for s in [-1.0f32, 1.0] {
            let v = coupe(&poly(&[(-40.0 * s, y), (40.0 * s, y + 46.0), (40.0 * s, y + 48.6), (-40.0 * s, y + 2.6)]), &dedans);
            q.plein(&v, voile(0xC27E46, 0.75), voile(0xC27E46, 0.75));
        }
    }
    q.plein(&poly(&[(-23.0, -92.0), (-16.0, -92.0), (-4.0, -44.0), (-6.0, -42.0)]), voile(0xFFFFFF, 0.4), voile(0xFFFFFF, 0.1));
    q.plein(&poly(&[(-26.0, -95.0), (26.0, -95.0), (22.0, -82.0), (-22.0, -82.0)]), voile(0x9C5A48, 0.35), voile(0x9C5A48, 0.0));
    // Le pâté de sable où il est planté, ses grains, un coquillage.
    p.forme(&lisse(&[(-43.0, 1.0), (-40.0, -9.0), (-30.0, -13.0), (-25.0, -21.0), (-13.0, -25.0), (-6.0, -32.0), (6.0, -33.0), (15.0, -26.0), (25.0, -23.0), (31.0, -14.0), (40.0, -10.0), (43.0, 1.0), (22.0, 4.0), (-22.0, 4.0)]), hex(0xFFEFC8), hex(0xEDBF80));
    p.plein(&lisse(&[(8.0, -4.0), (18.0, -14.0), (27.0, -14.0), (37.0, -6.0), (39.0, 0.0), (20.0, 1.6)]), voile(0xC98A58, 0.35), voile(0xC98A58, 0.35));
    p.ligne(&courbe(&[(-34.0, -8.0), (-22.0, -15.0), (-10.0, -21.0)]), 3.6, voile(0xFFFFFF, 0.7));
    grains(p, 20, 101, |a, b| (70.0 * a - 35.0, -1.0 - (19.0 - (29.4 * a - 14.7).abs()) * b));
    peigne(p, -17.0, -5.0, 7.0, 0xE8DBF6, 0xBBA0DC);
    // Une gaufrette, derrière les boules.
    let c = q.trait_de(3.6);
    c.forme(&poly(&[(12.0, -150.0), (28.0, -190.0), (37.0, -186.0), (24.0, -146.0)]), hex(0xF9D090), hex(0xDD9B5C));
    for k in 0..3 {
        let y = -181.0 + 9.0 * k as f32;
        c.crayon(&poly(&[(24.6 - 3.7 * k as f32, y), (33.6 - 3.5 * k as f32, y + 1.0)]), 2.0);
    }
    // La boule à la fraise, qui coule ; la boule à la menthe ; la cerise.
    let k = 3.0 * geste(vie, 3.6, 1.8, 0.0);
    q.forme(&lisse(&[(-33.0, -102.0), (-31.0, -89.0), (-23.0, -92.0), (-16.0, -82.0), (-9.0, -90.0), (-1.0, -89.0), (4.0, -76.0 + k), (10.0, -74.0 + k), (14.0, -88.0), (22.0, -91.0), (29.0, -85.0), (34.0, -100.0), (30.0, -120.0), (16.0, -135.0), (0.0, -138.0), (-16.0, -135.0), (-30.0, -120.0)]), hex(0xFFC9D2), hex(0xF48FA6));
    q.plein(&ellipse(-19.0, -113.0, 5.0, 9.0, 0.5, 16), voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.6));
    for (x, y) in [(12.0, -104.0), (22.0, -112.0), (-4.0, -99.0), (-24.0, -99.0)] {
        q.rond(x, y, 1.9, hex(0xE4708C));
    }
    q.forme(&lisse(&[(-26.0, -136.0), (-23.0, -126.0), (-15.0, -130.0), (-7.0, -122.0), (1.0, -129.0), (9.0, -123.0), (17.0, -130.0), (24.0, -126.0), (27.0, -138.0), (24.0, -154.0), (12.0, -166.0), (0.0, -168.0), (-12.0, -166.0), (-24.0, -154.0)]), hex(0xE2F9EC), hex(0x9ADBC6));
    q.plein(&ellipse(-14.0, -149.0, 4.4, 8.0, 0.55, 16), voile(0xFFFFFF, 0.85), voile(0xFFFFFF, 0.7));
    for (x, y, a, c) in [(4.0f32, -152.0f32, 0.6f32, 0xF58F86u32), (15.0, -146.0, -0.5, 0xFFD070), (-3.0, -139.0, -0.9, 0x9C82D0), (10.0, -136.0, 0.3, 0xF58F86), (13.0, -157.0, 1.0, 0x5FB6C6), (-16.0, -136.0, 0.2, 0xFFD070)] {
        q.ligne(&[vec2(x - 2.8 * a.cos(), y - 2.8 * a.sin()), vec2(x + 2.8 * a.cos(), y + 2.8 * a.sin())], 2.8, hex(c));
    }
    let c = q.plie(vec2(-3.0, -168.0), 0.07 * onde(vie, 2.2, 0.4), 1.0, 1.0);
    c.crayon(&courbe(&[(-2.0, -180.0), (0.0, -190.0), (8.0, -197.0)]), 3.6);
    c.trait_de(4.0).forme(&ellipse(-3.0, -174.0, 10.6, 10.0, 0.0, 24), hex(0xFF8E86), hex(0xD9455A));
    c.plein(&ellipse(-6.6, -178.0, 3.0, 2.2, -0.5, 12), voile(0xFFFFFF, 0.95), voile(0xFFFFFF, 0.95));
    if let Some(t) = vie {
        // La goutte se détache, glisse et tombe.
        let u = (t / 3.6 - 0.28).rem_euclid(1.0) * 3.6 / 1.5;
        if u < 1.0 {
            let (y, r) = (-68.0 + 38.0 * u * u, 4.2 * (1.0 - u).min(0.25) * 4.0);
            q.trait_de(0.57 * r).forme(&lisse(&[(8.0, y - r * 1.9), (8.0 + r, y), (8.0, y + r), (8.0 - r, y)]), hex(0xFFC9D2), hex(0xF48FA6));
        }
    }
}

fn ballon(p: &Plume, vie: Option<f32>) {
    // Il roule sans glisser : ce qu'il tourne, il l'avance.
    const R: f32 = 54.0;
    let a = 0.13 * onde(vie, 4.8, 0.0);
    let q = p.va(R * a, 0.0);
    let tour = ellipse(0.0, -R, R, R, 0.0, 44);
    q.forme(&tour, hex(0xFFFDF4), hex(0xFFFDF4));
    // Six quartiers autour d'un pôle qui nous fait presque face.
    let b = q.va(0.0, -R).plie(Vec2::ZERO, a - 0.62, 1.0, 1.0);
    let (s, c) = 0.66f32.sin_cos();
    let v = |th: f32, f: f32| vec2(th.cos() * s + th.sin() * f.cos() * c, th.sin() * f.sin()) * R;
    let limbe = |f: f32| c.atan2(f.cos() * s);
    let cote = |f: f32| -> Vec<Vec2> { (0..=12).map(|i| v(limbe(f) * i as f32 / 12.0, f)).collect() };
    for (k, (h, d)) in [(0xFFAB9Cu32, 0xEE7D74u32), (0xFFFFFF, 0xF1E8E6), (0xFFE49A, 0xF9C466), (0xFFFFFF, 0xF1E8E6), (0x9FE0DA, 0x5DBCC2), (0xFFFFFF, 0xF1E8E6)].into_iter().enumerate() {
        let (f0, f1) = (k as f32 * TAU / 6.0, (k + 1) as f32 * TAU / 6.0);
        let bout = (1..30).map(|i| { let f = f0 + (f1 - f0) * i as f32 / 30.0; v(limbe(f), f) });
        let quartier: Vec<Vec2> = cote(f0).into_iter().chain(bout).chain(cote(f1).into_iter().rev()).collect();
        pan(&b, &quartier, hex(h), hex(d));
    }
    for k in 0..6 {
        b.crayon(&cote(k as f32 * TAU / 6.0), 2.6);
    }
    b.trait_de(2.8).forme(&(0..18).map(|i| v(0.17, i as f32 / 18.0 * TAU)).collect::<Vec<_>>(), hex(0xFFFFFF), hex(0xEFE4E8));
    // L'ombre et les reflets ne tournent pas.
    pan(&q, &croissant(0.0, -R, R - 2.0, vec2(-13.0, -15.0), R), voile(0xC0607C, 0.08), voile(0xC0607C, 0.3));
    q.plein(&ellipse(-22.0, -80.0, 13.0, 7.6, -0.65, 20), voile(0xFFFFFF, 0.9), voile(0xFFFFFF, 0.65));
    q.rond(-37.0, -63.0, 3.0, voile(0xFFFFFF, 0.8));
    cercle(&q, &tour, 4.5);
}

fn seau(p: &Plume, vie: Option<f32>) {
    // La pelle, plantée à côté.
    let r = p.plie(vec2(54.0, 0.0), 0.04 + 0.07 * onde(vie, 3.0, 0.6), 1.0, 1.0);
    let q4 = r.trait_de(4.0);
    membre(&q4, &courbe(&[(54.0, -98.0), (41.0, -106.0), (42.0, -121.0), (54.0, -126.0), (66.0, -121.0), (67.0, -106.0), (54.0, -98.0), (53.0, -98.0)]), |_| 7.5, hex(0xFFE08E), hex(0xFFE08E));
    membre(&q4, &poly(&[(54.0, -98.0), (54.0, -70.0), (54.0, -42.0)]), |_| 8.5, hex(0xFFE08E), hex(0xF8BE62));
    q4.forme(&lisse(&[(37.0, -44.0), (46.0, -53.0), (54.0, -55.0), (62.0, -53.0), (71.0, -44.0), (72.0, -20.0), (66.0, 0.0), (42.0, 0.0), (36.0, -20.0)]), hex(0xFFDC86), hex(0xF5B35A));
    r.ligne(&courbe(&[(44.0, -42.0), (43.0, -28.0), (45.0, -14.0)]), 3.6, voile(0xFFFFFF, 0.8));
    r.crayon(&poly(&[(54.0, -46.0), (54.0, -22.0)]), 2.4);
    r.ligne(&poly(&[(52.0, -92.0), (52.0, -62.0)]), 2.4, voile(0xFFFFFF, 0.8));
    p.trait_de(3.6).forme(&lisse(&[(29.0, 2.0), (36.0, -8.0), (47.0, -10.0), (56.0, -14.0), (67.0, -9.0), (76.0, 2.0), (52.0, 5.0)]), hex(0xFFE9BE), hex(0xE6B67C));
    // L'anse bascule.
    let k = geste(vie, 5.2, 2.6, 0.0);
    let a = p.trait_de(4.0).plie(vec2(-22.0, -90.0), 0.0, 1.0, 1.0 - 0.42 * k);
    membre(&a, &courbe(&[(-71.0, -90.0), (-66.0, -120.0), (-46.0, -138.0), (-22.0, -143.0), (2.0, -138.0), (22.0, -120.0), (27.0, -90.0)]), |_| 7.0, hex(0xFFFDF6), hex(0xF1E3DC));
    a.forme(&arrondi(-37.0, -149.0, 30.0, 11.5, 5.5), hex(0x9FE0DA), hex(0x5DBCC2));
    // Le sable qui dépasse, un coquillage dessus.
    p.forme(&lisse(&[(-68.0, -92.0), (-58.0, -104.0), (-42.0, -108.0), (-26.0, -116.0), (-8.0, -111.0), (6.0, -103.0), (24.0, -92.0), (-22.0, -80.0)]), hex(0xFFEEC6), hex(0xEFC384));
    grains(p, 14, 97, |a, b| (-54.0 + 64.0 * a, -101.0 + 12.0 * b));
    peigne(p, -40.0, -108.0, 9.0, 0xFFDDE4, 0xF2A9BC);
    // Le seau : ses rayures suivent son arrondi.
    let bord = |f: f32, k: f32| vec2(-22.0 + (47.0 - 11.0 * k) * f.sin(), -88.0 + 84.0 * k + (9.0 - 2.0 * k) * f.cos());
    let ligne = |f: f32| -> Vec<Vec2> { (0..=6).map(|i| bord(f, i as f32 / 6.0)).collect() };
    let rond = |k: f32| -> Vec<Vec2> { (0..=20).map(|i| bord(PI * (i as f32 / 20.0 - 0.5), k)).collect() };
    let corps: Vec<Vec2> = ligne(-PI * 0.5).into_iter().chain(rond(1.0)).chain(ligne(PI * 0.5).into_iter().rev()).chain(rond(0.0).into_iter().rev()).collect();
    creux(p, &corps, hex(0xFFFDF6), hex(0xF6EAE6));
    for k in [0, 2, 4, 6, 8] {
        let f = |k: i32| PI * (k as f32 / 9.0 - 0.5) * 0.97;
        let (g, d) = (ligne(f(k)), ligne(f(k + 1)));
        etoffe(p, &g, &d, hex(0xB9ABEC), hex(0xA595E0));
    }
    let (o, n) = (ligne(PI * 0.2), ligne(PI * 0.485));
    etoffe(p, &o, &n, voile(0x8C4A6A, 0.0), voile(0x8C4A6A, 0.32));
    p.ligne(&ligne(-PI * 0.27)[1..6], 5.0, voile(0xFFFFFF, 0.75));
    let (h, b): (Vec<Vec2>, Vec<Vec2>) = (rond(0.04), rond(0.2));
    etoffe(p, &h, &b, voile(0x8C4A6A, 0.3), voile(0x8C4A6A, 0.0));
    cercle(p, &corps, 4.5);
    membre(&p.trait_de(4.0), &rond(-0.02), |_| 11.0, hex(0x86D3CF), hex(0x5DBCC2));
    p.ligne(&rond(-0.045)[3..12], 2.6, voile(0xFFFFFF, 0.75));
    for x in [-70.0, 26.0] {
        p.trait_de(3.4).forme(&ellipse(x, -88.0, 6.4, 6.4, 0.0, 18), hex(0xFFFDF6), hex(0xE9D8D6));
        p.crayon(&poly(&[(x - 1.4, -88.0), (x + 1.4, -88.0)]), 2.4);
    }
}

fn bouee(p: &Plume, vie: Option<f32>) {
    let q = p.va(0.0, 2.6 * onde(vie, 3.2, 0.0)).plie(vec2(0.0, -30.0), 0.06 * onde(vie, 3.2, 1.2), 1.0, 1.0);
    let q4 = q.trait_de(3.8);
    // La queue, puis l'anneau et ses bandes.
    let b = q4.plie(vec2(58.0, -44.0), 0.16 * onde(vie, 1.6, 0.0), 1.0, 1.0);
    membre(&b, &courbe(&[(56.0, -40.0), (68.0, -48.0), (73.0, -62.0)]), |k| 9.0 - 2.0 * k, hex(0xF9C76C), hex(0xFFE08E));
    b.forme(&lisse(&[(68.0, -60.0), (66.0, -70.0), (73.0, -79.0), (81.0, -70.0), (78.0, -60.0)]), hex(0xC98A62), hex(0xA96C54));
    let (c, d) = (|a: f32| vec2(6.0 + 66.0 * a.cos(), -33.0 + 31.0 * a.sin()), |a: f32| vec2(6.0 + 29.0 * a.cos(), -41.0 + 9.5 * a.sin()));
    let arc = |f: &dyn Fn(f32) -> Vec2, a: f32, b: f32| -> Vec<Vec2> { (0..=8).map(|i| f(a + (b - a) * i as f32 / 8.0)).collect() };
    q.forme(&(0..48).map(|i| c(i as f32 / 48.0 * TAU)).collect::<Vec<_>>(), hex(0xFFFDF6), hex(0xF1E4E2));
    for k in 0..5 {
        let a = (k as f32 + 0.22) / 5.0 * TAU;
        etoffe(&q, &arc(&c, a, a + 0.66), &arc(&d, a, a + 0.66), hex(0xF08378), hex(0xFFAE9E));
    }
    // Il est rond : clair sur le dessus, sombre dessous et vers le trou.
    let e = |a: f32| c(a).lerp(d(a), 0.42);
    etoffe(&q, &arc(&c, 0.1, PI - 0.1), &arc(&e, 0.1, PI - 0.1), voile(0x8C4A78, 0.34), voile(0x8C4A78, 0.0));
    let g = |a: f32| d(a).lerp(c(a), 0.2);
    etoffe(&q, &arc(&d, PI, TAU), &arc(&g, PI, TAU), voile(0x8C4A78, 0.3), voile(0x8C4A78, 0.0));
    for (a, b) in [(2.0, 2.7), (0.75, 1.3)] {
        let m = |a: f32| d(a).lerp(c(a), 0.42);
        q.ligne(&arc(&m, a, b), 5.0, voile(0xFFFFFF, 0.8));
    }
    let trou: Vec<Vec2> = (0..32).map(|i| d(i as f32 / 32.0 * TAU)).collect();
    q.plein(&trou, hex(0x4FAFC0), hex(0x9CE2DC));
    q.ligne(&courbe(&[(-8.0, -38.0), (4.0, -36.6), (18.0, -38.4)]), 2.0, voile(0xFFFFFF, 0.9));
    cercle(&q, &trou, 3.8);
    cercle(&q, &(0..48).map(|i| c(i as f32 / 48.0 * TAU)).collect::<Vec<_>>(), 4.5);
    // Le cou de la girafe, sa crinière, ses taches.
    let h = q.plie(vec2(-30.0, -48.0), 0.035 * onde(vie, 3.2, 2.4), 1.0, 1.0);
    let cou = courbe(&[(-33.0, -40.0), (-36.0, -62.0), (-33.0, -88.0), (-29.0, -112.0), (-30.0, -126.0)]);
    for k in 0..6 {
        let v = sur(&cou, 0.24 + 0.13 * k as f32);
        h.trait_de(3.4).forme(&ellipse(v.x + 14.6 - 0.5 * k as f32, v.y, 5.8, 6.4, 0.3, 14), hex(0xD39A6C), hex(0xB1745A));
    }
    membre(&h, &cou, |k| 38.0 - 13.0 * k.powf(0.7), hex(0xF9C76C), hex(0xFFE59C));
    for (k, dx, r) in [(0.2f32, -8.0f32, 5.4f32), (0.27, 7.0, 6.0), (0.42, -5.4, 5.6), (0.52, 6.0, 5.0), (0.65, -4.4, 4.8), (0.75, 5.0, 4.0)] {
        let v = sur(&cou, k);
        h.plein(&lisse(&[(v.x + dx - r, v.y - 1.0), (v.x + dx - r * 0.2, v.y - r), (v.x + dx + r, v.y - r * 0.4), (v.x + dx + r * 0.7, v.y + r * 0.8), (v.x + dx - r * 0.6, v.y + r * 0.8)]), hex(0xE7A868), hex(0xD68F58));
    }
    h.ligne(&courbe(&[(-49.0, -58.0), (-46.0, -76.0), (-42.0, -92.0)]), 3.0, voile(0xFFFFFF, 0.7));
    // La tête : deux cornes, une oreille qui bouge, un long museau.
    let t = h.plie(vec2(-30.0, -122.0), 0.05 * onde(vie, 3.2, 3.4), 1.0, 1.0);
    let t4 = t.trait_de(3.6);
    let o = t4.plie(vec2(-20.0, -138.0), -0.35 * geste(vie, 4.6, 0.7, 0.0), 1.0, 1.0);
    o.forme(&lisse(&[(-24.0, -134.0), (-16.0, -145.0), (0.0, -150.0), (-3.0, -139.0), (-16.0, -130.0)]), hex(0xFFE08E), hex(0xF5B95E));
    o.plein(&lisse(&[(-16.0, -137.0), (-11.0, -143.0), (-4.0, -146.0), (-7.0, -139.0)]), hex(0xF7A892), hex(0xF7A892));
    for (x, dx) in [(-39.0f32, -3.0f32), (-27.0, 2.0)] {
        barre(&t4, vec2(x, -144.0), vec2(x + dx, -158.0), 4.4, hex(0xFFE08E), hex(0xFFE08E));
        t4.forme(&ellipse(x + dx, -161.0, 5.2, 4.8, 0.0, 16), hex(0xC98A62), hex(0xA96C54));
    }
    t.forme(&lisse(&[(-15.0, -128.0), (-19.0, -143.0), (-34.0, -149.0), (-48.0, -143.0), (-60.0, -134.0), (-74.0, -128.0), (-80.0, -117.0), (-73.0, -108.0), (-56.0, -107.0), (-38.0, -109.0), (-22.0, -114.0)]), hex(0xFFECAA), hex(0xFACB72));
    t.plein(&lisse(&[(-64.0, -128.0), (-74.0, -125.0), (-77.4, -117.0), (-72.0, -110.4), (-60.0, -109.6), (-55.0, -118.0)]), hex(0xFFF8DE), hex(0xFFE9BE));
    t.plein(&ellipse(-72.0, -121.0, 1.9, 2.5, 0.5, 10), hex(0xA96C54), hex(0xA96C54));
    t.crayon(&courbe(&[(-76.0, -113.6), (-68.0, -112.0), (-60.0, -115.0)]), 2.8);
    oeil(&t, -44.0, -130.0, 5.0, vie, 4.3);
    t.plein(&ellipse(-40.0, -118.0, 5.4, 3.6, 0.0, 12), hex(0xF9A892), hex(0xF9A892));
    // L'eau qui l'entoure.
    rides(p, vie, 3.4, &[(-40.0, 0.0, 28.0), (22.0, 3.0, 40.0), (62.0, -5.0, 22.0)]);
}

fn masque(p: &Plume, vie: Option<f32>) {
    let q = p.plie(vec2(0.0, 0.0), 0.012 * onde(vie, 3.4, 0.0), 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    // La sangle, derrière.
    membre(&q4, &courbe(&[(-68.0, -44.0), (-74.0, -72.0), (-54.0, -100.0), (-14.0, -109.0), (28.0, -103.0), (54.0, -84.0), (60.0, -56.0)]), |_| 10.0, hex(0x5E8FA8), hex(0x4C7892));
    q.ligne(&courbe(&[(-68.0, -78.0), (-50.0, -100.0), (-14.0, -109.4), (22.0, -104.6)]), 1.8, voile(0xFFFFFF, 0.55));
    // Le tuba : son embout, son coude, sa bague, son bout corail.
    let tuba = courbe(&[(26.0, -9.0), (42.0, -3.0), (60.0, -5.0), (72.0, -20.0), (74.0, -46.0), (73.0, -78.0), (69.0, -112.0)]);
    membre(&q4, &courbe(&[(18.0, -16.0), (24.0, -10.0), (32.0, -5.0)]), |k| 15.0 - 3.0 * k, hex(0x6A6484), hex(0x5A5474));
    membre(&q, &tuba[3..], |_| 13.0, hex(0xF9BE62), hex(0xFFE69E));
    q.ligne(&courbe(&[(46.0, -6.0), (60.0, -8.4), (68.6, -21.0), (70.6, -46.0), (69.6, -76.0)]), 3.0, voile(0xFFFFFF, 0.75));
    for y in [-24.0, -31.0, -38.0] {
        q.crayon(&courbe(&[(68.0, y + 1.0), (73.6, y + 2.6), (79.4, y)]), 2.2);
    }
    membre(&q4, &tuba[31..], |_| 14.0, hex(0xF9998C), hex(0xF08378));
    q4.trait_de(3.2).forme(&ellipse(68.8, -114.0, 7.4, 3.8, 0.12, 18), hex(0x8A5468), hex(0xB87078));
    q4.trait_de(3.4).forme(&arrondi(60.0, -70.0, 24.0, 12.0, 4.0), hex(0x7CA9BE), hex(0x5E8FA8));
    let q = q.va(0.0, 7.0);
    let q4 = q.trait_de(4.0);
    // Le cadre, plus étroit du côté qui fuit.
    q.forme(&lisse(&[(-73.0, -50.0), (-67.0, -77.0), (-43.0, -89.0), (-6.0, -81.0), (30.0, -86.0), (51.0, -75.0), (58.0, -50.0), (51.0, -26.0), (32.0, -15.0), (10.0, -22.0), (-6.0, -28.0), (-20.0, -22.0), (-44.0, -11.0), (-66.0, -23.0)]), hex(0x9FE3DC), hex(0x4FB2BC));
    q.ligne(&courbe(&[(-66.0, -62.0), (-60.0, -76.0), (-43.0, -84.4), (-22.0, -81.0)]), 3.0, voile(0xFFFFFF, 0.85));
    // Les deux vitres : la mer s'y reflète, un éclat y glisse.
    let u = vie.map_or(0.36, |t| 0.5 - 0.5 * (t * TAU / 5.6 + 1.3).cos());
    for (k, v) in [
        lisse(&[(-63.0, -50.0), (-58.0, -70.0), (-42.0, -79.0), (-20.0, -74.0), (-13.0, -57.0), (-19.0, -36.0), (-41.0, -21.0), (-58.0, -29.0)]),
        lisse(&[(8.0, -57.0), (12.0, -73.0), (30.0, -77.0), (44.0, -69.0), (49.0, -50.0), (44.0, -32.0), (31.0, -24.0), (15.0, -35.0)]),
    ].into_iter().enumerate() {
        q4.forme(&v, hex(0xFFF3E4), hex(0xBDEBEE));
        let c = v.iter().fold(Vec2::ZERO, |a, b| a + *b) / v.len() as f32;
        let dans: Vec<Vec2> = v.iter().map(|w| c + (*w - c) * 0.93).collect();
        let s = k as f32 * 3.0;
        let mer = bords(&[&[(-90.0, -46.0 + s), (-52.0, -50.0 + s), (-30.0, -46.0 + s), (6.0, -49.0 + s), (30.0, -46.0 + s), (70.0, -50.0 + s)], &[(70.0, 0.0), (-90.0, 0.0)]]);
        q.plein(&coupe(&mer, &dans), hex(0x8FDCDD), hex(0x57B4C8));
        let x = c.x - 52.0 + 62.0 * u;
        for (d, l) in [(0.0, 13.0), (19.0, 5.0)] {
            q.plein(&coupe(&poly(&[(x + d + 26.0, -92.0), (x + d + 26.0 + l, -92.0), (x + d + l - 8.0, -8.0), (x + d - 8.0, -8.0)]), &dans), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.5));
        }
    }
    // La poche du nez.
    q4.forme(&lisse(&[(-14.0, -38.0), (-5.0, -48.0), (4.0, -39.0), (11.0, -18.0), (4.0, -7.0), (-9.0, -6.0), (-20.0, -15.0)]), hex(0x8BD9D4), hex(0x4AA9B6));
    q.ligne(&courbe(&[(-10.0, -32.0), (-13.0, -22.0), (-13.0, -17.0)]), 3.0, voile(0xFFFFFF, 0.7));
    q.crayon(&courbe(&[(-1.0, -34.0), (3.0, -24.0), (3.4, -16.0)]), 2.2);
    if let Some(t) = vie {
        // Le tuba crache une petite goutte.
        for k in 0..2 {
            let u = (t / 3.4 + 0.07 * k as f32).fract() * 3.4 / 1.3;
            if u < 1.0 {
                let (x, y) = (69.0 - (20.0 - 26.0 * k as f32) * u, -118.0 - 64.0 * u * (0.86 - u));
                let r = (4.6 - 1.2 * k as f32) * ((1.0 - u) * 5.0).min(1.0);
                q.trait_de(0.5 * r).forme(&lisse(&[(x, y - r * 1.4), (x + r, y), (x, y + r), (x - r, y)]), hex(0xE6FAFC), hex(0x86D0DF));
            }
        }
    }
}

/// Une pince du crabe, son poignet en (0, 0) ; `f` : de 0 (ouverte) à 1 (serrée).
fn pince(p: &Plume, f: f32) {
    let m = p.plie(vec2(-10.0, -20.0), -0.12 + 0.42 * f, 1.0, 1.0);
    m.forme(&bords(&[&[(-4.0, -14.0), (-17.0, -20.0), (-23.0, -34.0), (-14.0, -53.0)], &[(-14.0, -53.0), (-8.0, -40.0), (-2.0, -26.0)]]), hex(0xFFAD98), hex(0xEC7B70));
    creux(p, &bords(&[&[(-9.0, 1.0), (-18.0, -11.0), (-15.0, -21.0), (-4.0, -24.0)], &[(-4.0, -24.0), (3.0, -29.0), (6.0, -40.0), (3.0, -54.0)], &[(3.0, -54.0), (20.0, -42.0), (25.0, -23.0), (17.0, -5.0), (8.0, 2.0)]]), hex(0xFFB6A0), hex(0xE9736C));
    p.ligne(&courbe(&[(12.0, -42.0), (18.0, -31.0), (18.0, -20.0)]), 3.4, voile(0xFFFFFF, 0.65));
    for (x, y) in [(-6.0, -11.0), (3.0, -14.0), (5.0, -5.0)] {
        p.rond(x, y, 2.0, hex(0xFFD6C6));
    }
}

fn crabe(p: &Plume, vie: Option<f32>) {
    // Il se dandine d'une patte sur l'autre.
    let d = onde(vie, 1.8, 0.0);
    let q = p.va(4.0 * onde(vie, 3.6, 0.0), 0.0).plie(vec2(0.0, -6.0), -0.035 + 0.045 * d, 1.0, 1.0).va(0.0, -1.6 * d.abs());
    let q4 = p.va(4.0 * onde(vie, 3.6, 0.0), 0.0).trait_de(3.8);
    for s in [-1.0f32, 1.0] {
        for (k, (r, g, b)) in [((46.0f32, -38.0f32), (70.0f32, -42.0f32), (89.0f32, -14.0f32)), ((42.0, -30.0), (64.0, -31.0), (78.0, -2.0)), ((34.0, -24.0), (52.0, -23.0), (61.0, 2.0)), ((22.0, -20.0), (35.0, -16.0), (40.0, 3.0))].into_iter().enumerate() {
            let l = 2.6 * onde(vie, 0.9, k as f32 * 1.6 + s).max(0.0);
            membre(&q4, &courbe(&[(s * r.0, r.1), (s * g.0, g.1 - l), (s * b.0, b.1 - l)]), |k| 11.5 - 7.5 * k, hex(0xEE8074), hex(0xD9605E));
        }
    }
    // Les bras et les pinces : la droite plus haute.
    for (s, a, h, ph) in [(-1.0f32, 0.1f32, 0.0f32, 0.0f32), (1.0, 0.0, 5.0, 1.7)] {
        let l = 3.0 * onde(vie, 1.8, ph);
        let w = q.va(0.0, l * 0.5);
        membre(&w.trait_de(4.0), &courbe(&[(s * 40.0, -54.0), (s * 58.0, -54.0), (s * 67.0, -66.0 - h)]), |_| 13.0, hex(0xEE8074), hex(0xF08E80));
        let c = w.va(s * 67.0, -68.0 - h).plie(Vec2::ZERO, s * (0.1 + a) + 0.05 * onde(vie, 2.4, ph), s, 1.0);
        pince(&c, (1.5 * geste(vie, 2.8, 0.7, ph) + geste(vie, 2.8, 0.5, ph + 2.0)).min(1.0));
    }
    // Les yeux, sur leurs tiges.
    let clin = vie.map_or(false, |t| (t / 3.6).fract() > 0.95);
    for x in [-15.0f32, 15.0] {
        let e = q.plie(vec2(x, -76.0), 0.05 * onde(vie, 2.0, x), 1.0, 1.0);
        barre(&e.trait_de(3.8), vec2(x, -74.0), vec2(x * 1.12, -96.0), 7.0, hex(0xEE8074), hex(0xF99C8C));
        e.trait_de(3.8).forme(&ellipse(x * 1.14, -103.0, 11.4, 12.0, 0.0, 24), if clin { hex(0xFFAD98) } else { WHITE }, if clin { hex(0xF08378) } else { hex(0xEFE8F4) });
        oeil(&e, x * 1.14 + if clin { 0.0 } else { 2.4 + 1.6 * onde(vie, 4.4, 0.0) }, -102.0, 6.2, vie, 3.6);
    }
    // Le corps rond, son ventre clair.
    q.forme(&lisse(&[(-54.0, -48.0), (-46.0, -70.0), (-24.0, -82.0), (0.0, -85.0), (24.0, -82.0), (46.0, -70.0), (54.0, -48.0), (44.0, -25.0), (20.0, -13.0), (0.0, -11.0), (-20.0, -13.0), (-44.0, -25.0)]), hex(0xFFB39E), hex(0xE66C68));
    q.plein(&lisse(&[(-42.0, -28.0), (-20.0, -26.0), (0.0, -24.0), (20.0, -26.0), (42.0, -28.0), (20.0, -15.6), (0.0, -13.6), (-20.0, -15.6)]), hex(0xFFDFCC), hex(0xFFC9B4));
    q.plein(&ellipse(-27.0, -71.0, 11.0, 5.4, -0.42, 18), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.55));
    for (x, y, r) in [(4.0, -76.0, 3.2), (16.0, -72.0, 4.2), (29.0, -67.0, 3.0), (-9.0, -73.0, 2.4), (39.0, -58.0, 2.4)] {
        q.rond(x, y, r, hex(0xFFD6C6));
    }
    for x in [-30.0, 30.0] {
        q.plein(&ellipse(x, -44.0, 7.6, 5.0, 0.0, 14), hex(0xF67C7A), hex(0xF67C7A));
    }
    q.crayon(&courbe(&[(-13.0, -48.0), (-7.0, -42.0), (0.0, -40.0), (7.0, -42.0), (13.0, -48.0)]), 3.6);
}

fn mouette(p: &Plume, vie: Option<f32>) {
    // Le piquet, planté au bord de l'eau : ses veines, son cordage, trois balanes.
    p.plein(&ellipse(4.0, 1.0, 34.0, 6.0, 0.0, 24), voile(0x8A6A78, 0.3), voile(0x8A6A78, 0.3));
    p.forme(&bords(&[&[(-17.0, -118.0), (17.0, -118.0)], &[(17.0, -118.0), (16.0, -60.0), (19.0, 0.0)], &[(19.0, 0.0), (0.0, 4.0), (-19.0, 0.0)], &[(-19.0, 0.0), (-16.0, -60.0), (-17.0, -118.0)]]), hex(0xDDB592), hex(0x9F7867));
    p.plein(&poly(&[(6.0, -114.0), (14.6, -114.0), (14.0, -60.0), (16.4, -2.0), (7.0, 0.0)]), voile(0x7D5A5A, 0.28), voile(0x7D5A5A, 0.28));
    p.ligne(&courbe(&[(-10.0, -108.0), (-9.4, -60.0), (-11.0, -46.0)]), 3.4, voile(0xFFF0DA, 0.6));
    for (x, a, b) in [(-3.0, -106.0, -90.0), (6.0, -52.0, -30.0), (-7.0, -40.0, -12.0), (1.0, -24.0, -8.0)] {
        p.crayon(&courbe(&[(x, a), (x + 1.6, (a + b) * 0.5), (x - 0.6, b)]), 2.2);
    }
    for k in 0..3 {
        let y = -84.0 + 9.0 * k as f32;
        membre(&p.trait_de(3.0), &courbe(&[(-18.0, y - 1.0), (0.0, y + 4.0), (18.0, y)]), |_| 8.0, hex(0xFFF1D2), hex(0xE9C797));
    }
    membre(&p.trait_de(3.0), &courbe(&[(10.0, -62.0), (15.0, -52.0), (12.0, -40.0)]), |k| 6.5 - 2.0 * k, hex(0xFFF1D2), hex(0xE9C797));
    for (x, y, r) in [(-10.0, -8.0, 4.8), (-3.0, -4.0, 3.8), (10.0, -14.0, 4.0)] {
        p.trait_de(2.4).forme(&ellipse(x, y, r, r * 0.88, 0.0, 12), hex(0xFFFAF2), hex(0xE2D3DC));
        p.rond(x, y - 0.4, r * 0.34, hex(0x9B8296));
    }
    p.trait_de(3.6).forme(&ellipse(0.0, -119.0, 17.5, 5.6, 0.0, 26), hex(0xFBE0BE), hex(0xEBC49C));
    rides(p, vie, 3.4, &[(-12.0, 3.0, 18.0), (12.0, 5.0, 20.0)]);
    // L'oiseau : il respire, gonfle ses plumes, penche la tête.
    let gonfle = geste(vie, 6.2, 1.6, 1.0);
    let q = p.va(-6.0, -120.0);
    for x in [-5.0f32, 11.0] {
        barre(&q.trait_de(3.0), vec2(x, -26.0), vec2(x, -3.0), 3.6, hex(0xF08E68), hex(0xF7A072));
        q.trait_de(3.0).forme(&lisse(&[(x - 11.0, 1.4), (x - 4.0, -4.6), (x + 3.0, -4.0), (x + 5.0, 1.0), (x - 3.0, 2.4)]), hex(0xFFB385), hex(0xF08E68));
    }
    let q = q.plie(vec2(0.0, -24.0), 0.018 * onde(vie, 3.6, 0.0), 1.0 + 0.05 * gonfle, 1.0 + 0.06 * gonfle + 0.012 * onde(vie, 2.6, 0.0));
    let (blanc, ombre) = (hex(0xFFFFFF), hex(0xDCDFEE));
    // Le bout des ailes, sombre, sous la queue.
    q.trait_de(4.0).forme(&lisse(&[(44.0, -52.0), (70.0, -42.0), (93.0, -27.0), (88.0, -23.0), (62.0, -30.0), (42.0, -38.0)]), hex(0x8A7A98), hex(0x6A5A78));
    let tete = |q: &Plume| q.plie(vec2(-24.0, -76.0), 0.13 * geste(vie, 5.4, 2.4, 0.0) - 0.16 * geste(vie, 5.4, 1.8, 2.4), 1.0, 1.0);
    // Le bec, sous la tête.
    let b = tete(&q).trait_de(3.8);
    b.forme(&bords(&[&[(-44.0, -118.0), (-62.0, -115.0), (-76.0, -107.0), (-80.0, -95.0)], &[(-80.0, -95.0), (-72.0, -95.6), (-60.0, -93.0), (-44.0, -95.0)]]), hex(0xFFDD8A), hex(0xF7B45C));
    b.plein(&ellipse(-70.0, -99.4, 3.4, 2.4, -0.2, 12), hex(0xF0766A), hex(0xF0766A));
    b.crayon(&courbe(&[(-52.0, -104.0), (-62.0, -104.4), (-71.0, -103.0)]), 2.0);
    soude(&q, |q| {
        q.forme(&lisse(&[(-4.0, -80.0), (24.0, -72.0), (52.0, -54.0), (80.0, -36.0), (70.0, -30.0), (44.0, -27.0), (18.0, -21.0), (-8.0, -19.0), (-32.0, -27.0), (-47.0, -45.0), (-50.0, -64.0), (-40.0, -82.0)]), blanc, ombre);
        let t = tete(q);
        membre(q, &poly(&[(-22.0, -60.0), (-24.0, -70.0), (-25.0, -80.0)]), |k| 48.0 - 8.0 * k, blanc, blanc);
        membre(&t, &poly(&[(-24.0, -76.0), (-29.0, -92.0), (-31.0, -104.0)]), |k| 42.0 - 2.0 * k, blanc, blanc);
        t.forme(&lisse(&[(-31.0, -127.0), (-15.0, -121.0), (-9.0, -106.0), (-14.0, -92.0), (-40.0, -90.0), (-52.0, -99.0), (-51.0, -114.0)]), blanc, blanc);
    });
    // Sous la gorge et le ventre, une ombre douce ; l'aile repliée et ses plumes.
    q.plein(&lisse(&[(-44.0, -46.0), (-24.0, -34.0), (10.0, -30.0), (48.0, -32.0), (18.0, -24.0), (-8.0, -22.0), (-30.0, -29.0)]), voile(0xB9BEDC, 0.5), voile(0xB9BEDC, 0.5));
    let a = q.plie(vec2(-14.0, -64.0), -0.05 * gonfle + 0.012 * onde(vie, 2.6, 0.6), 1.0, 1.0);
    a.forme(&lisse(&[(-27.0, -58.0), (-14.0, -74.0), (12.0, -74.0), (40.0, -60.0), (72.0, -39.0), (56.0, -36.0), (28.0, -35.0), (0.0, -37.0), (-19.0, -46.0)]), hex(0xCBD6EC), hex(0x93A5CC));
    a.plein(&lisse(&[(-20.0, -60.0), (-10.0, -69.0), (12.0, -69.0), (34.0, -58.0), (8.0, -62.0)]), voile(0xFFFFFF, 0.5), voile(0xFFFFFF, 0.2));
    for (x, y) in [(-6.0, -46.0), (12.0, -44.0), (30.0, -42.0)] {
        a.crayon(&courbe(&[(x - 9.0, y - 8.0), (x - 2.0, y), (x + 10.0, y + 2.0)]), 2.4);
    }
    for (x, y) in [(76.0, -32.6), (84.0, -27.6)] {
        q.plein(&ellipse(x, y, 2.8, 1.7, 0.5, 10), WHITE, WHITE);
    }
    let t = tete(&q);
    if vie.map_or(true, |t| (t / 4.1).fract() <= 0.95) {
        t.plein(&ellipse(-39.0, -110.0, 6.4, 6.8, 0.0, 16), hex(0xF9B08C), hex(0xF9B08C));
    }
    oeil(&t, -39.4, -110.0, 4.6, vie, 4.1);
    t.plein(&ellipse(-31.0, -99.6, 5.2, 3.5, 0.0, 12), hex(0xFBC2BC), hex(0xFBC2BC));
    t.ligne(&courbe(&[(-40.0, -121.0), (-31.0, -123.6), (-22.0, -120.0)]), 2.6, voile(0xDCE4F4, 0.9));
}

fn transat(p: &Plume, vie: Option<f32>) {
    // Le siège regarde vers la mer. `u` : de l'avant à l'arrière ; `w` : du côté du fond au nôtre ; `v` : la hauteur.
    let q = |u: f32, w: f32, v: f32| vec2(u * 0.68 + w * 0.74 - 12.0, w * 0.27 - u * 0.33 - v * 0.9 - 33.0);
    let b = p.trait_de(3.8);
    let bois = |a: Vec2, c: Vec2, ep: f32, fonce: bool| {
        let t = if fonce { (0xCFA27C, 0xC0926E) } else { (0xF0CD9F, 0xE6BC8B) };
        barre(&b, a, c, ep, hex(t.0), hex(t.1));
        let d = (c - a).normalize();
        let n = vec2(d.y, -d.x) * if d.y > 0.0 { 1.0 } else { -1.0 } * -ep * 0.2;
        b.ligne(&[a + d * 4.0 + n, c - d * 4.0 + n], ep * 0.26, voile(0xFFF3DC, if fonce { 0.35 } else { 0.85 }));
    };
    // Du côté du fond.
    bois(q(66.0, -37.0, 2.0), q(-72.0, -37.0, 52.0), 7.0, true);
    bois(q(-62.0, -43.0, 2.0), q(80.0, -43.0, 150.0), 7.5, true);
    bois(q(66.0, -37.0, 7.0), q(66.0, 37.0, 7.0), 6.0, true);
    // La toile, creusée par l'air.
    let s = onde(vie, 3.2, 0.0);
    let fil = |w: f32| -> Vec<Vec2> {
        let c = |k: f32| 4.0 * k * (vie.map_or(0.0, |t| (t * 1.9 - k * 1.4 + w * 0.02).sin()));
        [(80.0, 150.0, 0.0), (56.0, 106.0, 0.9), (30.0, 62.0, 1.3), (0.0, 31.0, 1.2), (-38.0, 32.0, 0.8), (-73.0, 53.0, 0.0)]
            .map(|(u, v, k)| q(u, w, v + c(k))).windows(1).map(|v| (v[0].x, v[0].y)).collect::<Vec<_>>()
            .chunks(6).flat_map(|c| courbe(c)).collect()
    };
    let tour: Vec<Vec2> = fil(-35.0).into_iter().chain(fil(35.0).into_iter().rev()).collect();
    creux(p, &tour, hex(0xFFFDF4), hex(0xF6E8DA));
    let l = |k: usize| fil(-33.4 + 66.8 * k as f32 / 7.0);
    for k in [0usize, 2, 4, 6] {
        etoffe(p, &l(k), &l(k + 1), hex(if k % 4 == 0 { 0xF79C8E } else { 0x7FCFCB }), hex(if k % 4 == 0 { 0xEE8478 } else { 0x66BDBE }));
    }
    // L'ombre du creux, la lumière du dossier.
    let trav = |k: f32| [sur(&fil(-34.0), k), sur(&fil(34.0), k)];
    etoffe(p, &trav(0.36), &trav(0.56), voile(0x8C5A78, 0.0), voile(0x8C5A78, 0.26));
    etoffe(p, &trav(0.56), &trav(0.8), voile(0x8C5A78, 0.26), voile(0x8C5A78, 0.0));
    etoffe(p, &trav(0.02), &trav(0.3), voile(0xFFFFFF, 0.4), voile(0xFFFFFF, 0.0));
    // Le coussin de tête.
    let c = [q(77.0, -32.0, 144.0), q(77.0, 32.0, 144.0), q(63.0, 32.0, 117.0), q(63.0, -32.0, 117.0)];
    let m = (c[0] + c[2]) * 0.5;
    let k: Vec<(f32, f32)> = (0..4).flat_map(|i| { let (a, d) = (c[i], c[(i + 1) % 4]); [(a.x, a.y), { let e = (a + d) * 0.5 + (m - (a + d) * 0.5) * -0.1; (e.x, e.y - 2.0) }] }).collect();
    b.forme(&lisse(&k), hex(0xFFE9AE), hex(0xF8C67E));
    p.ligne(&[c[0] + vec2(8.0, 7.0), c[1] + vec2(-10.0, 4.0)], 3.4, voile(0xFFFFFF, 0.8));
    // Les barres et notre côté.
    bois(q(80.0, -48.0, 151.0), q(80.0, 48.0, 151.0), 8.0, false);
    bois(q(-62.0, -43.0, 4.0), q(-62.0, 43.0, 4.0), 6.0, false);
    bois(q(66.0, 37.0, 2.0), q(-72.0, 37.0, 52.0), 7.5, false);
    bois(q(-73.0, -42.0, 53.0), q(-73.0, 42.0, 53.0), 8.0, false);
    bois(q(-62.0, 43.0, 2.0), q(80.0, 43.0, 150.0), 8.0, false);
    let v = q(0.0, 43.0, 66.0);
    b.trait_de(2.8).forme(&ellipse(v.x + 5.0, v.y - 5.0, 4.4, 4.4, 0.0, 14), hex(0xFFF0CC), hex(0xE0AE72));
    // Le chapeau de paille, accroché au coin du dossier.
    let a = q(80.0, 43.0, 150.0);
    let h = p.va(a.x - 3.0, a.y - 6.0).plie(Vec2::ZERO, 0.09 * onde(vie, 2.7, 0.8) + 0.05 * s, 1.0, 1.0);
    let bord: Vec<(f32, f32)> = (0..22).map(|k| { let a = k as f32 / 22.0 * TAU; let r = 29.0 + 1.3 * (k % 2) as f32; (r * a.cos(), 17.0 + r * 0.97 * a.sin()) }).collect();
    h.forme(&lisse(&bord), hex(0xFFEDB6), hex(0xF0C47C));
    let mut paille = h;
    paille.encre = hex(0xDDA65E);
    for r in [24.6f32, 20.8] {
        cercle(&paille, &ellipse(0.0, 17.0, r, r * 0.97, 0.0, 30), 1.5);
    }
    for k in 0..22 {
        let a = vec2((k as f32 / 22.0 * TAU).cos(), (k as f32 / 22.0 * TAU).sin());
        h.ligne(&[vec2(0.0, 17.0) + a * 20.0, vec2(0.0, 17.0) + a * 26.0], 1.4, voile(0xD79C54, 0.7));
    }
    h.trait_de(3.4).forme(&ellipse(-1.0, 15.0, 18.0, 17.4, 0.0, 28), hex(0xF58F86), hex(0xE0706E));
    h.trait_de(3.0).forme(&ellipse(-3.0, 11.4, 14.6, 13.6, 0.0, 26), hex(0xFFF3C8), hex(0xF5CD88));
    h.ligne(&courbe(&[(-13.0, 9.0), (-9.0, 3.4), (-3.0, 1.4)]), 3.0, voile(0xFFFFFF, 0.9));
}

fn voilier(p: &Plume, vie: Option<f32>) {
    let q = p.va(7.0 * onde(vie, 9.0, 0.0), 2.4 * onde(vie, 3.4, 0.0)).plie(vec2(0.0, -8.0), 0.045 * onde(vie, 3.4, 1.1), 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    // Le mât, et le fanion qui flotte.
    barre(&q4, vec2(0.0, -44.0), vec2(0.0, -240.0), 5.0, hex(0xD9A87A), hex(0xEBC192));
    let f = |k: f32, e: f32| (-2.0 - 34.0 * k, -243.0 + 7.0 * k + e * (8.5 - 7.0 * k) + 4.0 * k * (vie.map_or(1.0, |t| t * 4.2) - k * 4.4).sin());
    let g: Vec<Vec2> = courbe(&[f(0.0, -1.0), f(0.33, -1.0), f(0.66, -1.0), f(1.0, 0.0)]).into_iter().chain(courbe(&[f(1.0, 0.0), f(0.66, 1.0), f(0.33, 1.0), f(0.0, 1.0)])).collect();
    q.trait_de(3.6).forme(&g, hex(0xFFD98A), hex(0xF8B65E));
    q.trait_de(3.0).forme(&ellipse(0.0, -249.0, 4.4, 4.4, 0.0, 14), hex(0xFFF0C4), hex(0xF1BC70));
    // La grand-voile, gonflée, et ses deux bandes.
    let v = 4.0 * onde(vie, 3.4, 2.0);
    let chute = courbe(&[(-6.0, -234.0), (-40.0 - v * 0.6, -186.0), (-68.0 - v, -134.0), (-86.0 - v * 0.4, -84.0)]);
    let mat = poly(&[(-6.0, -234.0), (-6.0, -80.0)]);
    let bas = courbe(&[(-86.0 - v * 0.4, -84.0), (-46.0, -75.0), (-6.0, -80.0)]);
    let voile_: Vec<Vec2> = chute.iter().chain(&bas).copied().collect();
    q.forme(&voile_, hex(0xFFFFFF), hex(0xF3E8E6));
    let lai = |k: f32| -> Vec<Vec2> { let (a, b) = (sur(&chute, k), sur(&mat, k)); (0..=8).map(|i| { let u = i as f32 / 8.0; a.lerp(b, u) + vec2(0.0, 9.0 * k * (u * PI).sin()) }).collect() };
    for (a, b) in [(0.5, 0.63), (0.76, 0.88)] {
        etoffe(&q, &lai(a), &lai(b), hex(0xF9A698), hex(0xF08C80));
    }
    q.plein(&bords(&[&[(-8.0, -226.0), (-13.0, -150.0), (-8.0, -84.0)]]), voile(0xB99AB8, 0.3), voile(0xB99AB8, 0.3));
    q.crayon(&lai(0.3), 1.8);
    q.crayon(&chute, 4.5);
    // Le foc.
    let w = 5.0 * onde(vie, 3.4, 2.6);
    let foc = bords(&[&[(11.0, -218.0), (17.0, -218.0)], &[(17.0, -218.0), (54.0, -146.0), (97.0, -78.0)], &[(97.0, -78.0), (56.0, -70.0 + w * 0.3), (12.0, -84.0)], &[(12.0, -84.0), (18.0 + w, -146.0), (11.0, -218.0)]]);
    creux(&q, &foc, hex(0xBDEBE4), hex(0x6CC5C6));
    q.ligne(&courbe(&[(24.0, -190.0), (48.0, -144.0), (74.0, -103.0)]), 4.4, voile(0xFFFFFF, 0.65));
    for (a, b) in [((20.0 + w, -164.0), (43.0, -164.0)), ((20.0 + w, -124.0), (66.0, -124.0))] {
        q.crayon(&courbe(&[a, ((a.0 + b.0) * 0.5, a.1 + 3.0), b]), 1.8);
    }
    // La bôme, la cabine.
    barre(&q4, vec2(-88.0, -75.0), vec2(2.0, -70.0), 5.0, hex(0xEBC192), hex(0xD9A87A));
    q4.forme(&bords(&[&[(-62.0, -44.0), (-57.0, -65.0)], &[(-57.0, -65.0), (-16.0, -66.0)], &[(-16.0, -66.0), (-6.0, -44.0)]]), hex(0xFFF9EC), hex(0xEFDCCB));
    q.trait_de(3.0).forme(&arrondi(-50.0, -60.0, 15.0, 10.0, 4.0), hex(0xCFF0F2), hex(0x8CCBDC));
    q.trait_de(3.0).forme(&arrondi(-30.0, -60.0, 12.0, 10.0, 4.0), hex(0xCFF0F2), hex(0x8CCBDC));
    // La coque : blanche, ceinte de turquoise, corail dessous.
    let coque = bords(&[&[(-94.0, -52.0), (-44.0, -45.0), (30.0, -47.0), (103.0, -64.0)], &[(103.0, -64.0), (94.0, -38.0), (78.0, -16.0), (60.0, -2.0)], &[(60.0, -2.0), (-4.0, 1.0), (-68.0, -2.0)], &[(-68.0, -2.0), (-86.0, -24.0), (-94.0, -52.0)]]);
    creux(&q, &coque, hex(0xFFFFFF), hex(0xE9EAF3));
    let r = |a: f32, b: f32, h: u32, c: u32| q.plein(&coupe(&coque.iter().map(|v| vec2(v.x * 0.978, v.y.min(-3.4))).collect::<Vec<_>>(), &bande_h(a, b)), hex(h), hex(c));
    r(-20.0, 0.0, 0xF79C8E, 0xE27A74);
    r(-25.0, -20.0, 0x7FCFCB, 0x7FCFCB);
    let lisse_ = courbe(&[(-93.0, -52.0), (-44.0, -45.0), (30.0, -47.0), (102.0, -64.0)]);
    membre(&q.trait_de(3.6), &lisse_, |_| 9.0, hex(0xEDC899), hex(0xEDC899));
    q.ligne(&courbe(&[(-80.0, -52.0), (-44.0, -47.0), (20.0, -48.6)]), 2.0, voile(0xFFF6E2, 0.9));
    q.ligne(&courbe(&[(-78.0, -36.0), (-60.0, -34.0), (-46.0, -33.4)]), 3.4, voile(0xFFFFFF, 0.9));
    for (x, r) in [(-18.0f32, 8.6f32), (8.0, 8.6), (34.0, 8.6)] {
        q.trait_de(3.0).forme(&ellipse(x, -33.0, r, r, 0.0, 22), hex(0xFFE3A6), hex(0xE6AE68));
        q.trait_de(2.0).forme(&ellipse(x, -33.0, r - 3.4, r - 3.4, 0.0, 18), hex(0xDDF6F8), hex(0x82C4DA));
        q.rond(x - 1.8, -35.0, 1.3, WHITE);
    }
    // L'eau autour de la coque.
    p.plein(&lisse(&[(-84.0, 0.0), (-40.0, -5.0), (30.0, -5.0), (80.0, -1.0), (30.0, 7.0), (-40.0, 7.0)]), voile(0x5DBFCB, 0.75), voile(0x5DBFCB, 0.3));
    rides(p, vie, 3.0, &[(-52.0, -1.0, 38.0), (24.0, -2.0, 46.0), (-20.0, 5.0, 40.0), (62.0, 3.0, 26.0)]);
}

/// Une tour de sable : son fût s'évase un peu, son couronnement a `n` créneaux. (x, y) : le milieu de son pied.
fn tour(p: &Plume, x: f32, y: f32, l: f32, h: f32, n: usize) {
    let (d, haut) = (l * 0.5, y - h);
    let mut v = vec![(x - d - 3.0, y), (x - d, haut + 4.0), (x - d - 5.0, haut - 3.0)];
    let (g, pas) = (x - d - 5.0, (l + 10.0) / (2 * n - 1) as f32);
    for i in 0..n {
        let (a, b) = (g + pas * 2.0 * i as f32, g + pas * (2 * i + 1) as f32);
        let (h0, h1) = (haut - 10.0, haut - 20.0);
        v.extend([(a, h0), (a + 0.6, h1 + 2.6), (a + 3.0, h1), (b - 3.0, h1), (b - 0.6, h1 + 2.6), (b, h0)]);
    }
    v.extend([(x + d + 5.0, haut - 3.0), (x + d, haut + 4.0), (x + d + 3.0, y)]);
    creux(p, &poly(&v), hex(0xFFEBC0), hex(0xEFC081));
    // À droite l'ombre, à gauche la lumière, sous le couronnement un trait.
    p.plein(&poly(&[(x + d * 0.36, haut + 4.0), (x + d - 1.8, haut + 4.0), (x + d + 1.0, y - 2.0), (x + d * 0.42, y - 2.0)]), voile(0xC98A58, 0.42), voile(0xC98A58, 0.36));
    p.plein(&poly(&[(x + d * 0.5, haut - 9.0), (x + d + 3.0, haut - 9.0), (x + d + 2.6, haut - 3.0), (x + d - 0.6, haut + 2.0), (x + d * 0.5, haut + 2.0)]), voile(0xC98A58, 0.4), voile(0xC98A58, 0.4));
    p.ligne(&poly(&[(x - d + 6.0, haut + 12.0), (x - d + 5.0, y - h * 0.4)]), 4.0, voile(0xFFFBEA, 0.75));
    p.crayon(&courbe(&[(x - d + 1.0, haut + 4.0), (x, haut + 6.6), (x + d - 1.0, haut + 4.0)]), 2.6);
    grains(p, (l * h / 170.0) as u32, (x + 300.0) as u32, |a, b| (x - d + 4.0 + (l - 8.0) * a, haut + 10.0 + (h - 14.0) * b));
}

/// Une fenêtre en ogive, dans l'ombre.
fn fenetre(p: &Plume, x: f32, y: f32, l: f32, h: f32) {
    p.trait_de(3.0).forme(&bords(&[&[(x - l, y), (x - l, y - h * 0.55), (x, y - h), (x + l, y - h * 0.55), (x + l, y)]]), hex(0x8A6272), hex(0xA87A78));
    p.ligne(&poly(&[(x - l - 2.0, y + 2.4), (x + l + 2.0, y + 2.4)]), 3.4, hex(0xFFF1CE));
}

/// Une coquille Saint-Jacques, cernée.
fn peigne(p: &Plume, x: f32, y: f32, r: f32, haut: u32, bas: u32) {
    let v: Vec<Vec2> = (0..=30).map(|i| { let a = PI * (1.12 - 1.24 * i as f32 / 30.0); let r = r * (0.92 + 0.08 * (a * 5.0).cos().abs()); vec2(x - r * a.cos(), y - r * a.sin()) }).chain([vec2(x + r * 0.3, y + r * 0.62), vec2(x - r * 0.3, y + r * 0.62)]).collect();
    p.trait_de(3.0).forme(&v, hex(haut), hex(bas));
    for a in [-0.62f32, -0.22, 0.22, 0.62] {
        p.ligne(&poly(&[(x + r * 0.16 * a, y + r * 0.36), (x + r * a * 1.05, y - r * 0.62 * (1.2 - a.abs() * 0.7))]), 1.8, voile(0xFFFFFF, 0.8));
    }
}

fn chateau(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    let q3 = p.trait_de(3.4);
    // Les douves : le sable mouillé, l'eau, puis la motte.
    let bourrelet: Vec<(f32, f32)> = (0..36).map(|k| {
        let (s, c) = (k as f32 / 36.0 * TAU).sin_cos();
        let r = 1.0 + 0.02 * (des(k, 95) - 0.5) - 0.008 * (k % 2) as f32;
        (142.0 * r * c.signum() * c.abs().powf(0.86), -23.0 + 30.0 * r * s.signum() * s.abs().powf(0.86))
    }).collect();
    p.forme(&lisse(&bourrelet), hex(0xF6D6A2), hex(0xD9A571));
    grains(p, 40, 95, |a, b| ((133.0 + 3.0 * b) * (a * TAU).cos(), -22.6 + 26.4 * (a * TAU).sin()));
    q3.forme(&lisse(&[(-124.0, -23.0), (-112.0, -36.0), (0.0, -46.0), (112.0, -36.0), (124.0, -22.0), (104.0, -9.0), (54.0, -3.4), (0.0, -2.0), (-60.0, -3.4), (-106.0, -9.6)]), hex(0xA6E3E0), hex(0x69C2CC));
    q3.forme(&lisse(&[(-112.0, -30.0), (-104.0, -48.0), (-60.0, -60.0), (60.0, -60.0), (104.0, -46.0), (109.0, -28.0), (90.0, -18.0), (44.0, -13.0), (0.0, -12.0), (-46.0, -13.0), (-92.0, -19.0)]), hex(0xFBDDA8), hex(0xE2AE72));
    rides(p, vie, 2.4, &[(-94.0, -10.0, 12.0), (-46.0, -5.6, 16.0), (44.0, -6.0, 15.0), (92.0, -11.0, 13.0), (114.0, -22.0, 4.0), (-114.0, -23.0, 4.0)]);
    // Derrière : la tourelle au toit pointu, le donjon et sa guette, une tour mince.
    tour(p, -46.0, -60.0, 28.0, 82.0, 2);
    tour(p, -2.0, -176.0, 32.0, 20.0, 3);
    tour(p, -2.0, -60.0, 60.0, 106.0, 4);
    tour(p, 44.0, -60.0, 28.0, 60.0, 2);
    p.forme(&bords(&[&[(22.0, -132.0), (36.0, -154.0), (44.0, -182.0)], &[(44.0, -182.0), (52.0, -154.0), (66.0, -132.0)], &[(66.0, -132.0), (44.0, -127.0), (22.0, -132.0)]]), hex(0xF2C58C), hex(0xCE9762));
    for (y, l) in [(-144.0, 11.0), (-157.0, 6.5)] {
        p.crayon(&courbe(&[(44.0 - l, y - 1.0), (44.0, y + 2.4), (44.0 + l, y - 1.0)]), 2.2);
    }
    q3.forme(&ellipse(44.0, -184.0, 5.0, 5.0, 0.0, 14), hex(0xFFFFFF), hex(0xE8D8EE));
    fenetre(p, -2.0, -118.0, 7.0, 24.0);
    peigne(p, -2.0, -140.0, 8.6, 0xFFDDE4, 0xF2A9BC);
    // Le drapeau, sur son bâton.
    let mat = q3.va(-2.0, 0.0);
    barre(&mat, vec2(0.0, -206.0), vec2(0.0, -247.0), 3.6, hex(0xD9A87A), hex(0xF0CD9F));
    let f = |k: f32, e: f32| (3.0 + 38.0 * k, -236.0 + 3.0 * k + e * 10.0 + 3.6 * k.sqrt() * (vie.map_or(0.6, |t| t * 3.8) - k * 5.0).sin());
    let d: Vec<Vec2> = courbe(&[f(0.0, -1.0), f(0.35, -1.0), f(0.7, -1.0), f(1.0, -1.0)]).into_iter().chain([vec2(f(0.74, 0.0).0, f(0.74, 0.0).1)]).chain(courbe(&[f(1.0, 1.0), f(0.7, 1.0), f(0.35, 1.0), f(0.0, 1.0)])).collect();
    creux(&mat.trait_de(3.8), &d, hex(0xFFA596), hex(0xE9736F));
    let (a, b): (Vec<Vec2>, Vec<Vec2>) = (0..=6).map(|i| { let k = 0.05 + 0.68 * i as f32 / 6.0; (vec2(f(k, -0.24).0, f(k, -0.24).1), vec2(f(k, 0.3).0, f(k, 0.3).1)) }).unzip();
    etoffe(&mat, &a, &b, hex(0xFFF6E8), hex(0xFFEBDC));
    // Devant : la courtine, ses deux tours.
    let mut mur = vec![(-62.0, -14.0), (-60.0, -78.0)];
    for i in 0..5 {
        let a = -58.0 + 25.4 * i as f32;
        mur.extend([(a, -80.0), (a, -88.4), (a + 2.4, -91.0), (a + 12.0, -91.0), (a + 14.4, -88.4), (a + 14.4, -80.0)]);
    }
    mur.extend([(60.0, -78.0), (62.0, -14.0)]);
    creux(p, &poly(&mur), hex(0xFFEFC8), hex(0xF1C588));
    p.crayon(&courbe(&[(-54.0, -70.0), (0.0, -67.6), (54.0, -70.0)]), 2.4);
    grains(p, 26, 91, |a, b| (-52.0 + 104.0 * a, -64.0 + 44.0 * b));
    tour(p, -82.0, -24.0, 44.0, 98.0, 3);
    tour(p, 84.0, -24.0, 42.0, 76.0, 3);
    fenetre(p, -82.0, -78.0, 6.0, 21.0);
    fenetre(p, 84.0, -64.0, 6.0, 20.0);
    // La porte, ses galets, l'ombre dedans.
    q3.forme(&bords(&[&[(-17.0, -12.0), (-17.0, -36.0), (-11.0, -50.0), (0.0, -55.0), (11.0, -50.0), (17.0, -36.0), (17.0, -12.0)]]), hex(0x6E4C62), hex(0x92666C));
    if vie.is_some() {
        ermite(p, (1.7 * geste(vie, 8.0, 5.0, 1.0)).min(1.0), t);
    }
    for k in 0..9 {
        let a = PI * (1.08 - 1.16 * k as f32 / 8.0);
        let (x, y) = (22.5 * a.cos(), -36.0 - 24.0 * a.sin());
        let c = [(0xFFFFFF, 0xE4DCEC), (0xFFD8D0, 0xF3AFA6), (0xD3EFEA, 0x9FD3D2)][k % 3];
        p.trait_de(2.6).forme(&ellipse(x, y, 5.4, 4.6, a, 14), hex(c.0), hex(c.1));
    }
    for (s, k) in [(-22.6, 0.0), (22.6, 1.0)] {
        p.trait_de(2.6).forme(&ellipse(s, -20.0 + k, 5.0, 4.8, 0.0, 14), hex(0xFFF3DC), hex(0xE6CDB6));
    }
    // Le pont : trois planches de bois flotté.
    for (k, y) in [-12.0f32, -5.0, 2.4].into_iter().enumerate() {
        let l = 17.0 + 1.6 * k as f32;
        q3.forme(&arrondi(-l, y - 3.6, 2.0 * l, 7.0, 3.0), hex(BOIS.0), hex(BOIS.1));
        p.ligne(&poly(&[(-l + 5.0, y - 1.2), (l - 9.0, y - 1.2)]), 1.4, voile(0xFFF3DC, 0.8));
    }
    // D'autres coquillages, au pied des murs.
    peigne(p, -44.0, -48.0, 9.4, 0xFFE9B4, 0xF5BE78);
    peigne(p, 44.0, -46.0, 9.4, 0xE8DBF6, 0xBBA0DC);
    for (x, y, c, d) in [(-108.0f32, -27.0f32, 0xFFFFFFu32, 0xE4DCEC), (-99.0, -22.0, 0xFFD8D0, 0xF3AFA6), (106.0, -26.0, 0xD3EFEA, 0x9FD3D2), (-40.0, -19.0, 0xFFD8D0, 0xF3AFA6), (38.0, -18.0, 0xFFFFFF, 0xE4DCEC)] {
        p.trait_de(2.6).forme(&ellipse(x, y, 5.6, 4.4, 0.2, 14), hex(c), hex(d));
    }
}

/// Un tout petit bernard-l'ermite, à la porte ; `k` : de 0 (caché) à 1 (dehors).
fn ermite(p: &Plume, k: f32, t: f32) {
    if k < 0.03 {
        return;
    }
    let q = p.va(-1.5 + 1.5 * (t * 1.7).sin() * k, -17.0 + 7.0 * k).echelle(0.6 + 0.65 * k).trait_de(2.4);
    q.forme(&lisse(&[(-1.0, -4.0), (0.0, -20.0), (8.0, -27.0), (14.0, -20.0), (13.0, -6.0), (6.0, 0.0)]), hex(0xFFE3A8), hex(0xF0A878));
    q.crayon(&courbe(&[(2.0, -18.0), (8.0, -15.0), (13.0, -17.0)]), 1.7);
    q.crayon(&courbe(&[(1.0, -11.0), (8.0, -8.0), (13.0, -10.0)]), 1.7);
    for (x, d) in [(-7.6f32, 0.0f32), (-0.6, 1.0)] {
        let y = -17.0 - 1.4 * (t * 2.1 + d).sin();
        barre(&q, vec2(x + 1.0, -6.0), vec2(x, y), 1.8, hex(0xF78F80), hex(0xF78F80));
        q.plein(&ellipse(x, y, 3.2, 3.4, 0.0, 12), q.encre, q.encre);
        q.rond(x - 0.9, y - 1.0, 1.1, WHITE);
    }
    q.forme(&lisse(&[(-11.0, -2.0), (-10.0, -9.0), (-3.0, -11.0), (3.0, -7.0), (3.0, 0.0), (-4.0, 2.0)]), hex(0xFFB5A2), hex(0xF07F74));
    q.forme(&ellipse(-10.0, 0.4 - (t * 3.0).sin().max(0.0), 4.2, 3.4, -0.4, 14), hex(0xFFB5A2), hex(0xF07F74));
    q.crayon(&courbe(&[(-6.4, -3.6), (-4.0, -2.0), (-1.6, -3.6)]), 1.5);
}
