//! « La Ferme » : dans la cour, au tout premier soleil. La surprise : une file de poussins traverse, encore et encore.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "La Ferme",
    objets: [
        Objet { nom: "La citrouille", pluriel: false, l: 134.0, h: 108.0, x: 316.0, y: 788.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -44.0), dessin: citrouille },
        Objet { nom: "La brouette", pluriel: false, l: 212.0, h: 144.0, x: 130.0, y: 786.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -76.0), dessin: brouette },
        Objet { nom: "Le coq", pluriel: false, l: 156.0, h: 160.0, x: 240.0, y: 206.0, g: 1.0, pose: Pose::Air, numero: (2.0, -84.0), dessin: coq },
        Objet { nom: "Le mouton", pluriel: false, l: 154.0, h: 124.0, x: 92.0, y: 622.0, g: 1.0, pose: Pose::Sol, numero: (-14.0, -68.0), dessin: mouton },
        Objet { nom: "Le cochon", pluriel: false, l: 184.0, h: 112.0, x: 488.0, y: 786.0, g: 1.0, pose: Pose::Sol, numero: (24.0, -56.0), dessin: cochon },
        Objet { nom: "L'épouvantail", pluriel: false, l: 164.0, h: 234.0, x: 550.0, y: 398.0, g: 0.97, pose: Pose::Air, numero: (0.0, -104.0), dessin: epouvantail },
        Objet { nom: "Le puits", pluriel: false, l: 138.0, h: 197.0, x: 328.0, y: 474.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -30.0), dessin: puits },
        Objet { nom: "Le chien de berger", pluriel: false, l: 134.0, h: 156.0, x: 258.0, y: 634.0, g: 1.0, pose: Pose::Sol, numero: (-10.0, -34.0), dessin: chien },
        Objet { nom: "La vache", pluriel: false, l: 226.0, h: 166.0, x: 136.0, y: 490.0, g: 1.0, pose: Pose::Sol, numero: (-20.0, -92.0), dessin: vache },
        Objet { nom: "Le tracteur", pluriel: false, l: 246.0, h: 190.0, x: 482.0, y: 606.0, g: 1.0, pose: Pose::Sol, numero: (62.0, -56.0), dessin: tracteur },
    ],
    ordre: [2, 5, 6, 8, 9, 3, 7, 1, 4, 0],
    vide: [(0xF3D9C8, 0x9C6450), (0xF3D9C8, 0x9C6450)],
    encre: 0x583828,
    ombre: (0x8A5250, 0.26),
    decor,
    devant,
};

/// Le soleil levant : la lumière en vient, et les ombres le fuient.
const SOLEIL: Vec2 = vec2(438.0, 288.0);

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

/// Un quadrilatère dont les deux premiers points sont de la couleur `a`, les deux autres de la couleur `b`.
fn nappe(p: &Plume, q: [(f32, f32); 4], a: Color, b: Color) {
    let s = |i: usize| {
        let v = p.p(q[i].0, q[i].1);
        Vertex::new(v.x, v.y, 0.0, 0.0, 0.0, if i < 2 { a } else { b })
    };
    draw_mesh(&Mesh { vertices: (0..4).map(s).collect(), indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

/// Une tache au bord flou : pleine jusqu'à `net` de son rayon, puis elle s'éteint.
fn tache(p: &Plume, c: (f32, f32), r: (f32, f32), rot: f32, net: f32, col: Color) {
    const N: u16 = 16;
    let mut vertices = Vec::with_capacity(2 * N as usize);
    for (k, a) in [(net, col.a), (1.0, 0.0)] {
        for v in ellipse(c.0, c.1, r.0 * k, r.1 * k, rot, N as usize) {
            let q = p.p(v.x, v.y);
            vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, Color { a, ..col }));
        }
    }
    let mut indices = Vec::with_capacity(9 * N as usize);
    for i in 0..N {
        let j = (i + 1) % N;
        indices.extend([i, j, N + i, j, N + j, N + i]);
        if i > 0 && i < N - 1 {
            indices.extend([0, i, j]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// La longue ombre d'une chose posée en (x, y) : elle fuit le soleil et s'éteint.
fn ombre_longue(p: &Plume, x: f32, y: f32, l: f32, long: f32, a: f32) {
    let d = vec2(x - SOLEIL.x + 46.0, (y - SOLEIL.y) * 0.46).normalize() * long;
    let bord = |k: f32, u: f32| (x + l * 0.5 * k * (1.0 + 0.2 * u) + d.x * u, y - 3.0 + (d.y + 3.0) * u);
    // De la racine au bout, et du milieu vers les bords : des bandes de plus en plus pâles.
    const F: [(f32, f32); 6] = [(-1.12, 0.0), (-0.92, 0.6), (-0.6, 1.0), (0.6, 1.0), (0.92, 0.6), (1.12, 0.0)];
    let mut vertices = vec![];
    for u in [0.0f32, 0.35, 0.7, 1.0] {
        for (k, f) in F {
            let (s, t) = bord(k, u);
            let q = p.p(s, t);
            vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, voile(0x8A5250, a * f * (1.0 - u).powf(1.3))));
        }
    }
    let indices = (0..3u16).flat_map(|j| (0..5u16).flat_map(move |i| { let k = j * 6 + i; [k, k + 1, k + 6, k + 1, k + 7, k + 6] })).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Beaucoup de petits traits droits (tuiles, paille, tiges) en un seul maillage : le départ, l'arrivée, la couleur.
fn brins(p: &Plume, l: f32, v: &[(Vec2, Vec2, Color)]) {
    let coins = |&(a, b, c): &(Vec2, Vec2, Color)| {
        let n = (b - a).perp().normalize_or_zero() * l * 0.5;
        [a - n, a + n, b + n, b - n].map(|q| { let q = p.p(q.x, q.y); Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, c) })
    };
    let indices = (0..v.len() as u16).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|i| 4 * k + i)).collect();
    draw_mesh(&Mesh { vertices: v.iter().flat_map(coins).collect(), indices, texture: None });
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    ciel(p, t);
    champs(p, t);
    grange(p);
    // La lumière passe devant le coin de la grange.
    for k in 0..11u32 {
        let a = -2.95 + k as f32 * 0.285 + 0.02 * (t * 0.21 + k as f32).sin();
        let (l, o) = (300.0 + 190.0 * des(k, 5), 0.045 + 0.035 * des(k, 6));
        let (u, v) = (Vec2::from_angle(a - o) * l + SOLEIL, Vec2::from_angle(a + o) * l + SOLEIL);
        let force = 0.3 + 0.08 * (t * 0.5 + k as f32 * 1.9).sin();
        nappe(p, [SOLEIL.into(), SOLEIL.into(), u.into(), v.into()], voile(0xFFF6D0, force), voile(0xFFF2C8, 0.0));
    }
    cour(p, e, t);
    let fini = e.surprise();
    if fini > 0.0 {
        poussins(p, t, fini);
    }
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0xC9E2EE), (80.0, 0xE2EAE8), (160.0, 0xFBE7D3), (240.0, 0xFFD5AF), (345.0, 0xFFC08E)]);
    lueur(p, SOLEIL.x, SOLEIL.y, 330.0, 270.0, voile(0xFFE9B4, 0.75));
    // De longs nuages, dorés par-dessous.
    for (k, (x, y, l, h)) in [(520.0f32, 62.0f32, 92.0f32, 13.0f32), (600.0, 80.0, 70.0, 10.0), (440.0, 108.0, 58.0, 8.0), (588.0, 142.0, 62.0, 8.0), (46.0, 26.0, 74.0, 11.0), (500.0, 176.0, 46.0, 6.0)].into_iter().enumerate() {
        let x = x + 13.0 * (t * 0.06 + k as f32 * 1.7).sin();
        p.plein(&bosses(x, y, l, h, 9, 0.24, 0.5), voile(0xFFF9F0, 0.9), voile(0xFFC9A4, 0.62));
    }
    // Trois hirondelles, très loin.
    for (k, (x, y)) in [(470.0f32, 40.0f32), (492.0, 30.0), (506.0, 46.0)].into_iter().enumerate() {
        let (x, y) = (x + 22.0 * (t * 0.11 + 0.2 * k as f32).sin(), y + 5.0 * (t * 0.23 + k as f32).sin());
        let b = 2.4 + 1.6 * (t * 3.1 + k as f32 * 2.0).sin();
        p.ligne(&courbe(&[(x - 7.0, y - b), (x - 3.0, y - b * 0.9), (x, y), (x + 3.0, y - b * 0.9), (x + 7.0, y - b)]), 1.6, voile(0xA88A92, 0.75));
    }
    tache(p, SOLEIL.into(), (74.0, 74.0), 0.0, 0.3, voile(0xFFF3C4, 0.75));
    tache(p, SOLEIL.into(), (37.0, 37.0), 0.0, 0.9, hex(0xFFFBE6));
}

fn champs(p: &Plume, t: f32) {
    sol(p, &[(330.0, 314.0), (440.0, 316.0), (500.0, 306.0), (580.0, 286.0), (648.0, 294.0)], 350.0, 0xF6CBAE, 0xFCDCB4);
    sol(p, &[(330.0, 324.0), (430.0, 324.0), (520.0, 314.0), (600.0, 304.0), (648.0, 310.0)], 350.0, 0xE9C3A6, 0xF9DCAE);
    // Les peupliers, dans la brume.
    for k in 0..13u32 {
        let (x, h) = (486.0 + k as f32 * 13.4 + 3.0 * des(k, 51), 42.0 + 26.0 * des(k, 52));
        let d = 1.2 * (t * 0.6 + k as f32).sin();
        p.plein(&lisse(&[(x - 2.0, 338.0), (x - 6.0, 334.0 - h * 0.35), (x + d, 336.0 - h), (x + 6.0, 334.0 - h * 0.35), (x + 2.0, 338.0)]), hex(0xC3BE94), hex(0xE9D2A2));
    }
    for (x, r) in [(398.0, 14.0), (416.0, 10.0), (470.0, 11.0)] {
        p.plein(&bosses(x, 330.0, r * 1.5, r, 7, 0.16, 0.4), hex(0xDCC79A), hex(0xF1D9A6));
    }
    // Les blés, en bandes qui filent vers le soleil.
    degrade(p, 330.0, L, &[(332.0, 0xF3E0A4), (440.0, 0xE9C06C)]);
    let bord = |k: f32, y: f32| SOLEIL.x + k * (3.0 + 0.62 * (y - 332.0));
    for k in -4..14i32 {
        let c = [0xFBE09A, 0xD9D88E, 0xF6CD7C, 0xE6DA92][k.rem_euclid(4) as usize];
        let (a, b) = (k as f32, k as f32 + 1.0);
        nappe(p, [(bord(a, 332.0), 332.0), (bord(b, 332.0), 332.0), (bord(b, 440.0), 440.0), (bord(a, 440.0), 440.0)], mele(c, 0xFFEFC4, 0.6), hex(c));
    }
    tache(p, (SOLEIL.x, 334.0), (190.0, 30.0), 0.0, 0.2, voile(0xFFF6D6, 0.85));
    // Des meules rondes, déjà rentrées dans la brume.
    for (x, y, r) in [(466.0, 362.0, 8.0), (486.0, 370.0, 10.0), (632.0, 366.0, 10.0)] {
        tache(p, (x + r, y + 1.0), (r * 2.6, r * 0.5), 0.0, 0.3, voile(0xB98A66, 0.35));
        p.plein(&ellipse(x, y - r * 0.9, r, r, 0.0, 20), hex(0xFBE2A2), hex(0xE3BC76));
        p.ligne(&(0..12).map(|i| vec2(x, y - r * 0.9) + Vec2::from_angle(i as f32 * 0.8) * r * (0.8 - 0.06 * i as f32)).collect::<Vec<_>>(), 1.3, hex(0xCFA463));
    }
    // Les derniers épis, au bord de la cour.
    let mut tiges = vec![];
    for k in 0..74u32 {
        let x = 366.0 + k as f32 * 3.9;
        let (y, h) = (420.0, 20.0 + 12.0 * des(k, 54));
        let d = 2.6 * (t * 0.9 + x * 0.03).sin() + 5.0 * (des(k, 55) - 0.5);
        let c = [0xE6B75E, 0xF5D284, 0xD9A650][k as usize % 3];
        let (m, b) = (vec2(x + d * 0.3, y - h * 0.6), vec2(x + d, y - h));
        tiges.extend([(vec2(x, y), m, hex(c)), (m, b, hex(c))]);
        p.plein(&ellipse(b.x, b.y - 3.0, 2.0, 5.4, 0.06 * d, 8), hex(0xFFEBB4), hex(c));
    }
    brins(p, 1.5, &tiges);
}

/// Le profil du toit à deux pentes, vu de face.
fn toit(x: f32) -> f32 {
    let d = (x - 240.0).abs();
    if d < 90.0 { 14.0 + 66.0 * d / 90.0 } else { 80.0 + 112.0 * (d - 90.0) / 40.0 }
}

