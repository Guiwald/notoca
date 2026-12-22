//! Les dix objets du tableau « Le Pré », un par niveau, dessinés au trait dans leur propre repère : l'origine est le
//! milieu du pied, les hauteurs sont négatives. `vie` : l'heure, quand l'objet bouge (boîte dorée) ; sinon il pose.

use macroquad::prelude::*;

use crate::i18n::T;
use crate::plume::*;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;

pub struct Objet {
    pub nom: T,
    /// Sa largeur et sa hauteur, au repos.
    pub l: f32,
    pub h: f32,
    pub dessin: fn(&Plume, Option<f32>),
}

/// Dans l'ordre des niveaux.
pub const OBJETS: [Objet; 10] = [
    Objet { nom: T::ObjPommier, l: 212.0, h: 262.0, dessin: pommier },
    Objet { nom: T::ObjMaison, l: 196.0, h: 206.0, dessin: maison },
    Objet { nom: T::ObjBouquet, l: 140.0, h: 166.0, dessin: bouquet },
    Objet { nom: T::ObjChampignon, l: 170.0, h: 146.0, dessin: champignon },
    Objet { nom: T::ObjSoleil, l: 150.0, h: 150.0, dessin: soleil },
    Objet { nom: T::ObjMare, l: 250.0, h: 128.0, dessin: mare },
    Objet { nom: T::ObjCerfVolant, l: 120.0, h: 212.0, dessin: cerf_volant },
    Objet { nom: T::ObjMoulin, l: 190.0, h: 236.0, dessin: moulin },
    Objet { nom: T::ObjRuche, l: 140.0, h: 138.0, dessin: ruche },
    Objet { nom: T::ObjHerisson, l: 186.0, h: 124.0, dessin: herisson },
];

fn onde(vie: Option<f32>, periode: f32, phase: f32) -> f32 {
    vie.map_or(0.0, |t| (t * TAU / periode + phase).sin())
}

fn pommier(p: &Plume, vie: Option<f32>) {
    let tronc = lisse(&[(-32.0, 0.0), (-15.0, -12.0), (-13.0, -60.0), (-24.0, -122.0), (24.0, -122.0), (14.0, -60.0), (16.0, -12.0), (34.0, 0.0), (0.0, 3.0)]);
    p.forme(&tronc, hex(0x9A6B45), hex(0xB98256));
    p.crayon(&courbe(&[(-3.0, -20.0), (-5.0, -44.0), (-2.0, -66.0)]), 3.0);
    p.crayon(&courbe(&[(6.0, -44.0), (5.0, -58.0), (8.0, -76.0)]), 3.0);
    // Le feuillage penche avec le vent, autour du haut du tronc.
    let f = p.plie(vec2(0.0, -96.0), 0.026 * onde(vie, 4.6, 0.0), 1.0 + 0.012 * onde(vie, 2.3, 1.0), 1.0);
    f.forme(&bosses(0.0, -172.0, 106.0, 88.0, 9, 0.13, 0.4), hex(0xB4DB84), hex(0x6CAA5A));
    f.plein(&bosses(-26.0, -196.0, 60.0, 44.0, 7, 0.14, 0.9), hex(0xCDEB9F), hex(0xA9D47C));
    f.plein(&bosses(48.0, -140.0, 40.0, 26.0, 6, 0.14, 0.2), hex(0x7FBB66), hex(0x62A052));
    for (x, y, a) in [(-64.0, -150.0, 0.4), (20.0, -222.0, -0.3), (70.0, -186.0, 0.2), (-10.0, -128.0, 0.1), (-46.0, -214.0, -0.2)] {
        let (c, s) = (f32::cos(a) * 9.0, f32::sin(a) * 9.0);
        f.crayon(&courbe(&[(x - c, y - s + 3.0), (x, y - 3.0), (x + c, y + s + 3.0)]), 3.0);
    }
    for (k, (x, y)) in [(-52.0, -178.0), (6.0, -190.0), (56.0, -204.0), (30.0, -146.0), (-22.0, -146.0), (76.0, -156.0)].into_iter().enumerate() {
        let q = f.plie(vec2(x, y - 14.0), 0.13 * onde(vie, 2.1, k as f32 * 1.3), 1.0, 1.0).trait_de(3.4);
        q.crayon(&courbe(&[(x, y - 10.0), (x + 1.0, y - 16.0), (x + 4.0, y - 21.0)]), 3.4);
        q.forme(&lisse(&[(x, y - 9.0), (x + 9.0, y - 12.0), (x + 14.0, y - 2.0), (x + 8.0, y + 10.0), (x, y + 9.0), (x - 8.0, y + 10.0), (x - 14.0, y - 2.0), (x - 9.0, y - 12.0)]), hex(0xF47C68), hex(0xCF4038));
        q.plein(&ellipse(x - 5.0, y - 5.0, 3.6, 2.4, -0.6, 10), hex(0xFFD9CC), hex(0xFFD9CC));
    }
    // Une feuille se détache, de temps en temps.
    if let Some(t) = vie {
        let k = (t / 5.5).fract();
        if k < 0.62 {
            let k = k / 0.62;
            let (x, y) = (-70.0 + 26.0 * (k * 9.0).sin(), -120.0 + 116.0 * k);
            let q = p.plie(vec2(x, y), (k * 9.0).cos() * 0.9, 1.0, 1.0);
            let a = ((1.0 - k) * 6.0).min(1.0);
            let c = Color { a, ..hex(0x8CC46C) };
            q.plein(&lisse(&[(x - 9.0, y), (x, y - 5.0), (x + 9.0, y), (x, y + 5.0)]), c, c);
        }
    }
}

