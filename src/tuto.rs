//! Le tutoriel, une règle par écran (retour d'un premier test, 29/11/2026 : le tutoriel muet ne suffisait
//! pas). Chaque écran a une phrase, la zone concernée s'allume, et le joueur fait le geste ; il passe à
//! l'écran suivant dès que c'est fait. Aucune erreur n'est comptée ; un bouton permet de passer.
//!
//! 1. Toucher une fois : une croix ; deux fois : un hérisson. 2. Un par ligne. 3. Un par colonne.
//! 4. Jamais collés, même par un coin. 5. Un par couleur. 6. La dernière case d'une couleur.
//! 7. Une couleur qui tient dans une ligne. 8. Une petite grille seul. 9. Une grille qui demande l'étape 7.

use macroquad::prelude::*;

use regions::campaign::Level;
use regions::gen;
use regions::human::{self, Grade, State, Tech};
use regions::puzzle::{bit, cells, Bits, Puzzle};
use regions::rng::Rng;

use crate::gfx::*;
use crate::play::{Play, PlayAction, PlayKind};
use crate::secours::Carte;
use crate::i18n::{tr, T};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::Ctx;

pub const STEPS: u8 = 9;

/// La phrase de chaque écran.
const CAPTIONS: [T; STEPS as usize] =
    [T::TutoFirst, T::TutoRow, T::TutoCol, T::TutoTouch, T::TutoRegion, T::TutoLast, T::TutoConfined, T::TutoAlone, T::TutoFinal];

/// Un geste de la main fantôme.
enum Act {
    Move(usize),
    /// Toucher : une case vide reçoit une croix ; une croix devient un hérisson (c'est le second toucher
    /// d'un double toucher, que [`Act::Press`] commence).
    Tap(usize),
    /// Le premier toucher d'un double toucher : la main seule, la grille ne bouge pas (dans le jeu, la croix
    /// s'en va un instant puis revient avec la pièce).
    Press(usize),
    /// Tout remettre comme au début de l'écran, et rendre la main au joueur.
    Reset,
}

enum Goal {
    /// La grille est finie.
    Won,
    /// Ces cases sont toutes barrées.
    Crossed(Bits),
    /// Un hérisson est posé sur cette case.
    Placed(usize),
}

/// « J'ai déjà une partie », en haut à gauche, au-dessus des points : ni la grille ni la phrase n'y vont, sur aucun écran.
const DEJA: Rect = Rect { x: 40.0, y: 36.0, w: 420.0, h: 64.0 };

pub struct Tuto {
    pub step: u8,
    /// Le tout premier écran d'un joueur sans partie : il peut dire qu'il en a une ailleurs.
    premier: bool,
    /// La carte qu'il ouvre alors, par-dessus le tutoriel, qui attend.
    pub carte: Option<Carte>,
    play: Play,
    preset: (Bits, Bits),
    script: Vec<(f32, Act)>,
    next_act: usize,
    /// La démonstration est finie : le joueur a la main.
    playing: bool,
    goal: Goal,
    hand: Vec2,
    hand_target: Vec2,
    /// Instant du dernier appui de la main (pour l'animation).
    hand_tap: f32,
    success_t: Option<f32>,
    idle: f32,
    /// Les cases qui pulsent (la règle en jeu) et celles qui s'allument (le geste attendu).
    base_pulse: Bits,
    base_glow: Bits,
}

/// Où va la sortie de l'écran.
pub enum TutoAction {
    None,
    Next(u8),
    Home,
}

fn level_of(p: Puzzle) -> Level {
    let gr = human::grade(&p.geom(), Tech::Contradiction);
    Level { score: gr.score, hardest: gr.hardest.map_or(0, |t| t.index() as u8), p }
}

/// Une grille au hasard qui remplit la condition (graines fixes : le tutoriel est toujours le même).
fn find(n: usize, seed: u64, ok: impl Fn(&Puzzle, &Grade) -> bool) -> Puzzle {
    let mut rng = Rng::new(seed);
    loop {
        let (p, gr) = gen::generate(n, 1, 0.3, Tech::Contradiction, &mut rng);
        if ok(&p, &gr) {
            return p;
        }
    }
}