fn grange(p: &Plume) {
    let creme = hex(0xFFF3E2);
    // Le silo, derrière.
    p.plein(&lisse(&[(360.0, 134.0), (366.0, 112.0), (384.0, 101.0), (402.0, 112.0), (408.0, 134.0)]), hex(0xE9DAD6), hex(0xD3C0C2));
    p.plein(&poly(&[(360.0, 130.0), (408.0, 130.0), (408.0, 440.0), (360.0, 440.0)]), hex(0xE3D3D0), hex(0xD9C4BE));
    for y in 0..13 {
        p.ligne(&courbe(&[(360.0, 136.0 + 24.0 * y as f32), (384.0, 140.0 + 24.0 * y as f32), (408.0, 136.0 + 24.0 * y as f32)]), 2.0, voile(0xB79FA4, 0.6));
    }
    p.plein(&poly(&[(397.0, 116.0), (408.0, 132.0), (408.0, 440.0), (397.0, 440.0)]), voile(0xFFE9BE, 0.75), voile(0xFFE2B0, 0.5));
    // Le long côté, dans l'ombre : le mur, puis les deux pentes et leurs tuiles de bois.
    p.plein(&poly(&[(-30.0, 206.0), (120.0, 190.0), (120.0, 446.0), (-30.0, 430.0)]), hex(0xCF8B7A), hex(0xC27D6D));
    brins(p, 2.0, &(0..10).map(|k| 112.0 - 15.0 * k as f32).map(|x| (vec2(x, 193.0), vec2(x, 440.0), voile(0x9C5E58, 0.3))).collect::<Vec<_>>());
    p.plein(&poly(&[(12.0, 268.0), (78.0, 264.0), (78.0, 334.0), (12.0, 333.0)]), creme, hex(0xF0DCCB));
    p.plein(&poly(&[(18.0, 274.0), (72.0, 271.0), (72.0, 328.0), (18.0, 327.0)]), hex(0xFFDFA8), hex(0xF3BE92));
    traits(p, 5.0, creme, &[&[(45.0, 270.0), (45.0, 330.0)], &[(14.0, 301.0), (76.0, 300.0)]]);
    // Une jardinière sous la fenêtre.
    p.plein(&arrondi(8.0, 333.0, 74.0, 10.0, 3.0), hex(0xF0D3BC), hex(0xD3AE9A));
    for k in 0..13u32 {
        let (x, y) = (12.0 + 5.5 * k as f32, 332.0 - 9.0 * des(k, 67));
        p.plein(&ellipse(x, y, 5.4, 4.4, 0.0, 10), hex(0xB9CB8E), hex(0x9DB67A));
        if k % 2 == 0 {
            p.rond(x, y - 4.0, 3.6, hex([0xFFD0C4, 0xFFF3E2, 0xF9B3A8][k as usize % 3]));
        }
    }
    let pente = |a: [(f32, f32); 2], b: [(f32, f32); 2], n: usize, h: u32, c: u32| {
        p.plein(&poly(&[a[0], b[0], b[1], a[1]]), hex(h), hex(c));
        let mut v = vec![];
        for i in 0..n {
            let k = i as f32 / n as f32;
            let m = |u: [(f32, f32); 2]| vec2(u[0].0, u[0].1).lerp(vec2(u[1].0, u[1].1), k);
            let (g, d) = (m(a), m(b));
            v.push((g, d, voile(0x7F666E, 0.34)));
            for j in 0..13 {
                let q = g.lerp(d, (j as f32 + if i % 2 == 0 { 0.2 } else { 0.7 }) / 13.0);
                v.push((q, q + vec2(-1.6, 6.5), voile(0x7F666E, 0.28)));
            }
        }
        brins(p, 1.8, &v);
    };
    pente([(84.0, 44.0), (6.0, 104.0)], [(240.0, 8.0), (146.0, 78.0)], 7, 0xD3B8AE, 0xC4A49E);
    pente([(6.0, 104.0), (-34.0, 212.0)], [(146.0, 78.0), (106.0, 196.0)], 9, 0xBE9F9B, 0xAF908F);
    // La façade.
    p.plein(&poly(&[(240.0, 14.0), (330.0, 80.0), (370.0, 192.0), (364.0, 446.0), (116.0, 446.0), (110.0, 192.0), (150.0, 80.0)]), hex(0xEBAA92), hex(0xDD8E75));
    brins(p, 2.0, &(0..17).map(|k| 120.0 + 15.0 * k as f32).map(|x| (vec2(x, toit(x) + 6.0), vec2(x, 442.0), voile(0xB26C5C, 0.32))).collect::<Vec<_>>());
    nappe(p, [(364.0, 192.0), (364.0, 446.0), (300.0, 446.0), (300.0, 60.0)], voile(0xFFD9A0, 0.5), voile(0xFFD9A0, 0.0));
    // Le fenil ouvert, son foin, sa planche.
    p.plein(&arrondi4(172.0, 58.0, 136.0, 148.0, [46.0, 46.0, 2.0, 2.0]), creme, hex(0xF3DFCC));
    p.plein(&arrondi4(180.0, 66.0, 120.0, 140.0, [40.0, 40.0, 2.0, 2.0]), hex(0x9C726E), hex(0xB58878));
    p.plein(&lisse(&[(180.0, 206.0), (180.0, 132.0), (196.0, 122.0), (214.0, 140.0), (238.0, 158.0), (262.0, 146.0), (282.0, 118.0), (300.0, 126.0), (300.0, 206.0)]), hex(0xF8DE9C), hex(0xE3B76C));
    let foin = |k: u32| {
        let q = vec2(182.0 + 104.0 * des(k, 61), 142.0 + 56.0 * des(k, 62));
        (q, q + Vec2::from_angle(-0.9 + 1.8 * des(k, 63)) * 13.0, hex(if k % 2 == 0 { 0xFCEBB8 } else { 0xD2A45C }))
    };
    brins(p, 1.9, &(0..42).map(foin).collect::<Vec<_>>());
    p.plein(&arrondi(160.0, 200.0, 160.0, 11.0, 3.0), hex(0xF1D2B0), hex(0xCFA283));
    p.plein(&poly(&[(162.0, 211.0), (318.0, 211.0), (314.0, 222.0), (166.0, 222.0)]), voile(0x8A5250, 0.3), voile(0x8A5250, 0.0));
    for k in 0..15u32 {
        let (x, h) = (166.0 + 148.0 * des(k, 64), 8.0 + 14.0 * des(k, 65));
        p.ligne(&courbe(&[(x, 200.0), (x + 3.0, 204.0), (x + 4.0 * (des(k, 66) - 0.5), 204.0 + h)]), 1.9, hex(if k % 2 == 0 { 0xF6DA94 } else { 0xE0B468 }));
    }
    // La grande porte à croisillons, sur son rail.
    p.plein(&poly(&[(154.0, 262.0), (326.0, 262.0), (326.0, 446.0), (154.0, 446.0)]), hex(0xD08D7B), hex(0xC4806F));
    for x in [154.0f32, 241.0] {
        let (g, d, h, b, m) = (x + 5.0, x + 80.0, 268.0, 442.0, 352.0);
        traits(p, 7.0, hex(0xF6E2D2), &[&[(g, h), (d, m)], &[(d, h), (g, m)], &[(g, m), (d, b)], &[(d, m), (g, b)]]);
        traits(p, 8.0, creme, &[&[(g, h), (d, h)], &[(g, m), (d, m)], &[(g, h), (g, b)], &[(d, h), (d, b)]]);
    }
    p.plein(&arrondi(146.0, 252.0, 188.0, 8.0, 4.0), hex(0xB99A98), hex(0x9C7E82));
    p.ligne(&courbe(&[(234.0, 241.0), (231.0, 233.0), (235.0, 227.0), (245.0, 227.0), (249.0, 233.0), (246.0, 241.0)]), 3.4, hex(0xC9ACA6));
    // Un rosier grimpe au coin.
    p.ligne(&courbe(&[(118.0, 440.0), (112.0, 380.0), (121.0, 320.0), (114.0, 270.0), (119.0, 232.0)]), 3.0, hex(0xA88468));
    for k in 0..44u32 {
        let u = k as f32 / 44.0;
        let (x, y) = (117.0 + (des(k, 68) - 0.5) * (34.0 - 20.0 * u), 436.0 - 212.0 * u);
        p.plein(&ellipse(x, y, 6.6, 4.6, PI * des(k, 69), 10), hex(0xC2D494), hex(0x9CB878));
        if k % 5 == 2 {
            p.rond(x + 1.0, y - 1.0, 4.4, hex(0xFFE4DA));
            p.rond(x + 1.4, y - 0.6, 2.4, hex(0xF7AFA4));
        }
    }
    // La rive du toit, que le soleil touche à droite.
    p.ligne(&poly(&[(108.0, 206.0), (150.0, 82.0), (240.0, 15.0), (330.0, 82.0), (372.0, 206.0)]), 11.0, hex(0xF3DFD0));
    p.ligne(&poly(&[(243.0, 13.0), (333.0, 80.0), (375.0, 206.0)]), 4.0, hex(0xFFEDC0));
}

/// Un piquet de la barrière au rang `k` : son pied et sa hauteur.
fn piquet(k: i32) -> (f32, f32, f32) {
    let x = 18.0 + 58.0 * k as f32;
    (x, 474.0 - 0.04 * x, 60.0 - 0.018 * x)
}

fn cour(p: &Plume, e: &Etat, t: f32) {
    sol(p, &[(0.0, 436.0), (200.0, 440.0), (380.0, 430.0), (500.0, 422.0), (648.0, 420.0)], H, 0xFBE6B4, 0xE8C088);
    // La grange garde la nuit à ses pieds.
    nappe(p, [(-10.0, 436.0), (366.0, 440.0), (250.0, 590.0), (-10.0, 640.0)], voile(0xA06C78, 0.34), voile(0xA06C78, 0.0));
    tache(p, (470.0, 452.0), (250.0, 44.0), 0.0, 0.1, voile(0xFFF4CC, 0.8));
    for (x, y, l, h) in [(470.0, 640.0, 260.0, 40.0), (190.0, 700.0, 240.0, 34.0)] {
        tache(p, (x, y), (l, h), 0.0, 0.1, voile(0xFFF0C6, 0.5));
    }
    // L'herbe, au pied de la barrière et sur les bords.
    for (x, y, l, h, a) in [(40.0f32, 474.0f32, 120.0f32, 15.0f32, 0.75f32), (250.0, 470.0, 130.0, 12.0, 0.6), (430.0, 462.0, 110.0, 13.0, 0.8), (610.0, 456.0, 120.0, 14.0, 0.85), (650.0, 622.0, 46.0, 20.0, 0.7), (-6.0, 664.0, 52.0, 18.0, 0.7), (648.0, 790.0, 96.0, 40.0, 0.75), (0.0, 800.0, 110.0, 34.0, 0.75)] {
        tache(p, (x, y), (l, h), 0.0, 0.25, voile(0xBFD37F, a));
    }
    // Les traces de roues, de la barrière jusqu'à nous.
    for d in [0.0f32, 1.0] {
        let trace = courbe(&[(596.0 + 26.0 * d, 464.0), (606.0 + 32.0 * d, 540.0), (592.0 + 46.0 * d, 620.0), (522.0 + 62.0 * d, 700.0), (380.0 + 84.0 * d, 760.0), (230.0 + 120.0 * d, 816.0)]);
        let n = trace.len();
        for (e, c) in [(1.0f32, 0xD3A678u32), (0.45, 0xC4946A)] {
            let mut v = vec![];
            for i in 0..n {
                let s = (trace[(i + 1).min(n - 1)] - trace[i.saturating_sub(1)]).normalize();
                let m = vec2(-s.y, s.x) * (3.0 + 6.0 * i as f32 / n as f32) * e;
                v.extend([p.p(trace[i].x + m.x, trace[i].y + m.y), p.p(trace[i].x - m.x, trace[i].y - m.y)]);
            }
            ruban(&v, voile(c, 0.4));
        }
    }
    // Les ombres : la barrière, puis les objets déjà là.
    for k in 0..12 {
        let (x, y, _) = piquet(k);
        ombre_longue(p, x, y, 11.0, 96.0, 0.5);
    }
    for (i, l, long) in [(8usize, 0.62f32, 120.0f32), (6, 0.72, 128.0), (9, 0.86, 124.0), (3, 0.6, 90.0), (7, 0.62, 100.0), (1, 0.6, 50.0), (4, 0.6, 60.0), (0, 0.8, 50.0)] {
        if e.boites[i] > 0 {
            let o = &SCENE.objets[i];
            ombre_longue(p, o.x, o.y, o.l * l, long, if e.boites[i] == 1 { 0.24 } else { 0.46 });
        }
    }
    // La paille, les cailloux, les touffes d'herbe.
    let paille = |k: u32| {
        let q = vec2(des(k, 71) * L, 470.0 + 326.0 * des(k, 72));
        let l = 7.0 + 9.0 * des(k, 74) * q.y / 640.0;
        (q, q + Vec2::from_angle(des(k, 73) * PI) * vec2(l, l * 0.45), hex([0xFFF0BE, 0xE3B56A, 0xF7D88E][k as usize % 3]))
    };
    brins(p, 2.2, &(0..90).map(paille).collect::<Vec<_>>());
    for k in 0..18u32 {
        let (x, y, r) = (des(k, 75) * L, 480.0 + 300.0 * des(k, 76), 2.0 + 3.4 * des(k, 77));
        p.plein(&ellipse(x, y, r * 1.5, r, 0.0, 10), hex(0xEFD7BC), hex(0xC9A487));
    }
    barriere(p);
    for (k, &(x, y)) in [(14.0f32, 486.0f32), (252.0, 484.0), (402.0, 470.0), (636.0, 470.0), (418.0, 476.0), (6.0, 662.0), (196.0, 660.0), (642.0, 622.0), (346.0, 640.0), (232.0, 794.0), (390.0, 706.0), (616.0, 634.0), (226.0, 508.0), (34.0, 480.0), (586.0, 466.0), (466.0, 464.0), (612.0, 462.0), (380.0, 792.0), (594.0, 788.0), (16.0, 668.0)].iter().enumerate() {
        for j in 0..5 {
            let d = (j as f32 - 2.0) * 3.4;
            let s = 1.2 * (t * 1.1 + k as f32 + j as f32 * 0.4).sin();
            let h = 13.0 - d.abs() * 0.8 + 4.0 * des(k as u32 * 5 + j, 78);
            p.ligne(&courbe(&[(x + d, y), (x + d * 1.3 + s * 0.4, y - h * 0.6), (x + d * 1.9 + s, y - h)]), 2.6, hex(if j % 2 == 0 { 0x9FC267 } else { 0xBFD982 }));
        }
        if k % 3 == 0 {
            p.rond(x + 11.0, y - 8.0, 3.2, hex(0xFFFAF0));
            p.rond(x + 11.0, y - 8.0, 1.3, hex(0xF3B95A));
        }
    }
    flaque(p, t);
}

/// Une flaque, qui garde un peu du ciel et du soleil.
fn flaque(p: &Plume, t: f32) {
    let tour = |k: f32| lisse(&[(-52.0 * k, 3.0), (-36.0 * k, -11.0 * k), (-6.0, -15.0 * k), (30.0 * k, -12.0 * k), (62.0 * k, -3.0), (48.0 * k, 13.0 * k), (12.0, 12.0 * k), (-22.0 * k, 17.0 * k)]);
    let q = p.va(604.0, 704.0);
    q.plein(&tour(1.14), hex(0xD2A97C), hex(0xC79A6E));
    q.plein(&tour(1.0), hex(0xFFD2A6), hex(0xB9DCEA));
    q.plein(&ellipse(-16.0, -4.0, 15.0, 5.0, 0.0, 20), voile(0xFFF8DA, 0.9), voile(0xFFF8DA, 0.5));
    let r = 3.0 * (t * 0.8).sin();
    for (x, y, l) in [(-28.0f32, 6.0f32, 24.0f32), (4.0, 3.0, 32.0), (8.0, -7.0, 20.0)] {
        q.ligne(&courbe(&[(x + r, y), (x + l * 0.5 + r, y - 1.4), (x + l + r, y)]), 2.2, voile(0xFFFDF2, 0.9));
    }
}

