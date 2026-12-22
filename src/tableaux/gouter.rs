//! « Le Goûter » : une cuisine, l'après-midi. La surprise : une guirlande se déroule, et des confettis tombent.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "Le Goûter",
    objets: [
        Objet { nom: "Le gâteau", pluriel: false, l: 156.0, h: 186.0, x: 524.0, y: 734.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -66.0), dessin: gateau },
        Objet { nom: "Le chat", pluriel: false, l: 146.0, h: 176.0, x: 304.0, y: 322.0, g: 0.94, pose: Pose::Air, numero: (6.0, -80.0), dessin: chat },
        Objet { nom: "La bouilloire", pluriel: false, l: 136.0, h: 122.0, x: 164.0, y: 461.0, g: 0.86, pose: Pose::Sol, numero: (0.0, -36.0), dessin: bouilloire },
        Objet { nom: "Le grille-pain", pluriel: false, l: 142.0, h: 124.0, x: 322.0, y: 446.0, g: 0.9, pose: Pose::Sol, numero: (-4.0, -38.0), dessin: grille_pain },
        Objet { nom: "Le chocolat chaud", pluriel: false, l: 128.0, h: 146.0, x: 366.0, y: 752.0, g: 0.98, pose: Pose::Sol, numero: (-8.0, -44.0), dessin: chocolat },
        Objet { nom: "Le cactus", pluriel: false, l: 96.0, h: 142.0, x: 594.0, y: 215.0, g: 0.86, pose: Pose::Sol, numero: (0.0, -74.0), dessin: cactus },
        Objet { nom: "Le pain d'épice", pluriel: false, l: 106.0, h: 136.0, x: 496.0, y: 215.0, g: 0.86, pose: Pose::Sol, numero: (0.0, -52.0), dessin: bonhomme },
        Objet { nom: "Le robot pâtissier", pluriel: false, l: 176.0, h: 194.0, x: 522.0, y: 447.0, g: 0.98, pose: Pose::Sol, numero: (52.0, -78.0), dessin: robot },
        Objet { nom: "L'horloge à coucou", pluriel: false, l: 132.0, h: 250.0, x: 92.0, y: 296.0, g: 1.0, pose: Pose::Air, numero: (0.0, -138.0), dessin: coucou },
        Objet { nom: "La cuisinière", pluriel: false, l: 212.0, h: 314.0, x: 118.0, y: 700.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -110.0), dessin: cuisiniere },
    ],
    ordre: [8, 1, 5, 6, 3, 7, 9, 2, 0, 4],
    vide: [(0xEBD0C0, 0x9A7064), (0xEBD0C0, 0x9A7064)],
    encre: 0x5B3A3A,
    ombre: (0x6B3F38, 0.2),
    decor,
    devant,
};

const PASTELS: [u32; 6] = [0xF9A7B0, 0xFFD98A, 0x9ED8C6, 0xA9C8EE, 0xFFBE94, 0xC9B4EA];

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

fn decor(p: &Plume, e: &Etat) {
    let t = e.heure();
    mur(p);
    fenetre(p, t);
    etageres(p);
    meubles(p);
    sol_carrele(p);
    // Le soleil de l'après-midi, en travers de la pièce.
    let (haut, bas) = (voile(0xFFF6CF, 0.34), voile(0xFFF6CF, 0.0));
    draw_mesh(&Mesh {
        vertices: [(212.0, 276.0, haut), (394.0, 276.0, haut), (330.0, 790.0, bas), (20.0, 790.0, bas)].iter().map(|&(x, y, c)| { let v = p.p(x, y); Vertex::new(v.x, v.y, 0.0, 0.0, 0.0, c) }).collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    });
    table(p);
}

fn mur(p: &Plume) {
    degrade(p, 0.0, L, &[(0.0, 0xFFF0DA), (340.0, 0xFCDFCC)]);
    // Un papier peint : des bandes claires, et des cerises.
    for k in 0..12 {
        let x = k as f32 * 56.0 + 4.0;
        p.plein(&poly(&[(x, 0.0), (x + 24.0, 0.0), (x + 24.0, 340.0), (x, 340.0)]), voile(0xFFFFFF, 0.42), voile(0xFFFFFF, 0.26));
        for j in 0..6 {
            let y = 24.0 + j as f32 * 60.0 + if k % 2 == 0 { 0.0 } else { 30.0 };
            let c = hex(0xF7BBAE);
            p.ligne(&courbe(&[(x + 35.0, y + 7.0), (x + 38.0, y - 2.0), (x + 41.0, y - 6.0), (x + 46.0, y + 5.0)]), 1.6, hex(0xBFD9B8));
            p.rond(x + 35.0, y + 9.0, 3.6, c);
            p.rond(x + 46.0, y + 7.0, 3.6, c);
        }
    }
    // La faïence blanche, derrière le plan de travail.
    degrade(p, 0.0, L, &[(338.0, 0xF4E0D2), (700.0, 0xEBCFC0)]);
    for j in 0..5 {
        for i in 0..18 {
            let (x, y) = (i as f32 * 37.0 - 6.0, 344.0 + j as f32 * 37.0);
            let n = des(i * 7 + j * 31, 4);
            let c = if n > 0.86 { 0xD5EDE2 } else if n > 0.72 { 0xFFE3D8 } else { 0xFFFAF1 };
            p.plein(&arrondi(x, y, 34.0, 34.0, 4.0), hex(c), mele(c, 0xF0DCCD, 0.35));
        }
    }
    p.plein(&arrondi(-10.0, 332.0, 668.0, 11.0, 4.0), hex(0xB9E0D1), hex(0x9CCFC0));
}

fn fenetre(p: &Plume, t: f32) {
    lueur(p, 304.0, 170.0, 210.0, 200.0, voile(0xFFFBE4, 0.8));
    p.plein(&arrondi4(188.0, 40.0, 232.0, 226.0, [112.0, 112.0, 4.0, 4.0]), hex(0xFFFEFA), hex(0xF6E8DA));
    p.plein(&arrondi4(202.0, 54.0, 204.0, 206.0, [100.0, 100.0, 2.0, 2.0]), hex(0xA9DDF3), hex(0xE6F7F1));
    // Dehors : deux nuages, des collines, un arbre rond.
    for (x, y, l, k) in [(262.0f32, 124.0f32, 26.0f32, 0.0f32), (350.0, 108.0, 20.0, 2.0)] {
        let x = x + 9.0 * (t * 0.16 + k).sin();
        p.plein(&bosses(x, y, l, l * 0.46, 7, 0.24, 0.5), voile(0xFFFFFF, 0.95), voile(0xF2FBFF, 0.8));
    }
    sol(p, &[(202.0, 206.0), (250.0, 186.0), (310.0, 204.0), (360.0, 184.0), (406.0, 196.0)], 260.0, 0xBFE3B4, 0xA5D3A0);
    sol(p, &[(202.0, 226.0), (270.0, 218.0), (340.0, 228.0), (406.0, 214.0)], 260.0, 0xA3D59C, 0x84BF8C);
    p.plein(&poly(&[(377.0, 200.0), (383.0, 200.0), (384.0, 224.0), (376.0, 224.0)]), hex(0xB58A6C), hex(0xB58A6C));
    p.plein(&bosses(380.0, 184.0, 22.0, 24.0, 8, 0.14, 0.3), hex(0x9BD19A), hex(0x74B386));
    // Les croisillons, un reflet, l'appui.
    p.plein(&poly(&[(300.0, 50.0), (308.0, 50.0), (308.0, 262.0), (300.0, 262.0)]), hex(0xFFFEFA), hex(0xF6E8DA));
    p.plein(&poly(&[(200.0, 150.0), (408.0, 150.0), (408.0, 158.0), (200.0, 158.0)]), hex(0xFFFEFA), hex(0xF1E1D2));
    // Les rideaux, qu'un peu d'air soulève.
    for s in [-1.0f32, 1.0] {
        let x = |v: f32| 304.0 + s * v;
        let d = 3.0 * (t * 0.8 + s).sin();
        p.plein(&lisse(&[(x(128.0), 34.0), (x(58.0), 34.0), (x(66.0), 80.0), (x(88.0 + d * 0.4), 136.0), (x(100.0), 172.0), (x(92.0 + d), 214.0), (x(88.0 + d), 256.0), (x(132.0), 258.0), (x(126.0), 172.0), (x(132.0), 90.0)]), hex(0xFFF0B8), hex(0xF8D387));
        for (a, b) in [(82.0f32, 104.0f32), (104.0, 114.0)] {
            p.ligne(&courbe(&[(x(a), 48.0), (x(a + 8.0), 104.0), (x(b + 4.0), 168.0)]), 3.0, hex(0xF3C878));
            p.ligne(&courbe(&[(x(b + 2.0), 180.0), (x(b - 2.0 + d * 0.6), 216.0), (x(b - 2.0 + d), 250.0)]), 3.0, hex(0xF0C06E));
        }
        p.plein(&arrondi(x(113.0) - 17.0, 166.0, 34.0, 12.0, 6.0), hex(0xF7A5A5), hex(0xE98A90));
    }
    p.ligne(&poly(&[(162.0, 34.0), (446.0, 34.0)]), 8.0, hex(0xD9A273));
    for x in [162.0, 446.0] {
        p.rond(x, 34.0, 9.0, hex(0xE9BB88));
    }
    p.plein(&arrondi(168.0, 270.0, 272.0, 12.0, 6.0), voile(0xB07866, 0.25), voile(0xB07866, 0.0));
    p.plein(&arrondi(166.0, 256.0, 276.0, 18.0, 7.0), hex(0xFFFEFA), hex(0xEEDCCB));
}

