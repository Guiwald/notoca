//! Le tableau « Le Pré » : une scène de dix objets, un par niveau de 1 à 10. Pas gagné : une silhouette en
//! pointillés. Boîte menthe : l'objet arrive, en esquisse. Boîte lilas : il prend ses couleurs. Boîte dorée : il
//! s'anime et brille. Les objets sont dans `objets.rs`.

use macroquad::prelude::*;

use crate::anim::{part, ressort, sort};
use crate::boites;
use crate::gfx::*;
use crate::i18n::{fill, tr, T};
use crate::objets::{self, Objet, OBJETS};
use crate::plume::*;
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::{self, Universe};
use crate::Ctx;
use regions::campaign::Skill;

/// Le cadre de la scène, dont le repère va de (0, 0) à (648, 800).
const CADRE: Rect = Rect { x: 36.0, y: 190.0, w: 648.0, h: 800.0 };

/// Sous la scène : la légende, ou l'objet touché.
const FICHE: Rect = Rect { x: 36.0, y: 1020.0, w: 648.0, h: 188.0 };

struct Place {
    /// Le pied de l'objet dans la scène, et son échelle.
    x: f32,
    y: f32,
    g: f32,
    ciel: bool,
}

const fn place(x: f32, y: f32, g: f32, ciel: bool) -> Place {
    Place { x, y, g, ciel }
}

/// Dans l'ordre des niveaux.
const PLACES: [Place; 10] = [
    place(124.0, 548.0, 1.0, false),
    place(352.0, 520.0, 0.95, false),
    place(80.0, 712.0, 0.95, false),
    place(408.0, 778.0, 0.88, false),
    place(112.0, 186.0, 0.96, true),
    place(520.0, 664.0, 0.84, false),
    place(318.0, 262.0, 0.95, true),
    place(546.0, 402.0, 0.92, false),
    place(236.0, 652.0, 0.82, false),
    place(206.0, 782.0, 0.95, false),
];

/// Du fond vers l'avant.
const ORDRE: [usize; 10] = [4, 6, 7, 1, 0, 8, 5, 2, 3, 9];

pub struct Tableau {
    t: f32,
    /// L'objet touché, et quand.
    choisi: Option<(usize, f32)>,
    /// Après une ouverture : l'objet qui vient de changer, et ses boîtes d'avant.
    arrive: Option<(usize, u8)>,
    sonne: bool,
}

pub enum Action {
    None,
    Retour,
    Niveau(usize),
}

/// L'instant où l'objet qui vient d'être gagné change sous les yeux.
const ARRIVE_A: f32 = 0.55;

impl Tableau {
    pub fn new(arrive: Option<(usize, u8)>) -> Tableau {
        Tableau { t: 0.0, choisi: None, arrive, sonne: false }
    }

    fn pied(i: usize) -> Vec2 {
        vec2(CADRE.x + PLACES[i].x, CADRE.y + PLACES[i].y)
    }

    fn zone(i: usize) -> Rect {
        let (o, p) = (&OBJETS[i], Self::pied(i));
        let g = PLACES[i].g;
        Rect::new(p.x - o.l * g * 0.5, p.y - o.h * g, o.l * g, o.h * g + 6.0)
    }

    pub fn ecran(&mut self, ctx: &mut Ctx, inp: &Input, view: Rect, u: &Universe) -> Action {
        let calme = ctx.save.reduce_motion;
        self.t += get_frame_time().clamp(0.0, 0.1);
        if let Some((i, _)) = self.arrive {
            if !self.sonne && self.t >= ARRIVE_A {
                self.sonne = true;
                let etat = ctx.save.level_stars(Skill::Easy, i);
                ctx.audio.play(if etat >= 3 { Sfx::Unlock } else { Sfx::Star });
                ctx.save.vibre(if etat >= 3 { 30 } else { 18 });
                self.choisi = Some((i, self.t));
            }
            if inp.pressed && self.t < ARRIVE_A {
                // Un toucher n'attend pas.
                self.t = ARRIVE_A;
            }
        }
        univers::draw_background(u, view, if calme { 0.0 } else { self.t });
        let mut action = Action::None;
        if crate::back_button(ctx, inp, u) {
            action = Action::Retour;
        }
        // Le plus en avant d'abord : c'est lui qu'on touche.
        if ui::clicked(inp, CADRE) {
            let touche = ORDRE.iter().rev().copied().find(|&i| Self::zone(i).contains(inp.pos));
            if let Some(i) = touche {
                ctx.audio.play(Sfx::Click);
                self.choisi = Some((i, self.t));
            } else {
                self.choisi = None;
            }
        }
        if let Some((i, _)) = self.choisi {
            if ui::clicked(inp, bouton_niveau()) {
                ctx.audio.play(Sfx::Click);
                action = Action::Niveau(i);
            }
        }
        self.dessine(ctx, inp, u);
        action
    }

