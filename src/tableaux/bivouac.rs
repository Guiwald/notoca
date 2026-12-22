//! « Le Bivouac » : une clairière au crépuscule. La surprise : les étoiles se relient en constellation du hérisson.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Le Bivouac",
    objets: [
        Objet { nom: "La tente", pluriel: false, l: 262.0, h: 196.0, x: 498.0, y: 578.0, g: 0.98, pose: Pose::Sol, numero: (-38.0, -52.0), dessin: tente },
        Objet { nom: "Le feu de camp", pluriel: false, l: 164.0, h: 150.0, x: 322.0, y: 654.0, g: 0.96, pose: Pose::Sol, numero: (0.0, -52.0), dessin: feu },
        Objet { nom: "La lune", pluriel: false, l: 150.0, h: 172.0, x: 96.0, y: 206.0, g: 1.0, pose: Pose::Air, numero: (-36.0, -72.0), dessin: lune },
        Objet { nom: "Le renard", pluriel: false, l: 176.0, h: 168.0, x: 112.0, y: 742.0, g: 1.0, pose: Pose::Sol, numero: (18.0, -58.0), dessin: renard },
        Objet { nom: "Le sac à dos", pluriel: false, l: 128.0, h: 160.0, x: 580.0, y: 764.0, g: 0.92, pose: Pose::Sol, numero: (0.0, -60.0), dessin: sac },
        Objet { nom: "Le hibou", pluriel: false, l: 120.0, h: 146.0, x: 540.0, y: 262.0, g: 0.98, pose: Pose::Air, numero: (0.0, -48.0), dessin: hibou },
        Objet { nom: "La guitare", pluriel: false, l: 104.0, h: 236.0, x: 462.0, y: 776.0, g: 0.9, pose: Pose::Sol, numero: (-8.0, -34.0), dessin: guitare },
        Objet { nom: "Le camping-car", pluriel: false, l: 286.0, h: 188.0, x: 164.0, y: 536.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -52.0), dessin: van },
        Objet { nom: "Le bocal à lucioles", pluriel: false, l: 104.0, h: 134.0, x: 258.0, y: 788.0, g: 0.78, pose: Pose::Sol, numero: (0.0, -50.0), dessin: bocal },
        Objet { nom: "La lunette", pluriel: false, l: 158.0, h: 184.0, x: 356.0, y: 482.0, g: 0.84, pose: Pose::Sol, numero: (6.0, -112.0), dessin: lunette },
    ],
    ordre: [2, 5, 9, 7, 0, 1, 3, 6, 4, 8],
    vide: [(0x9BC4B8, 0x4B777C), (0x9C95CF, 0xDCD3F4)],
    encre: 0x4A3348,
    ombre: (0x1C2A4A, 0.28),
    decor,
    devant,
};

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

/// Un sapin au loin : une seule teinte, trois étages.
fn sapin(p: &Plume, x: f32, y: f32, h: f32, haut: Color, bas: Color) {
    p.plein(&poly(&[(x - h * 0.03, y), (x - h * 0.03, y - h * 0.2), (x + h * 0.03, y - h * 0.2), (x + h * 0.03, y)]), bas, bas);
    for (b, s, l) in [(0.1, 0.52, 0.25), (0.34, 0.76, 0.19), (0.58, 1.0, 0.13)] {
        let (yb, ys, l) = (y - h * b, y - h * s, h * l);
        p.plein(&poly(&[(x, ys), (x + l, yb), (x + l * 0.4, yb + h * 0.025), (x, yb + h * 0.012), (x - l * 0.4, yb + h * 0.025), (x - l, yb)]), haut, bas);
    }
}