impl Tuto {
    pub fn new(step: u8, ctx: &Ctx) -> Tuto {
        let step = step.min(STEPS - 1);
        let Page { p, stars, crosses, script, goal, pulse: base_pulse, glow: base_glow } = build(step);
        let mut play = Play::new(level_of(p), PlayKind::Tutorial(step), ctx);
        play.board.stars = stars;
        play.board.crosses = crosses;
        play.pulse = base_pulse;
        play.glow = base_glow;
        play.glow_place = matches!(goal, Goal::Placed(_));
        let start = vec2(V_W * 0.62, V_H * 0.92);
        let playing = script.is_empty();
        Tuto {
            step,
            premier: false,
            carte: None,
            play,
            preset: (stars, crosses),
            script,
            next_act: 0,
            playing,
            goal,
            hand: start,
            hand_target: start,
            hand_tap: -10.0,
            success_t: None,
            idle: 0.0,
            base_pulse,
            base_glow,
        }
    }

    /// Le tutoriel du premier lancement, quand aucune partie n'existe.
    pub fn premier(ctx: &Ctx) -> Tuto {
        Tuto { premier: true, ..Tuto::new(0, ctx) }
    }

    fn reset(&mut self) {
        self.play.board.stars = self.preset.0;
        self.play.board.crosses = self.preset.1;
        self.play.board.auto = 0;
        self.play.board.wrong = 0;
        self.play.board.errors = 0;
        self.play.pulse = self.base_pulse;
        self.play.glow = self.base_glow;
    }

    pub fn update(&mut self, ctx: &mut Ctx, inp: &Input) -> TutoAction {
        if self.carte.is_some() {
            return TutoAction::None;
        }
        if self.premier && ui::clicked(inp, DEJA) {
            ctx.audio.play(Sfx::Click);
            self.carte = Some(Carte::DejaUnePartie);
            return TutoAction::None;
        }
        // Passer le tutoriel.
        let skip = vec2(V_W - 64.0, 70.0);
        if !self.play.has_outcome() && ui::round_button_clicked(inp, skip, 40.0) {
            ctx.audio.play(Sfx::Click);
            ctx.save.mark_tip("tuto_done");
            ctx.save.store();
            return TutoAction::Home;
        }
        // `down` reste vrai tant que le doigt appuie : sinon la grille croirait le geste repris par le système.
        let none = Input { pos: vec2(-1000.0, -1000.0), pressed: false, down: inp.down, released: false, press_pos: vec2(-1000.0, -1000.0), scroll: 0.0 };
        let live = self.playing && self.success_t.is_none() && !inp.pos.abs_diff_eq(skip, 50.0) && !(self.premier && DEJA.contains(inp.press_pos));
        let action = self.play.update(ctx, if live { inp } else { &none });
        let t = self.play.time();
        let dt = get_frame_time().clamp(0.0, 0.1);
        self.hand += (self.hand_target - self.hand) * (dt * 9.0).min(1.0);

        // Démonstration de la main fantôme.
        if !self.playing {
            while self.next_act < self.script.len() && self.script[self.next_act].0 <= t {
                let act = std::mem::replace(&mut self.script[self.next_act].1, Act::Reset);
                self.run(act, ctx);
                self.next_act += 1;
            }
            return TutoAction::None;
        }

        // Le dernier écran se termine par la vraie victoire, puis l'accueil.
        if self.step == STEPS - 1 {
            if let PlayAction::Next | PlayAction::Home | PlayAction::Replay = action {
                ctx.save.mark_tip("tuto_done");
                ctx.save.store();
                return TutoAction::Home;
            }
        }

        // Aides quand le joueur ne fait rien (les deux grilles à faire seul).
        if inp.pressed {
            self.idle = 0.0;
            self.play.pulse = self.base_pulse;
            self.play.glow = self.base_glow;
            self.play.glow_place = matches!(self.goal, Goal::Placed(_));
        } else {
            self.idle += dt;
        }
        if self.step >= 7 && self.success_t.is_none() && !self.play.has_outcome() {
            self.idle_help();
        }

        // Réussite : un accord, puis l'écran suivant.
        if self.success_t.is_none() {
            let done = match &self.goal {
                Goal::Won => self.play.tutorial_won,
                // Une grille finie d'un coup (toutes les pièces posées avant les croix) vaut aussi le but : on ne
                // peut plus rien barrer sur une grille gagnée. Mais un balayage qui barre aussi la case d'un
                // hérisson ne compte pas : cette case s'allume, et le joueur y pose la pièce.
                Goal::Crossed(m) => {
                    let sol = self.play.board.solution;
                    let wrong = self.play.board.crosses & sol;
                    if self.play.board.crosses & m == *m && wrong != 0 {
                        self.play.glow = wrong;
                        self.play.glow_place = true;
                    }
                    (self.play.board.crosses & m == *m && wrong == 0) || self.play.tutorial_won
                }
                Goal::Placed(i) => self.play.board.stars & bit(*i) != 0,
            };
            if done && self.step < STEPS - 1 {
                ctx.audio.play(Sfx::Unlock);
                self.success_t = Some(t);
            }
        } else if t - self.success_t.unwrap() > 1.1 {
            return TutoAction::Next(self.step + 1);
        }
        TutoAction::None
    }

