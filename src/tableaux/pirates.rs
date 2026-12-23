//! « L'Île aux pirates » : une crique et son trésor, vus de l'intérieur d'une grotte, au grand soleil de midi. La
//! surprise : le volcan de l'île crache des pièces d'or, qui retombent en pluie.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "L'Île aux pirates",
    objets: [
        Objet { nom: "La noix de coco", pluriel: false, l: 122.0, h: 150.0, x: 420.0, y: 790.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -44.0), dessin: coco },
        Objet { nom: "Le tricorne", pluriel: false, l: 158.0, h: 142.0, x: 562.0, y: 774.0, g: 0.96, pose: Pose::Sol, numero: (14.0, -58.0), dessin: tricorne },
        Objet { nom: "Le crochet de capitaine", pluriel: false, l: 101.0, h: 150.0, x: 309.0, y: 776.0, g: 0.9, pose: Pose::Sol, numero: (0.0, -54.0), dessin: crochet },
        Objet { nom: "Le tonneau", pluriel: false, l: 126.0, h: 158.0, x: 322.0, y: 612.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -78.0), dessin: tonneau },
        Objet { nom: "La carte au trésor", pluriel: false, l: 180.0, h: 146.0, x: 544.0, y: 622.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -72.0), dessin: carte },
        Objet { nom: "Le perroquet", pluriel: false, l: 118.0, h: 226.0, x: 568.0, y: 292.0, g: 1.0, pose: Pose::Air, numero: (0.0, -100.0), dessin: perroquet },
        Objet { nom: "Le requin", pluriel: false, l: 190.0, h: 122.0, x: 480.0, y: 448.0, g: 1.0, pose: Pose::Air, numero: (0.0, -40.0), dessin: requin },
        Objet { nom: "Le canon", pluriel: false, l: 218.0, h: 132.0, x: 128.0, y: 578.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -70.0), dessin: canon },
        Objet { nom: "Le coffre au trésor", pluriel: false, l: 240.0, h: 190.0, x: 129.0, y: 786.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -50.0), dessin: coffre },
        Objet { nom: "Le galion", pluriel: false, l: 296.0, h: 304.0, x: 218.0, y: 410.0, g: 1.0, pose: Pose::Air, numero: (0.0, -40.0), dessin: galion },
    ],
    ordre: [9, 6, 5, 4, 7, 3, 8, 2, 1, 0],
    vide: [(0xF6E2D6, 0x8A6274), (0xE2F3F0, 0x4C7E98)],
    encre: 0x4A2E22,
    ombre: (0x5B4386, 0.3),
    decor,
    devant,
};

// ---------------------------------------------------------------------------------------------------
// Quelques outils de plus
// ---------------------------------------------------------------------------------------------------

/// Vrai pour la silhouette et ses tirets, qui n'ont pas besoin des petites pièces.
fn muet(p: &Plume) -> bool {
    !matches!(p.mode, Mode::Peint(_))
}

/// Une étoffe tendue entre deux lignes de même longueur, de la couleur `ca` à la couleur `cb` : un détail, sans trait.
fn etoffe(p: &Plume, a: &[Vec2], b: &[Vec2], ca: Color, cb: Color) {
    if !muet(p) {
        let s = |v: Vec2, c: Color| { let q = p.p(v.x, v.y); Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, p.teinte(c)) };
        let vertices = a.iter().zip(b).flat_map(|(&u, &v)| [s(u, ca), s(v, cb)]).collect();
        let indices = (0..a.len() as u16 - 1).flat_map(|i| [0, 1, 2, 1, 3, 2].map(|k| 2 * i + k)).collect();
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
}

/// Beaucoup de petites formes bombées en un seul envoi, dans l'ordre, chacune avec ses deux couleurs. Des détails.
fn semis(p: &Plume, formes: impl IntoIterator<Item = (Vec<Vec2>, Color, Color)>) {
    if muet(p) {
        return;
    }
    let mut m = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None };
    for (f, a, b) in formes {
        if m.indices.len() + 3 * f.len() > 4900 {
            draw_mesh(&m);
            m.vertices.clear();
            m.indices.clear();
        }
        let (k, n) = (m.vertices.len() as u16, f.len() as u16);
        let (y0, y1) = f.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        for v in f {
            let (q, u) = (p.p(v.x, v.y), (v.y - y0) / (y1 - y0).max(0.01));
            let c = Color { a: a.a + (b.a - a.a) * u, ..mix(a, b, u) };
            m.vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, p.teinte(c)));
        }
        m.indices.extend((2..n).flat_map(|i| [k, k + i - 1, k + i]));
    }
    draw_mesh(&m);
}

/// Un trait droit, à semer.
fn brin(a: (f32, f32), b: (f32, f32), ep: f32) -> Vec<Vec2> {
    let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1));
    let n = (b - a).normalize_or_zero().perp() * ep * 0.5;
    vec![a + n, b + n, b - n, a - n]
}

/// Une feuille en amande, de son pied à sa pointe, à semer.
fn feuille(x: f32, y: f32, a: f32, l: f32, e: f32) -> Vec<Vec2> {
    let (d, o) = (Vec2::from_angle(a), vec2(x, y));
    let n = d.perp() * e;
    vec![o, o + d * l * 0.32 + n, o + d * l * 0.7 + n * 0.7, o + d * l, o + d * l * 0.7 - n * 0.7, o + d * l * 0.32 - n]
}

fn boite(x: f32, y: f32, l: f32, h: f32) -> Vec<Vec2> {
    poly(&[(x, y), (x + l, y), (x + l, y + h), (x, y + h)])
}

/// Un contour aux coins francs : des courbes mises bout à bout.
fn bords(c: &[&[(f32, f32)]]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = c.iter().flat_map(|c| { let q = courbe(c); epure(&q, 0.12).into_iter().map(|i| q[i]).collect::<Vec<_>>() }).collect();
    out.dedup();
    if out.first() == out.last() {
        out.pop();
    }
    out
}

/// Une barre ronde et droite, d'épaisseur `ep` sans son trait.
fn barre(p: &Plume, a: (f32, f32), b: (f32, f32), ep: f32, c: u32, d: u32) {
    membre(p, &poly(&[a, b]), |_| ep + p.ep, hex(c), hex(d));
}

/// Un œil rond, son éclat ; il cligne toutes les `per` secondes.
fn oeil(p: &Plume, x: f32, y: f32, r: f32, vie: Option<f32>, per: f32) {
    if vie.map_or(false, |t| (t / per).fract() > 0.95) {
        p.crayon(&courbe(&[(x - r, y), (x, y + r * 0.6), (x + r, y)]), 3.0);
    } else {
        p.plein(&ellipse(x, y, r, r * 1.16, 0.0, 14), p.encre, p.encre);
        p.plein(&ellipse(x - r * 0.34, y - r * 0.46, r * 0.38, r * 0.38, 0.0, 8), WHITE, WHITE);
    }
}

/// L'eau autour d'une chose qui flotte : des arcs plats, qui s'élargissent un peu.
fn remous(p: &Plume, vie: Option<f32>, x: f32, y: f32, l: f32) {
    for k in 0..3 {
        let r = l + 11.0 * k as f32 + 3.0 * onde(vie, 3.4, -0.9 * k as f32);
        let (a, b) = [(0.12, 0.62), (0.3, 0.86), (0.2, 0.5)][k];
        let arc: Vec<Vec2> = (0..=10).map(|i| { let u = PI * (a + (b - a) * i as f32 / 10.0); vec2(x + r * u.cos(), y + (5.0 + 5.0 * k as f32) * u.sin()) }).collect();
        p.ligne(&arc, 3.0 - 0.5 * k as f32, voile(0xFFFFFF, 0.9 - 0.25 * k as f32));
    }
}

/// L'emblème de l'équipage : un canard au bandeau, sur deux cuillères croisées. `c` : son corps ; `d` : ses cuillères.
fn canard(p: &Plume, c: u32, d: u32, encre: u32) {
    let (c, d, n) = (hex(c), hex(d), hex(encre));
    semis(p, [-1.0f32, 1.0].into_iter().flat_map(|s| [(brin((-21.0 * s, 25.0), (17.0 * s, 11.0), 3.8), d, d), (ellipse(20.0 * s, 9.6, 6.6, 4.4, -0.36 * s, 12), d, d), (ellipse(-21.0 * s, 25.0, 2.6, 2.6, 0.0, 8), d, d)]));
    let p = &p.va(0.0, -7.0);
    semis(p, [
        (poly(&[(-14.0, -11.0), (-24.0, -9.6), (-27.0, -7.0), (-24.0, -4.4), (-13.0, -4.0)]), hex(0xFFC45A), hex(0xF3954E)),
        (lisse(&[(-6.0, -2.0), (4.0, -1.0), (13.0, -4.0), (20.0, -10.0), (21.0, 1.0), (14.0, 10.0), (2.0, 13.0), (-10.0, 11.0), (-15.0, 4.0), (-12.0, -2.0)]), c, c),
        (ellipse(-8.0, -9.0, 9.4, 9.0, 0.0, 18), c, c),
        (brin((-16.4, -13.6), (1.0, -11.4), 1.8), n, n),
        (ellipse(-10.4, -10.4, 3.7, 3.4, 0.0, 12), n, n),
    ]);
    p.ligne(&courbe(&[(-1.0, 2.0), (5.0, 6.0), (13.0, 3.0)]), 1.8, n);
}

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

const HORIZON: f32 = 324.0;
/// Le cratère du volcan.
const CRATERE: (f32, f32) = (446.0, 196.0);

/// Un gros nuage rond, le milieu de son ventre en (x, y).
fn nuage(p: &Plume, x: f32, y: f32, g: f32, a: f32) {
    let b = [(-44.0f32, -8.0f32, 20.0f32), (46.0, -7.0, 18.0), (-24.0, -20.0, 25.0), (28.0, -18.0, 24.0), (4.0, -31.0, 29.0), (-2.0, -9.0, 26.0), (-66.0, -3.0, 12.0), (66.0, -3.0, 11.0)];
    let rond = |(u, v, r): (f32, f32, f32), d: f32, s: f32| ellipse(x + (u + d * 0.6) * g, y + (v + d) * g, r * g * s, r * g * s * 0.94, 0.0, 20);
    semis(p, b.into_iter().map(|c| (rond(c, 3.0, 1.0), voile(0xD9D9F4, a), voile(0xF4D9E6, a))));
    semis(p, b.into_iter().map(|c| (rond(c, -1.5, 0.93), voile(0xFFFFFF, a), voile(0xF3F0FB, a))));
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0x86D6EA), (110.0, 0xA5E4EE), (230.0, 0xD3F4EF), (HORIZON + 2.0, 0xFFF7E4)]);
    lueur(p, 300.0, 40.0, 330.0, 220.0, voile(0xFFFDF0, 0.75));
    for (x, y, g, v, a) in [(150.0f32, 178.0f32, 0.9f32, 2.2f32, 0.8f32), (330.0, 262.0, 0.62, 1.2, 0.7), (520.0, 300.0, 0.5, 1.0, 0.6), (392.0, 142.0, 1.0, 3.0, 0.95), (90.0, 292.0, 0.8, 1.6, 0.8)] {
        nuage(p, 30.0 + (x - 30.0 + v * t) % 640.0, y, g, a);
    }
}

/// Un palmier tout au loin.
fn palmier(p: &Plume, x: f32, y: f32, h: f32, t: f32, c: Color) {
    let (a, b) = ((x, y), (x + h * 0.22, y - h));
    let s = 0.06 * (t * 0.8 + x).sin();
    semis(p, std::iter::once((brin(a, b, h * 0.09), voile(0xB79FB4, 0.9), voile(0xB79FB4, 0.9))).chain((0..6).map(|k| (feuille(b.0, b.1, -2.95 + 0.62 * k as f32 + s + if k > 2 { 0.12 } else { -0.1 }, h * 0.5, h * 0.075), c, c))));
}

fn ile(p: &Plume, t: f32) {
    let (cx, cy) = CRATERE;
    // Les collines du fond, le cône, son flanc à l'ombre et ses ravines.
    sol(p, &[(286.0, 325.0), (320.0, 304.0), (352.0, 296.0), (388.0, 280.0), (430.0, 290.0), (520.0, 276.0), (560.0, 292.0), (600.0, 300.0), (640.0, 324.0)], HORIZON + 1.0, 0xC4D8E2, 0xD5E8DF);
    let cone = [(334.0, 326.0), (366.0, 300.0), (392.0, 268.0), (412.0, 234.0), (424.0, 206.0), (430.0, 197.0), (446.0, 200.0), (462.0, 196.0), (469.0, 207.0), (482.0, 236.0), (504.0, 270.0), (534.0, 302.0), (566.0, 326.0)];
    p.plein(&poly(&cone), hex(0xE2B9E2), hex(0xC4B4E2));
    p.plein(&poly(&[(334.0, 326.0), (366.0, 300.0), (392.0, 268.0), (408.0, 241.0), (485.0, 241.0), (504.0, 270.0), (534.0, 302.0), (566.0, 326.0)]), voile(0xA0E3BC, 0.0), voile(0x9ADFB6, 1.0));
    p.plein(&poly(&[(462.0, 196.0), (469.0, 207.0), (482.0, 236.0), (504.0, 270.0), (534.0, 302.0), (566.0, 326.0), (484.0, 326.0), (478.0, 290.0), (464.0, 250.0), (460.0, 216.0)]), voile(0x9480D2, 0.36), voile(0x62B6AE, 0.3));
    semis(p, [(0.0f32, 0.28f32, 0.2f32), (0.12, 0.5, 0.32), (0.24, 0.42, 0.3), (0.42, 0.62, 0.36), (0.58, 0.36, 0.28), (0.72, 0.56, 0.4), (0.9, 0.44, 0.3)].into_iter().map(|(k, l, e)| {
        let (x, d) = (cx - 14.0 + 28.0 * k, (k - 0.5) * 118.0);
        let q = vec![vec2(x - 1.6, cy + 5.0), vec2(x + 1.6, cy + 5.0), vec2(x + d * l + 9.0 * e, cy + 10.0 + 118.0 * l), vec2(x + d * l - 6.0 * e, cy + 14.0 + 118.0 * l)];
        (q, voile(0xF3E2F4, 0.75), voile(0xF3E2F4, 0.0))
    }));
    // Le cratère, vu d'un peu dessous.
    p.plein(&ellipse(cx, cy + 2.0, 17.0, 4.0, 0.0, 20), hex(0x9D86C2), hex(0xB99FD0));
    // Les bois du pied, la plage, les palmiers.
    semis(p, (0..26u32).map(|k| {
        let u = k as f32 / 25.0;
        let x = 322.0 + 268.0 * u + 6.0 * des(k, 3);
        let r = 8.0 + 9.0 * des(k, 4) + 7.0 * (u * PI).sin();
        let c = mele(0x9FD6B4, 0xBCE3C6, des(k, 5));
        (ellipse(x, 322.0 - r * 0.45, r * 1.15, r, 0.0, 12), c, mele(0x86C4AE, 0x9FD6B4, des(k, 6)))
    }));
    p.plein(&lisse(&[(300.0, 327.0), (360.0, 322.0), (450.0, 323.0), (560.0, 321.0), (612.0, 326.0), (560.0, 331.0), (440.0, 332.0), (340.0, 331.0)]), hex(0xFFF3DC), hex(0xF8E4CE));
    for (x, h) in [(352.0f32, 30.0f32), (364.0, 22.0), (524.0, 26.0), (538.0, 34.0)] {
        palmier(p, x, 325.0, h, t, hex(0x8CC9A6));
    }
}

