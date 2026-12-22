//! « Le Port » : les bateaux rentrent au petit matin, dans la brume. La surprise : un paquebot tout éclairé passe à
//! l'horizon.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Le Port",
    objets: [
        Objet { nom: "La cloche de quai", pluriel: false, l: 140.0, h: 206.0, x: 88.0, y: 786.0, g: 1.0, pose: Pose::Sol, numero: (24.0, -112.0), dessin: cloche },
        Objet { nom: "La barre à roue", pluriel: false, l: 150.0, h: 170.0, x: 444.0, y: 788.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -98.0), dessin: roue },
        Objet { nom: "Le casier à homard", pluriel: false, l: 186.0, h: 128.0, x: 262.0, y: 788.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -52.0), dessin: casier },
        Objet { nom: "Le canot à rames", pluriel: false, l: 220.0, h: 104.0, x: 132.0, y: 561.0, g: 1.0, pose: Pose::Air, numero: (0.0, -30.0), dessin: canot },
        Objet { nom: "Le pélican", pluriel: false, l: 150.0, h: 190.0, x: 431.0, y: 612.0, g: 1.0, pose: Pose::Sol, numero: (10.0, -92.0), dessin: pelican },
        Objet { nom: "La loutre", pluriel: false, l: 170.0, h: 80.0, x: 250.0, y: 652.0, g: 1.0, pose: Pose::Air, numero: (0.0, -30.0), dessin: loutre },
        Objet { nom: "Le scaphandre", pluriel: false, l: 134.0, h: 240.0, x: 574.0, y: 692.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -100.0), dessin: scaphandre },
        Objet { nom: "Le phare", pluriel: false, l: 140.0, h: 288.0, x: 80.0, y: 318.0, g: 1.0, pose: Pose::Air, numero: (-8.0, -112.0), dessin: phare },
        Objet { nom: "La grue", pluriel: false, l: 216.0, h: 380.0, x: 528.0, y: 416.0, g: 1.0, pose: Pose::Sol, numero: (26.0, -179.0), dessin: grue },
        Objet { nom: "Le chalutier", pluriel: false, l: 290.0, h: 236.0, x: 231.0, y: 446.0, g: 1.0, pose: Pose::Air, numero: (0.0, -40.0), dessin: chalutier },
    ],
    ordre: [7, 8, 9, 3, 4, 5, 6, 0, 1, 2],
    vide: [(0xEDE7E9, 0x6C6F8C), (0xE4EFF5, 0x4F789A)],
    encre: 0x2F3F58,
    ombre: (0x4E5878, 0.26),
    decor,
    devant,
};

// ---------------------------------------------------------------------------------------------------
// Quelques outils de plus
// ---------------------------------------------------------------------------------------------------

/// Un contour sans ses points presque alignés : l'écart ne se voit pas, et le téléphone dessine deux fois moins.
fn epure(q: Vec<Vec2>) -> Vec<Vec2> {
    let mut g = vec![0];
    for i in 1..q.len().saturating_sub(1) {
        let r = g[g.len() - 1];
        let d = (q[i + 1] - q[r]).normalize_or_zero();
        if d.dot(q[i] - q[r]) < 0.0 || (r + 1..=i).any(|j| d.perp_dot(q[j] - q[r]).abs() > 0.16) {
            g.push(i);
        }
    }
    g.push(q.len() - 1);
    g.into_iter().map(|i| q[i]).collect()
}

/// La courbe fermée du crayon, épurée.
fn lisse(p: &[(f32, f32)]) -> Vec<Vec2> {
    epure(crate::plume::lisse(p))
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

/// Vrai pour la silhouette et ses tirets, qui n'ont pas besoin des petites pièces.
fn muet(p: &Plume) -> bool {
    !matches!(p.mode, Mode::Peint(_))
}

/// Bouche un petit jour de la silhouette, qui n'y ferait que des miettes de tirets.
fn comble(p: &Plume, pts: &[(f32, f32)]) {
    if muet(p) {
        p.forme(&poly(pts), WHITE, WHITE);
    }
}

/// Un trait droit, à semer.
fn brin(a: (f32, f32), b: (f32, f32), ep: f32) -> Vec<Vec2> {
    let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1));
    let n = (b - a).normalize_or_zero().perp() * ep * 0.5;
    vec![a + n, b + n, b - n, a - n]
}

fn boite(x: f32, y: f32, l: f32, h: f32) -> Vec<Vec2> {
    poly(&[(x, y), (x + l, y), (x + l, y + h), (x, y + h)])
}

/// Un contour aux coins francs : des courbes mises bout à bout.
fn bords(c: &[&[(f32, f32)]]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = c.iter().flat_map(|c| epure(courbe(c))).collect();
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

/// Des tours de cordage serrés.
fn tours(p: &Plume, x: f32, y: f32, l: f32, n: usize) {
    for k in 0..n {
        let y = y + 8.0 * k as f32;
        membre(&p.trait_de(2.8), &poly(&[(x - l, y - 1.0), (x - l * 0.4, y + 1.6), (x + l * 0.4, y + 2.0), (x + l, y)]), |_| 7.6, hex(0xFFF3D8), hex(0xE6C9A2));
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

/// Une nappe de brume autour de la hauteur `y`, qui glisse et s'effiloche ; elle s'éteint vers le haut et vers le bas.
fn brume(p: &Plume, y: f32, h: f32, a: f32, c: u32, t: f32, sel: f32) {
    const N: u16 = 26;
    let mut vertices = Vec::with_capacity(3 * N as usize + 3);
    for i in 0..=N {
        let x = i as f32 / N as f32 * L;
        let u = x * 0.0105 + sel - t * 0.05;
        let d = (0.52 + 0.34 * u.sin() + 0.2 * (u * 2.3 + sel).sin()).clamp(0.0, 1.0);
        let m = y + 7.0 * (u * 1.7 + 1.0).sin();
        for (y, a) in [(m - h * (0.5 + 0.5 * d), 0.0), (m, a * d), (m + h * 0.62, 0.0)] {
            let q = p.p(x, y);
            vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, voile(c, a)));
        }
    }
    let indices = (0..N).flat_map(|i| [0u16, 1, 3, 1, 4, 3, 1, 2, 4, 2, 5, 4].map(|k| 3 * i + k)).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

const HORIZON: f32 = 262.0;
/// Les bords du quai et ses planches fuient vers ce point de l'horizon.
const FUITE: f32 = 480.0;
/// Le coin du quai, où le ponton de bois rejoint les dalles.
const COIN: (f32, f32) = (350.0, 692.0);
/// Le soleil, à peine deviné.
const SOLEIL: (f32, f32) = (292.0, 116.0);

/// Le point du quai qui est en `x` à la hauteur du coin, vu à la hauteur `y`.
fn fuit(x: f32, y: f32) -> f32 {
    FUITE + (x - FUITE) * (y - HORIZON) / (COIN.1 - HORIZON)
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0xA3C1DF), (80.0, 0xBFD6EA), (150.0, 0xDDE1EE), (212.0, 0xF7E0E2), (HORIZON + 2.0, 0xFFEBDC)]);
    let (x, y) = SOLEIL;
    for (rx, ry, a) in [(320.0, 210.0, 0.5), (150.0, 130.0, 0.55), (74.0, 74.0, 0.8)] {
        lueur(p, x, y, rx, ry, voile(0xFFF6E2, a));
    }
    p.plein(&ellipse(x, y, 29.0, 29.0, 0.0, 36), voile(0xFFFEF6, 0.95), voile(0xFFF1D2, 0.95));
    // Des bancs de brume le voilent.
    for (y, h, a, c, s) in [(34.0, 36.0, 0.5, 0xF4F7FBu32, 0.4), (84.0, 26.0, 0.6, 0xF7E9EF, 2.1), (131.0, 20.0, 0.85, 0xF9F0F1, 4.0), (176.0, 30.0, 0.7, 0xFCE4E4, 5.6)] {
        brume(p, y, h, a, c, t, s);
    }
    // Des mouettes, tout là-bas.
    semis(p, (0..7u32).flat_map(|k| {
        let (x, y) = (190.0 + 34.0 * k as f32 + 26.0 * des(k, 3) + 9.0 * (t * 0.13 + k as f32).sin(), 62.0 + 74.0 * des(k, 4) + 4.0 * (t * 0.3 + k as f32 * 2.0).sin());
        let (l, b) = (5.0 + 3.5 * des(k, 5), 2.0 + 1.3 * (t * 2.0 + k as f32 * 1.7).sin());
        let c = voile(0x7F93B2, 0.75);
        [(brin((x, y), (x - l, y - b), 1.6), c, c), (brin((x, y), (x + l, y - b), 1.6), c, c)]
    }));
}

/// Les façades du village : (x, pied, largeur, hauteur, couleur).
const MAISONS: [(f32, f32, f32, f32, u32); 26] = [
    (430.0, 214.0, 24.0, 26.0, 0xE6CBD6), (462.0, 206.0, 22.0, 30.0, 0xEBDCC2), (492.0, 200.0, 26.0, 27.0, 0xC6D6E4), (526.0, 193.0, 23.0, 32.0, 0xEFCFC6), (556.0, 188.0, 26.0, 28.0, 0xCFE0D6), (590.0, 182.0, 24.0, 32.0, 0xEBDCC2), (622.0, 178.0, 28.0, 29.0, 0xE6CBD6),
    (388.0, 240.0, 25.0, 29.0, 0xC2D8DC), (416.0, 238.0, 22.0, 36.0, 0xF1D6BC), (444.0, 236.0, 27.0, 30.0, 0xEDC4BE), (478.0, 233.0, 23.0, 38.0, 0xB9CEE2), (506.0, 230.0, 28.0, 31.0, 0xF3E3BE), (540.0, 228.0, 23.0, 37.0, 0xDCC6DC), (570.0, 226.0, 28.0, 31.0, 0xBFDACC), (606.0, 224.0, 24.0, 38.0, 0xF0C8BC),
    (346.0, 268.0, 27.0, 30.0, 0xF2D3C2), (375.0, 268.0, 22.0, 40.0, 0xB4CCE2), (399.0, 268.0, 29.0, 33.0, 0xF4E2B6), (430.0, 268.0, 24.0, 43.0, 0xEDB9B4), (456.0, 268.0, 30.0, 34.0, 0xBAD8CB), (488.0, 268.0, 22.0, 41.0, 0xF1D6BC), (512.0, 268.0, 29.0, 33.0, 0xD9C6DE), (543.0, 268.0, 24.0, 44.0, 0xF4E2B6), (569.0, 268.0, 29.0, 35.0, 0xB4D2DA), (600.0, 268.0, 26.0, 42.0, 0xE9BEB8), (628.0, 268.0, 28.0, 34.0, 0xB4CCE2),
];

fn village(p: &Plume, t: f32) {
    // La colline, et les îles de l'autre côté de la passe.
    sol(p, &[(-6.0, 238.0), (40.0, 232.0), (96.0, 244.0), (150.0, 256.0), (190.0, 263.0)], HORIZON + 1.0, 0xC3D0E2, 0xE6DDE6);
    sol(p, &[(338.0, 263.0), (400.0, 214.0), (450.0, 182.0), (520.0, 160.0), (590.0, 142.0), (654.0, 134.0)], HORIZON + 8.0, 0xBCCBDD, 0xDDD9E4);
    sol(p, &[(326.0, 266.0), (380.0, 236.0), (440.0, 214.0), (520.0, 196.0), (600.0, 182.0), (654.0, 176.0)], HORIZON + 8.0, 0xB4CBD2, 0xCDD9DE);
    let pale = |c: u32, k: f32| mele(c, 0xEFE8EC, k);
    semis(p, MAISONS.iter().enumerate().flat_map(|(k, &(x, y, l, h, c))| {
        let v = [0.46, 0.26, 0.1][(k > 6) as usize + (k > 14) as usize];
        let toit = [0x9DB0C8, 0xC9A3A6, 0xA9A6C4][k % 3];
        let mut f = vec![
            // Le pignon, son ombre, le toit pointu et sa cheminée.
            (boite(x + l * 0.68, y - h - l * 0.42, 4.6, 10.0), pale(0xB79FAE, v), pale(0xB79FAE, v)),
            (poly(&[(x, y), (x, y - h), (x + l * 0.5, y - h - l * 0.5), (x + l, y - h), (x + l, y)]), pale(c, v), pale(c, v + 0.22)),
            (poly(&[(x + l * 0.7, y), (x + l * 0.7, y - h - l * 0.3), (x + l, y - h), (x + l, y)]), voile(0x8A90B4, 0.2 - 0.2 * v), voile(0x8A90B4, 0.06)),
            (poly(&[(x - 2.6, y - h + 2.0), (x + l * 0.5, y - h - l * 0.62), (x + l * 0.5, y - h - l * 0.38), (x, y - h + 3.0)]), pale(toit, v), pale(toit, v)),
            (poly(&[(x + l + 2.6, y - h + 2.0), (x + l * 0.5, y - h - l * 0.62), (x + l * 0.5, y - h - l * 0.38), (x + l, y - h + 3.0)]), pale(toit, v), pale(toit, v)),
        ];
        for j in 0..4u32 {
            let (i, r) = (j % 2, j / 2);
            let allume = des(k as u32 * 4 + j, 23) > 0.72;
            let c = if allume { pale(0xFFE09A, v * 0.6) } else { pale(0x8FA6C4, v) };
            f.push((boite(x + l * (0.2 + 0.36 * i as f32), y - h + 4.0 + 13.0 * r as f32, l * 0.2, 7.0), c, c));
        }
        f
    }));
    // Leurs reflets, longs et troublés.
    semis(p, MAISONS[15..].iter().enumerate().flat_map(|(k, &(x, y, l, h, c))| (0..5).map(move |j| {
        let u = j as f32 / 5.0;
        let d = 2.2 * (t * 0.7 + k as f32 + j as f32 * 1.9).sin() * (0.4 + u);
        let c = |v: f32| voile(c, 0.62 * (1.0 - v));
        (boite(x + d, y + 3.0 + h * 1.5 * u, l, h * 0.3 + 0.4), c(u), c(u + 0.2))
    })));
    // Le petit quai du village, des mâts dans la brume.
    p.plein(&boite(334.0, 265.0, 320.0, 5.0), hex(0xC4C3D4), hex(0xB4B6CC));
    semis(p, [(318.0f32, 34.0f32, 1.0f32), (352.0, 44.0, 0.9), (392.0, 30.0, 0.8)].into_iter().flat_map(|(x, m, g)| {
        let c = voile(0x93A7C2, 0.85);
        let x = x + 0.8 * (t * 0.6 + x).sin();
        [(poly(&[(x - 17.0 * g, 266.0), (x + 20.0 * g, 264.0), (x + 13.0 * g, 273.0), (x - 12.0 * g, 273.0)]), hex(0xE3E6EE), c), (brin((x, 266.0), (x + 1.0, 266.0 - m), 1.7), c, c), (brin((x + 1.0, 268.0 - m), (x + 18.0 * g, 264.0), 0.8), c, c), (brin((x - 13.0 * g, 256.0), (x, 260.0), 1.4), c, c)]
    }));
}

