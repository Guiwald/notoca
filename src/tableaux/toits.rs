//! « Les Toits de la ville » : l'heure bleue, juste après la pluie. La surprise : les fenêtres s'allument une à une, du bas
//! de la rue jusqu'en haut de la colline.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Les Toits de la ville",
    objets: [
        Objet { nom: "Le pigeon", pluriel: false, l: 152.0, h: 140.0, x: 92.0, y: 750.0, g: 1.0, pose: Pose::Air, numero: (0.0, -54.0), dessin: pigeon },
        Objet { nom: "Le réverbère", pluriel: false, l: 92.0, h: 286.0, x: 414.0, y: 578.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -236.0), dessin: reverbere },
        Objet { nom: "La boîte aux lettres", pluriel: false, l: 108.0, h: 160.0, x: 292.0, y: 789.0, g: 1.0, pose: Pose::Sol, numero: (-10.0, -60.0), dessin: boite_aux_lettres },
        Objet { nom: "Le scooter", pluriel: false, l: 236.0, h: 176.0, x: 512.0, y: 784.0, g: 1.0, pose: Pose::Sol, numero: (56.0, -56.0), dessin: scooter },
        Objet { nom: "La cabine téléphonique", pluriel: false, l: 100.0, h: 216.0, x: 58.0, y: 562.0, g: 1.0, pose: Pose::Sol, numero: (-8.0, -100.0), dessin: cabine },
        Objet { nom: "Le taxi", pluriel: false, l: 234.0, h: 124.0, x: 246.0, y: 620.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -40.0), dessin: taxi },
        Objet { nom: "Le kiosque à journaux", pluriel: false, l: 164.0, h: 212.0, x: 556.0, y: 556.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -60.0), dessin: kiosque },
        Objet { nom: "Le clocher", pluriel: false, l: 130.0, h: 292.0, x: 528.0, y: 308.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -60.0), dessin: clocher },
        Objet { nom: "Le tramway", pluriel: false, l: 252.0, h: 190.0, x: 243.0, y: 484.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -40.0), dessin: tramway },
        Objet { nom: "La montgolfière", pluriel: false, l: 186.0, h: 246.0, x: 112.0, y: 262.0, g: 1.0, pose: Pose::Air, numero: (0.0, -160.0), dessin: montgolfiere },
    ],
    ordre: [9, 7, 8, 6, 4, 1, 5, 0, 2, 3],
    vide: [(0xD3D8F0, 0x4C5A92), (0xC3CFF0, 0x4A5C9C)],
    encre: 0x2C3558,
    ombre: (0x27305C, 0.3),
    decor,
    devant,
};

// --- Quelques outils de plus ---

/// Une petite forme bombée, et ses deux couleurs.
type Piece = (Vec<Vec2>, Color, Color);

/// Vrai pour la silhouette et ses tirets, qui n'ont pas besoin des petites pièces.
fn muet(p: &Plume) -> bool {
    !matches!(p.mode, Mode::Peint(_))
}

/// Beaucoup de petites formes bombées en un seul envoi, dans l'ordre. Des détails.
fn semis(p: &Plume, formes: impl IntoIterator<Item = Piece>) {
    if muet(p) { return; }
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

/// Des halos ronds en un seul envoi : (x, y, rayon, couleur).
fn halos(p: &Plume, h: &[(f32, f32, f32, Color)]) {
    for lot in h.chunks(200) {
        let rond = |&(x, y, r, c): &(f32, f32, f32, Color)| (0..9).map(move |i| {
            let v = if i == 0 { Vec2::ZERO } else { Vec2::from_angle(i as f32 * TAU / 8.0) * r };
            let q = p.p(x + v.x, y + v.y);
            Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, if i == 0 { c } else { alpha(c, 0.0) })
        });
        let indices = (0..lot.len() as u16).flat_map(|k| (1..9u16).flat_map(move |i| [9 * k, 9 * k + i, 9 * k + 1 + i % 8])).collect();
        draw_mesh(&Mesh { vertices: lot.iter().flat_map(rond).collect(), indices, texture: None });
    }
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

/// Un trait droit, à semer.
fn brin(a: (f32, f32), b: (f32, f32), ep: f32) -> Vec<Vec2> {
    let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1));
    let n = (b - a).normalize_or_zero().perp() * ep * 0.5;
    vec![a + n, b + n, b - n, a - n]
}

/// Une ligne brisée, à semer.
fn fil(pts: &[Vec2], ep: f32, c: Color) -> impl Iterator<Item = Piece> + '_ {
    pts.windows(2).map(move |w| (brin((w[0].x, w[0].y), (w[1].x, w[1].y), ep), c, c))
}

fn boite(x: f32, y: f32, l: f32, h: f32) -> Vec<Vec2> {
    poly(&[(x, y), (x + l, y), (x + l, y + h), (x, y + h)])
}

/// Bouche un petit jour de la silhouette, qui n'y ferait que des miettes de tirets.
fn comble(p: &Plume, pts: &[(f32, f32)]) {
    if muet(p) { p.forme(&poly(pts), WHITE, WHITE); }
}

/// Une barre ronde et droite, d'épaisseur `ep` sans son trait.
fn barre(p: &Plume, a: (f32, f32), b: (f32, f32), ep: f32, c: u32, d: u32) {
    membre(p, &poly(&[a, b]), |_| ep + p.ep, hex(c), hex(d));
}

/// Un contour aux coins francs : des courbes mises bout à bout.
fn bords(c: &[&[(f32, f32)]]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = c.iter().flat_map(|c| { let q = courbe(c); epure(&q, 0.16).into_iter().map(move |i| q[i]).collect::<Vec<_>>() }).collect();
    out.dedup();
    if out.first() == out.last() { out.pop(); }
    out
}

/// Un polygone aux coins à peine rabotés, pour que son trait et sa lueur ne partent pas en pointe.
fn doux(p: &[(f32, f32)], r: f32) -> Vec<Vec2> {
    let n = p.len();
    let at = |i: usize| vec2(p[i % n].0, p[i % n].1);
    (0..n).flat_map(|i| {
        let (a, b, c) = (at(i + n - 1), at(i), at(i + 1));
        let vers = |v: Vec2| b + (v - b) * (r / v.distance(b)).min(0.45);
        [vers(a), (vers(a) + vers(c) + b * 2.0) * 0.25, vers(c)]
    }).collect()
}

/// Une arche : un rectangle au sommet rond, son pied en (x, y).
fn arche(x: f32, y: f32, l: f32, h: f32) -> Vec<Vec2> {
    let r = l * 0.5;
    [vec2(x + r, y), vec2(x - r, y)].into_iter().chain((0..=12).map(|i| { let a = PI * (1.0 + i as f32 / 12.0); vec2(x + r * a.cos(), y - h + r + r * a.sin()) })).collect()
}

/// Une petite tête d'animal à une vitre : 0 lapin, 1 ours, 2 chat, 3 chien, 4 souris ; l'épaule s'arrête en `bas`.
fn passager(p: &Plume, x: f32, y: f32, bas: f32, genre: u8, (c, d): (u32, u32), habit: u32, vie: Option<f32>) {
    if muet(p) { return; }
    let q = p.trait_de(2.6);
    let (a, b) = (hex(c), hex(d));
    q.forme(&bords(&[&[(x - 12.0, bas), (x - 11.0, bas - 5.0), (x - 5.0, y + 7.0), (x + 5.0, y + 7.0), (x + 11.0, bas - 5.0), (x + 12.0, bas)]]), hex(habit), hex(habit));
    let q = q.plie(vec2(x, y + 9.0), 0.08 * onde(vie, 3.1, x), 1.0, 1.0);
    for s in [-1.0f32, 1.0] {
        match genre {
            0 => q.forme(&ellipse(x + s * 4.4, y - 14.0, 3.0, 8.0, s * 0.16, 12), a, b),
            1 => q.forme(&ellipse(x + s * 7.6, y - 7.4, 3.8, 3.8, 0.0, 12), a, b),
            4 => q.forme(&ellipse(x + s * 8.0, y - 8.6, 5.4, 5.4, 0.0, 14), a, b),
            2 => q.forme(&poly(&[(x + s * 2.0, y - 8.0), (x + s * 9.0, y - 15.0), (x + s * 9.6, y - 3.0)]), a, b),
            _ => {}
        }
    }
    q.forme(&ellipse(x, y, 10.0, 9.0, 0.0, 18), a, b);
    if genre == 3 {
        for s in [-1.0f32, 1.0] { q.forme(&ellipse(x + s * 9.4, y + 0.6, 3.2, 6.6, -s * 0.2, 12), b, b); }
    }
    // Le museau, les joues, les yeux qui clignent, le dedans des grandes oreilles.
    let oeil = if vie.map_or(false, |t| ((t + x) / 3.7).fract() > 0.955) { 0.45 } else { 1.74 };
    let (ox, oy, lx, ly) = [(4.4f32, -14.2f32, 1.2f32, 4.4f32), (8.0, -9.0, 2.6, 2.6)][(genre / 4) as usize];
    let paires = [(7.0f32, 2.6f32, 1.7f32, 1.7f32, 0xF6A7A0u32), (4.6, -1.6, 1.5, oeil, 0x2C3558), (ox, oy, lx, ly, 0xF7B4B4)];
    semis(&q, [(0.0f32, 4.0f32, 4.8f32, 3.6f32, 0xFFF6EAu32), (0.0, 1.8, 1.9, 1.4, 0x2C3558)].into_iter().chain(paires.into_iter().take(if genre % 4 == 0 { 3 } else { 2 }).flat_map(|(dx, dy, rx, ry, c)| [(-dx, dy, rx, ry, c), (dx, dy, rx, ry, c)]))
        .chain([(-4.15, -2.3, 0.55, oeil * 0.3, 0xFFFFFF), (5.05, -2.3, 0.55, oeil * 0.3, 0xFFFFFF)]).map(|(dx, dy, rx, ry, c)| (ellipse(x + dx, y + dy, rx, ry, 0.0, 12), hex(c), hex(c))));
}

/// Une roue à flanc blanc et ses boulons, tournée de `a`.
fn roue(p: &Plume, x: f32, r: f32, a: f32) {
    p.forme(&ellipse(x, -r, r, r, 0.0, 26), hex(0x6B78B0), hex(0x3F4A80));
    p.trait_de(2.6).forme(&ellipse(x, -r, r * 0.67, r * 0.67, 0.0, 22), hex(0xFFFDF6), hex(0xDAD9EC));
    p.trait_de(2.2).forme(&ellipse(x, -r, r * 0.35, r * 0.35, 0.0, 16), hex(0xDCE3F8), hex(0x9AA8D6));
    semis(p, (0..5).map(|k| { let v = Vec2::from_angle(a + k as f32 * TAU / 5.0) * r * 0.21; (ellipse(x + v.x, -r + v.y, 1.2, 1.2, 0.0, 6), p.encre, p.encre) }));
}

/// Un tressage d'osier : `n` brins sur `rangs` rangs de hauteur `h`, du haut (x, y) vers un fond plus étroit.
fn osier(p: &Plume, x: f32, y: f32, (n, rangs): (usize, usize), l: f32, h: f32) {
    semis(p, (0..n * rangs).map(|k| {
        let (i, j) = (k / n, k % n);
        let l = l - 0.36 * i as f32;
        let (a, b) = if (i + j) % 2 == 0 { (0xFFE3B6, 0xEDBB86) } else { (0xD79C70, 0xB77A5C) };
        (arrondi(x + l * (j as f32 - 0.5 * n as f32) + 0.4, y + h * i as f32, l - 0.8, h - 1.3, 1.8).into_iter().step_by(3).collect(), hex(a), hex(b))
    }));
}

// --- Le décor ---

/// Les façades, puis les toits : ardoise, tuile, zinc.
const FACADES: [u32; 7] = [0x9DAEE4, 0xBBA6DC, 0x9CB6DA, 0xD6B2CF, 0xEBC4B8, 0xAAA9E0, 0xC6C4E8];
const TOITS: [u32; 4] = [0x6C80BE, 0xB98BA6, 0x7C74B4, 0x7E9ACA];
/// L'air du soir, qui pâlit les lointains.
const AIR: u32 = 0xE6C6D2;

/// La ville : (x, pied, largeur, hauteur, façade, toit : 0 pignon, 1 mansarde, 2 croupe), du fond vers l'avant.
const LOIN: [(f32, f32, f32, f32, usize, u8); 13] = [
    (92.0, 270.0, 26.0, 26.0, 0, 0), (118.0, 270.0, 30.0, 34.0, 3, 1), (150.0, 268.0, 24.0, 44.0, 2, 0), (175.0, 268.0, 28.0, 38.0, 5, 2), (204.0, 266.0, 24.0, 54.0, 1, 0), (229.0, 264.0, 30.0, 48.0, 6, 1), (258.0, 262.0, 25.0, 64.0, 0, 0),
    (284.0, 262.0, 30.0, 56.0, 3, 2), (314.0, 262.0, 25.0, 68.0, 2, 0), (340.0, 264.0, 31.0, 54.0, 5, 1), (372.0, 266.0, 25.0, 60.0, 1, 0), (398.0, 270.0, 30.0, 44.0, 6, 2), (429.0, 274.0, 28.0, 42.0, 0, 0),
];
const MILIEU: [(f32, f32, f32, f32, usize, u8); 11] = [
    (100.0, 306.0, 34.0, 42.0, 5, 2), (136.0, 306.0, 30.0, 54.0, 4, 0), (168.0, 304.0, 36.0, 46.0, 2, 1), (206.0, 302.0, 30.0, 60.0, 1, 0), (238.0, 300.0, 37.0, 48.0, 0, 2), (277.0, 298.0, 30.0, 62.0, 6, 0),
    (309.0, 298.0, 38.0, 50.0, 3, 1), (349.0, 298.0, 30.0, 60.0, 0, 0), (381.0, 300.0, 36.0, 46.0, 2, 2), (418.0, 302.0, 30.0, 52.0, 5, 0), (448.0, 306.0, 30.0, 40.0, 4, 2),
];
const PRES: [(f32, f32, f32, f32, usize, u8); 9] = [
    (110.0, 346.0, 42.0, 50.0, 0, 1), (154.0, 346.0, 36.0, 62.0, 3, 0), (192.0, 344.0, 44.0, 48.0, 5, 2), (238.0, 336.0, 34.0, 48.0, 2, 0), (274.0, 328.0, 38.0, 38.0, 4, 1), (314.0, 322.0, 32.0, 42.0, 1, 0), (348.0, 318.0, 36.0, 32.0, 6, 2), (386.0, 314.0, 30.0, 36.0, 0, 0), (418.0, 311.0, 34.0, 28.0, 3, 1),
];

/// Une maison : ses murs, son toit, sa cheminée, ses fenêtres ; `air` : la brume du soir. Rend les halos dans `h`.
fn maison(v: &mut Vec<Piece>, h: &mut Vec<(f32, f32, f32, Color)>, m: (f32, f32, f32, f32, usize, u8), air: f32, sel: u32, feu: &impl Fn(f32, u32) -> f32) {
    let (x, y, l, haut, c, forme) = m;
    let pale = |c: u32, k: f32| mele(c, AIR, k);
    let (y0, xm, xl, cx, toit) = (y - haut, x + l * 0.5, x + l, x + l * (0.18 + 0.5 * des(sel, 41)), TOITS[(sel as usize + c) % 4]);
    let (mur, bas, ombre) = (pale(FACADES[c], air), pale(FACADES[c], (air + 0.26).min(0.9)), voile(0x4C5AA6, 0.2 * (1.0 - air)));
    let (ardoise, clair, blanc) = (pale(toit, air), pale(0xFFD7B4, air * 0.7), pale(0xF1DCE6, air));
    v.push((boite(cx, y0 - l * 0.52, l * 0.15, l * 0.5), pale(0xA888B4, air), pale(0x8F80B8, air)));
    v.push((boite(cx - 1.0, y0 - l * 0.55, l * 0.15 + 2.0, 2.4), pale(0xFFCFAE, air), pale(0xE7B4AC, air)));
    if forme == 0 {
        let pan = |s: f32| poly(&[(xm + s * (l * 0.5 + 2.6), y0 + 2.4), (xm, y0 - l * 0.64), (xm, y0 - l * 0.42), (xm + s * l * 0.5, y0 + 3.4)]);
        v.push((poly(&[(x, y), (x, y0), (xm, y0 - l * 0.5), (xl, y0), (xl, y)]), mur, bas));
        v.push((poly(&[(x + l * 0.72, y), (x + l * 0.72, y0 - l * 0.27), (xl, y0), (xl, y)]), ombre, ombre));
        v.extend([(pan(-1.0), ardoise, ardoise), (pan(1.0), ardoise, ardoise), (brin((x - 2.6, y0 + 1.6), (xm, y0 - l * 0.65), 1.2), clair, clair)]);
    } else {
        let (d, r) = if forme == 1 { (0.09, 0.42) } else { (0.24, 0.36) };
        v.extend([(boite(x, y0, l, haut), mur, bas), (boite(x + l * 0.76, y0, l * 0.24, haut), ombre, ombre)]);
        v.push((poly(&[(x - 2.6, y0 + 1.0), (x + l * d, y0 - l * r), (xl - l * d, y0 - l * r), (xl + 2.6, y0 + 1.0)]), ardoise, pale(toit, (air + 0.16).min(1.0))));
        v.extend([(boite(x + l * d, y0 - l * r - 0.8, l * (1.0 - 2.0 * d), 1.4), clair, clair), (boite(x - 2.6, y0, l + 5.2, 1.8), blanc, blanc)]);
    }
    // Les fenêtres : une dans le comble, puis étage par étage.
    let n = if l > 33.0 { 3 } else { 2 };
    let (fl, fh, etages) = (l * 0.5 / n as f32, 7.4, (((haut - 5.0) / 13.5) as u32).min(4));
    for k in if forme == 1 { 0 } else { 1 }..=n * etages {
        let (i, j) = ((k.max(1) - 1) / n, (k.max(1) - 1) % n);
        let (fx, fy) = if k == 0 { (xm - fl * 0.5, y0 - l * 0.3) } else { (x + l * (0.5 + (j as f32 - 0.5 * (n - 1) as f32) * 0.86 / n as f32) - fl * 0.5, y0 + 5.0 + 13.5 * i as f32) };
        let f = feu(fy, sel * 31 + k);
        v.push((boite(fx - 0.9, fy - 0.9, fl + 1.8, fh + 1.8), pale(0xEFE2F0, air), pale(0xD9CFEA, air)));
        v.push((boite(fx, fy, fl, fh), mix(pale(0x7F94CC, air * 0.8), hex(0xFFF3BC), f), mix(pale(0x9DB0DE, air * 0.8), hex(0xFFC766), f)));
        if f > 0.0 { h.push((fx + fl * 0.5, fy + fh * 0.5, 13.0, voile(0xFFC862, 0.55 * f))); }
    }
}

