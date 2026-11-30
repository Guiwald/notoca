//! Défi du jour (verdict §5) : la même grille pour tout le monde, choisie par la date, dans une liste fixée
//! d'avance (`assets/daily.json`). La liste ne fait que s'allonger : une grille déjà servie ne change jamais
//! (un test épingle son empreinte).
//!
//! Tout ce qui est règle est ici, sans écran ni horloge : le jour, la grille, le message partagé, la série
//! et ses jours de repos, le Collier du mois. L'appelant donne la date du jour.

use crate::campaign::Level;
use crate::human::Tech;
use crate::puzzle::Puzzle;
use nanoserde::DeJson;

/// `EPOCH` : le lundi de la semaine de sortie du défi (jours depuis le 1er janvier 1970), le lundi
/// 30 novembre 2026. **Ne jamais le changer** : les numéros des défis en dépendent.
pub const DAY0: u32 = 20_787;

/// Grilles embarquées : 210 semaines (environ 4 ans). Un multiple de 14 : la pente de la semaine et
/// l'alternance du dimanche survivent au retour au début.
pub const LIST_LEN: usize = 1470;

/// Le jour local (jours depuis 1970), d'après l'heure UTC et le décalage horaire en minutes.
pub fn day_of(unix_secs: f64, offset_min: i32) -> u32 {
    let local = unix_secs + offset_min as f64 * 60.0;
    (local / 86_400.0).floor().max(0.0) as u32
}

/// Jour de la semaine : 0 = lundi … 6 = dimanche (le 1er janvier 1970 était un jeudi).
pub fn weekday(day: u32) -> u32 {
    (day + 3) % 7
}

/// Numéro du défi (1 = le premier).
pub fn number(day: u32) -> u32 {
    day.saturating_sub(DAY0) + 1
}

/// Le jour d'un numéro de défi.
pub fn day_of_number(n: u32) -> u32 {
    DAY0 + n.max(1) - 1
}

/// Le profil d'une grille de la liste (verdict §5.1, la semaine en pente).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DaySpec {
    pub n: usize,
    pub k: usize,
    pub knight: bool,
    /// Technique la plus fine permise (jamais l'Impasse).
    pub max_tech: Tech,
    pub score_lo: u32,
    pub score_hi: u32,
}

/// Le profil de la grille n° `index` de la liste (0 = le défi n° 1, un lundi).
pub fn spec(index: usize) -> DaySpec {
    use Tech::*;
    let d = |n, max_tech, score_lo, score_hi| DaySpec { n, k: 1, knight: false, max_tech, score_lo, score_hi };
    let week = index / 7;
    match index % 7 {
        0 => d(6, Squeeze, 10, 30),
        1 => d(7, Squeeze, 25, 50),
        2 => d(7, Pair, 35, 60),
        3 => d(8, Pair, 45, 90),
        4 => d(9, Triple, 70, 120),
        5 => d(10, Triple, 100, 150),
        // « Deux par ligne » en 9×9 : en 8×8, il n'existe que deux placements sans contact (symétriques l'un de
        // l'autre), et la grille se reconnaît sans se déduire. Changé en v1.1, avant le premier dimanche (#7).
        _ if week % 2 == 0 => DaySpec { n: 9, k: 2, knight: false, max_tech: Pair, score_lo: 0, score_hi: 80 },
        _ => DaySpec { n: 9, k: 1, knight: true, max_tech: Pair, score_lo: 0, score_hi: 70 },
    }
}

pub fn load() -> Vec<Level> {
    Vec::<Level>::deserialize_json(include_str!("../assets/daily.json")).unwrap_or_default()
}

/// La grille du jour `day`. Au-delà de la liste, on reprend au début avec l'une des 8 symétries de la
/// grille : `((n - 1) div longueur) mod 8`.
pub fn level(list: &[Level], day: u32) -> Option<Level> {
    if list.is_empty() || day < DAY0 {
        return None;
    }
    let i = (day - DAY0) as usize;
    let l = &list[i % list.len()];
    let sym = ((i / list.len()) % 8) as u8;
    Some(Level { p: symmetry(&l.p, sym), ..l.clone() })
}

