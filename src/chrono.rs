//! Mode Chrono (verdict §6) : l'Échelle de 12 paliers. Chaque palier est une manche de 3 grilles (5 au
//! palier 12) à enchaîner dans un temps total ; la réussir acquiert le palier pour toujours.
//!
//! Ici, les règles seules : les paliers, le budget d'une manche, les pénalités, les médailles et le tirage
//! des grilles dans la réserve (`assets/chrono.json`, une liste par palier).

use crate::campaign::Level;
use crate::human::Tech;
use nanoserde::DeJson;

pub const TIERS: usize = 12;

/// Un palier de l'Échelle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tier {
    /// La taille de chaque grille de la manche.
    pub sizes: &'static [usize],
    /// Technique la plus fine permise (jamais l'Impasse : le Chrono mesure la fluidité, pas la découverte).
    pub max_tech: Tech,
    pub max_score: u32,
    /// Le budget est `k × Σ T` des grilles de la manche.
    pub k: f32,
}

/// Les 12 paliers (verdict §6.1).
pub fn tier(i: usize) -> Tier {
    use Tech::*;
    let t = |sizes, max_tech, max_score, k| Tier { sizes, max_tech, max_score, k };
    match i.min(TIERS - 1) {
        0 => t(&[5, 5, 5], LastCells, 12, 1.30),
        1 => t(&[6, 6, 6], Confined, 20, 1.20),
        2 => t(&[7, 7, 7], Confined, 30, 1.10),
        3 => t(&[7, 7, 8], Squeeze, 40, 1.00),
        4 => t(&[8, 8, 8], Squeeze, 50, 0.95),
        5 => t(&[8, 8, 8], Pair, 60, 0.90),
        6 => t(&[9, 9, 9], Pair, 70, 0.85),
        7 => t(&[9, 9, 9], Pair, 80, 0.80),
        8 => t(&[10, 10, 10], Pair, 90, 0.75),
        9 => t(&[10, 10, 10], Triple, 110, 0.70),
        10 => t(&[11, 11, 11], Triple, 130, 0.65),
        _ => t(&[8, 8, 8, 8, 8], Pair, 60, 0.55),
    }
}

/// Manches distinctes en réserve par palier : 14 manches de 3 grilles (42), 8 manches de 5 au palier 12
/// (40). Au-delà, on reprend avec une symétrie des grilles.
pub fn runs_in_reserve(i: usize) -> usize {
    if tier(i).sizes.len() == 5 {
        8
    } else {
        14
    }
}

/// Le budget d'une manche (secondes) : `k × Σ T`, arrondi à 5 s.
pub fn budget(i: usize, grids: &[Level]) -> u32 {
    let sum: u32 = grids.iter().map(|l| l.target_secs()).sum();
    let b = tier(i).k * sum as f32;
    ((b / 5.0).round() * 5.0).max(5.0) as u32
}

/// La pénalité de la `nth` erreur d'une grille (1 = la première) : 5 s, 10 s, puis 15 s.
pub fn penalty(nth: u32) -> f32 {
    match nth {
        0 => 0.0,
        1 => 5.0,
        2 => 10.0,
        _ => 15.0,
    }
}

/// La médaille d'une manche réussie, selon le temps restant : 1 bronze, 2 argent (25 % du budget au
/// moins), 3 or (45 % au moins).
pub fn medal(budget: u32, left: f32) -> u8 {
    let b = budget as f32;
    if left >= 0.45 * b {
        3
    } else if left >= 0.25 * b {
        2
    } else {
        1
    }
}

/// Les réserves embarquées, une liste par palier.
pub fn load() -> Vec<Vec<Level>> {
    Vec::<Vec<Level>>::deserialize_json(include_str!("../assets/chrono.json")).unwrap_or_default()
}

/// Les grilles de la manche n° `run` (0 = la première jouée) du palier `i` : sans remise jusqu'à
/// épuisement, puis le même tour avec une symétrie.
pub fn run_grids(reserve: &[Level], i: usize, run: u32) -> Vec<Level> {
    let per = tier(i).sizes.len();
    let runs = (reserve.len() / per).max(1);
    let r = run as usize % runs;
    let sym = ((run as usize / runs) % 8) as u8;
    reserve.iter().skip(r * per).take(per).map(|l| Level { p: crate::daily::symmetry(&l.p, sym), ..l.clone() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen;
    use crate::human;

    #[test]
    fn rules() {
        assert_eq!(penalty(1) + penalty(2) + penalty(3) + penalty(4), 45.0);
        assert_eq!(medal(300, 140.0), 3);
        assert_eq!(medal(300, 80.0), 2);
        assert_eq!(medal(300, 1.0), 1);
        assert_eq!(tier(11).sizes.len(), 5);
        assert_eq!(runs_in_reserve(0) * 3, 42);
        assert_eq!(runs_in_reserve(11) * 5, 40);
        // Le budget suit k : il se resserre d'un palier à l'autre.
        for i in 1..TIERS {
            assert!(tier(i).k < tier(i - 1).k);
        }
    }

    /// Chaque réserve a ses grilles au profil de son palier, valides et sans Impasse.
    #[test]
    fn reserves_fit_their_tier() {
        let all = load();
        assert_eq!(all.len(), TIERS);
        for (i, res) in all.iter().enumerate() {
            let t = tier(i);
            assert_eq!(res.len(), runs_in_reserve(i) * t.sizes.len(), "palier {}", i + 1);
            for (j, l) in res.iter().enumerate() {
                assert_eq!(l.p.n as usize, t.sizes[j % t.sizes.len()], "palier {} grille {j}", i + 1);
                assert!(l.hardest() <= t.max_tech && l.score <= t.max_score, "palier {} grille {j}", i + 1);
                assert!(gen::check(&l.p));
                let gr = human::grade(&l.p.geom(), Tech::Contradiction);
                assert_eq!(gr.score, l.score);
            }
            let run = run_grids(res, i, 0);
            assert_eq!(run.len(), t.sizes.len());
            let b = budget(i, &run);
            assert_eq!(b % 5, 0);
            // Après la réserve, la même manche revient, retournée.
            let again = run_grids(res, i, runs_in_reserve(i) as u32);
            assert_eq!(again[0].score, run[0].score);
            assert_ne!(again[0].p, run[0].p);
        }
    }
}