/// Un immeuble proche : cheminées, combles à lucarnes, corniche, puis `n` fenêtres par étage, leurs volets et leurs fleurs.
fn immeuble(v: &mut Vec<Piece>, h: &mut Vec<(f32, f32, f32, Color)>, m: (f32, f32, f32, f32, usize), n: u32, sel: u32, feu: &impl Fn(f32, u32) -> f32) {
    let (x, y, l, haut, c) = m;
    let (y0, mur) = (y - haut, FACADES[c]);
    let uni = |c: u32| (hex(c), hex(c));
    let mut f = |q: Vec<Vec2>, (a, b): (Color, Color)| v.push((q, a, b));
    for (k, u) in [0.12f32, 0.7].into_iter().enumerate() {
        let (cx, ch) = (x + l * u, 52.0 - 9.0 * k as f32);
        f(boite(cx, y0 - ch, 15.0, ch), (hex(0xC7A3B8), hex(0x9786BA)));
        f(boite(cx + 10.0, y0 - ch, 5.0, ch), (voile(0x4C5AA6, 0.25), voile(0x4C5AA6, 0.25)));
        f(boite(cx - 2.0, y0 - ch - 3.0, 19.0, 4.0), uni(0xFAD3C0));
        for j in 0..3 { f(boite(cx + 0.6 + 5.0 * j as f32, y0 - ch - 10.0, 3.8, 7.4), (hex(0xF0B49E), hex(0xC78C98))); }
    }
    f(poly(&[(x - 4.0, y0), (x + 5.0, y0 - 36.0), (x + l - 5.0, y0 - 36.0), (x + l + 4.0, y0)]), (hex(0x8294D0), hex(0x6476B8)));
    for i in 1..4 {
        let u = i as f32 / 4.0;
        f(brin((x + 4.6 - 9.0 * u, y0 - 36.0 + 36.0 * u), (x + l - 4.6 + 9.0 * u, y0 - 36.0 + 36.0 * u), 1.2), (voile(0x4C5AA6, 0.35), voile(0x4C5AA6, 0.35)));
    }
    f(boite(x + 4.0, y0 - 38.0, l - 8.0, 3.0), uni(0xFFD6BC));
    f(boite(x, y0, l, haut), (hex(mur), mele(mur, 0x7F8CCB, 0.35)));
    f(boite(x + l * 0.8, y0 + 4.0, l * 0.2, haut - 4.0), (voile(0x4C5AA6, 0.18), voile(0x4C5AA6, 0.18)));
    let pas = l / n as f32;
    let mut perce = |f: &mut dyn FnMut(Vec<Vec2>, (Color, Color)), fx: f32, fy: f32, l: f32, haut: f32, k: u32| {
        let u = feu(fy, sel * 37 + k);
        f(boite(fx - 1.6, fy - 1.6, l + 3.2, haut + 3.2), uni(0xEDE4F4));
        f(boite(fx, fy, l, haut), (mele(0x7388C6, 0xFFF3BC, u), mele(0xA2B4E2, 0xFFC460, u)));
        f(boite(fx + l * 0.5 - 0.7, fy, 1.4, haut), uni(0xEDE4F4));
        f(boite(fx, fy + haut * 0.36, l, 1.3), uni(0xEDE4F4));
        if u > 0.0 { h.push((fx + l * 0.5, fy + haut * 0.5, 23.0, voile(0xFFB65C, 0.46 * u))); }
    };
    for j in 0..n {
        let cx = x + pas * (j as f32 + 0.5);
        f(poly(&[(cx - 9.0, y0 - 25.0), (cx, y0 - 33.0), (cx + 9.0, y0 - 25.0), (cx + 9.0, y0 - 22.0), (cx - 9.0, y0 - 22.0)]), uni(0xB8C3EA));
        perce(&mut f, cx - 5.0, y0 - 22.0, 10.0, 17.0, j);
        for i in 0..((haut - 8.0) / 36.0) as u32 {
            let fy = y0 + 13.0 + 36.0 * i as f32;
            for s in [-1.0f32, 1.0] {
                f(boite(cx + s * 9.6 - 2.6, fy - 1.0, 5.2, 21.0), (hex([0x7D8CCB, 0x74A3C6, 0xA58BC4][c % 3]), hex([0x6A79BC, 0x6590B8, 0x9079B8][c % 3])));
            }
            perce(&mut f, cx - 5.4, fy, 10.8, 19.0, 9 * i + j + 5);
            f(boite(cx - 8.4, fy + 20.0, 16.8, 2.2), uni(0xF7E4E6));
            // Une jardinière sur trois.
            if (i + j + sel) % 3 == 0 {
                f(boite(cx - 7.6, fy + 17.4, 15.2, 4.6), (hex(0xD99AA0), hex(0xB67F96)));
                for q in 0..5u32 {
                    f(ellipse(cx - 6.6 + 3.3 * q as f32, fy + 15.8 - 1.8 * (q % 2) as f32, 2.4, 2.4, 0.0, 6), if q % 2 == 0 { uni(0x86B5B4) } else { uni(0xFFB3B4) });
                }
            }
        }
    }
    f(boite(x - 4.0, y0 - 1.0, l + 8.0, 4.4), (hex(0xFFEADF), hex(0xDCC9E2)));
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0x4B62AE), (70.0, 0x6C87CC), (140.0, 0x9DB1E4), (190.0, 0xD5C3DE), (232.0, 0xF9CDB6), (300.0, 0xFFDDA8)]);
    lueur(p, 330.0, 262.0, 330.0, 150.0, voile(0xFFD59A, 0.8));
    semis(p, (0..46u32).map(|k| {
        let (x, y) = (des(k, 1) * L, des(k, 2).powf(1.4) * 180.0);
        let s = 0.5 + 0.5 * (t * (0.7 + des(k, 3)) + k as f32).sin();
        let c = voile(0xFFF6DC, (0.4 + 0.6 * s) * (1.0 - y / 210.0));
        (ellipse(x, y, 1.0 + 1.4 * des(k, 4), 1.0 + 1.4 * des(k, 4), 0.0, 6), c, c)
    }));
    // Un croissant de lune, tout neuf.
    lueur(p, 398.0, 62.0, 96.0, 90.0, voile(0xFFF3D2, 0.2));
    lueur(p, 398.0, 62.0, 40.0, 38.0, voile(0xFFF3D2, 0.24));
    let arc = |r: f32| -> Vec<Vec2> { (-10..=10).map(|i| vec2(394.0, 60.0) + Vec2::from_angle(0.42).rotate(Vec2::from_angle(i as f32 * PI / 20.0) * vec2(r, 21.0))).collect() };
    etoffe(p, &arc(21.0), &arc(10.0), hex(0xFFFBEC), hex(0xFFEBC4));
    // Une bande de nuages roses, le ventre doré.
    for (k, (x, y, l, h, a, b)) in [(300.0f32, 122.0f32, 120.0f32, 22.0f32, 0xC9B4E4u32, 0xF2BECB), (420.0, 160.0, 150.0, 26.0, 0xDDB6DA, 0xFFCDBB), (190.0, 176.0, 130.0, 22.0, 0xE0BADA, 0xFFD0BC), (620.0, 128.0, 110.0, 24.0, 0xC9B4E4, 0xF7C4C8), (30.0, 206.0, 120.0, 20.0, 0xEDC0D2, 0xFFD8BC), (330.0, 200.0, 110.0, 13.0, 0xF6C6CC, 0xFFDEBE)].into_iter().enumerate() {
        let x = x + 9.0 * (t * 0.06 + k as f32 * 1.7).sin();
        let mut q: Vec<Vec2> = (0..=22).map(|i| { let u = i as f32 / 22.0; vec2(x + l * (2.0 * u - 1.0), y - h * (u * PI).sin().max(0.0).powf(0.8) * (0.62 + 0.38 * (u * 13.0 + k as f32).sin().abs())) }).collect();
        q.extend([vec2(x + l * 0.6, y + h * 0.16), vec2(x, y + h * 0.24), vec2(x - l * 0.6, y + h * 0.16)]);
        p.plein(&q, voile(a, 0.85), voile(b, 0.9));
    }
}

/// Les deux bords de la rue qui monte : du carrefour, elle passe derrière le tramway et revient au parvis.
fn montee() -> [Vec<Vec2>; 2] {
    [courbe(&[(384.0, 470.0), (383.0, 446.0), (374.0, 420.0), (344.0, 396.0), (296.0, 378.0), (260.0, 362.0), (250.0, 348.0), (272.0, 337.0), (330.0, 326.0), (400.0, 317.0), (474.0, 309.0)]),
     courbe(&[(474.0, 470.0), (458.0, 444.0), (434.0, 414.0), (400.0, 390.0), (350.0, 372.0), (310.0, 360.0), (298.0, 351.0), (320.0, 344.0), (370.0, 335.0), (430.0, 326.0), (492.0, 319.0)])]
}

fn ville(p: &Plume, t: f32, feu: &impl Fn(f32, u32) -> f32) {
    // Les collines au loin, puis la ville en gradins.
    sol(p, &[(-6.0, 246.0), (90.0, 226.0), (190.0, 240.0), (300.0, 214.0), (420.0, 232.0), (520.0, 206.0), (654.0, 226.0)], 330.0, 0xC9B7DE, 0xF3CBC4);
    let gradin = |rang: &[(f32, f32, f32, f32, usize, u8)], air: f32, sel: u32| {
        let (mut v, mut h) = (Vec::new(), Vec::new());
        for (k, &m) in rang.iter().enumerate() { maison(&mut v, &mut h, m, air, sel + k as u32, feu); }
        semis(p, v);
        halos(p, &h);
    };
    gradin(&LOIN, 0.52, 100);
    sol(p, &[(80.0, 290.0), (200.0, 276.0), (330.0, 268.0), (460.0, 280.0), (500.0, 300.0)], 330.0, 0xB9AEDC, 0xA9A8DA);
    gradin(&MILIEU, 0.28, 200);
    // La colline du clocher et son parvis.
    sol(p, &[(60.0, 352.0), (110.0, 338.0), (250.0, 322.0), (380.0, 306.0), (450.0, 300.0), (520.0, 296.0), (600.0, 298.0), (654.0, 304.0)], 480.0, 0xA7ADE0, 0x8790C8);
    // Des arbres ronds autour du parvis.
    let arbres = |p: &Plume, a: &[(f32, f32, f32)]| for &(x, y, r) in a {
        p.plein(&bosses(x + 0.8 * (t * 0.5 + x).sin(), y - r * 0.8, r, r * 0.92, 7, 0.14, x), hex(0x9DB9D6), hex(0x6E88BE));
    };
    arbres(p, &[(466.0, 304.0, 15.0), (600.0, 306.0, 17.0), (490.0, 306.0, 11.0), (582.0, 308.0, 12.0)]);
    gradin(&PRES, 0.1, 300);
    // Le mur du parvis, ses pierres ; puis la rue, ses parapets et ses rails.
    p.plein(&poly(&[(456.0, 312.0), (654.0, 310.0), (654.0, 338.0), (480.0, 336.0), (440.0, 326.0)]), hex(0xC7C3E6), hex(0x9DA2D6));
    p.plein(&poly(&[(452.0, 308.0), (654.0, 305.0), (654.0, 311.0), (450.0, 314.0)]), hex(0xF7DFDC), hex(0xDCD0E6));
    let [a, b] = montee();
    let dedans = |u: f32| -> Vec<Vec2> { a.iter().zip(&b).map(|(a, b)| a.lerp(*b, u)).collect() };
    etoffe(p, &a, &b, hex(0xCFC6E6), hex(0x9CA5DA));
    etoffe(p, &dedans(0.94), &b.iter().map(|v| *v + vec2(0.0, 7.0)).collect::<Vec<_>>(), hex(0xB7B2DE), hex(0x858EC8));
    semis(p, (0..a.len() - 1).filter(|i| i % 2 == 1).map(|i| (brin((a[i].x, a[i].y), (b[i].x, b[i].y), 1.2), voile(0x7580C0, 0.34), voile(0x7580C0, 0.34))).chain(fil(&dedans(0.36), 1.5, voile(0x5566AA, 0.8))).chain(fil(&dedans(0.68), 1.5, voile(0x5566AA, 0.8))).chain(fil(&a, 2.6, hex(0xF6E2E2))).chain(fil(&dedans(0.94), 2.6, hex(0xF6E2E2))));
    arbres(p, &[(318.0, 380.0, 15.0), (214.0, 358.0, 13.0), (232.0, 362.0, 10.0), (128.0, 362.0, 14.0), (444.0, 372.0, 13.0), (461.0, 384.0, 17.0), (374.0, 372.0, 11.0)]);
    // Les immeubles d'en bas ferment la vue des deux côtés.
    let (mut v, mut h) = (Vec::new(), Vec::new());
    for (k, &m) in [(110.0, 452.0, 46.0, 62.0, 4usize, 1u8), (158.0, 452.0, 42.0, 54.0, 1, 0), (202.0, 452.0, 60.0, 50.0, 0, 2), (264.0, 452.0, 44.0, 44.0, 3, 0), (310.0, 452.0, 62.0, 46.0, 2, 1), (478.0, 452.0, 44.0, 78.0, 3, 0), (524.0, 452.0, 52.0, 66.0, 5, 2)].iter().enumerate() {
        maison(&mut v, &mut h, m, 0.0, 400 + k as u32, feu);
    }
    immeuble(&mut v, &mut h, (60.0, 456.0, 52.0, 128.0, 3), 2, 7, feu);
    immeuble(&mut v, &mut h, (-14.0, 456.0, 75.0, 148.0, 0), 3, 8, feu);
    immeuble(&mut v, &mut h, (576.0, 452.0, 80.0, 228.0, 5), 3, 9, feu);
    semis(p, v);
    halos(p, &h);
    // Trois cheminées fument.
    for (k, (x, y)) in [(41.0f32, 252.0f32), (268.0, 212.0), (639.0, 168.0)].into_iter().enumerate() {
        for j in 0..5 {
            let u = (t * 0.07 + j as f32 / 5.0 + 0.13 * k as f32).fract();
            lueur(p, x + 26.0 * u * u + 3.0 * (t * 0.5 + 5.0 * u).sin() * u, y - 52.0 * u, 4.0 + 11.0 * u, 4.0 + 9.0 * u, voile(0xF7DDE4, 0.6 * (1.0 - u) * (u * 6.0).min(1.0)));
        }
    }
    // Le fil du tramway, ses haubans tendus de mur à mur.
    let c = voile(0x46548F, 0.7);
    let sel = |a: (f32, f32), b: (f32, f32), f: f32| (0..=8).map(|i| { let u = i as f32 / 8.0; vec2(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u + 4.0 * f * u * (1.0 - u)) }).collect::<Vec<_>>();
    semis(p, fil(&sel((-4.0, 293.0), (112.0, 291.0), 4.0), 1.5, c).chain(fil(&sel((112.0, 291.0), (398.0, 293.0), 2.0), 1.5, c)).chain(fil(&sel((398.0, 293.0), (580.0, 268.0), 9.0), 1.5, c)).chain(fil(&sel((30.0, 282.0), (112.0, 291.0), 3.0), 1.0, c)).chain(fil(&sel((398.0, 293.0), (580.0, 326.0), 8.0), 1.0, c)).chain([(ellipse(112.0, 291.0, 2.4, 2.4, 0.0, 6), c, c), (ellipse(398.0, 293.0, 2.4, 2.4, 0.0, 6), c, c)]));
    // Du linge qui sèche d'un toit à l'autre.
    let corde = |u: f32| vec2(74.0 + 104.0 * u, 322.0 + 8.0 * u + 26.0 * u * (1.0 - u));
    let mut v: Vec<Piece> = fil(&[corde(0.0), corde(0.25), corde(0.5), corde(0.75), corde(1.0)], 1.2, hex(0xF3E4EE)).collect();
    for (k, c) in [0xFFC9BE, 0xFFF3E2, 0xB9D9EE, 0xF7D79A, 0xE0B6DC].into_iter().enumerate() {
        let (a, b, d) = (corde(0.09 + 0.17 * k as f32), corde(0.2 + 0.17 * k as f32), 2.0 * (t * 1.2 + k as f32).sin());
        v.push((vec![a, b, b + vec2(d - 0.6, 15.0 - 3.0 * (k % 2) as f32), a + vec2(d + 0.6, 15.0 - 3.0 * (k % 2) as f32)], hex(c), mele(c, 0x9AA3D8, 0.3)));
    }
    semis(p, v);
}

