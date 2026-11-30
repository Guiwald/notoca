//! Progression et déblocages (verdict §4) : pas de monnaie, on débloque en franchissant des seuils.
//!
//! Quatre sources : le Sentier (les étoiles), la patine (les grilles gagnées dans chaque univers), les
//! récompenses de mode (Chrono, Expert, Lucifer, défi du jour) et les insignes. Tout se recalcule depuis
//! les compteurs de la sauvegarde : ce module dit ce qui est mérité, le jeu le donne et le présente.
//!
//! Les déblocages sont des identifiants texte (`uni:flotte`, `fx:kintsugi`, `piece:pre:1`…), gardés tels
//! quels dans la sauvegarde.

/// Ce que le jeu sait du joueur, recalculé depuis la sauvegarde.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Étoiles du Sentier : campagne (Facile à Expert) et défis du jour (verdict §4.1).
    pub sentier: u32,
    /// Médailles d'or : grilles de campagne et défis du jour (pas les manches du Chrono).
    pub golds: u32,
    /// Épreuve d'entrée réussie.
    pub trial: bool,
    /// Paliers du Chrono acquis (0 à 12), et paliers acquis avec l'or.
    pub chrono_tiers: u32,
    pub chrono_golds: u32,
    /// Grilles Lucifer vaincues (distinctes), et vaincues au premier essai.
    pub lucifer_won: u32,
    pub lucifer_first_try: u32,
    /// Tampons « maîtrisée » du Carnet (0 à 11).
    pub stamps: u32,
    /// Colliers mensuels complets (20 perles).
    pub necklaces: u32,
    pub best_streak: u32,
    /// Grilles Difficile ou Expert finies sans erreur ni indice (distinctes).
    pub perfect_hard: u32,
    /// Grilles gagnées, tous modes.
    pub solved: u32,
    /// Chapitres d'Expert finis : E1, E2, E4.
    pub expert_e1: bool,
    pub expert_e2: bool,
    pub expert_e4: bool,
    /// Défis du jour finis avec l'or.
    pub daily_golds: u32,
}

/// Les bornes du Sentier (verdict §4.3) : étoiles, déblocage.
pub const SENTIER: [(u32, &str); 16] = [
    // v1.3 : l'Atelier se gagne (il était offert dès le début) ; qui l'avait le garde (`SaveData::upgrade`).
    (10, "uni:geo"),
    (20, "uni:flotte"),
    // v1.3 : les sons de pose (verdict des musiques §4.2), entre les bornes existantes.
    (30, "son:flute"),
    (40, "fx:kintsugi"),
    (60, "uni:jardin"),
    (90, "cadre:bois"),
    (105, "son:sifflet"),
    (120, "fx:feu"),
    (150, "fx:constellation"),
    (200, "fx:etincelles"),
    (235, "son:puce"),
    (270, "cadre:ardoise"),
    (340, "cadre:laiton"),
    (420, "fx:pluie"),
    (510, "cadre:neon"),
    (600, "insigne:0"),
];

/// La prochaine borne du Sentier : (étoiles, déblocage), ou rien si tout est franchi.
pub fn next_milestone(stars: u32) -> Option<(u32, &'static str)> {
    SENTIER.iter().copied().find(|&(s, _)| s > stars)
}

/// Les univers de la v1, dans l'ordre d'accès. Le Pré est ouvert dès le début ; l'Atelier se gagne à 10 étoiles
/// depuis la v1.3.
pub const UNIVERSES: [&str; 4] = ["pre", "geo", "flotte", "jardin"];

/// Les seuils de la patine (verdict §4.4) : grilles gagnées dans l'univers → déblocage.
/// v1.3 : la musique d'ambiance de l'univers à 10 grilles (verdict des musiques §4.3).
pub const PATINA: [(u32, &str); 6] = [(5, "piece:1"), (10, "mus:1"), (15, "saison:1"), (30, "piece:2"), (50, "saison:2"), (80, "piece:3")];

/// Le déblocage de patine `kind` (`piece:1`, `saison:2`…) pour l'univers `uni`.
pub fn patina_id(uni: &str, kind: &str) -> String {
    let (a, b) = kind.split_once(':').unwrap_or((kind, ""));
    format!("{a}:{uni}:{b}")
}

