//! Les campagnes : une par difficulté, des niveaux générés d'avance (`assets/levels_*.json`, voir
//! `examples/genlevels.rs`), chacun avec sa grille et sa difficulté mesurée.
//!
//! La courbe monte par chapitres (la taille grandit) et en dents de scie : tous les 5 niveaux un pic,
//! puis une respiration.

use crate::human::Tech;
use crate::puzzle::Puzzle;
use nanoserde::{DeJson, SerJson};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Skill {
    Easy,
    Medium,
    Hard,
    Expert,
    Lucifer,
}

impl Skill {
    pub const ALL: [Skill; 5] = [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert, Skill::Lucifer];
    pub const COUNT: usize = 5;

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(i: usize) -> Skill {
        Skill::ALL[i.min(Skill::COUNT - 1)]
    }

    pub fn file_stem(self) -> &'static str {
        match self {
            Skill::Easy => "easy",
            Skill::Medium => "medium",
            Skill::Hard => "hard",
            Skill::Expert => "expert",
            Skill::Lucifer => "lucifer",
        }
    }

    /// Nombre de niveaux de la campagne.
    pub fn levels(self) -> usize {
        match self {
            Skill::Lucifer => 30,
            _ => 50,
        }
    }
}

/// Un niveau de campagne : sa grille et sa difficulté mesurée.
#[derive(Clone, Debug, PartialEq, Eq, SerJson, DeJson)]
pub struct Level {
    pub p: Puzzle,
    /// Score du solveur humain.
    pub score: u32,
    /// Technique la plus fine nécessaire (indice de `Tech::ALL`).
    pub hardest: u8,
}

impl Level {
    pub fn hardest(&self) -> Tech {
        Tech::ALL[self.hardest as usize]
    }

    /// Temps cible (secondes) pour la troisième étoile.
    pub fn target_secs(&self) -> u32 {
        let n = self.p.n as f32;
        (10.0 + 0.6 * n * n + 1.4 * self.score as f32).round() as u32
    }

    /// Médaille de temps pour `secs` secondes : 0 aucune, 1 bronze (≤ 1,5 × T), 2 argent (≤ T), 3 or
    /// (≤ 0,55 × T).
    pub fn medal(&self, secs: u32) -> u8 {
        let t = self.target_secs() as f32;
        let s = secs as f32;
        if secs == 0 {
            0
        } else if s <= 0.55 * t {
            3
        } else if s <= t {
            2
        } else if s <= 1.5 * t {
            1
        } else {
            0
        }
    }
}

/// Ce qu'on demande au générateur pour un niveau.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub n: usize,
    /// Pièces par ligne, colonne et région (2 : « Deux par ligne »).
    pub k: usize,
    /// Variante « Piquants longs ».
    pub knight: bool,
    /// Technique la plus fine nécessaire, au moins.
    pub min_tech: Tech,
    /// Technique la plus fine autorisée.
    pub max_tech: Tech,
    pub score_lo: u32,
    pub score_hi: u32,
    /// Au moins tant d'emplois de `max_tech` (leçon : 2 ; Lucifer : plusieurs impasses).
    pub min_uses_of_max: u32,
    /// Emplois de l'Impasse : au moins, au plus.
    pub min_contra: u32,
    pub max_contra: u32,
    /// Grille « carte postale » : parmi les candidates, la plus symétrique.
    pub postcard: bool,
}

/// Un chapitre de 10 grilles : tailles (petite, grande), technique introduite (s'il y en a une), technique
/// la plus fine permise, fenêtre de score.
struct Chapter {
    sizes: (usize, usize),
    intro: Option<Tech>,
    ceiling: Tech,
    /// Technique la plus fine des chapitres précédents (pour les respirations).
    before: Tech,
    lo: u32,
    hi: u32,
}