/// Le bord d'un trottoir en `y` : une table de (y, x).
fn bord(table: &[(f32, f32)], y: f32) -> f32 {
    let i = table.iter().position(|v| v.0 >= y).unwrap_or(table.len() - 1).max(1);
    let (a, b) = (table[i - 1], table[i]);
    a.1 + (b.1 - a.1) * ((y - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

const GAUCHE: [(f32, f32); 10] = [(506.0, 34.0), (510.0, 78.0), (520.0, 102.0), (545.0, 114.0), (590.0, 112.0), (632.0, 124.0), (676.0, 172.0), (716.0, 250.0), (757.0, 330.0), (806.0, 362.0)];
const DROITE: [(f32, f32); 12] = [(440.0, 458.0), (470.0, 472.0), (484.0, 458.0), (496.0, 424.0), (510.0, 390.0), (528.0, 374.0), (556.0, 369.0), (592.0, 376.0), (628.0, 406.0), (656.0, 466.0), (678.0, 556.0), (698.0, 660.0)];

fn rue(p: &Plume, t: f32) {
    p.plein(&boite(-4.0, 446.0, L + 8.0, 360.0), hex(0xA9B1DE), hex(0x5F6EAE));
    // Les pavés, encore mouillés.
    let (mut v, mut y, mut i): (Vec<Piece>, f32, u32) = (Vec::new(), 462.0, 0);
    while y < H {
        let u = (y - 455.0) / 345.0;
        let s = 5.0 + 21.0 * u;
        let (g, d, l) = (if y < 506.0 { -4.0 } else { bord(&GAUCHE, y) }, if y < 470.0 { 384.0 } else { bord(&DROITE, y) }, 1.75 * s);
        v.extend((0..((d - g) / l + 1.0 + des(i, 51)) as u32).map(|j| {
            let (x, c, e) = (g + l * (j as f32 - des(i, 51)), des(i * 97 + j, 52), s * 0.07);
            let (a, b) = (mix(mele(0xB9C0E8, 0x8F9CD4, c), mele(0x8C9AD2, 0x6676B8, c), u), mix(mele(0xA3ACDC, 0x8390CC, c), mele(0x7282C0, 0x5767AA, c), u));
            (poly(&[(x + e, y + s * 0.3), (x + l * 0.14, y + e), (x + l * 0.86, y + e), (x + l - e, y + s * 0.3), (x + l - e, y + s - e), (x + e, y + s - e)]), a, b)
        }));
        (y, i) = (y + s, i + 1);
    }
    semis(p, v);
    // Le ciel d'abricot se couche sur la pierre mouillée.
    for (x, y, rx, ry, a) in [(426.0, 474.0, 70.0, 26.0, 0.75), (250.0, 505.0, 150.0, 22.0, 0.5), (338.0, 600.0, 60.0, 110.0, 0.5), (190.0, 640.0, 90.0, 40.0, 0.34), (420.0, 720.0, 90.0, 74.0, 0.5), (590.0, 752.0, 90.0, 54.0, 0.42)] {
        lueur(p, x, y, rx, ry, voile(0xFFCBA6, a));
    }
    // Les rails : la traverse, et la voie qui descend.
    let rails = [courbe(&[(-4.0, 477.0), (120.0, 477.0), (300.0, 477.0), (372.0, 473.0), (404.0, 460.0), (410.0, 445.0)]), courbe(&[(-4.0, 486.0), (120.0, 486.0), (310.0, 486.0), (396.0, 482.0), (430.0, 466.0), (435.0, 445.0)]),
        courbe(&[(300.0, 478.0), (222.0, 490.0), (184.0, 520.0), (180.0, 560.0), (196.0, 606.0), (240.0, 654.0), (314.0, 700.0), (392.0, 746.0), (456.0, 806.0)]), courbe(&[(326.0, 486.0), (246.0, 496.0), (206.0, 522.0), (201.0, 560.0), (219.0, 604.0), (268.0, 650.0), (348.0, 696.0), (436.0, 742.0), (512.0, 806.0)])];
    semis(p, rails.iter().flat_map(|r| {
        let l = |v: Vec2| 0.8 + 3.4 * (v.y - 470.0).max(0.0) / 330.0;
        let ruban = move |a: Vec2, b: Vec2, k: f32, d: f32| { let n = (b - a).normalize_or_zero().perp(); vec![a + n * (l(a) * k + d * l(a)), b + n * (l(b) * k + d * l(b)), b - n * (l(b) * k - d * l(b)), a - n * (l(a) * k - d * l(a))] };
        r.windows(2).flat_map(move |w| [(ruban(w[0], w[1], 1.0, 0.0), hex(0x4F5E9E), hex(0x4F5E9E)), (ruban(w[0], w[1], 0.42, 0.3), hex(0xE4E6F8), hex(0xFFE0CC))]).collect::<Vec<_>>()
    }));
    // Le trottoir des maisons, puis les deux grands trottoirs : leurs dalles, leur bordure.
    p.plein(&boite(-4.0, 449.0, 388.0, 9.0), hex(0xDCD7EE), hex(0xC3C2E6));
    p.plein(&boite(-4.0, 458.0, 388.0, 3.6), hex(0x8790CB), hex(0x9DA5DA));
    for (table, x, s) in [(&GAUCHE[..], -4.0, 1.0f32), (&DROITE[..], L + 4.0, -1.0)] {
        let q = courbe(&table.iter().map(|v| (v.1, v.0)).collect::<Vec<_>>());
        let ep = |y: f32| 3.0 + 9.0 * (y - 450.0).max(0.0) / 350.0;
        let vers = |d: f32, h: f32| -> Vec<Vec2> { q.iter().map(|v| vec2(v.x - s * d * ep(v.y), v.y + h * ep(v.y))).collect() };
        etoffe(p, &q, &vers(-0.4, 0.9), hex(0x6B79BC), hex(0x5A69AE));
        etoffe(p, &q, &q.iter().map(|v| vec2(x, v.y)).collect::<Vec<_>>(), hex(0xCDCCEA), hex(0xB1B5E0));
        let (mut v, mut y, mut i): (Vec<Piece>, f32, u32) = (Vec::new(), table[0].0, 0);
        while y < H {
            let h = 12.0 + 30.0 * (y - 450.0) / 350.0;
            let (l, m) = (h * 2.1, y + h * 0.5);
            let bout = s * (s * bord(table, y)).min(s * bord(table, y + h)) - s * 1.4 * ep(m);
            let mut u = bord(table, m) - s * (1.3 * ep(m) + l * des(i, 71)) + s * l;
            while (u - x) * s > 0.0 {
                let (a, b) = (u.min(u - s * l), u.max(u - s * l));
                let (a, b) = if s > 0.0 { (a, b.min(bout)) } else { (a.max(bout), b) };
                let c = des(i * 53 + (u.abs() * 0.31) as u32, 72);
                if b > a + 2.0 {
                    v.push((boite(a + 0.8, y + 0.7, b - a - 1.6, h - 1.4), voile([0xE9E2F0, 0xB9BDE6, 0xD9D3EC][(c * 2.99) as usize], 0.55), voile([0xD6D0EA, 0xAAB0DE, 0xC3C3E6][(c * 2.99) as usize], 0.55)));
                }
                u -= s * l;
            }
            (y, i) = (y + h, i + 1);
        }
        semis(p, v);
        etoffe(p, &q, &vers(1.0, 0.0), hex(0xF9E8E4), hex(0xE3DAEE));
        etoffe(p, &vers(1.0, 0.0), &vers(1.25, 0.0), voile(0x6B79BC, 0.5), voile(0x6B79BC, 0.0));
    }
    // Des flaques, où passe un bout de ciel.
    for (x, y, rx, ry) in [(376.0, 676.0, 32.0, 6.0), (598.0, 730.0, 36.0, 7.0), (582.0, 594.0, 34.0, 6.0), (66.0, 652.0, 24.0, 5.0), (110.0, 494.0, 30.0, 3.4), (340.0, 535.0, 24.0, 4.0)] {
        p.plein(&lisse(&[(x - rx, y), (x - rx * 0.6, y - ry * 0.8), (x - rx * 0.1, y - ry * 0.7), (x + rx * 0.4, y - ry), (x + rx, y - ry * 0.2), (x + rx * 0.7, y + ry * 0.7), (x, y + ry), (x - rx * 0.6, y + ry * 0.6)]), hex(0x8FA6E2), hex(0xFFD9BC));
        p.plein(&ellipse(x - rx * 0.2 + 2.0 * (t * 0.5 + x).sin(), y - ry * 0.1, rx * 0.4, ry * 0.12, 0.0, 12), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.8));
    }
}

/// Le toit de zinc, tout devant, et sa gouttière où l'on se pose.
fn zinc(p: &Plume) {
    let p = &p.va(0.0, 8.0);
    p.plein(&poly(&[(196.0, 752.0), (214.0, 752.0), (262.0, 806.0), (230.0, 806.0)]), voile(0x3F4C8C, 0.4), voile(0x3F4C8C, 0.2));
    p.plein(&poly(&[(-4.0, 748.0), (200.0, 748.0), (234.0, 806.0), (-4.0, 806.0)]), hex(0xA9BAE4), hex(0x7F92CC));
    semis(p, (0..7).flat_map(|k| {
        let (a, b) = (2.0 + 32.0 * k as f32, -24.0 + 42.0 * k as f32);
        [(poly(&[(a, 750.0), (a + 5.0, 750.0), (b + 8.0, 806.0), (b, 806.0)]), hex(0x7285C2), hex(0x6476B6)), (poly(&[(a - 2.4, 750.0), (a + 1.4, 750.0), (b + 1.0, 806.0), (b - 4.0, 806.0)]), hex(0xE6EBFB), hex(0xC6D1F2)), (poly(&[(a + 9.0, 753.0), (a + 13.0, 753.0), (b + 17.0, 800.0), (b + 13.0, 800.0)]), voile(0xFFFFFF, 0.2), voile(0xFFFFFF, 0.0))]
    }));
    p.plein(&poly(&[(196.0, 748.0), (203.0, 748.0), (240.0, 806.0), (229.0, 806.0)]), hex(0xDDE4F9), hex(0xAEBCE6));
    // La gouttière, ses colliers, son coude.
    p.plein(&boite(-4.0, 756.0, 200.0, 4.0), voile(0x3F4C8C, 0.35), voile(0x3F4C8C, 0.0));
    p.plein(&arrondi4(-14.0, 741.0, 224.0, 15.0, [2.0, 4.0, 9.0, 2.0]), hex(0xD6DFF8), hex(0x7084C2));
    p.plein(&boite(-4.0, 739.0, 214.0, 4.0), hex(0xF8EDF0), hex(0xCDD6F4));
    semis(p, [30.0f32, 92.0, 154.0].map(|x| (boite(x, 740.0, 6.0, 16.0), hex(0xAEBCE6), hex(0x5F72B2))));
    p.plein(&ellipse(206.0, 747.0, 5.0, 8.6, 0.0, 16), hex(0x5466A6), hex(0x7E90CC));
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    let fini = e.surprise();
    let k = e.depuis.iter().copied().fold(f32::MAX, f32::min);
    let depuis = if fini <= 0.0 { -1.0 } else if e.calme || k >= LONGTEMPS { 99.0 } else { k };
    let feu = |y: f32, sel: u32| -> f32 {
        if depuis < 0.0 { return if des(sel, 61) > 0.988 { 0.3 } else { 0.0 }; }
        sort(part(depuis, 0.6 + 6.0 * ((480.0 - y) / 330.0).clamp(0.0, 1.0) + 1.1 * des(sel, 62), 0.7)) * (0.92 + 0.08 * (t * 0.9 + sel as f32).sin())
    };
    ciel(p, t);
    ville(p, t, &feu);
    rue(p, t);
    zinc(p);
    if fini > 0.0 {
        // Les fenêtres se reflètent dans la rue.
        semis(p, (0..30u32).map(|k| {
            let y = 470.0 + 320.0 * des(k, 81);
            let x = bord(&GAUCHE, y).max(20.0) + (bord(&DROITE, y) - bord(&GAUCHE, y)) * des(k, 82);
            let c = voile(0xFFD98C, 0.5 * fini * (0.7 + 0.3 * (t * 0.8 + k as f32).sin()));
            (ellipse(x, y, 5.0 + 9.0 * des(k, 83), 1.3 + 0.8 * des(k, 84), 0.0, 8), c, c)
        }));
    }
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    // Un balcon fleuri entre dans le cadre : en bas ses géraniums, en haut le lierre du voisin qui pend.
    p.plein(&poly(&[(-4.0, 789.0), (134.0, 789.0), (129.0, 806.0), (-4.0, 806.0)]), hex(0xE59A92), hex(0xB66F86));
    p.plein(&boite(-4.0, 786.0, 142.0, 5.0), hex(0xFFC9B4), hex(0xEBA6A0));
    let feuille = |x: f32, y: f32, r: f32, a: f32, c: f32| (ellipse(x, y, r, r * 0.72, a, 8), mele(0x8CC4B0, 0x6CA8AE, c), mele(0x5C95A0, 0x4C7C9C, c));
    semis(p, (0..30u32).map(|k| { let c = des(k, 91); feuille(-2.0 + 4.7 * k as f32, 786.0 - 9.0 * des(k, 92) + 0.8 * (t * 0.8 + k as f32).sin(), 6.0 + 3.0 * c, 3.0 * des(k, 93), c) })
        .chain((0..9u32).flat_map(|k| {
            let (x, y) = (6.0 + 14.6 * k as f32 + 1.3 * (t * 0.7 + k as f32 * 0.8).sin(), 776.0 - 5.0 * des(k, 94));
            let (a, b) = [(0xFFB1A6, 0xEF7480), (0xFFF4EA, 0xF6CFCB), (0xFFC3CC, 0xF08FA8)][(k % 3) as usize];
            (0..7u32).map(move |j| { let v = Vec2::from_angle(j as f32 * 0.9 + k as f32) * if j == 6 { 0.0 } else { 5.4 }; (ellipse(x + v.x, y + v.y * 0.8, 4.0, 3.6, 0.0, 8), hex(a), hex(b)) })
        })));
    semis(p, (0..5u32).flat_map(|k| {
        let (x, n) = (L + 1.0 - 12.0 * k as f32, 9 - k - k / 2);
        let brin = move |i: f32| vec2(x + (0.5 * i + 0.09 * i * i) * (t * 0.6 + k as f32 * 0.9 - 0.2 * i).sin(), -4.0 + 11.0 * i);
        (0..n).flat_map(move |i| [-1.0f32, 1.0].map(|s| { let (v, c) = (brin(i as f32), des(k * 11 + i, 95)); feuille(v.x + s * 4.4, v.y + 2.0 * s, 6.4 - 0.34 * i as f32, s * 0.7, c) }))
    }));
}

// --- Les objets ---


fn clocher(p: &Plume, vie: Option<f32>) {
    let (pierre, rose, ardoise, nuit) = (hex(0xFFF3E0), hex(0xE0C8D0), hex(0x8CA2E4), hex(0x5064B0));
    let ombre = voile(0x6A5C9C, 0.22);
    // Des hirondelles tournent autour de la flèche.
    for k in 0..4 {
        let Some(t) = vie else { break };
        let a = t * 0.55 + k as f32 * 1.7;
        let (x, y, b) = (57.0 * a.cos(), -240.0 + 9.0 * k as f32 + 9.0 * a.sin(), 3.4 * (t * 6.0 + k as f32).sin());
        let l = ((x.abs() - 20.0) / 14.0).clamp(0.01, 1.0);
        p.crayon(&courbe(&[(x - 8.0 * l, y - 3.0 - b), (x - 3.0 * l, y - 2.0), (x, y), (x + 3.0 * l, y - 2.0), (x + 8.0 * l, y - 3.0 - b)]), 2.4 * l);
    }
    // La nef, derrière ; la tourelle de l'escalier.
    p.forme(&doux(&[(18.0, -60.0), (61.0, -60.0), (61.0, 0.0), (18.0, 0.0)], 3.0), pierre, rose);
    p.plein(&boite(37.0, -58.0, 6.0, 56.0), ombre, ombre);
    p.trait_de(3.0).forme(&arche(50.0, -14.0, 13.0, 30.0), hex(0xFFE6A0), hex(0xF7A77C));
    p.crayon(&poly(&[(50.0, -43.0), (50.0, -15.0)]), 2.0);
    p.forme(&doux(&[(14.0, -98.0), (47.0, -98.0), (66.0, -57.0), (14.0, -57.0)], 5.0), ardoise, nuit);
    p.forme(&doux(&[(-59.0, 0.0), (-58.0, -88.0), (-32.0, -88.0), (-32.0, 0.0)], 3.0), pierre, rose);
    p.forme(&doux(&[(-64.0, -86.0), (-45.0, -130.0), (-26.0, -86.0)], 5.0), ardoise, nuit);
    p.trait_de(2.8).forme(&arche(-46.0, -56.0, 9.0, 18.0), hex(0x6F80C2), hex(0x4F5FA6));
    // Le fût : ses chaînes d'angle, ses bandeaux, son ombre.
    p.forme(&poly(&[(-37.0, 0.0), (-33.0, -172.0), (33.0, -172.0), (37.0, 0.0)]), pierre, rose);
    p.plein(&poly(&[(17.0, -2.0), (17.0, -170.0), (31.0, -170.0), (34.6, -2.0)]), ombre, ombre);
    semis(p, (0..11).flat_map(|k| {
        let (y, l) = (-20.0 - 13.6 * k as f32, if k % 2 == 0 { 9.0 } else { 6.0 });
        let e = 35.0 + 4.0 * y / 172.0;
        [(boite(-e, y, l, 7.0), voile(0xD9A9A6, 0.55), voile(0xD9A9A6, 0.55)), (boite(e - l, y, l, 7.0), voile(0x9A84B4, 0.5), voile(0x9A84B4, 0.5))]
    }).chain([(-14.0f32, -28.0f32), (12.0, -52.0), (-18.0, -58.0), (22.0, -124.0), (-24.0, -140.0)].map(|(x, y)| (boite(x, y, 9.0, 4.0), voile(0xC9A2B0, 0.5), voile(0xC9A2B0, 0.5)))));
    let q3 = p.trait_de(3.2);
    q3.forme(&arrondi(-43.0, -9.0, 86.0, 9.0, 3.0), hex(0xF3DFDC), hex(0xBFAFCB));
    for (y, e) in [(-73.0, 37.0), (-118.0, 36.0)] {
        q3.forme(&arrondi(-e, y, 2.0 * e, 6.0, 2.4), hex(0xFFFBF0), hex(0xE3CDD2));
    }
    // La porte.
    q3.forme(&arche(0.0, -9.0, 30.0, 46.0), hex(0xFFE9D2), hex(0xD9BCC4));
    q3.forme(&arche(0.0, -9.0, 20.0, 38.0), hex(0xC68868), hex(0x8E5C5E));
    p.crayon(&poly(&[(0.0, -46.0), (0.0, -10.0)]), 2.0);
    p.rond(3.6, -24.0, 1.7, hex(0xFFD98A));
    // L'horloge sans chiffres : une aiguille fait sa minute en vingt secondes.
    q3.forme(&ellipse(0.0, -94.0, 21.0, 21.0, 0.0, 28), hex(0xFFE08E), hex(0xE09A4C));
    p.trait_de(2.6).forme(&ellipse(0.0, -94.0, 16.6, 16.6, 0.0, 26), hex(0xFFFDF4), hex(0xF1E4E6));
    semis(p, (0..12).map(|k| { let v = Vec2::from_angle(k as f32 * TAU / 12.0); let r = if k % 3 == 0 { 1.6 } else { 0.9 }; (ellipse(13.0 * v.x, -94.0 + 13.0 * v.y, r, r, 0.0, 6), p.encre, p.encre) }));
    let m = vie.map_or(0.0, |t| t * TAU / 20.0);
    for (a, l, e) in [(m / 12.0 - 0.72, 8.0, 3.2), (m + 0.62, 11.6, 2.4)] {
        p.crayon(&poly(&[(0.0, -94.0), (l * f32::sin(a), -94.0 - l * f32::cos(a))]), e);
    }
    p.rond(0.0, -94.0, 2.4, hex(0xEE7A66));
    // La chambre de la cloche, et la cloche qui se balance.
    q3.forme(&arche(0.0, -121.0, 37.0, 45.0), hex(0x5C6BB4), hex(0x3F4A8A));
    let c = p.trait_de(3.0).plie(vec2(0.0, -161.0), 0.34 * onde(vie, 2.2, 0.0), 1.0, 1.0);
    let b = p.trait_de(3.0).plie(vec2(0.0, -161.0), 0.5 * onde(vie, 2.2, -0.5), 1.0, 1.0);
    b.forme(&ellipse(0.0, -130.0, 3.6, 3.6, 0.0, 12), hex(0xD9914E), hex(0xB86E40));
    c.forme(&lisse(&[(-13.0, -133.0), (-9.0, -140.0), (-7.0, -153.0), (0.0, -159.0), (7.0, -153.0), (9.0, -140.0), (13.0, -133.0), (0.0, -131.0)]), hex(0xFFE796), hex(0xE09A48));
    c.ligne(&courbe(&[(-4.0, -152.0), (-6.0, -141.0)]), 2.6, voile(0xFFFFFF, 0.85));
    p.trait_de(3.0).tige(&poly(&[(-18.0, -127.0), (18.0, -127.0)]), 1.6, hex(0xF3DFDC));
    // La corniche, la flèche et ses ardoises.
    let fleche = |y: f32| { let u = ((-180.0 - y) / 72.0).clamp(0.0, 1.0); 2.4 + 39.0 * (1.0 - u).powf(1.45) };
    let bord: Vec<Vec2> = (0..=9).map(|i| -180.0 - 72.0 * i as f32 / 9.0).map(|y| vec2(-fleche(y), y)).collect();
    let tour: Vec<Vec2> = [vec2(-36.0, -174.0)].into_iter().chain(bord.iter().copied()).chain(bord.iter().rev().map(|v| vec2(-v.x, v.y))).chain([vec2(36.0, -174.0)]).collect();
    creux(p, &tour, ardoise, nuit);
    semis(p, (0..7).flat_map(|i| {
        let y = -183.0 - 9.0 * i as f32;
        let (e, n) = (fleche(y) - 2.6, (7 - i * 3 / 4).max(2));
        (0..n).map(move |j| {
            let (l, x) = (2.0 * e / n as f32, e * (2.0 * j as f32 / n as f32 - 1.0));
            let c = if x + l * 0.5 > e * 0.3 { voile(0x35458C, 0.3) } else if (i + j) % 2 == 0 { voile(0xC2D2FA, 0.4) } else { voile(0x6D82CC, 0.5) };
            (poly(&[(x + 0.7, y - 6.6), (x + l - 0.7, y - 6.6), (x + l - 0.7, y - 1.6), (x + l * 0.5, y + 0.8), (x + 0.7, y - 1.6)]), c, c)
        }).collect::<Vec<_>>()
    }));
    q3.forme(&poly(&[(-8.0, -188.0), (-8.0, -201.0), (0.0, -211.0), (8.0, -201.0), (8.0, -188.0)]), pierre, rose);
    p.plein(&arche(0.0, -189.0, 7.4, 13.0), hex(0x4F5FA6), hex(0x4F5FA6));
    p.forme(&arrondi(-42.0, -181.0, 84.0, 10.0, 3.6), hex(0xFFFBF0), hex(0xD9C2CE));
    // La girouette : une flèche et un chat qui s'étire, tournés par le vent.
    q3.forme(&ellipse(0.0, -254.0, 4.4, 4.4, 0.0, 14), hex(0xFFE9A6), hex(0xE09A4C));
    let (o, d) = (hex(0xFFE9A6), hex(0xF0A650));
    let g = q3.plie(vec2(0.0, -262.0), 0.0, vie.map_or(1.0, |t| 0.9 + 0.1 * (t * 0.8).sin()), 1.0);
    soude(&g.trait_de(2.8), |g| {
        g.forme(&boite(-17.0, -264.6, 32.0, 4.0), o, d);
        g.forme(&lisse(&[(13.0, -270.0), (25.0, -262.6), (13.0, -255.0), (15.0, -262.6)]), o, d);
        g.forme(&lisse(&[(-23.0, -269.0), (-14.0, -265.0), (-14.0, -260.0), (-23.0, -256.0), (-19.0, -262.6)]), o, d);
        g.forme(&lisse(&[(-8.0, -264.0), (-7.0, -272.0), (-1.0, -278.0), (5.0, -277.0), (8.0, -270.0), (8.0, -264.0)]), o, d);
        g.forme(&ellipse(6.0, -281.0, 6.4, 5.8, 0.0, 14), o, o);
        for x in [0.8f32, 11.2] { g.forme(&doux(&[(x - 3.4, -282.0), (x, -289.6), (x + 3.4, -282.0)], 2.4), o, o); }
        membre(g, &courbe(&[(-6.0, -266.0), (-13.0, -269.0), (-13.0, -277.0), (-9.0, -281.0)]), |_| 3.4, d, o);
    });
    // Le soir pose un peu d'or sur le côté gauche.
    p.ligne(&poly(&[(-29.0, -164.0), (-32.6, -16.0)]), 3.0, voile(0xFFD9A8, 0.9));
    p.ligne(&courbe(&[(-34.0, -186.0), (-20.0, -206.0), (-11.0, -226.0)]), 2.8, voile(0xFFE3C4, 0.75));
    p.ligne(&poly(&[(-54.0, -80.0), (-54.8, -10.0)]), 2.6, voile(0xFFD9A8, 0.8));
}

fn tramway(p: &Plume, vie: Option<f32>) {
    let (rouge, grenat, creme, sable) = (hex(0xFA8A7C), hex(0xCB4A62), hex(0xFFFAEA), hex(0xF1DCC8));
    let l = 0.5 + 0.5 * onde(vie, 4.4, 0.0);
    if vie.is_some() { lueur(p, 118.0, -40.0, 40.0 + 6.0 * l, 30.0, voile(0xFFF0B0, 0.7 + 0.2 * l)); }
    // Les roues et leur bogie ne bougent pas ; la caisse tremble un peu.
    p.trait_de(3.8).forme(&arrondi(-88.0, -25.0, 176.0, 17.0, 6.0), hex(0x7E8DC4), hex(0x51609C));
    let a = vie.map_or(0.0, |t| t * 1.6);
    for x in [-68.0f32, -40.0, 40.0, 68.0] {
        p.trait_de(3.8).forme(&ellipse(x, -11.0, 11.5, 11.5, 0.0, 20), hex(0x9AA8D6), hex(0x5F6EAA));
    }
    semis(p, [-68.0f32, -40.0, 40.0, 68.0].into_iter().flat_map(|x| {
        let v = Vec2::from_angle(a) * 8.6;
        [(ellipse(x, -11.0, 5.8, 5.8, 0.0, 14), p.encre, p.encre), (ellipse(x, -11.0, 3.6, 3.6, 0.0, 12), hex(0xF1EEF8), hex(0xBCC4E2)), (brin((x - v.x, -11.0 - v.y), (x + v.x, -11.0 + v.y), 1.6), p.encre, p.encre)]
    }));
    let q = p.va(0.7 * onde(vie, 0.37, 0.0), 0.9 * onde(vie, 0.53, 0.0)).plie(vec2(0.0, -20.0), 0.005 * onde(vie, 2.7, 0.0), 1.0, 1.0);
    let (q3, q4) = (q.trait_de(3.2), q.trait_de(3.8));
    // La perche tient au fil ; de temps en temps, une étincelle douce.
    let (pied, tete) = ((22.0, -143.0), (-56.0, -188.0));
    barre(&p.trait_de(3.0), pied, tete, 2.4, 0xAEBCE6, 0x7182BC);
    barre(&p.trait_de(3.0), (22.0, -143.0), (2.0, -146.0), 1.8, 0xAEBCE6, 0x7182BC);
    p.trait_de(3.0).forme(&ellipse(tete.0, tete.1, 4.4, 4.4, 0.0, 12), hex(0xFFE9A6), hex(0xE09A4C));
    let e = geste(vie, 3.4, 0.9, 0.0) + 0.7 * geste(vie, 5.3, 0.7, 1.9);
    if e > 0.0 {
        lueur(p, tete.0, tete.1 - 3.0, 26.0 * e, 24.0 * e, voile(0xFFF3B8, 0.8 * e));
        semis(p, (0..7).map(|k| { let v = Vec2::from_angle(k as f32 * 0.9 + 0.3); let r = 6.0 + 11.0 * e * (0.6 + 0.4 * des(k, 7)); (brin((tete.0 + v.x * 6.0, tete.1 - 3.0 + v.y * 6.0), (tete.0 + v.x * r, tete.1 - 3.0 + v.y * r), 2.0), voile(0xFFE27A, e.min(1.0)), voile(0xFFC24E, e.min(1.0))) }));
    }
    // Le lanterneau, le toit, les tampons.
    q4.forme(&arrondi4(-72.0, -144.0, 144.0, 20.0, [9.0, 9.0, 2.0, 2.0]), hex(0xFFE8CC), hex(0xE6BFB4));
    semis(&q, (0..8).flat_map(|k| { let x = -62.0 + 16.2 * k as f32; [(boite(x - 1.2, -138.2, 12.4, 8.4), p.encre, p.encre), (boite(x, -137.0, 10.0, 6.0), hex(0xFFEFB0), hex(0xFFC76C))] }));
    q4.forme(&lisse(&[(-112.0, -112.0), (-104.0, -122.0), (-60.0, -129.0), (0.0, -131.0), (60.0, -129.0), (104.0, -122.0), (112.0, -112.0), (60.0, -109.0), (-60.0, -109.0)]), rouge, grenat);
    semis(&q, fil(&courbe(&[(-92.0, -119.0), (-50.0, -124.0), (6.0, -125.0)]), 3.0, voile(0xFFFFFF, 0.6)));
    for s in [-1.0f32, 1.0] {
        q3.forme(&arrondi(s * 118.0 - 8.0, -34.0, 16.0, 11.0, 4.0), hex(0xC9D3F0), hex(0x7F8FC4));
    }
    // La caisse : crème en haut, rouge en bas, un filet d'or.
    let caisse = arrondi4(-113.0, -114.0, 226.0, 94.0, [10.0, 14.0, 12.0, 10.0]);
    q.forme(&caisse, creme, sable);
    let bas = bords(&[&[(-111.0, -58.0), (-60.0, -56.0), (40.0, -56.0), (84.0, -52.0), (111.0, -40.0)], &[(111.0, -40.0), (110.0, -28.0), (101.0, -22.0)], &[(101.0, -22.0), (-103.0, -22.0)], &[(-103.0, -22.0), (-110.0, -26.0), (-111.0, -34.0)]]);
    q.plein(&bas, rouge, grenat);
    semis(&q, fil(&courbe(&[(-111.0, -59.0), (-60.0, -57.0), (40.0, -57.0), (84.0, -53.0), (111.0, -41.0)]), 3.4, hex(0xFFD681)).chain(fil(&poly(&[(-100.0, -31.0), (8.0, -31.0)]), 2.0, voile(0xFFE0C8, 0.7))));
    // Un écusson sans texte.
    q3.forme(&ellipse(-40.0, -43.0, 9.6, 9.6, 0.0, 18), creme, sable);
    // Les vitres éclairées et leurs voyageurs.
    let (h, b) = (mele(0xFFF0B0, 0xFFF8D2, l), mele(0xFFCB70, 0xFFDC96, l));
    for (k, x) in [-103.0f32, -66.0, -29.0].into_iter().enumerate() {
        let v = arrondi(x, -105.0, 32.0, 38.0, 6.0);
        q3.forme(&v, h, b);
        let (g, c, i) = [(0u8, (0xFFFFFF, 0xE6DEEC), 0x8FA6E6), (1, (0xD0A284, 0xA87662), 0x7FCDB8), (2, (0xAEB4D8, 0x8088B8), 0xF6A65E)][k];
        passager(&q, x + 16.0, -79.0 + 0.8 * onde(vie, 0.9, k as f32), -68.6, g, c, i, vie);
        cercle(&q, &v, 3.2);
    }
    // La porte à deux battants, puis la cabine du conducteur.
    q3.forme(&arrondi4(11.0, -106.0, 34.0, 84.0, [7.0, 7.0, 2.0, 2.0]), rouge, grenat);
    for x in [14.6f32, 30.0] { q.trait_de(2.6).forme(&arrondi(x, -101.0, 11.4, 46.0, 4.0), h, b); }
    barre(&q.trait_de(2.0), (24.4, -48.0), (24.4, -36.0), 1.4, 0xFFE9A6, 0xE09A4C);
    let v = arrondi4(56.0, -105.0, 49.0, 42.0, [6.0, 12.0, 6.0, 6.0]);
    q3.forme(&v, h, b);
    passager(&q, 80.0, -79.0, -64.6, 3, (0xF3D2A4, 0xC08A66), 0x5F74C0, vie);
    q.trait_de(2.6).forme(&bords(&[&[(70.4, -86.0), (71.0, -93.0), (80.0, -96.6), (89.0, -93.0), (90.0, -87.0)], &[(90.0, -87.0), (96.0, -84.6), (80.0, -85.6), (70.4, -86.0)]]), hex(0x7489D4), hex(0x4C5EA8));
    cercle(&q, &v, 3.2);
    cercle(&q, &caisse, 4.5);
    // Le phare.
    q3.forme(&ellipse(108.0, -40.0, 9.6, 10.6, 0.0, 20), hex(0xFFFDEB), hex(0xFFD682));
    // L'étoile de l'écusson, le joint de la porte, les reflets.
    let blanc = |k: f32| voile(0xFFFFFF, k);
    semis(&q, [(etoile(-40.0, -43.0, 6.4, 0.48, 5, 0.0), hex(0xFFC45A), hex(0xEE9444)), (ellipse(105.6, -44.0, 3.0, 2.4, 0.0, 10), WHITE, WHITE), (boite(26.7, -104.0, 2.6, 80.0), p.encre, p.encre), (boite(16.6, -96.0, 2.2, 19.0), blanc(0.8), blanc(0.8)), (boite(32.0, -96.0, 2.2, 19.0), blanc(0.8), blanc(0.8))]
        .into_iter().chain([-103.0f32, -66.0, -29.0, 56.0].map(|x| (poly(&[(x + 4.0, -102.0), (x + 12.0, -102.0), (x + 3.0, -82.0), (x + 3.0, -100.0)]), blanc(0.5), blanc(0.25)))));
}

/// Le profil de l'enveloppe, de son sommet (0) à son col (1) : sa demi-largeur et sa hauteur.
fn galbe(v: f32) -> (f32, f32) {
    if v < 0.5 {
        let a = v * PI;
        (90.0 * a.sin(), -156.0 - 89.0 * a.cos())
    } else {
        let w = 2.0 * v - 1.0;
        (17.0 + 73.0 * (0.4 * (w * PI * 0.5).cos() + 0.3 * (1.0 + (w * PI).cos())), -156.0 + 82.0 * w)
    }
}

fn montgolfiere(p: &Plume, vie: Option<f32>) {
    let q = p.va(0.0, 4.5 * onde(vie, 6.4, 0.0)).plie(vec2(0.0, -150.0), 0.022 * onde(vie, 5.2, 1.0), 1.0, 1.0);
    let (q3, souffle) = (q.trait_de(3.0), geste(vie, 4.6, 2.2, 0.0));
    // Les cordes, puis l'enveloppe : dix fuseaux, chacun entre deux méridiens.
    comble(&q, &[(-16.0, -70.0), (16.0, -70.0), (22.0, -36.0), (-22.0, -36.0)]);
    let cote: Vec<Vec2> = (0..=30).map(|i| galbe(i as f32 / 30.0)).map(|(r, y)| vec2(r, y)).collect();
    let tour: Vec<Vec2> = cote.iter().copied().chain(cote.iter().rev().map(|v| vec2(-v.x, v.y))).collect();
    q.forme(&tour, hex(0xFFC27C), hex(0xF08A70));
    let point = |u: f32, v: f32| { let ((r, y), a) = (galbe(v), u * PI * 0.5); vec2(r * a.sin(), y + 9.0 * a.cos() * (v * PI).sin()) };
    let meridien = |u: f32, a: f32, b: f32| -> Vec<Vec2> { (0..=17).map(|i| point(u, a + (b - a) * i as f32 / 17.0)).collect() };
    let teintes = [(0xFF9E8E, 0xE96A74), (0xFFF6E2, 0xF6DCC4), (0xFFD67E, 0xF7A95A), (0xFFF6E2, 0xF6DCC4), (0x9FE2D6, 0x5EB9BC)];
    for k in 0..10 {
        let (a, b) = teintes[(k + 3) % 5];
        let u = k as f32 / 5.0 - 1.0;
        etoffe(&q, &meridien(u, 0.0, 1.0), &meridien(u + 0.2, 0.0, 1.0), hex(a), mele(a, b, 0.55));
    }
    // Une ceinture bleu nuit semée d'or, un feston au-dessus.
    let ligne = |v: f32| -> Vec<Vec2> { (0..=20).map(|i| point(i as f32 / 10.0 - 1.0, v)).collect() };
    etoffe(&q, &ligne(0.5), &ligne(0.645), hex(0x8093E6), hex(0x5D6EC4));
    let feston: Vec<Vec2> = (0..=40).map(|i| point(i as f32 / 20.0 - 1.0, 0.5 - 0.045 * (i as f32 * PI / 4.0).sin().abs())).collect();
    etoffe(&q, &feston, &(0..=40).map(|i| point(i as f32 / 20.0 - 1.0, 0.5)).collect::<Vec<_>>(), hex(0xFFE49A), hex(0xFFD070));
    semis(&q, ligne(0.5).windows(2).chain(ligne(0.645).windows(2)).map(|w| (brin((w[0].x, w[0].y), (w[1].x, w[1].y), 2.6), hex(0xFFE9A6), hex(0xFFE9A6))).collect::<Vec<_>>().into_iter().chain((0..9).map(|k| {
        let u = -0.8 + 0.2 * k as f32;
        let (c, l) = (point(u, 0.572), 0.35 + 0.65 * (u * PI * 0.5).cos());
        (ellipse(c.x, c.y, 5.6 * l, 5.6, 0.0, 10), hex(0xFFF3C4), hex(0xFFC860))
    })));
    // Le volume : les coutures, le jour à gauche, l'ombre à droite, le feu dedans.
    for k in 1..10 { q.crayon(&meridien(k as f32 / 5.0 - 1.0, 0.02, 1.0), 1.7); }
    etoffe(&q, &meridien(0.42, 0.04, 1.0), &meridien(0.995, 0.04, 1.0), voile(0x4A3C8C, 0.0), voile(0x4A3C8C, 0.36));
    q.ligne(&meridien(-0.66, 0.17, 0.38), 7.0, voile(0xFFFFFF, 0.65));
    q.ligne(&meridien(-0.66, 0.42, 0.45), 6.0, voile(0xFFFFFF, 0.6));
    if vie.is_some() {
        lueur(&q, 0.0, -100.0, 48.0 + 14.0 * souffle, 44.0 + 16.0 * souffle, voile(0xFFF0A8, 0.35 + 0.45 * souffle));
    }
    cercle(&q, &tour, 4.5);
    q3.forme(&arrondi(-9.0, -245.0 - 3.0, 18.0, 8.0, 3.6), hex(0xFFE9A6), hex(0xE9A254));
    // Le col, le brûleur et sa flamme.
    let f = 1.0 + 0.9 * souffle + 0.08 * onde(vie, 0.31, 0.0);
    q3.forme(&poly(&[(-17.6, -76.0), (17.6, -76.0), (15.4, -67.0), (-15.4, -67.0)]), hex(0x8093E6), hex(0x5D6EC4));
    for (a, b) in [(-15.0f32, -22.0f32), (15.0, 22.0), (-6.0, -9.0), (6.0, 9.0)] {
        q.crayon(&poly(&[(a, -67.0), (b, -37.0)]), 2.4);
    }
    for (k, a, b) in [(1.0f32, 0xFFC25Eu32, 0xF7844Eu32), (0.55, 0xFFFDE6, 0xFFE08A)] {
        q.plein(&lisse(&[(-5.4 * k, -58.0), (-7.4 * k, -66.0), ((-2.6 + onde(vie, 0.7, 0.0)) * k, -64.0 - 14.0 * f * k), (0.6, -66.0 - 20.0 * f * k), (3.6 * k, -65.0 - 12.0 * f * k), (7.0 * k, -67.0), (5.4 * k, -58.0)]), hex(a), hex(b));
    }
    q.trait_de(2.6).forme(&arrondi(-8.0, -60.0, 16.0, 6.0, 2.4), hex(0xC9D3F0), hex(0x7F8FC4));
    // Surprise : une souris guette les toits à la longue-vue.
    if let Some(t) = vie {
        let k = sort(((t * 0.8).sin() * 0.9 + 0.75).clamp(0.0, 1.0));
        let m = q.va(3.0, 18.0 * (1.0 - k));
        passager(&m, -3.0, -45.6, -34.0, 4, (0xE8E7F7, 0xB9BADF), 0xF69C92, vie);
        barre(&m.trait_de(2.4).plie(vec2(4.0, -46.0), -0.1 + 0.1 * (t * 0.8).cos(), 1.0, 1.0), (6.0, -46.0), (21.0, -50.0), 3.4, 0xFFE9A6, 0xE09A4C);
    }
    // La nacelle d'osier, ses sacs de lest.
    q.trait_de(4.0).forme(&bords(&[&[(-25.0, -36.0), (-22.0, -12.0), (-19.0, 0.0)], &[(-19.0, 0.0), (19.0, 0.0)], &[(19.0, 0.0), (22.0, -12.0), (25.0, -36.0)]]), hex(0xEFC08C), hex(0xB97C5C));
    osier(&q, 0.0, -31.0, (7, 4), 6.4, 7.2);
    membre(&q3, &poly(&[(-26.0, -37.0), (26.0, -37.0)]), |_| 9.0, hex(0xFFE3B8), hex(0xD9A074));
    for x in [-24.0f32, 24.0] {
        q3.forme(&lisse(&[(x - 3.0, -29.0), (x + 3.0, -29.0), (x + 6.4, -17.0), (x, -11.0), (x - 6.4, -17.0)]), hex(0xFFA795), hex(0xD9606A));
    }
}

/// La fonte bleue des réverbères.
const FONTE: (u32, u32) = (0x8FA2E0, 0x4C5CA6);

fn reverbere(p: &Plume, vie: Option<f32>) {
    let (a, b) = (hex(FONTE.0), hex(FONTE.1));
    let (q3, q4) = (p.trait_de(3.2), p.trait_de(4.0));
    let l = 0.5 + 0.5 * onde(vie, 3.6, 0.0);
    if vie.is_some() { lueur(p, 0.0, -238.0, 96.0 + 16.0 * l, 92.0 + 16.0 * l, voile(0xFFE08A, 0.62 + 0.2 * l)); }
    // Le socle à moulures, le fût cannelé et ses bagues.
    p.forme(&bords(&[&[(-20.0, -10.0), (-17.0, -22.0), (-10.0, -32.0), (-8.6, -72.0)], &[(-8.6, -72.0), (8.6, -72.0)], &[(8.6, -72.0), (10.0, -32.0), (17.0, -22.0), (20.0, -10.0)]]), a, b);
    q4.forme(&arrondi(-25.0, -12.0, 50.0, 12.0, 4.0), a, b);
    membre(&q4, &poly(&[(0.0, -70.0), (0.0, -140.0), (0.0, -210.0)]), |k| 14.0 - 3.0 * k, b, a);
    p.ligne(&poly(&[(-2.0, -206.0), (-2.6, -84.0)]), 2.6, voile(0xE6EDFF, 0.75));
    p.ligne(&courbe(&[(-4.0, -66.0), (-5.0, -34.0), (-11.0, -20.0)]), 2.6, voile(0xE6EDFF, 0.7));
    p.crayon(&poly(&[(3.4, -66.0), (4.0, -34.0)]), 1.8);
    for (y, e) in [(-77.0, 11.0), (-128.0, 8.4), (-201.0, 9.4)] {
        q3.forme(&arrondi(-e, y, 2.0 * e, 7.0, 3.0), hex(0xFFE9A6), hex(0xE09A4C));
    }
    // La barre où l'on appuyait l'échelle ; de l'autre côté, une volute et sa suspension fleurie.
    barre(&q3, (-6.0, -186.0), (-25.0, -186.0), 2.4, FONTE.0, FONTE.1);
    q3.forme(&ellipse(-27.0, -186.0, 4.4, 4.4, 0.0, 14), hex(0xFFE9A6), hex(0xE09A4C));
    membre(&q3, &courbe(&[(4.0, -164.0), (13.0, -180.0), (26.0, -186.0), (34.0, -180.0)]), |_| 5.6, b, a);
    comble(p, &[(4.0, -184.0), (30.0, -184.0), (30.0, -176.0), (4.0, -160.0)]);
    let c = p.plie(vec2(33.0, -180.0), 0.09 * onde(vie, 3.2, 0.6), 1.0, 1.0);
    for x in [-10.0f32, 10.0] { c.crayon(&poly(&[(33.0, -178.0), (33.0 + x, -156.0)]), 2.0); }
    comble(&c, &[(33.0, -180.0), (45.0, -152.0), (21.0, -152.0)]);
    c.trait_de(3.2).forme(&bords(&[&[(20.0, -152.0), (46.0, -152.0)], &[(46.0, -152.0), (42.0, -140.0), (33.0, -135.0), (24.0, -140.0), (20.0, -152.0)]]), hex(0xEFC08C), hex(0xB97C5C));
    c.trait_de(3.2).forme(&bosses(33.0, -157.0, 16.0, 9.6, 7, 0.16, 0.6), hex(0xA6DDB8), hex(0x5AA596));
    semis(&c, [(24.0f32, -157.0f32, 0usize), (33.0, -161.0, 1), (42.0, -157.0, 0), (28.0, -151.0, 2), (38.0, -151.6, 1), (33.0, -154.0, 0)].into_iter().flat_map(|(x, y, k)| {
        let (a, b) = [(0xFFB3AE, 0xF07C86), (0xFFF3E0, 0xFBD9C8), (0xFFDC8A, 0xF6B056)][k];
        [(ellipse(x, y, 4.6, 4.2, 0.0, 8), hex(a), hex(b)), (ellipse(x, y, 1.5, 1.5, 0.0, 6), hex(0xFFE9A0), hex(0xF2A852))]
    }));
    // La lanterne : son culot, ses verres, son chapeau.
    q4.forme(&bords(&[&[(-6.0, -207.0), (-9.0, -213.0), (-17.0, -218.0)], &[(-17.0, -218.0), (-16.6, -223.0)], &[(-16.6, -223.0), (16.6, -223.0)], &[(16.6, -223.0), (17.0, -218.0)], &[(17.0, -218.0), (9.0, -213.0), (6.0, -207.0)]]), a, b);
    p.forme(&poly(&[(-15.0, -218.0), (-24.0, -259.0), (24.0, -259.0), (15.0, -218.0)]), mele(0xFFF3BE, 0xFFFBE2, l), mele(0xFFC766, 0xFFD988, l));
    lueur(p, 0.0, -236.0, 13.0, 18.0, voile(0xFFFFFF, 0.8 + 0.2 * l));
    p.plein(&lisse(&[(0.0, -222.0), (-5.6, -229.0), (-4.0, -237.0), (0.0, -246.0), (4.0, -237.0), (5.6, -229.0)]), hex(0xFFFFFF), hex(0xFFEBA8));
    p.crayon(&poly(&[(-5.0, -219.0), (-8.6, -258.0)]), 2.2);
    p.crayon(&poly(&[(5.0, -219.0), (8.6, -258.0)]), 2.2);
    p.plein(&poly(&[(-19.0, -254.0), (-13.0, -254.0), (-10.6, -230.0), (-14.0, -230.0)]), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.3));
    p.forme(&bords(&[&[(-30.0, -258.0), (-18.0, -266.0), (-8.0, -277.0)], &[(-8.0, -277.0), (8.0, -277.0)], &[(8.0, -277.0), (18.0, -266.0), (30.0, -258.0)], &[(30.0, -258.0), (26.0, -253.0)], &[(26.0, -253.0), (-26.0, -253.0)]]), a, b);
    p.ligne(&courbe(&[(-21.0, -261.6), (-12.0, -268.0), (-7.0, -273.0)]), 2.6, voile(0xE6EDFF, 0.8));
    q3.forme(&ellipse(0.0, -281.0, 5.0, 5.0, 0.0, 14), hex(0xFFE9A6), hex(0xE09A4C));
    // Un papillon de nuit tourne autour.
    if let Some(t) = vie {
        let a = t * 0.9;
        let (x, y) = (37.0 * a.cos() + 4.0 * (t * 2.3).sin(), -240.0 + 24.0 * (a * 2.0).sin() + 3.0 * (t * 3.1).cos());
        let m = p.va(x, y).plie(Vec2::ZERO, 0.5 * (a * 2.0).cos(), 1.0, 1.0);
        let b = 0.45 + 0.55 * (t * 9.0).sin().abs();
        for (s, dy, l) in [(-1.0f32, -3.0f32, 6.8f32), (1.0, -3.0, 6.8), (-1.0, 4.0, 4.8), (1.0, 4.0, 4.8)] {
            m.trait_de(2.0).forme(&ellipse(s * (0.84 * l + 0.6) * b, dy, l * b, l * 0.72, s * dy * 0.12, 12), hex(0xFFF6E2), hex(0xF1D2E0));
        }
        m.crayon(&poly(&[(0.0, -5.0), (0.0, 6.0)]), 3.0);
        m.crayon(&poly(&[(-3.4, -10.0), (0.0, -5.0), (3.4, -10.0)]), 1.4);
    }
}

fn cabine(p: &Plume, vie: Option<f32>) {
    let (clair, vif, fonce) = (hex(0xA4EBE4), hex(0x4DB2BE), hex(0x2F8CA2));
    let (q3, q4) = (p.trait_de(3.2), p.trait_de(4.0));
    let l = 0.5 + 0.5 * onde(vie, 4.2, 0.0);
    if vie.is_some() { lueur(p, -6.0, -100.0, 74.0, 112.0, voile(0xFFE9A0, 0.42 + 0.12 * l)); }
    // Le côté dans l'ombre et sa vitre, la façade, le socle.
    p.forme(&poly(&[(22.0, -10.0), (22.0, -172.0), (43.0, -172.0), (43.0, -10.0)]), vif, fonce);
    q3.forme(&arche(32.6, -26.0, 11.0, 134.0), hex(0xFFE9A8), hex(0xF5B77A));
    p.crayon(&poly(&[(28.0, -92.0), (37.6, -92.0)]), 2.6);
    p.forme(&boite(-43.0, -172.0, 66.0, 162.0), clair, vif);
    q4.forme(&arrondi(-48.0, -13.0, 96.0, 13.0, 4.0), hex(0x7FD2D2), fonce);
    p.ligne(&poly(&[(-40.0, -9.0), (14.0, -9.0)]), 2.4, voile(0xFFFFFF, 0.55));
    // Dedans, la lumière est allumée : un téléphone à cadran, une tablette, l'annuaire.
    let vitre = arche(-10.0, -24.0, 50.0, 142.0);
    q4.forme(&vitre, mele(0xFFF6C8, 0xFFFBE2, l), mele(0xFFCF82, 0xFFDFA2, l));
    q3.forme(&arrondi(-13.0, -138.0, 24.0, 34.0, 5.0), hex(0xF69C92), hex(0xD2606E));
    q3.trait_de(2.4).forme(&ellipse(-1.0, -118.0, 7.8, 7.8, 0.0, 18), hex(0xFFFBF0), hex(0xF1DCD6));
    semis(p, (0..8).map(|k| { let v = Vec2::from_angle(k as f32 * TAU / 8.0) * 5.0; (ellipse(-1.0 + v.x, -118.0 + v.y, 1.1, 1.1, 0.0, 6), p.encre, p.encre) }));
    q3.trait_de(2.4).forme(&arrondi(-7.0, -134.0, 12.0, 5.0, 2.0), hex(0x8797CE), hex(0x5F6EAA));
    q3.forme(&arrondi(-17.0, -86.0, 31.0, 6.0, 2.4), hex(0xE9B98C), hex(0xB97C5C));
    q3.trait_de(2.4).forme(&arrondi(-6.0, -92.0, 18.0, 6.0, 1.6), hex(0xFFE08E), hex(0xF0A85C));
    // Le chat de la cabine, assis au fond, une patte vers le combiné.
    let b = onde(vie, 2.6, 0.0);
    if vie.is_some() {
        let c = p.trait_de(3.0);
        let (gris, noir) = (hex(0xB9B4DC), hex(0x8580B6));
        membre(&c, &courbe(&[(6.0, -28.0), (12.0, -34.0), (10.0, -46.0 + 2.0 * b), (13.0, -56.0 + 3.0 * b)]), |k| 7.0 - 1.4 * k, noir, gris);
        c.forme(&bords(&[&[(-12.0, -26.0), (-12.0, -40.0), (-6.0, -54.0), (3.0, -54.0), (8.0, -40.0), (8.0, -26.0)]]), gris, noir);
        c.plein(&ellipse(-2.0, -38.0, 5.0, 9.0, 0.0, 14), hex(0xFFF6EA), hex(0xF1E4EC));
        let k = 0.5 + 0.5 * onde(vie, 2.6, 0.9);
        membre(&c, &courbe(&[(-7.0, -48.0), (-14.0, -52.0 - 2.0 * k), (-19.0, -57.0 - 5.0 * k)]), |_| 7.4, gris, hex(0xFFF6EA));
        passager(&c, -1.0, -62.0, -52.0, 2, (0xC6C1E6, 0x8F8ABE), 0xF69C92, vie);
    }
    // Le combiné pend au bout de son fil et se balance.
    let c = q3.plie(vec2(-11.0, -106.0), 0.13 * b + 0.05, 1.0, 1.0);
    let ressort: Vec<Vec2> = (0..=14).map(|i| vec2(-12.0 - 6.0 * (i as f32 / 14.0) + if i % 2 == 0 { -2.4 } else { 2.4 }, -108.0 + 1.6 * i as f32)).collect();
    c.crayon(&ressort, 2.0);
    let k = c.plie(vec2(-18.0, -84.0), 0.14 * onde(vie, 2.6, -0.8) + 0.14, 1.0, 1.0);
    soude(&k.trait_de(2.8), |k| {
        membre(k, &courbe(&[(-19.0, -83.0), (-22.0, -73.0), (-19.0, -63.0)]), |_| 7.0, hex(0xF69C92), hex(0xD2606E));
        k.forme(&ellipse(-17.0, -84.0, 5.0, 4.0, 0.3, 14), hex(0xF69C92), hex(0xF69C92));
        k.forme(&ellipse(-17.0, -62.0, 5.0, 4.0, -0.3, 14), hex(0xD2606E), hex(0xD2606E));
    });
    // Les reflets de la porte, sa traverse, sa poignée.
    p.plein(&poly(&[(-31.0, -120.0), (-31.0, -138.0), (-14.0, -164.0), (-6.0, -164.0)]), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.28));
    p.plein(&poly(&[(-31.0, -106.0), (-31.0, -112.0), (0.0, -163.0), (3.0, -162.0)]), voile(0xFFFFFF, 0.45), voile(0xFFFFFF, 0.2));
    cercle(p, &vitre, 4.0);
    barre(&q3, (18.0, -100.0), (18.0, -78.0), 2.4, 0xFFE9A6, 0xE09A4C);
    p.ligne(&poly(&[(-38.6, -164.0), (-38.6, -20.0)]), 2.6, voile(0xFFFFFF, 0.65));
    // Le bandeau lumineux, un combiné peint ; le toit rond.
    p.forme(&bords(&[&[(-42.0, -180.0), (-46.0, -190.0)], &[(-46.0, -190.0), (-38.0, -203.0), (-18.0, -211.0), (4.0, -212.0), (26.0, -208.0), (42.0, -199.0), (46.0, -190.0)], &[(46.0, -190.0), (42.0, -180.0)]]), clair, fonce);
    p.ligne(&courbe(&[(-34.0, -198.0), (-18.0, -205.6), (0.0, -207.0)]), 3.2, voile(0xFFFFFF, 0.75));
    q3.forme(&ellipse(0.0, -213.0, 5.0, 4.0, 0.0, 14), hex(0xFFE9A6), hex(0xE09A4C));
    q4.forme(&arrondi(-48.0, -192.0, 96.0, 21.0, 5.0), vif, fonce);
    q3.trait_de(2.6).forme(&arrondi(-38.0, -188.0, 56.0, 13.0, 4.0), mele(0xFFF3BE, 0xFFFBE2, l), mele(0xFFD482, 0xFFE4AA, l));
    p.ligne(&courbe(&[(-18.0, -180.0), (-10.0, -184.0), (-2.0, -180.0)]), 3.0, fonce);
    for x in [-18.4f32, -1.6] { p.plein(&ellipse(x, -179.0, 3.0, 2.2, 0.0, 10), fonce, fonce); }
}

