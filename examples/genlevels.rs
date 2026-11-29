//! Génère les campagnes dans `assets/levels_*.json`, selon `campaign::spec`.
//! `cargo run --release --example genlevels [easy medium hard expert lucifer]`
//!
//! Déterministe : chaque niveau a sa propre graine, quel que soit le nombre de fils.

use regions::campaign::{self, Level, Skill};
use regions::gen;
use regions::human::{Grade, Tech};
use regions::rng::Rng;
use nanoserde::SerJson;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

fn fits(s: &campaign::Spec, gr: &Grade) -> bool {
    let Some(h) = gr.hardest else { return false };
    gr.solved && h >= s.min_tech && h <= s.max_tech && gr.score >= s.score_lo && gr.score <= s.score_hi && gr.uses_of(s.max_tech) >= s.min_uses_of_max
}

/// Distance à la fenêtre voulue (0 si dedans), pour garder le meilleur repli.
fn miss(s: &campaign::Spec, gr: &Grade) -> u32 {
    let Some(h) = gr.hardest else { return u32::MAX };
    if !gr.solved || h > s.max_tech {
        return u32::MAX;
    }
    let mut d = 0;
    if h < s.min_tech {
        d += 1000;
    }
    if gr.uses_of(s.max_tech) < s.min_uses_of_max {
        d += 500 * (s.min_uses_of_max - gr.uses_of(s.max_tech));
    }
    d + s.score_lo.saturating_sub(gr.score) + gr.score.saturating_sub(s.score_hi)
}

fn make(skill: Skill, i: usize) -> (Level, bool) {
    let s = campaign::spec(skill, i);
    let mut rng = Rng::new(0x5EED_0000 + 1_000_003 * skill.index() as u64 + 7919 * i as u64);
    let mut best: Option<(u32, Level)> = None;
    for attempt in 0..4000 {
        // Premières grilles faciles : régions de tailles proches, plus lisibles.
        let spread = if skill == Skill::Easy && i < 12 { rng.f32() * 0.25 } else { rng.f32() };
        let (p, gr) = gen::generate(s.n, 1, spread, Tech::Contradiction, &mut rng);
        let (p, gr) = if !fits(&s, &gr) && gr.score < s.score_lo && gr.hardest.map_or(false, |h| h <= s.max_tech) && attempt % 3 == 0 {
            gen::harden(&p, Tech::Contradiction, s.score_hi, 120, &mut rng)
        } else {
            (p, gr)
        };
        let lvl = Level { p, score: gr.score, hardest: gr.hardest.map_or(0, |t| t.index() as u8) };
        if fits(&s, &gr) {
            return (lvl, true);
        }
        let m = miss(&s, &gr);
        if best.as_ref().map_or(true, |(bm, _)| m < *bm) {
            best = Some((m, lvl));
        }
    }
    (best.expect("aucune grille").1, false)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let skills: Vec<Skill> = Skill::ALL.iter().copied().filter(|s| args.is_empty() || args.iter().any(|a| a == s.file_stem())).collect();
    for skill in skills {
        let t0 = Instant::now();
        let count = skill.levels();
        let out: Arc<Mutex<Vec<Option<(Level, bool)>>>> = Arc::new(Mutex::new(vec![None; count]));
        let next = Arc::new(AtomicUsize::new(0));
        let threads: Vec<_> = (0..10)
            .map(|_| {
                let out = out.clone();
                let next = next.clone();
                std::thread::spawn(move || loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= count {
                        break;
                    }
                    let r = make(skill, i);
                    out.lock().unwrap()[i] = Some(r);
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        let res: Vec<(Level, bool)> = out.lock().unwrap().iter().map(|x| x.clone().unwrap()).collect();
        let misses: Vec<usize> = res.iter().enumerate().filter(|(_, (_, ok))| !ok).map(|(i, _)| i + 1).collect();
        let levels: Vec<Level> = res.into_iter().map(|(l, _)| l).collect();
        for (i, l) in levels.iter().enumerate() {
            assert!(gen::check(&l.p), "{skill:?} {i}");
        }
        let path = format!("assets/levels_{}.json", skill.file_stem());
        std::fs::write(&path, levels.serialize_json()).unwrap();
        let summary: Vec<String> = levels.iter().map(|l| format!("{}:{}{}", l.p.n, l.score, ["", "", "l", "c", "s", "P", "T", "Q", "X"][l.hardest as usize])).collect();
        println!("{skill:?} : {count} niveaux en {:.0} s → {path}", t0.elapsed().as_secs_f64());
        println!("  {}", summary.join(" "));
        if !misses.is_empty() {
            println!("  ⚠ hors fenêtre (meilleur repli gardé) : niveaux {misses:?}");
        }
    }
}