/// Deux étagères à droite : la vaisselle en haut, deux places dessous.
fn etageres(p: &Plume) {
    for (y, x) in [(86.0, 470.0), (215.0, 440.0)] {
        for b in [x + 26.0, 622.0] {
            p.plein(&lisse(&[(b - 5.0, y + 6.0), (b + 5.0, y + 6.0), (b + 5.0, y + 34.0), (b, y + 38.0), (b - 5.0, y + 30.0)]), hex(0xC98F64), hex(0xB67A54));
        }
        p.plein(&arrondi(x + 6.0, y + 10.0, L - x, 12.0, 4.0), voile(0xB07866, 0.28), voile(0xB07866, 0.0));
        p.plein(&arrondi(x, y - 1.0, L - x + 20.0, 13.0, 5.0), hex(0xEDC08F), hex(0xCF9A6C));
    }
    // Une pile de bols, une assiette debout, deux pots.
    for (k, c) in [0xA9DCCB, 0xFFD38C, 0xF7AEB2].into_iter().enumerate() {
        let (y, l) = (85.0 - k as f32 * 13.0, 30.0 - 2.0 * k as f32);
        p.plein(&arrondi4(508.0 - l, y - 20.0, 2.0 * l, 20.0, [3.0, 3.0, 17.0, 17.0]), hex(c), mele(c, 0xB9807A, 0.24));
        p.plein(&arrondi(508.0 - l - 2.0, y - 21.0, 2.0 * l + 4.0, 5.0, 2.5), mele(c, 0xFFFFFF, 0.5), mele(c, 0xFFFFFF, 0.5));
    }
    p.rond(566.0, 58.0, 27.0, hex(0xFFFDF6));
    p.rond(566.0, 58.0, 21.0, hex(0xCFE3F5));
    p.rond(566.0, 58.0, 15.0, hex(0xFFFDF6));
    p.plein(&bosses(566.0, 58.0, 9.0, 9.0, 5, 0.4, 0.0), hex(0xF7AEB2), hex(0xF7AEB2));
    p.plein(&arrondi4(604.0, 44.0, 34.0, 42.0, [6.0, 6.0, 9.0, 9.0]), hex(0xC9B8EC), hex(0xAA98D6));
    p.plein(&arrondi(601.0, 38.0, 40.0, 10.0, 4.0), hex(0xE9BB88), hex(0xD39E6E));
    p.plein(&arrondi(609.0, 58.0, 24.0, 14.0, 3.0), hex(0xFFFAF0), hex(0xFFFAF0));
}

fn meubles(p: &Plume) {
    p.plein(&poly(&[(222.0, 456.0), (L, 456.0), (L, 652.0), (222.0, 652.0)]), hex(0xC4E8DA), hex(0x93CDBD));
    p.plein(&poly(&[(222.0, 456.0), (L, 456.0), (L, 470.0), (222.0, 470.0)]), voile(0x4F8C80, 0.4), voile(0x4F8C80, 0.0));
    for (x, l) in [(236.0, 122.0), (370.0, 132.0), (514.0, 128.0)] {
        for (y, h) in [(472.0, 40.0), (522.0, 114.0)] {
            p.plein(&arrondi(x, y + 2.0, l, h, 9.0), hex(0x7DB8AA), hex(0x7DB8AA));
            p.plein(&arrondi(x, y, l, h, 9.0), hex(0xDAF3E9), hex(0xB4DFD1));
            if h > 60.0 {
                p.plein(&arrondi(x + 13.0, y + 13.0, l - 26.0, h - 26.0, 7.0), hex(0xBCE3D6), hex(0xA2D4C5));
            }
        }
        p.plein(&arrondi(x + l * 0.5 - 17.0, 488.0, 34.0, 8.0, 4.0), hex(0xF6CF93), hex(0xD9A265));
        p.rond(x + l - 7.0, 566.0, 5.0, hex(0xE5B273));
    }
    // Un torchon pend à un tiroir.
    p.plein(&poly(&[(280.0, 492.0), (314.0, 492.0), (316.0, 562.0), (278.0, 562.0)]), hex(0xFFFBF2), hex(0xF3E4D8));
    for y in [506.0, 540.0, 548.0] {
        p.ligne(&poly(&[(280.0, y), (314.0, y)]), 4.0, hex(0xF5A3A3));
    }
    p.plein(&arrondi(214.0, 440.0, 460.0, 18.0, 6.0), hex(0xF3CC9C), hex(0xCF9868));
    p.ligne(&poly(&[(222.0, 445.0), (L, 445.0)]), 3.0, voile(0xFFF2D6, 0.8));
    p.plein(&poly(&[(222.0, 640.0), (L, 640.0), (L, 656.0), (222.0, 656.0)]), hex(0x79AFA3), hex(0x5F958C));
}

fn sol_carrele(p: &Plume) {
    degrade(p, 0.0, L, &[(654.0, 0xF7DDBE), (H, 0xFDEBD0)]);
    let q = |x: f32, y: f32| (324.0 + (x - 324.0) * (y - 400.0) / 400.0, y);
    let rangs = [654.0, 676.0, 706.0, 748.0, 806.0];
    for j in 0..4 {
        for i in 0..14 {
            if (i + j) % 2 == 0 {
                let x = (i as f32 - 5.0) * 92.0;
                p.plein(&poly(&[q(x, rangs[j]), q(x + 92.0, rangs[j]), q(x + 92.0, rangs[j + 1]), q(x, rangs[j + 1])]), hex(0xF1BFA0), hex(0xF4C9AA));
            }
        }
    }
    degrade_ombre(p, 654.0, 676.0);
    // Le tapis, et la gamelle du chat.
    p.plein(&ellipse(112.0, 744.0, 150.0, 34.0, 0.0, 40), hex(0xF3A9AE), hex(0xE98F9B));
    p.plein(&ellipse(112.0, 743.0, 136.0, 29.0, 0.0, 40), hex(0xFFF2DE), hex(0xFFE6CC));
    p.plein(&ellipse(112.0, 742.0, 118.0, 23.0, 0.0, 40), hex(0xF9BDB9), hex(0xF3A9AE));
    p.plein(&ellipse(84.0, 783.0, 34.0, 7.0, 0.0, 24), voile(0x6B3F38, 0.18), voile(0x6B3F38, 0.18));
    p.plein(&poly(&[(60.0, 762.0), (108.0, 762.0), (116.0, 784.0), (52.0, 784.0)]), hex(0xB4D3F0), hex(0x8DB2DC));
    p.plein(&ellipse(84.0, 762.0, 24.0, 6.0, 0.0, 24), hex(0xDDECFA), hex(0xDDECFA));
    p.plein(&ellipse(84.0, 763.0, 18.0, 4.0, 0.0, 20), hex(0xB98465), hex(0xB98465));
    p.plein(&lisse(&[(72.0, 774.0), (80.0, 769.0), (90.0, 773.0), (98.0, 769.0), (98.0, 779.0), (90.0, 775.0), (80.0, 779.0)]), hex(0xFFFDF6), hex(0xFFFDF6));
}

