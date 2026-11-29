//! Temps du pire indice sur les grilles Expert et Lucifer (solveur humain, depuis chaque étape).
use regions::campaign::{load, Skill};
use regions::human::{self, State, Tech};
use std::time::Instant;

fn main() {
    for skill in [Skill::Hard, Skill::Expert, Skill::Lucifer] {
        let mut worst = 0.0f64;
        let mut total = 0.0f64;
        let mut steps = 0;
        for l in load(skill) {
            let g = l.p.geom();
            let mut st = State::default();
            loop {
                let t0 = Instant::now();
                let s = human::next_step(&g, &st, Tech::Contradiction);
                let dt = t0.elapsed().as_secs_f64() * 1000.0;
                worst = worst.max(dt);
                total += dt;
                steps += 1;
                match s {
                    Some(s) => human::apply(&mut st, &s),
                    None => break,
                }
            }
        }
        println!("{skill:?} : indice moyen {:.2} ms, pire {:.1} ms ({steps} pas)", total / steps as f64, worst);
    }
}
