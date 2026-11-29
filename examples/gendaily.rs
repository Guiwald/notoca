//! Génère la liste du défi du jour (`assets/daily.json`), selon `daily::spec`.
//! `cargo run --release --example gendaily [nombre]`
//!
//! Une graine par grille : allonger la liste ne change aucune grille déjà servie. ⚠ La liste publiée est
//! épinglée (`daily::tests::embedded_list_is_frozen`) : on peut l'allonger, jamais la régénérer.

use nanoserde::SerJson;
use regions::campaign::Level;
use regions::daily;
use regions::gen;
use regions::human::{Grade, Tech};
use regions::rng::Rng;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

fn fits(s: &daily::DaySpec, gr: &Grade) -> bool {
    gr.solved && gr.hardest.map_or(false, |h| h <= s.max_tech) && gr.score >= s.score_lo && gr.score <= s.score_hi && gr.uses_of(Tech::Contradiction) == 0
}

fn make(i: usize) -> Level {
    let s = daily::spec(i);
    let mut rng = Rng::new(0xDA11_0000 + 7919 * i as u64);
    for attempt in 0..200_000 {
        let (p, gr) = gen::generate_rules(s.n, s.k, s.knight, rng.f32(), s.max_tech, &mut rng);
        let (p, gr) = if !fits(&s, &gr) && gr.score < s.score_lo && attempt % 2 == 0 { gen::harden(&p, s.max_tech, s.score_hi, 120, &mut rng) } else { (p, gr) };
        if fits(&s, &gr) {
            assert!(gen::check(&p));
            return Level { p, score: gr.score, hardest: gr.hardest.map_or(0, |t| t.index() as u8) };
        }
    }
    panic!("défi {} : aucune grille au profil {:?}", i + 1, s);
}

fn main() {
    let count: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(daily::LIST_LEN);
    let t0 = Instant::now();
    let out: Arc<Mutex<Vec<Option<Level>>>> = Arc::new(Mutex::new(vec![None; count]));
    let next = Arc::new(AtomicUsize::new(0));
    let threads: Vec<_> = (0..10)
        .map(|_| {
            let (out, next) = (out.clone(), next.clone());
            std::thread::spawn(move || loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= count {
                    break;
                }
                let l = make(i);
                out.lock().unwrap()[i] = Some(l);
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    let levels: Vec<Level> = out.lock().unwrap().iter().map(|l| l.clone().unwrap()).collect();
    std::fs::write("assets/daily.json", levels.serialize_json()).unwrap();
    println!("défi du jour : {count} grilles en {:.0} s → assets/daily.json", t0.elapsed().as_secs_f64());
}