/// Le hérisson des étoiles : ses piquants (une pointe sur deux), son museau, ses deux pattes.
fn herisson() -> Vec<(f32, f32)> {
    let dos = (0..=16).map(|k| {
        let (a, r) = ((196.0 - 144.0 * k as f32 / 16.0).to_radians(), if k % 2 == 1 { 112.0 } else { 82.0 });
        (292.0 + r * a.cos(), 172.0 - 0.94 * r * a.sin())
    });
    let devant = [(376.0, 128.0), (394.0, 154.0), (426.0, 172.0), (398.0, 186.0), (366.0, 190.0), (366.0, 208.0), (346.0, 208.0), (340.0, 194.0), (268.0, 196.0), (264.0, 210.0), (244.0, 210.0), (238.0, 196.0)];
    dos.chain(devant).collect()
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    degrade(p, 0.0, L, &[(0.0, 0x6E70B8), (140.0, 0x8C82CB), (270.0, 0xC29BD0), (380.0, 0xF2B7BF), (450.0, 0xFFD6B0)]);
    // Les étoiles, serrées en haut, rares vers l'horizon.
    for k in 0..58u32 {
        let (x, y) = (des(k, 1) * L, des(k, 2).powf(1.5) * 290.0);
        let s = 0.55 + 0.45 * (t * (0.8 + des(k, 3)) + k as f32).sin();
        let r = 1.1 + 1.7 * des(k, 4);
        p.rond(x, y, r, voile(0xFFF6DC, (0.35 + 0.6 * s) * (1.0 - y / 360.0)));
    }
    // Le tableau fini : les étoiles se relient, et c'est un hérisson.
    let fini = e.surprise();
    if fini > 0.0 {
        let etoiles = herisson();
        let n = etoiles.len();
        let trace = fini * (n + 1) as f32;
        lueur(p, 312.0, 142.0, 170.0, 110.0, voile(0xFFF1D0, 0.2 * fini));
        let corps = voile(0xFFF6DC, 0.2 * fini * fini);
        creux(&p.trait_de(0.0), &poly(&etoiles), corps, corps);
        for i in 0..n {
            let k = (trace - i as f32).clamp(0.0, 1.0);
            let (a, b) = (etoiles[i], etoiles[(i + 1) % n]);
            if k > 0.0 {
                p.ligne(&poly(&[a, (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)]), 2.6, voile(0xFFF4D6, 0.85));
            }
        }
        for (i, &(x, y)) in etoiles.iter().chain([(384.0, 160.0)].iter()).enumerate() {
            // Les piquants, l'œil et la truffe brillent plus que le reste.
            let r = if i == n || i == 19 { 12.0 } else if i < 17 && i % 2 == 1 { 9.0 } else { 3.6 };
            let k = (trace - i as f32 + 1.0).clamp(0.0, 1.0) * (0.75 + 0.25 * (t * 2.2 + i as f32 * 1.7).sin());
            lueur(p, x, y, 1.8 * r, 1.8 * r, voile(0xFFF0B8, 0.55 * k));
            eclat(p.p(x, y), r * k * p.p(0.0, 0.0).distance(p.p(1.0, 0.0)), hex(0xFFFBEA));
        }
    }
    // De longs nuages plats, au-dessus de l'horizon.
    for (k, (x, y, l, h, c)) in [(120.0f32, 300.0f32, 150.0f32, 13.0f32, 0xF6C6D6u32), (250.0, 316.0, 120.0, 10.0, 0xFBD3CF), (430.0, 330.0, 150.0, 12.0, 0xFBD3CF), (30.0, 338.0, 90.0, 9.0, 0xFFDCC8), (330.0, 288.0, 80.0, 8.0, 0xE5B4D6)].into_iter().enumerate() {
        let x = x + 12.0 * (t * 0.07 + k as f32 * 2.0).sin();
        p.plein(&bosses(x, y, l * 0.5, h, 9, 0.22, 0.5), voile(c, 0.85), voile(c, 0.55));
    }
    // Les montagnes, de plus en plus sombres.
    sol(p, &[(0.0, 398.0), (70.0, 356.0), (120.0, 372.0), (208.0, 322.0), (286.0, 372.0), (352.0, 344.0), (440.0, 384.0), (520.0, 340.0), (600.0, 372.0), (648.0, 352.0)], 470.0, 0xC39CCB, 0xE4B6C8);
    sol(p, &[(0.0, 418.0), (90.0, 396.0), (190.0, 416.0), (300.0, 392.0), (420.0, 418.0), (540.0, 390.0), (648.0, 412.0)], 500.0, 0x9C86C2, 0xB79ACB);
    for k in 0..26u32 {
        let x = k as f32 * 26.0 + 10.0 * des(k, 7);
        sapin(p, x, 448.0 + 6.0 * des(k, 9), 44.0 + 34.0 * des(k, 8), hex(0x7C7DB6), hex(0x8E8DC0));
    }
    // Une brume, puis la lisière.
    degrade_voile(p, 418.0, 462.0, 0xF4D3E2, 0.0, 0.5);
    for (k, &(x, h)) in [(12.0f32, 150.0f32), (54.0, 116.0), (92.0, 138.0), (286.0, 96.0), (318.0, 118.0), (440.0, 110.0), (478.0, 140.0), (522.0, 118.0), (560.0, 152.0), (604.0, 126.0), (640.0, 164.0)].iter().enumerate() {
        sapin(p, x, 480.0 + 5.0 * (k % 3) as f32, h, hex(0x4F6C97), hex(0x5F87A2));
    }
    // La clairière.
    sol(p, &[(0.0, 474.0), (120.0, 462.0), (300.0, 470.0), (470.0, 466.0), (648.0, 476.0)], H, 0x86B7A8, 0x4F8488);
    for (x, y, l, h) in [(150.0, 560.0, 260.0, 24.0), (470.0, 612.0, 300.0, 28.0), (240.0, 700.0, 300.0, 26.0)] {
        lueur(p, x, y, l, h * 1.6, voile(0xA8D3B4, 0.35));
    }
    // La lumière du feu, sur l'herbe.
    let feu = e.boites[1];
    if feu >= 2 {
        let k = if feu >= 3 { 1.0 + 0.06 * (t * 7.0).sin() + 0.04 * (t * 11.3).sin() } else { 0.7 };
        lueur(p, 322.0, 650.0, 250.0 * k, 92.0 * k, voile(0xFFC978, if feu >= 3 { 0.62 } else { 0.32 }));
    }
    sol(p, &[(0.0, 690.0), (130.0, 704.0), (260.0, 742.0), (400.0, 752.0), (520.0, 728.0), (648.0, 706.0)], H, 0x5D9490, 0x34607A);
    // Un tronc couché, où l'on s'assoit.
    p.plein(&ellipse(520.0, 756.0, 130.0, 12.0, 0.0, 24), voile(0x1C2A4A, 0.25), voile(0x1C2A4A, 0.25));
    p.plein(&arrondi(416.0, 706.0, 218.0, 48.0, 22.0), hex(0xA07F92), hex(0x66507A));
    for (x, y, l) in [(470.0, 720.0, 44.0), (540.0, 734.0, 58.0), (484.0, 742.0, 30.0), (566.0, 718.0, 28.0)] {
        p.ligne(&courbe(&[(x, y), (x + l * 0.5, y + 2.0), (x + l, y)]), 3.0, hex(0x5E4A70));
    }
    p.plein(&ellipse(430.0, 730.0, 16.0, 24.0, 0.0, 24), hex(0xD9B4AE), hex(0xBE9099));
    p.ligne(&{ let mut v = ellipse(430.0, 730.0, 9.0, 14.0, 0.0, 20); v.push(v[0]); v }, 2.4, hex(0xA0788A));
    // L'herbe, par touffes, et des clochettes.
    for k in 0..46u32 {
        let (x, y) = (des(k, 11) * L, 492.0 + des(k, 12) * 290.0);
        let c = if y > 700.0 { 0x3F7480 } else { 0x5F9A92 };
        for d in [-5.0f32, 0.0, 5.0] {
            p.ligne(&poly(&[(x + d * 0.4, y), (x + d, y - 10.0 + d.abs() * 0.5)]), 2.4, hex(c));
        }
        if k % 4 == 0 {
            p.rond(x + 9.0, y - 7.0, 3.4, hex(0xF6E6F4));
            p.rond(x + 9.0, y - 7.0, 1.4, hex(0xF2B95C));
        }
    }
    // L'arbre de droite, et la branche du hibou.
    arbre(p, t);
}

fn degrade_voile(p: &Plume, y0: f32, y1: f32, c: u32, a0: f32, a1: f32) {
    terrain(&[p.p(0.0, y0), p.p(L, y0)], p.p(0.0, y1).y, voile(c, a0), voile(c, a1));
}