/// L'une des 8 symétries du carré (0 : l'identité ; 1 à 3 : quarts de tour ; 4 à 7 : miroirs).
pub fn symmetry(p: &Puzzle, s: u8) -> Puzzle {
    let n = p.n as usize;
    let map = |r: usize, c: usize| -> usize {
        let (r2, c2) = match s % 8 {
            0 => (r, c),
            1 => (c, n - 1 - r),
            2 => (n - 1 - r, n - 1 - c),
            3 => (n - 1 - c, r),
            4 => (r, n - 1 - c),
            5 => (n - 1 - r, c),
            6 => (c, r),
            _ => (n - 1 - c, n - 1 - r),
        };
        r2 * n + c2
    };
    let src: Vec<u8> = p.regions.bytes().collect();
    let mut reg = vec![b'a'; n * n];
    for r in 0..n {
        for c in 0..n {
            reg[map(r, c)] = src[r * n + c];
        }
    }
    let mut sol: Vec<u8> = p.solution.iter().map(|&i| map(i as usize / n, i as usize % n) as u8).collect();
    sol.sort();
    Puzzle { n: p.n, k: p.k, regions: String::from_utf8(reg).unwrap(), solution: sol, knight: p.knight }
}

/// Date du jour `day` (année, mois, jour), calendrier grégorien.
pub fn ymd(day: u32) -> (i32, u32, u32) {
    // Algorithme de Howard Hinnant (civil_from_days).
    let z = day as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((y + (m <= 2) as i64) as i32, m, d)
}

/// Jours depuis 1970 d'une date (inverse de [`ymd`]).
pub fn days_from_ymd(y: i32, m: u32, d: u32) -> u32 {
    let y = y as i64 - (m <= 2) as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as u32
}

// -------------------------------------------------------------------------------------------------
// Le message partagé (verdict §5.2)
// -------------------------------------------------------------------------------------------------

/// Ce que raconte une case du message : rien de spécial depuis la pièce précédente (🟩).
pub const MARK_CLEAN: u8 = 0;
/// Au moins une erreur depuis la pièce précédente (🟧).
pub const MARK_ERROR: u8 = 1;
/// Au moins un indice depuis la pièce précédente (🟦) ; il l'emporte sur l'erreur.
pub const MARK_HINT: u8 = 2;

/// Une partie finie du défi, telle que le message la raconte.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shared {
    pub number: u32,
    pub n: u8,
    /// 0 aucune, 1 « Deux par ligne », 2 « Piquants longs ».
    pub variant: u8,
    /// Défi rattrapé un autre jour.
    pub late: bool,
    pub secs: u32,
    /// 0 aucune, 1 bronze, 2 argent, 3 or.
    pub medal: u8,
    pub errors: u32,
    pub hints: u32,
    pub auto_cross: bool,
    /// Une marque par pièce, dans l'ordre de sa pose finale.
    pub marks: Vec<u8>,
    pub streak: u32,
}

/// Le temps en `m:ss`, ou `h:mm:ss` au-delà d'une heure.
pub fn clock(secs: u32) -> String {
    if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
    } else {
        format!("{}:{:02}", secs / 60, secs % 60)
    }
}

/// Le message, au format exact du verdict : aucune position, aucune couleur de région, aucun lien.
pub fn share_text(s: &Shared) -> String {
    let mut out = format!("Notoca #{} · {}×{}", s.number, s.n, s.n);
    match s.variant {
        1 => out.push_str(" ×2"),
        2 => out.push_str(" 🦔"),
        _ => {}
    }
    if s.late {
        out.push_str(" ⏳");
    }
    out.push_str("\n⏱ ");
    out.push_str(&clock(s.secs));
    match s.medal {
        3 => out.push_str(" 🥇"),
        2 => out.push_str(" 🥈"),
        1 => out.push_str(" 🥉"),
        _ => {}
    }
    out.push_str(&format!(" · ❌ {} · 💡 {}", s.errors, s.hints));
    if s.auto_cross {
        out.push_str(" · 🪄");
    }
    for (i, &m) in s.marks.iter().enumerate() {
        if i % 10 == 0 {
            out.push('\n');
        }
        out.push_str(match m {
            MARK_HINT => "🟦",
            MARK_ERROR => "🟧",
            _ => "🟩",
        });
    }
    if s.streak >= 2 && !s.late {
        out.push_str(&format!("\n🔥 {}", s.streak));
    }
    out
}

/// Le journal des poses, pour les cases du message : chaque pièce juste, à sa pose finale, avec ce qui
/// s'est passé depuis la pièce précédente.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlaceLog {
    /// (case, marque), dans l'ordre de pose finale.
    pub entries: Vec<(u8, u8)>,
    errors_seen: u32,
    hints_seen: u32,
}