/// Les récompenses du Chrono (verdict §6.4) : palier acquis → déblocage.
pub const CHRONO_REWARDS: [(u32, &str); 7] = [
    (2, "chrono:sablier"),
    (4, "chrono:fantome"),
    (5, "piece:pre:aviateur"),
    (6, "chrono:comete"),
    (8, "piece:flotte:intercepteur"),
    (10, "fx:photo"),
    (12, "chrono:dore"),
];

/// Tout ce que `s` a mérité (hors patine, qui se compte par univers : voir [`patina_earned`]).
pub fn earned(s: &Stats) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut add = |id: &str| v.push(id.to_string());
    add("uni:pre");
    for (stars, id) in SENTIER {
        if s.sentier >= stars {
            add(id);
        }
    }
    // Les deux clés de chaque univers (§3.0) : il suffit de l'une ou de l'autre.
    if s.trial {
        add("uni:flotte");
    }
    if s.golds >= 10 {
        add("uni:jardin");
    }
    // Récompenses de mode (§4.5).
    if s.expert_e1 {
        add("cle:lanternes");
    }
    if s.expert_e4 {
        add("piece:pre:porcepic");
    }
    if s.golds >= 30 {
        add("piece:geo:doree");
    }
    if s.stamps >= 11 {
        add("piece:jardin:lanterne");
    }
    if s.daily_golds >= 30 {
        add("piece:faience:lustre");
    }
    if s.lucifer_won >= 1 {
        add("fx:aube");
    }
    if s.lucifer_first_try >= 1 {
        add("piece:lanternes:aube");
    }
    for (tier, id) in CHRONO_REWARDS {
        if s.chrono_tiers >= tier {
            add(id);
        }
    }
    v.sort();
    v.dedup();
    v
}

/// La patine méritée par un univers qui compte `won` grilles gagnées.
pub fn patina_earned(uni: &str, won: u32) -> Vec<String> {
    PATINA.iter().filter(|(n, _)| won >= *n).map(|(_, k)| patina_id(uni, k)).collect()
}

/// Les douze insignes, sans mots (verdict §4.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    /// 600 étoiles.
    FullSky,
    /// Grilles gagnées : bronze 100, argent 300, or 1 000 (trois insignes).
    Hedgehog100,
    Hedgehog300,
    Hedgehog1000,
    /// Palier 12 du Chrono, puis l'or sur les 12 paliers.
    Lightning,
    GoldLightning,
    /// Grilles Lucifer vaincues : bronze à 1, argent à 12, or à 30.
    Dawn,
    /// 10 grilles Lucifer gagnées au premier essai.
    GoldenDawn,
    /// 11 tampons « maîtrisée ».
    Notebook,
    /// 3 colliers complets.
    Necklace,
    /// Meilleure série d'au moins 30 jours.
    Streak30,
    /// 50 grilles Difficile ou Expert sans erreur ni indice.
    Flawless50,
}

impl Badge {
    pub const ALL: [Badge; 12] = [
        Badge::FullSky,
        Badge::Hedgehog100,
        Badge::Hedgehog300,
        Badge::Hedgehog1000,
        Badge::Lightning,
        Badge::GoldLightning,
        Badge::Dawn,
        Badge::GoldenDawn,
        Badge::Notebook,
        Badge::Necklace,
        Badge::Streak30,
        Badge::Flawless50,
    ];

    /// Le niveau atteint : 0 pas encore, 1 bronze (ou obtenu), 2 argent, 3 or. Et la progression
    /// (valeur, seuil suivant) pour l'afficher en chiffres.
    pub fn level(self, s: &Stats) -> (u8, u32, u32) {
        let one = |v: u32, need: u32| ((v >= need) as u8, v.min(need), need);
        match self {
            Badge::FullSky => one(s.sentier, 600),
            Badge::Hedgehog100 => one(s.solved, 100),
            Badge::Hedgehog300 => one(s.solved, 300),
            Badge::Hedgehog1000 => one(s.solved, 1000),
            Badge::Lightning => one(s.chrono_tiers, 12),
            Badge::GoldLightning => one(s.chrono_golds, 12),
            Badge::Dawn => {
                let l = if s.lucifer_won >= 30 {
                    3
                } else if s.lucifer_won >= 12 {
                    2
                } else {
                    (s.lucifer_won >= 1) as u8
                };
                let next = if s.lucifer_won < 1 { 1 } else if s.lucifer_won < 12 { 12 } else { 30 };
                (l, s.lucifer_won.min(30), next)
            }
            Badge::GoldenDawn => one(s.lucifer_first_try, 10),
            Badge::Notebook => one(s.stamps, 11),
            Badge::Necklace => one(s.necklaces, 3),
            Badge::Streak30 => one(s.best_streak, 30),
            Badge::Flawless50 => one(s.perfect_hard, 50),
        }
    }