fn arbre(p: &Plume, t: f32) {
    p.plein(&ellipse(640.0, 520.0, 110.0, 18.0, 0.0, 24), voile(0x1C2A4A, 0.22), voile(0x1C2A4A, 0.22));
    let q = p.trait_de(0.0);
    membre(&q, &courbe(&[(634.0, 296.0), (590.0, 279.0), (540.0, 268.0), (488.0, 264.0), (446.0, 248.0)]), |k| 27.0 - 19.0 * k, hex(0x6A5A90), hex(0x7D6BA0));
    membre(&q, &courbe(&[(630.0, 170.0), (606.0, 130.0), (590.0, 86.0)]), |k| 22.0 - 14.0 * k, hex(0x6E5C94), hex(0x7D6BA0));
    p.plein(&lisse(&[(572.0, 528.0), (604.0, 496.0), (616.0, 430.0), (616.0, 330.0), (611.0, 210.0), (616.0, 90.0), (628.0, -20.0), (700.0, -20.0), (700.0, 530.0), (640.0, 534.0)]), hex(0x7F6AA0), hex(0x54507F));
    // L'écorce, et un peu de couchant sur le bord.
    p.ligne(&courbe(&[(620.0, 100.0), (615.0, 210.0), (620.0, 330.0), (619.0, 430.0), (606.0, 494.0)]), 5.0, voile(0xE9A9C0, 0.55));
    p.ligne(&courbe(&[(590.0, 270.0), (540.0, 259.0), (488.0, 256.0), (452.0, 246.0)]), 3.6, voile(0xE9A9C0, 0.55));
    for (x, y, h) in [(634.0, 90.0, 40.0), (640.0, 190.0, 54.0), (632.0, 350.0, 46.0), (642.0, 430.0, 34.0)] {
        p.ligne(&courbe(&[(x, y), (x - 4.0, y + h * 0.5), (x, y + h)]), 3.4, hex(0x4E4778));
    }
    // Le feuillage, qui entre par le coin.
    for (k, (x, y, rx, ry, a, b)) in [(604.0f32, 14.0f32, 116.0f32, 64.0f32, 0x5D7FA6u32, 0x4A6B98u32), (650.0, 76.0, 74.0, 52.0, 0x6B90AE, 0x54779F), (556.0, 0.0, 70.0, 40.0, 0x7098B2, 0x5B80A4)].into_iter().enumerate() {
        let d = 2.5 * (t * 0.7 + k as f32).sin();
        p.plein(&bosses(x + d, y, rx, ry, 11, 0.13, 0.4), hex(a), hex(b));
    }
    for (x, y, a) in [(442.0f32, 240.0f32, -0.5f32), (456.0, 254.0, 0.5), (590.0, 82.0, -0.9), (598.0, 92.0, 0.2)] {
        let r = p.plie(vec2(x, y), a + 0.08 * (t * 1.1 + x).sin(), 1.0, 1.0);
        r.plein(&lisse(&[(x, y), (x - 12.0, y - 7.0), (x - 28.0, y), (x - 12.0, y + 7.0)]), hex(0x8FB6C4), hex(0x6C95AE));
    }
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    for k in 0..48u32 {
        let x = 4.0 + k as f32 * 13.6;
        let h = 16.0 + 20.0 * des(k, 21);
        let d = 3.0 * (t * 0.9 + k as f32 * 0.5).sin() + 12.0 * (des(k, 22) - 0.5);
        let c = if k % 3 == 0 { hex(0x2C5270) } else { hex(0x376379) };
        draw_triangle(p.p(x - 5.0, H), p.p(x + 5.0, H), p.p(x + d, H - h), c);
    }
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

fn tente(p: &Plume, vie: Option<f32>) {
    let p3 = p.trait_de(3.4);
    // Les tendeurs et leurs piquets.
    for (a, b) in [((-38.0, -168.0), (-126.0, -4.0)), ((82.0, -146.0), (128.0, -2.0))] {
        p3.tige(&poly(&[a, b]), 1.4, hex(0xF2E3CC));
        p3.tige(&poly(&[(b.0 - 3.0, b.1 - 9.0), (b.0 + 1.0, b.1 + 1.0)]), 4.0, hex(0xC08E62));
    }
    // Le fanion.
    p3.tige(&poly(&[(-38.0, -162.0), (-38.0, -192.0)]), 2.4, hex(0xC08E62));
    let f = 3.0 * onde(vie, 1.3, 0.0);
    p3.forme(&poly(&[(-37.0, -193.0), (-20.0, -190.0 + f), (-6.0, -184.0 - f), (-20.0, -180.0 + f * 0.5), (-37.0, -176.0)]), hex(0xF79C8E), hex(0xEE7F7A));
    // Le flanc, à bandes.
    let flanc = [(-38.0, -166.0), (22.0, -152.0), (82.0, -146.0), (100.0, -80.0), (118.0, -4.0), (78.0, 0.0), (20.0, 0.0), (-18.0, -90.0)];
    p.forme(&poly(&flanc), hex(0xFFE9BC), hex(0xF3C78A));
    let bord = |k: f32| (vec2(-38.0, -166.0).lerp(vec2(82.0, -146.0), k), vec2(34.0, 0.0).lerp(vec2(118.0, -4.0), k));
    for k in [0.16f32, 0.52] {
        let ((a, b), (c, d)) = (bord(k), bord(k + 0.2));
        p.plein(&[a, c, d, b], hex(0xF9A79A), hex(0xE98580));
    }
    p.crayon(&poly(&flanc), 4.5);
    // La façade, et la lumière dedans.
    let facade = [(-38.0, -166.0), (34.0, 0.0), (-110.0, 0.0)];
    p.forme(&poly(&facade), hex(0xFFF4D6), hex(0xF8D9A2));
    let l = 0.5 + 0.35 * onde(vie, 2.7, 0.0) + 0.15 * onde(vie, 0.9, 1.0);
    p.trait_de(3.8).forme(&poly(&[(-38.0, -128.0), (10.0, 0.0), (-86.0, 0.0)]), mele(0xFFC46A, 0xFFDB86, l), mele(0xFF9E5C, 0xFFB76E, l));
    if vie.is_some() {
        lueur(p, -38.0, -34.0, 34.0, 30.0, voile(0xFFF6C8, 0.55 + 0.25 * l));
    }
    // Un sac de couchage, dedans.
    p.trait_de(3.2).forme(&lisse(&[(-64.0, -1.0), (-60.0, -15.0), (-40.0, -19.0), (-16.0, -15.0), (-10.0, -1.0)]), hex(0x9CC9D8), hex(0x76A9C4));
    // Les deux pans, relevés.
    let s = 0.05 * onde(vie, 3.4, 0.0);
    let g = p.plie(vec2(-38.0, -128.0), s, 1.0, 1.0).trait_de(3.8);
    g.forme(&lisse(&[(-38.0, -130.0), (-52.0, -84.0), (-74.0, -40.0), (-88.0, -2.0), (-98.0, -20.0), (-80.0, -70.0)]), hex(0xFFDCA4), hex(0xF0B878));
    let d = p.plie(vec2(-38.0, -128.0), -s, 1.0, 1.0).trait_de(3.8);
    d.forme(&lisse(&[(-38.0, -130.0), (-25.0, -84.0), (-2.0, -40.0), (12.0, -2.0), (22.0, -20.0), (4.0, -70.0)]), hex(0xFFDCA4), hex(0xF0B878));
    p.crayon(&poly(&[(-110.0, 0.0), (-38.0, -166.0), (34.0, 0.0)]), 4.5);
}

fn flamme(p: &Plume, x: f32, y: f32, l: f32, h: f32, t: f32, haut: u32, bas: u32) {
    let s = |k: f32, a: f32| a * (t * 5.2 + k).sin();
    let pts = [
        (x, y + 2.0),
        (x + l * 0.82, y - h * 0.12),
        (x + l * (0.94 + s(0.4, 0.06)), y - h * 0.36),
        (x + l * (0.52 + s(1.1, 0.1)), y - h * 0.62),
        (x + l * (0.12 + s(2.0, 0.18)), y - h * (1.0 + s(2.6, 0.05))),
        (x - l * (0.34 + s(3.1, 0.1)), y - h * 0.64),
        (x - l * (0.9 + s(4.0, 0.06)), y - h * 0.38),
        (x - l * 0.84, y - h * 0.12),
    ];
    p.forme(&lisse(&pts), hex(haut), hex(bas));
}

fn feu(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.4);
    if vie.is_some() {
        lueur(p, 0.0, -70.0, 120.0, 112.0, voile(0xFFCF7E, 0.42 + 0.08 * onde(vie, 0.8, 0.0)));
    }
    // Les pierres du fond.
    for (x, y, rx) in [(-34.0, -20.0, 15.0), (-6.0, -24.0, 14.0), (24.0, -22.0, 15.0)] {
        p.trait_de(3.6).forme(&ellipse(x, y, rx, 10.0, 0.0, 18), hex(0xB9B2CE), hex(0x8D86AC));
    }
    flamme(p, -33.0, -22.0, 21.0, 70.0, t * 1.13 + 1.0, 0xFFAE5E, 0xF4774E);
    flamme(p, 34.0, -22.0, 20.0, 56.0, t * 0.94 + 2.6, 0xFFAE5E, 0xF4774E);
    flamme(p, 0.0, -20.0, 38.0, 122.0, t, 0xFFB25C, 0xF26B48);
    let f = p.trait_de(0.0);
    flamme(&f, 1.0, -20.0, 25.0, 80.0, t * 1.2 + 0.8, 0xFFE08A, 0xFFB44E);
    flamme(&f, 1.0, -20.0, 13.0, 44.0, t * 1.4 + 1.9, 0xFFFBE0, 0xFFE79A);
    // Deux bûches en croix.
    for (a, x) in [(0.30f32, -4.0f32), (-0.30, 4.0)] {
        let q = p.plie(vec2(x, -18.0), a, 1.0, 1.0).trait_de(4.0);
        q.forme(&arrondi(x - 58.0, -28.0, 116.0, 20.0, 9.0), hex(0xB07A5C), hex(0x855442));
        q.ligne(&poly(&[(x - 30.0, -20.0), (x + 4.0, -20.0)]), 2.8, hex(0x6A4236));
        q.ligne(&poly(&[(x + 14.0, -15.0), (x + 34.0, -15.0)]), 2.8, hex(0x6A4236));
        let b = if a > 0.0 { x - 54.0 } else { x + 54.0 };
        q.trait_de(3.2).forme(&ellipse(b, -18.0, 7.0, 10.0, 0.0, 16), hex(0xF0C79C), hex(0xD9A477));
        cercle(&q, &ellipse(b, -18.0, 3.0, 5.0, 0.0, 12), 2.0);
    }
    for (x, y, rx, ry) in [(-62.0, -10.0, 18.0, 12.0), (62.0, -10.0, 18.0, 12.0), (-32.0, -4.0, 19.0, 12.0), (32.0, -3.0, 18.0, 12.0), (0.0, -1.0, 17.0, 11.0)] {
        p.trait_de(4.0).forme(&ellipse(x, y - 2.0, rx, ry, 0.0, 20), hex(0xD5CFE4), hex(0x9A93B8));
        p.plein(&ellipse(x - rx * 0.3, y - ry * 0.55, rx * 0.4, ry * 0.24, 0.0, 12), hex(0xF1EDF8), hex(0xF1EDF8));
    }
    if vie.is_some() {
        for k in 0..7u32 {
            let u = (t * 0.45 + des(k, 31)).fract();
            let x = -26.0 + 52.0 * des(k, 32) + 14.0 * (u * 6.0 + k as f32).sin();
            let r = 3.6 * (1.0 - u) + 1.0;
            p.plein(&ellipse(x, -70.0 - 96.0 * u, r, r, 0.0, 8), voile(0xFFE08A, 1.0 - u * u), voile(0xFFB44E, 1.0 - u * u));
        }
    }
}