fn chapters(skill: Skill) -> [Chapter; 5] {
    use Tech::*;
    let c = |sizes, intro, ceiling, before, lo, hi| Chapter { sizes, intro, ceiling, before, lo, hi };
    match skill {
        Skill::Easy => [
            c((5, 5), None, LastCells, LastCells, 5, 12),
            c((5, 6), Some(Confined), Confined, LastCells, 10, 22),
            c((6, 6), None, Confined, Confined, 15, 30),
            c((6, 7), Some(Squeeze), Squeeze, Confined, 22, 40),
            c((7, 7), None, Squeeze, Squeeze, 30, 50),
        ],
        Skill::Medium => [
            c((7, 7), None, Squeeze, Squeeze, 20, 40),
            c((7, 8), Some(Pair), Pair, Squeeze, 30, 55),
            c((8, 8), None, Pair, Pair, 40, 65),
            c((8, 9), None, Pair, Pair, 50, 80),
            c((9, 9), None, Pair, Pair, 60, 90),
        ],
        _ => [
            c((8, 8), Some(Triple), Triple, Pair, 45, 75),
            c((9, 9), None, Triple, Triple, 60, 95),
            c((9, 10), None, Triple, Triple, 75, 110),
            c((10, 10), Some(Quad), Quad, Triple, 90, 125),
            c((10, 10), None, Quad, Quad, 100, 140),
        ],
    }
}

/// Interpolation d'une fenêtre de score (Expert, Lucifer), avec une dent de scie : le 5e niveau de chaque
/// série de 5 est un pic, le suivant une respiration.
fn window(i: usize, first: usize, last: usize, lo: (u32, u32), hi: (u32, u32)) -> (u32, u32) {
    let t = if last > first { (i - first) as f32 / (last - first) as f32 } else { 0.0 };
    let lerp = |a: u32, b: u32| a as f32 + (b as f32 - a as f32) * t;
    let (mut a, mut b) = (lerp(lo.0, hi.0), lerp(lo.1, hi.1));
    match i % 5 {
        4 => {
            a = (a + b) / 2.0;
            b *= 1.35;
        }
        0 if i > 0 => {
            b = (a + b) / 2.0;
            a *= 0.7;
        }
        _ => {}
    }
    (a.round() as u32, b.round().max(a.round() + 1.0) as u32)
}

/// Le cahier des charges du niveau `i` (0 = premier) de la campagne `skill`.
///
/// Facile, Moyen et Difficile : 5 chapitres de 10 grilles. Dans un chapitre : 1 leçon (la technique
/// nouvelle, seule, exigée deux fois, sur la petite taille), 2-3 pratique, 4 respiration, 5 petit pic,
/// 6-7 montée, 8 pic, 9 respiration, 10 carte postale (la plus symétrique).
pub fn spec(skill: Skill, i: usize) -> Spec {
    use Tech::*;
    if matches!(skill, Skill::Easy | Skill::Medium | Skill::Hard) {
        let ch = &chapters(skill)[(i / 10).min(4)];
        let j = i % 10;
        let span = (ch.hi - ch.lo) as f32;
        let w = |a: f32, b: f32| ((ch.lo as f32 + span * a).round() as u32, (ch.lo as f32 + span * b).round().max(ch.lo as f32 + span * a + 1.0) as u32);
        let n = if j < 5 { ch.sizes.0 } else { ch.sizes.1 };
        let floor = if ch.ceiling >= LastCells { LastCells } else { ch.ceiling };
        let base = Spec { n, k: 1, knight: false, min_tech: floor, max_tech: ch.ceiling, score_lo: ch.lo, score_hi: ch.hi, min_uses_of_max: 0, min_contra: 0, max_contra: u32::MAX, postcard: false };
        let (lo, hi) = match j {
            0 => w(0.0, 0.35),
            1 | 2 => w(0.1, 0.5),
            3 | 8 => {
                let (a, b) = w(0.0, 0.3);
                ((a as f32 * 0.8) as u32, b)
            }
            4 => w(0.5, 0.8),
            5 | 6 => w(0.4, 0.85),
            7 => {
                let (a, _) = w(0.75, 1.0);
                (a, (ch.hi as f32 * 1.1) as u32)
            }
            _ => w(0.3, 0.8),
        };
        let mut sp = Spec { score_lo: lo, score_hi: hi, ..base };
        match (j, ch.intro) {
            // Leçon : la technique nouvelle exigée deux fois, et rien de plus fin.
            (0, Some(t)) => {
                sp.n = ch.sizes.0;
                sp.min_tech = t;
                sp.max_tech = t;
                sp.min_uses_of_max = 2;
            }
            // Pratique : la technique nouvelle au moins une fois.
            (1 | 2, Some(t)) => sp.min_tech = t,
            // Respirations : rien de plus fin que les chapitres d'avant.
            (3 | 8, Some(_)) => sp.max_tech = ch.before,
            (9, _) => sp.postcard = true,
            _ => {}
        }
        if sp.min_tech > sp.max_tech {
            sp.min_tech = sp.max_tech;
        }
        return sp;
    }
    let s = |n, min_tech, max_tech, (score_lo, score_hi): (u32, u32)| Spec { n, k: 1, knight: false, min_tech, max_tech, score_lo, score_hi, min_uses_of_max: 0, min_contra: 0, max_contra: u32::MAX, postcard: false };
    match skill {
        Skill::Expert => expert_spec(i),
        // Lucifer n'est plus fait par ce cahier des charges : ses 30 grilles sont curées par
        // `examples/genlucifer.rs` (trois types, dont les deux variantes). Gardé pour l'aperçu.
        _ => Spec { min_uses_of_max: 2 + (i as u32) / 10, ..s(11, Contradiction, Contradiction, window(i, 0, 29, (170, 260), (240, 400))) },
    }
}

