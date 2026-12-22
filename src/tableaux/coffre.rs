//! « Le Coffre à jouets » : une chambre d'enfant, le soir, vue au ras du tapis. La surprise : sur l'étagère, une boîte
//! à musique s'ouvre, et sa danseuse tourne.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Le Coffre à jouets",
    objets: [
        Objet { nom: "Les cubes", pluriel: true, l: 136.0, h: 166.0, x: 262.0, y: 205.0, g: 0.92, pose: Pose::Sol, numero: (-6.0, -80.0), dessin: cubes },
        Objet { nom: "Le yoyo", pluriel: false, l: 94.0, h: 166.0, x: 597.0, y: 525.0, g: 0.94, pose: Pose::Air, numero: (0.0, -43.0), dessin: yoyo },
        Objet { nom: "La toupie", pluriel: false, l: 108.0, h: 128.0, x: 382.0, y: 752.0, g: 0.9, pose: Pose::Sol, numero: (8.0, -62.0), dessin: toupie },
        Objet { nom: "Le xylophone", pluriel: false, l: 210.0, h: 110.0, x: 541.0, y: 779.0, g: 0.91, pose: Pose::Sol, numero: (0.0, -40.0), dessin: xylophone },
        Objet { nom: "Les poupées russes", pluriel: true, l: 208.0, h: 137.0, x: 546.0, y: 667.0, g: 0.88, pose: Pose::Sol, numero: (-50.0, -40.0), dessin: poupees },
        Objet { nom: "Le lapin en peluche", pluriel: false, l: 142.0, h: 220.0, x: 350.0, y: 612.0, g: 0.94, pose: Pose::Sol, numero: (0.0, -52.0), dessin: lapin },
        Objet { nom: "Le diable à ressort", pluriel: false, l: 142.0, h: 228.0, x: 480.0, y: 529.0, g: 0.88, pose: Pose::Sol, numero: (-4.0, -40.0), dessin: diable },
        Objet { nom: "La marionnette", pluriel: false, l: 136.0, h: 286.0, x: 500.0, y: 300.0, g: 1.0, pose: Pose::Air, numero: (0.0, -102.0), dessin: marionnette },
        Objet { nom: "Le cheval à bascule", pluriel: false, l: 278.0, h: 274.0, x: 142.0, y: 594.0, g: 0.93, pose: Pose::Sol, numero: (-10.0, -124.0), dessin: cheval },
        Objet { nom: "Le petit train", pluriel: false, l: 322.0, h: 134.0, x: 167.0, y: 776.0, g: 0.95, pose: Pose::Sol, numero: (110.0, -46.0), dessin: train },
    ],
    ordre: [0, 7, 1, 6, 8, 5, 4, 2, 9, 3],
    vide: [(0xCFC4EC, 0x5D5394), (0xB9B0E4, 0xF3EDFF)],
    encre: 0x3F3560,
    ombre: (0x3A2F66, 0.26),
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

/// Beaucoup de petites formes en un seul envoi, dans l'ordre, chacune avec ses deux couleurs. Des détails.
fn semis(p: &Plume, formes: impl IntoIterator<Item = (Vec<Vec2>, Color, Color)>) {
    if !matches!(p.mode, Mode::Peint(_)) {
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
        for v in std::iter::once(f.iter().copied().sum::<Vec2>() / n as f32).chain(f) {
            let (q, u) = (p.p(v.x, v.y), (v.y - y0) / (y1 - y0).max(0.01));
            let c = Color { a: a.a + (b.a - a.a) * u, ..mix(a, b, u) };
            m.vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, p.teinte(c)));
        }
        m.indices.extend((0..n).flat_map(|i| [k, k + 1 + i, k + 1 + (i + 1) % n]));
    }
    draw_mesh(&m);
}

/// Des ronds (x, y, rayon) d'une même couleur.
fn pois(p: &Plume, ronds: &[(f32, f32, f32)], c: Color) {
    semis(p, ronds.iter().map(|&(x, y, r)| (ellipse(x, y, r, r, 0.0, 12), c, c)));
}

/// Un trait fin et droit, à semer.
fn brin(a: Vec2, b: Vec2, ep: f32) -> Vec<Vec2> {
    let n = (b - a).normalize_or_zero().perp() * ep * 0.5;
    vec![a + n, b + n, b - n, a - n]
}

/// Un détail de forme quelconque : comme `creux`, mais sans trait et absent de la silhouette.
fn pan(p: &Plume, pts: &[Vec2], haut: Color, bas: Color) {
    if matches!(p.mode, Mode::Peint(_)) {
        creux(&p.trait_de(0.0), pts, haut, bas);
    }
}

/// Un reflet ou un pli : un trait qui s'effile à ses deux bouts. Un détail, sans trait.
fn reflet(p: &Plume, pts: &[Vec2], ep: f32, c: Color) {
    const N: usize = 14;
    let sur = |k: f32| {
        let v = k * (pts.len() - 1) as f32;
        let i = (v as usize).min(pts.len() - 2);
        pts[i].lerp(pts[i + 1], v - i as f32)
    };
    let bord = |s: f32| -> Vec<Vec2> {
        (0..=N).map(|i| {
            let k = i as f32 / N as f32;
            let d = (sur((k + 0.05).min(1.0)) - sur((k - 0.05).max(0.0))).normalize_or_zero();
            sur(k) + vec2(-d.y, d.x) * (s * ep * 0.5 * (k * PI).sin().max(0.0).powf(0.45))
        }).collect()
    };
    etoffe(p, &bord(1.0), &bord(-1.0), c, c);
}

/// Une barre ronde et droite, d'épaisseur `ep` sans son trait.
fn barre(p: &Plume, a: Vec2, b: Vec2, ep: f32, c: u32, d: u32) {
    membre(p, &[a, b], |_| ep + p.ep, hex(c), hex(d));
}

/// Un polygone dont chaque coin est émoussé de `r`.
fn emousse(p: &[(f32, f32)], r: f32) -> Vec<Vec2> {
    let (q, n) = (poly(p), p.len());
    (0..n).flat_map(|i| {
        let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
        let (u, v) = (b + (a - b).normalize_or_zero() * r, b + (c - b).normalize_or_zero() * r);
        [u, b.lerp(u.lerp(v, 0.5), 0.5), v]
    }).collect()
}

/// Le point `v`, tourné de `a` autour de `c`.
fn autour(v: Vec2, c: Vec2, a: f32) -> Vec2 {
    c + Vec2::from_angle(a).rotate(v - c)
}

/// Un œil rond, son éclat ; il cligne toutes les `per` secondes.
fn oeil(p: &Plume, x: f32, y: f32, r: f32, vie: Option<f32>, per: f32) {
    if vie.map_or(false, |t| (t / per).fract() > 0.95) {
        p.crayon(&courbe(&[(x - r, y), (x, y + r * 0.6), (x + r, y)]), 3.0);
    } else {
        p.plein(&ellipse(x, y, r, r * 1.18, 0.0, 16), p.encre, p.encre);
        p.rond(x - r * 0.32, y - r * 0.46, r * 0.38, WHITE);
    }
}

fn coeur(x: f32, y: f32, r: f32) -> Vec<Vec2> {
    lisse(&[(0.0, 0.95), (-0.72, 0.3), (-1.0, -0.3), (-0.62, -0.8), (0.0, -0.42), (0.62, -0.8), (1.0, -0.3), (0.72, 0.3)].map(|(a, b)| (x + a * r, y + b * r)))
}

/// Une fleur peinte : ses pétales, son cœur.
fn fleur(p: &Plume, x: f32, y: f32, r: f32, rot: f32, c: u32, m: u32) {
    let petales = (0..5).map(|k| {
        let a = rot + k as f32 / 5.0 * TAU;
        (ellipse(x + r * 0.6 * a.cos(), y + r * 0.6 * a.sin(), r * 0.5, r * 0.4, a, 14), mele(c, 0xFFFFFF, 0.25), hex(c))
    });
    semis(p, petales.chain([(ellipse(x, y, r * 0.32, r * 0.32, 0.0, 12), hex(m), hex(m))]));
}

/// Une note de musique : sa tête, sa hampe, son crochet.
fn note(p: &Plume, x: f32, y: f32, r: f32, c: Color) {
    p.plein(&ellipse(x, y, r, r * 0.74, -0.4, 14), c, c);
    p.ligne(&poly(&[(x + r * 0.86, y - r * 0.2), (x + r * 0.86, y - r * 3.6)]), r * 0.36, c);
    p.ligne(&courbe(&[(x + r * 0.86, y - r * 3.6), (x + r * 1.5, y - r * 2.8), (x + r * 2.1, y - r * 2.4), (x + r * 1.9, y - r * 1.7)]), r * 0.44, c);
}

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

/// L'œil est au ras du tapis : les lames du plancher fuient vers ce point.
const FUITE: (f32, f32) = (330.0, 384.0);
/// Le pied du mur.
const PIED: f32 = 506.0;
/// La bouche de la lampe, et la tache de lumière au sol : son milieu et ses rayons.
const BOUCHE: [(f32, f32); 2] = [(113.0, 143.0), (185.0, 117.0)];
const TACHE: (f32, f32, f32, f32) = (330.0, 682.0, 296.0, 100.0);

/// Les deux bords du cône de lumière à la hauteur `y`.
fn cone(y: f32) -> (f32, f32) {
    let u = |a: f32| ((y - a) / (TACHE.1 - a)).clamp(0.0, 1.0);
    let (g, d) = (BOUCHE[0], BOUCHE[1]);
    (g.0 + (TACHE.0 - TACHE.2 - g.0) * u(g.1), d.0 + (TACHE.0 + TACHE.2 - d.0) * u(d.1))
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    mur(p);
    fenetre(p, t);
    etagere(p);
    boite_a_musique(p, t, e.surprise());
    guirlande(p, t);
    plancher(p);
    commode(p);
    coffre(p);
    lit(p, t);
    tapis(p);
    lumiere(p, t);
    // Les ombres des jouets gagnés : elles fuient la lampe.
    for (i, k) in [(8usize, 0.16f32), (5, 0.3), (6, 0.34), (4, 0.28), (2, 0.34), (9, 0.08), (3, 0.24)] {
        let o = &SCENE.objets[i];
        if e.boites[i] > 0 {
            lueur(p, o.x + o.l * k, o.y - 3.0, o.l * 0.62, 15.0, voile(0x3A2F66, 0.34));
        }
    }
}

fn mur(p: &Plume) {
    degrade(p, 0.0, L, &[(0.0, 0x827DC6), (210.0, 0x9B92D4), (PIED, 0xB9ACE2)]);
    // Le papier peint : des étoiles et des points, dorés là où passe la lumière.
    semis(p, (0..140u32).map(|k| {
        let (i, j) = (k % 14, k / 14);
        let (x, y) = (i as f32 * 50.0 + if j % 2 == 0 { 0.0 } else { 25.0 }, 26.0 + j as f32 * 46.0);
        let (g, d) = cone(y);
        let k = ((x - g).min(d - x) / 14.0).clamp(0.0, 1.0) * ((y - 150.0) / 20.0).clamp(0.0, 1.0);
        let c = Color { a: 0.3 + 0.35 * k, ..mele(0xE4DEFF, 0xFFF3C4, k) };
        (if (i + j) % 2 == 0 { etoile(x, y, 6.2, 0.5, 5, 0.3 * (des(i * 5 + j, 3) - 0.5)) } else { ellipse(x, y, 1.9, 1.9, 0.0, 10) }, c, c)
    }));
    // La plinthe, très haute vue d'ici.
    p.plein(&poly(&[(0.0, PIED - 42.0), (L, PIED - 42.0), (L, PIED), (0.0, PIED)]), hex(0xD6CBF0), hex(0xAFA1DA));
    p.plein(&poly(&[(0.0, PIED - 46.0), (L, PIED - 46.0), (L, PIED - 39.0), (0.0, PIED - 39.0)]), hex(0xE9E1FA), hex(0xC9BDEA));
    p.ligne(&poly(&[(0.0, PIED - 12.0), (L, PIED - 12.0)]), 2.0, voile(0x8478BC, 0.5));
}

/// Une maison du quartier endormi : son toit, sa cheminée, une fenêtre allumée ou non.
fn maison(p: &Plume, x: f32, y: f32, l: f32, h: f32, c: u32, allume: bool) {
    let (m, n) = (hex(c), mele(c, 0x8F8ED2, 0.35));
    let vitre = |k: usize| {
        let c = if allume && k == 0 { hex(0xFFE09A) } else { voile(0x30346E, 0.5) };
        (arrondi(x + l * (0.2 + 0.38 * k as f32), y - h * 0.78, l * 0.22, l * 0.26, 1.4), c, c)
    };
    semis(p, [
        (poly(&[(x + l * 0.66, y - h - l * 0.42), (x + l * 0.82, y - h - l * 0.42), (x + l * 0.82, y - h), (x + l * 0.66, y - h)]), m, m),
        (poly(&[(x - 3.0, y - h), (x + l * 0.5, y - h - l * 0.5), (x + l + 3.0, y - h)]), mele(c, 0x26295E, 0.25), m),
        (poly(&[(x, y - h), (x + l, y - h), (x + l, y), (x, y)]), m, n),
        vitre(0),
        vitre(1),
    ]);
}

fn fenetre(p: &Plume, t: f32) {
    lueur(p, 530.0, 160.0, 190.0, 210.0, voile(0xC4CCFF, 0.4));
    // Dehors : la nuit bleue, une lune fine, des toits.
    p.plein(&arrondi(428.0, 32.0, 204.0, 262.0, 10.0), hex(0xE3DBF6), hex(0xB7ABDE));
    degrade(p, 440.0, 180.0, &[(44.0, 0x3C4390), (150.0, 0x5660AF), (230.0, 0x8485CC), (286.0, 0xB9A9DC)]);
    semis(p, (0..34u32).map(|k| {
        let (x, y, r) = (443.0 + 174.0 * des(k, 1), 48.0 + 150.0 * des(k, 2), 0.9 + 1.1 * des(k, 4));
        let s = 0.5 + 0.5 * (t * (0.7 + des(k, 3)) + k as f32 * 1.9).sin();
        let c = voile(0xFFF8E2, (0.4 + 0.55 * s) * (1.1 - y / 260.0));
        (ellipse(x, y, r, r, 0.0, 10), c, c)
    }));
    let (lx, ly) = (585.0, 84.0);
    lueur(p, lx, ly, 62.0, 62.0, voile(0xFFF2C6, 0.45));
    pan(p, &croissant(lx, ly, 18.0, vec2(-8.5, -4.0), 16.4), hex(0xFFFBE6), hex(0xFFE9AE));
    // Un nuage passe devant les étoiles.
    for (k, (x, y, l)) in [(476.0f32, 132.0f32, 30.0f32), (590.0, 168.0, 24.0)].into_iter().enumerate() {
        let x = x + 8.0 * (t * 0.11 + 2.0 * k as f32).sin();
        p.plein(&bosses(x, y, l, l * 0.26, 7, 0.24, 0.5), voile(0xA9AEE6, 0.55), voile(0xC9C2EE, 0.35));
    }
    for (x, h, l, c, a) in [(436.0f32, 30.0f32, 34.0f32, 0x6C6FBAu32, true), (482.0, 40.0, 30.0, 0x7175BE, false), (534.0, 30.0, 36.0, 0x6A6DB8, true), (586.0, 44.0, 32.0, 0x7074BE, true)] {
        maison(p, x, 286.0, l, h, c, a);
    }
    for (x, h, l, c, a) in [(458.0f32, 20.0f32, 36.0f32, 0x5356A2u32, false), (508.0, 24.0, 34.0, 0x4F529E, true), (562.0, 18.0, 38.0, 0x5457A4, false), (604.0, 26.0, 30.0, 0x4F529E, false)] {
        maison(p, x, 288.0, l, h, c, a);
    }
    // Les croisillons, l'appui, un reflet.
    p.plein(&poly(&[(440.0, 170.0), (498.0, 44.0), (520.0, 44.0), (440.0, 218.0)]), voile(0xFFFFFF, 0.1), voile(0xFFFFFF, 0.03));
    p.plein(&poly(&[(526.0, 40.0), (534.0, 40.0), (534.0, 288.0), (526.0, 288.0)]), hex(0xDDD4F3), hex(0xB9ADDF));
    p.plein(&poly(&[(438.0, 158.0), (622.0, 158.0), (622.0, 166.0), (438.0, 166.0)]), hex(0xDDD4F3), hex(0xC2B6E4));
    p.plein(&arrondi(420.0, 300.0, 240.0, 12.0, 6.0), voile(0x4A4290, 0.3), voile(0x4A4290, 0.0));
    p.plein(&arrondi(418.0, 286.0, 244.0, 17.0, 6.0), hex(0xEAE3FA), hex(0xBDB0E0));
    // Le rideau, qu'un peu d'air soulève.
    let d = 3.0 * (t * 0.7).sin();
    p.plein(&lisse(&[(598.0, 22.0), (606.0, 90.0), (614.0, 150.0), (626.0, 196.0), (618.0 + d, 250.0), (606.0 + d * 1.6, 322.0), (632.0, 330.0), (668.0, 326.0), (670.0, 180.0), (668.0, 20.0)]), hex(0xE9A8BE), hex(0xBE83B4));
    for (a, b, c) in [(612.0f32, 624.0f32, 616.0f32), (626.0, 634.0, 630.0), (640.0, 642.0, 644.0)] {
        reflet(p, &courbe(&[(a, 30.0), (a + 6.0, 110.0), (b + 3.0, 188.0)]), 4.0, voile(0xA868A2, 0.4));
        reflet(p, &courbe(&[(b + 3.0, 206.0), (c + d * 0.7, 262.0), (c - 4.0 + d * 1.3, 320.0)]), 4.0, voile(0xA868A2, 0.4));
        reflet(p, &courbe(&[(a - 5.0, 34.0), (a, 110.0), (b - 3.0, 184.0)]), 3.0, voile(0xFFD9DE, 0.4));
    }
    p.plein(&lisse(&[(620.0, 188.0), (640.0, 194.0), (670.0, 190.0), (670.0, 204.0), (640.0, 208.0), (620.0, 202.0)]), hex(0xFBE3AE), hex(0xE2BC8E));
    // La tringle, d'où pend la marionnette.
    p.ligne(&poly(&[(414.0, 22.0), (660.0, 22.0)]), 8.0, hex(0xD6B49C));
    p.ligne(&poly(&[(414.0, 20.4), (660.0, 20.4)]), 2.4, voile(0xFFF0D8, 0.6));
    p.rond(412.0, 22.0, 9.0, hex(0xE4C4A6));
    p.rond(409.6, 19.2, 3.0, voile(0xFFFFFF, 0.6));
}