fn maison(p: &Plume, vie: Option<f32>) {
    // La fumée, derrière la cheminée.
    if let Some(t) = vie {
        for k in 0..4 {
            let q = (t * 0.22 + k as f32 / 4.0).fract();
            let (x, y) = (52.0 + 12.0 * (q * 5.0 + k as f32).sin() + 16.0 * q, -206.0 - 74.0 * q);
            let r = 8.0 + 15.0 * q;
            let c = Color { a: 0.75 * (1.0 - q) * (q * 8.0).min(1.0), ..WHITE };
            p.plein(&ellipse(x, y, r, r * 0.9, 0.0, 14), c, c);
        }
    }
    p.forme(&arrondi(37.0, -196.0, 30.0, 62.0, 4.0), hex(0xD98E6C), hex(0xB96A4C));
    p.forme(&arrondi(32.0, -204.0, 40.0, 14.0, 5.0), hex(0xF1D9B4), hex(0xDDBE92));
    // Les murs, un peu ventrus.
    p.forme(&lisse(&[(-72.0, 0.0), (-76.0, -44.0), (-72.0, -96.0), (0.0, -108.0), (72.0, -96.0), (76.0, -44.0), (72.0, 0.0), (0.0, 1.0)]), hex(0xFFF3D9), hex(0xF1D6A8));
    for (x, y, l) in [(-60.0, -24.0, 16.0), (50.0, -14.0, 14.0), (-58.0, -80.0, 12.0)] {
        p.ligne(&poly(&[(x, y), (x + l, y)]), 4.0, hex(0xDDBB88));
    }
    // Le toit, en selle, avec ses tuiles.
    let toit = [(-98.0, -84.0), (-84.0, -112.0), (-58.0, -148.0), (-40.0, -178.0), (-20.0, -181.0), (20.0, -181.0), (40.0, -178.0), (58.0, -148.0), (84.0, -112.0), (98.0, -84.0), (60.0, -80.0), (0.0, -77.0), (-60.0, -80.0)];
    p.forme(&lisse(&toit), hex(0xF09A76), hex(0xCB6347));
    for (y, d) in [(-154.0, 48.0), (-128.0, 66.0), (-103.0, 82.0)] {
        let n = (d / 13.0) as i32;
        let pts: Vec<Vec2> = (0..=n * 6)
            .map(|i| {
                let u = i as f32 / (n * 6) as f32;
                vec2(-d + 2.0 * d * u, y + 6.0 * (u * n as f32 * PI).sin().abs())
            })
            .collect();
        p.ligne(&pts, 3.2, hex(0xA94D36));
    }
    // La porte ronde, la fenêtre allumée, et une fleur au bord.
    p.trait_de(4.0).forme(&arrondi4(-24.0, -64.0, 44.0, 64.0, [21.0, 21.0, 2.0, 2.0]), hex(0x79BDB4), hex(0x4C9389));
    p.crayon(&poly(&[(-2.0, -60.0), (-2.0, -4.0)]), 2.6);
    p.rond(10.0, -30.0, 3.8, hex(0xFFD973));
    let lueur = mix_lueur(onde(vie, 3.2, 0.0));
    p.trait_de(4.0).forme(&ellipse(46.0, -58.0, 17.0, 17.0, 0.0, 22), lueur, hex(0xFFC95C));
    p.crayon(&poly(&[(46.0, -75.0), (46.0, -41.0)]), 3.0);
    p.crayon(&poly(&[(29.0, -58.0), (63.0, -58.0)]), 3.0);
    p.trait_de(3.4).forme(&arrondi(27.0, -39.0, 38.0, 10.0, 3.0), hex(0xC08B5C), hex(0x9C6B42));
    for (x, c) in [(33.0, 0xF6A0B4u32), (46.0, 0xFFFFFF), (59.0, 0xF6A0B4)] {
        p.rond(x, -42.0, 5.4, hex(c));
        p.rond(x, -42.0, 2.0, hex(0xF5BE3D));
    }
}