fn degrade_ombre(p: &Plume, y0: f32, y1: f32) {
    terrain(&[p.p(222.0, y0), p.p(L, y0)], p.p(0.0, y1).y, voile(0x7A4A40, 0.28), voile(0x7A4A40, 0.0));
}

/// Une table ronde, sa nappe à carreaux.
fn table(p: &Plume) {
    p.plein(&ellipse(452.0, 806.0, 220.0, 26.0, 0.0, 36), voile(0x6B3F38, 0.22), voile(0x6B3F38, 0.22));
    let bord = |a: f32| (452.0 + 208.0 * a.cos(), 736.0 + 40.0 * a.sin());
    let jupe: Vec<(f32, f32)> = (0..=24).map(|k| bord(PI * k as f32 / 24.0)).collect();
    terrain(&jupe.iter().map(|q| p.p(q.0, q.1)).collect::<Vec<_>>(), p.p(0.0, H + 8.0).y, hex(0xFFF8EE), hex(0xF0D9CC));
    // Les carreaux de la nappe : ses fils tombent droit et suivent son bord.
    for k in 1..12 {
        let (x, y) = bord(PI * k as f32 / 12.0);
        p.ligne(&poly(&[(x, y), (x + (x - 452.0) * 0.03, H + 8.0)]), 13.0 * (PI * k as f32 / 12.0).sin() + 2.0, voile(0xF59AA2, 0.5));
    }
    for d in [18.0, 46.0] {
        p.ligne(&jupe.iter().map(|q| vec2(q.0, q.1 + d)).collect::<Vec<_>>(), 12.0, voile(0xF59AA2, 0.42));
    }
    p.plein(&ellipse(452.0, 736.0, 208.0, 40.0, 0.0, 48), hex(0xFFF3E6), hex(0xFFFDF7));
    let q = p.trait_de(0.0);
    for (rx, ry, c, e) in [(196.0, 35.5, 0xF7B0B4, 5.0), (184.0, 32.0, 0xFAD0CF, 2.5)] {
        let mut v = ellipse(452.0, 735.0, rx, ry, 0.0, 48);
        v.push(v[0]);
        q.ligne(&v, e, hex(c));
    }
}

