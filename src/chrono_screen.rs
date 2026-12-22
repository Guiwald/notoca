//! Le mode Chrono (verdict §6) : l'Échelle des 12 paliers, puis une manche (3 grilles, 5 au palier 12) à
//! enchaîner dans un temps total. Le plateau est celui de l'écran de jeu ; ce module tient l'horloge de la
//! manche, les pénalités, les transitions et le Fantôme.

use macroquad::prelude::*;

use regions::campaign::Level;
use regions::chrono;

use crate::gfx::*;
use crate::i18n::{fill, tr, T};
use crate::play::{ChronoHud, Play, PlayAction, PlayKind};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::Universe;
use crate::Ctx;

/// Ce que l'Échelle ou la manche demande au menu.
pub enum ChronoAction {
    None,
    Back,
    /// Lancer une manche du palier (0 à 11).
    Start(usize),
}

/// L'Échelle : les 12 paliers, du bas vers le haut.
pub fn ladder(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &Universe) -> ChronoAction {
    crate::univers::draw_background(u, view, t);
    let f = &ctx.fonts.main;
    if crate::back_button(ctx, inp, u) {
        return ChronoAction::Back;
    }
    text_c(f, tr(ctx.lang, T::Chrono), V_W * 0.5, 70.0, 52.0, u.ink);
    let acquired = ctx.save.chrono_best as usize;
    let mut act = ChronoAction::None;
    let h = 76.0;
    for i in 0..chrono::TIERS {
        // Le palier 1 en bas.
        let y = 1190.0 - (i as f32 + 1.0) * (h + 6.0);
        let r = Rect::new(110.0, y, V_W - 220.0, h);
        let open = i <= acquired;
        let rec = ctx.save.chrono.get(i).cloned().unwrap_or_default();
        let col = if !open {
            shade(u.panel, 0.85)
        } else if i == acquired {
            u.accent
        } else {
            u.panel
        };
        let ink = if !open { alpha(u.ink, 0.35) } else if i == acquired { WHITE } else { u.ink };
        let p = open && ui::pressed_on(inp, r);
        button_face(r, col, p, 22.0);
        let dy = button_content_dy(p);
        let tier = chrono::tier(i);
        let n = tier.sizes[0];
        let label = format!("{} · {}×{n}{}", i + 1, tier.sizes.len(), if tier.sizes.iter().any(|&s| s != n) { "+" } else { "" });
        draw_text_left(f, &label, r.x + 26.0, r.center().y - 4.0 + dy, 30.0, ink);
        if rec.medal > 0 {
            icon_medal(vec2(r.right() - 40.0, r.center().y + 4.0 + dy), 16.0, rec.medal);
        } else if !open {
            icon_lock(vec2(r.right() - 40.0, r.center().y + dy), 16.0, ink, 5.0);
        }
        // La récompense du palier, en pictogramme discret à gauche de l'échelle.
        if regions::progress::CHRONO_REWARDS.iter().any(|(tt, _)| *tt as usize == i + 1) {
            let c = vec2(64.0, r.center().y);
            icon_star(c, 14.0, if acquired > i { rgb(255, 196, 40) } else { alpha(u.ink, 0.2) });
        }
        if open && ui::clicked(inp, r) {
            ctx.audio.play(Sfx::Click);
            act = ChronoAction::Start(i);
        }
    }
    act
}