fn barriere(p: &Plume) {
    let blanc = [hex(0xFFFBF2), hex(0xE9D6C8)];
    for (h, l) in [(0.36f32, 8.5f32), (0.76, 8.5)] {
        let v: Vec<Vec2> = (-1..13).map(|k| { let (x, y, n) = piquet(k); vec2(x, y - n * h) }).collect();
        p.ligne(&v.iter().map(|&q| q + vec2(0.0, 2.6)).collect::<Vec<_>>(), l, hex(0xD9BFB0));
        p.ligne(&v, l - 1.5, blanc[0]);
    }
    for k in 0..12 {
        let (x, y, h) = piquet(k);
        p.plein(&poly(&[(x - 6.0, y), (x - 6.0, y - h + 5.0), (x, y - h - 2.0), (x + 6.0, y - h + 5.0), (x + 6.0, y)]), blanc[0], blanc[1]);
        // L'arête que le soleil touche.
        let s = if x < SOLEIL.x { 4.4 } else { -4.4 };
        p.ligne(&poly(&[(x + s, y - 2.0), (x + s, y - h + 6.0)]), 2.4, hex(0xFFEBB6));
    }
}

/// Sept poussins à la queue leu leu ; le dernier trottine pour rattraper.
fn poussins(p: &Plume, t: f32, a: f32) {
    let tour = 1010.0;
    for k in 0..7 {
        let f = k as f32;
        let retard = if k == 6 { 12.0 + 9.0 * (t * 0.7).sin() } else { 0.0 };
        let x = 690.0 - (t * 27.0 + 560.0 - f * 41.0 - retard).rem_euclid(tour);
        let y = 690.0 - 0.056 * x + 4.0 * (x * 0.02).sin();
        poussin(p, x, y, t * if k == 6 { 1.35 } else { 1.0 } + f * 0.61, if k % 3 == 1 { 0.9 } else { 1.0 } * (0.4 + 0.6 * a), a);
    }
}

fn poussin(p: &Plume, x: f32, y: f32, t: f32, g: f32, a: f32) {
    let pas = (t * 7.4).sin();
    tache(p, (x, y), (17.0 * g, 4.6 * g), 0.0, 0.5, voile(0x8A5250, 0.3 * a));
    let q = p.va(x, y - 1.6 * pas.abs()).echelle(g).plie(Vec2::ZERO, 0.11 * pas, 1.0, 1.0);
    for (dx, s) in [(-3.0f32, 1.0f32), (4.0, -1.0)] {
        let m = 3.4 * pas * s;
        q.ligne(&poly(&[(dx, -8.0), (dx + m, 0.0), (dx + m - 4.0, 0.6)]), 2.2, voile(0xE58A3C, a));
    }
    let (h, b) = (voile(0xFFEC93, a), voile(0xF3B53C, a));
    let tour = lisse(&[(12.0, -21.0), (17.0, -14.0), (10.0, -5.0), (-2.0, -3.0), (-12.0, -8.0), (-14.0, -17.0), (-15.0, -26.0), (-7.0, -33.0), (2.0, -30.0), (5.0, -21.0)]);
    q.plein(&tour.iter().map(|v| (*v - vec2(0.0, -17.0)) * 1.1 + vec2(0.0, -17.0)).collect::<Vec<_>>(), voile(0xD48A34, 0.8 * a), voile(0xC67A34, 0.8 * a));
    q.plein(&tour, h, b);
    q.plein(&lisse(&[(-1.0, -17.0), (9.0, -17.0), (12.0, -12.0), (4.0, -8.0), (-1.0, -11.0)]), voile(0xF7C452, a), voile(0xE59E34, a));
    q.plein(&poly(&[(-14.0, -26.0), (-21.0, -22.6), (-14.0, -20.6)]), voile(0xF08A3C, a), voile(0xE2742E, a));
    q.plein(&ellipse(-8.0, -26.0, 1.9, 2.3, 0.0, 10), voile(0x583828, a), voile(0x583828, a));
    q.plein(&ellipse(-5.6, -21.4, 2.6, 1.8, 0.0, 10), voile(0xF59A6A, 0.8 * a), voile(0xF59A6A, 0.8 * a));
    q.ligne(&courbe(&[(-6.0, -32.0), (-5.0, -36.0), (-2.0, -37.0)]), 1.8, voile(0xF0B03C, a));
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    // Des épis et des coquelicots, tout près de l'œil : flous.
    for (k, &(x, h, d)) in [(-6.0f32, 56.0f32, 10.0f32), (14.0, 36.0, 8.0), (656.0, 128.0, -20.0), (644.0, 88.0, -18.0), (622.0, 54.0, -10.0)].iter().enumerate() {
        let d = d + 4.0 * (t * 0.8 + k as f32 * 0.9).sin();
        let tige = courbe(&[(x, 810.0), (x + d * 0.2, 800.0 - h * 0.5), (x + d, 800.0 - h)]);
        p.ligne(&tige, 5.0, voile(0xD9A653, 0.35));
        p.ligne(&tige, 2.8, voile(0xD9A653, 0.8));
        let v = (tige[tige.len() - 1] - tige[tige.len() - 4]).normalize();
        let n = vec2(-v.y, v.x);
        for j in 0..6 {
            let c = tige[tige.len() - 1] + v * (j as f32 * 7.5 - 6.0);
            for s in [-1.0f32, 1.0] {
                let g = c + n * s * 4.6;
                tache(p, g.into(), (9.0, 4.8), v.y.atan2(v.x) + 0.5 * s, 0.5, voile(if s < 0.0 { 0xFFE09A } else { 0xECB95C }, 0.95));
            }
        }
    }
    for (k, &(x, y, r)) in [(8.0f32, 780.0f32, 13.0f32), (38.0, 798.0, 10.0), (640.0, 772.0, 15.0), (604.0, 794.0, 12.0)].iter().enumerate() {
        let x = x + 2.4 * (t * 0.8 + k as f32).sin();
        p.ligne(&courbe(&[(x, y), (x + 2.0, y + 20.0), (x, 812.0)]), 3.4, voile(0x9DB868, 0.7));
        for (dx, dy, c) in [(-0.6f32, 0.1f32, 0xE9705Au32), (0.6, 0.1, 0xE9705A), (0.0, -0.4, 0xF58A6C), (0.0, 0.42, 0xF79A78)] {
            tache(p, (x + dx * r, y + dy * r), (r, r * 0.82), 0.0, 0.62, voile(c, 0.95));
        }
        tache(p, (x, y), (r * 0.42, r * 0.36), 0.0, 0.4, voile(0x6B3F3A, 0.8));
    }
    // La poussière dorée, dans la lumière.
    for k in 0..34u32 {
        let u = (des(k, 81) + t * (0.006 + 0.01 * des(k, 82))).fract();
        let x = des(k, 83) * L + 16.0 * (t * 0.3 + k as f32).sin();
        let y = 690.0 - 430.0 * u;
        let f = (u * PI).sin() * (0.45 + 0.4 * (t * 0.9 + k as f32 * 2.0).sin());
        tache(p, (x, y), (4.6, 4.6), 0.0, 0.3, voile(0xFFF6CE, f.max(0.0)));
    }
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------
/// Plusieurs traits de la même largeur et de la même couleur.
fn traits(p: &Plume, l: f32, c: Color, v: &[&[(f32, f32)]]) {
    v.iter().for_each(|v| p.ligne(&if v.len() == 2 { poly(v) } else { courbe(v) }, l, c));
}

/// Un œil rond qui cligne tous les `per` ; sur un pelage sombre (`clair`), du blanc autour, pour qu'il se voie.
fn oeil(p: &Plume, x: f32, y: f32, r: f32, vie: Option<f32>, per: f32, clair: bool) {
    if vie.is_some_and(|t| (t / per).fract() > 0.955) {
        return p.ligne(&courbe(&[(x - r, y), (x, y + r * 0.5), (x + r, y)]), r * 0.6, if clair { hex(0xFFF3E2) } else { p.encre });
    }
    if clair {
        p.plein(&ellipse(x, y, r * 1.28, r * 1.42, 0.0, 18), hex(0xFFFBF2), hex(0xF3E2D2));
    }
    p.plein(&ellipse(x, y + r * 0.1, r * 0.92, r * 1.06, 0.0, 16), p.encre, p.encre);
    p.rond(x + r * 0.3, y - r * 0.36, r * 0.34, WHITE);
}

/// Les deux joues, à `d` de part et d'autre de `x`.
fn joues(p: &Plume, x: f32, d: f32, y: f32, r: f32, c: Color) {
    p.plein(&ellipse(x - d, y, r, r * 0.7, 0.0, 14), c, c);
    p.plein(&ellipse(x + d, y, r, r * 0.7, 0.0, 14), c, c);
}

/// Un bouquet de paille qui sort d'une manche, d'un chapeau : `n` brins en éventail autour de l'angle `a`.
fn paille(p: &Plume, x: f32, y: f32, a: f32, ouvre: f32, l: f32, n: usize) {
    let mut v = vec![];
    for k in 0..2 * n - 1 {
        let b = a + ouvre * (k as f32 / (2 * n - 2) as f32 - 0.5);
        let r = if k % 2 == 0 { l * (0.88 + 0.24 * des(k as u32, 91)) } else { l * 0.66 };
        v.push(vec2(x, y) + Vec2::from_angle(b) * r);
    }
    let n = Vec2::from_angle(a + PI * 0.5) * l * 0.36;
    v.extend([vec2(x, y) + n, vec2(x, y) - n]);
    creux(&p.trait_de(3.0), &v, hex(0xFFE9A4), hex(0xEDBE62));
}

fn citrouille(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.4, 0.0);
    let q = p.plie(Vec2::ZERO, 0.0, 1.0 + 0.022 * s, 1.0 + 0.026 * onde(vie, 3.4, 2.6));
    // La vrille, qui s'enroule et se déroule.
    let tours = 6.6 - 2.6 * onde(vie, 5.2, 0.0);
    let (mut v, mut c) = (vec![], vec2(-4.0, -82.0));
    for i in 0..=30 {
        let k = i as f32 / 30.0;
        v.push(c);
        c += Vec2::from_angle(-2.2 - 1.1 * k - tours * k * k * k) * 3.1;
    }
    q.trait_de(3.4).tige(&v, 3.4, hex(0x9CBF5E));
    // Les côtes, du bord vers le milieu.
    for (x, rx, ry, h, b) in [(46.0f32, 21.0f32, 34.0f32, 0xFDB45Cu32, 0xDB7436u32), (26.0, 25.0, 40.0, 0xFFBE66, 0xE57E3A)] {
        for sx in [-1.0f32, 1.0] {
            q.forme(&ellipse(sx * x, -ry - 3.0, rx, ry, 0.0, 30), hex(h), mele(b, 0xB95A34, if sx > 0.0 { 0.28 } else { 0.0 }));
        }
    }
    q.forme(&ellipse(0.0, -44.0, 23.0, 43.0, 0.0, 32), hex(0xFFCB78), hex(0xEB8A3E));
    q.plein(&ellipse(-31.0, -58.0, 5.0, 15.0, 0.16, 14), voile(0xFFF6DC, 0.62), voile(0xFFF6DC, 0.3));
    q.plein(&ellipse(-52.0, -50.0, 3.6, 10.0, 0.14, 12), voile(0xFFF6DC, 0.5), voile(0xFFF6DC, 0.2));
    q.plein(&ellipse(-8.0, -62.0, 4.4, 13.0, 0.1, 12), voile(0xFFF6DC, 0.6), voile(0xFFF6DC, 0.25));
    for (x, y, h) in [(34.0, -34.0, 20.0), (54.0, -30.0, 14.0), (9.0, -22.0, 14.0), (-24.0, -20.0, 12.0)] {
        q.ligne(&courbe(&[(x, y - h * 0.5), (x + 2.0, y), (x, y + h * 0.5)]), 2.6, hex(0xD0703A));
    }
    // La feuille et la queue.
    let f = q.plie(vec2(6.0, -82.0), 0.07 * onde(vie, 2.9, 1.0), 1.0, 1.0);
    creux(&f.trait_de(4.0), &lisse(&[(4.0, -82.0), (14.0, -96.0), (29.0, -103.0), (37.0, -95.0), (53.0, -95.0), (51.0, -82.0), (58.0, -70.0), (42.0, -66.0), (31.0, -57.0), (20.0, -69.0)]), hex(0xBFDC83), hex(0x7FAE52));
    traits(&f, 2.3, hex(0x5F8C40), &[&[(12.0, -83.0), (28.0, -82.0), (46.0, -78.0)], &[(24.0, -82.0), (30.0, -94.0)], &[(28.0, -81.0), (32.0, -67.0)]]);
    q.forme(&lisse(&[(-13.0, -78.0), (-7.0, -88.0), (-5.0, -100.0), (3.0, -108.0), (13.0, -104.0), (9.0, -94.0), (10.0, -86.0), (16.0, -78.0), (2.0, -75.0)]), hex(0xB9BE72), hex(0x7F9450));
    q.ligne(&courbe(&[(1.0, -80.0), (0.0, -90.0), (4.0, -101.0)]), 2.4, hex(0x64763C));
    // Une coccinelle grimpe sur la côte.
    let m = 0.5 + 0.5 * onde(vie, 9.0, 0.6);
    let b = q.va(-27.0 + 3.0 * m, -26.0 - 16.0 * m).plie(Vec2::ZERO, 0.25, 1.0, 1.0);
    b.plein(&ellipse(0.0, -5.5, 4.0, 3.6, 0.0, 12), b.encre, b.encre);
    b.plein(&ellipse(0.0, 1.0, 6.4, 7.0, 0.0, 16), hex(0xF26A56), hex(0xCE4440));
    b.ligne(&poly(&[(0.0, -5.0), (0.0, 7.0)]), 1.5, b.encre);
    for (x, y) in [(-3.2, -0.6), (3.2, -0.6), (-2.8, 4.0), (2.8, 4.0)] {
        b.rond(x, y, 1.3, b.encre);
    }
}

