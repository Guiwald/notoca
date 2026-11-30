//! L'écran du défi du jour : la grille du jour (ou d'un jour passé, l'archive), son résultat et son message
//! partagé, la série et ses jours de repos, le Collier du mois.

use macroquad::prelude::*;

use regions::campaign::{variant_of, Level};
use regions::daily::{self, Pearl, Shared};

use crate::gfx::*;
use crate::i18n::{fill, tr, T};
use crate::save::DayResult;
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::Universe;
use crate::Ctx;

/// L'écran : le jour regardé (aujourd'hui, ou un jour de l'archive).
pub struct DailyHub {
    pub day: u32,
}

pub enum DailyAction {
    None,
    Back,
    Play(u32),
    /// Le calendrier du mois de ce jour.
    Calendar(u32),
}

/// Couleurs des perles (verdict §5.4) : sans médaille, bronze, argent, or.
pub const PEARLS: [Color; 4] = [hex_c(0xF2EFE8), hex_c(0xC98A4B), hex_c(0xC0C6CF), hex_c(0xE7B83A)];

const fn hex_c(v: u32) -> Color {
    Color::new(((v >> 16) & 0xFF) as f32 / 255.0, ((v >> 8) & 0xFF) as f32 / 255.0, (v & 0xFF) as f32 / 255.0, 1.0)
}

/// Les jours dont le défi a été fini le jour même.
pub fn on_time_days(results: &[DayResult]) -> Vec<u32> {
    results.iter().filter(|r| !r.late()).map(|r| r.day).collect()
}

/// Le message partagé d'un défi fini.
pub fn share_text(results: &[DayResult], r: &DayResult, level: &Level) -> String {
    let streak = daily::streak(&on_time_days(results), r.day).current;
    daily::share_text(&Shared {
        number: daily::number(r.day),
        n: level.p.n,
        variant: variant_of(&level.p),
        late: r.late(),
        secs: r.secs,
        medal: r.medal,
        errors: r.errors,
        hints: r.hints,
        auto_cross: r.auto_cross,
        marks: r.marks.clone(),
        streak,
    })
}

/// Partage le message et le dit en un mot (feuille de partage ouverte, ou texte copié).
pub fn share(ctx: &mut Ctx, text: &str) {
    match crate::platform::share(text) {
        crate::platform::Shared::Copied => ctx.toast = Some((tr(ctx.lang, T::Copied).to_string(), 0.0)),
        crate::platform::Shared::Failed => ctx.toast = Some((tr(ctx.lang, T::ShareFailed).to_string(), 0.0)),
        crate::platform::Shared::Opened => {}
    }
}

/// Une petite flamme (la série) : une goutte ronde en bas, pointue en haut, et un cœur clair.
pub fn icon_flame(c: Vec2, s: f32, col: Color) {
    let base = c + vec2(0.0, s * 0.25);
    draw_circle(base.x, base.y, s * 0.62, col);
    draw_triangle(base + vec2(-s * 0.6, -s * 0.15), base + vec2(s * 0.6, -s * 0.15), c + vec2(s * 0.12, -s * 1.05), col);
    draw_circle(base.x, base.y + s * 0.08, s * 0.3, mix(col, WHITE, 0.55));
}

/// Une perle du collier.
pub fn draw_pearl(c: Vec2, r: f32, p: Pearl, ink: Color) {
    match p {
        Pearl::Empty => draw_circle_lines(c.x, c.y, r * 0.8, 2.0, alpha(ink, 0.25)),
        Pearl::Knot => {
            draw_circle_lines(c.x, c.y, r * 0.45, 3.0, alpha(ink, 0.55));
            draw_line(c.x - r * 0.6, c.y + r * 0.5, c.x + r * 0.6, c.y - r * 0.5, 3.0, alpha(ink, 0.55));
        }
        Pearl::Shiny(m) | Pearl::Matte(m) => {
            let col = PEARLS[m.min(3) as usize];
            let matte = matches!(p, Pearl::Matte(_));
            draw_circle(c.x, c.y + r * 0.12, r, Color::new(0.0, 0.0, 0.1, 0.2));
            draw_circle(c.x, c.y, r, if matte { mix(col, Color::new(0.6, 0.6, 0.6, 1.0), 0.35) } else { col });
            draw_circle_lines(c.x, c.y, r, 1.5, alpha(ink, 0.35));
            if !matte {
                draw_circle(c.x - r * 0.32, c.y - r * 0.32, r * 0.28, alpha(WHITE, 0.85));
            }
        }
    }
}

