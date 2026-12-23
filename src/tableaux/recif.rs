//! « Le Récif » : sous la mer, au soleil. La surprise : une baleine passe au loin.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Le Récif",
    objets: [
        Objet { nom: "La tortue", pluriel: false, l: 200.0, h: 134.0, x: 510.0, y: 196.0, g: 1.0, pose: Pose::Air, numero: (8.0, -58.0), dessin: tortue },
        Objet { nom: "L'étoile de mer", pluriel: false, l: 112.0, h: 108.0, x: 556.0, y: 774.0, g: 0.96, pose: Pose::Sol, numero: (0.0, -40.0), dessin: etoile_de_mer },
        Objet { nom: "Le poisson-globe", pluriel: false, l: 150.0, h: 128.0, x: 96.0, y: 424.0, g: 0.98, pose: Pose::Air, numero: (0.0, -52.0), dessin: globe },
        Objet { nom: "Le coquillage", pluriel: false, l: 152.0, h: 124.0, x: 394.0, y: 772.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -56.0), dessin: coquillage },
        Objet { nom: "L'hippocampe", pluriel: false, l: 100.0, h: 196.0, x: 580.0, y: 444.0, g: 0.98, pose: Pose::Air, numero: (14.0, -88.0), dessin: hippocampe },
        Objet { nom: "La méduse", pluriel: false, l: 122.0, h: 184.0, x: 406.0, y: 436.0, g: 0.98, pose: Pose::Air, numero: (0.0, -108.0), dessin: meduse },
        Objet { nom: "Le corail", pluriel: false, l: 192.0, h: 206.0, x: 534.0, y: 664.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -56.0), dessin: corail },
        Objet { nom: "L'ancre", pluriel: false, l: 140.0, h: 204.0, x: 92.0, y: 762.0, g: 0.98, pose: Pose::Sol, numero: (0.0, -64.0), dessin: ancre },
        Objet { nom: "La pieuvre", pluriel: false, l: 236.0, h: 196.0, x: 280.0, y: 676.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -108.0), dessin: pieuvre },
        Objet { nom: "Le sous-marin", pluriel: false, l: 252.0, h: 184.0, x: 158.0, y: 244.0, g: 0.98, pose: Pose::Air, numero: (0.0, -54.0), dessin: sous_marin },
    ],
    ordre: [9, 0, 4, 5, 2, 6, 8, 7, 3, 1],
    vide: [(0xBFDDD8, 0x4F7F98), (0xC2EBEE, 0x3F84AE)],
    encre: 0x3D3A66,
    ombre: (0x5A5C8A, 0.24),
    decor,
    devant,
};

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

/// Une algue en ruban, qui ondule depuis son pied.
fn algue(p: &Plume, x: f32, y: f32, h: f32, l: f32, t: f32, bas: u32, haut: u32) {
    let pts: Vec<(f32, f32)> = (0..7).map(|k| {
        let u = k as f32 / 6.0;
        (x + (6.0 + 13.0 * u) * (u * 5.0 + t * 0.9 + x * 0.05).sin() * u.sqrt(), y - h * u)
    }).collect();
    membre(&p.trait_de(0.0), &courbe(&pts), |k| l * (0.55 + 1.2 * k * (1.0 - k)) * (1.0 - 0.7 * k * k), hex(bas), hex(haut));
}

/// Un petit poisson au loin, d'une seule teinte.
fn fretin(p: &Plume, x: f32, y: f32, g: f32, sens: f32, c: Color) {
    let q = p.plie(vec2(x, y), 0.0, g * sens, g);
    q.plein(&lisse(&[(x - 13.0, y), (x - 3.0, y - 6.5), (x + 9.0, y - 2.0), (x + 9.0, y + 2.0), (x - 3.0, y + 6.5)]), c, c);
    q.plein(&poly(&[(x + 7.0, y), (x + 17.0, y - 7.0), (x + 14.0, y), (x + 17.0, y + 7.0)]), c, c);
}

