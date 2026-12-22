//! « Le Petit Moulin » : une campagne au soleil (l'ancien « Pré » de `tableau.rs`). Ses objets restent dans
//! `objets.rs`. La surprise : un arc-en-ciel.

use macroquad::prelude::*;

use super::outils::{bosses, PI};
use super::*;
use crate::objets::{volant, OBJETS, VOLANT};

pub const SCENE: Scene = Scene {
    nom: "Le Petit Moulin",
    objets: [
        Objet { nom: "Le pommier", pluriel: false, l: 212.0, h: 262.0, x: 124.0, y: 548.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -172.0), dessin: OBJETS[0].dessin },
        Objet { nom: "La maisonnette", pluriel: false, l: 196.0, h: 206.0, x: 352.0, y: 520.0, g: 0.95, pose: Pose::Sol, numero: (0.0, -122.0), dessin: OBJETS[1].dessin },
        Objet { nom: "Le bouquet", pluriel: false, l: 140.0, h: 166.0, x: 80.0, y: 712.0, g: 0.95, pose: Pose::Sol, numero: (2.0, -130.0), dessin: OBJETS[2].dessin },
        Objet { nom: "Le champignon", pluriel: false, l: 170.0, h: 146.0, x: 408.0, y: 778.0, g: 0.88, pose: Pose::Sol, numero: (-10.0, -100.0), dessin: OBJETS[3].dessin },
        Objet { nom: "Le soleil", pluriel: false, l: 150.0, h: 150.0, x: 112.0, y: 186.0, g: 0.96, pose: Pose::Air, numero: (0.0, -75.0), dessin: OBJETS[4].dessin },
        Objet { nom: "La mare", pluriel: false, l: 250.0, h: 128.0, x: 520.0, y: 664.0, g: 0.84, pose: Pose::Sol, numero: (-20.0, -28.0), dessin: OBJETS[5].dessin },
        Objet { nom: "Le cerf-volant", pluriel: false, l: 120.0, h: 212.0, x: 318.0, y: 262.0, g: 0.95, pose: Pose::Air, numero: (0.0, -146.0), dessin: OBJETS[6].dessin },
        Objet { nom: "Le moulin", pluriel: false, l: 190.0, h: 236.0, x: 546.0, y: 402.0, g: 0.92, pose: Pose::Sol, numero: (0.0, -76.0), dessin: OBJETS[7].dessin },
        Objet { nom: "La ruche", pluriel: false, l: 140.0, h: 138.0, x: 236.0, y: 652.0, g: 0.82, pose: Pose::Sol, numero: (0.0, -76.0), dessin: OBJETS[8].dessin },
        Objet { nom: "Le hérisson", pluriel: false, l: 186.0, h: 124.0, x: 206.0, y: 782.0, g: 0.95, pose: Pose::Sol, numero: (-18.0, -44.0), dessin: OBJETS[9].dessin },
    ],
    ordre: [4, 6, 7, 1, 0, 8, 5, 2, 3, 9],
    vide: [(0xD2E9BC, 0x7FA36A), (0xE7F4F6, 0x93B2C0)],
    encre: 0x563D2E,
    ombre: (0x1A330D, 0.16),
    decor,
    devant,
};