fn taxi(p: &Plume, vie: Option<f32>) {
    let (clair, vif, creme) = (hex(0xFFE58E), hex(0xF5A840), hex(0xFFFAEA));
    let l = 0.5 + 0.5 * onde(vie, 2.8, 0.0);
    let saut = 2.4 * onde(vie, 1.3, 0.0).max(0.0) * (0.4 + 0.6 * geste(vie, 4.0, 2.6, 0.0));
    if vie.is_some() {
        let c = |k: f32| voile(0xFFF2B4, k * (0.55 + 0.25 * l));
        etoffe(p, &poly(&[(108.0, -52.0), (108.0, -38.0)]), &poly(&[(158.0, -66.0), (158.0, -6.0)]), c(1.3), c(0.0));
        lueur(p, 110.0, -44.0, 34.0, 28.0, c(1.2));
    }
    let q = p.va(0.0, -saut).plie(vec2(0.0, -20.0), 0.008 * onde(vie, 1.3, 1.2), 1.0, 1.0);
    let (q3, q4) = (q.trait_de(3.2), q.trait_de(3.8));
    // Sur le toit : la lanterne sans texte, deux valises ficelées.
    q3.forme(&arrondi(-50.0, -115.0, 40.0, 19.0, 4.0), hex(0xF3A08C), hex(0xC9606A));
    q3.forme(&arrondi(-44.0, -122.0, 27.0, 9.0, 3.0), hex(0x9CC4EA), hex(0x6B8FCB));
    for x in [-40.0f32, -22.0] { q.ligne(&poly(&[(x, -113.0), (x, -98.0)]), 3.0, hex(0xFFE3B8)); }
    q3.forme(&arrondi4(2.0, -116.0, 30.0, 20.0, [8.0, 8.0, 2.0, 2.0]), mele(0xFFF6CE, 0xFFFFF0, l), mele(0xFFD07A, 0xFFE2A2, l));
    semis(&q, (0..10).map(|k| { let c = if (k / 5 + k % 5) % 2 == 0 { p.encre } else { creme }; (boite(6.0 + 4.4 * (k % 5) as f32, -108.0 + 3.6 * (k / 5) as f32, 4.4, 3.6), c, c) }));
    // La caisse, d'un seul galbe.
    let caisse = bords(&[&[(-109.0, -22.0), (-115.0, -36.0), (-113.0, -54.0), (-100.0, -64.0), (-78.0, -67.0)], &[(-78.0, -67.0), (-64.0, -86.0), (-44.0, -97.0), (-8.0, -100.0), (22.0, -95.0), (40.0, -80.0), (50.0, -66.0)], &[(50.0, -66.0), (78.0, -65.0), (100.0, -58.0), (113.0, -44.0), (114.0, -30.0), (110.0, -20.0)], &[(110.0, -20.0), (-109.0, -22.0)]]);
    q.forme(&caisse, clair, vif);
    q.plein(&bords(&[&[(-109.0, -35.0), (0.0, -33.0), (110.0, -34.0)], &[(110.0, -34.0), (108.0, -23.0)], &[(108.0, -23.0), (-107.0, -23.0)]]), voile(0xC96A3C, 0.35), voile(0xC96A3C, 0.35));
    q.ligne(&courbe(&[(-52.0, -91.0), (-36.0, -95.0), (-10.0, -96.0)]), 3.0, voile(0xFFFFFF, 0.8));
    q.ligne(&courbe(&[(60.0, -60.6), (78.0, -59.6), (94.0, -53.6)]), 3.2, voile(0xFFFFFF, 0.8));
    // Le damier, qui suit le flanc.
    let flanc = |x: f32| -50.0 - 2.4 * (1.0 - (x / 110.0).powi(2));
    semis(&q, (0..66).map(|k| {
        let (i, j) = ((k / 2) as f32, k % 2);
        let (a, b) = (-108.0 + 6.4 * i, -101.6 + 6.4 * i);
        let d = 6.4 * j as f32;
        let c = if (k / 2 + j) % 2 == 0 { p.encre } else { creme };
        (vec![vec2(a, flanc(a) + d), vec2(b, flanc(b) + d), vec2(b, flanc(b) + d + 6.4), vec2(a, flanc(a) + d + 6.4)], c, c)
    }));
    for d in [-1.0, 13.8] {
        q.crayon(&(0..=8).map(|i| -109.0 + 26.8 * i as f32).map(|x| vec2(x, flanc(x) + d)).collect::<Vec<_>>(), 2.0);
    }
    // Les vitres : au volant, un renard à casquette.
    let arriere = bords(&[&[(-66.0, -67.0), (-56.0, -82.0), (-42.0, -90.0), (-18.0, -92.0)], &[(-18.0, -92.0), (-18.0, -64.0)], &[(-18.0, -64.0), (-66.0, -64.0), (-66.0, -67.0)]]);
    let avant = bords(&[&[(-10.0, -64.0), (-10.0, -92.0)], &[(-10.0, -92.0), (14.0, -88.0), (28.0, -78.0), (38.0, -64.0)], &[(38.0, -64.0), (-10.0, -64.0)]]);
    let (vh, vb) = (hex(0xD6EAF8), hex(0x9FBFE4));
    q3.forme(&arriere, vh, vb);
    q3.forme(&avant, vh, vb);
    passager(&q, 7.0, -76.0, -65.4, 2, (0xFFB47A, 0xE8804C), 0x5F74C0, vie);
    q.trait_de(2.4).forme(&bords(&[&[(-1.0, -82.6), (0.0, -89.0), (8.0, -91.0), (15.0, -88.0), (16.0, -83.0)], &[(16.0, -83.0), (22.0, -81.0), (8.0, -82.0), (-1.0, -82.6)]]), hex(0x7489D4), hex(0x4C5EA8));
    q.crayon(&courbe(&[(24.0, -64.0), (22.0, -70.0), (27.0, -75.0)]), 2.6);
    q.plein(&poly(&[(-46.0, -86.0), (-38.0, -88.0), (-48.0, -67.0), (-58.0, -67.0)]), voile(0xFFFFFF, 0.75), voile(0xFFFFFF, 0.3));
    q.plein(&poly(&[(-34.0, -89.0), (-30.0, -89.6), (-39.0, -67.0), (-43.0, -67.0)]), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.25));
    // Les portières et leurs poignées ; le rétroviseur.
    for (x, a) in [(-14.0, -92.0), (40.0, -63.0)] {
        q.crayon(&courbe(&[(x, a), (x + 0.6, -44.0), (x - 1.0, -26.0)]), 2.4);
    }
    for x in [-28.0f32, 24.0] {
        q.trait_de(2.2).forme(&arrondi(x, -60.0, 11.0, 4.6, 2.0), hex(0xF7F6FF), hex(0xB6C0E2));
    }
    q3.forme(&ellipse(45.0, -73.0, 4.4, 5.6, 0.2, 14), hex(0xF7F6FF), hex(0xA9B5DE));
    // Les roues à flancs blancs, sous leurs ailes rondes.
    for x in [-66.0f32, 66.0] {
        q4.forme(&bords(&[&[(x - 31.0, -21.0), (x - 27.0, -38.0), (x - 12.0, -48.0), (x + 12.0, -48.0), (x + 27.0, -38.0), (x + 31.0, -21.0)]]), hex(0xFFDA78), hex(0xEE9A3C));
        q.ligne(&courbe(&[(x - 21.0, -36.0), (x - 11.0, -43.0), (x + 2.0, -44.0)]), 2.8, voile(0xFFFFFF, 0.75));
        roue(p, x, 20.5, vie.map_or(0.4, |t| t * 1.4));
    }
    // Les pare-chocs, le feu rouge, le phare.
    for (x, l) in [(-119.0, 24.0), (95.0, 25.0)] {
        q3.forme(&arrondi(x, -29.0, l, 10.0, 4.6), hex(0xF7F6FF), hex(0x9FADD8));
    }
    q3.forme(&ellipse(-109.0, -44.0, 4.4, 7.0, 0.1, 14), hex(0xFFA494), hex(0xDE4F5C));
    q3.forme(&ellipse(103.0, -46.0, 9.4, 9.8, 0.0, 20), mele(0xFFFBE0, 0xFFFFFF, l), mele(0xFFD884, 0xFFECB4, l));
    q.plein(&ellipse(100.4, -49.6, 3.0, 2.4, 0.0, 10), WHITE, WHITE);
}