/// Une manche en cours.
pub struct Run {
    pub tier: usize,
    pub grids: Vec<Level>,
    /// Grille en cours (indice dans `grids`).
    pub idx: usize,
    pub budget: u32,
    /// Temps restant (s).
    pub left: f32,
    pub play: Box<Play>,
    /// Erreurs déjà payées dans la grille en cours.
    paid: u32,
    /// Transition entre deux grilles (chrono arrêté) : son temps écoulé.
    between: Option<f32>,
    /// Temps de la manche à chaque pièce posée (pour le Fantôme).
    pace: Vec<f32>,
    pieces_before: u32,
    pub over: Option<RunEnd>,
    /// Un déblocage à présenter sur la carte de fin : (id, heure d'ouverture, avance, son parti).
    ceremony: Option<(String, f32, f32, bool)>,
    auto: bool,
    t: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunEnd {
    Won { medal: u8, record: bool },
    TimeUp,
}

/// Ce qu'une manche demande au menu.
pub enum RunAction {
    None,
    Ladder,
    Again,
}

impl Run {
    pub fn new(ctx: &mut Ctx, tier: usize) -> Run {
        let reserve = &ctx.chrono[tier.min(ctx.chrono.len().saturating_sub(1))];
        if ctx.save.chrono.len() < chrono::TIERS {
            ctx.save.chrono.resize(chrono::TIERS, Default::default());
        }
        let n = ctx.save.chrono[tier].runs;
        ctx.save.chrono[tier].runs += 1;
        ctx.save.store();
        let grids = chrono::run_grids(reserve, tier, n);
        let budget = chrono::budget(tier, &grids);
        let play = Box::new(Play::new(grids[0].clone(), PlayKind::Chrono(tier, 0), ctx));
        Run { tier, budget, left: budget as f32, play, grids, idx: 0, paid: 0, between: None, pace: Vec::new(), pieces_before: 0, over: None, ceremony: None, auto: false, t: 0.0 }
    }