    fn run(&mut self, act: Act, ctx: &Ctx) {
        let t = self.play.time();
        match act {
            Act::Move(i) => self.hand_target = self.play.cell_center(i),
            Act::Press(i) => {
                self.hand_target = self.play.cell_center(i);
                self.hand_tap = t;
            }
            Act::Tap(i) => {
                self.hand_target = self.play.cell_center(i);
                self.hand_tap = t;
                let b = &mut self.play.board;
                if b.is_cross(i) {
                    b.crosses &= !bit(i);
                    b.stars |= bit(i);
                    self.play.demo_place(i, ctx);
                } else {
                    b.crosses |= bit(i);
                    ctx.audio.play(Sfx::Cross);
                }
            }
            Act::Reset => {
                self.reset();
                self.playing = true;
                self.hand_target = vec2(V_W * 0.62, V_H * 0.92);
            }
        }
    }

    /// Écran 8 : après 20 s, la région la plus étroite pulse. Écran 9 : après 20 s, la région confinée
    /// pulse ; après 40 s, la ligne qu'elle confine s'éclaire.
    fn idle_help(&mut self) {
        if self.idle < 20.0 {
            return;
        }
        let b = &self.play.board;
        let g = &b.g;
        let free = g.all & !b.stars & !b.crosses;
        if self.step == 7 {
            let mut best = (u32::MAX, 0);
            for (k, &m) in g.regions.iter().enumerate() {
                let f = (m & free).count_ones();
                if m & b.stars == 0 && f > 0 && f < best.0 {
                    best = (f, k);
                }
            }
            if best.0 != u32::MAX {
                self.play.pulse = g.regions[best.1];
            }
        } else {
            let st = State { stars: b.stars, crosses: b.crosses | b.implied() };
            if let Some(s) = human::next_step(g, &st, Tech::Confined) {
                if s.tech == Tech::Confined {
                    self.play.pulse = s.focus;
                    if self.idle > 40.0 {
                        if let Some(&u) = s.units.get(1) {
                            self.play.glow = g.mask(u) & !s.focus;
                        }
                    }
                }
            }
        }
    }

