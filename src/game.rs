//! Une partie en cours, sans rendu : les marques du joueur, les gestes, la vérification des pièces, les
//! erreurs, l'annulation, les croix automatiques et les indices.
//!
//! Gestes : toucher une case y met une croix, ou l'enlève ; toucher deux fois, vite, une case y tente une
//! pièce (vérifiée) ; glisser depuis une case vide pose des croix, glisser depuis une croix les efface. Une
//! pièce juste est acquise ; une pièce fausse est refusée, la case reste barrée en rouge et une erreur est
//! comptée. (Le double toucher : demande du propriétaire, 06/12/2026 ; avant, toucher une croix tentait la
//! pièce.)

use crate::human::{self, State, Step, Tech};
use crate::puzzle::{bit, cells, Bits, Geom, Puzzle, Unit};

/// Ce qu'a produit un toucher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    /// Une croix posée.
    Crossed,
    /// Une croix enlevée.
    Uncrossed,
    /// Une pièce juste posée.
    Placed,
    /// Une pièce juste posée, et la grille est finie.
    Won,
    /// Pièce refusée : erreur.
    Wrong,
    /// Rien à faire (pièce déjà là, case déjà refusée, partie finie).
    Nothing,
}

/// Un indice : soit une croix fautive à retirer, soit le prochain pas de raisonnement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hint {
    /// Ces croix sont sur des cases de la solution.
    BadCross(Bits),
    Step(Step),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Snap {
    stars: Bits,
    crosses: Bits,
    auto: Bits,
}

#[derive(Clone, Debug)]
pub struct Board {
    pub p: Puzzle,
    pub g: Geom,
    pub solution: Bits,
    /// Pièces posées (toutes justes).
    pub stars: Bits,
    /// Croix du joueur (et croix automatiques).
    pub crosses: Bits,
    /// Parmi les croix : celles posées automatiquement (dessinées plus discrètes).
    pub auto: Bits,
    /// Cases où une pièce a été refusée.
    pub wrong: Bits,
    pub auto_cross: bool,
    pub errors: u32,
    pub hints: u32,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    /// Croix posées pendant le glissé en cours (une seule entrée d'annulation par glissé).
    drag_open: bool,
    /// La case du dernier toucher simple, tant qu'aucun autre geste ne l'a suivi : un double toucher sur
    /// cette case défait d'abord ce premier toucher (son entrée d'annulation est la dernière de la pile).
    last_tap: Option<usize>,
}

impl Board {
    pub fn new(p: &Puzzle, auto_cross: bool) -> Board {
        let g = p.geom();
        Board {
            solution: p.solution_bits(),
            p: p.clone(),
            g,
            stars: 0,
            crosses: 0,
            auto: 0,
            wrong: 0,
            auto_cross,
            errors: 0,
            hints: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            drag_open: false,
            last_tap: None,
        }
    }

    pub fn n(&self) -> usize {
        self.g.n
    }

    pub fn won(&self) -> bool {
        self.stars == self.solution
    }

