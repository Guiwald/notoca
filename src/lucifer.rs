//! Lucifer (verdict §7.3) : « porteur de lumière ». La mise en scène de l'étoile du matin : la nuit qui
//! tombe, trois flammes pour vies, une étoile par pièce juste, l'aube à la victoire ; les numéros en
//! chiffres romains, le sceau tiré de la solution ; et le Livre des aurores.

use macroquad::prelude::*;

use regions::campaign::Level;

use crate::gfx::*;
use crate::i18n::{tr, T};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::Universe;
use crate::Ctx;

/// La nuit : #0B1030.
pub const NIGHT: Color = Color::new(11.0 / 255.0, 16.0 / 255.0, 48.0 / 255.0, 1.0);
/// L'aube : #F6B98A.
pub const DAWN: Color = Color::new(246.0 / 255.0, 185.0 / 255.0, 138.0 / 255.0, 1.0);
/// Les flammes des vies : #FFC86B.
pub const FLAME: Color = Color::new(1.0, 200.0 / 255.0, 107.0 / 255.0, 1.0);

/// Le nombre en chiffres romains (1 à 3 999).
pub fn roman(mut n: u32) -> String {
    let table = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    let mut s = String::new();
    for (v, r) in table {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

/// Le sceau d'une grille : ses pièces, rangées par ligne, posées sur un cercle selon leur colonne et reliées
/// dans l'ordre des lignes. Chaque grille a le sien ; rien à traduire.
pub fn draw_seal(level: &Level, c: Vec2, r: f32, col: Color, k: f32) {
    let n = level.p.n as usize;
    let mut sol: Vec<usize> = level.p.solution.iter().map(|&i| i as usize).collect();
    sol.sort();
    let pts: Vec<Vec2> = sol
        .iter()
        .map(|&i| {
            let (row, cc) = (i / n, i % n);
            // L'angle suit la colonne ; le rayon respire un peu avec la ligne, pour les grilles à deux pièces.
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * (cc as f32 + 0.5 * (row % 2) as f32 * (level.p.k as f32 - 1.0)) / n as f32;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    let th = (r * 0.035).max(1.5);
    draw_circle_lines(c.x, c.y, r * 1.12, th, alpha(col, 0.6 * k));
    let shown = ((pts.len() as f32) * k).ceil() as usize;
    for w in 0..shown.min(pts.len()) {
        let a = pts[w];
        let b = pts[(w + 1) % pts.len()];
        draw_line(a.x, a.y, b.x, b.y, th, alpha(col, 0.85 * k));
    }
    for p in pts.iter().take(shown) {
        draw_circle(p.x, p.y, th * 1.8, alpha(col, k));
    }
}

/// Une flamme de vie ; `life` de 1 (vive) à 0 (éteinte).
pub fn draw_flame(c: Vec2, s: f32, life: f32, t: f32) {
    if life <= 0.0 {
        // La mèche, éteinte.
        draw_line(c.x, c.y + s * 0.4, c.x, c.y + s * 0.1, 3.0, Color::new(0.5, 0.5, 0.55, 0.6));
        return;
    }
    let flick = 1.0 + 0.06 * (t * 9.0).sin() + 0.04 * (t * 13.7).sin();
    let h = s * life * flick;
    let base = c + vec2(0.0, s * 0.3);
    draw_circle(base.x, base.y, h * 0.42, Color::new(1.0, 0.55, 0.2, 0.25));
    draw_circle(base.x, base.y - h * 0.05, h * 0.34, FLAME);
    draw_triangle(base + vec2(-h * 0.33, -h * 0.12), base + vec2(h * 0.33, -h * 0.12), base + vec2(h * 0.05 * (t * 5.0).sin(), -h * 1.05), FLAME);
    draw_circle(base.x, base.y + h * 0.02, h * 0.16, Color::new(1.0, 0.95, 0.8, 1.0));
}

/// L'étoile du matin : 4 branches, blanche.
pub fn draw_morning_star(c: Vec2, r: f32, a: f32) {
    draw_circle(c.x, c.y, r * 0.9, Color::new(1.0, 1.0, 1.0, 0.18 * a));
    for k in 0..4 {
        let ang = k as f32 * std::f32::consts::FRAC_PI_2;
        let d = vec2(ang.cos(), ang.sin());
        let side = vec2(-d.y, d.x) * r * 0.16;
        draw_triangle(c + side, c - side, c + d * r, Color::new(1.0, 1.0, 1.0, a));
    }
    draw_circle(c.x, c.y, r * 0.18, Color::new(1.0, 1.0, 1.0, a));
}

/// Les étoiles du ciel, une par pièce juste, autour du plateau : leurs places, tirées de la case.
pub fn sky_star(i: usize, view: Rect, board: Rect) -> Vec2 {
    let h = (i as u32).wrapping_mul(2_654_435_761);
    let fx = (h % 1000) as f32 / 1000.0;
    let fy = ((h / 1000) % 1000) as f32 / 1000.0;
    // En haut (sous l'en-tête) ou en bas (sous les outils), jamais sur le plateau.
    if h % 2 == 0 {
        vec2(view.x + 20.0 + fx * (view.w - 40.0), view.y + 20.0 + fy * 40.0)
    } else {
        vec2(view.x + 20.0 + fx * (view.w - 40.0), board.bottom() + 210.0 + fy * (view.bottom() - board.bottom() - 240.0).max(40.0))
    }
}

/// Le Livre des aurores : une page par grille vaincue (sceau, date, tentatives, temps), en grille de 30.
pub fn book(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &Universe, page: &mut usize) -> bool {
    draw_rectangle(view.x, view.y, view.w, view.h, NIGHT);
    let f = &ctx.fonts.main;
    let ink = Color::new(0.93, 0.92, 0.88, 1.0);
    ui::round_button(inp, vec2(64.0, 70.0), 40.0, Color::new(0.18, 0.2, 0.36, 1.0), |c| icon_arrow(c, 18.0, ink, true));
    if ui::round_button_clicked(inp, vec2(64.0, 70.0), 40.0) {
        ctx.audio.play(Sfx::Click);
        return true;
    }
    text_c(f, tr(ctx.lang, T::Book), V_W * 0.5, 70.0, 48.0, ink);
    let levels = &ctx.campaigns[regions::campaign::Skill::Lucifer.index()];
    let per = 12;
    let pages = levels.len().div_ceil(per);
    *page = (*page).min(pages.saturating_sub(1));
    for k in 0..per {
        let i = *page * per + k;
        if i >= levels.len() {
            break;
        }
        let r = Rect::new(40.0 + (k % 3) as f32 * 216.0, 150.0 + (k / 3) as f32 * 250.0, 204.0, 236.0);
        let won_day = ctx.save.luc_won.get(i).copied().unwrap_or(0);
        let tries = ctx.save.lucifer_tries_shown(i);
        let golden = ctx.save.lucifer_golden(i);
        rrect(r.x, r.y, r.w, r.h, 22.0, Color::new(1.0, 1.0, 1.0, if won_day > 0 { 0.1 } else { 0.04 }));
        if golden {
            draw_rectangle_lines(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, 4.0, rgb(242, 194, 48));
        }
        text_c(f, &roman(i as u32 + 1), r.center().x, r.y + 34.0, 34.0, if won_day > 0 { ink } else { alpha(ink, 0.45) });
        if won_day > 0 {
            draw_seal(&levels[i], vec2(r.center().x, r.y + 112.0), 50.0, if golden { rgb(242, 194, 48) } else { ink }, 1.0);
            let (y, m, d) = regions::daily::ymd(won_day);
            text_c(f, &format!("{d:02}/{m:02}/{y}"), r.center().x, r.y + 190.0, 22.0, alpha(ink, 0.75));
            let best = ctx.save.level_best(regions::campaign::Skill::Lucifer, i);
            text_c(f, &format!("{} · ×{}", crate::play::fmt_time(best), tries), r.center().x, r.y + 218.0, 22.0, alpha(ink, 0.6));
        } else if tries > 0 {
            text_c(f, &format!("×{tries}"), r.center().x, r.y + 130.0, 30.0, alpha(ink, 0.5));
        } else {
            draw_circle_lines(r.center().x, r.y + 120.0, 40.0, 2.0, alpha(ink, 0.15));
        }
    }
    if pages > 1 {
        let y = 1180.0;
        let c = Color::new(0.18, 0.2, 0.36, 1.0);
        if *page > 0 {
            ui::round_button(inp, vec2(120.0, y), 40.0, c, |p| icon_arrow(p, 18.0, ink, true));
            if ui::round_button_clicked(inp, vec2(120.0, y), 40.0) {
                ctx.audio.play(Sfx::Click);
                *page -= 1;
            }
        }
        if *page + 1 < pages {
            ui::round_button(inp, vec2(V_W - 120.0, y), 40.0, c, |p| icon_arrow(p, 18.0, ink, false));
            if ui::round_button_clicked(inp, vec2(V_W - 120.0, y), 40.0) {
                ctx.audio.play(Sfx::Click);
                *page += 1;
            }
        }
        text_c(f, &format!("{} / {}", *page + 1, pages), V_W * 0.5, y, 30.0, ink);
    }
    let _ = (t, u);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn romans() {
        assert_eq!(roman(1), "I");
        assert_eq!(roman(4), "IV");
        assert_eq!(roman(12), "XII");
        assert_eq!(roman(29), "XXIX");
        assert_eq!(roman(30), "XXX");
    }
}
