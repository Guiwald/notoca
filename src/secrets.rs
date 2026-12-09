//! Les modes secrets (`docs/idees/modes_secrets/verdict.md`) : des façons de jouer cachées, reconnues à la
//! victoire. Ce module est pur : il ne lit que les gestes du joueur (jamais la solution avant la victoire, ni
//! le Brouillon) et ne dessine rien.
//!
//! - **La Gamme** : sur une grille à une pièce d'au moins 8×8, les pièces posées dans l'ordre des lignes, de
//!   la première à la dernière.
//! - **Sans croix** : sur une grille à une pièce d'au moins 9×9, aucune croix laissée : chaque croix devient
//!   une pièce au geste suivant, sur la même case ; ni glissé qui change une case, ni Annuler, ni Refaire, ni
//!   Brouillon.
//!
//! Les deux demandent une victoire à la main : sans croix automatiques, sans erreur, sans indice. Tant que le
//! propriétaire n'a pas répondu aux questions du verdict (§7), ils ne s'ouvrent pas : le jeu les compte en
//! silence (le « mode ombre »).

use nanoserde::{DeJson, SerJson};

/// Un secret qu'une façon de jouer peut ouvrir.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Secret {
    Gamme,
    SansCroix,
}

impl Secret {
    pub const ALL: [Secret; 2] = [Secret::Gamme, Secret::SansCroix];

    /// Son identifiant dans la sauvegarde.
    pub fn id(self) -> &'static str {
        match self {
            Secret::Gamme => "secret:gamme",
            Secret::SansCroix => "secret:sans-croix",
        }
    }

    /// La plus petite grille qui compte.
    pub fn min_n(self) -> usize {
        match self {
            Secret::Gamme => 8,
            Secret::SansCroix => 9,
        }
    }
}

/// Ce qu'il faut garder des gestes d'une partie pour juger, à la victoire, de la façon de jouer. Quelques
/// octets, gardés avec la partie en cours (`Resume`).
#[derive(Clone, Debug, Default, PartialEq, SerJson, DeJson)]
#[nserde(default)]
pub struct Trace {
    /// La trace suit cette partie depuis son début (absente d'une vieille sauvegarde : rien ne se déclenche).
    pub live: bool,
    /// « Sans croix » est perdu pour cette partie.
    pub crossed_left: bool,
    /// La croix qui attend de devenir une pièce au geste suivant (sa case + 1 ; 0 : aucune).
    pub pending: u8,
    /// La Gamme est perdue : Annuler, Refaire ou le Brouillon permettent de poser dans l'ordre une solution
    /// déjà trouvée ailleurs.
    pub order_lost: bool,
}

impl Trace {
    /// La trace d'une partie qui commence.
    pub fn new() -> Trace {
        Trace { live: true, ..Trace::default() }
    }

    /// Un toucher a posé une croix en `cell`.
    pub fn crossed(&mut self, cell: usize) {
        if self.pending != 0 {
            self.crossed_left = true;
        }
        self.pending = cell as u8 + 1;
    }

    /// Un toucher a posé une pièce en `cell`.
    pub fn placed(&mut self, cell: usize) {
        if self.pending != cell as u8 + 1 {
            self.crossed_left = true;
        }
        self.pending = 0;
    }

    /// Un toucher a enlevé la croix de `cell`. Si c'est la croix qui attend de devenir une pièce, c'est peut-être
    /// le premier toucher d'un double toucher sur elle (il la remet, puis pose la pièce) : rien n'est perdu. Si
    /// aucun second toucher ne suit, le geste d'après perd le secret ([`Trace::crossed`], [`Trace::placed`]).
    /// Une autre croix enlevée : un autre geste.
    pub fn uncrossed(&mut self, cell: usize) {
        if self.pending != cell as u8 + 1 {
            self.other();
        }
    }

    /// Un autre geste qui change la grille : un glissé qui change une case, une pose refusée.
    pub fn other(&mut self) {
        self.crossed_left = true;
        self.pending = 0;
    }

    /// Annuler, Refaire ou le Brouillon allumé : ni Sans croix, ni la Gamme.
    pub fn rewound(&mut self) {
        self.other();
        self.order_lost = true;
    }
}