fn lune(p: &Plume, vie: Option<f32>) {
    let q = p.plie(vec2(0.0, -86.0), 0.05 * onde(vie, 5.4, 0.0), 1.0, 1.0);
    if vie.is_some() {
        lueur(p, -8.0, -84.0, 112.0, 112.0, voile(0xFFF2C4, 0.42 + 0.08 * onde(vie, 3.6, 0.0)));
    }
    // Une étoile pend à sa pointe basse.
    let c = q.plie(vec2(40.0, -30.0), 0.24 * onde(vie, 2.8, 0.6), 1.0, 1.0).trait_de(3.4);
    c.tige(&poly(&[(40.0, -32.0), (40.0, -16.0)]), 1.2, hex(0xFFF1CC));
    c.forme(&etoile(40.0, -2.0, 14.0, 0.5, 5, 0.0), hex(0xFFF3B8), hex(0xFFD06A));
    // Le croissant.
    let corps = croissant(-8.0, -84.0, 64.0, vec2(33.0, -8.0), 50.0);
    creux(&q, &corps, hex(0xFFF6D2), hex(0xFFD98C));
    for (x, y, r) in [(-56.0, -94.0, 6.5), (-48.0, -56.0, 5.0), (-18.0, -31.0, 6.0)] {
        q.plein(&ellipse(x, y, r, r * 0.9, 0.0, 14), hex(0xF8CD7E), hex(0xF8CD7E));
    }
    // Il dort.
    q.crayon(&courbe(&[(-42.0, -84.0), (-35.0, -79.0), (-28.0, -84.0)]), 3.6);
    q.plein(&ellipse(-42.0, -70.0, 6.0, 4.4, 0.0, 12), hex(0xF8A98A), hex(0xF8A98A));
    q.crayon(&courbe(&[(-31.0, -64.0), (-25.0, -60.0), (-19.0, -63.0)]), 3.2);
    // Son bonnet, et le pompon qui suit.
    let b = q.plie(vec2(-6.0, -142.0), 0.06 * onde(vie, 5.4, 0.8), 1.0, 1.0);
    b.forme(&lisse(&[(-44.0, -132.0), (-34.0, -156.0), (-6.0, -168.0), (28.0, -160.0), (50.0, -138.0), (58.0, -112.0), (50.0, -108.0), (38.0, -124.0), (18.0, -136.0), (12.0, -138.0)]), hex(0x9FC7EA), hex(0x7497CF));
    b.ligne(&courbe(&[(-16.0, -163.0), (-4.0, -152.0), (0.0, -140.0)]), 5.0, hex(0xE4F1FA));
    b.ligne(&courbe(&[(16.0, -163.0), (24.0, -151.0), (22.0, -138.0)]), 5.0, hex(0xE4F1FA));
    b.trait_de(4.0).forme(&ellipse(54.0, -105.0, 9.5, 9.5, 0.0, 18), hex(0xFFFDF4), hex(0xE8E2EE));
    q.trait_de(4.0).forme(&arrondi_penche(-14.0, -135.0, 64.0, 15.0, -0.12), hex(0xFFFDF4), hex(0xE4DCEC));
    if let Some(t) = vie {
        for k in 0..2 {
            let u = (t * 0.24 + k as f32 * 0.5).fract();
            let (x, y, r) = (-2.0 + 26.0 * u, -86.0 - 40.0 * u, 5.0 + 5.0 * u);
            p.ligne(&poly(&[(x - r, y - r), (x + r, y - r), (x - r, y + r), (x + r, y + r)]), 3.4, voile(0xFFFFFF, (u * PI).sin()));
        }
    }
}

/// Un rectangle arrondi, centré et penché.
fn arrondi_penche(cx: f32, cy: f32, l: f32, h: f32, a: f32) -> Vec<Vec2> {
    let r = Vec2::from_angle(a);
    arrondi(-l * 0.5, -h * 0.5, l, h, h * 0.48).into_iter().map(|v| r.rotate(v) + vec2(cx, cy)).collect()
}

