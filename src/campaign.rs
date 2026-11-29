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

    /// Médaille de temps pour `secs` secondes : 0 aucune, 1 bronze (≤ 1,5 × T), 2 argent (≤ T), 3 or
    /// (≤ 0,55 × T).
    pub fn medal(&self, secs: u32) -> u8 {
        let t = self.target_secs() as f32;
        let s = secs as f32;
        if secs == 0 {
            0
        } else if s <= 0.55 * t {
            3
        } else if s <= t {
            2
        } else if s <= 1.5 * t {
            1
        } else {
            0
        }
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
    /// Au moins tant d'emplois de `max_tech` (leçon : 2 ; Lucifer : plusieurs impasses).
    pub min_uses_of_max: u32,
    /// Grille « carte postale » : parmi les candidates, la plus symétrique.
    pub postcard: bool,
}

/// Un chapitre de 10 grilles : tailles (petite, grande), technique introduite (s'il y en a une), technique
/// la plus fine permise, fenêtre de score.
struct Chapter {
    sizes: (usize, usize),
    intro: Option<Tech>,
    ceiling: Tech,
    /// Technique la plus fine des chapitres précédents (pour les respirations).
    before: Tech,
    lo: u32,
    hi: u32,
}

fn chapters(skill: Skill) -> [Chapter; 5] {
    use Tech::*;
    let c = |sizes, intro, ceiling, before, lo, hi| Chapter { sizes, intro, ceiling, before, lo, hi };
    match skill {
        Skill::Easy => [
            c((5, 5), None, LastCells, LastCells, 5, 12),
            c((5, 6), Some(Confined), Confined, LastCells, 10, 22),
            c((6, 6), None, Confined, Confined, 15, 30),
            c((6, 7), Some(Squeeze), Squeeze, Confined, 22, 40),
            c((7, 7), None, Squeeze, Squeeze, 30, 50),
        ],
        Skill::Medium => [
            c((7, 7), None, Squeeze, Squeeze, 20, 40),
            c((7, 8), Some(Pair), Pair, Squeeze, 30, 55),
            c((8, 8), None, Pair, Pair, 40, 65),
            c((8, 9), None, Pair, Pair, 50, 80),
            c((9, 9), None, Pair, Pair, 60, 90),
        ],
        _ => [
            c((8, 8), Some(Triple), Triple, Pair, 45, 75),
            c((9, 9), None, Triple, Triple, 60, 95),
            c((9, 10), None, Triple, Triple, 75, 110),
            c((10, 10), Some(Quad), Quad, Triple, 90, 125),
            c((10, 10), None, Quad, Quad, 100, 140),
        ],
    }
}

/// Interpolation d'une fenêtre de score (Expert, Lucifer), avec une dent de scie : le 5e niveau de chaque
/// série de 5 est un pic, le suivant une respiration.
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
///
/// Facile, Moyen et Difficile : 5 chapitres de 10 grilles. Dans un chapitre : 1 leçon (la technique
/// nouvelle, seule, exigée deux fois, sur la petite taille), 2-3 pratique, 4 respiration, 5 petit pic,
/// 6-7 montée, 8 pic, 9 respiration, 10 carte postale (la plus symétrique).
pub fn spec(skill: Skill, i: usize) -> Spec {
    use Tech::*;
    if matches!(skill, Skill::Easy | Skill::Medium | Skill::Hard) {
        let ch = &chapters(skill)[(i / 10).min(4)];
        let j = i % 10;
        let span = (ch.hi - ch.lo) as f32;
        let w = |a: f32, b: f32| ((ch.lo as f32 + span * a).round() as u32, (ch.lo as f32 + span * b).round().max(ch.lo as f32 + span * a + 1.0) as u32);
        let n = if j < 5 { ch.sizes.0 } else { ch.sizes.1 };
        let floor = if ch.ceiling >= LastCells { LastCells } else { ch.ceiling };
        let base = Spec { n, min_tech: floor, max_tech: ch.ceiling, score_lo: ch.lo, score_hi: ch.hi, min_uses_of_max: 0, postcard: false };
        let (lo, hi) = match j {
            0 => w(0.0, 0.35),
            1 | 2 => w(0.1, 0.5),
            3 | 8 => {
                let (a, b) = w(0.0, 0.3);
                ((a as f32 * 0.8) as u32, b)
            }
            4 => w(0.5, 0.8),
            5 | 6 => w(0.4, 0.85),
            7 => {
                let (a, _) = w(0.75, 1.0);
                (a, (ch.hi as f32 * 1.1) as u32)
            }
            _ => w(0.3, 0.8),
        };
        let mut sp = Spec { score_lo: lo, score_hi: hi, ..base };
        match (j, ch.intro) {
            // Leçon : la technique nouvelle exigée deux fois, et rien de plus fin.
            (0, Some(t)) => {
                sp.n = ch.sizes.0;
                sp.min_tech = t;
                sp.max_tech = t;
                sp.min_uses_of_max = 2;
            }
            // Pratique : la technique nouvelle au moins une fois.
            (1 | 2, Some(t)) => sp.min_tech = t,
            // Respirations : rien de plus fin que les chapitres d'avant.
            (3 | 8, Some(_)) => sp.max_tech = ch.before,
            (9, _) => sp.postcard = true,
            _ => {}
        }
        if sp.min_tech > sp.max_tech {
            sp.min_tech = sp.max_tech;
        }
        return sp;
    }
    let s = |n, min_tech, max_tech, (score_lo, score_hi): (u32, u32)| Spec { n, min_tech, max_tech, score_lo, score_hi, min_uses_of_max: 0, postcard: false };
    match skill {
        Skill::Expert => match i {
            0..=24 => s(10, Triple, Contradiction, window(i, 0, 24, (110, 170), (140, 220))),
            _ => s(11, Triple, Contradiction, window(i, 25, 49, (130, 200), (170, 280))),
        },
        _ => Spec { min_uses_of_max: 2 + (i as u32) / 10, ..s(11, Contradiction, Contradiction, window(i, 0, 29, (170, 260), (240, 400))) },
    }
}

/// Version des niveaux de chaque campagne : à augmenter quand on régénère une campagne (la progression
/// enregistrée de cette campagne repart alors de zéro).
pub const CAMPAIGN_VERSION: [u32; Skill::COUNT] = [2, 2, 2, 1, 1];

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

    /// Les campagnes publiées ne changent pas en douce : régénérer une campagne demande d'augmenter sa
    /// version dans `CAMPAIGN_VERSION` (la progression de cette campagne repart alors de zéro) et de
    /// mettre à jour son empreinte ici.
    #[test]
    fn published_campaigns_are_pinned() {
        fn fnv(b: &[u8]) -> u64 {
            b.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3))
        }
        let pinned: [(Skill, u32, u64); 3] = [
            (Skill::Easy, 2, 0xf0954a1d9b6c66fe),
            (Skill::Medium, 2, 0xeea592efe9b1cd2b),
            (Skill::Hard, 2, 0xff2b50f302340581),
        ];
        for (skill, ver, hash) in pinned {
            let text = match skill {
                Skill::Easy => include_str!("../assets/levels_easy.json"),
                Skill::Medium => include_str!("../assets/levels_medium.json"),
                _ => include_str!("../assets/levels_hard.json"),
            };
            if CAMPAIGN_VERSION[skill.index()] == ver {
                assert_eq!(fnv(text.as_bytes()), hash, "{skill:?} a changé sans nouvelle version");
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