/// La variante d'une grille : 0 aucune, 1 « Deux par ligne », 2 « Piquants longs ».
pub fn variant_of(p: &Puzzle) -> u8 {
    if p.k == 2 {
        1
    } else if p.knight {
        2
    } else {
        0
    }
}

/// Expert (verdict §7.2) : 5 chapitres de 10 grilles, chacun sur le modèle du §8.1 (leçon, pratique,
/// respiration, pics, carte postale).
///
/// - E1 : une pièce, 10×10 et 11×11, Triplet exigé, Quadruplet possible, au plus une Impasse ;
/// - E2 : « Deux par ligne », une leçon en 8×8 puis des 10×10, très guidées au début ;
/// - E3 : une pièce, 11×11, une Impasse exigée ;
/// - E4 : « Piquants longs », de 9×9 à 11×11, de la Paire au Triplet ;
/// - E5 : le mélange, antichambre de Lucifer.
///
/// La première grille a un score d'au plus 60 % de la dernière de Difficile (121) : 72. Les fenêtres des grilles à
/// Impasse ont été abaissées à ce que donne le générateur (essai du 29/11/2026), comme le prévoit le verdict §10.
fn expert_spec(i: usize) -> Spec {
    use Tech::*;
    let (ch, j) = (i / 10, i % 10);
    // (taille, pièces, cavalier, technique min, max, score, impasses min, max)
    type Row = (usize, usize, bool, Tech, Tech, (u32, u32), (u32, u32));
    let x = Contradiction;
    let e1: [Row; 10] = [
        (10, 1, false, Triple, Triple, (50, 72), (0, 0)),
        (10, 1, false, Triple, Quad, (70, 110), (0, 0)),
        (10, 1, false, Triple, Quad, (80, 120), (0, 0)),
        (10, 1, false, Pair, Triple, (50, 80), (0, 0)),
        (10, 1, false, Triple, x, (110, 150), (0, 1)),
        (11, 1, false, Triple, Quad, (100, 140), (0, 0)),
        (11, 1, false, Triple, x, (110, 160), (0, 1)),
        (11, 1, false, x, x, (140, 200), (1, 1)),
        (10, 1, false, Triple, Triple, (60, 95), (0, 0)),
        (11, 1, false, Triple, Quad, (100, 150), (0, 0)),
    ];
    let e2: [Row; 10] = [
        // v1.1 : 9×9 au lieu de 8×8 (en 8×8, « Deux par ligne » n'a que deux placements sans contact).
        (9, 2, false, LastCells, Pair, (20, 70), (0, 0)),
        (10, 2, false, LastCells, Squeeze, (40, 120), (0, 0)),
        (10, 2, false, Squeeze, Pair, (60, 150), (0, 0)),
        (9, 2, false, LastCells, Pair, (40, 90), (0, 0)),
        (10, 2, false, Pair, Triple, (120, 220), (0, 0)),
        (10, 2, false, Pair, Triple, (140, 240), (0, 0)),
        (10, 2, false, Triple, Quad, (160, 280), (0, 0)),
        (10, 2, false, Triple, x, (180, 300), (0, 1)),
        (10, 2, false, Squeeze, Pair, (80, 160), (0, 0)),
        (10, 2, false, Pair, Triple, (140, 260), (0, 0)),
    ];
    let e3: [Row; 10] = [
        (10, 1, false, x, x, (90, 150), (1, 1)),
        (11, 1, false, x, x, (110, 160), (1, 1)),
        (11, 1, false, x, x, (115, 165), (1, 1)),
        (11, 1, false, Triple, Quad, (90, 130), (0, 0)),
        (11, 1, false, x, x, (125, 175), (1, 1)),
        (11, 1, false, x, x, (125, 175), (1, 1)),
        (11, 1, false, x, x, (130, 185), (1, 1)),
        (11, 1, false, x, x, (135, 200), (1, 1)),
        (11, 1, false, Triple, Quad, (100, 140), (0, 0)),
        (11, 1, false, x, x, (125, 185), (1, 1)),
    ];
    let e4: [Row; 10] = [
        (9, 1, true, LastCells, Pair, (30, 70), (0, 0)),
        (9, 1, true, Pair, Pair, (50, 90), (0, 0)),
        (9, 1, true, Pair, Triple, (60, 100), (0, 0)),
        (9, 1, true, LastCells, Pair, (30, 70), (0, 0)),
        (10, 1, true, Pair, Triple, (90, 130), (0, 0)),
        (10, 1, true, Pair, Triple, (100, 140), (0, 0)),
        (10, 1, true, Triple, Triple, (110, 150), (0, 0)),
        (11, 1, true, Triple, Triple, (140, 190), (0, 0)),
        (10, 1, true, LastCells, Pair, (60, 100), (0, 0)),
        (11, 1, true, Pair, Triple, (110, 160), (0, 0)),
    ];
    let e5: [Row; 10] = [
        (11, 1, false, x, x, (170, 240), (2, 2)),
        (10, 2, false, Triple, x, (185, 330), (0, 1)),
        (11, 1, true, Triple, x, (150, 230), (0, 1)),
        (11, 1, false, Triple, Quad, (100, 140), (0, 0)),
        (11, 1, false, x, x, (170, 260), (2, 2)),
        (10, 2, false, x, x, (180, 320), (1, 1)),
        (11, 1, true, x, x, (180, 260), (1, 1)),
        (11, 1, false, x, x, (190, 300), (2, 3)),
        (10, 1, true, Pair, Triple, (90, 130), (0, 0)),
        (10, 2, false, Triple, x, (185, 320), (0, 1)),
    ];
    let (n, k, knight, min_tech, max_tech, (score_lo, score_hi), (min_contra, max_contra)) = [e1, e2, e3, e4, e5][ch.min(4)][j];
    Spec { n, k, knight, min_tech, max_tech, score_lo, score_hi, min_uses_of_max: if i == 0 { 2 } else { 0 }, min_contra, max_contra, postcard: j == 9 }
}