fn kiosque(p: &Plume, vie: Option<f32>) {
    let (clair, vert, nuit) = (hex(0x7CC4A4), hex(0x3E8C7C), hex(0x2B6468));
    let (or0, or1, papier, gris) = (hex(0xFFE9A6), hex(0xE09A4C), hex(0xFFFDF4), hex(0xE9E0EC));
    let (q3, q4, q2) = (p.trait_de(3.0), p.trait_de(4.0), p.trait_de(2.4));
    // Le dedans éclairé, ses deux rayons de revues.
    p.forme(&boite(-60.0, -136.0, 120.0, 128.0), mele(0xFFE9A8, 0xFFF3C4, 0.5 + 0.5 * onde(vie, 4.6, 0.0)), hex(0xF3B878));
    semis(p, (0..12usize).flat_map(|k| {
        let (x, y) = (-51.5 + 18.0 * (k / 2) as f32, -119.0 + 23.0 * (k % 2) as f32);
        let (a, b) = [(0xFF9E92, 0xE46C78), (0x9FD0F2, 0x6A9ADA), (0xA9E3CC, 0x62B8A6), (0xFFF6E6, 0xEAD6D6), (0xFFE08A, 0xF3AC54), (0xC9B0EC, 0x9880CE)][k % 6];
        let image = match k % 3 { 0 => ellipse(x + 6.5, y + 11.0, 3.6, 3.6, 0.0, 10), 1 => poly(&[(x + 2.0, y + 15.0), (x + 6.5, y + 7.0), (x + 11.0, y + 15.0)]), _ => boite(x + 2.4, y + 8.6, 8.2, 5.4) };
        let (i, j) = if k % 6 == 3 { (0xF6A65E, 0xEE7A66) } else { (0xFFFBEA, 0xFFE9C4) };
        [(boite(x - 1.3, y - 1.3, 15.6, 20.6), p.encre, p.encre), (boite(x, y, 13.0, 18.0), hex(a), hex(b)), (boite(x + 1.8, y + 2.0, 9.4, 2.6), voile(0xFFFFFF, 0.85), voile(0xFFFFFF, 0.85)), (image, hex(i), hex(j))]
    }).chain([(boite(-58.0, -98.6, 116.0, 3.0), hex(0xD99C6E), hex(0xB97C5C))]));
    // Le soubassement et ses panneaux ; les montants.
    p.forme(&boite(-61.0, -64.0, 122.0, 54.0), vert, nuit);
    for x in [-54.0f32, -17.0, 20.0] {
        q3.forme(&arrondi(x, -55.0, 34.0, 38.0, 5.0), clair, vert);
        p.plein(&etoile(x + 17.0, -36.0, 7.6, 0.5, 4, 0.0), or0, or1);
        p.ligne(&poly(&[(x + 5.0, -49.6), (x + 16.0, -49.6)]), 2.2, voile(0xFFFFFF, 0.6));
    }
    q4.forme(&arrondi(-67.0, -12.0, 134.0, 12.0, 4.0), vert, nuit);
    for x in [-61.0f32, 52.0] { q4.forme(&boite(x, -136.0, 9.0, 72.0), clair, vert); }
    // Les piles de journaux ; au milieu, un journal ouvert dont une page se tourne.
    for (x, y) in [(-48.0f32, -76.0f32), (-46.6, -80.6), (22.0, -76.0), (23.6, -80.6), (21.0, -85.2)] {
        q2.forme(&arrondi(x, y, 26.0, 6.0, 2.0), papier, gris);
        p.ligne(&poly(&[(x + 5.0, y + 2.8), (x + 13.0, y + 2.8)]), 1.6, hex(0x9AA4CC));
    }
    let k = vie.map_or(0.0, |t| ((t / 3.6).fract() * 1.6).min(1.0));
    let page = |c: f32, h: f32| q2.forme(&lisse(&[(0.0, -72.0), (c * 9.0, -76.0 - h), (c * 18.0, -73.6 - 1.4 * h), (c * 17.0, -87.0 - 1.4 * h), (c * 8.0, -89.0 - h), (0.0, -85.0)]), papier, gris);
    page(-1.0, 0.0);
    page(1.0, 0.0);
    semis(p, (0..6).map(|j| { let (s, y) = (if j < 3 { -1.0 } else { 1.0 }, -83.6 + 3.4 * (j % 3) as f32); (brin((s * 4.0, y), (s * 14.0, y - 1.4), 1.3), voile(0x5F6EAA, 0.6), voile(0x5F6EAA, 0.6)) }));
    if k > 0.0 && k < 1.0 { page((PI * sort(k)).cos(), 7.0 * (PI * sort(k)).sin()); }
    q4.forme(&arrondi(-68.0, -72.0, 136.0, 11.0, 4.0), hex(0xF3CDA0), hex(0xC08660));
    p.ligne(&poly(&[(-60.0, -68.0), (30.0, -68.0)]), 2.4, voile(0xFFFFFF, 0.65));
    // Un moineau sautille d'une pile à l'autre.
    if let Some(t) = vie {
        let u = (t / 5.0).fract();
        let (s, k) = if u < 0.5 { (1.0, sort((u * 5.0).min(1.0))) } else { (-1.0, sort((u * 5.0 - 2.5).min(1.0))) };
        let x = -1.0 + s * (70.0 * k - 35.0);
        let y = -84.0 - 4.6 * (x + 36.0) / 70.0 - 16.0 * (k * PI).sin() - 1.4 * (t * 5.0).sin().max(0.0);
        let m = q3.trait_de(2.6).va(x, y).plie(Vec2::ZERO, 0.0, s, 1.0);
        for x in [-1.0f32, 2.6] { m.crayon(&poly(&[(x, -1.0), (x, 3.0)]), 1.8); }
        m.forme(&lisse(&[(-15.0, -9.0), (-7.0, -9.0), (0.0, -14.0), (6.0, -15.0), (10.0, -10.0), (7.0, -3.0), (0.0, 0.0), (-6.0, -3.0)]), hex(0xD9A27C), hex(0xF7E4CE));
        m.forme(&poly(&[(9.0, -11.6), (14.6, -9.4), (9.0, -8.0)]), hex(0xFFCB6A), hex(0xF0964A));
        m.plein(&lisse(&[(-9.0, -8.6), (-1.0, -9.6), (3.0, -6.0), (-3.0, -3.6)]), hex(0xA87052), hex(0x8E5C4C));
        m.rond(5.6, -11.0, 1.5, p.encre);
    }
    // L'auvent rayé et ses festons.
    let lame = |i: usize, k: f32| vec2((-62.0 - 18.0 * k) + (124.0 + 36.0 * k) * i as f32 / 8.0, -142.0 + 19.0 * k);
    let feston = |i: usize| (0..=5).map(move |j| { let u = j as f32 / 5.0; lame(i + 1, 1.0).lerp(lame(i, 1.0), u) + vec2(0.0, 3.0 + 7.0 * (u * PI).sin()) });
    let toile: Vec<Vec2> = [lame(0, 0.0), lame(8, 0.0), lame(8, 1.0)].into_iter().chain((0..8).rev().flat_map(feston)).chain([lame(0, 1.0)]).collect();
    q4.forme(&toile, papier, gris);
    semis(p, (0..8).map(|i| {
        let (a, b) = if i % 2 == 0 { (clair, vert) } else { (hex(0xFFFDF2), hex(0xF1DFDC)) };
        ([lame(i, 0.0), lame(i + 1, 0.0), lame(i + 1, 1.0)].into_iter().chain(feston(i)).chain([lame(i, 1.0)]).collect(), a, b)
    }).chain([(boite(-62.0, -141.0, 124.0, 6.0), voile(0x1F4A5C, 0.35), voile(0x1F4A5C, 0.0))]));
    cercle(p, &toile, 4.0);
    // Le dôme et ses écailles, sa frise, son épi.
    let dome = |u: f32| vec2(64.0 * (u * PI * 0.5).cos().max(0.0).powf(0.62), -156.0 - 38.0 * (u * PI * 0.5).sin());
    p.forme(&(-10..=10).map(|i| { let v = dome(1.0 - (i as f32 / 10.0).abs()); vec2(if i < 0 { -v.x } else { v.x }, v.y) }).collect::<Vec<_>>(), clair, nuit);
    semis(p, (0..4).flat_map(|i| {
        let u = 0.08 + 0.17 * i as f32;
        let (y, w, n) = (dome(u).y, dome(u + 0.21).x - 3.0, 11 - 2 * i);
        let s = move |j: i32| w * ((2.0 * j as f32 / n as f32 - 1.0) * PI * 0.5).sin();
        (0..n).map(move |j| {
            let (a, b, c) = (s(j) + 0.8, s(j + 1) - 0.8, if (i + j) % 2 == 0 { voile(0xD0F3DC, 0.34) } else { voile(0x1F5F66, 0.3) });
            (poly(&[(a, y - 5.6), (b, y - 5.6), (b, y - 0.6), (0.5 * (a + b), y + 2.4), (a, y - 0.6)]), c, c)
        })
    }));
    p.ligne(&courbe(&[(-52.0, -170.0), (-38.0, -183.0), (-20.0, -190.0)]), 3.4, voile(0xFFFFFF, 0.6));
    q3.forme(&arrondi(-11.0, -200.0, 22.0, 8.0, 3.0), or0, or1);
    q3.forme(&lisse(&[(-5.0, -199.0), (-6.0, -205.0), (0.0, -213.0), (6.0, -205.0), (5.0, -199.0)]), or0, or1);
    q4.forme(&arrondi(-70.0, -158.0, 140.0, 18.0, 5.0), vert, nuit);
    semis(p, (0..9).flat_map(|k| { let x = -56.0 + 14.0 * k as f32; [(ellipse(x, -149.0, 3.6, 3.6, 0.0, 10), or0, or1), (boite(x + 6.0, -150.0, 2.0, if k < 8 { 2.0 } else { 0.0 }), or0, or1)] }));
}

