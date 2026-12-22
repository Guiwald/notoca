//! « La Fête foraine » : les manèges, à la tombée du soir. La surprise : un feu d'artifice, un bouquet après l'autre.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "La Fête foraine",
    objets: [
        Objet { nom: "La pomme d'amour", pluriel: false, l: 104.0, h: 166.0, x: 66.0, y: 780.0, g: 0.93, pose: Pose::Sol, numero: (0.0, -110.0), dessin: pomme },
        Objet { nom: "La barbe à papa", pluriel: false, l: 136.0, h: 200.0, x: 562.0, y: 782.0, g: 0.96, pose: Pose::Sol, numero: (0.0, -138.0), dessin: barbe },
        Objet { nom: "Le pop-corn", pluriel: false, l: 126.0, h: 160.0, x: 402.0, y: 781.0, g: 0.96, pose: Pose::Sol, numero: (-6.0, -48.0), dessin: popcorn },
        Objet { nom: "Le canard à pêcher", pluriel: false, l: 176.0, h: 132.0, x: 222.0, y: 781.0, g: 0.94, pose: Pose::Sol, numero: (0.0, -28.0), dessin: canard },
        Objet { nom: "Le marteau de force", pluriel: false, l: 124.0, h: 280.0, x: 79.0, y: 622.0, g: 0.98, pose: Pose::Sol, numero: (-11.0, -120.0), dessin: marteau },
        Objet { nom: "L'auto tamponneuse", pluriel: false, l: 180.0, h: 131.0, x: 252.0, y: 647.0, g: 0.91, pose: Pose::Sol, numero: (6.0, -38.0), dessin: auto },
        Objet { nom: "Le chapiteau", pluriel: false, l: 232.0, h: 186.0, x: 238.0, y: 517.0, g: 0.93, pose: Pose::Sol, numero: (52.0, -50.0), dessin: chapiteau },
        Objet { nom: "Le manège", pluriel: false, l: 250.0, h: 236.0, x: 500.0, y: 582.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -150.0), dessin: manege },
        Objet { nom: "Les montagnes russes", pluriel: true, l: 314.0, h: 190.0, x: 168.0, y: 331.0, g: 0.98, pose: Pose::Sol, numero: (-44.0, -76.0), dessin: montagnes },
        Objet { nom: "La grande roue", pluriel: false, l: 292.0, h: 308.0, x: 492.0, y: 331.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -178.0), dessin: roue },
    ],
    ordre: [9, 8, 6, 7, 4, 5, 3, 0, 2, 1],
    vide: [(0xDCC7EC, 0x66508F), (0xDCC7EC, 0x66508F)],
    encre: 0x3E2A5C,
    ombre: (0x3A2A66, 0.26),
    decor,
    devant,
};

/// Clair et foncé des six couleurs de la fête : rose bonbon, jaune ampoule, menthe, bleu du soir, crème, cerise.
type Duo = (u32, u32);
const ROSE: Duo = (0xFFB0CC, 0xF0719F);
const JAUNE: Duo = (0xFFEBA6, 0xF7B955);
const MENTHE: Duo = (0xBDF0DC, 0x66C3A9);
const BLEU: Duo = (0xADC0F8, 0x6A7FD6);
const CREME: Duo = (0xFFFDF4, 0xF6E2DA);
const CERISE: Duo = (0xFF8F9E, 0xDC4767);

// ------ Quelques outils de plus -------------------------------------------------------------------

/// Des formes groupées en un seul envoi : des détails, sans trait, absents de la silhouette.
struct Lot<'a>(&'a Plume, Mesh);

impl Lot<'_> {
    fn new(p: &Plume) -> Lot<'_> {
        Lot(p, Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None })
    }

    fn eventail(&mut self, c: (Vec2, Color), tour: impl IntoIterator<Item = (Vec2, Color)>) {
        if self.1.indices.len() > 4700 { self.envoie(); }
        let k = self.1.vertices.len() as u16;
        for (v, c) in std::iter::once(c).chain(tour) {
            let q = self.0.p(v.x, v.y);
            self.1.vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, self.0.teinte(c)));
        }
        let n = self.1.vertices.len() as u16 - k - 1;
        self.1.indices.extend((0..n).flat_map(|i| [k, k + 1 + i, k + 1 + (i + 1) % n]));
    }

    fn envoie(&mut self) {
        if matches!(self.0.mode, Mode::Peint(_)) && !self.1.indices.is_empty() { draw_mesh(&self.1); }
        self.1.vertices.clear();
        self.1.indices.clear();
    }
}

/// Beaucoup de petites formes, chacune avec ses deux couleurs, du haut vers le bas.
fn semis(p: &Plume, formes: impl IntoIterator<Item = (Vec<Vec2>, Color, Color)>) {
    let mut lot = Lot::new(p);
    for (f, a, b) in formes {
        let (y0, y1) = f.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        let c = |v: Vec2| { let u = (v.y - y0) / (y1 - y0).max(0.01); (v, Color { a: a.a + (b.a - a.a) * u, ..mix(a, b, u) }) };
        lot.eventail(c(f.iter().copied().sum::<Vec2>() / f.len() as f32), f.iter().map(|&v| c(v)));
    }
    lot.envoie();
}

/// Des lueurs rondes, éteintes à leur bord : (x, y, rayons, couleur).
fn halos(p: &Plume, l: impl IntoIterator<Item = (f32, f32, f32, f32, Color)>) {
    let mut lot = Lot::new(p);
    for (x, y, rx, ry, c) in l {
        lot.eventail((vec2(x, y), c), (0..16).map(|i| { let d = Vec2::from_angle(i as f32 / 16.0 * TAU); (vec2(x + rx * d.x, y + ry * d.y), alpha(c, 0.0)) }));
    }
    lot.envoie();
}

fn rond(x: f32, y: f32, r: f32) -> Vec<Vec2> {
    ellipse(x, y, r, r, 0.0, if r > 6.0 { 20 } else { 10 })
}

/// Un trait fin et droit, à semer.
fn brin(a: Vec2, b: Vec2, ep: f32) -> Vec<Vec2> {
    let n = (b - a).normalize_or_zero().perp() * ep * 0.5;
    vec![a + n, b + n, b - n, a - n]
}

/// Une étoffe tendue entre deux lignes de même longueur, de la couleur `ca` à la couleur `cb` : un détail.
fn etoffe(p: &Plume, a: &[Vec2], b: &[Vec2], ca: Color, cb: Color) {
    if !matches!(p.mode, Mode::Peint(_)) { return; }
    let mut m = Mesh { vertices: Vec::with_capacity(a.len() * 2), indices: Vec::with_capacity(a.len() * 6), texture: None };
    for (i, (u, v)) in a.iter().zip(b).enumerate() {
        for (w, c) in [(u, ca), (v, cb)] {
            let q = p.p(w.x, w.y);
            m.vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, p.teinte(c)));
        }
        if i > 0 {
            let k = i as u16 * 2;
            m.indices.extend([k - 2, k - 1, k, k - 1, k + 1, k]);
        }
    }
    draw_mesh(&m);
}

/// Un reflet ou un pli : un trait qui s'effile à ses deux bouts.
fn reflet(p: &Plume, pts: &[Vec2], ep: f32, c: Color) {
    let sur = |k: f32| {
        let v = k.clamp(0.0, 1.0) * (pts.len() - 1) as f32;
        let i = (v as usize).min(pts.len() - 2);
        pts[i].lerp(pts[i + 1], v - i as f32)
    };
    let bord = |s: f32| -> Vec<Vec2> {
        (0..=14).map(|i| {
            let k = i as f32 / 14.0;
            sur(k) + (sur(k + 0.05) - sur(k - 0.05)).normalize_or_zero().perp() * (s * ep * 0.5 * (k * PI).sin().max(0.0).powf(0.45))
        }).collect()
    };
    etoffe(p, &bord(1.0), &bord(-1.0), c, c);
}

/// Une barre ronde et droite, d'épaisseur `ep` sans son trait. Dans la silhouette, son bord est plein : trop fine pour des tirets.
fn barre(p: &Plume, a: (f32, f32), b: (f32, f32), ep: f32, c: Duo) {
    let v = poly(&[a, b]);
    let tirets = matches!(p.mode, Mode::Contour { tirets: true, .. });
    if tirets { p.tige(&v, ep + p.ep, WHITE) } else { membre(p, &v, |_| ep + p.ep, hex(c.0), hex(c.1)) }
}

/// Des ampoules (x, y, rayon, couleur), leur halo d'abord, de force `f`. Elles respirent, chacune à son tour.
fn ampoules(p: &Plume, l: &[(f32, f32, f32, u32)], f: f32, t: f32) {
    let k = |i: usize| 0.8 + 0.2 * (t * 1.6 + i as f32 * 2.1).sin();
    halos(p, l.iter().enumerate().map(|(i, &(x, y, r, c))| (x, y, r * 5.0, r * 5.0, voile(c, f * k(i)))));
    semis(p, l.iter().map(|&(x, y, r, c)| (rond(x, y, r), mele(c, 0xFFFFFF, 0.75), mele(c, 0xFFFFFF, 0.25))));
}

// ------ Le décor ----------------------------------------------------------------------------------

/// L'allée fuit vers ce point ; le sol commence à `SOL` et finit au bord du comptoir.
const FUITE: Vec2 = vec2(362.0, 306.0);
const SOL: f32 = 336.0;
const COMPTOIR: f32 = 696.0;
/// Les ampoules : surtout chaudes, avec un peu de chaque couleur.
const LAMPES: [u32; 6] = [0xFFE49A, 0xFFE49A, 0xFFB3CB, 0xFFE49A, 0xB4F0DC, 0xFFE49A];

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    ciel(p, t);
    let fini = e.surprise();
    if fini > 0.0 {
        // Le ciel fonce un peu, et les bouquets s'ouvrent.
        terrain(&[p.p(0.0, 0.0), p.p(L, 0.0)], p.p(0.0, 300.0).y, voile(0x3F3C9A, 0.62 * fini), voile(0x7A4FA8, 0.0));
        artifice(p, t, fini);
    }
    lointain(p, t);
    paves(p, t);
    stand(p, t, (-34.0, 124.0), (350.0, 612.0), ROSE, false);
    stand(p, t, (586.0, 720.0), (362.0, 572.0), MENTHE, true);
    guirlandes(p, t);
    lampadaire(p, t);
    comptoir(p);
    if fini > 0.0 {
        // Les bouquets se reflètent sur les pavés mouillés.
        halos(p, BOUQUETS.iter().enumerate().flat_map(|(k, b)| {
            let a = fini * eclosion(age(t, k)).1;
            [(b.1 * 0.8 + 70.0, 610.0, 70.0, 110.0, voile(b.4, 0.34 * a)), (b.1, 742.0, 130.0, 40.0, voile(b.4, 0.3 * a))]
        }));
    }
}

/// Un nuage long, plat dessous.
fn nuage(p: &Plume, x: f32, y: f32, l: f32, h: f32, haut: Color, bas: Color) {
    let q = p.va(x, y).plie(Vec2::ZERO, 0.0, if l as i32 % 2 == 0 { l } else { -l }, h);
    q.plein(&lisse(&[(-1.0, 0.0), (-0.72, -0.3), (-0.5, -0.42), (-0.36, -0.8), (-0.12, -1.0), (0.1, -0.84), (0.22, -0.56), (0.42, -0.6), (0.62, -0.3), (1.0, 0.0), (0.5, 0.22), (-0.1, 0.3), (-0.6, 0.2)]), haut, bas);
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0x8399E6), (90.0, 0xA6A9F0), (180.0, 0xD6B4E8), (262.0, 0xFBBFD2), (SOL + 6.0, 0xFFDDB2)]);
    halos(p, [(FUITE.x, SOL, 380.0, 190.0, voile(0xFFF0C4, 0.85))]);
    // Les premières étoiles.
    semis(p, (0..26u32).map(|k| {
        let (y, a) = (des(k, 2) * 150.0, 0.55 + 0.45 * (t * (0.7 + des(k, 3)) + k as f32).sin());
        let c = voile(0xFFF8E4, 0.9 * a * (1.0 - y / 190.0));
        (rond(des(k, 1) * L, y, 1.0 + 1.3 * des(k, 4)), c, c)
    }));
    for (k, (x, y, l, h, a)) in [(70.0f32, 128.0f32, 130.0f32, 26.0f32, 0.8f32), (250.0, 92.0, 105.0, 18.0, 0.65), (420.0, 40.0, 120.0, 20.0, 0.5), (610.0, 118.0, 131.0, 27.0, 0.75), (330.0, 176.0, 141.0, 19.0, 0.8), (30.0, 206.0, 120.0, 15.0, 0.8), (560.0, 214.0, 150.0, 17.0, 0.8), (190.0, 246.0, 111.0, 10.0, 0.7), (400.0, 262.0, 120.0, 9.0, 0.7)].into_iter().enumerate() {
        let x = x + (8.0 + h * 0.6) * (t * 0.07 + k as f32 * 1.9).sin();
        nuage(p, x, y, l, h, voile(0xFFF3F6, a), voile(0xFFC2D6, a * 0.8));
    }
}

