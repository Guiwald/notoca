//! Essai au générateur (verdict §10) : combien de grilles par minute pour chaque profil demandé.
//! `cargo run --release --example trial [secondes par profil] [nom de profil…]`

use regions::gen;
use regions::human::{Grade, Tech};
use regions::rng::Rng;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Profile {
    name: &'static str,
    sizes: (usize, usize),
    k: usize,
    knight: bool,
    /// Technique la plus fine : au moins, au plus.
    min_tech: Tech,
    max_tech: Tech,
    score: (u32, u32),
    /// Emplois de l'Impasse exigés (au moins).
    contra: u32,
}

fn fits(p: &Profile, gr: &Grade) -> bool {
    let Some(h) = gr.hardest else { return false };
    gr.solved && h >= p.min_tech && h <= p.max_tech && gr.score >= p.score.0 && gr.score <= p.score.1 && gr.uses_of(Tech::Contradiction) >= p.contra
}

fn main() {
    use Tech::*;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let secs: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(40);
    let only: Vec<&String> = args.iter().skip(1).collect();
    let profiles = [
        Profile { name: "dim-impair-cavalier-9", sizes: (9, 9), k: 1, knight: true, min_tech: LastCells, max_tech: Pair, score: (0, 70), contra: 0 },
        Profile { name: "dim-pair-x2-8", sizes: (8, 8), k: 2, knight: false, min_tech: LastCells, max_tech: Pair, score: (0, 60), contra: 0 },
        Profile { name: "E4-cavalier-9-11", sizes: (9, 11), k: 1, knight: true, min_tech: Pair, max_tech: Triple, score: (40, 200), contra: 0 },
        Profile { name: "E2-x2-10", sizes: (10, 10), k: 2, knight: false, min_tech: LastCells, max_tech: Contradiction, score: (30, 400), contra: 0 },
        Profile { name: "lucifer-x2-10-1imp", sizes: (10, 10), k: 2, knight: false, min_tech: Contradiction, max_tech: Contradiction, score: (0, 9999), contra: 1 },
        Profile { name: "lucifer-11-2imp", sizes: (11, 11), k: 1, knight: false, min_tech: Contradiction, max_tech: Contradiction, score: (0, 9999), contra: 2 },
        Profile { name: "lucifer-cavalier-11-2imp", sizes: (11, 11), k: 1, knight: true, min_tech: Contradiction, max_tech: Contradiction, score: (0, 9999), contra: 2 },
        Profile { name: "samedi-10-triplet", sizes: (10, 10), k: 1, knight: false, min_tech: LastCells, max_tech: Triple, score: (100, 150), contra: 0 },
        Profile { name: "chrono-11-triplet", sizes: (11, 11), k: 1, knight: false, min_tech: LastCells, max_tech: Triple, score: (0, 130), contra: 0 },
        Profile { name: "epreuve-9-triplet", sizes: (9, 9), k: 1, knight: false, min_tech: Triple, max_tech: Triple, score: (100, 120), contra: 0 },
        Profile { name: "porte-11-impasse", sizes: (11, 11), k: 1, knight: false, min_tech: Contradiction, max_tech: Contradiction, score: (0, 9999), contra: 1 },
    ];
    for p in profiles {
        if !only.is_empty() && !only.iter().any(|o| p.name.contains(o.as_str())) {
            continue;
        }
        let made = Arc::new(AtomicUsize::new(0));
        let good = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let t0 = Instant::now();
        let threads: Vec<_> = (0..10u64)
            .map(|th| {
                let (made, good, stop) = (made.clone(), good.clone(), stop.clone());
                std::thread::spawn(move || {
                    let mut rng = Rng::new(0x7121A1 + th * 7919);
                    let mut scores = Vec::new();
                    while !stop.load(Ordering::Relaxed) {
                        let n = rng.range(p.sizes.0 as i32, p.sizes.1 as i32) as usize;
                        let (pz, gr) = gen::generate_rules(n, p.k, p.knight, rng.f32(), p.max_tech, &mut rng);
                        let gr = if !fits(&p, &gr) && gr.score < p.score.0 {
                            gen::harden(&pz, p.max_tech, p.score.1, 120, &mut rng).1
                        } else {
                            gr
                        };
                        made.fetch_add(1, Ordering::Relaxed);
                        if fits(&p, &gr) {
                            good.fetch_add(1, Ordering::Relaxed);
                        }
                        scores.push(gr.score);
                    }
                    scores
                })
            })
            .collect();
        std::thread::sleep(Duration::from_secs(secs));
        stop.store(true, Ordering::Relaxed);
        let mut scores: Vec<u32> = threads.into_iter().flat_map(|t| t.join().unwrap()).collect();
        scores.sort();
        let el = t0.elapsed().as_secs_f64() / 60.0;
        let (m, g) = (made.load(Ordering::Relaxed), good.load(Ordering::Relaxed));
        let q = |f: f64| scores.get(((scores.len() as f64 - 1.0) * f) as usize).copied().unwrap_or(0);
        println!(
            "{:28} {:6} essais  {:5} bons  {:7.1} bons/min (10 fils)  score p10/p50/p90 {}/{}/{}",
            p.name,
            m,
            g,
            g as f64 / el,
            q(0.1),
            q(0.5),
            q(0.9)
        );
    }
}