/// Le collier d'un mois : les perles le long d'un arc.
pub fn draw_necklace(neck: &[Pearl], center: Vec2, radius: f32, ink: Color) {
    let n = neck.len().max(1);
    let (a0, a1) = (std::f32::consts::PI * 0.12, std::f32::consts::PI * 0.88);
    let mut last: Option<Vec2> = None;
    for (i, &p) in neck.iter().enumerate() {
        let a = a0 + (a1 - a0) * (i as f32 + 0.5) / n as f32;
        let c = center + vec2(-a.cos() * radius, a.sin() * radius * 0.55);
        if let Some(l) = last {
            draw_line(l.x, l.y, c.x, c.y, 2.0, alpha(ink, 0.3));
        }
        last = Some(c);
        draw_pearl(c, 11.0, p, ink);
    }
}

pub fn hub(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &Universe, h: &mut DailyHub) -> DailyAction {
    crate::univers::draw_background(u, view, t);
    let font = ctx.fonts.main.clone();
    let f = &font;
    if crate::back_button(ctx, inp, u) {
        return DailyAction::Back;
    }
    text_c(f, tr(ctx.lang, T::Daily), V_W * 0.5, 70.0, 52.0, u.ink);
    let today = crate::platform::today();
    let Some(level) = daily::level(&ctx.daily, today.max(daily::DAY0)) else {
        text_c(f, tr(ctx.lang, T::Soon), V_W * 0.5, 400.0, 40.0, u.ink);
        return DailyAction::None;
    };
    if today < daily::DAY0 {
        // Avant le premier défi : sa date, et rien à jouer.
        let (y, m, d) = daily::ymd(daily::DAY0);
        let msg = format!("#1 · {:02}/{:02}/{} · {}", d, m, y, tr(ctx.lang, T::Soon));
        text_c(f, &msg, V_W * 0.5, 400.0, 40.0, u.ink);
        let _ = level;
        return DailyAction::None;
    }
    // On ne regarde jamais un défi à venir.
    h.day = h.day.clamp(daily::DAY0, today);
    let Some(level) = daily::level(&ctx.daily, h.day) else { return DailyAction::None };
    // La carte du jour regardé.
    let card = Rect::new(40.0, 140.0, V_W - 80.0, 690.0);
    rrect(card.x, card.y + 8.0, card.w, card.h, 34.0, Color::new(0.0, 0.0, 0.1, 0.14));
    rrect(card.x, card.y, card.w, card.h, 34.0, u.panel);
    let (y, m, d) = daily::ymd(h.day);
    let head = format!("#{} · {:02}/{:02}/{}", daily::number(h.day), d, m, y);
    text_c(f, &head, V_W * 0.5, card.y + 56.0, 40.0, u.ink);
    // Naviguer dans l'archive.
    let left = vec2(card.x + 56.0, card.y + 56.0);
    let right = vec2(card.right() - 56.0, card.y + 56.0);
    let mut act = DailyAction::None;
    if h.day > daily::DAY0 {
        ui::round_button(inp, left, 30.0, shade(u.panel, 0.94), |c| icon_arrow(c, 13.0, u.ink, true));
        if ui::round_button_clicked(inp, left, 30.0) {
            ctx.audio.play(Sfx::Click);
            h.day -= 1;
        }
    }
    if h.day < today {
        ui::round_button(inp, right, 30.0, shade(u.panel, 0.94), |c| icon_arrow(c, 13.0, u.ink, false));
        if ui::round_button_clicked(inp, right, 30.0) {
            ctx.audio.play(Sfx::Click);
            h.day += 1;
        }
    }
    let n = level.p.n;
    let mut size = format!("{n}×{n}");
    match variant_of(&level.p) {
        1 => size.push_str(" · ×2"),
        2 => size.push_str(&format!(" · {}", tr(ctx.lang, T::VariantKnight))),
        _ => {}
    }
    text_c(f, &size, V_W * 0.5, card.y + 112.0, 30.0, alpha(u.ink, 0.65));
    // L'illustration du jour (la scène du jour de la semaine, ou celle d'une fête), sans un mot.
    crate::illustrations::draw_daily_illustration(Rect::new(card.x + 30.0, card.y + 135.0, card.w - 60.0, 170.0), h.day, t, ctx.save.reduce_motion, !ctx.save.calendar_off);
    let result = ctx.save.daily.iter().find(|r| r.day == h.day).cloned();
    match &result {
        Some(r) => {
            // Le résultat : étoiles, temps et médaille, erreurs et indices.
            if r.auto_cross && r.stars == 0 {
                // Fait avec les croix automatiques : la baguette, pas d'étoiles.
                icon_wand(vec2(V_W * 0.5, card.y + 345.0), 30.0, u.ink);
            } else {
                for s in 0..3 {
                    let c = vec2(V_W * 0.5 + (s as f32 - 1.0) * 90.0, card.y + 345.0);
                    icon_star(c, 34.0, if (s as u8) < r.stars { rgb(255, 196, 40) } else { alpha(u.ink, 0.15) });
                }
            }
            let line = format!("{} · {} · {}", daily::clock(r.secs), fill(tr(ctx.lang, T::Errors), &[&r.errors.to_string()]), fill(tr(ctx.lang, T::HintsN), &[&r.hints.to_string()]));
            text_c(f, &line, V_W * 0.5, card.y + 425.0, fit_size(f, &line, 32.0, card.w - 140.0), u.ink);
            if r.medal > 0 {
                icon_medal(vec2(card.x + 70.0, card.y + 431.0), 20.0, r.medal);
                if r.auto_cross {
                    icon_wand(vec2(card.x + 36.0, card.y + 429.0), 11.0, u.ink);
                }
            }
            if r.late() {
                text_c(f, tr(ctx.lang, T::CaughtUp), V_W * 0.5, card.y + 468.0, 26.0, alpha(u.ink, 0.55));
            }
            if r.replay_best > 0 {
                let line = fill(tr(ctx.lang, T::RedoBest), &[&daily::clock(r.replay_best)]);
                text_c(f, &line, V_W * 0.5, card.y + 503.0, 26.0, alpha(u.ink, 0.6));
            }
            // Partager le résultat officiel ; ou refaire la grille (sans toucher à ce résultat).
            let w = (card.w - 160.0) / 2.0;
            let b = Rect::new(card.x + 60.0, card.bottom() - 150.0, w, 104.0);
            if ui::text_button(inp, ctx, b, tr(ctx.lang, T::Share), u.accent, u.on_accent) {
                ctx.audio.play(Sfx::Click);
                let text = share_text(&ctx.save.daily, r, &level);
                share(ctx, &text);
            }
            let again = Rect::new(b.right() + 40.0, b.y, w, 104.0);
            if ui::text_button(inp, ctx, again, tr(ctx.lang, T::DailyRedo), shade(u.panel, 0.92), u.ink) {
                ctx.audio.play(Sfx::Click);
                act = DailyAction::Play(h.day);
            }
        }
        None => {
            let resume = ctx.save.resume_of(3, h.day).is_some();
            let key = if resume {
                T::Continue
            } else if h.day == today {
                T::DailyPlay
            } else {
                T::DailyCatchUp
            };
            if h.day != today {
                text_wrap_c(f, tr(ctx.lang, T::DailyLateNote), V_W * 0.5, card.y + 335.0, 26.0, card.w - 120.0, alpha(u.ink, 0.6));
            }
            let b = Rect::new(card.x + 70.0, card.bottom() - 170.0, card.w - 140.0, 120.0);
            if ui::text_button(inp, ctx, b, tr(ctx.lang, key), u.accent, u.on_accent) {
                ctx.audio.play(Sfx::Click);
                act = DailyAction::Play(h.day);
            }
        }
    }
    // Le calendrier du mois (ce qui est fait, ce qui reste à rattraper).
    let cal = vec2(card.right() - 40.0, card.bottom() + 70.0);
    ui::round_button(inp, cal, 34.0, u.panel, |c| icon_calendar(c, 20.0, u.ink));
    if ui::round_button_clicked(inp, cal, 34.0) {
        ctx.audio.play(Sfx::Click);
        act = DailyAction::Calendar(h.day);
    }
    // La série et ses repos.
    let st = daily::streak(&on_time_days(&ctx.save.daily), today);
    let sy = card.bottom() + 70.0;
    icon_flame(vec2(V_W * 0.5 - 120.0, sy), 24.0, if st.current > 0 { u.accent } else { alpha(u.ink, 0.25) });
    draw_text_left(f, &st.current.to_string(), V_W * 0.5 - 88.0, sy, 44.0, u.ink);
    let best = fill(tr(ctx.lang, T::BestTime), &[&st.best.to_string()]);
    draw_text_left(f, &best, V_W * 0.5 + 10.0, sy - 14.0, 24.0, alpha(u.ink, 0.6));
    // Repos en réserve : deux petites lunes, pleines ou vides.
    for k in 0..2 {
        let c = vec2(V_W * 0.5 + 24.0 + k as f32 * 34.0, sy + 20.0);
        if (k as u32) < st.rests {
            draw_circle(c.x, c.y, 11.0, alpha(u.ink, 0.7));
            draw_circle(c.x + 5.0, c.y - 3.0, 9.0, u.panel);
        } else {
            draw_circle_lines(c.x, c.y, 11.0, 2.0, alpha(u.ink, 0.25));
        }
    }
    // Le Collier du mois.
    let (ty, tm, _) = daily::ymd(today);
    let res: Vec<(u32, u8, bool)> = ctx.save.daily.iter().map(|r| (r.day, r.medal, r.late())).collect();
    let neck = daily::necklace(ty, tm, &res, today);
    draw_necklace(&neck, vec2(V_W * 0.5, card.bottom() + 135.0), 290.0, u.ink);
    let count = format!("{} / {}", daily::pearls(&neck), daily::NECKLACE_FULL);
    text_c(f, &count, V_W * 0.5, card.bottom() + 340.0, 28.0, alpha(u.ink, 0.6));
    act
}