/// Une tente au loin, d'une seule teinte : son toit creusé, son fanion.
fn tente_loin(x: f32, l: f32, h: f32) -> [Vec<Vec2>; 3] {
    let y = SOL + 6.0;
    [
        poly(&[(x - l * 0.44, y), (x - l * 0.44, y - h * 0.4), (x + l * 0.44, y - h * 0.4), (x + l * 0.44, y)]),
        lisse(&[(x - l * 0.52, y - h * 0.36), (x - l * 0.2, y - h * 0.56), (x, y - h * 0.86), (x + l * 0.2, y - h * 0.56), (x + l * 0.52, y - h * 0.36), (x, y - h * 0.32)]),
        poly(&[(x, y - h * 0.8), (x, y - h), (x + l * 0.16, y - h * 0.95), (x + 1.0, y - h * 0.9)]),
    ]
}

fn lointain(p: &Plume, t: f32) {
    sol(p, &[(0.0, 300.0), (90.0, 284.0), (200.0, 300.0), (330.0, 308.0), (470.0, 292.0), (570.0, 280.0), (648.0, 296.0)], SOL + 8.0, 0xECB9D6, 0xFBD0C8);
    // Des tentes, un toboggan en spirale, des chaises volantes : à peine plus foncés que le ciel.
    let (a, b) = (hex(0xDDA6D0), hex(0xF5C0C6));
    let mut loin: Vec<Vec<Vec2>> = [(20.0, 74.0, 60.0), (214.0, 60.0, 56.0), (268.0, 46.0, 74.0), (442.0, 58.0, 62.0), (520.0, 80.0, 72.0), (640.0, 84.0, 84.0)].into_iter().flat_map(|(x, l, h)| tente_loin(x, l, h)).collect();
    loin.push(poly(&[(312.0, 342.0), (318.0, 252.0), (330.0, 252.0), (336.0, 342.0)]));
    loin.push(poly(&[(313.0, 254.0), (324.0, 232.0), (335.0, 254.0)]));
    for k in 0..4 {
        let y = 264.0 + 20.0 * k as f32;
        loin.push(brin(vec2(310.0 - k as f32, y), vec2(338.0 + k as f32, y + 9.0), 5.0));
    }
    loin.push(poly(&[(107.0, 342.0), (109.0, 236.0), (115.0, 236.0), (117.0, 342.0)]));
    loin.push(lisse(&[(74.0, 246.0), (92.0, 232.0), (112.0, 218.0), (132.0, 232.0), (150.0, 246.0), (112.0, 250.0)]));
    for k in 0..6 {
        let (x, d) = (78.0 + 13.6 * k as f32, 5.0 * (t * 0.8 + k as f32 * 0.9).sin());
        let s = (x - 112.0) * 0.34 + d;
        loin.push(brin(vec2(x, 246.0), vec2(x + s, 282.0), 1.6));
        loin.push(brin(vec2(x + s - 4.0, 284.0), vec2(x + s + 4.0, 284.0), 5.0));
    }
    semis(p, loin.into_iter().map(|f| (f, a, b)));
    // Les arbres du parc, leurs lampions.
    semis(p, (0..19u32).map(|k| {
        let (x, r) = (k as f32 * 37.0 - 8.0, 15.0 + 11.0 * des(k, 8));
        (bosses(x, SOL - r * 0.35, r * 1.35, r, 7, 0.16, k as f32), hex(0xC493C8), hex(0xDBA6C4))
    }));
    let lampions: Vec<_> = (0..30u32).map(|k| (des(k, 14) * L, 306.0 + 22.0 * des(k, 15), 1.5, LAMPES[k as usize % 6])).collect();
    ampoules(p, &lampions, 0.55, t);
    // Au bout de l'allée, une arche de lumière.
    halos(p, [(FUITE.x, 330.0, 62.0, 50.0, voile(0xFFF6D0, 0.95))]);
    let arche: Vec<_> = (0..=10).map(|k| { let d = Vec2::from_angle(PI + PI * k as f32 / 10.0); (FUITE.x + 23.0 * d.x, 330.0 + 30.0 * d.y, 1.9, LAMPES[k % 3 * 2]) }).collect();
    let fil: Vec<Vec2> = arche.iter().map(|a| vec2(a.0, a.1)).collect();
    p.ligne(&fil, 5.0, hex(0xD293C0));
    ampoules(p, &arche, 0.55, t);
}

/// Un point du sol : `x` à droite de l'allée, `z` la profondeur (1 au ras du comptoir).
fn terre(x: f32, z: f32) -> Vec2 {
    FUITE + vec2(x, COMPTOIR - FUITE.y) / z
}

fn paves(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(SOL, 0xF6C3C6), (400.0, 0xD3A2CC), (520.0, 0xA98CC9), (COMPTOIR + 10.0, 0x7E74BC)]);
    // Des rangs de pavés, en quinconce, chacun de sa teinte.
    let rang = |j: usize| (COMPTOIR - FUITE.y) / (SOL + 22.0 + 344.0 * (j as f32 / 17.0).powf(1.5) - FUITE.y);
    semis(p, (0..17usize).flat_map(|j| {
        let (z0, z1) = (rang(j), rang(j + 1));
        let n = (6.4 * z1).ceil() as i32;
        (-n..n).filter_map(move |i| {
            let x = (i as f32 + 0.5 * (j % 2) as f32) * 66.0;
            let k = des((i + 500) as u32 * 31 + j as u32, 17);
            let q = vec![terre(x + 3.0, z0), terre(x + 63.0, z0), terre(x + 63.0, z1 * 1.012), terre(x + 3.0, z1 * 1.012)];
            let a = (0.16 + 0.24 * k) * (1.2 - z0 * 0.09).clamp(0.2, 1.0);
            (q[0].x < L && q[1].x > 0.0).then(|| (q, voile(if k > 0.55 { 0xFFD9E4 } else { 0xC9C4FA }, a), voile(0xF3C8F0, a * 0.55)))
        })
    }));
    // Mouillés, ils rendent les lumières : de longues traînées droites.
    let s = |k: f32| 0.85 + 0.15 * (t * 0.9 + k).sin();
    halos(p, [
        (FUITE.x, 400.0, 74.0, 170.0, voile(0xFFEFC0, 0.75 * s(0.0))), (FUITE.x, 560.0, 60.0, 190.0, voile(0xFFE0B0, 0.4 * s(1.0))),
        (46.0, 650.0, 120.0, 70.0, voile(0xFFC09E, 0.6 * s(2.0))), (128.0, 560.0, 26.0, 150.0, voile(0xFFA9C8, 0.4 * s(3.0))),
        (610.0, 620.0, 90.0, 80.0, voile(0xBFF2DE, 0.5 * s(4.0))), (470.0, 650.0, 120.0, 60.0, voile(0xFFE3A4, 0.45 * s(5.0))),
        (318.0, 640.0, 22.0, 120.0, voile(0xFFB0CC, 0.4 * s(6.0))), (408.0, 610.0, 20.0, 110.0, voile(0xB8F0DC, 0.45 * s(7.0))),
    ]);
    for (x, y, l, h) in [(352.0, 622.0, 52.0, 8.0), (436.0, 672.0, 66.0, 8.0), (120.0, 676.0, 60.0, 7.0), (366.0, 478.0, 18.0, 4.0)] {
        p.plein(&bosses(x, y, l, h, 5, 0.18, x), voile(0xFFE9D8, 0.6), voile(0xBFC4FA, 0.75));
        reflet(p, &poly(&[(x - l * 0.6, y + h * 0.4), (x + l * 0.3, y + h * 0.5)]), 2.0, voile(0xFFFFFF, 0.7));
    }
}

/// Une peluche sur son étagère : un ourson ou un lapin, réduit à ses taches de couleur.
fn peluche(x: f32, y: f32, r: f32, c: Duo, lapin: bool) -> Vec<(Vec<Vec2>, Color, Color)> {
    let (h, b, m) = (hex(c.0), hex(c.1), hex(0xFFF6E8));
    let oreille = |s: f32| if lapin { ellipse(x + s * r * 0.4, y - r * 2.5, r * 0.26, r * 0.8, s * 0.2, 14) } else { rond(x + s * r * 0.68, y - r * 2.1, r * 0.38) };
    let pied = |s: f32| (ellipse(x + s * r * 0.62, y - r * 0.24, r * 0.44, r * 0.32, 0.0, 12), mele(c.0, 0xFFFFFF, 0.3), h);
    let oeil = |s: f32| (rond(x + s * r * 0.34, y - r * 1.52, r * 0.1), hex(0x6A4A86), hex(0x6A4A86));
    vec![(oreille(-1.0), h, b), (oreille(1.0), h, b), (ellipse(x, y - r * 0.6, r * 0.78, r * 0.72, 0.0, 18), h, b), (ellipse(x, y - r * 1.5, r * 0.88, r * 0.76, 0.0, 20), h, b), (ellipse(x, y - r * 1.28, r * 0.36, r * 0.28, 0.0, 12), m, m), pied(-1.0), pied(1.0), oeil(-1.0), oeil(1.0)]
}

/// Un stand coupé par le cadre : auvent rayé, étagères de lots, comptoir. `x` : ses bords ; `y` : son toit et son pied.
fn stand(p: &Plume, t: f32, x: (f32, f32), y: (f32, f32), c: Duo, lapins: bool) {
    let (l, h) = (x.1 - x.0, y.1 - y.0);
    let (y1, y2) = (y.0 + h * 0.19, y.0 + h * 0.7);
    let boite = |x0: f32, y0: f32, x1: f32, y1: f32| poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
    halos(p, [(x.0 + l * 0.5, y.0 + h * 0.45, l * 0.95, h * 0.62, voile(0xFFE2A8, 0.55))]);
    p.plein(&ellipse(x.0 + l * 0.5, y.1, l * 0.56, 9.0, 0.0, 24), voile(0x4A3A80, 0.3), voile(0x4A3A80, 0.3));
    p.plein(&boite(x.0 + 8.0, y.0 + 10.0, x.1 - 8.0, y2), hex(0xFFEDBE), hex(0xF9BE9E));
    for k in 0..6 {
        let x = x.0 + 12.0 + (l - 24.0) * k as f32 / 6.0;
        p.plein(&boite(x, y1, x + (l - 24.0) / 12.0, y2), voile(0xFFFFFF, 0.22), voile(0xFFFFFF, 0.1));
    }
    let n = (l / 27.0) as usize;
    for (j, v) in [0.42f32, 0.61].into_iter().enumerate() {
        let yy = y.0 + h * v;
        p.plein(&boite(x.0 + 8.0, yy + 4.0, x.1 - 8.0, yy + 13.0), voile(0xB06A86, 0.3), voile(0xB06A86, 0.0));
        p.plein(&boite(x.0 + 8.0, yy, x.1 - 8.0, yy + 5.0), hex(0xF1B98F), hex(0xD89283));
        semis(p, (0..n).flat_map(|k| peluche(x.0 + 24.0 + (l - 48.0) * k as f32 / (n - 1) as f32, yy, 9.6, [ROSE, BLEU, JAUNE, MENTHE, (0xE3C8FA, 0xB08FE0)][(k * 2 + j) % 5], (k + j) % 3 == lapins as usize)));
    }
    // Les montants, le comptoir et ses losanges.
    for m in [x.0 + 6.0, x.1 - 12.0] { p.plein(&boite(m, y.0 + 16.0, m + 7.0, y.1), hex(0xFFF3E6), hex(0xD9B4CE)); }
    p.plein(&boite(x.0 + 4.0, y2 + 6.0, x.1 - 4.0, y.1), hex(c.0), mele(c.1, 0x8E6FC0, 0.35));
    semis(p, (0..n).map(|k| {
        let (cx, cy) = (x.0 + 20.0 + (l - 40.0) * k as f32 / (n - 1) as f32, (y2 + y.1) * 0.5 + 6.0);
        (poly(&[(cx, cy - 17.0), (cx + 10.0, cy), (cx, cy + 17.0), (cx - 10.0, cy)]), voile(0xFFF8EA, 0.75), voile(0xFFF0E0, 0.4))
    }));
    p.plein(&arrondi(x.0 - 2.0, y2 - 2.0, l + 4.0, 10.0, 4.0), hex(0xFFE2BC), hex(0xDE9F8C));
    // L'auvent et ses festons, une rayure sur deux.
    let m = n + 2;
    let bord = |k: usize, v: f32| { let u = k as f32 / m as f32; vec2(x.0 + l * u + (u - 0.5) * 20.0 * v, y.0 + (y1 - y.0) * v) };
    semis(p, (0..m).flat_map(|k| {
        let d = if k % 2 == 0 { c } else { CREME };
        let (a, b, e, f) = (bord(k, 0.0), bord(k + 1, 0.0), bord(k + 1, 1.0), bord(k, 1.0));
        let r = (e.x - f.x) * 0.5;
        let feston = (0..=8).map(|i| vec2(f.x + r, f.y) + Vec2::from_angle(PI * i as f32 / 8.0) * vec2(r, r * 0.95)).collect();
        [(vec![a, b, e, f], mele(d.0, 0xFFFFFF, 0.25), hex(d.0)), (feston, mele(d.0, d.1, 0.45), mele(d.0, d.1, 0.7))]
    }));
    p.plein(&boite(x.0, y.0 - 3.0, x.1, y.0 + 4.0), hex(0xFFFBF0), hex(0xF6D9D6));
    let l: Vec<_> = (0..=m).map(|k| { let v = bord(k, 1.0); (v.x, v.y + 3.0, 2.8, LAMPES[k % 6]) }).collect();
    ampoules(p, &l, 0.55, t);
}