fn mix_lueur(k: f32) -> Color {
    crate::gfx::mix(hex(0xFFE79A), hex(0xFFF7D0), 0.5 + 0.5 * k)
}

/// Une fleur ronde : `n` pétales autour de (x, y).
fn fleur(p: &Plume, x: f32, y: f32, r: f32, n: usize, tour: f32, haut: u32, bas: u32) {
    for k in 0..n {
        let a = tour + k as f32 / n as f32 * TAU;
        let (cx, cy) = (x + a.cos() * r * 0.66, y + a.sin() * r * 0.66);
        p.forme(&ellipse(cx, cy, r * 0.5, r * 0.36, a, 14), hex(haut), hex(bas));
    }
    p.plein(&ellipse(x, y, r * 0.5, r * 0.5, 0.0, 14), hex(haut), hex(bas));
    p.forme(&ellipse(x, y, r * 0.32, r * 0.32, 0.0, 14), hex(0xFFE07A), hex(0xF2A93B));
}

fn bouquet(p: &Plume, vie: Option<f32>) {
    // Les feuilles du pied.
    let feuille = |p: &Plume, x: f32, h: f32, d: f32| {
        p.forme(&lisse(&[(x - 7.0, 0.0), (x + d * 0.4 - 11.0, -h * 0.5), (x + d, -h), (x + d * 0.6 + 9.0, -h * 0.45), (x + 7.0, 0.0)]), hex(0xA2CF78), hex(0x5E9C52));
    };
    let p3 = p.trait_de(3.8);
    // Trois tiges, chacune sur son rythme : la violette, la jaune, puis la rose devant.
    for (x, h, dx, per, ph, haut, bas, r, n) in [
        (-14.0, 96.0, -34.0, 3.7, 0.0, 0xDCCBF8u32, 0xA88BDDu32, 25.0, 6),
        (14.0, 84.0, 36.0, 3.1, 1.7, 0xFFE58A, 0xF5B63F, 23.0, 7),
        (0.0, 130.0, 2.0, 4.3, 0.8, 0xFFBECB, 0xEF7F9C, 34.0, 6),
    ] {
        let q = p3.plie(vec2(x, 0.0), 0.06 * onde(vie, per, ph), 1.0, 1.0);
        q.tige(&courbe(&[(x, 0.0), (x + dx * 0.25, -h * 0.5), (x + dx, -h)]), 5.0, hex(0x6CA958));
        fleur(&q, x + dx, -h, r, n, 0.3 + ph + 0.09 * onde(vie, per * 1.4, ph), haut, bas);
    }
    feuille(&p3, -22.0, 52.0, -26.0);
    feuille(&p3, 22.0, 46.0, 28.0);
    feuille(&p3, 2.0, 40.0, -6.0);
}