fn devant(p: &Plume, e: &Etat) {
    let t = e.heure();
    // La poussière dorée, dans le soleil.
    for k in 0..16u32 {
        let u = (des(k, 3) + t * 0.012 * (1.0 + des(k, 5))).fract();
        let y = 290.0 + 460.0 * u;
        let x = 300.0 - 150.0 * u + 150.0 * (des(k, 4) - 0.5) + 8.0 * (t * 0.5 + k as f32).sin();
        p.rond(x, y, 1.4 + 1.4 * des(k, 6), voile(0xFFF6C4, 0.75 * (u * PI).sin()));
    }
    let fini = e.surprise();
    if fini <= 0.0 {
        return;
    }
    // La guirlande se déroule de gauche à droite.
    let fil = |k: f32| {
        let u = (k * 2.0).fract();
        vec2(-6.0 + 660.0 * k, 6.0 + 4.0 * 44.0 * u * (1.0 - u) + 1.5 * (t * 0.9 + k * 9.0).sin())
    };
    let n = 48;
    let pts: Vec<Vec2> = (0..=n).map(|i| i as f32 / n as f32).filter(|&k| k <= fini).map(fil).collect();
    p.ligne(&pts, 3.0, hex(0xFFFDF6));
    for k in 0..18 {
        let u = (k as f32 + 0.5) / 18.0;
        let s = ((fini - u) * 9.0).clamp(0.0, 1.0);
        if s > 0.0 {
            let a = fil(u);
            let q = p.plie(a, 0.16 * (t * 1.7 + k as f32 * 0.8).sin(), 1.0, s).trait_de(3.6);
            let c = PASTELS[k % 6];
            q.forme(&poly(&[(a.x - 14.0, a.y), (a.x + 14.0, a.y), (a.x + 7.5, a.y + 17.0), (a.x, a.y + 34.0), (a.x - 7.5, a.y + 17.0)]), mele(c, 0xFFFFFF, 0.25), hex(c));
            q.rond(a.x, a.y + 11.0, 3.6, voile(0xFFFFFF, 0.85));
        }
    }
    for k in 0..54u32 {
        let v = 46.0 + 40.0 * des(k, 41);
        let y = (des(k, 42) * 860.0 + t * v) % 860.0 - 30.0;
        let x = des(k, 43) * L + 16.0 * (t * 1.3 + k as f32).sin();
        let q = p.plie(vec2(x, y), t * (1.0 + 2.0 * des(k, 44)) + k as f32, 1.0, 0.35 + 0.65 * (t * 3.1 + k as f32).sin().abs());
        let c = voile(PASTELS[k as usize % 6], fini);
        q.plein(&arrondi(x - 5.0, y - 3.5, 10.0, 7.0, 1.6), c, c);
    }
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

/// Une volute de vapeur, qui monte et s'efface.
fn vapeur(p: &Plume, x: f32, y: f32, h: f32, t: f32, phase: f32) {
    for k in 0..3 {
        let u = (t * 0.32 + phase + k as f32 / 3.0).fract();
        let a = (u * PI).sin();
        let (cx, cy, r) = (x + 9.0 * (u * 5.0 + phase * 7.0 + k as f32 * 2.0).sin() * u, y - h * u, 5.0 + 10.0 * u);
        p.plein(&bosses(cx, cy, r * 1.15, r, 5, 0.2, 0.4), voile(0xFFFFFF, 0.72 * a), voile(0xF6EEF2, 0.5 * a));
    }
}

fn gateau(p: &Plume, vie: Option<f32>) {
    let t = vie.unwrap_or(0.0);
    let p4 = p.trait_de(4.0);
    // Le présentoir.
    p4.forme(&lisse(&[(-34.0, 0.0), (-26.0, -8.0), (-9.0, -14.0), (-8.0, -26.0), (8.0, -26.0), (9.0, -14.0), (26.0, -8.0), (34.0, 0.0), (0.0, 3.0)]), hex(0xFFFDF8), hex(0xD5E4EC));
    p4.forme(&arrondi(-76.0, -36.0, 152.0, 12.0, 6.0), hex(0xFFFDF8), hex(0xCFE0EA));
    // Un tour, puis l'autre, posés dessus : la génoise, la crème, le glaçage qui coule.
    let s = 0.012 * onde(vie, 1.9, 0.0);
    let q = p.plie(vec2(0.0, -36.0), 0.0, 1.0 - s, 1.0 + s);
    for (l, y, h, a, b, c, d) in [(60.0f32, -36.0f32, 50.0f32, 0xFFE2AEu32, 0xF0BC80u32, 0xFFB4C0u32, 0xF78FA4u32), (38.0, -84.0, 40.0, 0xFFF0D2, 0xF6CF9C, 0xFFFBF4, 0xF6E2DC)] {
        q.forme(&arrondi4(-l, y - h, 2.0 * l, h, [10.0, 10.0, 6.0, 6.0]), hex(a), hex(b));
        q.ligne(&poly(&[(-l + 5.0, y - h * 0.36), (l - 5.0, y - h * 0.36)]), 7.0, hex(0xFFF9EE));
        q.ligne(&poly(&[(-l + 5.0, y - h * 0.36 + 5.0), (l - 5.0, y - h * 0.36 + 5.0)]), 3.0, hex(0xF28A98));
        // Les coulures, plus ou moins longues.
        let n = if l > 50.0 { 6 } else { 4 };
        let mut g = vec![(-l - 2.0, y - h + 8.0), (-l + 6.0, y - h - 6.0), (0.0, y - h - 8.0), (l - 6.0, y - h - 6.0), (l + 2.0, y - h + 8.0)];
        for k in 0..n {
            let x = l - (2.0 * k as f32 + 1.0) * l / n as f32;
            let long = [17.0, 24.0, 15.0, 21.0, 26.0, 16.0][k];
            g.push((x + l / n as f32 * 0.5, y - h + long));
            g.push((x - l / n as f32 * 0.6, y - h + 9.0));
        }
        g.pop();
        creux(&q.trait_de(3.6), &lisse(&g), hex(c), hex(d));
        q.ligne(&courbe(&[(-l + 12.0, y - h + 1.0), (-l * 0.4, y - h - 2.0), (0.0, y - h - 2.0)]), 4.0, voile(0xFFFFFF, 0.75));
    }
    // Des perles de sucre.
    for (k, x) in [-44.0f32, -20.0, 6.0, 30.0, 48.0].into_iter().enumerate() {
        q.rond(x, -78.0 + 3.0 * (k % 2) as f32, 2.6, hex([0xFFE08A, 0xFFFFFF, 0xA9DCCB][k % 3]));
    }
    // Trois fraises autour du tour du haut.
    for (x, r) in [(-50.0f32, 0.9f32), (50.0, 0.9)] {
        fraise(&q.va(x, -87.0).echelle(r), 0.0);
    }
    // Trois bougies.
    for (k, x) in [-20.0f32, 0.0, 20.0].into_iter().enumerate() {
        let (h, c) = ([20.0, 27.0, 20.0][k], [0xA9D3F0, 0xFFD98A, 0xBFE5CF][k]);
        q.trait_de(3.2).tige(&poly(&[(x, -128.0), (x, -130.0 - h)]), 4.4, hex(c));
        let y = -136.0 - h;
        if vie.is_some() {
            lueur(&q, x, y - 8.0, 22.0, 24.0, voile(0xFFE9A0, 0.6 + 0.2 * (t * 9.0 + k as f32).sin()));
        }
        let d = 2.0 * (t * 6.0 + k as f32 * 1.7).sin() * vie.map_or(0.0, |_| 1.0);
        q.trait_de(3.0).forme(&lisse(&[(x, y + 3.0), (x + 5.4, y - 4.0), (x + 2.6, y - 12.0), (x + d, y - 19.0), (x - 2.6, y - 12.0), (x - 5.4, y - 4.0)]), hex(0xFFE88C), hex(0xFF9F56));
        q.plein(&ellipse(x, y - 3.0, 2.4, 4.2, 0.0, 10), hex(0xFFFBE0), hex(0xFFFBE0));
    }
}

fn fraise(p: &Plume, a: f32) {
    let q = p.plie(vec2(0.0, 0.0), a, 1.0, 1.0).trait_de(3.4);
    q.forme(&lisse(&[(0.0, 2.0), (11.0, -8.0), (12.0, -19.0), (0.0, -23.0), (-12.0, -19.0), (-11.0, -8.0)]), hex(0xFF8C8C), hex(0xE55468));
    for (x, y) in [(-5.0, -14.0), (4.0, -13.0), (0.0, -6.0)] {
        q.plein(&ellipse(x, y, 1.2, 1.8, 0.0, 8), hex(0xFFE9A8), hex(0xFFE9A8));
    }
    q.plein(&etoile(0.0, -22.0, 11.0, 0.45, 5, 0.3), q.encre, q.encre);
    q.plein(&etoile(0.0, -22.0, 7.6, 0.45, 5, 0.3), hex(0xA9D98C), hex(0x74B874));
}

fn chat(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.8, 0.0);
    // La queue pend devant l'appui, et balance.
    let b = 12.0 * onde(vie, 2.9, 0.0);
    let queue = courbe(&[(44.0, -72.0), (62.0, -58.0), (62.0 + b * 0.2, -38.0), (54.0 + b * 0.7, -20.0), (62.0 + b, -6.0)]);
    membre(p, &queue, |k| 19.0 - 3.0 * k, hex(0x8E86AC), hex(0x7A7098));
    let n = queue.len();
    membre(&p.trait_de(0.0), &queue[n - 6..], |_| 11.5, hex(0xFFF9F0), hex(0xFFFDF8));
    // Le corps, en miche.
    let c = p.plie(vec2(0.0, -62.0), 0.0, 1.0 - 0.008 * s, 1.0 + 0.03 * s);
    c.forme(&lisse(&[(-58.0, -64.0), (-62.0, -84.0), (-46.0, -112.0), (-10.0, -122.0), (34.0, -118.0), (60.0, -96.0), (64.0, -74.0), (56.0, -62.0), (0.0, -60.0)]), hex(0xA79FC4), hex(0x7D74A0));
    for (x, y) in [(14.0, -118.0), (30.0, -115.0), (45.0, -107.0)] {
        c.ligne(&courbe(&[(x, y), (x + 3.0, y + 10.0), (x + 1.0, y + 19.0)]), 5.0, hex(0x6F6692));
    }
    c.plein(&lisse(&[(-52.0, -64.0), (-52.0, -84.0), (-30.0, -94.0), (-6.0, -84.0), (-4.0, -64.0)]), hex(0xFFFBF4), hex(0xF1E4E4));
    for x in [-40.0, -16.0] {
        c.trait_de(3.6).forme(&lisse(&[(x - 11.0, -60.0), (x - 11.0, -69.0), (x, -75.0), (x + 11.0, -69.0), (x + 11.0, -60.0), (x, -58.0)]), hex(0xFFFDF8), hex(0xEFE2E4));
    }
    // La tête.
    let q = c.plie(vec2(-28.0, -92.0), 0.05 * onde(vie, 4.6, 1.0), 1.0, 1.0).va(-28.0, -118.0);
    let (og, od) = (geste(vie, 4.1, 0.28, 0.0), geste(vie, 5.7, 0.28, 2.4));
    for (sx, o) in [(-1.0f32, og), (1.0, od)] {
        let e = q.plie(vec2(sx * 22.0, -14.0), sx * 0.25 * o, 1.0, 1.0);
        e.forme(&lisse(&[(sx * 6.0, -20.0), (sx * 16.0, -32.0), (sx * 29.0, -45.0), (sx * 35.0, -28.0), (sx * 35.0, -6.0), (sx * 20.0, -8.0)]), hex(0x8E86AC), hex(0xA79FC4));
        e.plein(&lisse(&[(sx * 16.0, -20.0), (sx * 21.0, -28.0), (sx * 27.0, -35.0), (sx * 29.0, -24.0), (sx * 28.0, -12.0)]), hex(0xF9B9C0), hex(0xF9B9C0));
    }
    q.forme(&lisse(&[(0.0, 26.0), (24.0, 21.0), (39.0, 3.0), (34.0, -16.0), (16.0, -27.0), (0.0, -28.0), (-16.0, -27.0), (-34.0, -16.0), (-39.0, 3.0), (-24.0, 21.0)]), hex(0xB5ADD0), hex(0x8C83AE));
    q.plein(&lisse(&[(0.0, 23.0), (20.0, 18.0), (22.0, 6.0), (6.0, 0.0), (0.0, -14.0), (-6.0, 0.0), (-22.0, 6.0), (-20.0, 18.0)]), hex(0xFFFDF8), hex(0xF6EAEA));
    for x in [-9.0f32, 0.0, 9.0] {
        q.ligne(&poly(&[(x * 1.1, -25.0 + x.abs() * 0.15), (x, -16.0)]), 4.0, hex(0x6F6692));
    }
    // Il somnole : les yeux s'ouvrent un instant.
    if vie.map_or(true, |t| (t / 5.2).fract() > 0.42) {
        yeux(&q, 0.0, -1.0, 17.0, 5.4, None, 1.0);
    } else {
        for x in [-17.0, 17.0] {
            q.crayon(&courbe(&[(x - 7.0, -2.0), (x, 3.5), (x + 7.0, -2.0)]), 3.6);
        }
    }
    q.plein(&lisse(&[(-4.6, 5.0), (0.0, 9.6), (4.6, 5.0), (0.0, 3.6)]), hex(0xF28A9A), hex(0xF28A9A));
    q.crayon(&courbe(&[(-8.0, 13.0), (-3.5, 15.0), (0.0, 10.0), (3.5, 15.0), (8.0, 13.0)]), 2.6);
    for sx in [-1.0f32, 1.0] {
        q.plein(&ellipse(sx * 27.0, 9.0, 5.0, 3.4, 0.0, 12), hex(0xF9B9C0), hex(0xF9B9C0));
        for d in [0.0, 6.0] {
            q.crayon(&poly(&[(sx * 32.0, 7.0 + d), (sx * 47.0, 4.0 + d * 1.6)]), 1.8);
        }
    }
}

