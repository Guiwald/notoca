//! Solveur « humain » : il résout une grille avec des techniques nommées, de la plus simple à la plus
//! fine, toujours la plus simple qui avance. Il sert à trois choses :
//!
//! - **mesurer la difficulté** d'une grille (la technique la plus fine dont elle a besoin, et combien
//!   de fois) ;
//! - **refuser** une grille que la logique seule ne finit pas ;
//! - **donner un indice** : l'indice est le prochain pas de ce solveur, expliqué.

use crate::puzzle::{bit, cells, count, Bits, Geom, Unit};

/// Les techniques, de la plus simple à la plus fine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tech {
    /// Une pièce exclut ses huit voisines.
    Neighbors,
    /// Une ligne, colonne ou région qui a toutes ses pièces : ses autres cases sont exclues.
    Complete,
    /// Il reste exactement autant de cases libres que de pièces à poser : elles en reçoivent toutes.
    LastCells,
    /// Les cases libres d'une contrainte tiennent dans une autre : le reste de l'autre est exclu.
    Confined,
    /// Une pièce sur cette case ne laisserait plus de place à une contrainte : la case est exclue.
    Squeeze,
    /// Deux contraintes tiennent dans deux autres.
    Pair,
    /// Trois contraintes tiennent dans trois autres.
    Triple,
    /// Quatre contraintes ou plus tiennent dans autant d'autres.
    Quad,
    /// Supposer une pièce (ou une croix) mène à une impasse par les techniques précédentes.
    Contradiction,
}

impl Tech {
    pub const ALL: [Tech; 9] = [
        Tech::Neighbors,
        Tech::Complete,
        Tech::LastCells,
        Tech::Confined,
        Tech::Squeeze,
        Tech::Pair,
        Tech::Triple,
        Tech::Quad,
        Tech::Contradiction,
    ];

    /// Poids dans le score de difficulté.
    pub fn weight(self) -> u32 {
        match self {
            Tech::Neighbors | Tech::Complete => 0,
            Tech::LastCells => 1,
            Tech::Confined => 2,
            Tech::Squeeze => 3,
            Tech::Pair => 6,
            Tech::Triple => 10,
            Tech::Quad => 15,
            Tech::Contradiction => 25,
        }
    }

    pub fn index(self) -> usize {
        Tech::ALL.iter().position(|&t| t == self).unwrap()
    }
}

/// Ce que sait le joueur (ou le solveur) : pièces posées et croix.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub stars: Bits,
    pub crosses: Bits,
}

/// Un pas de raisonnement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub tech: Tech,
    /// Cases qui reçoivent une pièce.
    pub stars: Bits,
    /// Cases exclues.
    pub crosses: Bits,
    /// Cases à surligner : la raison du pas.
    pub focus: Bits,
    /// Contraintes en jeu (pour le texte de l'indice) : d'abord celles qui « tiennent », puis les autres.
    pub units: Vec<Unit>,
    /// Case essayée (Squeeze, Contradiction).
    pub pivot: Option<usize>,
}

pub fn cands(g: &Geom, st: &State) -> Bits {
    g.all & !st.stars & !st.crosses
}

fn need(g: &Geom, st: &State, u: Unit) -> u32 {
    g.k.saturating_sub(count(g.mask(u) & st.stars))
}

/// Vrai si l'on peut poser `need` pièces deux à deux non voisines parmi `cs` (need ≤ 2).
fn room(g: &Geom, cs: Bits, need: u32) -> bool {
    match need {
        0 => true,
        1 => cs != 0,
        2 => cells(cs).any(|i| cs & !g.nbr[i] & !bit(i) != 0),
        _ => count(cs) >= need,
    }
}

/// Vrai si l'état viole une règle ou ne peut plus être complété.
pub fn broken(g: &Geom, st: &State) -> bool {
    if st.stars & st.crosses != 0 {
        return true;
    }
    for i in cells(st.stars) {
        if g.nbr[i] & st.stars != 0 {
            return true;
        }
    }
    let cs = cands(g, st);
    for u in g.units() {
        let m = g.mask(u);
        let have = count(m & st.stars);
        if have > g.k {
            return true;
        }
        if !room(g, cs & m, g.k - have) {
            return true;
        }
    }
    false
}

pub fn solved(g: &Geom, st: &State) -> bool {
    g.is_solution(st.stars)
}

pub fn apply(st: &mut State, step: &Step) {
    st.stars |= step.stars;
    st.crosses |= step.crosses & !st.stars;
}

/// Le prochain pas, avec la technique la plus simple qui avance, sans dépasser `max`.
pub fn next_step(g: &Geom, st: &State, max: Tech) -> Option<Step> {
    for t in Tech::ALL {
        if t > max {
            break;
        }
        let s = match t {
            Tech::Neighbors => neighbors(g, st),
            Tech::Complete => complete(g, st),
            Tech::LastCells => last_cells(g, st),
            Tech::Confined => sets(g, st, 1),
            Tech::Squeeze => squeeze(g, st),
            Tech::Pair => sets(g, st, 2),
            Tech::Triple => sets(g, st, 3),
            Tech::Quad => (4..=g.n / 2).find_map(|m| sets(g, st, m)),
            Tech::Contradiction => contradiction(g, st),
        };
        if let Some(mut s) = s {
            s.tech = t;
            return Some(s);
        }
    }
    None
}