fn renard(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.2, 0.0);
    // La queue, qui balaie.
    let b = 7.0 * onde(vie, 2.6, 0.0);
    let queue = courbe(&[(-14.0, -14.0), (-46.0, -10.0), (-72.0, -32.0), (-76.0 + b * 0.5, -68.0), (-60.0 + b, -98.0)]);
    membre(p, &queue, |k| 16.0 + 26.0 * (k * 2.4).sin().max(0.0), hex(0xE98A4E), hex(0xF6A766));
    let n = queue.len();
    membre(&p.trait_de(0.0), &queue[n - 8..], |k| 31.0 - 7.0 * k, hex(0xFFF3E2), hex(0xFFFBF2));
    // Le corps, assis.
    let c = p.plie(vec2(14.0, 0.0), 0.0, 1.0 - 0.008 * s, 1.0 + 0.016 * s);
    c.forme(&lisse(&[(-34.0, -2.0), (-42.0, -26.0), (-30.0, -62.0), (-8.0, -92.0), (36.0, -92.0), (50.0, -58.0), (52.0, -20.0), (48.0, -1.0), (8.0, 2.0)]), hex(0xF7A262), hex(0xDF7540));
    c.plein(&lisse(&[(4.0, -90.0), (30.0, -90.0), (40.0, -66.0), (30.0, -40.0), (18.0, -32.0), (6.0, -44.0), (-2.0, -68.0)]), hex(0xFFFAF0), hex(0xF8E4CC));
    c.crayon(&courbe(&[(-22.0, -4.0), (-30.0, -22.0), (-20.0, -40.0), (-4.0, -42.0)]), 3.4);
    for x in [6.0, 30.0] {
        c.trait_de(4.0).forme(&lisse(&[(x - 9.0, 0.0), (x - 9.0, -22.0), (x, -40.0), (x + 9.0, -22.0), (x + 10.0, 0.0), (x, 3.0)]), hex(0xF09553), hex(0x6B4450));
    }
    // La tête, penchée un peu.
    let q = c.plie(vec2(18.0, -86.0), 0.05 * onde(vie, 5.3, 0.7), 1.0, 1.0);
    let (og, od) = (geste(vie, 4.7, 0.3, 0.0), geste(vie, 6.1, 0.3, 2.0));
    for (sx, o) in [(-1.0f32, og), (1.0, od)] {
        let e = q.plie(vec2(18.0 + sx * 27.0, -128.0), sx * 0.22 * o, 1.0, 1.0);
        e.forme(&lisse(&[(18.0 + sx * 6.0, -130.0), (18.0 + sx * 24.0, -148.0), (18.0 + sx * 40.0, -167.0), (18.0 + sx * 45.0, -146.0), (18.0 + sx * 43.0, -118.0), (18.0 + sx * 24.0, -112.0)]), hex(0xE98A4E), hex(0xF7A262));
        e.plein(&lisse(&[(18.0 + sx * 18.0, -130.0), (18.0 + sx * 28.0, -144.0), (18.0 + sx * 37.0, -154.0), (18.0 + sx * 39.0, -140.0), (18.0 + sx * 37.0, -122.0)]), hex(0x6B4450), hex(0x8A5A5C));
    }
    q.forme(&lisse(&[(18.0, -76.0), (36.0, -82.0), (58.0, -98.0), (70.0, -112.0), (60.0, -128.0), (42.0, -139.0), (18.0, -142.0), (-6.0, -139.0), (-24.0, -128.0), (-34.0, -112.0), (-22.0, -98.0), (0.0, -82.0)]), hex(0xFBB071), hex(0xEC8A4C));
    for sx in [-1.0f32, 1.0] {
        q.plein(&lisse(&[(18.0 + sx * 1.0, -80.0), (18.0 + sx * 17.0, -85.0), (18.0 + sx * 37.0, -100.0), (18.0 + sx * 47.0, -111.0), (18.0 + sx * 30.0, -114.0), (18.0 + sx * 14.0, -106.0), (18.0 + sx * 5.0, -96.0)]), hex(0xFFFBF2), hex(0xFBEBD6));
        q.plein(&ellipse(18.0 + sx * 31.0, -99.0, 6.0, 4.0, 0.0, 12), hex(0xF9B8A0), hex(0xF9B8A0));
    }
    q.plein(&lisse(&[(10.0, -86.0), (18.0, -79.0), (26.0, -86.0), (18.0, -90.0)]), p.encre, p.encre);
    yeux(&q, 18.0, -111.0, 19.0, 5.2, vie, 4.3);
}

fn sac(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.0, 0.0);
    // Une souris passe le nez, de temps en temps.
    let m = geste(vie, 6.0, 2.6, 1.0).powf(0.5);
    if m > 0.0 {
        let q = p.va(-25.0, -98.0 - 42.0 * m).trait_de(3.6);
        for x in [-12.0, 12.0] {
            q.forme(&ellipse(x, -14.0, 9.0, 9.5, 0.0, 18), hex(0xDCD3E2), hex(0xBCB0C8));
            q.plein(&ellipse(x, -13.0, 5.0, 5.6, 0.0, 14), hex(0xF7B9C0), hex(0xF7B9C0));
        }
        q.forme(&lisse(&[(-18.0, 26.0), (-17.0, 2.0), (-10.0, -10.0), (0.0, -13.0), (10.0, -10.0), (17.0, 2.0), (18.0, 26.0)]), hex(0xE8E1EC), hex(0xC4B8CF));
        yeux(&q, 0.0, 0.0, 7.0, 2.6, vie, 3.1);
        q.plein(&ellipse(0.0, 6.0, 2.8, 2.2, 0.0, 10), hex(0xF08A96), hex(0xF08A96));
    }
    let p4 = p.trait_de(4.0);
    // La poignée, le tapis roulé.
    p4.tige(&courbe(&[(-14.0, -122.0), (-10.0, -138.0), (10.0, -138.0), (14.0, -122.0)]), 6.0, hex(0x5E8FA8));
    // Les poches de côté.
    for x in [-1.0f32, 1.0] {
        p4.forme(&arrondi(x * 48.0 - 13.0, -62.0, 26.0, 48.0, 10.0), hex(0x7DB9B6), hex(0x4F8F98));
    }
    let q = p.plie(vec2(0.0, 0.0), 0.0, 1.0 + 0.01 * s, 1.0 - 0.012 * s);
    q.forme(&lisse(&[(-46.0, -6.0), (-50.0, -50.0), (-45.0, -98.0), (-26.0, -120.0), (0.0, -124.0), (26.0, -120.0), (45.0, -98.0), (50.0, -50.0), (46.0, -6.0), (0.0, 0.0)]), hex(0x9AD5C8), hex(0x5AA3A6));
    // La poche de devant.
    p4.forme(&arrondi4(-32.0, -58.0, 64.0, 46.0, [8.0, 8.0, 14.0, 14.0]), hex(0xA9DDD0), hex(0x6CB2B0));
    p4.crayon(&poly(&[(-26.0, -46.0), (26.0, -46.0)]), 3.0);
    p.trait_de(3.0).forme(&arrondi(8.0, -48.0, 6.0, 13.0, 3.0), hex(0xFFE08A), hex(0xF2B950));
    // Le rabat, qui se soulève.
    let r = q.plie(vec2(0.0, -118.0), 0.0, 1.0, 1.0 - 0.28 * m);
    r.forme(&lisse(&[(-47.0, -104.0), (-28.0, -126.0), (0.0, -130.0), (28.0, -126.0), (47.0, -104.0), (44.0, -80.0), (22.0, -70.0), (0.0, -68.0), (-22.0, -70.0), (-44.0, -80.0)]), hex(0xFFD694), hex(0xF0A964));
    for x in [-22.0, 22.0] {
        r.trait_de(3.2).forme(&arrondi(x - 5.0, -100.0, 10.0, 42.0, 4.0), hex(0xB5776A), hex(0x935A58));
        r.trait_de(3.0).forme(&arrondi(x - 8.0, -76.0, 16.0, 12.0, 3.0), hex(0xFFF1C8), hex(0xE9C27A));
    }
    // Le tapis, roulé dessous.
    p4.forme(&arrondi(-56.0, -20.0, 112.0, 24.0, 11.0), hex(0xF6A9B4), hex(0xDC7C92));
    p4.forme(&ellipse(-50.0, -8.0, 11.0, 12.0, 0.0, 20), hex(0xFFD3D6), hex(0xF2A6B2));
    p4.crayon(&courbe(&[(-50.0, -8.0), (-46.0, -10.0), (-47.0, -14.0), (-53.0, -13.0), (-55.0, -6.0), (-49.0, -2.0)]), 2.4);
    for x in [-22.0, 22.0] {
        p.trait_de(3.0).forme(&arrondi(x - 4.0, -21.0, 8.0, 26.0, 3.0), hex(0xB5776A), hex(0x935A58));
    }
}