impl PlaceLog {
    /// Une pièce juste vient d'être posée en `cell` ; `errors` et `hints` sont les totaux de la partie.
    pub fn placed(&mut self, cell: usize, errors: u32, hints: u32) {
        let mark = if hints > self.hints_seen {
            MARK_HINT
        } else if errors > self.errors_seen {
            MARK_ERROR
        } else {
            MARK_CLEAN
        };
        self.errors_seen = errors;
        self.hints_seen = hints;
        self.entries.retain(|e| e.0 as usize != cell);
        self.entries.push((cell as u8, mark));
    }

    /// Les marques, dans l'ordre (seulement les pièces encore posées dans `stars`).
    pub fn marks(&self, stars: crate::puzzle::Bits) -> Vec<u8> {
        self.entries.iter().filter(|e| stars & crate::puzzle::bit(e.0 as usize) != 0).map(|e| e.1).collect()
    }

    /// Mise à plat pour la sauvegarde : case, marque, case, marque…, puis les deux totaux vus.
    pub fn flat(&self) -> Vec<u8> {
        let mut v: Vec<u8> = self.entries.iter().flat_map(|e| [e.0, e.1]).collect();
        v.push(self.errors_seen.min(255) as u8);
        v.push(self.hints_seen.min(255) as u8);
        v
    }

    pub fn from_flat(v: &[u8]) -> PlaceLog {
        if v.len() < 2 || v.len() % 2 != 0 {
            return PlaceLog::default();
        }
        let (body, tail) = v.split_at(v.len() - 2);
        PlaceLog { entries: body.chunks(2).map(|c| (c[0], c[1])).collect(), errors_seen: tail[0] as u32, hints_seen: tail[1] as u32 }
    }
}

// -------------------------------------------------------------------------------------------------
// La série (verdict §5.3)
// -------------------------------------------------------------------------------------------------

/// La série du jour, recalculée depuis l'historique (rien à stocker, rien à corrompre).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Streak {
    pub current: u32,
    pub best: u32,
    /// Jours de repos en réserve (2 au plus).
    pub rests: u32,
}

/// `on_time` : les jours dont le défi a été fini le jour même, à la date locale (dans n'importe quel ordre).
///
/// - un jour compté augmente la série ; chaque multiple de 7 rapporte un jour de repos (2 en réserve au plus) ;
/// - un jour manqué consomme un repos s'il y en a (la série ne bouge pas), sinon la remet à 0 ;
/// - aujourd'hui, pas encore joué, ne casse rien.
pub fn streak(on_time: &[u32], today: u32) -> Streak {
    let mut days: Vec<u32> = on_time.iter().copied().filter(|&d| d <= today).collect();
    days.sort();
    days.dedup();
    let mut st = Streak::default();
    let Some(&first) = days.first() else { return st };
    let mut k = 0;
    for d in first..=today {
        if k < days.len() && days[k] == d {
            k += 1;
            st.current += 1;
            st.best = st.best.max(st.current);
            if st.current % 7 == 0 {
                st.rests = (st.rests + 1).min(2);
            }
        } else if d == today {
            // Pas encore joué aujourd'hui : rien ne casse.
        } else if st.rests > 0 {
            st.rests -= 1;
        } else {
            st.current = 0;
        }
    }
    st
}

// -------------------------------------------------------------------------------------------------
// Le Collier du mois (verdict §5.4)
// -------------------------------------------------------------------------------------------------

/// Une perle du collier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pearl {
    /// Pas encore joué (aujourd'hui ou plus tard).
    Empty,
    /// Défi fini le jour même, à la couleur de sa médaille (0 sans médaille … 3 or).
    Shiny(u8),
    /// Défi rattrapé un autre jour : perle mate.
    Matte(u8),
    /// Jour passé sans défi fini : un nœud.
    Knot,
}

/// Perles nécessaires pour qu'un collier entre dans la Vitrine.
pub const NECKLACE_FULL: usize = 20;

/// Le collier du mois `(y, m)` : une perle par jour depuis le 1er (ou depuis le premier défi).
/// `results` : (jour du défi, médaille, rattrapé).
pub fn necklace(y: i32, m: u32, results: &[(u32, u8, bool)], today: u32) -> Vec<Pearl> {
    let first = days_from_ymd(y, m, 1);
    let next = if m == 12 { days_from_ymd(y + 1, 1, 1) } else { days_from_ymd(y, m + 1, 1) };
    (first.max(DAY0)..next)
        .map(|d| match results.iter().find(|r| r.0 == d) {
            Some(&(_, medal, false)) => Pearl::Shiny(medal),
            Some(&(_, medal, true)) => Pearl::Matte(medal),
            None if d < today => Pearl::Knot,
            None => Pearl::Empty,
        })
        .collect()
}