fn lagon(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(HORIZON, 0xC6F3EA), (344.0, 0xA0E8E2), (392.0, 0x74D8DA), (446.0, 0x63CDD5), (494.0, 0x86DEDB), (540.0, 0xBDF0E4)]);
    // Le reflet de l'île, les bancs clairs, les fonds.
    lueur(p, 452.0, 334.0, 110.0, 44.0, voile(0x9FB4CC, 0.8));
    for (x, y, rx, ry, c, a) in [(410.0f32, 352.0f32, 120.0f32, 10.0f32, 0xE9FCEFu32, 0.85f32), (180.0, 366.0, 130.0, 12.0, 0xE9FCEF, 0.7), (300.0, 420.0, 150.0, 20.0, 0x3DB2C6, 0.45), (500.0, 398.0, 130.0, 15.0, 0x3DB2C6, 0.4), (420.0, 470.0, 190.0, 24.0, 0xEAFCEE, 0.7), (150.0, 446.0, 130.0, 18.0, 0xDFF9EE, 0.6), (560.0, 440.0, 90.0, 14.0, 0xDFF9EE, 0.55)] {
        lueur(p, x + 5.0 * (t * 0.2 + y).sin(), y, rx, ry, voile(c, a));
    }
    semis(p, (0..58u32).map(|k| {
        let u = (k as f32 + des(k, 11)) / 58.0;
        let y = HORIZON + 12.0 + 176.0 * u.powf(1.3);
        let x = 50.0 + 550.0 * des(k, 12) + (2.0 + 7.0 * u) * (t * 0.35 + k as f32 * 1.3).sin();
        let c = if k % 4 == 0 { voile(0x2FA3BC, 0.3) } else { voile(0xFFFFFF, 0.42 + 0.3 * (t * 0.7 + k as f32 * 2.0).sin()) };
        (ellipse(x, y, 5.0 + 22.0 * u * (0.5 + des(k, 13)), 0.7 + 1.1 * u, 0.0, 10), c, c)
    }));
}

/// Le vieux ponton bancal, entre la roche et le galion.
fn ponton(p: &Plume) {
    let y = |x: f32| 446.0 - 0.02 * x + 3.0 * (x * 0.03).sin();
    semis(p, [66.0f32, 118.0, 176.0, 232.0, 284.0].into_iter().enumerate().flat_map(|(k, x)| {
        let d = [2.0, -3.0, 4.0, -2.0, 7.0][k];
        [(brin((x + d, 480.0), (x + d * 1.6, 498.0), 8.0), voile(0x6C8FA8, 0.4), voile(0x6C8FA8, 0.0)), (brin((x, y(x) - 22.0), (x + d, 480.0), 8.0), hex(0xC7A79C), hex(0x9A7F92)), (ellipse(x, y(x) - 22.0, 4.6, 2.2, 0.0, 10), hex(0xEFD6BE), hex(0xEFD6BE)), (ellipse(x + d, 480.0, 11.0, 1.8, 0.0, 12), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7))]
    }));
    semis(p, (0..19u32).filter(|k| *k != 13).flat_map(|k| {
        let x = 48.0 + 13.4 * k as f32;
        let (a, b) = (y(x) + 3.0 * (des(k, 21) - 0.5), 1.8 * (des(k, 22) - 0.5));
        let c = mele(0xE6C6AC, 0xCFA994, des(k, 23));
        [(poly(&[(x, a), (x + 11.6, a + b), (x + 13.6, a + b + 12.0), (x + 1.6, a + 12.0)]), c, mele(0xD2AC98, 0xBE978E, des(k, 24))), (poly(&[(x + 1.6, a + 12.0), (x + 13.6, a + b + 12.0), (x + 13.6, a + b + 16.0), (x + 1.6, a + 16.0)]), hex(0xA98394), hex(0x947288))]
    }));
    for w in [66.0f32, 118.0, 176.0, 232.0].iter().zip([118.0f32, 176.0, 232.0, 284.0]) {
        let (a, b) = (*w.0, w.1);
        p.ligne(&courbe(&[(a, y(a) - 16.0), ((a + b) * 0.5, y(a) - 5.0), (b, y(b) - 16.0)]), 2.4, hex(0xF1DDC0));
    }
}

/// La ligne du rivage.
fn rive(x: f32, t: f32) -> f32 {
    500.0 + 13.0 * (x * 0.0105 - 0.6).sin() + 5.0 * (x * 0.031).sin() + 2.6 * (t * 0.5 + x * 0.006).sin()
}

/// Une pièce d'or tombée là, sans trait.
fn piece(x: f32, y: f32, r: f32) -> [(Vec<Vec2>, Color, Color); 3] {
    [
        (ellipse(x, y + r * 0.22, r, r * 0.52, 0.0, 12), hex(0xC98A44), hex(0xC98A44)),
        (ellipse(x, y, r, r * 0.52, 0.0, 12), hex(0xFFE68E), hex(0xF5BE55)),
        (ellipse(x, y, r * 0.62, r * 0.3, 0.0, 10), hex(0xF3B94E), hex(0xFFDE80)),
    ]
}

fn plage(p: &Plume, t: f32) {
    let ligne = |d: f32| -> Vec<Vec2> { (0..=36).map(|i| { let x = i as f32 * 18.0; vec2(x, rive(x, t) + d) }).collect() };
    let monte = |v: Vec<Vec2>| -> Vec<Vec2> { v.into_iter().map(|v| p.p(v.x, v.y)).collect() };
    terrain(&monte(ligne(0.0)), p.p(0.0, H).y, hex(0xFFE9D2), hex(0xDDAAB4));
    // Le sable mouillé, l'écume et son ombre claire dans l'eau.
    etoffe(p, &ligne(0.0), &ligne(15.0), voile(0xD59FA6, 0.6), voile(0xD59FA6, 0.0));
    etoffe(p, &ligne(-11.0), &ligne(0.0), voile(0xFFFFFF, 0.0), voile(0xFFFFFF, 0.75));
    p.ligne(&ligne(0.0), 4.0, voile(0xFFFFFF, 0.95));
    p.ligne(&(0..=36).map(|i| { let x = i as f32 * 18.0; vec2(x, rive(x, t * 0.8 + 1.4) - 14.0 + 3.0 * (x * 0.05).sin()) }).collect::<Vec<_>>(), 2.0, voile(0xFFFFFF, 0.6));
    // La nappe de soleil qui entre par l'arche, et l'ombre bleue de la grotte tout autour.
    for (x, y, rx, ry, a) in [(330.0f32, 560.0f32, 300.0f32, 120.0f32, 0.8f32), (360.0, 660.0, 210.0, 130.0, 0.6)] {
        lueur(p, x, y, rx, ry, voile(0xFFF8E4, a));
    }
    for (x, y, rx, ry, a) in [(-20.0f32, 640.0f32, 190.0f32, 210.0f32, 0.55f32), (668.0, 660.0, 170.0, 220.0, 0.55), (324.0, 830.0, 520.0, 120.0, 0.5), (90.0, 820.0, 220.0, 110.0, 0.35), (600.0, 830.0, 200.0, 110.0, 0.35)] {
        lueur(p, x, y, rx, ry, voile(0x7C62B0, a));
    }
    // Des rides, des cailloux, des éclats de coquillage.
    for k in 0..15u32 {
        let (x, y, l) = (40.0 + 570.0 * des(k, 31), 540.0 + 17.0 * k as f32, 22.0 + 26.0 * des(k, 32));
        p.ligne(&courbe(&[(x - l, y), (x - l * 0.4, y - 4.0), (x + l * 0.3, y + 1.0), (x + l, y - 3.0)]), 2.4, voile(0xC48E9E, 0.42));
    }
    semis(p, (0..44u32).map(|k| {
        let c = [0xF6C3B4, 0xFFFBF2, 0xBBA6D8, 0xCFA08E][k as usize % 4];
        (ellipse(648.0 * des(k, 33), 530.0 + 262.0 * des(k, 34), 2.0 + 2.2 * des(k, 35), 1.7, 0.0, 8), hex(c), mele(c, 0xB98AA0, 0.4))
    }));
    // Des flaques où le ciel se mire.
    for (k, (x, y, rx, ry)) in [(412.0f32, 606.0f32, 36.0f32, 9.0f32), (232.0, 614.0, 30.0, 6.5), (500.0, 652.0, 40.0, 8.0), (372.0, 780.0, 26.0, 6.0)].into_iter().enumerate() {
        let q = |r: f32, d: f32| lisse(&[(x - rx * r, y + d), (x - rx * 0.5 * r, y - ry * 0.9 * r + d), (x + rx * 0.2 * r, y - ry * 0.7 * r + d), (x + rx * 0.8 * r, y - ry * r + d), (x + rx * 1.1 * r, y + ry * 0.2 * r + d), (x + rx * 0.3 * r, y + ry * r + d), (x - rx * 0.6 * r, y + ry * 0.8 * r + d)]);
        p.plein(&q(1.14, 0.0), voile(0xC48E9E, 0.6), voile(0xC48E9E, 0.25));
        p.plein(&q(1.0, 0.6), hex(0x8FE0E2), hex(0xD8F8EF));
        p.plein(&ellipse(x - rx * 0.2 + 5.0 * (t * 0.4 + k as f32).sin(), y + 0.5, rx * 0.36, ry * 0.24, 0.0, 12), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.8));
    }
    semis(p, [(398.0f32, 634.0f32, 5.6f32), (410.0, 640.0, 5.0), (404.0, 629.0, 4.6), (246.0, 594.0, 4.6), (278.0, 640.0, 5.4), (290.0, 646.0, 5.0), (448.0, 560.0, 4.0), (436.0, 566.0, 4.0), (372.0, 556.0, 3.8), (516.0, 640.0, 4.6), (470.0, 632.0, 4.4), (262.0, 700.0, 5.4), (366.0, 700.0, 5.4), (374.0, 706.0, 5.8), (22.0, 588.0, 4.6), (490.0, 782.0, 6.0), (640.0, 640.0, 5.0)].into_iter().flat_map(|(x, y, r)| piece(x, y, r)));
    // Des rochers plats.
    semis(p, [(250.0f32, 600.0f32, 17.0f32), (270.0, 606.0, 10.0), (398.0, 690.0, 15.0), (640.0, 636.0, 20.0), (10.0, 604.0, 22.0), (480.0, 640.0, 9.0)].into_iter().flat_map(|(x, y, r)| {
        let v = |k: &[(f32, f32)]| -> Vec<Vec2> { k.iter().map(|k| vec2(x + k.0 * r, y + k.1 * r)).collect() };
        [(ellipse(x + r * 0.15, y + r * 0.2, r * 1.2, r * 0.26, 0.0, 14), voile(0x5B4386, 0.28), voile(0x5B4386, 0.28)), (v(&[(-1.0, 0.16), (-0.86, -0.3), (-0.3, -0.52), (0.5, -0.46), (0.95, -0.14), (1.0, 0.18), (0.4, 0.3), (-0.5, 0.3)]), hex(0xC9B8E4), hex(0x9A86C4)), (v(&[(-0.8, -0.28), (-0.3, -0.5), (0.5, -0.44), (0.84, -0.16), (0.2, -0.04), (-0.5, -0.08)]), hex(0xF1E8FA), hex(0xDCCDF0))]
    }));
    // Un cordage lové, son bout qui traîne.
    let glene = |d: f32| -> Vec<Vec2> { (0..=54).map(|i| { let (a, u) = (i as f32 * 0.38, i as f32 / 54.0); vec2(422.0 + (9.0 + 19.0 * u) * a.cos(), 566.0 + d - 3.0 * u + (3.2 + 6.0 * u) * a.sin()) }).chain([vec2(464.0, 566.0 + d), vec2(482.0, 562.0 + d), vec2(502.0, 566.0 + d)]).collect() };
    p.ligne(&glene(2.4), 4.6, hex(0xBE9186));
    p.ligne(&glene(0.0), 3.8, hex(0xF3DBB8));
}

/// Le bord intérieur de la voûte au plan `k` (0 : le plus loin, sur la crique), du pied gauche au pied droit.
fn voute(k: usize) -> Vec<Vec2> {
    const BORD: [(f32, f32); 25] = [
        (72.0, 494.0), (58.0, 440.0), (62.0, 390.0), (52.0, 340.0), (58.0, 292.0), (50.0, 244.0), (62.0, 196.0), (74.0, 152.0), (104.0, 116.0), (142.0, 88.0), (188.0, 82.0), (232.0, 66.0),
        (282.0, 70.0), (326.0, 60.0), (374.0, 68.0), (420.0, 62.0), (464.0, 78.0), (506.0, 88.0), (538.0, 122.0), (560.0, 168.0), (570.0, 222.0), (590.0, 276.0), (584.0, 336.0), (596.0, 392.0), (586.0, 508.0),
    ];
    let j = k as f32;
    let bas = [0.0, 66.0, 156.0, 340.0][k];
    let q: Vec<(f32, f32)> = BORD.iter().enumerate().map(|(i, &(x, y))| {
        let n = if k == 0 { 0.0 } else { 9.0 * (des(i as u32, 40 + k as u32) - 0.5) };
        // Les plans proches descendent plus bas, et s'écartent.
        let v = ((y - 200.0) / 300.0).clamp(0.0, 1.0);
        let c = ((x - 324.0) / 266.0).clamp(-1.0, 1.0);
        (x + 15.0 * j * c + n, y - 17.0 * j * (1.0 - v).max(0.0) * (1.0 - 0.3 * c.abs()) + bas * v + n)
    }).collect();
    courbe(&q)
}