/// La baleine de la surprise, dans le bleu du fond : le milieu de son corps est en (x, y).
fn baleine(p: &Plume, x: f32, y: f32, t: f32, a: f32) {
    let b = (t * 0.9).sin();
    let q = p.va(x, y + 6.0 * b).trait_de(0.0);
    // La queue et le dos ont la même teinte où ils se touchent.
    let (dos, ventre) = (voile(0x5590C8, a), voile(0x74AAD6, a));
    // La queue bat lentement ; ses deux lobes.
    let k = q.plie(vec2(120.0, 0.0), 0.1 * (t * 0.9 - 0.8).sin(), 1.0, 1.0);
    k.plein(&lisse(&[(90.0, -34.0), (150.0, -26.0), (206.0, -40.0), (214.0, -30.0), (160.0, 6.0), (90.0, 34.0)]), dos, dos);
    for s in [-1.0f32, 1.0] {
        k.plein(&lisse(&[(204.0, -36.0), (222.0 - 12.0 * s, -52.0 - 8.0 * s), (246.0 + 6.0 * s, -66.0 - 18.0 * s), (244.0, -44.0 - 6.0 * s), (216.0, -28.0)]), dos, dos);
    }
    q.plein(&lisse(&[(-206.0, 4.0), (-190.0, -44.0), (-120.0, -74.0), (-20.0, -76.0), (70.0, -56.0), (130.0, -28.0), (120.0, 14.0), (40.0, 46.0), (-60.0, 62.0), (-150.0, 56.0), (-196.0, 34.0)]), dos, ventre);
    // Le ventre clair, ses plis.
    let clair = voile(0xC6E5F0, a);
    q.plein(&lisse(&[(-202.0, 14.0), (-150.0, 24.0), (-80.0, 26.0), (0.0, 34.0), (40.0, 44.0), (-60.0, 60.0), (-150.0, 54.0), (-194.0, 34.0)]), clair, clair);
    for d in 0..4 {
        let d = d as f32;
        q.ligne(&courbe(&[(-184.0 + 8.0 * d, 24.0 + 7.0 * d), (-120.0, 32.0 + 6.5 * d), (-40.0 - 10.0 * d, 38.0 + 5.0 * d)]), 2.4, voile(0x8FBFDC, 0.9 * a));
    }
    q.ligne(&courbe(&[(-203.0, 12.0), (-160.0, 20.0), (-118.0, 14.0)]), 3.4, voile(0x3B6CA4, a));
    q.plein(&ellipse(-112.0, -4.0, 6.0, 6.8, 0.0, 14), voile(0x2F4F86, a), voile(0x2F4F86, a));
    q.plein(&ellipse(-114.0, -6.6, 2.0, 2.0, 0.0, 8), voile(0xFFFFFF, a), voile(0xFFFFFF, a));
    // Sa nageoire.
    let n = q.plie(vec2(-60.0, 36.0), 0.16 * b, 1.0, 1.0);
    n.plein(&lisse(&[(-84.0, 30.0), (-40.0, 30.0), (-14.0, 74.0), (-10.0, 104.0), (-44.0, 86.0)]), voile(0x4179B4, a), voile(0x5B95C8, a));
}

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    degrade(p, 0.0, L, &[(0.0, 0xD3F7EE), (120.0, 0xA2E6E8), (330.0, 0x73C6E0), (560.0, 0x5BA4D3), (H, 0x5590C6)]);
    // La surface, vue d'en dessous.
    for (k, (y, a)) in [(16.0f32, 0.55f32), (34.0, 0.35), (56.0, 0.2)].into_iter().enumerate() {
        let pts: Vec<Vec2> = (0..=40).map(|i| {
            let x = i as f32 / 40.0 * L;
            p.p(x, y + 5.0 * (x * 0.021 + t * 0.8 + k as f32 * 2.0).sin() + 3.0 * (x * 0.047 - t * 0.6).sin())
        }).collect();
        terrain(&pts, p.p(0.0, -2.0).y, voile(0xFFFFFF, a * 0.6), voile(0xFFFFFF, a));
    }
    // Les rayons du soleil.
    for (k, (x, l, d)) in [(60.0f32, 46.0f32, -90.0f32), (190.0, 74.0, -70.0), (330.0, 40.0, -30.0), (430.0, 90.0, 20.0), (590.0, 50.0, 70.0)].into_iter().enumerate() {
        let s = 0.5 + 0.5 * (t * 0.42 + k as f32 * 1.9).sin();
        let d = d + 14.0 * (t * 0.23 + k as f32).sin();
        let (h, b) = (voile(0xFFFFFF, 0.2 + 0.14 * s), voile(0xFFFFFF, 0.0));
        draw_mesh(&Mesh {
            vertices: [(x, 0.0, h), (x + l, 0.0, h), (x + l * 2.1 + d, 620.0, b), (x - l * 0.6 + d, 620.0, b)].iter().map(|&(x, y, c)| { let v = p.p(x, y); Vertex::new(v.x, v.y, 0.0, 0.0, 0.0, c) }).collect(),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        });
    }
    // Un banc de petits poissons.
    for k in 0..15u32 {
        let x = L + 60.0 - (t * 13.0 + 210.0 + 36.0 * (k % 5) as f32 + 18.0 * des(k, 3)) % (L + 260.0);
        let y = 286.0 + 17.0 * (k / 5) as f32 + 8.0 * des(k, 5) + 5.0 * (t * 0.9 + k as f32 * 0.7).sin();
        fretin(p, x, y, 0.62 + 0.2 * des(k, 9), 1.0, voile(0xE6FAFA, 0.6));
    }
    // Le récif, au loin.
    sol(p, &[(0.0, 500.0), (60.0, 470.0), (110.0, 496.0), (180.0, 540.0), (260.0, 552.0), (350.0, 520.0), (420.0, 490.0), (480.0, 516.0), (560.0, 478.0), (648.0, 456.0)], 700.0, 0x7CC4E0, 0x6CB2D8);
    // Le tableau fini : la baleine passe, sans se presser.
    let fini = e.surprise();
    if fini > 0.0 {
        let u = (t * 0.032 + 0.45).fract();
        baleine(p, 960.0 - 1270.0 * u, 402.0, t, fini);
    }
    sol(p, &[(0.0, 560.0), (50.0, 540.0), (120.0, 572.0), (200.0, 604.0), (300.0, 596.0), (390.0, 610.0), (470.0, 580.0), (560.0, 566.0), (648.0, 530.0)], 740.0, 0x68B0D6, 0x5FA3CC);
    let q = p.trait_de(0.0);
    for (x, y, g, c) in [(36.0f32, 566.0f32, 1.0f32, 0x86BFE0u32), (150.0, 596.0, 0.7, 0x86BFE0), (430.0, 604.0, 0.8, 0x86BFE0), (622.0, 552.0, 1.0, 0x86BFE0)] {
        for (a, h) in [(-0.7f32, 44.0f32), (-0.35, 62.0), (0.0, 74.0), (0.35, 58.0), (0.7, 42.0)] {
            membre(&q, &courbe(&[(x, y), (x + a * 26.0 * g, y - h * 0.5 * g), (x + a * 46.0 * g, y - h * g)]), |k| (13.0 - 4.0 * k) * g, hex(c), hex(0x9ACBE6));
        }
    }
    for (x, h, l) in [(8.0, 330.0, 24.0), (34.0, 250.0, 20.0), (618.0, 300.0, 22.0), (642.0, 390.0, 26.0)] {
        algue(p, x, 670.0, h, l, t, 0x3F8FA8, 0x7FCFC0);
    }
    // Le sable, ses rides et ses taches de lumière.
    sol(p, &[(0.0, 640.0), (110.0, 626.0), (240.0, 640.0), (380.0, 630.0), (520.0, 640.0), (648.0, 624.0)], H, 0xFDEFCF, 0xEBC9A0);
    degrade_bleu(p);
    for k in 0..9u32 {
        let (x, y) = (des(k, 51) * L, 664.0 + 120.0 * des(k, 52));
        lueur(p, x + 7.0 * (t * 0.5 + k as f32).sin(), y, 50.0 + 26.0 * des(k, 53), 9.0, voile(0xFFFFFF, 0.4 + 0.16 * (t * 0.9 + k as f32 * 2.0).sin()));
    }
    for k in 0..13u32 {
        let (x, y, l) = (des(k, 61) * L, 656.0 + 11.0 * k as f32, 26.0 + 30.0 * des(k, 62));
        p.ligne(&courbe(&[(x - l, y), (x - l * 0.4, y - 4.0), (x + l * 0.3, y + 1.0), (x + l, y - 3.0)]), 2.8, hex(0xE6C095));
    }
    for k in 0..26u32 {
        let (x, y) = (des(k, 71) * L, 662.0 + 130.0 * des(k, 72));
        p.plein(&ellipse(x, y, 2.6 + 2.0 * des(k, 73), 1.8, 0.0, 10), hex([0xF4B8A8, 0xFFFBF0, 0xCBB7E0, 0xDDB88E][k as usize % 4]), hex(0xDDB88E));
    }
    // Des cailloux et des algues courtes, au pied des objets.
    for (x, y, rx, ry) in [(196.0, 762.0, 24.0, 15.0), (222.0, 770.0, 16.0, 10.0), (628.0, 700.0, 34.0, 24.0), (464.0, 690.0, 16.0, 10.0)] {
        p.plein(&ellipse(x, y + ry * 0.7, rx * 1.1, 5.0, 0.0, 20), voile(0x5A5C8A, 0.22), voile(0x5A5C8A, 0.22));
        p.plein(&lisse(&[(x - rx, y + ry * 0.7), (x - rx * 0.8, y - ry * 0.4), (x - rx * 0.1, y - ry), (x + rx * 0.7, y - ry * 0.6), (x + rx, y + ry * 0.7), (x, y + ry * 0.85)]), hex(0xC4C6E4), hex(0x9296C4));
    }
    for (x, h) in [(176.0, 40.0), (186.0, 58.0), (198.0, 46.0), (618.0, 66.0), (632.0, 84.0), (644.0, 60.0)] {
        algue(p, x, if x > 400.0 { 704.0 } else { 768.0 }, h, 12.0, t * 1.2, 0x4FA88F, 0xA6E0A0);
    }
}

/// Le bleu de l'eau, qui gagne le sable au loin.
fn degrade_bleu(p: &Plume) {
    terrain(&[p.p(0.0, 622.0), p.p(L, 622.0)], p.p(0.0, 700.0).y, voile(0x7CC4E0, 0.5), voile(0x7CC4E0, 0.0));
}