fn hibou(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.6, 0.0);
    let q = p.plie(Vec2::ZERO, 0.02 * onde(vie, 5.0, 0.0), 1.0 - 0.012 * s, 1.0 + 0.018 * s);
    // Le corps.
    q.forme(&lisse(&[(0.0, 0.0), (28.0, -4.0), (46.0, -28.0), (50.0, -64.0), (42.0, -100.0), (0.0, -118.0), (-42.0, -100.0), (-50.0, -64.0), (-46.0, -28.0), (-28.0, -4.0)]), hex(0xC99A7C), hex(0x9A6A5C));
    // Le ventre et ses plumes.
    q.plein(&lisse(&[(0.0, -4.0), (24.0, -10.0), (34.0, -34.0), (28.0, -62.0), (0.0, -72.0), (-28.0, -62.0), (-34.0, -34.0), (-24.0, -10.0)]), hex(0xFFEFD8), hex(0xF1CFAE));
    for (y, n) in [(-48.0f32, 3i32), (-34.0, 4), (-20.0, 3)] {
        for k in 0..n {
            let x = (k as f32 - (n - 1) as f32 * 0.5) * 14.0;
            q.ligne(&courbe(&[(x - 5.0, y), (x, y + 5.0), (x + 5.0, y)]), 3.0, hex(0xCB9270));
        }
    }
    // Les ailes, qui s'ébrouent.
    let a = 0.35 * geste(vie, 5.6, 0.8, 0.0);
    for sx in [-1.0f32, 1.0] {
        let w = q.plie(vec2(sx * 44.0, -76.0), -sx * a, 1.0, 1.0);
        w.forme(&lisse(&[(sx * 38.0, -82.0), (sx * 54.0, -66.0), (sx * 58.0, -36.0), (sx * 46.0, -10.0), (sx * 36.0, -34.0)]), hex(0xA9776A), hex(0x7D5254));
        w.ligne(&courbe(&[(sx * 48.0, -48.0), (sx * 49.0, -36.0), (sx * 46.0, -26.0)]), 3.0, hex(0x6A4448));
    }
    // Les pattes sur la branche.
    for x in [-15.0f32, 15.0] {
        for d in [-6.0, 0.0, 6.0] {
            q.trait_de(3.0).forme(&ellipse(x + d, 1.0, 4.0, 7.0, 0.0, 12), hex(0xFFCB7A), hex(0xEE9F4C));
        }
    }
    // La tête : elle tourne d'un coup, puis revient.
    let r = 0.2 * geste(vie, 7.0, 2.2, 3.0).powf(0.4) - 0.14 * geste(vie, 7.0, 1.6, 0.4).powf(0.4);
    let h = q.plie(vec2(0.0, -84.0), r, 1.0, 1.0);
    h.forme(&lisse(&[(0.0, -62.0), (30.0, -66.0), (50.0, -84.0), (50.0, -108.0), (56.0, -140.0), (32.0, -130.0), (0.0, -128.0), (-32.0, -130.0), (-56.0, -140.0), (-50.0, -108.0), (-50.0, -84.0), (-30.0, -66.0)]), hex(0xD8AA88), hex(0xB07F6A));
    for sx in [-1.0f32, 1.0] {
        h.trait_de(3.2).forme(&ellipse(sx * 20.0, -97.0, 21.0, 22.0, 0.0, 24), hex(0xFFF7E6), hex(0xF6DDBE));
        let ferme = vie.map_or(false, |t| (t / 4.1).fract() > 0.93);
        if ferme {
            h.crayon(&courbe(&[(sx * 20.0 - 11.0, -97.0), (sx * 20.0, -90.0), (sx * 20.0 + 11.0, -97.0)]), 3.6);
        } else {
            h.trait_de(3.0).forme(&ellipse(sx * 18.0, -96.0, 12.5, 13.0, 0.0, 20), hex(0xFFDB78), hex(0xF7AE45));
            h.plein(&ellipse(sx * 17.0, -96.0, 7.0, 7.8, 0.0, 16), p.encre, p.encre);
            h.plein(&ellipse(sx * 17.0 + 2.6, -99.4, 2.6, 2.6, 0.0, 10), WHITE, WHITE);
        }
    }
    h.trait_de(3.2).forme(&lisse(&[(-7.0, -90.0), (0.0, -94.0), (7.0, -90.0), (0.0, -74.0)]), hex(0xFFC46E), hex(0xEB9340));
}

fn guitare(p: &Plume, vie: Option<f32>) {
    // Penchée contre le tronc.
    let q = p.plie(vec2(-6.0, 0.0), 0.17 + 0.012 * onde(vie, 2.4, 0.0), 1.0, 1.0).va(-14.0, 0.0);
    let p4 = q.trait_de(4.0);
    // Le manche et la tête.
    q.forme(&poly(&[(-7.5, -100.0), (-6.5, -204.0), (6.5, -204.0), (7.5, -100.0)]), hex(0x9A6A58), hex(0x7C5048));
    for k in 0..7 {
        let y = -194.0 + k as f32 * 13.0;
        q.ligne(&poly(&[(-6.0, y), (6.0, y)]), 2.2, hex(0xE9CFA8));
    }
    for (y, s) in [(-226.0, -1.0), (-213.0, -1.0), (-226.0, 1.0), (-213.0, 1.0f32)] {
        p4.forme(&ellipse(s * 14.0, y, 5.0, 4.0, 0.0, 12), hex(0xFFF6E2), hex(0xE6D3BC));
    }
    q.forme(&arrondi4(-11.0, -234.0, 22.0, 32.0, [6.0, 6.0, 3.0, 3.0]), hex(0xB37A5E), hex(0x8E5C4C));
    // La caisse, en huit.
    let caisse = symetrie(&[(0.0, 0.0), (28.0, -4.0), (45.0, -24.0), (44.0, -48.0), (29.0, -68.0), (29.0, -82.0), (35.0, -98.0), (24.0, -116.0), (0.0, -119.0)]);
    q.forme(&lisse(&caisse), hex(0xFFCF8C), hex(0xE58F54));
    let bord: Vec<(f32, f32)> = caisse.iter().map(|&(x, y)| (x * 0.84, -60.0 + (y + 60.0) * 0.88)).collect();
    cercle(&q, &lisse(&bord), 2.0);
    p4.forme(&ellipse(0.0, -76.0, 14.5, 14.5, 0.0, 24), hex(0x5A3A42), hex(0x6B4650));
    cercle(&q, &ellipse(0.0, -76.0, 18.5, 18.5, 0.0, 26), 2.0);
    p4.forme(&arrondi(-20.0, -30.0, 40.0, 9.0, 4.0), hex(0x8E5C4C), hex(0x6F4540));
    // Les cordes, qui vibrent.
    for k in 0..4 {
        let x = -4.8 + 3.2 * k as f32;
        let v = vie.map_or(0.0, |t| 1.5 * (t * 46.0 + k as f32 * 2.0).sin() * (0.35 + 0.65 * (t * 1.9 + k as f32).sin().abs()));
        q.ligne(&courbe(&[(x, -26.0), (x + v, -76.0), (x + v * 0.4, -130.0), (x, -206.0)]), 1.5, hex(0xFFF8E6));
    }
    q.plein(&ellipse(-28.0, -34.0, 4.0, 12.0, 0.3, 12), voile(0xFFF6DC, 0.6), voile(0xFFF6DC, 0.6));
    if let Some(t) = vie {
        for k in 0..3 {
            let u = (t * 0.26 + k as f32 / 3.0).fract();
            let (x, y) = (-44.0 + 14.0 * (u * 7.0 + k as f32 * 2.0).sin() - 14.0 * u, -96.0 - 104.0 * u);
            note(p, x, y, 0.8 + 0.3 * u, [0xFFF1B0u32, 0xFFC7D2, 0xC8E9F0][k], ((u * PI).sin() * 1.4).min(1.0), k == 1);
        }
    }
}