    pub fn dessine(&self, ctx: &Ctx, inp: &Input, u: &Universe) {
        let f = &ctx.fonts.main;
        let calme = ctx.save.reduce_motion;
        let total: u32 = (0..10).map(|i| ctx.save.level_stars(Skill::Easy, i) as u32).sum();
        let titre = tr(ctx.lang, T::UniPre);
        text_c(f, titre, V_W * 0.5, 66.0, fit_size(f, titre, 56.0, 440.0), u.ink);
        let compte = fill(tr(ctx.lang, T::TableauCompte), &[&total.to_string()]);
        text_c(f, &compte, V_W * 0.5, 132.0, fit_size(f, &compte, 30.0, V_W - 80.0), alpha(u.ink, 0.75));
        // Le cadre, comme une image encadrée de blanc.
        let c = CADRE;
        rrect(c.x - 10.0, c.y - 2.0, c.w + 20.0, c.h + 20.0, 34.0, Color::new(0.0, 0.0, 0.1, 0.14));
        rrect(c.x - 10.0, c.y - 10.0, c.w + 20.0, c.h + 20.0, 34.0, WHITE);
        self.decor(if calme { 0.0 } else { self.t }, total);
        for i in ORDRE {
            self.objet(ctx, i, calme);
        }
        premier_plan(if calme { 0.0 } else { self.t });
        coins(c, 26.0);
        match self.choisi {
            Some((i, _)) => self.fiche(ctx, inp, u, i),
            None => legende(ctx, u),
        }
    }