fn pigeon(p: &Plume, vie: Option<f32>) {
    let (clair, gris, nuit) = (hex(0xD5DCF4), hex(0x97A4D2), hex(0x5F6EA6));
    let gonfle = geste(vie, 5.2, 2.6, 0.0);
    let q = p.plie(vec2(4.0, -14.0), 0.02 * onde(vie, 2.6, 0.0), 1.0 + 0.045 * gonfle, 1.0 + 0.03 * gonfle);
    // Les pattes, bien agrippées à la gouttière ; la queue.
    for (x, d) in [(-2.0f32, 0.0f32), (20.0, 1.0)] {
        barre(&p.trait_de(3.2), (x, -20.0), (x + 1.0, -5.0), 4.0, 0xF7987E, 0xE9705F);
        p.trait_de(3.2).forme(&lisse(&[(x - 9.0, -1.0), (x - 3.0, -7.0), (x + 5.0, -7.0), (x + 15.0 - d, -1.6), (x + 9.0, 2.0), (x + 2.0, 0.0), (x - 4.0, 2.0)]), hex(0xFFAE96), hex(0xEE7A66));
    }
    let k = q.plie(vec2(-34.0, -46.0), 0.05 * onde(vie, 2.6, 1.0), 1.0, 1.0);
    k.forme(&lisse(&[(-24.0, -62.0), (-52.0, -50.0), (-76.0, -36.0), (-78.0, -26.0), (-70.0, -17.0), (-46.0, -20.0), (-20.0, -22.0)]), gris, nuit);
    k.plein(&lisse(&[(-66.0, -40.0), (-75.0, -34.0), (-75.6, -26.0), (-69.0, -20.0), (-60.0, -21.0), (-62.0, -30.0)]), hex(0x4F5C96), hex(0x3F4A80));
    k.crayon(&courbe(&[(-40.0, -44.0), (-56.0, -36.0), (-70.0, -28.0)]), 2.0);
    // La tête avance, à petits coups doux.
    let (dx, dy) = (4.0 * onde(vie, 1.5, 0.0), -1.5 * onde(vie, 1.5, 1.2) - 2.0 * gonfle);
    let h = q.va(dx, dy);
    let corps = [(-48.0, -48.0), (-38.0, -25.0), (-12.0, -13.0), (20.0, -14.0), (43.0, -30.0), (52.0, -56.0), (46.0, -80.0), (30.0, -96.0), (6.0, -94.0), (-18.0, -80.0), (-38.0, -64.0)];
    let cou = courbe(&[(18.0, -66.0), (28.0 + 0.3 * dx, -90.0), (32.0 + dx, -116.0 + dy)]);
    soude(&q, |q| {
        q.forme(&lisse(&corps), clair, gris);
        membre(q, &cou, |k| 60.0 - 24.0 * k, hex(0xB4BFE4), hex(0xB4BFE4));
        q.va(dx, dy).forme(&ellipse(33.0, -119.0, 20.0, 18.6, 0.0, 26), hex(0xC4CEEE), hex(0xAEBAE2));
    });
    // Le ventre dans l'ombre ; le col vert et violet, qui chatoie.
    etoffe(&q, &courbe(&[(-36.0, -42.0), (-10.0, -36.0), (22.0, -40.0), (50.0, -62.0)]), &courbe(&[(-35.0, -24.0), (-11.0, -14.6), (20.0, -15.6), (49.0, -46.0)]), voile(0x5F6EA6, 0.0), voile(0x5F6EA6, 0.55));
    let r = 0.5 + 0.5 * onde(vie, 3.2, 0.0);
    let u = |x: f32, y: f32, k: f32| vec2(x + dx * k, y + dy * k);
    let rang = |y: f32, k: f32, a: f32, b: f32| -> Vec<Vec2> { (0..=10).map(|i| { let t = i as f32 / 10.0; u(a + (b - a) * t, y + 7.0 * (t * PI).sin() + 2.0 * (t * PI * 5.0).sin().abs(), k) }).collect() };
    let rangs = [rang(-107.0, 1.0, 14.6, 50.0), rang(-99.0, 0.8, 11.0, 50.0), rang(-90.0, 0.5, 6.0, 50.4), rang(-80.0, 0.25, 2.0, 49.4), rang(-70.0, 0.0, 4.0, 51.0)];
    let teintes = [mele(0x9FD9C4, 0xB4F0D0, r), mele(0x54B99C, 0x74D8B0, r), mele(0x6FA8D0, 0x7FC4DC, r), mele(0xA78ADC, 0xC49CE8, r), mele(0xD9A6DC, 0xE6B4DC, r)];
    for i in 0..4 { etoffe(&q, &rangs[i], &rangs[i + 1], teintes[i], teintes[i + 1]); }
    for (i, l) in rangs.iter().enumerate().skip(1).take(3) {
        q.ligne(&l[1..10], 1.8, voile(0xFFFFFF, 0.5 - 0.08 * i as f32));
    }
    // L'aile et ses deux barres sombres.
    let a = q.plie(vec2(6.0, -72.0), -0.05 * gonfle, 1.0, 1.0);
    a.forme(&lisse(&[(6.0, -80.0), (18.0, -66.0), (14.0, -46.0), (-8.0, -33.0), (-38.0, -29.0), (-66.0, -25.0), (-52.0, -42.0), (-36.0, -60.0), (-14.0, -77.0)]), hex(0xF1F4FE), hex(0xAAB6DE));
    for x in [-20.0f32, -36.0] {
        a.plein(&lisse(&[(x, -65.0 - (x + 20.0) * 0.55), (x + 7.0, -66.0 - (x + 20.0) * 0.55), (x + 9.0, -48.0), (x + 4.0, -34.6), (x - 4.0, -33.0), (x + 1.0, -48.0)]), hex(0x6B79B4), hex(0x4F5C96));
    }
    for (x, y) in [(-2.0, -52.0), (8.0, -62.0), (-6.0, -66.0)] {
        a.crayon(&courbe(&[(x - 5.0, y - 1.0), (x, y + 3.0), (x + 5.0, y - 1.0)]), 2.0);
    }
    a.ligne(&courbe(&[(-28.0, -65.0), (-14.0, -73.0), (2.0, -76.0)]), 2.6, voile(0xFFFFFF, 0.9));
    // La tête : le bec et sa cire, l'œil orangé, la joue.
    h.trait_de(3.2).forme(&lisse(&[(49.0, -121.0), (61.0, -115.0), (66.0, -109.0), (57.0, -108.0), (48.0, -109.0)]), hex(0xFBC0A0), hex(0xDE8878));
    h.crayon(&poly(&[(50.0, -114.4), (59.0, -112.0)]), 1.8);
    h.trait_de(2.4).forme(&ellipse(51.0, -121.0, 5.4, 4.0, 0.3, 14), WHITE, hex(0xE9EAF6));
    h.plein(&ellipse(24.0, -131.0, 7.0, 3.6, -0.5, 12), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.4));
    h.trait_de(2.4).forme(&ellipse(37.0, -122.0, 7.4, 7.4, 0.0, 18), hex(0xFFD08A), hex(0xF58E52));
    if vie.map_or(false, |t| (t / 3.9).fract() > 0.95) {
        h.crayon(&courbe(&[(31.0, -122.0), (37.0, -119.0), (43.0, -122.0)]), 3.0);
    } else {
        h.rond(37.6, -122.0, 4.4, p.encre);
        h.rond(39.2, -124.0, 1.7, WHITE);
    }
    h.plein(&ellipse(30.0, -110.4, 4.8, 3.2, 0.0, 12), hex(0xF7AFB4), hex(0xF7AFB4));
    // Il roucoule.
    for k in 0..3 {
        let r = 12.0 + 7.0 * k as f32;
        let arc: Vec<Vec2> = (0..=6).map(|i| Vec2::from_angle(-0.62 + 0.16 * i as f32) * r + vec2(62.0, -112.0)).collect();
        h.ligne(&arc, 2.6, voile(0xFFFFFF, (gonfle * 1.6 - 0.35 * k as f32).clamp(0.0, 0.9)));
    }
}