/// Une bulle, son reflet.
fn bulle(p: &Plume, x: f32, y: f32, r: f32, a: f32) {
    p.plein(&ellipse(x, y, r, r, 0.0, 18), voile(0xFFFFFF, 0.3 * a), voile(0xFFFFFF, 0.14 * a));
    let mut c = ellipse(x, y, r, r, 0.0, 18);
    c.push(c[0]);
    p.ligne(&c, 1.6, voile(0xFFFFFF, 0.8 * a));
    p.plein(&ellipse(x - r * 0.35, y - r * 0.4, r * 0.24, r * 0.18, -0.6, 8), voile(0xFFFFFF, a), voile(0xFFFFFF, a));
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    for k in 0..15u32 {
        let v = 0.035 + 0.04 * des(k, 81);
        let u = (des(k, 82) + t * v).fract();
        let x = des(k, 83) * L + 9.0 * (t * 1.1 + k as f32 * 1.3).sin();
        bulle(p, x, 760.0 - 780.0 * u, 2.6 + 5.4 * des(k, 84), ((u * PI).sin() * 1.6).min(1.0));
    }
    // Le tout premier plan, dans l'ombre.
    for (x, h) in [(-4.0, 120.0), (14.0, 84.0), (30.0, 56.0), (636.0, 70.0), (652.0, 118.0)] {
        algue(p, x, H + 6.0, h, 17.0, t * 1.1 + 2.0, 0x3A7FA0, 0x58AFB0);
    }
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

/// Un objet qui flotte : il monte et descend un peu.
fn flotte(p: &Plume, vie: Option<f32>, h: f32, per: f32) -> Plume {
    p.va(0.0, h * onde(vie, per, 0.0))
}

fn tortue(p: &Plume, vie: Option<f32>) {
    let q = flotte(p, vie, 5.0, 4.2).plie(vec2(0.0, -60.0), 0.05 * onde(vie, 4.2, 1.2) + 0.08, 1.0, 1.0);
    let (peau, creme) = ((hex(0xC5EDC0), hex(0x86CBA4)), hex(0xE9F8D4));
    // Les nageoires du fond, puis la queue.
    let r = onde(vie, 2.1, 0.0);
    let f = q.plie(vec2(-30.0, -44.0), -0.3 * r - 0.35, 1.0, 1.0);
    f.forme(&lisse(&[(-44.0, -46.0), (-24.0, -44.0), (-30.0, -20.0), (-46.0, 4.0), (-60.0, 10.0), (-58.0, -14.0)]), hex(0x8FCBA4), hex(0x68AE94));
    let f = q.plie(vec2(52.0, -44.0), 0.2 * r - 0.3, 1.0, 1.0);
    f.forme(&lisse(&[(44.0, -50.0), (62.0, -46.0), (80.0, -28.0), (86.0, -12.0), (68.0, -16.0), (50.0, -30.0)]), hex(0x8FCBA4), hex(0x68AE94));
    q.forme(&lisse(&[(66.0, -58.0), (82.0, -52.0), (94.0, -44.0), (80.0, -42.0), (64.0, -44.0)]), peau.0, peau.1);
    // Le ventre.
    q.forme(&lisse(&[(-60.0, -46.0), (-20.0, -28.0), (30.0, -26.0), (70.0, -44.0), (40.0, -58.0), (-30.0, -60.0)]), hex(0xFFF3CC), hex(0xF0D49A));
    // La tête.
    let h = q.plie(vec2(-56.0, -58.0), 0.05 * onde(vie, 4.2, 2.2), 1.0, 1.0);
    h.forme(&lisse(&[(-50.0, -44.0), (-66.0, -40.0), (-88.0, -42.0), (-101.0, -56.0), (-98.0, -76.0), (-82.0, -88.0), (-64.0, -82.0), (-48.0, -68.0)]), peau.0, peau.1);
    for (x, y, r) in [(-74.0, -80.0, 4.0), (-63.0, -74.0, 3.0), (-60.0, -64.0, 2.4)] {
        h.rond(x, y, r, hex(0x7CC09A));
    }
    let clin = vie.map_or(false, |t| (t / 4.6).fract() > 0.95);
    if clin {
        h.crayon(&courbe(&[(-90.0, -66.0), (-85.0, -62.0), (-80.0, -66.0)]), 3.2);
    } else {
        h.plein(&ellipse(-85.0, -66.0, 5.6, 6.6, 0.0, 14), p.encre, p.encre);
        h.rond(-86.6, -69.0, 2.1, WHITE);
    }
    h.plein(&ellipse(-77.0, -55.0, 5.4, 3.8, 0.0, 12), hex(0xF8B4A8), hex(0xF8B4A8));
    h.crayon(&courbe(&[(-97.0, -54.0), (-91.0, -50.0), (-84.0, -51.0)]), 3.0);
    // La carapace et ses écailles.
    q.forme(&lisse(&[(-64.0, -46.0), (-58.0, -78.0), (-30.0, -106.0), (8.0, -116.0), (44.0, -104.0), (68.0, -76.0), (76.0, -46.0), (6.0, -38.0)]), hex(0xFFCB8A), hex(0xE08C5E));
    for e in [
        &[(-14.0, -104.0), (20.0, -106.0), (32.0, -84.0), (18.0, -64.0), (-14.0, -64.0), (-28.0, -82.0)][..],
        &[(-22.0, -101.0), (-36.0, -82.0), (-50.0, -78.0), (-44.0, -90.0), (-32.0, -98.0)],
        &[(29.0, -103.0), (40.0, -84.0), (58.0, -78.0), (52.0, -90.0), (42.0, -99.0)],
        &[(-34.0, -74.0), (-20.0, -56.0), (-24.0, -50.0), (-54.0, -53.0), (-53.0, -70.0)],
        &[(38.0, -76.0), (24.0, -56.0), (28.0, -49.0), (64.0, -52.0), (61.0, -69.0)],
    ] {
        q.plein(&poly(e), hex(0xF2A268), hex(0xC8704E));
    }
    q.ligne(&courbe(&[(-34.0, -99.0), (-12.0, -110.0), (12.0, -111.0)]), 4.4, voile(0xFFF6DC, 0.85));
    q.trait_de(4.0).forme(&lisse(&[(-68.0, -50.0), (-30.0, -45.0), (6.0, -44.0), (44.0, -45.0), (80.0, -50.0), (76.0, -38.0), (40.0, -32.0), (6.0, -30.0), (-30.0, -32.0), (-62.0, -38.0)]), hex(0xFFE9B0), hex(0xF2C27A));
    // La grande nageoire bat.
    let f = q.plie(vec2(-28.0, -40.0), 0.42 * r, 1.0, 1.0);
    f.forme(&lisse(&[(-42.0, -42.0), (-14.0, -42.0), (-10.0, -20.0), (-16.0, 6.0), (-28.0, 24.0), (-40.0, 6.0), (-46.0, -18.0)]), peau.0, peau.1);
    for (x, y, r) in [(-28.0, -26.0, 4.6), (-32.0, -10.0, 3.8), (-22.0, -12.0, 3.4), (-28.0, 4.0, 3.0)] {
        f.rond(x, y, r, creme);
    }
    let f = q.plie(vec2(46.0, -38.0), -0.25 * r, 1.0, 1.0);
    f.forme(&lisse(&[(36.0, -40.0), (56.0, -40.0), (70.0, -20.0), (72.0, -4.0), (54.0, -10.0), (40.0, -24.0)]), peau.0, peau.1);
    for (x, y) in [(50.0, -28.0), (59.0, -18.0)] {
        f.rond(x, y, 3.4, creme);
    }
}

fn etoile_de_mer(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 2.4, 0.0);
    let q = p.plie(vec2(0.0, -50.0), 0.09 * s, 1.0 + 0.02 * s, 1.0 - 0.02 * s);
    // Cinq bras dodus, qui se dandinent.
    let pts: Vec<(f32, f32)> = (0..15).map(|k| {
        let a = -PI * 0.5 + (k as f32 - 0.5) * TAU / 15.0 + if k % 3 == 2 { 0.0 } else { 0.05 * onde(vie, 1.9, (k / 3) as f32 * 1.7) };
        let r = if k % 3 == 2 { 28.0 } else { 55.0 };
        (r * a.cos(), -50.0 + r * a.sin())
    }).collect();
    let doux: Vec<(f32, f32)> = pts.iter().enumerate().map(|(k, &(x, y))| {
        // Les deux points d'un bout de bras se rapprochent : le bras s'affine.
        if k % 3 == 2 { return (x, y); }
        let (bx, by) = pts[if k % 3 == 0 { k + 1 } else { k - 1 }];
        (x * 0.78 + bx * 0.22, y * 0.78 + by * 0.22)
    }).collect();
    q.forme(&lisse(&doux), hex(0xFFB59E), hex(0xF07C74));
    for k in 0..5 {
        let a = -PI * 0.5 + k as f32 * TAU / 5.0;
        for (r, d) in [(43.0, 3.6), (33.0, 3.0)] {
            q.rond(r * a.cos(), -50.0 + r * a.sin(), d, hex(0xFFE2CC));
        }
    }
    for x in [-15.0, 15.0] {
        q.plein(&ellipse(x, -44.0, 4.6, 3.2, 0.0, 12), hex(0xF9857E), hex(0xF9857E));
    }
    yeux(&q, 0.0, -53.0, 9.0, 4.2, vie, 3.7);
    sourire(&q, 0.0, -44.0, 6.0, 3.0);
}