    pub fn draw(&self, ctx: &Ctx, inp: &Input, view: Rect) {
        self.play.draw(ctx, inp, view);
        let u = &crate::current_look_of(ctx, 0);
        // La carte de fin du dernier écran passe devant tout : ni phrase ni bouton « passer ».
        if self.play.has_outcome() {
            return;
        }
        // La phrase de l'écran, sous la grille, sur un panneau.
        let f = &ctx.fonts.main;
        let text = tr(ctx.lang, CAPTIONS[self.step as usize]);
        let top = 930.0;
        let h = text_wrap_c(f, text, V_W * 0.5, top + 24.0, 38.0, V_W - 140.0, Color::new(0.0, 0.0, 0.0, 0.0));
        rrect(40.0, top, V_W - 80.0, h + 48.0, 28.0, alpha(u.panel, 0.94));
        text_wrap_c(f, text, V_W * 0.5, top + 24.0, 38.0, V_W - 140.0, u.ink);
        // Bouton « passer » (⏭).
        let c = vec2(V_W - 64.0, 70.0);
        ui::round_button(inp, c, 40.0, u.panel, |c| {
            for dx in [-9.0, 3.0] {
                draw_triangle(vec2(c.x + dx - 6.0, c.y - 11.0), vec2(c.x + dx - 6.0, c.y + 11.0), vec2(c.x + dx + 6.0, c.y), u.ink);
            }
            draw_rectangle(c.x + 10.0, c.y - 11.0, 4.0, 22.0, u.ink);
        });
        if self.premier {
            let p = ui::pressed_on(inp, DEJA);
            button_face(DEJA, u.panel, p, 24.0);
            let label = tr(ctx.lang, T::DejaUnePartie);
            text_c(f, label, DEJA.center().x, DEJA.center().y - 3.0 + button_content_dy(p), fit_size(f, label, 30.0, DEJA.w - 40.0), u.ink);
        }
        // La main fantôme.
        if !self.playing {
            let t = self.play.time();
            let press = ((t - self.hand_tap) / 0.25).clamp(0.0, 1.0);
            draw_hand(self.hand, if press < 1.0 { 0.9 + 0.1 * press } else { 1.0 }, press);
        }
        // Réussite : un halo doux.
        if let Some(t0) = self.success_t {
            let k = ((self.play.time() - t0) / 1.0).clamp(0.0, 1.0);
            let r = Rect::new(24.0, 216.0, V_W - 48.0, V_W - 48.0);
            draw_rectangle_lines(r.x - 14.0, r.y - 14.0, r.w + 28.0, r.h + 28.0, 10.0, alpha(u.accent, 1.0 - k));
        }
    }
}

/// Main fantôme : le bout de l'index en `p`. `press` (0 → 1) dessine l'onde d'un toucher.
fn draw_hand(p: Vec2, scale: f32, press: f32) {
    if press < 1.0 {
        draw_circle_lines(p.x, p.y, 20.0 + 40.0 * press, 4.0, Color::new(1.0, 1.0, 1.0, 0.8 * (1.0 - press)));
    }
    let s = 30.0 * scale;
    let fill = Color::new(1.0, 1.0, 1.0, 0.9);
    let edge = Color::new(0.16, 0.12, 0.1, 0.55);
    // Index (vertical), paume, pouce.
    for (e, col) in [(3.0, edge), (0.0, fill)] {
        rrect(p.x - s * 0.22 - e, p.y - e, s * 0.44 + 2.0 * e, s * 1.3 + 2.0 * e, s * 0.22 + e, col);
        rrect(p.x - s * 0.3 - e, p.y + s * 0.85 - e, s * 1.15 + 2.0 * e, s * 1.05 + 2.0 * e, s * 0.35 + e, col);
        rrect(p.x - s * 0.62 - e, p.y + s * 1.0 - e, s * 0.45 + 2.0 * e, s * 0.7 + 2.0 * e, s * 0.22 + e, col);
    }
}

/// Un écran du tutoriel : la grille, ce qui est déjà posé, la démonstration, le but, et les cases allumées.
struct Page {
    p: Puzzle,
    stars: Bits,
    crosses: Bits,
    script: Vec<(f32, Act)>,
    goal: Goal,
    pulse: Bits,
    glow: Bits,
}

impl Page {
    fn new(p: Puzzle, stars: Bits, goal: Goal) -> Page {
        Page { p, stars, crosses: 0, script: Vec::new(), goal, pulse: 0, glow: 0 }
    }
}

/// Les cases qu'excluent les hérissons `stars` par les quatre règles (ligne, colonne, voisines, couleur).
fn excluded(p: &Puzzle, stars: Bits) -> Bits {
    let g = p.geom();
    let mut m = 0;
    for s in cells(stars) {
        m |= g.rows[s / g.n] | g.cols[s % g.n] | g.nbr[s] | g.regions[g.region_of[s] as usize];
    }
    m & !stars
}

