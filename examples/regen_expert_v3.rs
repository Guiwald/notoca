//! Expert, version 3 de la campagne (v1.1) : refait seulement les grilles 11 et 14 (chapitre E2), qui
//! étaient des « Deux par ligne » 8×8 (deux placements sans contact seulement : elles se reconnaissaient sans
//! se déduire) ; toutes les autres restent à l'octet près. `cargo run --release --example regen_expert_v3`.

use nanoserde::{DeJson, SerJson};
use regions::campaign::{self, Level, Skill};
use regions::gen;
use regions::human::{Grade, Tech};
use regions::rng::Rng;

fn fits(s: &campaign::Spec, gr: &Grade) -> bool {
    let Some(h) = gr.hardest else { return false };
    let c = gr.uses_of(Tech::Contradiction);
    gr.solved && h >= s.min_tech && h <= s.max_tech && gr.score >= s.score_lo && gr.score <= s.score_hi && c >= s.min_contra && c <= s.max_contra && (s.min_uses_of_max == 0 || gr.uses_of(s.max_tech) >= s.min_uses_of_max)
}

fn main() {
    let path = "assets/levels_expert.json";
    let mut list = Vec::<Level>::deserialize_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    for i in [10usize, 13] {
        let s = campaign::spec(Skill::Expert, i);
        let mut rng = Rng::new(0xE3E3_0000 + 7919 * i as u64);
        let l = (0..400_000)
            .find_map(|attempt| {
                let (p, gr) = gen::generate_rules(s.n, s.k, s.knight, rng.f32(), s.max_tech, &mut rng);
                let (p, gr) = if !fits(&s, &gr) && gr.score < s.score_lo && attempt % 2 == 0 { gen::harden(&p, s.max_tech, s.score_hi, 150, &mut rng) } else { (p, gr) };
                fits(&s, &gr).then(|| Level { p, score: gr.score, hardest: gr.hardest.map_or(0, |t| t.index() as u8) })
            })
            .unwrap_or_else(|| panic!("Expert {} : aucune grille au profil {s:?}", i + 1));
        assert!(gen::check(&l.p));
        println!("Expert {} : {}×{}, k {}, score {}", i + 1, l.p.n, l.p.n, l.p.k, l.score);
        list[i] = l;
    }
    std::fs::write(path, list.serialize_json()).unwrap();
}