fn globe(p: &Plume, vie: Option<f32>) {
    // Il se gonfle, tient, et se dégonfle.
    let k = vie.map_or(0.35, |t| {
        let u = (t / 5.0).fract() * 5.0;
        if u < 0.5 { ressort_doux(u / 0.5) } else if u < 2.6 { 1.0 } else { 1.0 - ((u - 2.6) / 1.4).clamp(0.0, 1.0) }
    });
    let q = flotte(p, vie, 5.0, 3.4).plie(vec2(0.0, -62.0), 0.05 * onde(vie, 3.4, 1.0), 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    let (rx, ry) = (42.0 + 9.0 * k, 34.0 + 17.0 * k);
    let n = 0.2 * onde(vie, 0.7, 0.0);
    // La queue, la nageoire du dos.
    let c = q4.plie(vec2(rx - 4.0, -62.0), n, 1.0, 1.0);
    c.forme(&lisse(&[(rx - 6.0, -68.0), (rx + 10.0, -74.0), (rx + 24.0, -84.0), (rx + 22.0, -62.0), (rx + 24.0, -42.0), (rx + 10.0, -52.0), (rx - 6.0, -57.0)]), hex(0xFFD08A), hex(0xF5A45E));
    for y in [-72.0, -62.0, -53.0] {
        c.crayon(&poly(&[(rx + 9.0, y * 0.5 - 31.0), (rx + 17.0, y)]), 2.2);
    }
    // Les piquants.
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU + 0.1;
        let (s, co) = a.sin_cos();
        let (b, l) = (vec2(co * rx, s * ry), 7.0 + 8.0 * k);
        let nrm = vec2(co / rx, s / ry).normalize();
        let tg = vec2(-nrm.y, nrm.x) * 5.4;
        let o = vec2(0.0, -62.0) + b - nrm * 3.0;
        let v = o + nrm * (l + 3.0);
        q.trait_de(3.2).forme(&[o - tg, v, o + tg], hex(0xFFF3D0), hex(0xF6CB84));
    }
    q.forme(&ellipse(0.0, -62.0, rx, ry, 0.0, 40), hex(0xFFE08C), hex(0xFFF3D6));
    q.plein(&lisse(&[(-rx * 0.9, -52.0), (0.0, -46.0), (rx * 0.9, -52.0), (rx * 0.62, -62.0 + ry * 0.72), (0.0, -62.0 + ry * 0.92), (-rx * 0.62, -62.0 + ry * 0.72)]), hex(0xFFFBF0), hex(0xFFF6E8));
    for (x, y, r) in [(-6.0, -0.72, 6.0), (12.0, -0.6, 5.0), (26.0, -0.36, 5.4), (-22.0, -0.62, 4.4), (4.0, -0.46, 3.4)] {
        q.rond(x, -62.0 + ry * y, r, hex(0xF6B45E));
    }
    let f = q4.plie(vec2(20.0, -54.0), 1.6 * n + 0.1, 1.0, 1.0);
    f.forme(&lisse(&[(16.0, -60.0), (32.0, -62.0), (40.0, -52.0), (32.0, -42.0), (17.0, -48.0)]), hex(0xFFD08A), hex(0xF5A45E));
    // De grands yeux, la bouche en rond.
    for x in [-32.0f32, -2.0] {
        q.trait_de(3.2).forme(&ellipse(x, -66.0, 10.5, 11.0, 0.0, 22), hex(0xFFFFFF), hex(0xF3F6FA));
        q.plein(&ellipse(x - 1.6, -65.0, 5.8, 6.6, 0.0, 16), p.encre, p.encre);
        q.rond(x - 3.4, -68.0, 2.2, WHITE);
    }
    q.trait_de(3.0).forme(&ellipse(-19.0, -48.0, 5.4 - 1.6 * k, 4.4 + 0.8 * k, 0.0, 14), hex(0xF58A8A), hex(0xD9626E));
    for x in [-38.0, 6.0] {
        q.plein(&ellipse(x, -51.0, 4.8, 3.2, 0.0, 12), hex(0xF9B49A), hex(0xF9B49A));
    }
}

/// De 0 à 1, avec un petit dépassement.
fn ressort_doux(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.4 * u * u * u + 1.4 * u * u
}

/// Le bord d'une valve : `n` lobes sur un demi-tour, de la gauche à la droite de la charnière.
fn valve(l: f32, h: f32, y: f32, n: f32) -> Vec<Vec2> {
    (0..=60).map(|i| {
        let a = PI * i as f32 / 60.0;
        let r = 0.9 + 0.1 * (a * n).sin().abs().sqrt();
        vec2(-l * r * a.cos(), y - h * r * a.sin())
    }).collect()
}