/// La digue où veille le phare, et son reflet.
fn digue(p: &Plume) {
    p.plein(&lisse(&[(-20.0, 316.0), (60.0, 314.0), (150.0, 312.0), (212.0, 310.0), (200.0, 334.0), (100.0, 352.0), (-20.0, 356.0)]), voile(0x7F93B4, 0.5), voile(0x7F93B4, 0.0));
    p.plein(&lisse(&[(-20.0, 288.0), (60.0, 289.0), (150.0, 291.0), (196.0, 293.0), (214.0, 304.0), (210.0, 314.0), (120.0, 318.0), (-20.0, 320.0)]), hex(0xCFD0DE), hex(0x9DA9C2));
    semis(p, (0..26u32).map(|k| {
        let (r, i) = (k / 13, k % 13);
        let (x, y) = (-4.0 + 16.4 * i as f32 + 8.0 * r as f32, 296.0 + 10.0 * r as f32);
        let c = mele(0xBFC4D6, 0xE0DCE4, des(k, 31));
        (arrondi(x, y, 14.0, 8.4, 2.6), c, mele(0xA9B2CA, 0xC4C6D8, des(k, 32)))
    }));
    p.plein(&lisse(&[(-20.0, 285.0), (90.0, 286.0), (196.0, 290.0), (200.0, 295.0), (90.0, 292.0), (-20.0, 292.0)]), hex(0xEDE7EA), hex(0xDAD7E0));
}

fn eau(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(HORIZON, 0xFBEAE2), (290.0, 0xE3E5EE), (350.0, 0xC3DAE8), (460.0, 0xA5CADF), (590.0, 0x8DB9D4), (704.0, 0x7CAAC9)]);
    // Le soleil pâle s'y étire, tout droit.
    lueur(p, SOLEIL.0, 380.0, 86.0, 250.0, voile(0xFFF6E4, 0.72));
    semis(p, (0..46u32).map(|k| {
        let u = (k as f32 + des(k, 41)) / 46.0;
        let y = HORIZON + 8.0 + 400.0 * u.powf(1.3);
        let x = SOLEIL.0 + (des(k, 42) - 0.5) * (40.0 + 60.0 * u) + 3.0 * (t * 0.5 + k as f32).sin();
        let s = 0.5 + 0.5 * (t * (0.5 + 0.4 * des(k, 43)) + k as f32 * 2.4).sin();
        let c = voile(0xFFFBEE, (0.2 + 0.45 * s) * (1.0 - 0.5 * u));
        (ellipse(x, y, (6.0 + 17.0 * u) * (0.7 + 0.4 * s), 0.8 + 1.3 * u, 0.0, 10), c, c)
    }));
    // De longs reflets verticaux, puis des rides fines et plates.
    for k in 0..13u32 {
        let (x, y) = (des(k, 51) * 460.0 - 10.0 + 4.0 * (t * 0.2 + k as f32).sin(), 340.0 + 230.0 * des(k, 53));
        lueur(p, x, y, 12.0 + 22.0 * des(k, 52), 90.0 + 70.0 * des(k, 54), if k % 3 == 0 { voile(0x5F93BE, 0.34) } else { voile(0xF6FAFD, 0.4) });
    }
    semis(p, (0..54u32).map(|k| {
        let u = (k as f32 + des(k, 61)) / 54.0;
        let y = 296.0 + 390.0 * u.powf(1.25);
        let x = des(k, 62) * (fuit(COIN.0, y) + 40.0) - 20.0 + (3.0 + 8.0 * u) * (t * 0.28 + k as f32 * 1.3).sin();
        let c = if k % 3 == 0 { voile(0x5E8FB6, 0.34) } else { voile(0xFFFFFF, 0.34 + 0.2 * (t * 0.5 + k as f32).sin()) };
        (ellipse(x, y, 8.0 + 30.0 * u * (0.5 + des(k, 63)), 0.7 + 0.8 * u, 0.0, 10), c, c)
    }));
}

/// De petites bouées de corps-mort, pâles, et leur reflet.
fn bouees(p: &Plume, t: f32) {
    for (k, (x, y, g, c)) in [(408.0f32, 344.0f32, 0.5f32, 0xF3DDAEu32), (336.0, 520.0, 0.95, 0xEDB9B4)].into_iter().enumerate() {
        let y = y + 1.2 * (t * 1.1 + k as f32 * 2.0).sin();
        p.plein(&ellipse(x, y + 9.0 * g, 6.4 * g, 9.0 * g, 0.0, 16), voile(c, 0.6), voile(c, 0.0));
        p.plein(&ellipse(x, y - 4.0 * g, 7.6 * g, 7.4 * g, 0.0, 20), hex(0xFBF4F0), hex(c));
        p.plein(&boite(x - 7.0 * g, y - 5.4 * g, 14.0 * g, 3.4 * g), hex(c), hex(c));
        p.plein(&boite(x - 0.9 * g, y - 17.0 * g, 1.8 * g, 7.0 * g), hex(0xA9B4CA), hex(0xA9B4CA));
        p.plein(&ellipse(x, y + 3.0 * g, 12.0 * g, 1.6 * g, 0.0, 14), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
    }
}

/// Le paquebot de la surprise, étrave à gauche, sa flottaison en (x, 267). `a` : de 0 (la brume) à 1.
fn paquebot(p: &Plume, x: f32, t: f32, a: f32) {
    let c = |c: u32| voile(c, a);
    lueur(p, x + 4.0, 226.0, 210.0, 92.0, voile(0xFFE2A0, 0.75 * a));
    let q = p.va(x, 267.0 + 0.8 * (t * 0.5).sin());
    // Sa fumée traîne loin derrière lui.
    for k in 0..21 {
        let u = (t * 0.04 + (k / 3) as f32 / 7.0).fract();
        let (x, y) = (-28.0 + 38.0 * (k % 3) as f32 + 74.0 * u.powf(1.3), -88.0 - 26.0 * u.powf(0.7) + 2.0 * (t * 0.4 + k as f32).sin());
        lueur(&q, x, y, 8.0 + 26.0 * u, 7.0 + 11.0 * u, voile(0xC3BED2, 0.8 * a * (1.0 - u) * (u * 9.0).min(1.0)));
    }
    // Les cheminées rouges, les ponts blancs en gradins, la coque.
    let mut f = Vec::new();
    for x in [-32.0f32, 6.0, 44.0] {
        f.push((poly(&[(x - 8.0, -54.0), (x - 4.0, -86.0), (x + 12.0, -86.0), (x + 9.0, -54.0)]), c(0xF08F82), c(0xD66A68)));
        f.push((poly(&[(x - 4.0, -86.0), (x - 3.2, -79.0), (x + 11.4, -79.0), (x + 12.0, -86.0)]), c(0x5F6E98), c(0x5F6E98)));
        f.push((poly(&[(x - 5.6, -73.0), (x - 5.0, -69.0), (x + 10.2, -69.0), (x + 10.6, -73.0)]), c(0xFFF6EA), c(0xFFF6EA)));
    }
    for (x0, x1, y, h) in [(-64.0, 74.0, -57.0, 12.0), (-78.0, 90.0, -47.0, 12.0), (-90.0, 104.0, -37.0, 14.0)] {
        f.push((poly(&[(x0 + 5.0, y), (x1 - 3.0, y), (x1, y + h), (x0, y + h)]), c(0xFFFDF8), c(0xD9DDEC)));
        f.push((boite(x0 + 1.0, y + h - 3.0, x1 - x0 - 2.0, 2.4), voile(0x8E9CC2, 0.7 * a), voile(0x8E9CC2, 0.0)));
    }
    f.push((boite(-58.0, -64.0, 26.0, 8.0), c(0xFFFDF8), c(0xE4E6F0)));
    semis(&q, f);
    q.plein(&bords(&[&[(-134.0, -35.0), (-90.0, -28.0), (0.0, -24.0), (90.0, -26.0), (128.0, -31.0)], &[(128.0, -31.0), (130.0, -16.0), (116.0, 0.0)], &[(116.0, 0.0), (-114.0, 0.0)], &[(-114.0, 0.0), (-124.0, -16.0), (-134.0, -35.0)]]), c(0x7C95C6), c(0x4C639A));
    q.plein(&poly(&[(-116.0, -4.6), (119.0, -4.6), (116.0, 0.0), (-114.0, 0.0)]), c(0xD98084), c(0xC96E78));
    q.ligne(&courbe(&[(-133.0, -34.0), (-90.0, -27.0), (0.0, -23.0), (90.0, -25.0), (127.0, -30.0)]), 2.2, c(0xFFFDF8));
    for x in [-100.0f32, 100.0] {
        q.ligne(&poly(&[(x, -28.0), (x + 3.0, -84.0)]), 1.8, c(0xA8B2CE));
    }
    // Les hublots dorés, la guirlande de l'étrave à la poupe ; chaque lampe respire à son heure.
    let or = |k: u32, sel: u32| mele(0xFFC860, 0xFFF3BE, 0.5 + 0.5 * (t * 0.8 + 6.0 * des(k, sel)).sin());
    let mut l = Vec::new();
    for (n, x0, dx, y, w, h) in [(24u32, -104.0f32, 9.0f32, -16.0f32, 3.6f32, 3.6f32), (22, -98.0, 9.4, -9.6, 3.2, 3.2), (19, -82.0, 9.6, -33.0, 5.4, 4.4), (16, -69.0, 9.6, -43.4, 5.4, 4.2), (13, -55.0, 9.6, -53.4, 5.4, 4.2), (4, -55.0, 6.0, -62.0, 4.4, 3.4)] {
        l.extend((0..n).map(|k| { let o = Color { a, ..or(k, n) }; (if h == w { ellipse(x0 + dx * k as f32, y - 1.6, w * 0.55, h * 0.55, 0.0, 6) } else { boite(x0 + dx * k as f32, y, w, h) }, o, o) }));
    }
    for (u, v, n) in [((-133.0f32, -36.0f32), (-97.0f32, -84.0f32), 8u32), ((-97.0, -84.0), (-26.0, -90.0), 10), ((-26.0, -90.0), (52.0, -90.0), 11), ((52.0, -90.0), (103.0, -84.0), 8), ((103.0, -84.0), (127.0, -33.0), 8)] {
        l.extend((0..=n).map(|k| { let m = k as f32 / n as f32; let o = Color { a, ..or(k, n + 40) }; (ellipse(u.0 + (v.0 - u.0) * m, u.1 + (v.1 - u.1) * m + 26.0 * m * (1.0 - m), 1.7, 1.7, 0.0, 6), o, o) }));
    }
    semis(&q, l);
    // Son reflet tremblé : la coque, puis des traînées d'or.
    let e = poly(&[(-114.0, 0.0), (0.0, 0.0), (116.0, 0.0)]);
    etoffe(&q, &e, &e.iter().map(|v| vec2(v.x * 0.97, 24.0)).collect::<Vec<_>>(), voile(0x5F78AC, 0.6 * a), voile(0x9DB2D4, 0.0));
    semis(&q, (0..84u32).map(|k| {
        let (i, j) = (k % 14, k / 14);
        let u = j as f32 / 6.0;
        let v = 0.85 * a * (1.0 - u);
        (ellipse(-104.0 + 16.0 * i as f32 + 3.0 * u * (t * 0.9 + i as f32 + j as f32 * 1.7).sin(), 4.0 + 40.0 * u, 5.4 - 1.6 * u, 1.7, 0.0, 8), voile(0xFFE39A, v), voile(0xFFD27C, v))
    }));
}

/// Le vieil appontement de gauche, sur ses pilotis.
fn appontement(p: &Plume) {
    semis(p, [(12.0f32, 0.0f32), (36.0, 5.0), (60.0, 0.0)].into_iter().flat_map(|(x, d)| {
        let y = 424.0 - d;
        [(boite(x - 4.0, y, 9.0, 40.0), voile(0x5B6C92, 0.42), voile(0x5B6C92, 0.0)), (boite(x - 4.5, 378.0, 9.0, y - 374.0), hex(0xB9A5AC), hex(0x8E88A2)), (boite(x - 4.5, 378.0, 3.0, y - 374.0), voile(0xFFFFFF, 0.3), voile(0xFFFFFF, 0.05)), (ellipse(x, y + 4.0, 11.0, 2.0, 0.0, 14), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.6)), (ellipse(x, 377.0, 5.0, 2.2, 0.0, 12), hex(0xE2D3D2), hex(0xE2D3D2))]
    }));
    p.plein(&poly(&[(-4.0, 384.0), (70.0, 387.0), (74.0, 394.0), (-4.0, 393.0)]), hex(0xDCCAC6), hex(0xC4B0B4));
    p.plein(&poly(&[(-4.0, 393.0), (74.0, 394.0), (74.0, 400.0), (-4.0, 400.0)]), hex(0xA798A8), hex(0x9A90A6));
}