fn un_champignon(p: &Plume, haut: u32, bas: u32) {
    p.forme(&lisse(&[(-27.0, 0.0), (-21.0, -26.0), (-22.0, -66.0), (22.0, -66.0), (20.0, -26.0), (29.0, 0.0), (0.0, 5.0)]), hex(0xFFF8E8), hex(0xEBD6B4));
    // Le dessous du chapeau, et ses lames.
    p.forme(&ellipse(0.0, -60.0, 58.0, 15.0, 0.0, 26), hex(0xE9CFA6), hex(0xF6E4C4));
    for k in -4..=4 {
        let x = k as f32 * 11.0;
        p.ligne(&poly(&[(x * 0.7, -64.0), (x, -50.0 - (x / 58.0).powi(2) * 9.0)]), 2.2, hex(0xCDAE82));
    }
    p.forme(&lisse(&[(-73.0, -64.0), (-66.0, -98.0), (-38.0, -128.0), (0.0, -139.0), (38.0, -128.0), (66.0, -98.0), (73.0, -64.0), (56.0, -57.0), (28.0, -68.0), (0.0, -71.0), (-28.0, -68.0), (-56.0, -57.0)]), hex(haut), hex(bas));
    for (x, y, rx, ry, a) in [(-34.0, -96.0, 13.0, 11.0, -0.5), (8.0, -115.0, 15.0, 11.0, 0.1), (45.0, -87.0, 11.0, 11.0, 0.5), (2.0, -83.0, 9.0, 6.5, 0.0), (-56.0, -72.0, 7.0, 6.0, -0.6)] {
        p.plein(&ellipse(x, y, rx, ry, a, 16), hex(0xFFFBF0), hex(0xF8E6D2));
    }
}

fn champignon(p: &Plume, vie: Option<f32>) {
    let souffle = onde(vie, 3.4, 0.0);
    let petit = p.plie(vec2(58.0, 0.0), 0.03 * onde(vie, 2.7, 1.0), 1.0 - 0.02 * onde(vie, 2.7, 0.0), 1.0 + 0.03 * onde(vie, 2.7, 0.0)).va(58.0, 0.0).echelle(0.46);
    un_champignon(&petit, 0xFFC97C, 0xE8954A);
    let q = p.plie(vec2(-10.0, 0.0), 0.012 * onde(vie, 5.0, 0.4), 1.0 - 0.018 * souffle, 1.0 + 0.03 * souffle).va(-10.0, 0.0);
    un_champignon(&q, 0xF7806C, 0xCF433C);
    // Des spores de lumière s'échappent.
    if let Some(t) = vie {
        for k in 0..5 {
            let u = (t * 0.2 + k as f32 * 0.2).fract();
            let x = -50.0 + 25.0 * k as f32 + 9.0 * (t * 1.3 + k as f32 * 2.0).sin();
            let y = -118.0 - 60.0 * u;
            let c = Color { a: 0.9 * (u * PI).sin(), ..hex(0xFFE58A) };
            p.plein(&ellipse(x, y, 3.6, 3.6, 0.0, 10), c, c);
        }
    }
}

fn soleil(p: &Plume, vie: Option<f32>) {
    let c = vec2(0.0, -75.0);
    let tour = vie.map_or(0.0, |t| t * 0.16);
    for k in 0..12 {
        let long = k % 2 == 0;
        let g = 1.0 + 0.07 * onde(vie, 2.6, if long { 0.0 } else { PI });
        let q = p.plie(c, tour + k as f32 / 12.0 * TAU, g, g);
        let (a, b) = if long { (46.0, 73.0) } else { (45.0, 63.0) };
        q.forme(&lisse(&[(c.x - 9.0, c.y - a), (c.x - 5.0, c.y - (a + b) * 0.52), (c.x, c.y - b), (c.x + 5.0, c.y - (a + b) * 0.52), (c.x + 9.0, c.y - a), (c.x, c.y - a + 4.0)]), hex(0xFFDC74), hex(0xF8B53C));
    }
    p.forme(&ellipse(c.x, c.y, 41.0, 41.0, 0.0, 34), hex(0xFFEB9C), hex(0xFFC14A));
    p.plein(&ellipse(c.x - 14.0, c.y - 20.0, 13.0, 8.0, -0.6, 14), hex(0xFFF9D8), hex(0xFFF1B8));
    // Le visage : il sourit les yeux fermés, et les ouvre parfois.
    let ouverts = vie.map_or(false, |t| (t / 6.0).fract() > 0.7);
    for s in [-1.0, 1.0] {
        let x = c.x + s * 14.0;
        if ouverts {
            p.plein(&ellipse(x, c.y - 3.0, 3.6, 4.8, 0.0, 12), TRAIT, TRAIT);
        } else {
            p.crayon(&courbe(&[(x - 6.0, c.y - 4.0), (x, c.y), (x + 6.0, c.y - 4.0)]), 3.4);
        }
        p.plein(&ellipse(c.x + s * 24.0, c.y + 7.0, 6.0, 4.4, 0.0, 12), hex(0xF99A62), hex(0xF99A62));
    }
    p.crayon(&courbe(&[(c.x - 9.0, c.y + 9.0), (c.x, c.y + 15.0), (c.x + 9.0, c.y + 9.0)]), 3.4);
}

