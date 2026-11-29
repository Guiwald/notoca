//! L'écran de jeu : plateau, gestes, chrono, erreurs, indices, carte de fin.

use macroquad::prelude::*;

use regions::campaign::{Level, Skill};
use regions::game::{Board, Hint, Tap};
use regions::human::{Step, Tech};
use regions::puzzle::{bit, cells, Unit};

use crate::gfx::*;
use crate::i18n::{fill, tr, T};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::{self, Universe};
use crate::Ctx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayKind {
    Campaign(Skill, usize),
}

/// Ce que l'écran demande au menu.
pub enum PlayAction {
    None,
    Home,
    Next,
    Replay,
}

struct Drag {
    start: usize,
    erase: bool,
    moved: bool,
    last: usize,
}

struct Outcome {
    won: bool,
    stars: u8,
    secs: u32,
    errors: u32,
    record: bool,
    under: bool,
    t: f32,
}

struct Particle {
    p: Vec2,
    v: Vec2,
    life: f32,
    col: Color,
    r: f32,
}

pub struct Play {
    pub kind: PlayKind,
    pub level: Level,
    board: Board,
    elapsed: f32,
    /// Temps depuis l'ouverture (animations).
    t: f32,
    /// Instant de pose de chaque pièce (pour l'animation d'apparition).
    placed_at: Vec<f32>,
    /// Case refusée qui tremble, et depuis quand.
    shake: Option<(usize, f32)>,
    drag: Option<Drag>,
    hint: Option<(Hint, f32)>,
    paused: bool,
    outcome: Option<Outcome>,
    particles: Vec<Particle>,
    lives: Option<u32>,
    hints_free: bool,
    hints_allowed: bool,
    best_before: u32,
    tuto: bool,
}

/// Le plateau : un carré centré sous l'en-tête.
fn board_rect() -> Rect {
    Rect::new(24.0, 216.0, V_W - 48.0, V_W - 48.0)
}