/// Une victoire, telle que les secrets la jugent.
pub struct Won<'a> {
    pub n: usize,
    /// Pièces par ligne, colonne et région.
    pub k: u32,
    /// Croix automatiques, erreurs ou indices : la grille n'est pas faite à la main.
    pub helped: bool,
    /// Les cases des pièces, dans l'ordre où elles sont restées posées (le `PlaceLog`).
    pub order: &'a [usize],
    pub trace: &'a Trace,
}

/// Les façons de jouer reconnues dans une victoire.
pub fn found(w: &Won) -> Vec<Secret> {
    let mut out = Vec::new();
    if !w.trace.live || w.helped || w.k != 1 || w.order.len() != w.n {
        return out;
    }
    if w.n >= Secret::Gamme.min_n() && !w.trace.order_lost && w.order.iter().enumerate().all(|(r, &c)| c / w.n == r) {
        out.push(Secret::Gamme);
    }
    if w.n >= Secret::SansCroix.min_n() && !w.trace.crossed_left && w.trace.pending == 0 {
        out.push(Secret::SansCroix);
    }
    out
}

/// La case du mode ombre où compter un secret, par taille : 8, 9, 10, 11 et plus.
pub fn ombre_slot(s: Secret, n: usize) -> usize {
    let size = n.saturating_sub(8).min(3);
    Secret::ALL.iter().position(|&x| x == s).unwrap_or(0) * 4 + size
}

