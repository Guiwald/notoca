//! L'écran de jeu : plateau, gestes, chrono, erreurs, indices, carte de fin.

use macroquad::prelude::*;

use regions::campaign::{variant_of, Level, Skill};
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
    /// Écran du tutoriel (0 à 6).
    Tutorial(u8),
    /// Épreuve d'entrée d'Expert : la grille n° i de sa réserve.
    Trial(usize),
}

impl PlayKind {
    /// Le mode, tel qu'il est noté dans la grille en cours sauvegardée (`Resume::mode`).
    pub fn mode(self) -> u8 {
        match self {
            PlayKind::Campaign(..) | PlayKind::Tutorial(_) => 0,
            PlayKind::Trial(_) => 1,
        }
    }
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
    /// Instant de l'appui.
    t0: f32,
    /// Geste annulé (la loupe a quitté sa case).
    cancelled: bool,
    erase: bool,
    moved: bool,
    last: usize,
    /// Cases changées pendant ce glissé (le tic monte d'un cran à chacune).
    count: usize,
}

/// Un son programmé : une note de ligne, ou un effet.
#[derive(Clone, Copy)]
enum Ev {
    Note(usize),
    Fx(Sfx),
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
    /// Feuille qui tourbillonne (sinon un rond).
    leaf: bool,
}

/// Une pièce refusée : la case, l'instant, et la pièce avec laquelle elle entre en conflit (s'il y en a une
/// visible : même ligne, colonne, région, ou voisine).
struct Refusal {
    cell: usize,
    t: f32,
    conflict: Option<usize>,
    /// Les cases de la contrainte en conflit (ligne, colonne ou région), ou les deux cases voisines.
    zone: regions::puzzle::Bits,
}

pub struct Play {
    pub kind: PlayKind,
    pub level: Level,
    pub board: Board,
    /// Cases qui pulsent doucement (tutoriel).
    pub pulse: regions::puzzle::Bits,
    /// Cases éclairées (tutoriel).
    pub glow: regions::puzzle::Bits,
    /// Tutoriel : la grille de cet écran est finie.
    pub tutorial_won: bool,
    elapsed: f32,
    /// Temps depuis l'ouverture (animations).
    t: f32,
    /// Instant de pose de chaque pièce (pour l'animation d'apparition).
    placed_at: Vec<f32>,
    /// Case refusée qui tremble, et depuis quand.
    refusal: Option<Refusal>,
    drag: Option<Drag>,
    hint: Option<(Hint, f32)>,
    /// Étape de l'indice affiché : 1 la zone et le nom, 2 la phrase, 3 les marques qui en découlent.
    hint_stage: u8,
    /// Loupe : active pendant l'appui en cours (grandes grilles).
    loupe: bool,
    paused: bool,
    outcome: Option<Outcome>,
    particles: Vec<Particle>,
    /// Sons programmés (instant, son).
    sched: Vec<(f32, Ev)>,
    lives: Option<u32>,
    /// Couleur de chaque région (indice dans les couleurs de l'univers).
    colors: Vec<usize>,
    hints_free: bool,
    hints_allowed: bool,
    /// Une seule erreur perd la grille (Épreuve d'entrée).
    sudden_death: bool,
    /// Variante cavalier : les cases de cavalier s'allument une seconde à chaque pose (pas en Lucifer).
    show_jumps: bool,
    /// Leçon muette d'une variante en cours : son instant de départ.
    lesson: Option<f32>,
    /// L'habillage de cette grille (l'univers, avec le porc-épic pour « Piquants longs » au Pré).
    look: Universe,
    best_before: u32,
    tuto: bool,
}

/// Identifiant du conseil « leçon vue » d'une variante.
fn lesson_tip(variant: u8) -> &'static str {
    if variant == 1 {
        "lesson_x2"
    } else {
        "lesson_knight"
    }
}

/// Le bouton « maison » de l'en-tête : retour au menu.
const HOME_BUTTON: Vec2 = vec2(V_W - 64.0, 70.0);

/// Le plateau : un carré centré sous l'en-tête.
fn board_rect() -> Rect {
    Rect::new(24.0, 216.0, V_W - 48.0, V_W - 48.0)
}