fn bouilloire(p: &Plume, vie: Option<f32>) {
    let q = p.plie(Vec2::ZERO, 0.012 * onde(vie, 0.16, 0.0) * (0.4 + 0.6 * onde(vie, 3.0, 0.0).abs()), 1.0, 1.0);
    if let Some(t) = vie {
        vapeur(p, 70.0, -76.0, 66.0, t * 1.3, 0.2);
    }
    // L'anse, le bec.
    membre(&q, &courbe(&[(-36.0, -58.0), (-38.0, -98.0), (0.0, -115.0), (38.0, -98.0), (36.0, -58.0)]), |_| 13.0, hex(0xB5776A), hex(0xB5776A));
    q.forme(&lisse(&[(36.0, -22.0), (50.0, -34.0), (58.0, -58.0), (68.0, -72.0), (58.0, -76.0), (46.0, -66.0), (36.0, -52.0)]), hex(0xFFE59C), hex(0xF0B455));
    q.forme(&lisse(&[(-40.0, -1.0), (-54.0, -14.0), (-52.0, -40.0), (-32.0, -66.0), (0.0, -73.0), (32.0, -66.0), (52.0, -40.0), (54.0, -14.0), (40.0, -1.0), (0.0, 0.0)]), hex(0xFFE9A8), hex(0xEFAE50));
    q.ligne(&courbe(&[(-42.0, -28.0), (-36.0, -46.0), (-22.0, -58.0)]), 7.0, voile(0xFFFDF0, 0.8));
    // Des pois blancs.
    for (x, y, r) in [(-14.0, -34.0, 5.0), (10.0, -46.0, 5.0), (14.0, -20.0, 5.0), (-32.0, -14.0, 4.6), (36.0, -36.0, 4.6), (-10.0, -10.0, 4.6)] {
        q.rond(x, y, r, voile(0xFFFDF4, 0.95));
    }
    let l = q.va(0.0, -4.0 * geste(vie, 1.1, 0.35, 0.0));
    l.trait_de(4.0).forme(&lisse(&[(-24.0, -68.0), (-14.0, -79.0), (0.0, -82.0), (14.0, -79.0), (24.0, -68.0), (0.0, -65.0)]), hex(0xFFE9A8), hex(0xF2BC62));
    l.trait_de(3.6).forme(&ellipse(0.0, -86.0, 6.5, 6.5, 0.0, 16), hex(0xF59A92), hex(0xDD6E72));
}

fn grille_pain(p: &Plume, vie: Option<f32>) {
    // Les tartines descendent, puis sautent.
    let saut = vie.map_or(0.0, |t| {
        let u = (t / 4.4).fract() * 4.4;
        if u < 0.9 {
            16.0 * (u / 0.9 * PI).sin().max(0.0) + 2.0 * (1.0 - u / 0.9)
        } else if u > 2.4 {
            -26.0 * ((u - 2.4) / 0.5).clamp(0.0, 1.0)
        } else {
            0.0
        }
    });
    let p4 = p.trait_de(4.0);
    for (x, a, d) in [(-25.0f32, -0.06f32, 1.0f32), (25.0, 0.07, 0.82)] {
        let y = -58.0 - saut * d;
        let q = p4.plie(vec2(x, y), a, 0.8, 0.92);
        q.forme(&lisse(&[(x - 23.0, y), (x - 23.0, y - 32.0), (x - 29.0, y - 44.0), (x - 20.0, y - 57.0), (x, y - 60.0), (x + 20.0, y - 57.0), (x + 29.0, y - 44.0), (x + 23.0, y - 32.0), (x + 23.0, y)]), hex(0xE8AC68), hex(0xD38D4E));
        q.plein(&lisse(&[(x - 17.0, y), (x - 17.0, y - 32.0), (x - 21.0, y - 43.0), (x - 14.0, y - 51.0), (x, y - 53.0), (x + 14.0, y - 51.0), (x + 21.0, y - 43.0), (x + 17.0, y - 32.0), (x + 17.0, y)]), hex(0xFFE9BC), hex(0xFBD595));
        q.rond(x - 6.0, y - 38.0, 2.0, hex(0xEFC17E));
        q.rond(x + 7.0, y - 30.0, 1.8, hex(0xEFC17E));
    }
    // Le levier.
    let l = 14.0 * vie.map_or(0.0, |_| 1.0 - ((saut + 26.0) / 26.0).clamp(0.0, 1.0));
    p4.forme(&arrondi(58.0, -50.0 + l, 16.0, 10.0, 4.0), hex(0x6B6480), hex(0x4E4864));
    for x in [-38.0f32, 38.0] {
        p4.forme(&arrondi(x - 11.0, -8.0, 22.0, 9.0, 3.0), hex(0x6B6480), hex(0x4E4864));
    }
    p.forme(&arrondi4(-62.0, -76.0, 124.0, 72.0, [30.0, 30.0, 11.0, 11.0]), hex(0xBFE6F2), hex(0x7DBBD6));
    p.plein(&arrondi(-44.0, -74.0, 88.0, 7.0, 3.5), hex(0x5C7F96), hex(0x5C7F96));
    p.ligne(&courbe(&[(-52.0, -34.0), (-51.0, -50.0), (-42.0, -62.0)]), 6.0, voile(0xFFFFFF, 0.8));
    p.plein(&arrondi(-58.0, -20.0, 116.0, 12.0, 6.0), hex(0xEAF6FA), hex(0xC4DEEA));
    p.crayon(&poly(&[(-58.0, -21.0), (58.0, -21.0)]), 2.6);
    p.trait_de(3.4).forme(&ellipse(36.0, -40.0, 8.5, 8.5, 0.0, 18), hex(0xFFF6E6), hex(0xF4D3A8));
    p.plie(vec2(36.0, -40.0), 0.8 + 0.5 * onde(vie, 4.4, 0.0), 1.0, 1.0).crayon(&poly(&[(36.0, -40.0), (36.0, -45.5)]), 2.6);
    let rouge = vie.map_or(0.6, |_| if saut < -1.0 { 1.0 } else { 0.35 });
    p.rond(12.0, -40.0, 4.0, mele(0xD98A80, 0xFF8A5C, rouge));
}

fn chocolat(p: &Plume, vie: Option<f32>) {
    let p4 = p.trait_de(4.0);
    if let Some(t) = vie {
        vapeur(p, -26.0, -112.0, 62.0, t, 0.0);
        vapeur(p, 14.0, -116.0, 66.0, t * 0.9, 0.45);
    }
    // La soucoupe.
    p4.forme(&ellipse(-4.0, -6.0, 60.0, 9.5, 0.0, 32), hex(0xFFFDF8), hex(0xE3D8EC));
    // Le bâton de cannelle, la chantilly en tourbillon.
    p4.tige(&poly(&[(20.0, -80.0), (42.0, -130.0)]), 8.0, hex(0xC8835A));
    p.ligne(&poly(&[(22.0, -84.0), (41.0, -127.0)]), 2.4, hex(0x9A5C42));
    let s = 0.02 * onde(vie, 2.6, 0.0);
    let c = p.plie(vec2(-6.0, -82.0), s, 1.0, 1.0 + s);
    c.forme(&bosses(-6.0, -88.0, 42.0, 18.0, 8, 0.1, 0.3), hex(0xFFFEFA), hex(0xF4E4E0));
    c.forme(&bosses(-8.0, -103.0, 28.0, 14.0, 7, 0.1, 0.8), hex(0xFFFEFA), hex(0xF4E4E0));
    c.forme(&lisse(&[(-22.0, -110.0), (-14.0, -122.0), (-4.0, -131.0), (-3.0, -122.0), (6.0, -112.0), (-8.0, -106.0)]), hex(0xFFFEFA), hex(0xF6E8E4));
    for (x, y) in [(-24.0, -92.0), (-10.0, -100.0), (6.0, -94.0), (16.0, -86.0), (-34.0, -84.0), (-6.0, -114.0)] {
        c.plein(&ellipse(x, y, 2.4, 1.6, 0.4, 8), hex(0xB87850), hex(0xB87850));
    }
    // Deux guimauves.
    let g = 2.0 * onde(vie, 2.2, 1.0);
    for (x, a, col) in [(-34.0f32, -0.3f32, 0xFFC9D2u32), (10.0, 0.25, 0xD3E7F8)] {
        c.plie(vec2(x, -86.0 + g), a, 1.0, 1.0).trait_de(3.4).forme(&arrondi(x - 9.0, -95.0 + g, 18.0, 16.0, 5.0), mele(col, 0xFFFFFF, 0.5), hex(col));
    }
    // La tasse et son anse.
    membre(p, &courbe(&[(30.0, -66.0), (56.0, -66.0), (62.0, -46.0), (50.0, -28.0), (24.0, -26.0)]), |_| 14.0, hex(0xD0BEF2), hex(0xB49EE0));
    p.forme(&lisse(&[(-50.0, -84.0), (-50.0, -50.0), (-42.0, -20.0), (-28.0, -7.0), (18.0, -7.0), (32.0, -20.0), (40.0, -50.0), (40.0, -84.0), (-5.0, -80.0)]), hex(0xD9C9F6), hex(0xA68FD8));
    p.ligne(&poly(&[(-42.0, -76.0), (32.0, -76.0)]), 4.0, voile(0xFFFFFF, 0.6));
    p.ligne(&courbe(&[(-41.0, -64.0), (-38.0, -42.0), (-32.0, -26.0)]), 6.0, voile(0xFFFFFF, 0.6));
    // Un cœur.
    let b = 1.0 + 0.1 * onde(vie, 1.2, 0.0);
    let q = p.plie(vec2(-4.0, -42.0), 0.0, b, b);
    q.plein(&lisse(&[(-4.0, -28.0), (-17.0, -41.0), (-18.0, -51.0), (-11.0, -56.0), (-4.0, -50.0), (3.0, -56.0), (10.0, -51.0), (9.0, -41.0)]), hex(0xFFF9F4), hex(0xFFE2E6));
}

