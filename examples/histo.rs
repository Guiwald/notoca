//! Mesure : pour chaque taille, la technique la plus fine qu'exigent des grilles générées au hasard,
//! avant et après durcissement. `cargo run --release --example histo [grilles par taille]`

use regions::gen;
use regions::human::Tech;
use regions::rng::Rng;
use std::time::Instant;

fn main() {
    let per: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(100);
    let mut rng = Rng::new(2026);
    println!("taille | grilles | ms/grille | technique la plus fine (brut) | score médian/max | après durcissement");
    for n in 5..=11 {
        let t0 = Instant::now();
        let mut hist = [0u32; 9];
        let mut hist_h = [0u32; 9];
        let mut scores = Vec::new();
        let mut scores_h = Vec::new();
        for i in 0..per {
            let spread = (i % 5) as f32 / 4.0;
            let (p, gr) = gen::generate(n, 1, spread, Tech::Contradiction, &mut rng);
            hist[gr.hardest.map_or(0, |t| t.index())] += 1;
            scores.push(gr.score);
            if i < per / 4 {
                let (_, gh) = gen::harden(&p, Tech::Contradiction, u32::MAX, 150, &mut rng);
                hist_h[gh.hardest.map_or(0, |t| t.index())] += 1;
                scores_h.push(gh.score);
            }
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0 / per as f64;
        scores.sort();
        scores_h.sort();
        let fmt = |h: &[u32; 9]| {
            Tech::ALL
                .iter()
                .zip(h.iter())
                .filter(|(_, &c)| c > 0)
                .map(|(t, c)| format!("{:?}:{c}", t))
                .collect::<Vec<_>>()
                .join(" ")
        };
        println!(
            "{n}×{n} | {per} | {ms:.1} | {} | {}/{} | {} | {}/{}",
            fmt(&hist),
            scores[scores.len() / 2],
            scores.last().unwrap(),
            fmt(&hist_h),
            scores_h.get(scores_h.len() / 2).copied().unwrap_or(0),
            scores_h.last().copied().unwrap_or(0)
        );
    }
}