fn mare(p: &Plume, vie: Option<f32>) {
    let eau = lisse(&[(-118.0, -30.0), (-92.0, -54.0), (-40.0, -61.0), (18.0, -58.0), (72.0, -62.0), (112.0, -44.0), (120.0, -22.0), (84.0, -4.0), (22.0, 2.0), (-46.0, -1.0), (-98.0, -10.0)]);
    p.forme(&eau, hex(0xB6E6EE), hex(0x64B6D2));
    for (k, (x, y, l)) in [(-66.0, -40.0, 22.0), (62.0, -14.0, 26.0), (-34.0, -12.0, 18.0), (84.0, -36.0, 14.0)].into_iter().enumerate() {
        let d = 4.0 * onde(vie, 3.0, k as f32);
        p.ligne(&courbe(&[(x - l + d, y), (x + d, y - 3.0), (x + l + d, y)]), 3.4, hex(0xE4F7FA));
    }
    // Les roseaux, derrière le canard.
    let p3 = p.trait_de(3.6);
    for (k, (x, h, d)) in [(88.0, 92.0, 6.0), (102.0, 112.0, 10.0), (116.0, 80.0, 14.0)].into_iter().enumerate() {
        let q = p3.plie(vec2(x, -34.0), 0.045 * onde(vie, 3.9, k as f32 * 0.7), 1.0, 1.0);
        q.tige(&courbe(&[(x, -34.0), (x + d * 0.3, -34.0 - (h - 34.0) * 0.5), (x + d, -h)]), 3.6, hex(0x7DB35E));
        q.forme(&arrondi(x + d - 6.0, -h - 18.0, 12.0, 32.0, 6.0), hex(0xA97145), hex(0x7E4E2E));
    }
    // Un nénuphar.
    p3.forme(&ellipse(-76.0, -24.0, 24.0, 8.5, 0.0, 20), hex(0x93CC78), hex(0x65A85A));
    for (a, c) in [(-0.9f32, 0xFFC4D2u32), (0.9, 0xFFC4D2), (0.0, 0xFFE3EA)] {
        p3.plie(vec2(-74.0, -26.0), a * 0.6, 1.0, 1.0).forme(&lisse(&[(-80.0, -28.0), (-74.0, -45.0), (-68.0, -28.0), (-74.0, -24.0)]), hex(c), hex(0xF294AE));
    }
    // Le canard va et vient, et se retourne doucement.
    let (x, sens) = match vie {
        Some(t) => (30.0 * (t * 0.42).sin(), ((t * 0.42).cos() * 5.0).clamp(-1.0, 1.0)),
        None => (0.0, 1.0),
    };
    let sens = if sens.abs() < 0.12 { 0.12f32.copysign(sens) } else { sens };
    let y = -32.0 + 1.6 * onde(vie, 1.7, 0.0);
    p.plein(&ellipse(x, y + 2.0, 44.0, 8.0, 0.0, 20), hex(0x4FA0BE), hex(0x4FA0BE));
    let q = p.va(x, y).plie(Vec2::ZERO, 0.03 * onde(vie, 1.7, 1.2), sens, 1.0).trait_de(4.0);
    q.forme(&lisse(&[(20.0, -50.0), (36.0, -50.0), (47.0, -44.0), (36.0, -40.0), (22.0, -40.0)]), hex(0xFFB458), hex(0xEE8A35));
    q.forme(&lisse(&[(-44.0, -26.0), (-36.0, -14.0), (-26.0, -20.0), (-6.0, -24.0), (6.0, -30.0), (4.0, -46.0), (10.0, -60.0), (23.0, -62.0), (32.0, -52.0), (30.0, -36.0), (34.0, -20.0), (26.0, -2.0), (0.0, 3.0), (-26.0, -1.0), (-39.0, -11.0)]), hex(0xFFFDF4), hex(0xE9E4D6));
    q.trait_de(3.2).forme(&lisse(&[(-28.0, -15.0), (-8.0, -20.0), (10.0, -14.0), (0.0, -5.0), (-16.0, -5.0)]), hex(0xF3EEE0), hex(0xDAD3C1));
    q.plein(&ellipse(20.0, -50.0, 3.0, 3.6, 0.0, 10), TRAIT, TRAIT);
    q.plein(&ellipse(24.0, -41.0, 4.6, 3.0, 0.0, 10), hex(0xF8BFA6), hex(0xF8BFA6));
    // L'eau devant lui.
    p.ligne(&courbe(&[(x - 40.0, y + 3.0), (x - 14.0, y + 7.0), (x + 14.0, y + 7.0), (x + 38.0, y + 3.0)]), 3.4, hex(0xE4F7FA));
}