/// Une note de musique : une croche, ou deux liées.
fn note(p: &Plume, x: f32, y: f32, g: f32, c: u32, a: f32, double: bool) {
    let q = p.va(x, y).echelle(g);
    let c = voile(c, a);
    let mut pieds = vec![0.0];
    if double {
        pieds.push(17.0);
        q.ligne(&poly(&[(5.0, -27.0), (22.0, -31.0)]), 5.4, c);
    } else {
        q.ligne(&courbe(&[(5.0, -27.0), (12.0, -20.0), (13.0, -11.0)]), 3.6, c);
    }
    for d in pieds {
        let h = d * 0.22;
        q.plein(&ellipse(d, -h, 6.8, 5.0, -0.4, 14), c, c);
        q.ligne(&poly(&[(d + 5.4, -h - 2.0), (d + 5.4, -h - 27.0)]), 2.8, c);
    }
}

fn van(p: &Plume, vie: Option<f32>) {
    let s = 1.3 * onde(vie, 1.6, 0.0);
    let p4 = p.trait_de(4.0);
    // Les roues, qui ne bougent pas.
    for x in [-74.0, 76.0] {
        p.forme(&ellipse(x, -21.0, 24.0, 24.0, 0.0, 28), hex(0x6B5A72), hex(0x4B3E58));
        p4.forme(&ellipse(x, -21.0, 12.5, 12.5, 0.0, 22), hex(0xFFFDF4), hex(0xD9D2E0));
        p.plein(&ellipse(x, -21.0, 4.0, 4.0, 0.0, 12), hex(0xB7ABC4), hex(0xB7ABC4));
    }
    let q = p.va(0.0, s);
    let q4 = q.trait_de(4.0);
    // Le toit qui se lève, à soufflet.
    let r = q.plie(vec2(74.0, -146.0), 0.012 * onde(vie, 4.0, 0.0), 1.0, 1.0);
    r.forme(&poly(&[(-86.0, -136.0), (-90.0, -181.0), (62.0, -152.0), (66.0, -136.0)]), hex(0xFFE3A8), hex(0xF2BE7C));
    for x in [-66.0f32, -40.0, -14.0, 12.0] {
        r.ligne(&poly(&[(x, -144.0), (x - 1.0, -168.0 + (x + 66.0) * 0.19)]), 3.0, hex(0xD9935E));
    }
    r.trait_de(3.4).forme(&arrondi(-66.0, -165.0, 22.0, 15.0, 4.0), hex(0xFFF6C8), hex(0xFFD479));
    r.tige(&poly(&[(-94.0, -181.0), (70.0, -151.0)]), 8.0, hex(0xFFF6E6));
    // La caisse : deux tons, une vague entre les deux.
    let caisse = arrondi4(-130.0, -143.0, 262.0, 122.0, [30.0, 54.0, 20.0, 18.0]);
    q.forme(&caisse, hex(0xFFFAEC), hex(0xF6E3CC));
    let bas: Vec<Vec2> = courbe(&[(-128.0, -80.0), (-60.0, -78.0), (20.0, -78.0), (80.0, -72.0), (112.0, -58.0), (130.0, -40.0)]).into_iter().chain(poly(&[(128.0, -32.0), (120.0, -24.0), (110.0, -23.0), (-114.0, -23.0), (-124.0, -28.0), (-128.0, -38.0)])).collect();
    q.plein(&bas, hex(0xF99C94), hex(0xE27482));
    q.ligne(&bas[..31].to_vec(), 4.0, hex(0xFFFDF6));
    cercle(&q, &caisse, 4.5);
    // Les fenêtres, allumées.
    let l = 0.5 + 0.5 * onde(vie, 3.8, 0.0);
    let (h, b) = (mele(0xFFE9A2, 0xFFF6C8, l), mele(0xFFC568, 0xFFD98A, l));
    for x in [-112.0, -52.0, 8.0] {
        q4.forme(&arrondi(x, -128.0, 50.0, 38.0, 9.0), h, b);
        // Les rideaux.
        for (a, sx) in [(x + 2.0, 1.0f32), (x + 48.0, -1.0)] {
            let d = 1.5 * onde(vie, 2.9, x);
            q.plein(&lisse(&[(a, -126.0), (a + sx * 15.0, -126.0), (a + sx * (9.0 + d), -108.0), (a + sx * (5.0 + d), -93.0), (a, -93.0)]), hex(0xB6DCD6), hex(0x86BDBE));
        }
        cercle(&q, &arrondi(x, -128.0, 50.0, 38.0, 9.0), 4.0);
    }
    q4.forme(&arrondi4(68.0, -128.0, 46.0, 42.0, [8.0, 32.0, 8.0, 8.0]), hex(0xCFE9F2), hex(0x9CC6DC));
    q.ligne(&poly(&[(80.0, -96.0), (96.0, -118.0)]), 5.0, voile(0xFFFFFF, 0.7));
    // La porte, sa poignée, les pare-chocs et le phare.
    q.crayon(&poly(&[(4.0, -84.0), (4.0, -28.0)]), 3.0);
    q.crayon(&poly(&[(62.0, -132.0), (62.0, -48.0)]), 3.0);
    q.ligne(&poly(&[(12.0, -68.0), (24.0, -68.0)]), 5.0, hex(0xFFF3D8));
    for (x, l) in [(-138.0, 34.0), (104.0, 34.0)] {
        q4.forme(&arrondi(x, -34.0, l, 13.0, 6.0), hex(0xFFFDF6), hex(0xD8D0DE));
    }
    if vie.is_some() {
        lueur(&q, 128.0, -58.0, 44.0, 26.0, voile(0xFFF2B8, 0.5 + 0.2 * l));
    }
    q4.forme(&ellipse(118.0, -58.0, 11.0, 11.0, 0.0, 20), hex(0xFFFBE0), hex(0xFFD98C));
    // Les ailes, sur les roues.
    for x in [-74.0, 76.0] {
        q.crayon(&courbe(&[(x - 31.0, -23.0), (x - 26.0, -40.0), (x, -52.0), (x + 26.0, -40.0), (x + 31.0, -23.0)]), 4.0);
    }
}

