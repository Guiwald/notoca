//! Une partie en cours, sans rendu : les marques du joueur, les gestes, la vérification des pièces, les
//! erreurs, l'annulation, les croix automatiques et les indices.
//!
//! Gestes : toucher une case vide y met une croix ; toucher une croix y pose une pièce (vérifiée) ;
//! glisser depuis une case vide pose des croix, glisser depuis une croix les efface. Une pièce juste est
//! acquise ; une pièce fausse est refusée, la case reste barrée en rouge et une erreur est comptée.

use crate::human::{self, State, Step, Tech};
use crate::puzzle::{bit, cells, Bits, Geom, Puzzle, Unit};

/// Ce qu'a produit un toucher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    /// Une croix posée.
    Crossed,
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

    /// Toucher la case `i`.
    pub fn tap(&mut self, i: usize) -> Tap {
        self.drag_open = false;
        if self.won() || self.is_star(i) || self.is_wrong(i) {
            return Tap::Nothing;
        }
        if !self.is_cross(i) {
            self.remember();
            self.crosses |= bit(i);
            return Tap::Crossed;
        }
        // Une croix touchée : on tente une pièce.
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
    }

    /// Recommencer la grille (les erreurs déjà faites restent comptées par l'appelant s'il le veut).
    pub fn clear(&mut self) {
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
        assert_eq!(b.tap(not_sol), Tap::Crossed);
        assert_eq!(b.tap(not_sol), Tap::Wrong);
        assert_eq!(b.errors, 1);
        assert_eq!(b.tap(not_sol), Tap::Nothing);
        for (k, &i) in sol.iter().enumerate() {
            assert_eq!(b.tap(i), Tap::Crossed);
            let r = b.tap(i);
            if k + 1 == sol.len() {
                assert_eq!(r, Tap::Won);
            } else {
                assert_eq!(r, Tap::Placed);
            }
        }
        assert!(b.won());
        assert_eq!(b.errors, 1);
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
                        if !b.is_cross(i) {
                            b.tap(i);
                        }
                        b.tap(i);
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
                            if !b.is_cross(i) {
                                b.tap(i);
                            }
                            b.tap(i);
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