fn brouette(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 2.2, 0.0);
    let p4 = p.trait_de(4.0);
    // Le pied du fond.
    p4.tige(&poly(&[(-16.0, -46.0), (-20.0, -8.0)]), 5.0, hex(0xA97B5A));
    // Le foin, hérissé, qui frémit.
    let foin = p.plie(vec2(0.0, -92.0), 0.014 * s, 1.0, 1.0 + 0.02 * s);
    let mut v = vec![];
    for k in 0..=18 {
        let a = PI * (1.0 + k as f32 / 18.0);
        let r = if k % 2 == 1 { 1.0 + 0.05 * des(k, 92) } else { 0.89 };
        v.push(vec2(1.0 + 60.0 * r * a.cos(), -98.0 + 46.0 * r * a.sin() + 1.4 * onde(vie, 1.7, k as f32)));
    }
    foin.forme(&v, hex(0xFFEBA6), hex(0xE9B450));
    for k in 0..30u32 {
        let (a, r) = (PI * (1.08 + 0.84 * des(k, 93)), 0.3 + 0.46 * des(k, 94));
        let (x, y) = (1.0 + 52.0 * r * a.cos(), -101.0 + 43.0 * r * a.sin());
        let b = -PI * 0.5 + 1.5 * (des(k, 95) - 0.5) + x * 0.012;
        foin.ligne(&poly(&[(x, y), (x + 11.0 * b.cos(), y + 11.0 * b.sin())]), 2.0, hex(if k % 3 == 0 { 0xFFF8D2 } else { 0xCF9640 }));
    }
    // Deux carottes et un chou, de la récolte.
    for (x, y, a) in [(-49.0f32, -110.0f32, -0.55f32), (-31.0, -114.0, -0.25)] {
        let c = foin.plie(vec2(x, y), a + 0.04 * onde(vie, 1.9, x), 1.0, 1.0).trait_de(3.4);
        for d in [-7.0f32, 7.0, 0.0] {
            c.tige(&courbe(&[(x, y - 6.0), (x + d * 0.6, y - 15.0), (x + d * 1.3, y - 22.0)]), 3.4, hex(0x9CC765));
        }
        c.forme(&lisse(&[(x - 9.0, y - 2.0), (x - 4.0, y - 9.0), (x + 4.0, y - 9.0), (x + 9.0, y - 2.0), (x + 6.0, y + 16.0), (x, y + 32.0), (x - 6.0, y + 16.0)]), hex(0xFFAE62), hex(0xEE7F3C));
        traits(&c, 2.0, hex(0xC9602E), &[&[(x - 5.0, y + 1.0), (x, y + 1.6)], &[(x, y + 7.0), (x + 4.4, y + 6.4)]]);
    }
    let c = foin.va(38.0, -108.0).trait_de(3.8);
    c.forme(&bosses(0.0, 0.0, 23.0, 21.0, 8, 0.1, 0.6), hex(0xC9E6A0), hex(0x86B866));
    c.trait_de(3.0).forme(&lisse(&[(-14.0, 4.0), (-13.0, -8.0), (0.0, -14.0), (13.0, -8.0), (14.0, 4.0), (0.0, 12.0)]), hex(0xE2F2BE), hex(0xA9D183));
    traits(&c, 2.2, hex(0x7FAF60), &[&[(-1.0, 10.0), (-2.0, -2.0), (4.0, -12.0)], &[(-2.0, 1.0), (-6.0, -3.0), (-10.0, -4.0)], &[(-1.0, 5.0), (5.0, 1.0), (10.0, 0.0)]]);
    // La grande roue, à rayons.
    let r = p.va(72.0, -31.0).plie(Vec2::ZERO, 0.6 * onde(vie, 4.6, 0.0), 1.0, 1.0);
    r.forme(&ellipse(0.0, 0.0, 31.0, 31.0, 0.0, 38), hex(0x8D7B80), hex(0x67565E));
    r.trait_de(3.2).forme(&ellipse(0.0, 0.0, 21.5, 21.5, 0.0, 30), hex(0xFFF4DE), hex(0xEBCFAE));
    for k in 0..4 {
        let d = Vec2::from_angle(k as f32 * PI / 4.0 + 0.3) * 20.0;
        r.ligne(&[-d, d], 4.4, hex(0xC98F62));
    }
    r.trait_de(3.0).forme(&ellipse(0.0, 0.0, 7.0, 7.0, 0.0, 18), hex(0xFFE6A6), hex(0xE0A458));
    p.ligne(&(0..8).map(|k| vec2(72.0, -31.0) + Vec2::from_angle(-2.6 + 0.16 * k as f32) * 26.6).collect::<Vec<_>>(), 2.8, voile(0xFFFFFF, 0.4));
    // Les brancards et le pied de devant.
    p4.tige(&courbe(&[(72.0, -31.0), (30.0, -42.0), (-36.0, -54.0), (-72.0, -67.0), (-98.0, -80.0)]), 7.0, hex(0xCB9465));
    p4.tige(&poly(&[(-30.0, -50.0), (-38.0, -4.0)]), 6.5, hex(0xCB9465));
    p4.tige(&poly(&[(-37.0, -22.0), (-6.0, -46.0)]), 4.0, hex(0xCB9465));
    p4.tige(&poly(&[(-81.0, -71.5), (-99.0, -80.5)]), 9.0, hex(0x6FA6B4));
    // La caisse d'émail, par-dessus la charge.
    p.forme(&lisse(&[(-64.0, -101.0), (0.0, -102.0), (66.0, -101.0), (58.0, -82.0), (34.0, -46.0), (22.0, -42.0), (-32.0, -45.0), (-42.0, -51.0), (-57.0, -82.0)]), hex(0xF7A08A), hex(0xCF5F55));
    p.plein(&lisse(&[(40.0, -92.0), (57.0, -93.0), (49.0, -75.0), (31.0, -48.0), (16.0, -46.0), (30.0, -68.0)]), voile(0xB24A4A, 0.3), voile(0xB24A4A, 0.3));
    p.ligne(&courbe(&[(-52.0, -88.0), (-46.0, -73.0), (-38.0, -58.0)]), 5.0, voile(0xFFFFFF, 0.6));
    for x in [-26.0f32, -4.0, 18.0] {
        p.rond(x, -52.0 + 0.04 * x, 2.4, hex(0xFFD9C4));
    }
    p4.forme(&arrondi(-70.0, -106.0, 142.0, 11.0, 5.0), hex(0xFFC4AE), hex(0xE98A78));
    traits(p, 2.6, hex(0xFFE08C), &[&[(-9.0, -105.0), (-5.0, -98.0), (-6.0, -91.0)], &[(2.0, -105.0), (6.0, -98.0), (5.0, -85.0)], &[(51.0, -105.0), (55.0, -98.0), (54.0, -92.0)]]);
}

fn coq(p: &Plume, vie: Option<f32>) {
    let p4 = p.trait_de(4.0);
    // La botte de foin.
    p.forme(&arrondi(-62.0, -43.0, 124.0, 43.0, 8.0), hex(0xFFE79C), hex(0xE2AC4C));
    for k in 0..30u32 {
        let (x, y) = (-56.0 + 98.0 * des(k, 96), -38.0 + 33.0 * des(k, 97));
        p.ligne(&poly(&[(x, y), (x + 12.0, y + 5.0 * (des(k, 98) - 0.5))]), 2.0, hex(if k % 3 == 0 { 0xFFF8D0 } else { 0xCB9440 }));
    }
    traits(p, 4.2, hex(0xC4714A), &[&[(-30.0, -38.0), (-28.0, -22.0), (-30.0, -5.0)], &[(28.0, -38.0), (30.0, -22.0), (28.0, -5.0)]]);
    // Il se dresse pour chanter.
    let chant = geste(vie, 5.2, 2.3, 0.4).powf(0.45);
    let tremble = if chant > 0.8 { 0.02 * onde(vie, 0.21, 0.0) } else { 0.0 };
    let q = p.va(14.0, 0.0);
    // Les pattes.
    for x in [-9.0f32, 9.0] {
        p4.va(14.0, 0.0).tige(&poly(&[(x, -66.0), (x + 1.0, -47.0)]), 4.4, hex(0xFFC35E));
        q.trait_de(3.0).forme(&lisse(&[(x - 7.0, -42.0), (x - 2.0, -49.0), (x + 5.0, -48.0), (x + 13.0, -42.0), (x + 4.0, -41.0)]), hex(0xFFCF70), hex(0xEDA040));
    }
    let q = q.plie(vec2(0.0, -62.0), -0.1 * chant, 1.0, 1.0);
    // La queue en panache, une plume après l'autre.
    for (k, (pts, l, h, b)) in [
        ([(-26.0f32, -92.0f32), (-46.0, -112.0), (-74.0, -108.0), (-86.0, -82.0)], 15.0f32, 0x7A6CB0u32, 0x5B5296u32),
        ([(-26.0, -96.0), (-44.0, -128.0), (-72.0, -132.0), (-88.0, -108.0)], 16.0, 0x62B3AE, 0x3E8A92),
        ([(-24.0, -98.0), (-34.0, -138.0), (-58.0, -152.0), (-80.0, -136.0)], 16.0, 0x8CC46E, 0x5E9C58),
        ([(-20.0, -98.0), (-20.0, -138.0), (-36.0, -158.0), (-58.0, -154.0)], 15.0, 0xF9B858, 0xE8893E),
        ([(-24.0, -90.0), (-42.0, -96.0), (-60.0, -88.0), (-66.0, -68.0)], 13.0, 0xE98068, 0xC4554E),
    ].into_iter().enumerate() {
        let f = k as f32;
        let d = 3.4 * onde(vie, 2.3, f * 0.8) + 3.0 * chant;
        let v: Vec<(f32, f32)> = pts.iter().enumerate().map(|(i, &(x, y))| (x - 0.12 * d * i as f32, y + d * i as f32 * 0.5)).collect();
        let v = courbe(&v);
        membre(&q.trait_de(3.8), &v, |k| l * (0.62 + 0.5 * (k * PI * 0.86).sin()) * (1.0 - 0.42 * k * k), hex(b), hex(h));
        q.ligne(&v[4..v.len() - 3].to_vec(), 2.2, voile(0xFFFFFF, 0.42));
    }
    // Le corps.
    q.forme(&lisse(&[(34.0, -92.0), (27.0, -72.0), (6.0, -60.0), (-18.0, -65.0), (-36.0, -84.0), (-38.0, -100.0), (-20.0, -103.0), (4.0, -112.0), (28.0, -110.0)]), hex(0xE98A5C), hex(0xB4513F));
    for (x, y) in [(16.0, -72.0), (4.0, -67.0), (22.0, -82.0)] {
        q.ligne(&courbe(&[(x - 5.0, y - 1.0), (x, y + 4.0), (x + 5.0, y - 1.0)]), 2.6, hex(0x8F3B34));
    }
    // L'aile.
    let a = q.plie(vec2(4.0, -98.0), 0.16 * chant * (1.0 + 0.6 * onde(vie, 0.42, 0.0)), 1.0, 1.0).trait_de(4.0);
    a.forme(&lisse(&[(12.0, -98.0), (12.0, -84.0), (0.0, -76.0), (-16.0, -76.0), (-34.0, -84.0), (-22.0, -92.0), (-8.0, -101.0), (4.0, -104.0)]), hex(0x7CC0B4), hex(0x43898E));
    traits(&a, 2.6, hex(0xD5F0E0), &[&[(4.0, -86.0), (-8.0, -84.0), (-22.0, -85.0)], &[(6.0, -94.0), (-4.0, -92.0), (-14.0, -91.0)]]);
    // La tête et son camail doré.
    let h = q.plie(vec2(16.0, -100.0), -0.3 * chant + tremble + 0.06 * onde(vie, 2.6, 0.0) * (1.0 - chant), 1.0, 1.0 + 0.07 * chant);
    let r = h.trait_de(3.8);
    soude(&r, |z| {
        for (x, y, a, b) in [(15.0, -149.0, 6.0, 8.0), (25.0, -154.0, 6.6, 9.4), (35.0, -150.0, 5.6, 8.0)] {
            z.forme(&ellipse(x, y, a, b, 0.24 * (x - 25.0) / 10.0, 18), hex(0xF7766A), hex(0xD9484A));
        }
    });
    let o = 6.0 * chant;
    r.forme(&lisse(&[(38.0, -120.0), (44.0, -114.0), (43.0, -103.0), (36.0, -101.0), (32.0, -111.0)]), hex(0xF7766A), hex(0xD9484A));
    r.trait_de(3.2).forme(&poly(&[(36.0, -127.0), (51.0 - o * 0.5, -122.6 + o), (36.0, -118.6 + o * 0.3)]), hex(0xF2A844), hex(0xD9822F));
    r.trait_de(3.2).forme(&poly(&[(36.0, -136.0), (46.0, -133.5 - o * 0.4), (58.0, -125.0 - o), (36.0, -123.0)]), hex(0xFFD37A), hex(0xF0A03E));
    h.forme(&lisse(&[(26.0, -147.0), (38.0, -141.0), (42.0, -128.0), (38.0, -114.0), (42.0, -98.0), (35.0, -87.0), (27.0, -92.0), (19.0, -84.0), (11.0, -91.0), (0.0, -88.0), (-3.0, -98.0), (6.0, -114.0), (12.0, -136.0)]), hex(0xFFE08E), hex(0xEE9A3E));
    for (x, y, l) in [(12.0, -108.0, 12.0), (22.0, -104.0, 11.0), (31.0, -106.0, 11.0), (18.0, -121.0, 9.0)] {
        h.ligne(&courbe(&[(x + 2.0, y - l * 0.5), (x, y), (x + 0.5, y + l * 0.6)]), 2.4, hex(0xC9702E));
    }
    h.plein(&ellipse(34.0, -122.0, 5.0, 3.8, 0.0, 14), hex(0xF79A7C), hex(0xF79A7C));
    if chant > 0.5 {
        h.crayon(&courbe(&[(25.0, -131.0), (30.0, -135.0), (35.0, -131.0)]), 3.2);
    } else {
        oeil(&h, 30.0, -132.4, 4.8, vie, 3.7, false);
    }
    // Son chant, en ondes.
    if chant > 0.4 {
        for k in 0..3 {
            let u = (vie.unwrap_or(0.0) * 1.1 + k as f32 / 3.0).fract();
            let (c, r) = (vec2(66.0, -146.0), 8.0 + 26.0 * u);
            let arc: Vec<Vec2> = (0..9).map(|i| c + Vec2::from_angle(-1.25 + 1.3 * i as f32 / 8.0) * r).collect();
            p.ligne(&arc, 3.0, voile(0xFFF6D2, (u * PI).sin() * (chant * 2.0 - 0.8).clamp(0.0, 1.0)));
        }
    }
}

