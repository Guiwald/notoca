//! Les versions corsée et ardue des niveaux à boîtes (essai des boîtes). Les dix premiers niveaux de Facile :
//! `assets/boites_easy.json`, fabriqué par `examples/genboites.rs`. Tous les autres, de Facile 11 à Expert 50 :
//! `boites_easy_suite.json`, `boites_medium.json`, `boites_hard.json` et `boites_expert.json`, fabriqués par
//! `examples/genboites_tous.rs`. La version normale est la grille publiée, inchangée ; Lucifer n'a qu'elle.

use crate::campaign::{Level, Skill};
use nanoserde::DeJson;

/// Les premiers niveaux de Facile, ceux du premier essai : leurs grilles et leurs temps ont leur propre place.
pub const NIVEAUX: usize = 10;

/// Les scores visés pour ces dix-là : corsée, ardue.
pub const FENETRES: [(u32, u32); 2] = [(14, 20), (28, 36)];

fn lit(texte: &str) -> Vec<[Level; 2]> {
    let tout: Vec<Level> = Vec::deserialize_json(texte).expect("les grilles des boîtes");
    tout.chunks_exact(2).map(|c| [c[0].clone(), c[1].clone()]).collect()
}

/// Par difficulté (`Skill::index`), pour chaque niveau : sa corsée et son ardue. Rien pour Lucifer.
pub fn load() -> Vec<Vec<[Level; 2]>> {
    let mut facile = lit(include_str!("../assets/boites_easy.json"));
    facile.extend(lit(include_str!("../assets/boites_easy_suite.json")));
    vec![
        facile,
        lit(include_str!("../assets/boites_medium.json")),
        lit(include_str!("../assets/boites_hard.json")),
        lit(include_str!("../assets/boites_expert.json")),
        Vec::new(),
    ]
}

/// Le temps à tenir (secondes) pour une version d'un niveau : 0 normale, 1 corsée, 2 ardue. C'est `target_secs`, sauf
/// pour l'ardue de Difficile et d'Expert, trop large avec trois vies : 40 %, au plus proche. Le jeu ne lit le temps de
/// la boîte dorée qu'ici ; `target_secs` reste la troisième étoile, les médailles et le Chrono.
pub fn temps_vise(skill: Skill, version: u8, l: &Level) -> u32 {
    let t = l.target_secs();
    match (version, skill) {
        (2, Skill::Hard | Skill::Expert) => (t * 2 + 2) / 5,
        _ => t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign;
    use crate::human::{self, Tech};

    /// Les vingt grilles : même taille que la normale, une seule solution, dans leur fenêtre, jamais d'Impasse, et
    /// trois solutions différentes par niveau.
    #[test]
    fn les_vingt_grilles_tiennent_leurs_promesses() {
        let normales = campaign::load(Skill::Easy);
        let v = load();
        for (i, paire) in v[0].iter().take(NIVEAUX).enumerate() {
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

    /// Le temps de la boîte dorée : 40 % en Difficile et en Expert, inchangé ailleurs. `target_secs` ne bouge pas.
    #[test]
    fn le_temps_dore_est_plus_court_en_difficile_et_en_expert() {
        let v = load();
        let d4 = &v[Skill::Hard.index()][3][1];
        assert_eq!((d4.target_secs(), temps_vise(Skill::Hard, 2, d4)), (183, 73), "Difficile 4 : 3:03 devient 1:13");
        assert_eq!((d4.medal(100), d4.medal(101), d4.medal(183), d4.medal(184)), (3, 2, 2, 1), "les médailles ne bougent pas");
        for sk in [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert] {
            for (n, [c, a]) in campaign::load(sk).iter().zip(&v[sk.index()]) {
                assert_eq!((temps_vise(sk, 0, n), temps_vise(sk, 1, c)), (n.target_secs(), c.target_secs()));
                let (avant, dore) = (a.target_secs(), temps_vise(sk, 2, a));
                if matches!(sk, Skill::Hard | Skill::Expert) {
                    assert_eq!(dore, (avant as f64 * 0.4).round() as u32);
                } else {
                    assert_eq!(dore, avant);
                }
            }
        }
    }

    /// Une fois donnée au propriétaire, une grille ne change plus en douce.
    #[test]
    fn les_vingt_grilles_sont_epinglees() {
        let h = include_str!("../assets/boites_easy.json").bytes().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
        assert_eq!(h, 0xbfa91653c15a788c, "boites_easy.json a changé ({h:#x})");
    }

    #[test]
    fn toutes_les_grilles_sont_epinglees() {
        for (nom, texte, empreinte) in [
            ("easy_suite", include_str!("../assets/boites_easy_suite.json"), 0x402c0ca907d33e5bu64),
            ("medium", include_str!("../assets/boites_medium.json"), 0x0f723afd2b45c0ec),
            ("hard", include_str!("../assets/boites_hard.json"), 0x2df33e32ac848c55),
            ("expert", include_str!("../assets/boites_expert.json"), 0xa814190dfca30cb3),
        ] {
            let h = texte.bytes().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
            assert_eq!(h, empreinte, "boites_{nom}.json a changé ({h:#x})");
        }
    }

    /// Les 380 autres : même taille, mêmes règles et même nombre de pièces que la normale, trois solutions différentes,
    /// une seule solution chacune, tout par déduction, et une vraie marche d'une version à l'autre. L'Impasse ne sert
    /// jamais en Facile ni en Moyen, et ailleurs seulement si la normale en demande déjà une.
    #[test]
    fn toutes_les_grilles_tiennent_leurs_promesses() {
        let v = load();
        for sk in [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert] {
            let normales = campaign::load(sk);
            let v = &v[sk.index()];
            assert_eq!(v.len(), normales.len());
            for (i, (n, paire)) in normales.iter().zip(v).enumerate() {
                let nom = format!("{} {}", sk.file_stem(), i + 1);
                let impasses = human::grade(&n.p.geom(), Tech::Contradiction).uses_of(Tech::Contradiction);
                let mut avant = n;
                for l in paire {
                    assert_eq!((l.p.n, l.p.k, l.p.knight), (n.p.n, n.p.k, n.p.knight), "{nom}");
                    assert!(crate::gen::check(&l.p), "{nom}");
                    let g = human::grade(&l.p.geom(), Tech::Contradiction);
                    assert!(g.solved, "{nom} : la déduction ne finit pas");
                    assert_eq!((g.score, g.hardest.map(|t| t.index() as u8)), (l.score, Some(l.hardest)), "{nom}");
                    assert!(g.uses_of(Tech::Contradiction) == 0 || impasses > 0, "{nom} : une Impasse de trop");
                    assert!(l.score as f32 >= 1.07 * avant.score as f32 && l.score >= avant.score + 4, "{nom} : {} puis {}", avant.score, l.score);
                    avant = l;
                }
                assert!(paire[1].score as f32 >= 1.25 * n.score as f32, "{nom}");
                let s = [n.p.solution_bits(), paire[0].p.solution_bits(), paire[1].p.solution_bits()];
                assert!(s[0] != s[1] && s[1] != s[2] && s[0] != s[2], "{nom} : deux solutions pareilles");
                if sk == Skill::Easy && i >= NIVEAUX {
                    assert!(paire[0].score >= FENETRES[0].0 && (FENETRES[1].0..=71).contains(&paire[1].score), "{nom}");
                }
            }
        }
        assert!(v[Skill::Lucifer.index()].is_empty());
    }
}