    fn snap(&self) -> Snap {
        Snap { stars: self.stars, crosses: self.crosses, auto: self.auto }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    fn restore(&mut self, s: Snap) {
        self.stars = s.stars;
        self.crosses = s.crosses;
        self.auto = s.auto;
    }

    /// Mémorise l'état avant un geste (qui efface ce qu'on pouvait refaire).
    fn remember(&mut self) {
        self.undo.push(self.snap());
        self.redo.clear();
    }

    /// Annule le dernier geste. Les erreurs et les cases refusées restent : elles sont payées.
    pub fn undo(&mut self) -> bool {
        self.drag_open = false;
        self.last_tap = None;
        match self.undo.pop() {
            Some(s) => {
                self.redo.push(self.snap());
                self.restore(s);
                true
            }
            None => false,
        }
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Refait le dernier geste annulé.
    pub fn redo(&mut self) -> bool {
        self.drag_open = false;
        self.last_tap = None;
        match self.redo.pop() {
            Some(s) => {
                self.undo.push(self.snap());
                self.restore(s);
                true
            }
            None => false,
        }
    }

    pub fn is_star(&self, i: usize) -> bool {
        self.stars & bit(i) != 0
    }

    pub fn is_cross(&self, i: usize) -> bool {
        self.crosses & bit(i) != 0
    }

    pub fn is_wrong(&self, i: usize) -> bool {
        self.wrong & bit(i) != 0
    }

    /// Ce qu'exclut d'office une pièce en `i` (voisines, et contraintes complètes).
    fn excluded_by(&self, i: usize) -> Bits {
        let mut x = self.g.nbr[i];
        for u in [Unit::Row(self.g.row_of(i) as u8), Unit::Col(self.g.col_of(i) as u8), Unit::Region(self.g.region_of[i])] {
            let m = self.g.mask(u);
            if (m & self.stars).count_ones() >= self.g.k {
                x |= m;
            }
        }
        x & !self.stars
    }

    /// Toucher une fois la case `i` : une croix y va, ou s'en va.
    pub fn tap(&mut self, i: usize) -> Tap {
        self.drag_open = false;
        self.last_tap = None;
        if self.won() || self.is_star(i) || self.is_wrong(i) {
            return Tap::Nothing;
        }
        self.remember();
        self.last_tap = Some(i);
        if self.is_cross(i) {
            self.crosses &= !bit(i);
            self.auto &= !bit(i);
            Tap::Uncrossed
        } else {
            self.crosses |= bit(i);
            Tap::Crossed
        }
    }

    /// Toucher deux fois, vite, la case `i` : on y tente une pièce. Le premier toucher a déjà été joué par
    /// [`Board::tap`] ; s'il portait sur cette case et que rien ne l'a suivi, il est d'abord défait, sans
    /// trace : le double toucher ne fait qu'un geste (une seule entrée d'annulation, la case retrouve sa
    /// croix d'avant). Sinon, la pièce est tentée sur la grille telle qu'elle est.
    pub fn double_tap(&mut self, i: usize) -> Tap {
        self.drag_open = false;
        if self.last_tap.take() == Some(i) {
            if let Some(s) = self.undo.pop() {
                self.restore(s);
            }
        }
        if self.won() || self.is_star(i) || self.is_wrong(i) {
            return Tap::Nothing;
        }
        if self.solution & bit(i) == 0 {
            self.errors += 1;
            self.wrong |= bit(i);
            self.auto &= !bit(i);
            return Tap::Wrong;
        }
        self.remember();
        self.crosses &= !bit(i);
        self.auto &= !bit(i);
        self.stars |= bit(i);
        if self.auto_cross {
            let x = self.excluded_by(i) & !self.crosses;
            self.crosses |= x;
            self.auto |= x;
        }
        if self.won() {
            Tap::Won
        } else {
            Tap::Placed
        }
    }

    /// Glissé : `erase` vrai si le glissé a commencé sur une croix. Rend vrai si la case a changé.
    pub fn paint(&mut self, i: usize, erase: bool) -> bool {
        self.last_tap = None;
        if self.won() || self.is_star(i) || self.is_wrong(i) {
            return false;
        }
        let has = self.is_cross(i);
        if has != erase {
            return false;
        }
        if !self.drag_open {
            self.remember();
            self.drag_open = true;
        }
        if erase {
            self.crosses &= !bit(i);
            self.auto &= !bit(i);
        } else {
            self.crosses |= bit(i);
        }
        true
    }

    /// Fin d'un glissé.
    pub fn end_drag(&mut self) {
        self.drag_open = false;
        self.last_tap = None;
    }

    /// Recommencer la grille (les erreurs déjà faites restent comptées par l'appelant s'il le veut).
    pub fn clear(&mut self) {
        self.last_tap = None;
        self.remember();
        self.stars = 0;
        self.crosses = 0;
        self.auto = 0;
    }

    /// Les cases qu'excluent d'office les pièces posées (voisines, contraintes complètes), qu'elles soient
    /// barrées ou non.
    pub fn implied(&self) -> Bits {
        let mut x = 0;
        for i in cells(self.stars) {
            x |= self.excluded_by(i);
        }
        x & !self.stars
    }

    /// L'indice du moment (ne le compte pas : voir [`Board::take_hint`]). Il part de ce que le joueur sait,
    /// plus ce qu'excluent d'office ses pièces : un indice est toujours une vraie déduction, jamais
    /// « les voisines sont exclues ».
    pub fn hint(&self) -> Option<Hint> {
        let bad = self.crosses & self.solution;
        if bad != 0 {
            return Some(Hint::BadCross(bad));
        }
        let st = State { stars: self.stars, crosses: self.crosses | self.wrong | self.implied() };
        human::next_step(&self.g, &st, Tech::Contradiction).map(Hint::Step)
    }

    /// Prend un indice : il est compté.
    pub fn take_hint(&mut self) -> Option<Hint> {
        let h = self.hint();
        if h.is_some() {
            self.hints += 1;
        }
        h
    }

    /// Les cases en conflit visible (deux pièces sur une même ligne, colonne, région, ou voisines) :
    /// impossible avec des pièces vérifiées, gardé pour les variantes et par prudence.
    pub fn conflicts(&self) -> Bits {
        let mut out = 0;
        for i in cells(self.stars) {
            if self.g.nbr[i] & self.stars != 0 {
                out |= bit(i);
            }
        }
        out
    }

    /// Nombre de pièces encore à poser.
    pub fn remaining(&self) -> u32 {
        self.solution.count_ones() - self.stars.count_ones()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{load, Skill};

    fn first() -> Puzzle {
        load(Skill::Easy).first().expect("campagne Facile vide").p.clone()
    }

    #[test]
    fn tap_cycle_and_errors() {
        let p = first();
        let mut b = Board::new(&p, false);
        let sol: Vec<usize> = cells(b.solution).collect();
        let not_sol = (0..b.n() * b.n()).find(|i| b.solution & bit(*i) == 0).unwrap();
        // Un toucher met une croix, le suivant l'enlève.
        assert_eq!(b.tap(not_sol), Tap::Crossed);
        assert_eq!(b.tap(not_sol), Tap::Uncrossed);
        assert!(!b.is_cross(not_sol));
        // Deux touchers vite : la pièce est tentée, et refusée.
        assert_eq!(b.tap(not_sol), Tap::Crossed);
        assert_eq!(b.double_tap(not_sol), Tap::Wrong);
        assert_eq!(b.errors, 1);
        assert_eq!(b.tap(not_sol), Tap::Nothing);
        assert_eq!(b.double_tap(not_sol), Tap::Nothing);
        for (k, &i) in sol.iter().enumerate() {
            assert_eq!(b.tap(i), Tap::Crossed);
            let r = b.double_tap(i);
            if k + 1 == sol.len() {
                assert_eq!(r, Tap::Won);
            } else {
                assert_eq!(r, Tap::Placed);
            }
        }
        assert!(b.won());
        assert_eq!(b.errors, 1);
        assert_eq!(b.tap(sol[0]), Tap::Nothing);
    }

    /// Le double toucher ne fait qu'un geste : une entrée d'annulation, et Annuler rend la case comme
    /// avant le premier toucher (vide, ou barrée d'une croix plus ancienne).
    #[test]
    fn double_tap_is_one_gesture() {
        let p = first();
        let mut b = Board::new(&p, false);
        let mut sol = cells(b.solution);
        let (a, c) = (sol.next().unwrap(), sol.next().unwrap());
        // Une case vide.
        assert_eq!(b.tap(a), Tap::Crossed);
        assert_eq!(b.double_tap(a), Tap::Placed);
        assert_eq!(b.undo.len(), 1);
        assert!(b.undo());
        assert_eq!((b.stars, b.crosses), (0, 0));
        assert!(b.redo());
        assert!(b.is_star(a));
        // Une croix ancienne : le premier toucher l'enlève, le second la remet et tente la pièce.
        assert_eq!(b.tap(c), Tap::Crossed);
        b.tap(a);
        assert_eq!(b.tap(c), Tap::Uncrossed);
        assert_eq!(b.double_tap(c), Tap::Placed);
        assert!(b.undo());
        assert!(b.is_cross(c) && !b.is_star(c));
    }

    /// Une pièce refusée n'ajoute pas d'entrée d'annulation, même après le premier toucher défait.
    #[test]
    fn wrong_double_tap_leaves_no_phantom_undo() {
        let p = first();
        let mut b = Board::new(&p, false);
        let mut not_sol = (0..b.n() * b.n()).filter(|i| b.solution & bit(*i) == 0);
        let (x, y) = (not_sol.next().unwrap(), not_sol.next().unwrap());
        b.tap(y);
        let depth = b.undo.len();
        // Une case vide…
        b.tap(x);
        assert_eq!(b.double_tap(x), Tap::Wrong);
        assert_eq!(b.undo.len(), depth);
        assert!(b.is_wrong(x) && !b.is_cross(x));
        // … et une croix ancienne, qui reste.
        b.tap(y);
        assert_eq!(b.double_tap(y), Tap::Wrong);
        assert_eq!(b.undo.len(), depth);
        assert!(b.is_wrong(y) && b.is_cross(y));
        assert_eq!(b.errors, 2);
    }

    /// Le premier toucher n'est défait que s'il portait sur la même case et que rien ne l'a suivi.
    #[test]
    fn double_tap_never_undoes_another_gesture() {
        let p = first();
        let mut b = Board::new(&p, false);
        let not_sol = (0..b.n() * b.n()).find(|i| b.solution & bit(*i) == 0).unwrap();
        let s = cells(b.solution).next().unwrap();
        // Un toucher ailleurs : la pièce est tentée sur la grille telle qu'elle est.
        b.tap(not_sol);
        assert_eq!(b.double_tap(s), Tap::Placed);
        assert!(b.is_cross(not_sol));
        // Annuler entre les deux touchers : rien d'autre n'est défait.
        let mut b = Board::new(&p, false);
        b.tap(not_sol);
        b.tap(s);
        assert!(b.undo());
        assert_eq!(b.double_tap(s), Tap::Placed);
        assert!(b.is_cross(not_sol));
        // Un glissé entre les deux.
        let mut b = Board::new(&p, false);
        b.tap(s);
        assert!(b.paint(not_sol, false));
        b.end_drag();
        assert_eq!(b.double_tap(s), Tap::Placed);
        assert!(b.is_cross(not_sol));
    }

    /// Sur une pièce, une case refusée ou une grille finie, ni un toucher ni deux ne changent rien.
    #[test]
    fn taps_on_settled_cells_change_nothing() {
        let p = first();
        let mut b = Board::new(&p, false);
        let s = cells(b.solution).next().unwrap();
        let not_sol = (0..b.n() * b.n()).find(|i| b.solution & bit(*i) == 0).unwrap();
        b.double_tap(s);
        b.double_tap(not_sol);
        let before = (b.stars, b.crosses, b.wrong, b.errors, b.undo.len(), b.redo.len());
        for i in [s, not_sol] {
            assert_eq!(b.tap(i), Tap::Nothing);
            assert_eq!(b.double_tap(i), Tap::Nothing);
        }
        assert_eq!((b.stars, b.crosses, b.wrong, b.errors, b.undo.len(), b.redo.len()), before);
        for i in cells(b.solution) {
            b.double_tap(i);
        }
        assert!(b.won());
        let free = (0..b.n() * b.n()).find(|&i| !b.is_star(i) && !b.is_wrong(i)).unwrap();
        assert_eq!(b.tap(free), Tap::Nothing);
        assert_eq!(b.double_tap(free), Tap::Nothing);
    }

    /// Une croix automatique enlevée d'un toucher revient avec Annuler, toujours automatique.
    #[test]
    fn auto_cross_tap_and_undo() {
        let p = first();
        let mut b = Board::new(&p, true);
        let s = cells(b.solution).next().unwrap();
        assert_eq!(b.double_tap(s), Tap::Placed);
        let a = cells(b.auto).next().expect("croix automatique");
        assert_eq!(b.tap(a), Tap::Uncrossed);
        assert!(!b.is_cross(a) && b.auto & bit(a) == 0);
        assert!(b.undo());
        assert!(b.is_cross(a) && b.auto & bit(a) != 0);
        // Deux touchers vite sur elle : refusée, la croix rouge reste.
        b.tap(a);
        assert_eq!(b.double_tap(a), Tap::Wrong);
        assert!(b.is_cross(a) && b.is_wrong(a));
    }

    #[test]
    fn drag_and_undo() {
        let p = first();
        let mut b = Board::new(&p, false);
        assert!(b.paint(0, false));
        assert!(b.paint(1, false));
        b.end_drag();
        assert_eq!(b.crosses, bit(0) | bit(1));
        assert!(b.paint(1, true));
        b.end_drag();
        assert_eq!(b.crosses, bit(0));
        assert!(b.undo());
        assert_eq!(b.crosses, bit(0) | bit(1));
        assert!(b.undo());
        assert_eq!(b.crosses, 0);
        assert!(b.redo());
        assert_eq!(b.crosses, bit(0) | bit(1));
        b.tap(5);
        assert!(!b.can_redo());
    }

    #[test]
    fn hints_walk_to_the_end() {
        let p = first();
        let mut b = Board::new(&p, true);
        let mut guard = 0;
        while !b.won() && guard < 200 {
            guard += 1;
            match b.take_hint().expect("indice") {
                Hint::BadCross(x) => b.crosses &= !x,
                Hint::Step(s) => {
                    for i in cells(s.crosses) {
                        if !b.is_cross(i) {
                            b.tap(i);
                        }
                    }
                    for i in cells(s.stars) {
                        b.double_tap(i);
                    }
                }
            }
        }
        assert!(b.won());
        assert_eq!(b.errors, 0);
    }

    /// Croix automatiques coupées : après une pièce, l'indice n'est jamais une évidence (voisines,
    /// contrainte complète), et on peut finir la grille par les indices.
    #[test]
    fn hints_skip_the_obvious_without_auto_crosses() {
        for skill in [Skill::Easy, Skill::Medium, Skill::Hard] {
            let p = load(skill)[10].p.clone();
            let mut b = Board::new(&p, false);
            let mut guard = 0;
            while !b.won() && guard < 300 {
                guard += 1;
                match b.take_hint().expect("indice") {
                    Hint::BadCross(x) => b.crosses &= !x,
                    Hint::Step(s) => {
                        assert!(!matches!(s.tech, Tech::Neighbors | Tech::Complete), "{skill:?} : indice évident {:?}", s.tech);
                        for i in cells(s.crosses) {
                            if !b.is_cross(i) {
                                b.tap(i);
                            }
                        }
                        for i in cells(s.stars) {
                            b.double_tap(i);
                        }
                    }
                }
            }
            assert!(b.won(), "{skill:?}");
            assert_eq!(b.errors, 0);
        }
    }

    #[test]
    fn bad_cross_is_reported() {
        let p = first();
        let mut b = Board::new(&p, false);
        let s = cells(b.solution).next().unwrap();
        b.tap(s);
        assert_eq!(b.hint(), Some(Hint::BadCross(bit(s))));
    }
}