/// Des ampoules sur un fil qui pend de `a` à `b` ; `f` : sa flèche.
fn fil(a: Vec2, b: Vec2, f: f32, n: usize, r: f32, t: f32) -> (Vec<Vec2>, Vec<(f32, f32, f32, u32)>) {
    let v = |k: f32| a.lerp(b, k) + vec2(0.0, 4.0 * f * k * (1.0 - k) + 1.6 * (t * 0.7 + k * 7.0).sin());
    (
        (0..=30).map(|i| v(i as f32 / 30.0)).collect(),
        (0..n).map(|i| { let q = v((i as f32 + 0.5) / n as f32); (q.x, q.y + r * 1.7, r, LAMPES[i % 6]) }).collect(),
    )
}

/// Les guirlandes traversent tout le cadre.
fn guirlandes(p: &Plume, t: f32) {
    let mut l = Vec::new();
    for (a, b, f, n, r) in [((-10.0, 96.0), (660.0, -30.0), 64.0, 25, 3.3), ((-10.0, -14.0), (660.0, 62.0), 52.0, 23, 3.8), ((110.0, 362.0), (LAMPADAIRE.x, 408.0), 13.0, 10, 2.6), ((LAMPADAIRE.x, 408.0), (600.0, 372.0), 13.0, 10, 2.6)] {
        let (v, k) = fil(a.into(), b.into(), f, n, r, t);
        p.ligne(&v, 1.8, hex(0x9C7CB8));
        l.extend(k);
    }
    ampoules(p, &l, 0.55, t);
}

/// Un grand réverbère au milieu de l'allée, à trois globes ; un petit bouquet de ballons y est noué.
const LAMPADAIRE: Vec2 = vec2(362.0, 606.0);

fn lampadaire(p: &Plume, t: f32) {
    let q = p.va(LAMPADAIRE.x, LAMPADAIRE.y);
    let globes = [(-25.0f32, -224.0f32, 10.0f32), (25.0, -224.0, 10.0), (0.0, -246.0, 11.5)];
    halos(&q, [(0.0, 1.0, 34.0, 9.0, voile(0x4A3A80, 0.5)), (0.0, -228.0, 96.0, 84.0, voile(0xFFF1C0, 0.75 + 0.06 * (t * 0.9).sin()))]);
    // Les ballons tirent sur leur ficelle.
    let ballons = [(-13.0f32, -150.0f32, ROSE), (12.0, -157.0, JAUNE), (2.0, -138.0, BLEU)].map(|(x, y, c)| (x + 2.6 * (t * 0.8 + x).sin(), y + 1.6 * (t * 1.1 + y).sin(), c));
    semis(&q, ballons.iter().map(|b| (brin(vec2(b.0, b.1 + 13.0), vec2(0.0, -88.0), 1.4), hex(0xB99ACB), hex(0xB99ACB))));
    let (a, b) = (hex(0xB79AD6), hex(0x8D78BE));
    for s in [-1.0f32, 1.0] {
        q.ligne(&courbe(&[(0.0, -196.0), (s * 13.0, -192.0), (s * 24.0, -200.0), (s * 25.0, -214.0)]), 3.4, a);
    }
    let mut pied = vec![brin(vec2(0.0, -236.0), vec2(0.0, -10.0), 6.4), arrondi(-7.0, -36.0, 14.0, 30.0, 4.0), arrondi(-12.0, -9.0, 24.0, 10.0, 3.5), arrondi(-6.0, -200.0, 12.0, 7.0, 3.0), arrondi(-5.5, -92.0, 11.0, 6.0, 3.0)];
    pied.extend(globes.map(|(x, y, r)| arrondi(x - 6.0, y + r - 2.5, 12.0, 5.0, 2.0)));
    semis(&q, pied.into_iter().map(|f| (f, a, b)));
    semis(&q, [(brin(vec2(-1.4, -190.0), vec2(-1.4, -40.0), 1.6), voile(0xFFFFFF, 0.5), voile(0xFFFFFF, 0.25))].into_iter().chain(globes.iter().flat_map(|&(x, y, r)| [(rond(x, y, r), hex(0xFFFEF4), hex(0xFFE3A0)), (rond(x - r * 0.3, y - r * 0.35, r * 0.28), WHITE, WHITE)])));
    semis(&q, ballons.into_iter().flat_map(|(x, y, c)| [
        (poly(&[(x, y + 11.0), (x + 3.0, y + 15.0), (x - 3.0, y + 15.0)]), hex(c.1), hex(c.1)),
        (lisse(&[(x, y - 14.0), (x + 10.0, y - 8.0), (x + 10.5, y + 2.0), (x, y + 13.0), (x - 10.5, y + 2.0), (x - 10.0, y - 8.0)]), mele(c.0, 0xFFFFFF, 0.15), mele(c.0, c.1, 0.7)),
        (ellipse(x - 4.0, y - 6.5, 2.0, 3.6, 0.4, 10), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.8)),
    ]));
}

/// Le comptoir de bois du premier plan, tout près de nous.
fn comptoir(p: &Plume) {
    degrade(p, 0.0, L, &[(COMPTOIR - 12.0, 0x6B5FA6), (COMPTOIR, 0x6B5FA6)]);
    degrade(p, 0.0, L, &[(COMPTOIR, 0xF6CBA6), (788.0, 0xDDA08F)]);
    for (k, (y, a)) in [(710.0f32, 0.5f32), (730.0, 0.55), (756.0, 0.6)].into_iter().enumerate() {
        p.ligne(&poly(&[(0.0, y), (L, y)]), 1.6 + 0.4 * k as f32, voile(0xAF6F7E, a));
        p.ligne(&poly(&[(0.0, y + 1.8), (L, y + 1.8)]), 1.2, voile(0xFFE9CC, 0.6));
    }
    for k in 0..20u32 {
        let (x, j) = (des(k, 51) * L, k % 4);
        let (y, h) = ([697.0, 712.0, 733.0, 759.0][j as usize], [12.0, 16.0, 22.0, 26.0][j as usize]);
        let (y, l) = (y + h * (0.2 + 0.6 * des(k, 52)), 26.0 + 60.0 * des(k, 53));
        reflet(p, &courbe(&[(x - l, y), (x - l * 0.2, y - 1.5), (x + l * 0.3, y + 1.0), (x + l, y)]), 1.8, voile(0xB87A80, 0.4));
    }
    p.ligne(&poly(&[(0.0, COMPTOIR), (L, COMPTOIR)]), 3.0, hex(0xFFE9CC));
    halos(p, [(140.0, 712.0, 150.0, 26.0, voile(0xFFF3D0, 0.7)), (330.0, 706.0, 90.0, 20.0, voile(0xFFF3D0, 0.6)), (500.0, 712.0, 160.0, 26.0, voile(0xFFF3D0, 0.7))]);
    degrade(p, 0.0, L, &[(788.0, 0xC98490), (H + 2.0, 0x8E5F8E)]);
    p.ligne(&poly(&[(0.0, 788.0), (L, 788.0)]), 3.0, hex(0xFFDDBB));
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    // Des lumières trop proches pour être nettes, dans les coins.
    halos(p, [(6.0, 14.0, 60.0, 0xFFD3A0), (640.0, 800.0, 70.0, 0xFFB3CB), (0.0, 796.0, 64.0, 0xB4F0DC), (648.0, 6.0, 54.0, 0xFFB3CB)].into_iter().enumerate().map(|(k, (x, y, r, c))| {
        (x, y, r, r, voile(c, 0.4 + 0.08 * (t * 0.8 + k as f32 * 1.7).sin()))
    }));
}

// ------ Le feu d'artifice -------------------------------------------------------------------------

/// Sa forme, son cœur, son rayon, ses deux couleurs, et son tour.
type Bouquet = (u8, f32, f32, f32, u32, u32, f32);
const BOUQUETS: [Bouquet; 5] = [
    (0, 78.0, 82.0, 80.0, 0xFF7DB4, 0xFFF3B8, 0.36),
    (2, 180.0, 50.0, 42.0, 0xFF6F9A, 0xFFE3EC, 0.55),
    (1, 288.0, 74.0, 88.0, 0xFFD65E, 0xFFFBE0, 0.44),
    (3, 606.0, 54.0, 62.0, 0x7FF0D2, 0xFFFFFF, 0.3),
    (0, 228.0, 176.0, 42.0, 0x9CC4FF, 0xFFFFFF, 0.66),
];

fn age(t: f32, k: usize) -> f32 {
    (t * 0.11 + BOUQUETS[k].6).fract()
}

/// L'ouverture d'un bouquet et son éclat, à l'âge `u`.
fn eclosion(u: f32) -> (f32, f32) {
    (1.0 - (1.0 - (u / 0.3).min(1.0)).powi(3), (u * 16.0).min(1.0) * ((0.98 - u) / 0.26).clamp(0.0, 1.0))
}

fn artifice(p: &Plume, t: f32, fini: f32) {
    for (k, &(genre, x, y, r, c, d, _)) in BOUQUETS.iter().enumerate() {
        let u = age(t, k);
        let (o, a) = eclosion(u);
        let (a, y) = (a * fini, y + 14.0 * u * u);
        halos(p, [(x, y, r * 1.35, r * 1.35, voile(c, 0.5 * a)), (x, y, r * 0.5, r * 0.5, voile(d, 0.85 * a * (1.0 - o * 0.55)))]);
        // Chaque étincelle : sa place, son rayon, sa couleur, sa force.
        let mut l: Vec<(Vec2, f32, u32, f32)> = Vec::new();
        match genre {
            // La pivoine : des rayons qui s'affinent vers le cœur, une perle au bout.
            0 => for (n, q, w) in [(18, 1.0f32, 3.4f32), (18, 0.7, 2.8), (9, 0.38, 2.4)] {
                l.extend((0..n * 7).map(|i| {
                    let m = (i % 7) as f32;
                    let v = Vec2::from_angle(((i / 7) as f32 + q * 1.67) / n as f32 * TAU);
                    (v * o * q * (1.0 - 0.06 * m), w * (1.0 - 0.12 * m), if m < 1.0 { d } else { c }, 1.0 - 0.12 * m)
                }));
            },
            // Le saule : de longues branches d'or qui retombent.
            1 => l.extend((0..17 * 13).map(|i| {
                let (g, m) = (-PI * (0.5 + 0.47 * ((i / 13) as f32 / 8.0 - 1.0)), (i % 13) as f32 / 12.0);
                let s = o * m;
                (vec2(g.cos() * s * 1.08, g.sin() * 0.86 * s + 0.98 * s * s), 1.0 + 1.9 * m, if m > 0.95 { d } else { c }, 0.35 + 0.65 * m)
            })),
            // Le cœur, deux fois.
            2 => for (n, q, w) in [(34, 1.0f32, 3.4f32), (20, 0.62, 2.7)] {
                l.extend((0..n * 4).map(|i| {
                    let (u, m) = ((i / 4) as f32 / n as f32 * TAU, (i % 4) as f32);
                    let g = u + 0.27 * (2.0 * u).sin();
                    let v = vec2(g.sin().powi(3), -(13.0 * g.cos() - 5.0 * (2.0 * g).cos() - 2.0 * (3.0 * g).cos() - (4.0 * g).cos()) / 16.0);
                    (v * o * q * (1.0 - 0.07 * m), w * (1.0 - 0.2 * m), if m < 1.0 { d } else { c }, 1.0 - 0.22 * m)
                }));
            },
            // L'anneau penché, autour d'une petite boule.
            _ => {
                l.extend((0..38).map(|i| (Vec2::from_angle(-0.42).rotate(Vec2::from_angle(i as f32 / 38.0 * TAU) * vec2(1.0, 0.34)) * o, 3.0, if i % 2 == 0 { c } else { d }, 1.0)));
                l.extend((0..36).map(|i| { let m = 1.0 - (i % 3) as f32 * 0.3; (Vec2::from_angle((i / 3) as f32 / 12.0 * TAU) * 0.46 * m * o, 2.8 * m, 0xFFA6D0, m) }));
            }
        }
        semis(p, l.into_iter().map(|(v, w, c, b)| { let c = voile(c, a * b); (rond(x + v.x * r, y + v.y * r, w), c, c) }));
    }
}

// ------ Les objets --------------------------------------------------------------------------------

