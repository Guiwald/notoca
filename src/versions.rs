//! Les versions corsée et ardue des dix premiers niveaux de Facile (essai des boîtes) : `assets/boites_easy.json`,
//! fabriqué par `examples/genboites.rs`. La version normale est la grille publiée, inchangée.

use crate::campaign::Level;
use nanoserde::DeJson;

/// Les niveaux de Facile qui ont trois versions : les premiers.
pub const NIVEAUX: usize = 10;

/// Les scores visés : corsée, ardue.
pub const FENETRES: [(u32, u32); 2] = [(14, 20), (28, 36)];

/// Pour chaque niveau : sa corsée et son ardue.
pub fn load() -> Vec<[Level; 2]> {
    let tout: Vec<Level> = Vec::deserialize_json(include_str!("../assets/boites_easy.json")).expect("boites_easy.json");
    tout.chunks_exact(2).map(|c| [c[0].clone(), c[1].clone()]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{self, Skill};
    use crate::human::{self, Tech};

    /// Les vingt grilles : même taille que la normale, une seule solution, dans leur fenêtre, jamais d'Impasse, et
    /// trois solutions différentes par niveau.
    #[test]
    fn les_vingt_grilles_tiennent_leurs_promesses() {
        let normales = campaign::load(Skill::Easy);
        let v = load();
        assert_eq!(v.len(), NIVEAUX);
        for (i, paire) in v.iter().enumerate() {
            let n = &normales[i];
            for (j, l) in paire.iter().enumerate() {
                let nom = format!("niveau {} version {}", i + 1, j + 2);
                assert_eq!((l.p.n, l.p.k, l.p.knight), (n.p.n, n.p.k, n.p.knight), "{nom}");
                assert!(crate::gen::check(&l.p), "{nom}");
                assert_eq!(crate::exact::count_solutions(&l.p.geom(), 2), 1, "{nom}");
                let g = human::grade(&l.p.geom(), Tech::Contradiction);
                assert!(g.solved && g.uses_of(Tech::Contradiction) == 0, "{nom} : une Impasse");
                assert_eq!(g.score, l.score, "{nom}");
                let (lo, hi) = FENETRES[j];
                assert!((lo..=hi).contains(&l.score), "{nom} : score {}", l.score);
            }
            let s = [n.p.solution_bits(), paire[0].p.solution_bits(), paire[1].p.solution_bits()];
            assert!(s[0] != s[1] && s[1] != s[2] && s[0] != s[2], "niveau {} : deux solutions pareilles", i + 1);
            assert!(n.score < paire[0].score && paire[0].score < paire[1].score);
            assert!((60..=80).contains(&paire[1].target_secs()), "le temps doré du niveau {}", i + 1);
        }
    }

    /// Une fois donnée au propriétaire, une grille ne change plus en douce.
    #[test]
    fn les_vingt_grilles_sont_epinglees() {
        let h = include_str!("../assets/boites_easy.json").bytes().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
        assert_eq!(h, 0xbfa91653c15a788c, "boites_easy.json a changé ({h:#x})");
    }
}