fn etagere(p: &Plume) {
    p.plein(&arrondi(196.0, 214.0, 232.0, 16.0, 6.0), voile(0x4A4290, 0.32), voile(0x4A4290, 0.0));
    for x in [222.0, 392.0] {
        p.plein(&lisse(&[(x - 6.0, 212.0), (x + 6.0, 212.0), (x + 6.0, 236.0), (x, 246.0), (x - 5.0, 234.0)]), hex(0xBE9CB4), hex(0xA182AC));
    }
    p.plein(&arrondi(192.0, 204.0, 236.0, 14.0, 5.0), hex(0xE9CDB4), hex(0xBE98AC));
    p.ligne(&poly(&[(198.0, 207.0), (422.0, 207.0)]), 2.4, voile(0xFFF3DC, 0.7));
}

/// Un coffret sur l'étagère. Quand tout est gagné (`k` va à 1), il s'ouvre : c'était une boîte à musique.
fn boite_a_musique(p: &Plume, t: f32, k: f32) {
    let q = p.va(374.0, 204.0);
    let (haut, bas) = (hex(0xCDBDEA), hex(0xA793D0));
    if k > 0.0 {
        lueur(&q, 0.0, -78.0, 74.0, 92.0, voile(0xFFF0C2, 0.75 * k));
        // Le couvercle relevé, son miroir.
        let h = 44.0 * k;
        q.plein(&arrondi4(-32.0, -34.0 - h, 64.0, h + 2.0, [12.0 * k, 12.0 * k, 0.0, 0.0]), haut, bas);
        q.plein(&arrondi4(-26.0, -34.0 - h + 6.0 * k, 52.0, (h - 6.0 * k).max(0.1), [9.0 * k, 9.0 * k, 0.0, 0.0]), hex(0xFFF7E4), hex(0xF7D3DC));
        danseuse(&q.va(0.0, -30.0).plie(Vec2::ZERO, 0.0, k.max(0.02), k.max(0.02)), t);
    } else {
        q.plein(&arrondi4(-33.0, -45.0, 66.0, 14.0, [7.0, 7.0, 2.0, 2.0]), mele(0xCDBDEA, 0xFFFFFF, 0.2), haut);
    }
    q.plein(&arrondi4(-32.0, -34.0, 64.0, 34.0, [2.0, 2.0, 5.0, 5.0]), haut, bas);
    q.ligne(&poly(&[(-31.0, -32.0), (31.0, -32.0)]), 2.6, voile(0x8B77BC, 0.6));
    q.plein(&coeur(0.0, -20.0, 6.4), hex(0xF3E3C4), hex(0xD9BDB4));
    for x in [-22.0, 22.0] {
        q.rond(x, -18.0, 2.2, voile(0xF3E9FA, 0.7));
    }
}

/// Elle tourne sur sa pointe, les bras en couronne. L'origine est sous son pied.
fn danseuse(p: &Plume, t: f32) {
    let a = t * 1.5 + 0.4;
    let (s, c) = a.sin_cos();
    let (peau, ombre) = (hex(0xFFE3CC), hex(0xF3BFA8));
    let q = p.trait_de(0.0);
    p.plein(&ellipse(0.0, 0.0, 15.0, 4.0, 0.0, 20), hex(0xFFE7A6), hex(0xE9BE74));
    // La jambe d'appui, l'autre repliée.
    membre(&q, &courbe(&[(0.0, -2.0), (0.6, -18.0), (0.0, -40.0)]), |k| 3.6 + 4.0 * k, peau, ombre);
    p.ligne(&poly(&[(0.0, -1.0), (0.2, -9.0)]), 4.4, hex(0xF58DA6));
    membre(&q, &courbe(&[(2.0 * c, -40.0), (15.0 * c, -28.0), (2.0 * c, -19.0)]), |k| 7.4 - 3.6 * k, ombre, peau);
    p.ligne(&poly(&[(4.0 * c, -20.0), (0.6 * c, -17.0)]), 4.2, hex(0xF58DA6));
    // Le tutu : trois volants plissés, qui tournent avec elle.
    for (j, (y, r, ca, cb)) in [(-38.0f32, 27.0f32, 0xF6A9BEu32, 0xEE8FAAu32), (-41.0, 30.0, 0xFFD3DE, 0xF9B4C6), (-44.0, 25.0, 0xFFF4F4, 0xFFD6E0)].into_iter().enumerate() {
        let n = 44;
        let v: Vec<Vec2> = (0..n).map(|i| {
            let b = i as f32 / n as f32 * TAU;
            let r = r * (1.0 + 0.055 * (b * 11.0 - a * 11.0 + j as f32).sin());
            vec2(r * b.cos(), y + 0.3 * r * b.sin() + 1.4 * (b * 2.0 + a).sin())
        }).collect();
        p.plein(&v, hex(ca), hex(cb));
        for i in 0..11 {
            let b = (i as f32 + 0.3) / 11.0 * TAU + a;
            if b.sin() > -0.2 {
                p.ligne(&[vec2(5.0 * b.cos(), y - 1.0), vec2(r * 0.88 * b.cos(), y + 0.27 * r * b.sin())], 0.9, voile(0xE57F9E, 0.4));
            }
        }
    }
    p.plein(&lisse(&[(-5.4, -43.0), (-4.4, -52.0), (-6.6, -61.0), (0.0, -62.0), (6.6, -61.0), (4.4, -52.0), (5.4, -43.0), (0.0, -41.0)]), hex(0xF8A2B8), hex(0xEA7F9C));
    // Les bras en couronne, la tête et son chignon.
    let l = 6.0 + 11.0 * c.abs();
    for m in [-1.0f32, 1.0] {
        membre(&q, &courbe(&[(m * 5.6, -60.0), (m * l, -72.0), (m * l * 0.86, -88.0), (m * 2.0, -98.0)]), |k| 4.2 - 1.6 * k, peau, peau);
    }
    p.plein(&ellipse(-3.0 * s, -86.0, 5.4, 5.0, 0.0, 16), hex(0x9A6A66), hex(0x7E5260));
    p.plein(&poly(&[(-2.0, -66.0), (2.0, -66.0), (2.0, -60.0), (-2.0, -60.0)]), ombre, ombre);
    p.plein(&ellipse(0.0, -74.0, 9.2, 9.6, 0.0, 22), hex(0x9A6A66), hex(0x7E5260));
    if c > -0.35 {
        let f = ((c + 0.35) / 0.5).clamp(0.0, 1.0);
        p.plein(&ellipse(4.0 * s, -72.0, 8.2 * f.max(0.1), 7.8, 0.0, 20), peau, mele(0xFFE3CC, 0xF3BFA8, 0.4));
        for m in [-1.0f32, 1.0] {
            let x = 5.6 * s + m * 3.2 * f;
            if x.abs() < 8.0 {
                p.ligne(&courbe(&[(x - 1.4, -72.6), (x, -71.6), (x + 1.4, -72.6)]), 1.1, hex(0x5E4560));
                p.rond(x + m * 0.8, -69.4, 1.3, voile(0xF58DA6, 0.7));
            }
        }
        p.ligne(&courbe(&[(5.6 * s - 1.6, -68.4), (5.6 * s, -67.5), (5.6 * s + 1.6, -68.4)]), 0.9, hex(0xC4627C));
    }
    p.plein(&ellipse(-3.0 * s + 3.4 * c, -82.6, 2.2, 1.8, 0.0, 10), hex(0xFFE7A6), hex(0xF9B4C6));
}

/// Des fanions de papier, éteints dans l'ombre.
fn guirlande(p: &Plume, t: f32) {
    let fil = |k: f32| {
        let u = (k * 2.0).fract();
        vec2(-8.0 + 424.0 * k, 6.0 + 15.0 * k + 4.0 * 26.0 * u * (1.0 - u) + 1.2 * (t * 0.6 + k * 8.0).sin())
    };
    p.ligne(&(0..=40).map(|i| fil(i as f32 / 40.0 * 0.999)).collect::<Vec<_>>(), 2.0, voile(0xE4DAF6, 0.7));
    for k in 0..11 {
        let a = fil((k as f32 + 0.5) / 11.0);
        let q = p.plie(a, 0.1 * (t * 0.9 + k as f32 * 1.1).sin(), 1.0, 1.0).va(a.x, a.y);
        let c = [0xE3B3CCu32, 0xE8D3B8, 0xB3B8EC, 0xD9CDF2][k % 4];
        q.plein(&poly(&[(-10.0, 0.0), (10.0, 0.0), (10.0, 24.0), (0.0, 17.0)]), hex(c), mele(c, 0x8B82CC, 0.35));
        q.plein(&poly(&[(-10.0, 0.0), (0.0, 0.0), (0.0, 17.0), (-10.0, 24.0)]), mele(c, 0x8B82CC, 0.12), mele(c, 0x8B82CC, 0.45));
    }
}

fn plancher(p: &Plume) {
    degrade(p, 0.0, L, &[(PIED, 0x9A84C4), (620.0, 0xB295C6), (H, 0xBE9BC0)]);
    let q = |x: f32, y: f32| vec2(FUITE.0 + (x - FUITE.0) * (y - FUITE.1) / (H - FUITE.1), y);
    semis(p, (0..22u32).flat_map(|k| {
        let x = FUITE.0 + (k as f32 - 11.0) * 98.0;
        let c = if des(k, 7) > 0.5 { voile(0xE9C4C6, 0.1 + 0.22 * des(k, 8)) } else { voile(0x6E5CA6, 0.08 + 0.14 * des(k, 9)) };
        // La lame et son joint ; un bout, deux clous, une veine.
        let y = PIED + 14.0 + 270.0 * des(k, 10).powf(1.6);
        let clou = |d: f32| { let v = q(x + d, y + 6.0); ellipse(v.x, v.y, 1.5, 1.5, 0.0, 8) };
        [
            (vec![q(x, PIED), q(x + 98.0, PIED), q(x + 98.0, H), q(x, H)], c),
            (brin(q(x, PIED), q(x, H), 2.2), voile(0x6A579E, 0.5)),
            (brin(q(x + 4.0, PIED), q(x + 4.0, H), 1.6), voile(0xF3D8DA, 0.3)),
            (brin(q(x, y), q(x + 98.0, y), 2.0), voile(0x6A579E, 0.45)),
            (clou(16.0), voile(0x6A579E, 0.5)),
            (clou(82.0), voile(0x6A579E, 0.5)),
            (brin(q(x + 38.0, y + 12.0), q(x + 42.0, y + 50.0), 1.6), voile(0x7A66AC, 0.3)),
            (brin(q(x + 42.0, y + 50.0), q(x + 36.0, y + 96.0), 1.6), voile(0x7A66AC, 0.3)),
        ].map(|(f, c)| (f, c, c))
    }));
    p.plein(&poly(&[(0.0, PIED), (L, PIED), (L, PIED + 22.0), (0.0, PIED + 22.0)]), voile(0x4A3C86, 0.4), voile(0x4A3C86, 0.0));
}

/// Le coin d'une commode, immense : le yoyo pend à son premier tiroir.
fn commode(p: &Plume) {
    p.plein(&poly(&[(500.0, 517.0), (L, 513.0), (L, 536.0), (512.0, 536.0)]), voile(0x3A2F66, 0.34), voile(0x3A2F66, 0.0));
    p.plein(&poly(&[(526.0, 496.0), (546.0, 496.0), (542.0, 524.0), (530.0, 524.0)]), hex(0xB7A2CE), hex(0x9481B8));
    p.plein(&poly(&[(512.0, 338.0), (L, 338.0), (L, 508.0), (516.0, 508.0)]), hex(0xC9BCE8), hex(0xA595D0));
    for (y, h) in [(350.0, 71.0), (428.0, 71.0)] {
        p.plein(&arrondi(524.0, y + 3.0, 140.0, h, 8.0), hex(0x8C7CBE), hex(0x8C7CBE));
        p.plein(&arrondi(524.0, y, 140.0, h, 8.0), hex(0xDDD3F2), hex(0xB9ABDD));
        p.plein(&arrondi(535.0, y + 11.0, 130.0, h - 22.0, 6.0), hex(0xC6B9E6), hex(0xB4A6DB));
        p.rond(597.0, y + 27.0, 12.0, voile(0x5A4C96, 0.35));
        p.rond(597.0, y + 24.0, 11.0, hex(0xE6C7A8));
        p.rond(594.0, y + 20.6, 3.6, voile(0xFFF6E2, 0.8));
    }
    p.plein(&arrondi(500.0, 326.0, 170.0, 15.0, 6.0), hex(0xE9E0F8), hex(0xBBADDE));
    p.plein(&poly(&[(512.0, 341.0), (L, 341.0), (L, 350.0), (512.0, 350.0)]), voile(0x5A4C96, 0.35), voile(0x5A4C96, 0.0));
}