fn pomme(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(4.0);
    // Le socle rayé, le bâton.
    p.forme(&plateau(42.0, -22.0, -9.0, 9.0), hex(MENTHE.0), hex(MENTHE.1));
    for k in [1.0f32, 3.0, 5.0] {
        let l = |a: f32| [galbe(k + a, 7.0, 40.0, -20.0, 8.0), galbe(k + a, 7.0, 40.0, -8.0, 8.0)];
        etoffe(p, &l(0.0), &l(1.0), hex(0xFFFDF4), hex(0xEFF3E4));
    }
    q.forme(&ellipse(0.0, -22.0, 42.0, 9.5, 0.0, 34), hex(0xE6FBF2), hex(0xB4E8D4));
    p.plein(&ellipse(2.0, -20.5, 13.0, 4.0, 0.0, 16), voile(0x2E6F7C, 0.35), voile(0x2E6F7C, 0.35));
    let a = p.plie(vec2(0.0, -20.0), 0.035 * onde(vie, 3.6, 0.0), 1.0, 1.0);
    barre(&a.trait_de(3.8), (0.0, -23.0), (0.0, -76.0), 7.0, (0xFFEBC6, 0xE5AE78));
    // La pomme, claire en bas, là où le caramel ne va pas.
    let fruit = lisse(&symetrie(&[(0.0, -63.0), (15.0, -60.0), (33.0, -68.0), (46.0, -88.0), (49.0, -112.0), (41.0, -133.0), (24.0, -142.0), (8.0, -139.0), (0.0, -133.0)]));
    a.forme(&fruit, hex(0xFFE08A), hex(0xF7C96A));
    // Le caramel rouge et ses coulures ; l'une d'elles s'allonge, et goutte.
    let u = vie.map_or(0.0, |t| (t / 4.2).fract());
    let long = 9.0 * (u / 0.6).min(1.0).powi(2) * if u < 0.6 { 1.0 } else { 0.0 };
    if u >= 0.6 && u < 0.86 {
        let k = (u - 0.6) / 0.26;
        let y = -66.0 + 44.0 * k * k;
        a.trait_de(2.6).forme(&lisse(&[(22.5, y - 9.0), (26.4, y - 1.0), (22.5, y + 3.0), (19.6, y - 1.0)]), hex(0xFF7C86), hex(0xC92F55));
    }
    // Le bord du bas : trois coulures rondes (place, demi-largeur, longueur).
    let coulures = [(-29.0f32, 9.0f32, 14.0f32), (-3.0, 9.5, 17.5), (22.5, 9.0, 13.0 + long)];
    let q4 = a.trait_de(4.2);
    let mut nappe: Vec<Vec2> = fruit.iter().copied().filter(|v| v.y < -96.0).collect();
    nappe.extend((0..=60).map(|i| {
        let x = -46.0 + 92.0 * i as f32 / 60.0;
        vec2(x, -87.0 - 7.0 * (x / 47.0).powi(2) + coulures.iter().map(|c| c.2 * (1.0 - ((x - c.0) / c.1).powi(2)).max(0.0).powf(0.8)).sum::<f32>())
    }));
    if let Mode::Peint(_) = p.mode { creux(&q4, &nappe, hex(0xFF7284), hex(0xC4284F)); }
    a.crayon(&courbe(&[(-13.0, -136.0), (-4.0, -130.5), (4.0, -130.5), (13.0, -136.0)]), 3.2);
    // Le vernis : une fenêtre de lumière, un liseré à droite, un éclat qui glisse.
    a.plein(&lisse(&[(-37.0, -112.0), (-34.0, -126.0), (-23.0, -134.0), (-17.0, -130.0), (-25.0, -122.0), (-29.0, -106.0), (-34.0, -102.0)]), voile(0xFFFFFF, 0.95), voile(0xFFE3E6, 0.6));
    a.plein(&ellipse(-30.0, -95.0, 3.6, 4.6, 0.3, 12), voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.75));
    reflet(&a, &courbe(&[(41.0, -92.0), (43.5, -110.0), (37.0, -126.0)]), 5.0, voile(0xFFB4A8, 0.75));
    if let Some(t) = vie {
        let k = (t / 3.8).fract() * 1.7;
        if k < 1.0 {
            let x = -40.0 + 80.0 * k;
            let h = (1.0 - (x / 47.0).powi(2)).max(0.0).sqrt();
            reflet(&a, &courbe(&[(x + 5.0, -113.0 - 21.0 * h), (x + 8.0 * (k - 0.5), -108.0), (x - 5.0, -103.0 + 14.0 * h)]), 8.0, voile(0xFFFFFF, 0.55 * (k * PI).sin()));
        }
    }
    // Un ruban noué au bâton.
    let r = a.trait_de(3.2);
    for s in [-1.0f32, 1.0] {
        let b = 1.5 * onde(vie, 2.2, s);
        r.forme(&lisse(&[(s * 2.0, -48.0), (s * 13.0, -57.0 - b), (s * 22.0, -54.0 - b), (s * 21.0, -44.0 + b), (s * 12.0, -41.0)]), hex(0xFFF3C0), hex(JAUNE.1));
    }
    r.forme(&arrondi(-5.5, -53.0, 11.0, 11.0, 4.5), hex(0xFFF6D0), hex(0xF5C468));
}

/// Une boucle de sucre filé.
fn boucle(x: f32, y: f32, r: f32, a0: f32, s: f32) -> Vec<Vec2> {
    (0..=16).map(|i| { let k = i as f32 / 16.0; vec2(x, y) + Vec2::from_angle(a0 + s * k * 4.6) * r * (1.0 - 0.72 * k) }).collect()
}

fn barbe(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(4.0);
    // Le cornet rayé, planté dans son pot.
    let bord = |s: f32, y: f32| vec2(s * (5.0 + 14.0 * (-8.0 - y) / 84.0), y);
    q.forme(&[bord(-1.0, -92.0), bord(1.0, -92.0), bord(1.0, -8.0), bord(-1.0, -8.0)], hex(0xFFFDF4), hex(0xF8DFD6));
    semis(p, (0..4).map(|k| { let y = -30.0 - 16.0 * k as f32; (vec![bord(-0.86, y), bord(-0.86, y - 8.0), bord(0.86, y - 17.0), bord(0.86, y - 9.0)], hex(ROSE.1), hex(ROSE.1)) }));
    p.forme(&lisse(&symetrie(&[(0.0, 1.0), (22.0, 0.0), (31.0, -6.0), (32.0, -20.0), (27.0, -33.0), (0.0, -33.0)])), hex(BLEU.0), hex(BLEU.1));
    semis(p, [-20.0f32, -7.0, 7.0, 20.0].map(|x| (rond(x, -15.0 + 0.004 * x * x, 3.4), hex(0xFFFDF4), hex(0xFFEFD0))));
    q.forme(&arrondi(-33.0, -39.0, 66.0, 11.0, 5.5), hex(0xDCE5FF), hex(0x9FB0F0));
    p.ligne(&poly(&[(-25.0, -35.4), (6.0, -35.4)]), 2.6, voile(0xFFFFFF, 0.85));
    // Une mèche s'envole et fond.
    if let Some(t) = vie {
        for k in 0..2 {
            let u = (t * 0.17 + 0.5 * k as f32).fract();
            let (x, y, r) = (34.0 + 30.0 * u + 7.0 * (u * 8.0).sin(), -178.0 - 34.0 * u, 11.0 * (1.0 - 0.5 * u));
            let a = (u * 5.0).min(1.0) * (1.0 - u * u);
            p.plein(&bosses(x, y, r * 1.4, r * 0.9, 7, 0.14, u * 2.0), voile(if k == 0 { 0xFFD2E4 } else { 0xD4DEFF }, a), voile(if k == 0 { 0xFFB0D0 } else { 0xB4C6FF }, a));
        }
    }
    // Le nuage respire : des boules roses, puis bleues vers le bas.
    let s = onde(vie, 3.4, 0.0);
    let n = p.plie(vec2(0.0, -84.0), 0.02 * onde(vie, 5.0, 1.0), 1.0 + 0.018 * s, 1.0 + 0.028 * s);
    let boules = [
        (30.0f32, -106.0f32, 27.0f32, 0u8), (-30.0, -106.0, 28.0, 0), (0.0, -98.0, 27.0, 0), (43.0, -132.0, 25.0, 1), (-43.0, -133.0, 25.0, 0), (0.0, -128.0, 34.0, 1),
        (29.0, -157.0, 27.0, 2), (-28.0, -158.0, 27.0, 1), (1.0, -168.0, 27.0, 2), (12.0, -189.0, 13.0, 2),
    ];
    let teintes = [(0xD3DCFFu32, 0x9DB4F6u32), (0xF1D0FA, 0xCFA8EE), (0xFFDCEA, 0xFFA4C8)];
    soude(&n, |n| {
        for (k, &(x, y, r, c)) in boules.iter().enumerate() {
            let c = teintes[c as usize];
            n.forme(&bosses(x, y, r, r * 0.95, 9, 0.05, k as f32), hex(c.0), hex(c.1));
        }
    });
    for (x, y, r, a, d, c) in [(-26.0, -156.0, 15.0, 2.6, 1.0, 0xD98AC6u32), (24.0, -160.0, 14.0, 0.4, -1.0, 0xE97AAA), (2.0, -130.0, 18.0, 3.6, 1.0, 0xB488D8), (-38.0, -128.0, 12.0, 1.8, 1.0, 0x7F94E4), (40.0, -128.0, 12.0, 1.2, -1.0, 0xB488D8), (-24.0, -101.0, 13.0, 2.8, -1.0, 0x7F94E4), (26.0, -101.0, 13.0, 0.2, 1.0, 0x7F94E4)] {
        reflet(&n, &boucle(x, y, r, a, d), 3.4, voile(c, 0.85));
    }
    for v in [[(-20.0f32, -178.0f32), (-32.0, -174.0), (-41.0, -163.0)], [(-54.0, -146.0), (-59.0, -138.0), (-59.0, -129.0)], [(4.0, -190.0), (-6.0, -188.0), (-13.0, -182.0)]] {
        reflet(&n, &courbe(&v), 5.0, voile(0xFFFFFF, 0.9));
    }
    // Des grains de sucre scintillent.
    for k in 0..7u32 {
        let e = vie.map_or(0.7, |t| (t * 1.3 + k as f32 * 2.3).sin().max(0.0));
        let v = n.p(-44.0 + 88.0 * des(k, 71), -178.0 + 80.0 * des(k, 72));
        if let Mode::Peint(_) = p.mode { eclat(v, 5.0 * e * p.p(0.0, 0.0).distance(p.p(1.0, 0.0)), voile(0xFFFFFF, 0.95)); }
    }
}

/// Un grain éclaté, tourné de `a` : trois ou quatre bosses, un creux de caramel.
fn eclate(p: &Plume, x: f32, y: f32, r: f32, a: f32) {
    let q = p.va(x, y).plie(Vec2::ZERO, a, r / 11.0, r / 11.0).trait_de(3.2);
    q.forme(&bosses(0.0, 0.0, 12.5, 11.0, 5, 0.26, 0.5), hex(0xFFFEF2), hex(0xFFE7AE));
    semis(&q, [(ellipse(1.5, 2.5, 4.6, 3.0, 0.5, 10), hex(0xFFD07C), hex(0xF6B65E)), (ellipse(-4.4, -4.2, 3.2, 2.0, -0.5, 10), WHITE, WHITE), (ellipse(5.6, -3.4, 2.2, 1.5, 0.6, 8), WHITE, WHITE)]);
}

fn popcorn(p: &Plume, vie: Option<f32>) {
    // Trois grains sautent, chacun à son tour, et retombent dans le tas.
    if let Some(t) = vie {
        for k in 0..3 {
            let u = (t * 0.36 + k as f32 / 3.0).fract() / 0.62;
            if u < 1.0 {
                let (x0, l) = ([-22.0f32, 6.0, 30.0][k], [-20.0f32, 5.0, 18.0][k]);
                eclate(p, x0 + l * u, -112.0 - 176.0 * u * (1.0 - u), 9.5, u * 5.0 + k as f32);
            }
        }
    }
    let s = 0.012 * onde(vie, 1.2, 0.0);
    let q = p.plie(Vec2::ZERO, 0.0, 1.0 + s, 1.0 - s);
    // Le tas, du fond vers l'avant.
    q.forme(&lisse(&[(-40.0, -84.0), (-44.0, -110.0), (-28.0, -132.0), (0.0, -142.0), (30.0, -130.0), (44.0, -108.0), (42.0, -84.0)]), hex(0xF6C98A), hex(0xE9A96A));
    for (k, (x, y, r)) in [(-10.0f32, -140.0f32, 13.0f32), (12.0, -141.0, 12.5), (-28.0, -127.0, 13.0), (2.0, -128.0, 14.5), (30.0, -127.0, 13.0), (-46.0, -111.0, 12.5), (-19.0, -113.0, 14.0), (14.0, -113.0, 14.0), (43.0, -113.0, 13.0), (-34.0, -99.0, 12.5), (-3.0, -99.0, 13.0), (29.0, -101.0, 12.5), (52.0, -101.0, 10.5)].into_iter().enumerate() {
        eclate(&q, x, y - 1.2 * onde(vie, 0.9, k as f32 * 1.7).max(0.0), r, k as f32 * 1.3);
    }
    // La boîte, de trois quarts : la face et le côté, à rayures, au bord dentelé.
    let face = |u: f32, v: f32| vec2(-42.0 + 62.0 * u + v * (-15.0 + 22.0 * u), -92.0 * v);
    let cote = |u: f32, v: f32| vec2(20.0 + 24.0 * u + v * (7.0 + 6.0 * u), -8.0 * u - v * (92.0 + 1.0 * u));
    // Les coins du bas sont émoussés, sauf à l'arête qui joint les deux pans.
    let pan = |f: &dyn Fn(f32, f32) -> Vec2, n: usize| -> Vec<Vec2> {
        let mut v = if n == 3 { vec![f(0.0, 0.0)] } else { vec![f(0.07, 0.0), f(0.0, 0.05)] };
        v.extend((0..=8 * n).map(|i| { let k = i as f32 / 8.0; f(k / n as f32, 0.98 + 0.09 * (k.fract() * PI).sin()) }));
        v.extend(if n == 3 { vec![f(1.0, 0.05), f(0.9, 0.0)] } else { vec![f(1.0, 0.035), f(0.95, 0.0)] });
        v
    };
    for (f, n, ombre) in [(&cote as &dyn Fn(f32, f32) -> Vec2, 3usize, 0.22f32), (&face, 5, 0.0)] {
        let bord = pan(f, n);
        creux(&q, &bord, hex(CREME.0), hex(CREME.1));
        for k in (0..n).step_by(2) {
            let l = |k: usize, d: f32| [f((k as f32 + d) / n as f32, 0.985), f((k as f32 + d) / n as f32, 0.02)];
            let (a, b) = (l(k, 0.0), l(k + 1, 0.0));
            let feston: Vec<Vec2> = (0..=8).map(|i| f((k as f32 + i as f32 / 8.0) / n as f32, 0.98 + 0.085 * (i as f32 / 8.0 * PI).sin())).collect();
            q.plein(&feston, hex(0xFF9AA6), hex(0xFF9AA6));
            q.plein(&[a[0], b[0], b[1], a[1]], hex(0xFF9AA6), hex(CERISE.1));
        }
        if ombre > 0.0 {
            q.plein(&[f(0.0, 0.97), f(1.0, 0.97), f(1.0, 0.0), f(0.0, 0.0)], voile(0x5A2E80, ombre), voile(0x5A2E80, ombre + 0.12));
        }
        cercle(&q, &bord, q.ep);
    }
    q.plein(&[face(0.03, 0.96), face(0.97, 0.96), face(0.97, 0.86), face(0.03, 0.86)], voile(0x8A2E60, 0.28), voile(0x8A2E60, 0.0));
    // Un médaillon et son étoile.
    let m = face(0.5, 0.47);
    q.trait_de(3.2).forme(&ellipse(m.x, m.y, 21.0, 22.5, 0.0, 30), hex(0xFFFDF2), hex(0xFFECC4));
    q.plein(&etoile(m.x, m.y + 0.5, 14.5, 0.52, 5, 0.0), hex(JAUNE.0), hex(0xF2A23E));
    reflet(&q, &[face(0.08, 0.82), face(0.1, 0.4)], 4.4, voile(0xFFFFFF, 0.8));
}