fn cactus(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 2.8, 0.0);
    let q = p.plie(vec2(0.0, -46.0), 0.035 * s, 1.0, 1.0);
    let v = |p: &Plume, pts: &[(f32, f32)], l: f32| membre(p, &courbe(pts), |k| l * (1.0 - 0.1 * k), hex(0x74BC94), hex(0xA6DCAE));
    // Les deux bras, puis le tronc.
    let (g, d) = (q.plie(vec2(-14.0, -72.0), 0.06 * onde(vie, 2.8, 0.7), 1.0, 1.0), q.plie(vec2(14.0, -84.0), 0.06 * onde(vie, 2.8, 1.4), 1.0, 1.0));
    v(&g, &[(-8.0, -66.0), (-24.0, -68.0), (-34.0, -78.0), (-35.0, -98.0)], 19.0);
    v(&d, &[(8.0, -78.0), (24.0, -80.0), (34.0, -90.0), (35.0, -108.0)], 19.0);
    v(&q, &[(0.0, -40.0), (0.0, -70.0), (0.0, -96.0), (0.0, -116.0)], 38.0);
    for (x, h) in [(-9.0, 58.0), (1.0, 68.0), (10.0, 56.0f32)] {
        q.ligne(&courbe(&[(x, -50.0), (x * 1.05, -50.0 - h * 0.5), (x * 0.8, -50.0 - h)]), 2.6, hex(0x64AC86));
    }
    for (x, y) in [(-13.0, -64.0), (-4.0, -76.0), (6.0, -62.0), (14.0, -84.0), (-13.0, -96.0), (5.0, -102.0), (-34.0, -92.0), (35.0, -100.0), (-28.0, -76.0), (27.0, -86.0)] {
        for a in [-0.7f32, 0.7] {
            q.ligne(&poly(&[(x - 3.4 * a.cos(), y - 3.4 * a.sin()), (x + 3.4 * a.cos(), y + 3.4 * a.sin())]), 1.8, hex(0xF6FBE8));
        }
    }
    // Sa fleur s'ouvre et se referme.
    let o = 0.86 + 0.24 * onde(vie, 4.2, 0.0);
    let f = q.plie(vec2(0.0, -132.0), 0.1 * s, o, 1.0).trait_de(3.2);
    for (a, l) in [(-0.95f32, 17.0f32), (0.95, 17.0), (-0.45, 20.0), (0.45, 20.0), (0.0, 22.0)] {
        f.plie(vec2(0.0, -126.0), a, 1.0, 1.0).forme(&lisse(&[(0.0, -124.0), (6.0, -126.0 - l * 0.45), (0.0, -126.0 - l), (-6.0, -126.0 - l * 0.45)]), hex(0xFFC4CE), hex(0xF5849C));
    }
    f.plein(&ellipse(0.0, -130.0, 5.0, 4.0, 0.0, 12), hex(0xFFE08A), hex(0xFFE08A));
    // Le pot.
    p.forme(&poly(&[(-31.0, -38.0), (31.0, -38.0), (24.0, 0.0), (-24.0, 0.0)]), hex(0xF6A981), hex(0xDB7E60));
    p.ligne(&poly(&[(-23.0, -22.0), (-15.0, -13.0), (-7.5, -22.0), (0.0, -13.0), (7.5, -22.0), (15.0, -13.0), (23.0, -22.0)]), 4.0, hex(0xFFE8CC));
    p.forme(&arrondi(-37.0, -50.0, 74.0, 16.0, 5.0), hex(0xFFBE96), hex(0xE58C6A));
}

fn bonhomme(p: &Plume, vie: Option<f32>) {
    // Il danse d'un pied sur l'autre, et salue.
    let s = onde(vie, 1.5, 0.0);
    let q = p.plie(Vec2::ZERO, 0.07 * s, 1.0, 1.0);
    let salut = 0.35 * onde(vie, 0.75, 0.0) * vie.map_or(0.0, |t| ((t * 0.8).sin() * 2.0).clamp(0.0, 1.0));
    let (a, b) = (hex(0xE0A066), hex(0xC27C4A));
    soude(&q, |q| {
        let bras = q.plie(vec2(16.0, -76.0), salut, 1.0, 1.0);
        membre(q, &courbe(&[(-8.0, -74.0), (-28.0, -72.0), (-42.0, -62.0)]), |_| 21.0, a, a);
        membre(&bras, &courbe(&[(8.0, -74.0), (28.0, -80.0), (41.0, -94.0)]), |_| 21.0, a, a);
        membre(q, &courbe(&[(-7.0, -42.0), (-14.0, -26.0), (-20.0, -12.0)]), |_| 23.0, b, b);
        membre(q, &courbe(&[(7.0, -42.0), (14.0, -26.0), (20.0, -12.0)]), |_| 23.0, b, b);
        q.forme(&lisse(&[(-19.0, -82.0), (-20.0, -56.0), (-18.0, -34.0), (0.0, -30.0), (18.0, -34.0), (20.0, -56.0), (19.0, -82.0), (0.0, -88.0)]), a, b);
        q.forme(&ellipse(0.0, -106.0, 28.0, 26.0, 0.0, 30), hex(0xEBB27A), a);
    });
    // Le glaçage : des vagues aux poignets et aux chevilles, un nœud, deux boutons.
    let bras = q.plie(vec2(16.0, -76.0), salut, 1.0, 1.0);
    let blanc = hex(0xFFFBF2);
    q.ligne(&courbe(&[(-40.0, -73.0), (-36.0, -69.0), (-37.0, -64.0), (-32.0, -61.0), (-32.0, -55.0)]), 3.4, blanc);
    bras.ligne(&courbe(&[(30.0, -91.0), (33.0, -86.0), (38.0, -86.0), (41.0, -81.0), (45.0, -82.0)]), 3.4, blanc);
    for x in [-1.0f32, 1.0] {
        q.ligne(&courbe(&[(x * 6.0, -19.0), (x * 11.0, -23.0), (x * 16.0, -19.0), (x * 21.0, -23.0), (x * 26.0, -20.0)]), 3.4, blanc);
        q.trait_de(3.0).forme(&lisse(&[(0.0, -79.0), (x * 9.0, -86.0), (x * 14.0, -84.0), (x * 14.0, -75.0), (x * 9.0, -72.0)]), hex(0xFF9DA8), hex(0xE96E84));
        q.plein(&ellipse(x * 17.0, -99.0, 5.0, 3.8, 0.0, 12), hex(0xF6A08E), hex(0xF6A08E));
    }
    for (y, c) in [(-62.0, 0x9ED8C6), (-48.0, 0xFFD98A)] {
        q.trait_de(2.8).forme(&ellipse(0.0, y, 4.8, 4.8, 0.0, 14), mele(c, 0xFFFFFF, 0.4), hex(c));
    }
    yeux(&q, 0.0, -108.0, 10.5, 3.6, vie, 3.3);
    sourire(&q, 0.0, -98.0, 8.0, 3.2);
    q.ligne(&courbe(&[(-18.0, -122.0), (-12.0, -127.0), (-6.0, -123.0), (0.0, -128.0), (6.0, -123.0), (12.0, -127.0), (18.0, -122.0)]), 3.4, blanc);
}