fn decor(plume: &Plume, e: &Etat) {
    let (t, fini) = (e.heure(), e.surprise());
    let o = plume.p(0.0, 0.0);
    let c = Rect::new(o.x, o.y, L, H);
    let q = |x: f32, y: f32| vec2(c.x + x, c.y + y);
    let ligne = |p: &[(f32, f32)]| -> Vec<Vec2> { courbe(p).into_iter().map(|v| q(v.x, v.y)).collect() };
    // Le ciel du matin.
    terrain(&[q(0.0, 0.0), q(c.w, 0.0)], c.y + 250.0, hex(0xB4DDF2), hex(0xDDF0F2));
    terrain(&[q(0.0, 250.0), q(c.w, 250.0)], c.y + 420.0, hex(0xDDF0F2), hex(0xFFF3D6));
    if fini > 0.0 {
        // Le tableau fini : un arc-en-ciel, que rien n'annonce.
        for (k, col) in [0xF5A08Eu32, 0xFFD97A, 0xA8DDBE, 0x9CC8EC, 0xC8B4F0].into_iter().enumerate() {
            let r = 306.0 - 15.0 * k as f32;
            let mut v = Vec::new();
            for i in 0..=48 {
                let a = std::f32::consts::PI * (1.0 + i as f32 / 48.0);
                let d = vec2(a.cos(), a.sin() * 0.92);
                v.push(q(330.0, 432.0) + d * r);
                v.push(q(330.0, 432.0) + d * (r - 15.5));
            }
            ruban(&v, alpha(hex(col), 0.5 * fini));
        }
    }
    for (k, (x, y, g)) in [(236.0f32, 84.0f32, 0.9f32), (470.0, 60.0, 1.15), (590.0, 150.0, 0.7), (60.0, 262.0, 0.65)].into_iter().enumerate() {
        let x = x + 14.0 * (t * 0.13 + k as f32 * 1.9).sin();
        remplis(&bosses(c.x + x, c.y + y, 62.0 * g, 27.0 * g, 7, 0.2, 0.6), hex(0xFFFFFF), hex(0xE9F4F7));
    }
    // Au loin.
    terrain(&ligne(&[(0.0, 352.0), (90.0, 322.0), (196.0, 350.0), (322.0, 316.0), (452.0, 350.0), (590.0, 322.0), (648.0, 334.0)]), c.y + 470.0, hex(0xC4DFDC), hex(0xD8EAD2));
    terrain(&ligne(&[(0.0, 412.0), (110.0, 384.0), (250.0, 408.0), (400.0, 396.0), (540.0, 372.0), (648.0, 392.0)]), c.y + 520.0, hex(0xC3E0A6), hex(0xA9D08C));
    for (x, y, g) in [(286.0, 398.0, 0.8), (306.0, 396.0, 1.0), (430.0, 389.0, 0.9), (28.0, 402.0, 1.0), (250.0, 404.0, 0.7)] {
        // Un bosquet lointain.
        remplis(&bosses(c.x + x, c.y + y, 17.0 * g, 19.0 * g, 6, 0.12, 0.3), hex(0xA5CB92), hex(0x8DBA80));
    }
    // La prairie, son chemin, puis le premier plan.
    terrain(&ligne(&[(0.0, 466.0), (150.0, 440.0), (330.0, 458.0), (500.0, 474.0), (648.0, 446.0)]), c.y + 800.0, hex(0xBFE097), hex(0x9CCB79));
    let chemin = courbe(&[(350.0, 512.0), (340.0, 556.0), (316.0, 612.0), (304.0, 676.0), (318.0, 738.0), (330.0, 800.0)]);
    for (marge, col) in [(5.0, hex(0xD9C08E)), (0.0, hex(0xF6E6BE))] {
        let n = chemin.len();
        let mut v = Vec::with_capacity(2 * n);
        for (i, p) in chemin.iter().enumerate() {
            let l = 11.0 + 27.0 * (i as f32 / n as f32) + marge;
            v.push(q(p.x - l, p.y));
            v.push(q(p.x + l, p.y));
        }
        ruban(&v, col);
    }
    // L'herbe de devant, des deux côtés du chemin.
    terrain(&ligne(&[(0.0, 628.0), (110.0, 640.0), (200.0, 668.0), (270.0, 720.0), (286.0, 800.0)]), c.y + 800.0, hex(0xAED688), hex(0x86BE69));
    terrain(&ligne(&[(362.0, 800.0), (366.0, 734.0), (420.0, 684.0), (520.0, 652.0), (648.0, 640.0)]), c.y + 800.0, hex(0xAED688), hex(0x86BE69));
    // Des touffes et des fleurettes, toujours aux mêmes places.
    for k in 0..40u32 {
        let (x, y) = (14.0 + ((k * 197 + 60) % 620) as f32, 474.0 + ((k * 113) % 310) as f32);
        if (x - 325.0).abs() < 60.0 {
            continue;
        }
        let p = q(x, y);
        if k % 3 == 0 {
            let col = [hex(0xFFFFFF), hex(0xFFE48C), hex(0xF9BBC8)][(k / 3) as usize % 3];
            for a in 0..5 {
                let a = a as f32 / 5.0 * std::f32::consts::TAU + k as f32;
                draw_circle(p.x + a.cos() * 3.6, p.y + a.sin() * 3.0, 2.6, col);
            }
            draw_circle(p.x, p.y, 2.0, hex(0xF2A93B));
        } else {
            for d in [-5.0, 0.0, 5.0] {
                draw_line(p.x + d * 0.4, p.y, p.x + d, p.y - 9.0 + d.abs() * 0.5, 2.4, hex(0x7FB765));
            }
        }
    }
    ficelle(plume, e);
}

/// La ficelle du cerf-volant, jusqu'à un piquet entre le pommier et la maisonnette.
fn ficelle(p: &Plume, e: &Etat) {
    let (i, o) = (6, &SCENE.objets[6]);
    let etat = e.boites[i];
    if etat == 0 {
        return;
    }
    let vie = (etat >= 3 && !e.calme).then_some(e.t + phase(i));
    let (d, rot) = volant(vie);
    let bas = VOLANT - vec2(0.0, -140.0);
    let a = vec2(o.x, o.y) + (vec2(0.0, -140.0) + d + Vec2::from_angle(rot).rotate(bas)) * o.g;
    let b = vec2(208.0, 520.0);
    let col = if etat == 1 { hex(0xC9C0AE) } else { hex(0x8A7259) };
    let fil: Vec<Vec2> = (0..=18)
        .map(|i| {
            let k = i as f32 / 18.0;
            a.lerp(b, k) + vec2(0.0, 20.0 * (k * PI).sin())
        })
        .collect();
    p.ligne(&fil, 2.0, col);
    p.ligne(&[b + vec2(0.0, 13.0), b + vec2(2.0, -6.0)], 6.0, col);
}

fn devant(plume: &Plume, e: &Etat) {
    let t = e.heure();
    let o = plume.p(0.0, 0.0);
    let c = Rect::new(o.x, o.y, L, H);
    for k in 0..46 {
        let x = 8.0 + k as f32 * 14.0;
        if (x - 324.0).abs() < 44.0 {
            continue;
        }
        let h = 15.0 + 13.0 * ((k * 37 % 11) as f32 / 11.0);
        let d = 3.0 * (t * 1.1 + k as f32 * 0.5).sin() + ((k * 53 % 7) as f32 - 3.0) * 1.6;
        let b = vec2(c.x + x, c.y + c.h);
        let col = if k % 3 == 0 { hex(0x6FAE58) } else { hex(0x7DBA63) };
        draw_triangle(b - vec2(5.0, 0.0), b + vec2(5.0, 0.0), b + vec2(d, -h), col);
    }
}
