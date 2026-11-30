//! Les cartes postales (`docs/idees/oeufs_de_paques.md`, §4 « À part ») : des grilles bonus dont une ou
//! plusieurs régions dessinent une forme reconnaissable (un cœur, un trèfle, une lettre de NOTOCA…).
//!
//! Une forme est un dessin en lettres : `a`, `b`… pour les régions figées (la région `a` de la forme devient
//! la région 0 de la grille, `b` la région 1…), `.` pour les cases où les autres régions poussent
//! librement. Les masques se calculent pour une taille de grille et une position (l'indice d'une case,
//! `r * n + c`, dépend de `n`), puis [`gen::try_fixed`] fait la grille.
//!
//! Les dessins suivent trois contraintes du moteur :
//! - une région tient **par les côtés** : un trait en diagonale (N, A, pointes d'étoile) se dessine en
//!   escalier ;
//! - un **trou** (une case libre enfermée par la forme) devient une région à part, qui reçoit sa pièce ;
//!   un trou d'une case au milieu d'un anneau est impossible (sa pièce exclut tout l'anneau) ;
//! - un bloc plein de `h` × `w` cases demande `h + w ≤ n + 1` (ses lignes et ses colonnes ont chacune
//!   leur pièce, une seule dans le bloc).

use crate::gen::{self, FixedFail};
use crate::human::{Grade, Tech};
use crate::puzzle::{bit, Bits, Puzzle};
use crate::rng::Rng;

/// Une forme dessinée.
#[derive(Clone, Copy, Debug)]
pub struct Forme {
    /// Nom court, sans accent (sert de clé).
    pub nom: &'static str,
    /// Le dessin, ligne par ligne : `a`, `b`… les régions figées, `.` les cases libres.
    pub dessin: &'static [&'static str],
    /// Tailles de grille visées : de `tailles.0` × `tailles.0` à `tailles.1` × `tailles.1`.
    pub tailles: (usize, usize),
}