/// Le nombre de cases du mode ombre.
pub const OMBRE_SLOTS: usize = Secret::ALL.len() * 4;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{load, load_reserve, Skill};
    use crate::human::{apply, next_step, solved, State, Tech};
    use crate::puzzle::cells;

    fn won<'a>(n: usize, order: &'a [usize], trace: &'a Trace) -> Won<'a> {
        Won { n, k: 1, helped: false, order, trace }
    }

    /// Le geste juste : une croix puis une pièce sur la même case, ligne après ligne.
    fn row_order_trace(order: &[usize]) -> Trace {
        let mut t = Trace::new();
        for &c in order {
            t.crossed(c);
            t.placed(c);
        }
        t
    }

    /// Le double toucher sur la croix qui attend (une croix, puis plus tard deux touchers vite sur elle) : le
    /// premier toucher l'enlève, le second la remet et pose la pièce. « Sans croix » tient ; une croix enlevée
    /// pour de bon, ou une autre croix enlevée, le perd.
    #[test]
    fn sans_croix_et_double_toucher() {
        let order: Vec<usize> = (0..9).map(|r| r * 9 + (r * 2) % 9).collect();
        let mut t = Trace::new();
        for &c in &order {
            t.crossed(c);
            t.uncrossed(c);
            t.placed(c);
        }
        assert_eq!(found(&won(9, &order, &t)), vec![Secret::Gamme, Secret::SansCroix]);
        // La croix enlevée, et c'est une autre case qu'on barre ensuite.
        let mut t = Trace::new();
        t.crossed(order[0]);
        t.uncrossed(order[0]);
        t.crossed(order[1]);
        assert!(t.crossed_left);
        // Une autre croix que celle qui attend.
        let mut t = Trace::new();
        t.crossed(order[0]);
        t.uncrossed(order[1]);
        assert!(t.crossed_left);
    }

    #[test]
    fn gamme_et_sans_croix() {
        let order: Vec<usize> = (0..9).map(|r| r * 9 + (r * 2) % 9).collect();
        let t = row_order_trace(&order);
        assert_eq!(found(&won(9, &order, &t)), vec![Secret::Gamme, Secret::SansCroix]);
        // 8×8 : la Gamme, pas Sans croix.
        let o8: Vec<usize> = (0..8).map(|r| r * 8 + r).collect();
        assert_eq!(found(&won(8, &o8, &row_order_trace(&o8))), vec![Secret::Gamme]);
        // 7×7 : rien.
        let o7: Vec<usize> = (0..7).map(|r| r * 7 + r).collect();
        assert!(found(&won(7, &o7, &row_order_trace(&o7))).is_empty());
        // Deux lignes échangées : plus de Gamme.
        let mut swapped = order.clone();
        swapped.swap(3, 4);
        assert_eq!(found(&won(9, &swapped, &row_order_trace(&swapped))), vec![Secret::SansCroix]);
        // Une aide : rien.
        let mut w = won(9, &order, &t);
        w.helped = true;
        assert!(found(&w).is_empty());
        // Deux pièces par ligne : rien.
        let mut w = won(9, &order, &t);
        w.k = 2;
        assert!(found(&w).is_empty());
        // Une vieille partie reprise, sans trace : rien.
        let old = Trace::default();
        assert!(found(&won(9, &order, &old)).is_empty());
    }

    #[test]
    fn une_croix_laissee_perd_sans_croix() {
        let order: Vec<usize> = (0..9).map(|r| r * 9 + (r * 2) % 9).collect();
        // Une croix ailleurs, puis la pièce : la croix est restée.
        let mut t = row_order_trace(&order[..4]);
        t.crossed(80);
        for &c in &order[4..] {
            t.crossed(c);
            t.placed(c);
        }
        assert_eq!(found(&won(9, &order, &t)), vec![Secret::Gamme]);
        // Un glissé au milieu : Sans croix est perdu, pas la Gamme.
        let mut t = row_order_trace(&order[..4]);
        t.other();
        for &c in &order[4..] {
            t.crossed(c);
            t.placed(c);
        }
        assert_eq!(found(&won(9, &order, &t)), vec![Secret::Gamme]);
        // Un Annuler (ou le Brouillon) : les deux sont perdus.
        let mut u = row_order_trace(&order[..4]);
        u.rewound();
        for &c in &order[4..] {
            u.crossed(c);
            u.placed(c);
        }
        assert!(found(&won(9, &order, &u)).is_empty());
        // La trace se garde et se relit (la reprise donne le même verdict).
        let back = Trace::deserialize_json(&t.serialize_json()).unwrap();
        assert_eq!(back, t);
    }

    /// Ni la Gamme ni Sans croix ne se déclenchent dans l'ordre du solveur humain, sur toutes les grilles
    /// embarquées d'au moins 8×8 (campagnes et réserve ; la croix d'avant chaque pose n'existe pas chez lui :
    /// il barre d'abord, puis pose).
    #[test]
    fn le_solveur_ne_declenche_rien() {
        let mut levels = Vec::new();
        for sk in [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert, Skill::Lucifer] {
            levels.extend(load(sk));
        }
        for r in load_reserve() {
            levels.extend(r);
        }
        let mut checked = 0;
        for lv in &levels {
            let g = lv.p.geom();
            if g.n < 8 || g.k != 1 {
                continue;
            }
            let mut st = State::default();
            let mut order = Vec::new();
            // Un solveur qui barre avant de poser : chaque croix posée reste au moins un geste.
            let mut trace = Trace::new();
            while !solved(&g, &st) {
                let Some(step) = next_step(&g, &st, Tech::ALL[Tech::ALL.len() - 1]) else { break };
                for c in cells(step.crosses & !st.crosses & !step.stars) {
                    trace.crossed(c);
                }
                for c in cells(step.stars & !st.stars) {
                    order.push(c);
                    trace.crossed(c);
                    trace.placed(c);
                }
                apply(&mut st, &step);
            }
            if !solved(&g, &st) {
                continue;
            }
            checked += 1;
            let w = Won { n: g.n, k: 1, helped: false, order: &order, trace: &trace };
            assert!(found(&w).is_empty(), "une grille {}×{} se déclenche dans l'ordre du solveur", g.n, g.n);
        }
        assert!(checked > 200, "{checked} grilles vérifiées seulement");
    }

    #[test]
    fn ombre() {
        assert_eq!(ombre_slot(Secret::Gamme, 8), 0);
        assert_eq!(ombre_slot(Secret::Gamme, 14), 3);
        assert_eq!(ombre_slot(Secret::SansCroix, 9), 5);
        assert!(Secret::ALL.iter().all(|&s| ombre_slot(s, 30) < OMBRE_SLOTS));
    }
}
