//! Mesure des grilles à deux pièces par ligne, colonne et région. `cargo run --release --example histo2`
use regions::gen;
use regions::human::Tech;
use regions::rng::Rng;
use std::time::Instant;

fn main() {
    let mut rng = Rng::new(77);
    for n in [8, 9, 10] {
        let t0 = Instant::now();
        let mut hist = [0u32; 9];
        let mut scores = Vec::new();
        let per = 30;
        for i in 0..per {
            let (_, gr) = gen::generate(n, 2, (i % 4) as f32 / 3.0, Tech::Contradiction, &mut rng);
            hist[gr.hardest.map_or(0, |t| t.index())] += 1;
            scores.push(gr.score);
        }
        scores.sort();
        let h: Vec<String> = Tech::ALL.iter().zip(hist.iter()).filter(|(_, &c)| c > 0).map(|(t, c)| format!("{t:?}:{c}")).collect();
        println!("{n}×{n} 2★ : {:.0} ms/grille | {} | score médian {} max {}", t0.elapsed().as_secs_f64() * 1000.0 / per as f64, h.join(" "), scores[per / 2], scores[per - 1]);
    }
}