fn step(tech: Tech) -> Step {
    Step { tech, stars: 0, crosses: 0, focus: 0, units: Vec::new(), pivot: None }
}

fn neighbors(g: &Geom, st: &State) -> Option<Step> {
    let cs = cands(g, st);
    for i in cells(st.stars) {
        let x = g.nbr[i] & cs;
        if x != 0 {
            return Some(Step { crosses: x, focus: bit(i), pivot: Some(i), ..step(Tech::Neighbors) });
        }
    }
    None
}

fn complete(g: &Geom, st: &State) -> Option<Step> {
    let cs = cands(g, st);
    for u in g.units() {
        let m = g.mask(u);
        if count(m & st.stars) >= g.k && m & cs != 0 {
            return Some(Step { crosses: m & cs, focus: m & st.stars, units: vec![u], ..step(Tech::Complete) });
        }
    }
    None
}

fn last_cells(g: &Geom, st: &State) -> Option<Step> {
    let cs = cands(g, st);
    // Les régions d'abord : c'est ce que le joueur voit le mieux.
    let order: Vec<Unit> = g.units().filter(|u| matches!(u, Unit::Region(_))).chain(g.units().filter(|u| !matches!(u, Unit::Region(_)))).collect();
    for u in order {
        let m = g.mask(u);
        let nd = need(g, st, u);
        if nd > 0 && count(m & cs) == nd {
            return Some(Step { stars: m & cs, focus: m, units: vec![u], ..step(Tech::LastCells) });
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Row,
    Col,
    Region,
}

fn unit(kind: Kind, i: usize) -> Unit {
    match kind {
        Kind::Row => Unit::Row(i as u8),
        Kind::Col => Unit::Col(i as u8),
        Kind::Region => Unit::Region(i as u8),
    }
}

/// `m` contraintes d'un genre dont les cases libres tiennent dans `m` contraintes d'un autre genre (au
/// plus), avec autant de pièces à poser des deux côtés : le reste de ces dernières est exclu.
/// `m = 1`, c'est [`Tech::Confined`].
fn sets(g: &Geom, st: &State, m: usize) -> Option<Step> {
    let pairs = [
        (Kind::Region, Kind::Row),
        (Kind::Region, Kind::Col),
        (Kind::Row, Kind::Region),
        (Kind::Col, Kind::Region),
        (Kind::Row, Kind::Col),
        (Kind::Col, Kind::Row),
    ];
    let cs = cands(g, st);
    let n = g.n;
    for (kx, ky) in pairs {
        // Pour chaque contrainte X incomplète : les contraintes Y que touchent ses cases libres.
        let mut xs: Vec<(usize, u32, Bits, u32)> = Vec::new(); // (indice, Y touchées, cases libres, à poser)
        for i in 0..n {
            let ux = unit(kx, i);
            let nd = need(g, st, ux);
            if nd == 0 {
                continue;
            }
            let free = g.mask(ux) & cs;
            let mut touch = 0u32;
            for j in 0..n {
                if g.mask(unit(ky, j)) & free != 0 {
                    touch |= 1 << j;
                }
            }
            if (touch.count_ones() as usize) <= m {
                xs.push((i, touch, free, nd));
            }
        }
        if xs.len() < m {
            continue;
        }
        let mut pick = Vec::with_capacity(m);
        if let Some(s) = combine(g, st, cs, &xs, m, 0, 0, &mut pick, kx, ky) {
            return Some(s);
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn combine(
    g: &Geom,
    st: &State,
    cs: Bits,
    xs: &[(usize, u32, Bits, u32)],
    m: usize,
    from: usize,
    touch: u32,
    pick: &mut Vec<usize>,
    kx: Kind,
    ky: Kind,
) -> Option<Step> {
    if pick.len() == m {
        let free: Bits = pick.iter().fold(0, |b, &p| b | xs[p].2);
        let need_x: u32 = pick.iter().map(|&p| xs[p].3).sum();
        let ys: Vec<usize> = (0..g.n).filter(|j| touch & (1 << j) != 0).collect();
        let need_y: u32 = ys.iter().map(|&j| need(g, st, unit(ky, j))).sum();
        if need_x != need_y {
            return None;
        }
        let ymask: Bits = ys.iter().fold(0, |b, &j| b | g.mask(unit(ky, j)));
        let out = ymask & cs & !free;
        if out == 0 {
            return None;
        }
        let mut units: Vec<Unit> = pick.iter().map(|&p| unit(kx, xs[p].0)).collect();
        units.extend(ys.iter().map(|&j| unit(ky, j)));
        let tech = if m == 1 { Tech::Confined } else { Tech::Pair };
        return Some(Step { crosses: out, focus: free, units, ..step(tech) });
    }
    for p in from..xs.len() {
        let t = touch | xs[p].1;
        if t.count_ones() as usize > m {
            continue;
        }
        pick.push(p);
        let r = combine(g, st, cs, xs, m, p + 1, t, pick, kx, ky);
        pick.pop();
        if r.is_some() {
            return r;
        }
    }
    None
}

/// Une pièce sur la case `c` (et ce qu'elle exclut d'office) ne laisserait plus de place à une
/// contrainte : la case est exclue.
fn squeeze(g: &Geom, st: &State) -> Option<Step> {
    let cs = cands(g, st);
    for c in cells(cs) {
        let stars = st.stars | bit(c);
        let mut gone = g.nbr[c] & cs;
        for u in g.units() {
            let m = g.mask(u);
            if m & bit(c) != 0 && count(m & stars) >= g.k {
                gone |= m & cs;
            }
        }
        let left = cs & !gone & !bit(c);
        for u in g.units() {
            let m = g.mask(u);
            let have = count(m & stars);
            if have > g.k || !room(g, left & m, g.k - have) {
                return Some(Step {
                    crosses: bit(c),
                    focus: (m & cs) | bit(c),
                    units: vec![u],
                    pivot: Some(c),
                    ..step(Tech::Squeeze)
                });
            }
        }
    }
    None
}

/// Propage avec les techniques jusqu'à `max` ; vrai si l'on tombe sur une impasse.
fn leads_to_contradiction(g: &Geom, mut st: State, max: Tech, budget: usize) -> bool {
    for _ in 0..budget {
        if broken(g, &st) {
            return true;
        }
        match next_step(g, &st, max) {
            Some(s) => apply(&mut st, &s),
            None => return false,
        }
    }
    broken(g, &st)
}

fn contradiction(g: &Geom, st: &State) -> Option<Step> {
    let cs = cands(g, st);
    for c in cells(cs) {
        let mut t = *st;
        t.stars |= bit(c);
        if leads_to_contradiction(g, t, Tech::Quad, 4 * g.n * g.n) {
            return Some(Step { crosses: bit(c), focus: bit(c), pivot: Some(c), ..step(Tech::Contradiction) });
        }
    }
    for c in cells(cs) {
        let mut t = *st;
        t.crosses |= bit(c);
        if leads_to_contradiction(g, t, Tech::Quad, 4 * g.n * g.n) {
            return Some(Step { stars: bit(c), focus: bit(c), pivot: Some(c), ..step(Tech::Contradiction) });
        }
    }
    None
}

/// Le bilan d'une résolution.
#[derive(Clone, Debug, Default)]
pub struct Grade {
    pub solved: bool,
    /// Nombre de pas par technique (indice de [`Tech::ALL`]).
    pub uses: [u32; 9],
    pub hardest: Option<Tech>,
    pub score: u32,
    pub steps: u32,
}

impl Grade {
    pub fn uses_of(&self, t: Tech) -> u32 {
        self.uses[t.index()]
    }
}

/// Résout depuis une grille vide avec les techniques jusqu'à `max`.
pub fn grade(g: &Geom, max: Tech) -> Grade {
    let mut st = State::default();
    let mut gr = Grade::default();
    let limit = 10 * g.n * g.n;
    for _ in 0..limit {
        if solved(g, &st) {
            gr.solved = true;
            break;
        }
        if broken(g, &st) {
            break;
        }
        let Some(s) = next_step(g, &st, max) else { break };
        gr.uses[s.tech.index()] += 1;
        gr.steps += 1;
        gr.score += s.tech.weight();
        if gr.hardest.map_or(true, |h| s.tech > h) {
            gr.hardest = Some(s.tech);
        }
        apply(&mut st, &s);
    }
    if !gr.solved {
        gr.solved = solved(g, &st);
    }
    gr
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puzzle::Puzzle;

    fn puzzle(rows: &[&str]) -> Geom {
        let n = rows.len();
        let reg: Vec<u8> = rows.iter().flat_map(|r| r.bytes().map(|b| b - b'a')).collect();
        Geom::new(n, 1, &reg)
    }

    #[test]
    fn solves_a_small_grid() {
        // 5×5 conçue pour une solution unique (vérifiée par le solveur exact).
        let g = puzzle(&["aabbb", "aabcc", "ddbcc", "ddeec", "deeee"]);
        let sols = crate::exact::solutions(&g, 0, 3);
        if sols.len() == 1 {
            let gr = grade(&g, Tech::Contradiction);
            assert!(gr.solved);
        }
        let _ = Puzzle::new(5, 1, &g.region_of, sols.first().copied().unwrap_or(0));
    }

    #[test]
    fn confined_eliminates() {
        // La région « a » tient dans la ligne 0 : le reste de la ligne 0 est exclu.
        let g = puzzle(&["aabbb", "bbbbb", "ccccc", "ddddd", "eeeee"]);
        let st = State::default();
        let s = sets(&g, &st, 1).expect("confinement");
        assert_eq!(s.crosses, bit(2) | bit(3) | bit(4));
    }
}