/// La grotte : quatre plans de roche violette, de plus en plus proches et sombres.
fn grotte(p: &Plume, t: f32) {
    let q = p.trait_de(0.0);
    let centre = vec2(324.0, 330.0);
    let tons: [(u32, u32); 4] = [(0xB19AD6, 0x9079BE), (0x957FC4, 0x7863AA), (0x7A66AE, 0x5F4E94), (0x64529A, 0x4C3E80)];
    for k in 0..4 {
        let b = voute(k);
        let hors = |d: f32| -> Vec<Vec2> { b.iter().map(|v| *v + (*v - centre).normalize_or_zero() * d).collect() };
        // Son ombre sur le plan d'après, sa masse, son liseré de lumière.
        let (c, d, a) = if k == 0 { (0xFFFDF2, -26.0, 0.7) } else { (0x3E2F74, -9.0, 0.3) };
        etoffe(p, &hors(d), &b, voile(c, 0.0), voile(c, a));
        etoffe(p, &b, &hors(30.0), hex(tons[k].0), hex(tons[k].1));
        etoffe(p, &hors(29.0), &hors(420.0), hex(tons[k].1), hex(tons[k].1));
        let n = b.len();
        semis(p, (0..n / 4 - 1).map(|i| {
            let (a, c, e) = (b[4 * i], b[4 * i + 4 - (i % 2)], des(i as u32, 50 + k as u32));
            let r = |v: Vec2, d: f32| v + (v - centre).normalize_or_zero() * d;
            let f = if e > 0.5 { voile(0xE8D8FF, 0.2 * e) } else { voile(0x33276A, 0.24 * (1.0 - e)) };
            (vec![r(a, 3.0), r(c, 3.0), r(c, 11.0 + 12.0 * e), r(a.lerp(c, 0.4), 16.0 + 14.0 * e), r(a, 8.0 + 10.0 * e)], f, f)
        }));
        p.ligne(&b, [3.2, 2.8, 2.4, 2.0][k], voile([0xFDF6F2, 0xE4D4F6, 0xCDBBEC, 0xB6A2DE][k], [0.95, 0.7, 0.55, 0.45][k]));
    }
    // Les ronds de lumière que le lagon renvoie sous la voûte.
    semis(p, (0..34u32).map(|k| {
        let u = des(k, 61);
        let (x, y) = (110.0 + 430.0 * u, 60.0 - 44.0 * (u * PI).sin() * des(k, 62) + 26.0 * (2.0 * u - 1.0).powi(2));
        let s = 0.5 + 0.5 * (t * 0.9 + k as f32 * 1.9).sin();
        let c = voile(0xC9FFF4, 0.08 + 0.24 * s);
        (ellipse(x + 6.0 * (t * 0.5 + k as f32).sin(), y, 7.0 + 12.0 * des(k, 63), 1.3 + 0.9 * s, 0.1 * (k as f32).sin(), 10), c, c)
    }));
    // Les stalactites.
    for (x, y, l, h, k) in [(130.0f32, 86.0f32, 22.0f32, 34.0f32, 0usize), (152.0, 80.0, 14.0, 22.0, 0), (292.0, 58.0, 18.0, 30.0, 0), (312.0, 58.0, 24.0, 44.0, 0), (350.0, 58.0, 14.0, 22.0, 0), (478.0, 72.0, 20.0, 34.0, 0), (60.0, 60.0, 26.0, 50.0, 2), (92.0, 48.0, 18.0, 30.0, 2), (216.0, 38.0, 22.0, 36.0, 2), (396.0, 34.0, 26.0, 44.0, 2), (424.0, 36.0, 16.0, 26.0, 2), (520.0, 46.0, 22.0, 34.0, 2), (628.0, 66.0, 24.0, 52.0, 2)] {
        let (a, b) = tons[k];
        q.plein(&poly(&[(x - l * 0.62, y - 10.0), (x + l * 0.62, y - 10.0), (x + l * 0.34, y + h * 0.36), (x + l * 0.08, y + h), (x - l * 0.1, y + h * 0.96), (x - l * 0.36, y + h * 0.3)]), hex(if k == 0 { a } else { b }), hex(a));
        q.plein(&poly(&[(x - l * 0.4, y - 6.0), (x - l * 0.14, y - 6.0), (x - l * 0.05, y + h * 0.8), (x - l * 0.28, y + h * 0.3)]), voile(0xFFF4FF, 0.42), voile(0xFFF4FF, 0.2));
    }
    // Des grappes de cristal, et leurs étoiles qui scintillent.
    for (x, y, a, g, c) in [(24.0f32, 300.0f32, 0.9f32, 1.0f32, 0xFFC4DCu32), (30.0, 130.0, 1.3, 0.8, 0xA9F0EC), (624.0, 352.0, -0.9, 1.0, 0xA9F0EC), (620.0, 470.0, -0.6, 0.8, 0xFFC4DC), (262.0, 22.0, 3.1, 0.8, 0xFFC4DC), (470.0, 24.0, 3.3, 0.7, 0xA9F0EC)] {
        lueur(p, x, y, 40.0 * g, 40.0 * g, voile(c, 0.4));
        semis(p, [(-0.95f32, 15.0f32), (0.9, 17.0), (-0.42, 24.0), (0.4, 21.0), (0.0, 32.0)].into_iter().flat_map(|(d, l)| {
            let r = Vec2::from_angle(a + d - PI * 0.5);
            let (o, n, l) = (vec2(x, y) + r.perp() * d * 9.0 * g, r.perp() * 4.2 * g, l * g);
            [(vec![o - n, o - n + r * l * 0.74, o + r * l, o + n + r * l * 0.74, o + n], mele(c, 0xFFFFFF, 0.55), mele(c, 0xFFFFFF, 0.25)), (vec![o + n * 0.2, o + n * 0.2 + r * l * 0.8, o + r * l, o + n + r * l * 0.74, o + n], voile(0x9A7FD0, 0.5), voile(0x9A7FD0, 0.5))]
        }));
    }
    for k in 0..13u32 {
        let (x, y) = [(34.0, 268.0), (18.0, 214.0), (46.0, 104.0), (26.0, 392.0), (150.0, 40.0), (250.0, 46.0), (346.0, 24.0), (446.0, 44.0), (560.0, 34.0), (632.0, 146.0), (618.0, 300.0), (636.0, 420.0), (610.0, 214.0)][k as usize];
        let s = 0.45 + 0.55 * (t * 1.1 + k as f32 * 1.7).sin().max(0.0);
        p.plein(&etoile(x, y, (4.0 + 5.0 * des(k, 66)) * (0.5 + 0.5 * s), 0.24, 4, 0.0), voile(0xFFFFFF, s), voile(0xFFF0FA, s));
    }
    // Les lianes.
    for (k, (x, y, l)) in [(98.0f32, 100.0f32, 78.0f32), (84.0, 118.0, 46.0), (372.0, 56.0, 60.0), (388.0, 56.0, 38.0), (506.0, 78.0, 74.0), (246.0, 58.0, 30.0)].into_iter().enumerate() {
        let s = 5.0 * (t * 0.7 + k as f32 * 1.3).sin();
        let c = |u: f32| (x + s * u * u + 3.0 * (u * 7.0 + k as f32).sin(), y - 8.0 + (l + 8.0) * u);
        p.ligne(&courbe(&[c(0.0), c(0.25), c(0.5), c(0.75), c(1.0)]), 2.4, hex(0x5C9A80));
        semis(p, (1..=(l / 8.0) as u32).map(|j| {
            let (v, r) = (c(j as f32 / (l / 8.0).floor()), j % 2);
            (feuille(v.0, v.1, if r == 0 { 0.7 } else { PI - 0.7 } + 0.1 * s * 0.2, 11.0 - 3.0 * j as f32 * 8.0 / l, 3.0), hex(0x9AD3A0), hex(0x5FA588))
        }));
    }
}