/// Toutes les formes dessinées, retenues ou non (voir [`RETENUES`]).
pub const FORMES: [Forme; 13] = [
    Forme {
        nom: "coeur",
        dessin: &[
            ".aa.aa.", //
            "aaaaaaa",
            "aaaaaaa",
            ".aaaaa.",
            "..aaa..",
            "...a...",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "petit-coeur",
        dessin: &[
            "aa.aa", //
            "aaaaa",
            "aaaaa",
            ".aaa.",
            "..a..",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "trefle",
        dessin: &[
            "..aaa..", //
            "..aaa..",
            "...a...",
            "aa.a.aa",
            "aaaaaaa",
            "aa.a.aa",
            "...a...",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "etoile",
        dessin: &[
            "...a...", //
            "...a...",
            "aaaaaaa",
            ".aaaaa.",
            "..aaa..",
            ".aa.aa.",
            ".a...a.",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "N",
        dessin: &[
            "aa..a", //
            "aaa.a",
            "a.a.a",
            "a.aaa",
            "a..aa",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "O",
        dessin: &[
            ".aaa.", //
            "aa.aa",
            "a...a",
            "aa.aa",
            ".aaa.",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "T",
        dessin: &[
            "aaaaa", //
            "..a..",
            "..a..",
            "..a..",
            "..a..",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "C",
        dessin: &[
            ".aaaa", //
            "aa...",
            "a....",
            "aa...",
            ".aaaa",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "A",
        dessin: &[
            ".aaa.", //
            "aa.aa",
            "a...a",
            "aaaaa",
            "a...a",
            "a...a",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "herisson",
        dessin: &[
            ".a.a.a..", //
            "aaaaaaa.",
            "aaaaaabb",
            "aaaaabbb",
            ".a..a...",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "maison",
        dessin: &[
            "...a...", //
            "..aaa..",
            ".aaaaa.",
            "aaaaaaa",
            ".bbbbb.",
            ".bb.bb.",
            ".bb.bb.",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "sapin",
        dessin: &[
            "...a...", //
            "..aaa..",
            ".aaaaa.",
            "..aaa..",
            ".aaaaa.",
            "aaaaaaa",
            "...b...",
            "...b...",
        ],
        tailles: (9, 11),
    },
    Forme {
        nom: "lune",
        dessin: &[
            "..aa.", //
            ".aa..",
            "aaa..",
            "aaa..",
            "aaa..",
            ".aa..",
            "..aa.",
        ],
        tailles: (9, 11),
    },
];

/// Les formes retenues après l'essai au générateur (`examples/postcards_trial.rs`, 30/11/2026, 40 s par
/// forme sur 10 fils) : toutes tiennent en 9×9, 10×10 et 11×11, de 1 000 (O, maison) à 14 000 (cœur)
/// bonnes grilles par minute de calcul ; les plus rares sont celles à trou (O, A) ou à deux régions
/// (maison, hérisson), et les 11×11.
pub const RETENUES: [&str; 13] = ["coeur", "petit-coeur", "trefle", "etoile", "N", "O", "T", "C", "A", "herisson", "maison", "sapin", "lune"];

/// La forme de ce nom.
pub fn forme(nom: &str) -> Option<&'static Forme> {
    FORMES.iter().find(|f| f.nom == nom)
}

/// Les composantes (par les côtés) des cases marquées d'une petite grille `h` × `w`.
fn morceaux(h: usize, w: usize, marque: &[bool]) -> usize {
    let mut vu = vec![false; h * w];
    let mut total = 0;
    for s in 0..h * w {
        if !marque[s] || vu[s] {
            continue;
        }
        total += 1;
        vu[s] = true;
        let mut pile = vec![s];
        while let Some(i) = pile.pop() {
            let (r, c) = (i / w, i % w);
            let mut voisins = Vec::with_capacity(4);
            if r > 0 {
                voisins.push(i - w);
            }
            if r + 1 < h {
                voisins.push(i + w);
            }
            if c > 0 {
                voisins.push(i - 1);
            }
            if c + 1 < w {
                voisins.push(i + 1);
            }
            for j in voisins {
                if marque[j] && !vu[j] {
                    vu[j] = true;
                    pile.push(j);
                }
            }
        }
    }
    total
}

impl Forme {
    pub fn hauteur(&self) -> usize {
        self.dessin.len()
    }

    pub fn largeur(&self) -> usize {
        self.dessin.iter().map(|l| l.len()).max().unwrap_or(0)
    }

    /// La lettre du dessin en (`r`, `c`) : `Some(région)` ou `None` pour une case libre.
    fn case(&self, r: usize, c: usize) -> Option<usize> {
        match self.dessin[r].as_bytes().get(c) {
            Some(&b) if b.is_ascii_lowercase() => Some((b - b'a') as usize),
            _ => None,
        }
    }

    /// Nombre de régions figées (la plus haute lettre du dessin).
    pub fn regions(&self) -> usize {
        (0..self.hauteur()).flat_map(|r| (0..self.largeur()).map(move |c| (r, c))).filter_map(|(r, c)| self.case(r, c)).max().map_or(0, |g| g + 1)
    }

    /// Nombre de cases de chaque région figée.
    pub fn cases(&self) -> Vec<usize> {
        let mut v = vec![0; self.regions()];
        for r in 0..self.hauteur() {
            for c in 0..self.largeur() {
                if let Some(g) = self.case(r, c) {
                    v[g] += 1;
                }
            }
        }
        v
    }

    /// Nombre de trous du dessin : les morceaux de cases libres enfermés par la forme (comptés sur le
    /// dessin bordé d'une case libre tout autour).
    pub fn trous(&self) -> usize {
        let (h, w) = (self.hauteur() + 2, self.largeur() + 2);
        let mut libre = vec![true; h * w];
        for r in 0..self.hauteur() {
            for c in 0..self.largeur() {
                libre[(r + 1) * w + c + 1] = self.case(r, c).is_none();
            }
        }
        morceaux(h, w, &libre) - 1
    }

    /// Les masques des régions figées, le coin haut gauche du dessin en (`r0`, `c0`) d'une grille `n`×`n`.
    /// Le dessin doit tenir dans la grille.
    pub fn masques(&self, n: usize, r0: usize, c0: usize) -> Vec<Bits> {
        assert!(r0 + self.hauteur() <= n && c0 + self.largeur() <= n, "{} ne tient pas en {n}×{n}", self.nom);
        let mut v = vec![0; self.regions()];
        for r in 0..self.hauteur() {
            for c in 0..self.largeur() {
                if let Some(g) = self.case(r, c) {
                    v[g] |= bit((r0 + r) * n + c0 + c);
                }
            }
        }
        v
    }

    /// Les positions (`r0`, `c0`) où le dessin tient dans une grille `n`×`n` sans enfermer contre le bord
    /// de nouveau morceau libre (une encoche contre le bord deviendrait une région forcée).
    pub fn placements(&self, n: usize) -> Vec<(usize, usize)> {
        let (h, w) = (self.hauteur(), self.largeur());
        if h > n || w > n {
            return Vec::new();
        }
        let voulu = self.trous() + 1;
        let mut out = Vec::new();
        for r0 in 0..=n - h {
            for c0 in 0..=n - w {
                let figees = self.masques(n, r0, c0).iter().fold(0, |a, &b| a | b);
                let libre: Vec<bool> = (0..n * n).map(|i| figees & bit(i) == 0).collect();
                if morceaux(n, n, &libre) == voulu {
                    out.push((r0, c0));
                }
            }
        }
        out
    }

    /// La position centrée (arrondie vers le haut et la gauche).
    pub fn centre(&self, n: usize) -> (usize, usize) {
        ((n - self.hauteur()) / 2, (n - self.largeur()) / 2)
    }
}

/// Une carte postale embarquée (`assets/cartes.json`) : sa forme, le nombre de régions qui la dessinent (les
/// régions `0..shape` de la grille), et la grille.
#[derive(Clone, Debug, nanoserde::SerJson, nanoserde::DeJson)]
pub struct Postcard {
    pub forme: String,
    pub shape: u8,
    pub level: crate::campaign::Level,
}

/// Les cartes postales embarquées, dans l'ordre de [`RETENUES`].
pub fn load() -> Vec<Postcard> {
    use nanoserde::DeJson;
    Vec::<Postcard>::deserialize_json(include_str!("../assets/cartes.json")).unwrap_or_default()
}

/// Le jour où une carte postale s'ouvre (jours depuis 1970), et pour toujours ensuite : une fête, la
/// première pleine lune, ou un défi rond. Avant, l'Almanach la montre en silhouette.
pub fn opens_on(nom: &str) -> u32 {
    use crate::daily;
    let d0 = daily::DAY0;
    let (y0, _, _) = daily::ymd(d0);
    let date = |m: u32, d: u32| {
        let x = daily::days_from_ymd(y0, m, d);
        if x >= d0 { x } else { daily::days_from_ymd(y0 + 1, m, d) }
    };
    let defi = |n: u32| d0 + n - 1;
    match nom {
        // L'anniversaire du jeu : dès le premier jour.
        "herisson" => d0,
        "sapin" => date(12, 24),
        "petit-coeur" => date(1, 1),
        "etoile" => date(1, 6),
        "coeur" => date(2, 14),
        "trefle" => date(3, 17),
        // La première pleine lune de janvier (pas le même jour que le sapin).
        "lune" => crate::calendrier::prochaine_pleine_lune(date(1, 1)),
        "N" => defi(100),
        "O" => defi(200),
        "T" => defi(300),
        "maison" => defi(365),
        "C" => defi(400),
        "A" => defi(500),
        _ => d0,
    }
}

/// Les cases d'une carte qui dessinent sa forme.
pub fn shape_cells(c: &Postcard) -> Bits {
    let g = c.level.p.geom();
    (0..c.shape as usize).fold(0, |m, r| m | g.regions.get(r).copied().unwrap_or(0))
}

/// Une carte postale : la grille, sa note, et les masques de la forme (les régions `0..masques.len()`).
#[derive(Clone, Debug)]
pub struct Carte {
    pub forme: &'static str,
    pub puzzle: Puzzle,
    pub grade: Grade,
    pub position: (usize, usize),
    pub masques: Vec<Bits>,
}

/// Un essai de carte postale `n`×`n` : la forme à une position tirée parmi ses [`Forme::placements`].
pub fn essai(f: &'static Forme, n: usize, max: Tech, rng: &mut Rng) -> Result<Carte, FixedFail> {
    let pl = f.placements(n);
    if pl.is_empty() {
        return Err(FixedFail::Masks);
    }
    let position = *rng.pick(&pl);
    essai_a(f, n, position, max, rng)
}

/// Un essai de carte postale `n`×`n`, la forme à la position donnée (par exemple [`Forme::centre`]).
pub fn essai_a(f: &'static Forme, n: usize, position: (usize, usize), max: Tech, rng: &mut Rng) -> Result<Carte, FixedFail> {
    if position.0 + f.hauteur() > n || position.1 + f.largeur() > n {
        return Err(FixedFail::Masks);
    }
    let masques = f.masques(n, position.0, position.1);
    let spread = rng.f32();
    let (puzzle, grade) = gen::try_fixed(n, &masques, spread, max, rng)?;
    Ok(Carte { forme: f.nom, puzzle, grade, position, masques })
}

/// Une carte postale `n`×`n`, en `essais` essais au plus.
pub fn carte(f: &'static Forme, n: usize, max: Tech, rng: &mut Rng, essais: usize) -> Option<Carte> {
    (0..essais).find_map(|_| essai(f, n, max, rng).ok())
}

/// La grille en texte : la forme en majuscules (`A`, `B`…), les autres régions en minuscules, `*` sur
/// les pièces de la solution.
pub fn apercu(c: &Carte) -> String {
    let n = c.puzzle.n as usize;
    let sol = c.puzzle.solution_bits();
    let ids = c.puzzle.region_ids();
    let m = c.masques.len() as u8;
    let mut s = String::new();
    for r in 0..n {
        for col in 0..n {
            let i = r * n + col;
            let g = ids[i];
            let ch = if g < m { (b'A' + g) as char } else { (b'a' + g - m) as char };
            s.push(ch);
            s.push(if sol & bit(i) != 0 { '*' } else { ' ' });
        }
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les cartes postales publiées ne changent pas en douce (on joue la même carte d'une version à l'autre) ;
    /// chacune garde sa forme et une solution unique.
    #[test]
    fn embedded_postcards_are_pinned() {
        let text = include_str!("../assets/cartes.json");
        let h = text.bytes().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
        assert_eq!(h, 0xffb715ad9a06da5c, "cartes postales changées ({h:#x})");
        let all = load();
        assert_eq!(all.len(), RETENUES.len());
        for (c, nom) in all.iter().zip(RETENUES) {
            assert_eq!(c.forme, nom);
            assert!(gen::check(&c.level.p), "{nom}");
            let f = forme(nom).unwrap();
            assert_eq!(shape_cells(c).count_ones() as usize, f.cases().iter().sum::<usize>(), "{nom} : forme abîmée");
        }
    }
    use crate::{exact, puzzle::count};

    #[test]
    fn les_dessins_sont_sains() {
        for f in &FORMES {
            assert!(f.regions() >= 1, "{}", f.nom);
            assert!(f.dessin.iter().all(|l| l.len() == f.largeur()), "{} : lignes inégales", f.nom);
            for n in f.tailles.0..=f.tailles.1 {
                let (r0, c0) = f.centre(n);
                let m = f.masques(n, r0, c0);
                assert!(gen::fixed_masks_ok(n, &m), "{} en {n}×{n}", f.nom);
                assert_eq!(m.iter().map(|&b| count(b) as usize).collect::<Vec<_>>(), f.cases(), "{}", f.nom);
                assert!(f.placements(n).contains(&(r0, c0)), "{} centré en {n}×{n}", f.nom);
            }
        }
        assert_eq!(forme("O").unwrap().trous(), 1);
        assert_eq!(forme("A").unwrap().trous(), 1);
        assert_eq!(forme("coeur").unwrap().trous(), 0);
        for nom in RETENUES {
            assert!(forme(nom).is_some(), "{nom}");
        }
    }

    /// Chaque forme retenue donne une carte (tailles 9, 10 et 11 en alternance, graines fixes) : la forme
    /// intacte, une solution unique, finie par le solveur humain. Une forme par fil.
    #[test]
    fn chaque_carte_garde_sa_forme() {
        std::thread::scope(|s| {
            for (k, nom) in RETENUES.iter().enumerate() {
                s.spawn(move || {
                    let f = forme(nom).unwrap();
                    let n = f.tailles.0 + k % (f.tailles.1 - f.tailles.0 + 1);
                    let mut rng = Rng::new(0xCA27E + k as u64);
                    let c = carte(f, n, Tech::Contradiction, &mut rng, 400).unwrap_or_else(|| panic!("pas de carte {nom} en {n}×{n}"));
                    let g = c.puzzle.geom();
                    assert_eq!(g.n, n);
                    for (i, &m) in c.masques.iter().enumerate() {
                        assert_eq!(g.regions[i], m, "{nom} : région {i} déformée");
                    }
                    assert_eq!(c.masques, f.masques(n, c.position.0, c.position.1), "{nom}");
                    assert!(gen::check(&c.puzzle), "{nom}");
                    assert_eq!(exact::count_solutions(&g, 2), 1, "{nom}");
                    assert!(c.grade.solved, "{nom}");
                });
            }
        });
    }

    /// `generate_with_fixed` seul, sur des masques faits à la main : un carré de 3 × 3 au centre d'une
    /// 9×9, et deux masques voisins.
    #[test]
    fn generate_with_fixed_garde_les_masques() {
        let n = 9;
        let carre: Bits = (3..6).flat_map(|r| (3..6).map(move |c| bit(r * n + c))).fold(0, |a, b| a | b);
        let barre: Bits = (2..7).map(|c| bit(7 * n + c)).fold(0, |a, b| a | b);
        for fixed in [vec![carre], vec![carre, barre]] {
            let mut rng = Rng::new(17);
            let (p, gr) = gen::generate_with_fixed(n, &fixed, Tech::Contradiction, &mut rng, 400).expect("une grille");
            let g = p.geom();
            assert!(fixed.iter().enumerate().all(|(i, &m)| g.regions[i] == m));
            assert!(gen::check(&p) && gr.solved);
        }
        // Masques refusés : qui se chevauchent, en deux morceaux.
        assert!(!gen::fixed_masks_ok(n, &[carre, carre]));
        assert!(!gen::fixed_masks_ok(n, &[bit(0) | bit(2)]));
        assert!(gen::generate_with_fixed(n, &[bit(0) | bit(2)], Tech::Contradiction, &mut Rng::new(1), 5).is_none());
    }
}
