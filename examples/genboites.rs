//! Génère les versions corsée et ardue des dix premiers niveaux de Facile dans `assets/boites_easy.json` (voir
//! `src/versions.rs`). `cargo run --release --example genboites [fichier]`
//!
//! Déterministe : une graine par niveau, par version et par essai, un seul fil, le premier essai qui convient. La
//! version normale reste la grille publiée de `levels_easy.json`, jamais touchée.

use nanoserde::SerJson;
use regions::campaign::{self, Level, Skill};
use regions::human::{self, Tech};
use regions::puzzle::{Geom, Puzzle};
use regions::rng::Rng;
use regions::versions::{FENETRES, NIVEAUX};
use regions::{exact, gen};

const ESSAIS: u64 = 20_000;
const GRAINE: u64 = 0xB017_E5_2026;

/// Un essai : une solution neuve, des régions autour, une seule solution, puis plus dur jusqu'à `but`.
fn essai(n: usize, but: u32, rng: &mut Rng) -> Option<Puzzle> {
    let sol = gen::random_solution_rules(n, 1, false, rng);
    let mut reg = gen::grow_regions(n, sol, 0.55, rng);
    if !gen::make_unique_rules(n, 1, false, sol, &mut reg, rng, 60) {
        return None;
    }
    let p = Puzzle::new(n, 1, &reg, sol);
    let g = human::grade(&Geom::with_rules(n, 1, false, &reg), Tech::Quad);
    if !g.solved {
        return None;
    }
    Some(if g.score < but { gen::harden(&p, Tech::Quad, but, 60, rng).0 } else { p })
}

fn main() {
    let sortie = std::env::args().nth(1).unwrap_or_else(|| "assets/boites_easy.json".into());
    let normales = campaign::load(Skill::Easy);
    let mut tout: Vec<Level> = Vec::new();
    for i in 0..NIVEAUX {
        let normale = &normales[i];
        let n = normale.p.n as usize;
        let mut prises = vec![normale.p.solution_bits()];
        for (v, (lo, hi)) in FENETRES.into_iter().enumerate() {
            let trouve = (0..ESSAIS).find_map(|k| {
                let mut rng = Rng::new(GRAINE ^ ((i as u64) << 40) ^ ((v as u64 + 1) << 32) ^ k);
                let p = essai(n, (lo + hi) / 2, &mut rng)?;
                // Mesurée comme dans les tests, avec toutes les techniques : l'Impasse ne doit pas servir.
                let g = human::grade(&p.geom(), Tech::Contradiction);
                let bonne = g.solved
                    && (lo..=hi).contains(&g.score)
                    && g.uses_of(Tech::Contradiction) == 0
                    && !prises.contains(&p.solution_bits())
                    && gen::check(&p)
                    && exact::count_solutions(&p.geom(), 2) == 1;
                bonne.then(|| (k, Level { p, score: g.score, hardest: g.hardest.map_or(0, |t| t.index() as u8) }))
            });
            let (k, l) = trouve.unwrap_or_else(|| panic!("niveau {} version {} : rien en {ESSAIS} essais", i + 1, v + 2));
            println!("niveau {:2} {} : score {:2}, {:?}, {} s, essai {k}", i + 1, ["corsée", "ardue "][v], l.score, l.hardest(), l.target_secs());
            prises.push(l.p.solution_bits());
            tout.push(l);
        }
    }
    let mut txt = String::from("[\n");
    for (j, l) in tout.iter().enumerate() {
        txt += &l.serialize_json();
        txt += if j + 1 < tout.len() { ",\n" } else { "\n" };
    }
    txt += "]\n";
    std::fs::write(&sortie, txt).unwrap();
}