fn canard(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(4.0);
    // Le bac : ses planches, son cerclage d'or, sa margelle, l'eau.
    let bac = plateau(76.0, -42.0, -13.0, 15.0);
    p.forme(&bac, hex(ROSE.0), hex(ROSE.1));
    for k in [1.0f32, 3.0, 5.0, 7.0, 9.0] {
        let l = |a: f32| -> Vec<Vec2> { (0..=3).map(|i| { let v = galbe(k + a, 10.0, 74.0, -36.0 + 8.0 * i as f32, 13.0); vec2(v.x, v.y - 2.0) }).collect() };
        etoffe(p, &l(0.0), &l(1.0), hex(0xFFF6EE), hex(0xF8DDE4));
    }
    let cercle_or: Vec<Vec2> = (0..=20).map(|i| galbe(i as f32, 20.0, 74.5, -20.0, 14.0)).collect();
    p.crayon(&cercle_or, 9.0);
    p.ligne(&cercle_or, 4.4, hex(0xFFD98A));
    q.forme(&ellipse(0.0, -44.0, 81.0, 17.0, 0.0, 44), hex(0xFFFDF4), hex(0xF3D3DE));
    let eau = ellipse(0.0, -43.0, 70.0, 11.5, 0.0, 40);
    p.plein(&eau, hex(0x7FC4EC), hex(0xB4ECF2));
    cercle(p, &eau, 3.0);
    // Des ronds dans l'eau s'élargissent autour de lui.
    for k in 0..2 {
        let u = vie.map_or(0.3 + 0.35 * k as f32, |t| (t * 0.32 + k as f32 * 0.5).fract());
        let o: Vec<Vec2> = (0..=24).map(|i| { let v = Vec2::from_angle(i as f32 / 24.0 * TAU); vec2(-4.0 + v.x * (38.0 + 26.0 * u), -43.5 + v.y * (5.0 + 4.5 * u)) }).collect();
        p.ligne(&o, 2.0, voile(0xFFFFFF, 0.75 * (1.0 - u)));
    }
    // La canne, posée contre le bac : son fil, son crochet.
    let b = onde(vie, 2.8, 0.0);
    let bout = vec2(14.0, -131.0);
    let c = bout + vec2(-7.0 - 5.0 * b, 20.0);
    q.trait_de(3.4).tige(&poly(&[(86.0, -6.0), (bout.x, bout.y)]), 4.4, hex(0xE9B47C));
    q.trait_de(3.4).tige(&poly(&[(86.0, -6.0), (72.5, -29.5)]), 6.0, hex(CERISE.1));
    p.ligne(&[bout, c], 2.2, hex(0x7A64AC));
    p.crayon(&courbe(&[(c.x, c.y - 2.0), (c.x + 0.5, c.y + 6.0), (c.x - 4.0, c.y + 10.0), (c.x - 9.0, c.y + 6.0), (c.x - 8.5, c.y + 3.0)]), 3.2);
    // Le canard dodeline ; la tête et le corps ne font qu'un.
    let c = p.va(-4.0 + 2.0 * onde(vie, 4.1, 0.0), 1.2 * b).plie(vec2(-4.0, -46.0), 0.07 * onde(vie, 2.8, 0.9), 1.0, 1.0);
    c.trait_de(3.0).tige(&poly(&[(-19.0, -106.0), (-19.0, -112.0)]), 1.6, hex(0xFFE29A));
    // L'anneau ; son trou est trop petit pour des tirets, la silhouette le ferme.
    if let Mode::Peint(_) = p.mode { membre(&c.trait_de(2.6), &(0..=18).map(|i| vec2(-19.0, -118.5) + Vec2::from_angle(i as f32 / 18.0 * TAU + 1.6) * 6.4).collect::<Vec<_>>(), |_| 5.6, hex(0xFFE29A), hex(0xF0AE4E)); } else { c.forme(&rond(-19.0, -118.5, 9.0), WHITE, WHITE); }
    soude(&c.trait_de(4.0), |c| {
        c.forme(&lisse(&[(-43.0, -45.0), (-47.0, -58.0), (-36.0, -69.0), (-10.0, -68.0), (12.0, -68.0), (30.0, -76.0), (44.0, -86.0), (45.0, -68.0), (37.0, -52.0), (27.0, -43.0), (-8.0, -40.0), (-34.0, -41.0)]), hex(0xFFE98E), hex(0xF6B546));
        c.forme(&ellipse(-19.0, -87.0, 21.0, 20.0, 0.0, 28), hex(0xFFF3AE), hex(0xFFD766));
    });
    c.trait_de(3.4).forme(&lisse(&[(-4.0, -62.0), (8.0, -66.0), (24.0, -66.0), (33.0, -69.0), (28.0, -56.0), (14.0, -50.0), (1.0, -53.0)]), hex(0xFFEFA0), hex(0xF7BE54));
    c.crayon(&courbe(&[(13.0, -57.0), (20.0, -58.0), (25.0, -61.0)]), 2.4);
    c.trait_de(3.4).forme(&lisse(&[(-34.0, -89.0), (-45.0, -90.0), (-55.0, -86.0), (-49.0, -80.0), (-36.0, -78.0), (-32.0, -83.0)]), hex(0xFFB56C), hex(0xF0824A));
    c.crayon(&courbe(&[(-52.0, -85.0), (-44.0, -84.0), (-37.0, -84.5)]), 2.0);
    yeux(&c, -25.0, -92.0, 0.0, 4.6, vie, 3.7);
    c.plein(&ellipse(-15.0, -83.0, 5.4, 3.8, 0.0, 14), voile(0xFF8F9E, 0.7), voile(0xFF8F9E, 0.7));
    reflet(&c, &courbe(&[(-31.0, -100.0), (-21.0, -104.0), (-10.0, -101.0)]), 4.4, voile(0xFFFFFF, 0.8));
    // L'eau lui mouille le ventre.
    p.plein(&lisse(&[(-52.0, -42.0), (-36.0, -45.0), (-20.0, -43.0), (0.0, -45.0), (18.0, -43.0), (32.0, -45.0), (44.0, -42.0), (30.0, -35.0), (-6.0, -32.8), (-38.0, -35.0)]), hex(0xA4DEF2), hex(0xB0E9F2));
    p.ligne(&courbe(&[(-50.0, -42.5), (-36.0, -45.0), (-20.0, -43.0), (0.0, -45.0), (18.0, -43.0), (32.0, -45.0), (42.0, -42.5)]), 2.4, voile(0xFFFFFF, 0.95));
}

fn marteau(p: &Plume, vie: Option<f32>) {
    let p = &p.va(-11.0, 0.0);
    let q = p.trait_de(4.0);
    // Le palet monte d'un coup, tinte tout en haut, puis redescend doucement.
    let u = vie.map_or(1.3, |t| t % 4.6);
    let k = if u < 0.6 { sort(u / 0.6) } else { 1.0 - ((u - 1.0) / 2.6).clamp(0.0, 1.0) };
    let tinte = vie.map_or(0.0, |_| if u > 0.55 && u < 2.4 { (-(u - 0.55) * 2.2).exp() * ((u - 0.55) * 26.0).sin() } else { 0.0 });
    let (bas, haut) = (-52.0, -206.0);
    // Le socle et ses marches, puis la planche graduée.
    p.forme(&arrondi(-50.0, -13.0, 100.0, 14.0, 5.0), hex(BLEU.0), hex(BLEU.1));
    q.forme(&arrondi(-42.0, -25.0, 84.0, 14.0, 5.0), hex(0xD3DEFF), hex(0x8D9FE8));
    let bord = |y: f32| 25.0 + 5.0 * (y + 214.0) / 190.0;
    p.forme(&lisse_coins(&[(-bord(-24.0), -24.0), (-bord(-214.0), -214.0), (bord(-214.0), -214.0), (bord(-24.0), -24.0)], 5.0), hex(0xFFFDF4), hex(0xF8E4D8));
    let paliers = [0x7ED8BCu32, 0xB4E3A0, 0xFFE28A, 0xFFC27C, 0xFF9C8A, 0xF77FA8, 0xE9618C];
    let pas = (haut - bas) / 7.0;
    semis(p, paliers.iter().enumerate().flat_map(|(i, &c)| {
        let (y0, y1) = (bas + 12.0 + pas * i as f32, bas + 14.0 + pas * (i + 1) as f32);
        let allume = vie.is_some() && k * 7.0 > i as f32 + 0.2;
        [-1.0f32, 1.0].map(|s| {
            let x = |y: f32, d: f32| s * (bord(y) - d);
            (poly(&[(x(y0, 5.0), y0), (x(y1, 5.0), y1), (s * 7.5, y1), (s * 7.5, y0)]), mele(c, 0xFFFFFF, if allume { 0.5 } else { 0.2 }), mele(c, 0xFFFFFF, if allume { 0.25 } else { 0.0 }))
        })
    }));
    // La rainure du palet, et les traits de la graduation.
    semis(p, (1..7).flat_map(|i| [-1.0f32, 1.0].map(|s| (brin(vec2(s * 9.0, bas + 13.0 + pas * i as f32), vec2(s * 19.0, bas + 13.0 + pas * i as f32), 2.4), voile(0xFFFFFF, 0.9), voile(0xFFFFFF, 0.9)))));
    q.trait_de(2.8).forme(&arrondi(-5.5, haut - 2.0, 11.0, bas - haut + 14.0, 5.5), hex(0x8D78C4), hex(0x5F4C9C));
    let y = bas + (haut - bas) * k;
    if vie.is_some() { lueur(p, 0.0, y, 26.0, 22.0, voile(0xFFF6C0, 0.8)); }
    q.trait_de(3.2).forme(&arrondi(-13.0, y - 5.0, 26.0, 12.0, 5.0), hex(CERISE.0), hex(CERISE.1));
    p.ligne(&poly(&[(-7.0, y - 1.6), (4.0, y - 1.6)]), 2.4, voile(0xFFFFFF, 0.85));
    // La couronne : un soleil d'or, la cloche, une étoile.
    if vie.is_some() { lueur(p, 0.0, -238.0, 54.0, 50.0, voile(0xFFF3B0, 0.35 + 0.6 * tinte.abs())); }
    p.forme(&bosses(0.0, -234.0, 36.0, 34.0, 14, 0.1, 0.0), hex(ROSE.0), hex(ROSE.1));
    semis(p, (0..14).map(|i| { let v = Vec2::from_angle(i as f32 / 14.0 * TAU + 0.22) * vec2(29.0, 27.4); (rond(v.x, v.y - 234.0, 2.5), hex(0xFFFDF0), hex(0xFFE9A4)) }));
    let c = p.plie(vec2(0.0, -254.0), 0.28 * tinte, 1.0, 1.0);
    let c3 = c.trait_de(3.6);
    c3.trait_de(3.0).forme(&rond(-2.5 * tinte, -218.0, 4.6), hex(0xF3C98A), hex(0xC98A56));
    c3.forme(&lisse(&[(-21.0, -221.0), (-15.0, -229.0), (-13.0, -243.0), (0.0, -253.0), (13.0, -243.0), (15.0, -229.0), (21.0, -221.0), (0.0, -218.0)]), hex(0xFFF0B0), hex(0xF0AE4E));
    reflet(&c, &courbe(&[(-11.0, -228.0), (-8.0, -240.0), (-1.0, -247.0)]), 4.0, voile(0xFFFFFF, 0.85));
    q.trait_de(3.4).forme(&etoile(0.0, -265.0, 14.0, 0.52, 5, 0.1 * tinte), hex(0xFFF6C4), hex(0xFFCB5E));
    // Le plot où l'on frappe, et le maillet appuyé.
    q.forme(&arrondi4(-17.0, -40.0, 34.0, 16.0, [8.0, 8.0, 3.0, 3.0]), hex(0xC9B4F4), hex(0x8F78D0));
    p.ligne(&poly(&[(-10.0, -36.0), (5.0, -36.0)]), 3.0, voile(0xFFFFFF, 0.7));
    let m = p.va(41.0, -26.0).plie(Vec2::ZERO, -0.34, 1.0, 1.0);
    barre(&m.trait_de(3.6), (0.0, -14.0), (0.0, -92.0), 6.0, (0xFFE0AE, 0xDDA06C));
    let m4 = m.trait_de(4.0);
    m4.forme(&arrondi(-23.0, -17.0, 46.0, 31.0, 6.0), hex(JAUNE.0), hex(0xEFA24C));
    for s in [-1.0f32, 1.0] { m4.forme(&arrondi(s * 21.0 - 5.0, -20.0, 10.0, 37.0, 4.5), hex(CERISE.0), hex(CERISE.1)); }
    m.ligne(&poly(&[(-12.0, -10.0), (10.0, -10.0)]), 4.0, voile(0xFFFFFF, 0.7));
}

