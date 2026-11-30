//! Les cartes postales embarquées (`docs/idees/oeufs_de_paques.md`, §4) : une grille par forme de
//! `regions::cartes::RETENUES`, la forme centrée, en 10×10 (9×9 si la forme ne tient qu'ainsi), sans Impasse.
//! `cargo run --release --example genpostcards` écrit `assets/cartes.json`.
//!
//! Une graine par forme : la liste ne change pas si l'on en ajoute une. Toute grille publiée est épinglée
//! (`cartes::tests::embedded_postcards_are_pinned`).

use nanoserde::SerJson;
use regions::campaign::Level;
use regions::cartes::{self, Postcard};
use regions::human::Tech;
use regions::rng::Rng;

fn main() {
    let mut out = Vec::new();
    for (k, nom) in cartes::RETENUES.iter().enumerate() {
        let f = cartes::forme(nom).unwrap();
        let mut rng = Rng::new(0xCA27_0000 + 7919 * k as u64);
        let mut done = None;
        'sizes: for n in [10usize, 9] {
            if n < f.tailles.0 || n > f.tailles.1 {
                continue;
            }
            let pos = f.centre(n);
            for _ in 0..400_000 {
                if let Ok(c) = cartes::essai_a(f, n, pos, Tech::Quad, &mut rng) {
                    if c.grade.solved {
                        done = Some(c);
                        break 'sizes;
                    }
                }
            }
        }
        let c = done.unwrap_or_else(|| panic!("aucune carte pour {nom}"));
        println!("{nom} : {0}×{0}, score {1}\n{2}", c.puzzle.n, c.grade.score, cartes::apercu(&c));
        out.push(Postcard {
            forme: nom.to_string(),
            shape: c.masques.len() as u8,
            level: Level { score: c.grade.score, hardest: c.grade.hardest.map_or(0, |t| t.index() as u8), p: c.puzzle },
        });
    }
    std::fs::write("assets/cartes.json", out.serialize_json()).unwrap();
    println!("{} cartes → assets/cartes.json", out.len());
}