fn robot(p: &Plume, vie: Option<f32>) {
    let p4 = p.trait_de(4.0);
    let t = vie.unwrap_or(0.0);
    let tremble = 0.7 * onde(vie, 0.13, 0.0);
    // Le socle et la colonne.
    p.forme(&lisse(&[(22.0, -14.0), (30.0, -60.0), (24.0, -120.0), (70.0, -130.0), (74.0, -70.0), (80.0, -14.0)]), hex(0xFBB9C4), hex(0xE98AA0));
    p.forme(&arrondi4(-82.0, -20.0, 166.0, 20.0, [10.0, 10.0, 8.0, 8.0]), hex(0xFFC9D0), hex(0xE88BA0));
    // Le fouet, qui tourne : ses fils passent les uns devant les autres.
    let q = p.va(0.0, tremble);
    p4.tige(&poly(&[(-30.0, -122.0), (-30.0, -100.0)]), 5.0, hex(0xD8DCE8));
    for k in 0..3 {
        let l = 21.0 * (t * 9.0 + k as f32 * PI / 3.0 + 0.5).cos();
        p.trait_de(2.0).tige(&courbe(&[(-30.0, -102.0), (-30.0 + l, -84.0), (-30.0 + l * 0.9, -62.0), (-30.0, -50.0)]), 2.0, hex(0xF4F6FB));
    }
    // La crème monte dans le bol.
    let m = 2.0 * onde(vie, 0.9, 0.0);
    p.trait_de(3.6).forme(&lisse(&[(-72.0, -72.0), (-62.0, -88.0 - m), (-46.0, -95.0 + m), (-30.0, -87.0), (-13.0, -97.0 - m), (3.0, -88.0 + m), (12.0, -72.0), (-30.0, -62.0)]), hex(0xFFFEFA), hex(0xFBE6D8));
    p.forme(&lisse(&[(-78.0, -76.0), (-75.0, -52.0), (-60.0, -28.0), (-46.0, -20.0), (-14.0, -20.0), (0.0, -28.0), (15.0, -52.0), (18.0, -76.0), (-30.0, -73.0)]), hex(0xF1F4FA), hex(0xAFB9D2));
    p.ligne(&courbe(&[(-68.0, -62.0), (-62.0, -44.0), (-50.0, -31.0)]), 7.0, voile(0xFFFFFF, 0.9));
    p.ligne(&courbe(&[(4.0, -58.0), (-2.0, -42.0)]), 4.0, voile(0xFFFFFF, 0.6));
    p4.tige(&poly(&[(-78.0, -77.0), (18.0, -77.0)]), 5.0, hex(0xE6EAF4));
    // La tête.
    q.forme(&lisse(&[(-80.0, -148.0), (-74.0, -170.0), (-44.0, -186.0), (0.0, -190.0), (46.0, -188.0), (78.0, -168.0), (80.0, -140.0), (62.0, -122.0), (10.0, -118.0), (-48.0, -119.0), (-74.0, -127.0)]), hex(0xFFD0D6), hex(0xEE93A7));
    q.ligne(&courbe(&[(-60.0, -170.0), (-30.0, -180.0), (10.0, -181.0)]), 6.0, voile(0xFFFFFF, 0.75));
    q.trait_de(3.4).tige(&poly(&[(-68.0, -143.0), (70.0, -143.0)]), 4.0, hex(0xF4F6FB));
    q.trait_de(3.6).forme(&arrondi(-46.0, -124.0, 32.0, 10.0, 4.0), hex(0xE6EAF4), hex(0xB4BED6));
    // Le bouton, le levier.
    q.trait_de(3.6).forme(&ellipse(46.0, -158.0, 9.5, 9.5, 0.0, 18), hex(0xFFFDF8), hex(0xDDE2EE));
    q.plie(vec2(46.0, -158.0), 0.6 + 0.4 * onde(vie, 3.0, 0.0), 1.0, 1.0).crayon(&poly(&[(46.0, -158.0), (46.0, -164.0)]), 2.8);
    q.trait_de(3.4).tige(&poly(&[(26.0, -128.0), (12.0, -128.0)]), 4.0, hex(0xF4F6FB));
}

fn coucou(p: &Plume, vie: Option<f32>) {
    let p4 = p.trait_de(4.0);
    // Les chaînes, leurs pommes de pin, le balancier.
    let c = 7.0 * onde(vie, 11.0, 0.0);
    for (x, y) in [(-30.0f32, -34.0 + c), (30.0, -22.0 - c)] {
        p.trait_de(2.4).tige(&poly(&[(x, -112.0), (x, y - 12.0)]), 1.6, hex(0xF0CE8C));
        p4.forme(&lisse(&[(x, y - 20.0), (x + 9.0, y - 10.0), (x + 9.0, y + 6.0), (x, y + 18.0), (x - 9.0, y + 6.0), (x - 9.0, y - 10.0)]), hex(0xC58A62), hex(0x94594A));
        for d in [-8.0, 0.0, 8.0] {
            p.crayon(&courbe(&[(x - 7.0, y + d - 2.0), (x, y + d + 2.0), (x + 7.0, y + d - 2.0)]), 2.2);
        }
    }
    let b = p.plie(vec2(0.0, -130.0), 0.2 * onde(vie, 1.7, 0.0), 1.0, 1.0);
    b.trait_de(3.4).tige(&poly(&[(0.0, -112.0), (0.0, -44.0)]), 3.0, hex(0xF0CE8C));
    b.trait_de(4.0).forme(&ellipse(0.0, -36.0, 14.0, 14.0, 0.0, 24), hex(0xFFE9A2), hex(0xEDAE50));
    b.plein(&ellipse(-4.0, -41.0, 4.4, 3.4, 0.0, 12), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.8));
    // La maison.
    p.forme(&poly(&[(-46.0, -108.0), (-46.0, -186.0), (0.0, -226.0), (46.0, -186.0), (46.0, -108.0)]), hex(0xE3AC78), hex(0xBC7F58));
    for x in [-36.0f32, 36.0] {
        p.ligne(&poly(&[(x, -178.0), (x, -116.0)]), 3.0, hex(0xB1734F));
    }
    // Le coucou : la porte s'ouvre, il sort et chante.
    let s = geste(vie, 5.0, 1.8, 0.0).powf(0.35);
    p.trait_de(3.4).forme(&arrondi4(-13.0, -206.0, 26.0, 28.0, [13.0, 13.0, 2.0, 2.0]), hex(0x6E4640), hex(0x87584A));
    if s > 0.05 {
        let chante = vie.map_or(0.0, |t| (t * 9.0).sin().max(0.0));
        let q = p.va(0.0, -181.0 + 5.0 * s).echelle(0.5 + 0.6 * s).trait_de(3.6);
        q.forme(&lisse(&[(-12.0, 2.0), (-14.0, -10.0), (-10.0, -23.0), (0.0, -28.0), (10.0, -23.0), (14.0, -10.0), (12.0, 2.0), (0.0, 5.0)]), hex(0xBFE0F6), hex(0x86B4E0));
        q.plein(&ellipse(0.0, -3.0, 8.0, 6.0, 0.0, 14), hex(0xFFF6E4), hex(0xFFF6E4));
        yeux(&q, 0.0, -17.0, 6.0, 2.4, None, 1.0);
        q.trait_de(2.2).forme(&lisse(&[(-5.0, -13.0), (0.0, -16.0), (5.0, -13.0), (0.0, -6.0 + 3.0 * chante)]), hex(0xFFC46E), hex(0xF09A48));
    } else {
        p.plein(&arrondi4(-10.0, -203.0, 20.0, 24.0, [10.0, 10.0, 1.0, 1.0]), hex(0xF6C89A), hex(0xE0A26E));
        p.crayon(&poly(&[(0.0, -203.0), (0.0, -180.0)]), 2.4);
        p.rond(-4.0, -190.0, 1.8, p.encre);
        p.rond(4.0, -190.0, 1.8, p.encre);
    }
    // Le toit, ses feuilles.
    creux(p, &poly(&[(-66.0, -174.0), (0.0, -236.0), (66.0, -174.0), (57.0, -161.0), (0.0, -214.0), (-57.0, -161.0)]), hex(0xF7A79C), hex(0xDD7274));
    for (sx, a) in [(-1.0f32, 0.5f32), (1.0, 0.5), (-1.0, 1.25), (1.0, 1.25)] {
        let f = p4.plie(vec2(0.0, -224.0), sx * a + 0.03 * onde(vie, 3.1, sx), 1.0, 1.0);
        f.forme(&lisse(&[(0.0, -222.0), (sx * 8.0, -232.0), (0.0, -250.0), (-sx * 7.0, -234.0)]), hex(0xB4DE9C), hex(0x78B67E));
    }
    p.trait_de(3.4).forme(&ellipse(0.0, -226.0, 7.0, 7.0, 0.0, 16), hex(0xFF9B96), hex(0xDE5F6C));
    // Le cadran.
    p4.forme(&ellipse(0.0, -146.0, 27.0, 27.0, 0.0, 32), hex(0xFFFDF4), hex(0xF8E4C6));
    for k in 0..12 {
        let (s, c) = (k as f32 / 12.0 * TAU).sin_cos();
        p.rond(20.5 * s, -146.0 - 20.5 * c, if k % 3 == 0 { 2.5 } else { 1.5 }, hex(0xC98A62));
    }
    let h = vie.map_or(0.0, |t| t * 0.35);
    for (l, a, ep) in [(11.0, 2.09 + h / 12.0, 4.0), (16.5, h, 3.0f32)] {
        p.plie(vec2(0.0, -146.0), a, 1.0, 1.0).crayon(&poly(&[(0.0, -146.0), (0.0, -146.0 - l)]), ep);
    }
    p.rond(0.0, -146.0, 3.0, hex(0xE8807A));
    p4.forme(&arrondi(-54.0, -114.0, 108.0, 13.0, 5.0), hex(0xF7A79C), hex(0xDD7274));
}

