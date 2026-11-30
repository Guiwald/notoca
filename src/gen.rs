//! Générateur de grilles : une solution au hasard, des régions qui poussent autour de ses pièces, puis des
//! retouches de frontières jusqu'à ce que la solution soit unique. Une seconde passe peut durcir la grille
//! (retouches qui gardent l'unicité et augmentent le score du solveur humain).

use crate::exact;
use crate::human::{self, Grade, Tech};
use crate::puzzle::{bit, cells, count, Bits, Geom, Puzzle};
use crate::rng::Rng;

/// Une solution au hasard : `k` pièces par ligne et par colonne, sans contact.
pub fn random_solution(n: usize, k: usize, rng: &mut Rng) -> Bits {
    random_solution_rules(n, k, false, rng)
}

/// Une solution au hasard, avec la variante cavalier si `knight`.
pub fn random_solution_rules(n: usize, k: usize, knight: bool, rng: &mut Rng) -> Bits {
    loop {
        let mut col = vec![0u8; n];
        if let Some(s) = place_row(n, k, knight, 0, 0, 0, &mut col, rng, &mut 0) {
            return s;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn place_row(n: usize, k: usize, knight: bool, r: usize, stars: Bits, prev: Bits, col: &mut [u8], rng: &mut Rng, tries: &mut u32) -> Option<Bits> {
    if r == n {
        return Some(stars);
    }
    *tries += 1;
    if *tries > 20_000 {
        return None;
    }
    let mut blocked: Bits = 0;
    for i in cells(prev) {
        let (pr, pc) = (i / n, i % n);
        for dc in -1i32..=1 {
            let c = pc as i32 + dc;
            if c >= 0 && (c as usize) < n {
                blocked |= bit((pr + 1) * n + c as usize);
            }
        }
    }
    if knight {
        // Les sauts de cavalier des pièces déjà posées (lignes r - 1 et r - 2).
        for i in cells(stars) {
            blocked |= crate::puzzle::knight_jumps(n, i);
        }
    }
    let mut options: Vec<Vec<usize>> = if k == 1 {
        (0..n).map(|c| vec![c]).collect()
    } else {
        let mut v = Vec::new();
        for a in 0..n {
            for b in a + 2..n {
                v.push(vec![a, b]);
            }
        }
        v
    };
    rng.shuffle(&mut options);
    for opt in options {
        if opt.iter().any(|&c| blocked & bit(r * n + c) != 0 || col[c] as usize >= k) {
            continue;
        }
        // Les colonnes doivent pouvoir se remplir : il reste n - r - 1 lignes.
        for &c in &opt {
            col[c] += 1;
        }
        let rows_left = (n - r - 1) as u32;
        let feasible = col.iter().all(|&x| (k as u32 - x as u32) <= rows_left);
        if feasible {
            let row_bits = opt.iter().fold(0, |b, &c| b | bit(r * n + c));
            if let Some(s) = place_row(n, k, knight, r + 1, stars | row_bits, row_bits, col, rng, tries) {
                return Some(s);
            }
        }
        for &c in &opt {
            col[c] -= 1;
        }
    }
    None
}

/// Les quatre voisines orthogonales.
fn ortho(n: usize, i: usize) -> Bits {
    let (r, c) = (i / n, i % n);
    let mut b = 0;
    if r > 0 {
        b |= bit(i - n);
    }
    if r + 1 < n {
        b |= bit(i + n);
    }
    if c > 0 {
        b |= bit(i - 1);
    }
    if c + 1 < n {
        b |= bit(i + 1);
    }
    b
}

/// Vrai si les cases de `m` forment un seul bloc (par les côtés).
pub fn connected(n: usize, m: Bits) -> bool {
    if m == 0 {
        return false;
    }
    let start = m.trailing_zeros() as usize;
    let mut seen = bit(start);
    let mut frontier = bit(start);
    while frontier != 0 {
        let mut next = 0;
        for i in cells(frontier) {
            next |= ortho(n, i);
        }
        next &= m & !seen;
        seen |= next;
        frontier = next;
    }
    seen == m
}

/// Fait pousser une région autour de chaque pièce (`k == 1`) jusqu'à remplir la grille.
/// `spread` règle les tailles : 0 → régions de tailles proches, 1 → très inégales.
pub fn grow_regions(n: usize, solution: Bits, spread: f32, rng: &mut Rng) -> Vec<u8> {
    let seeds: Vec<usize> = cells(solution).collect();
    let mut reg = vec![u8::MAX; n * n];
    let mut masks: Vec<Bits> = vec![0; seeds.len()];
    for (g, &s) in seeds.iter().enumerate() {
        reg[s] = g as u8;
        masks[g] = bit(s);
    }
    // Un appétit par région : les grosses mangent plus souvent.
    let appetite: Vec<f32> = (0..seeds.len()).map(|_| 1.0 + spread * 6.0 * rng.f32() * rng.f32()).collect();
    let mut free = (n * n - seeds.len()) as i32;
    while free > 0 {
        // Régions qui peuvent encore grandir.
        let mut total = 0.0;
        let mut growable = Vec::new();
        for (g, &m) in masks.iter().enumerate() {
            let mut front = 0;
            for i in cells(m) {
                front |= ortho(n, i);
            }
            let front = front & !masks.iter().fold(0, |a, &b| a | b);
            if front != 0 {
                total += appetite[g];
                growable.push((g, front));
            }
        }
        let mut x = rng.f32() * total;
        let mut pick = growable[0];
        for &(g, f) in &growable {
            x -= appetite[g];
            if x <= 0.0 {
                pick = (g, f);
                break;
            }
        }
        let (g, front) = pick;
        let options: Vec<usize> = cells(front).collect();
        let i = *rng.pick(&options);
        reg[i] = g as u8;
        masks[g] |= bit(i);
        free -= 1;
    }
    reg
}

/// Les cases qu'on peut céder à une région voisine sans casser la région d'origine ni toucher la
/// solution : (case, nouvelle région).
fn movable(g: &Geom, solution: Bits, reg: &[u8]) -> Vec<(usize, u8)> {
    let n = g.n;
    let mut out = Vec::new();
    for i in 0..n * n {
        if solution & bit(i) != 0 {
            continue;
        }
        let from = reg[i];
        let rest = g.regions[from as usize] & !bit(i);
        if !connected(n, rest) {
            continue;
        }
        let mut seen = 0u32;
        for j in cells(ortho(n, i)) {
            let to = reg[j];
            if to != from && seen & (1 << to) == 0 {
                seen |= 1 << to;
                out.push((i, to));
            }
        }
    }
    out
}

/// Retouche les frontières jusqu'à ce que `solution` soit la seule solution. Rend `None` si l'on n'y
/// arrive pas en `budget` retouches.
pub fn make_unique(n: usize, k: usize, solution: Bits, reg: &mut Vec<u8>, rng: &mut Rng, budget: usize) -> bool {
    make_unique_rules(n, k, false, solution, reg, rng, budget)
}

/// [`make_unique`] avec la variante cavalier.
pub fn make_unique_rules(n: usize, k: usize, knight: bool, solution: Bits, reg: &mut Vec<u8>, rng: &mut Rng, budget: usize) -> bool {
    for _ in 0..budget {
        let g = Geom::with_rules(n, k as u32, knight, reg);
        let sols = exact::solutions(&g, 0, 2);
        let alt = match sols.iter().find(|&&s| s != solution) {
            None => return sols.len() == 1 && sols[0] == solution,
            Some(&a) => a,
        };
        // Céder une case de la solution parasite à une région voisine casse cette solution.
        let wrong: Bits = alt & !solution;
        let moves: Vec<(usize, u8)> = movable(&g, solution, reg).into_iter().filter(|&(i, _)| wrong & bit(i) != 0).collect();
        if moves.is_empty() {
            return false;
        }
        let (i, to) = *rng.pick(&moves);
        reg[i] = to;
    }
    false
}

/// Variante à deux pièces : un bloc autour de chaque pièce, puis les blocs voisins s'unissent deux à deux
/// (chaque région reçoit ainsi exactement deux pièces et reste d'un seul tenant).
pub fn grow_regions_k2(n: usize, solution: Bits, spread: f32, rng: &mut Rng) -> Option<Vec<u8>> {
    let blobs = grow_regions(n, solution, spread, rng);
    let m = count(solution) as usize;
    // Voisinage entre blocs.
    let mut adj = vec![0u64; m];
    for i in 0..n * n {
        for j in cells(ortho(n, i)) {
            let (a, b) = (blobs[i] as usize, blobs[j] as usize);
            if a != b {
                adj[a] |= 1 << b;
            }
        }
    }
    // Appariement glouton : d'abord le bloc qui a le moins de partenaires libres.
    let mut mate = vec![usize::MAX; m];
    let mut free: u64 = if m == 64 { !0 } else { (1u64 << m) - 1 };
    while free != 0 {
        let mut best = usize::MAX;
        let mut best_deg = u32::MAX;
        for a in 0..m {
            if free & (1 << a) != 0 {
                let d = (adj[a] & free).count_ones();
                if d < best_deg || (d == best_deg && rng.chance(0.5)) {
                    best = a;
                    best_deg = d;
                }
            }
        }
        if best_deg == 0 {
            return None;
        }
        let options: Vec<usize> = (0..m).filter(|&b| adj[best] & free & (1 << b) != 0).collect();
        let b = *rng.pick(&options);
        mate[best] = b;
        mate[b] = best;
        free &= !(1 << best) & !(1 << b);
    }
    // Numéroter les régions.
    let mut id = vec![u8::MAX; m];
    let mut next = 0u8;
    for a in 0..m {
        if id[a] == u8::MAX {
            id[a] = next;
            id[mate[a]] = next;
            next += 1;
        }
    }
    Some(blobs.iter().map(|&b| id[b as usize]).collect())
}

/// Une grille à solution unique, résoluble par le solveur humain jusqu'à `max`.
pub fn generate(n: usize, k: usize, spread: f32, max: Tech, rng: &mut Rng) -> (Puzzle, Grade) {
    generate_rules(n, k, false, spread, max, rng)
}

/// [`generate`] avec la variante cavalier (« Piquants longs ») si `knight`.
pub fn generate_rules(n: usize, k: usize, knight: bool, spread: f32, max: Tech, rng: &mut Rng) -> (Puzzle, Grade) {
    assert!(k == 1 || k == 2);
    assert!(!(knight && k == 2), "pas de cumul des variantes");
    assert!(!knight || n >= 7, "aucun placement « Piquants longs » sous 7×7");
    loop {
        let sol = random_solution_rules(n, k, knight, rng);
        let mut reg = if k == 1 {
            grow_regions(n, sol, spread, rng)
        } else {
            match grow_regions_k2(n, sol, spread, rng) {
                Some(r) => r,
                None => continue,
            }
        };
        if !make_unique_rules(n, k, knight, sol, &mut reg, rng, 60) {
            continue;
        }
        let g = Geom::with_rules(n, k as u32, knight, &reg);
        let gr = human::grade(&g, max);
        if gr.solved {
            return (Puzzle::new(n, k as u32, &reg, sol).with_knight(knight), gr);
        }
    }
}

/// Durcit une grille : des retouches de frontières qui gardent l'unicité et la résolubilité (jusqu'à
/// `max`), acceptées si le score monte, jusqu'à `score_cap`.
pub fn harden(p: &Puzzle, max: Tech, score_cap: u32, iters: usize, rng: &mut Rng) -> (Puzzle, Grade) {
    let n = p.n as usize;
    let k = p.k as usize;
    let kn = p.knight;
    let sol = p.solution_bits();
    let mut reg = p.region_ids();
    let mut best = human::grade(&Geom::with_rules(n, k as u32, kn, &reg), max);
    for _ in 0..iters {
        if best.score >= score_cap {
            break;
        }
        let g = Geom::with_rules(n, k as u32, kn, &reg);
        let moves = movable(&g, sol, &reg);
        if moves.is_empty() {
            break;
        }
        let (i, to) = *rng.pick(&moves);
        let old = reg[i];
        reg[i] = to;
        let g2 = Geom::with_rules(n, k as u32, kn, &reg);
        let ok = exact::count_solutions(&g2, 2) == 1;
        let gr = if ok { human::grade(&g2, max) } else { Grade::default() };
        if ok && gr.solved && gr.score > best.score {
            best = gr;
        } else {
            reg[i] = old;
        }
    }
    (Puzzle::new(n, k as u32, &reg, sol).with_knight(kn), best)
}

/// Vérifie une grille : régions connexes, une solution unique égale à celle annoncée.
pub fn check(p: &Puzzle) -> bool {
    let g = p.geom();
    let n = g.n;
    if g.regions.iter().any(|&m| !connected(n, m)) {
        return false;
    }
    if g.regions.iter().any(|&m| count(m & p.solution_bits()) != g.k) {
        return false;
    }
    let sols = exact::solutions(&g, 0, 2);
    sols.len() == 1 && sols[0] == p.solution_bits()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_generation_is_pinned() {
        let mut text = String::new();
        for (n, k, seed) in [(8usize, 1usize, 21u64), (9, 2, 22)] {
            let mut rng = Rng::new(seed);
            let (p, gr) = generate(n, k, 0.5, Tech::Contradiction, &mut rng);
            text.push_str(&format!("{}|{:?}|{};", p.regions, p.solution, gr.score));
        }
        let h = text.bytes().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
        println!("empreinte du générateur : {h:#x}");
        // Une génération à graine fixe donne toujours la même grille (la v0.1.1 comprise).
        assert_eq!(h, GEN_PIN);
    }

    /// Empreinte prise avec le code de la v0.1.1 : le chemin sans variante n'a pas bougé.
    const GEN_PIN: u64 = 0x61ae47140d1c6505;

    #[test]
    fn solutions_are_valid() {
        let mut rng = Rng::new(7);
        for n in 5..=11 {
            let s = random_solution(n, 1, &mut rng);
            assert_eq!(count(s), n as u32);
            let reg: Vec<u8> = (0..n * n).map(|i| (i / n) as u8).collect();
            let g = Geom::new(n, 1, &reg);
            for i in cells(s) {
                assert_eq!(g.nbr[i] & s, 0);
            }
        }
    }

    #[test]
    fn generates_unique_grids() {
        let mut rng = Rng::new(11);
        for n in [5, 6, 7, 8] {
            let (p, gr) = generate(n, 1, 0.5, Tech::Contradiction, &mut rng);
            assert!(check(&p), "grille {n}×{n} invalide");
            assert!(gr.solved);
        }
    }

    #[test]
    fn generates_two_piece_grids() {
        let mut rng = Rng::new(5);
        for n in [8, 9] {
            let (p, gr) = generate(n, 2, 0.4, Tech::Contradiction, &mut rng);
            assert!(check(&p), "grille 2★ {n}×{n} invalide");
            assert!(gr.solved);
            assert_eq!(p.solution.len(), 2 * n);
        }
    }

    #[test]
    fn generates_knight_grids() {
        let mut rng = Rng::new(9);
        for n in [9, 10] {
            let s = random_solution_rules(n, 1, true, &mut rng);
            let reg: Vec<u8> = (0..n * n).map(|i| (i / n) as u8).collect();
            assert!(Geom::with_rules(n, 1, true, &reg).is_solution(s), "solution cavalier {n}×{n}");
            let (p, gr) = generate_rules(n, 1, true, 0.5, Tech::Contradiction, &mut rng);
            assert!(p.knight);
            assert!(check(&p), "grille cavalier {n}×{n} invalide");
            assert!(gr.solved);
        }
    }
}