/// Le bas de la voilure du cerf-volant (d'où part sa ficelle), au repos.
pub const VOLANT: Vec2 = vec2(0.0, -76.0);

/// Le balancement du cerf-volant : le tableau en a besoin pour sa ficelle.
pub fn volant(vie: Option<f32>) -> (Vec2, f32) {
    (vec2(17.0 * onde(vie, 5.2, 0.0), 9.0 * onde(vie, 2.6, 0.5)), 0.13 * onde(vie, 5.2, 0.9))
}

fn cerf_volant(p: &Plume, vie: Option<f32>) {
    let (d, rot) = volant(vie);
    let q = p.va(d.x, d.y).plie(vec2(0.0, -140.0), rot, 1.0, 1.0);
    // La queue ondule, avec ses nœuds.
    let queue: Vec<Vec2> = (0..=16)
        .map(|i| {
            let k = i as f32 / 16.0;
            vec2((k * 7.5 - vie.unwrap_or(0.0) * 3.2).sin() * 15.0 * k.sqrt(), -74.0 + 72.0 * k)
        })
        .collect();
    q.tige(&queue, 1.6, hex(0xE9DCC6));
    for (i, c) in [(5usize, 0xF08A78u32), (10, 0x8FD0B4), (15, 0xBCA5EA)] {
        let b = queue[i];
        let n = q.trait_de(3.0).plie(b, 0.5 * (b.x * 0.06), 1.0, 1.0);
        for s in [-1.0, 1.0] {
            n.forme(&poly(&[(b.x, b.y), (b.x + s * 12.0, b.y - 7.0), (b.x + s * 12.0, b.y + 7.0)]), hex(c), hex(c));
        }
    }
    let (h, dr, b, g, m) = ((0.0, -210.0), (52.0, -146.0), (0.0, -74.0), (-52.0, -146.0), (0.0, -146.0));
    q.forme(&poly(&[h, dr, b, g]), hex(0xF08A78), hex(0xF08A78));
    q.plein(&poly(&[h, dr, m]), hex(0xFFE28C), hex(0xF9C65A));
    q.plein(&poly(&[dr, b, m]), hex(0xA6DEC4), hex(0x7CC4A5));
    q.plein(&poly(&[b, g, m]), hex(0xD3C2F4), hex(0xAE95E0));
    q.plein(&poly(&[g, h, m]), hex(0xFBA798), hex(0xEE7F6E));
    q.crayon(&poly(&[h, b]), 3.4);
    q.crayon(&poly(&[g, dr]), 3.4);
    // Le bord repasse au-dessus des quatre couleurs.
    q.crayon(&poly(&[h, dr, b, g, h, dr]), 4.5);
}