    pub fn id(self) -> String {
        format!("insigne:{}", Badge::ALL.iter().position(|&b| b == self).unwrap())
    }
}

/// Le Carnet de déductions (verdict §4.7) : 11 cartes, les 9 techniques puis « Deux par ligne » et
/// « Piquants longs ». Une carte reçoit le tampon « maîtrisée » après 3 grilles qui l'exigent, résolues
/// sans indice.
pub const CARNET_CARDS: usize = 11;
pub const STAMP_AFTER: u32 = 3;

/// Les cartes qu'une grille exige : les techniques dont le solveur s'est servi (indices de `Tech::ALL`),
/// plus la carte de sa variante (9 : deux par ligne, 10 : piquants longs).
pub fn cards_of(uses: &[u32; 9], k: u8, knight: bool) -> Vec<usize> {
    let mut v: Vec<usize> = (0..9).filter(|&t| uses[t] > 0).collect();
    if k == 2 {
        v.push(9);
    }
    if knight {
        v.push(10);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentier() {
        assert_eq!(next_milestone(0), Some((10, "uni:geo")));
        assert_eq!(next_milestone(10), Some((20, "uni:flotte")));
        assert_eq!(next_milestone(20), Some((30, "son:flute")));
        assert_eq!(next_milestone(30), Some((40, "fx:kintsugi")));
        assert_eq!(next_milestone(600), None);
        assert!(SENTIER.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn two_keys_per_universe() {
        let base = Stats::default();
        assert!(!earned(&base).contains(&"uni:flotte".to_string()));
        assert!(earned(&base).contains(&"uni:pre".to_string()));
        // L'Atelier se gagne (10 étoiles), avant la Flotte.
        assert!(!earned(&base).contains(&"uni:geo".to_string()));
        assert!(earned(&Stats { sentier: 10, ..Default::default() }).contains(&"uni:geo".to_string()));
        let by_stars = Stats { sentier: 20, ..Default::default() };
        let by_trial = Stats { trial: true, ..Default::default() };
        assert!(earned(&by_stars).contains(&"uni:flotte".to_string()));
        assert!(earned(&by_trial).contains(&"uni:flotte".to_string()));
        let by_gold = Stats { golds: 10, ..Default::default() };
        assert!(earned(&by_gold).contains(&"uni:jardin".to_string()));
        assert!(!earned(&by_gold).contains(&"uni:flotte".to_string()));
    }

    #[test]
    fn rewards() {
        let s = Stats { chrono_tiers: 5, expert_e4: true, lucifer_won: 1, ..Default::default() };
        let e = earned(&s);
        for id in ["chrono:sablier", "chrono:fantome", "piece:pre:aviateur", "piece:pre:porcepic", "fx:aube"] {
            assert!(e.contains(&id.to_string()), "{id}");
        }
        assert!(!e.contains(&"chrono:comete".to_string()));
        assert_eq!(patina_earned("flotte", 16), vec!["piece:flotte:1", "mus:flotte:1", "saison:flotte:1"]);
        assert_eq!(patina_earned("pre", 9), vec!["piece:pre:1"]);
        assert_eq!(patina_id("pre", "saison:2"), "saison:pre:2");
    }

    #[test]
    fn badges() {
        let s = Stats { lucifer_won: 12, solved: 150, ..Default::default() };
        assert_eq!(Badge::Dawn.level(&s), (2, 12, 30));
        assert_eq!(Badge::Hedgehog100.level(&s).0, 1);
        assert_eq!(Badge::Hedgehog300.level(&s), (0, 150, 300));
        assert_eq!(Badge::ALL.len(), 12);
        assert_eq!(Badge::Flawless50.id(), "insigne:11");
    }

    #[test]
    fn carnet() {
        let mut uses = [0u32; 9];
        uses[0] = 3;
        uses[5] = 1;
        assert_eq!(cards_of(&uses, 2, false), vec![0, 5, 9]);
        assert_eq!(cards_of(&uses, 1, true), vec![0, 5, 10]);
    }
}
