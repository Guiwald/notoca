//! La réserve libre de chaque difficulté (verdict §8.1, §7.3) : `assets/reserve.json`, une liste par
//! difficulté (Facile, Moyen, Difficile, Expert, Lucifer), au profil du dernier chapitre. Elle s'ouvre après
//! la dernière grille de la campagne, ne donne pas d'étoiles, mais nourrit la patine et les insignes. Au-delà
//! de la liste, les grilles reviennent avec une symétrie.
//! `cargo run --release --example genreserve [nombre par difficulté]`
//!
//! Une graine par grille : allonger la liste ne change pas les grilles déjà jouées.

use nanoserde::SerJson;
use regions::campaign::Level;
use regions::gen;
use regions::human::{Grade, Tech};
use regions::rng::Rng;
use std::time::Instant;

/// Le profil d'une grille de la réserve : (taille, pièces, cavalier, technique max, score min, score max,
/// Impasses min).
fn profile(skill: usize, j: usize) -> (usize, usize, bool, Tech, u32, u32, u32) {
    use Tech::*;
    match skill {
        0 => (7, 1, false, Squeeze, 30, 50, 0),
        1 => (9, 1, false, Pair, 60, 90, 0),
        2 => (10, 1, false, Quad, 100, 140, 0),
        // Expert : le mélange du chapitre E5.
        3 => match j % 3 {
            0 => (11, 1, false, Contradiction, 150, 260, 1),
            1 => (10, 2, false, Contradiction, 180, 330, 0),
            _ => (11, 1, true, Contradiction, 150, 260, 0),
        },
        // Lucifer : les trois types, au moins deux Impasses (une pour Deux par ligne).
        _ => match j % 3 {
            0 => (11, 1, false, Contradiction, 170, 400, 2),
            1 => (10, 2, false, Contradiction, 260, 560, 1),
            _ => (11, 1, true, Contradiction, 200, 460, 2),
        },
    }
}

fn fits(p: (usize, usize, bool, Tech, u32, u32, u32), gr: &Grade) -> bool {
    gr.solved && gr.hardest.map_or(false, |h| h <= p.3) && gr.score >= p.4 && gr.score <= p.5 && gr.uses_of(Tech::Contradiction) >= p.6
}

fn make(skill: usize, j: usize) -> Level {
    let p = profile(skill, j);
    let mut rng = Rng::new(0x5E5E_0000 + 1_000_003 * skill as u64 + 7919 * j as u64);
    for attempt in 0..100_000 {
        let (pz, gr) = gen::generate_rules(p.0, p.1, p.2, rng.f32(), p.3, &mut rng);
        let target = p.4 + rng.below((p.5 - p.4 + 1) as usize) as u32;
        let (pz, gr) = if !fits(p, &gr) && gr.score < p.4 && attempt % 2 == 0 { gen::harden(&pz, p.3, target, 150, &mut rng) } else { (pz, gr) };
        if fits(p, &gr) {
            return Level { p: pz, score: gr.score, hardest: gr.hardest.map_or(0, |t| t.index() as u8) };
        }
    }
    panic!("réserve {skill} grille {j} : aucune grille");
}

fn main() {
    let count: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(60);
    let t0 = Instant::now();
    let jobs: Vec<(usize, usize)> = (0..5).flat_map(|s| (0..count).map(move |j| (s, j))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let res = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..10 {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let (s, j) = jobs[k];
                let l = make(s, j);
                res.lock().unwrap().push((s, j, l));
            });
        }
    });
    let mut lists: Vec<Vec<Option<Level>>> = vec![vec![None; count]; 5];
    for (s, j, l) in res.into_inner().unwrap() {
        lists[s][j] = Some(l);
    }
    let lists: Vec<Vec<Level>> = lists.into_iter().map(|v| v.into_iter().map(|l| l.unwrap()).collect()).collect();
    for l in lists.iter().flatten() {
        assert!(gen::check(&l.p));
    }
    std::fs::write("assets/reserve.json", lists.serialize_json()).unwrap();
    println!("réserve libre : 5 × {count} grilles en {:.0} s → assets/reserve.json", t0.elapsed().as_secs_f64());
}