fn moulin(p: &Plume, vie: Option<f32>) {
    p.forme(&lisse(&[(-46.0, 0.0), (-40.0, -40.0), (-29.0, -122.0), (0.0, -128.0), (29.0, -122.0), (40.0, -40.0), (46.0, 0.0), (0.0, 4.0)]), hex(0xFFF7E4), hex(0xE8CFA4));
    for (x, y) in [(-28.0, -30.0), (12.0, -66.0), (-20.0, -92.0), (20.0, -22.0)] {
        p.ligne(&poly(&[(x, y), (x + 13.0, y)]), 4.0, hex(0xD8BA8A));
    }
    p.trait_de(3.8).forme(&arrondi4(-15.0, -44.0, 30.0, 44.0, [15.0, 15.0, 2.0, 2.0]), hex(0xC98E5E), hex(0x99653D));
    p.trait_de(3.8).forme(&ellipse(0.0, -78.0, 9.5, 9.5, 0.0, 18), hex(0xFFE79A), hex(0xFFCB60));
    p.forme(&lisse(&[(-37.0, -116.0), (-31.0, -140.0), (0.0, -160.0), (31.0, -140.0), (37.0, -116.0), (0.0, -110.0)]), hex(0x9CC1E2), hex(0x5F8DBB));
    // Les ailes : une latte, et sa toile rayée.
    let c = vec2(0.0, -136.0);
    let tour = 0.42 + vie.map_or(0.0, |t| t * 0.85);
    for k in 0..4 {
        let q = p.plie(c, tour + k as f32 * PI * 0.5, 1.0, 1.0).trait_de(3.8);
        q.forme(&arrondi(3.0, c.y - 92.0, 25.0, 68.0, 4.0), hex(0xFFFDF6), hex(0xF3E7D4));
        for j in 0..3 {
            q.plein(&poly(&[(5.0, c.y - 88.0 + j as f32 * 22.0), (26.0, c.y - 88.0 + j as f32 * 22.0), (26.0, c.y - 78.0 + j as f32 * 22.0), (5.0, c.y - 78.0 + j as f32 * 22.0)]), hex(0xF5A08E), hex(0xF08672));
        }
        q.tige(&poly(&[(0.0, c.y - 6.0), (0.0, c.y - 95.0)]), 3.6, hex(0xB07E50));
    }
    p.trait_de(4.0).forme(&ellipse(c.x, c.y, 10.0, 10.0, 0.0, 18), hex(0xFFD973), hex(0xEBA63C));
}

fn abeille(p: &Plume, x: f32, y: f32, sens: f32, t: f32) {
    let q = p.va(x, y).plie(Vec2::ZERO, 0.0, sens, 1.0).trait_de(2.6);
    let b = 0.35 * (t * 38.0).sin();
    for a in [-0.55 + b, 0.25 + b] {
        q.plie(vec2(0.0, -5.0), a, 1.0, 1.0).plein(&ellipse(-1.0, -13.0, 5.0, 8.5, 0.0, 12), Color { a: 0.9, ..hex(0xF2FAFF) }, Color { a: 0.75, ..hex(0xD5ECF6) });
    }
    q.forme(&ellipse(0.0, 0.0, 11.0, 7.6, 0.0, 16), hex(0xFFDA66), hex(0xF2AE36));
    for x in [-4.0, 2.0] {
        q.crayon(&poly(&[(x, -6.0), (x, 6.0)]), 3.0);
    }
    q.plein(&ellipse(7.0, -1.6, 1.7, 1.9, 0.0, 8), TRAIT, TRAIT);
}

fn ruche(p: &Plume, vie: Option<f32>) {
    // Le banc.
    for x in [-40.0, 30.0] {
        p.forme(&arrondi(x, -24.0, 11.0, 26.0, 3.0), hex(0xB07E50), hex(0x8C5F3A));
    }
    p.forme(&arrondi(-62.0, -34.0, 124.0, 14.0, 5.0), hex(0xD3A06C), hex(0xAD7A4A));
    // La paille, en boudins.
    let s = onde(vie, 1.9, 0.0);
    let q = p.plie(vec2(0.0, -34.0), 0.0, 1.0 + 0.012 * s, 1.0 - 0.012 * s);
    for (y, l) in [(-124.0, 20.0), (-108.0, 36.0), (-88.0, 47.0), (-66.0, 52.0), (-44.0, 49.0)] {
        q.forme(&arrondi(-l, y - 11.0, 2.0 * l, 23.0, 11.0), hex(0xFFDF8E), hex(0xE4A745));
        for k in 0..(l / 9.0) as i32 {
            let x = -l + 13.0 + k as f32 * 18.0;
            if x < l - 8.0 {
                q.ligne(&poly(&[(x, y + 5.0), (x + 5.0, y - 5.0)]), 2.6, hex(0xC98A34));
            }
        }
    }
    q.forme(&arrondi4(-14.0, -58.0, 28.0, 25.0, [14.0, 14.0, 3.0, 3.0]), hex(0x6B4630), hex(0x4F3222));
    match vie {
        Some(t) => {
            for k in 0..3 {
                let f = k as f32;
                let a = t * (0.95 + 0.16 * f) + f * 2.1;
                abeille(p, a.cos() * (62.0 + 8.0 * f), -88.0 + 32.0 * (a * 1.6 + f).sin() - 8.0 * f, if a.sin() > 0.0 { -1.0 } else { 1.0 }, t);
            }
        }
        None => abeille(p, 58.0, -104.0, -1.0, 0.0),
    }
}