/// Version des niveaux de chaque campagne : à augmenter quand on régénère une campagne (la progression
/// enregistrée de cette campagne repart alors de zéro).
pub const CAMPAIGN_VERSION: [u32; Skill::COUNT] = [2, 2, 2, 3, 2];

/// Expert, version 3 (v1.1) : seules les grilles 11 et 14 ont changé (« Deux par ligne » de 8×8 à 9×9) ; une
/// sauvegarde de la version 2 garde ses étoiles partout ailleurs.
pub const EXPERT_V3_CHANGED: [usize; 2] = [10, 13];

/// Les niveaux d'une campagne, embarqués dans le jeu.
pub fn load(skill: Skill) -> Vec<Level> {
    let text = match skill {
        Skill::Easy => include_str!("../assets/levels_easy.json"),
        Skill::Medium => include_str!("../assets/levels_medium.json"),
        Skill::Hard => include_str!("../assets/levels_hard.json"),
        Skill::Expert => include_str!("../assets/levels_expert.json"),
        Skill::Lucifer => include_str!("../assets/levels_lucifer.json"),
    };
    Vec::<Level>::deserialize_json(text).unwrap_or_default()
}

/// La réserve libre de chaque difficulté (verdict §8.1, §7.3), après la dernière grille de la campagne :
/// une liste par difficulté (`examples/genreserve.rs`). Elle ne donne pas d'étoiles, mais nourrit la
/// patine et les insignes.
pub fn load_reserve() -> Vec<Vec<Level>> {
    Vec::<Vec<Level>>::deserialize_json(include_str!("../assets/reserve.json")).unwrap_or_default()
}