/// Un polygone aux coins à peine émoussés.
fn lisse_coins(v: &[(f32, f32)], r: f32) -> Vec<Vec2> {
    let (q, n) = (poly(v), v.len());
    (0..n).flat_map(|i| {
        let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
        let (u, v) = (b + (a - b).normalize_or_zero() * r, b + (c - b).normalize_or_zero() * r);
        [u, b.lerp(u.lerp(v, 0.5), 0.5), v]
    }).collect()
}

fn auto(p: &Plume, vie: Option<f32>) {
    let q = p.va(0.8 * onde(vie, 0.23, 0.0), 0.5 * onde(vie, 0.19, 1.0)).plie(Vec2::ZERO, 0.014 * onde(vie, 2.6, 0.0), 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    // La perche, son frotteur, ses étincelles.
    let b = 1.4 * onde(vie, 1.7, 0.0);
    membre(&q.trait_de(3.4), &courbe(&[(63.0, -66.0), (65.0, -96.0), (62.0 + b, -121.0)]), |_| 8.4, hex(0xEDE6FF), hex(0xB3A3DE));
    if let Some(t) = vie {
        lueur(&q, 62.0 + b, -128.0, 36.0, 24.0, voile(0xFFF3B0, 0.7 + 0.2 * onde(vie, 0.9, 0.0)));
        for k in 0..6u32 {
            let u = (t * 0.75 + des(k, 61)).fract();
            let v = Vec2::from_angle(-PI * (0.05 + 0.9 * des(k, 62))) * vec2(38.0, 18.0) * u + vec2(62.0 + b, -128.0 + 26.0 * u * u);
            eclat(q.p(v.x, v.y), (1.0 - u) * 10.0 * q.p(0.0, 0.0).distance(q.p(1.0, 0.0)), voile(if k % 2 == 0 { 0xFFF6C8 } else { 0xFFFFFF }, 1.0 - u * u));
        }
    }
    q4.trait_de(3.4).forme(&arrondi4(45.0 + b, -130.0, 34.0, 11.0, [7.0, 7.0, 3.0, 3.0]), hex(JAUNE.0), hex(JAUNE.1));
    // La caisse, vue de trois quarts, et l'habitacle ouvert.
    q.forme(&lisse(&[(-60.0, -68.0), (-20.0, -73.0), (40.0, -73.0), (72.0, -68.0), (83.0, -50.0), (76.0, -24.0), (34.0, -9.0), (-20.0, -8.0), (-66.0, -20.0), (-78.0, -44.0)]), hex(0xB4F0DC), hex(0x3FA593));
    let trou = ellipse(22.0, -64.0, 51.0, 13.5, 0.0, 36);
    q.plein(&trou, hex(0x4A3578), hex(0x7A5AA6));
    cercle(&q, &trou, 3.6);
    // Le siège capitonné.
    q.forme(&lisse(&[(4.0, -60.0), (0.0, -86.0), (9.0, -104.0), (30.0, -111.0), (52.0, -106.0), (63.0, -88.0), (61.0, -60.0), (32.0, -56.0)]), hex(ROSE.0), hex(ROSE.1));
    q.plein(&ellipse(32.0, -61.0, 25.0, 6.0, 0.0, 24), hex(0xFFC4DA), hex(0xF58DB4));
    semis(&q, [(20.0, -94.0), (41.0, -94.0), (30.0, -82.0), (15.0, -78.0), (48.0, -78.0)].map(|(x, y)| (rond(x, y, 2.4), hex(0xC94C80), hex(0xC94C80))));
    reflet(&q, &courbe(&[(6.5, -78.0), (9.0, -94.0), (21.0, -104.0)]), 5.0, voile(0xFFFFFF, 0.85));
    // Le capot bombé et le volant, qui tourne à peine.
    let v = q.va(-19.0, -91.0).plie(Vec2::ZERO, 0.42, 0.66, 1.0);
    if let Mode::Peint(_) = p.mode { barre(&q.trait_de(3.0), (-36.0, -66.0), (-20.0, -90.0), 3.6, (0xEDE6FF, 0xB3A3DE)); }
    let r = 0.5 * onde(vie, 3.3, 0.0);
    semis(&v, (0..3).map(|k| (brin(Vec2::ZERO, Vec2::from_angle(r + PI * 0.5 + k as f32 * TAU / 3.0) * 17.0, 4.6), p.encre, p.encre)));
    membre(&v.trait_de(3.0), &(0..=24).map(|i| Vec2::from_angle(i as f32 / 24.0 * TAU) * 18.5).collect::<Vec<_>>(), |_| 9.0, hex(0xFFF3D2), hex(0xFFF3D2));
    q.forme(&lisse(&[(-78.0, -56.0), (-66.0, -74.0), (-46.0, -80.0), (-27.0, -72.0), (-17.0, -52.0), (-16.0, -26.0), (-30.0, -8.0), (-58.0, -12.0), (-79.0, -30.0)]), hex(0xD0FAEC), hex(0x4DB6A2));
    q.plein(&lisse(&[(-78.0, -30.0), (-52.0, -20.0), (-14.0, -17.0), (36.0, -18.0), (79.0, -31.0), (74.0, -20.0), (34.0, -10.0), (-20.0, -9.0), (-62.0, -16.0)]), voile(0x2E7F8C, 0.3), voile(0x2E7F8C, 0.5));
    reflet(&q, &courbe(&[(-71.0, -56.0), (-62.0, -68.0), (-47.0, -73.0), (-34.0, -69.0)]), 7.5, voile(0xFFFFFF, 0.95));
    reflet(&q, &courbe(&[(-8.0, -47.0), (22.0, -48.0), (56.0, -51.0), (76.0, -58.0)]), 4.6, voile(0xFFFAEC, 0.95));
    // Deux phares ; une étoile sur le flanc.
    for (x, y, rx) in [(-67.0f32, -41.0f32, 7.5f32), (-36.0, -37.0, 10.5)] {
        if vie.is_some() { lueur(&q, x, y, 30.0, 27.0, voile(0xFFF6C4, 0.75 + 0.2 * onde(vie, 1.9, 0.0))); }
        q4.trait_de(3.4).forme(&ellipse(x, y, rx, 10.5, 0.0, 24), hex(0xFFFDE8), hex(0xFFD983));
        q.plein(&ellipse(x - rx * 0.3, y - 4.0, rx * 0.34, 2.8, 0.0, 10), WHITE, WHITE);
    }
    q.trait_de(3.0).forme(&etoile(31.0, -35.5, 12.5, 0.54, 5, -0.08), hex(0xFFF6C0), hex(0xFFC353));
    // Le boudin de caoutchouc fait le tour.
    let arc = |w: f32, y: f32, f: f32| (0..=20).map(move |i| galbe(i as f32, 20.0, w, y, f)).collect::<Vec<Vec2>>();
    let mut boudin = arc(84.0, -34.0, 17.0);
    boudin.extend(poly(&[(87.5, -33.0), (90.0, -28.0), (89.0, -22.0)]));
    boudin.extend(arc(86.0, -17.0, 18.0).into_iter().rev());
    boudin.extend(poly(&[(-89.0, -22.0), (-90.0, -28.0), (-87.5, -33.0)]));
    q.forme(&boudin, hex(0xA595DC), hex(0x584B92));
    reflet(&q, &arc(81.0, -27.0, 16.0)[1..13], 5.0, voile(0xFFFFFF, 0.55));
    semis(&q, (1..8).map(|k| { let v = galbe(k as f32, 8.0, 84.0, -17.0, 13.0); (rond(v.x, v.y, 2.6), hex(0xFFF0B8), hex(0xF3B95C)) }));
}

/// Une toile ronde vue de face : la rayure `k` sur `n`, à la hauteur `v` (0 en haut, 1 en bas). `w` : la demi-largeur ;
/// `y` : la hauteur du bord ; `f` : la flèche du devant.
fn galbe(k: f32, n: f32, w: f32, y: f32, f: f32) -> Vec2 {
    let s = (PI * (k / n - 0.5)).sin();
    vec2(w * s, y + f * (1.0 - s * s))
}

/// Le contour et les rayures d'une toile ronde ; `w`, `y`, `f` dépendent de la hauteur.
fn toile(p: &Plume, n: usize, forme: impl Fn(f32) -> (f32, f32, f32), c: Duo, d: Duo) {
    let v = |k: f32, u: f32| { let (w, y, f) = forme(u); galbe(k, n as f32, w, y, f) };
    let cote = |k: usize| -> Vec<Vec2> { (0..=10).map(|i| v(k as f32, i as f32 / 10.0)).collect() };
    // Les deux pointes du bas sont émoussées : la lueur y ferait un pic.
    let mut tour = cote(0)[..10].to_vec();
    let large = forme(0.9).0 + 0.5;
    tour.extend((1..4 * n).map(|i| v(i as f32 / 4.0, 1.0)).filter(|b| b.x.abs() < large));
    tour.extend(cote(n)[..10].iter().rev());
    tour.extend((1..n).rev().map(|i| v(i as f32, 0.0)));
    creux(p, &tour, hex(c.0), hex(c.1));
    for k in (0..n).step_by(2) { etoffe(p, &cote(k), &cote(k + 1), hex(d.0), hex(d.1)); }
    // L'ombre tourne vers la droite, la lumière est à gauche.
    for (k, a) in [(n - 1, 0.24f32), (n - 2, 0.12)] {
        etoffe(p, &cote(k), &cote(k + 1), voile(0x4A2E80, a * 0.5), voile(0x4A2E80, a));
    }
    if let Mode::Peint(_) = p.mode { cercle(p, &tour, p.ep); }
}

/// Un lambrequin à festons, sous un bord rond.
fn lambrequin(p: &Plume, n: usize, (w, y, f): (f32, f32, f32), h: f32, c: Duo) {
    // Les coins sont rabattus : la lueur y ferait un pic.
    let mut v = vec![vec2(-w, y - h * 0.1)];
    v.extend((3..=4 * n - 3).map(|i| galbe(i as f32 / 4.0, n as f32, w, y - h * 0.45, f)));
    v.push(vec2(w, y - h * 0.1));
    v.extend((2..=6 * n - 2).rev().map(|i| {
        let k = i as f32 / 6.0;
        let fuite = (2.6 * (PI * (k / n as f32 - 0.5)).cos()).min(1.0);
        galbe(k, n as f32, w, y + h * (0.3 + 0.57 * fuite * (k.fract() * PI).sin()), f)
    }));
    creux(p, &v, hex(c.0), hex(c.1));
}

/// Un fanion au bout de sa hampe, qui claque doucement.
fn fanion(p: &Plume, x: f32, y: f32, h: f32, l: f32, c: Duo, f: f32) {
    barre(&p.trait_de(3.0), (x, y), (x, y - h), 2.0, CREME);
    let e = l * 0.34;
    p.trait_de(3.4).forme(&lisse(&[(x + 1.0, y - h), (x + l * 0.5, y - h + 2.0 + f), (x + l, y - h + e - f), (x + l * 0.5, y - h + 1.8 * e + f * 0.6), (x + 1.0, y - h + 2.0 * e)]), hex(c.0), hex(c.1));
}

fn chapiteau(p: &Plume, vie: Option<f32>) {
    let f = |k: f32| 2.4 * onde(vie, 1.3, k);
    let l = 0.5 + 0.5 * onde(vie, 3.4, 0.0);
    fanion(p, 0.0, -148.0, 36.0, 34.0, ROSE, f(0.0));
    for (s, k) in [(-1.0f32, 1.0f32), (1.0, 2.2)] {
        fanion(p, s * 104.0, -80.0, 34.0, 20.0 , JAUNE, f(k));
        barre(&p.trait_de(3.4), (s * 104.0, -84.0), (s * 104.0, -3.0), 4.0, JAUNE);
    }
    // Les murs, puis l'entrée d'où sort la lumière.
    toile(p, 10, |u| (97.0 + 4.0 * u, -84.0 + 78.0 * u, 7.0), CREME, BLEU);
    if vie.is_some() { lueur(p, 0.0, -30.0, 72.0, 62.0, voile(0xFFF2B0, 0.45 + 0.25 * l)); }
    let q = p.trait_de(3.8);
    q.forme(&lisse(&[(-31.0, 0.0), (-29.0, -34.0), (-19.0, -58.0), (0.0, -76.0), (19.0, -58.0), (29.0, -34.0), (31.0, 0.0), (0.0, 2.0)]), mele(0xFFE79A, 0xFFF6C4, l), mele(0xFFAA66, 0xFFC97C, l));
    lueur(p, 0.0, -20.0, 26.0, 32.0, voile(0xFFFCE4, 0.8));
    // Quelqu'un jongle, là-dedans : trois balles passent dans la lumière.
    if let Some(t) = vie {
        for k in 0..3 {
            let u = (t * 0.55 + k as f32 / 3.0).fract();
            let (x, y) = (-11.0 * (u * TAU).cos(), -14.0 - 34.0 * (u * TAU).sin().max(0.0) + 5.0 * (u * TAU).sin().min(0.0).abs());
            p.rond(x, y, 3.8, hex([ROSE.1, BLEU.1, MENTHE.1][k]));
        }
    }
    for s in [-1.0f32, 1.0] {
        let b = 1.5 * onde(vie, 3.0, s);
        q.forme(&lisse(&[(s * 2.0, -78.0), (s * 7.0, -56.0), (s * 19.0 + b, -34.0), (s * 23.0, -26.0), (s * 21.0 + b, -12.0), (s * 24.0 + b, 0.0), (s * 37.0, 0.0), (s * 36.0, -34.0), (s * 24.0, -62.0)]), hex(ROSE.0), hex(ROSE.1));
        p.ligne(&courbe(&[(s * 12.0, -62.0), (s * 27.0, -38.0), (s * 28.0, -28.0)]), 2.4, hex(0xD9588C));
        p.ligne(&courbe(&[(s * 28.0, -22.0), (s * 28.0 + b, -10.0), (s * 30.0, -2.0)]), 2.4, hex(0xD9588C));
        q.trait_de(2.8).forme(&arrondi(s * 28.0 - 8.0, -30.0, 16.0, 6.6, 3.0), hex(JAUNE.0), hex(JAUNE.1));
    }
    // Le toit creusé, son lambrequin d'or, son collier d'ampoules.
    let toit = |u: f32| (10.0 + 100.0 * (0.42 * u + 0.58 * u.powf(2.4)), -148.0 + 64.0 * u, 11.0 * u);
    toile(p, 10, toit, CREME, BLEU);
    lambrequin(&q, 10, (110.0, -82.0, 11.0), 15.0, JAUNE);
    reflet(p, &courbe(&[(-15.0, -138.0), (-31.0, -112.0), (-64.0, -92.0)]), 5.0, voile(0xFFFFFF, 0.6));
    let lampes: Vec<_> = (1..10).map(|k| { let v = galbe(k as f32, 10.0, 110.0, -83.0, 11.0); (v.x, v.y, 2.7, if vie.is_some() { 0xFFF0A8 } else { 0xFFD9C0 }) }).collect();
    if let Some(t) = vie { ampoules(p, &lampes, 0.26, t) } else { semis(p, lampes.iter().map(|l| (rond(l.0, l.1, l.2), hex(0xFFFDF0), hex(0xFFF0C0)))) }
    q.forme(&arrondi4(-15.0, -156.0, 30.0, 13.0, [8.0, 8.0, 3.0, 3.0]), hex(JAUNE.0), hex(JAUNE.1));
}

/// Le corps d'un cheval de bois au galop, sa barre à l'origine.
const CHEVAL: [(f32, f32); 23] = [(-22.0, 0.0), (-20.0, -10.0), (-10.0, -14.0), (2.0, -11.0), (8.0, -17.0), (12.0, -28.0), (16.0, -36.0), (18.0, -45.0), (24.0, -38.0), (32.0, -33.0), (39.0, -23.0), (35.0, -16.0), (27.0, -18.0), (22.5, -12.0), (21.0, -2.0), (16.0, 8.0), (4.0, 11.0), (-9.0, 10.0), (-17.0, 9.0), (-20.5, 6.0), (-21.5, 4.0), (-22.0, 3.0), (-22.0, 1.0)];

fn cheval(p: &Plume, robe: Duo, crin: Duo, tapis: Duo) {
    let q = p.trait_de(3.2);
    // Les jambes, celles du fond plus sombres ; puis les quatre sabots.
    let jambes = [([(-14.0, 3.0), (-24.0, 11.0), (-33.0, 17.0)], 0.7), ([(14.0, 2.0), (28.0, 6.0), (27.0, 18.0)], 0.7), ([(-12.0, 5.0), (-17.0, 17.0), (-27.0, 26.0)], 0.35), ([(12.0, 5.0), (21.0, 14.0), (15.0, 25.0)], 0.35)];
    for (v, k) in &jambes { membre(&q, &courbe(v), |k| 13.5 - 4.0 * k, mele(robe.0, robe.1, *k), mele(robe.1, 0x8E6AA8, 0.12)); }
    let corne = mele(robe.1, 0x5A3C86, 0.6);
    semis(p, jambes.iter().map(|(v, _)| { let (a, b) = (Vec2::from(v[1]), Vec2::from(v[2])); (brin(a.lerp(b, 0.86), a.lerp(b, 1.05), 5.4), corne, corne) }));
    membre(&q, &courbe(&[(-20.0, -6.0), (-30.0, -9.0), (-36.0, 0.0), (-34.0, 9.0)]), |k| 12.0 - 6.0 * k, hex(crin.0), hex(crin.1));
    creux(&q, &lisse(&CHEVAL), hex(robe.0), hex(robe.1));
    creux(&q.trait_de(2.8), &lisse(&[(21.0, -40.0), (13.0, -42.0), (6.0, -35.0), (1.0, -25.0), (0.0, -13.0), (8.0, -14.0), (12.0, -25.0), (17.0, -32.0)]), hex(crin.0), hex(crin.1));
    q.trait_de(2.8).forme(&lisse(&[(-11.0, -15.0), (0.0, -12.5), (7.0, -11.0), (8.0, 2.0), (-1.0, 4.5), (-11.0, 2.0)]), hex(tapis.0), hex(tapis.1));
    p.ligne(&courbe(&[(26.0, -26.0), (17.0, -18.0), (8.0, -13.0)]), 2.0, hex(tapis.1));
    semis(p, [(rond(-1.4, -4.6, 3.2), hex(0xFFF6D8), hex(0xFFF6D8)), (brin(vec2(24.6, -36.0), vec2(29.0, -19.5), 2.4), hex(tapis.1), hex(tapis.1)), (rond(24.0, -29.4, 2.3), p.encre, p.encre)]);
}

/// Un plateau rond vu d'un peu haut, de `y0` à `y1`.
fn plateau(w: f32, y0: f32, y1: f32, f: f32) -> Vec<Vec2> {
    let arc = |y: f32, s: f32| (0..=20).map(move |i| { let d = Vec2::from_angle(PI * i as f32 / 20.0); vec2(-w * d.x * s, y - f * d.y * s) });
    arc(y0, 1.0).chain(arc(y1, -1.0)).collect()
}

fn manege(p: &Plume, vie: Option<f32>) {
    let tour = vie.map_or(0.0, |t| t * 0.42);
    let q = p.trait_de(3.8);
    // Le plancher tournant, sur sa marche.
    p.forme(&plateau(118.0, -16.0, -13.0, 13.0), hex(0xD9C8F8), hex(0x9A84D2));
    p.forme(&plateau(108.0, -34.0, -20.0, 13.0), hex(ROSE.0), hex(ROSE.1));
    p.plein(&ellipse(0.0, -34.0, 105.5, 11.0, 0.0, 40), hex(0xE9B89C), hex(0xFBDDB8));
    semis(p, (1..12).map(|k| { let v = galbe(k as f32, 12.0, 107.0, -29.0, 13.0); (rond(v.x, v.y + 2.0, 3.0), hex(0xFFFBE4), hex(0xFFE08C)) }));
    // Les chevaux : le fond, la colonne, puis le devant. Chacun a sa place sur le rond.
    let robes = [(CREME, ROSE, BLEU), ((0xFFE3BC, 0xE7AE86), CREME, CERISE), (CREME, BLEU, JAUNE), ((0xE9DEFC, 0xB9A6E4), JAUNE, ROSE), (CREME, MENTHE, CERISE), ((0xFFE3BC, 0xE7AE86), CREME, MENTHE)];
    let mut rang: Vec<(f32, usize)> = (0..6).map(|k| (((tour + k as f32 * TAU / 6.0) as f32).cos(), k)).collect();
    rang.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut colonne = false;
    for (d, k) in rang {
        if d > -0.05 && !colonne {
            colonne = true;
            // La colonne à miroirs.
            q.forme(&arrondi(-27.0, -150.0, 54.0, 116.0, 5.0), hex(0xFFEFC4), hex(0xF3BE86));
            for x in [-13.0f32, 13.0] {
                q.trait_de(2.6).forme(&ellipse(x, -92.0, 9.5, 30.0, 0.0, 26), hex(0xE4F1FF), hex(0x9DB6F2));
                reflet(p, &poly(&[(x - 4.0, -97.0), (x + 2.8, -111.0)]), 3.0, voile(0xFFFFFF, 0.9));
            }
        }
        let a = tour + k as f32 * TAU / 6.0;
        let (x, y) = (85.0 * a.sin(), -34.0 + 9.0 * d);
        let saut = 6.5 * onde(vie, 3.2, k as f32 * 2.1) + [0.0, 3.0, -4.0, 0.0, 4.0, -3.0][k];
        if d >= 0.0 {
            barre(&p.trait_de(2.8), (x, y - 118.0), (x, y - 1.0), 2.6, JAUNE);
        } else {
            semis(p, [(brin(vec2(x, y - 118.0), vec2(x, y - 1.0), 3.4), hex(0xC79ABF), hex(0xC79ABF))]);
        }
        let (robe, crin, tapis) = robes[k];
        let c = p.va(x, y - 46.0 + saut).echelle(0.88 + 0.08 * d).plie(Vec2::ZERO, 0.0, d.signum() * d.abs().powf(0.3).max(0.5), 1.0);
        if d >= 0.0 {
            cheval(&c, robe, crin, tapis);
        } else {
            // De l'autre côté, dans l'ombre : une simple tache.
            creux(&if let Mode::Peint(_) = p.mode { c.trait_de(0.0) } else { continue }, &lisse(&CHEVAL), hex(0xCDB4E4), hex(0xB59ACF));
        }
    }
    // Le toit : la toile, le fronton à miroirs, le lambrequin.
    fanion(p, 0.0, -212.0, 24.0, 22.0, BLEU, 1.8 * onde(vie, 1.3, 0.0));
    toile(p, 12, |u| (8.0 + 106.0 * (0.7 * u + 0.3 * u * u), -210.0 + 42.0 * u, 12.0 * u), CREME, ROSE);
    reflet(p, &courbe(&[(-16.0, -203.0), (-46.0, -184.0), (-80.0, -171.0)]), 5.0, voile(0xFFFFFF, 0.65));
    let fronton: Vec<Vec2> = [vec2(-116.0, -165.0)].into_iter().chain((2..=22).map(|i| galbe(i as f32, 24.0, 116.0, -170.0, 13.0))).chain([vec2(116.0, -165.0)]).chain((0..=24).rev().map(|i| galbe(i as f32, 24.0, 116.0, -150.0, 13.0))).collect();
    p.forme(&fronton, hex(MENTHE.0), hex(MENTHE.1));
    lambrequin(&q, 12, (116.0, -148.0, 13.0), 13.0, JAUNE);
    // Ses sept miroirs, cernés et envoyés ensemble.
    semis(p, (0..7).flat_map(|k| {
        let u = 1.0 + k as f32 * 5.0 / 3.0;
        let (v, l) = (galbe(u, 12.0, 116.0, -161.0, 13.0), 11.0 * (PI * (u / 12.0 - 0.5)).cos().max(0.3));
        [(1.2, p.encre, p.encre), (-1.2, hex(0xF2F8FF), hex(0xA9BEF4))].map(|(d, a, b)| (ellipse(v.x, v.y, l + d, 6.4 + d, 0.0, 18), a, b))
    }));
    let lampes: Vec<_> = (0..13).map(|k| { let v = galbe(k as f32, 12.0, 115.0, -170.0, 13.0); (v.x, v.y, 2.8, 0xFFE9A0) }).collect();
    if let Some(t) = vie { ampoules(p, &lampes, 0.26, t) } else { semis(p, lampes.iter().map(|l| (rond(l.0, l.1, l.2), hex(0xFFFDF0), hex(0xFFE9A4)))) }
    q.forme(&rond(0.0, -213.0, 8.0), hex(JAUNE.0), hex(JAUNE.1));
}

/// Un pavillon de la gare : ses murs, sa fenêtre allumée, son toit pointu et son fanion.
fn pavillon(p: &Plume, h: f32, c: Duo, f: f32) {
    let q = p.trait_de(4.0);
    barre(&p.trait_de(3.0), (0.0, -h - 20.0), (0.0, -h - 38.0), 2.0, CREME);
    q.trait_de(3.2).forme(&poly(&[(1.0, -h - 40.0), (11.0, -h - 37.0 + f), (21.0, -h - 33.0 - f), (11.0, -h - 29.0 + f), (1.0, -h - 27.0)]), hex(JAUNE.0), hex(JAUNE.1));
    q.forme(&arrondi(-21.0, -h, 42.0, h, 4.0), hex(CREME.0), hex(0xF3CFD8));
    q.trait_de(3.0).forme(&arrondi4(-10.0, -h + 13.0, 20.0, h - 14.0, [10.0, 10.0, 1.0, 1.0]), hex(0xFFF3BC), hex(0xFFB878));
    q.forme(&poly(&[(-25.0, -h + 4.0), (-14.0, -h - 12.0), (0.0, -h - 25.0), (14.0, -h - 12.0), (25.0, -h + 4.0), (12.5, -h + 9.0), (0.0, -h + 4.0), (-12.5, -h + 9.0)]), hex(c.0), hex(c.1));
    p.plein(&poly(&[(-5.0, -h - 16.0), (0.0, -h - 21.0), (5.0, -h - 16.0), (7.5, -h + 5.0), (0.0, -h + 1.0), (-7.5, -h + 5.0)]), hex(0xFFFDF4), hex(0xFBE6E2));
}

/// Un wagonnet et son passager à oreilles ; la voie passe à l'origine.
fn wagonnet(p: &Plume, c: Duo, tete: bool, peau: Duo) {
    let q = p.trait_de(3.2);
    for s in [-1.0f32, 1.0] { q.trait_de(2.6).forme(&rond(1.0 + s * 4.6, -31.5, 3.6), hex(peau.0), hex(peau.1)); }
    q.forme(&rond(1.0, -25.0, 7.4), hex(peau.0), hex(peau.1));
    semis(p, [(rond(4.6, -26.0, 1.4), p.encre, p.encre), (rond(-0.6, -26.0, 1.4), p.encre, p.encre)]);
    let nez = if tete { 20.0 } else { 13.5 };
    q.forme(&lisse(&[(-14.0, -6.0), (-15.0, -20.0), (-11.0, -23.0), (-4.0, -19.0), (6.0, -19.0), (nez - 4.0, -18.0), (nez, -10.0), (nez - 4.0, -5.0), (0.0, -4.0)]), hex(c.0), hex(c.1));
    p.ligne(&poly(&[(-9.0, -15.0), (6.0, -15.0)]), 2.6, voile(0xFFFFFF, 0.8));
}

fn montagnes(p: &Plume, vie: Option<f32>) {
    let voie = courbe(&[
        (-140.0, -26.0), (-112.0, -28.0), (-97.0, -54.0), (-84.0, -104.0), (-68.0, -150.0), (-44.0, -172.0), (-20.0, -152.0), (-5.0, -104.0), (9.0, -56.0), (28.0, -28.0), (56.0, -20.0),
        (90.0, -36.0), (106.0, -72.0), (94.0, -108.0), (68.0, -120.0), (43.0, -104.0), (36.0, -68.0), (50.0, -34.0), (80.0, -20.0), (112.0, -21.0), (142.0, -21.0),
    ]);
    // La charpente : des poteaux sous la bosse, leurs croisillons.
    let haut = |x: f32| voie.iter().find(|v| v.x >= x).map_or(0.0, |v| v.y);
    let poteaux = [-90.0f32, -67.0, -44.0, -21.0, 2.0];
    semis(p, poteaux.windows(2).flat_map(|w| {
        let (a, b) = (haut(w[0]), haut(w[1]));
        let n = (-a.max(b) / 38.0).round().max(1.0) as i32;
        (0..n).flat_map(move |k| {
            let y = |a: f32, k: i32| a * k as f32 / n as f32 * 0.94;
            [brin(vec2(w[0], y(a, k)), vec2(w[1], y(b, k + 1)), 2.6), brin(vec2(w[0], y(a, k + 1)), vec2(w[1], y(b, k)), 2.6)]
        })
    }).map(|f| (f, hex(0xC9A6D6), hex(0xA98BC8))));
    let q = p.trait_de(3.4);
    for x in poteaux { barre(&q, (x, haut(x)), (x, -2.0), 4.4, (0xFFFAF0, 0xE3CDE8)); }
    for (a, b) in [((-98.0, -52.0), (10.0, -52.0)), ((-84.0, -104.0), (-4.0, -104.0)), ((104.0, -84.0), (117.0, -44.0)), ((68.0, -120.0), (68.0, -2.0)), ((28.0, -30.0), (28.0, -2.0))] {
        barre(&q, a, b, 3.8, (0xFFFAF0, 0xE3CDE8));
    }
    // L'enseigne, accrochée aux poteaux.
    q.trait_de(4.0).forme(&bosses(-44.0, -76.0, 27.0, 27.0, 12, 0.08, 0.2), hex(JAUNE.0), hex(JAUNE.1));
    q.trait_de(2.8).forme(&rond(-44.0, -76.0, 18.5), hex(BLEU.0), hex(BLEU.1));
    p.plein(&etoile(-44.0, -75.0, 13.5, 0.5, 5, 0.12), hex(0xFFFDF0), hex(0xFFE9A8));
    q.forme(&arrondi(-150.0, -7.0, 300.0, 9.0, 4.0), hex(0xD9C8F8), hex(0x9A84D2));
    // La voie, ses traverses.
    semis(p, voie.windows(2).step_by(3).map(|w| { let n = (w[1] - w[0]).normalize_or_zero().perp() * 8.8; (brin(w[0] - n, w[0] + n, 4.0), hex(0x8C76C0), hex(0x8C76C0)) }));
    membre(&p.trait_de(3.8), &voie, |_| 10.5, hex(CERISE.0), hex(CERISE.1));
    p.ligne(&voie, 2.0, voile(0xFFE3DC, 0.9));
    // Le train : il monte à la chaîne, puis la pente le lance. Chaque pas de la voie lui prend son temps.
    let sommet = voie.iter().enumerate().fold(0, |m, (i, v)| if v.y < voie[m].y { i } else { m });
    let (mut long, mut temps) = (vec![0.0f32], vec![0.0f32]);
    for (i, w) in voie.windows(2).enumerate() {
        let (d, v) = (w[0].distance(w[1]), if i < sommet { 46.0 } else { (46.0f32.powi(2) + 230.0 * (w[0].y - voie[sommet].y)).sqrt() });
        long.push(long[i] + d);
        temps.push(temps[i] + d / v);
    }
    let lit = |x: &[f32], y: &[f32], k: f32| { let i = x.partition_point(|&v| v <= k).clamp(1, x.len() - 1); y[i - 1] + (y[i] - y[i - 1]) * (k - x[i - 1]) / (x[i] - x[i - 1]).max(0.001) };
    let tour = temps[temps.len() - 1] + 2.4;
    let tete = vie.map_or(long[sommet] + 34.0, |t| lit(&temps, &long, (t + 2.4) % tour));
    let (xs, ys): (Vec<f32>, Vec<f32>) = voie.iter().map(|v| (v.x, v.y)).unzip();
    for (j, (c, peau)) in [(MENTHE, (0xFFF3E4u32, 0xF0CDB8u32)), (ROSE, (0xE9B48A, 0xC98A66)), (JAUNE, (0xD8D0F0, 0xA99CD0))].into_iter().enumerate() {
        let s = tete - (2 - j) as f32 * 31.0 - 4.0;
        if s < 14.0 || s > long[long.len() - 1] - 14.0 { continue; }
        let at = |s: f32| vec2(lit(&long, &xs, s), lit(&long, &ys, s));
        let (v, d) = (at(s), at(s + 7.0) - at(s - 7.0));
        wagonnet(&p.va(v.x, v.y).plie(Vec2::ZERO, d.y.atan2(d.x), 1.0, 1.0), c, j == 2, peau);
    }
    let f = 2.0 * onde(vie, 1.4, 0.0);
    pavillon(&p.va(-133.0, 0.0), 54.0, MENTHE, f);
    pavillon(&p.va(135.0, 0.0), 46.0, BLEU, -f);
}

/// Une nacelle suspendue sous son axe : son toit, sa fenêtre allumée, sa coque.
fn nacelle(p: &Plume, c: Duo) {
    let q = p.trait_de(3.6);
    q.forme(&arrondi(-17.0, 6.0, 34.0, 26.0, 5.0), hex(0xFFF9D8), hex(0xFFD98E));
    q.forme(&arrondi4(-20.0, 22.0, 40.0, 19.0, [4.0, 4.0, 13.0, 13.0]), hex(c.0), hex(c.1));
    q.forme(&lisse(&[(-22.0, 10.0), (-15.0, -1.0), (0.0, -7.0), (15.0, -1.0), (22.0, 10.0), (0.0, 12.0)]), hex(c.0), hex(c.1));
    semis(p, [(brin(vec2(0.0, 11.0), vec2(0.0, 22.0), 2.8), p.encre, p.encre), (ellipse(-9.0, 1.4, 5.6, 2.0, -0.5, 12), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.8)), (arrondi(-14.0, 26.0, 12.0, 3.4, 1.7), voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.75)), (rond(7.0, 32.0, 3.2), hex(0xFFF8E8), hex(0xFFE9B8))]);
}