fn mouton(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.3, 0.0);
    let p4 = p.trait_de(4.0);
    // Les pattes : deux derrière, deux devant.
    for (x, h, b) in [(-25.0f32, 0x8A6A68u32, 0x6E5254u32), (35.0, 0x8A6A68, 0x6E5254), (-47.0, 0xA5827C, 0x7F605E), (13.0, 0xA5827C, 0x7F605E)] {
        p4.forme(&arrondi4(x - 7.5, -36.0, 15.0, 36.0, [4.0, 4.0, 5.0, 5.0]), hex(h), hex(b));
        p.plein(&arrondi(x - 5.4, -8.0, 10.8, 6.0, 3.0), voile(0x4C3230, 0.5), voile(0x4C3230, 0.5));
    }
    // La toison.
    let q = p.plie(vec2(-8.0, -30.0), 0.0, 1.0 + 0.01 * s, 1.0 + 0.02 * s);
    let queue = q.plie(vec2(-66.0, -76.0), 0.2 * onde(vie, 0.9, 0.0) * geste(vie, 4.0, 1.8, 0.0), 1.0, 1.0);
    queue.trait_de(4.0).forme(&bosses(-70.0, -70.0, 11.0, 13.0, 5, 0.16, 0.4), hex(0xFFF9EE), hex(0xE8D6C6));
    q.forme(&bosses(-8.0, -68.0, 65.0, 46.0, 13, 0.13, 0.2), hex(0xFFFDF6), hex(0xE6D2C2));
    q.plein(&lisse(&[(-54.0, -50.0), (-28.0, -40.0), (6.0, -39.0), (34.0, -48.0), (24.0, -35.0), (-8.0, -30.0), (-40.0, -36.0)]), hex(0xE6CFC2), hex(0xDDC0B4));
    for (x, y, r, sx) in [(-44.0, -86.0, 9.0, 1.0), (-18.0, -96.0, 9.0, -1.0), (-52.0, -60.0, 8.0, -1.0), (-28.0, -70.0, 10.0, 1.0), (-6.0, -52.0, 9.0, 1.0), (-32.0, -46.0, 7.0, -1.0), (4.0, -78.0, 8.0, 1.0f32)] {
        let v: Vec<Vec2> = (0..14).map(|i| { let k = i as f32 / 13.0; vec2(x, y) + Vec2::from_angle(-2.6 + 5.4 * k) * vec2(sx, 1.0) * r * (1.0 - 0.72 * k) }).collect();
        q.ligne(&v, 2.8, hex(0xD3B5A4));
    }
    // La tête, qui mâche.
    let m = onde(vie, 1.0, 0.0);
    let h = q.plie(vec2(36.0, -74.0), 0.04 * onde(vie, 4.4, 1.0), 1.0, 1.0).va(46.0, -76.0);
    let o = 0.5 * geste(vie, 3.7, 0.4, 0.0);
    for (sx, d) in [(-1.0f32, 0.0f32), (1.0, o)] {
        let e = h.plie(vec2(sx * 17.0, -14.0), sx * (0.1 - d), 1.0, 1.0).trait_de(4.0);
        e.forme(&lisse(&[(sx * 14.0, -20.0), (sx * 27.0, -22.0), (sx * 39.0, -12.0), (sx * 36.0, -3.0), (sx * 24.0, -5.0), (sx * 14.0, -9.0)]), hex(0x9C7B78), hex(0x7C5D5E));
        e.plein(&lisse(&[(sx * 20.0, -16.0), (sx * 28.0, -17.0), (sx * 34.0, -10.0), (sx * 26.0, -9.0)]), hex(0xE8B0A6), hex(0xE8B0A6));
    }
    // Un brin de trèfle au coin de la bouche.
    let b = h.plie(vec2(8.0, 22.0), 0.16 * m, 1.0, 1.0).trait_de(3.0);
    b.tige(&courbe(&[(6.0, 22.0), (18.0, 25.0), (27.0, 20.0)]), 2.4, hex(0x9CC765));
    for (x, y) in [(27.0, 14.0), (33.0, 20.0), (27.0, 25.0)] {
        b.forme(&ellipse(x, y, 5.0, 4.6, 0.0, 12), hex(0xBFE08A), hex(0x8DBB5C));
    }
    h.forme(&lisse(&[(0.0, -30.0), (17.0, -26.0), (21.0, -8.0), (17.0, 12.0), (12.0 + m, 26.0 + m), (0.0, 31.0 + 1.6 * m), (-12.0 + m, 26.0 + m), (-17.0, 12.0), (-21.0, -8.0), (-17.0, -26.0)]), hex(0xA58480), hex(0x7E5F60));
    h.plein(&lisse(&[(0.0, 6.0), (11.0, 11.0), (10.0 + m, 23.0 + m), (0.0, 27.0 + 1.4 * m), (-10.0 + m, 23.0 + m), (-11.0, 11.0)]), hex(0xC9A79E), hex(0xB08C86));
    h.plein(&lisse(&[(-5.0, 9.0), (0.0, 7.6), (5.0, 9.0), (0.0, 14.0)]), p.encre, p.encre);
    h.crayon(&poly(&[(0.0, 13.0), (m * 0.5, 20.0 + m * 0.6)]), 2.2);
    h.crayon(&courbe(&[(-7.0 + m, 18.0 + m), (m, 22.0 + m), (7.0 + m, 18.0 + m)]), 2.6);
    oeil(&h, -10.0, -5.0, 4.3, vie, 4.9, true);
    oeil(&h, 10.0, -5.0, 4.3, vie, 4.9, true);
    joues(&h, 0.0, 14.0, 5.0, 4.0, voile(0xF5A091, 0.8));
    h.trait_de(4.0).forme(&bosses(0.0, -27.0, 20.0, 12.0, 7, 0.16, 0.3), hex(0xFFFDF6), hex(0xEBD9CA));
}

fn cochon(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.1, 0.0);
    let p4 = p.trait_de(4.0);
    // La queue en tire-bouchon, qui se tortille.
    let v: Vec<Vec2> = (0..=34).map(|i| {
        let k = i as f32 / 34.0;
        let a = 0.6 + k * 12.4 + 0.7 * onde(vie, 0.8, 0.0) * k;
        vec2(62.0 + 25.0 * k - 6.2 * a.cos() * (0.4 + 0.6 * k), -62.0 - 9.0 * k + 9.0 * a.sin() * (0.35 + 0.65 * k))
    }).collect();
    p.trait_de(3.4).tige(&v, 4.6, hex(0xF7A9A0));
    // Les pattes du fond.
    for x in [-14.0f32, 34.0] {
        p4.forme(&arrondi4(x - 9.0, -34.0, 18.0, 33.0, [5.0, 5.0, 6.0, 6.0]), hex(0xEE9C94), hex(0xD67F7C));
    }
    // Le corps, tout rond.
    let c = p.plie(Vec2::ZERO, 0.0, 1.0 + 0.006 * s, 1.0 + 0.014 * s);
    c.forme(&lisse(&[(-44.0, -20.0), (-58.0, -52.0), (-42.0, -86.0), (-4.0, -100.0), (36.0, -96.0), (64.0, -74.0), (68.0, -46.0), (54.0, -20.0), (6.0, -10.0)]), hex(0xFFCFC2), hex(0xF09F98));
    c.plein(&ellipse(14.0, -88.0, 22.0, 5.0, -0.04, 18), voile(0xFFFFFF, 0.55), voile(0xFFFFFF, 0.25));
    // Il sort de la flaque : de la boue sur la cuisse.
    c.plein(&lisse(&[(26.0, -52.0), (34.0, -64.0), (48.0, -62.0), (58.0, -50.0), (52.0, -36.0), (40.0, -40.0), (30.0, -36.0)]), hex(0xB98A6A), hex(0x9C6E54));
    for (x, y, r) in [(20.0, -36.0, 3.6), (28.0, -28.0, 2.6), (52.0, -72.0, 3.0)] {
        c.rond(x, y, r, hex(0xAB7C5F));
    }
    // Les pattes de devant, aux petits sabots.
    for x in [-36.0f32, 48.0] {
        p4.forme(&lisse(&[(x - 10.0, -32.0), (x + 11.0, -32.0), (x + 11.0, -10.0), (x + 11.0, 0.0), (x, 1.0), (x - 11.0, 0.0), (x - 11.0, -10.0)]), hex(0xFBBDB2), hex(0xEA948F));
        p.plein(&arrondi4(x - 9.0, -9.0, 18.0, 8.0, [2.0, 2.0, 5.0, 5.0]), hex(0xA8736C), hex(0x8E5C5A));
        p.crayon(&poly(&[(x, -9.0), (x, -2.0)]), 2.4);
        p.plein(&arrondi(x - 9.0, -34.0, 18.0, 10.0, 3.0), hex(0xF6B0A7), hex(0xF8B5AB));
    }
    // La tête, tournée vers nous ; une oreille se secoue.
    let h = c.plie(vec2(-40.0, -40.0), 0.035 * onde(vie, 4.3, 0.8), 1.0, 1.0).va(-46.0, -58.0);
    for (sx, o) in [(-1.0f32, geste(vie, 4.6, 0.5, 1.0)), (1.0, geste(vie, 5.9, 0.5, 3.0))] {
        let e = h.plie(vec2(sx * 22.0, -28.0), sx * 0.3 * o, 1.0, 1.0).trait_de(4.0);
        e.forme(&lisse(&[(sx * 9.0, -31.0), (sx * 20.0, -45.0), (sx * 37.0, -53.0), (sx * 42.0, -38.0), (sx * 37.0, -20.0), (sx * 27.0, -16.0)]), hex(0xFBB9AE), hex(0xEE9790));
        e.plein(&lisse(&[(sx * 20.0, -32.0), (sx * 26.0, -40.0), (sx * 35.0, -45.0), (sx * 36.0, -35.0), (sx * 32.0, -24.0)]), hex(0xE98A88), hex(0xF2A29C));
    }
    h.forme(&lisse(&[(0.0, 33.0), (26.0, 27.0), (39.0, 5.0), (34.0, -20.0), (14.0, -35.0), (-14.0, -35.0), (-34.0, -20.0), (-39.0, 5.0), (-26.0, 27.0)]), hex(0xFFD6CA), hex(0xF6ACA3));
    h.plein(&ellipse(-13.0, -26.0, 11.0, 4.4, -0.25, 14), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.3));
    yeux(&h, -5.0, -8.0, 18.0, 5.0, vie, 4.1);
    joues(&h, -3.5, 26.5, 5.0, 6.4, hex(0xF58E8A));
    let g = h.plie(vec2(-5.0, 8.0), 0.0, 1.0 + 0.05 * onde(vie, 0.6, 0.0) * geste(vie, 3.0, 1.4, 0.0), 1.0 - 0.07 * onde(vie, 0.6, 0.0) * geste(vie, 3.0, 1.4, 0.0));
    h.crayon(&courbe(&[(-19.0, 20.0), (-12.0, 26.0), (-4.0, 27.5), (5.0, 26.0), (12.0, 19.0)]), 3.2);
    g.trait_de(4.0).forme(&ellipse(-5.0, 8.0, 17.0, 12.4, 0.0, 26), hex(0xFFB9AE), hex(0xEC8C89));
    for x in [-11.0, 1.0] {
        g.plein(&ellipse(x, 8.6, 3.0, 4.6, 0.0, 12), hex(0xA9504F), hex(0xA9504F));
    }
}