fn coquillage(p: &Plume, vie: Option<f32>) {
    // Il s'ouvre et se referme un peu.
    let o = 0.9 + 0.14 * onde(vie, 3.6, 0.0);
    let q = p.plie(vec2(0.0, -34.0), 0.0, 1.0, o);
    q.forme(&valve(70.0, 84.0, -34.0, 7.0), hex(0xE6CDF8), hex(0xB99AE0));
    let q3 = q.trait_de(0.0);
    q3.plein(&valve(60.0, 71.0, -34.0, 7.0), hex(0xFFE6EE), hex(0xF7B7CE));
    for k in 1..7 {
        let a = PI * k as f32 / 7.0;
        q.ligne(&poly(&[(-14.0 * a.cos(), -40.0), (-55.0 * a.cos(), -34.0 - 65.0 * a.sin())]), 3.0, hex(0xF2A5C2));
    }
    // Le coussin, la perle.
    p.trait_de(4.0).forme(&ellipse(0.0, -31.0, 64.0, 15.0, 0.0, 36), hex(0xE58BB0), hex(0xF6B3CC));
    if vie.is_some() {
        lueur(p, 0.0, -48.0, 40.0, 36.0, voile(0xFFFFFF, 0.75 + 0.2 * onde(vie, 2.0, 0.0)));
    }
    p.trait_de(4.0).forme(&ellipse(0.0, -45.0, 18.0, 18.0, 0.0, 30), hex(0xFFFFFF), hex(0xDCD6F2));
    p.plein(&ellipse(3.0, -40.0, 11.0, 9.0, 0.0, 20), voile(0xFFD9E6, 0.7), voile(0xCDE6F8, 0.7));
    p.plein(&ellipse(-6.0, -52.0, 5.0, 3.8, -0.5, 14), WHITE, WHITE);
    // La valve du dessous.
    let bas: Vec<Vec2> = valve(72.0, -34.0, -32.0, 7.0).into_iter().chain((1..12).map(|k| { let a = PI * k as f32 / 12.0; vec2(66.0 * a.cos(), -32.0 + 13.0 * a.sin()) })).collect();
    creux(p, &bas, hex(0xE9D3FA), hex(0xAE8CD8));
    for k in 1..7 {
        let a = PI * k as f32 / 7.0;
        p.ligne(&poly(&[(-61.0 * a.cos(), -30.0 + 17.0 * a.sin()), (-59.0 * a.cos(), -31.0 + 28.0 * a.sin())]), 3.0, hex(0x9A78C8));
    }
}

fn hippocampe(p: &Plume, vie: Option<f32>) {
    let q = flotte(p, vie, 6.0, 3.0).plie(vec2(0.0, -100.0), 0.05 * onde(vie, 3.0, 1.0), 1.0, 1.0);
    // La nageoire du dos, qui frémit.
    let d = 4.0 * onde(vie, 0.34, 0.0);
    let f = q.trait_de(4.0);
    f.forme(&lisse(&[(26.0, -120.0), (44.0, -126.0 + d), (52.0, -110.0 - d), (47.0, -94.0 + d), (24.0, -86.0)]), hex(0xFFE9A6), hex(0xF9BE7A));
    for (a, b) in [(-112.0, -118.0), (-104.0, -106.0), (-96.0, -96.0)] {
        f.crayon(&poly(&[(30.0, a), (44.0, b)]), 2.2);
    }
    // La crête.
    for (x, y, a) in [(-10.0f32, -172.0f32, -0.35f32), (2.0, -175.0, 0.0), (14.0, -172.0, 0.4), (23.0, -163.0, 0.85)] {
        f.plie(vec2(x, y), a, 1.0, 1.0).forme(&lisse(&[(x - 6.0, y + 5.0), (x - 3.0, y - 7.0), (x, y - 15.0), (x + 3.0, y - 7.0), (x + 6.0, y + 5.0)]), hex(0xFFE9A6), hex(0xF9BE7A));
    }
    // Le corps, d'une pièce, jusqu'à la queue enroulée.
    let (a, b) = (hex(0xFFC08E), hex(0xF08A6E));
    let e = 4.0 * onde(vie, 3.0, 2.0);
    let corps = courbe(&[(6.0, -150.0), (17.0, -130.0), (17.0, -106.0), (7.0, -84.0), (3.0, -64.0), (9.0, -46.0), (21.0 + e * 0.2, -31.0), (22.0 + e * 0.5, -13.0), (7.0 + e, -1.0), (-12.0 + e, -5.0), (-18.0 + e, -21.0), (-6.0 + e, -31.0), (4.0 + e, -22.0)]);
    let larg = |k: f32| if k < 0.22 { 28.0 + 76.0 * k } else { 7.5 + 37.0 * (1.0 - (k - 0.22) / 0.78).powf(1.5) };
    soude(&q, |q| {
        membre(q, &corps, larg, a, b);
        q.forme(&ellipse(4.0, -150.0, 25.0, 23.0, 0.0, 30), hex(0xFFD0A4), a);
        membre(q, &courbe(&[(-10.0, -146.0), (-28.0, -142.0), (-42.0, -138.0)]), |k| 19.0 - 5.0 * k + 5.0 * (k - 0.75).max(0.0) * 4.0, hex(0xFFC796), hex(0xFFC796));
    });
    // Les anneaux du ventre.
    for (x0, x1, y) in [(0.0, 20.0, -122.0), (-3.0, 20.0, -110.0), (-6.0, 15.0, -98.0), (-9.0, 10.0, -86.0), (-9.0, 7.0, -74.0), (-7.0, 7.0, -62.0), (-3.0, 9.0, -51.0)] {
        q.ligne(&courbe(&[(x0, y - 2.0), ((x0 + x1) * 0.5, y + 3.0), (x1, y - 1.0)]), 3.2, hex(0xFFE3BE));
    }
    let q = q.va(0.0, -4.0);
    let n = q.trait_de(3.2).plie(vec2(16.0, -134.0), 0.3 * onde(vie, 0.4, 0.0), 1.0, 1.0);
    n.forme(&lisse(&[(14.0, -140.0), (28.0, -140.0), (30.0, -128.0), (18.0, -126.0)]), hex(0xFFE9A6), hex(0xF9BE7A));
    let clin = vie.map_or(false, |t| (t / 3.9).fract() > 0.95);
    if clin {
        q.crayon(&courbe(&[(-6.0, -150.0), (0.0, -146.0), (6.0, -150.0)]), 3.2);
    } else {
        q.trait_de(3.0).forme(&ellipse(0.0, -150.0, 9.0, 9.6, 0.0, 20), WHITE, hex(0xF5F3FA));
        q.plein(&ellipse(-1.6, -149.4, 5.2, 6.0, 0.0, 14), p.encre, p.encre);
        q.rond(-3.4, -152.0, 2.0, WHITE);
    }
    q.plein(&ellipse(-3.0, -135.0, 5.0, 3.4, 0.0, 12), hex(0xF58F84), hex(0xF58F84));
}

fn meduse(p: &Plume, vie: Option<f32>) {
    // Elle se serre et s'élance, puis redescend.
    let s = onde(vie, 2.6, 0.0);
    let q = p.va(0.0, 7.0 * onde(vie, 2.6, -1.3));
    if vie.is_some() {
        lueur(&q, 0.0, -112.0, 104.0, 92.0, voile(0xFFE3F4, 0.42 + 0.12 * s));
    }
    // Les filaments, puis les bras froncés.
    for (k, x) in [-38.0f32, -20.0, 20.0, 38.0].into_iter().enumerate() {
        let l = [66.0, 86.0, 82.0, 62.0][k];
        let pts: Vec<(f32, f32)> = (0..7).map(|j| {
            let u = j as f32 / 6.0;
            (x * (1.0 + 0.1 * s) + (2.0 + 9.0 * u) * (u * 6.0 + k as f32 * 1.3 - vie.map_or(0.0, |t| t * 2.4)).sin() * u.sqrt(), -92.0 + l * u)
        }).collect();
        membre(&q.trait_de(3.6), &courbe(&pts), |k| 8.5 - 3.5 * k, hex(0xF4A6D2), hex(0xFFD6EA));
    }
    for x in [-10.0f32, 10.0] {
        let pts: Vec<(f32, f32)> = (0..7).map(|j| {
            let u = j as f32 / 6.0;
            (x + 7.0 * (u * 6.0 - vie.map_or(0.0, |t| t * 2.0)).sin() * u.sqrt(), -92.0 + (70.0 + 0.6 * x) * u)
        }).collect();
        membre(&q.trait_de(4.0), &courbe(&pts), |k| 15.0 - 8.0 * k + 2.0 * (k * 22.0).sin(), hex(0xFFE4F1), hex(0xFFF6FB));
    }
    // L'ombrelle.
    let c = q.plie(vec2(0.0, -92.0), 0.0, 1.0 + 0.06 * s, 1.0 - 0.06 * s);
    c.forme(&lisse(&[(-55.0, -96.0), (-53.0, -126.0), (-34.0, -156.0), (0.0, -168.0), (34.0, -156.0), (53.0, -126.0), (55.0, -96.0), (44.0, -84.0), (32.0, -92.0), (21.0, -82.0), (10.0, -91.0), (0.0, -82.0), (-10.0, -91.0), (-21.0, -82.0), (-32.0, -92.0), (-44.0, -84.0)]), hex(0xFFD9EC), hex(0xE78FC6));
    c.plein(&lisse(&[(-40.0, -124.0), (-28.0, -147.0), (0.0, -157.0), (28.0, -147.0), (40.0, -124.0), (0.0, -136.0)]), voile(0xFFFFFF, 0.5), voile(0xFFFFFF, 0.05));
    for (x, y, r) in [(-24.0, -139.0, 5.0), (0.0, -147.0, 5.6), (24.0, -139.0, 5.0), (-12.0, -130.0, 3.4), (13.0, -131.0, 3.4)] {
        c.rond(x, y, r, voile(0xFFFFFF, 0.8));
    }
    yeux(&c, 0.0, -110.0, 15.0, 5.0, vie, 4.4);
    sourire(&c, 0.0, -103.0, 6.0, 3.0);
    for x in [-26.0, 26.0] {
        c.plein(&ellipse(x, -102.0, 5.4, 3.6, 0.0, 12), hex(0xF77FA8), hex(0xF77FA8));
    }
}