/// Les rayons qui tombent de l'ouverture.
fn rayons(p: &Plume, t: f32) {
    for (k, (x, l, d)) in [(210.0f32, 40.0f32, -120.0f32), (300.0, 64.0, -60.0), (400.0, 34.0, 20.0), (470.0, 50.0, 90.0)].into_iter().enumerate() {
        let s = 0.12 + 0.07 * (t * 0.4 + k as f32 * 1.9).sin();
        let (h, b) = (voile(0xFFFBE8, s), voile(0xFFFBE8, 0.0));
        let v = |x: f32, y: f32, c: Color| { let v = p.p(x, y); Vertex::new(v.x, v.y, 0.0, 0.0, 0.0, c) };
        draw_mesh(&Mesh { vertices: vec![v(x, 60.0, h), v(x + l, 60.0, h), v(x + l * 2.2 + d, 700.0, b), v(x - l * 0.6 + d, 700.0, b)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }
}

/// La surprise : le volcan crache des pièces d'or, sous un panache rose. `a` : de 0 à 1.
fn eruption(p: &Plume, t: f32, a: f32) {
    let (cx, cy) = CRATERE;
    lueur(p, cx, cy, 110.0, 80.0, voile(0xFFE59A, 0.8 * a));
    // Le panache, les bouffées les plus vieilles derrière.
    let mut b: Vec<(f32, u32)> = (0..19u32).map(|k| ((t * 0.04 + k as f32 / 19.0).fract(), k)).collect();
    b.sort_by(|x, y| y.0.total_cmp(&x.0));
    semis(p, b.into_iter().flat_map(|(u, k)| {
        let (x, y) = (cx + ((k % 3) as f32 - 1.0 + 0.5 * des(k, 71)) * (5.0 + 36.0 * u) * a, cy + 6.0 - (104.0 + 26.0 * des(k, 70)) * u.powf(0.75) * a);
        let (r, o) = (8.0 + 20.0 * u.sqrt() * (0.8 + 0.4 * des(k, 69)), a * ((1.0 - u) * 4.0).min(1.0));
        [(ellipse(x, y + 2.0, r, r * 0.92, 0.0, 18), voile(0xF7A9C9, o), voile(0xD67FBC, o)), (ellipse(x - r * 0.12, y - r * 0.12, r * 0.8, r * 0.72, 0.0, 16), voile(0xFFE6EE, o), voile(0xF9BAD2, o))]
    }));
    // Les pièces montent en gerbe et retombent en tournoyant ; l'eau fait un rond où elles tombent.
    let gerbe = |k: u32| {
        let (h, d) = (34.0 + 84.0 * des(k, 73), 150.0 + 140.0 * des(k, 74));
        let (m, n) = (h.sqrt(), (h + d).sqrt());
        let u = (t * (0.13 + 0.05 * des(k, 75)) + des(k, 76)).fract();
        (u, cx + (des(k, 72) - 0.56) * 620.0 * u, cy - 2.0 * m * (m + n) * u + (m + n) * (m + n) * u * u, cx + (des(k, 72) - 0.56) * 620.0, cy + d)
    };
    semis(p, (0..88u32).flat_map(|k| {
        let (u, x, y, xf, yf) = gerbe(k);
        let r = (3.6 + 3.6 * u + 1.8 * des(k, 77)) * a;
        let s = (t * 3.0 * (0.6 + des(k, 78)) + k as f32).cos();
        let (v, o) = ((1.0 - u * 6.0).max(0.0), voile(0xFFFFFF, 0.8 * a * (1.0 - u * 6.0).max(0.0)));
        [(ellipse(xf, yf, 15.0 * (1.0 - v) * (v * 9.0).min(1.0), 3.4 * (1.0 - v), 0.0, 10), o, o), (ellipse(x, y, r * (0.25 + 0.75 * s.abs()) + 0.8, r + 0.8, 0.2, 12), hex(0xD99536), hex(0xC47C34)), (ellipse(x, y, r * (0.22 + 0.72 * s.abs()), r, 0.2, 12), hex(0xFFF0A0), hex(0xF8C24E))]
    }));
    for k in (0..88u32).step_by(5) {
        let (u, x, y, ..) = gerbe(k);
        let s = (u * 26.0 + k as f32).sin().max(0.0) * a;
        p.plein(&etoile(x + 3.0, y - 3.0, 9.0 * s, 0.24, 4, 0.0), voile(0xFFFFFF, s), voile(0xFFF7D0, s));
    }
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    ciel(p, t);
    ile(p, t);
    lagon(p, t);
    let fini = e.surprise();
    if fini > 0.0 {
        eruption(p, t, fini);
    }
    ponton(p);
    plage(p, t);
    grotte(p, t);
    rayons(p, t);
}

/// Une fougère sombre du premier plan.
fn fougere(p: &Plume, x: f32, y: f32, a: f32, l: f32, t: f32) {
    let s = a + 0.03 * (t * 0.8 + x).sin();
    let c = |u: f32| vec2(x, y) + Vec2::from_angle(s * (1.0 + 0.45 * u) - PI * 0.5) * l * u;
    p.ligne(&[c(0.0), c(0.25), c(0.5), c(0.75), c(1.0)], 2.6, hex(0x3F5F78));
    semis(p, (2..18u32).map(|j| {
        let u = j as f32 / 18.0;
        let (v, d) = (c(u), (c(u + 0.05) - c(u)).normalize_or_zero());
        let b = d.y.atan2(d.x) + if j % 2 == 0 { 1.05 } else { -1.05 };
        (feuille(v.x, v.y, b, l * 0.3 * (1.05 - u), 2.8), hex(0x5F9A92), hex(0x3F6B7E))
    }));
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    // La poussière dans la lumière.
    semis(p, (0..30u32).map(|k| {
        let u = (des(k, 81) + t * (0.006 + 0.008 * des(k, 82))).fract();
        let (x, y) = (90.0 + 470.0 * des(k, 83) + 14.0 * (t * 0.3 + k as f32).sin(), 640.0 - 560.0 * u);
        let c = voile(0xFFFBE0, 0.7 * (u * PI).sin() * (0.6 + 0.4 * (t * 0.9 + k as f32 * 2.0).sin()));
        (ellipse(x, y, 1.3 + 1.2 * des(k, 84), 1.3 + 1.2 * des(k, 84), 0.0, 8), c, c)
    }));
    for (x, y, a, l) in [(-6.0f32, 806.0f32, 0.1f32, 118.0f32), (2.0, 812.0, 0.42, 56.0), (-4.0, 806.0, -0.04, 156.0), (654.0, 806.0, -0.08, 112.0), (646.0, 812.0, -0.42, 52.0), (652.0, 806.0, 0.03, 150.0)] {
        fougere(p, x, y, a, l, t);
    }
    for (x, s) in [(0.0f32, 1.0f32), (648.0, -1.0)] {
        p.plein(&lisse(&[(x - 20.0 * s, 770.0), (x + 14.0 * s, 776.0), (x + 40.0 * s, 788.0), (x + 74.0 * s, 793.0), (x + 96.0 * s, 812.0), (x - 20.0 * s, 820.0)]), hex(0x6A589E), hex(0x453874));
        p.ligne(&courbe(&[(x, 774.0), (x + 16.0 * s, 778.0), (x + 40.0 * s, 789.0), (x + 72.0 * s, 794.0)]), 2.0, voile(0xCDBBEC, 0.5));
    }
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

fn coco(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.2, 0.0);
    // La paille, qui tourne dans le jus ; l'ombrelle de papier.
    let q = p.plie(vec2(12.0, -78.0), 0.11 * onde(vie, 2.6, 0.0), 1.0, 1.0);
    let paille = courbe(&[(10.0, -76.0), (17.0, -104.0), (22.0, -126.0), (32.0, -138.0), (54.0, -145.0)]);
    membre(&q.trait_de(3.6), &paille, |_| 12.6, hex(0xFFFDF6), hex(0xFFFDF6));
    semis(&q, [1usize, 4, 7, 10, 14, 18, 21].into_iter().map(|i| {
        let (o, d) = (paille[i], (paille[i + 2] - paille[i]).normalize());
        let n = d.perp() * 4.5;
        (vec![o - n, o + d * 5.0 + n, o + d * 10.0 + n, o + d * 5.0 - n], hex(0xFB8F86), hex(0xE8656C))
    }));
    let o = p.plie(vec2(-14.0, -78.0), -0.36 + 0.03 * s, 1.0, 1.0);
    barre(&o.trait_de(3.0), (-14.0, -74.0), (-14.0, -138.0), 2.6, 0xF6D9AE, 0xE4B585);
    let bord = |u: f32| vec2(-14.0 + 37.0 * u, -112.0 + 7.0 * (1.0 - u * u) - 3.2 * ((u + 1.0) * 2.5 * PI).sin().abs());
    let toile: Vec<Vec2> = courbe(&[(-51.0, -112.0), (-40.0, -126.0), (-26.0, -134.0), (-14.0, -140.0), (-2.0, -134.0), (12.0, -126.0), (23.0, -112.0)]).into_iter().step_by(2).chain((1..30).map(|k| bord(1.0 - k as f32 / 15.0))).collect();
    o.trait_de(4.0).forme(&toile, hex(0x9FF0E4), hex(0x4DBFC4));
    let v = 0.09 * onde(vie, 4.4, 1.0);
    for k in [0.0f32, 2.0, 4.0] {
        let u = |j: f32| (-1.0 + 0.4 * (k + j) + if (k + j) % 5.0 == 0.0 { 0.0 } else { v }).clamp(-0.94, 0.94);
        let h = |u: f32, m: f32| vec2(-14.0 + 37.0 * u * m, -138.0 + (26.0 + 6.0 * (1.0 - u * u)) * m.powf(1.35 - 0.3 * u.abs()));
        o.plein(&[h(0.0, 0.0), h(u(0.0), 0.5), h(u(0.0), 0.84), h(u(0.5), 0.9), h(u(1.0), 0.84), h(u(1.0), 0.5)], hex(0xFFE3EC), hex(0xFBA9BE));
    }
    o.rond(-14.0, -141.0, 3.6, p.encre);
    // La noix, ses fibres, son bord blanc et le jus.
    p.forme(&lisse(&[(-41.0, -76.0), (-50.0, -48.0), (-42.0, -18.0), (-20.0, -1.0), (0.0, 1.0), (20.0, -1.0), (42.0, -18.0), (50.0, -48.0), (41.0, -76.0), (0.0, -86.0)]), hex(0xCB8B62), hex(0x7E4A3C));
    lueur(p, 26.0, -26.0, 24.0, 30.0, voile(0x5B2F36, 0.5));
    lueur(p, 0.0, -9.0, 34.0, 9.0, voile(0x5B2F36, 0.45));
    semis(p, (0..34u32).map(|k| {
        let (a, r) = (TAU * des(k, 91), 0.35 + 0.58 * des(k, 92));
        let (x, y) = (45.0 * r * a.cos(), -40.0 + 34.0 * r * a.sin());
        let c = if k % 3 == 0 { voile(0xF2C293, 0.75) } else { voile(0x5F3432, 0.5) };
        (brin((x, y), (x + 3.0 * (des(k, 93) - 0.5), y + 5.0 + 5.0 * des(k, 94)), 1.8), c, c)
    }));
    p.ligne(&courbe(&[(-42.0, -56.0), (-41.0, -40.0), (-35.0, -26.0)]), 4.6, voile(0xFFE3C2, 0.6));
    p.forme(&ellipse(0.0, -77.0, 42.0, 12.0, 0.0, 30), hex(0xFFFFFF), hex(0xF3E6DC));
    p.trait_de(2.6).forme(&ellipse(0.0, -76.0, 32.0, 7.6, 0.0, 26), hex(0xC9F1E4), hex(0xE9FBEF));
    p.plein(&ellipse(-13.0 + 2.0 * s, -76.6, 9.0, 1.8, 0.0, 12), voile(0xFFFFFF, 0.9), voile(0xFFFFFF, 0.9));
    // Une fleur au bord.
    let f = p.plie(vec2(33.0, -82.0), 0.2 + 0.1 * onde(vie, 3.0, 1.0), 1.0, 1.0);
    for k in 0..5 {
        let d = Vec2::from_angle(k as f32 * TAU / 5.0 - 0.4);
        f.trait_de(2.8).forme(&ellipse(33.0 + d.x * 9.4, -82.0 + d.y * 9.4, 8.6, 6.8, d.y.atan2(d.x), 14), hex(0xFFD3DE), hex(0xF77F9C));
    }
    f.trait_de(2.2).forme(&ellipse(33.0, -82.0, 4.6, 4.6, 0.0, 12), hex(0xFFF0A0), hex(0xF8C24E));
    // Les trois trous de la noix lui font une bouille.
    for x in [-26.0f32, 14.0] {
        p.plein(&ellipse(x, -36.0, 6.4, 4.2, 0.0, 12), voile(0xFF9C86, 0.75), voile(0xFF9C86, 0.75));
    }
    for x in [-17.0f32, 5.0] {
        p.plein(&ellipse(x, -46.0, 7.0, 7.8, 0.0, 16), voile(0xF2C293, 0.6), voile(0xF2C293, 0.25));
        oeil(p, x, -45.6, 5.0, vie, 3.9);
    }
    p.plein(&ellipse(-6.0, -31.0, 4.2 + 0.7 * s, 4.8 + 0.9 * s, 0.0, 14), p.encre, p.encre);
    p.plein(&ellipse(-6.0, -28.6, 2.6, 2.0, 0.0, 10), hex(0xF77F8C), hex(0xF77F8C));
    // Une goutte glisse sur le flanc.
    if let Some(t) = vie {
        let u = (t / 3.4).fract();
        let (x, y) = (-27.0 - 5.0 * (u * PI).sin(), -68.0 + 58.0 * u * u);
        let a = ((1.0 - u) * 5.0).min(u * 8.0).min(1.0);
        p.plein(&lisse(&[(x, y - 7.0), (x + 3.8, y), (x, y + 4.4), (x - 3.8, y)]), voile(0xFFFFFF, a), voile(0xA6EDE2, a));
    }
}

fn tricorne(p: &Plume, vie: Option<f32>) {
    // Son rocher, ses arapèdes.
    p.forme(&lisse(&[(-60.0, 0.0), (-68.0, -14.0), (-56.0, -30.0), (-22.0, -39.0), (26.0, -38.0), (58.0, -28.0), (68.0, -10.0), (60.0, 0.0), (0.0, 1.0)]), hex(0xDCCFEE), hex(0x9A87C2));
    p.plein(&poly(&[(-50.0, -27.0), (-20.0, -33.0), (-8.0, -20.0), (-34.0, -10.0), (-58.0, -14.0)]), voile(0xFFFFFF, 0.36), voile(0xFFFFFF, 0.12));
    p.plein(&poly(&[(26.0, -30.0), (54.0, -25.0), (63.0, -10.0), (54.0, -3.0), (18.0, -4.0), (12.0, -20.0)]), voile(0x5E4A96, 0.3), voile(0x5E4A96, 0.36));
    for (x, y, r) in [(38.0, -13.0, 6.4), (50.0, -9.0, 4.4), (-44.0, -8.0, 5.0)] {
        p.trait_de(2.2).forme(&poly(&[(x - r, y + r * 0.7), (x - r * 0.3, y - r * 0.7), (x + r * 0.3, y - r * 0.7), (x + r, y + r * 0.7)]), hex(0xFFF6EA), hex(0xE9C9C0));
    }
    let q = p.va(0.0, 8.0).plie(vec2(0.0, -44.0), 0.022 * onde(vie, 3.6, 0.0), 1.0, 1.0);
    let (r0, r1) = (0xEE7A78, 0x9A3450);
    // L'aile du fond, la calotte.
    q.forme(&lisse(&[(-72.0, -86.0), (-46.0, -98.0), (-8.0, -102.0), (40.0, -102.0), (72.0, -80.0), (30.0, -68.0), (-34.0, -62.0)]), hex(0x8E2F4C), hex(0x6D2440));
    q.forme(&lisse(&[(-26.0, -72.0), (-25.0, -100.0), (-12.0, -116.0), (10.0, -121.0), (30.0, -115.0), (42.0, -99.0), (44.0, -72.0), (8.0, -62.0)]), hex(r0), hex(r1));
    q.ligne(&courbe(&[(-16.0, -101.0), (-7.0, -111.0), (8.0, -115.0)]), 4.2, voile(0xFFFFFF, 0.55));
    // La plume part de la cocarde et se recourbe au-dessus de la calotte : son fil ondule, ses barbes suivent.
    let fil: Vec<Vec2> = courbe(&[(46.0, -78.0), (60.0, -94.0), (62.0, -113.0), (50.0, -128.0), (30.0, -136.0), (6.0, -137.0), (-18.0, -128.0)]).into_iter().enumerate().map(|(i, v)| {
        let u = i as f32 / 36.0;
        v + vec2(1.4, 3.2) * u * onde(vie, 2.6, -3.4 * u) * 1.3
    }).collect();
    let cote = |i: usize, s: f32| {
        let (u, d) = (i as f32 / 36.0, (fil[(i + 1).min(36)] - fil[i.saturating_sub(1)]).normalize());
        let l = 12.0 * (u * 4.0).min(1.0).powf(0.7) * (1.0 - u.powi(6)).max(0.0) * (0.72 + 0.28 * ((i % 6) as f32 / 6.0 * PI).sin().sqrt());
        fil[i] + d.perp() * s * l - d * 3.4
    };
    let plume: Vec<Vec2> = (0..=36).map(|i| cote(i, -1.0)).chain([fil[36] + (fil[36] - fil[34])]).chain((0..=36).rev().map(|i| cote(i, 1.0))).collect();
    creux(&q.trait_de(3.8), &plume, hex(0xD6FFF4), hex(0x58C6CC));
    semis(&q, (5..35usize).step_by(2).flat_map(|i| [-1.0f32, 1.0].map(|s| { let (a, b) = (fil[i], fil[i].lerp(cote(i, s), 0.8)); (brin((a.x, a.y), (b.x, b.y), 1.4), voile(0x2B8E9C, 0.5), voile(0x2B8E9C, 0.5)) })));
    q.ligne(&fil[..34], 2.4, WHITE);
    // Deux ailes relevées se rejoignent à la corne de devant ; un galon d'or les borde.
    for (bas, haut, a, b) in [
        ([(-42.0f32, -48.0f32), (-54.0, -55.0), (-66.0, -68.0), (-75.0, -88.0)], [(-75.0f32, -88.0f32), (-62.0, -92.0), (-48.0, -86.0), (-40.0, -76.0), (-36.0, -66.0)], 0xC94C5C, 0x7E2844),
        ([(75.0, -80.0), (56.0, -55.0), (18.0, -42.0), (-42.0, -48.0)], [(-36.0, -66.0), (-16.0, -84.0), (14.0, -92.0), (46.0, -91.0), (75.0, -80.0)], r0, r1),
    ] {
        let (bas, bord) = (courbe(&bas), courbe(&haut));
        q.forme(&if a == r0 { [&bord[..], &bas].concat() } else { [&bas[..], &bord].concat() }, hex(a), hex(b));
        membre(&q.trait_de(3.2), &bord, |_| 9.4, hex(0xFFE48C), hex(0xF3B04A));
        semis(&q, (1..12).map(|k| { let v = bord[k * 2]; (ellipse(v.x, v.y, 1.5, 1.5, 0.0, 8), hex(0xC47C34), hex(0xC47C34)) }));
    }
    q.ligne(&courbe(&[(-30.0, -50.0), (0.0, -47.0), (28.0, -51.0)]), 2.2, voile(0xFFC6B4, 0.6));
    canard(&q.va(12.0, -62.5).echelle(0.68), 0xFFF3C8, 0xF6B84E, 0x6D2440);
    // La cocarde.
    q.trait_de(3.2).forme(&bosses(48.0, -76.0, 11.0, 11.0, 9, 0.2, 0.0), hex(0xFFFDF6), hex(0xF1DCD4));
    q.trait_de(2.4).forme(&ellipse(48.0, -76.0, 5.4, 5.4, 0.0, 16), hex(0xFFE48C), hex(0xE99A42));
    q.rond(46.4, -77.8, 1.7, voile(0xFFFFFF, 0.9));
}

fn crochet(p: &Plume, vie: Option<f32>) {
    // Le coussin de velours, un pompon à chaque coin.
    p.forme(&bords(&[&[(-42.0, -35.0), (-20.0, -32.0), (0.0, -31.0), (20.0, -32.0), (42.0, -35.0)], &[(42.0, -35.0), (39.0, -20.0), (44.0, -4.0)], &[(44.0, -4.0), (20.0, 0.0), (0.0, 1.0), (-20.0, 0.0), (-44.0, -4.0)], &[(-44.0, -4.0), (-39.0, -20.0), (-42.0, -35.0)]]), hex(0x9FF0E8), hex(0x2E9AA8));
    p.plein(&lisse(&[(-34.0, -8.0), (0.0, -13.0), (34.0, -8.0), (20.0, -3.0), (-20.0, -3.0)]), voile(0x1F6F86, 0.35), voile(0x1F6F86, 0.2));
    p.ligne(&courbe(&[(-35.0, -28.0), (-31.0, -29.0), (-26.0, -28.0)]), 3.6, voile(0xFFFFFF, 0.8));
    for (x, y) in [(-34.0, -15.0), (34.0, -15.0)] {
        p.crayon(&courbe(&[(x - 6.0, y - 1.0), (x, y + 1.0), (x + 6.0, y - 1.0)]), 2.0);
    }
    for (x, y) in [(-42.0f32, -35.0f32), (42.0, -35.0), (-44.0, -5.0), (44.0, -5.0)] {
        p.trait_de(2.8).forme(&ellipse(x, y + 0.8 * onde(vie, 2.6, x), 5.0, 5.0, 0.0, 14), hex(0xFFF0A0), hex(0xE99A42));
    }
    // Le crochet : un seul fil d'acier, qui s'affine.
    let q = p.plie(vec2(0.0, -34.0), 0.03 * onde(vie, 3.8, 0.0), 1.0, 1.0);
    let fil = courbe(&[(0.0, -74.0), (2.0, -87.0), (16.0, -96.0), (28.0, -109.0), (28.0, -126.0), (14.0, -138.0), (-6.0, -138.0), (-20.0, -127.0), (-25.0, -110.0), (-20.0, -96.0)]);
    membre(&q, &fil, |k| 19.5 - 14.5 * k * k, hex(0x9FAED2), hex(0xF4F8FF));
    let bord = |d: f32| -> Vec<Vec2> { (8..50).step_by(2).map(|i| fil[i] + (fil[i + 1] - fil[i - 1]).normalize().perp() * d * (1.0 - 0.5 * (i as f32 / 54.0).powi(2))).collect() };
    q.ligne(&bord(3.4), 2.6, voile(0x6A78A8, 0.5));
    q.ligne(&bord(-2.8), 3.0, voile(0xFFFFFF, 0.95));
    // Un éclat court file sur le métal, et finit en étoile à la pointe.
    if let Some(t) = vie {
        let u = (t / 3.6).fract() * 2.6;
        if u < 1.0 {
            let i = 6 + (u * 42.0) as usize;
            q.ligne(&fil[i..i + 6], 6.0, voile(0xFFFFFF, (u * PI).sin()));
        }
        let e = (1.0 - (u - 1.1).abs() * 3.0).max(0.0);
        q.plein(&etoile(-21.0, -99.0, 17.0 * e, 0.2, 4, 0.3 * u), WHITE, hex(0xFFF7D0));
    }
    // La bague et la manchette de cuir, lacée.
    q.trait_de(4.0).forme(&lisse(&[(-17.0, -70.0), (-13.0, -80.0), (0.0, -84.0), (13.0, -80.0), (17.0, -70.0), (0.0, -66.0)]), hex(0xFFE48C), hex(0xE99A42));
    q.forme(&bords(&[&[(-20.0, -72.0), (-23.0, -52.0), (-27.0, -32.0)], &[(-27.0, -32.0), (-14.0, -26.0), (0.0, -24.5), (14.0, -26.0), (27.0, -32.0)], &[(27.0, -32.0), (23.0, -52.0), (20.0, -72.0)], &[(20.0, -72.0), (0.0, -67.0), (-20.0, -72.0)]]), hex(0xD98E62), hex(0x8E4C3E));
    q.plein(&poly(&[(8.0, -66.0), (18.0, -68.0), (24.0, -34.0), (10.0, -28.0)]), voile(0x5B2F36, 0.3), voile(0x5B2F36, 0.3));
    q.ligne(&poly(&[(-15.4, -62.0), (-19.0, -40.0)]), 3.6, voile(0xFFE3C2, 0.6));
    for (y, l) in [(-65.0f32, 20.4f32), (-32.0, 26.0)] {
        membre(&q.trait_de(2.8), &courbe(&[(-l, y - 1.0), (0.0, y + 5.0), (l, y - 1.0)]), |_| 7.4, hex(0xFFE48C), hex(0xF3B04A));
    }
    semis(&q, (0..3).flat_map(|k| { let y = -53.0 + 7.0 * k as f32; [(brin((-7.0, y), (7.0, y + 6.0), 2.2), hex(0xFFF3D8), hex(0xFFF3D8)), (brin((7.0, y), (-7.0, y + 6.0), 2.2), hex(0xFFF3D8), hex(0xFFF3D8))] }));
}

/// La souris du tonneau, son menton en (0, 0).
fn souris(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(3.6);
    for s in [-1.0f32, 1.0] {
        q.forme(&ellipse(15.0 * s, -33.0, 10.0, 10.5, 0.0, 18), hex(0xE6E0F2), hex(0xB5AAD2));
        q.plein(&ellipse(15.0 * s, -32.4, 5.6, 6.0, 0.0, 14), hex(0xFFC9D4), hex(0xF7A3B6));
    }
    q.forme(&lisse(&[(-20.0, -4.0), (-19.0, -22.0), (0.0, -34.0), (19.0, -22.0), (20.0, -4.0), (14.0, 22.0), (-14.0, 22.0)]), hex(0xEFEAF8), hex(0xBDB2D8));
    for s in [-1.0f32, 1.0] {
        q.plein(&ellipse(12.0 * s, -6.0, 4.4, 3.0, 0.0, 10), hex(0xFFB5C2), hex(0xFFB5C2));
        oeil(&q, 8.0 * s, -14.0, 3.6, vie, 2.3);
    }
    q.plein(&ellipse(0.0, -8.0, 3.4, 2.6, 0.0, 10), hex(0xF57F95), hex(0xF57F95));
    sourire(&q, 0.0, -4.0, 4.0, 2.2);
}

fn tonneau(p: &Plume, vie: Option<f32>) {
    const X: f32 = -8.0;
    let r = |y: f32| 43.0 + 12.0 * (1.0 - ((y + 74.0) / 66.0).powi(2));
    let arc = |y: f32, e: f32, a: f32, b: f32| -> Vec<Vec2> { (0..=12).map(|i| { let u = a + (b - a) * i as f32 / 12.0; vec2(X + r(y) * u.cos(), y + e * u.sin()) }).collect() };
    // La flaque de jus.
    p.plein(&lisse(&[(-6.0, 2.0), (16.0, -5.0), (48.0, -5.0), (64.0, 1.0), (50.0, 7.0), (18.0, 7.0)]), voile(0xF77F9C, 0.8), voile(0xF9A9BE, 0.8));
    // L'intérieur, le couvercle, et la souris qui le soulève.
    let m = geste(vie, 7.0, 4.4, 0.0).powf(0.6);
    p.forme(&ellipse(X, -140.0, 43.0, 11.0, 0.0, 26), hex(0x7E4A3C), hex(0x5F3432));
    let (y, h) = (-146.0 - 22.0 * m, 9.6 + 10.0 * m);
    p.forme(&ellipse(X, y + 4.0, 41.0, h, 0.0, 28), hex(0xC4865C), hex(0xA0654A));
    p.forme(&ellipse(X, y, 41.0, h, 0.0, 28), hex(0xFFDDAE), hex(0xE4AC78));
    p.crayon(&poly(&[(X - 35.0, y - 0.42 * h), (X + 35.0, y - 0.4 * h)]), 1.8);
    p.crayon(&poly(&[(X - 38.0, y + 0.31 * h), (X + 38.0, y + 0.33 * h)]), 1.8);
    p.trait_de(3.0).forme(&lisse(&[(X - 8.0, y - 2.0), (X - 7.0, y - 9.0), (X, y - 11.0), (X + 7.0, y - 9.0), (X + 8.0, y - 2.0), (X, y)]), hex(0xFFE48C), hex(0xE99A42));
    if m > 0.02 {
        souris(&p.va(X + 2.0 * onde(vie, 1.4, 0.0), -84.0 - 55.0 * m), vie);
    }
    // Les douelles.
    let corps: Vec<Vec2> = arc(-140.0, if muet(p) { -11.0 } else { 11.0 }, PI, 0.0).into_iter().chain((1..8).map(|k| { let y = -140.0 + 16.5 * k as f32; vec2(X + r(y), y) })).chain(arc(-8.0, 8.0, 0.0, PI)).chain((1..8).rev().map(|k| { let y = -140.0 + 16.5 * k as f32; vec2(X - r(y), y) })).collect();
    p.forme(&corps, hex(0xF0BE8A), hex(0xB4744E));
    let douelle = |a: f32| -> Vec<Vec2> { (0..=8).map(|k| { let y = -139.0 + 16.4 * k as f32; vec2(X + r(y) * a.sin(), y + (11.0 - 3.0 * k as f32 / 8.0) * a.cos()) }).collect() };
    for (a, b, c) in [(-1.5f32, -1.05f32, voile(0xFFE9C4, 0.35)), (-0.62, -0.2, voile(0xFFE9C4, 0.3)), (0.22, 0.6, voile(0x7E4A3C, 0.12)), (0.6, 1.0, voile(0x7E4A3C, 0.24)), (1.0, 1.5, voile(0x7E4A3C, 0.4))] {
        etoffe(p, &douelle(a), &douelle(b), c, c);
    }
    for a in [-1.05f32, -0.62, -0.2, 0.22, 0.6, 1.0] {
        p.crayon(&douelle(a), 2.0);
    }
    canard(&p.va(X - 3.0, -62.5).echelle(0.82), 0xFFEFD2, 0xF3C68E, 0x7E4A3C);
    // Les cercles de fer.
    for (y, h) in [(-128.0f32, 11.0f32), (-101.0, 10.0), (-38.0, 10.0), (-13.0, 11.0)] {
        let e = 10.6 + 3.0 * y / 140.0 * -1.0 - 2.0;
        let (a, b) = (arc(y - h * 0.5, e, PI + 0.02, -0.02), arc(y + h * 0.5, e, PI + 0.02, -0.02));
        let tour: Vec<Vec2> = a.iter().chain(b.iter().rev()).copied().collect();
        if !muet(p) {
            creux(&p.trait_de(3.0), &tour, hex(0xC9C6E4), hex(0x8580B2));
        }
        p.ligne(&a[2..5].iter().map(|v| *v + vec2(0.0, 3.6)).collect::<Vec<_>>(), 2.8, voile(0xFFFFFF, 0.75));
        semis(p, [2usize, 6, 10].into_iter().map(|i| { let v = a[i].lerp(b[i], 0.5); (ellipse(v.x, v.y, 1.9, 1.9, 0.0, 8), hex(0x5E5890), hex(0x5E5890)) }));
    }
    // Le robinet, la goutte, la chope.
    let q = p.trait_de(3.2);
    if let Some(t) = vie {
        let u = (t / 1.9).fract();
        let (y, g) = if u < 0.5 { (-38.0, u * 2.0) } else { (-38.0 + 100.0 * (u - 0.5) * (u - 0.5) * 1.3, 1.0) };
        p.plein(&lisse(&[(47.0, y - 5.0 * g), (47.0 + 3.6 * g, y + 1.0), (47.0, y + 4.6 * g), (47.0 - 3.6 * g, y + 1.0)]), hex(0xFDB4C4), hex(0xEE5F84));
    }
    membre(&q, &poly(&[(26.0, -52.0), (42.0, -52.0), (47.0, -49.0), (47.0, -40.0)]), |_| 11.0, hex(0xE99A42), hex(0xFFE48C));
    barre(&q, (37.0, -53.0), (37.0, -64.0), 3.0, 0xF3B04A, 0xFFE48C);
    barre(&q, (30.0, -65.0), (44.0, -65.0), 4.0, 0xF77F8C, 0xE8656C);
    membre(&q, &courbe(&[(56.0, -21.0), (64.0, -20.0), (64.0, -9.0), (55.0, -8.0)]), |_| 7.0, hex(0xA9F0EC), hex(0x5BC2C6));
    q.forme(&arrondi4(35.0, -27.0, 24.0, 27.0, [2.0, 2.0, 6.0, 6.0]), hex(0xA9F0EC), hex(0x3FA9B4));
    q.trait_de(2.4).forme(&ellipse(47.0, -27.0, 12.0, 3.4, 0.0, 16), hex(0xFFD3DE), hex(0xF77F9C));
    p.ligne(&poly(&[(40.0, -19.0), (40.0, -8.0)]), 2.6, voile(0xFFFFFF, 0.8));
}

fn carte(p: &Plume, vie: Option<f32>) {
    let q = p.plie(vec2(0.0, 0.0), -0.045 + 0.012 * onde(vie, 4.6, 0.0), 1.0, 1.0);
    // Le rouleau de droite avance sur la feuille, puis se déroule.
    let x1 = 74.0 - 25.0 * geste(vie, 7.5, 4.0, 0.0);
    let haut: Vec<Vec2> = (0..=12).map(|i| { let u = i as f32 / 12.0; vec2(-74.0 + (x1 + 74.0) * u, -122.0 + 4.0 * (u * 6.0).sin()) }).collect();
    let bas: Vec<Vec2> = (0..=12).map(|i| { let u = i as f32 / 12.0; vec2(-74.0 + (x1 + 74.0) * u, -14.0 + 4.0 * (u * 6.0 + 0.6).sin()) }).collect();
    let feuille: Vec<Vec2> = haut.iter().chain(bas.iter().rev()).copied().collect();
    q.forme(&feuille, hex(0xFFF6D8), hex(0xF3D6A2));
    // La mer au lavis, ses vagues ; l'île, son sable et ses monts.
    q.plein(&lisse(&[(-60.0, -106.0), (-20.0, -112.0), (30.0, -108.0), (52.0, -96.0), (54.0, -40.0), (30.0, -24.0), (-30.0, -24.0), (-60.0, -34.0)]), hex(0xC4EFE4), hex(0xA9E2DE));
    semis(&q, [(-50.0f32, -76.0f32), (-52.0, -60.0), (-14.0, -31.0), (-20.0, -104.0), (22.0, -103.0)].into_iter().flat_map(|(x, y)| [(brin((x - 5.0, y), (x, y - 3.0), 1.8), hex(0x5FB4BE), hex(0x5FB4BE)), (brin((x, y - 3.0), (x + 5.0, y), 1.8), hex(0x5FB4BE), hex(0x5FB4BE))]));
    let ile = |g: f32| -> Vec<Vec2> { lisse(&[(-32.0, -56.0), (-34.0, -76.0), (-14.0, -92.0), (10.0, -88.0), (30.0, -96.0), (48.0, -80.0), (46.0, -56.0), (28.0, -42.0), (4.0, -46.0), (-16.0, -40.0)]).into_iter().map(|v| vec2(7.0, -68.0) + (v - vec2(7.0, -68.0)) * g).collect() };
    q.trait_de(2.4).plein(&ile(1.12), hex(0xFFEBC0), hex(0xF6D49A));
    cercle(&q, &ile(1.12), 2.2);
    q.plein(&ile(0.86), hex(0xB9E3A4), hex(0x85C596));
    for (x, y, h) in [(4.0f32, -70.0f32, 21.0f32), (-8.0, -67.0, 15.0)] {
        q.trait_de(2.2).plein(&poly(&[(x - h * 0.62, y), (x, y - h), (x + h * 0.62, y)]), hex(0xD9C2EC), hex(0xA98FCB));
        q.crayon(&poly(&[(x - h * 0.62, y), (x, y - h), (x + h * 0.62, y)]), 2.0);
        q.plein(&poly(&[(x - h * 0.2, y - h * 0.68), (x, y - h + 1.4), (x + h * 0.2, y - h * 0.68), (x, y - h * 0.56)]), WHITE, WHITE);
    }
    // Un palmier, une rose des vents, un petit bateau, les anneaux d'un serpent de mer.
    for (x, g) in [(20.0f32, 1.0f32), (31.0, 0.8), (40.0, 0.55)] {
        q.ligne(&(0..=6).map(|i| { let a = PI + PI * i as f32 / 6.0; vec2(x + 5.0 * g * a.cos(), -29.0 + 7.0 * g * a.sin()) }).collect::<Vec<_>>(), 3.0 * g, hex(0x3FA58E));
    }
    q.crayon(&courbe(&[(-20.0, -50.0), (-18.0, -58.0), (-20.0, -65.0)]), 2.4);
    semis(&q, (0..5).map(|k| (self::feuille(-20.0, -65.0, -2.9 + 0.68 * k as f32, 10.0, 2.4), hex(0x4FA57E), hex(0x4FA57E))));
    q.plein(&etoile(-47.0, -95.0, 12.0, 0.3, 4, 0.0), hex(0xE8656C), hex(0xC2475C));
    q.plein(&etoile(-47.0, -95.0, 7.0, 0.3, 4, PI * 0.25), hex(0xB4744E), hex(0xB4744E));
    q.rond(-47.0, -95.0, 2.2, hex(0xFFF6D8));
    q.plein(&poly(&[(-58.0, -39.0), (-40.0, -39.0), (-44.0, -32.0), (-54.0, -32.0)]), hex(0xB4744E), hex(0x8A5340));
    q.plein(&poly(&[(-49.0, -57.0), (-49.0, -41.0), (-37.0, -41.0)]), hex(0xE8656C), hex(0xE8656C));
    // Les pointillés avancent vers la croix.
    let route = courbe(&[(-37.0, -46.0), (-28.0, -34.0), (-6.0, -36.0), (2.0, -54.0), (18.0, -58.0), (31.0, -66.0)]);
    let n = 9.0;
    semis(&q, (0..9).map(|k| {
        let u = (k as f32 + vie.map_or(0.0, |t| (t * 0.8).fract())) / n;
        let i = ((u * 29.0) as usize).min(28);
        let (a, d) = (route[i].lerp(route[i + 1], u * 29.0 - i as f32), (route[i + 1] - route[i]).normalize() * 3.6);
        let c = voile(0xD9434E, (u * 9.0).min((1.0 - u) * 9.0).min(1.0).max(if vie.is_none() { 1.0 } else { 0.0 }));
        (brin((a.x - d.x, a.y - d.y), (a.x + d.x, a.y + d.y), 3.4), c, c)
    }));
    let b = 1.0 + 0.14 * onde(vie, 1.6, 0.0);
    for s in [-1.0f32, 1.0] {
        let d = vec2(7.6, 7.6 * s) * b;
        let c = vec2(37.0, -73.0);
        q.ligne(&[c - d, c + d], 5.6, hex(0xD9434E));
    }
    // Les plis, une tache de thé, l'ombre des rouleaux.
    for x in [-26.0f32, 22.0] {
        q.ligne(&poly(&[(x, -120.0), (x + 1.0, -16.0)]), 1.8, voile(0xB4744E, 0.28));
    }
    q.plein(&poly(&[(x1 - 26.0, -120.0), (x1 - 8.0, -121.0), (x1 - 8.0, -13.0), (x1 - 26.0, -14.0)]), voile(0xA0654A, 0.16), voile(0xA0654A, 0.24));
    q.plein(&poly(&[(-66.0, -119.0), (-54.0, -118.0), (-54.0, -13.0), (-66.0, -12.0)]), voile(0xA0654A, 0.24), voile(0xA0654A, 0.16));
    // Les deux rouleaux, leurs spirales.
    for (x, s) in [(-75.0f32, 1.0f32), (x1, -1.0)] {
        let l = 11.5 + (74.0 - x1) * 0.12 * (s < 0.0) as i32 as f32;
        q.forme(&bords(&[&[(x - l, -130.0), (x - l, -8.0)], &[(x - l, -8.0), (x, -2.0), (x + l, -8.0)], &[(x + l, -8.0), (x + l, -130.0)]]), hex(0xFFF8DE), hex(0xF6D9A4));
        q.plein(&boite(x - l + 4.0, -121.0, 4.6, 108.0), voile(0xFFFFFF, 0.9), voile(0xFFFFFF, 0.6));
        q.plein(&boite(x + 1.0, -124.0, l - 3.0, 118.0), voile(0xD9945E, 0.22), voile(0xD9945E, 0.36));
        q.plein(&boite(x + l * 0.5, -124.0, l * 0.5 - 2.0, 116.0), voile(0xD9945E, 0.22), voile(0xD9945E, 0.36));
        q.trait_de(3.6).forme(&ellipse(x, -131.0, l, 6.4, 0.0, 20), hex(0xFFF6D8), hex(0xF0CC94));
        let tour: Vec<Vec2> = (0..=16).map(|i| { let a = i as f32 * 0.62; vec2(x, -131.0) + vec2(a.cos() * l * 0.66, a.sin() * 3.8) * (1.0 - i as f32 / 20.0) }).collect();
        q.crayon(&tour, 1.8);
    }
}

/// L'aile du perroquet, l'épaule à l'origine, la pointe en bas.
fn aile(p: &Plume) {
    p.forme(&lisse(&[(-12.0, 0.0), (-2.0, -12.0), (12.0, -8.0), (22.0, 14.0), (26.0, 40.0), (22.0, 68.0), (12.0, 62.0), (0.0, 48.0), (-10.0, 26.0)]), hex(0x6FD0E6), hex(0x3E74C4));
    for (y, l, c) in [(30.0f32, 22.0f32, 0x4F93D6u32), (18.0, 20.0, 0xFFD45E)] {
        p.plein(&lisse(&[(-8.0, 0.0), (18.0, 2.0), (l, y), (l - 6.0, y + 7.0), (l - 13.0, y), (l - 19.0, y + 5.0), (l - 27.0, y - 5.0)]), hex(c), mele(c, 0xF3953E, 0.25));
    }
    p.plein(&lisse(&[(-9.0, 1.0), (-1.0, -9.0), (11.0, -5.6), (17.0, 9.0), (9.0, 14.0), (1.0, 9.0), (-6.0, 12.0)]), hex(0xFFA08A), hex(0xEE6E68));
    for (x, y) in [(18.0, 48.0), (10.0, 44.0), (3.0, 36.0)] {
        p.crayon(&courbe(&[(x - 1.0, y - 10.0), (x + 1.0, y), (x + 3.0, y + 9.0)]), 2.0);
    }
}

fn perroquet(p: &Plume, vie: Option<f32>) {
    let q = p.plie(vec2(0.0, -226.0), 0.045 * onde(vie, 4.4, 0.0), 1.0, 1.0);
    let q4 = q.trait_de(3.8);
    // La corde, l'anneau de laiton.
    membre(&q4, &poly(&[(0.0, -224.0), (0.0, -188.0)]), |_| 10.0, hex(0xFFF3D8), hex(0xE6C9A2));
    semis(&q, (0..5).map(|k| { let y = -217.0 + 7.0 * k as f32; (brin((-3.0, y + 2.0), (3.0, y - 2.0), 1.8), hex(0xB98A6C), hex(0xB98A6C)) }));
    let o: Vec<Vec2> = ellipse(0.0, -123.0, 50.0, 64.0, 0.0, 44);
    let o: Vec<Vec2> = o.iter().chain(&o[..2]).copied().collect();
    q4.tige(&o, 7.0, hex(0xF6B84E));
    q.ligne(&o[24..32], 2.8, voile(0xFFFBE0, 0.95));
    q4.forme(&ellipse(0.0, -188.0, 9.0, 8.0, 0.0, 18), hex(0xFFE48C), hex(0xE99A42));
    // La longue queue, qui balance.
    let t = q4.plie(vec2(14.0, -70.0), 0.1 * onde(vie, 2.2, 0.8), 1.0, 1.0);
    for (x, y, a, b) in [(35.0f32, -12.0f32, 0x6FD0E6u32, 0x3E74C4u32), (12.0, -10.0, 0xFFE48C, 0xF6B84E), (24.0, -5.0, 0xFF9A84, 0xD94E5A)] {
        membre(&t, &courbe(&[(14.0, -82.0), (14.0 + (x - 14.0) * 0.45, -46.0), (x, y)]), |k| 13.0 + 3.0 * (k * PI).sin(), hex(a), hex(b));
    }
    // L'autre aile, puis le corps et la tête d'une seule pièce.
    let f = geste(vie, 5.4, 2.6, 0.0) * (0.72 + 0.28 * onde(vie, 0.62, 0.0));
    if f > 0.01 {
        aile(&q4.va(-14.0, -116.0).plie(Vec2::ZERO, 0.3 + 0.9 * f, -0.8, 0.9));
    }
    let c = 0.17 * geste(vie, 4.6, 1.8, 2.4) - 0.1 * geste(vie, 4.6, 1.2, 0.2);
    let (r0, r1) = (hex(0xFF9A84), hex(0xE8605E));
    let tete = |q: &Plume| q.plie(vec2(2.0, -126.0), c, 1.0, 1.0);
    for (k, d) in [(2.0f32, 0x6FD0E6u32), (1.0, 0xFFD45E), (0.0, 0xFF9A84)] {
        let h = tete(&q.trait_de(3.4)).plie(vec2(0.0, -168.0), 0.06 * onde(vie, 1.7, k), 1.0, 1.0);
        membre(&h, &courbe(&[(-2.0 + 5.0 * k, -164.0), (1.0 + 8.0 * k, -180.0 + 3.0 * k), (12.0 + 9.0 * k, -187.0 + 7.0 * k)]), |u| 13.0 - 5.0 * u, hex(d), hex(d));
    }
    soude(&q, |q| {
        q.forme(&lisse(&[(-24.0, -126.0), (-27.0, -100.0), (-20.0, -76.0), (0.0, -62.0), (20.0, -66.0), (32.0, -88.0), (30.0, -114.0), (20.0, -132.0), (-4.0, -140.0)]), r0, r1);
        tete(q).forme(&ellipse(-1.0, -146.0, 26.0, 25.0, 0.0, 30), r0, r0);
    });
    let h = tete(&q);
    q.plein(&lisse(&[(-23.0, -112.0), (-8.0, -118.0), (6.0, -104.0), (6.0, -80.0), (-4.0, -66.0), (-18.0, -77.0), (-24.0, -96.0)]), hex(0xFFE48C), hex(0xFFC070));
    semis(&q, [(-14.0f32, -100.0f32), (-3.0, -96.0), (-9.0, -86.0), (0.0, -80.0), (-13.0, -76.0)].into_iter().flat_map(|(x, y)| [(brin((x - 3.4, y - 2.0), (x, y + 1.4), 1.8), hex(0xE99A42), hex(0xE99A42)), (brin((x, y + 1.4), (x + 3.4, y - 2.0), 1.8), hex(0xE99A42), hex(0xE99A42))]));
    h.plein(&ellipse(5.0, -163.0, 9.0, 3.4, 0.3, 12), voile(0xFFFFFF, 0.55), voile(0xFFFFFF, 0.4));
    // La joue blanche, l'œil, le gros bec crochu.
    h.plein(&lisse(&[(-22.0, -158.0), (-8.0, -164.0), (5.0, -154.0), (5.0, -140.0), (-6.0, -131.0), (-20.0, -134.0)]), hex(0xFFFDF6), hex(0xF6E6E2));
    h.plein(&ellipse(-1.0, -137.0, 5.4, 3.6, 0.0, 12), hex(0xFFB0A6), hex(0xFFB0A6));
    oeil(&h, -7.0, -149.0, 5.6, vie, 3.7);
    let b = h.trait_de(3.8);
    b.forme(&lisse(&[(-24.0, -136.0), (-36.0, -134.0), (-38.0, -125.0), (-27.0, -121.0), (-17.0, -128.0)]), hex(0x7C6A8E), hex(0x574A72));
    b.forme(&lisse(&[(-18.0, -159.0), (-32.0, -161.0), (-45.0, -150.0), (-49.0, -134.0), (-45.0, -122.0), (-39.0, -134.0), (-28.0, -138.0), (-16.0, -138.0)]), hex(0xFFF0B8), hex(0xF3A94E));
    b.ligne(&courbe(&[(-26.0, -155.0), (-36.0, -151.0), (-42.0, -141.0)]), 3.0, voile(0xFFFFFF, 0.85));
    b.rond(-23.0, -152.0, 1.6, p.encre);
    // L'aile, les serres sur l'anneau.
    aile(&q4.va(16.0, -116.0).plie(Vec2::ZERO, -0.02 - 0.72 * f, 1.0, 1.0));
    for x in [-9.0f32, 10.0] {
        for d in [-5.0f32, 0.0, 5.0] {
            membre(&q.trait_de(2.4), &poly(&[(x + d, -64.0), (x + d * 1.1, -55.0)]), |_| 7.4, hex(0xFFD9A0), hex(0xE99A62));
        }
    }
}

fn requin(p: &Plume, vie: Option<f32>) {
    lueur(p, 0.0, 6.0, 104.0, 20.0, voile(0x2F86A8, 0.6));
    let s = onde(vie, 3.0, 0.0);
    let q = p.va(4.0 * onde(vie, 5.2, 0.0), 1.6 * onde(vie, 3.0, 1.4)).plie(vec2(-10.0, 0.0), 0.035 * s, 1.0 - 0.03 * (1.0 + onde(vie, 5.2, 1.57)) * vie.map_or(0.0, |_| 1.0), 1.0);
    let (c0, c1) = (hex(0xB9CDF0), hex(0x6F8CC6));
    let queue = |q: &Plume| q.plie(vec2(52.0, -26.0), 0.15 * onde(vie, 1.3, 0.0), 1.0, 1.0);
    // Les ailerons, le corps et la queue.
    q.forme(&lisse(&[(8.0, -74.0), (15.0, -101.0), (32.0, -120.0), (43.0, -119.0), (41.0, -95.0), (54.0, -54.0), (28.0, -58.0)]), hex(0x9DB5E4), hex(0x6F8CC6));
    soude(&q, |q| {
        let k = queue(q);
        k.forme(&lisse(&[(56.0, -40.0), (70.0, -58.0), (78.0, -84.0), (88.0, -88.0), (93.0, -64.0), (88.0, -40.0), (94.0, -14.0), (84.0, -8.0), (68.0, -16.0), (54.0, -18.0)]), c0, c1);
        q.forme(&lisse(&[(-94.0, -58.0), (-84.0, -78.0), (-58.0, -90.0), (-24.0, -90.0), (10.0, -78.0), (40.0, -56.0), (64.0, -40.0), (66.0, -18.0), (40.0, 2.0), (0.0, 6.0), (-44.0, 4.0), (-70.0, -12.0), (-84.0, -36.0)]), c0, c1);
    });
    q.ligne(&courbe(&[(56.0, -44.0), (62.0, -39.0), (66.0, -34.0)]), 3.0, voile(0xFFFFFF, 0.4));
    queue(&q).ligne(&courbe(&[(78.0, -74.0), (76.0, -58.0), (68.0, -46.0)]), 3.0, voile(0xFFFFFF, 0.55));
    // Le ventre blanc, la grande bouche pas très maligne, ses dents.
    q.plein(&lisse(&[(-90.0, -53.0), (-60.0, -48.0), (-34.0, -46.0), (-8.0, -30.0), (30.0, -12.0), (40.0, 0.0), (0.0, 3.6), (-44.0, 1.6), (-68.0, -13.0), (-82.0, -36.0)]), hex(0xFFFFFF), hex(0xDFE9F8));
    let g = 0.06 + 0.12 * geste(vie, 4.2, 2.0, 0.0);
    let m = q.plie(vec2(-60.0, -46.0), 0.0, 1.0, 0.92 + g);
    m.trait_de(3.4).forme(&lisse(&[(-86.0, -49.0), (-60.0, -43.0), (-34.0, -46.0), (-22.0, -53.0), (-24.0, -36.0), (-38.0, -20.0), (-58.0, -16.0), (-76.0, -28.0)]), hex(0x9A3450), hex(0x7A2A48));
    m.plein(&lisse(&[(-68.0, -23.0), (-52.0, -31.0), (-36.0, -25.0), (-44.0, -19.4), (-58.0, -18.0)]), hex(0xFFA9AE), hex(0xF3808E));
    let gencive = courbe(&[(-86.0, -49.0), (-60.0, -43.0), (-34.0, -46.0), (-22.0, -53.0)]);
    for k in 0..6 {
        let (a, b) = (gencive[1 + 3 * k - k / 5], gencive[3 + 3 * k - k / 5]);
        let v = a.lerp(b, 0.5) + vec2(0.0, [9.0, 9.0, 13.0, 9.0, 9.0, 8.0][k]);
        m.trait_de(1.8).forme(&[a, b, v], WHITE, hex(0xEEF2FC));
    }
    q.crayon(&courbe(&[(-26.0, -59.0), (-19.0, -54.0), (-18.0, -47.0)]), 3.2);
    q.plein(&ellipse(-14.0, -44.0, 7.0, 4.6, 0.0, 14), hex(0xFFB5C2), hex(0xFFB5C2));
    for x in [4.0f32, 13.0, 22.0] {
        q.crayon(&courbe(&[(x - 1.0, -52.0 + 0.4 * x), (x + 3.0, -43.0 + 0.4 * x), (x, -33.0 + 0.3 * x)]), 2.6);
    }
    // Les yeux, qui louchent un peu.
    for (x, y, r) in [(-76.0f32, -69.0f32, 9.0f32), (-50.0, -69.0, 11.0)] {
        q.trait_de(3.2).forme(&ellipse(x, y, r, r * 1.08, 0.0, 22), WHITE, hex(0xEEF2FC));
        oeil(&q, x + if r > 10.0 { -2.6 } else { 1.6 }, y + 1.4, r * 0.5, vie, 4.1);
    }
    // Le foulard à pois, son nœud qui flotte.
    if muet(p) {
        q.forme(&poly(&[(-22.0, -90.0), (-8.0, -118.0), (6.0, -106.0), (6.0, -88.0)]), WHITE, WHITE);
    }
    for (k, (x, y, l)) in [(-5.0f32, -119.0f32, 12.0f32), (3.0, -101.0, 11.0)].into_iter().enumerate() {
        let n = q.plie(vec2(-20.0, -96.0), 0.16 * onde(vie, 1.5, k as f32), 1.0, 1.0);
        membre(&n.trait_de(3.6), &courbe(&[(-22.0, -96.0), (-12.0, (y - 102.0) * 0.5), (x, y)]), |u| 9.0 + (l - 3.0) * u, hex(0xF07A78), hex(0xFB9A8A));
    }
    q.forme(&lisse(&[(-88.0, -78.0), (-76.0, -98.0), (-54.0, -108.0), (-32.0, -104.0), (-18.0, -92.0), (-26.0, -82.0), (-54.0, -86.0)]), hex(0xFF9A8A), hex(0xDE5560));
    q.trait_de(3.2).forme(&ellipse(-20.0, -94.0, 7.0, 7.4, 0.0, 16), hex(0xFB9A8A), hex(0xDE5560));
    for (x, y, r) in [(-74.0, -88.0, 3.2), (-62.0, -97.0, 3.4), (-52.0, -92.0, 2.8), (-46.0, -101.0, 3.0), (-37.0, -92.0, 3.4), (-31.0, -99.0, 2.6)] {
        q.rond(x, y, r, hex(0xFFF6EA));
    }
    // Le lagon le couvre jusqu'à la taille.
    let vague = |d: f32, a: f32| -> Vec<Vec2> { (0..=16).map(|i| { let u = i as f32 / 16.0; vec2(-88.0 + 184.0 * u, d + a * (u * PI).sin() + 1.6 * (u * 17.0 + vie.unwrap_or(0.0) * 2.0).sin()) }).collect() };
    etoffe(p, &vague(-4.0, -1.0), &vague(0.0, 11.0), voile(0x7FDDDC, 0.86), voile(0x66CFD6, 0.92));
    p.ligne(&vague(-4.0, -1.0), 3.0, voile(0xFFFFFF, 0.95));
    remous(p, vie, 2.0, 3.0, 88.0);
}

fn canon(p: &Plume, vie: Option<f32>) {
    let (u, vif) = vie.map_or((1.0, false), |t| ((t / 5.6).fract() * 5.6, true));
    // Il recule d'un rien quand la bulle part, puis revient.
    let r = if vif { 5.0 * (1.0 - (u - 1.0).clamp(0.0, 1.0)) * (u * 9.0).min(1.0) } else { 0.0 };
    let q = p.va(-r, 0.0);
    // L'affût en escalier, ses ferrures.
    let bois = [(-94.0, -18.0), (-94.0, -42.0), (-68.0, -42.0), (-68.0, -56.0), (-42.0, -56.0), (-42.0, -70.0), (34.0, -70.0), (46.0, -18.0)];
    q.forme(&poly(&bois), hex(0x86E0D8), hex(0x2F8FA2));
    q.plein(&poly(&[(-91.0, -30.0), (43.0, -30.0), (45.6, -20.4), (-91.0, -20.4)]), voile(0x1F5F7E, 0.25), voile(0x1F5F7E, 0.4));
    for (a, b) in [((-91.0, -38.4), (-70.0, -38.4)), ((-65.0, -52.4), (-44.0, -52.4)), ((-39.0, -66.4), (28.0, -66.4))] {
        q.ligne(&poly(&[a, b]), 2.6, voile(0xFFF3D8, 0.75));
    }
    q.crayon(&courbe(&[(-34.0, -46.0), (-10.0, -43.0), (22.0, -46.0)]), 2.0);
    q.crayon(&courbe(&[(-82.0, -33.0), (-64.0, -31.0), (-50.0, -34.0)]), 1.8);
    // Le fût de bronze, relevé : la culasse, les renforts, la gueule.
    let f = q.plie(vec2(-6.0, -78.0), -0.17 - 0.012 * r, 1.0, 1.0);
    f.forme(&ellipse(-99.0, -80.0, 9.0, 9.0, 0.0, 20), hex(0xFFD88A), hex(0xC47C3C));
    let demi = [(-93.0f32, 11.0f32), (-90.0, 22.0), (-80.0, 27.0), (-50.0, 27.0), (-18.0, 24.0), (30.0, 20.0), (72.0, 17.5), (82.0, 19.0), (90.0, 24.0), (101.0, 24.0)];
    let fut: Vec<(f32, f32)> = demi.iter().map(|&(x, h)| (x, -80.0 - h)).chain(demi.iter().rev().map(|&(x, h)| (x, -80.0 + h))).collect();
    f.forme(&lisse(&fut), hex(0xFFDC8E), hex(0xC26F3E));
    f.plein(&poly(&[(-84.0, -73.0), (-20.0, -70.0), (76.0, -73.0), (76.0, -65.0), (-18.0, -58.0), (-50.0, -55.0), (-80.0, -56.0)]), voile(0x8A4A34, 0.14), voile(0x8A4A34, 0.4));
    f.ligne(&courbe(&[(-78.0, -99.0), (-50.0, -100.0), (-18.0, -97.4), (28.0, -93.6), (68.0, -91.4)]), 5.0, voile(0xFFFFFF, 0.72));
    for (x, h) in [(-68.0f32, 29.0f32), (-22.0, 26.0), (46.0, 20.6)] {
        f.trait_de(3.2).forme(&arrondi(x - 5.0, -80.0 - h, 10.0, 2.0 * h, 4.0), hex(0xFFEBB0), hex(0xD08A46));
    }
    f.trait_de(3.8).forme(&ellipse(102.0, -80.0, 8.6, 23.0, 0.0, 26), hex(0xFFEBB0), hex(0xD08A46));
    f.plein(&ellipse(103.0, -80.0, 5.2, 15.4, 0.0, 20), hex(0x5F3432), hex(0x7E4A3C));
    membre(&f.trait_de(3.2), &courbe(&[(-2.0, -102.0), (2.0, -111.0), (14.0, -113.0), (26.0, -109.0), (28.0, -100.0)]), |_| 9.0, hex(0xFFDF98), hex(0xE09A50));
    canard(&f.va(-45.0, -79.0).echelle(0.7), 0xFFFBEA, 0xFFE9A6, 0x8A4A34);
    f.trait_de(3.0).forme(&ellipse(12.0, -74.0, 8.0, 8.0, 0.0, 18), hex(0xFFDF98), hex(0xB8703E));
    // La mèche ; elle crépite.
    membre(&f.trait_de(2.4), &courbe(&[(-76.0, -106.0), (-80.0, -116.0), (-90.0, -119.0), (-98.0, -114.0)]), |_| 6.6, hex(0xFFF3D8), hex(0xF3DBB8));
    if let Some(t) = vie {
        let s = 0.7 + 0.16 * (t * 5.0).sin() + 0.14 * (t * 8.3).sin();
        lueur(&f, -99.0, -114.0, 26.0, 26.0, voile(0xFFC45A, 0.7 * s));
        semis(&f, (0..6u32).map(|k| {
            let v = (t * 0.9 + k as f32 / 6.0).fract();
            let d = Vec2::from_angle(k as f32 * 2.4 + (t * 0.9 + k as f32 / 6.0).floor()) * 17.0 * v;
            (ellipse(-99.0 + d.x, -114.0 + d.y + 6.0 * v * v, 2.0 * (1.0 - v) + 0.4, 2.0 * (1.0 - v) + 0.4, 0.0, 8), hex(0xFFF0A0), hex(0xF8A24E))
        }));
        f.plein(&etoile(-99.0, -114.0, 13.0 * s, 0.36, 6, t * 0.6), hex(0xFFF7D0), hex(0xFFB64E));
        // Une grosse bulle de savon sort de la gueule, et des confettis.
        let v = ((u - 0.4) / 3.8).clamp(0.0, 1.0);
        let (x, y, g) = (98.0 + 20.0 * v + 3.0 * (t * 1.7).sin(), -98.0 - 58.0 * v, (4.0 + 12.0 * (v * 4.0).min(1.0)) * (v * 20.0).min(1.0));
        let a = ((1.0 - v) * 8.0).min(1.0);
        semis(p, (0..12u32).map(|k| {
            let w = ((u - 0.3 - 0.02 * k as f32) / 2.2).clamp(0.0, 1.0);
            let b = -0.75 + 0.9 * (des(k, 96) - 0.5);
            let d = Vec2::from_angle(b) * (24.0 + 34.0 * des(k, 97)) * (1.0 - (1.0 - w).powi(3)) + vec2(0.0, 40.0 * w * w);
            let o = if w > 0.0 { ((1.0 - w) * 3.0).min(1.0) } else { 0.0 };
            let c = [0xFF9A8A, 0xFFD45E, 0x7FE0D8, 0xF7A3D0][k as usize % 4];
            (ellipse(96.0 + d.x, -96.0 + d.y, 3.2, 1.4 + 1.4 * (t * 4.0 + k as f32).sin().abs(), t * 2.0 + k as f32, 8), voile(c, o), voile(c, o))
        }));
        p.plein(&ellipse(x, y, g, g, 0.0, 22), voile(0xD9FBF4, 0.55 * a), voile(0xF7C3E4, 0.5 * a));
        let c = ellipse(x, y, g, g, 0.0, 22);
        p.ligne(&c.iter().chain(&c[..1]).copied().collect::<Vec<_>>(), 1.8, voile(0xFFFFFF, 0.95 * a));
        p.plein(&ellipse(x - g * 0.36, y - g * 0.4, g * 0.28, g * 0.18, -0.7, 10), voile(0xFFFFFF, a), voile(0xFFFFFF, a));
    }
    // Les roues de bois, cerclées.
    for x in [-68.0f32, 20.0] {
        let w = q.va(x, -21.0).plie(Vec2::ZERO, -r / 21.0, 1.0, 1.0);
        w.forme(&ellipse(0.0, 0.0, 21.0, 21.0, 0.0, 30), hex(0xB3AEDA), hex(0x7570A6));
        w.trait_de(2.6).forme(&ellipse(0.0, 0.0, 14.6, 14.6, 0.0, 24), hex(0xF3C894), hex(0xB4744E));
        for k in 0..3 {
            let d = Vec2::from_angle(k as f32 * PI / 3.0 + 0.3) * 13.0;
            w.crayon(&[-d, d], 2.2);
        }
        w.trait_de(2.6).forme(&ellipse(0.0, 0.0, 5.4, 5.4, 0.0, 14), hex(0xFFE48C), hex(0xE99A42));
        w.ligne(&(0..6).map(|k| Vec2::from_angle(3.5 + 0.24 * k as f32) * 17.6).collect::<Vec<_>>(), 2.6, voile(0xFFFFFF, 0.7));
    }
    // Les boulets.
    for (x, y) in [(66.0f32, -14.0f32), (94.0, -14.0), (80.0, -37.0)] {
        p.trait_de(4.0).forme(&ellipse(x, y, 14.0, 14.0, 0.0, 24), hex(0x9C97C8), hex(0x4F4A7E));
        p.plein(&ellipse(x - 4.6, y - 5.6, 4.4, 2.8, -0.6, 10), voile(0xFFFFFF, 0.85), voile(0xFFFFFF, 0.6));
    }
}

/// Une perle, sans trait de plume : son bord est une ellipse plus grande.
fn perle(x: f32, y: f32, r: f32, encre: Color) -> [(Vec<Vec2>, Color, Color); 3] {
    [(ellipse(x, y, r + 2.0, r + 2.0, 0.0, 12), encre, encre), (ellipse(x, y, r, r, 0.0, 12), WHITE, hex(0xE6CFE6)), (ellipse(x - r * 0.3, y - r * 0.35, r * 0.34, r * 0.34, 0.0, 6), WHITE, WHITE)]
}

/// Une gemme taillée, sa table en haut.
fn gemme(p: &Plume, x: f32, y: f32, g: f32, a: f32, c: u32, d: u32) {
    let q = p.va(x, y).plie(Vec2::ZERO, a, 1.0, 1.0).trait_de(3.2);
    let v = |x: f32, y: f32| vec2(x, y) * g;
    q.forme(&[v(-0.62, -0.6), v(0.62, -0.6), v(1.0, -0.12), v(0.0, 0.95), v(-1.0, -0.12)], hex(c), hex(d));
    semis(&q, [(vec![v(-0.62, -0.54), v(-0.3, -0.12), v(-0.92, -0.12)], voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.45)), (vec![v(-0.3, -0.12), v(0.34, -0.12), v(0.0, 0.8)], voile(0xFFFFFF, 0.34), voile(0xFFFFFF, 0.1)), (vec![v(0.6, -0.54), v(0.92, -0.12), v(0.34, -0.12)], voile(0xFFFFFF, 0.3), voile(0xFFFFFF, 0.2)), (vec![v(0.34, -0.12), v(0.92, -0.12), v(0.04, 0.84)], voile(0x3E2F74, 0.16), voile(0x3E2F74, 0.24))]);
}

fn coffre(p: &Plume, vie: Option<f32>) {
    // Le couvercle bâille : le bois, son velours capitonné.
    let c = p.plie(vec2(0.0, -92.0), 0.0, 1.0, 1.0 - 0.12 * geste(vie, 6.0, 3.0, 0.0));
    c.forme(&bords(&[&[(-94.0, -84.0), (-103.0, -98.0), (-112.0, -120.0), (-105.0, -152.0), (-78.0, -177.0), (-40.0, -187.0), (0.0, -189.0), (40.0, -187.0), (78.0, -177.0), (105.0, -152.0), (112.0, -120.0), (103.0, -98.0), (94.0, -84.0)]]), hex(0xF0BE8A), hex(0xA8674A));
    c.trait_de(3.4).forme(&bords(&[&[(-86.0, -84.0), (-96.0, -116.0), (-89.0, -144.0), (-68.0, -163.0), (-36.0, -171.0), (0.0, -173.0), (36.0, -171.0), (68.0, -163.0), (89.0, -144.0), (96.0, -116.0), (86.0, -84.0)]]), hex(0xD9567A), hex(0x7E2C58));
    for (x0, x1) in [(-52.0f32, 0.0f32), (0.0, 52.0), (-92.0, -52.0), (52.0, 92.0)] {
        let m = (x0 + x1) * 0.5;
        c.ligne(&courbe(&[(x0, -146.0), (m, -128.0), (x1, -146.0)]), 2.2, voile(0x5F1F48, 0.6));
        c.ligne(&courbe(&[(x0, -146.0), (m, -163.0), (x1, -146.0)]), 2.2, voile(0xFFB5C8, 0.45));
    }
    semis(&c, [(-52.0f32, -146.0f32), (0.0, -146.0), (52.0, -146.0), (-26.0, -128.0), (26.0, -128.0), (-72.0, -130.0), (72.0, -130.0)].into_iter().map(|(x, y)| (ellipse(x, y, 3.6, 3.6, 0.0, 10), hex(0xFFF0A0), hex(0xE99A42))));
    for s in [-1.0f32, 1.0] {
        c.trait_de(3.2).forme(&poly(&[(74.0 * s, -180.0), (88.0 * s, -172.0), (80.0 * s, -156.0), (66.0 * s, -162.0)]), hex(0xFFE48C), hex(0xE99A42));
        c.trait_de(3.2).forme(&poly(&[(114.0 * s, -130.0), (113.0 * s, -114.0), (95.0 * s, -112.0), (96.0 * s, -127.0)]), hex(0xFFE48C), hex(0xE99A42));
    }
    c.ligne(&courbe(&[(-72.0, -172.0), (-40.0, -180.0), (0.0, -181.6), (30.0, -180.6)]), 3.0, voile(0xFFFFFF, 0.6));
    // Le tas d'or.
    let tas = [(-96.0f32, -84.0f32), (-90.0, -99.0), (-66.0, -108.0), (-38.0, -121.0), (-4.0, -127.0), (28.0, -121.0), (60.0, -110.0), (88.0, -99.0), (96.0, -84.0), (0.0, -76.0)];
    p.forme(&lisse(&tas), hex(0xFFE07A), hex(0xE08E3C));
    let or = |k: u32| { let u = (k as f32 * 0.381966).fract(); let x = -86.0 + 172.0 * u; (x, -84.0 - (1.0 - (x / 104.0).powi(2)) * 36.0 * (0.05 + 0.95 * (k as f32 + 0.5) / 46.0)) };
    semis(p, (0..46u32).rev().flat_map(|k| {
        let ((x, y), a) = (or(k), 0.7 * (des(k, 99) - 0.5));
        let r = 9.4;
        [(ellipse(x, y + 1.0, r + 1.6, r * 0.6 + 1.6, a, 12), hex(0xB4682E), hex(0xB4682E)), (ellipse(x, y, r, r * 0.58, a, 12), hex(0xFFF0A0), hex(0xF8BE4A)), (ellipse(x, y, r * 0.6, r * 0.32, a, 8), hex(0xF3B245), hex(0xFFDC78))]
    }));
    // La couronne, les gemmes.
    let k = p.va(-42.0, -112.0).plie(Vec2::ZERO, -0.22 + 0.02 * onde(vie, 3.0, 0.0), 1.0, 1.0);
    k.trait_de(3.8).forme(&poly(&[(-27.0, 0.0), (-32.0, -32.0), (-17.0, -18.0), (0.0, -40.0), (17.0, -18.0), (32.0, -32.0), (27.0, 0.0), (0.0, 5.0)]), hex(0xFFF0A0), hex(0xF0A040));
    k.ligne(&courbe(&[(-25.0, -5.0), (0.0, 0.0), (25.0, -5.0)]), 3.2, hex(0xC9762E));
    semis(&k, [(-32.0f32, -33.0f32), (0.0, -41.0), (32.0, -33.0)].into_iter().flat_map(|(x, y)| perle(x, y, 4.0, p.encre)));
    for (x, y, c, d) in [(-14.0f32, -8.0f32, 0x8FF0E0u32, 0x2FA3AC), (0.0, -11.0, 0xFF9AAC, 0xD93A5E), (14.0, -8.0, 0x8FF0E0, 0x2FA3AC)] {
        k.trait_de(2.0).forme(&ellipse(x, y, 4.2, 4.8, 0.0, 12), hex(c), hex(d));
    }
    gemme(p, 22.0, -124.0, 17.0, 0.16, 0xA6F6E6, 0x2FA3AC);
    gemme(p, 66.0, -110.0, 14.0, -0.3, 0xFFA3B4, 0xD93A5E);
    // La caisse, ses poignées, ses planches, ses ferrures.
    for s in [-1.0f32, 1.0] {
        membre(&p.trait_de(3.2), &courbe(&[(103.0 * s, -66.0), (111.0 * s, -64.0), (113.4 * s, -52.0), (110.0 * s, -41.0), (103.0 * s, -39.0)]), |_| 8.6, hex(0xFFE48C), hex(0xE0923E));
    }
    p.forme(&arrondi4(-106.0, -87.0, 212.0, 87.0, [4.0, 4.0, 10.0, 10.0]), hex(0xE3A874), hex(0x985842));
    p.plein(&boite(-103.0, -84.0, 206.0, 13.0), voile(0x7E4A3C, 0.4), voile(0x7E4A3C, 0.0));
    for y in [-59.0f32, -31.0] {
        p.crayon(&poly(&[(-103.0, y), (103.0, y)]), 2.4);
        p.ligne(&poly(&[(-100.0, y + 3.4), (100.0, y + 3.4)]), 1.6, voile(0xFFE9C4, 0.45));
    }
    semis(p, (0..14u32).map(|k| { let (x, y) = (-88.0 + 160.0 * des(k, 101), -76.0 + 28.0 * (k % 3) as f32 + 9.0 * des(k, 102)); (brin((x, y), (x + 8.0 + 14.0 * des(k, 103), y + 1.0), 1.7), voile(0x7E4A3C, 0.4), voile(0x7E4A3C, 0.4)) }));
    membre(&p.trait_de(3.4), &poly(&[(-109.0, -86.0), (109.0, -86.0)]), |_| 12.0, hex(0xFFE48C), hex(0xF3B04A));
    for x in [-62.0f32, 62.0] {
        p.trait_de(3.2).forme(&boite(x - 8.0, -80.0, 16.0, 79.0), hex(0xFFE48C), hex(0xE0923E));
        semis(p, [-70.0f32, -45.0, -14.0].into_iter().flat_map(|y| [(ellipse(x, y + 0.6, 3.4, 3.4, 0.0, 10), hex(0xB4682E), hex(0xB4682E)), (ellipse(x - 0.4, y - 0.4, 2.2, 2.2, 0.0, 8), hex(0xFFF7D0), hex(0xFFF7D0))]));
    }
    for s in [-1.0f32, 1.0] {
        p.trait_de(3.2).forme(&bords(&[&[(107.0 * s, -30.0), (90.0 * s, -28.0), (80.0 * s, -14.0), (78.0 * s, 0.0)], &[(78.0 * s, 0.0), (99.0 * s, 0.0), (106.0 * s, -6.0)]]), hex(0xFFE48C), hex(0xE0923E));
    }
    // La serrure, le collier qui déborde, les pièces tombées.
    p.trait_de(3.6).forme(&lisse(&[(-19.0, -92.0), (0.0, -95.0), (19.0, -92.0), (21.0, -66.0), (13.0, -48.0), (0.0, -40.0), (-13.0, -48.0), (-21.0, -66.0)]), hex(0xFFF0A0), hex(0xE99A42));
    p.plein(&ellipse(0.0, -70.0, 5.6, 5.6, 0.0, 14), p.encre, p.encre);
    p.plein(&poly(&[(-2.6, -68.0), (2.6, -68.0), (4.4, -54.0), (-4.4, -54.0)]), p.encre, p.encre);
    p.ligne(&courbe(&[(-13.0, -86.0), (-14.6, -70.0), (-10.0, -56.0)]), 2.6, voile(0xFFFFFF, 0.8));
    let fil = courbe(&[(28.0, -98.0), (32.0, -78.0), (45.0, -60.0), (62.0, -54.0), (78.0, -62.0), (87.0, -80.0), (86.0, -98.0)]);
    semis(p, (0..12).flat_map(|k| { let v = fil[k * 3 + 1]; perle(v.x, v.y, 4.5, p.encre) }));
    for (x, y, a) in [(-106.0f32, -5.0f32, 0.0f32), (-88.0, -3.0, 0.1), (105.0, -5.0, 0.0)] {
        p.trait_de(2.8).forme(&ellipse(x, y, 11.0, 5.4, a, 18), hex(0xFFF0A0), hex(0xF3B04A));
        p.plein(&ellipse(x, y, 6.4, 2.6, a, 12), hex(0xF3B245), hex(0xFFDC78));
    }
    // Les pièces brillent tour à tour.
    for (k, (x, y)) in [(-72.0f32, -100.0f32), (2.0, -106.0), (48.0, -98.0), (-20.0, -94.0), (84.0, -92.0)].into_iter().enumerate() {
        let e = geste(vie, 4.0, 1.2, k as f32 * 0.8);
        p.plein(&etoile(x, y, 13.0 * e, 0.2, 4, 0.2), WHITE, hex(0xFFF7D0));
    }
}

fn galion(p: &Plume, vie: Option<f32>) {
    lueur(p, 0.0, 4.0, 140.0, 26.0, voile(0x7E5A6E, 0.6));
    let r = onde(vie, 4.8, 0.0);
    let q = p.va(0.0, 2.0 * onde(vie, 4.8, 1.2)).plie(vec2(0.0, -6.0), 0.022 * r, 1.0, 1.0);
    let (q4, q3) = (q.trait_de(4.0), q.trait_de(3.0));
    // Les haubans et les étais, les trois mâts, le beaupré.
    let filin = |x: f32, y: f32, u: f32, v: f32| (brin((x, y), (u, v), 1.7), hex(0x8A6A66), hex(0x8A6A66));
    semis(&q, [filin(-10.0, -270.0, 62.0, -226.0), filin(62.0, -226.0, 146.0, -128.0), filin(-10.0, -270.0, -88.0, -204.0), filin(-88.0, -204.0, -134.0, -118.0), filin(-10.0, -236.0, -58.0, -92.0), filin(-10.0, -236.0, 40.0, -64.0), filin(62.0, -200.0, 98.0, -92.0), filin(62.0, -200.0, 34.0, -64.0)]);
    barre(&q4, (100.0, -88.0), (145.0, -127.0), 5.0, 0xB4744E, 0xF0BE8A);
    for (x, a, b) in [(-88.0, -108.0, -214.0), (-10.0, -66.0, -296.0), (62.0, -84.0, -242.0)] {
        barre(&q4, (x, a), (x, b), 5.6, 0xB4744E, 0xF0BE8A);
    }
    // Le pavillon de l'équipage, deux flammes.
    let onde_l = |u: f32| 5.0 * u * (vie.map_or(1.2, |t| t * 3.6) - u * 5.0).sin();
    let bord = |y: f32| -> Vec<Vec2> { (0..=8).map(|i| { let u = i as f32 / 8.0; vec2(-7.0 + 50.0 * u, y + onde_l(u)) }).collect() };
    let pav: Vec<Vec2> = bord(-300.0).into_iter().chain(bord(-267.0).into_iter().rev()).collect();
    q4.forme(&pav, hex(0x8C7CC6), hex(0x4F4288));
    canard(&q.va(18.0, -283.0 + onde_l(0.5)).echelle(0.62), 0xFFFDF6, 0xFFD978, 0x4F4288);
    for (x, y) in [(-88.0f32, -216.0f32), (62.0, -244.0)] {
        q3.forme(&[vec2(x + 2.0, y - 1.0), vec2(x + 16.0, y + 3.0 + onde_l(0.4)), vec2(x + 32.0, y + 6.0 + onde_l(0.9)), vec2(x + 16.0, y + 9.0 + onde_l(0.4)), vec2(x + 2.0, y + 12.0)], hex(0xFF9A8A), hex(0xDE5560));
    }
    // Une voile carrée : (x0, x1) en haut, (x2, x3) en bas, le vent dans le creux ; ses laizes, sa vergue.
    let g = 1.0 + 0.22 * onde(vie, 3.2, 0.0);
    let voilure = |x: [f32; 4], y0: f32, y1: f32, v: f32, raye: u32| {
        let v = v * (g + 0.05 * onde(vie, 1.7, x[0]));
        let s = |a: f32, b: f32| { let k = v * (b * PI).sin() * (0.62 + 0.38 * a); vec2((x[0] + (x[1] - x[0]) * a) * (1.0 - b) + (x[2] + (x[3] - x[2]) * a) * b + k, y0 + (y1 - y0) * b - (a * PI).sin() * v * 0.6 * b * b) };
        let col = |a: f32| -> Vec<Vec2> { (0..=6).map(|i| s(a, i as f32 / 6.0)).collect() };
        let tour: Vec<Vec2> = [s(0.0, 0.0)].into_iter().chain(col(1.0)).chain((1..6).map(|i| s(1.0 - i as f32 / 6.0, 1.0))).chain(col(0.0).into_iter().skip(1).rev()).collect();
        q4.forme(&tour, hex(0xFFFDF4), hex(0xF6DDC8));
        if raye != 0 {
            for k in 0..3 {
                let a = 0.04 + 0.36 * k as f32;
                etoffe(&q, &col(a), &col(a + 0.2), hex(raye), mele(raye, 0xC2475C, 0.2));
            }
        }
        etoffe(&q, &col(0.72), &col(0.97), voile(0xB98FA8, 0.0), voile(0xB98FA8, 0.42));
        q.ligne(&col(0.09)[1..5], 2.8, voile(0xFFFFFF, 0.8));
        barre(&q3, (x[0] - 5.0, y0), (x[1] + 5.0, y0), 4.0, 0xF0BE8A, 0xB4744E);
    };
    voilure([-116.0, -66.0, -122.0, -66.0], -168.0, -120.0, 9.0, 0xF8988E);
    voilure([-109.0, -70.0, -113.0, -68.0], -205.0, -172.0, 7.0, 0);
    let foc = lisse(&[(68.0, -214.0), (84.0, -196.0), (112.0, -164.0), (141.0, -127.0), (118.0, -112.0), (100.0, -104.0), (96.0, -140.0), (84.0, -180.0)]);
    q4.forme(&foc, hex(0xFFFDF4), hex(0xF6CDBE));
    voilure([40.0, 88.0, 38.0, 94.0], -158.0, -98.0, 11.0, 0xF8988E);
    voilure([44.0, 82.0, 42.0, 86.0], -212.0, -166.0, 9.0, 0);
    voilure([-46.0, 26.0, -52.0, 30.0], -164.0, -84.0, 14.0, 0);
    canard(&q.va(-6.0 + 13.0 * g, -126.0).echelle(1.08), 0xF3A04E, 0xDE5560, 0x5F3432);
    voilure([-36.0, 17.0, -42.0, 22.0], -234.0, -172.0, 12.0, 0xF8988E);
    q3.forme(&poly(&[(-24.0, -256.0), (4.0, -256.0), (0.0, -242.0), (-20.0, -242.0)]), hex(0xF0BE8A), hex(0xB4744E));
    // La figure de proue : un canard doré ; la coque en gradins.
    let f = q3.va(118.0, -74.0);
    f.forme(&lisse(&[(-10.0, -8.0), (4.0, -12.0), (12.0, -4.0), (8.0, 10.0), (-6.0, 22.0), (-16.0, 14.0)]), hex(0xFFE48C), hex(0xE99A42));
    f.forme(&poly(&[(14.0, -22.0), (26.0, -17.0), (24.0, -12.0), (13.0, -13.0)]), hex(0xFFB67E), hex(0xEE7C58));
    f.forme(&ellipse(8.0, -18.0, 9.0, 8.6, 0.0, 18), hex(0xFFF0A0), hex(0xF6B84E));
    f.rond(10.4, -19.6, 1.9, p.encre);
    let coque = bords(&[&[(-138.0, -122.0), (-108.0, -117.0), (-76.0, -114.0)], &[(-74.0, -92.0), (-52.0, -88.0), (-30.0, -85.0)], &[(-28.0, -66.0), (8.0, -62.0), (44.0, -64.0)], &[(46.0, -84.0), (76.0, -88.0), (108.0, -96.0)], &[(108.0, -96.0), (114.0, -76.0), (112.0, -46.0), (100.0, -18.0), (82.0, 3.0)], &[(82.0, 3.0), (0.0, 7.0), (-88.0, 3.0)], &[(-88.0, 3.0), (-108.0, -24.0), (-122.0, -62.0), (-138.0, -122.0)]]);
    creux(&q, &coque, hex(0xE8AE7A), hex(0x8E4C3E));
    // Une virure va de l'étrave à la poupe, à la hauteur `y` du milieu.
    let vir = |y: f32| -> Vec<Vec2> { (0..=16).map(|i| {
        let u = i as f32 / 16.0;
        let h = y - 17.0 * (2.0 * u - 1.0).powi(2) * (0.35 + y / -60.0 * 0.65);
        let (a, b) = (-119.5 + 30.0 * ((h + 62.0) / 65.0).clamp(-0.4, 1.0), 111.5 - 24.0 * ((h + 46.0) / 49.0).clamp(0.0, 1.0).powf(1.5));
        vec2(a + (b - a) * u, h)
    }).collect() };
    etoffe(&q, &vir(-49.0), &vir(-26.0), hex(0x7FDDD6), hex(0x3FA9B4));
    etoffe(&q, &vir(-12.0), &vir(-1.0), voile(0x5F2F3A, 0.25), voile(0x5F2F3A, 0.55));
    q.crayon(&vir(-12.0), 1.8);
    for y in [-50.0, -25.0] {
        q.crayon(&vir(y), 5.6);
        q.ligne(&vir(y), 3.0, hex(0xFFD978));
    }
    for (a, b) in [((-138.0, -122.0), (-76.0, -114.0)), ((-74.0, -92.0), (-30.0, -85.0)), ((-28.0, -66.0), (44.0, -64.0)), ((46.0, -84.0), (108.0, -96.0))] {
        membre(&q3, &poly(&[a, b]), |_| 8.0, hex(0xFFE48C), hex(0xF3B04A));
    }
    // Les sabords, volets levés, une petite gueule de bronze dans chacun.
    for (k, x) in [-72.0f32, -40.0, -8.0, 24.0, 56.0].into_iter().enumerate() {
        let y = -46.0 - 13.0 * ((x + 4.0) / 116.0).powi(2);
        q.trait_de(2.6).forme(&boite(x - 7.0, y + 2.0, 14.0, 13.0), hex(0x7E2C4C), hex(0x5F2F3A));
        let s = 1.6 * geste(vie, 5.0, 0.9, k as f32 * 0.5);
        q.trait_de(2.2).forme(&ellipse(x + s, y + 9.4, 4.4, 4.4, 0.0, 12), hex(0xFFDF98), hex(0xC47C3C));
        q.trait_de(2.4).forme(&poly(&[(x - 8.0, y + 2.0), (x - 9.4, y - 6.0), (x + 9.4, y - 6.0), (x + 8.0, y + 2.0)]), hex(0xFF9A8A), hex(0xDE5560));
    }
    semis(&q, [-72.0f32, -40.0, -8.0, 24.0, 56.0].into_iter().enumerate().map(|(k, x)| (ellipse(x + 0.4 + 1.6 * geste(vie, 5.0, 0.9, k as f32 * 0.5), -36.4 - 13.0 * ((x + 4.0) / 116.0).powi(2), 1.9, 1.9, 0.0, 8), p.encre, p.encre)));
    // Le château arrière : ses fenêtres allumées, sa lanterne.
    for (x, y) in [(-121.0f32, -104.0f32), (-104.0, -102.0), (-87.0, -100.0)] {
        q.trait_de(2.4).forme(&arrondi4(x - 5.4, y, 10.8, 17.0, [5.4, 5.4, 1.0, 1.0]), hex(0xFFF3B0), hex(0xF8B24E));
    }
    semis(&q, [(-121.0f32, -104.0f32), (-104.0, -102.0), (-87.0, -100.0)].into_iter().map(|(x, y)| (brin((x, y + 1.0), (x, y + 16.0), 1.5), p.encre, p.encre)));
    q.ligne(&poly(&[(-122.0, -79.0), (-78.0, -74.0)]), 3.0, hex(0xFFD978));
    semis(&q, (0..5).map(|k| { let x = -118.0 + 9.4 * k as f32; (ellipse(x, -73.0 + 0.11 * (x + 118.0), 3.0, 3.0, 0.0, 8), hex(0xFFE48C), hex(0xE99A42)) }));
    q.ligne(&courbe(&[(62.0, -76.0), (74.0, -72.0), (86.0, -78.0), (94.0, -86.0), (99.0, -78.0), (92.0, -73.0)]), 2.8, hex(0xFFD978));
    lueur(&q, -137.0, -142.0, 30.0, 30.0, voile(0xFFE08A, 0.55 + 0.2 * onde(vie, 2.0, 0.0)));
    barre(&q3, (-134.0, -122.0), (-137.0, -132.0), 3.0, 0xE99A42, 0xFFE48C);
    q3.forme(&lisse(&[(-142.0, -133.0), (-145.0, -146.0), (-137.0, -152.0), (-129.0, -146.0), (-132.0, -133.0)]), hex(0xFFFBE0), hex(0xFFC45A));
    q3.forme(&poly(&[(-146.0, -148.0), (-137.0, -158.0), (-128.0, -148.0)]), hex(0xFFE48C), hex(0xE99A42));
    remous(p, vie, -2.0, 4.0, 100.0);
}