/// Nombre de perles (brillantes et mates) d'un collier.
pub fn pearls(neck: &[Pearl]) -> usize {
    neck.iter().filter(|p| matches!(p, Pearl::Shiny(_) | Pearl::Matte(_))).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen;
    use crate::human;

    #[test]
    fn dates() {
        assert_eq!(ymd(DAY0), (2026, 11, 30));
        assert_eq!(weekday(DAY0), 0, "le défi n° 1 est un lundi");
        assert_eq!(ymd(0), (1970, 1, 1));
        assert_eq!(day_of(DAY0 as f64 * 86_400.0 + 3600.0, 60), DAY0);
        assert_eq!(day_of(DAY0 as f64 * 86_400.0 - 1800.0, 60), DAY0);
        assert_eq!(number(DAY0), 1);
        assert_eq!(day_of_number(131), DAY0 + 130);
        for d in [0, DAY0, DAY0 + 400, 30_000] {
            let (y, m, dd) = ymd(d);
            assert_eq!(days_from_ymd(y, m, dd), d);
        }
        // Jour 131 : un vendredi ; jour 133 : le dimanche de la semaine 18 (paire), « Deux par ligne ».
        assert_eq!(weekday(day_of_number(131)), 4);
        assert_eq!(weekday(day_of_number(133)), 6);
        assert_eq!(spec(132).k, 2);
        assert!(spec(6 + 7).knight);
    }

    /// Les deux exemples du verdict §5.2, à l'octet près.
    #[test]
    fn share_matches_the_verdict() {
        let mut fri = Shared { number: 131, n: 9, secs: 167, medal: 2, errors: 1, hints: 0, streak: 12, ..Default::default() };
        fri.marks = vec![0, 0, 0, 1, 0, 0, 0, 0, 0];
        assert_eq!(share_text(&fri), "Notoca #131 · 9×9\n⏱ 2:47 🥈 · ❌ 1 · 💡 0\n🟩🟩🟩🟧🟩🟩🟩🟩🟩\n🔥 12");
        let mut sun = Shared { number: 133, n: 8, variant: 1, secs: 365, medal: 0, errors: 0, hints: 2, auto_cross: true, streak: 14, ..Default::default() };
        sun.marks = vec![0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(share_text(&sun), "Notoca #133 · 8×8 ×2\n⏱ 6:05 · ❌ 0 · 💡 2 · 🪄\n🟩🟩🟦🟩🟩🟩🟩🟦🟩🟩\n🟩🟩🟩🟩🟩🟩\n🔥 14");
    }

    #[test]
    fn share_details() {
        let s = Shared { number: 7, n: 9, variant: 2, late: true, secs: 3725, medal: 3, streak: 9, marks: vec![0; 9], ..Default::default() };
        let t = share_text(&s);
        assert!(t.starts_with("Notoca #7 · 9×9 🦔 ⏳\n⏱ 1:02:05 🥇 · ❌ 0 · 💡 0\n"));
        assert!(!t.contains('🔥'), "pas de série pour un défi rattrapé");
        let one = Shared { streak: 1, marks: vec![0; 6], n: 6, number: 1, ..Default::default() };
        assert!(!share_text(&one).contains('🔥'));
        assert!(!t.contains("http"));
    }

    #[test]
    fn place_log() {
        let mut log = PlaceLog::default();
        log.placed(3, 0, 0);
        log.placed(9, 1, 0);
        log.placed(14, 2, 1);
        // La pièce 3, enlevée puis reposée sans rien entre-temps : elle passe à la fin, propre.
        log.placed(3, 2, 1);
        assert_eq!(log.entries, vec![(9, MARK_ERROR), (14, MARK_HINT), (3, MARK_CLEAN)]);
        let stars = crate::puzzle::bit(3) | crate::puzzle::bit(14);
        assert_eq!(log.marks(stars), vec![MARK_HINT, MARK_CLEAN]);
        assert_eq!(PlaceLog::from_flat(&log.flat()), log);
        assert_eq!(PlaceLog::from_flat(&[]), PlaceLog::default());
    }

    #[test]
    fn streak_and_rests() {
        let d0 = 1000;
        // Sept jours d'affilée : série 7, un repos.
        let week: Vec<u32> = (d0..d0 + 7).collect();
        assert_eq!(streak(&week, d0 + 6), Streak { current: 7, best: 7, rests: 1 });
        // Aujourd'hui pas encore joué : rien ne casse.
        assert_eq!(streak(&week, d0 + 7).current, 7);
        // Un jour manqué est couvert par le repos, sans augmenter la série.
        let mut v = week.clone();
        v.push(d0 + 8);
        assert_eq!(streak(&v, d0 + 8), Streak { current: 8, best: 8, rests: 0 });
        // Deux jours manqués avec un seul repos : la série retombe, la meilleure reste.
        let mut v = week.clone();
        v.push(d0 + 9);
        assert_eq!(streak(&v, d0 + 9), Streak { current: 1, best: 7, rests: 0 });
        // Les repos plafonnent à 2.
        let long: Vec<u32> = (d0..d0 + 28).collect();
        assert_eq!(streak(&long, d0 + 27).rests, 2);
        assert_eq!(streak(&[], d0), Streak::default());
    }

    #[test]
    fn necklace_pearls() {
        let dec1 = days_from_ymd(2026, 12, 1);
        let res = [(dec1, 3, false), (dec1 + 1, 1, true), (dec1 + 3, 0, false)];
        let neck = necklace(2026, 12, &res, dec1 + 5);
        assert_eq!(neck.len(), 31);
        assert_eq!(neck[0], Pearl::Shiny(3));
        assert_eq!(neck[1], Pearl::Matte(1));
        assert_eq!(neck[2], Pearl::Knot);
        assert_eq!(neck[3], Pearl::Shiny(0));
        assert_eq!(neck[5], Pearl::Empty);
        assert_eq!(pearls(&neck), 3);
        // Le mois du premier défi commence au premier défi.
        assert_eq!(necklace(2026, 11, &[], DAY0).len(), 1);
    }

    #[test]
    fn symmetries_keep_the_grid_valid() {
        let l = &crate::campaign::load(crate::campaign::Skill::Medium)[12];
        for s in 0..8 {
            let p = symmetry(&l.p, s);
            assert!(gen::check(&p), "symétrie {s}");
            assert!(human::grade(&p.geom(), Tech::Contradiction).solved);
        }
        assert_eq!(symmetry(&l.p, 0), l.p);
    }

    /// La liste embarquée : sa longueur, le profil de chaque jour, et son empreinte. Elle ne change jamais :
    /// on ne fait que l'allonger (l'empreinte des 1 470 premières grilles reste alors la même).
    #[test]
    fn embedded_list_is_frozen() {
        let list = load();
        assert!(list.len() >= LIST_LEN);
        for (i, l) in list.iter().enumerate() {
            let sp = spec(i);
            assert_eq!((l.p.n as usize, l.p.k as usize, l.p.knight), (sp.n, sp.k, sp.knight), "défi {}", i + 1);
            assert!(l.hardest() <= sp.max_tech, "défi {}", i + 1);
            assert!(l.score >= sp.score_lo && l.score <= sp.score_hi, "défi {} : score {}", i + 1, l.score);
        }
        assert_eq!(pin(&list[..LIST_LEN]), PINNED, "la liste du défi a changé");
    }

    /// Chaque grille de la liste est valide (solution unique), sans Impasse, et sa mesure est exacte.
    #[test]
    fn embedded_list_is_sound() {
        for (i, l) in load().iter().enumerate() {
            assert!(gen::check(&l.p), "défi {}", i + 1);
            let gr = human::grade(&l.p.geom(), Tech::Contradiction);
            assert!(gr.solved && gr.score == l.score, "défi {}", i + 1);
            assert_eq!(gr.uses_of(Tech::Contradiction), 0, "défi {}", i + 1);
        }
    }

    pub fn pin(list: &[Level]) -> u64 {
        fn fnv(b: &[u8]) -> u64 {
            b.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3))
        }
        let mut text = String::new();
        for l in list {
            text.push_str(&format!("{}|{}|{}|{}|{:?};", l.p.n, l.p.k, l.p.knight, l.p.regions, l.p.solution));
        }
        fnv(text.as_bytes())
    }

    /// Empreinte des 1 470 premières grilles (voir `embedded_list_is_frozen`). v1.1 (30/11/2026) : les 105 dimanches « Deux par ligne » passent de 8×8
    /// à 9×9 (en 8×8, deux placements seulement : la grille se reconnaissait sans se déduire) ; les 1 365
    /// autres grilles n'ont pas bougé. Avant : 2675546400814007145.
    const PINNED: u64 = 16496771699508104993;
}