fn epouvantail(p: &Plume, vie: Option<f32>) {
    let vent = onde(vie, 2.6, 0.0);
    let q = p.plie(Vec2::ZERO, 0.014 * onde(vie, 5.2, 0.4), 1.0, 1.0);
    let p4 = q.trait_de(4.0);
    // Le piquet et la traverse.
    q.forme(&poly(&[(-6.5, 0.0), (-6.5, -84.0), (6.5, -84.0), (6.5, 0.0)]), hex(0xC9966C), hex(0x9E6E4E));
    traits(&q, 2.2, hex(0x8A5C42), &[&[(-1.5, -52.0), (-1.5, -30.0)], &[(2.0, -24.0), (2.0, -10.0)]]);
    for (x, a) in [(-64.0f32, PI), (64.0, 0.0)] {
        paille(&q, x, -144.0, a + 0.1 * vent, 1.5, 21.0, 3);
    }
    // Quelques blés à son pied.
    for (x, h, d) in [(-15.0f32, 34.0f32, -7.0f32), (15.0, 38.0, 8.0), (-7.0, 24.0, -3.0), (8.0, 22.0, 4.0)] {
        let d = d + 2.4 * onde(vie, 2.6, x * 0.1);
        let t = p.trait_de(3.0);
        t.tige(&courbe(&[(x * 0.6, 1.0), (x * 0.8 + d * 0.3, -h * 0.6), (x + d, -h)]), 2.2, hex(0xE2B55C));
        t.forme(&ellipse(x + d * 1.15, -h - 5.0, 4.4, 9.0, 0.05 * d, 14), hex(0xFFE9A4), hex(0xE6B152));
    }
    // De la paille sous la chemise.
    for (x, a) in [(-20.0f32, 1.9f32), (0.0, 1.57), (20.0, 1.25)] {
        paille(&q, x, -76.0, a + 0.06 * vent, 1.0, 22.0, 3);
    }
    // Les manches, que le vent gonfle.
    for sx in [-1.0f32, 1.0] {
        let f = 4.0 * onde(vie, 1.5, sx * 1.2);
        let m = [(20.0, -162.0), (44.0, -160.0), (66.0, -161.0 - f * 0.3), (69.0, -146.0), (66.0, -124.0 + f), (54.0, -128.0 + f * 0.5), (38.0, -124.0 - f * 0.6), (20.0, -120.0)].map(|(x, y): (f32, f32)| (sx * x, y));
        p4.forme(&lisse(&m), hex(0xA9C6E6), hex(0x6F93C4));
        for (x, d) in [(34.0f32, 0.2f32), (50.0, 0.7)] {
            q.ligne(&courbe(&[(sx * x, -158.0), (sx * (x + 1.0), -143.0), (sx * x, -130.0 + f * (d - 0.4))]), 4.2, hex(0xDCE9F4));
        }
        q.ligne(&courbe(&[(sx * 26.0, -143.0), (sx * 46.0, -144.0), (sx * 65.0, -143.0)]), 4.2, hex(0xDCE9F4));
    }
    // La chemise à carreaux.
    let corps = poly(&[(-24.0, -163.0), (24.0, -163.0), (31.0, -150.0), (32.0, -112.0), (37.0, -73.0), (26.0, -78.0), (15.0, -69.0), (3.0, -78.0), (-9.0, -69.0), (-20.0, -78.0), (-36.0, -72.0), (-32.0, -112.0), (-31.0, -150.0)]);
    q.forme(&corps, hex(0xB7D1EC), hex(0x6F93C4));
    for y in [-146.0f32, -127.0, -108.0, -89.0] {
        let l = 27.0 + (y + 146.0) * 0.06;
        q.ligne(&poly(&[(-l, y), (l, y)]), 4.6, hex(0xDCE9F4));
    }
    traits(&q, 4.6, hex(0xDCE9F4), &[&[(-19.0, -158.0), (-21.0, -82.0)], &[(19.0, -158.0), (21.0, -82.0)]]);
    cercle(&q, &corps, 4.5);
    q.crayon(&poly(&[(0.0, -158.0), (0.0, -80.0)]), 2.6);
    for y in [-137.0, -118.0, -99.0] {
        q.trait_de(2.4).forme(&ellipse(0.0, y, 3.8, 3.8, 0.0, 12), hex(0xFFF1D6), hex(0xE9C99C));
    }
    // Deux pièces, cousues à gros points.
    for (x, y, l, a, h, b) in [(18.0f32, -96.0f32, 17.0f32, 0.16f32, 0xF7A08Au32, 0xE0746Au32), (-19.0, -122.0, 13.0, -0.2, 0xFFDD94, 0xEDB45C)] {
        let r = q.plie(vec2(x, y), a, 1.0, 1.0);
        r.trait_de(3.0).forme(&arrondi(x - l * 0.5, y - l * 0.5, l, l, 2.5), hex(h), hex(b));
        for d in [-0.25f32, 0.25] {
            for (u, v) in [(d, -0.5f32), (d, 0.5), (-0.5, d), (0.5, d)] {
                let k = if u.abs() == 0.5 { vec2(3.4, 0.0) } else { vec2(0.0, 3.4) };
                let c = vec2(x + u * l, y + v * l);
                r.crayon(&[c - k, c + k], 2.0);
            }
        }
    }
    // La tête de toile, sous le chapeau.
    let h = q.plie(vec2(0.0, -162.0), 0.05 * onde(vie, 3.7, 1.0), 1.0, 1.0);
    for (x, a) in [(-21.0f32, 2.5f32), (21.0, 0.64)] {
        paille(&h, x * 0.9, -190.0, a, 1.1, 22.0, 3);
    }
    h.forme(&lisse(&[(0.0, -159.0), (16.0, -163.0), (26.0, -178.0), (25.0, -194.0), (12.0, -206.0), (-12.0, -206.0), (-25.0, -194.0), (-26.0, -178.0), (-16.0, -163.0)]), hex(0xFFEBC4), hex(0xE6BE88));
    yeux(&h, 0.0, -186.0, 11.0, 3.9, vie, 5.3);
    joues(&h, 0.0, 17.0, -178.0, 4.8, hex(0xF7A184));
    h.trait_de(2.8).forme(&poly(&[(-3.6, -183.0), (3.6, -183.0), (0.0, -176.0)]), hex(0xF9A25C), hex(0xE77E40));
    h.crayon(&courbe(&[(-11.0, -174.0), (-5.0, -169.5), (0.0, -168.5), (5.0, -169.5), (11.0, -174.0)]), 2.6);
    traits(&h, 1.9, p.encre, &[&[(-6.6, -173.8), (-6.6, -167.8)], &[(0.0, -171.4), (0.0, -165.4)], &[(6.6, -173.8), (6.6, -167.8)]]);
    // Le foulard, dont le bout vole.
    let f = h.plie(vec2(12.0, -160.0), 0.22 * vent - 0.1, 1.0, 1.0).trait_de(3.4);
    f.forme(&lisse(&[(10.0, -162.0), (24.0, -160.0), (38.0, -153.0), (35.0, -143.0), (22.0, -149.0), (9.0, -154.0)]), hex(0xF2857A), hex(0xCF5A58));
    h.trait_de(3.6).forme(&lisse(&[(-20.0, -165.0), (0.0, -160.0), (20.0, -165.0), (18.0, -155.0), (0.0, -149.0), (-18.0, -155.0)]), hex(0xF9998A), hex(0xDB6660));
    // Le chapeau de paille.
    let c = h.va(-1.0, -5.0).plie(vec2(0.0, -200.0), -0.07 + 0.02 * vent, 1.0, 1.0);
    c.forme(&lisse(&[(-23.0, -201.0), (-20.0, -219.0), (-9.0, -230.0), (4.0, -226.0), (15.0, -228.0), (21.0, -216.0), (23.0, -201.0), (0.0, -197.0)]), hex(0xFFE7A2), hex(0xE9B65C));
    c.plein(&poly(&[(-22.0, -210.0), (22.0, -210.0), (23.0, -201.0), (-23.0, -201.0)]), hex(0xD9685E), hex(0xC4524E));
    c.forme(&lisse(&[(-46.0, -197.0), (-26.0, -204.0), (0.0, -206.0), (26.0, -204.0), (46.0, -197.0), (28.0, -193.0), (0.0, -191.0), (-28.0, -193.0)]), hex(0xFFE39A), hex(0xE2AA50));
    traits(&c, 2.2, hex(0xC98F3E), &[&[(-32.0, -199.0), (-14.0, -198.6)], &[(-6.0, -199.0), (12.0, -198.6)], &[(18.0, -199.0), (34.0, -198.6)]]);
    // Un petit oiseau s'est posé là, sans la moindre peur.
    let o = q.va(48.0, -163.0).trait_de(3.4);
    let n = 0.3 * geste(vie, 2.6, 0.6, 0.0) + 0.2 * geste(vie, 4.1, 0.4, 1.0);
    traits(&o, 2.6, p.encre, &[&[(-2.0, -4.0), (-2.0, 2.0)], &[(4.0, -4.0), (4.0, 2.0)]]);
    o.forme(&lisse(&[(8.0, -12.0), (20.0, -17.0), (24.0, -13.0), (12.0, -5.0)]), hex(0x6FA9C4), hex(0x4C86AA));
    o.forme(&lisse(&[(-12.0, -14.0), (-9.0, -5.0), (0.0, -1.0), (10.0, -5.0), (13.0, -13.0), (4.0, -20.0), (-6.0, -22.0)]), hex(0xFFE4B0), hex(0xF5A66C));
    let t = o.plie(vec2(-2.0, -17.0), -n, 1.0, 1.0);
    t.forme(&poly(&[(-14.0, -25.0), (-22.0, -21.0), (-13.0, -19.0)]), hex(0xFFC15E), hex(0xEE9A3C));
    t.forme(&ellipse(-5.0, -23.0, 10.0, 9.4, 0.0, 20), hex(0x9CD0E4), hex(0x68A6C8));
    t.plein(&ellipse(-9.0, -19.0, 4.0, 3.0, 0.0, 10), hex(0xFFF3DC), hex(0xFFF3DC));
    t.plein(&ellipse(-8.0, -24.4, 2.2, 2.7, 0.0, 10), p.encre, p.encre);
    o.trait_de(3.0).forme(&lisse(&[(-1.0, -14.0), (8.0, -15.0), (14.0, -9.0), (5.0, -6.0)]), hex(0x8CC4DC), hex(0x5C98BC));
}

fn puits(p: &Plume, vie: Option<f32>) {
    let p4 = p.trait_de(4.0);
    // Le fût de pierres rondes.
    p.forme(&lisse(&[(-49.0, -64.0), (-48.0, -34.0), (-46.0, -9.0), (-26.0, -1.0), (0.0, 1.0), (26.0, -1.0), (46.0, -9.0), (48.0, -34.0), (49.0, -64.0), (0.0, -70.0)]), hex(0xA8969C), hex(0x8D7B84));
    for (j, y) in [-53.0f32, -37.0, -21.0, -6.5].into_iter().enumerate() {
        let n = if j % 2 == 0 { 5 } else { 4 };
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 * 0.5) * 19.4;
            let k = (i * 5 + j * 3) as u32;
            let y = y + 5.0 * (1.0 - (x / 48.0).powi(2)) - 3.0;
            let l = 8.4 * (1.0 - 0.16 * (x / 48.0).abs()) + 0.8 * des(k, 41);
            let c = [0xF1E8E2u32, 0xDDD0D2, 0xEADCC8, 0xD3CAD2][k as usize % 4];
            p.plein(&ellipse(x, y, l, 6.6, 0.12 * (des(k, 42) - 0.5), 16), hex(c), mele(c, 0x8D7B84, 0.42));
            p.plein(&ellipse(x - 2.4, y - 2.8, l * 0.42, 1.6, 0.0, 10), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.6));
        }
    }
    // La margelle, et l'eau au fond.
    p.forme(&ellipse(0.0, -70.0, 59.0, 18.0, 0.0, 40), hex(0xF6EDE6), hex(0xCDBEC0));
    for k in 0..12 {
        let a = Vec2::from_angle(k as f32 * TAU / 12.0 + 0.2);
        p.ligne(&[vec2(0.0, -70.0) + a * vec2(46.0, 11.0), vec2(0.0, -70.0) + a * vec2(56.0, 16.0)], 2.4, hex(0xA8969C));
    }
    p4.forme(&ellipse(0.0, -71.0, 43.0, 9.4, 0.0, 34), hex(0x5E7F92), hex(0x8DBFCB));
    // Une goutte tombe du seau, l'eau fait un rond.
    if let Some(t) = vie {
        let u = (t / 2.4).fract();
        if u < 0.26 {
            let y = -88.0 + 17.0 * (u / 0.26).powi(2);
            p.plein(&lisse(&[(1.0, y - 5.0), (4.0, y + 1.0), (1.0, y + 3.6), (-2.0, y + 1.0)]), hex(0xE6F7FC), hex(0xA9DCEC));
        } else if u < 0.8 {
            let k = (u - 0.26) / 0.54;
            let mut v = ellipse(1.0, -69.6, 5.0 + 27.0 * k, 1.4 + 5.0 * k, 0.0, 22);
            v.push(v[0]);
            p.ligne(&v, 2.2, voile(0xEAF8FC, 0.9 * (1.0 - k)));
        }
    }
    // Les deux montants, le treuil.
    for x in [-45.0f32, 45.0] {
        p.forme(&arrondi(x - 5.5, -152.0, 11.0, 86.0, 2.0), hex(0xCF9C70), hex(0xA87552));
        p.ligne(&poly(&[(x - 1.0, -112.0), (x - 1.0, -88.0)]), 2.2, hex(0x8F6044));
    }
    p4.tige(&poly(&[(50.0, -131.0), (59.0, -131.0)]), 4.0, hex(0xB3A3AC));
    let m = p4.plie(vec2(59.0, -131.0), 0.3 * onde(vie, 3.6, 0.0), 1.0, 1.0);
    m.tige(&poly(&[(59.0, -131.0), (59.0, -112.0)]), 4.0, hex(0xB3A3AC));
    m.tige(&poly(&[(59.0, -112.0), (66.0, -112.0)]), 5.6, hex(0xE98A74));
    p4.forme(&arrondi(-40.0, -138.0, 80.0, 13.0, 4.0), hex(0xE3B587), hex(0xB98458));
    // Le seau, au bout de sa corde.
    let b = p.plie(vec2(1.0, -131.0), 0.13 * onde(vie, 2.9, 0.0), 1.0, 1.0);
    b.trait_de(2.8).tige(&poly(&[(1.0, -128.0), (1.0, -117.0)]), 2.8, hex(0xFFE6B4));
    b.trait_de(2.8).tige(&courbe(&[(-10.0, -106.0), (-7.0, -115.0), (1.0, -118.0), (9.0, -115.0), (12.0, -106.0)]), 2.0, hex(0xB3A3AC));
    b.trait_de(3.8).forme(&poly(&[(-13.0, -108.0), (15.0, -108.0), (11.0, -86.0), (-9.0, -86.0)]), hex(0xB4D4DE), hex(0x7CA6BA));
    b.ligne(&poly(&[(-11.0, -101.0), (13.0, -101.0)]), 2.6, hex(0x5F8CA4));
    b.ligne(&poly(&[(-7.0, -97.0), (-5.6, -90.0)]), 2.8, voile(0xFFFFFF, 0.75));
    for x in [-7.0f32, -1.0, 5.0] {
        p.trait_de(2.2).forme(&arrondi(x - 3.0, -140.0, 6.4, 17.0, 3.0), hex(0xFFEFC6), hex(0xE3BD84));
    }
    // Le toit de tuiles.
    let toit = |y: f32| 66.0 + (y + 146.0) * 0.6;
    p.forme(&poly(&[(-66.0, -146.0), (-39.0, -191.0), (39.0, -191.0), (66.0, -146.0)]), hex(0xF59A7E), hex(0xCB604F));
    for (j, y) in [-179.0f32, -166.0, -153.0].into_iter().enumerate() {
        let n = 6 + j;
        let l = toit(y) - 3.0;
        for i in 0..n {
            let (a, b) = (-l + 2.0 * l * i as f32 / n as f32, -l + 2.0 * l * (i + 1) as f32 / n as f32);
            let m = (a + b) * 0.5;
            if (i * 7 + j * 5) % 4 == 0 {
                p.plein(&lisse(&[(a + 1.0, y - 7.0), (b - 1.0, y - 7.0), (b - 1.0, y), (m, y + 4.4), (a + 1.0, y)]), voile(0xFFC9A0, 0.6), voile(0xFFB08C, 0.5));
            }
            p.ligne(&courbe(&[(a, y - 1.0), (m - 2.0, y + 4.4), (m + 2.0, y + 4.4), (b, y - 1.0)]), 2.6, hex(0xA8463E));
        }
    }
    p4.forme(&arrondi(-44.0, -196.0, 88.0, 10.0, 5.0), hex(0xFFBFA0), hex(0xE58268));
    // Du lierre et des pâquerettes au pied.
    for (x, y, a) in [(-46.0f32, -26.0f32, 0.4f32), (-38.0, -18.0, -0.5), (-49.0, -14.0, 0.9), (-40.0, -7.0, 0.1), (-30.0, -8.0, -0.8)] {
        p.trait_de(2.8).forme(&ellipse(x, y, 7.4, 5.6, a + 0.1 * onde(vie, 2.7, x), 14), hex(0xB9DB86), hex(0x7FB25C));
    }
    for (x, y) in [(35.0, -6.0), (46.0, -3.0)] {
        for k in 0..6 {
            let d = Vec2::from_angle(k as f32 * TAU / 6.0) * 4.0;
            p.rond(x + d.x, y + d.y, 2.7, hex(0xFFFDF6));
        }
        p.rond(x, y, 2.6, hex(0xF7BE52));
    }
}