pub fn fmt_time(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

impl Play {
    pub fn new(level: Level, kind: PlayKind, ctx: &Ctx) -> Play {
        let PlayKind::Campaign(skill, i) = kind;
        let lucifer = skill == Skill::Lucifer;
        let auto = ctx.save.auto_cross && !lucifer;
        let n = level.p.n as usize;
        Play {
            kind,
            board: Board::new(&level.p, auto),
            level,
            elapsed: 0.0,
            t: 0.0,
            placed_at: vec![-1.0; n * n],
            shake: None,
            drag: None,
            hint: None,
            paused: false,
            outcome: None,
            particles: Vec::new(),
            lives: if lucifer { Some(3) } else { None },
            hints_free: skill == Skill::Easy,
            hints_allowed: !lucifer,
            best_before: ctx.save.level_best(skill, i),
            tuto: skill == Skill::Easy && i == 0 && !ctx.save.tip_seen("tuto_tap"),
        }
    }

    fn cell_at(&self, p: Vec2) -> Option<usize> {
        let r = board_rect();
        if !r.contains(p) {
            return None;
        }
        let n = self.board.n();
        let s = r.w / n as f32;
        let c = ((p.x - r.x) / s) as usize;
        let row = ((p.y - r.y) / s) as usize;
        if c < n && row < n {
            Some(row * n + c)
        } else {
            None
        }
    }

    fn cell_center(&self, i: usize) -> Vec2 {
        let r = board_rect();
        let n = self.board.n();
        let s = r.w / n as f32;
        vec2(r.x + (i % n) as f32 * s + s * 0.5, r.y + (i / n) as f32 * s + s * 0.5)
    }

    fn errors_total(&self) -> u32 {
        self.board.errors + if self.hints_free { 0 } else { self.board.hints }
    }

    fn handle_tap(&mut self, i: usize, ctx: &mut Ctx) {
        match self.board.tap(i) {
            Tap::Crossed => ctx.audio.play(Sfx::Cross),
            Tap::Placed => {
                self.placed_at[i] = self.t;
                ctx.audio.place(ctx.universe, self.board.stars.count_ones() as usize - 1);
                self.burst(i, 8, ctx);
            }
            Tap::Won => {
                self.placed_at[i] = self.t;
                ctx.audio.place(ctx.universe, self.board.stars.count_ones() as usize - 1);
                self.finish(true, ctx);
            }
            Tap::Wrong => {
                self.shake = Some((i, self.t));
                ctx.audio.play(Sfx::Wrong);
                if let Some(l) = &mut self.lives {
                    *l = l.saturating_sub(1);
                    if *l == 0 {
                        self.finish(false, ctx);
                    }
                }
            }
            Tap::Nothing => {}
        }
        self.hint = None;
    }

    fn burst(&mut self, i: usize, count: usize, ctx: &Ctx) {
        let c = self.cell_center(i);
        let u = &univers::UNIVERSES[ctx.universe];
        for k in 0..count {
            let a = k as f32 / count as f32 * std::f32::consts::TAU + rand::gen_range(-0.3, 0.3);
            let sp = rand::gen_range(120.0, 260.0);
            self.particles.push(Particle {
                p: c,
                v: vec2(a.cos(), a.sin()) * sp,
                life: rand::gen_range(0.35, 0.6),
                col: shade(u.regions[self.board.g.region_of[i] as usize % 11], 0.8),
                r: rand::gen_range(3.0, 7.0),
            });
        }
    }

    fn finish(&mut self, won: bool, ctx: &mut Ctx) {
        let secs = self.elapsed.round() as u32;
        let errors = self.errors_total();
        let under = secs <= self.level.target_secs();
        let stars = if won { 1 + (errors == 0) as u8 + under as u8 } else { 0 };
        let record = won && (self.best_before == 0 || secs < self.best_before);
        if won {
            ctx.audio.play(Sfx::Win);
            let PlayKind::Campaign(skill, i) = self.kind;
            ctx.save.campaign_won(skill, i, stars, secs, errors == 0);
            if self.tuto {
                ctx.save.mark_tip("tuto_tap");
            }
            ctx.save.store();
            // Confettis aux couleurs des régions.
            let u = &univers::UNIVERSES[ctx.universe];
            for k in 0..90 {
                let x = rand::gen_range(0.0, V_W);
                self.particles.push(Particle {
                    p: vec2(x, rand::gen_range(-200.0, 0.0)),
                    v: vec2(rand::gen_range(-60.0, 60.0), rand::gen_range(200.0, 420.0)),
                    life: rand::gen_range(1.6, 3.0),
                    col: u.regions[k % 11],
                    r: rand::gen_range(5.0, 10.0),
                });
            }
        } else {
            ctx.audio.play(Sfx::Lose);
        }
        self.outcome = Some(Outcome { won, stars, secs, errors, record, under, t: self.t });
    }

    pub fn update(&mut self, ctx: &mut Ctx, inp: &Input) -> PlayAction {
        let dt = get_frame_time().min(0.1);
        self.t += dt;
        for p in &mut self.particles {
            p.p += p.v * dt;
            p.v.y += 500.0 * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);

        if let Some(o) = &self.outcome {
            let _ = o;
            return self.update_outcome(ctx, inp);
        }
        if self.paused {
            return self.update_pause(ctx, inp);
        }
        self.elapsed += dt;

        // En-tête : pause.
        if ui::round_button_clicked(inp, vec2(64.0, 70.0), 40.0) {
            ctx.audio.play(Sfx::Click);
            self.paused = true;
            return PlayAction::None;
        }
        // Outils du bas.
        let tools = self.tool_rects();
        if ui::clicked(inp, tools[0]) && self.board.can_undo() {
            ctx.audio.play(Sfx::Click);
            self.board.undo();
            self.hint = None;
        }
        if self.hints_allowed && ui::clicked(inp, tools[1]) {
            ctx.audio.play(Sfx::Hint);
            let h = self.board.take_hint();
            if let Some(h) = h {
                self.hint = Some((h, self.t));
            }
        }
        if ui::clicked(inp, tools[2]) {
            ctx.audio.play(Sfx::Click);
            self.board.clear();
            self.hint = None;
        }

        // Gestes sur le plateau.
        if inp.pressed {
            if let Some(i) = self.cell_at(inp.pos) {
                self.drag = Some(Drag { start: i, erase: self.board.is_cross(i), moved: false, last: i });
            }
        }
        if inp.down {
            if let Some(i) = self.cell_at(inp.pos) {
                let mut sound = None;
                if let Some(d) = &mut self.drag {
                    if i != d.last {
                        if !d.moved {
                            d.moved = true;
                            if self.board.paint(d.start, d.erase) {
                                sound = Some(d.erase);
                            }
                        }
                        if self.board.paint(i, d.erase) {
                            sound = Some(d.erase);
                        }
                        d.last = i;
                    }
                }
                if let Some(erase) = sound {
                    ctx.audio.play(if erase { Sfx::Erase } else { Sfx::Cross });
                    self.hint = None;
                }
            }
        }
        if inp.released {
            if let Some(d) = self.drag.take() {
                if d.moved {
                    self.board.end_drag();
                } else if self.cell_at(inp.pos) == Some(d.start) {
                    self.handle_tap(d.start, ctx);
                }
            }
        }
        PlayAction::None
    }

    fn update_pause(&mut self, ctx: &mut Ctx, inp: &Input) -> PlayAction {
        let (resume, restart, quit) = pause_rects();
        if ui::clicked(inp, resume) || ui::round_button_clicked(inp, vec2(64.0, 70.0), 40.0) {
            ctx.audio.play(Sfx::Click);
            self.paused = false;
        } else if ui::clicked(inp, restart) {
            ctx.audio.play(Sfx::Click);
            return PlayAction::Replay;
        } else if ui::clicked(inp, quit) {
            ctx.audio.play(Sfx::Click);
            return PlayAction::Home;
        }
        PlayAction::None
    }

    fn update_outcome(&mut self, ctx: &mut Ctx, inp: &Input) -> PlayAction {
        let o = self.outcome.as_ref().unwrap();
        if self.t - o.t < 0.6 {
            return PlayAction::None;
        }
        let (a, b, c) = outcome_rects();
        if ui::clicked(inp, a) {
            ctx.audio.play(Sfx::Click);
            return if o.won { PlayAction::Next } else { PlayAction::Replay };
        }
        if ui::clicked(inp, b) {
            ctx.audio.play(Sfx::Click);
            return PlayAction::Replay;
        }
        if ui::clicked(inp, c) {
            ctx.audio.play(Sfx::Click);
            return PlayAction::Home;
        }
        PlayAction::None
    }

    fn tool_rects(&self) -> [Rect; 3] {
        let y = board_rect().bottom() + 40.0;
        let w = 196.0;
        let gap = (V_W - 48.0 - 3.0 * w) / 2.0;
        [0, 1, 2].map(|k| Rect::new(24.0 + k as f32 * (w + gap), y, w, 96.0))
    }

    // -------------------------------------------------------------------------------------------
    // Dessin
    // -------------------------------------------------------------------------------------------

    pub fn draw(&self, ctx: &Ctx, inp: &Input, view: Rect) {
        let u = &univers::UNIVERSES[ctx.universe];
        univers::draw_background(u, view, self.t);
        self.draw_header(ctx, u, inp);
        self.draw_board(ctx, u);
        self.draw_tools(ctx, u, inp);
        self.draw_hint_text(ctx, u);
        if self.tuto && self.outcome.is_none() {
            self.draw_tuto(ctx, u);
        }
        for p in &self.particles {
            let a = (p.life * 2.0).min(1.0);
            draw_circle(p.p.x, p.p.y, p.r, alpha(p.col, a));
        }
        if self.paused {
            self.draw_pause(ctx, u, inp, view);
        }
        if let Some(o) = &self.outcome {
            self.draw_outcome(ctx, u, inp, view, o);
        }
    }

    fn draw_header(&self, ctx: &Ctx, u: &Universe, inp: &Input) {
        let f = &ctx.fonts.main;
        ui::round_button(inp, vec2(64.0, 70.0), 40.0, u.panel, |c| icon_pause(c, 18.0, u.ink));
        let PlayKind::Campaign(skill, i) = self.kind;
        let title = format!("{} · {}", tr(ctx.lang, crate::skill_name(skill)), fill(tr(ctx.lang, T::LevelN), &[&(i + 1).to_string()]));
        text_c(f, &title, V_W * 0.5 + 20.0, 70.0, fit_size(f, &title, 44.0, 520.0), u.ink);
        // Ligne d'infos : chrono, erreurs ou vies.
        let y = 140.0;
        if ctx.save.show_timer {
            let secs = self.outcome.as_ref().map_or(self.elapsed as u32, |o| o.secs);
            icon_clock(vec2(60.0, y), 20.0, u.ink);
            draw_text_left(f, &fmt_time(secs), 92.0, y, 38.0, u.ink);
        }
        if let Some(l) = self.lives {
            for k in 0..3 {
                let c = vec2(V_W - 60.0 - k as f32 * 52.0, y);
                heart(c, 20.0, if (k as u32) < l { rgb(226, 62, 72) } else { alpha(u.ink, 0.2) });
            }
        } else {
            let e = self.errors_total();
            let txt = fill(tr(ctx.lang, T::Errors), &[&e.to_string()]);
            draw_text_right(f, &txt, V_W - 40.0, y, 34.0, if e > 0 { rgb(200, 60, 60) } else { alpha(u.ink, 0.7) });
        }
        // Pièces restantes : petites gemmes.
        let left = self.board.remaining();
        let n = self.board.solution.count_ones();
        let w = if n > 11 { 14.0 } else { 22.0 };
        let x0 = V_W * 0.5 - (n as f32 - 1.0) * w * 0.5;
        for k in 0..n {
            let c = vec2(x0 + k as f32 * w, 140.0);
            if k < n - left {
                univers::draw_piece(u, c, 30.0, 1.0, self.t);
            } else {
                draw_circle(c.x, c.y, 5.0, alpha(u.ink, 0.25));
            }
        }
    }

    fn draw_board(&self, ctx: &Ctx, u: &Universe) {
        let r = board_rect();
        let n = self.board.n();
        let s = r.w / n as f32;
        let g = &self.board.g;
        // Cadre et ombre.
        rrect(r.x - 10.0 + 4.0, r.y - 10.0 + 10.0, r.w + 20.0, r.h + 20.0, 22.0, Color::new(0.0, 0.0, 0.1, 0.16));
        rrect(r.x - 10.0, r.y - 10.0, r.w + 20.0, r.h + 20.0, 22.0, u.border);
        // Cases.
        let focus = match &self.hint {
            Some((Hint::Step(st), _)) => st.focus | st.crosses | st.stars,
            Some((Hint::BadCross(b), _)) => *b,
            None => 0,
        };
        let pulse = 0.5 + 0.5 * (self.t * 6.0).sin();
        for i in 0..n * n {
            let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
            let reg = g.region_of[i] as usize;
            let mut col = u.regions[reg % 11];
            if focus != 0 && focus & bit(i) == 0 {
                // Hors de l'indice : couleur éteinte (grisée et un peu plus sombre).
                let l = 0.3 * col.r + 0.59 * col.g + 0.11 * col.b;
                col = shade(mix(col, Color::new(l, l, l, 1.0), 0.75), 0.88);
            }
            // Région qui a sa pièce : plus claire, elle s'efface un peu.
            if g.regions[reg] & self.board.stars != 0 {
                col = shade(col, 1.18);
            }
            draw_rectangle(x, y, s + 0.5, s + 0.5, col);
            // Éclair quand la région, la ligne ou la colonne reçoit sa pièce.
            let mut flash = 0.0f32;
            for j in cells(self.board.stars) {
                let age = self.t - self.placed_at[j];
                if self.placed_at[j] < 0.0 || age > 0.6 {
                    continue;
                }
                let k = 1.0 - age / 0.6;
                if g.region_of[j] as usize == reg {
                    flash = flash.max(0.45 * k);
                } else if j / n == i / n || j % n == i % n {
                    flash = flash.max(0.18 * k);
                }
            }
            if flash > 0.0 {
                draw_rectangle(x, y, s + 0.5, s + 0.5, alpha(WHITE, flash));
            }
            if ctx.save.patterns {
                univers::draw_pattern(reg, x, y, s, u.border);
            }
            // Relief : lumière en haut à gauche, ombre en bas à droite, le long des frontières.
            let (row, c) = (i / n, i % n);
            let same = |j: Option<usize>| j.map_or(false, |j| g.region_of[j] as usize == reg);
            let b = s * 0.07;
            let light = alpha(WHITE, 0.16);
            let dark = Color::new(0.0, 0.0, 0.08, 0.09);
            if !same(if row > 0 { Some(i - n) } else { None }) {
                draw_rectangle(x, y, s, b, light);
            }
            if !same(if c > 0 { Some(i - 1) } else { None }) {
                draw_rectangle(x, y, b, s, light);
            }
            if !same(if row + 1 < n { Some(i + n) } else { None }) {
                draw_rectangle(x, y + s - b, s, b, dark);
            }
            if !same(if c + 1 < n { Some(i + 1) } else { None }) {
                draw_rectangle(x + s - b, y, b, s, dark);
            }
        }
        // Coins arrondis du plateau.
        let rc = (s * 0.3).min(22.0);
        for (cx, cy, sx, sy) in [(r.x, r.y, 1.0, 1.0), (r.right(), r.y, -1.0, 1.0), (r.x, r.bottom(), 1.0, -1.0), (r.right(), r.bottom(), -1.0, -1.0)] {
            let corner = vec2(cx, cy);
            let center = vec2(cx + sx * rc, cy + sy * rc);
            let mut pts = vec![corner];
            for k in 0..=8 {
                let a = std::f32::consts::FRAC_PI_2 * k as f32 / 8.0;
                pts.push(center + vec2(-sx * a.cos(), -sy * a.sin()) * rc);
            }
            for k in 1..pts.len() - 1 {
                draw_triangle(pts[0], pts[k], pts[k + 1], u.border);
            }
        }
        // Fines lignes de grille.
        for k in 1..n {
            let o = k as f32 * s;
            draw_line(r.x + o, r.y, r.x + o, r.bottom(), 1.0, alpha(u.border, 0.22));
            draw_line(r.x, r.y + o, r.right(), r.y + o, 1.0, alpha(u.border, 0.22));
        }
        // Frontières des régions.
        let th = (s * 0.075).clamp(3.0, 6.0);
        for row in 0..n {
            for c in 0..n {
                let i = row * n + c;
                let (x, y) = (r.x + c as f32 * s, r.y + row as f32 * s);
                if c + 1 < n && g.region_of[i] != g.region_of[i + 1] {
                    draw_line(x + s, y - th * 0.5, x + s, y + s + th * 0.5, th, u.border);
                }
                if row + 1 < n && g.region_of[i] != g.region_of[i + n] {
                    draw_line(x - th * 0.5, y + s, x + s + th * 0.5, y + s, th, u.border);
                }
            }
        }
        // Surlignage de l'indice.
        if focus != 0 {
            for i in cells(focus) {
                let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
                draw_rectangle_lines(x + 3.0, y + 3.0, s - 6.0, s - 6.0, 4.0, alpha(WHITE, 0.4 + 0.5 * pulse));
            }
            if let Some((Hint::Step(Step { pivot: Some(p), .. }), _)) = &self.hint {
                let c = self.cell_center(*p);
                draw_circle_lines(c.x, c.y, s * 0.36, 5.0, alpha(u.accent, 0.5 + 0.5 * pulse));
            }
        }
        // Croix et pièces.
        for i in 0..n * n {
            let mut c = self.cell_center(i);
            if let Some((si, t0)) = self.shake {
                if si == i && self.t - t0 < 0.4 {
                    c.x += (self.t - t0) * 0.0 + ((self.t - t0) * 60.0).sin() * 8.0 * (1.0 - (self.t - t0) / 0.4);
                }
            }
            if self.board.is_star(i) {
                // Victoire : les pièces sautent en vague, ligne après ligne.
                if let Some(o) = &self.outcome {
                    if o.won {
                        let d = self.t - o.t - (i / n) as f32 * 0.07 - (i % n) as f32 * 0.02;
                        if (0.0..0.4).contains(&d) {
                            c.y -= (d / 0.4 * std::f32::consts::PI).sin() * s * 0.3;
                        }
                    }
                }
                let pop = ((self.t - self.placed_at[i]) / 0.28).clamp(0.0, 1.0);
                univers::draw_piece(u, c, s, if self.placed_at[i] < 0.0 { 1.0 } else { pop }, self.t + i as f32);
            } else if self.board.is_wrong(i) {
                univers::draw_cross(u, c, s, false, true);
            } else if self.board.is_cross(i) {
                univers::draw_cross(u, c, s, self.board.auto & bit(i) != 0, false);
            }
        }
    }

    fn draw_tools(&self, ctx: &Ctx, u: &Universe, inp: &Input) {
        let f = &ctx.fonts.main;
        let tools = self.tool_rects();
        let labels = [T::Undo, T::Hint, T::Restart];
        for (k, r) in tools.iter().enumerate() {
            let enabled = match k {
                0 => self.board.can_undo(),
                1 => self.hints_allowed,
                _ => true,
            };
            let col = if enabled { u.panel } else { shade(u.panel, 0.88) };
            let pressed = enabled && inp.down && r.contains(inp.pos) && self.outcome.is_none() && !self.paused;
            button_face(*r, col, pressed, 26.0);
            let dy = button_content_dy(pressed);
            let ic = vec2(r.center().x, r.y + 30.0 + dy);
            let ink = if enabled { u.ink } else { alpha(u.ink, 0.3) };
            match k {
                0 => icon_undo(ic, 18.0, ink, 5.0),
                1 => icon_bulb(ic, 18.0, ink),
                _ => icon_restart(ic, 18.0, ink, 5.0),
            }
            let label = tr(ctx.lang, labels[k]);
            text_c(f, label, r.center().x, r.y + 66.0 + dy, fit_size(f, label, 28.0, r.w - 16.0), ink);
            if k == 1 && self.hints_allowed {
                let sub = tr(ctx.lang, if self.hints_free { T::HintFree } else { T::HintCost });
                text_c(f, sub, r.center().x, r.bottom() + 22.0, fit_size(f, sub, 20.0, r.w + 30.0), alpha(u.ink, 0.55));
            }
        }
    }

    fn hint_text(&self, ctx: &Ctx) -> Option<String> {
        let (h, _) = self.hint.as_ref()?;
        let lang = ctx.lang;
        let s = match h {
            Hint::BadCross(_) => tr(lang, T::HintBadCross).to_string(),
            Hint::Step(st) => {
                let kind = |u: &Unit| match u {
                    Unit::Row(_) => 0,
                    Unit::Col(_) => 1,
                    Unit::Region(_) => 2,
                };
                match st.tech {
                    Tech::Neighbors => tr(lang, T::HintNeighbors).to_string(),
                    Tech::Complete => tr(lang, [T::HintCompleteRow, T::HintCompleteCol, T::HintCompleteRegion][kind(&st.units[0])]).to_string(),
                    Tech::LastCells => tr(lang, [T::HintLastRow, T::HintLastCol, T::HintLastRegion][kind(&st.units[0])]).to_string(),
                    Tech::Confined => {
                        let key = match (kind(&st.units[0]), kind(&st.units[1])) {
                            (2, 0) => T::HintRegionInRow,
                            (2, 1) => T::HintRegionInCol,
                            (0, 2) => T::HintRowInRegion,
                            (1, 2) => T::HintColInRegion,
                            (0, 1) => T::HintRowsInCols,
                            _ => T::HintColsInRows,
                        };
                        let m = "1";
                        fill(tr(lang, key), &[m, m])
                    }
                    Tech::Pair | Tech::Triple | Tech::Quad => {
                        let k0 = kind(&st.units[0]);
                        let mx = st.units.iter().filter(|x| kind(x) == k0).count();
                        let (m, my) = (mx.to_string(), (st.units.len() - mx).to_string());
                        let key = match (kind(&st.units[0]), kind(st.units.last().unwrap())) {
                            (2, 0) => T::HintRegionsInRows,
                            (2, 1) => T::HintRegionsInCols,
                            (0, 2) => T::HintRowsInRegions,
                            (1, 2) => T::HintColsInRegions,
                            (0, 1) => T::HintRowsInCols,
                            _ => T::HintColsInRows,
                        };
                        fill(tr(lang, key), &[&m, &my])
                    }
                    Tech::Squeeze => tr(lang, T::HintSqueeze).to_string(),
                    Tech::Contradiction => tr(lang, if st.stars != 0 { T::HintContraStar } else { T::HintContraCross }).to_string(),
                }
            }
        };
        Some(s)
    }

    fn draw_hint_text(&self, ctx: &Ctx, u: &Universe) {
        if let Some(txt) = self.hint_text(ctx) {
            let y = board_rect().bottom() + 180.0;
            let r = Rect::new(24.0, y, V_W - 48.0, 165.0);
            rrect(r.x, r.y, r.w, r.h, 24.0, alpha(u.panel, 0.94));
            text_wrap_c(&ctx.fonts.main, &txt, r.center().x, r.y + 14.0, 27.0, r.w - 40.0, u.ink);
        }
    }

    fn draw_tuto(&self, ctx: &Ctx, u: &Universe) {
        let f = &ctx.fonts.main;
        let y = board_rect().bottom() + 180.0;
        let r = Rect::new(24.0, y, V_W - 48.0, 165.0);
        if self.hint.is_some() {
            return;
        }
        rrect(r.x, r.y, r.w, r.h, 24.0, alpha(u.panel, 0.88));
        let key = if self.board.stars == 0 { T::TutoTap } else { T::TutoDrag };
        text_wrap_c(f, tr(ctx.lang, key), r.center().x, r.y + 20.0, 30.0, r.w - 40.0, u.ink);
    }

    fn draw_pause(&self, ctx: &Ctx, u: &Universe, inp: &Input, view: Rect) {
        let f = &ctx.fonts.main;
        draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.55));
        let card = Rect::new(80.0, 380.0, V_W - 160.0, 520.0);
        rrect(card.x, card.y, card.w, card.h, 34.0, u.panel);
        text_c(f, tr(ctx.lang, T::Paused), V_W * 0.5, card.y + 70.0, 56.0, u.ink);
        let (a, b, c) = pause_rects();
        ui::text_button(inp, ctx, a, tr(ctx.lang, T::Resume), u.accent, WHITE);
        ui::text_button(inp, ctx, b, tr(ctx.lang, T::Restart), shade(u.panel, 0.94), u.ink);
        ui::text_button(inp, ctx, c, tr(ctx.lang, T::Quit), shade(u.panel, 0.94), u.ink);
    }

    fn draw_outcome(&self, ctx: &Ctx, u: &Universe, inp: &Input, view: Rect, o: &Outcome) {
        let f = &ctx.fonts.main;
        let k = ((self.t - o.t - 0.3) / 0.5).clamp(0.0, 1.0);
        if k <= 0.0 {
            return;
        }
        draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.45 * k));
        let e = ease_out_back(k);
        let card = Rect::new(60.0, 300.0 + (1.0 - e) * 300.0, V_W - 120.0, 790.0);
        rrect(card.x, card.y + 10.0, card.w, card.h, 36.0, Color::new(0.0, 0.0, 0.1, 0.2));
        rrect(card.x, card.y, card.w, card.h, 36.0, u.panel);
        let cx = V_W * 0.5;
        if o.won {
            text_c(f, tr(ctx.lang, T::Bravo), cx, card.y + 80.0, 70.0, u.ink);
            // Trois étoiles qui apparaissent l'une après l'autre.
            for s in 0..3 {
                let ts = ((self.t - o.t - 0.7 - s as f32 * 0.25) / 0.35).clamp(0.0, 1.0);
                let c = vec2(cx + (s as f32 - 1.0) * 130.0, card.y + 200.0 - if s == 1 { 18.0 } else { 0.0 });
                icon_star(c, 52.0, rgb(230, 230, 236));
                if (s as u8) < o.stars && ts > 0.0 {
                    icon_star(c, 52.0 * ease_out_back(ts), rgb(255, 196, 40));
                }
            }
            let lines = [
                (true, tr(ctx.lang, T::Solved).to_string()),
                (o.errors == 0, tr(ctx.lang, T::NoMistake).to_string()),
                (o.under, fill(tr(ctx.lang, T::UnderTime), &[&fmt_time(self.level.target_secs())])),
            ];
            for (j, (ok, txt)) in lines.iter().enumerate() {
                let y = card.y + 310.0 + j as f32 * 52.0;
                let col = if *ok { rgb(46, 160, 90) } else { alpha(u.ink, 0.35) };
                if *ok {
                    icon_check(vec2(card.x + 90.0, y), 16.0, col);
                } else {
                    draw_circle_lines(card.x + 90.0, y, 14.0, 3.0, col);
                }
                draw_text_left(f, txt, card.x + 124.0, y, 34.0, if *ok { u.ink } else { alpha(u.ink, 0.45) });
            }
            let t_line = if o.record { format!("{} · {}", fmt_time(o.secs), tr(ctx.lang, T::NewRecord)) } else { format!("{} · {}", fmt_time(o.secs), fill(tr(ctx.lang, T::BestTime), &[&fmt_time(self.best_before)])) };
            text_c(f, &t_line, cx, card.y + 490.0, 34.0, if o.record { u.accent } else { u.ink });
        } else {
            text_c(f, tr(ctx.lang, T::Lost), cx, card.y + 90.0, 70.0, u.ink);
            text_wrap_c(f, tr(ctx.lang, T::LostReason), cx, card.y + 170.0, 34.0, card.w - 80.0, u.ink);
        }
        let (a, b, c) = outcome_rects();
        let shift = card.y - 300.0;
        let mv = |r: Rect| Rect::new(r.x, r.y + shift, r.w, r.h);
        ui::text_button(inp, ctx, mv(a), tr(ctx.lang, if o.won { T::Next } else { T::Retry }), u.accent, WHITE);
        ui::text_button(inp, ctx, mv(b), tr(ctx.lang, T::Replay), shade(u.panel, 0.94), u.ink);
        ui::text_button(inp, ctx, mv(c), tr(ctx.lang, T::Menu), shade(u.panel, 0.94), u.ink);
        let _ = o.errors;
    }
}

fn pause_rects() -> (Rect, Rect, Rect) {
    let w = V_W - 240.0;
    (Rect::new(120.0, 510.0, w, 100.0), Rect::new(120.0, 630.0, w, 100.0), Rect::new(120.0, 750.0, w, 100.0))
}

fn outcome_rects() -> (Rect, Rect, Rect) {
    let w = V_W - 220.0;
    (Rect::new(110.0, 840.0, w, 100.0), Rect::new(110.0, 960.0, (w - 20.0) / 2.0, 90.0), Rect::new(110.0 + (w + 20.0) / 2.0, 960.0, (w - 20.0) / 2.0, 90.0))
}
