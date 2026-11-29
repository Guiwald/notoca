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
    /// Variante « Piquants longs » : deux pièces ne sont jamais non plus à un saut de cavalier.
    pub knight: bool,
    /// Ce qu'exclut une pièce sur chaque case (sans la case elle-même) : ses 8 voisines, plus ses cases
    /// de cavalier dans la variante. Toutes les règles et toutes les techniques lisent ce masque, et lui
    /// seul.
    pub nbr: Vec<Bits>,
    /// Les 8 voisines seules (dessin du refus).
    pub touch: Vec<Bits>,
    /// Les cases de cavalier seules (vide hors variante).
    pub jump: Vec<Bits>,
    /// Région de chaque case.
    pub region_of: Vec<u8>,
}

/// Les 8 voisines de la case `i` d'une grille `n`×`n`.
pub fn touching(n: usize, i: usize) -> Bits {
    offsets(n, i, &[(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)])
}

/// Les cases à un saut de cavalier de la case `i` : (±1, ±2) et (±2, ±1).
pub fn knight_jumps(n: usize, i: usize) -> Bits {
    offsets(n, i, &[(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)])
}

/// Ce qu'exclut une pièce en `i` : ses voisines, plus ses cases de cavalier si `knight`.
pub fn exclusion(n: usize, knight: bool, i: usize) -> Bits {
    touching(n, i) | if knight { knight_jumps(n, i) } else { 0 }
}

fn offsets(n: usize, i: usize, d: &[(i32, i32)]) -> Bits {
    let (r, c) = ((i / n) as i32, (i % n) as i32);
    let mut b = 0;
    for &(dr, dc) in d {
        let (rr, cc) = (r + dr, c + dc);
        if rr >= 0 && cc >= 0 && (rr as usize) < n && (cc as usize) < n {
            b |= bit(rr as usize * n + cc as usize);
        }
    }
    b
}

impl Geom {
    pub fn new(n: usize, k: u32, regions: &[u8]) -> Geom {
        Geom::with_rules(n, k, false, regions)
    }

    /// Une grille avec ses règles : `k` pièces par ligne, colonne et région, et la variante cavalier.
    pub fn with_rules(n: usize, k: u32, knight: bool, regions: &[u8]) -> Geom {
        assert!(n >= 3 && n <= MAX_N);
        assert_eq!(regions.len(), n * n);
        let mut rows = vec![0; n];
        let mut cols = vec![0; n];
        let mut regs = vec![0; n];
        let mut touch = vec![0; n * n];
        let mut jump = vec![0; n * n];
        for r in 0..n {
            for c in 0..n {
                let i = r * n + c;
                rows[r] |= bit(i);
                cols[c] |= bit(i);
                regs[regions[i] as usize] |= bit(i);
                touch[i] = touching(n, i);
                if knight {
                    jump[i] = knight_jumps(n, i);
                }
            }
        }
        let nbr = (0..n * n).map(|i| touch[i] | jump[i]).collect();
        let all = if n * n == 128 { !0 } else { (1u128 << (n * n)) - 1 };
        Geom { n, k, knight, all, rows, cols, regions: regs, nbr, touch, jump, region_of: regions.to_vec() }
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
    /// Variante « Piquants longs » (absent des fichiers d'avant la v0.2 : faux).
    #[nserde(default)]
    pub knight: bool,
}

impl Puzzle {
    pub fn new(n: usize, k: u32, regions: &[u8], solution: Bits) -> Puzzle {
        Puzzle {
            n: n as u8,
            k: k as u8,
            regions: regions.iter().map(|&g| (b'a' + g) as char).collect(),
            solution: cells(solution).map(|i| i as u8).collect(),
            knight: false,
        }
    }

    /// La même, en variante « Piquants longs ».
    pub fn with_knight(mut self, knight: bool) -> Puzzle {
        self.knight = knight;
        self
    }

    pub fn region_ids(&self) -> Vec<u8> {
        self.regions.bytes().map(|b| b - b'a').collect()
    }

    pub fn geom(&self) -> Geom {
        Geom::with_rules(self.n as usize, self.k as u32, self.knight, &self.region_ids())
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

    #[test]
    fn knight_masks() {
        let reg = vec![0u8; 81];
        let g = Geom::with_rules(9, 1, true, &reg);
        let mid = 4 * 9 + 4;
        assert_eq!(count(g.touch[mid]), 8);
        assert_eq!(count(g.jump[mid]), 8);
        assert_eq!(count(g.nbr[mid]), 16);
        assert_eq!(count(g.jump[0]), 2);
        assert_eq!(g.touch[mid] & g.jump[mid], 0);
        let plain = Geom::new(9, 1, &reg);
        assert_eq!(plain.nbr, plain.touch);
        assert!(plain.jump.iter().all(|&b| b == 0));
    }

    /// Les anciens fichiers (sans le champ `knight`) se lisent toujours.
    #[test]
    fn old_puzzle_json_reads() {
        let p = Puzzle::deserialize_json(r#"{"n":5,"k":1,"regions":"aaaaabbbbbcccccdddddeeeee","solution":[0,7,14,16,23]}"#).unwrap();
        assert!(!p.knight);
    }
}