fn herisson(p: &Plume, vie: Option<f32>) {
    let s = onde(vie, 3.0, 0.0);
    // Un petit bond, toutes les sept secondes.
    let saut = vie.map_or(0.0, |t| {
        let k = (t / 7.0).fract() * 7.0 / 0.5;
        if k < 1.0 { (k * PI).sin() } else { 0.0 }
    });
    for x in [-44.0, -14.0, 30.0] {
        p.forme(&ellipse(x, -5.0 - 5.0 * saut, 13.0, 8.0, 0.0, 16), hex(0xD9A877), hex(0xB5814F));
    }
    let p = &p.va(0.0, -16.0 * saut).plie(Vec2::ZERO, -0.05 * saut, 1.0 - 0.012 * s, 1.0 + 0.024 * s);
    // Le manteau de piquants.
    let c = vec2(-16.0, -46.0);
    let n = 19;
    let mut pts = Vec::new();
    for i in 0..=2 * n {
        let a = PI * 0.80 + (PI * 1.32) * i as f32 / (2 * n) as f32;
        let r = if i % 2 == 0 { 1.0 } else { 1.23 };
        pts.push(vec2(c.x + a.cos() * 64.0 * r, c.y + a.sin() * 58.0 * r));
    }
    pts.push(vec2(36.0, -10.0));
    pts.push(vec2(-40.0, -6.0));
    p.forme(&pts, hex(0xA97C56), hex(0x6B4830));
    for (k, (x, y)) in [(-58.0, -46.0), (-40.0, -70.0), (-14.0, -82.0), (12.0, -76.0), (-34.0, -42.0), (-10.0, -58.0), (14.0, -52.0), (-54.0, -24.0), (-16.0, -32.0)].into_iter().enumerate() {
        let d = (vec2(x, y) - vec2(8.0, -14.0)).normalize_or_zero() * 11.0;
        p.ligne(&poly(&[(x, y), (x + d.x, y + d.y)]), 3.6, if k % 2 == 0 { hex(0xD2A779) } else { hex(0x4E3323) });
    }
    // Le museau, le ventre clair.
    p.forme(&lisse(&[(10.0, -8.0), (6.0, -34.0), (20.0, -58.0), (44.0, -62.0), (62.0, -46.0), (84.0, -34.0), (86.0, -25.0), (66.0, -14.0), (40.0, -4.0)]), hex(0xFDE9CB), hex(0xEBC898));
    p.trait_de(3.8).forme(&ellipse(24.0, -60.0, 10.0, 11.0, -0.4, 16), hex(0xE9BE92), hex(0xCD9566));
    let nez = 1.6 * onde(vie, 0.7, 0.0) * if vie.map_or(false, |t| (t / 4.0).fract() < 0.35) { 1.0 } else { 0.0 };
    p.plein(&ellipse(86.0, -31.0 + nez, 7.0, 6.2, 0.0, 14), TRAIT, TRAIT);
    p.plein(&ellipse(84.0, -33.0 + nez, 2.0, 1.6, 0.0, 8), WHITE, WHITE);
    let cligne = vie.map_or(false, |t| (t / 3.7).fract() > 0.96);
    if cligne {
        p.crayon(&poly(&[(48.0, -42.0), (58.0, -42.0)]), 3.2);
    } else {
        p.plein(&ellipse(53.0, -43.0, 5.2, 6.2, 0.0, 14), TRAIT, TRAIT);
        p.plein(&ellipse(54.8, -45.4, 1.9, 1.9, 0.0, 8), WHITE, WHITE);
    }
    p.plein(&ellipse(43.0, -28.0, 7.4, 5.0, 0.0, 12), hex(0xF5A897), hex(0xF5A897));
    p.crayon(&courbe(&[(58.0, -23.0), (66.0, -20.0), (74.0, -23.0)]), 3.2);
    // La fleur qu'il porte sur le dos.
    fleur(&p.trait_de(3.2), -20.0, -106.0, 17.0, 5, 0.2 + 0.12 * s, 0xFFFFFF, 0xFFE3EA);
}