fn corail(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 4.0, 0.0);
    let (a, b) = (hex(0xE96A92), hex(0xFFB1C2));
    // Chaque branche : son pied, son coude, son bout, ses épaisseurs, et où elle naît dans le dégradé.
    type Branche<'a> = (&'a [(f32, f32)], f32, f32, f32);
    let branches: [Branche; 7] = [
        (&[(0.0, -4.0), (0.0, -44.0), (-5.0, -94.0), (0.0, -140.0), (7.0, -186.0)], 34.0, 18.0, 0.0),
        (&[(-4.0, -26.0), (-38.0, -62.0), (-60.0, -104.0), (-64.0, -156.0)], 27.0, 17.0, 0.1),
        (&[(-52.0, -88.0), (-76.0, -98.0), (-86.0, -124.0)], 19.0, 15.0, 0.45),
        (&[(-3.0, -92.0), (-25.0, -118.0), (-31.0, -166.0)], 20.0, 15.0, 0.45),
        (&[(4.0, -22.0), (40.0, -52.0), (60.0, -92.0), (58.0, -146.0)], 27.0, 17.0, 0.1),
        (&[(56.0, -82.0), (79.0, -96.0), (87.0, -128.0)], 19.0, 15.0, 0.45),
        (&[(-1.0, -104.0), (22.0, -126.0), (32.0, -164.0)], 19.0, 15.0, 0.5),
    ];
    let bouge = |pts: &[(f32, f32)]| -> Vec<(f32, f32)> { pts.iter().map(|&(x, y)| (x + 3.0 * s * (y / 190.0) * (y / 190.0), y)).collect() };
    soude(p, |p| {
        for (pts, r, l, k) in branches {
            membre(p, &courbe(&bouge(pts)), |u| r + (l - r) * u, mix(a, b, k), b);
        }
        p.forme(&lisse(&[(-34.0, 1.0), (-28.0, -12.0), (0.0, -20.0), (28.0, -12.0), (34.0, 1.0), (0.0, 4.0)]), a, a);
    });
    for (pts, _, l, _) in branches {
        let v = bouge(pts);
        let ((x0, y0), (x1, y1)) = (v[v.len() - 2], v[v.len() - 1]);
        p.plein(&ellipse(x1, y1 + 1.0, l * 0.3, l * 0.3, 0.0, 12), hex(0xFFF0E6), hex(0xFFE0E0));
        for u in [0.28f32, 0.62] {
            let c = vec2(x0 + (x1 - x0) * u, y0 + (y1 - y0) * u);
            p.rond(c.x + if u < 0.5 { 3.0 } else { -3.0 }, c.y, 2.5, hex(0xFFD9DC));
        }
    }
    for (x, y) in [(-7.0, -30.0), (6.0, -44.0), (-4.0, -62.0), (3.0, -80.0), (-24.0, -44.0), (26.0, -38.0), (10.0, -18.0)] {
        p.rond(x, y, 2.8, hex(0xFFC4CE));
    }
    // Un petit poisson rayé va et vient devant ses branches ; il pivote à chaque bout.
    if let Some(t) = vie {
        let c = -(t * 0.55).cos() * 4.0;
        let sens = if c.abs() < 0.3 { 0.3f32.copysign(c) } else { c.clamp(-1.0, 1.0) };
        let q = p.va(58.0 * (t * 0.55).sin(), -112.0 + 6.0 * (t * 2.3).sin()).plie(Vec2::ZERO, 0.0, sens, 1.0).trait_de(3.4);
        q.forme(&lisse(&[(12.0, 0.0), (27.0, -11.0), (24.0, 0.0), (27.0, 11.0)]), hex(0xFFC46A), hex(0xF79A4E));
        q.forme(&lisse(&[(-20.0, 0.0), (-10.0, -11.0), (6.0, -11.0), (17.0, 0.0), (6.0, 11.0), (-10.0, 11.0)]), hex(0xFFC46A), hex(0xF79A4E));
        q.ligne(&courbe(&[(-3.0, -9.0), (-1.0, 0.0), (-3.0, 9.0)]), 5.0, hex(0xFFFBF2));
        q.ligne(&courbe(&[(10.0, -5.0), (11.0, 0.0), (10.0, 5.0)]), 3.6, hex(0xFFFBF2));
        q.plein(&ellipse(-11.0, -2.0, 2.6, 3.2, 0.0, 10), p.encre, p.encre);
    }
}