/// Un petit calendrier : une page, deux anneaux, une grille de jours.
fn icon_calendar(c: Vec2, s: f32, col: Color) {
    draw_rectangle_lines(c.x - s, c.y - s * 0.8, 2.0 * s, 1.8 * s, 3.0, col);
    draw_rectangle(c.x - s, c.y - s * 0.8, 2.0 * s, s * 0.45, col);
    for dx in [-0.5, 0.5] {
        draw_line(c.x + dx * s, c.y - s * 1.05, c.x + dx * s, c.y - s * 0.6, 3.0, col);
    }
    for r in 0..2 {
        for k in 0..3 {
            draw_circle(c.x + (k as f32 - 1.0) * s * 0.6, c.y + s * 0.1 + r as f32 * s * 0.45, s * 0.1, col);
        }
    }
}

/// L'écran du calendrier : un mois de défis. Fait à l'heure : la couleur de sa médaille ; rattrapé : cerclé ;
/// à rattraper : un rond vide ; à venir : grisé. Un toucher ouvre le jour.
pub struct DailyCal {
    pub year: i32,
    pub month: u32,
    /// Le jour du défi d'où l'on vient (le retour y ramène).
    pub from: u32,
}

pub enum CalAction {
    None,
    Back,
    Open(u32),
}