fn cuisiniere(p: &Plume, vie: Option<f32>) {
    let p4 = p.trait_de(4.0);
    let t = vie.unwrap_or(0.0);
    if vie.is_some() {
        vapeur(p, -70.0, -294.0, 70.0, t * 0.9, 0.1);
        vapeur(p, -32.0, -296.0, 74.0, t, 0.6);
    }
    for x in [-82.0f32, 82.0] {
        p4.forme(&poly(&[(x - 11.0, -14.0), (x + 11.0, -14.0), (x + 7.0, 1.0), (x - 7.0, 1.0)]), hex(0xE9C68E), hex(0xBF8A58));
    }
    p.forme(&arrondi4(-100.0, -232.0, 200.0, 222.0, [4.0, 4.0, 12.0, 12.0]), hex(0xF7A79C), hex(0xDD7274));
    p.ligne(&poly(&[(-91.0, -214.0), (-91.0, -30.0)]), 5.0, voile(0xFFE4DA, 0.7));
    // Le bandeau et ses boutons.
    for (k, x) in [-72.0f32, -44.0, 44.0, 72.0].into_iter().enumerate() {
        p.trait_de(3.4).forme(&ellipse(x, -207.0, 9.5, 9.5, 0.0, 20), hex(0xFFFBF0), hex(0xEBD3BE));
        let a = if k == 0 { 0.9 + 0.12 * onde(vie, 2.0, 0.0) } else { [0.0, 0.0, 0.7, 0.0][k] };
        p.plie(vec2(x, -207.0), a, 1.0, 1.0).crayon(&poly(&[(x, -207.0), (x, -213.0)]), 2.8);
    }
    p.trait_de(3.4).forme(&arrondi(-26.0, -217.0, 52.0, 20.0, 6.0), hex(0x6B5468), hex(0x57435A));
    p.rond(-10.0, -207.0, 3.2, hex(0xFFD98A));
    p.rond(0.0, -207.0, 3.2, if vie.map_or(true, |t| t.fract() < 0.5) { hex(0xFF9F7A) } else { hex(0x8F6A74) });
    p.rond(10.0, -207.0, 3.2, hex(0xA6DCAE));
    // La porte du four, sa vitre, le pain qui gonfle.
    p4.forme(&arrondi(-82.0, -186.0, 164.0, 122.0, 14.0), hex(0xFFF8EC), hex(0xF5DDC8));
    let l = 0.5 + 0.5 * onde(vie, 2.4, 0.0);
    p4.forme(&arrondi(-62.0, -154.0, 124.0, 76.0, 12.0), mele(0xE58652, 0xF79A5C, l), mele(0xFFC670, 0xFFDC8C, l));
    p.ligne(&poly(&[(-58.0, -92.0), (58.0, -92.0)]), 4.0, hex(0xB5654A));
    let g = 0.5 + 0.5 * onde(vie, 4.0, 0.0);
    let q = p.plie(vec2(0.0, -94.0), 0.0, 1.0 + 0.04 * g, 1.0 + 0.16 * g);
    q.trait_de(3.4).forme(&lisse(&[(-36.0, -94.0), (-40.0, -106.0), (-24.0, -122.0), (0.0, -126.0), (24.0, -122.0), (40.0, -106.0), (36.0, -94.0)]), hex(0xF9CB86), hex(0xD48E50));
    for x in [-18.0, 0.0, 18.0] {
        q.ligne(&poly(&[(x - 5.0, -106.0), (x + 5.0, -117.0)]), 3.4, hex(0xFFEBC0));
    }
    if vie.is_some() {
        lueur(p, 0.0, -112.0, 62.0, 40.0, voile(0xFFF0B0, 0.28 + 0.16 * l));
    }
    p.ligne(&poly(&[(-50.0, -128.0), (-36.0, -146.0)]), 5.0, voile(0xFFFFFF, 0.5));
    p4.tige(&poly(&[(-56.0, -169.0), (56.0, -169.0)]), 5.0, hex(0xE9C68E));
    // Le tiroir.
    p4.forme(&arrondi(-82.0, -54.0, 164.0, 34.0, 9.0), hex(0xFFF8EC), hex(0xF1D5C0));
    p.trait_de(3.4).tige(&poly(&[(-20.0, -37.0), (20.0, -37.0)]), 4.0, hex(0xE9C68E));
    // La plaque.
    p.forme(&arrondi(-106.0, -243.0, 212.0, 15.0, 6.0), hex(0x7C6478), hex(0x5C4860));
    // La marmite, dont le couvercle danse.
    let q = p.va(-50.0, -243.0);
    let q4 = q.trait_de(4.0);
    for x in [-44.0f32, 44.0] {
        membre(&q4, &courbe(&[(x * 0.8, -35.0), (x * 1.08, -34.0), (x * 1.08, -21.0), (x * 0.8, -20.0)]), |_| 9.0, hex(0x9FD4DE), hex(0x9FD4DE));
    }
    let v = geste(vie, 0.9, 0.5, 0.0);
    let c = q.plie(vec2(-36.0, -46.0), -0.1 * v, 1.0, 1.0).va(0.0, -2.0 * v);
    c.trait_de(4.0).forme(&ellipse(0.0, -63.0, 6.5, 6.0, 0.0, 16), hex(0xFFE1A0), hex(0xE5A85C));
    c.trait_de(4.0).forme(&lisse(&[(-40.0, -45.0), (-26.0, -55.0), (0.0, -59.0), (26.0, -55.0), (40.0, -45.0), (0.0, -42.0)]), hex(0xC5E9EE), hex(0x86C2D2));
    q.forme(&arrondi4(-39.0, -45.0, 78.0, 45.0, [3.0, 3.0, 16.0, 16.0]), hex(0xB9E4EA), hex(0x6FB0C6));
    q.ligne(&courbe(&[(-29.0, -34.0), (-28.0, -20.0), (-22.0, -11.0)]), 5.0, voile(0xFFFFFF, 0.75));
    for x in [-8.0, 8.0, 24.0] {
        q.rond(x, -22.0, 3.8, hex(0xFFFBF0));
    }
}