fn ancre(p: &Plume, vie: Option<f32>) {
    let q = p.plie(vec2(0.0, -6.0), 0.13 + 0.014 * onde(vie, 3.8, 0.0), 1.0, 1.0);
    let (a, b) = (hex(0xC9D3F0), hex(0x7F8EC2));
    // Le bout du cordage part de l'anneau et flotte.
    let d = |k: f32| 7.0 * onde(vie, 3.2, k);
    let corde = courbe(&[(-13.0, -178.0), (-22.0, -188.0 + d(0.0) * 0.3), (-36.0, -182.0 + d(0.6) * 0.6), (-52.0, -160.0 + d(1.2) * 0.8), (-46.0 + d(1.4) * 0.3, -134.0 + d(1.8)), (-60.0 + d(2.0) * 0.6, -114.0 + d(2.4))]);
    membre(&q.trait_de(3.8), &corde, |_| 9.0, hex(0xF6DCA6), hex(0xE8BE80));
    for w in corde.windows(2).step_by(2) {
        let m = (w[0] + w[1]) * 0.5;
        let n = (w[1] - w[0]).normalize_or_zero();
        q.ligne(&[m - vec2(n.x - n.y, n.y + n.x) * 3.0, m + vec2(n.x - n.y, n.y + n.x) * 3.0], 2.0, hex(0xC99258));
    }
    // L'anneau.
    let mut r = ellipse(0.0, -176.0, 14.0, 14.0, 0.0, 28);
    r.extend_from_within(0..2);
    membre(&q, &r, |_| 9.0, a, a);
    // Le jas, la verge, les bras et leurs pattes : d'une seule pièce.
    soude(&q, |q| {
        membre(q, &courbe(&[(-38.0, -138.0), (0.0, -141.0), (38.0, -138.0)]), |_| 14.0, a, a);
        for x in [-40.0, 40.0] {
            q.forme(&ellipse(x, -138.0, 10.0, 10.0, 0.0, 20), a, a);
        }
        membre(q, &poly(&[(0.0, -156.0), (0.0, -80.0), (0.0, -16.0)]), |k| 15.0 + 5.0 * k, a, b);
        membre(q, &courbe(&[(-57.0, -54.0), (-50.0, -32.0), (-28.0, -13.0), (0.0, -8.0), (28.0, -13.0), (50.0, -32.0), (57.0, -54.0)]), |k| 13.0 + 9.0 * (k * PI).sin(), b, b);
        for s in [-1.0f32, 1.0] {
            q.forme(&poly(&[(s * 66.0, -80.0), (s * 74.0, -44.0), (s * 56.0, -48.0), (s * 38.0, -48.0)]), a, b);
        }
    });
    q.ligne(&poly(&[(-3.0, -124.0), (-3.0, -34.0)]), 4.0, voile(0xFFFFFF, 0.7));
    q.ligne(&courbe(&[(-34.0, -141.0), (0.0, -144.0), (34.0, -141.0)]), 3.0, voile(0xFFFFFF, 0.7));
    // Trois balanes, et une petite algue.
    for (x, y, r) in [(26.0, -16.0, 6.0), (36.0, -24.0, 4.6), (4.0, -60.0, 4.6)] {
        q.trait_de(2.6).forme(&ellipse(x, y, r, r * 0.86, 0.0, 14), hex(0xFFF6EA), hex(0xE4D3DC));
        q.rond(x, y, r * 0.34, hex(0x9A86AC));
    }
    if let Some(t) = vie {
        for k in 0..3 {
            let u = (t * 0.3 + k as f32 / 3.0).fract();
            bulle(p, 34.0 + 6.0 * (u * 7.0 + k as f32).sin(), -90.0 - 90.0 * u, 3.0 + 3.0 * u, (u * PI).sin());
        }
    }
}

fn pieuvre(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.0, 0.0);
    let (a, b) = (hex(0xDCC0FA), hex(0xA77FDC));
    // Un bras se balance autour de sa racine, le bout davantage.
    let bras = |pts: &[(f32, f32)], phase: f32, amp: f32| -> Vec<Vec2> {
        let n = pts.len() as f32 - 1.0;
        courbe(&pts.iter().enumerate().map(|(k, &(x, y))| {
            let u = k as f32 / n;
            (x + amp * u * onde(vie, 2.4, phase + u * 2.0), y + amp * 0.7 * u * onde(vie, 2.9, phase + 1.0 + u * 2.0))
        }).collect::<Vec<_>>())
    };
    let ventouses = |p: &Plume, v: &[Vec2], cote: f32, larg: f32| {
        for k in (v.len() / 3..v.len() - 3).step_by(3) {
            let d = (v[k + 1] - v[k - 1]).normalize_or_zero();
            let r = larg * (1.0 - 0.7 * k as f32 / v.len() as f32);
            let c = v[k] + vec2(-d.y, d.x) * r * 0.34 * cote;
            p.plein(&ellipse(c.x, c.y, r * 0.16 + 0.8, r * 0.16 + 0.8, 0.0, 10), hex(0xFFE3F2), hex(0xFFE3F2));
        }
    };
    let fin = |r: f32| move |k: f32| r * (1.0 - 0.72 * k);
    // Deux bras levés, derrière.
    for (pts, f) in [
        (&[(-36.0f32, -88.0f32), (-74.0, -80.0), (-98.0, -100.0), (-98.0, -130.0), (-82.0, -138.0)][..], 0.0f32),
        (&[(36.0, -88.0), (74.0, -82.0), (100.0, -104.0), (102.0, -136.0), (86.0, -146.0)], 1.8),
    ] {
        let v = bras(pts, f, 9.0);
        membre(p, &v, fin(28.0), hex(0xA680D6), hex(0xC4A3EC));
        ventouses(p, &v, if f > 0.0 { 1.0 } else { -1.0 }, 28.0);
    }
    // Quatre bras sur le sable.
    let devant = [
        bras(&[(-32.0, -82.0), (-60.0, -56.0), (-80.0, -24.0), (-100.0, -10.0), (-113.0, -22.0), (-104.0, -34.0)], 0.6, 4.0),
        bras(&[(32.0, -82.0), (60.0, -56.0), (80.0, -24.0), (100.0, -10.0), (113.0, -22.0), (104.0, -34.0)], 2.2, 4.0),
        bras(&[(-14.0, -74.0), (-26.0, -44.0), (-36.0, -14.0), (-56.0, -5.0), (-68.0, -16.0), (-59.0, -26.0)], 3.1, 3.0),
        bras(&[(14.0, -74.0), (24.0, -44.0), (30.0, -14.0), (48.0, -4.0), (62.0, -14.0), (54.0, -25.0)], 4.4, 3.0),
    ];
    for v in &devant {
        membre(p, v, fin(32.0), b, hex(0xC9A9F0));
    }
    for (k, v) in devant.iter().enumerate() {
        ventouses(p, v, if k % 2 == 0 { -1.0 } else { 1.0 }, 30.0);
    }
    // La tête, qui respire.
    let q = p.plie(vec2(0.0, -76.0), 0.03 * onde(vie, 4.6, 0.0), 1.0 + 0.02 * s, 1.0 - 0.03 * s);
    q.forme(&lisse(&[(0.0, -56.0), (32.0, -62.0), (46.0, -84.0), (50.0, -112.0), (56.0, -140.0), (44.0, -172.0), (0.0, -190.0), (-44.0, -172.0), (-56.0, -140.0), (-50.0, -112.0), (-46.0, -84.0), (-32.0, -62.0)]), a, b);
    q.plein(&ellipse(-22.0, -166.0, 14.0, 8.0, -0.5, 18), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.5));
    for (x, y, r) in [(18.0, -168.0, 7.0), (34.0, -152.0, 5.4), (4.0, -152.0, 4.4), (-40.0, -140.0, 4.6)] {
        q.rond(x, y, r, hex(0xBB95E8));
    }
    // De grands yeux, qui suivent quelque chose.
    let (dx, clin) = (3.0 * onde(vie, 5.2, 0.0), vie.map_or(false, |t| (t / 4.8).fract() > 0.95));
    for x in [-20.0f32, 20.0] {
        if clin {
            q.crayon(&courbe(&[(x - 10.0, -110.0), (x, -104.0), (x + 10.0, -110.0)]), 3.8);
        } else {
            q.trait_de(3.4).forme(&ellipse(x, -110.0, 14.0, 15.5, 0.0, 26), WHITE, hex(0xF1ECFA));
            q.plein(&ellipse(x + dx, -108.0, 8.0, 9.4, 0.0, 18), p.encre, p.encre);
            q.rond(x + dx - 2.4, -112.6, 3.0, WHITE);
            q.rond(x + dx + 2.6, -104.0, 1.6, WHITE);
        }
        q.plein(&ellipse(x * 1.75, -92.0, 6.0, 4.2, 0.0, 14), hex(0xF79AC0), hex(0xF79AC0));
    }
    sourire(&q, 0.0, -88.0, 8.0, 3.4);
}

