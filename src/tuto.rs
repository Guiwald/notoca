//! Le tutoriel muet, en sept écrans, dans le Pré (verdict du juge, §8.2). Une main fantôme montre chaque
//! geste une fois, puis le joueur le refait. Aucune erreur n'est comptée ; un bouton permet de passer.
//!
//! 1. Toucher deux fois. 2. Une par ligne, et glisser. 3. Une par colonne. 4. Une par région.
//! 5. Ne se touchent pas. 6. Dernière place. 7. Les croix servent à penser (confinement).

use macroquad::prelude::*;

use regions::campaign::Level;
use regions::gen;
use regions::human::{self, Grade, State, Tech};
use regions::puzzle::{bit, cells, Bits, Puzzle};
use regions::rng::Rng;

use crate::gfx::*;
use crate::play::{Play, PlayAction, PlayKind};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers;
use crate::Ctx;

pub const STEPS: u8 = 7;

/// Un geste de la main fantôme.
enum Act {
    Move(usize),
    Tap(usize),
    Refuse(usize),
    /// Tout remettre comme au début de l'écran, et rendre la main au joueur.
    Reset,
}

enum Goal {
    /// La grille est finie.
    Won,
    /// Ces cases sont toutes barrées.
    Crossed(Bits),
}

pub struct Tuto {
    pub step: u8,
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
    /// Écran 4 : la région qui clignote.
    base_pulse: Bits,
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
        let (p, stars, crosses, script, goal, base_pulse) = build(step);
        let mut play = Play::new(level_of(p), PlayKind::Tutorial(step), ctx);
        play.board.stars = stars;
        play.board.crosses = crosses;
        play.pulse = base_pulse;
        let start = vec2(V_W * 0.62, V_H * 0.92);
        let playing = script.is_empty();
        Tuto {
            step,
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
        }
    }

    fn reset(&mut self) {
        self.play.board.stars = self.preset.0;
        self.play.board.crosses = self.preset.1;
        self.play.board.auto = 0;
        self.play.board.wrong = 0;
        self.play.board.errors = 0;
        self.play.pulse = self.base_pulse;
        self.play.glow = 0;
    }

    pub fn update(&mut self, ctx: &mut Ctx, inp: &Input) -> TutoAction {
        // Passer le tutoriel.
        let skip = vec2(V_W - 64.0, 70.0);
        if ui::round_button_clicked(inp, skip, 40.0) {
            ctx.audio.play(Sfx::Click);
            ctx.save.mark_tip("tuto_done");
            ctx.save.store();
            return TutoAction::Home;
        }
        let none = Input { pos: vec2(-1000.0, -1000.0), pressed: false, down: false, released: false, press_pos: vec2(-1000.0, -1000.0), scroll: 0.0 };
        let live = self.playing && self.success_t.is_none() && !inp.pos.abs_diff_eq(skip, 50.0);
        let action = self.play.update(ctx, if live { inp } else { &none });
        let t = self.play.time();
        let dt = get_frame_time().min(0.1);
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

        // Aides quand le joueur ne fait rien (écrans 6 et 7).
        if inp.pressed {
            self.idle = 0.0;
            self.play.pulse = self.base_pulse;
            self.play.glow = 0;
        } else {
            self.idle += dt;
        }
        if self.step >= 5 && self.success_t.is_none() {
            self.idle_help();
        }

        // Réussite : un accord, puis l'écran suivant.
        if self.success_t.is_none() {
            let done = match &self.goal {
                Goal::Won => self.play.tutorial_won,
                Goal::Crossed(m) => self.play.board.crosses & m == *m,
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
            Act::Refuse(i) => {
                self.hand_target = self.play.cell_center(i);
                self.hand_tap = t;
                self.play.demo_refuse(i, ctx);
            }
            Act::Reset => {
                self.reset();
                self.playing = true;
                self.hand_target = vec2(V_W * 0.62, V_H * 0.92);
            }
        }
    }

    /// Écran 6 : après 30 s, la région la plus étroite pulse. Écran 7 : après 30 s, la région confinée
    /// pulse ; après 60 s, la ligne qu'elle confine s'éclaire.
    fn idle_help(&mut self) {
        if self.idle < 30.0 {
            return;
        }
        let b = &self.play.board;
        let g = &b.g;
        let free = g.all & !b.stars & !b.crosses;
        if self.step == 5 {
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
            let st = State { stars: b.stars, crosses: b.crosses };
            if let Some(s) = human::next_step(g, &st, Tech::Confined) {
                if s.tech == Tech::Confined {
                    self.play.pulse = s.focus;
                    if self.idle > 60.0 {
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
        let u = &univers::UNIVERSES[ctx.universe];
        // Bouton « passer » (⏭).
        let c = vec2(V_W - 64.0, 70.0);
        ui::round_button(inp, c, 40.0, u.panel, |c| {
            for dx in [-9.0, 3.0] {
                draw_triangle(vec2(c.x + dx - 6.0, c.y - 11.0), vec2(c.x + dx - 6.0, c.y + 11.0), vec2(c.x + dx + 6.0, c.y), u.ink);
            }
            draw_rectangle(c.x + 10.0, c.y - 11.0, 4.0, 22.0, u.ink);
        });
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

/// Les grilles et les gestes de chaque écran.
#[allow(clippy::type_complexity)]
fn build(step: u8) -> (Puzzle, Bits, Bits, Vec<(f32, Act)>, Goal, Bits) {
    let t0 = 0.9;
    match step {
        // 1. Toucher deux fois : quatre hérissons posés, tout barré sauf une case qui pulse.
        0 => {
            let p = find(5, 101, |_, _| true);
            let sol = p.solution_bits();
            let last = cells(sol).nth(2).unwrap();
            let stars = sol & !bit(last);
            let crosses = p.geom().all & !sol;
            let script = vec![(t0, Act::Move(last)), (t0 + 0.6, Act::Tap(last)), (t0 + 1.2, Act::Tap(last)), (t0 + 2.6, Act::Reset)];
            (p, stars, crosses, script, Goal::Won, bit(last))
        }
        // 2. Une par ligne : deux hérissons (lignes 2 et 4). La main essaie un second hérisson sur la ligne
        //    2 (refusé), puis glisse le long de la ligne 2. Le joueur barre la ligne 4.
        // 3. Même chose avec une colonne.
        1 | 2 => {
            let by_row = step == 1;
            let p = find(5, 202 + step as u64, |_, _| true);
            let g = p.geom();
            let sol = p.solution_bits();
            let line = |k: usize| if by_row { g.rows[k] } else { g.cols[k] };
            let a = cells(sol & line(1)).next().unwrap();
            let b = cells(sol & line(3)).next().unwrap();
            let stars = bit(a) | bit(b);
            // Une case de la ligne 2 qui ne touche pas le hérisson : le refus montre la ligne.
            let try_cell = cells(line(1) & !stars & !g.nbr[a] & !g.nbr[b]).next().unwrap_or(a);
            let path: Vec<usize> = cells(line(1) & !stars).collect();
            let mut script = vec![(t0, Act::Move(try_cell)), (t0 + 0.6, Act::Refuse(try_cell)), (t0 + 2.2, Act::Move(path[0]))];
            let mut tt = t0 + 2.6;
            for &i in &path {
                script.push((tt, Act::Move(i)));
                script.push((tt + 0.1, Act::Tap(i)));
                tt += 0.3;
            }
            script.push((tt + 1.0, Act::Reset));
            (p, stars, 0, script, Goal::Crossed(line(3) & !stars), 0)
        }
        // 4. Une par région : quatre hérissons posés, la région vide clignote (au moins 3 cases).
        3 => {
            let p = find(5, 404, |p, _| {
                let g = p.geom();
                cells(p.solution_bits()).any(|i| g.regions[g.region_of[i] as usize].count_ones() >= 3)
            });
            let g = p.geom();
            let sol = p.solution_bits();
            let last = cells(sol).find(|&i| g.regions[g.region_of[i] as usize].count_ones() >= 3).unwrap();
            let region = g.regions[g.region_of[last] as usize];
            let wrong = cells(region & !bit(last)).next().unwrap();
            let script = vec![(t0, Act::Move(wrong)), (t0 + 0.6, Act::Refuse(wrong)), (t0 + 2.4, Act::Reset)];
            (p, sol & !bit(last), 0, script, Goal::Won, region)
        }
        // 5. Ne se touchent pas : trois hérissons posés ; des deux façons de finir, l'une ferait toucher un
        //    hérisson par le coin. La main l'essaie (refus), puis le joueur finit.
        4 => {
            let mut seed = 505;
            loop {
                let p = find(5, seed, |_, _| true);
                seed += 1;
                let g = p.geom();
                let sol: Vec<usize> = cells(p.solution_bits()).collect();
                // On retire deux hérissons de lignes et de colonnes différentes ; la façon « croisée » doit
                // toucher un des trois restants.
                for x in 0..5 {
                    for y in x + 1..5 {
                        let (a, b) = (sol[x], sol[y]);
                        let preset: Bits = sol.iter().filter(|&&i| i != a && i != b).fold(0, |m, &i| m | bit(i));
                        let w = (a / 5) * 5 + b % 5;
                        if g.nbr[w] & preset != 0 {
                            let script = vec![(t0, Act::Move(w)), (t0 + 0.6, Act::Refuse(w)), (t0 + 2.4, Act::Reset)];
                            return (p, preset, 0, script, Goal::Won, 0);
                        }
                    }
                }
            }
        }
        // 6. Dernière place : une 5×5 vide qui se résout par les techniques 1 à 3.
        5 => {
            let p = find(5, 606, |_, gr| gr.hardest.map_or(false, |h| h <= Tech::LastCells) && gr.score <= 6);
            (p, 0, 0, Vec::new(), Goal::Won, 0)
        }
        // 7. Les croix servent à penser : une 6×6 qui exige un confinement.
        _ => {
            let p = find(6, 707, |_, gr| gr.hardest == Some(Tech::Confined) && gr.uses_of(Tech::Confined) >= 1);
            (p, 0, 0, Vec::new(), Goal::Won, 0)
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Les grilles du tutoriel sont tirées au démarrage avec des graines fixes : elles ne doivent jamais
    /// changer (un changement du générateur les déplacerait). Empreinte prise avec le code de la v0.1.1.
    #[test]
    fn tutorial_grids_are_pinned() {
        let mut text = String::new();
        for step in 0..STEPS {
            let (p, stars, crosses, _, _, _) = build(step);
            text.push_str(&format!("{}|{:?}|{}|{};", p.regions, p.solution, stars, crosses));
        }
        let h = text.bytes().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
        println!("empreinte du tutoriel : {h:#x}");
        assert_eq!(h, TUTO_PIN);
    }

    const TUTO_PIN: u64 = 0x17d67a0a3930149;

    /// Chaque écran se construit, ses hérissons posés sont justes, et son but est atteignable.
    #[test]
    fn every_screen_is_sound() {
        for step in 0..STEPS {
            let (p, stars, crosses, _, goal, _) = build(step);
            let sol = p.solution_bits();
            assert_eq!(stars & !sol, 0, "écran {step} : hérisson hors solution");
            assert_eq!(crosses & sol & !stars, 0, "écran {step} : croix sur la solution");
            match goal {
                Goal::Won => assert!(sol & !stars != 0, "écran {step} : rien à poser"),
                Goal::Crossed(m) => {
                    assert!(m != 0 && m & sol & !stars == 0 || m & sol == 0, "écran {step} : but impossible");
                    assert_eq!(m & stars, 0);
                }
            }
        }
    }
}
