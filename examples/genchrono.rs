//! Génère les réserves du Chrono (`assets/chrono.json`), une liste par palier, selon `chrono::tier`.
//! `cargo run --release --example genchrono`
//!
//! Une graine par grille. Score visé : de 40 % du plafond au plafond (le budget du verdict suppose
//! des grilles à 0,75 fois le plafond en moyenne). Jamais d'Impasse.

use nanoserde::SerJson;
use regions::campaign::Level;
use regions::chrono;
use regions::gen;
use regions::human::{Grade, Tech};
use regions::rng::Rng;
use std::time::Instant;

/// Score au moins : 40 % du plafond (rien au palier 1, où les 5×5 aux dernières cases plafonnent bas).
fn floor(t: &chrono::Tier) -> u32 {
    if t.max_tech <= Tech::LastCells {
        0
    } else {
        t.max_score * 2 / 5
    }
}

fn fits(t: &chrono::Tier, gr: &Grade) -> bool {
    gr.solved && gr.hardest.map_or(false, |h| h <= t.max_tech) && gr.score <= t.max_score && gr.score >= floor(t) && gr.uses_of(Tech::Contradiction) == 0
}

fn make(i: usize, j: usize) -> Level {
    let t = chrono::tier(i);
    let n = t.sizes[j % t.sizes.len()];
    let mut rng = Rng::new(0xC4_0000_0000 + 1_000_003 * i as u64 + 7919 * j as u64);
    for attempt in 0..200_000 {
        let (p, gr) = gen::generate_rules(n, 1, false, rng.f32(), t.max_tech, &mut rng);
        let (p, gr) = if !fits(&t, &gr) && gr.score < floor(&t) && attempt % 2 == 0 { gen::harden(&p, t.max_tech, t.max_score, 100, &mut rng) } else { (p, gr) };
        if fits(&t, &gr) {
            return Level { p, score: gr.score, hardest: gr.hardest.map_or(0, |h| h.index() as u8) };
        }
    }
    panic!("palier {} grille {j} : aucune grille", i + 1);
}

fn main() {
    let t0 = Instant::now();
    let jobs: Vec<(usize, usize)> = (0..chrono::TIERS).flat_map(|i| (0..chrono::runs_in_reserve(i) * chrono::tier(i).sizes.len()).map(move |j| (i, j))).collect();
    let mut out: Vec<Vec<Option<Level>>> = (0..chrono::TIERS).map(|i| vec![None; chrono::runs_in_reserve(i) * chrono::tier(i).sizes.len()]).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let res = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..10 {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let (i, j) = jobs[k];
                let l = make(i, j);
                res.lock().unwrap().push((i, j, l));
            });
        }
    });
    for (i, j, l) in res.into_inner().unwrap() {
        out[i][j] = Some(l);
    }
    let lists: Vec<Vec<Level>> = out.into_iter().map(|v| v.into_iter().map(|l| l.unwrap()).collect()).collect();
    std::fs::write("assets/chrono.json", lists.serialize_json()).unwrap();
    for (i, l) in lists.iter().enumerate() {
        let avg = l.iter().map(|x| x.score).sum::<u32>() as f32 / l.len() as f32;
        let run = chrono::run_grids(l, i, 0);
        println!("palier {:2} : {} grilles, score moyen {:.0}, budget de la 1re manche {}", i + 1, l.len(), avg, regions::daily::clock(chrono::budget(i, &run)));
    }
    println!("Chrono : {} grilles en {:.0} s → assets/chrono.json", jobs.len(), t0.elapsed().as_secs_f64());
}
