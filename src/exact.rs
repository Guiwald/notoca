//! Solveur exact : énumère les solutions ligne par ligne (retour arrière), pour vérifier l'unicité.

use crate::puzzle::{bit, Bits, Geom};

/// Cherche jusqu'à `limit` solutions. Les cases de `forbidden` ne peuvent pas recevoir de pièce.
pub fn solutions(g: &Geom, forbidden: Bits, limit: usize) -> Vec<Bits> {
    let n = g.n;
    let k = g.k as usize;
    // Choix possibles dans une ligne : k colonnes deux à deux non voisines.
    let mut choices: Vec<Vec<usize>> = Vec::new();
    if k == 1 {
        for c in 0..n {
            choices.push(vec![c]);
        }
    } else {
        for a in 0..n {
            for b in a + 2..n {
                choices.push(vec![a, b]);
            }
        }
    }
    // Dernière ligne où chaque région a encore des cases.
    let mut last_row = vec![0usize; n];
    for i in 0..n * n {
        let reg = g.region_of[i] as usize;
        last_row[reg] = last_row[reg].max(i / n);
    }
    let mut s = Search {
        g,
        k,
        choices,
        forbidden,
        last_row,
        col: vec![0; n],
        reg: vec![0; n],
        out: Vec::new(),
        limit,
    };
    s.go(0, 0, 0, 0);
    s.out
}

/// Nombre de solutions, plafonné à `limit`.
pub fn count_solutions(g: &Geom, limit: usize) -> usize {
    solutions(g, 0, limit).len()
}

struct Search<'a> {
    g: &'a Geom,
    k: usize,
    choices: Vec<Vec<usize>>,
    forbidden: Bits,
    last_row: Vec<usize>,
    col: Vec<u8>,
    reg: Vec<u8>,
    out: Vec<Bits>,
    limit: usize,
}

impl<'a> Search<'a> {
    /// `prev` et `prev2` : les pièces des deux lignes précédentes (un saut de cavalier porte à deux lignes).
    fn go(&mut self, r: usize, stars: Bits, prev: Bits, prev2: Bits) {
        if self.out.len() >= self.limit {
            return;
        }
        let n = self.g.n;
        if r == n {
            self.out.push(stars);
            return;
        }
        // Cases interdites dans cette ligne : ce qu'excluent les pièces des deux lignes précédentes.
        let mut blocked = self.forbidden;
        for i in crate::puzzle::cells(prev | prev2) {
            blocked |= self.g.nbr[i];
        }
        for ci in 0..self.choices.len() {
            let mut ok = true;
            let mut row_bits = 0;
            for &c in &self.choices[ci] {
                let i = r * n + c;
                if blocked & bit(i) != 0 || self.col[c] as usize >= self.k {
                    ok = false;
                    break;
                }
                row_bits |= bit(i);
            }
            if !ok {
                continue;
            }
            // Régions : pas plus de k pièces.
            let cs: [usize; 2] = [self.choices[ci][0], *self.choices[ci].last().unwrap()];
            let ra = self.g.region_of[r * n + cs[0]] as usize;
            let rb = self.g.region_of[r * n + cs[1]] as usize;
            let add_a = 1;
            let add_b = if self.k == 2 { 1 } else { 0 };
            if ra == rb {
                if self.reg[ra] as usize + add_a + add_b > self.k {
                    continue;
                }
            } else if self.reg[ra] as usize + add_a > self.k || self.reg[rb] as usize + add_b > self.k {
                continue;
            }
            for &c in &self.choices[ci] {
                self.col[c] += 1;
                self.reg[self.g.region_of[r * n + c] as usize] += 1;
            }
            // Élagage : une région incomplète doit encore avoir des cases plus bas.
            let mut alive = true;
            for g in 0..n {
                if (self.reg[g] as usize) < self.k && self.last_row[g] <= r {
                    alive = false;
                    break;
                }
            }
            if alive {
                self.go(r + 1, stars | row_bits, row_bits, prev);
            }
            for &c in &self.choices[ci] {
                self.col[c] -= 1;
                self.reg[self.g.region_of[r * n + c] as usize] -= 1;
            }
            if self.out.len() >= self.limit {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Grille 5×5 à solution unique (vérifiée à la main) : régions en bandes adaptées.
    #[test]
    fn finds_solutions() {
        // Solution voulue : colonnes 0,2,4,1,3 (aucun contact).
        let sol_cols = [0usize, 2, 4, 1, 3];
        // Une région par ligne : beaucoup de solutions.
        let reg: Vec<u8> = (0..25).map(|i| (i / 5) as u8).collect();
        let g = Geom::new(5, 1, &reg);
        let all = solutions(&g, 0, 100);
        assert!(all.len() >= 2);
        let mut want = 0;
        for (r, &c) in sol_cols.iter().enumerate() {
            want |= bit(r * 5 + c);
        }
        assert!(all.contains(&want));
        for s in &all {
            assert!(g.is_solution(*s));
        }
    }

    /// Placements sans contact, une région par ligne : les comptes recomptés du verdict (§1), sans et avec
    /// la variante cavalier.
    #[test]
    fn placement_counts_match_the_verdict() {
        let plain = [(5, 14), (6, 90), (7, 646), (8, 5242)];
        let knight = [(5, 0), (6, 0), (7, 2), (8, 20), (9, 158), (10, 1960)];
        for (n, want) in plain {
            let reg: Vec<u8> = (0..n * n).map(|i| (i / n) as u8).collect();
            assert_eq!(solutions(&Geom::new(n, 1, &reg), 0, 1_000_000).len(), want, "{n}×{n}");
        }
        for (n, want) in knight {
            let reg: Vec<u8> = (0..n * n).map(|i| (i / n) as u8).collect();
            let g = Geom::with_rules(n, 1, true, &reg);
            let all = solutions(&g, 0, 1_000_000);
            assert_eq!(all.len(), want, "cavalier {n}×{n}");
            assert!(all.iter().all(|&s| g.is_solution(s)));
        }
    }
}