fn roue(p: &Plume, vie: Option<f32>) {
    const R: f32 = 121.0;
    let m = vec2(0.0, -178.0);
    let a0 = PI / 8.0 + vie.map_or(0.0, |t| t * 0.2);
    let tour = |r: f32, a: f32| m + Vec2::from_angle(a) * r;
    let cercle = |r: f32| -> Vec<Vec2> { (0..=64).map(|i| tour(r, i as f32 / 64.0 * TAU + 0.05)).collect() };
    let jante = |k: f32| a0 + k * PI / 4.0;
    if vie.is_some() { lueur(p, m.x, m.y, 150.0, 150.0, voile(0xFFF0BE, 0.42 + 0.08 * onde(vie, 3.0, 0.0))); }
    // Les rayons et leurs haubans, puis les deux cercles.
    semis(p, (0..8).flat_map(|k| {
        let (a, b) = (tour(98.0, jante(k as f32 + 0.5)), tour(R, jante(k as f32 + 0.25)));
        [brin(tour(20.0, jante(k as f32 + 0.5)), tour(R, jante(k as f32 + 0.5)), 2.4), brin(a, b, 2.4), brin(a, tour(R, jante(k as f32 + 0.75)), 2.4)].map(|f| (f, hex(0x8E74BE), hex(0x8E74BE)))
    }));
    for k in 0..8 {
        let (a, b) = (tour(18.0, jante(k as f32)), tour(R, jante(k as f32)));
        barre(&p.trait_de(3.2), a.into(), b.into(), 3.6, CREME);
    }
    p.crayon(&cercle(98.0), 11.0);
    p.ligne(&cercle(98.0), 4.6, hex(0xFFF4EE));
    membre(p, &cercle(R), |_| 15.0, mele(ROSE.0, ROSE.1, 0.5), mele(ROSE.0, ROSE.1, 0.5));
    p.ligne(&cercle(R + 2.6), 2.0, voile(0xFFFFFF, 0.45));
    let lampes: Vec<_> = (0..32).map(|k| {
        let v = tour(R, a0 + (k as f32 + 0.5) * TAU / 32.0);
        (v.x, v.y, 3.0 + 0.8 * vie.map_or(0.0, |t| (t * 2.4 - k as f32 * PI / 4.0).sin()), 0xFFE48E)
    }).collect();
    if vie.is_some() { ampoules(p, &lampes, 0.26, 0.0) } else { semis(p, lampes.iter().map(|l| (rond(l.0, l.1, l.2), hex(0xFFFBE4), hex(0xFFE9A4)))) }
    // Les deux jambes, le quai et ses marches.
    let q = p.trait_de(4.0);
    barre(&q, (-52.0, -56.0), (52.0, -56.0), 5.0, BLEU);
    for s in [-1.0f32, 1.0] {
        membre(p, &poly(&[(0.0, m.y), (s * 82.0, -15.0)]), |k| 13.0 + 5.0 * k, hex(BLEU.0), hex(BLEU.1));
        semis(p, (1..7).map(|k| { let v = m.lerp(vec2(s * 82.0, -15.0), 0.12 + 0.13 * k as f32); (rond(v.x, v.y, 2.6), hex(0xFFFBE4), hex(0xFFE08C)) }));
    }
    q.forme(&arrondi(-104.0, -13.0, 208.0, 15.0, 5.0), hex(0xD9C8F8), hex(0x9A84D2));
    q.forme(&arrondi(-34.0, -22.0, 68.0, 12.0, 4.0), hex(0xEBDFFC), hex(0xB5A2E2));
    p.ligne(&poly(&[(-96.0, -8.0), (-40.0, -8.0)]), 2.6, voile(0xFFFFFF, 0.7));
    // Le moyeu : une grosse fleur de lumière.
    p.forme(&bosses(m.x, m.y, 31.0, 31.0, 10, 0.1, 0.4), hex(JAUNE.0), hex(JAUNE.1));
    q.trait_de(3.0).forme(&rond(m.x, m.y, 20.5), hex(0xFFFDF2), hex(0xFFE6C2));
    let e = p.plie(m, a0 - PI / 8.0, 1.0, 1.0);
    e.plein(&etoile(m.x, m.y, 15.5, 0.5, 5, 0.0), hex(ROSE.0), hex(ROSE.1));
    p.plein(&ellipse(m.x - 13.0, m.y - 21.0, 7.0, 2.6, -0.6, 12), voile(0xFFFFFF, 0.85), voile(0xFFFFFF, 0.85));
    // Les nacelles pendent toujours droit, et balancent un peu.
    for k in 0..8 {
        let v = tour(R, jante(k as f32));
        let s = 0.09 * onde(vie, 2.7, k as f32 * 1.3);
        nacelle(&p.va(v.x, v.y).plie(Vec2::ZERO, s, 1.0, 1.0), [ROSE, JAUNE, MENTHE, BLEU, CERISE, MENTHE, JAUNE, BLEU][k]);
    }
}