fn chien(p: &Plume, vie: Option<f32>) {
    let p = &p.va(-14.0, 0.0);
    let (h0, b0) = (hex(0x8A7478), hex(0x5E4B52));
    let halete = onde(vie, 0.62, 0.0);
    // La queue balaie le sol.
    let b = 9.0 * onde(vie, 0.95, 0.0) * (0.55 + 0.45 * onde(vie, 5.0, 0.0));
    let queue = courbe(&[(20.0, -14.0), (42.0, -9.0), (58.0, -16.0 - b * 0.3), (66.0 - b * 0.2, -34.0 - b * 0.7), (62.0 - b * 0.4, -52.0 - b)]);
    membre(p, &queue, |k| 13.0 + 13.0 * (k * 2.7).sin().max(0.0), b0, h0);
    let n = queue.len();
    membre(&p.trait_de(0.0), &queue[n - 7..], |k| 19.0 - 6.0 * k, hex(0xFFF6EA), hex(0xFFFDF8));
    // Le corps, assis.
    let c = p.plie(vec2(-8.0, 0.0), 0.0, 1.0, 1.0 + 0.008 * halete);
    c.forme(&lisse(&[(30.0, -1.0), (43.0, -16.0), (40.0, -42.0), (24.0, -72.0), (4.0, -92.0), (-26.0, -92.0), (-42.0, -70.0), (-44.0, -40.0), (-42.0, -6.0), (-8.0, 2.0)]), h0, b0);
    c.crayon(&courbe(&[(14.0, -4.0), (24.0, -20.0), (16.0, -38.0), (0.0, -42.0)]), 3.2);
    c.trait_de(3.8).forme(&lisse(&[(8.0, 0.0), (10.0, -8.0), (22.0, -11.0), (34.0, -8.0), (36.0, 0.0), (22.0, 3.0)]), hex(0xFFFAF2), hex(0xE9D7CC));
    // Le plastron, tout en mèches, et les pattes blanches.
    c.plein(&lisse(&[(-34.0, -88.0), (-8.0, -90.0), (2.0, -76.0), (-1.0, -56.0), (-8.0, -44.0), (-14.0, -50.0), (-20.0, -38.0), (-27.0, -48.0), (-35.0, -42.0), (-39.0, -64.0)]), hex(0xFFFDF6), hex(0xF1E0D4));
    for x in [-31.0f32, -9.0] {
        c.trait_de(3.8).forme(&lisse(&[(x - 9.0, 0.0), (x - 8.0, -20.0), (x - 7.0, -38.0), (x + 1.0, -44.0), (x + 8.0, -36.0), (x + 8.0, -18.0), (x + 10.0, 0.0), (x, 3.0)]), hex(0xFFFDF6), hex(0xE9D7CC));
        traits(&c, 2.0, p.encre, &[&[(x - 3.0, -5.0), (x - 3.0, 0.0)], &[(x + 3.0, -5.0), (x + 3.0, 0.0)]]);
    }
    // Le collier et sa médaille.
    c.trait_de(3.8).forme(&lisse(&[(-39.0, -84.0), (-15.0, -76.0), (12.0, -84.0), (13.0, -75.0), (-14.0, -66.0), (-40.0, -75.0)]), hex(0xF78E7E), hex(0xD25E58));
    c.trait_de(3.0).forme(&ellipse(-15.0, -64.0, 6.4, 6.4, 0.0, 16), hex(0xFFE9A0), hex(0xEBB04C));
    // La tête, penchée : une oreille droite, une oreille cassée.
    let h = c.plie(vec2(-14.0, -80.0), -0.05 + 0.06 * onde(vie, 5.7, 0.5), 1.0, 1.0).va(-14.0, -106.0);
    let o = geste(vie, 3.9, 0.4, 0.0);
    let g = h.plie(vec2(-20.0, -20.0), -0.2 * o, 1.0, 1.0);
    g.forme(&lisse(&[(-9.0, -24.0), (-15.0, -36.0), (-27.0, -47.0), (-34.0, -36.0), (-34.0, -18.0), (-26.0, -8.0)]), h0, b0);
    g.plein(&lisse(&[(-17.0, -24.0), (-20.0, -32.0), (-27.0, -39.0), (-30.0, -31.0), (-29.0, -20.0)]), hex(0xE3A39C), hex(0xCF8E8A));
    let d = h.plie(vec2(20.0, -22.0), 0.14 * onde(vie, 0.62, 0.8), 1.0, 1.0);
    d.forme(&lisse(&[(9.0, -25.0), (17.0, -38.0), (27.0, -40.0), (33.0, -26.0), (31.0, -8.0), (22.0, -10.0)]), b0, h0);
    h.forme(&lisse(&[(0.0, 27.0), (15.0, 23.0), (24.0, 12.0), (35.0, 3.0), (31.0, -10.0), (24.0, -25.0), (0.0, -31.0), (-24.0, -25.0), (-31.0, -10.0), (-35.0, 3.0), (-24.0, 12.0), (-15.0, 23.0)]), h0, b0);
    d.forme(&lisse(&[(16.0, -38.0), (28.0, -41.0), (40.0, -32.0), (45.0, -14.0), (37.0, -11.0), (29.0, -22.0), (19.0, -29.0)]), hex(0x9B8488), hex(0x6E5A60));
    // La liste blanche, le museau, la langue.
    h.plein(&lisse(&[(0.0, 24.0), (15.0, 20.0), (20.0, 9.0), (10.0, -1.0), (5.0, -14.0), (5.0, -28.0), (-5.0, -28.0), (-5.0, -14.0), (-10.0, -1.0), (-20.0, 9.0), (-15.0, 20.0)]), hex(0xFFFDF6), hex(0xF3E4DA));
    let l = 1.0 + 0.12 * halete;
    let lg = h.plie(vec2(2.0, 14.0), 0.0, 1.0, l).trait_de(3.2);
    lg.forme(&lisse(&[(-6.0, 14.0), (8.0, 14.0), (9.0, 25.0), (3.0, 33.0), (-4.0, 27.0)]), hex(0xF58E92), hex(0xF7A9A6));
    lg.ligne(&poly(&[(1.6, 18.0), (2.4, 26.0)]), 2.0, hex(0xD9666E));
    h.plein(&lisse(&[(-13.0, 6.0), (13.0, 6.0), (12.0, 14.0), (0.0, 12.0), (-12.0, 14.0)]), hex(0xFFFDF6), hex(0xFFFDF6));
    h.crayon(&courbe(&[(-12.0, 11.0), (-6.0, 15.0), (0.0, 9.0), (6.0, 15.0), (12.0, 11.0)]), 2.8);
    h.plein(&lisse(&[(-7.0, 1.0), (0.0, -1.4), (7.0, 1.0), (4.0, 6.6), (0.0, 8.6), (-4.0, 6.6)]), p.encre, p.encre);
    h.plein(&ellipse(-2.0, 1.8, 2.2, 1.3, 0.0, 8), voile(0xFFFFFF, 0.7), voile(0xFFFFFF, 0.7));
    for sx in [-1.0f32, 1.0] {
        oeil(&h, sx * 14.6, -8.0, 4.7, vie, 4.4, true);
        h.plein(&ellipse(sx * 14.0, -20.0, 4.4, 2.8, sx * 0.2, 12), hex(0xE3A372), hex(0xD08C5E));
    }
    joues(&h, 0.0, 23.0, 4.0, 4.8, voile(0xF2A08E, 0.85));
}

fn vache(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.7, 0.0);
    let p4 = p.trait_de(4.0);
    let (brun, brun2) = (hex(0xB07C60), hex(0x8E5E4A));
    // La queue chasse une mouche.
    let f = geste(vie, 4.4, 1.5, 0.0);
    let q = p4.plie(vec2(-86.0, -110.0), 0.05 * onde(vie, 2.3, 0.0) + f * (0.24 * onde(vie, 0.75, 0.0) - 0.08), 1.0, 1.0);
    membre(&q, &courbe(&[(-80.0, -112.0), (-93.0, -106.0), (-99.0, -84.0), (-98.0, -58.0)]), |k| 7.5 - 2.0 * k, hex(0xFFF5EA), hex(0xEAD8CC));
    q.forme(&lisse(&[(-98.0, -66.0), (-90.0, -52.0), (-92.0, -38.0), (-100.0, -28.0), (-106.0, -42.0), (-105.0, -55.0)]), brun, brun2);
    // Les pattes du fond.
    for x in [-44.0f32, 42.0] {
        p4.forme(&arrondi4(x - 10.0, -56.0, 20.0, 56.0, [6.0, 6.0, 6.0, 6.0]), hex(0xE5D0C6), hex(0xCDB3AA));
        p.plein(&arrondi4(x - 8.0, -11.0, 16.0, 9.0, [1.0, 1.0, 4.0, 4.0]), hex(0x86666A), hex(0x6B4E54));
    }
    // Le pis.
    p4.forme(&lisse(&[(-44.0, -52.0), (-44.0, -38.0), (-32.0, -30.0), (-16.0, -33.0), (-10.0, -50.0)]), hex(0xFFC9BE), hex(0xF2A099));
    for x in [-34.0, -22.0] {
        p.trait_de(3.0).forme(&ellipse(x, -29.0, 3.6, 5.4, 0.0, 12), hex(0xF7AFA6), hex(0xEB918C));
    }
    // Le corps et ses taches.
    let q = p.plie(vec2(0.0, -50.0), 0.0, 1.0, 1.0 + 0.012 * s);
    let corps = lisse(&[(-78.0, -119.0), (-40.0, -121.0), (0.0, -118.0), (40.0, -121.0), (64.0, -112.0), (74.0, -86.0), (66.0, -58.0), (44.0, -45.0), (0.0, -41.0), (-44.0, -45.0), (-76.0, -52.0), (-90.0, -80.0), (-88.0, -108.0)]);
    q.forme(&corps, hex(0xFFFDF6), hex(0xF0DDD0));
    q.plein(&lisse(&[(-66.0, -47.0), (-30.0, -48.0), (10.0, -47.0), (50.0, -51.0), (40.0, -45.5), (0.0, -43.0), (-44.0, -46.5)]), voile(0xC79C94, 0.36), voile(0xC79C94, 0.36));
    for tache in [
        &[(-78.0, -118.0), (-50.0, -120.0), (-40.0, -108.0), (-48.0, -92.0), (-66.0, -88.0), (-76.0, -76.0), (-87.0, -82.0), (-87.0, -106.0)][..],
        &[(-14.0, -118.0), (14.0, -118.0), (26.0, -119.0), (24.0, -102.0), (12.0, -92.0), (4.0, -76.0), (-14.0, -80.0), (-22.0, -98.0)],
        &[(-46.0, -68.0), (-32.0, -72.0), (-22.0, -62.0), (-30.0, -50.0), (-46.0, -52.0), (-54.0, -60.0)],
    ] {
        q.plein(&lisse(tache), brun, brun2);
    }
    cercle(&q, &corps, 4.5);
    // Les pattes de devant.
    for x in [-66.0f32, 22.0] {
        p4.forme(&lisse(&[(x - 11.0, -54.0), (x + 12.0, -54.0), (x + 11.0, -26.0), (x + 12.0, 0.0), (x, 1.0), (x - 12.0, 0.0), (x - 10.0, -26.0)]), hex(0xFBEFE4), hex(0xEBD8CC));
        p.plein(&arrondi(x - 9.4, -58.0, 19.0, 16.0, 4.0), hex(0xF6E8DC), hex(0xFAEDE2));
        p.plein(&arrondi4(x - 10.0, -11.0, 20.0, 10.0, [1.0, 1.0, 5.0, 5.0]), hex(0x957478), hex(0x735459));
        p.crayon(&poly(&[(x, -10.0), (x, -2.0)]), 2.2);
    }
    // Le collier et la cloche, qui sonne un peu.
    membre(&q.trait_de(3.8), &courbe(&[(30.0, -98.0), (40.0, -74.0), (58.0, -66.0), (73.0, -78.0)]), |_| 9.0, hex(0xE97F70), hex(0xD2605A));
    let b = q.plie(vec2(56.0, -66.0), 0.24 * onde(vie, 1.4, 0.0), 1.0, 1.0);
    b.trait_de(3.2).forme(&ellipse(56.0, -38.0, 4.4, 4.4, 0.0, 14), hex(0xC98F4A), hex(0xA66E38));
    b.trait_de(3.8).forme(&lisse(&[(50.0, -64.0), (62.0, -64.0), (66.0, -50.0), (70.0, -41.0), (56.0, -38.0), (42.0, -41.0), (46.0, -50.0)]), hex(0xFFE79A), hex(0xE2A644));
    b.ligne(&courbe(&[(51.0, -58.0), (49.0, -50.0), (47.0, -45.0)]), 3.0, voile(0xFFFFFF, 0.8));
    // La tête, tournée vers nous : elle rumine.
    let m = 2.0 * onde(vie, 1.15, 0.0);
    let h = q.plie(vec2(56.0, -100.0), 0.04 * onde(vie, 4.9, 0.6), 1.0, 1.0).va(62.0, -114.0);
    for (sx, o) in [(-1.0f32, geste(vie, 3.3, 0.45, 0.0)), (1.0, geste(vie, 4.7, 0.45, 2.0))] {
        h.trait_de(3.8).forme(&lisse(&[(sx * 9.0, -28.0), (sx * 13.0, -40.0), (sx * 21.0, -50.0), (sx * 24.0, -40.0), (sx * 19.0, -26.0)]), hex(0xFFF3D4), hex(0xDDB98C));
        let e = h.plie(vec2(sx * 22.0, -18.0), -sx * 0.32 * o, 1.0, 1.0).trait_de(4.0);
        e.forme(&lisse(&[(sx * 17.0, -25.0), (sx * 31.0, -31.0), (sx * 48.0, -25.0), (sx * 50.0, -15.0), (sx * 36.0, -9.0), (sx * 19.0, -11.0)]), if sx < 0.0 { brun } else { hex(0xFFF9F0) }, if sx < 0.0 { brun2 } else { hex(0xE6D2C6) });
        e.plein(&lisse(&[(sx * 26.0, -21.0), (sx * 35.0, -25.0), (sx * 44.0, -20.0), (sx * 36.0, -14.0), (sx * 27.0, -15.0)]), hex(0xF7B9AE), hex(0xF0A69E));
    }
    let face = lisse(&[(0.0, -33.0), (19.0, -30.0), (27.0, -14.0), (24.0, 4.0), (22.0, 20.0), (0.0, 36.0), (-22.0, 20.0), (-24.0, 4.0), (-27.0, -14.0), (-19.0, -30.0)]);
    h.forme(&face, hex(0xFFFDF6), hex(0xF6E6DA));
    h.plein(&lisse(&[(-3.0, -31.0), (-18.0, -29.0), (-25.0, -14.0), (-22.0, 3.0), (-12.0, 7.0), (-3.0, -2.0), (-4.0, -16.0)]), brun, brun2);
    // La fleur au coin du museau.
    let r = h.plie(vec2(14.0, 28.0), 0.09 * onde(vie, 1.15, 0.6), 1.0, 1.0);
    r.trait_de(3.0).tige(&courbe(&[(10.0, 29.0), (22.0, 30.0), (32.0, 24.0)]), 2.6, hex(0x9CC765));
    for k in 0..5 {
        let d = Vec2::from_angle(k as f32 * TAU / 5.0 - 0.4) * 7.4;
        r.trait_de(3.0).forme(&ellipse(36.0 + d.x, 19.0 + d.y, 5.8, 5.2, 0.0, 14), hex(0xF79A9C), hex(0xE56E78));
    }
    r.trait_de(2.6).forme(&ellipse(36.0, 19.0, 4.4, 4.4, 0.0, 12), hex(0xFFE58C), hex(0xF3B445));
    h.trait_de(4.0).forme(&lisse(&[(-26.0 + m * 0.3, 21.0), (-19.0, 11.0), (0.0, 8.0), (19.0, 11.0), (26.0 + m * 0.3, 21.0), (20.0 + m, 35.0), (0.0 + m, 40.0), (-20.0 + m, 35.0)]), hex(0xFFD3C6), hex(0xF2A69C));
    for x in [-9.0f32, 9.0] {
        h.plein(&ellipse(x, 18.0, 3.4, 2.6, 0.0, 12), hex(0xB4635E), hex(0xB4635E));
    }
    h.crayon(&courbe(&[(-11.0 + m, 28.0), (-4.0 + m, 32.0), (4.0 + m, 32.0), (11.0 + m, 28.0)]), 3.0);
    oeil(&h, -12.6, -7.0, 4.8, vie, 4.7, true);
    oeil(&h, 12.6, -7.0, 5.2, vie, 4.7, false);
    h.trait_de(3.8).forme(&lisse(&[(-12.0, -28.0), (-9.0, -38.0), (0.0, -41.0), (10.0, -37.0), (12.0, -28.0), (6.0, -20.0), (2.0, -25.0), (-4.0, -18.0), (-7.0, -25.0)]), hex(0xD9A47E), hex(0xB07C5C));
    if f > 0.05 {
        let t = vie.unwrap_or(0.0);
        let (x, y) = (-98.0 + 15.0 * (t * 3.1).sin(), -128.0 + 9.0 * (t * 4.3).cos());
        p.plein(&ellipse(x - 2.6, y - 3.0, 3.4, 2.4, 0.6, 8), voile(0xFFFFFF, 0.8 * f), voile(0xFFFFFF, 0.8 * f));
        p.plein(&ellipse(x, y, 3.0, 2.4, 0.0, 8), voile(0x583828, f.min(1.0)), voile(0x583828, f.min(1.0)));
    }
}