pub fn calendar(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &Universe, c: &mut DailyCal) -> CalAction {
    crate::univers::draw_background(u, view, t);
    let font = ctx.fonts.main.clone();
    let f = &font;
    if crate::back_button(ctx, inp, u) {
        return CalAction::Back;
    }
    let today = crate::platform::today();
    text_c(f, &format!("{:02}/{}", c.month, c.year), V_W * 0.5, 70.0, 52.0, u.ink);
    // Mois précédent, suivant (sans aller avant le premier défi ni après ce mois-ci).
    let (y0, m0, _) = daily::ymd(daily::DAY0);
    let (yt, mt, _) = daily::ymd(today.max(daily::DAY0));
    let prev = vec2(150.0, 70.0);
    let next = vec2(V_W - 150.0, 70.0);
    if (c.year, c.month) > (y0, m0) {
        ui::round_button(inp, prev, 30.0, u.panel, |p| icon_arrow(p, 13.0, u.ink, true));
        if ui::round_button_clicked(inp, prev, 30.0) {
            ctx.audio.play(Sfx::Click);
            if c.month == 1 {
                c.year -= 1;
                c.month = 12;
            } else {
                c.month -= 1;
            }
        }
    }
    if (c.year, c.month) < (yt, mt) {
        ui::round_button(inp, next, 30.0, u.panel, |p| icon_arrow(p, 13.0, u.ink, false));
        if ui::round_button_clicked(inp, next, 30.0) {
            ctx.audio.play(Sfx::Click);
            if c.month == 12 {
                c.year += 1;
                c.month = 1;
            } else {
                c.month += 1;
            }
        }
    }
    let cell = (V_W - 80.0) / 7.0;
    let x0 = 40.0;
    let y0g = 220.0;
    for (k, d) in tr(ctx.lang, T::WeekDays).split(' ').enumerate().take(7) {
        text_c(f, d, x0 + (k as f32 + 0.5) * cell, 170.0, 28.0, alpha(u.ink, 0.6));
    }
    let first = daily::days_from_ymd(c.year, c.month, 1);
    let (ny, nm) = if c.month == 12 { (c.year + 1, 1) } else { (c.year, c.month + 1) };
    let len = daily::days_from_ymd(ny, nm, 1) - first;
    let col0 = daily::weekday(first) as usize;
    let mut act = CalAction::None;
    for i in 0..len {
        let day = first + i;
        let slot = col0 + i as usize;
        let r = Rect::new(x0 + (slot % 7) as f32 * cell + 4.0, y0g + (slot / 7) as f32 * (cell + 8.0), cell - 8.0, cell - 8.0);
        let ctr = r.center();
        let future = day > today || day < daily::DAY0;
        let res = ctx.save.day_result(day).cloned();
        if !future {
            rrect(r.x, r.y, r.w, r.h, 18.0, alpha(u.panel, 0.9));
        }
        if let Some(rs) = &res {
            let colr = match rs.medal {
                3 => rgb(236, 190, 60),
                2 => rgb(190, 196, 206),
                1 => rgb(205, 140, 90),
                _ => alpha(u.ink, 0.45),
            };
            if rs.late() {
                draw_circle_lines(ctr.x, ctr.y, r.w * 0.38, 5.0, colr);
            } else {
                draw_circle(ctr.x, ctr.y, r.w * 0.38, colr);
            }
        } else if !future {
            draw_circle_lines(ctr.x, ctr.y, r.w * 0.38, 2.0, alpha(u.ink, 0.25));
        }
        if day == today {
            draw_rectangle_lines(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 4.0, u.accent);
        }
        let (_, _, dd) = daily::ymd(day);
        text_c(f, &dd.to_string(), ctr.x, ctr.y - 2.0, 30.0, if future { alpha(u.ink, 0.3) } else { u.ink });
        if !future && ui::clicked(inp, r) {
            ctx.audio.play(Sfx::Click);
            act = CalAction::Open(day);
        }
    }
    act
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(day: u32, played_on: u32) -> DayResult {
        DayResult { day, played_on, secs: 167, errors: 1, hints: 0, medal: 2, stars: 2, marks: vec![0, 0, 0, 1, 0, 0, 0, 0, 0], ..Default::default() }
    }

    /// Le message d'un défi fini : la série de ce jour-là (pas celle d'aujourd'hui), et ni série ni 🔥 pour un
    /// défi rattrapé.
    #[test]
    fn share_from_results() {
        let list = daily::load();
        let d0 = daily::DAY0;
        let level = daily::level(&list, d0 + 4).unwrap();
        // Cinq jours d'affilée, le dernier un vendredi (9×9).
        let mut res: Vec<DayResult> = (0..5).map(|k| result(d0 + k, d0 + k)).collect();
        let t = share_text(&res, &res[4], &level);
        assert!(t.starts_with(&format!("Notoca #5 · {n}×{n}\n⏱ 2:47 🥈 · ❌ 1 · 💡 0\n", n = level.p.n)), "{t}");
        assert!(t.ends_with("\n🔥 5"), "{t}");
        // Le même jour partagé plus tard : la série est celle du jour du défi.
        res.push(result(d0 + 9, d0 + 9));
        assert!(share_text(&res, &res[4], &level).ends_with("\n🔥 5"));
        // Rattrapé : ⏳ et pas de série.
        let late = result(d0 + 4, d0 + 7);
        let t = share_text(&[late.clone()], &late, &level);
        assert!(t.lines().next().unwrap().ends_with(" ⏳") && !t.contains('🔥'), "{t}");
    }
}