/// La grille n° `k` (0 = la première jouée) de la réserve libre d'une difficulté : la liste, puis la même
/// avec une symétrie, et ainsi de suite (sans fin).
pub fn reserve_level(reserve: &[Vec<Level>], skill: Skill, k: u32) -> Option<Level> {
    let list = reserve.get(skill.index())?;
    if list.is_empty() {
        return None;
    }
    let i = k as usize % list.len();
    let sym = ((k as usize / list.len()) % 8) as u8;
    Some(Level { p: crate::daily::symmetry(&list[i].p, sym), ..list[i].clone() })
}

/// La Porte de Lucifer : sa réserve de grilles (verdict §4.2), générée par `examples/genlucifer.rs`. On l'allonge
/// par la fin : `genlucifer porte`.
pub fn load_gate() -> Vec<Level> {
    Vec::<Level>::deserialize_json(include_str!("../assets/porte.json")).unwrap_or_default()
}

/// L'Épreuve d'entrée d'Expert : sa réserve de grilles (verdict §4.2), qu'on allonge par la fin : `genlevels epreuve`.
pub fn load_trial() -> Vec<Level> {
    Vec::<Level>::deserialize_json(include_str!("../assets/epreuve.json")).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen;

    /// La réserve libre : cinq listes de 60 grilles valides, au profil du dernier chapitre ; au-delà, les
    /// mêmes, retournées.
    #[test]
    fn free_reserve_is_sound() {
        let r = load_reserve();
        assert_eq!(r.len(), 5);
        for (s, list) in r.iter().enumerate() {
            assert_eq!(list.len(), 60, "réserve {s}");
            for l in list {
                assert!(gen::check(&l.p));
            }
        }
        assert!(r[0].iter().all(|l| l.p.n == 7) && r[2].iter().all(|l| l.p.n == 10));
        assert!(r[4].iter().all(|l| l.hardest() == Tech::Contradiction));
        let a = reserve_level(&r, Skill::Hard, 3).unwrap();
        let b = reserve_level(&r, Skill::Hard, 63).unwrap();
        assert_eq!(a.score, b.score);
        assert_ne!(a.p, b.p);
    }

    /// La Porte : 60 grilles 11×11 à une pièce, une ou deux Impasses, score de 150 à 260.
    #[test]
    fn gate_grids_fit_the_verdict() {
        let l = load_gate();
        assert_eq!(l.len(), 60);
        for lv in &l {
            assert!(gen::check(&lv.p));
            assert_eq!((lv.p.n, lv.p.k, lv.p.knight), (11, 1, false));
            assert_eq!(lv.hardest(), Tech::Contradiction);
            assert!((150..=260).contains(&lv.score), "score {}", lv.score);
            let c = human::grade(&lv.p.geom(), Tech::Contradiction).uses_of(Tech::Contradiction);
            assert!((1..=2).contains(&c), "{c} Impasses");
        }
    }

    /// Les réserves de la Porte et de l'Épreuve : que des grilles différentes, et épinglées comme les campagnes. Un essai
    /// prend la grille `essais % longueur` : on peut donc les allonger par la fin, jamais changer ni déplacer une grille.
    /// Les cinq de la v1.0 sont toujours les premières, et le joueur qui les a toutes essayées continue à la sixième.
    #[test]
    fn entry_reserves_are_pinned() {
        fn fnv(b: &[u8]) -> u64 {
            b.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3))
        }
        // (Longueur du texte des cinq premières et son empreinte, puis l'empreinte du tout.)
        let cas: [(&str, Vec<Level>, &str, (usize, u64), u64); 2] = [
            ("la Porte", load_gate(), include_str!("../assets/porte.json"), (1205, 0xad46098d99224e10), 0x140c8f93c31dbda2),
            ("l'Épreuve", load_trial(), include_str!("../assets/epreuve.json"), (960, 0x2153bad046f32a1a), 0x7f7ab8fb5e909a38),
        ];
        for (nom, l, texte, (longueur, cinq), tout) in cas {
            assert_eq!(fnv(&texte.as_bytes()[..longueur]), cinq, "{nom} : les cinq premières ont changé");
            assert_eq!(fnv(texte.as_bytes()), tout, "{nom} a changé ({:#x})", fnv(texte.as_bytes()));
            let solutions: std::collections::HashSet<_> = l.iter().map(|lv| lv.p.solution.clone()).collect();
            assert_eq!(solutions.len(), l.len(), "{nom} : deux grilles ont la même solution");
            assert_eq!(5 % l.len(), 5, "{nom} : le sixième essai a sa grille");
        }
    }

    /// Lucifer (verdict §7.3) : les Douze alternent une pièce 11×11, Deux par ligne 10×10 et Piquants longs
    /// 11×11, avec leurs Impasses exigées ; puis les Impasses montent de 2 à 5.
    #[test]
    fn lucifer_follows_the_verdict() {
        let l = load(Skill::Lucifer);
        assert_eq!(l.len(), 30);
        for (i, lv) in l.iter().enumerate() {
            let c = human::grade(&lv.p.geom(), Tech::Contradiction).uses_of(Tech::Contradiction);
            let (n, k, knight, need) = match i % 3 {
                0 => (11, 1, false, 2),
                1 => (10, 2, false, 1),
                _ => (11, 1, true, 2),
            };
            assert_eq!((lv.p.n, lv.p.k, lv.p.knight), (n, k, knight), "Lucifer {}", i + 1);
            let need = if i < 12 { need } else { (2 + (i as u32 - 12) / 5).min(5) };
            assert!(c >= need, "Lucifer {} : {c} Impasses, {need} exigées", i + 1);
        }
    }

    /// L'Épreuve : 60 grilles 9×9, score de 100 à 120, Triplet exigé, rien de plus fin.
    #[test]
    fn trial_grids_fit_the_verdict() {
        let l = load_trial();
        assert_eq!(l.len(), 60);
        for lv in &l {
            assert!(gen::check(&lv.p));
            assert_eq!(lv.p.n, 9);
            assert!((100..=120).contains(&lv.score), "score {}", lv.score);
            assert_eq!(lv.hardest(), Tech::Triple);
        }
    }

    /// Expert suit le verdict §7.2 : variantes par chapitre, première grille à 60 % au plus de la dernière
    /// de Difficile.
    #[test]
    fn expert_chapters_have_their_variants() {
        let l = load(Skill::Expert);
        assert_eq!(l.len(), 50);
        let last_hard = load(Skill::Hard).last().unwrap().score;
        assert!(l[0].score * 100 <= last_hard * 60, "première grille Expert {} > 60 % de {}", l[0].score, last_hard);
        for (i, lv) in l.iter().enumerate() {
            let sp = spec(Skill::Expert, i);
            assert_eq!(lv.p.n as usize, sp.n, "Expert {}", i + 1);
            assert_eq!(lv.p.k as usize, sp.k, "Expert {}", i + 1);
            assert_eq!(lv.p.knight, sp.knight, "Expert {}", i + 1);
            let gr = human::grade(&lv.p.geom(), Tech::Contradiction);
            let c = gr.uses_of(Tech::Contradiction);
            assert!(lv.hardest() >= sp.min_tech && lv.hardest() <= sp.max_tech, "Expert {} : technique", i + 1);
            assert!((sp.score_lo..=sp.score_hi).contains(&lv.score), "Expert {} : score {}", i + 1, lv.score);
            assert!((sp.min_contra..=sp.max_contra).contains(&c), "Expert {} : {c} Impasses", i + 1);
            if lv.p.knight {
                assert!((9..=11).contains(&lv.p.n));
            }
        }
        assert!(l[10..20].iter().all(|lv| lv.p.k == 2));
        assert!(l[30..40].iter().all(|lv| lv.p.knight));
        // La leçon de « Deux par ligne » commence en 9×9 (v1.1 : en 8×8, il n'y a que deux placements, et
        // plus aucune grille « Deux par ligne » 8×8 n'est publiée).
        assert_eq!(l[10].p.n, 9);
        assert!(l.iter().all(|lv| !(lv.p.k == 2 && lv.p.n == 8)));
    }
    use crate::human;

    /// Chaque niveau embarqué est valide (solution unique) et sa difficulté annoncée est exacte.
    #[test]
    fn embedded_levels_are_sound() {
        for skill in Skill::ALL {
            let levels = load(skill);
            assert_eq!(levels.len(), skill.levels(), "{skill:?}");
            for (i, l) in levels.iter().enumerate() {
                assert!(gen::check(&l.p), "{skill:?} niveau {}", i + 1);
                let gr = human::grade(&l.p.geom(), Tech::Contradiction);
                assert!(gr.solved);
                assert_eq!(gr.score, l.score, "{skill:?} niveau {}", i + 1);
            }
        }
    }

    /// Les campagnes publiées ne changent pas en douce : régénérer une campagne demande d'augmenter sa
    /// version dans `CAMPAIGN_VERSION` (la progression de cette campagne repart alors de zéro) et de
    /// mettre à jour son empreinte ici.
    #[test]
    fn published_campaigns_are_pinned() {
        fn fnv(b: &[u8]) -> u64 {
            b.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3))
        }
        let pinned: [(Skill, u32, u64); 5] = [
            (Skill::Easy, 2, 0xf0954a1d9b6c66fe),
            (Skill::Medium, 2, 0xeea592efe9b1cd2b),
            (Skill::Hard, 2, 0xff2b50f302340581),
            (Skill::Expert, 3, 0xbe3321532985dedd),
            (Skill::Lucifer, 2, 0x87d88ae9b3e585af),
        ];
        for (skill, ver, hash) in pinned {
            let text = match skill {
                Skill::Easy => include_str!("../assets/levels_easy.json"),
                Skill::Medium => include_str!("../assets/levels_medium.json"),
                Skill::Hard => include_str!("../assets/levels_hard.json"),
                Skill::Expert => include_str!("../assets/levels_expert.json"),
                Skill::Lucifer => include_str!("../assets/levels_lucifer.json"),
            };
            if CAMPAIGN_VERSION[skill.index()] == ver {
                assert_eq!(fnv(text.as_bytes()), hash, "{skill:?} a changé sans nouvelle version ({:#x})", fnv(text.as_bytes()));
            }
        }
    }

    /// La réserve libre publiée ne change pas non plus en douce : une partie en cours y est notée par son
    /// rang, et au-delà de la liste les grilles reviennent retournées (`k % longueur`). L'allonger changerait
    /// les grilles des rangs suivants : il faudrait alors une version, comme pour les campagnes.
    #[test]
    fn free_reserve_is_pinned() {
        fn fnv(b: &[u8]) -> u64 {
            b.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3))
        }
        let text = include_str!("../assets/reserve.json");
        assert_eq!(fnv(text.as_bytes()), 0x4bf07aa87a5ba728, "la réserve a changé ({:#x})", fnv(text.as_bytes()));
    }

    #[test]
    fn specs_are_sane() {
        for skill in Skill::ALL {
            for i in 0..skill.levels() {
                let s = spec(skill, i);
                assert!(s.score_lo < s.score_hi && s.min_tech <= s.max_tech, "{skill:?} {i} {s:?}");
            }
        }
    }
}
