//! Les campagnes : une par difficulté, des niveaux générés d'avance (`assets/levels_*.json`, voir
//! `examples/genlevels.rs`), chacun avec sa grille et sa difficulté mesurée.
//!
//! La courbe monte par chapitres (la taille grandit) et en dents de scie : tous les 5 niveaux un pic,
//! puis une respiration.

use crate::human::Tech;
use crate::puzzle::Puzzle;
use nanoserde::{DeJson, SerJson};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Skill {
    Easy,
    Medium,
    Hard,
    Expert,
    Lucifer,
}

impl Skill {
    pub const ALL: [Skill; 5] = [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert, Skill::Lucifer];
    pub const COUNT: usize = 5;

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(i: usize) -> Skill {
        Skill::ALL[i.min(Skill::COUNT - 1)]
    }

    pub fn file_stem(self) -> &'static str {
        match self {
            Skill::Easy => "easy",
            Skill::Medium => "medium",
            Skill::Hard => "hard",
            Skill::Expert => "expert",
            Skill::Lucifer => "lucifer",
        }
    }

    /// Nombre de niveaux de la campagne.
    pub fn levels(self) -> usize {
        match self {
            Skill::Lucifer => 30,
            _ => 50,
        }
    }
}

/// Un niveau de campagne : sa grille et sa difficulté mesurée.
#[derive(Clone, Debug, PartialEq, Eq, SerJson, DeJson)]
pub struct Level {
    pub p: Puzzle,
    /// Score du solveur humain.
    pub score: u32,
    /// Technique la plus fine nécessaire (indice de `Tech::ALL`).
    pub hardest: u8,
}

impl Level {
    pub fn hardest(&self) -> Tech {
        Tech::ALL[self.hardest as usize]
    }

    /// Temps cible (secondes) pour la troisième étoile.
    pub fn target_secs(&self) -> u32 {
        let n = self.p.n as f32;
        (10.0 + 0.6 * n * n + 1.4 * self.score as f32).round() as u32
    }
}

/// Ce qu'on demande au générateur pour un niveau.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub n: usize,
    /// Technique la plus fine nécessaire, au moins.
    pub min_tech: Tech,
    /// Technique la plus fine autorisée.
    pub max_tech: Tech,
    pub score_lo: u32,
    pub score_hi: u32,
    /// Au moins tant d'emplois de `max_tech` (Lucifer : plusieurs impasses).
    pub min_uses_of_max: u32,
}

/// Interpolation d'une fenêtre de score à l'intérieur d'un chapitre, avec la dent de scie : le 5e niveau
/// de chaque série de 5 est un pic, le suivant une respiration.
fn window(i: usize, first: usize, last: usize, lo: (u32, u32), hi: (u32, u32)) -> (u32, u32) {
    let t = if last > first { (i - first) as f32 / (last - first) as f32 } else { 0.0 };
    let lerp = |a: u32, b: u32| a as f32 + (b as f32 - a as f32) * t;
    let (mut a, mut b) = (lerp(lo.0, hi.0), lerp(lo.1, hi.1));
    match i % 5 {
        4 => {
            a = (a + b) / 2.0;
            b *= 1.35;
        }
        0 if i > 0 => {
            b = (a + b) / 2.0;
            a *= 0.7;
        }
        _ => {}
    }
    (a.round() as u32, b.round().max(a.round() + 1.0) as u32)
}

/// Le cahier des charges du niveau `i` (0 = premier) de la campagne `skill`.
pub fn spec(skill: Skill, i: usize) -> Spec {
    use Tech::*;
    let s = |n, min_tech, max_tech, (score_lo, score_hi): (u32, u32)| Spec { n, min_tech, max_tech, score_lo, score_hi, min_uses_of_max: 0 };
    match skill {
        Skill::Easy => match i {
            // Les trois premières : de quoi apprendre les gestes et les règles.
            0 => s(5, LastCells, Confined, (0, 6)),
            1 => s(5, LastCells, Confined, (0, 9)),
            2 => s(5, LastCells, Squeeze, (4, 12)),
            3..=11 => s(if i < 7 { 5 } else { 6 }, LastCells, Squeeze, window(i, 3, 11, (6, 14), (10, 22))),
            12..=29 => s(6, Confined, Squeeze, window(i, 12, 29, (10, 22), (16, 32))),
            _ => s(7, Confined, Squeeze, window(i, 30, 49, (16, 30), (22, 42))),
        },
        Skill::Medium => match i {
            0..=14 => s(7, Squeeze, Pair, window(i, 0, 14, (22, 40), (30, 55))),
            15..=34 => s(8, Squeeze, Pair, window(i, 15, 34, (30, 55), (40, 75))),
            _ => s(9, Squeeze, Pair, window(i, 35, 49, (40, 70), (50, 95))),
        },
        Skill::Hard => match i {
            0..=14 => s(8, Pair, Triple, window(i, 0, 14, (50, 90), (60, 120))),
            15..=34 => s(9, Pair, Quad, window(i, 15, 34, (60, 110), (80, 150))),
            _ => s(10, Pair, Quad, window(i, 35, 49, (80, 140), (100, 190))),
        },
        Skill::Expert => match i {
            0..=24 => s(10, Triple, Contradiction, window(i, 0, 24, (110, 170), (140, 220))),
            _ => s(11, Triple, Contradiction, window(i, 25, 49, (130, 200), (170, 280))),
        },
        Skill::Lucifer => Spec { min_uses_of_max: 2 + (i as u32) / 10, ..s(11, Contradiction, Contradiction, window(i, 0, 29, (170, 260), (240, 400))) },
    }
}

/// Version des niveaux de chaque campagne : à augmenter quand on régénère une campagne (la progression
/// enregistrée de cette campagne repart alors de zéro).
pub const CAMPAIGN_VERSION: [u32; Skill::COUNT] = [1, 1, 1, 1, 1];

/// Les niveaux d'une campagne, embarqués dans le jeu.
pub fn load(skill: Skill) -> Vec<Level> {
    let text = match skill {
        Skill::Easy => include_str!("../assets/levels_easy.json"),
        Skill::Medium => include_str!("../assets/levels_medium.json"),
        Skill::Hard => include_str!("../assets/levels_hard.json"),
        Skill::Expert => include_str!("../assets/levels_expert.json"),
        Skill::Lucifer => include_str!("../assets/levels_lucifer.json"),
    };
    Vec::<Level>::deserialize_json(text).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen;
    use crate::human;

    /// Chaque niveau embarqué est valide (solution unique) et sa difficulté annoncée est exacte.
    #[test]
    fn embedded_levels_are_sound() {
        for skill in Skill::ALL {
            let levels = load(skill);
            if levels.is_empty() {
                continue;
            }
            assert_eq!(levels.len(), skill.levels(), "{skill:?}");
            for (i, l) in levels.iter().enumerate() {
                assert!(gen::check(&l.p), "{skill:?} niveau {}", i + 1);
                let gr = human::grade(&l.p.geom(), Tech::Contradiction);
                assert!(gr.solved);
                assert_eq!(gr.score, l.score, "{skill:?} niveau {}", i + 1);
            }
        }
    }

    #[test]
    fn specs_are_sane() {
        for skill in Skill::ALL {
            for i in 0..skill.levels() {
                let s = spec(skill, i);
                assert!(s.score_lo < s.score_hi && s.min_tech <= s.max_tech, "{skill:?} {i} {s:?}");
            }
        }
    }
}