fn quai(p: &Plume, t: f32) {
    let (fond, avant) = (330.0, COIN.1);
    // L'ombre du quai sur l'eau.
    etoffe(p, &poly(&[(0.0, avant - 22.0), (COIN.0 - 14.0, avant - 22.0), (fuit(COIN.0, fond) - 3.0, fond)]), &poly(&[(0.0, avant), (COIN.0, avant), (fuit(COIN.0, fond), fond)]), voile(0x46688F, 0.0), voile(0x46688F, 0.42));
    // Les dalles : des rangs de plus en plus serrés, chacun décalé.
    let rang = |i: f32| HORIZON + 430.0 / (0.79 + 0.21 * i);
    let q = |x: f32, y: f32| vec2(fuit(x, y), y);
    p.plein(&[q(COIN.0, fond), vec2(L + 4.0, fond), vec2(L + 4.0, H), q(COIN.0, H)], hex(0xD9D8E2), hex(0xA9A6B8));
    semis(p, (0..27u32).flat_map(|i| {
        let (y0, y1) = (rang(i as f32 + 1.0).max(fond), rang(i as f32).min(H + 4.0));
        let loin = ((avant - y1) / 330.0).clamp(0.0, 1.0);
        (0..26u32).filter_map(move |j| {
            let x = COIN.0 + 74.0 * (j as f32 - 0.5 * (i % 2) as f32);
            let (x0, x1) = (x.max(COIN.0) + 1.4, x + 74.0 - 1.4);
            let d = des(i * 31 + j, 71);
            let (a, b) = (mele(0xD3CDD2, 0xE9E2E0, d), mele(0xBDB6C2, 0xD5CCD0, d));
            let v = |c: Color| mix(c, hex(0xE9E6EC), 0.62 * loin);
            let e = (0.018 * (y1 - y0)).min(1.2);
            (y1 > y0 && x1 > x0 && fuit(x0, y0) < L + 8.0).then(|| (vec![q(x0, y0 + e), q(x1, y0 + e), q(x1, y1 - e), q(x0, y1 - e)], v(a), v(b)))
        })
    }));
    // Le ponton de bois, planche à planche.
    p.plein(&[vec2(-4.0, avant), q(COIN.0, avant), q(COIN.0, H), vec2(-4.0, H)], hex(0x9C8494), hex(0x86708A));
    semis(p, (0..12u32).flat_map(|k| {
        let x = COIN.0 - 38.0 * (k as f32 + 1.0);
        let d = des(k, 81);
        let (a, b) = (mele(0xE3CCBF, 0xD2B6AE, d), mele(0xCDAEA6, 0xB99A9A, d));
        let y = 712.0 + 74.0 * des(k, 82);
        let c = voile(0x7E6680, 0.5);
        [(vec![q(x + 1.2, avant), q(x + 36.8, avant), q(x + 36.8, H + 4.0), q(x + 1.2, H + 4.0)], a, b), (vec![q(x + 10.0, avant), q(x + 11.6, avant), q(x + 13.0, H), q(x + 10.4, H)], voile(0x9C7C80, 0.3), voile(0x9C7C80, 0.3)), (vec![q(x + 25.0, avant + 30.0 * d), q(x + 26.0, avant + 30.0 * d), q(x + 26.0, H), q(x + 24.0, H)], voile(0x9C7C80, 0.3), voile(0x9C7C80, 0.3)), (vec![q(x, y), q(x + 38.0, y), q(x + 38.0, y + 1.8), q(x, y + 1.8)], c, c)]
    }));
    // Les poutres du bord, leurs têtes de pilotis.
    let pilot = |x: f32, y: f32, g: f32| {
        p.plein(&boite(x - 9.0 * g, y - 27.0 * g, 18.0 * g, 30.0 * g), hex(0xB79CA0), hex(0x8D7C92));
        p.plein(&boite(x - 6.0 * g, y - 26.0 * g, 4.0 * g, 26.0 * g), voile(0xFFFFFF, 0.34), voile(0xFFFFFF, 0.1));
        p.plein(&ellipse(x, y - 27.0 * g, 9.0 * g, 3.6 * g, 0.0, 18), hex(0xF1E2DC), hex(0xE0CCC8));
    };
    pilot(28.0, avant, 1.0);
    pilot(176.0, avant, 1.0);
    for (y, g) in [(380.0, 0.36), (446.0, 0.5), (536.0, 0.7)] {
        pilot(fuit(COIN.0, y) - 5.0 * g, y, g);
    }
    p.plein(&poly(&[(-4.0, avant - 6.0), (COIN.0 + 4.0, avant - 6.0), (COIN.0 + 2.0, avant + 8.0), (-4.0, avant + 8.0)]), hex(0xF0DFD6), hex(0xD9C0BA));
    p.plein(&boite(-4.0, avant + 8.0, COIN.0 + 4.0, 4.0), voile(0x6B5876, 0.5), voile(0x6B5876, 0.1));
    p.plein(&[q(COIN.0 - 5.0, fond), q(COIN.0 + 15.0, fond), q(COIN.0 + 15.0, avant + 6.0), q(COIN.0 - 5.0, avant + 6.0)], hex(0xF1ECEE), hex(0xE6D5D0));
    p.plein(&[q(COIN.0 + 15.0, fond), q(COIN.0 + 19.0, fond), q(COIN.0 + 19.0, avant + 6.0), q(COIN.0 + 15.0, avant + 6.0)], voile(0x6B6484, 0.2), voile(0x6B5876, 0.5));
    // L'échelle, dont les montants passent le bord.
    for d in [0.0, 13.0] {
        let y = 478.0 + d;
        p.ligne(&courbe(&[(fuit(COIN.0, y) - 8.0, y + 14.0), (fuit(COIN.0, y) - 7.0, y - 13.0), (fuit(COIN.0, y) + 1.0, y - 20.0), (fuit(COIN.0, y) + 9.0, y - 12.0), (fuit(COIN.0, y) + 9.0, y + 1.0)]), 3.0, hex(0xD98F8C));
    }
    // Un cordage lové, des anneaux de fer, un peu de mousse dans les joints.
    p.plein(&ellipse(524.0, 449.0, 23.0, 5.4, 0.0, 22), voile(0x6B6484, 0.22), voile(0x6B6484, 0.22));
    for (k, r) in [20.0f32, 18.0, 14.5, 9.0].into_iter().enumerate() {
        let y = 446.0 - 2.7 * k as f32;
        p.plein(&ellipse(522.0, y, r, r * 0.27, 0.0, 22), hex(0xEFE0CC), hex(0xCDB7A8));
        p.plein(&ellipse(522.0, y - 1.6, r - 2.6, (r - 2.6) * 0.24, 0.0, 18), hex(0xD5C0B0), hex(0xE2D0BE));
    }
    for (y, g) in [(402.0f32, 0.42f32), (500.0, 0.7), (640.0, 1.0)] {
        let (x, tour) = (fuit(COIN.0 + 34.0, y), |r: f32| ellipse(fuit(COIN.0 + 34.0, y), y, 9.0 * r * g, 4.4 * r * g, 0.0, 18));
        p.ligne(&tour(1.0).into_iter().chain(tour(1.0).into_iter().take(2)).collect::<Vec<_>>(), 2.8 * g, hex(0xA79CB2));
        p.plein(&ellipse(x, y - 4.4 * g, 3.6 * g, 2.6 * g, 0.0, 12), hex(0x978DA6), hex(0x978DA6));
    }
    semis(p, (0..26u32).map(|k| {
        let y = rang((des(k, 91) * 12.0).floor());
        let (x, g) = (fuit(COIN.0 + 30.0 + 420.0 * des(k, 92), y), (y - HORIZON) / 430.0);
        (ellipse(x, y, (5.0 + 7.0 * des(k, 93)) * g, 1.9 * g, 0.0, 8), voile(0xA9C6B4, 0.75), voile(0x8FB3A6, 0.75))
    }));
    // Des flaques, où le ciel se couche.
    for (x, y, rx, ry) in [(556.0, 742.0, 46.0, 9.0), (606.0, 436.0, 34.0, 5.0), (470.0, 640.0, 34.0, 6.0), (486.0, 372.0, 20.0, 2.6)] {
        p.plein(&lisse(&[(x - rx, y), (x - rx * 0.6, y - ry * 0.8), (x - rx * 0.1, y - ry * 0.7), (x + rx * 0.4, y - ry), (x + rx, y - ry * 0.2), (x + rx * 0.7, y + ry * 0.7), (x, y + ry), (x - rx * 0.6, y + ry * 0.6)]), hex(0xB4D2E8), hex(0xF6E6E8));
        p.plein(&ellipse(x - rx * 0.2 + 2.0 * (t * 0.5 + x).sin(), y - ry * 0.1, rx * 0.4, ry * 0.12, 0.0, 14), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.8));
    }
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    ciel(p, t);
    eau(p, t);
    // La surprise sort de la brume ; elle passe derrière le village, puis derrière le phare, et revient.
    let fini = e.surprise();
    if fini > 0.0 {
        let k = e.depuis.iter().copied().fold(f32::MAX, f32::min);
        let k = if e.calme || k >= LONGTEMPS { t } else { k };
        let x = 560.0 - (k * 7.45 + 256.0).rem_euclid(720.0);
        paquebot(p, x, t, fini * ((560.0 - x) / 60.0).min(1.0) * ((x + 160.0) / 40.0).min(1.0));
    }
    village(p, t);
    brume(p, 262.0, 26.0, 0.75 - 0.45 * fini, 0xFBF1F1, t, 1.2);
    digue(p);
    brume(p, 330.0, 34.0, 0.6, 0xF3F6FB, t, 3.4);
    appontement(p);
    bouees(p, t);
    brume(p, 440.0, 30.0, 0.34, 0xF3F6FB, t * 1.3, 0.2);
    quai(p, t);
    brume(p, 338.0, 26.0, 0.6, 0xF6F3F7, t, 4.4);
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    // Un bout de filet et ses flotteurs, sur le coin du quai.
    let haut = |x: f32| 808.0 - 62.0 * ((x - 552.0) / 100.0).max(0.0).powf(0.62) - 3.0 * (x * 0.13).sin();
    let bord: Vec<Vec2> = (0..=16).map(|i| 552.0 + 6.25 * i as f32).map(|x| vec2(x, haut(x))).collect();
    etoffe(p, &bord, &bord.iter().map(|v| vec2(v.x, 808.0)).collect::<Vec<_>>(), hex(0xB5DAD4), hex(0x86B5BA));
    semis(p, (0..224u32).map(|k| {
        let (i, j) = ((k / 2 % 16) as f32, (k / 32) as f32);
        let n = |i: f32, j: f32| { let x = 552.0 + 6.25 * i; (x, haut(x) + 9.6 * j) };
        let c = voile(0x5F9AA6, 0.5);
        (if k % 2 == 0 { brin(n(i, j), n(i + 1.0, j + 1.0), 1.1) } else { brin(n(i + 1.0, j), n(i, j + 1.0), 1.1) }, c, c)
    }));
    p.ligne(&bord, 3.0, hex(0xF3E6D2));
    for x in [572.0f32, 594.0, 617.0, 639.0] {
        p.plein(&ellipse(x, haut(x) - 1.0, 7.2, 5.4, -0.3, 18), hex(0xFBDDB4), hex(0xE9AE94));
        p.plein(&ellipse(x - 2.0, haut(x) - 3.0, 2.8, 1.4, -0.3, 10), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
    }
    brume(p, 802.0, 30.0, 0.34, 0xF3F6FB, t * 1.6, 2.0);
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

fn cloche(p: &Plume, vie: Option<f32>) {
    let (clair, bois, fonce) = (0xE9C7A2, 0xC99A78, 0xA87A66);
    // La potence : sa semelle, son étai, son poteau, son bras.
    let q = p.trait_de(4.2);
    barre(&q, (-34.0, -70.0), (6.0, -16.0), 8.0, bois, fonce);
    comble(p, &[(-38.0, -66.0), (-30.0, -66.0), (2.0, -16.0), (-38.0, -16.0)]);
    p.forme(&arrondi(-68.0, -19.0, 96.0, 19.0, 5.0), hex(clair), hex(fonce));
    p.ligne(&poly(&[(-60.0, -13.6), (18.0, -13.6)]), 2.6, voile(0xFFF6E4, 0.7));
    barre(&q, (-42.0, -124.0), (6.0, -172.0), 8.0, bois, fonce);
    p.forme(&poly(&[(-56.0, -198.0), (-45.0, -206.0), (-34.0, -198.0), (-33.0, -17.0), (-57.0, -17.0)]), hex(clair), hex(fonce));
    p.plein(&poly(&[(-41.0, -196.0), (-36.0, -196.0), (-35.4, -20.0), (-42.0, -20.0)]), voile(0x7A4F58, 0.24), voile(0x7A4F58, 0.24));
    p.ligne(&poly(&[(-51.0, -160.0), (-51.6, -92.0)]), 3.0, voile(0xFFF6E4, 0.65));
    for (x, a, b) in [(-46.0, -152.0, -128.0), (-49.0, -48.0, -28.0), (-42.0, -108.0, -90.0)] {
        p.crayon(&poly(&[(x, a), (x + 1.8, (a + b) * 0.5), (x - 0.4, b)]), 2.0);
    }
    p.forme(&arrondi(-67.0, -188.0, 135.0, 19.0, 6.0), hex(clair), hex(bois));
    p.ligne(&poly(&[(-24.0, -182.6), (54.0, -182.6)]), 2.8, voile(0xFFF6E4, 0.75));
    p.crayon(&poly(&[(-20.0, -175.0), (4.0, -176.6), (28.0, -174.6)]), 1.8);
    for x in [-56.0f32, 50.0] {
        q.trait_de(3.0).forme(&arrondi(x, -189.0, 11.0, 21.0, 3.0), hex(0xA9BAD6), hex(0x7288AE));
        p.rond(x + 5.5, -178.5, 2.2, hex(0xE9F0FA));
    }
    tours(p, -45.0, -78.0, 13.0, 3);
    membre(&p.trait_de(2.8), &courbe(&[(-37.0, -56.0), (-30.0, -46.0), (-34.0, -33.0)]), |k| 6.4 - 1.6 * k, hex(0xFFF3D8), hex(0xE6C9A2));
    // La cloche se balance ; son battant la suit en retard, et deux arcs s'en échappent.
    let a = 0.24 * onde(vie, 2.4, 0.0);
    for s in [-1.0f32, 1.0] {
        let k = (s * onde(vie, 2.4, -0.5)).max(0.0);
        for (r, f) in [(50.0f32, 0.9f32), (61.0, 0.6)] {
            let arc: Vec<Vec2> = (0..=8).map(|i| { let u = 0.25 + 0.6 * i as f32 / 8.0; vec2(24.0 - s * (r + 5.0 * k) * u.cos(), -110.0 + (r + 5.0 * k) * u.sin()) }).collect();
            p.ligne(&arc, 3.6, voile(0xF2B348, f * k));
        }
    }
    let c = p.va(24.0, -168.0);
    let b = c.plie(Vec2::ZERO, 1.35 * a.sin() - 0.1 * onde(vie, 2.4, -0.9), 1.0, 1.0);
    membre(&b.trait_de(3.0), &poly(&[(0.0, 92.0), (1.0, 112.0), (-1.0, 134.0)]), |_| 7.0, hex(0xFFF3D8), hex(0xE6C9A2));
    b.trait_de(3.0).forme(&lisse(&[(-4.0, 134.0), (4.0, 134.0), (9.0, 154.0), (3.0, 151.0), (0.0, 156.0), (-4.0, 151.0), (-9.0, 153.0)]), hex(0xFFF3D8), hex(0xE6C9A2));
    b.trait_de(3.0).forme(&ellipse(0.0, 133.0, 8.0, 6.6, 0.0, 14), hex(0xFFF3D8), hex(0xE0BD92));
    b.trait_de(3.6).forme(&ellipse(0.0, 92.0, 9.0, 9.0, 0.0, 16), hex(0xD9A15C), hex(0xA86E48));
    let c = c.plie(Vec2::ZERO, a, 1.0, 1.0);
    c.trait_de(3.4).forme(&ellipse(0.0, 6.0, 9.6, 9.6, 0.0, 18), hex(0xFFDF90), hex(0xDE9A46));
    c.plein(&ellipse(0.0, 5.0, 4.4, 4.4, 0.0, 12), p.encre, p.encre);
    c.forme(&lisse(&symetrie(&[(38.0, 88.0), (43.0, 80.0), (32.0, 60.0), (26.0, 38.0), (21.0, 20.0), (10.0, 12.0)])), hex(0xFFE89A), hex(0xDE9A46));
    c.plein(&lisse(&[(12.0, 18.0), (18.0, 24.0), (23.0, 42.0), (29.0, 62.0), (38.0, 79.0), (24.0, 80.0), (17.0, 56.0), (14.0, 34.0)]), voile(0xB4643A, 0.32), voile(0xB4643A, 0.32));
    c.plein(&lisse(&[(-12.0, 20.0), (-6.0, 20.0), (-12.0, 44.0), (-22.0, 66.0), (-28.0, 64.0), (-20.0, 40.0)]), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.5));
    for (y, l, e) in [(27.0, 21.0, 2.0), (72.0, 35.0, 2.4)] {
        c.crayon(&courbe(&[(-l, y), (0.0, y + 5.0), (l, y)]), e);
    }
    // Une petite ancre gravée.
    let g = hex(0xB87838);
    c.ligne(&poly(&[(2.0, 42.0), (2.0, 62.0)]), 2.6, g);
    c.ligne(&poly(&[(-3.0, 46.0), (7.0, 46.0)]), 2.4, g);
    c.ligne(&poly(&[(-7.0, 54.0), (-4.0, 60.6), (2.0, 63.0), (8.0, 60.6), (11.0, 54.0)]), 2.6, g);
    c.rond(2.0, 40.0, 2.8, g);
}