/// Cet écran demande de poser une pièce (une grille à finir, ou la dernière case d'une couleur), pas seulement
/// de barrer des cases. Le jeu y rappelle le double toucher à qui enlève une croix sans second toucher.
pub fn places_a_piece(step: u8) -> bool {
    !matches!(step, 1..=4 | 6)
}

/// Les grilles et les gestes de chaque écran.
fn build(step: u8) -> Page {
    let t0 = 0.9;
    match step {
        // 1. Toucher : quatre hérissons posés, tout barré sauf une case. La main montre un toucher (une
        //    croix), puis un double toucher (le hérisson), ses deux appuis à 0,22 s l'un de l'autre.
        0 => {
            let p = find(5, 101, |_, _| true);
            let sol = p.solution_bits();
            let last = cells(sol).nth(2).unwrap();
            let crosses = p.geom().all & !sol;
            let script = vec![
                (t0, Act::Move(last)),
                (t0 + 0.6, Act::Tap(last)),
                (t0 + 1.6, Act::Press(last)),
                (t0 + 1.82, Act::Tap(last)),
                (t0 + 3.2, Act::Reset),
            ];
            Page { p, stars: sol & !bit(last), crosses, script, goal: Goal::Won, pulse: bit(last), glow: 0 }
        }
        // 2 et 3. Un par ligne, un par colonne : un hérisson au milieu ; barrer le reste de sa ligne (colonne).
        1 | 2 => {
            let p = find(5, 202 + step as u64, |_, _| true);
            let g = p.geom();
            let sol = p.solution_bits();
            let a = cells(sol & g.rows[2]).next().unwrap();
            let line = if step == 1 { g.rows[2] } else { g.cols[a % 5] };
            let goal = line & !bit(a);
            Page { glow: goal, ..Page::new(p, bit(a), Goal::Crossed(goal)) }
        }
        // 4. Jamais collés : un hérisson loin des bords ; barrer ses huit voisines.
        3 => {
            let p = find(5, 404, |p, _| cells(p.solution_bits()).any(|i| (1..4).contains(&(i / 5)) && (1..4).contains(&(i % 5))));
            let g = p.geom();
            let a = cells(p.solution_bits()).find(|&i| (1..4).contains(&(i / 5)) && (1..4).contains(&(i % 5))).unwrap();
            let goal = g.touch[a];
            Page { glow: goal, ..Page::new(p, bit(a), Goal::Crossed(goal)) }
        }
        // 5. Un par couleur : un hérisson dans une couleur d'au moins quatre cases, sur deux lignes et deux
        //    colonnes au moins ; barrer le reste de la couleur.
        4 => {
            let spread = |g: &regions::puzzle::Geom, r: Bits| {
                let rows = (0..g.n).filter(|&k| g.rows[k] & r != 0).count();
                let cols = (0..g.n).filter(|&k| g.cols[k] & r != 0).count();
                r.count_ones() >= 4 && rows >= 2 && cols >= 2
            };
            let p = find(5, 505, |p, _| {
                let g = p.geom();
                cells(p.solution_bits()).any(|i| spread(&g, g.regions[g.region_of[i] as usize]))
            });
            let g = p.geom();
            let a = cells(p.solution_bits()).find(|&i| spread(&g, g.regions[g.region_of[i] as usize])).unwrap();
            let region = g.regions[g.region_of[a] as usize];
            let goal = region & !bit(a);
            Page { pulse: region, glow: goal, ..Page::new(p, bit(a), Goal::Crossed(goal)) }
        }
        // 6. La dernière case : deux hérissons posés, et tout ce qu'ils excluent barré ; une couleur n'a plus
        //    qu'une case libre (et une seule couleur est dans ce cas).
        5 => {
            let mut seed = 606;
            loop {
                let p = find(5, seed, |_, _| true);
                seed += 1;
                let g = p.geom();
                let sol: Vec<usize> = cells(p.solution_bits()).collect();
                for x in 0..sol.len() {
                    for y in x + 1..sol.len() {
                        let stars = bit(sol[x]) | bit(sol[y]);
                        let crosses = excluded(&p, stars);
                        let free = g.all & !stars & !crosses;
                        let single: Vec<usize> = (0..g.n).filter(|&k| g.regions[k] & stars == 0 && (g.regions[k] & free).count_ones() == 1).collect();
                        let lines_single = (0..g.n).any(|k| (g.rows[k] & stars == 0 && (g.rows[k] & free).count_ones() == 1) || (g.cols[k] & stars == 0 && (g.cols[k] & free).count_ones() == 1));
                        if single.len() == 1 && !lines_single && g.regions[single[0]].count_ones() >= 3 {
                            let cell = cells(g.regions[single[0]] & free).next().unwrap();
                            return Page { crosses, pulse: g.regions[single[0]], glow: bit(cell), ..Page::new(p, stars, Goal::Placed(cell)) };
                        }
                    }
                }
            }
        }
        // 7. Une couleur dans une ligne : toute la couleur tient dans une ligne (au moins deux cases), et la
        //    ligne a au moins deux autres cases ; les barrer.
        6 => {
            let pick = |p: &Puzzle| {
                let g = p.geom();
                (0..g.n).find_map(|k| {
                    let r = g.regions[k];
                    let row = (0..g.n).find(|&y| g.rows[y] & r == r)?;
                    let rest = g.rows[row] & !r;
                    (r.count_ones() >= 2 && rest.count_ones() >= 2).then_some((r, rest))
                })
            };
            let p = find(5, 707, |p, _| pick(p).is_some());
            let (region, rest) = pick(&p).unwrap();
            Page { pulse: region, glow: rest, ..Page::new(p, 0, Goal::Crossed(rest)) }
        }
        // 8. Seul : une 5×5 qui se résout par les règles et la dernière case.
        7 => Page::new(find(5, 808, |_, gr| gr.hardest.map_or(false, |h| h <= Tech::LastCells) && gr.score <= 6), 0, Goal::Won),
        // 9. La dernière : une 6×6 qui exige une couleur coincée dans une ligne ou une colonne.
        _ => Page::new(find(6, 707, |_, gr| gr.hardest == Some(Tech::Confined) && gr.uses_of(Tech::Confined) >= 1), 0, Goal::Won),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les grilles du tutoriel sont tirées au démarrage avec des graines fixes : elles ne doivent jamais
    /// changer (un changement du générateur les déplacerait). Empreinte prise pour le tutoriel de la v1.0.
    #[test]
    fn tutorial_grids_are_pinned() {
        let mut text = String::new();
        for step in 0..STEPS {
            let sc = build(step);
            text.push_str(&format!("{}|{:?}|{}|{};", sc.p.regions, sc.p.solution, sc.stars, sc.crosses));
        }
        let h = text.bytes().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
        println!("empreinte du tutoriel : {h:#x}");
        assert_eq!(h, TUTO_PIN);
    }

    const TUTO_PIN: u64 = 0xda4d34e3fa91f478;

    /// La grille à faire seul (écran 8) n'est pas celle de l'écran 6, déjà à moitié vue.
    #[test]
    fn alone_grid_is_new() {
        assert_ne!(build(5).p.regions, build(7).p.regions);
    }

    /// Chaque écran se construit, ses hérissons posés sont justes, et son but est atteignable.
    #[test]
    fn every_screen_is_sound() {
        for step in 0..STEPS {
            let Page { p, stars, crosses, goal, .. } = build(step);
            let sol = p.solution_bits();
            assert_eq!(stars & !sol, 0, "écran {step} : hérisson hors solution");
            assert_eq!(crosses & sol & !stars, 0, "écran {step} : croix sur la solution");
            match goal {
                Goal::Won => assert!(sol & !stars != 0, "écran {step} : rien à poser"),
                Goal::Crossed(m) => {
                    assert!(m != 0 && m & sol == 0, "écran {step} : but impossible");
                    assert_eq!(m & stars, 0);
                }
                Goal::Placed(i) => {
                    assert!(sol & bit(i) != 0 && stars & bit(i) == 0 && crosses & bit(i) == 0, "écran {step} : case fausse");
                }
            }
            assert_eq!(places_a_piece(step), !matches!(goal, Goal::Crossed(_)), "écran {step} : places_a_piece");
        }
    }
}