fn sous_marin(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    if vie.is_some() {
        // Son phare, et le sillage de bulles.
        let (h, b) = (voile(0xFFF8D0, 0.5), voile(0xFFF8D0, 0.0));
        draw_mesh(&Mesh {
            vertices: [(-108.0, -62.0, h), (-108.0, -46.0, h), (-190.0, 0.0, b), (-190.0, -100.0, b)].iter().map(|&(x, y, c)| { let v = p.p(x, y + 4.0 * onde(vie, 3.8, 0.0)); Vertex::new(v.x, v.y, 0.0, 0.0, 0.0, c) }).collect(),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        });
        for k in 0..6 {
            let u = (t * 0.42 + k as f32 / 6.0).fract();
            bulle(p, 126.0 + 34.0 * u, -56.0 - 46.0 * u * u + 10.0 * (k as f32 * 2.1).sin(), 3.0 + 4.0 * des(k, 7), (u * PI).sin());
        }
    }
    let q = flotte(p, vie, 4.0, 3.8).plie(vec2(0.0, -56.0), 0.025 * onde(vie, 3.8, 1.4), 1.0, 1.0);
    let q4 = q.trait_de(4.0);
    // L'hélice, vue de côté.
    let e = if vie.is_some() { (t * 11.0).cos() } else { 0.92 };
    q4.forme(&arrondi(96.0, -62.0, 18.0, 13.0, 4.0), hex(0xE9C68E), hex(0xBF8A58));
    for (s, k) in [(-1.0f32, 0.55 + 0.45 * e), (1.0, 0.55 - 0.45 * e)] {
        let k = k.max(0.25);
        q4.forme(&lisse(&[(114.0, -55.0), (106.0, -55.0 + s * 18.0 * k), (111.0, -55.0 + s * 38.0 * k), (121.0, -55.0 + s * 38.0 * k), (124.0, -55.0 + s * 18.0 * k)]), hex(0xFFE1A0), hex(0xE0A25C));
    }
    q4.forme(&ellipse(116.0, -55.0, 6.5, 6.5, 0.0, 16), hex(0xFFE9B8), hex(0xE5AF68));
    // Le gouvernail, le périscope, le kiosque.
    q4.forme(&lisse(&[(62.0, -92.0), (84.0, -114.0), (102.0, -114.0), (98.0, -70.0), (74.0, -66.0)]), hex(0x8FD8CE), hex(0x54AFB0));
    q4.forme(&lisse(&[(66.0, -30.0), (90.0, -8.0), (104.0, -6.0), (100.0, -42.0), (76.0, -46.0)]), hex(0x8FD8CE), hex(0x54AFB0));
    let r = 0.3 * onde(vie, 6.0, 0.0);
    let k = q.plie(vec2(14.0, -150.0), 0.0, (1.0 - r.abs() * 0.6).copysign(1.0), 1.0);
    membre(&k, &courbe(&[(14.0, -124.0), (14.0, -150.0), (10.0, -168.0), (-6.0, -172.0)]), |_| 12.0, hex(0x8FD8CE), hex(0x8FD8CE));
    k.trait_de(3.6).forme(&ellipse(-9.0, -172.0, 6.0, 9.5, 0.0, 18), hex(0xE2F7FA), hex(0x9AD0E4));
    q.forme(&lisse(&[(-34.0, -96.0), (-28.0, -126.0), (-14.0, -138.0), (26.0, -138.0), (38.0, -126.0), (44.0, -96.0), (4.0, -88.0)]), hex(0xFFC6AE), hex(0xF08A7A));
    q4.forme(&arrondi(-26.0, -143.0, 62.0, 11.0, 5.0), hex(0x8FD8CE), hex(0x54AFB0));
    // La coque : corail dessus, crème dessous.
    let coque = lisse(&[(-108.0, -56.0), (-98.0, -84.0), (-62.0, -104.0), (0.0, -110.0), (56.0, -102.0), (96.0, -72.0), (104.0, -54.0), (92.0, -32.0), (50.0, -10.0), (0.0, -5.0), (-60.0, -9.0), (-98.0, -30.0)]);
    q.forme(&coque, hex(0xFFBFA6), hex(0xF08074));
    q.plein(&lisse(&[(-101.0, -40.0), (-50.0, -34.0), (0.0, -32.0), (54.0, -34.0), (96.0, -42.0), (86.0, -28.0), (50.0, -13.0), (0.0, -8.0), (-60.0, -12.0), (-92.0, -28.0)]), hex(0xFFF8EA), hex(0xF1DCC8));
    q.ligne(&courbe(&[(-102.0, -41.0), (-50.0, -35.0), (0.0, -33.0), (54.0, -35.0), (97.0, -43.0)]), 4.4, hex(0x74C7C0));
    q.ligne(&courbe(&[(-78.0, -92.0), (-40.0, -102.0), (0.0, -104.0)]), 5.0, voile(0xFFFFFF, 0.75));
    for x in [-74.0, -46.0, -18.0, 10.0, 38.0, 64.0f32] {
        q.rond(x, -21.0 - (x / 100.0).powi(2) * 6.0, 2.4, hex(0xC9A894));
    }
    // Le grand hublot de l'avant, où veille un capitaine ; deux petits.
    for (x, r) in [(-56.0f32, 25.0f32), (6.0, 16.0), (50.0, 14.0)] {
        q.forme(&ellipse(x, -66.0, r, r, 0.0, 32), hex(0xFFE9B8), hex(0xE0A862));
        q.trait_de(3.4).forme(&ellipse(x, -66.0, r - 7.0, r - 7.0, 0.0, 28), hex(0xD9F6FA), hex(0x86C8E2));
    }
    canard(&q, vie);
    for (x, r) in [(-56.0f32, 25.0f32), (6.0, 16.0), (50.0, 14.0)] {
        q.ligne(&courbe(&[(x - (r - 7.0) * 0.6, -66.0 + 1.0), (x - (r - 7.0) * 0.5, -66.0 - (r - 7.0) * 0.5), (x - 1.0, -66.0 - (r - 7.0) * 0.66)]), 3.0, voile(0xFFFFFF, 0.85));
    }
    q4.forme(&ellipse(-104.0, -54.0, 7.0, 9.0, 0.0, 18), hex(0xFFFBE0), hex(0xFFD98C));
}

/// Le capitaine du sous-marin : un caneton à casquette, dans le grand hublot.
fn canard(q: &Plume, vie: Option<f32>) {
    let y = 1.5 * onde(vie, 2.2, 0.0);
    let q = q.va(-56.0, -66.0 + y).trait_de(0.0);
    q.plein(&ellipse(0.0, 4.0, 11.0, 10.5, 0.0, 22), hex(0xFFE88E), hex(0xFBC860));
    q.plein(&lisse(&[(-12.0, -2.0), (-9.0, -10.0), (0.0, -13.0), (9.0, -10.0), (12.0, -2.0), (0.0, -4.0)]), hex(0xFFFFFF), hex(0xE6ECF6));
    q.ligne(&courbe(&[(-11.0, -2.0), (0.0, -4.0), (11.0, -2.0)]), 3.0, hex(0x4E6FA8));
    yeux(&q, 0.0, 3.0, 5.2, 1.9, vie, 3.4);
    q.plein(&ellipse(0.0, 8.4, 5.0, 2.8, 0.0, 14), hex(0xFF9F56), hex(0xEE7F48));
}
