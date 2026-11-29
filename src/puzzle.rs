//! Une grille : taille, nombre de pièces par ligne, colonne et région, découpage en régions, solution.
//!
//! Les ensembles de cases sont des masques `u128` (case `r * n + c`), donc 11×11 au plus.

use nanoserde::{DeJson, SerJson};

/// Taille maximale d'une grille (121 cases tiennent dans un `u128`).
pub const MAX_N: usize = 11;

pub type Bits = u128;

#[inline]
pub fn bit(i: usize) -> Bits {
    1u128 << i
}

#[inline]
pub fn count(b: Bits) -> u32 {
    b.count_ones()
}

/// Itère sur les cases d'un masque, dans l'ordre croissant.
pub fn cells(mut b: Bits) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if b == 0 {
            None
        } else {
            let i = b.trailing_zeros() as usize;
            b &= b - 1;
            Some(i)
        }
    })
}

/// Une contrainte : une ligne, une colonne ou une région, qui doit recevoir `k` pièces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    Row(u8),
    Col(u8),
    Region(u8),
}

/// Les masques précalculés d'une grille.
#[derive(Clone, Debug)]
pub struct Geom {
    pub n: usize,
    /// Pièces par ligne, colonne et région (1, ou 2 pour la variante).
    pub k: u32,
    pub all: Bits,
    pub rows: Vec<Bits>,
    pub cols: Vec<Bits>,
    pub regions: Vec<Bits>,
    /// Les 8 voisines de chaque case (sans la case elle-même).
    pub nbr: Vec<Bits>,
    /// Région de chaque case.
    pub region_of: Vec<u8>,
}

impl Geom {
    pub fn new(n: usize, k: u32, regions: &[u8]) -> Geom {
        assert!(n >= 3 && n <= MAX_N);
        assert_eq!(regions.len(), n * n);
        let mut rows = vec![0; n];
        let mut cols = vec![0; n];
        let mut regs = vec![0; n];
        let mut nbr = vec![0; n * n];
        for r in 0..n {
            for c in 0..n {
                let i = r * n + c;
                rows[r] |= bit(i);
                cols[c] |= bit(i);
                regs[regions[i] as usize] |= bit(i);
                for dr in -1i32..=1 {
                    for dc in -1i32..=1 {
                        if dr == 0 && dc == 0 {
                            continue;
                        }
                        let (rr, cc) = (r as i32 + dr, c as i32 + dc);
                        if rr >= 0 && cc >= 0 && (rr as usize) < n && (cc as usize) < n {
                            nbr[i] |= bit(rr as usize * n + cc as usize);
                        }
                    }
                }
            }
        }
        let all = if n * n == 128 { !0 } else { (1u128 << (n * n)) - 1 };
        Geom { n, k, all, rows, cols, regions: regs, nbr, region_of: regions.to_vec() }
    }

    pub fn mask(&self, u: Unit) -> Bits {
        match u {
            Unit::Row(i) => self.rows[i as usize],
            Unit::Col(i) => self.cols[i as usize],
            Unit::Region(i) => self.regions[i as usize],
        }
    }

    /// Toutes les contraintes : lignes, colonnes, puis régions.
    pub fn units(&self) -> impl Iterator<Item = Unit> + '_ {
        (0..self.n as u8)
            .map(Unit::Row)
            .chain((0..self.n as u8).map(Unit::Col))
            .chain((0..self.n as u8).map(Unit::Region))
    }

    pub fn row_of(&self, i: usize) -> usize {
        i / self.n
    }

    pub fn col_of(&self, i: usize) -> usize {
        i % self.n
    }

    /// Vrai si les pièces de `stars` respectent toutes les règles et sont au complet.
    pub fn is_solution(&self, stars: Bits) -> bool {
        for i in cells(stars) {
            if self.nbr[i] & stars != 0 {
                return false;
            }
        }
        self.units().all(|u| count(self.mask(u) & stars) == self.k)
    }
}

/// Une grille prête à jouer.
#[derive(Clone, Debug, PartialEq, Eq, SerJson, DeJson)]
pub struct Puzzle {
    pub n: u8,
    /// Pièces par ligne, colonne et région.
    pub k: u8,
    /// Région de chaque case, en lettres (`a`, `b`…), ligne par ligne.
    pub regions: String,
    /// Les cases de la solution, ligne par ligne (`r * n + c`).
    pub solution: Vec<u8>,
}

impl Puzzle {
    pub fn new(n: usize, k: u32, regions: &[u8], solution: Bits) -> Puzzle {
        Puzzle {
            n: n as u8,
            k: k as u8,
            regions: regions.iter().map(|&g| (b'a' + g) as char).collect(),
            solution: cells(solution).map(|i| i as u8).collect(),
        }
    }

    pub fn region_ids(&self) -> Vec<u8> {
        self.regions.bytes().map(|b| b - b'a').collect()
    }

    pub fn geom(&self) -> Geom {
        Geom::new(self.n as usize, self.k as u32, &self.region_ids())
    }

    pub fn solution_bits(&self) -> Bits {
        self.solution.iter().fold(0, |b, &i| b | bit(i as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks() {
        // 4×4 : régions en quarts de grille.
        let reg: Vec<u8> = (0..16).map(|i| ((i / 4) / 2 * 2 + (i % 4) / 2) as u8).collect();
        let g = Geom::new(4, 1, &reg);
        assert_eq!(count(g.all), 16);
        assert_eq!(count(g.nbr[0]), 3);
        assert_eq!(count(g.nbr[5]), 8);
        assert_eq!(g.units().count(), 12);
        // Pas de solution à une pièce sans contact en 4×4 avec ces régions : vérifie juste un refus.
        assert!(!g.is_solution(bit(0) | bit(5) | bit(10) | bit(15)));
    }
}
