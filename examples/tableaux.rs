//! Écran d'essai des tableaux : on passe de l'un à l'autre et d'un état à l'autre ; toucher un objet le fait avancer
//! d'une boîte. Hors du jeu : rien ici n'entre dans l'appli.
//!
//! Sur le Mac : `cargo run --example tableaux`. Dans un navigateur, la page peut fixer la vue et l'heure (`essai`),
//! pour en tirer des images et une vidéo toujours pareilles.

#![allow(dead_code)]

#[path = "../src/anim.rs"]
mod anim;
#[path = "../src/gfx.rs"]
mod gfx;
#[path = "../src/i18n.rs"]
mod i18n;
#[path = "../src/objets.rs"]
mod objets;
#[path = "../src/plume.rs"]
mod plume;
#[path = "../src/tableaux/mod.rs"]
mod tableaux;

use macroquad::prelude::*;

use gfx::*;
use plume::*;
use tableaux::*;

/// Le coin de la scène dans la page, comme dans l'appli d'essai des boîtes.
const COIN: Vec2 = vec2(36.0, 190.0);

#[cfg(target_arch = "wasm32")]
mod page {
    extern "C" {
        /// La valeur `i` demandée par la page, ou rien (NaN) quand on joue.
        fn essai(i: i32) -> f32;
    }
    pub fn lit(i: i32) -> Option<f32> {
        Some(unsafe { essai(i) }).filter(|v| !v.is_nan())
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn lit(_: i32) -> Option<f32> {
        None
    }
}

fn conf() -> Conf {
    Conf { window_title: "Notoca, tableaux".to_owned(), window_width: 450, window_height: 1000, high_dpi: true, sample_count: 4, ..Default::default() }
}

fn bouton(f: &Font, r: Rect, txt: &str, plein: bool) -> bool {
    let m = souris();
    let (fond, encre) = if plein { (hex(0xE0663E), WHITE) } else { (hex(0xFFFAF0), hex(0x382C23)) };
    rrect(r.x, r.y + 5.0, r.w, r.h, 20.0, Color::new(0.0, 0.0, 0.1, 0.14));
    rrect(r.x, r.y, r.w, r.h, 20.0, fond);
    text_c(f, txt, r.center().x, r.center().y, fit_size(f, txt, 30.0, r.w - 16.0), encre);
    is_mouse_button_pressed(MouseButton::Left) && r.contains(m)
}

fn vue() -> Rect {
    let (sw, sh) = (screen_width().max(1.0), screen_height().max(1.0));
    let s = (sw / V_W).min(sh / V_H);
    let (l, h) = (sw / s, sh / s);
    Rect::new((V_W - l) * 0.5, (V_H - h) * 0.5, l, h)
}

fn camera() -> Camera2D {
    let mut c = Camera2D::from_display_rect(vue());
    c.zoom.y = -c.zoom.y;
    c
}

fn souris() -> Vec2 {
    camera().screen_to_world(Vec2::from(mouse_position()))
}

fn fond() {
    terrain(&[vec2(-400.0, -200.0), vec2(1200.0, -200.0)], 1500.0, hex(0xDCEAF2), hex(0xF4EEDC));
}

/// Le cadre blanc d'une image encadrée, sous la scène ; `coins` se dessine par-dessus.
fn cadre(c: Vec2, g: f32) {
    let (l, h) = (L * g, H * g);
    rrect(c.x - 10.0 * g, c.y - 2.0 * g, l + 20.0 * g, h + 20.0 * g, 34.0 * g, Color::new(0.0, 0.0, 0.1, 0.14));
    rrect(c.x - 10.0 * g, c.y - 10.0 * g, l + 20.0 * g, h + 20.0 * g, 34.0 * g, WHITE);
}

fn page_tableau(f: &Font, s: &Scene, e: &Etat) {
    text_c(f, s.nom, V_W * 0.5, 66.0, fit_size(f, s.nom, 56.0, 440.0), hex(0x382C23));
    let compte = format!("{} boîtes sur 30", e.total());
    text_c(f, &compte, V_W * 0.5, 132.0, fit_size(f, &compte, 30.0, V_W - 80.0), alpha(hex(0x382C23), 0.75));
    cadre(COIN, 1.0);
    s.dessine(f, COIN, 1.0, e, vue());
    coins(COIN, 1.0);
}

/// Les dix noms, sous la scène.
fn noms(f: &Font, s: &Scene) {
    let r = Rect::new(36.0, 1020.0, 648.0, 268.0);
    rrect(r.x, r.y + 6.0, r.w, r.h, 30.0, Color::new(0.0, 0.0, 0.1, 0.14));
    rrect(r.x, r.y, r.w, r.h, 30.0, hex(0xFFFAF0));
    for (i, o) in s.objets.iter().enumerate() {
        let (x, y) = (r.x + 34.0 + 316.0 * (i / 5) as f32, r.y + 38.0 + 48.0 * (i % 5) as f32);
        text_c(f, &(i + 1).to_string(), x + 12.0, y, 26.0, hex(0xE0663E));
        draw_text_left(f, o.nom, x + 40.0, y, fit_size(f, o.nom, 28.0, 250.0), hex(0x382C23));
    }
}

/// Les objets un par un, en grand, pour juger du trait.
fn planche(f: &Font, s: &Scene, boites: u8, t: f32, debut: usize) {
    clear_background(hex(s.vide[0].0));
    let e = Etat::new([boites; 10], t, false);
    for k in 0..4 {
        let i = debut + k;
        if i >= 10 {
            break;
        }
        let o = &s.objets[i];
        let c = vec2(190.0 + 340.0 * (k % 2) as f32, 380.0 + 620.0 * (k / 2) as f32 + 100.0);
        let g = (320.0 / o.l).min(480.0 / o.h);
        dessine_objet(f, o, i, c, g, boites, 1.0, 0.0, &e, s);
        text_c(f, o.nom, c.x, c.y + 60.0, 30.0, hex(0xFFFFFF));
    }
}

/// Un objet dans ses quatre états, sur un morceau de sa scène.
fn quatre_etats(f: &Font, s: &Scene, i: usize, t: f32) {
    fond();
    for b in 0..4u8 {
        let mut e = Etat::new([0; 10], t, false);
        e.boites[i] = b;
        let g = 0.55;
        let c = vec2(6.0 + 356.0 * (b % 2) as f32, 60.0 + 480.0 * (b / 2) as f32);
        s.dessine(f, c, g, &e, vue());
    }
}

#[macroquad::main(conf)]
async fn main() {
    let f = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/LilitaOne-Regular.ttf")).expect("police");
    let (mut k, mut mode) = (0usize, 3u8);
    let mut e = Etat::new([3; 10], 0.0, false);
    loop {
        clear_background(hex(0xF4EEDC));
        set_camera(&camera());
        if let Some(scene) = page::lit(0) {
            // La page tient l'horloge : la même demande donne la même image.
            let v = |i: i32| page::lit(i).unwrap_or(0.0);
            let Some(s) = TABLEAUX[scene as usize % 20] else {
                next_frame().await;
                continue;
            };
            let mut e = Etat::new([0; 10], v(1), v(23) > 0.0);
            e.premier = scene as usize % 5 * 10;
            for i in 0..10 {
                e.boites[i] = v(3 + i as i32) as u8;
                e.depuis[i] = v(13 + i as i32);
                e.avant[i] = e.boites[i].saturating_sub(1);
            }
            match v(2) as i32 {
                1 => planche(&f, s, e.boites[0], e.t, v(24) as usize),
                2 => quatre_etats(&f, s, v(24) as usize, e.t),
                3 => {
                    // Mesure : la scène entière, plusieurs fois par image.
                    fond();
                    for _ in 0..v(24) as usize {
                        s.dessine(&f, COIN, 1.0, &e, vue());
                    }
                }
                _ => {
                    fond();
                    page_tableau(&f, s, &e);
                    noms(&f, s);
                }
            }
            next_frame().await;
            continue;
        }
        fond();
        e.avance(get_frame_time().clamp(0.0, 0.1));
        let s = TABLEAUX[k].unwrap_or(&petit_moulin::SCENE);
        page_tableau(&f, s, &e);
        if is_mouse_button_pressed(MouseButton::Left) {
            let m = souris() - COIN;
            if let Some(i) = s.ordre.iter().rev().copied().find(|&i| s.zone(i).contains(m)) {
                let b = (e.boites[i] + 1) % 4;
                e.gagne(i, b);
            }
        }
        for (j, txt) in ["Vide", "Esquisse", "Couleurs", "Animé", "Mélange"].into_iter().enumerate() {
            if bouton(&f, Rect::new(36.0 + 131.0 * j as f32, 1026.0, 122.0, 66.0), txt, mode as usize == j) {
                mode = j as u8;
                let b = std::array::from_fn(|i| if j == 4 { [3, 0, 2, 1, 3, 2, 0, 3, 1, 2][i] } else { j as u8 });
                e = Etat::new(b, e.t, false);
                e.depuis = [0.0; 10];
                e.premier = k % 5 * 10;
            }
        }
        // Les vingt places, une ligne par campagne ; les tableaux à venir restent pâles.
        for (j, s2) in TABLEAUX.iter().enumerate() {
            let r = Rect::new(36.0 + 131.0 * (j % 5) as f32, 1104.0 + 44.0 * (j / 5) as f32, 122.0, 38.0);
            match s2 {
                Some(s2) if bouton(&f, r, s2.nom, j == k) => {
                    k = j;
                    e.premier = k % 5 * 10;
                }
                Some(_) => {}
                None => rrect(r.x, r.y, r.w, r.h, 19.0, alpha(WHITE, 0.4)),
            }
        }
        next_frame().await
    }
}