fn roue(p: &Plume, vie: Option<f32>) {
    // Le socle : une embase de bois, un fût bleu, sa plaque de laiton.
    p.forme(&arrondi(-46.0, -14.0, 92.0, 14.0, 5.0), hex(0xE9C7A2), hex(0xA87A66));
    p.ligne(&poly(&[(-38.0, -10.0), (30.0, -10.0)]), 2.4, voile(0xFFF6E4, 0.7));
    p.forme(&bords(&[&[(-34.0, -14.0), (-24.0, -44.0), (-20.0, -104.0)], &[(-20.0, -104.0), (0.0, -110.0), (20.0, -104.0)], &[(20.0, -104.0), (24.0, -44.0), (34.0, -14.0)]]), hex(0x9CC0E4), hex(0x5C84BA));
    p.plein(&bords(&[&[(8.0, -100.0), (12.0, -44.0), (18.0, -17.0)], &[(30.0, -17.0), (21.0, -44.0), (17.0, -100.0)]]), voile(0x2F4C86, 0.3), voile(0x2F4C86, 0.3));
    p.trait_de(3.0).forme(&arrondi(-13.0, -34.0, 26.0, 13.0, 4.0), hex(0xFFE9A6), hex(0xE2A858));
    p.ligne(&poly(&[(-7.0, -28.0), (6.0, -28.0)]), 2.2, hex(0xB87838));
    // La roue tourne d'un bord, puis de l'autre.
    let a = vie.map_or(0.0, |t| { let s = (t * TAU / 9.0).sin(); 1.5 * s * (1.5 - 0.5 * s * s) });
    let q = p.va(0.0, -97.0).plie(Vec2::ZERO, a, 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    for k in 0..8 {
        let u = Vec2::from_angle(k as f32 * TAU / 8.0 + PI / 8.0);
        let (c, d) = if k == 5 { (0xFFE08A, 0xF0A84C) } else { (0xF0B488, 0xC07A58) };
        membre(&q4, &[u * 10.0, u * 26.0, u * 40.0], |k| 9.4 + 3.0 * (k * PI).sin(), hex(0xD9946C), hex(0xD9946C));
        let m: Vec<Vec2> = (0..7).map(|i| u * (48.0 + 4.0 * i as f32)).collect();
        membre(&q4, &m, |k| 8.0 + 7.4 * (k * PI).sin().max(0.0).powf(0.8) * (0.55 + 0.6 * k), hex(c), hex(d));
        let n = vec2(u.y, -u.x) * 1.6;
        q.ligne(&[u * 57.0 + n, u * 66.0 + n], 2.0, voile(0xFFFFFF, 0.6));
    }
    if muet(p) {
        q.forme(&ellipse(0.0, 0.0, 44.0, 44.0, 0.0, 30), WHITE, WHITE);
    }
    let anneau = |r: f32| -> Vec<Vec2> { (0..=42).map(|k| Vec2::from_angle(k as f32 / 40.0 * TAU) * r).collect() };
    membre(&q, &anneau(43.0), |_| 18.0, hex(0xD98E66), hex(0xD98E66));
    // Le cercle de laiton et ses vis ; la lumière, elle, ne tourne pas.
    q.ligne(&anneau(43.0), 4.6, hex(0xFFDF90));
    semis(&q, (0..16).map(|k| { let v = Vec2::from_angle(k as f32 * TAU / 16.0) * 43.0; (ellipse(v.x, v.y, 1.5, 1.5, 0.0, 6), hex(0xB06A3C), hex(0xB06A3C)) }));
    let f = p.va(0.0, -97.0);
    for (r, a0, c) in [(48.6f32, 3.5f32, voile(0xFFFFFF, 0.7)), (37.6, 0.4, voile(0xFFFFFF, 0.45))] {
        f.ligne(&(0..=10).map(|k| Vec2::from_angle(a0 + 0.1 * k as f32) * r).collect::<Vec<_>>(), 2.8, c);
    }
    q4.forme(&ellipse(0.0, 0.0, 16.0, 16.0, 0.0, 24), hex(0xFFE9A6), hex(0xDE9A46));
    q.trait_de(2.6).forme(&ellipse(0.0, 0.0, 7.4, 7.4, 0.0, 16), hex(0xE7B060), hex(0xC27E40));
    f.plein(&ellipse(-6.0, -8.0, 4.4, 2.6, -0.7, 10), voile(0xFFFFFF, 0.9), voile(0xFFFFFF, 0.9));
}

/// Une pince qui s'ouvre de `f`, le poignet à l'origine, les doigts en l'air.
fn pince(p: &Plume, f: f32) {
    let d = p.plie(vec2(9.0, -20.0), f, 1.0, 1.0);
    d.forme(&lisse(&[(3.0, -16.0), (6.0, -34.0), (4.0, -51.0), (15.0, -44.0), (20.0, -28.0), (15.0, -14.0)]), hex(0xF78C76), hex(0xDE5A56));
    p.forme(&lisse(&[(-5.0, 3.0), (-17.0, -10.0), (-21.0, -30.0), (-13.0, -50.0), (-2.0, -58.0), (-4.0, -44.0), (0.0, -33.0), (10.0, -26.0), (13.0, -11.0), (6.0, 3.0)]), hex(0xFF9C82), hex(0xDE5A56));
    p.ligne(&courbe(&[(-15.0, -18.0), (-16.0, -31.0), (-10.0, -45.0)]), 3.4, voile(0xFFE4D6, 0.85));
    for (x, y, r) in [(-4.0, -20.0, 2.2), (3.0, -13.0, 1.8), (-6.0, -9.0, 1.7)] {
        p.rond(x, y, r, hex(0xFFD0BC));
    }
}

fn casier(p: &Plume, vie: Option<f32>) {
    // Un demi-tonneau de lattes : `k` va de sa bouche (0) à son fond (1), `a` fait le tour de l'arceau.
    let arc = |k: f32, a: f32, r: f32| {
        let (s, c) = a.sin_cos();
        vec2(-26.0 + 84.0 * k + (38.0 - 4.0 * k) * r * c.signum() * c.abs().powf(0.92), -8.0 - 3.0 * k - 48.0 * (1.0 - r) - (100.0 - 5.0 * k) * r * s.max(0.0).powf(0.74))
    };
    let tour = |k: f32, a0: f32, a1: f32, r: f32| -> Vec<Vec2> { (0..=24).map(|i| arc(k, a0 + (a1 - a0) * i as f32 / 24.0, r)).collect() };
    let (h, b) = (0xF0D0A6, 0xBE8E6E);
    // La corde du dessus, l'intérieur dans l'ombre et son filet.
    membre(&p.trait_de(3.2), &courbe(&[(-2.0, -106.0), (2.0, -122.0), (18.0, -126.0), (34.0, -121.0), (38.0, -104.0)]), |_| 9.0, hex(0xFFF3D8), hex(0xE6C9A2));
    comble(p, &[(-2.0, -98.0), (38.0, -98.0), (38.0, -112.0), (-2.0, -112.0)]);
    let fond: Vec<Vec2> = tour(0.0, PI, PI * 0.5, 1.0).into_iter().chain(tour(1.0, PI * 0.5, 0.0, 1.0)).collect();
    p.forme(&fond, hex(0x7F92BE), hex(0x4C5C8C));
    let maille = |i: f32, j: f32| { let v = arc(i / 11.0, (j / 11.0).min(1.0).powf(1.35).asin(), 1.0); (v.x, v.y) };
    semis(p, (0..220).map(|k| {
        let (i, j, v) = ((k / 2 % 11) as f32, (k / 22) as f32, voile(0xD5E2F0, 0.6));
        (if k % 2 == 0 { brin(maille(i, j), maille(i + 1.0, j + 1.0), 1.3) } else { brin(maille(i + 1.0, j), maille(i, j + 1.0), 1.3) }, v, v)
    }));
    // Les lattes, les arceaux.
    let q3 = p.trait_de(3.0);
    for a in [0.8f32, 0.58, 0.34] {
        let l = |a: f32| { let a = a.powf(1.35).asin(); [arc(-0.03, a, 1.0), arc(1.05, a, 1.0)] };
        let (u, v) = (l(a + 0.05), l(a - 0.05));
        q3.forme(&[u[0], u[1], v[1], v[0]], hex(h), mele(h, b, 0.5));
        p.ligne(&[u[0].lerp(u[1], 0.12) + vec2(0.0, 3.0), u[0].lerp(u[1], 0.6) + vec2(0.0, 3.0)], 1.8, voile(0xFFFFFF, 0.6));
    }
    for k in [1.0, 0.52] {
        membre(&p.trait_de(3.4), &tour(k, 1.62, 0.0, 1.0), |_| 9.6, hex(h), hex(b));
    }
    // Le faîte passe sur les arceaux.
    let (u, v) = (arc(0.0, PI * 0.5, 1.0), arc(1.0, PI * 0.5, 1.0));
    barre(&p.trait_de(3.6), (u.x, u.y + 1.0), (v.x + 2.0, v.y + 1.0), 8.0, h, 0xDDB48C);
    barre(&p.trait_de(3.8), (-64.0, -7.0), (90.0, -10.0), 9.0, h, b);
    // La bouche : le goulot de filet, d'arceau en arceau.
    creux(&p.trait_de(3.0), &tour(0.0, 0.0, PI, 0.97), hex(0x64769F), hex(0x3F4D7C));
    let v = voile(0xE6EEF6, 0.75);
    semis(p, (1..12).map(|k| { let a = PI * k as f32 / 12.0; let (u, w) = (arc(0.0, a, 0.98), arc(0.0, a, 0.42)); (brin((u.x, u.y), (w.x, w.y), 1.7), v, v) }));
    for r in [0.82, 0.62, 0.42] {
        p.ligne(&tour(0.0, 0.0, PI, r), 1.9, v);
    }
    membre(&p.trait_de(3.8), &tour(0.0, -0.02, PI + 0.02, 1.0), |_| 11.0, hex(b), hex(h));
    // Le homard : ses antennes, sa grosse pince dehors, sa frimousse.
    let (r0, r1) = (hex(0xFF9C82), hex(0xDE5A56));
    let s = onde(vie, 2.2, 0.0);
    for (x, d, f) in [(-40.0f32, -1.0f32, 0.0f32), (-24.0, 1.0, 1.4)] {
        let w = 5.0 * onde(vie, 1.7, f);
        let a = courbe(&[(x, -64.0), (x + d * 9.0, -88.0), (x + d * (22.0 + w * 0.5), -101.0 + w * 0.4), (x + d * (38.0 + w), -98.0 + w)]);
        p.crayon(&a, 6.0);
        p.ligne(&a, 2.6, r0);
    }
    let g = p.plie(vec2(-50.0, -28.0), 0.1 * s, 1.0, 1.0);
    membre(&g.trait_de(4.0), &courbe(&[(-46.0, -26.0), (-60.0, -20.0), (-72.0, -28.0)]), |k| 15.0 - 2.0 * k, r1, r0);
    pince(&g.va(-72.0, -30.0).plie(Vec2::ZERO, -0.1, 1.0, 1.0).trait_de(4.0), 0.04 + 0.3 * geste(vie, 2.8, 1.1, 0.0) + 0.3 * geste(vie, 2.8, 0.7, 1.4));
    p.forme(&lisse(&[(-32.0, -76.0), (-17.0, -68.0), (-8.0, -50.0), (-9.0, -28.0), (-18.0, -13.0), (-32.0, -10.0), (-46.0, -13.0), (-55.0, -28.0), (-56.0, -50.0), (-48.0, -68.0)]), r0, r1);
    p.plein(&ellipse(-43.0, -59.0, 6.0, 3.8, -0.6, 12), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.5));
    for (y, l) in [(-23.0, 17.0), (-16.0, 12.0)] {
        p.ligne(&courbe(&[(-32.0 - l, y - 2.0), (-32.0, y + 2.0), (-32.0 + l, y - 2.0)]), 2.2, hex(0xC44A50));
    }
    for x in [-43.0f32, -21.0] {
        p.plein(&ellipse(x + (x + 32.0) * 0.45, -36.0, 4.8, 3.2, 0.0, 10), hex(0xF2616A), hex(0xF2616A));
        p.trait_de(3.0).forme(&ellipse(x, -48.0, 8.0, 8.8, 0.0, 18), WHITE, hex(0xF3EEF4));
        oeil(p, x - 1.4 + 1.6 * onde(vie, 5.0, 1.0), -47.0, 4.8, vie, 3.9);
    }
    sourire(p, -32.0, -34.0, 6.0, 2.8);
    // Son autre pince tient l'arceau.
    pince(&p.va(6.0, -34.0).plie(Vec2::ZERO, 0.4, 0.72, 0.72).trait_de(3.6), 0.12 * (1.0 + onde(vie, 3.1, 2.0)));
}