    /// Le rythme du record (temps de la manche à chaque pièce), selon le réglage des croix automatiques.
    fn ghost<'a>(&self, ctx: &'a Ctx) -> Option<&'a Vec<f32>> {
        if !ctx.save.owns("chrono:fantome") || ctx.save.hide_ghost {
            return None;
        }
        let rec = ctx.save.chrono.get(self.tier)?;
        let p = if self.auto { &rec.pace_auto } else { &rec.pace };
        if p.is_empty() {
            None
        } else {
            Some(p)
        }
    }

    fn total_pieces(&self) -> u32 {
        self.grids.iter().map(|l| l.p.solution.len() as u32).sum()
    }

    pub fn update(&mut self, ctx: &mut Ctx, inp: &Input, view: Rect) -> RunAction {
        let dt = get_frame_time().clamp(0.0, 0.1);
        self.t += dt;
        if let Some(end) = self.over {
            return self.update_end(ctx, inp, view, end);
        }
        if let Some(b) = &mut self.between {
            *b += dt;
            if *b >= 1.5 {
                self.between = None;
                self.idx += 1;
                self.paid = 0;
                self.play = Box::new(Play::new(self.grids[self.idx].clone(), PlayKind::Chrono(self.tier, self.idx), ctx));
            }
            self.draw(ctx, inp, view);
            return RunAction::None;
        }
        let action = self.play.update(ctx, inp);
        // Le temps file seulement pendant qu'on joue : ni en pause, ni une fois la grille finie.
        if !self.play.is_paused() && !self.play.board.won() {
            self.left -= dt;
        }
        // Pénalité croissante dans la grille : 5 s, 10 s, puis 15 s.
        while self.paid < self.play.board.errors {
            self.paid += 1;
            self.left -= chrono::penalty(self.paid);
        }
        let placed = self.pieces_before + self.play.board.stars.count_ones();
        while (self.pace.len() as u32) < placed {
            self.pace.push(self.budget as f32 - self.left);
        }
        match action {
            PlayAction::Home | PlayAction::Menu | PlayAction::Book => {
                // Les grilles déjà finies de la manche ont nourri la patine et le Carnet : on le garde.
                crate::collection::grant(ctx);
                ctx.save.store();
                return RunAction::Ladder;
            }
            PlayAction::Replay => return RunAction::Again,
            PlayAction::Next => {
                // Grille finie : la patine et le Carnet la comptent.
                crate::collection::on_grid_won(ctx, &self.grids[self.idx], self.play.board.hints, true);
                self.pieces_before += self.play.board.solution.count_ones();
                if self.idx + 1 < self.grids.len() {
                    self.between = Some(0.0);
                    ctx.audio.play(Sfx::Star);
                } else {
                    self.finish(ctx);
                }
            }
            PlayAction::None | PlayAction::Version(_) | PlayAction::Tableau(_) => {}
        }
        if self.over.is_none() && self.left <= 0.0 && !self.play.board.won() {
            self.left = 0.0;
            self.over = Some(RunEnd::TimeUp);
            // Les grilles déjà finies de la manche ont nourri la patine et le Carnet : on le garde.
            crate::collection::grant(ctx);
            ctx.save.store();
            self.ceremony = crate::collection::next_ceremony(ctx).into_iter().next().map(|id| (id, self.t + 1.2, 0.0, false));
            ctx.audio.play(Sfx::Lose);
            ctx.save.vibre_double(50, 70);
        }
        // Sous 15 s, un pouls grave discret, une fois par seconde.
        if self.over.is_none() && self.left < 15.0 && (self.left + dt).floor() != self.left.floor() {
            ctx.audio.play_vol(Sfx::Tick, 0.35);
        }
        self.draw(ctx, inp, view);
        RunAction::None
    }

    fn finish(&mut self, ctx: &mut Ctx) {
        let medal = chrono::medal(self.budget, self.left);
        let rec = &mut ctx.save.chrono[self.tier];
        let best = if self.auto { &mut rec.best_left_auto } else { &mut rec.best_left };
        let record = self.left > *best;
        if record {
            *best = self.left;
            if self.auto {
                rec.pace_auto = self.pace.clone();
            } else {
                rec.pace = self.pace.clone();
            }
        }
        rec.medal = rec.medal.max(medal);
        if ctx.save.chrono_best as usize <= self.tier {
            ctx.save.chrono_best = self.tier as u32 + 1;
        }
        // Les récompenses propres au Chrono (verdict §6.4) ; leur présentation viendra avec la Vitrine.
        for (tier, id) in regions::progress::CHRONO_REWARDS {
            if ctx.save.chrono_best >= tier {
                ctx.save.give(id);
            }
        }
        ctx.save.solved_total += self.grids.len() as u32;
        crate::collection::grant(ctx);
        ctx.save.store();
        ctx.audio.play(Sfx::Win);
        self.over = Some(RunEnd::Won { medal, record });
        self.ceremony = crate::collection::next_ceremony(ctx).into_iter().next().map(|id| (id, self.t + 1.2, 0.0, false));
    }

    fn hud(&self, ctx: &Ctx) -> ChronoHud {
        let total = self.total_pieces().max(1) as f32;
        // Pendant la transition, la grille finie est déjà comptée dans `pieces_before`.
        let here = if self.between.is_some() { 0 } else { self.play.board.stars.count_ones() };
        let mine = (self.pieces_before + here) as f32 / total;
        let elapsed = self.budget as f32 - self.left;
        let ghost = self.ghost(ctx).map(|p| p.iter().filter(|&&s| s <= elapsed).count() as f32 / total);
        ChronoHud { left: self.left, budget: self.budget, mine, ghost, grid: self.idx, grids: self.grids.len() }
    }

    fn draw(&mut self, ctx: &Ctx, inp: &Input, view: Rect) {
        self.play.hud = Some(self.hud(ctx));
        self.play.draw(ctx, inp, view);
        if let Some(b) = self.between {
            let k = (1.0 - (b - 1.0).max(0.0) / 0.5).clamp(0.0, 1.0);
            let f = &ctx.fonts.main;
            draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.45 * k));
            let msg = format!("{} / {}", self.idx + 2, self.grids.len());
            text_c(f, &msg, V_W * 0.5, V_H * 0.45, 90.0, alpha(WHITE, k));
        }
    }

    fn update_end(&mut self, ctx: &mut Ctx, inp: &Input, view: Rect, end: RunEnd) -> RunAction {
        self.play.hud = Some(self.hud(ctx));
        self.play.draw(ctx, inp, view);
        let f = &ctx.fonts.main;
        draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.5));
        let u = crate::current_look(ctx);
        let card = Rect::new(70.0, 340.0, V_W - 140.0, 640.0);
        rrect(card.x, card.y, card.w, card.h, 34.0, u.panel);
        match end {
            RunEnd::Won { medal, record } => {
                let done = fill(tr(ctx.lang, T::TierDone), &[&(self.tier + 1).to_string()]);
                text_c(f, &done, V_W * 0.5, card.y + 80.0, fit_size(f, &done, 50.0, card.w - 60.0), u.ink);
                icon_medal(vec2(V_W * 0.5, card.y + 190.0), 44.0, medal);
                let left = format!("{} · {}", crate::play::fmt_time(self.left.round() as u32), tr(ctx.lang, T::TimeLeft));
                text_c(f, &left, V_W * 0.5, card.y + 290.0, 34.0, u.ink);
                if record {
                    text_c(f, tr(ctx.lang, T::NewRecord), V_W * 0.5, card.y + 340.0, 30.0, u.accent);
                }
            }
            RunEnd::TimeUp => {
                let up = tr(ctx.lang, T::TimeUp);
                text_c(f, up, V_W * 0.5, card.y + 100.0, fit_size(f, up, 56.0, card.w - 60.0), u.ink);
                let got = format!("{} / {}", self.idx, self.grids.len());
                text_c(f, &got, V_W * 0.5, card.y + 200.0, 40.0, alpha(u.ink, 0.6));
            }
        }
        let again = Rect::new(card.x + 50.0, card.bottom() - 220.0, card.w - 100.0, 96.0);
        let back = Rect::new(card.x + 50.0, card.bottom() - 112.0, card.w - 100.0, 84.0);
        // Un déblocage gagné pendant la manche : sa cérémonie passe avant les boutons.
        if let Some((id, at, skip, sounded)) = &mut self.ceremony {
            let age = self.t - *at + *skip;
            ui::text_button(&Input { released: false, ..*inp }, ctx, again, tr(ctx.lang, T::Replay), u.accent, u.on_accent);
            ui::text_button(&Input { released: false, ..*inp }, ctx, back, tr(ctx.lang, T::Chrono), shade(u.panel, 0.94), u.ink);
            if age < 0.0 {
                return RunAction::None;
            }
            if !*sounded {
                *sounded = true;
                ctx.audio.play(Sfx::Unlock);
                ctx.save.vibre(25);
            }
            crate::collection::draw_ceremony(ctx, &u, id, age, view);
            match crate::collection::ceremony_input(inp, age, crate::collection::ceremony_rects()) {
                crate::collection::CeremonyAction::None => {}
                crate::collection::CeremonyAction::Skip => *skip += (1.5 - age).max(0.0),
                crate::collection::CeremonyAction::Close { equip } => {
                    ctx.audio.play(Sfx::Click);
                    let id = id.clone();
                    crate::collection::ceremony_seen(ctx, &id);
                    if equip {
                        crate::collection::try_on(ctx, &id);
                    }
                    self.ceremony = None;
                }
            }
            return RunAction::None;
        }
        if ui::text_button(inp, ctx, again, tr(ctx.lang, T::Replay), u.accent, u.on_accent) {
            ctx.audio.play(Sfx::Click);
            return RunAction::Again;
        }
        if ui::text_button(inp, ctx, back, tr(ctx.lang, T::Chrono), shade(u.panel, 0.94), u.ink) {
            ctx.audio.play(Sfx::Click);
            return RunAction::Ladder;
        }
        RunAction::None
    }
}