fn bocal(p: &Plume, vie: Option<f32>) {
    let q = p.plie(Vec2::ZERO, 0.012 * onde(vie, 4.4, 0.0), 1.0, 1.0);
    if vie.is_some() {
        lueur(p, 0.0, -50.0, 96.0, 92.0, voile(0xFFF2A6, 0.4 + 0.1 * onde(vie, 2.2, 0.0)));
    }
    // L'anse.
    q.trait_de(3.4).tige(&courbe(&[(-34.0, -94.0), (-30.0, -122.0), (0.0, -134.0), (30.0, -122.0), (34.0, -94.0)]), 2.6, hex(0xD6CCE0));
    q.forme(&lisse(&[(-36.0, -2.0), (-45.0, -14.0), (-46.0, -58.0), (-36.0, -80.0), (-30.0, -90.0), (30.0, -90.0), (36.0, -80.0), (46.0, -58.0), (45.0, -14.0), (36.0, -2.0), (0.0, 0.0)]), hex(0x9FBFCF), hex(0x6E9DB0));
    q.plein(&lisse(&[(-34.0, -6.0), (-40.0, -18.0), (-40.0, -56.0), (-30.0, -78.0), (30.0, -78.0), (40.0, -56.0), (40.0, -18.0), (34.0, -6.0), (0.0, -4.0)]), hex(0x5F8FA6), hex(0x47758E));
    // De l'herbe au fond.
    for (x, h, d) in [(-26.0, 30.0, -6.0), (-14.0, 40.0, 3.0), (-2.0, 26.0, -3.0), (10.0, 44.0, 6.0), (22.0, 30.0, 4.0), (30.0, 22.0, 7.0f32)] {
        let d = d + 1.6 * onde(vie, 2.8, x);
        q.plein(&poly(&[(x - 4.0, -5.0), (x + 4.0, -5.0), (x + d, -5.0 - h)]), hex(0xB6DE9A), hex(0x7DB87E));
    }
    q.plein(&ellipse(0.0, -8.0, 35.0, 5.0, 0.0, 20), hex(0x7DB87E), hex(0x6AA874));
    // Les lucioles.
    for (k, &(x, y)) in [(-18.0f32, -58.0f32), (16.0, -66.0), (4.0, -38.0), (-10.0, -26.0), (24.0, -34.0)].iter().enumerate() {
        let f = k as f32;
        let (dx, dy) = (7.0 * onde(vie, 2.7 + 0.3 * f, f * 1.9), 7.0 * onde(vie, 2.1 + 0.4 * f, f * 2.3));
        let l = if vie.is_some() { 0.45 + 0.55 * onde(vie, 1.5 + 0.2 * f, f * 1.4).max(-0.4) } else { 0.6 };
        lueur(&q, x + dx, y + dy, 19.0, 19.0, voile(0xFFF0A0, 0.85 * l.max(0.15)));
        q.plein(&ellipse(x + dx, y + dy, 4.6, 4.6, 0.0, 12), mele(0xF2C860, 0xFFFBD8, l), mele(0xF2C860, 0xFFF0A0, l));
    }
    // Le verre brille ; le couvercle percé.
    q.ligne(&courbe(&[(-34.0, -62.0), (-37.0, -44.0), (-36.0, -24.0)]), 5.0, voile(0xFFFFFF, 0.7));
    q.ligne(&courbe(&[(32.0, -66.0), (35.0, -56.0)]), 4.0, voile(0xFFFFFF, 0.5));
    q.forme(&arrondi(-36.0, -104.0, 72.0, 20.0, 6.0), hex(0xF7D48E), hex(0xDDA05E));
    q.ligne(&poly(&[(-30.0, -91.0), (30.0, -91.0)]), 3.0, hex(0xC08246));
    for x in [-16.0, 0.0, 16.0] {
        q.plein(&ellipse(x, -98.0, 4.0, 1.8, 0.0, 10), hex(0x9B6440), hex(0x9B6440));
    }
}

fn lunette(p: &Plume, vie: Option<f32>) {
    let p4 = p.trait_de(4.0);
    // Le trépied.
    for (x, d) in [(0.0, 8.0), (-1.0, -44.0), (1.0, 48.0)] {
        p4.tige(&poly(&[(x, -92.0), (d * 0.55 + x, -44.0), (d, -2.0)]), 6.5, hex(0xC98F68));
        p.trait_de(3.2).forme(&ellipse(d, -2.0, 6.0, 4.0, 0.0, 12), hex(0x7C6A8C), hex(0x5C4C70));
    }
    p4.forme(&arrondi(-20.0, -48.0, 42.0, 8.0, 4.0), hex(0xE7B98C), hex(0xC58E66));
    // Le tube vise une étoile, puis une autre.
    let a = -0.62 + 0.13 * onde(vie, 7.0, 0.0);
    let c = vec2(0.0, -104.0);
    let q = p.plie(c, a, 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    q4.forme(&arrondi(-76.0, -112.0, 20.0, 16.0, 4.0), hex(0x7C6A8C), hex(0x5C4C70));
    q4.forme(&arrondi(-60.0, -115.0, 14.0, 22.0, 4.0), hex(0xFFE1A0), hex(0xE0A25C));
    q.forme(&poly(&[(-48.0, -118.0), (30.0, -124.0), (30.0, -84.0), (-48.0, -90.0)]), hex(0xB9C9F0), hex(0x7B8CCB));
    q.plein(&poly(&[(-44.0, -115.0), (28.0, -120.0), (28.0, -113.0), (-44.0, -110.0)]), hex(0xDDE6FA), hex(0xDDE6FA));
    q4.forme(&arrondi(-16.0, -124.0, 11.0, 40.0, 4.0), hex(0xFFE1A0), hex(0xE0A25C));
    q.forme(&arrondi(28.0, -130.0, 42.0, 52.0, 6.0), hex(0xA7B8E8), hex(0x6B7BBE));
    q4.forme(&arrondi(62.0, -132.0, 10.0, 56.0, 5.0), hex(0xFFE1A0), hex(0xE0A25C));
    // Le chercheur, sur le dos du tube.
    q4.forme(&arrondi(-12.0, -138.0, 34.0, 11.0, 5.0), hex(0x7C6A8C), hex(0x5C4C70));
    if vie.is_some() {
        let k = 0.5 + 0.5 * onde(vie, 2.3, 0.0);
        lueur(&q, 76.0, -104.0, 24.0, 34.0, voile(0xFFFBE0, 0.35 + 0.4 * k));
    }
    p4.forme(&ellipse(c.x, c.y + 6.0, 9.0, 9.0, 0.0, 18), hex(0xFFE1A0), hex(0xE0A25C));
}