fn canot(p: &Plume, vie: Option<f32>) {
    let r = onde(vie, 3.8, 0.0);
    let ligne_d_eau = [(-84.0, -10.0), (-50.0, -3.0), (-4.0, 0.0), (40.0, -3.0), (68.0, -11.0)];
    // Son reflet, puis la coque qui tangue.
    lueur(p, -8.0 + 2.0 * r, 0.0, 98.0, 30.0, voile(0x3F8E90, 0.8));
    let q = p.va(0.0, 1.6 * onde(vie, 3.8, 1.2)).plie(vec2(-4.0, -6.0), 0.05 * r, 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    let rame = |q: &Plume, a: (f32, f32), b: (f32, f32)| {
        let (u, v) = (vec2(a.0, a.1), vec2(b.0, b.1));
        let d = (v - u).normalize();
        barre(&q.trait_de(3.6), a, b, 5.0, 0xF3D6AC, 0xD9AE84);
        membre(&q.trait_de(3.6), &(0..7).map(|k| v + d * (4.0 + 5.4 * k as f32)).collect::<Vec<_>>(), |k| 8.0 + 11.0 * (k * 1.5).sin(), hex(0xF3D6AC), hex(0xF58E7C));
        let n = d.perp() * 1.6;
        q.ligne(&[u + d * 8.0 - n, v - n], 1.6, voile(0xFFFFFF, 0.7));
    };
    let loin = courbe(&[(-104.0, -64.0), (-62.0, -72.0), (0.0, -77.0), (58.0, -75.0), (100.0, -66.0)]);
    let pres = courbe(&[(-104.0, -64.0), (-76.0, -51.0), (-30.0, -42.0), (24.0, -41.0), (72.0, -48.0)]);
    // Le dedans : le bordé du fond, ses membrures, les bancs.
    let dedans: Vec<Vec2> = epure(loin.clone()).into_iter().chain(epure(pres.clone()).into_iter().rev()).collect();
    q.forme(&dedans, hex(0xD8AC8A), hex(0x8A6260));
    semis(&q, [-66.0f32, -44.0, -20.0, 6.0, 32.0, 58.0, 80.0].map(|x| (brin((x, -71.0 - 4.0 * (1.0 - (x / 70.0).powi(2))), (x + 3.0, -50.0 - 8.0 * (x / 80.0).abs()), 3.4), voile(0x7E565A, 0.75), voile(0x7E565A, 0.3))));
    for (a, b, l) in [((-46.0, -66.0), (-38.0, -48.0), 17.0), ((26.0, -68.0), (32.0, -47.0), 18.0)] {
        q.trait_de(3.0).forme(&poly(&[a, (a.0 + l, a.1 - 1.0), (b.0 + l + 2.0, b.1), b]), hex(0xF3D6AC), hex(0xDDB48C));
    }
    membre(&q.trait_de(3.4), &loin, |_| 8.0, hex(0xF3D6AC), hex(0xDDB48C));
    // La rame du bord opposé ; un suroît jaune, oublié sur le banc.
    rame(&q.plie(vec2(-26.0, -75.0), 0.07 * onde(vie, 3.8, 2.0), 1.0, 1.0), (18.0, -53.0), (-44.0, -84.0));
    let c = q.va(27.0, 1.0).trait_de(3.2);
    c.forme(&lisse(&[(18.0, -65.0), (28.0, -71.0), (46.0, -72.0), (59.0, -66.0), (50.0, -59.0), (30.0, -58.0)]), hex(0xFFD25E), hex(0xEBA63E));
    c.forme(&lisse(&[(27.0, -66.0), (30.0, -79.0), (40.0, -83.0), (49.0, -78.0), (51.0, -67.0), (39.0, -63.0)]), hex(0xFFE58C), hex(0xF6B94C));
    c.ligne(&courbe(&[(33.0, -76.0), (38.0, -79.0), (43.0, -78.0)]), 2.4, voile(0xFFFFFF, 0.85));
    // Le tableau arrière, puis la coque à clins : chaque virure recouvre la suivante.
    q.forme(&lisse(&[(72.0, -50.0), (86.0, -58.0), (101.0, -66.0), (99.0, -48.0), (92.0, -32.0), (80.0, -18.0), (67.0, -10.0), (68.0, -30.0)]), hex(0x8CCDC0), hex(0x4E9C98));
    let quille = courbe(&ligne_d_eau);
    let virure = |k: f32| -> Vec<Vec2> { pres.iter().zip(&quille).map(|(a, b)| a.lerp(*b, k) + vec2(-6.0 * (k * PI).sin() * ((-a.x - 40.0) / 64.0).max(0.0), 0.0)).collect() };
    let coque: Vec<Vec2> = epure(pres.clone()).into_iter().chain((1..4).map(|k| virure(k as f32 / 4.0)[24])).chain(epure(quille.clone()).into_iter().rev()).chain((1..4).rev().map(|k| virure(k as f32 / 4.0)[0])).collect();
    creux(&q, &coque, hex(0xC4F0E2), hex(0x5FB0A8));
    etoffe(&q, &virure(0.06), &virure(0.3), hex(0xFFFDF4), hex(0xF1E6DC));
    for k in [0.3, 0.54, 0.78] {
        etoffe(&q, &virure(k), &virure(k + 0.1), voile(0x2F6F78, 0.34), voile(0x2F6F78, 0.0));
        q.crayon(&virure(k), 2.0);
    }
    q.ligne(&virure(0.4)[4..15], 2.6, voile(0xFFFFFF, 0.6));
    q.crayon(&coque[..].iter().rev().take(4).copied().chain([pres[0]]).collect::<Vec<_>>(), 4.0);
    membre(&q4, &pres, |_| 9.0, hex(0xF9E2BE), hex(0xDDB48C));
    q.ligne(&pres[5..18].iter().map(|v| *v - vec2(0.0, 1.8)).collect::<Vec<_>>(), 1.8, voile(0xFFFFFF, 0.8));
    // L'amarre de l'étrave, et la rame de notre bord.
    membre(&q.trait_de(2.8), &courbe(&[(-98.0, -58.0), (-106.0, -44.0), (-104.0, -26.0 + 2.0 * r), (-96.0, -8.0)]), |_| 6.0, hex(0xFFF3D8), hex(0xE6C9A2));
    q.trait_de(2.8).forme(&ellipse(-97.0, -57.0, 5.0, 5.0, 0.0, 14), hex(0xFFE9A6), hex(0xDE9A46));
    q.trait_de(3.0).forme(&arrondi(-8.0, -52.0, 13.0, 10.0, 4.0), hex(0xC9D6EA), hex(0x7F93B8));
    rame(&q.plie(vec2(-2.0, -46.0), 0.09 * onde(vie, 3.8, 0.7), 1.0, 1.0), (28.0, -86.0), (-23.0, -20.0));
    remous(p, vie, -8.0, 0.0, 78.0);
}

fn pelican(p: &Plume, vie: Option<f32>) {
    // La bitte de fonte, son aussière.
    p.forme(&arrondi(-37.0, -10.0, 74.0, 10.0, 4.0), hex(0x9DB0D4), hex(0x63749E));
    p.forme(&bords(&[&[(-21.0, -10.0), (-16.0, -22.0), (-17.0, -38.0)], &[(17.0, -38.0), (16.0, -22.0), (21.0, -10.0)]]), hex(0x8296C0), hex(0x5A6A96));
    membre(&p.trait_de(3.0), &courbe(&[(-19.0, -23.0), (0.0, -17.0), (19.0, -22.0), (32.0, -12.0), (46.0, -5.0), (62.0, -5.0)]), |_| 9.0, hex(0xFFF3D8), hex(0xE6C9A2));
    p.forme(&lisse(&[(-32.0, -40.0), (-28.0, -51.0), (0.0, -55.0), (28.0, -51.0), (32.0, -40.0), (0.0, -34.0)]), hex(0xFFD866), hex(0xEEA544));
    p.ligne(&courbe(&[(-22.0, -47.0), (-8.0, -50.4), (8.0, -50.4)]), 3.0, voile(0xFFFFFF, 0.75));
    comble(p, &[(-17.0, -40.0), (17.0, -40.0), (30.0, -8.0), (-26.0, -8.0)]);
    comble(p, &[(0.0, -78.0), (20.0, -78.0), (20.0, -50.0), (0.0, -50.0)]);
    // Il respire ; de temps en temps, il entrouvre l'aile.
    let s = onde(vie, 3.4, 0.0);
    let q = p.plie(vec2(8.0, -60.0), 0.012 * s, 1.0, 1.0 + 0.012 * onde(vie, 3.4, 1.0));
    for x in [2.0f32, 18.0] {
        barre(&p.trait_de(3.2), (x, -76.0), (x, -57.0), 4.0, 0xF08E5C, 0xF9A66C);
        p.trait_de(3.2).forme(&lisse(&[(x - 15.0, -49.0), (x - 5.0, -57.0), (x + 4.0, -57.0), (x + 7.0, -50.0), (x - 4.0, -47.0)]), hex(0xFFB67E), hex(0xEE8A58));
    }
    q.trait_de(4.0).forme(&lisse(&[(40.0, -104.0), (60.0, -104.0), (76.0, -92.0), (72.0, -85.0), (54.0, -82.0), (36.0, -86.0)]), hex(0x8494BC), hex(0x5A6A96));
    let t = q.plie(vec2(-6.0, -132.0), 0.05 * onde(vie, 4.6, 0.6), 1.0, 1.0);
    // Le poisson, dont la queue dépasse et frétille ; la poche ; le grand bec.
    let k = t.trait_de(3.4).plie(vec2(-46.0, -144.0), 0.22 * onde(vie, 0.9, 0.0) * (0.35 + 0.65 * geste(vie, 3.6, 2.2, 0.0)), 1.0, 1.0);
    k.forme(&lisse(&[(-58.0, -160.0), (-74.0, -172.0), (-70.0, -181.0), (-58.0, -174.0), (-50.0, -184.0), (-43.0, -178.0), (-50.0, -160.0)]), hex(0x9FE0DC), hex(0x5FB0BE));
    k.forme(&lisse(&[(-60.0, -162.0), (-47.0, -164.0), (-36.0, -142.0), (-48.0, -134.0)]), hex(0xBFEDE6), hex(0x74C2C8));
    let g = 1.0 + 0.13 * onde(vie, 1.8, 0.0) * (0.4 + 0.6 * geste(vie, 3.6, 2.2, 0.0));
    let b = t.plie(vec2(-44.0, -148.0), 0.0, 1.0, g);
    b.trait_de(4.0).forme(&lisse(&[(-14.0, -166.0), (-14.0, -146.0), (-24.0, -122.0), (-42.0, -112.0), (-60.0, -116.0), (-76.0, -132.0), (-52.0, -148.0)]), hex(0xFFC77A), hex(0xF1905E));
    for (x, y) in [(-32.0, -120.0), (-46.0, -119.0), (-59.0, -124.0)] {
        b.crayon(&poly(&[(x + 5.0, y - 14.0), (x + 1.0, y - 6.0), (x - 1.0, y)]), 1.8);
    }
    let (blanc, ombre) = (hex(0xFFFFFF), hex(0xDDE3F0));
    soude(&q, |q| {
        q.forme(&lisse(&[(-29.0, -112.0), (-24.0, -88.0), (-6.0, -73.0), (22.0, -70.0), (46.0, -79.0), (66.0, -92.0), (52.0, -110.0), (26.0, -130.0), (-4.0, -138.0), (-21.0, -130.0)]), blanc, ombre);
        let t = q.plie(vec2(-6.0, -132.0), 0.05 * onde(vie, 4.6, 0.6), 1.0, 1.0);
        membre(&t, &courbe(&[(-4.0, -112.0), (6.0, -134.0), (2.0, -152.0), (-8.0, -168.0)]), |k| 44.0 - 17.0 * k, blanc, blanc);
        t.forme(&ellipse(-9.0, -171.0, 18.0, 16.5, 0.0, 26), blanc, blanc);
        t.forme(&lisse(&[(-6.0, -186.0), (6.0, -190.0), (20.0, -186.0), (12.0, -181.0), (22.0, -174.0), (10.0, -172.0), (0.0, -174.0)]), blanc, blanc);
    });
    comble(&t, &[(-20.0, -160.0), (0.0, -160.0), (0.0, -118.0), (-26.0, -118.0)]);
    t.trait_de(4.0).forme(&lisse(&[(-20.0, -181.0), (-14.0, -170.0), (-19.0, -160.0), (-44.0, -146.0), (-70.0, -130.0), (-81.0, -125.0), (-83.0, -133.0), (-72.0, -144.0), (-46.0, -163.0)]), hex(0xFFE08C), hex(0xF6AE58));
    t.ligne(&courbe(&[(-27.0, -172.0), (-46.0, -158.0), (-66.0, -143.0)]), 3.0, voile(0xFFFFFF, 0.75));
    t.plein(&ellipse(-79.0, -130.0, 3.4, 3.0, 0.0, 10), hex(0xEE7C58), hex(0xEE7C58));
    // L'aile, ses rémiges sombres ; l'ombre du ventre.
    q.plein(&lisse(&[(-24.0, -96.0), (-4.0, -80.0), (22.0, -78.0), (44.0, -84.0), (22.0, -73.0), (-6.0, -76.0)]), voile(0xA9B6D6, 0.5), voile(0xA9B6D6, 0.5));
    let a = q.plie(vec2(2.0, -120.0), -0.16 * geste(vie, 7.0, 1.6, 2.0), 1.0, 1.0);
    a.forme(&lisse(&[(-10.0, -112.0), (2.0, -127.0), (22.0, -124.0), (48.0, -108.0), (72.0, -90.0), (50.0, -86.0), (22.0, -84.0), (0.0, -91.0)]), hex(0xFBFCFF), hex(0xB7C5E0));
    a.plein(&lisse(&[(36.0, -100.0), (52.0, -102.0), (67.0, -91.0), (50.0, -88.6), (28.0, -87.0)]), hex(0x7486B2), hex(0x5A6A96));
    for (x, y) in [(0.0, -102.0), (16.0, -98.0), (30.0, -96.0)] {
        a.crayon(&courbe(&[(x - 7.0, y - 7.0), (x, y), (x + 10.0, y + 1.0)]), 2.2);
    }
    // L'œil, la joue.
    t.plein(&ellipse(-14.0, -174.0, 7.6, 7.4, 0.0, 14), hex(0xFFD79A), hex(0xF9B583));
    oeil(&t, -14.4, -174.0, 4.6, vie, 4.3);
    t.plein(&ellipse(-2.0, -164.0, 5.0, 3.4, 0.0, 10), hex(0xFBBEBC), hex(0xFBBEBC));
}

fn loutre(p: &Plume, vie: Option<f32>) {
    let (clair, brun, creme) = (hex(0xD2A488), hex(0x9A7062), hex(0xFBEBD6));
    // Son reflet dans l'eau calme.
    p.plein(&lisse(&[(-74.0, -4.0), (0.0, -6.0), (72.0, -8.0), (60.0, 8.0), (10.0, 18.0), (-56.0, 14.0)]), voile(0x6D6484, 0.55), voile(0x6D6484, 0.0));
    let r = onde(vie, 3.4, 0.0);
    let q = p.va(0.0, 2.0 * onde(vie, 3.4, 1.0)).plie(vec2(0.0, -14.0), 0.035 * r, 1.0, 1.0);
    // La queue godille, les pattes battent l'air.
    membre(&q, &courbe(&[(44.0, -14.0), (62.0, -8.0), (76.0, -14.0 + 3.0 * onde(vie, 1.8, 0.0)), (84.0, -26.0 + 6.0 * onde(vie, 1.8, -0.8))]), |k| 19.0 - 11.0 * k, brun, clair);
    for (x, y, a, f) in [(50.0f32, -34.0f32, 0.5f32, 0.0f32), (36.0, -36.0, 0.05, 2.2)] {
        let c = q.trait_de(4.0).plie(vec2(x, y), a + 0.2 * onde(vie, 1.5, f), 1.0, 1.0);
        c.forme(&lisse(&[(x - 7.0, y + 10.0), (x - 10.0, y - 10.0), (x - 12.0, y - 24.0), (x - 4.0, y - 27.0), (x + 4.0, y - 27.0), (x + 12.0, y - 24.0), (x + 10.0, y - 10.0), (x + 7.0, y + 10.0)]), hex(0xB98A74), brun);
        c.plein(&ellipse(x, y - 12.0, 5.4, 7.0, 0.0, 14), hex(0xF2B9A8), hex(0xF2B9A8));
        for d in [-4.0, 4.0] {
            c.crayon(&poly(&[(x + d, y - 25.0), (x + d * 0.8, y - 19.0)]), 2.0);
        }
    }
    // Le corps, sur le dos ; le ventre crème.
    q.forme(&lisse(&[(-66.0, -14.0), (-46.0, -36.0), (-14.0, -47.0), (20.0, -46.0), (46.0, -36.0), (60.0, -18.0), (44.0, -4.0), (4.0, 1.0), (-40.0, 0.0)]), clair, brun);
    q.plein(&lisse(&[(-34.0, -26.0), (-10.0, -42.0), (20.0, -41.0), (42.0, -30.0), (44.0, -18.0), (12.0, -12.0), (-24.0, -14.0)]), creme, hex(0xEFD2B8));
    for (x, y) in [(28.0, -22.0), (-14.0, -20.0), (8.0, -17.0)] {
        q.ligne(&poly(&[(x - 4.0, y - 2.0), (x, y + 1.0), (x + 4.0, y - 2.0)]), 1.8, hex(0xD8B096));
    }
    // Un coquillage, tenu à deux pattes.
    let m = 2.6 * onde(vie, 1.5, 0.6);
    let c = q.va(12.0, -50.0 + m * 0.5).plie(Vec2::ZERO, 0.1 * onde(vie, 1.5, 0.0) + 0.1, 1.0, 1.0);
    let bord: Vec<Vec2> = (0..=24).map(|i| { let a = PI * (1.12 - 1.24 * i as f32 / 24.0); let r = 22.0 + 2.0 * (a * 6.0).sin().abs(); vec2(r * a.cos(), -4.0 - r * a.sin()) }).chain([vec2(9.0, 8.0), vec2(-9.0, 8.0)]).collect();
    c.trait_de(3.8).forme(&bord, hex(0xFFC2AE), hex(0xEE7F78));
    for a in [0.55f32, 1.06, 1.57, 2.08, 2.59] {
        c.ligne(&[vec2(3.0 * a.cos(), 2.0), vec2(18.0 * a.cos(), -4.0 - 18.0 * a.sin())], 2.2, hex(0xFFE9DC));
    }
    for (x, d, f) in [(-14.0f32, 1.0f32, 0.0f32), (40.0, -1.0, 1.0)] {
        membre(&q.trait_de(4.0), &courbe(&[(x, -26.0), (x + 3.0 * d, -38.0), (x + d * 13.0, -46.0 + m * (1.0 - f) + m * 0.4)]), |k| 15.0 - 2.0 * k, brun, clair);
    }
    // La tête, tournée vers nous.
    let h = q.plie(vec2(-46.0, -30.0), -0.08 + 0.04 * onde(vie, 4.2, 0.5), 1.0, 1.0);
    for x in [-71.0f32, -27.0] {
        h.trait_de(3.8).forme(&ellipse(x, -67.0, 8.0, 8.0, 0.0, 16), clair, brun);
        h.rond(x, -67.0, 3.6, hex(0xF2B9A8));
    }
    h.forme(&lisse(&[(-49.0, -76.0), (-30.0, -70.0), (-21.0, -52.0), (-22.0, -36.0), (-34.0, -22.0), (-49.0, -18.0), (-65.0, -22.0), (-77.0, -36.0), (-78.0, -52.0), (-69.0, -70.0)]), hex(0xDDB095), hex(0xAC7F6C));
    h.plein(&ellipse(-59.0, -67.0, 7.0, 3.8, -0.35, 12), voile(0xFFFFFF, 0.55), voile(0xFFFFFF, 0.35));
    h.plein(&lisse(&[(-49.0, -46.0), (-36.0, -47.0), (-26.0, -38.0), (-32.0, -26.0), (-49.0, -21.0), (-67.0, -26.0), (-73.0, -38.0), (-62.0, -47.0)]), creme, hex(0xF5DEC8));
    h.plein(&lisse(&[(-56.0, -45.0), (-49.0, -47.0), (-42.0, -45.0), (-46.0, -39.0), (-49.0, -37.6), (-52.0, -39.0)]), p.encre, p.encre);
    for d in [-4.6, 4.6] {
        h.crayon(&courbe(&[(-53.6 + d, -35.6), (-49.0 + d, -31.6), (-44.4 + d, -35.6)]), 2.6);
    }
    for x in [-62.0f32, -36.0] {
        oeil(&h, x, -51.0, 4.4, vie, 3.6);
        h.plein(&ellipse(x + (x + 49.0) * 0.55, -41.0, 5.0, 3.4, 0.0, 10), hex(0xF7AFA6), hex(0xF7AFA6));
        for y in [-36.0f32, -31.0] {
            let d = (x + 49.0).signum();
            h.crayon(&poly(&[(x + 5.0 * d, y), (x + 17.0 * d, y - 2.0 + (y + 34.0))]), 1.5);
        }
    }
    // L'eau par-dessus.
    p.plein(&lisse(&[(-78.0, -5.0), (-30.0, -1.0), (20.0, -3.0), (74.0, -8.0), (62.0, 6.0), (8.0, 10.0), (-56.0, 8.0)]), voile(0x9CC6DE, 0.6), voile(0x9CC6DE, 0.0));
    remous(p, vie, -6.0, -1.0, 72.0);
}

fn scaphandre(p: &Plume, vie: Option<f32>) {
    let (toile, pli) = (hex(0xFCEBCB), hex(0xD8B68E));
    let (cuivre, rouille) = (hex(0xFFD0A2), hex(0xC67E58));
    let b = onde(vie, 3.6, 0.0);
    // Le tuyau d'air, derrière lui, jusqu'au sol.
    let d = 2.0 * onde(vie, 3.6, 0.8);
    membre(&p.trait_de(3.6), &courbe(&[(-26.0, -212.0), (-48.0, -210.0), (-59.0 + d, -178.0), (-56.0 + d, -130.0), (-60.0 + d, -70.0), (-56.0, -26.0), (-44.0, -8.0)]), |_| 11.0, hex(0xF58E7C), hex(0xD9605C));
    let q = p.plie(vec2(0.0, -20.0), 0.012 * b, 1.0, 1.0 + 0.008 * onde(vie, 3.6, 1.2));
    // Les jambes bouffantes, les semelles de plomb.
    for s in [-1.0f32, 1.0] {
        membre(p, &poly(&[(s * 17.0, -92.0), (s * 22.0, -58.0), (s * 22.0, -26.0)]), |k| 38.0 - 4.0 * k + 4.0 * (k * PI).sin(), toile, pli);
        p.ligne(&courbe(&[(s * 22.0 - 11.0, -36.0), (s * 22.0, -32.0), (s * 22.0 + 10.0, -36.0)]), 2.2, hex(0xB98F70));
        p.forme(&bords(&[&[(s * 22.0 - 16.0, -9.0), (s * 23.0 - 15.0, -22.0), (s * 23.0, -29.0), (s * 23.0 + 15.0, -22.0), (s * 22.0 + 16.0, -9.0)]]), hex(0xB9876C), hex(0x8E6258));
        p.forme(&arrondi(s * 23.0 - 20.0, -11.0, 40.0, 11.0, 4.0), hex(0xAEBBD8), hex(0x74839F));
        p.ligne(&poly(&[(s * 23.0 - 9.0, -20.0), (s * 23.0 + 8.0, -20.0)]), 3.0, hex(0xF0C79C));
    }
    // Le corps.
    q.forme(&lisse(&[(-32.0, -152.0), (32.0, -152.0), (39.0, -126.0), (37.0, -96.0), (28.0, -80.0), (0.0, -76.0), (-28.0, -80.0), (-37.0, -96.0), (-39.0, -126.0)]), toile, pli);
    q.plein(&lisse(&[(20.0, -146.0), (32.0, -140.0), (35.0, -112.0), (30.0, -84.0), (16.0, -80.0), (24.0, -110.0)]), voile(0xA9745E, 0.26), voile(0xA9745E, 0.26));
    // La ceinture et ses plombs, le plomb de poitrine.
    membre(&q.trait_de(3.4), &poly(&[(-37.0, -98.0), (-16.0, -93.0), (16.0, -93.0), (37.0, -98.0)]), |_| 11.0, hex(0xB9876C), hex(0x9E6F60));
    for (x, y) in [(-27.0f32, -96.0f32), (27.0, -96.0)] {
        q.trait_de(3.0).forme(&arrondi(x - 7.0, y - 7.0, 14.0, 17.0, 3.0), hex(0xAEBBD8), hex(0x74839F));
    }
    q.trait_de(3.0).forme(&arrondi(-8.0, -101.0, 16.0, 15.0, 3.0), hex(0xFFE9A6), hex(0xDE9A46));
    q.trait_de(3.2).forme(&lisse(&[(0.0, -107.0), (-13.0, -117.0), (-14.0, -128.0), (0.0, -128.0), (14.0, -128.0), (13.0, -117.0)]), hex(0xC4CFE6), hex(0x8292B6));
    // Une pièce cousue au genou.
    let c = p.plie(vec2(-23.0, -60.0), 0.16, 1.0, 1.0);
    c.plein(&arrondi(-32.0, -68.0, 18.0, 17.0, 3.0), hex(0xA8C8E8), hex(0x7FA6D2));
    semis(&c, (0..12).map(|k| { let (i, j) = (k / 4, k % 4); let u = 2.0 + 4.6 * i as f32; let (x, y) = match j { 0 => (-32.0 + u, -68.0), 1 => (-14.0, -68.0 + u), 2 => (-32.0 + u, -51.0), _ => (-32.0, -68.0 + u) }; (ellipse(x + 1.6, y + 1.0, 1.3, 1.3, 0.0, 6), p.encre, p.encre) }));
    // Un bras le long du corps, l'autre levé : il salue. Des moufles de cuir, des manchettes de cuivre.
    let gant = |g: &Plume| {
        g.trait_de(4.0).forme(&lisse(&[(-10.0, 2.0), (-12.0, -12.0), (-9.0, -25.0), (0.0, -30.0), (7.0, -24.0), (8.0, -13.0), (15.0, -19.0), (18.0, -12.0), (12.0, -2.0), (8.0, 3.0)]), hex(0xD9A78A), hex(0xA9766A));
        g.trait_de(3.4).forme(&arrondi(-12.0, -2.0, 23.0, 8.5, 3.0), cuivre, rouille);
    };
    let g = q.plie(vec2(-34.0, -140.0), 0.03 * b, 1.0, 1.0);
    gant(&g.va(-50.0, -104.0).plie(Vec2::ZERO, PI - 0.06, -1.0, 1.0));
    membre(&g.trait_de(4.2), &courbe(&[(-32.0, -140.0), (-46.0, -130.0), (-50.0, -110.0)]), |k| 27.0 - 4.0 * k, toile, mele(0xFCEBCB, 0xD8B68E, 0.6));
    let w = 0.3 * onde(vie, 1.5, 0.0) * geste(vie, 6.0, 3.6, 0.0).min(0.6);
    let (coude, main) = (vec2(44.0, -121.0), vec2(44.0, -121.0) + Vec2::from_angle(-1.46 + w) * 32.0);
    gant(&q.va(main.x, main.y).plie(Vec2::ZERO, 0.06 + w, -0.94, 0.94));
    membre(&q.trait_de(4.2), &courbe(&[(28.0, -140.0), (coude.x - 11.0, coude.y - 5.0), (coude.x - 1.0, coude.y - 4.0), (coude.x * 0.6 + main.x * 0.4 + 2.0, coude.y * 0.6 + main.y * 0.4), (main.x, main.y + 3.0)]), |k| 27.0 - 4.0 * k, mele(0xFCEBCB, 0xD8B68E, 0.45), toile);
    q.crayon(&courbe(&[(coude.x - 14.0, coude.y - 9.0), (coude.x - 6.0, coude.y - 5.0), (coude.x, coude.y - 9.0)]), 2.2);
    // La pèlerine de cuivre et ses boulons.
    q.forme(&lisse(&[(-37.0, -146.0), (-34.0, -162.0), (-18.0, -170.0), (18.0, -170.0), (34.0, -162.0), (37.0, -146.0), (22.0, -137.0), (0.0, -134.0), (-22.0, -137.0)]), cuivre, rouille);
    semis(&q, [(-30.0, -148.0), (-18.0, -143.0), (-6.0, -140.6), (6.0, -140.6), (18.0, -143.0), (30.0, -148.0)].map(|(x, y)| (ellipse(x, y, 2.4, 2.4, 0.0, 8), hex(0xFFF0D0), hex(0x9C5C48))));
    // Le casque : sa vanne, sa boule, ses hublots.
    q.trait_de(3.4).forme(&arrondi(-8.0, -240.0, 16.0, 10.0, 3.0), hex(0xFFE9A6), hex(0xDE9A46));
    q.forme(&ellipse(0.0, -197.0, 38.0, 36.0, 0.0, 36), hex(0xFFDDB4), hex(0xC67E58));
    q.plein(&lisse(&[(14.0, -228.0), (30.0, -212.0), (34.0, -194.0), (26.0, -174.0), (12.0, -166.0), (26.0, -190.0)]), voile(0x8C4A44, 0.3), voile(0x8C4A44, 0.3));
    q.plein(&ellipse(-20.0, -220.0, 9.0, 4.6, -0.75, 14), voile(0xFFFFFF, 0.85), voile(0xFFFFFF, 0.6));
    for s in [-1.0f32, 1.0] {
        q.trait_de(3.2).forme(&ellipse(s * 33.0, -198.0, 5.6, 11.0, 0.0, 18), hex(0xFFE9A6), hex(0xDE9A46));
        q.plein(&ellipse(s * 33.6, -198.0, 2.6, 7.0, 0.0, 12), hex(0x5B74A8), hex(0x3F5486));
    }
    q.trait_de(4.0).forme(&ellipse(0.0, -195.0, 25.0, 25.0, 0.0, 32), hex(0xFFE9A6), hex(0xDE9A46));
    semis(&q, (0..8).map(|k| { let v = Vec2::from_angle(k as f32 * TAU / 8.0 + 0.39) * 21.6; (ellipse(v.x, -195.0 + v.y, 1.9, 1.9, 0.0, 8), hex(0xA8683E), hex(0xA8683E)) }));
    q.trait_de(3.2).forme(&ellipse(0.0, -195.0, 17.6, 17.6, 0.0, 26), hex(0x86A8D8), hex(0x46619A));
    if let Some(t) = vie {
        // Surprise : le casque est plein d'eau, et habité.
        q.plein(&(0..=14).map(|k| { let u = k as f32 / 14.0 * PI - 0.35 * (1.0 - k as f32 / 7.0); vec2(16.0 * u.cos(), -195.0 + 16.0 * u.sin() + if k == 0 || k == 14 { 0.8 * (t * 2.0).sin() } else { 0.0 }) }).collect::<Vec<_>>(), voile(0x9FE0EA, 0.75), voile(0x5FB0D0, 0.75));
        let (u, sens) = ((t * 0.9).sin(), if (t * 0.9).cos() > 0.0 { -1.0 } else { 1.0 });
        let k = q.va(6.0 * u, -192.0 + 1.6 * (t * 2.1).sin()).plie(Vec2::ZERO, 0.0, sens, 1.0);
        k.plein(&poly(&[(5.0, 0.0), (11.0, -5.0), (9.6, 0.0), (11.0, 5.0)]), hex(0xFFC46A), hex(0xF79A4E));
        k.plein(&ellipse(0.0, 0.0, 7.4, 5.2, 0.0, 16), hex(0xFFD98A), hex(0xF58E5A));
        k.ligne(&poly(&[(1.6, -4.0), (2.2, 0.0), (1.6, 4.0)]), 2.2, hex(0xFFFBF2));
        k.rond(-3.6, -1.0, 1.4, p.encre);
        for j in 0..3 {
            let v = (t * 0.45 + j as f32 / 3.0).fract();
            q.plein(&ellipse(-8.0 + 8.0 * j as f32 + 1.4 * (v * 9.0).sin(), -184.0 - 18.0 * v, 1.3 + 0.7 * v, 1.3 + 0.7 * v, 0.0, 8), voile(0xFFFFFF, 0.9 * (v * PI).sin()), voile(0xFFFFFF, 0.9 * (v * PI).sin()));
        }
    }
    q.ligne(&courbe(&[(-11.6, -194.0), (-10.0, -203.0), (-2.0, -207.4)]), 3.4, voile(0xFFFFFF, 0.9));
}

fn phare(p: &Plume, vie: Option<f32>) {
    // Le reflet de la tour, tremblé, puis les deux faisceaux qui tournent.
    p.plein(&lisse(&[(-64.0, 0.0), (0.0, 2.0), (66.0, 0.0), (44.0, 14.0), (0.0, 22.0), (-44.0, 14.0)]), voile(0x6D7CA4, 0.5), voile(0x6D7CA4, 0.0));
    semis(p, (0..6).map(|k| { let (y, d) = (12.0 + 7.0 * k as f32, 2.0 * onde(vie, 2.6, k as f32 * 1.3)); let a = 0.5 - 0.08 * k as f32; let c = voile(if k % 2 == 0 { 0xE8867C } else { 0xFFFDF8 }, a); (ellipse(-8.0 + d, y, 25.0 - 1.6 * k as f32, 2.6, 0.0, 12), c, c) }));
    let u = vie.map_or(0.9, |t| (t * 0.7).cos());
    if vie.is_some() {
        for s in [-1.0f32, 1.0] {
            let (l, a) = (s * u * 250.0, 0.62 * (0.35 + 0.65 * u.abs()));
            let (h, z) = (voile(0xFFF2B4, a), voile(0xFFF2B4, 0.0));
            let v = 1.0 + 0.5 * s * (vie.unwrap_or(0.0) * 0.7).sin();
            etoffe(p, &poly(&[(-8.0, -243.0), (-8.0, -231.0)]), &poly(&[(-8.0 + l, -237.0 - 34.0 * v), (-8.0 + l, -237.0 + 34.0 * v)]), h, z);
        }
    }
    lueur(p, -8.0, -237.0, 58.0 + 24.0 * (1.0 - u.abs()), 52.0 + 20.0 * (1.0 - u.abs()), voile(0xFFF0A8, 0.8));
    // Le rocher.
    p.forme(&lisse(&[(-68.0, -2.0), (-66.0, -20.0), (-54.0, -32.0), (-44.0, -46.0), (-16.0, -54.0), (30.0, -50.0), (52.0, -38.0), (62.0, -24.0), (69.0, -4.0), (40.0, 2.0), (-40.0, 3.0)]), hex(0xD3D3E4), hex(0x8089AE));
    for f in [&[(-64.0, -8.0), (-60.0, -19.0), (-46.0, -26.0), (-34.0, -20.0), (-38.0, -6.0)][..], &[(-26.0, -8.0), (-22.0, -26.0), (-4.0, -30.0), (12.0, -20.0), (6.0, -5.0)], &[(20.0, -6.0), (26.0, -22.0), (42.0, -28.0), (58.0, -18.0), (62.0, -5.0)]] {
        p.plein(&poly(f), voile(0xF4F1F8, 0.7), voile(0xA9AECB, 0.3));
    }
    // La maison du gardien.
    p.trait_de(3.8).forme(&arrondi(47.0, -97.0, 9.0, 16.0, 2.0), hex(0xE9A79C), hex(0xC97A78));
    p.trait_de(3.8).forme(&boite(18.0, -74.0, 42.0, 30.0), hex(0xFFFDF8), hex(0xDDE0EC));
    p.trait_de(3.8).forme(&poly(&[(12.0, -74.0), (20.0, -90.0), (55.0, -90.0), (58.0, -88.0), (65.0, -75.0), (63.0, -71.0), (14.0, -71.0)]), hex(0x8FB4DC), hex(0x5F86B8));
    p.trait_de(2.8).forme(&boite(38.0, -65.0, 13.0, 12.0), hex(0xFFE9A0), hex(0xFFC96C));
    p.crayon(&poly(&[(44.5, -65.0), (44.5, -53.0)]), 2.0);
    // La tour : blanche, trois larges bandes rouges ; elle s'évase vers le pied.
    let larg = |y: f32| 20.0 + 13.0 * ((y + 216.0) / 172.0).max(0.0).powf(1.5);
    let bord = |a: f32, b: f32, s: f32| -> Vec<Vec2> { (0..=6).map(|k| a + (b - a) * k as f32 / 6.0).map(|y| vec2(-8.0 + s * larg(y), y)).collect() };
    let arc = |y: f32| -> Vec<Vec2> { (1..6).map(|k| { let u = 1.0 - k as f32 / 3.0; vec2(-8.0 + u * larg(y), y + 6.0 * (1.0 - u * u).sqrt()) }).collect() };
    let anneau = |a: f32, b: f32| -> Vec<Vec2> { let mut haut = arc(a); haut.reverse(); haut.insert(0, vec2(-8.0 - larg(a), a)); haut.into_iter().chain(bord(a, b, 1.0)).chain(arc(b)).chain(bord(a, b, -1.0).into_iter().rev()).collect() };
    p.forme(&anneau(-216.0, -44.0), hex(0xFFFFFF), hex(0xE4E6F0));
    for (a, b) in [(-196.0, -164.0), (-134.0, -100.0), (-70.0, -44.0)] {
        p.trait_de(2.4).forme(&anneau(a, b), hex(0xFB9A8A), hex(0xDE5C5C));
    }
    etoffe(p, &bord(-212.0, -46.0, 0.42), &bord(-212.0, -46.0, 0.94), voile(0x4A4F86, 0.0), voile(0x4A4F86, 0.34));
    p.ligne(&bord(-206.0, -80.0, -0.62), 4.0, voile(0xFFFFFF, 0.8));
    for (y, l) in [(-176.0, 4.6), (-112.0, 5.2)] {
        p.trait_de(2.8).forme(&arrondi4(-8.0 - l, y, 2.0 * l, 15.0, [l, l, 1.0, 1.0]), hex(0xFFEBA0), hex(0xF8BC64));
    }
    p.trait_de(3.4).forme(&arrondi4(-17.0, -72.0, 18.0, 30.0, [9.0, 9.0, 1.0, 1.0]), hex(0x8CCDC0), hex(0x4E9C98));
    p.rond(-3.0, -56.0, 1.8, hex(0xFFE08A));
    // La galerie, la lanterne, le dôme.
    p.trait_de(3.8).forme(&poly(&[(-30.0, -213.0), (-22.0, -206.0), (6.0, -206.0), (14.0, -213.0)]), hex(0x9DB0D4), hex(0x63749E));
    p.trait_de(3.8).forme(&boite(-24.0, -254.0, 32.0, 32.0), hex(0xFFF8CC), hex(0xFFD670));
    lueur(p, -8.0, -237.0, 17.0, 17.0, voile(0xFFFFFF, 0.95));
    for x in [-15.0, -1.0] {
        p.crayon(&poly(&[(x, -252.0), (x, -224.0)]), 2.2);
    }
    p.trait_de(3.8).forme(&arrondi(-41.0, -223.0, 66.0, 10.0, 4.0), hex(0xAEBFE0), hex(0x6C7DA8));
    for k in 0..5 {
        p.crayon(&poly(&[(-37.0 + 14.5 * k as f32, -236.0), (-37.0 + 14.5 * k as f32, -224.0)]), 2.4);
    }
    barre(&p.trait_de(2.6), (-38.0, -236.0), (22.0, -236.0), 2.4, 0xE9F0FA, 0xB9C8E2);
    p.trait_de(3.0).forme(&ellipse(-8.0, -281.0, 5.0, 7.0, 0.0, 16), hex(0xFFE9A6), hex(0xDE9A46));
    p.trait_de(4.0).forme(&bords(&[&[(-31.0, -253.0), (-25.0, -266.0), (-8.0, -276.0), (9.0, -266.0), (15.0, -253.0)]]), hex(0xFB9A8A), hex(0xDE5C5C));
    p.ligne(&courbe(&[(-22.0, -260.0), (-17.0, -266.0), (-10.0, -270.0)]), 3.0, voile(0xFFFFFF, 0.8));
    remous(p, vie, 0.0, 0.0, 60.0);
}

fn grue(p: &Plume, vie: Option<f32>) {
    let (jaune, ocre) = (0xFFE07C, 0xF0A544);
    let q = p.trait_de(4.0);
    // Le portique : les jambes du fond, puis celles de devant, sur leurs chariots.
    for (a, b) in [((-2.0, -128.0), (-12.0, -20.0)), ((74.0, -128.0), (92.0, -20.0))] {
        barre(&q, a, b, 9.0, 0xE9A24E, 0xCB7F48);
    }
    barre(&q, (-8.0, -62.0), (86.0, -62.0), 6.0, 0xCB7F48, 0xCB7F48);
    barre(&q, (-16.0, -98.0), (10.0, -126.0), 5.0, ocre, ocre);
    barre(&q, (74.0, -98.0), (48.0, -126.0), 5.0, ocre, ocre);
    for (a, b) in [((-16.0, -128.0), (-34.0, -18.0)), ((66.0, -128.0), (76.0, -18.0))] {
        barre(&p.trait_de(4.4), a, b, 13.0, jaune, ocre);
        p.ligne(&poly(&[(a.0 * 0.96 + b.0 * 0.04 - 3.5, -118.0), (a.0 * 0.4 + b.0 * 0.6 - 3.5, -60.0)]), 2.8, voile(0xFFFFFF, 0.8));
    }
    comble(&q, &[(-24.0, -110.0), (0.0, -110.0), (-9.0, -20.0), (-32.0, -20.0)]);
    comble(&q, &[(68.0, -110.0), (78.0, -110.0), (93.0, -20.0), (76.0, -20.0)]);
    for x in [-34.0f32, 78.0] {
        for d in [-12.0, 12.0] {
            q.trait_de(3.4).forme(&ellipse(x + d, -7.0, 7.4, 7.4, 0.0, 18), hex(0xB9C6E0), hex(0x74839F));
            p.rond(x + d, -7.0, 2.4, p.encre);
        }
        let c = arrondi(x - 24.0, -25.0, 48.0, 14.0, 4.0);
        q.forme(&c, hex(jaune), hex(ocre));
        semis(p, (0..4).map(|k| { let u = x - 19.0 + 11.0 * k as f32; (poly(&[(u, -14.0), (u + 5.0, -22.0), (u + 10.0, -22.0), (u + 5.0, -14.0)]), hex(0x56648E), hex(0x56648E)) }));
    }
    // La flèche, ses croisillons, ses haubans ; elle part derrière la cabine.
    let (pied, bout) = (vec2(22.0, -190.0), vec2(-72.0, -358.0));
    let d = (bout - pied).normalize();
    let n = d.perp();
    let sur = |k: f32, s: f32| pied.lerp(bout, k) + n * s * (13.0 - 7.0 * k);
    let mat = vec2(46.0, -296.0);
    for k in [0.98, 0.55] {
        let v = sur(k, 1.0);
        q.trait_de(0.8).tige(&[mat, v], 2.0, hex(0x6C7DA8));
    }
    q.trait_de(0.8).tige(&[mat, vec2(94.0, -190.0)], 2.0, hex(0x6C7DA8));
    barre(&q, (30.0, -196.0), (mat.x, mat.y), 6.0, ocre, jaune);
    barre(&q, (72.0, -196.0), (mat.x, mat.y), 6.0, ocre, jaune);
    barre(&q, (38.0, -240.0), (58.0, -240.0), 3.6, ocre, ocre);
    q.forme(&[sur(0.0, -1.0), sur(1.0, -1.0), sur(1.0, 1.0), sur(0.0, 1.0)], hex(jaune), hex(ocre));
    semis(p, (0..11).map(|k| {
        let (u, s) = (0.03 + 0.087 * k as f32, if k % 2 == 0 { 0.52 } else { -0.52 });
        (vec![sur(u, -s), sur(u + 0.122, -s), sur(u + 0.061, s)], hex(0x9A6A5C), hex(0x9A6A5C))
    }));
    q.trait_de(3.4).forme(&ellipse(bout.x, bout.y - 2.0, 9.0, 9.0, 0.0, 20), hex(0xC4CFE6), hex(0x74839F));
    p.rond(bout.x, bout.y - 2.0, 2.8, p.encre);
    // Le feu de la flèche luit doucement.
    let f = 0.5 + 0.5 * onde(vie, 2.8, 0.0);
    q.trait_de(3.0).forme(&arrondi(bout.x - 4.5, bout.y - 19.0, 9.0, 9.0, 4.0), hex(0xFF9A88), hex(0xE25C5C));
    if vie.is_some() {
        lueur(p, bout.x, bout.y - 14.0, 26.0, 26.0, voile(0xFF9C86, 0.75 * f));
    }
    // La caisse monte, descend et se balance au bout du câble.
    let h = 10.0 * onde(vie, 6.4, 0.0);
    let c = p.plie(vec2(bout.x, bout.y), 0.045 * onde(vie, 3.2, 0.7), 1.0, 1.0);
    let c4 = c.trait_de(4.0);
    let x = bout.x - 5.0;
    for &d in if muet(p) { &[0.5f32][..] } else { &[-2.6, 3.6] } {
        c.trait_de(0.8).tige(&poly(&[(x + d, -356.0), (x + d, -238.0 - h)]), 1.8, hex(0x6C7DA8));
    }
    for d in [-25.0f32, 25.0] {
        c.trait_de(2.0).tige(&poly(&[(x, -216.0 - h), (x + d, -192.0 - h)]), 2.4, hex(0xF6DCAE));
    }
    c4.trait_de(3.4).forme(&lisse(&[(x - 9.0, -238.0 - h), (x + 9.0, -238.0 - h), (x + 8.0, -224.0 - h), (x + 1.0, -214.0 - h), (x - 7.0, -224.0 - h)]), hex(0xFF9A88), hex(0xDE5C5C));
    c4.forme(&arrondi(x - 30.0, -192.0 - h, 60.0, 46.0, 3.0), hex(0xF0D0A6), hex(0xC4946E));
    semis(&c, [(-10.0, 0.0), (10.0, 0.0)].map(|(d, _)| (brin((x + d, -190.0 - h), (x + d, -148.0 - h), 2.0), p.encre, p.encre)));
    for y in [-184.0f32, -154.0] {
        c.trait_de(2.6).forme(&arrondi(x - 30.0, y - 4.5 - h, 60.0, 9.0, 2.0), hex(0xF9E0BC), hex(0xDDB48C));
    }
    c.trait_de(2.4).forme(&etoile(x, -169.0 - h, 9.0, 0.5, 5, 0.0), hex(0xFFB59E), hex(0xF07C74));
    // Le contrepoids, la plate-forme, la tourelle.
    q.forme(&arrondi(66.0, -198.0, 40.0, 32.0, 5.0), hex(0xB9C6E0), hex(0x7C8CB4));
    semis(p, (0..3).map(|k| { let u = 72.0 + 10.0 * k as f32; (poly(&[(u, -172.0), (u + 5.0, -181.0), (u + 10.0, -181.0), (u + 5.0, -172.0)]), hex(jaune), hex(jaune)) }));
    q.forme(&poly(&[(4.0, -140.0), (10.0, -154.0), (56.0, -154.0), (62.0, -140.0)]), hex(0x9DB0D4), hex(0x63749E));
    p.forme(&arrondi(-32.0, -143.0, 114.0, 18.0, 5.0), hex(jaune), hex(ocre));
    p.ligne(&poly(&[(-24.0, -137.6), (66.0, -137.6)]), 2.8, voile(0xFFFFFF, 0.75));
    semis(p, (0..8).map(|k| (ellipse(-22.0 + 13.4 * k as f32, -130.0, 1.8, 1.8, 0.0, 6), hex(0xB87838), hex(0xB87838))));
    // La cabine et sa grande vitre.
    q.forme(&arrondi(30.0, -200.0, 44.0, 48.0, 4.0), hex(0xFB9A8A), hex(0xDE5C5C));
    for y in [-184.0, -176.0, -168.0] {
        p.crayon(&poly(&[(48.0, y), (66.0, y)]), 2.2);
    }
    p.forme(&bords(&[&[(-10.0, -152.0), (-16.0, -174.0), (-10.0, -206.0)], &[(-10.0, -206.0), (38.0, -206.0)], &[(38.0, -206.0), (38.0, -152.0)]]), hex(0xFFFDF6), hex(0xE6DEE0));
    q.trait_de(3.2).forme(&bords(&[&[(-7.0, -170.0), (-9.0, -180.0), (-5.0, -198.0)], &[(-5.0, -198.0), (12.0, -198.0)], &[(12.0, -198.0), (12.0, -170.0)]]), hex(0xDDF3FA), hex(0x8CBFE0));
    q.trait_de(3.2).forme(&boite(18.0, -198.0, 13.0, 28.0), hex(0xDDF3FA), hex(0x8CBFE0));
    p.ligne(&poly(&[(-2.0, -178.0), (6.0, -193.0)]), 3.0, voile(0xFFFFFF, 0.9));
    p.crayon(&poly(&[(19.0, -162.0), (30.0, -162.0)]), 2.2);
    q.forme(&arrondi(-20.0, -213.0, 64.0, 10.0, 4.0), hex(0xFB9A8A), hex(0xDE5C5C));
}

/// Le pêcheur du chalutier : un chat en ciré, son pied en (0, 0), derrière le pavois. `m` : sa patte levée.
fn matou(p: &Plume, vie: Option<f32>, m: f32) {
    let q = p.trait_de(3.6);
    let (gris, fonce) = (hex(0xC4BED4), hex(0x9A92B4));
    membre(&q, &courbe(&[(10.0, -18.0), (24.0, -26.0), (30.0 + 5.0 * m, -46.0)]), |_| 11.0, hex(0xFFD35E), hex(0xFFDF84));
    q.forme(&ellipse(30.0 + 5.6 * m, -50.0, 6.6, 6.6, 0.0, 16), hex(0xF1ECF6), gris);
    q.forme(&lisse(&[(-15.0, 2.0), (-16.0, -16.0), (-8.0, -30.0), (8.0, -30.0), (16.0, -16.0), (15.0, 2.0)]), hex(0xFFDF84), hex(0xEFA93E));
    p.crayon(&poly(&[(0.0, -26.0), (0.0, 0.0)]), 2.0);
    q.forme(&lisse(&[(-18.0, -42.0), (-14.0, -54.0), (0.0, -58.0), (14.0, -54.0), (18.0, -42.0), (12.0, -31.0), (0.0, -28.0), (-12.0, -31.0)]), gris, fonce);
    p.plein(&lisse(&[(0.0, -44.0), (9.0, -40.0), (8.0, -33.0), (0.0, -30.5), (-8.0, -33.0), (-9.0, -40.0)]), hex(0xFFFFFF), hex(0xECE6F2));
    for d in [-1.0f32, 1.0] {
        q.forme(&lisse(&[(d * 23.0, -48.0), (d * 24.0, -62.0), (d * 21.0, -73.0), (d * 12.0, -68.0), (d * 4.0, -58.0)]), gris, fonce);
        p.plein(&lisse(&[(d * 20.0, -54.0), (d * 19.6, -65.0), (d * 13.0, -61.0)]), hex(0xF7B9BE), hex(0xF7B9BE));
    }
    q.forme(&lisse(&[(-26.0, -48.0), (-16.0, -54.0), (0.0, -56.0), (16.0, -54.0), (26.0, -48.0), (14.0, -47.0), (0.0, -49.0), (-14.0, -47.0)]), hex(0xFFD35E), hex(0xEFA93E));
    q.forme(&lisse(&[(-15.0, -53.0), (-12.0, -66.0), (0.0, -71.0), (12.0, -66.0), (15.0, -53.0), (0.0, -51.0)]), hex(0xFFE99A), hex(0xF8BC4C));
    p.ligne(&courbe(&[(-8.0, -61.0), (-5.0, -66.0), (1.0, -67.0)]), 2.6, voile(0xFFFFFF, 0.85));
    for x in [-8.0, 8.0] {
        oeil(p, x, -41.0, 2.8, vie, 3.3);
    }
    p.plein(&poly(&[(-2.6, -38.4), (2.6, -38.4), (0.0, -35.6)]), hex(0xF08E98), hex(0xF08E98));
    for d in [-2.3, 2.3] {
        p.crayon(&courbe(&[(d - 2.3, -35.0), (d, -33.0), (d + 2.3, -35.0)]), 1.6);
        p.plein(&ellipse(d * 5.4, -35.6, 2.8, 1.9, 0.0, 10), hex(0xF7B9BE), hex(0xF7B9BE));
    }
}

fn chalutier(p: &Plume, vie: Option<f32>) {
    let r = onde(vie, 4.4, 0.0);
    // Son reflet dans l'eau lisse.
    lueur(p, -8.0 + 2.0 * r, 2.0, 130.0, 50.0, voile(0x3F6BAE, 0.7));
    lueur(p, -8.0, 0.0, 118.0, 17.0, voile(0xD9605C, 0.75));
    let q = p.va(0.0, 2.0 * onde(vie, 4.4, 1.2)).plie(vec2(0.0, -6.0), 0.024 * r, 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    // La fumée.
    if let Some(t) = vie {
        for k in 0..5 {
            let u = (t * 0.16 + k as f32 / 5.0).fract();
            let g = 7.0 + 15.0 * u;
            let c = voile(0xFFFFFF, 0.85 * (1.0 - u) * (u * 6.0).min(1.0));
            q.plein(&bosses(-26.0 - 46.0 * u * u - 6.0 * u, -158.0 - 62.0 * u, g, g * 0.8, 6, 0.2, k as f32), c, c);
        }
    }
    // Le mât, ses étais, le fanion.
    for (a, b) in [((-68.0, -218.0), (30.0, -148.0)), ((-68.0, -212.0), (-116.0, -152.0))] {
        q.trait_de(0.7).tige(&poly(&[a, b]), 1.6, hex(0x7C8CB4));
    }
    let v = |k: f32| 4.0 * k * (vie.map_or(1.0, |t| t * 4.0) - k * 4.0).sin();
    q.trait_de(3.4).forme(&poly(&[(-68.0, -232.0), (-52.0, -230.0 + v(0.5)), (-37.0, -224.0 + v(1.0)), (-37.0, -220.0 + v(1.0)), (-52.0, -216.0 + v(0.5)), (-68.0, -214.0)]), hex(0xFFE08A), hex(0xF0A84C));
    barre(&q4, (-68.0, -56.0), (-68.0, -230.0), 6.0, 0xC99A78, 0xF0D0A6);
    // La corne et son filet plein, qui se balance.
    barre(&q4, (-68.0, -118.0), (-118.0, -154.0), 5.0, 0xE9C7A2, 0xF0D0A6);
    let f = q.plie(vec2(-116.0, -152.0), 0.09 * onde(vie, 3.0, 0.5), 1.0, 1.0);
    f.trait_de(2.0).tige(&poly(&[(-116.0, -150.0), (-116.0, -132.0)]), 2.4, hex(0xF6DCAE));
    f.trait_de(4.0).forme(&lisse(&[(-120.0, -134.0), (-112.0, -134.0), (-101.0, -114.0), (-94.0, -94.0), (-102.0, -80.0), (-116.0, -76.0), (-130.0, -80.0), (-138.0, -94.0), (-131.0, -114.0)]), hex(0xA6DCD0), hex(0x5FA8A6));
    let maille = |u: f32, v: f32| (-116.0 + 21.0 * u * (v.powf(1.3) * PI).sin().max(0.02).powf(0.75), -134.0 + 57.0 * v);
    semis(&f, (0..60).map(|k| {
        let (i, j, c) = ((k / 2 % 5) as f32 * 0.4 - 1.0, (k / 10) as f32 / 6.0, voile(0xE9F7F2, 0.6));
        (if k % 2 == 0 { brin(maille(i, j), maille(i + 0.4, j + 1.0 / 6.0), 1.3) } else { brin(maille(i + 0.4, j), maille(i, j + 1.0 / 6.0), 1.3) }, c, c)
    }));
    for (x, y, a, c) in [(-117.0f32, -103.0f32, 0.25f32, 0xF3F7FCu32), (-115.0, -88.0, 3.0, 0xFFD3BC)] {
        let k = f.va(x, y).plie(Vec2::ZERO, a, 1.0, 1.0);
        k.trait_de(1.8).tige(&poly(&[(8.0, 0.0), (13.0, -3.6), (13.0, 3.6), (8.0, 0.0)]), 2.4, hex(c));
        k.crayon(&ellipse(0.0, 0.0, 9.6, 5.4, 0.0, 14).into_iter().chain([vec2(9.6, 0.0)]).collect::<Vec<_>>(), 3.6);
        k.plein(&ellipse(0.0, 0.0, 9.6, 5.4, 0.0, 14), hex(c), mele(c, 0x7C8CB4, 0.3));
        k.rond(-5.0, -1.0, 1.5, p.encre);
    }
    // Un tonneau de sel, la cheminée et sa bande claire.
    q.trait_de(3.6).forme(&lisse(&[(-62.0, -82.0), (-52.0, -84.0), (-42.0, -82.0), (-39.0, -68.0), (-42.0, -54.0), (-62.0, -54.0), (-65.0, -68.0)]), hex(0xF0D0A6), hex(0xC4946E));
    for y in [-76.0, -64.0] {
        q.ligne(&poly(&[(-62.6, y), (-41.4, y)]), 3.2, hex(0x7C8CB4));
    }
    q4.forme(&poly(&[(-38.0, -56.0), (-37.0, -146.0), (-15.0, -146.0), (-14.0, -56.0)]), hex(0x8CB8EA), hex(0x4A78B8));
    q.trait_de(2.6).forme(&boite(-37.0, -130.0, 22.0, 13.0), hex(0xFFFDF6), hex(0xE9E4EA));
    q4.trait_de(3.4).forme(&arrondi(-41.0, -152.0, 30.0, 9.0, 4.0), hex(0x74839F), hex(0x56648E));
    // La passerelle, ses vitres, son toit rouge, son radar.
    q.forme(&bords(&[&[(-8.0, -56.0), (-6.0, -136.0)], &[(-6.0, -136.0), (62.0, -136.0)], &[(62.0, -136.0), (68.0, -98.0)], &[(68.0, -98.0), (68.0, -56.0)]]), hex(0xFFFFFF), hex(0xE4E3EC));
    q.plein(&poly(&[(-4.0, -133.0), (58.0, -133.0), (60.0, -124.0), (-4.0, -126.0)]), voile(0x8A90B4, 0.35), voile(0x8A90B4, 0.1));
    for (x, l) in [(2.0f32, 15.0f32), (24.0, 15.0), (45.0, 14.0)] {
        q.trait_de(3.2).forme(&arrondi(x, -124.0, l, 20.0, 3.0), hex(0xDDF3FA), hex(0x7FB4DA));
        q.ligne(&poly(&[(x + 4.0, -110.0), (x + 9.0, -119.0)]), 2.6, voile(0xFFFFFF, 0.9));
    }
    q.trait_de(3.0).forme(&arrondi4(2.0, -94.0, 19.0, 42.0, [8.0, 8.0, 0.0, 0.0]), hex(0xF0D0A6), hex(0xC4946E));
    q.rond(17.0, -74.0, 1.8, p.encre);
    barre(&q.trait_de(3.4), (38.0, -148.0), (38.0, -186.0), 4.0, 0xC4CFE6, 0xE9F0FA);
    let k = vie.map_or(1.0, |t| (t * 1.6).cos().abs().max(0.25));
    barre(&q.trait_de(3.2), (38.0 - 17.0 * k, -190.0), (38.0 + 17.0 * k, -190.0), 4.6, 0xFFFFFF, 0xD5DCEC);
    q4.trait_de(3.0).forme(&arrondi(8.0, -156.0, 10.0, 12.0, 4.0), hex(0xFFF3B8), hex(0xFFCB60));
    q4.forme(&arrondi(-15.0, -147.0, 88.0, 13.0, 5.0), hex(0xFB9A8A), hex(0xDE5C5C));
    q.ligne(&poly(&[(-7.0, -142.6), (54.0, -142.6)]), 2.8, voile(0xFFFFFF, 0.75));
    // La bouée de sauvetage.
    let b: Vec<Vec2> = ellipse(43.0, -82.0, 11.0, 11.0, 0.0, 20);
    let b: Vec<Vec2> = b.iter().chain(&b[..2]).copied().collect();
    q.crayon(&b, 13.0);
    q.ligne(&b, 7.4, WHITE);
    for k in 0..4 {
        q.ligne(&b[1 + 5 * k..4 + 5 * k], 7.4, hex(0xF07C74));
    }
    comble(&q, &[(-20.0, -145.0), (0.0, -145.0), (0.0, -56.0), (-20.0, -56.0)]);
    comble(&q, &[(106.0, -70.0), (128.0, -84.0), (127.0, -112.0), (108.0, -108.0)]);
    matou(&q.va(95.0, -80.0 + 0.8 * r).echelle(1.12), vie, onde(vie, 1.3, 0.0) * geste(vie, 5.2, 3.0, 0.0));
    // La coque : bleue, ceinte de blanc, rouge sous la flottaison.
    let pavois = courbe(&[(-138.0, -70.0), (-90.0, -60.0), (-20.0, -56.0), (50.0, -64.0), (104.0, -84.0), (142.0, -108.0)]);
    let bas = courbe(&[(-120.0, -1.0), (-90.0, 2.0), (-20.0, 4.0), (40.0, 4.0), (80.0, 2.0), (102.0, -2.0)]);
    let virure = |k: f32| -> Vec<Vec2> { pavois.iter().zip(&bas).enumerate().map(|(i, (a, b))| { let u = i as f32 / 30.0; a.lerp(*b, k) + vec2(7.0 * (k * PI).sin() * ((u - 0.8) * 5.0).max(0.0) - 5.0 * (k * PI).sin() * (1.0 - u * 6.0).max(0.0), 0.0) }).collect() };
    let flanc = |i: usize| (1..5).map(move |k| k as f32 / 5.0).map(|k| virure(k)[i]).collect::<Vec<_>>();
    let coque: Vec<Vec2> = epure(pavois.clone()).into_iter().chain(flanc(30)).chain(epure(bas.clone()).into_iter().rev()).chain(flanc(0).into_iter().rev()).collect();
    creux(&q, &coque, hex(0x8CB8EA), hex(0x3F6BAE));
    etoffe(&q, &virure(0.76), &virure(0.975), hex(0xF79C8E), hex(0xD9605C));
    etoffe(&q, &virure(0.68), &virure(0.76), hex(0xFFFDF6), hex(0xF1ECF0));
    etoffe(&q, &virure(0.1), &virure(0.3), voile(0x24407C, 0.3), voile(0x24407C, 0.0));
    q.ligne(&virure(0.24)[4..13], 3.0, voile(0xFFFFFF, 0.6));
    membre(&q4, &pavois, |_| 10.0, hex(0xFFFDF6), hex(0xFFFDF6));
    q.ligne(&virure(0.03)[1..29], 2.0, voile(0x9AA6C6, 0.6));
    for x in [30.0f32, 58.0, 84.0] {
        let y = -34.0 - 0.0022 * (x - 10.0) * (x - 10.0);
        q.trait_de(3.0).forme(&ellipse(x, y, 7.6, 7.6, 0.0, 20), hex(0xFFE9A6), hex(0xDE9A46));
        q.plein(&ellipse(x, y, 4.0, 4.0, 0.0, 14), hex(0xDDF3FA), hex(0x7FB4DA));
    }
    // Les pare-battages : un pneu, deux ballons.
    let y = 1.5 * onde(vie, 2.2, 0.0);
    let pneu: Vec<Vec2> = ellipse(-62.0, -33.0, 8.4, 8.4, 0.0, 18);
    q.crayon(&poly(&[(-62.0, -58.0), (-62.0, -42.0)]), 2.6);
    q.trait_de(3.0).forme(&ellipse(-62.0, -33.0, 12.0, 12.0, 0.0, 22), hex(0x74839F), hex(0x4C5878));
    q.plein(&pneu[..].iter().map(|v| vec2(-62.0, -33.0) + (*v - vec2(-62.0, -33.0)) * 0.55).collect::<Vec<_>>(), hex(0x3F6BAE), hex(0x5C8CCC));
    for x in [-104.0f32, -20.0] {
        q.crayon(&poly(&[(x, -58.0), (x, -44.0)]), 2.6);
        q.trait_de(3.4).forme(&lisse(&[(x - 3.0, -46.0 + y), (x + 3.0, -46.0 + y), (x + 10.0, -34.0 + y), (x + 7.0, -23.0 + y), (x, -19.0 + y), (x - 7.0, -23.0 + y), (x - 10.0, -34.0 + y)]), hex(0xFFC98A), hex(0xF08A58));
        q.plein(&ellipse(x - 3.6, -36.0 + y, 2.4, 3.8, 0.2, 10), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.5));
    }
    remous(p, vie, -8.0, 1.0, 108.0);
}