/// Le grand coffre, ouvert, d'où débordent des étoffes.
fn coffre(p: &Plume) {
    p.plein(&ellipse(392.0, 521.0, 142.0, 13.0, 0.0, 32), voile(0x3A2F66, 0.34), voile(0x3A2F66, 0.34));
    // Le couvercle relevé, sa doublure.
    p.plein(&arrondi4(276.0, 256.0, 222.0, 104.0, [46.0, 46.0, 4.0, 4.0]), hex(0xDDBFB6), hex(0xB590AC));
    p.plein(&arrondi4(289.0, 268.0, 196.0, 92.0, [38.0, 38.0, 2.0, 2.0]), hex(0x9C82B8), hex(0x7B66A6));
    for k in 0..6 {
        let x = 300.0 + 32.0 * k as f32;
        p.plein(&poly(&[(x, 276.0), (x + 14.0, 272.0), (x + 14.0, 356.0), (x, 356.0)]), voile(0xC7ABD2, 0.3), voile(0xC7ABD2, 0.12));
    }
    // Une couverture à pois, une écharpe rayée, un drap.
    p.plein(&lisse(&[(362.0, 366.0), (366.0, 334.0), (392.0, 316.0), (424.0, 324.0), (450.0, 312.0), (478.0, 332.0), (484.0, 366.0)]), hex(0xB7BEEE), hex(0x8E92D0));
    pois(p, &[(388.0, 338.0, 4.2), (410.0, 348.0, 4.2), (432.0, 334.0, 4.2), (456.0, 346.0, 4.2)], voile(0xF0EEFF, 0.6));
    p.plein(&lisse(&[(284.0, 368.0), (288.0, 340.0), (310.0, 322.0), (336.0, 330.0), (362.0, 322.0), (384.0, 344.0), (380.0, 376.0), (330.0, 380.0)]), hex(0xFBE7C0), hex(0xE0B9AE));
    p.plein(&poly(&[(272.0, 356.0), (502.0, 356.0), (494.0, 518.0), (282.0, 518.0)]), hex(0xDDBBB0), hex(0xA986AC));
    for (k, y) in [398.0f32, 438.0, 478.0].into_iter().enumerate() {
        p.ligne(&poly(&[(276.0 + 2.5 * k as f32, y), (498.0 - 2.5 * k as f32, y)]), 2.6, voile(0x8A6A9A, 0.55));
        p.ligne(&poly(&[(276.0 + 2.5 * k as f32, y + 3.0), (498.0 - 2.5 * k as f32, y + 3.0)]), 1.6, voile(0xFFE9DC, 0.35));
    }
    p.plein(&arrondi(266.0, 350.0, 242.0, 15.0, 5.0), hex(0xF3D8C4), hex(0xC9A2B0));
    // Le drap retombe par-dessus le bord.
    p.plein(&lisse(&[(290.0, 344.0), (330.0, 338.0), (368.0, 346.0), (372.0, 378.0), (362.0, 414.0), (348.0, 428.0), (336.0, 408.0), (322.0, 416.0), (308.0, 398.0), (296.0, 402.0), (290.0, 376.0)]), hex(0xFDEBC6), hex(0xE6BFAE));
    for (x, h) in [(306.0, 40.0), (324.0, 60.0), (342.0, 62.0), (358.0, 48.0)] {
        reflet(p, &courbe(&[(x, 350.0), (x + 3.0, 350.0 + h * 0.5), (x - 1.0, 350.0 + h)]), 3.0, voile(0xC98FA0, 0.4));
    }
    // Les ferrures.
    for x in [272.0, 480.0] {
        p.plein(&arrondi(x, 480.0, 26.0, 38.0, 5.0), hex(0xE6CFA6), hex(0xBD9CA0));
        p.rond(x + 13.0, 491.0, 2.4, voile(0x8A6A9A, 0.7));
        p.rond(x + 13.0, 508.0, 2.4, voile(0x8A6A9A, 0.7));
    }
}

/// Le pied du lit et sa couette ; à côté, la table de nuit et la lampe.
fn lit(p: &Plume, t: f32) {
    p.plein(&poly(&[(0.0, 556.0), (210.0, 548.0), (240.0, 566.0), (0.0, 580.0)]), voile(0x3A2F66, 0.3), voile(0x3A2F66, 0.0));
    // La table de nuit.
    p.plein(&poly(&[(104.0, 296.0), (212.0, 296.0), (208.0, 552.0), (104.0, 552.0)]), hex(0xDCC0C4), hex(0xAC8FBC));
    p.plein(&arrondi(114.0, 312.0, 86.0, 62.0, 7.0), hex(0xEBD5D0), hex(0xCBAEC6));
    p.rond(157.0, 340.0, 9.0, hex(0xF6DCAA));
    p.plein(&arrondi(96.0, 284.0, 126.0, 14.0, 5.0), hex(0xF9E3CC), hex(0xCFAEBC));
    // La lampe : son pied, son bras, son abat-jour penché.
    p.plein(&ellipse(150.0, 285.0, 34.0, 5.0, 0.0, 24), voile(0x6A4C8C, 0.35), voile(0x6A4C8C, 0.35));
    p.plein(&arrondi4(124.0, 270.0, 52.0, 14.0, [12.0, 12.0, 3.0, 3.0]), hex(0xF6B6BC), hex(0xD488A2));
    let q = p.trait_de(0.0);
    membre(&q, &courbe(&[(150.0, 274.0), (120.0, 240.0), (92.0, 196.0), (88.0, 146.0), (104.0, 98.0), (128.0, 78.0)]), |_| 7.0, hex(0xE9C39C), hex(0xF9E0B4));
    p.rond(92.0, 192.0, 7.0, hex(0xF6B6BC));
    p.plein(&poly(&[(116.0, 70.0), (138.0, 62.0), BOUCHE[1], BOUCHE[0]]), hex(0xF9C0C2), hex(0xE08FA6));
    p.plein(&poly(&[(120.0, 70.0), (127.0, 67.0), (146.0, 128.0), (128.0, 134.0)]), voile(0xFFFFFF, 0.4), voile(0xFFFFFF, 0.25));
    p.plein(&ellipse(126.0, 65.0, 13.0, 7.0, -0.34, 20), hex(0xFAD9B8), hex(0xE6AFA8));
    let (mx, my) = ((BOUCHE[0].0 + BOUCHE[1].0) * 0.5, (BOUCHE[0].1 + BOUCHE[1].1) * 0.5);
    p.plein(&ellipse(mx, my, 38.4, 9.0, -0.347, 32), hex(0xFFE9AE), hex(0xFFF9DC));
    // La couette à pois, qui retombe.
    let d = 1.6 * (t * 0.5).sin();
    p.plein(&lisse(&[(-20.0, 250.0), (30.0, 254.0), (62.0, 268.0), (74.0, 320.0), (70.0 + d, 420.0), (78.0 + d, 520.0), (66.0 + d, 574.0), (44.0, 564.0), (22.0, 580.0), (-2.0, 568.0), (-24.0, 578.0), (-30.0, 400.0)]), hex(0xB9C0F2), hex(0x8F92D2));
    semis(p, (0..26u32).map(|k| {
        let (i, j) = (k % 3, k / 3);
        let (x, y) = (6.0 + 24.0 * i as f32 + if j % 2 == 0 { 0.0 } else { -10.0 }, 276.0 + 34.0 * j as f32);
        (ellipse(x, y, 5.6, 5.6, 0.0, 16), voile(0xFFF6E4, 0.6), voile(0xFFF6E4, 0.6))
    }));
    for x in [18.0, 44.0] {
        reflet(p, &courbe(&[(x, 268.0), (x + 5.0, 400.0), (x - 2.0, 480.0), (x + 3.0, 558.0)]), 5.0, voile(0x6E70BC, 0.28));
    }
    p.plein(&lisse(&[(-20.0, 236.0), (26.0, 238.0), (64.0, 252.0), (76.0, 272.0), (66.0, 286.0), (30.0, 274.0), (-20.0, 270.0)]), hex(0xFFF6E6), hex(0xE4D2EA));
    // Le pied du lit, tourné, et sa boule.
    let pied = |y0: f32, y1: f32, l: f32, r: f32| p.plein(&arrondi(80.0 - l, y0, 2.0 * l, y1 - y0, r), hex(0xF3D3B4), hex(0xBC95B2));
    pied(238.0, 584.0, 11.0, 4.0);
    for (y0, y1, l, r) in [(214.0, 234.0, 10.0, 6.0), (232.0, 244.0, 16.0, 6.0), (256.0, 268.0, 15.0, 6.0), (330.0, 344.0, 16.0, 7.0), (520.0, 540.0, 17.0, 8.0), (548.0, 586.0, 15.0, 10.0)] {
        pied(y0, y1, l, r);
    }
    p.plein(&ellipse(80.0, 200.0, 19.0, 19.0, 0.0, 30), hex(0xFBE2C2), hex(0xC79DB0));
    p.plein(&ellipse(86.0, 193.0, 5.0, 4.0, 0.5, 14), voile(0xFFFBEA, 0.9), voile(0xFFFBEA, 0.9));
    p.ligne(&poly(&[(87.0, 272.0), (87.0, 326.0)]), 3.4, voile(0xFFF6DC, 0.7));
}

/// Un grand tapis rond, crocheté en anneaux.
fn tapis(p: &Plume) {
    let (x, y, rx, ry) = (330.0, 692.0, 346.0, 122.0);
    let anneau = |k: f32| ellipse(x, y - 3.0 * (1.0 - k), rx * k, ry * k, 0.0, 64);
    p.plein(&ellipse(x + 6.0, y + 12.0, rx + 8.0, ry + 4.0, 0.0, 64), voile(0x3A2F66, 0.3), voile(0x3A2F66, 0.3));
    p.plein(&ellipse(x, y + 7.0, rx, ry, 0.0, 64), hex(0xB98BB4), hex(0xA77CAE));
    for (i, (k, c)) in [(1.0f32, 0xE7A9BEu32), (0.89, 0xF7E6DC), (0.78, 0xB4B7EA), (0.665, 0xF7E6DC), (0.56, 0xF9DDA6), (0.455, 0xF7E6DC), (0.35, 0xE7A9BE), (0.24, 0xF7E6DC), (0.12, 0xB4B7EA)].into_iter().enumerate() {
        p.plein(&anneau(k), mele(c, 0x8E84CC, 0.2), hex(c));
        // Les mailles : des brins penchés tout autour.
        let n = (76.0 * k) as u32;
        semis(p, (0..n).map(|j| {
            let a = (j as f32 + 0.5 * (i % 2) as f32) / n as f32 * TAU;
            let m = |k: f32, d: f32| vec2(x + rx * k * (a + d).cos(), y - 3.0 * (1.0 - k) + ry * k * (a + d).sin());
            (brin(m(k - 0.02, 0.0), m(k - 0.07, 0.02 / k), 1.8), voile(0x7F6AAE, 0.2), voile(0x7F6AAE, 0.2))
        }));
    }
}

/// La seule lumière chaude : un grand cône, et sa tache au sol. Le reste de la chambre bleuit.
fn lumiere(p: &Plume, t: f32) {
    let q = |x: f32, a: f32| [p.p(x, 0.0), p.p(x, H)].map(|v| Vertex::new(v.x, v.y, 0.0, 0.0, 0.0, voile(0x3D3A8E, a)));
    let v: Vec<Vertex> = [q(0.0, 0.16), q(120.0, 0.0), q(430.0, 0.02), q(L, 0.32)].concat();
    draw_mesh(&Mesh { vertices: v, indices: (0..3u16).flat_map(|i| [0, 1, 2, 1, 3, 2].map(|k| k + 2 * i)).collect(), texture: None });
    let s = 1.0 + 0.02 * (t * 0.9).sin();
    let (x, y, rx, ry) = TACHE;
    let n = 30;
    for (e, a, b) in [(1.0f32, 0.42f32, 0.1f32), (0.84, 0.26, 0.05)] {
        let m = |u: f32| vec2(BOUCHE[0].0, BOUCHE[0].1).lerp(vec2(BOUCHE[1].0, BOUCHE[1].1), 0.5 + (u - 0.5) * e);
        let haut: Vec<Vec2> = (0..=n).map(|i| m(i as f32 / n as f32)).collect();
        let bas: Vec<Vec2> = (0..=n).map(|i| { let a = PI * (1.0 - i as f32 / n as f32); vec2(x + rx * e * a.cos(), y + ry * e * a.sin()) }).collect();
        etoffe(p, &haut, &bas, voile(0xFFE9A6, a * s), voile(0xFFE3A0, b));
    }
    lueur(p, x, y, rx * 1.02, ry * 1.05, voile(0xFFE79E, 0.62 * s));
    p.plein(&ellipse(x, y, rx, ry, 0.0, 64), voile(0xFFE9B0, 0.13), voile(0xFFE9B0, 0.13));
    let (mx, my) = ((BOUCHE[0].0 + BOUCHE[1].0) * 0.5, (BOUCHE[0].1 + BOUCHE[1].1) * 0.5);
    lueur(p, mx, my, 120.0, 110.0, voile(0xFFE9A6, 0.55 * s));
    lueur(p, mx + 4.0, my + 4.0, 44.0, 34.0, voile(0xFFFBE4, 0.95));
}