pub fn fmt_time(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

impl Play {
    pub fn new(level: Level, kind: PlayKind, ctx: &Ctx) -> Play {
        let (skill, i, tutorial) = match kind {
            PlayKind::Campaign(s, i) => (s, i, false),
            PlayKind::Tutorial(_) => (Skill::Easy, 0, true),
            PlayKind::Trial(i) => (Skill::Hard, i, false),
        };
        let trial = matches!(kind, PlayKind::Trial(_));
        let variant = variant_of(&level.p);
        let mut look = univers::UNIVERSES[ctx.universe];
        if level.p.knight && look.piece == univers::Piece::Hedgehog {
            look.piece = univers::Piece::Porcupine;
        }
        let lucifer = skill == Skill::Lucifer;
        let auto = ctx.save.auto_cross && !lucifer;
        let n = level.p.n as usize;
        let colors = univers::assign_colors(&level.p.region_ids(), n, &univers::UNIVERSES[ctx.universe]);
        let mut play = Play {
            colors,
            kind,
            board: Board::new(&level.p, auto && !tutorial),
            pulse: 0,
            glow: 0,
            tutorial_won: false,
            level,
            elapsed: 0.0,
            t: 0.0,
            placed_at: vec![-1.0; n * n],
            refusal: None,
            drag: None,
            hint: None,
            hint_stage: 0,
            loupe: false,
            paused: false,
            outcome: None,
            particles: Vec::new(),
            sched: Vec::new(),
            lives: if lucifer { Some(3) } else { None },
            hints_free: skill == Skill::Easy && !trial,
            hints_allowed: !lucifer && !tutorial && !trial,
            sudden_death: trial,
            show_jumps: !lucifer,
            lesson: if variant != 0 && !tutorial && !ctx.save.tip_seen(lesson_tip(variant)) { Some(0.0) } else { None },
            look,
            best_before: if tutorial || trial { 0 } else { ctx.save.level_best(skill, i) },
            tuto: false,
        };
        play.restore(ctx);
        play
    }

    pub fn cell_at(&self, p: Vec2) -> Option<usize> {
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

    pub fn cell_center(&self, i: usize) -> Vec2 {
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
                ctx.audio.place(ctx.universe, i / self.board.n());
                self.burst(i, 8, ctx);
            }
            Tap::Won => {
                self.placed_at[i] = self.t;
                ctx.audio.place(ctx.universe, i / self.board.n());
                if matches!(self.kind, PlayKind::Tutorial(k) if k < 6) {
                    self.tutorial_won = true;
                } else {
                    self.finish(true, ctx);
                }
            }
            Tap::Wrong => {
                if matches!(self.kind, PlayKind::Tutorial(_)) {
                    // Le tutoriel ne compte pas d'erreur, et la case n'est pas barrée.
                    self.board.errors = 0;
                    self.board.wrong &= !bit(i);
                }
                let (conflict, zone) = self.conflict_with(i);
                self.refusal = Some(Refusal { cell: i, t: self.t, conflict, zone });
                ctx.audio.play(Sfx::Wrong);
                // Pas de conflit visible : la pose respectait les règles, mais n'est pas la solution. En
                // Facile, l'indice se propose de lui-même.
                if conflict.is_none() && self.hints_free {
                    if let Some(h) = self.board.take_hint() {
                        self.hint = Some((h, self.t));
                        self.hint_stage = 1;
                        return;
                    }
                }
                if let Some(l) = &mut self.lives {
                    *l = l.saturating_sub(1);
                    if *l == 0 {
                        self.finish(false, ctx);
                    }
                }
                if self.sudden_death {
                    self.finish(false, ctx);
                }
            }
            Tap::Nothing => {}
        }
        self.hint = None;
    }

    /// Tutoriel : montre le refus d'une pièce en `i` (sans erreur ni marque).
    pub fn demo_refuse(&mut self, i: usize, ctx: &Ctx) {
        let (conflict, zone) = self.conflict_with(i);
        self.refusal = Some(Refusal { cell: i, t: self.t, conflict, zone });
        ctx.audio.play(Sfx::Wrong);
    }

    /// Tutoriel : la case `i` reçoit une pièce, avec son animation.
    pub fn demo_place(&mut self, i: usize, ctx: &Ctx) {
        self.placed_at[i] = self.t;
        ctx.audio.place(ctx.universe, i / self.board.n());
    }

    /// En quittant : met à jour le temps de la grille en cours, si c'est bien elle qui est enregistrée (une
    /// grille seulement regardée n'efface jamais celle qu'on avait commencée).
    fn persist_time(&self, ctx: &mut Ctx) {
        let (skill, i) = match self.kind {
            PlayKind::Campaign(skill, i) => (skill, i),
            PlayKind::Trial(i) => (Skill::Hard, i),
            PlayKind::Tutorial(_) => return,
        };
        let mode = self.kind.mode();
        let mine = ctx.save.resume_of(mode).map_or(false, |r| r.mode == mode && r.skill as usize == skill.index() && r.level as usize == i);
        if mine {
            self.persist(ctx);
        }
    }

    /// Mémorise la grille en cours dans la sauvegarde (reprise après fermeture du jeu).
    fn persist(&self, ctx: &mut Ctx) {
        let (skill, i) = match self.kind {
            PlayKind::Campaign(skill, i) => (skill, i),
            PlayKind::Trial(i) => (Skill::Hard, i),
            PlayKind::Tutorial(_) => return,
        };
        if self.outcome.is_some() {
            return;
        }
        let list = |b: regions::puzzle::Bits| cells(b).map(|i| i as u8).collect::<Vec<u8>>();
        *ctx.save.resume_slot(self.kind.mode()) = Some(crate::save::Resume {
            mode: self.kind.mode(),
            skill: skill.index() as u8,
            level: i as u32,
            stars: list(self.board.stars),
            crosses: list(self.board.crosses),
            auto: list(self.board.auto),
            wrong: list(self.board.wrong),
            errors: self.board.errors,
            hints: self.board.hints,
            elapsed: self.elapsed,
            log: Vec::new(),
        });
        ctx.save.store();
    }

    /// Reprend la grille enregistrée si c'est celle-ci.
    fn restore(&mut self, ctx: &Ctx) {
        let (skill, i) = match self.kind {
            PlayKind::Campaign(skill, i) => (skill, i),
            PlayKind::Trial(i) => (Skill::Hard, i),
            PlayKind::Tutorial(_) => return,
        };
        let Some(r) = ctx.save.resume_of(self.kind.mode()) else { return };
        if r.mode != self.kind.mode() || r.skill as usize != skill.index() || r.level as usize != i {
            return;
        }
        let bits = |v: &Vec<u8>| v.iter().fold(0u128, |m, &c| m | bit(c as usize));
        // On ne reprend que des pièces justes.
        self.board.stars = bits(&r.stars) & self.board.solution;
        self.board.crosses = bits(&r.crosses) & !self.board.stars;
        self.board.auto = bits(&r.auto) & self.board.crosses;
        self.board.wrong = bits(&r.wrong) & !self.board.solution;
        self.board.errors = r.errors;
        self.board.hints = r.hints;
        self.elapsed = r.elapsed;
        if let Some(l) = &mut self.lives {
            *l = l.saturating_sub(r.errors);
        }
        // Une grille reprise a déjà montré sa leçon.
        self.lesson = None;
    }

    pub fn time(&self) -> f32 {
        self.t
    }

    /// La pièce posée avec laquelle une pièce en `i` serait en conflit visible, et la zone du conflit.
    fn conflict_with(&self, i: usize) -> (Option<usize>, regions::puzzle::Bits) {
        let g = &self.board.g;
        let k = g.k;
        for j in cells(self.board.stars) {
            if g.nbr[i] & bit(j) != 0 {
                return (Some(j), bit(i) | bit(j));
            }
        }
        for u in [Unit::Row(g.row_of(i) as u8), Unit::Col(g.col_of(i) as u8), Unit::Region(g.region_of[i])] {
            let m = g.mask(u);
            if (m & self.board.stars).count_ones() >= k {
                return (cells(m & self.board.stars).next(), m);
            }
        }
        (None, 0)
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
                col: shade(u.regions[self.colors[self.board.g.region_of[i] as usize]], 0.8),
                r: rand::gen_range(3.0, 7.0),
                leaf: false,
            });
        }
    }

    fn finish(&mut self, won: bool, ctx: &mut Ctx) {
        if self.outcome.is_some() {
            return;
        }
        let secs = self.elapsed.round() as u32;
        let errors = self.errors_total();
        let under = secs <= self.level.target_secs();
        let stars = if won { 1 + (errors == 0) as u8 + under as u8 } else { 0 };
        let record = won && (self.best_before == 0 || secs < self.best_before);
        if won {
            // La grille joue sa mélodie, colonne par colonne : la note de la ligne de chaque pièce.
            let n = self.board.n();
            for c in 0..n {
                for i in cells(self.board.stars & self.board.g.cols[c]) {
                    self.sched.push((self.t + c as f32 * 0.09, Ev::Note(i / n)));
                }
            }
            if univers::UNIVERSES[ctx.universe].piece == univers::Piece::Hedgehog {
                self.sched.push((self.t + n as f32 * 0.09 + 0.15, Ev::Fx(Sfx::Sniff)));
            }
            *ctx.save.resume_slot(self.kind.mode()) = None;
            match self.kind {
                PlayKind::Campaign(skill, i) => {
                    ctx.save.campaign_won(skill, i, stars, secs, errors == 0);
                }
                PlayKind::Tutorial(_) => ctx.save.mark_tip("tuto_done"),
                PlayKind::Trial(_) => {
                    ctx.save.give(crate::save::OWN_TRIAL);
                    ctx.save.solved_total += 1;
                    ctx.save.perfect_total += 1;
                }
            }
            ctx.save.store();
            let u = &univers::UNIVERSES[ctx.universe];
            if u.piece == univers::Piece::Hedgehog {
                // Douze feuilles qui tourbillonnent au-dessus du plateau.
                let r = board_rect();
                for k in 0..12 {
                    self.particles.push(Particle {
                        p: vec2(r.x + r.w * (k as f32 + 0.5) / 12.0, r.y + rand::gen_range(0.0, r.h * 0.6)),
                        v: vec2(rand::gen_range(-80.0, 80.0), rand::gen_range(-260.0, -140.0)),
                        life: rand::gen_range(1.1, 1.6),
                        col: [univers::hex(0x86B67A), univers::hex(0xC5913A), univers::hex(0xC7CA62)][k % 3],
                        r: rand::gen_range(9.0, 14.0),
                        leaf: true,
                    });
                }
            } else {
                // Confettis aux couleurs des régions.
                for k in 0..90 {
                    let x = rand::gen_range(0.0, V_W);
                    self.particles.push(Particle {
                        p: vec2(x, rand::gen_range(-200.0, 0.0)),
                        v: vec2(rand::gen_range(-60.0, 60.0), rand::gen_range(200.0, 420.0)),
                        life: rand::gen_range(1.6, 3.0),
                        col: u.regions[k % 11],
                        r: rand::gen_range(5.0, 10.0),
                        leaf: false,
                    });
                }
            }
        } else {
            ctx.audio.play(Sfx::Lose);
            *ctx.save.resume_slot(self.kind.mode()) = None;
            ctx.save.store();
        }
        for k in 0..stars {
            self.sched.push((self.t + 1.7 + k as f32 * 0.3, Ev::Fx(Sfx::Star)));
        }
        self.outcome = Some(Outcome { won, stars, secs, errors, record, under, t: self.t });
    }

    pub fn update(&mut self, ctx: &mut Ctx, inp: &Input) -> PlayAction {
        let dt = get_frame_time().min(0.1);
        self.t += dt;
        // Sons programmés.
        let now = self.t;
        let due: Vec<Ev> = self.sched.iter().filter(|(t, _)| *t <= now).map(|(_, e)| *e).collect();
        self.sched.retain(|(t, _)| *t > now);
        for e in due {
            match e {
                Ev::Note(row) => ctx.audio.place(ctx.universe, row),
                Ev::Fx(f) => ctx.audio.play(f),
            }
        }
        for p in &mut self.particles {
            p.p += p.v * dt;
            if p.leaf {
                p.v.y += 260.0 * dt;
                p.v.x += (p.life * 9.0).sin() * 400.0 * dt;
            } else {
                p.v.y += 500.0 * dt;
            }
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
        if let Some(t0) = self.lesson {
            // La leçon muette dure 5 s ; un toucher la passe (après un court instant).
            let age = self.t - t0;
            if age > 5.4 || (age > 0.8 && inp.released) {
                self.lesson = None;
                ctx.save.mark_tip(lesson_tip(variant_of(&self.level.p)));
                ctx.save.store();
            }
            return PlayAction::None;
        }
        self.elapsed += dt;

        // En-tête : pause.
        // En-tête : retour au menu, en un toucher (la grille en cours reste enregistrée et se reprend).
        if !matches!(self.kind, PlayKind::Tutorial(_)) && ui::round_button_clicked(inp, HOME_BUTTON, 40.0) {
            ctx.audio.play(Sfx::Click);
            self.persist_time(ctx);
            return PlayAction::Home;
        }
        if !matches!(self.kind, PlayKind::Tutorial(_)) && ui::round_button_clicked(inp, vec2(64.0, 70.0), 40.0) {
            ctx.audio.play(Sfx::Click);
            self.paused = true;
            return PlayAction::None;
        }
        let before = (self.board.stars, self.board.crosses, self.board.wrong, self.board.hints);
        // Outils du bas : Annuler, Refaire, Indice.
        let tools = self.tool_rects();
        if ui::clicked(inp, tools[0]) && self.board.can_undo() {
            ctx.audio.play(Sfx::Click);
            self.board.undo();
            self.hint = None;
        }
        if ui::clicked(inp, tools[1]) && self.board.can_redo() {
            ctx.audio.play(Sfx::Click);
            self.board.redo();
            self.hint = None;
        }
        if self.hints_allowed && ui::clicked(inp, tools[2]) {
            ctx.audio.play(Sfx::Hint);
            if self.hint.is_some() {
                // Le même indice, une étape plus loin : il ne coûte rien de plus. À la 3e étape, rien de plus
                // à montrer tant que la grille n'a pas changé.
                self.hint_stage = (self.hint_stage + 1).min(3);
            } else if let Some(h) = self.board.take_hint() {
                self.hint = Some((h, self.t));
                self.hint_stage = 1;
            }
        }

        // Gestes sur le plateau.
        if inp.pressed {
            if let Some(i) = self.cell_at(inp.pos) {
                self.drag = Some(Drag { start: i, t0: self.t, cancelled: false, erase: self.board.is_cross(i), moved: false, last: i, count: 0 });
                self.loupe = false;
            }
        }
        let big = self.board.n() >= 10;
        if inp.down {
            let here = self.cell_at(inp.pos);
            let mut sound = None;
            if let Some(d) = &mut self.drag {
                if self.loupe && here != Some(d.start) {
                    // La loupe se ferme dès que le doigt quitte sa case : le geste devient un glissé.
                    self.loupe = false;
                }
                if !d.moved && !d.cancelled && big && here == Some(d.start) && self.t - d.t0 > 0.3 {
                    self.loupe = true;
                } else if let Some(i) = here {
                    if i != d.last && !d.cancelled {
                        if !d.moved {
                            d.moved = true;
                            if self.board.paint(d.start, d.erase) {
                                d.count += 1;
                                sound = Some(d.count);
                            }
                        }
                        if self.board.paint(i, d.erase) {
                            d.count += 1;
                            sound = Some(d.count);
                        }
                        d.last = i;
                    }
                }
            }
            if let Some(step) = sound {
                ctx.audio.tick(step - 1);
                self.hint = None;
            }
        }
        if inp.released {
            self.loupe = false;
            if let Some(d) = self.drag.take() {
                if d.moved {
                    self.board.end_drag();
                } else if !d.cancelled && self.cell_at(inp.pos) == Some(d.start) {
                    self.handle_tap(d.start, ctx);
                }
            }
        }
        if inp.released && (self.board.stars, self.board.crosses, self.board.wrong, self.board.hints) != before {
            self.persist(ctx);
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
            self.persist_time(ctx);
            return PlayAction::Home;
        }
        PlayAction::None
    }

    fn update_outcome(&mut self, ctx: &mut Ctx, inp: &Input) -> PlayAction {
        let o = self.outcome.as_ref().unwrap();
        if self.t - o.t < if o.won { 1.0 } else { 0.6 } {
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
        let u = &self.look;
        univers::draw_background(u, view, self.t);
        self.draw_header(ctx, u, inp);
        self.draw_board(ctx, u);
        if !matches!(self.kind, PlayKind::Tutorial(_)) {
            self.draw_tools(ctx, u, inp);
        }
        self.draw_hint_text(ctx, u);
        if self.tuto && self.outcome.is_none() {
            self.draw_tuto(ctx, u);
        }
        if self.loupe {
            self.draw_loupe(ctx, u, inp, view);
        }
        if let Some(t0) = self.lesson {
            self.draw_lesson(ctx, u, view, self.t - t0);
        }
        for p in &self.particles {
            let a = (p.life * 2.0).min(1.0);
            if p.leaf {
                let rot = p.life * 7.0 + p.r;
                draw_ellipse(p.p.x, p.p.y, p.r, p.r * 0.45, rot.to_degrees(), alpha(p.col, a));
                let d = vec2(rot.cos(), rot.sin()) * p.r;
                draw_line(p.p.x - d.x, p.p.y - d.y, p.p.x + d.x, p.p.y + d.y, 1.5, alpha(shade(p.col, 0.6), a));
            } else {
                draw_circle(p.p.x, p.p.y, p.r, alpha(p.col, a));
            }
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
        let title = match self.kind {
            PlayKind::Campaign(skill, i) => format!("{} · {}", tr(ctx.lang, crate::skill_name(skill)), fill(tr(ctx.lang, T::LevelN), &[&(i + 1).to_string()])),
            PlayKind::Trial(_) => tr(ctx.lang, T::Trial).to_string(),
            PlayKind::Tutorial(step) => {
                // Tutoriel : sept points, celui de l'écran en cours plus gros.
                for k in 0..7u8 {
                    let c = vec2(V_W * 0.5 + (k as f32 - 3.0) * 34.0, 120.0);
                    if k == step {
                        draw_circle(c.x, c.y, 11.0, u.accent);
                    } else {
                        draw_circle(c.x, c.y, 7.0, alpha(u.ink, if k < step { 0.6 } else { 0.2 }));
                    }
                }
                return;
            }
        };
        ui::round_button(inp, vec2(64.0, 70.0), 40.0, u.panel, |c| icon_pause(c, 18.0, u.ink));
        ui::round_button(inp, HOME_BUTTON, 40.0, u.panel, |c| icon_home(c, 36.0, u.ink));
        text_c(f, &title, V_W * 0.5, 70.0, fit_size(f, &title, 44.0, 440.0), u.ink);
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
        // Pièces restantes.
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
        // La variante, gravée sur le cadre : « ×2 » ou le cavalier piquant.
        let variant = variant_of(&self.level.p);
        if variant != 0 {
            let b = Rect::new(r.right() - 96.0, r.y - 46.0, 96.0, 44.0);
            rrect(b.x, b.y, b.w, b.h + 20.0, 16.0, u.border);
            let ink = alpha(WHITE, 0.92);
            if variant == 1 {
                text_c(&ctx.fonts.main, "×2", b.center().x, b.center().y + 2.0, 34.0, ink);
            } else {
                icon_knight(vec2(b.center().x, b.center().y + 4.0), 15.0, ink);
            }
        }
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
            let ci = self.colors[reg];
            let mut col = u.regions[ci];
            if focus != 0 && focus & bit(i) == 0 {
                // Hors de l'indice : couleur éteinte (grisée et un peu plus sombre).
                let l = 0.3 * col.r + 0.59 * col.g + 0.11 * col.b;
                col = shade(mix(col, Color::new(l, l, l, 1.0), 0.75), 0.88);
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
            univers::draw_pattern(ci, x, y, s, u.border, [0.12, 0.22, 0.35][ctx.save.pattern_level.min(2) as usize]);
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
            let gt = (s * 0.015).max(1.0);
            draw_line(r.x + o, r.y, r.x + o, r.bottom(), gt, alpha(u.border, 0.18));
            draw_line(r.x, r.y + o, r.right(), r.y + o, gt, alpha(u.border, 0.18));
        }
        // Frontières des régions.
        let th = (s * 0.055).max(3.0);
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
        // Tutoriel : cases qui pulsent, cases éclairées.
        for i in cells(self.pulse | self.glow) {
            let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
            let a = if self.glow & bit(i) != 0 { 0.35 } else { 0.18 + 0.22 * pulse };
            draw_rectangle(x, y, s, s, alpha(WHITE, a));
        }
        // Piquants longs : à chaque pose, les cases de cavalier s'allument une seconde, en pointillé.
        if g.knight && self.show_jumps {
            for j in cells(self.board.stars) {
                let age = self.t - self.placed_at[j];
                if self.placed_at[j] < 0.0 || age > 1.0 {
                    continue;
                }
                let a = 1.0 - age;
                for i in cells(g.jump[j] & !self.board.stars) {
                    let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
                    draw_rectangle(x, y, s, s, alpha(WHITE, 0.22 * a));
                    dashed_rrect(x + s * 0.12, y + s * 0.12, s * 0.76, s * 0.76, s * 0.14, (s * 0.04).max(2.0), s * 0.11, alpha(u.border, 0.75 * a));
                }
            }
        }
        // Refus : zone du conflit en rouge pâle, fil rouge vers la pièce en conflit.
        if let Some(rf) = &self.refusal {
            let age = self.t - rf.t;
            if age < 1.6 {
                let a = 1.0 - age / 1.6;
                for i in cells(rf.zone) {
                    let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
                    draw_rectangle(x, y, s, s, Color::new(0.85, 0.15, 0.15, 0.16 * a));
                }
                if let Some(j) = rf.conflict {
                    let (p0, p1) = (self.cell_center(rf.cell), self.cell_center(j));
                    let red = Color::new(0.86, 0.12, 0.14, 0.85 * a);
                    let w = (s * 0.06).max(3.0);
                    if g.jump[rf.cell] & bit(j) != 0 {
                        // Saut de cavalier : le fil rouge dessine le « L » (deux cases, puis une).
                        let (dr, dc) = ((j / n) as i32 - (rf.cell / n) as i32, (j % n) as i32 - (rf.cell % n) as i32);
                        let corner = if dr.abs() == 2 { vec2(p0.x, p1.y) } else { vec2(p1.x, p0.y) };
                        let _ = dc;
                        draw_line(p0.x, p0.y, corner.x, corner.y, w, red);
                        draw_line(corner.x, corner.y, p1.x, p1.y, w, red);
                        draw_circle(corner.x, corner.y, w * 0.5, red);
                    } else {
                        draw_line(p0.x, p0.y, p1.x, p1.y, w, red);
                    }
                    draw_circle(p0.x, p0.y, s * 0.06, Color::new(0.86, 0.12, 0.14, 0.85 * a));
                    draw_circle(p1.x, p1.y, s * 0.06, Color::new(0.86, 0.12, 0.14, 0.85 * a));
                }
            }
        }
        // Croix et pièces.
        for i in 0..n * n {
            let c = self.cell_center(i);
            let mut fx = univers::PieceFx::default();
            // Refus : les deux pièces se hérissent et sursautent.
            if let Some(rf) = &self.refusal {
                let age = self.t - rf.t;
                if (rf.cell == i || rf.conflict == Some(i)) && age < 0.45 {
                    let k = 1.0 - age / 0.45;
                    fx.bristle = k;
                    fx.lift = 0.06 * (age / 0.45 * std::f32::consts::PI).sin();
                }
            }
            if self.board.is_star(i) {
                // Victoire : les pièces sautent en vague, de gauche à droite, à 60 ms d'écart.
                if let Some(o) = &self.outcome {
                    if o.won {
                        let d = self.t - o.t - (i % n) as f32 * 0.06;
                        if (0.0..0.35).contains(&d) {
                            fx.lift = (d / 0.35 * std::f32::consts::PI).sin() * 0.15;
                        }
                    }
                }
                let pop = ((self.t - self.placed_at[i]) / 0.28).clamp(0.0, 1.0);
                univers::draw_piece_fx(u, c, s, if self.placed_at[i] < 0.0 { 1.0 } else { pop }, self.t + i as f32, fx);
            } else if self.board.is_wrong(i) {
                let ghost = self.refusal.as_ref().map_or(false, |rf| rf.cell == i && self.t - rf.t < 0.45);
                if ghost {
                    // La pièce refusée apparaît un instant, hérissée, avant de devenir une croix rouge.
                    univers::draw_piece_fx(u, c, s, 1.0, self.t, fx);
                    if self.refusal.as_ref().map_or(false, |rf| rf.conflict.is_none()) {
                        text_c(&ctx.fonts.main, "?", c.x + s * 0.3, c.y - s * 0.35, s * 0.4, rgb(214, 48, 49));
                    }
                } else {
                    univers::draw_cross(u, c, s, false, true);
                }
            } else if self.board.is_cross(i) {
                univers::draw_cross(u, c, s, self.board.auto & bit(i) != 0, false);
            }
        }
        // Indice, 3e étape : les marques qui découlent du raisonnement.
        if self.hint_stage >= 3 {
            if let Some((Hint::Step(st), _)) = &self.hint {
                for i in cells((st.crosses | self.board.implied()) & !self.board.crosses & !self.board.stars) {
                    univers::draw_cross(u, self.cell_center(i), s, true, false);
                }
                for i in cells(st.stars) {
                    let c = self.cell_center(i);
                    draw_circle_lines(c.x, c.y, s * 0.3, 4.0, alpha(u.accent, 0.5 + 0.5 * pulse));
                }
            }
        }
    }

    /// Loupe : les 3×3 cases autour du doigt, agrandies, au-dessus du doigt.
    fn draw_loupe(&self, ctx: &Ctx, u: &Universe, inp: &Input, view: Rect) {
        let Some(d) = &self.drag else { return };
        let n = self.board.n();
        let g = &self.board.g;
        let cs = 70.0;
        let size = cs * 3.0;
        let mut x0 = inp.pos.x - size * 0.5;
        let mut y0 = inp.pos.y - size - 90.0;
        x0 = x0.clamp(view.x + 8.0, view.right() - size - 8.0);
        if y0 < view.y + 8.0 {
            y0 = inp.pos.y + 90.0;
        }
        rrect(x0 - 10.0, y0 - 6.0, size + 20.0, size + 20.0, 22.0, Color::new(0.0, 0.0, 0.1, 0.22));
        rrect(x0 - 10.0, y0 - 10.0, size + 20.0, size + 20.0, 22.0, u.border);
        let (r0, c0) = ((d.start / n) as i32, (d.start % n) as i32);
        for dr in -1..=1 {
            for dc in -1..=1 {
                let (rr, cc) = (r0 + dr, c0 + dc);
                let (x, y) = (x0 + (dc + 1) as f32 * cs, y0 + (dr + 1) as f32 * cs);
                if rr < 0 || cc < 0 || rr >= n as i32 || cc >= n as i32 {
                    draw_rectangle(x, y, cs, cs, shade(u.border, 1.3));
                    continue;
                }
                let i = rr as usize * n + cc as usize;
                let ci = self.colors[g.region_of[i] as usize];
                draw_rectangle(x, y, cs + 0.5, cs + 0.5, u.regions[ci]);
                univers::draw_pattern(ci, x, y, cs, u.border, [0.12, 0.22, 0.35][ctx.save.pattern_level.min(2) as usize]);
                let c = vec2(x + cs * 0.5, y + cs * 0.5);
                if self.board.is_star(i) {
                    univers::draw_piece(u, c, cs, 1.0, self.t + i as f32);
                } else if self.board.is_wrong(i) {
                    univers::draw_cross(u, c, cs, false, true);
                } else if self.board.is_cross(i) {
                    univers::draw_cross(u, c, cs, self.board.auto & bit(i) != 0, false);
                }
                // Frontières de régions dans la loupe.
                let th = 4.0;
                if cc + 1 < n as i32 && dc < 1 && g.region_of[i] != g.region_of[i + 1] {
                    draw_line(x + cs, y, x + cs, y + cs, th, u.border);
                }
                if rr + 1 < n as i32 && dr < 1 && g.region_of[i] != g.region_of[i + n] {
                    draw_line(x, y + cs, x + cs, y + cs, th, u.border);
                }
            }
        }
        draw_rectangle_lines(x0 + cs + 2.0, y0 + cs + 2.0, cs - 4.0, cs - 4.0, 5.0, u.accent);
    }

    fn draw_tools(&self, ctx: &Ctx, u: &Universe, inp: &Input) {
        let f = &ctx.fonts.main;
        let tools = self.tool_rects();
        let labels = [T::Undo, T::Redo, T::Hint];
        for (k, r) in tools.iter().enumerate() {
            let enabled = match k {
                0 => self.board.can_undo(),
                1 => self.board.can_redo(),
                _ => self.hints_allowed,
            };
            let col = if enabled { u.panel } else { shade(u.panel, 0.88) };
            let pressed = enabled && ui::pressed_on(inp, *r) && self.outcome.is_none() && !self.paused;
            button_face(*r, col, pressed, 26.0);
            let dy = button_content_dy(pressed);
            let ic = vec2(r.center().x, r.y + 32.0 + dy);
            let ink = if enabled { u.ink } else { alpha(u.ink, 0.3) };
            match k {
                0 => icon_turn(ic, 20.0, ink, -1.0),
                1 => icon_turn(ic, 20.0, ink, 1.0),
                _ => icon_bulb(ic, 18.0, ink),
            }
            let label = tr(ctx.lang, labels[k]);
            text_c(f, label, r.center().x, r.y + 68.0 + dy, fit_size(f, label, 28.0, r.w - 16.0), ink);
            if k == 2 && self.hints_allowed {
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
                let g = &self.board.g;
                // Pièces qui manquent à une contrainte (les phrases de « Deux par ligne » le disent).
                let need = |u: &Unit| g.k.saturating_sub((g.mask(*u) & self.board.stars).count_ones());
                match st.tech {
                    Tech::Neighbors if g.knight => tr(lang, T::HintNeighborsKnight).to_string(),
                    Tech::Neighbors => tr(lang, T::HintNeighbors).to_string(),
                    Tech::Complete if g.k > 1 => fill(tr(lang, [T::HintCompleteRowK, T::HintCompleteColK, T::HintCompleteRegionK][kind(&st.units[0])]), &[&g.k.to_string()]),
                    Tech::Complete => tr(lang, [T::HintCompleteRow, T::HintCompleteCol, T::HintCompleteRegion][kind(&st.units[0])]).to_string(),
                    Tech::LastCells if st.stars.count_ones() > 1 => {
                        fill(tr(lang, [T::HintLastRowK, T::HintLastColK, T::HintLastRegionK][kind(&st.units[0])]), &[&st.stars.count_ones().to_string()])
                    }
                    Tech::LastCells => tr(lang, [T::HintLastRow, T::HintLastCol, T::HintLastRegion][kind(&st.units[0])]).to_string(),
                    Tech::Confined => {
                        let nd = need(&st.units[0]);
                        let key = match (kind(&st.units[0]), kind(&st.units[1]), nd > 1) {
                            (2, 0, false) => T::HintRegionInRow,
                            (2, 1, false) => T::HintRegionInCol,
                            (0, 2, false) => T::HintRowInRegion,
                            (1, 2, false) => T::HintColInRegion,
                            (2, 0, true) => T::HintRegionInRowK,
                            (2, 1, true) => T::HintRegionInColK,
                            (0, 2, true) => T::HintRowInRegionK,
                            (1, 2, true) => T::HintColInRegionK,
                            (0, 1, _) => T::HintRowsInCols,
                            _ => T::HintColsInRows,
                        };
                        if nd > 1 {
                            fill(tr(lang, key), &[&nd.to_string()])
                        } else {
                            fill(tr(lang, key), &["1", "1"])
                        }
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
                    Tech::Squeeze if g.k > 1 => tr(lang, T::HintSqueezeK).to_string(),
                    Tech::Squeeze => tr(lang, T::HintSqueeze).to_string(),
                    Tech::Contradiction => tr(lang, if st.stars != 0 { T::HintContraStar } else { T::HintContraCross }).to_string(),
                }
            }
        };
        Some(s)
    }

    /// Nom de la technique de l'indice affiché.
    fn hint_title(&self) -> Option<T> {
        let (h, _) = self.hint.as_ref()?;
        Some(match h {
            Hint::BadCross(_) => T::TechBadCross,
            Hint::Step(st) => [
                T::TechNeighbors,
                T::TechComplete,
                T::TechLastCells,
                T::TechConfined,
                T::TechSqueeze,
                T::TechPair,
                T::TechTriple,
                T::TechQuad,
                T::TechContradiction,
            ][st.tech.index()],
        })
    }

    fn draw_hint_text(&self, ctx: &Ctx, u: &Universe) {
        let Some(title) = self.hint_title() else { return };
        let f = &ctx.fonts.main;
        let y = board_rect().bottom() + 180.0;
        let r = Rect::new(24.0, y, V_W - 48.0, 165.0);
        rrect(r.x, r.y, r.w, r.h, 24.0, alpha(u.panel, 0.94));
        icon_bulb(vec2(r.x + 40.0, r.y + 32.0), 14.0, u.accent);
        draw_text_left(f, tr(ctx.lang, title), r.x + 66.0, r.y + 32.0, 30.0, u.accent);
        if self.hint_stage >= 2 {
            if let Some(txt) = self.hint_text(ctx) {
                text_wrap_c(f, &txt, r.center().x, r.y + 56.0, 24.0, r.w - 40.0, u.ink);
            }
        } else {
            text_wrap_c(f, tr(ctx.lang, T::HintMore), r.center().x, r.y + 70.0, 24.0, r.w - 40.0, alpha(u.ink, 0.6));
        }
    }

    /// Leçon muette d'une variante, 5 s (verdict §7.1).
    ///
    /// - Deux par ligne : une ligne s'allume ; deux pièces s'y posent, puis une troisième est refusée.
    /// - Piquants longs : une pièce est posée ; ses 16 cases interdites s'allument ; une pièce à un saut de
    ///   cavalier est refusée, et le fil rouge dessine le « L ».
    fn draw_lesson(&self, ctx: &Ctx, u: &Universe, view: Rect, age: f32) {
        let f = &ctx.fonts.main;
        let k = (age / 0.25).min(1.0);
        draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.55 * k));
        let card = Rect::new(50.0, 230.0, V_W - 100.0, 820.0);
        rrect(card.x, card.y + 10.0, card.w, card.h, 36.0, Color::new(0.0, 0.0, 0.1, 0.2 * k));
        rrect(card.x, card.y, card.w, card.h, 36.0, alpha(u.panel, k));
        let variant = variant_of(&self.level.p);
        let title = tr(ctx.lang, if variant == 1 { T::VariantTwo } else { T::VariantKnight });
        text_c(f, title, V_W * 0.5, card.y + 70.0, 52.0, alpha(u.ink, k));
        // Une mini-grille d'une seule couleur : la règle, sans les régions.
        let (rows, cols) = if variant == 1 { (3usize, 6usize) } else { (5, 5) };
        let cs = 88.0;
        let x0 = V_W * 0.5 - cols as f32 * cs * 0.5;
        let y0 = card.y + 140.0;
        let base = u.regions[u.order[1] as usize];
        rrect(x0 - 8.0, y0 - 8.0, cols as f32 * cs + 16.0, rows as f32 * cs + 16.0, 18.0, alpha(u.border, k));
        let at = |r: usize, c: usize| vec2(x0 + (c as f32 + 0.5) * cs, y0 + (r as f32 + 0.5) * cs);
        let red = Color::new(0.86, 0.12, 0.14, 0.85);
        for r in 0..rows {
            for c in 0..cols {
                let (x, y) = (x0 + c as f32 * cs, y0 + r as f32 * cs);
                let mut col = base;
                if variant == 1 && r == 1 && age > 0.5 {
                    col = mix(base, WHITE, 0.45 * ((age - 0.5) / 0.3).min(1.0));
                }
                draw_rectangle(x, y, cs + 0.5, cs + 0.5, alpha(col, k));
                draw_rectangle_lines(x, y, cs, cs, 1.5, alpha(u.border, 0.25 * k));
            }
        }
        let refused = |p: Vec2, t: f32| {
            // La pièce refusée tremble, puis s'efface.
            let a = (1.0 - (t - 0.6).max(0.0) / 0.6).clamp(0.0, 1.0);
            let shake = (t * 40.0).sin() * 6.0 * (1.0 - t / 0.6).max(0.0);
            if a > 0.0 {
                univers::draw_piece_fx(u, p + vec2(shake, 0.0), cs, 1.0, self.t, univers::PieceFx { bristle: 1.0, lift: 0.0 });
            }
            a
        };
        if variant == 1 {
            let pieces = [(1.2, 0usize), (2.0, 3usize)];
            for (t, c) in pieces {
                if age > t {
                    univers::draw_piece(u, at(1, c), cs, ((age - t) / 0.28).min(1.0), self.t + c as f32);
                }
            }
            if age > 3.0 {
                let a = refused(at(1, 5), age - 3.0);
                if a > 0.0 {
                    let w = 5.0;
                    for (_, c) in pieces {
                        let (p0, p1) = (at(1, 5), at(1, c));
                        draw_line(p0.x, p0.y, p1.x, p1.y, w, alpha(red, a));
                    }
                }
            }
        } else {
            let mid = (2usize, 2usize);
            if age > 0.6 {
                univers::draw_piece(u, at(mid.0, mid.1), cs, ((age - 0.6) / 0.28).min(1.0), self.t);
            }
            if age > 1.3 {
                let a = ((age - 1.3) / 0.3).min(1.0);
                let i = mid.0 * 5 + mid.1;
                let touch = regions::puzzle::touching(5, i);
                let jump = regions::puzzle::knight_jumps(5, i);
                for j in cells(touch | jump) {
                    let (x, y) = (x0 + (j % 5) as f32 * cs, y0 + (j / 5) as f32 * cs);
                    draw_rectangle(x, y, cs, cs, alpha(WHITE, 0.3 * a));
                    if jump & bit(j) != 0 {
                        dashed_rrect(x + 10.0, y + 10.0, cs - 20.0, cs - 20.0, 12.0, 3.5, 10.0, alpha(u.border, 0.8 * a));
                    } else {
                        univers::draw_cross(u, vec2(x + cs * 0.5, y + cs * 0.5), cs, true, false);
                    }
                }
            }
            if age > 3.0 {
                let (pr, pc) = (0usize, 1usize);
                let a = refused(at(pr, pc), age - 3.0);
                if a > 0.0 {
                    let (p0, p1) = (at(pr, pc), at(mid.0, mid.1));
                    let corner = vec2(p0.x, p1.y);
                    draw_line(p0.x, p0.y, corner.x, corner.y, 5.0, alpha(red, a));
                    draw_line(corner.x, corner.y, p1.x, p1.y, 5.0, alpha(red, a));
                }
            }
        }
        let rule = tr(ctx.lang, if variant == 1 { T::VariantTwoRule } else { T::VariantKnightRule });
        text_wrap_c(f, rule, V_W * 0.5, y0 + rows as f32 * cs + 50.0, 30.0, card.w - 70.0, alpha(u.ink, 0.85 * k));
        // Le temps qui reste, en fine barre.
        let left = (1.0 - age / 5.4).clamp(0.0, 1.0);
        rrect(card.x + 60.0, card.bottom() - 36.0, (card.w - 120.0) * left, 10.0, 5.0, alpha(u.accent, 0.8 * k));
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
        let delay = if o.won { 1.3 } else { 0.3 };
        let k = ((self.t - o.t - delay) / 0.5).clamp(0.0, 1.0);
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
                let ts = ((self.t - o.t - 1.7 - s as f32 * 0.3) / 0.35).clamp(0.0, 1.0);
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
            if matches!(self.kind, PlayKind::Trial(_)) {
                text_c(f, tr(ctx.lang, T::TrialWon), cx, card.y + 270.0, 40.0, u.accent);
            }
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
            let medal = self.level.medal(o.secs);
            if medal > 0 {
                // Médaille de temps, et son nom.
                let my = card.y + 480.0;
                icon_medal(vec2(card.x + 110.0, my + 6.0), 26.0, medal);
                draw_text_left(f, tr(ctx.lang, [T::MedalBronze, T::MedalSilver, T::MedalGold][medal as usize - 1]), card.x + 152.0, my, 34.0, shade(medal_color(medal), 0.7));
                draw_text_right(f, &t_line, card.right() - 50.0, my, 30.0, if o.record { u.accent } else { u.ink });
            } else {
                text_c(f, &t_line, cx, card.y + 490.0, 34.0, if o.record { u.accent } else { u.ink });
            }
        } else {
            text_c(f, tr(ctx.lang, T::Lost), cx, card.y + 90.0, 70.0, u.ink);
            let why = if self.sudden_death { T::TrialLost } else { T::LostReason };
            text_wrap_c(f, tr(ctx.lang, why), cx, card.y + 170.0, 34.0, card.w - 80.0, u.ink);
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