    fn decor(&self, t: f32, total: u32) {
        let c = CADRE;
        let q = |x: f32, y: f32| vec2(c.x + x, c.y + y);
        let ligne = |p: &[(f32, f32)]| -> Vec<Vec2> { courbe(p).into_iter().map(|v| q(v.x, v.y)).collect() };
        // Le ciel du matin.
        terrain(&[q(0.0, 0.0), q(c.w, 0.0)], c.y + 250.0, hex(0xB4DDF2), hex(0xDDF0F2));
        terrain(&[q(0.0, 250.0), q(c.w, 250.0)], c.y + 420.0, hex(0xDDF0F2), hex(0xFFF3D6));
        if total == 30 {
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
                ruban(&v, alpha(hex(col), 0.5));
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
    }

    fn objet(&self, ctx: &Ctx, i: usize, calme: bool) {
        let boites = ctx.save.level_stars(Skill::Easy, i).min(3);
        let (o, pl) = (&OBJETS[i], &PLACES[i]);
        let pied = Self::pied(i);
        let phase = i as f32 * 1.37;
        // L'objet qu'on vient de gagner : d'abord comme avant, puis il change.
        let (mut etat, mut coul, mut rebond) = (boites, 1.0, 0.0);
        let mut fete = None;
        if let Some((_, avant)) = self.arrive.filter(|a| a.0 == i) {
            let k = self.t - ARRIVE_A;
            if k < 0.0 {
                etat = avant.min(boites);
            } else {
                if boites >= 2 && avant < 2 && !calme {
                    coul = sort(part(k, 0.05, 0.7));
                }
                rebond = if calme { 0.0 } else { 0.2 * ressort(k, 0.32, 260.0) };
                fete = Some(k);
            }
        }
        if let Some((_, t0)) = self.choisi.filter(|c| c.0 == i && self.arrive.map_or(true, |a| a.0 != i || self.t > c.1 + 0.05)) {
            if !calme && self.arrive.map_or(true, |a| a.0 != i) {
                rebond += 0.09 * ressort(self.t - t0, 0.3, 320.0);
            }
        }
        let vie = (etat >= 3 && !calme).then_some(self.t + phase);
        let (sx, sy) = (1.0 + 0.5 * rebond, 1.0 - rebond);
        let plume = |mode: Mode| Plume::new(pied, pl.g, mode).plie(Vec2::ZERO, 0.0, sx, sy);
        if etat == 0 {
            // Une silhouette en pointillés, qui attend.
            let (fond, bord) = if pl.ciel { (hex(0xE7F4F6), hex(0x93B2C0)) } else { (hex(0xD2E9BC), hex(0x7FA36A)) };
            (o.dessin)(&plume(Mode::Contour { ep: 7.0, col: bord, tirets: true }), None);
            (o.dessin)(&plume(Mode::Aplat(fond)), None);
            let c = numero(i);
            text_c(&ctx.fonts.main, &(i + 1).to_string(), pied.x + c.x * pl.g, pied.y + c.y * pl.g, 34.0, bord);
            return;
        }
        if !pl.ciel {
            draw_ellipse(pied.x, pied.y - 1.0, o.l * pl.g * 0.42, 9.0, 0.0, Color::new(0.1, 0.2, 0.05, 0.16));
        }
        if i == 6 {
            self.ficelle(pied, pl.g, vie, etat);
        }
        if etat >= 3 {
            let k = if calme { 0.5 } else { 0.5 + 0.5 * (self.t * 1.7 + phase).sin() };
            (o.dessin)(&plume(Mode::Contour { ep: 13.0 + 4.0 * k, col: mix(hex(0xFFE28A), hex(0xFFF4C8), k), tirets: false }), vie);
        }
        (o.dessin)(&plume(Mode::Peint(if etat == 1 { 0.0 } else { coul })), vie);
        if etat >= 3 {
            eclats(pied, o, pl.g, self.t + phase, calme);
        }
        if let Some(k) = fete.filter(|k| *k < 0.8 && !calme) {
            let c = pied - vec2(0.0, o.h * pl.g * 0.5);
            let r = o.h.max(o.l) * pl.g * 0.5;
            for j in 0..12 {
                let a = j as f32 / 12.0 * std::f32::consts::TAU + 0.2;
                let q = sort(part(k, 0.0, 0.7));
                eclat(c + vec2(a.cos(), a.sin()) * (r * 0.6 + 70.0 * q), 13.0 * (1.0 - q) + 2.0, if j % 2 == 0 { hex(0xFFD45E) } else { WHITE });
            }
        }
    }

    /// La ficelle du cerf-volant, jusqu'à un piquet entre le pommier et la maisonnette.
    fn ficelle(&self, pied: Vec2, g: f32, vie: Option<f32>, etat: u8) {
        let (d, rot) = objets::volant(vie);
        let bas = objets::VOLANT - vec2(0.0, -140.0);
        let (s, c) = rot.sin_cos();
        let a = pied + (vec2(0.0, -140.0) + d + vec2(bas.x * c - bas.y * s, bas.x * s + bas.y * c)) * g;
        let b = vec2(CADRE.x + 208.0, CADRE.y + 520.0);
        let col = if etat == 1 { hex(0xC9C0AE) } else { hex(0x8A7259) };
        let mut avant = a;
        for i in 1..=18 {
            let k = i as f32 / 18.0;
            let p = a.lerp(b, k) + vec2(0.0, 20.0 * (k * std::f32::consts::PI).sin());
            draw_line(avant.x, avant.y, p.x, p.y, 2.0, col);
            avant = p;
        }
        draw_line(b.x, b.y + 13.0, b.x + 2.0, b.y - 6.0, 6.0, col);
    }

    /// L'objet touché : son nom, ses boîtes, et le chemin vers son niveau.
    fn fiche(&self, ctx: &Ctx, inp: &Input, u: &Universe, i: usize) {
        let f = &ctx.fonts.main;
        let n = ctx.save.level_stars(Skill::Easy, i);
        let r = FICHE;
        rrect(r.x, r.y + 6.0, r.w, r.h, 30.0, Color::new(0.0, 0.0, 0.1, 0.14));
        rrect(r.x, r.y, r.w, r.h, 30.0, u.panel);
        let nom = if n == 0 { tr(ctx.lang, T::ObjAttend) } else { tr(ctx.lang, OBJETS[i].nom) };
        text_c(f, nom, V_W * 0.5, r.y + 46.0, fit_size(f, nom, 38.0, r.w - 60.0), u.ink);
        for b in 1..=3u8 {
            boites::icone(b, vec2(r.x + 78.0 + (b - 1) as f32 * 84.0, r.y + 160.0), 60.0, b <= n, u.panel, u.ink);
        }
        let b = bouton_niveau();
        ui::text_button(inp, ctx, b, &fill(tr(ctx.lang, T::LevelN), &[&(i + 1).to_string()]), u.accent, u.on_accent);
    }
}

fn bouton_niveau() -> Rect {
    Rect::new(372.0, 1104.0, 284.0, 84.0)
}

/// Où écrire le numéro du niveau dans une silhouette.
fn numero(i: usize) -> Vec2 {
    [vec2(0.0, -172.0), vec2(0.0, -122.0), vec2(2.0, -130.0), vec2(-10.0, -100.0), vec2(0.0, -75.0), vec2(-20.0, -28.0), vec2(0.0, -146.0), vec2(0.0, -76.0), vec2(0.0, -76.0), vec2(-18.0, -44.0)][i]
}

/// Les éclats d'un objet doré, chacun à son tour.
pub fn eclats(pied: Vec2, o: &Objet, g: f32, t: f32, calme: bool) {
    for (k, (x, y, r)) in [(-0.46, 0.72, 13.0), (0.5, 0.9, 15.0), (0.44, 0.34, 11.0), (-0.3, 1.02, 10.0), (0.06, 0.55, 12.0)].into_iter().enumerate() {
        let e = if calme {
            if k < 3 { 0.8 } else { 0.0 }
        } else {
            ((t * 0.42 + k as f32 * 0.2).fract() * std::f32::consts::PI * 2.4).sin().max(0.0) * f32::from((t * 0.42 + k as f32 * 0.2).fract() < 0.4167)
        };
        if e > 0.05 {
            let c = pied + vec2(x * o.l * g, -y * o.h * g);
            eclat(c, (r + 3.0) * e, alpha(hex(0xF2A93B), 0.55));
            eclat(c, r * e, hex(0xFFF3B0));
        }
    }
}

/// Les brins d'herbe tout devant.
fn premier_plan(t: f32) {
    let c = CADRE;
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

/// Les quatre coins arrondis de l'image, pris dans le blanc du cadre.
fn coins(c: Rect, r: f32) {
    for (x, y, sx, sy) in [(c.x, c.y, 1.0, 1.0), (c.right(), c.y, -1.0, 1.0), (c.x, c.bottom(), 1.0, -1.0), (c.right(), c.bottom(), -1.0, -1.0)] {
        let coin = vec2(x - sx, y - sy);
        let m = vec2(x + sx * r, y + sy * r);
        let p = |k: i32| {
            let a = std::f32::consts::FRAC_PI_2 * k as f32 / 10.0;
            m - vec2(sx * a.cos(), sy * a.sin()) * r
        };
        for k in 0..10 {
            draw_triangle(coin, p(k), p(k + 1), WHITE);
        }
        draw_triangle(coin, p(0), vec2(x - sx, y + sy * r), WHITE);
        draw_triangle(coin, p(10), vec2(x + sx * r, y - sy), WHITE);
    }
}

/// Sous la scène : ce que fait chaque boîte.
fn legende(ctx: &Ctx, u: &Universe) {
    let f = &ctx.fonts.main;
    let r = FICHE;
    rrect(r.x, r.y + 6.0, r.w, r.h, 30.0, Color::new(0.0, 0.0, 0.1, 0.14));
    rrect(r.x, r.y, r.w, r.h, 30.0, u.panel);
    for (k, cle) in [T::TableauMenthe, T::TableauLilas, T::TableauDoree].into_iter().enumerate() {
        let y = r.y + 36.0 + k as f32 * 58.0;
        boites::icone(k as u8 + 1, vec2(r.x + 92.0, y + 22.0), 46.0, true, u.panel, u.ink);
        let txt = tr(ctx.lang, cle);
        draw_text_left(f, txt, r.x + 152.0, y, fit_size(f, txt, 31.0, r.w - 190.0), u.ink);
    }
}