/// Un objet du premier plan, trop près pour être net : son bord fond.
fn trait_flou(p: &Plume, a: (f32, f32), b: (f32, f32), ep: f32, c: u32) {
    for (d, k) in [(9.0, 0.16), (6.0, 0.22), (3.0, 0.34), (0.0, 0.7)] {
        p.ligne(&poly(&[a, b]), ep + d, voile(c, k));
    }
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    // La poussière dorée, dans le cône.
    semis(p, (0..40u32).map(|k| {
        let u = (des(k, 3) + t * 0.008 * (1.0 + des(k, 5))).fract();
        let (y, r) = (150.0 + 540.0 * u, 1.0 + 1.5 * des(k, 6));
        let (g, d) = cone(y);
        let x = g + (d - g) * (0.08 + 0.84 * des(k, 4)) + 7.0 * (t * 0.4 + k as f32).sin();
        let c = voile(0xFFF6CC, 0.85 * (u * PI).sin() * (0.7 + 0.3 * (t * 0.8 + k as f32 * 2.1).sin()));
        (ellipse(x, y, r, r, 0.0, 10), c, c)
    }));
    // Dans les coins, des crayons et une bille.
    trait_flou(p, (-20.0, 800.0), (54.0, 797.0), 15.0, 0xE88FA6);
    trait_flou(p, (58.0, 797.0), (70.0, 796.4), 7.0, 0xF6DDC2);
    trait_flou(p, (-24.0, 776.0), (4.0, 806.0), 14.0, 0xF3CF8C);
    for (r, a) in [(30.0, 0.16), (27.5, 0.24), (25.0, 0.4), (22.5, 0.8)] {
        p.plein(&ellipse(640.0, 802.0, r, r, 0.0, 30), voile(0xAFC0F4, a), voile(0x7C86D6, a));
    }
    lueur(p, 632.0, 791.0, 9.0, 7.0, voile(0xFFFFFF, 0.9));
    lueur(p, 640.0, 804.0, 14.0, 10.0, voile(0xF9C6D6, 0.6));
    // Les notes de la boîte à musique.
    let fini = e.surprise();
    if fini > 0.0 {
        for k in 0..5 {
            let u = (t * 0.11 + 0.13 + k as f32 / 5.0).fract();
            let s = if k % 2 == 0 { -1.0 } else { 1.0 };
            let (x, y) = (374.0 + s * (34.0 + 8.0 * (u * 7.0 + k as f32).sin()), 168.0 - 118.0 * u);
            let c = [0xFFF3C0u32, 0xFFD0DA, 0xE4E6FF][k % 3];
            note(&p.plie(vec2(x, y), 0.2 * (t * 0.9 + k as f32).sin(), 1.0, 1.0), x, y, 4.6, voile(c, fini * (u * PI).sin().powf(0.6)));
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

/// Un cube de bois vu de trois quarts : `l` de large, `c` de haut ; `s` : la largeur de son côté, à droite ou à gauche.
#[allow(clippy::too_many_arguments)]
fn cube(p: &Plume, x: f32, y: f32, l: f32, c: f32, s: f32, teinte: (u32, u32), motif: u8) {
    let q = p.va(x, y);
    let (d, m, f) = (l * 0.5, s.signum(), s.abs() * 0.62);
    let (haut, bas) = teinte;
    // Un seul contour, aux coins émoussés ; dedans, le dessus, le côté et la face.
    let tour = emousse(&[(-m * d, 0.0), (m * d, 0.0), (m * d + s, -f), (m * d + s, -c - f), (s - m * d, -c - f), (-m * d, -c)], 4.0);
    q.forme(&tour, mele(haut, 0xFFFFFF, 0.68), mele(haut, 0xFFFFFF, 0.5));
    q.plein(&poly(&[(m * d, 0.0), (m * d + s, -f), (m * d + s, -c - f), (m * d, -c)]), mele(bas, 0x5A4590, 0.06), mele(bas, 0x4A3A86, 0.3));
    q.plein(&arrondi4(-d, -c, l, c, [0.0, 0.0, 4.0, 4.0]), hex(haut), hex(bas));
    q.plein(&poly(&[(m * d + s * 0.24, -7.0 - f * 0.3), (m * d + s * 0.8, -7.0 - f * 0.8), (m * d + s * 0.8, -c + 8.0 - f * 0.8), (m * d + s * 0.24, -c + 8.0 - f * 0.3)]), voile(0xFFE9CC, 0.3), voile(0xFFE9CC, 0.16));
    q.crayon(&poly(&[(-d, -c), (d, -c)]), 2.8);
    q.crayon(&poly(&[(m * d, 0.0), (m * d, -c), (m * d + s, -c - f)]), 2.8);
    cercle(&q, &tour, q.ep);
    reflet(&q, &poly(&[(-d + 4.0, -c + 5.0), (d - 8.0, -c + 5.0)]), 2.8, voile(0xFFFFFF, 0.7));
    // Le bois clair et ses veines.
    let (w, h) = (l - 15.0, c - 15.0);
    q.plein(&arrondi(-w * 0.5, -c + 7.5, w, h, 6.0), mele(bas, 0x4A3A86, 0.3), mele(bas, 0x4A3A86, 0.18));
    q.plein(&arrondi(-w * 0.5 + 1.4, -c + 9.4, w - 2.0, h - 2.0, 5.0), hex(0xFFF1D4), hex(0xF3D3A6));
    for (u, v) in [(-0.36f32, 0.24f32), (0.3, 0.5), (-0.3, 0.8), (0.34, 0.86)] {
        let (vx, vy) = (u * w, -c + 8.0 + v * h);
        q.ligne(&courbe(&[(vx - w * 0.1, vy), (vx, vy - 1.2), (vx + w * 0.1, vy + 0.4)]), 1.5, voile(0xCF9E72, 0.55));
    }
    // Le dessin gravé : son creux dans l'ombre, sa couleur, son bord qui prend la lumière.
    let r = w.min(h) * 0.36;
    let trace = |x: f32, dy: f32, a: Color, b: Color| {
        let y = -c * 0.5 + dy;
        match motif {
            0 => q.plein(&etoile(x, y + 1.0, r * 1.12, 0.52, 5, 0.0), a, b),
            1 => pan(&q, &croissant(x + r * 0.12, y, r, vec2(r * 0.52, -r * 0.22), r * 0.84), a, b),
            2 => {
                for k in 0..5 {
                    let g = k as f32 / 5.0 * TAU - PI * 0.5;
                    q.plein(&ellipse(x + r * 0.58 * g.cos(), y + r * 0.58 * g.sin(), r * 0.46, r * 0.4, g, 16), a, b);
                }
            }
            _ => q.plein(&coeur(x, y + 1.0, r), a, b),
        }
    };
    trace(1.2, 1.4, hex(0xFFFBEE), hex(0xFFFBEE));
    trace(-0.9, -1.1, mele(bas, 0x4A3A60, 0.55), mele(bas, 0x4A3A60, 0.55));
    trace(0.0, 0.0, mele(haut, 0xFFFFFF, 0.1), hex(bas));
    if motif == 2 {
        q.rond(0.0, -c * 0.5, r * 0.36, hex(0xFFF3CC));
    }
}

fn cubes(p: &Plume, vie: Option<f32>) {
    // En bas, deux cubes ; dessus, un troisième, posé de travers ; le dernier oscille d'un coin sur l'autre.
    cube(p, -30.0, 0.0, 54.0, 55.0, -12.0, (0xFFE092, 0xEEAC4C), 1);
    cube(p, 27.0, 1.0, 54.0, 54.0, 14.0, (0xFF9DA6, 0xDC5870), 0);
    cube(p, -8.0, -59.0, 47.0, 48.0, 15.0, (0xB4C2F8, 0x7C8CDE), 2);
    let a = vie.map_or(-0.12, |t| -0.12 * (t * TAU / 3.3).cos());
    let coin = if a < 0.0 { -19.0 } else { 19.0 };
    cube(&p.va(-2.0, -111.0).plie(vec2(coin, 0.0), a, 1.0, 1.0), 0.0, 0.0, 38.0, 39.0, -12.0, (0xB6EAD2, 0x6EBFA6), 3);
}

fn yoyo(p: &Plume, vie: Option<f32>) {
    // Il remonte le long de son fil, puis redescend, en se balançant un peu.
    let k = vie.map_or(0.0, |t| 0.5 - 0.5 * (t * TAU / 3.6).cos());
    let q = p.plie(vec2(0.0, -156.0), 0.05 * onde(vie, 2.7, 0.0), 1.0, 1.0);
    let y = -44.0 - 54.0 * k;
    let p3 = q.trait_de(2.6);
    // Le fil : sa boucle autour du bouton, le bout qui frise.
    let boucle: Vec<Vec2> = (0..=22).map(|i| { let a = -PI * 0.5 + TAU * i as f32 / 22.0; vec2(13.5 * a.cos(), -151.0 + 13.0 * a.sin()) }).collect();
    let fil = hex(0xFFF6E2);
    p3.tige(&boucle, 2.6, fil);
    p3.tige(&courbe(&[(1.0, -137.0), (12.0, -131.0), (18.0, -120.0), (12.0, -111.0), (5.0, -117.0), (10.0, -126.0), (22.0, -124.0), (28.0, -114.0)]), 2.4, fil);
    // Le disque du fond, l'axe, le fil qui s'y enroule, le disque de devant.
    q.forme(&ellipse(8.0, y - 1.0, 37.0, 42.5, 0.0, 40), hex(0x97A3EC), hex(0x5F69BE));
    p3.tige(&[vec2(0.0, -137.0), vec2(0.6, -104.0 - 24.0 * k), vec2(1.0, y - 14.0)], 2.6, fil);
    p3.forme(&ellipse(0.5, -137.0, 4.2, 3.4, 0.0, 12), hex(0xFFFDF4), hex(0xF1DDBE));
    q.forme(&ellipse(-5.0, y, 39.0, 43.5, 0.0, 44), hex(0xFF9FA8), hex(0xD24A66));
    q.plein(&ellipse(-6.0, y, 31.0, 34.6, 0.0, 40), hex(0xFFF6E0), hex(0xF6DDBA));
    cercle(&q, &ellipse(-6.0, y, 31.4, 35.0, 0.0, 40), 2.4);
    q.plein(&ellipse(-6.0, y + 0.6, 26.6, 29.8, 0.0, 36), hex(0xA9B6F6), hex(0x7280D6));
    // L'étoile, qui tourne avec lui.
    let e = q.va(-6.0, y).plie(Vec2::ZERO, 0.0, 0.9, 1.0).plie(Vec2::ZERO, 0.1 + 7.4 * k, 1.0, 1.0);
    e.trait_de(3.2).forme(&etoile(0.0, 0.0, 24.0, 0.52, 5, 0.0), hex(0xFFEBA6), hex(0xF4B852));
    e.plein(&etoile(0.0, 0.0, 13.0, 0.52, 5, 0.0), hex(0xFFF9DC), hex(0xFFE09A));
    for i in 0..5 {
        let a = PI * 0.5 + i as f32 / 5.0 * TAU;
        e.rond(22.5 * a.cos(), 22.5 * a.sin(), 2.4, hex(0xFFF6E0));
    }
    let arc = |r: f32, a: f32, b: f32| -> Vec<Vec2> { (0..=10).map(|i| { let g = a + (b - a) * i as f32 / 10.0; vec2(-5.0 + 39.0 * r * g.cos(), y + 43.5 * r * g.sin()) }).collect() };
    reflet(&q, &arc(0.89, 3.5, 4.5), 4.2, voile(0xFFFFFF, 0.8));
    reflet(&q, &arc(0.89, 4.68, 4.8), 4.2, voile(0xFFFFFF, 0.8));
    reflet(&q, &arc(0.89, 0.2, 1.3), 4.4, voile(0x7A2456, 0.22));
}

fn toupie(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    // Elle tourne, et son axe décrit un petit cône.
    let a = vie.map_or(0.13, |t| 0.13 * (t * 1.7).cos());
    let b = vie.map_or(0.0, |t| (t * 1.7).sin());
    if vie.is_some() {
        for (k, r) in [(0.0f32, 30.0f32), (2.2, 42.0)] {
            let v: Vec<Vec2> = (0..=10).map(|i| { let g = t * 2.6 + k + 0.15 * i as f32; vec2(r * g.cos(), 1.0 + r * 0.17 * g.sin()) }).collect();
            reflet(p, &v, 3.2, voile(0xFFF8DE, 0.8));
        }
    }
    let q = p.plie(Vec2::ZERO, a, 1.0, 1.0 + 0.012 * b);
    let demi = courbe(&[(3.0, 0.0), (7.0, -8.0), (24.0, -27.0), (43.0, -47.0), (51.5, -62.0), (48.0, -76.0), (33.0, -87.0), (9.0, -92.5)]);
    let n = demi.len();
    let tour: Vec<Vec2> = demi.iter().copied().chain(demi.iter().rev().map(|v| vec2(-v.x, v.y))).collect();
    // La poignée : une tige, une boule.
    let p4 = q.trait_de(4.0);
    barre(&p4, vec2(0.0, -90.0), vec2(0.0, -108.0), 6.0, 0xFFE9BE, 0xE3B27C);
    p4.forme(&ellipse(0.0, -117.0, 11.0, 10.0, 0.0, 24), hex(0xFF9DA6), hex(0xD44E68));
    q.plein(&ellipse(-3.6, -120.6, 3.2, 2.4, -0.5, 12), voile(0xFFFFFF, 0.9), voile(0xFFFFFF, 0.9));
    q.forme(&tour, hex(0xFFF9EA), hex(0xF1DCC6));
    // Un point du ventre : la ligne `i` du profil, à l'angle `g` autour de l'axe.
    const BORD: f32 = PI * 0.5;
    let ici = |i: usize, g: f32| {
        let r = demi[i].x / 51.5;
        vec2(demi[i].x * g.sin(), demi[i].y + 5.0 * r * g.cos() * (1.0 + 0.5 * b))
    };
    let quartier = |i0: usize, i1: usize, g0: f32, g1: f32, ca: Color, cb: Color| {
        let (g0, g1) = (g0.max(-BORD), g1.min(BORD));
        for j in 0..4 {
            let l = |j: i32| -> Vec<Vec2> { let g = g0 + (g1 - g0) * j as f32 / 4.0; (i0..=i1).map(|i| ici(i, g)).collect() };
            if g1 > g0 {
                let c = |j: i32| Color { a: ca.a + (cb.a - ca.a) * j as f32 / 4.0, ..mix(ca, cb, j as f32 / 4.0) };
                etoffe(&q, &l(j), &l(j + 1), c(j), c(j + 1));
            }
        }
    };
    let r = t * 3.0;
    let (ventre, epaule) = (18, 27);
    for k in 0..12 {
        let g = (k as f32 / 12.0 * TAU + r).rem_euclid(TAU) - PI;
        if k % 2 == 0 {
            quartier(0, ventre, g, g + TAU / 12.0, hex(0xF97F90), hex(0xF06C82));
        }
        if k % 3 == 0 {
            quartier(epaule, n - 1, g, g + TAU / 8.0, hex(0xFFD884), hex(0xF8C566));
        }
    }
    // La ceinture bleue et ses pois.
    quartier(ventre, epaule, -BORD, BORD, hex(0x9AA8F2), hex(0x8391E6));
    for k in 0..9 {
        let g = (k as f32 / 9.0 * TAU + r).rem_euclid(TAU) - PI;
        if g.abs() < 1.36 {
            let v = ici(22, g);
            q.plein(&ellipse(v.x, v.y, 4.4 * g.cos().max(0.2), 4.4, 0.0, 14), hex(0xFFF6DC), hex(0xFFF6DC));
        }
    }
    for i in [ventre, epaule] {
        q.crayon(&(0..=12).map(|j| ici(i, -1.5 + 0.25 * j as f32)).collect::<Vec<_>>(), 2.8);
    }
    quartier(0, 7, -BORD, BORD, hex(0xFFE9B4), hex(0xDDA766));
    q.crayon(&(0..=6).map(|j| ici(7, -1.5 + 0.5 * j as f32)).collect::<Vec<_>>(), 2.4);
    // L'ombre du bord droit, le reflet du bord gauche.
    quartier(0, n - 1, 0.9, BORD, voile(0x4A2A7A, 0.0), voile(0x4A2A7A, 0.34));
    quartier(8, n - 3, -1.08, -0.86, voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.45));
    cercle(&q, &tour, 4.5);
}

fn xylophone(p: &Plume, vie: Option<f32>) {
    const LAMES: [(u32, u32); 8] = [(0xFF9AA6, 0xE4607A), (0xFFBE97, 0xF08D62), (0xFFE296, 0xF2B54E), (0xC4EBB0, 0x86C98A), (0xA6E5DC, 0x5FBDB8), (0xACD0F8, 0x6E9EE2), (0xC2B9F7, 0x8E80DC), (0xF5B4DA, 0xD87CB2)];
    // Chaque baguette tombe à son tour : sa hauteur, et l'élan de la lame juste après le coup.
    let coup = |ph: f32| vie.map_or((0.0, 0.0), |t| {
        let u = (t / 1.7 + ph).fract();
        ((u * PI).sin().max(0.0).powf(0.8), if u < 0.2 { (u / 0.2 * PI).sin() } else { 0.0 })
    });
    let (a, b) = (coup(0.0), coup(0.5));
    // La caisse de bois, et les deux rails sous les lames.
    let p4 = p.trait_de(4.0);
    p4.forme(&emousse(&[(-88.0, -70.0), (88.0, -58.0), (88.0, -24.0), (-88.0, -15.0)], 5.0), hex(0xC98F6A), hex(0xA87254));
    for (x0, y0, x1, y1) in [(-97.0, -70.0, 97.0, -58.0), (-97.0, -15.0, 97.0, -24.0)] {
        barre(&p4, vec2(x0, y0), vec2(x1, y1), 11.0, 0xF6CF9E, 0xD39A70);
        reflet(p, &poly(&[(x0, y0 - 2.6), (x1, y1 - 2.6)]), 2.4, voile(0xFFF3DA, 0.7));
    }
    for (k, (ca, cb)) in LAMES.into_iter().enumerate() {
        let n = k as f32;
        let (x, haut, bas) = (-84.0 + 24.0 * n, -90.0 + 3.0 * n, -2.4 * n);
        let saut = match k { 2 => a.1, 5 => b.1, _ => 0.0 };
        let q = p4.va(x, -5.0 * saut).plie(vec2(0.0, -42.0), x * 0.0016, 1.0, 1.0);
        // L'épaisseur de la lame, puis son dessus.
        q.forme(&arrondi(-8.8, bas - 20.0, 17.6, 20.0, 6.0), mele(cb, 0x4A3A86, 0.2), mele(cb, 0x4A3A86, 0.38));
        q.forme(&arrondi(-8.8, haut, 17.6, bas - 5.0 - haut, 6.5), hex(ca), hex(cb));
        reflet(&q, &poly(&[(-4.8, haut + 6.0), (-4.8, bas - 32.0)]), 3.4, voile(0xFFFFFF, 0.6));
        pois(&q, &[(-4.8, bas - 26.0, 1.7)], voile(0xFFFFFF, 0.6));
        semis(&q, [-64.0 + 1.5 * n, -18.0 - 1.1 * n].into_iter().flat_map(|y| {
            [(0.9f32, 3.9f32, voile(0x4A2A6A, 0.4)), (0.0, 3.6, hex(0xFFF6E0)), (0.0, 1.3, hex(0xB98A78))].map(|(d, r, c)| (ellipse(0.6, y + d, r, r, 0.0, 14), c, c))
        }));
    }
    // Les baguettes, couchées en travers ; au coup, un petit rond de son.
    for (x, y, bx, by, s, c, ca, cb) in [(-37.0f32, -46.0f32, -77.0f32, -101.0f32, -1.0f32, a, 0xFFE9A8u32, 0xF2B24Eu32), (35.0, -44.0, 72.0, -99.0, 1.0, b, 0xFFA5AE, 0xD9546E)] {
        if c.1 > 0.0 {
            let mut v = ellipse(x, y + 4.0, 24.0 - 8.0 * c.1, 15.0 - 5.0 * c.1, 0.0, 22);
            v.extend_from_within(0..2);
            p.ligne(&v, 2.6, voile(0xFFFBE8, 0.85 * c.1));
        }
        let q = p4.plie(vec2(bx, by), s * 0.34 * c.0, 1.0, 1.0);
        q.ligne(&poly(&[(x + 5.0, y + 9.0), (bx + 5.0, by + 9.0)]), 7.0, voile(0x4A2A6A, 0.16 * (1.0 - c.0)));
        barre(&q, vec2(bx, by), vec2(x, y), 5.0, 0xE9BC8C, 0xFFE8C4);
        q.forme(&ellipse(x, y, 11.5, 11.5, 0.0, 26), hex(ca), hex(cb));
        q.plein(&ellipse(x - 3.8, y - 4.2, 3.6, 2.6, -0.6, 12), voile(0xFFFFFF, 0.9), voile(0xFFFFFF, 0.9));
    }
}

/// Une poupée russe de hauteur `h`, le pied en (x, y). `c` : son foulard, sa robe, sa fleur ; `mine` : son visage.
#[allow(clippy::too_many_arguments)]
fn poupee(p: &Plume, x: f32, y: f32, h: f32, a: f32, c: [(u32, u32); 3], mine: u8, vie: Option<f32>) {
    let g = h / 130.0;
    let q = p.va(x, y).plie(Vec2::ZERO, a, 1.0, 1.0).echelle(g);
    let tour = lisse(&symetrie(&[(0.0, 1.0), (27.0, -1.0), (37.0, -9.0), (43.5, -28.0), (42.0, -50.0), (33.0, -67.0), (28.5, -77.0), (31.0, -90.0), (29.0, -108.0), (18.0, -124.0), (0.0, -130.0)]));
    let [(fa, fb), (ra, rb), (la, lb)] = c;
    q.forme(&tour, hex(ra), hex(rb));
    // Le demi-contour, pour que les bandes suivent le corps.
    let large = |y: f32| courbe(&[(27.0, -1.0), (37.0, -9.0), (43.5, -28.0), (42.0, -50.0), (33.0, -67.0), (28.5, -77.0), (31.0, -90.0), (29.0, -108.0), (18.0, -124.0), (4.0, -130.0)]).windows(2).find(|w| w[1].y <= y).map_or(4.0, |w| w[0].x + (w[1].x - w[0].x) * ((y - w[0].y) / (w[1].y - w[0].y)).clamp(0.0, 1.0));
    let bande = |y0: f32, y1: f32, b: f32, m: f32, ca: Color, cb: Color| {
        let l = |y: f32| -> Vec<Vec2> { let r = large(y) - m; (0..=16).map(|i| { let u = -1.0 + i as f32 / 8.0; vec2(r * u, y + b * (1.0 - u * u)) }).collect() };
        let n = 6;
        semis(&q, (0..n).map(|i| {
            let k = |i: usize| i as f32 / n as f32;
            let (a, b) = (l(y0 + (y1 - y0) * k(i)), l(y0 + (y1 - y0) * k(i + 1)));
            (a.into_iter().chain(b.into_iter().rev()).collect(), mix(ca, cb, k(i)), mix(ca, cb, k(i + 1)))
        }));
    };
    // Le foulard, le socle, la ceinture où elle s'ouvre.
    bande(-129.0, -74.0, 4.0, 1.0, hex(fa), hex(fb));
    bande(-13.0, -2.0, 4.0, 1.4, mele(fb, 0x4A3A86, 0.08), mele(fb, 0x4A3A86, 0.24));
    let perles: Vec<_> = (0..7).map(|k| { let u = -0.84 + 0.28 * k as f32; (u * (large(-10.0) - 2.0), -7.6 + 4.0 * (1.0 - u * u), 2.3) }).collect();
    pois(&q, &perles, hex(0xFFF3D0));
    // Le tablier crème, son feston, ses fleurs.
    let tablier = lisse_fine(&[(0.0, -13.0), (17.0, -17.0), (26.0, -31.0), (25.0, -48.0), (14.0, -60.0), (0.0, -63.0), (-14.0, -60.0), (-25.0, -48.0), (-26.0, -31.0), (-17.0, -17.0)]);
    semis(&q, tablier.iter().step_by(3).map(|v| (ellipse(v.x, v.y, 4.4, 4.4, 0.0, 10), mele(fa, 0xFFFFFF, 0.55), mele(fa, 0xFFFFFF, 0.45))));
    q.plein(&tablier, hex(0xFFFAEC), hex(0xF9E5CC));
    for s in [-1.0f32, 1.0] {
        reflet(&q, &courbe(&[(s * 1.0, -20.0), (s * 7.0, -26.0), (s * 14.0, -28.0)]), 2.6, hex(0x74B894));
        q.plein(&lisse(&[(s * 5.0, -25.0), (s * 9.0, -33.0), (s * 18.0, -34.0), (s * 14.0, -26.0)]), hex(0xA2D9AE), hex(0x68B48E));
    }
    match mine {
        0 => {
            fleur(&q, 0.0, -43.0, 13.5, -0.3, la, 0xFFE9A0);
            for (x, y) in [(-15.0, -47.0), (15.0, -47.0), (0.0, -23.0)] {
                fleur(&q, x, y, 5.0, 0.4, lb, 0xFFF3CC);
            }
        }
        1 => {
            q.ligne(&courbe(&[(0.0, -20.0), (1.0, -28.0), (0.0, -36.0)]), 2.8, hex(0x74B894));
            q.plein(&poly(&[(0.0, -32.0), (-8.0, -37.0), (-10.0, -54.0), (-5.0, -47.0), (0.0, -56.0), (5.0, -47.0), (10.0, -54.0), (8.0, -37.0)]), hex(la), hex(lb));
        }
        _ => {
            q.plein(&coeur(0.0, -42.0, 12.0), hex(la), hex(lb));
            pois(&q, &[(-16.0, -46.0, 2.6), (16.0, -46.0, 2.6)], hex(lb));
        }
    }
    // Le visage dans son foulard, ses cheveux, le nœud.
    q.trait_de(3.0 / g).forme(&ellipse(0.0, -97.0, 22.5, 22.0, 0.0, 34), hex(0xFFEAD6), hex(0xFBCFB4));
    let cheveux = [0x9C6656u32, 0xE2A25E, 0x6E4C64][mine as usize];
    for s in [-1.0f32, 1.0] {
        q.plein(&lisse(&[(s * 0.5, -117.0), (s * 13.0, -113.0), (s * 20.4, -101.0), (s * 19.0, -92.0), (s * 13.0, -104.0), (s * 4.0, -110.0)]), mele(cheveux, 0xFFFFFF, 0.14), hex(cheveux));
        q.plein(&ellipse(s * 13.0, -89.5, 4.4, 3.2, 0.0, 14), hex(0xF9A3A4), hex(0xF9A3A4));
        q.trait_de(3.0 / g).forme(&lisse(&[(s * 1.0, -73.0), (s * 9.0, -80.0), (s * 15.0, -77.0), (s * 14.0, -69.0), (s * 7.0, -67.0)]), mele(fa, 0xFFFFFF, 0.2), hex(fb));
    }
    q.trait_de(3.0 / g).forme(&ellipse(0.0, -73.0, 4.4, 4.4, 0.0, 14), mele(fa, 0xFFFFFF, 0.3), hex(fb));
    let e = 1.0 / g.powf(0.6);
    match mine {
        0 => for s in [-1.0f32, 1.0] {
            // Les yeux clos, et leurs cils.
            q.crayon(&courbe(&[(s * 4.6, -96.0), (s * 9.0, -99.6), (s * 13.4, -95.6)]), 2.6 * e);
            q.crayon(&poly(&[(s * 13.0, -96.4), (s * 16.0, -96.6)]), 1.8 * e);
        },
        _ => for (s, per) in [(-1.0f32, 4.1f32), (1.0, 4.1)] {
            oeil(&q, s * 8.4, -97.0, 3.1 * e, vie, per + mine as f32);
            q.crayon(&courbe(&[(s * 5.6, -104.6), (s * 9.4, -105.8), (s * 13.0, -103.4)]), 1.5 * e);
        },
    }
    if mine == 2 {
        q.plein(&ellipse(0.0, -87.4, 2.6, 3.0, 0.0, 14), hex(0xD9546E), hex(0xD9546E));
    } else {
        q.ligne(&courbe(&[(-4.6, -89.0), (0.0, -86.2), (4.6, -89.0)]), 2.6 * e, hex(0xD4506A));
    }
    // Des pois sur le foulard, un reflet, l'ombre du bord.
    pois(&q, &[(-19.0, -117.0, 2.0), (0.0, -124.0, 2.0), (19.0, -117.0, 2.0), (-26.4, -100.0, 2.0), (26.4, -100.0, 2.0), (-25.0, -84.0, 2.0), (25.0, -84.0, 2.0)], voile(0xFFF6DC, 0.9));
    let l = |a: f32, m0: f32, m1: f32, y0: f32, y1: f32| -> (Vec<Vec2>, Vec<Vec2>) { (0..=12).map(|i| { let k = i as f32 / 12.0; let y = y0 + (y1 - y0) * k; let e = (k * PI).sin().max(0.0).sqrt(); (vec2(a * (large(y) - m0), y), vec2(a * (large(y) - m0 - m1 * e), y)) }).unzip() };
    let (u, v) = l(-1.0, 5.0, 3.6, -58.0, -20.0);
    etoffe(&q, &u, &v, voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
    let (u, v) = l(1.0, 1.0, 9.0, -70.0, -3.0);
    etoffe(&q, &u, &v, voile(0x4A2A6A, 0.26), voile(0x4A2A6A, 0.0));
    cercle(&q, &tour, q.ep);
}

fn poupees(p: &Plume, vie: Option<f32>) {
    const CERISE: (u32, u32) = (0xFF97A2, 0xD94D69);
    const BLEU: (u32, u32) = (0xAAB9F8, 0x7280D8);
    const JAUNE: (u32, u32) = (0xFFE29A, 0xF0AE50);
    // Chacune se balance à son rythme.
    poupee(p, -48.0, -2.0, 134.0, 0.045 * onde(vie, 3.1, 0.0), [CERISE, JAUNE, (0xFF8C9C, 0x8A97EA)], 0, vie);
    poupee(p, 28.0, -1.0, 100.0, 0.06 * onde(vie, 2.5, 1.0), [BLEU, (0xF9B3C4, 0xDB6F92), CERISE], 1, vie);
    poupee(p, 79.0, 1.0, 70.0, 0.085 * onde(vie, 1.9, 2.1), [JAUNE, (0xA9E3D4, 0x62B8A8), CERISE], 2, vie);
}

fn lapin(p: &Plume, vie: Option<f32>) {
    let (clair, fonce) = (hex(0xFFEFE0), hex(0xEFC4B2));
    let rose = (hex(0xFBC0C6), hex(0xF09CAC));
    let couture = |q: &Plume, pts: &[Vec2]| {
        // Des points de fil, le long d'une ligne.
        semis(q, pts.windows(2).step_by(2).map(|w| (brin(w[0], w[1], 2.2), hex(0xC98F8C), hex(0xC98F8C))));
    };
    let s = onde(vie, 3.6, 0.0);
    let q = p.plie(Vec2::ZERO, 0.0, 1.0 - 0.006 * s, 1.0 + 0.012 * s);
    // Le pompon de la queue, derrière.
    q.forme(&bosses(40.0, -30.0, 17.0, 16.0, 7, 0.14, 0.4), hex(0xFFFDF8), hex(0xF3DDDD));
    // Le corps, le ventre plus clair, la couture du milieu.
    q.forme(&lisse(&symetrie(&[(0.0, -3.0), (30.0, -5.0), (46.0, -22.0), (44.0, -52.0), (32.0, -80.0), (18.0, -98.0), (0.0, -102.0)])), clair, fonce);
    q.plein(&lisse(&symetrie(&[(0.0, -9.0), (20.0, -12.0), (29.0, -32.0), (24.0, -58.0), (12.0, -76.0), (0.0, -80.0)])), hex(0xFFFBF2), hex(0xFDE6D6));
    couture(&q, &courbe(&[(0.0, -80.0), (0.5, -70.0), (0.0, -62.0)]));
    couture(&q, &courbe(&[(0.0, -28.0), (0.5, -18.0), (0.0, -8.0)]));
    let b = 1.0 + 0.07 * onde(vie, 1.3, 0.0);
    let c = q.plie(vec2(0.0, -45.0), 0.0, b, b);
    c.trait_de(3.2).forme(&coeur(0.0, -45.0, 16.0), hex(0xFF98A4), hex(0xDB4E6B));
    reflet(&c, &courbe(&[(-10.0, -46.0), (-10.0, -52.0), (-6.0, -55.0)]), 3.4, voile(0xFFFFFF, 0.8));
    // Les bras, posés sur les genoux.
    for (m, d) in [(-1.0f32, 0.0f32), (1.0, 1.4)] {
        let r = q.plie(vec2(m * 27.0, -84.0), m * 0.05 * onde(vie, 3.6, d), 1.0, 1.0);
        membre(&r, &courbe(&[(m * 27.0, -82.0), (m * 40.0, -66.0), (m * 43.0, -48.0)]), |k| 22.0 + 4.0 * k, hex(0xFDE5D6), hex(0xF6D2C2));
        couture(&r, &courbe(&[(m * 33.0, -47.0), (m * 42.0, -43.0), (m * 51.0, -50.0)]));
    }
    // Les pieds, semelles vers nous.
    for (m, a) in [(-1.0f32, -0.16f32), (1.0, 0.2)] {
        let r = q.plie(vec2(m * 40.0, -8.0), a + m * 0.05 * onde(vie, 2.8, m), 1.0, 1.0);
        r.forme(&ellipse(m * 42.0, -22.0, 23.0, 25.0, 0.0, 34), clair, fonce);
        r.plein(&ellipse(m * 42.0, -16.0, 11.5, 11.0, 0.0, 22), rose.0, rose.1);
        semis(&r, [-11.0f32, 0.0, 11.0].map(|d| (ellipse(m * 42.0 + d, -34.0 + d.abs() * 0.28, 4.2, 4.8, 0.0, 14), rose.0, rose.1)));
        reflet(&r, &courbe(&[(m * 42.0 - 18.0, -20.0), (m * 42.0 - 15.0, -34.0), (m * 42.0 - 8.0, -41.0)]), 3.4, voile(0xFFFFFF, 0.8));
    }
    // La tête : elle penche, et les oreilles avec.
    let h = q.plie(vec2(0.0, -98.0), -0.075 + 0.05 * onde(vie, 5.2, 0.0), 1.0, 1.0);
    let g = h.plie(vec2(-20.0, -158.0), 0.06 * onde(vie, 3.0, 0.5) - 0.08 * geste(vie, 4.7, 0.5, 0.0), 1.0, 1.0);
    let dresse = courbe(&[(-17.0, -154.0), (-25.0, -176.0), (-29.0, -196.0), (-29.0, -209.0)]);
    membre(&g, &dresse, |k| 22.0 + 7.0 * (k * PI).sin() - 1.0 * k, fonce, clair);
    reflet(&g, &courbe(&[(-19.0, -160.0), (-26.0, -182.0), (-29.0, -207.0)]), 13.5, rose.0);
    // L'autre oreille est pliée ; de temps en temps, elle se lève.
    let k = vie.map_or(0.0, |t| { let u = (t / 6.4).fract() * 6.4; let v = ((u - 0.6) / 0.7).clamp(0.0, 1.0) * ((3.4 - u) / 0.9).clamp(0.0, 1.0); v * v * (3.0 - 2.0 * v) });
    let pli = vec2(33.0, -184.0);
    let o = h.plie(vec2(20.0, -158.0), 0.05 * onde(vie, 3.0, 1.9) - 0.12 * k, 1.0, 1.0);
    let bout = |o: &Plume| o.va(pli.x, pli.y).plie(Vec2::ZERO, 0.8 - 2.2 * k, 1.0, 1.0);
    soude(&o, |o| {
        membre(o, &courbe(&[(17.0, -152.0), (26.0, -170.0), (pli.x, pli.y)]), |k| 24.0 + 1.0 * k, fonce, mix(fonce, clair, 0.6));
        bout(o).forme(&lisse(&[(-8.0, -9.0), (4.0, -14.0), (20.0, -14.5), (34.0, -9.0), (40.0, 1.0), (34.0, 10.0), (20.0, 14.0), (4.0, 13.0), (-9.0, 8.0)]), clair, mix(fonce, clair, 0.5));
    });
    bout(&o).plein(&lisse(&[(4.0, -6.5), (18.0, -8.4), (29.0, -5.0), (33.0, 1.0), (28.0, 6.0), (17.0, 8.0), (4.0, 6.5), (1.0, 0.0)]), rose.0, rose.1);
    if k < 0.5 {
        o.crayon(&courbe(&[(pli.x - 9.0, pli.y + 6.0), (pli.x - 1.0, pli.y + 1.0), (pli.x + 4.0, pli.y - 9.0)]), 2.6 * (1.0 - 2.0 * k));
    }
    h.forme(&lisse(&symetrie(&[(0.0, -93.0), (24.0, -96.0), (43.0, -110.0), (47.0, -130.0), (36.0, -152.0), (18.0, -163.0), (0.0, -165.0)])), hex(0xFFF3E8), hex(0xF6D3C2));
    couture(&h, &courbe(&[(0.0, -164.0), (0.6, -152.0), (0.0, -141.0)]));
    reflet(&h, &courbe(&[(-37.0, -128.0), (-32.0, -145.0), (-18.0, -156.0)]), 5.0, voile(0xFFFFFF, 0.9));
    // Une pièce cousue sur le front.
    let r = h.plie(vec2(27.0, -146.0), 0.5, 1.0, 1.0);
    r.plein(&arrondi(19.0, -152.0, 16.0, 13.0, 3.0), hex(0xAEBBF7), hex(0x8896E4));
    for (a, b, c, d) in [(22.0, -154.0, 22.0, -149.5), (31.0, -154.0, 31.0, -149.5), (22.0, -141.5, 22.0, -137.0), (31.0, -141.5, 31.0, -137.0)] {
        r.crayon(&poly(&[(a, b), (c, d)]), 1.8);
    }
    // Un bouton pour œil, l'autre brodé ; le museau blanc, le nez, les joues.
    h.plein(&ellipse(0.0, -112.0, 21.0, 14.5, 0.0, 26), hex(0xFFFEFA), hex(0xFFF1E8));
    h.trait_de(3.0).forme(&ellipse(-20.0, -129.0, 9.0, 9.0, 0.0, 24), hex(0x9DACF6), hex(0x6170CC));
    cercle(&h, &ellipse(-20.0, -129.0, 5.8, 5.8, 0.0, 20), 1.4);
    h.crayon(&poly(&[(-22.4, -131.4), (-17.6, -126.6)]), 1.8);
    h.crayon(&poly(&[(-17.6, -131.4), (-22.4, -126.6)]), 1.8);
    h.rond(-23.6, -133.4, 1.9, voile(0xFFFFFF, 0.9));
    oeil(&h, 20.0, -129.0, 6.4, vie, 4.6);
    for m in [-1.0f32, 1.0] {
        h.plein(&ellipse(m * 32.0, -114.0, 7.4, 5.0, 0.0, 16), voile(0xF99AA8, 0.8), voile(0xF99AA8, 0.8));
    }
    h.trait_de(2.6).forme(&lisse(&[(-6.4, -119.0), (0.0, -121.0), (6.4, -119.0), (0.0, -112.0)]), hex(0xF98FA0), hex(0xE2607C));
    h.crayon(&courbe(&[(-9.0, -106.5), (-4.5, -103.6), (0.0, -108.0), (4.5, -103.6), (9.0, -106.5)]), 2.8);
    h.crayon(&poly(&[(0.0, -112.0), (0.0, -108.0)]), 2.6);
    // Le nœud, à son cou.
    let v = q.plie(vec2(0.0, -90.0), 0.05 * onde(vie, 2.6, 0.0), 1.0, 1.0).trait_de(3.4);
    for m in [-1.0f32, 1.0] {
        v.forme(&lisse(&[(m * 3.0, -90.0), (m * 14.0, -100.0), (m * 26.0, -98.0), (m * 27.0, -86.0), (m * 20.0, -79.0), (m * 9.0, -82.0)]), hex(0xFFE9A8), hex(0xF2B558));
        reflet(&v, &courbe(&[(m * 8.0, -90.0), (m * 15.0, -92.0), (m * 21.0, -91.0)]), 2.4, voile(0xD08A3E, 0.6));
    }
    v.forme(&arrondi(-6.0, -97.0, 12.0, 14.0, 5.0), hex(0xFFF0C0), hex(0xF6C268));
}

fn diable(p: &Plume, vie: Option<f32>) {
    let p3 = p.trait_de(3.6);
    // Il rebondit sur son ressort : `s` descend, `v` penche.
    let s = vie.map_or(0.0, |t| 9.0 - 9.0 * (t * TAU / 1.5).cos());
    let v = 0.06 * onde(vie, 3.0, 0.0);
    // Le couvercle ouvert, sur le côté.
    p.forme(&emousse(&[(-49.0, -82.0), (-31.0, -96.0), (-47.0, -150.0), (-68.0, -138.0)], 4.0), hex(0xFFF2CE), hex(0xF1C886));
    p.va(-48.6, -116.0).plie(Vec2::ZERO, -0.32, 0.62, 1.0).plein(&etoile(0.0, 0.0, 13.0, 0.5, 5, 0.0), hex(0xFFA0A8), hex(0xE2607A));
    // Le ressort : des anneaux, l'arrière puis l'avant.
    let axe = |k: f32| vec2(4.0 + 58.0 * v * k * k, -84.0 - (58.0 - s) * k);
    let spire = |k: f32, a0: f32, a1: f32| -> Vec<Vec2> { (0..=10).map(|i| { let a = a0 + (a1 - a0) * i as f32 / 10.0; axe(k + 0.1 * a / PI) + vec2(17.0 * a.cos(), 5.0 * a.sin()) }).collect() };
    for n in 0..5 {
        membre(&p3, &spire(n as f32 / 5.0, -PI, 0.0), |_| 8.6, hex(0x8E97C4), hex(0x7A83B4));
    }
    for n in 0..5 {
        membre(&p3, &spire(n as f32 / 5.0, 0.0, PI), |_| 8.6, hex(0xC2CAE8), hex(0xF3F5FE));
    }
    // La boîte : son dessus sombre se devine, puis la face et le côté.
    soude(p, |p| {
        p.forme(&emousse(&[(37.0, 0.0), (56.0, -14.0), (56.0, -97.0), (37.0, -84.0)], 4.0), hex(0x7F8DE0), hex(0x5F69BE));
        p.forme(&arrondi(-49.0, -84.0, 86.0, 84.0, 5.0), hex(0xB1BEFA), hex(0x7C89DE));
    });
    p.crayon(&poly(&[(37.0, -1.0), (37.0, -84.0)]), 3.0);
    p.plein(&poly(&[(41.0, -13.0), (52.0, -21.0), (52.0, -84.0), (41.0, -76.0)]), hex(0xF3C070), hex(0xCF8E50));
    p.plein(&poly(&[(43.4, -19.0), (49.8, -23.6), (49.8, -78.0), (43.4, -73.4)]), hex(0xDE6A80), hex(0xB9476A));
    p.plein(&arrondi(-42.0, -77.0, 72.0, 70.0, 6.0), hex(0xFFE7A8), hex(0xF1B45C));
    p.plein(&arrondi(-37.0, -72.0, 62.0, 60.0, 5.0), hex(0xFF9CA6), hex(0xDC5470));
    let los = |x: f32, y: f32, a: f32, b: f32| poly(&[(x, y - b), (x + a, y), (x, y + b), (x - a, y)]);
    semis(p, [(-37.0, -72.0), (25.0, -72.0), (25.0, -12.0), (-37.0, -12.0)].map(|(x, y)| (los(x, y, 5.6, 5.6), hex(0xFFF9EC), hex(0xFFF9EC))));
    p3.forme(&los(-6.0, -42.0, 24.0, 25.0), hex(0xFFF9EA), hex(0xF6E0C4));
    p.plein(&etoile(-6.0, -41.0, 15.0, 0.5, 5, 0.0), hex(0xFFDF8E), hex(0xF2AE4C));
    reflet(p, &poly(&[(-45.4, -78.0), (-45.4, -10.0)]), 3.0, voile(0xFFFFFF, 0.8));
    p3.forme(&arrondi(-53.0, -90.0, 94.0, 11.0, 4.0), hex(0xFFEBB2), hex(0xF0B65E));
    p3.forme(&emousse(&[(41.0, -79.0), (60.0, -92.0), (60.0, -103.0), (41.0, -90.0)], 3.0), hex(0xF3C070), hex(0xD69650));
    // La manivelle tourne.
    let a = vie.map_or(0.9, |t| 0.9 + t * 2.6);
    let (m, b) = (vec2(46.0, -46.0), vec2(54.0, -48.0));
    let bout = b + vec2(4.0 * a.cos() + 1.0, 19.0 * a.sin());
    p3.forme(&ellipse(m.x, m.y, 6.0, 8.0, 0.0, 18), hex(0xFFEBB2), hex(0xE9AC58));
    barre(&p3, m, b, 4.0, 0xE9DDF4, 0xC4B8E0);
    barre(&p3, b, bout, 4.0, 0xF3ECFA, 0xD0C6EA);
    barre(&p3, bout, bout + vec2(7.0, -1.0), 8.0, 0xFF9CA6, 0xDC5470);
    // Le clown.
    let q = p.va(axe(1.0).x, s).plie(vec2(0.0, -142.0), v * 1.6, 1.0, 1.0);
    // Les bras ouverts, leurs gants blancs.
    for (m, d) in [(-1.0f32, 0.0f32), (1.0, 1.3)] {
        let r = q.plie(vec2(m * 12.0, -138.0), m * 0.16 * onde(vie, 1.5, d), 1.0, 1.0);
        membre(&r, &courbe(&[(m * 8.0, -134.0), (m * 26.0, -132.0), (m * 38.0, -144.0)]), |k| 13.0 + 3.0 * k, hex(0x9AA8F2), hex(0xB4C0FA));
        r.trait_de(3.4).forme(&bosses(m * 43.0, -151.0, 9.4, 9.0, 5, 0.12, 0.6), hex(0xFFFFFF), hex(0xE6DEF2));
    }
    // Le bonnet à deux cornes, et leurs grelots.
    for (m, ca, cb, d) in [(-1.0f32, 0xAAB9F8u32, 0x7280D8u32, 0.0f32), (1.0, 0xFFE29A, 0xF0AE50, 0.8)] {
        let w = 5.0 * onde(vie, 1.5, d);
        let c = courbe(&[(m * 9.0, -190.0), (m * 22.0, -213.0), (m * 40.0, -216.0 + w * 0.6), (m * 49.0, -199.0 + w)]);
        membre(&q, &c, |k| 33.0 - 23.0 * k, hex(cb), hex(ca));
        q.trait_de(3.2).forme(&ellipse(m * 50.0, -193.0 + w, 6.6, 6.6, 0.0, 18), hex(0xFFF0BE), hex(0xE8AE54));
        q.crayon(&poly(&[(m * 50.0, -191.6 + w), (m * 50.0, -188.6 + w)]), 1.6);
        q.rond(m * 50.0, -192.4 + w, 1.7, q.encre);
        q.rond(m * 50.0 - 2.4, -196.0 + w, 1.5, voile(0xFFFFFF, 0.9));
    }
    for m in [-1.0f32, 1.0] {
        q.trait_de(3.6).forme(&bosses(m * 24.0, -167.0, 11.0, 11.5, 6, 0.16, 0.5), hex(0xFFBE84), hex(0xEC8A52));
    }
    // La collerette, à godets.
    let n = 9;
    for k in 0..n {
        let u = -1.0 + 2.0 * k as f32 / (n - 1) as f32;
        let (x, y) = (27.0 * u, -138.0 - 4.0 * u * u);
        let c = if k % 2 == 0 { (0xFFFDF4u32, 0xEFDDEAu32) } else { (0xFFE29A, 0xF2B75E) };
        q.trait_de(3.0).forme(&lisse(&[(x * 0.62, y - 7.0), (x + 6.4, y + 3.0), (x + 4.4, y + 9.0), (x - 4.4, y + 9.0), (x - 6.4, y + 3.0)]), hex(c.0), hex(c.1));
    }
    q.forme(&ellipse(0.0, -168.0, 25.5, 24.5, 0.0, 36), hex(0xFFF1E2), hex(0xFBD6BE));
    q.trait_de(3.6).forme(&lisse(&[(-26.0, -176.0), (-22.0, -190.0), (0.0, -198.0), (22.0, -190.0), (26.0, -176.0), (13.0, -181.0), (0.0, -182.5), (-13.0, -181.0)]), hex(0xFF9CA6), hex(0xDC5470));
    pois(&q, &[(-15.0, -185.3, 2.4), (0.0, -188.6, 2.4), (15.0, -185.3, 2.4)], hex(0xFFF3CC));
    yeux(&q, 0.0, -170.0, 9.6, 3.5, vie, 3.9);
    for m in [-1.0f32, 1.0] {
        q.plein(&ellipse(m * 16.0, -161.4, 5.4, 4.2, 0.0, 16), hex(0xF99AA4), hex(0xF99AA4));
    }
    q.ligne(&courbe(&[(-9.4, -157.6), (0.0, -151.6), (9.4, -157.6)]), 3.0, hex(0xCF4664));
    q.trait_de(2.8).forme(&ellipse(0.0, -163.6, 5.0, 4.8, 0.0, 18), hex(0xFF8E98), hex(0xDA4A64));
    q.rond(-1.6, -165.4, 1.4, voile(0xFFFFFF, 0.9));
}

fn marionnette(p: &Plume, vie: Option<f32>) {
    let o = |per: f32, ph: f32| onde(vie, per, ph);
    // Tout pend à la croix : elle penche, le pantin se balance et danse.
    let haut = vec2(0.0, -276.0);
    let c = p.plie(haut, 0.05 * o(3.2, 0.0), 1.0, 1.0);
    let (penche, saut) = (0.035 * o(3.2, 0.7), 3.0 * o(1.6, 0.0));
    let q = p.plie(haut, penche, 1.0, 1.0).va(0.0, saut);
    let sur_p = |v: Vec2| autour(v + vec2(0.0, saut), haut, penche);
    let sur_c = |x: f32, y: f32| autour(vec2(x, y), haut, 0.05 * o(3.2, 0.0));
    let (mg, md) = (vec2(-54.0 + 4.0 * o(1.6, 0.4), -144.0 + 13.0 * o(1.6, 1.0)), vec2(57.0, -122.0 - 15.0 * o(1.6, 2.2)));
    let (cg, cd) = (vec2(-42.0, -116.0 + 5.0 * o(1.6, 1.0)), vec2(41.0, -106.0 - 6.0 * o(1.6, 2.2)));
    let (gg, gd) = (vec2(-16.0 - 6.0 * o(1.6, 0.3).max(0.0), -44.0 - 7.0 * o(1.6, 0.3).max(0.0)), vec2(27.0, -54.0 + 6.0 * o(1.6, 0.3)));
    let (pg, pd) = (vec2(-15.0 - 9.0 * o(1.6, 0.0).max(0.0), -13.0 - 10.0 * o(1.6, 0.3).max(0.0)), vec2(24.0 + 5.0 * o(1.6, 2.0), -25.0 + 9.0 * o(1.6, 0.3)));
    // Les fils : ceux des mains comptent dans la silhouette, les autres restent fins.
    for (a, b) in [(sur_c(-41.0, -247.0), gg), (sur_c(41.0, -253.0), gd), (sur_c(-7.0, -250.0), vec2(-19.0, -182.0)), (sur_c(7.0, -250.0), vec2(19.0, -182.0))] {
        p.ligne(&[a, sur_p(b)], 3.8, p.encre);
        p.ligne(&[a, sur_p(b)], 1.5, hex(0xFFF9EC));
    }
    for (a, b) in [(sur_c(-59.0, -246.0), mg), (sur_c(59.0, -254.0), md)] {
        p.trait_de(1.3).tige(&[a, sur_p(b)], 1.5, hex(0xFFF9EC));
    }
    // La croix de bois, son anneau passé à la tringle.
    let c4 = c.trait_de(4.0);
    let anneau: Vec<Vec2> = (0..=20).map(|i| haut + Vec2::from_angle(i as f32 / 20.0 * TAU) * 8.4).collect();
    c.trait_de(2.8).tige(&anneau, 3.0, hex(0xFFE6A8));
    barre(&c4, vec2(-17.0, -262.0), vec2(18.0, -239.0), 9.0, 0xD99F70, 0xF0C294);
    barre(&c4, vec2(-61.0, -246.0), vec2(61.0, -254.0), 10.0, 0xF6CD9A, 0xE2AC7A);
    reflet(&c, &poly(&[(-60.0, -248.6), (54.0, -256.2)]), 2.6, voile(0xFFF6DE, 0.85));
    c.trait_de(2.4).forme(&ellipse(0.0, -250.0, 4.2, 4.2, 0.0, 14), hex(0xFF9CA6), hex(0xDC5470));
    // Les membres : du bois tourné, des boules aux jointures.
    let q4 = q.trait_de(3.8);
    let bois = |a: Vec2, b: Vec2, e: f32| {
        barre(&q4, a, b, e, 0xFFDDB2, 0xE9AE7E);
        let d = (b - a).normalize_or_zero();
        let n = vec2(-d.y, d.x) * e * 0.26;
        reflet(&q, &[a + n + d * 3.0, b + n - d * 3.0], 2.0, voile(0xFFFBEC, 0.7));
    };
    let boule = |v: Vec2, r: f32| q.trait_de(3.0).forme(&ellipse(v.x, v.y, r, r, 0.0, 16), hex(0xFFE9C6), hex(0xE2A878));
    for (h, g, a, m) in [(vec2(-10.0, -74.0), gg, pg, -1.0f32), (vec2(11.0, -74.0), gd, pd, 1.0)] {
        bois(g, a, 8.0);
        // La culotte jaune s'arrête au genou.
        membre(&q4, &[h, h.lerp(g, 0.86)], |k| 19.0 - 2.0 * k, hex(0xFFDF94), hex(0xF4BC5C));
        boule(g, 5.4);
        // Le soulier, son lacet.
        let s = q4.va(a.x, a.y).plie(Vec2::ZERO, m * 0.1, m, 1.0);
        s.forme(&lisse(&[(-7.0, 11.0), (-8.0, 0.0), (0.0, -5.0), (7.0, -1.0), (17.0, 3.0), (20.0, 11.0), (6.0, 12.6)]), hex(0xFF98A4), hex(0xD34C68));
        s.ligne(&poly(&[(-5.0, 10.6), (17.0, 10.6)]), 2.4, hex(0xFFF0DA));
        s.rond(6.0, 3.4, 1.8, hex(0xFFF6E4));
    }
    for (e, c, m, s) in [(vec2(-19.0, -122.0), cg, mg, -1.0f32), (vec2(19.0, -122.0), cd, md, 1.0)] {
        bois(c, m, 7.6);
        membre(&q4, &[e, e.lerp(c, 0.84)], |_| 16.0, hex(0xFFF6E6), hex(0xF6D9CC));
        let d = (c - e).normalize_or_zero();
        for k in [0.24f32, 0.56] {
            let v = e.lerp(c, k);
            q.ligne(&[v + vec2(-d.y, d.x) * 5.6, v - vec2(-d.y, d.x) * 5.6], 3.4, hex(0xF08A9A));
        }
        boule(c, 5.0);
        // La main : une paume et son pouce.
        let w = (m - c).normalize_or_zero();
        barre(&q.trait_de(3.0), m, m + vec2(-w.y, w.x) * (s * -8.5), 3.6, 0xFFE3C0, 0xF1BC90);
        q4.forme(&ellipse(m.x + w.x * 3.0, m.y + w.y * 3.0, 7.6, 7.6, 0.0, 20), hex(0xFFE9C8), hex(0xEDB488));
    }
    // Le torse : un maillot rayé, une salopette, sa pièce, ses boutons.
    q.forme(&lisse(&symetrie(&[(0.0, -66.0), (17.0, -68.0), (21.0, -82.0), (19.0, -104.0), (21.0, -124.0), (12.0, -132.0), (0.0, -133.0)])), hex(0xFFF9EC), hex(0xF9E2D4));
    for y in [-126.0f32, -117.0] {
        q.ligne(&courbe(&[(-18.0, y), (0.0, y + 2.4), (18.0, y)]), 3.8, hex(0xF08A9A));
    }
    q.trait_de(3.0).forme(&lisse(&[(-13.0, -110.0), (13.0, -110.0), (18.0, -92.0), (20.0, -76.0), (14.0, -66.0), (0.0, -65.0), (-14.0, -66.0), (-20.0, -76.0), (-18.0, -92.0)]), hex(0xFFE7A4), hex(0xF2B858));
    for m in [-1.0f32, 1.0] {
        q.trait_de(2.6).tige(&courbe(&[(m * 11.0, -106.0), (m * 14.0, -118.0), (m * 13.0, -128.0)]), 3.4, hex(0xFFDF94));
        q.trait_de(2.0).forme(&ellipse(m * 11.0, -105.0, 3.2, 3.2, 0.0, 12), hex(0xB6C2FA), hex(0x7F8CE0));
    }
    q.trait_de(2.2).forme(&arrondi(-8.0, -95.0, 16.0, 14.0, 4.0), hex(0xB3C0FA), hex(0x8491E4));
    for (a, b) in [((-10.0, -92.0), (-6.0, -92.0)), ((-10.0, -85.0), (-6.0, -85.0)), ((6.0, -92.0), (10.0, -92.0)), ((6.0, -85.0), (10.0, -85.0))] {
        q.crayon(&poly(&[a, b]), 1.7);
    }
    // La tête : des brins de laine, un visage peint, la mâchoire articulée.
    let h = q.plie(vec2(0.0, -134.0), 0.06 * o(3.2, 1.6), 1.0, 1.0);
    for m in [-1.0f32, 1.0] {
        for (x, y, r) in [(25.0f32, -168.0f32, 8.0f32), (27.0, -157.0, 7.6), (24.0, -147.0, 6.6)] {
            h.trait_de(3.4).forme(&ellipse(m * x, y, r, r, 0.0, 18), hex(0xD98F62), hex(0xB0654C));
        }
    }
    h.forme(&lisse(&symetrie(&[(0.0, -132.0), (16.0, -135.0), (25.0, -148.0), (25.0, -164.0), (15.0, -180.0), (0.0, -183.0)])), hex(0xFFEBD0), hex(0xF1BC94));
    for m in [-1.0f32, 1.0] {
        h.plein(&ellipse(m * 15.0, -149.0, 5.2, 5.2, 0.0, 18), hex(0xF68C98), hex(0xF68C98));
        h.crayon(&poly(&[(m * 8.0, -146.0), (m * 7.2, -134.6)]), 1.9);
        h.crayon(&courbe(&[(m * 5.0, -167.0), (m * 9.6, -169.0), (m * 14.0, -166.4)]), 1.8);
    }
    yeux(&h, 0.0, -158.0, 9.4, 3.4, vie, 4.3);
    h.crayon(&courbe(&[(-8.0, -146.4), (0.0, -141.6), (8.0, -146.4)]), 2.6);
    h.trait_de(2.6).forme(&ellipse(0.0, -152.0, 4.2, 4.0, 0.0, 16), hex(0xFF9AA4), hex(0xDE5870));
    // Le bonnet, son revers, son pompon.
    h.forme(&lisse(&symetrie(&[(0.0, -170.0), (26.0, -170.0), (24.0, -186.0), (13.0, -198.0), (0.0, -201.0)])), hex(0xB9C5FC), hex(0x7F8CE0));
    for m in [-1.0f32, 0.0, 1.0] {
        reflet(&h, &courbe(&[(m * 14.0, -178.0), (m * 13.0, -188.0), (m * 6.0, -198.0)]), 3.6, voile(0xFFF3D0, 0.75));
    }
    h.trait_de(3.8).forme(&arrondi(-28.0, -179.0, 56.0, 12.0, 6.0), hex(0xFFFAF0), hex(0xEBDCEC));
    for k in 0..6 {
        h.ligne(&poly(&[(-20.0 + 8.0 * k as f32, -176.0), (-20.0 + 8.0 * k as f32, -170.4)]), 1.6, hex(0xC9B9DC));
    }
    h.trait_de(3.6).forme(&bosses(0.0, -204.0, 8.6, 8.2, 6, 0.14, 0.4), hex(0xFFA2AC), hex(0xDE5870));
}

fn cheval(p: &Plume, vie: Option<f32>) {
    // Il roule sur ses patins : il tourne autour de leur centre, qui avance avec lui.
    const R: f32 = 380.0;
    let a = 0.05 * onde(vie, 3.4, 0.0);
    let q = p.va(R * a, 0.0).plie(vec2(0.0, -R), a, 1.0, 1.0);
    let (blanc, gris) = (hex(0xFFFDF8), hex(0xE2D6EE));
    let p4 = q.trait_de(4.0);
    let patin = [(-134.0f32, -46.0f32), (-126.0, -34.0), (-104.0, -22.0), (-60.0, -11.0), (0.0, -7.0), (60.0, -11.0), (104.0, -22.0), (126.0, -34.0), (134.0, -46.0)];
    // Le patin du fond, les barreaux, les jambes du fond.
    membre(&p4, &courbe(&patin.map(|(x, y)| (x * 0.94 + 6.0, y - 13.0))), |_| 13.0, hex(0xD99A54), hex(0xD99A54));
    for (x, y) in [(-92.0, -20.0), (0.0, -10.0), (92.0, -20.0)] {
        barre(&p4, vec2(x, y), vec2(x + 5.0, y - 13.0), 7.0, 0xE9B072, 0xC98C54);
    }
    for (pts, l) in [([(-42.0f32, -104.0f32), (-46.0, -76.0), (-42.0, -52.0), (-46.0, -26.0)], 26.0f32), ([(44.0, -106.0), (52.0, -78.0), (52.0, -54.0), (60.0, -28.0)], 25.0)] {
        membre(&q, &courbe(&pts), |k| l - 9.0 * k, hex(0xD5C8E6), hex(0xC6B8DE));
        q.va(pts[3].0, pts[3].1 - 2.0).trait_de(4.0).forme(&emousse(&[(-9.0, -7.0), (9.0, -7.0), (11.5, 8.0), (-11.5, 8.0)], 3.0), hex(0x8570B2), hex(0x5F4F92));
    }
    // La queue de laine, qui balance.
    let w = q.plie(vec2(-76.0, -140.0), 0.1 * onde(vie, 3.4, -0.9), 1.0, 1.0);
    let laine = |w: &Plume, pts: &[(f32, f32, f32)]| {
        soude(w, |w| for &(x, y, r) in pts {
            w.forme(&bosses(x, y, r, r, 6, 0.1, x), hex(0xFFEBB0), hex(0xF2B85E));
        });
        for &(x, y, r) in pts {
            // Une boucle dans chaque flocon.
            let v: Vec<Vec2> = (0..14).map(|i| { let g = i as f32 * 0.42 + x; vec2(x, y) + Vec2::from_angle(g) * (r * 0.62 * (1.0 - i as f32 / 17.0)) }).collect();
            w.ligne(&v, 2.0, hex(0xD9943F));
        }
    };
    laine(&w, &[(-82.0, -146.0, 11.0), (-97.0, -145.0, 13.5), (-110.0, -132.0, 15.5), (-116.0, -112.0, 15.0), (-116.0, -93.0, 12.0), (-111.0, -78.0, 8.5)]);
    // Le patin de devant, ses losanges peints.
    let rail = courbe(&patin);
    membre(&q, &rail, |_| 17.0, hex(0xFFDF94), hex(0xF6BE62));
    reflet(&q, &rail[4..rail.len() - 4].iter().map(|v| *v + vec2(0.0, -3.4)).collect::<Vec<_>>(), 2.6, voile(0xFFFBE8, 0.85));
    semis(&q, (1..8).map(|k| {
        let v = rail[6 * k];
        (poly(&[(v.x - 5.0, v.y + 1.0), (v.x, v.y - 3.0), (v.x + 5.0, v.y + 1.0), (v.x, v.y + 5.0)]), hex(0xE9607A), hex(0xE9607A))
    }));
    // Le corps, l'encolure, la tête, les deux jambes de devant : une seule silhouette.
    let (ja, jb) = ([(-54.0f32, -120.0f32), (-68.0, -88.0), (-72.0, -58.0), (-86.0, -30.0)], [(56.0f32, -122.0f32), (68.0, -86.0), (74.0, -58.0), (88.0, -32.0)]);
    let tete = lisse(&[(66.0, -206.0), (68.0, -230.0), (80.0, -243.0), (96.0, -240.0), (112.0, -226.0), (127.0, -211.0), (137.0, -197.0), (135.0, -183.0), (122.0, -177.0), (106.0, -182.0), (92.0, -187.0), (78.0, -190.0)]);
    let corps = lisse(&[(-83.0, -128.0), (-76.0, -150.0), (-48.0, -164.0), (-10.0, -158.0), (30.0, -160.0), (66.0, -154.0), (82.0, -134.0), (81.0, -108.0), (40.0, -93.0), (-8.0, -90.0), (-52.0, -95.0), (-80.0, -106.0)]);
    let cou = courbe(&[(46.0, -126.0), (60.0, -156.0), (70.0, -186.0), (80.0, -214.0)]);
    soude(&q, |q| {
        membre(q, &courbe(&ja), |k| 42.0 - 25.0 * k.powf(0.7), mix(blanc, gris, 0.5), gris);
        membre(q, &courbe(&jb), |k| 41.0 - 24.0 * k.powf(0.7), mix(blanc, gris, 0.5), gris);
        q.forme(&corps, blanc, gris);
        membre(q, &cou, |k| 66.0 - 26.0 * k, mix(blanc, gris, 0.45), blanc);
        // L'oreille.
        q.forme(&lisse(&[(67.0, -236.0), (68.0, -256.0), (79.0, -274.0), (89.0, -257.0), (90.0, -238.0)]), blanc, gris);
        q.forme(&tete, blanc, mix(blanc, gris, 0.7));
    });
    q.plein(&lisse(&[(73.0, -240.0), (74.0, -255.0), (79.0, -265.0), (84.4, -255.0), (85.0, -241.0)]), hex(0xFBC0CC), hex(0xF3A3B6));
    // Les plis des cuisses, les pommelures, les sabots.
    reflet(&q, &courbe(&[(-36.0, -96.0), (-34.0, -112.0), (-42.0, -128.0)]), 3.0, voile(0x9C8AC4, 0.7));
    reflet(&q, &courbe(&[(40.0, -96.0), (36.0, -112.0), (42.0, -128.0)]), 3.0, voile(0x9C8AC4, 0.7));
    let taches = [(-60.0, -140.0, 6.0), (-46.0, -148.0, 4.4), (-64.0, -122.0, 5.0), (-50.0, -130.0, 5.4), (-58.0, -106.0, 4.4), (56.0, -132.0, 5.4), (66.0, -120.0, 4.4), (54.0, -114.0, 4.0), (62.0, -146.0, 3.8), (-70.0, -92.0, 3.6)];
    semis(&q, taches.map(|(x, y, r)| (ellipse(x, y, r * 1.15, r, 0.3, 14), voile(0xBFB0DE, 0.6), voile(0xBFB0DE, 0.6))));
    for (x, y, a) in [(-86.0f32, -28.0f32, 0.16f32), (88.0, -30.0, -0.16)] {
        q.va(x, y).plie(Vec2::ZERO, a, 1.0, 1.0).trait_de(4.0).forme(&emousse(&[(-10.0, -7.0), (10.0, -7.0), (13.0, 9.0), (-13.0, 9.0)], 3.0), hex(0x9B86C4), hex(0x6B5A9C));
    }
    // Le tapis de selle, ses pompons ; la sangle ; la selle.
    q.trait_de(3.8).forme(&lisse(&[(-41.0, -160.0), (-20.0, -156.0), (10.0, -156.0), (32.0, -160.0), (38.0, -140.0), (38.0, -116.0), (18.0, -109.0), (-4.0, -107.0), (-26.0, -109.0), (-44.0, -116.0), (-44.0, -140.0)]), hex(0xB4C1FA), hex(0x7C89DE));
    q.ligne(&courbe(&[(-40.0, -120.0), (-24.0, -114.4), (-4.0, -112.6), (16.0, -114.4), (34.0, -120.0)]), 3.2, hex(0xFFE5A0));
    semis(&q, [(-33.0, -128.0), (-20.0, -122.0), (12.0, -122.0), (26.0, -128.0)].map(|(x, y)| (etoile(x, y, 4.6, 0.5, 5, 0.2), hex(0xFFF1C4), hex(0xFFF1C4))));
    for (x, y) in [(-39.0, -112.0), (-22.0, -106.6), (-4.0, -104.6), (15.0, -106.6), (33.0, -112.0)] {
        q.trait_de(2.8).forme(&ellipse(x, y, 5.0, 5.4, 0.0, 14), hex(0xFFE9A8), hex(0xF2B558));
    }
    q.forme(&lisse(&[(-43.0, -172.0), (-37.0, -182.0), (-27.0, -178.0), (-14.0, -169.0), (6.0, -168.0), (18.0, -174.0), (24.0, -185.0), (33.0, -184.0), (34.0, -170.0), (28.0, -152.0), (14.0, -140.0), (-6.0, -136.0), (-26.0, -141.0), (-39.0, -154.0)]), hex(0xFF9CA6), hex(0xD24A66));
    q.ligne(&courbe(&[(-34.0, -158.0), (-23.0, -147.0), (-6.0, -142.6), (12.0, -146.0), (24.0, -157.0)]), 2.0, hex(0xFFD9B8));
    reflet(&q, &courbe(&[(-36.0, -174.0), (-26.0, -171.0), (-12.0, -162.0), (6.0, -161.0)]), 4.0, voile(0xFFFFFF, 0.6));
    let e = q.plie(vec2(-6.0, -140.0), 0.16 * onde(vie, 3.4, 0.8), 1.0, 1.0);
    e.trait_de(2.8).tige(&poly(&[(-6.0, -142.0), (-6.0, -100.0)]), 4.0, hex(0xE4607A));
    e.trait_de(2.6).tige(&courbe(&[(-14.0, -79.0), (-16.5, -88.0), (-13.0, -96.5), (-6.0, -99.5), (1.0, -96.5), (4.5, -88.0), (2.0, -79.0)]), 3.4, hex(0xFBD68A));
    barre(&e.trait_de(2.8), vec2(-15.0, -79.0), vec2(3.0, -79.0), 4.4, 0xFFE9A8, 0xEDB55C);
    // La crinière.
    laine(&q, &[(20.0, -166.0, 11.0), (33.0, -174.0, 13.5), (43.0, -189.0, 14.5), (50.0, -206.0, 15.0), (56.0, -223.0, 15.0), (68.0, -237.0, 13.0), (85.0, -240.0, 11.0)]);
    // Le licol, son grelot, la rêne.
    let r = q.trait_de(2.6);
    r.tige(&courbe(&[(108.0, -190.0), (84.0, -176.0), (54.0, -166.0), (30.0, -176.0)]), 3.6, hex(0xE9607A));
    r.tige(&courbe(&[(119.0, -219.0), (113.0, -204.0), (108.0, -183.0)]), 4.4, hex(0xF0788C));
    r.tige(&courbe(&[(111.0, -199.0), (97.0, -199.0), (83.0, -204.0), (70.0, -214.0)]), 4.4, hex(0xF0788C));
    r.forme(&ellipse(111.0, -199.0, 5.6, 5.6, 0.0, 16), hex(0xFFF0BE), hex(0xEDB55C));
    // L'œil et ses cils, la joue, le naseau, le sourire.
    oeil(&q, 97.0, -220.0, 5.6, vie, 4.4);
    q.crayon(&courbe(&[(90.0, -229.0), (97.0, -231.0), (103.0, -228.0)]), 2.2);
    q.plein(&ellipse(89.0, -211.5, 5.6, 4.0, 0.2, 14), voile(0xF99AA8, 0.8), voile(0xF99AA8, 0.8));
    q.plein(&ellipse(129.0, -199.0, 2.4, 3.2, -0.4, 12), hex(0x7A669C), hex(0x7A669C));
    q.crayon(&courbe(&[(131.0, -186.0), (124.0, -184.4), (117.0, -188.0)]), 2.6);
}

/// Le milieu du rail de bois, qui tourne vers le fond de la chambre.
fn voie(x: f32) -> f32 {
    -9.0 - 0.00046 * (70.0 - x).max(0.0).powi(2)
}

/// Une roue de bois à rayons, tournée de `a`.
fn roue(p: &Plume, x: f32, y: f32, r: f32, a: f32, c: (u32, u32), m: (u32, u32)) {
    p.trait_de(4.0).forme(&ellipse(x, y, r, r, 0.0, 28), hex(c.0), hex(c.1));
    p.plein(&ellipse(x, y, r * 0.68, r * 0.68, 0.0, 24), mele(c.1, 0x3F3560, 0.5), mele(c.1, 0x3F3560, 0.36));
    semis(p, (0..5).map(|k| (brin(vec2(x, y), vec2(x, y) + Vec2::from_angle(a + k as f32 / 5.0 * TAU) * r * 0.66, r * 0.19), hex(m.0), hex(m.0))));
    p.trait_de(2.4).forme(&ellipse(x, y, r * 0.28, r * 0.28, 0.0, 14), hex(m.0), hex(m.1));
    let arc: Vec<Vec2> = (0..=8).map(|i| vec2(x, y) + Vec2::from_angle(3.5 + 0.16 * i as f32) * r * 0.83).collect();
    reflet(p, &arc, 2.4, voile(0xFFFFFF, 0.8));
}

fn train(p: &Plume, vie: Option<f32>) {
    const JAUNE: (u32, u32) = (0xFFE7A0, 0xF2B556);
    const CERISE: (u32, u32) = (0xFF9CA6, 0xD84F6B);
    const BLEU: (u32, u32) = (0xB1BEFA, 0x7683DC);
    let tour = vie.map_or(0.3, |t| 0.3 + t * 2.6);
    // Le rail : une planche de hêtre à deux rainures.
    let bord = |d: f32| -> Vec<Vec2> { (0..=20).map(|i| -151.0 + 15.1 * i as f32).map(|x| vec2(x, voie(x) + d)).collect() };
    membre(p, &bord(0.6), |_| 19.0, hex(0xFBDDB0), hex(0xFFEBCB));
    p.ligne(&bord(7.4), 3.6, hex(0xDFA878));
    for d in [-3.6f32, 3.0] {
        p.ligne(&bord(d)[1..20], 2.8, hex(0xD39C6C));
    }
    // Un cahot, de temps en temps.
    let cahot = |ph: f32| 1.6 * geste(vie, 1.3, 0.3, ph);
    let place = |x: f32, ph: f32| { let e = (voie(x + 1.0) - voie(x - 1.0)) * 0.5; p.va(x, voie(x) + 1.0 - cahot(ph)).plie(Vec2::ZERO, e.atan(), 1.0, 1.0) };
    // Les attelages.
    for (x0, x1) in [(-88.0f32, -66.0f32), (-10.0, 26.0)] {
        barre(&p.trait_de(3.4), vec2(x0, voie(x0) - 15.0), vec2(x1, voie(x1) - 14.0), 4.6, 0xE6DCF4, 0xBDB1DC);
    }
    // Le dernier wagon : des billes. Le premier : des formes de bois.
    let w = place(-118.0, 0.5);
    for (x, y, r, (a, b)) in [(-15.0f32, -51.0f32, 12.0f32, (0xBFEBD6u32, 0x6FC0A8u32)), (13.0, -52.0, 13.0, (0xFFB0B4, 0xE0607A)), (-1.0, -67.0, 11.0, (0xFFEBAA, 0xF0B252))] {
        w.trait_de(3.6).forme(&ellipse(x, y, r, r, 0.0, 26), hex(a), hex(b));
        reflet(&w, &courbe(&[(x - r * 0.6, y + r * 0.1), (x - r * 0.5, y - r * 0.45), (x + r * 0.05, y - r * 0.66)]), 3.2, voile(0xFFFFFF, 0.85));
    }
    let v = place(-38.0, 0.25);
    let v3 = v.trait_de(3.6);
    v3.forme(&emousse(&[(-29.0, -44.0), (-15.0, -72.0), (-1.0, -44.0)], 3.0), hex(0xBFEBD6), hex(0x6FC0A8));
    v3.forme(&arrondi(3.0, -66.0, 21.0, 26.0, 3.0), hex(0xD0C4FA), hex(0x9486DE));
    v3.forme(&lisse(&[(1.0, -66.0), (4.0, -76.0), (13.5, -80.0), (23.0, -76.0), (26.0, -66.0), (13.5, -65.0)]), hex(0xFFC49E), hex(0xEE8E62));
    v.plein(&arrondi4(9.0, -57.0, 9.0, 16.0, [4.5, 4.5, 0.0, 0.0]), hex(0x7466C4), hex(0x7466C4));
    for (w, c, etoiles) in [(&w, BLEU, true), (&v, JAUNE, false)] {
        w.trait_de(3.8).forme(&arrondi(-33.0, -21.0, 66.0, 9.0, 3.0), hex(0x9284C8), hex(0x6B5EA6));
        w.forme(&emousse(&[(-35.0, -47.0), (35.0, -47.0), (31.0, -17.0), (-31.0, -17.0)], 4.0), hex(c.0), hex(c.1));
        w.trait_de(3.6).forme(&arrondi(-37.5, -51.0, 75.0, 9.0, 4.0), mele(c.0, 0xFFFFFF, 0.4), hex(c.0));
        if etoiles {
            semis(w, [-19.0, 0.0, 19.0].map(|x| (etoile(x, -29.0, 6.4, 0.5, 5, 0.0), hex(0xFFF3C8), hex(0xFFE092))));
        } else {
            semis(w, [-19.0, 0.0, 19.0].map(|x| (ellipse(x, -29.6, 5.0, 5.0, 0.0, 16), hex(0xE9607A), hex(0xD84F6B))));
            pois(w, &[(-20.4, -31.0, 1.5), (-1.4, -31.0, 1.5), (17.6, -31.0, 1.5)], voile(0xFFFFFF, 0.8));
        }
        for x in [-19.0f32, 19.0] {
            roue(w, x, -11.0, 11.0, tour * 1.5 + x, if etoiles { CERISE } else { BLEU }, (0xFFF6E0, 0xF0D2A8));
        }
    }
    // La locomotive : le châssis, le chasse-pierres.
    let q = place(84.0, 0.0);
    if vie.is_some() {
        lueur(&q, 72.0, -50.0, 30.0, 26.0, voile(0xFFF3B8, 0.75 + 0.2 * onde(vie, 2.0, 0.0)));
    }
    let q4 = q.trait_de(3.8);
    q4.forme(&emousse(&[(52.0, -26.0), (64.0, -26.0), (77.0, -3.0), (54.0, -3.0)], 3.0), hex(CERISE.0), hex(CERISE.1));
    for x in [59.0f32, 66.0] {
        q.crayon(&poly(&[(x - 2.6, -21.0), (x + 2.6, -6.0)]), 2.2);
    }
    q.forme(&arrondi(-64.0, -29.0, 124.0, 12.0, 4.0), hex(0x9284C8), hex(0x6B5EA6));
    // La cheminée, le dôme et son sifflet, la chaudière.
    q4.forme(&emousse(&[(31.0, -66.0), (47.0, -66.0), (45.0, -86.0), (54.0, -103.0), (24.0, -103.0), (33.0, -86.0)], 2.0), hex(BLEU.0), hex(BLEU.1));
    q4.forme(&arrondi(20.0, -111.0, 38.0, 10.0, 4.0), hex(JAUNE.0), hex(JAUNE.1));
    q4.forme(&arrondi4(0.0, -86.0, 20.0, 22.0, [10.0, 10.0, 1.0, 1.0]), hex(JAUNE.0), hex(JAUNE.1));
    q.trait_de(3.0).forme(&ellipse(10.0, -90.0, 4.6, 4.4, 0.0, 14), hex(CERISE.0), hex(CERISE.1));
    q.forme(&arrondi4(-20.0, -72.0, 82.0, 46.0, [4.0, 22.0, 20.0, 4.0]), hex(CERISE.0), hex(CERISE.1));
    reflet(&q, &courbe(&[(-8.0, -64.0), (20.0, -65.0), (44.0, -63.0), (54.0, -54.0)]), 5.0, voile(0xFFFFFF, 0.75));
    for x in [2.0f32, 30.0] {
        q.ligne(&poly(&[(x, -69.0), (x, -30.0)]), 5.4, hex(0xFFE09A));
        q.crayon(&poly(&[(x - 4.0, -70.0), (x - 4.0, -29.0)]), 1.8);
        q.crayon(&poly(&[(x + 4.0, -70.0), (x + 4.0, -29.0)]), 1.8);
    }
    pois(&q, &[(11.0, -42.0, 1.9), (16.0, -42.0, 1.9), (21.0, -42.0, 1.9)], hex(0xFFE9B4));
    q4.forme(&ellipse(62.0, -50.0, 7.6, 10.0, 0.0, 22), hex(0xFFFBE0), hex(0xFFDF8C));
    // La cabine, et l'ourson qui passe la tête.
    q.forme(&arrondi(-64.0, -108.0, 50.0, 82.0, 5.0), hex(BLEU.0), hex(BLEU.1));
    q4.forme(&arrondi4(-56.0, -98.0, 34.0, 36.0, [12.0, 12.0, 4.0, 4.0]), hex(0xFFE3A2), hex(0xF6BC72));
    let k = vie.map_or(0.9, |t| 0.55 + 0.45 * (t * TAU / 5.0).sin());
    let o = q.va(-39.0 + 3.0 * onde(vie, 2.5, 0.0), -63.0 + 13.0 * (1.0 - k)).echelle(0.92).trait_de(3.2);
    let visible = |pts: Vec<Vec2>| -> Vec<Vec2> { pts.into_iter().map(|v| vec2(v.x, v.y.min(-14.0 * (1.0 - k) + 0.6))).collect() };
    for m in [-1.0f32, 1.0] {
        o.forme(&visible(ellipse(m * 10.0, -23.0, 5.0, 5.0, 0.0, 16)), hex(0xD79A6C), hex(0xBC7A54));
        o.plein(&visible(ellipse(m * 10.0, -23.0, 2.6, 2.6, 0.0, 12)), hex(0xF9C4B0), hex(0xF9C4B0));
    }
    o.forme(&visible(ellipse(0.0, -12.0, 14.0, 13.0, 0.0, 32)), hex(0xE2A878), hex(0xC48258));
    yeux(&o, 0.0, -15.0, 5.6, 2.1, vie, 3.3);
    o.plein(&visible(ellipse(0.0, -8.0, 6.0, 4.6, 0.0, 16)), hex(0xFFEBD2), hex(0xFFEBD2));
    o.plein(&visible(ellipse(0.0, -10.4, 2.4, 1.8, 0.0, 12)), o.encre, o.encre);
    q.ligne(&poly(&[(-55.0, -60.0), (-23.0, -60.0)]), 4.4, hex(0xFFF3D2));
    q.crayon(&poly(&[(-56.0, -57.4), (-22.0, -57.4)]), 2.0);
    reflet(&q, &poly(&[(-60.0, -100.0), (-60.0, -36.0)]), 3.0, voile(0xFFFFFF, 0.8));
    q.plein(&coeur(-39.0, -43.0, 7.0), hex(0xFFF1C8), hex(0xFFDF8E));
    q.forme(&arrondi4(-73.0, -119.0, 68.0, 14.0, [8.0, 8.0, 5.0, 5.0]), hex(JAUNE.0), hex(JAUNE.1));
    reflet(&q, &poly(&[(-68.0, -115.0), (-14.0, -115.0)]), 3.0, voile(0xFFFFFF, 0.8));
    // Les roues et leur bielle.
    roue(&q, -40.0, -18.0, 18.0, tour, JAUNE, (0xFFF9EA, 0xF2D8B0));
    roue(&q, 8.0, -12.0, 12.0, tour * 1.5, JAUNE, (0xFFF9EA, 0xF2D8B0));
    roue(&q, 38.0, -12.0, 12.0, tour * 1.5 + 1.0, JAUNE, (0xFFF9EA, 0xF2D8B0));
    let b = Vec2::from_angle(tour * 1.5) * 5.0;
    barre(&q.trait_de(2.8), vec2(8.0, -12.0) + b, vec2(38.0, -12.0) + b, 3.6, 0xF6F1FC, 0xC9BEE4);
    // La fumée sort par petits nuages, qui gonflent et se défont.
    if let Some(t) = vie {
        for k in 0..4 {
            let u = (t * 0.22 + k as f32 / 4.0).fract();
            let (x, y, r) = (39.0 - 34.0 * u * u + 2.0 * (u * 6.0 + k as f32).sin(), -118.0 - 44.0 * u, 5.0 + 9.0 * u);
            let a = (u * 6.0).min(1.0) * (1.0 - u).powf(0.7);
            q.plein(&bosses(x, y, r * 1.15, r, 6, 0.16, k as f32 + u), voile(0xFFFFFF, 0.95 * a), voile(0xE4DAF6, 0.8 * a));
        }
    }
}