/// Un pneu, sa jante et ses boulons.
fn roue(p: &Plume, x: f32, r: f32, crans: usize, rot: f32) {
    p.forme(&bosses(x, -r, r, r, crans, 0.055, rot * crans as f32 * 0.5), hex(0x8A7880), hex(0x5B4951));
    cercle(p, &ellipse(x, -r, r * 0.8, r * 0.8, 0.0, 34), 2.2);
    p.trait_de(4.0).forme(&ellipse(x, -r, r * 0.62, r * 0.62, 0.0, 34), hex(0xFFF6E4), hex(0xE3CDB8));
    p.trait_de(3.2).forme(&ellipse(x, -r, r * 0.42, r * 0.42, 0.0, 28), hex(0xF79C80), hex(0xD5655A));
    for k in 0..6 {
        let d = Vec2::from_angle(rot + k as f32 * TAU / 6.0) * r * 0.3;
        p.rond(x + d.x, -r + d.y, r * 0.042 + 0.6, hex(0xFFE2C8));
    }
    p.trait_de(3.0).forme(&ellipse(x, -r, r * 0.14 + 1.0, r * 0.14 + 1.0, 0.0, 16), hex(0xFFF2D8), hex(0xDDBE9A));
    p.ligne(&(0..8).map(|k| vec2(x, -r) + Vec2::from_angle(-2.7 + 0.15 * k as f32) * r * 0.9).collect::<Vec<_>>(), 3.0, voile(0xFFFFFF, 0.4));
}

fn tracteur(p: &Plume, vie: Option<f32>) {
    let q = p.va(0.5 * onde(vie, 0.19, 0.0), 0.9 * onde(vie, 0.23, 0.0));
    let q4 = q.trait_de(4.0);
    // Les bouffées de la cheminée.
    if let Some(t) = vie {
        for k in 0..4 {
            let u = (t * 0.34 + k as f32 * 0.25).fract();
            let (x, y, r) = (-60.0 + 20.0 * u * u + 3.0 * (u * 7.0 + k as f32).sin(), -178.0 - 44.0 * u, 5.0 + 9.0 * u);
            let a = (u * PI).sin().powf(0.7) * 0.85;
            p.plein(&bosses(x, y, r, r * 0.86, 6, 0.16, k as f32), voile(0xFFFFFF, a), voile(0xEBDDE2, a));
        }
    }
    // Le châssis et le moteur.
    q.forme(&arrondi(-100.0, -62.0, 150.0, 26.0, 6.0), hex(0x9B8790), hex(0x6E5B66));
    traits(&q, 4.0, hex(0xD9C8CC), &[&[(-44.0, -54.0), (-44.0, -44.0)], &[(-30.0, -54.0), (-30.0, -44.0)], &[(-16.0, -54.0), (-16.0, -44.0)]]);
    // La cheminée et le filtre, chromés.
    q4.forme(&arrondi(-65.0, -164.0, 11.0, 54.0, 3.0), hex(0xFFFDF8), hex(0xC3B4BE));
    q4.forme(&arrondi(-68.0, -146.0, 17.0, 24.0, 5.0), hex(0xF4ECEE), hex(0xB3A3B0));
    traits(&q, 2.2, hex(0x8C7A88), &[&[(-63.0, -140.0), (-56.0, -140.0)], &[(-63.0, -134.0), (-56.0, -134.0)], &[(-63.0, -128.0), (-56.0, -128.0)]]);
    q4.forme(&lisse(&[(-68.0, -164.0), (-66.0, -171.0), (-50.0, -176.0), (-48.0, -170.0), (-53.0, -163.0)]), hex(0xFFFDF8), hex(0xD0C2CA));
    q4.forme(&arrondi(-36.0, -126.0, 9.0, 14.0, 2.0), hex(0xE9DEE2), hex(0xB3A3B0));
    q4.forme(&arrondi(-40.0, -136.0, 17.0, 12.0, 5.0), hex(0xF79C80), hex(0xD5655A));
    // Le siège, puis la poule qui conduit.
    q4.forme(&lisse(&[(66.0, -112.0), (70.0, -130.0), (77.0, -152.0), (86.0, -153.0), (87.0, -134.0), (81.0, -112.0)]), hex(0xC98A6C), hex(0x96604C));
    q4.forme(&arrondi(26.0, -122.0, 56.0, 13.0, 6.0), hex(0xD99A78), hex(0xA66E54));
    poule(&q, vie);
    // La colonne et le volant.
    q4.tige(&poly(&[(-6.0, -110.0), (6.0, -134.0)]), 4.6, hex(0x9B8790));
    let v = q4.plie(vec2(8.0, -137.0), 0.09 * onde(vie, 2.3, 0.0), 1.0, 1.0);
    v.tige(&poly(&[(-5.0, -150.0), (20.0, -124.0)]), 5.4, hex(0x8A7078));
    // Le capot, sa calandre, son phare.
    q.forme(&lisse(&[(-112.0, -62.0), (-116.0, -84.0), (-110.0, -108.0), (-92.0, -116.0), (-50.0, -117.0), (4.0, -115.0), (12.0, -104.0), (12.0, -66.0), (0.0, -58.0), (-60.0, -58.0), (-100.0, -57.0)]), hex(0xC6E387), hex(0x79AE4C));
    q.plein(&arrondi(-92.0, -112.0, 84.0, 6.0, 3.0), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.35));
    q.plein(&poly(&[(-92.0, -83.0), (9.0, -83.0), (9.0, -76.0), (-92.0, -76.0)]), hex(0xFFF6E0), hex(0xF1DFC2));
    traits(&q, 3.6, hex(0x5B8C3C), &[&[(-78.0, -102.0), (-74.0, -90.0)], &[(-66.0, -102.0), (-62.0, -90.0)], &[(-54.0, -102.0), (-50.0, -90.0)]]);
    q4.forme(&arrondi(-33.0, -106.0, 32.0, 17.0, 4.0), hex(0xA9CF6A), hex(0x86B854));
    q.ligne(&poly(&[(-26.0, -97.5), (-8.0, -97.5)]), 3.0, hex(0xFFF6E0));
    q4.forme(&arrondi4(-119.0, -104.0, 21.0, 42.0, [9.0, 3.0, 3.0, 7.0]), hex(0xFFFDF8), hex(0xBCADB8));
    traits(&q, 2.8, hex(0x8C7A88), &[&[(-114.0, -84.0), (-103.0, -84.0)], &[(-114.0, -77.0), (-103.0, -77.0)], &[(-114.0, -70.0), (-103.0, -70.0)]]);
    if vie.is_some() {
        lueur(&q, -120.0, -98.0, 34.0, 26.0, voile(0xFFF2B0, 0.6 + 0.12 * onde(vie, 1.9, 0.0)));
    }
    q4.forme(&ellipse(-110.0, -98.0, 10.5, 10.5, 0.0, 22), hex(0xFFFDF8), hex(0xCFC0C8));
    q.trait_de(2.6).forme(&ellipse(-111.0, -98.0, 6.2, 6.6, 0.0, 18), hex(0xFFFBDC), hex(0xFFD978));
    // La petite roue, la grande, et son garde-boue.
    roue(p, -78.0, 29.0, 18, 0.2);
    roue(p, 62.0, 56.0, 26, 0.0);
    let g: Vec<Vec2> = (0..=20).map(|k| vec2(62.0, -57.0) + Vec2::from_angle(-2.86 + 2.5 * k as f32 / 20.0) * 62.0).collect();
    membre(&q, &g, |k| 15.0 - 3.0 * (2.0 * k - 1.0).abs(), hex(0xB9DA78), hex(0x8CBE58));
    q.ligne(&g[4..11].iter().map(|v| *v + vec2(1.0, -3.0)).collect::<Vec<_>>(), 3.4, voile(0xFFFFFF, 0.6));
    q.trait_de(3.0).forme(&arrondi(112.0, -92.0, 9.0, 12.0, 4.0), hex(0xF79C80), hex(0xD5655A));
}

/// La poule au volant, les yeux sur la route.
fn poule(p: &Plume, vie: Option<f32>) {
    let q = p.plie(vec2(52.0, -120.0), 0.03 * onde(vie, 2.3, 0.4), 1.0, 1.0).va(0.0, 1.4 * onde(vie, 0.46, 0.0));
    let p4 = q.trait_de(4.0);
    p4.forme(&lisse(&[(62.0, -132.0), (74.0, -146.0), (80.0, -158.0), (69.0, -157.0), (60.0, -160.0), (56.0, -144.0)]), hex(0xFFF3E2), hex(0xE6CDB8));
    q.forme(&lisse(&[(50.0, -117.0), (68.0, -122.0), (73.0, -136.0), (62.0, -146.0), (48.0, -150.0), (34.0, -150.0), (29.0, -134.0), (34.0, -121.0)]), hex(0xFFFDF6), hex(0xF0DBC8));
    let h = q.plie(vec2(40.0, -146.0), 0.07 * onde(vie, 1.15, 0.0), 1.0, 1.0);
    let r = h.trait_de(3.4);
    soude(&r, |z| {
        for (x, y) in [(33.0, -179.0), (41.0, -182.0), (48.0, -177.0)] {
            z.forme(&ellipse(x, y, 5.0, 6.4, 0.0, 16), hex(0xF7766A), hex(0xD9484A));
        }
    });
    r.forme(&poly(&[(28.0, -165.0), (13.0, -159.0), (28.0, -154.0)]), hex(0xFFD37A), hex(0xEE9A3C));
    r.forme(&ellipse(26.0, -150.0, 4.0, 5.6, 0.0, 14), hex(0xF7766A), hex(0xD9484A));
    h.forme(&lisse(&[(39.0, -178.0), (52.0, -170.0), (55.0, -154.0), (53.0, -142.0), (40.0, -138.0), (28.0, -144.0), (25.0, -158.0), (28.0, -172.0)]), hex(0xFFFDF6), hex(0xF6E4D4));
    h.plein(&ellipse(33.0, -154.0, 4.4, 3.2, 0.0, 12), hex(0xF9B39A), hex(0xF9B39A));
    oeil(&h, 33.0, -163.4, 3.9, vie, 3.8, false);
    // Un foulard, et l'aile sur le volant.
    h.trait_de(3.4).forme(&lisse(&[(26.0, -145.0), (40.0, -140.0), (56.0, -146.0), (57.0, -138.0), (42.0, -131.0), (27.0, -137.0)]), hex(0x8CCBD6), hex(0x5A9DB4));
    let a = q.plie(vec2(54.0, -134.0), 0.09 * onde(vie, 2.3, 0.0), 1.0, 1.0).trait_de(3.8);
    a.forme(&lisse(&[(60.0, -136.0), (52.0, -140.0), (36.0, -136.0), (18.0, -138.0), (14.0, -131.0), (30.0, -125.0), (48.0, -122.0), (60.0, -127.0)]), hex(0xFFFAEE), hex(0xEBD3BE));
    a.crayon(&courbe(&[(36.0, -131.0), (42.0, -129.0), (50.0, -130.0)]), 2.2);
}