fn boite_aux_lettres(p: &Plume, vie: Option<f32>) {
    let (clair, rouge, grenat) = (hex(0xFF9A84), hex(0xE2525A), hex(0xB93C54));
    let (q3, q4) = (p.trait_de(3.2), p.trait_de(4.0));
    // Le fût rond, son socle, son chapeau.
    p.forme(&boite(-41.0, -122.0, 64.0, 112.0), clair, rouge);
    etoffe(p, &poly(&[(-12.0, -120.0), (-12.0, -12.0)]), &poly(&[(20.6, -120.0), (20.6, -12.0)]), voile(0x8E2A50, 0.0), voile(0x8E2A50, 0.5));
    p.ligne(&poly(&[(-35.0, -112.0), (-35.0, -28.0)]), 4.0, voile(0xFFFFFF, 0.6));
    q4.forme(&arrondi(-46.0, -14.0, 74.0, 14.0, 4.0), hex(0x7E8DC4), hex(0x4C5A98));
    q4.forme(&arrondi(-43.0, -22.0, 68.0, 9.0, 3.6), rouge, grenat);
    p.forme(&bords(&[&[(-44.0, -124.0), (-39.0, -139.0), (-26.0, -149.0), (-9.0, -152.0), (8.0, -149.0), (21.0, -139.0), (26.0, -124.0)]]), clair, rouge);
    p.ligne(&courbe(&[(-36.0, -134.0), (-28.0, -142.0), (-14.0, -146.0)]), 3.6, voile(0xFFFFFF, 0.75));
    q3.forme(&ellipse(-9.0, -154.0, 6.0, 5.4, 0.0, 16), hex(0xFFE9A6), hex(0xE09A4C));
    q4.forme(&arrondi(-49.0, -130.0, 80.0, 12.0, 5.0), hex(0xFFAE96), grenat);
    // La fente, l'enveloppe qui entre et ressort, le clapet qu'elle soulève.
    let k = vie.map_or(0.0, |t| 0.5 - 0.5 * (t * TAU / 4.2).cos());
    q3.forme(&arrondi(-33.0, -110.0, 48.0, 12.0, 4.0), hex(0x4A3560), hex(0x352B52));
    let e = q3.plie(vec2(-9.0, -104.0), -0.1 + 0.03 * onde(vie, 2.1, 0.0), 1.0, 1.0);
    let l = 31.0 - 22.0 * k;
    e.forme(&doux(&[(-28.0, -105.0), (10.0, -105.0), (10.0, -105.0 + l), (-28.0, -105.0 + l)], 2.0), hex(0xFFFFFF), hex(0xEFE6F0));
    e.crayon(&poly(&[(-26.6, -107.0 + l), (-15.0, (-105.0 + l - 13.0).max(-104.0))]), 2.0);
    e.crayon(&poly(&[(8.6, -107.0 + l), (-3.0, (-105.0 + l - 13.0).max(-104.0))]), 2.0);
    if k < 0.55 { e.plein(&ellipse(-9.0, -105.0 + l - 14.0, 4.4, 4.4, 0.0, 14), hex(0xFF9E8E), hex(0xE2525A)); }
    let c = q3.plie(vec2(-9.0, -110.0), 0.0, 1.0, 0.55 + 0.45 * k + 0.1 * onde(vie, 1.05, 0.0));
    c.forme(&arrondi4(-36.0, -113.0, 54.0, 11.0, [4.0, 4.0, 5.0, 5.0]), hex(0xFFE9A6), hex(0xE09A4C));
    // La porte, son enveloppe peinte, sa serrure.
    q3.trait_de(2.8).forme(&arrondi(-30.0, -68.0, 42.0, 41.0, 6.0), hex(0xF77C70), hex(0xD04656));
    q3.trait_de(2.4).forme(&arrondi(-22.0, -61.0, 26.0, 17.0, 2.6), hex(0xFFF6E4), hex(0xF6DFD2));
    p.crayon(&poly(&[(-21.0, -60.0), (-9.0, -51.0), (3.0, -60.0)]), 2.0);
    p.plein(&ellipse(-9.0, -36.6, 2.8, 2.8, 0.0, 12), hex(0xFFE08E), hex(0xF0A650));
    // Un colis attend au pied, ficelé.
    let c = p.trait_de(3.6);
    c.forme(&doux(&[(10.0, -31.0), (52.0, -31.0), (53.0, 1.0), (9.0, 1.0)], 3.0), hex(0xF3CB9C), hex(0xC48C66));
    p.plein(&boite(12.0, -28.6, 38.6, 4.0), voile(0xFFFFFF, 0.35), voile(0xFFFFFF, 0.1));
    p.ligne(&poly(&[(26.0, -29.0), (26.0, -1.4)]), 4.0, hex(0x8FBCEB));
    p.ligne(&poly(&[(11.6, -14.0), (50.6, -14.0)]), 4.0, hex(0x7FAEE2));
    p.plein(&arrondi(36.0, -26.0, 11.0, 8.6, 1.4), hex(0xFFF6E4), hex(0xF7D9CC));
    p.rond(41.6, -21.6, 2.4, hex(0xE9707A));
    for s in [-1.0f32, 1.0] {
        c.trait_de(2.6).forme(&lisse(&[(26.0, -31.0), (26.0 + s * 6.0, -40.0), (26.0 + s * 14.0, -39.0), (26.0 + s * 11.0, -31.6)]), hex(0xB4D5F6), hex(0x7FAEE2));
    }
    c.trait_de(2.4).forme(&ellipse(26.0, -32.0, 3.8, 3.4, 0.0, 12), hex(0xB4D5F6), hex(0x7FAEE2));
}

fn scooter(p: &Plume, vie: Option<f32>) {
    let (clair, menthe, sapin) = (hex(0xCBF6E6), hex(0x74CDB8), hex(0x4AA399));
    let (creme, sable, acier, plomb) = (hex(0xFFFBEC), hex(0xF0DCC4), hex(0xF4F6FF), hex(0x9FADD8));
    // La petite fumée du pot.
    if let Some(t) = vie {
        for k in 0..4 {
            let u = (t * 0.42 + k as f32 * 0.25).fract();
            let r = 3.6 + 7.0 * u;
            p.plein(&bosses(108.0 + 17.0 * u, -14.0 - 26.0 * u, r, r * 0.9, 6, 0.16, k as f32), voile(0xFFFFFF, 0.75 * (1.0 - u)), voile(0xD9DDF4, 0.75 * (1.0 - u)));
        }
    }
    // Les roues à flancs blancs, la béquille, le pot.
    let q = p.va(0.5 * onde(vie, 0.23, 0.0), 0.9 * onde(vie, 0.19, 0.0)).plie(vec2(60.0, -20.0), 0.006 * onde(vie, 0.41, 0.0), 1.0, 1.0);
    let (q3, q4) = (q.trait_de(3.2), q.trait_de(4.0));
    barre(&p.trait_de(3.0), (10.0, -24.0), (2.0, -3.0), 3.0, 0xC9D3F0, 0x7F8FC4);
    membre(&q3, &courbe(&[(30.0, -16.0), (60.0, -8.0), (84.0, -10.0), (103.0, -15.0)]), |k| 7.0 + 6.0 * k, plomb, acier);
    roue(p, -76.0, 23.5, 0.4);
    roue(p, 66.0, 23.5, 0.9);
    barre(&q3, (-98.0, -94.0), (-62.0, -90.0), 3.4, 0xC9D3F0, 0x7F8FC4);
    // Le tablier et le plancher, l'intérieur crème.
    q4.forme(&arrondi(-44.0, -36.0, 62.0, 13.0, 5.0), menthe, sapin);
    q.ligne(&poly(&[(-30.0, -31.0), (4.0, -31.0)]), 2.6, voile(0xFFFFFF, 0.6));
    q.forme(&bords(&[&[(-70.0, -126.0), (-73.0, -98.0), (-68.0, -68.0), (-56.0, -44.0), (-38.0, -28.0)], &[(-38.0, -28.0), (-25.0, -27.0)], &[(-25.0, -27.0), (-24.0, -34.0)], &[(-24.0, -34.0), (-38.0, -48.0), (-46.0, -72.0), (-48.0, -98.0), (-50.0, -126.0)]]), clair, menthe);
    q.plein(&bords(&[&[(-52.0, -122.0), (-51.0, -98.0), (-49.0, -72.0), (-41.0, -48.0), (-27.0, -33.0)], &[(-27.0, -33.0), (-36.0, -33.0), (-50.0, -48.0), (-58.0, -72.0), (-60.0, -98.0), (-60.0, -122.0)]]), creme, sable);
    q.crayon(&courbe(&[(-60.0, -120.0), (-60.0, -98.0), (-57.0, -72.0), (-49.0, -48.0), (-36.0, -33.0)]), 2.2);
    // L'aile avant.
    q.forme(&bords(&[&[(-108.0, -29.0), (-103.0, -45.0), (-90.0, -56.0), (-72.0, -58.0), (-55.0, -49.0), (-45.0, -33.0)], &[(-45.0, -33.0), (-50.0, -28.0)], &[(-50.0, -28.0), (-60.0, -34.0), (-76.0, -37.0), (-92.0, -33.0), (-102.0, -24.0)], &[(-102.0, -24.0), (-108.0, -29.0)]]), clair, menthe);
    q.ligne(&courbe(&[(-98.0, -42.0), (-88.0, -50.0), (-74.0, -52.0)]), 3.0, voile(0xFFFFFF, 0.85));
    // La coque arrière, son galbe crème, ses ouïes, son jonc.
    q.forme(&bords(&[&[(4.0, -26.0), (0.0, -46.0), (6.0, -70.0), (22.0, -84.0), (54.0, -88.0), (86.0, -82.0), (106.0, -64.0), (113.0, -42.0), (108.0, -28.0)], &[(108.0, -28.0), (92.0, -34.0), (66.0, -38.0), (42.0, -34.0), (28.0, -24.0)], &[(28.0, -24.0), (4.0, -26.0)]]), clair, sapin);
    q.trait_de(2.6).forme(&lisse(&[(18.0, -52.0), (30.0, -70.0), (56.0, -75.0), (82.0, -70.0), (98.0, -56.0), (90.0, -44.0), (62.0, -47.0), (36.0, -44.0)]), creme, sable);
    q.ligne(&courbe(&[(14.0, -74.0), (28.0, -81.0), (52.0, -83.0)]), 3.0, voile(0xFFFFFF, 0.85));
    semis(&q, (0..4).map(|k| { let x = 46.0 + 9.0 * k as f32; (brin((x, -66.0), (x - 3.2, -53.0), 2.8), p.encre, p.encre) }));
    q3.forme(&ellipse(110.0, -54.0, 5.0, 7.0, 0.3, 14), hex(0xFFA494), hex(0xDE4F5C));
    // La selle, et le casque posé dessus avec ses lunettes.
    q.forme(&lisse(&[(8.0, -84.0), (5.0, -94.0), (18.0, -101.0), (48.0, -98.0), (78.0, -101.0), (98.0, -96.0), (100.0, -86.0), (84.0, -81.0), (50.0, -85.0), (22.0, -80.0)]), hex(0xD99C78), hex(0x9C6258));
    q.ligne(&courbe(&[(18.0, -95.0), (32.0, -95.6), (48.0, -92.6)]), 2.8, voile(0xFFFFFF, 0.55));
    let c = q.plie(vec2(54.0, -98.0), 0.03 * onde(vie, 0.7, 0.0), 1.0, 1.0);
    c.forme(&bords(&[&[(26.0, -100.0), (26.0, -118.0), (36.0, -136.0), (54.0, -143.0), (72.0, -137.0), (83.0, -120.0), (84.0, -100.0)], &[(84.0, -100.0), (54.0, -97.0), (26.0, -100.0)]]), hex(0xFFB08A), hex(0xEE6A5E));
    c.plein(&bords(&[&[(49.0, -141.0), (46.0, -120.0), (47.0, -99.6)], &[(47.0, -99.6), (60.0, -99.4)], &[(60.0, -99.4), (61.0, -120.0), (59.0, -141.0)]]), creme, sable);
    c.ligne(&courbe(&[(33.0, -122.0), (37.0, -130.0), (43.0, -135.0)]), 3.4, voile(0xFFFFFF, 0.85));
    membre(&c.trait_de(2.6), &courbe(&[(26.0, -112.0), (54.0, -117.0), (84.0, -112.0)]), |_| 7.0, hex(0x8A5F66), hex(0x6B4A5C));
    c.trait_de(3.0).forme(&lisse(&[(20.0, -118.0), (32.0, -122.0), (45.0, -119.0), (46.0, -109.0), (36.0, -104.0), (22.0, -106.0)]), hex(0xD9F0FB), hex(0x8FBFE6));
    c.ligne(&poly(&[(28.0, -110.0), (33.0, -118.0)]), 2.8, voile(0xFFFFFF, 0.9));
    // Le guidon, son phare, son rétroviseur.
    let g = q.plie(vec2(-60.0, -122.0), 0.04 * onde(vie, 3.1, 0.0), 1.0, 1.0);
    let (g3, l) = (g.trait_de(3.2), 0.5 + 0.5 * onde(vie, 2.6, 0.6));
    barre(&g3, (-54.0, -142.0), (-46.0, -160.0), 2.4, 0xC9D3F0, 0x7F8FC4);
    g3.forme(&ellipse(-42.0, -167.0, 10.0, 7.0, -0.3, 18), hex(0xE6F3FC), hex(0x9FBFE4));
    barre(&g3, (-50.0, -138.0), (-26.0, -143.0), 6.4, 0x8A5F66, 0x6B4A5C);
    if vie.is_some() { lueur(&g, -86.0, -139.0, 36.0, 28.0, voile(0xFFF2B4, 0.5 + 0.25 * l)); }
    g.forme(&lisse(&[(-78.0, -151.0), (-62.0, -152.0), (-46.0, -146.0), (-42.0, -134.0), (-52.0, -124.0), (-70.0, -123.0), (-80.0, -130.0)]), clair, menthe);
    g3.forme(&ellipse(-78.0, -138.0, 9.6, 12.0, 0.08, 20), hex(0xFFFDEB), hex(0xFFD682));
    g.plein(&ellipse(-80.6, -143.0, 2.8, 3.4, 0.0, 10), WHITE, WHITE);
    // Le panier d'osier : une baguette, des fleurs.
    let c = q.plie(vec2(-90.0, -84.0), 0.02 * onde(vie, 0.9, 0.0), 1.0, 1.0);
    membre(&c.trait_de(3.4), &poly(&[(-88.0, -104.0), (-98.0, -124.0), (-106.0, -142.0)]), |k| 13.0 - 3.0 * k, hex(0xE0A05E), hex(0xFFD694));
    semis(&c, (0..3).map(|k| { let k = k as f32; (brin((-101.6 + 4.0 * k, -133.0 + 8.0 * k), (-96.0 + 4.0 * k, -132.0 + 8.0 * k), 2.4), hex(0xFFF1D0), hex(0xFFF1D0)) }));
    for (x, y, a, b) in [(-112.0f32, -120.0f32, 0xFFC4CCu32, 0xF08A9Cu32), (-85.0, -118.0, 0xFFF6E2, 0xF7D7B4)] {
        c.trait_de(2.6).forme(&bosses(x, y, 8.4, 8.0, 6, 0.18, x), hex(a), hex(b));
        c.rond(x, y, 2.8, hex(0xFFD26A));
    }
    c.trait_de(3.6).forme(&doux(&[(-119.0, -113.0), (-77.0, -113.0), (-82.0, -80.0), (-114.0, -80.0)], 4.0), hex(0xEFC08C), hex(0xB97C5C));
    osier(&c, -98.0, -106.0, (6, 3), 6.0, 8.0);
    membre(&c.trait_de(3.0), &poly(&[(-119.0, -112.0), (-77.0, -112.0)]), |_| 8.0, hex(0xFFE3B8), hex(0xD9A074));
}
