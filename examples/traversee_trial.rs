//! Essai au générateur pour la Traversée (docs/idees/roguelike/verdict.md, §4.2, §4.3, §4.6, §6 étape 0).
//!
//! Mesure sur 10 fils :
//! 1. Pour chaque profil de la Traversée (par cran et par type de case : Repos, Grille / « ? », Pacte,
//!    Ardue, Gardien — dont les profils « technique exigée deux fois » en 6×6 à 9×9 marqués ⚗), le débit
//!    en bonnes grilles par minute, la distribution des scores (p10/p50/p90) et le poids JSON d'une grille.
//! 2. Pour chaque profil Étude (dont les petites grilles 5×5 et 6×6 pour Confinement et Étouffement), le
//!    rendement des études (solveur humain arrêté à la pièce suivante sans rien de plus dur que la
//!    technique visée), le débit par minute et le nombre de pas pondérés.
//! 3. Le contrôle de référence sur les 530 grilles embarquées (recoupement du verdict §2.2), le poids
//!    estimé des réserves (60 grilles par profil) et un sondage rapide de la queue du Papier sur les
//!    gardiens.
//!
//! Usage :
//!   `cargo run --release --example traversee_trial [secondes par profil] [filtre de nom…]`
//! Par défaut : 40 s par profil, tous les profils. Sortie Markdown sur stdout.

use nanoserde::SerJson;
use regions::campaign::{self, Level, Skill};
use regions::gen;
use regions::human::{self, Grade, State, Tech};
use regions::puzzle::{bit, cells, count, Geom, Puzzle, Unit};
use regions::rng::Rng;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const THREADS: u64 = 10;
const RESERVE_PER_PROFILE: usize = 60;
const BYTES_SAMPLE_PER_THREAD: u64 = 200;
const PAPIER_SAMPLE_PER_THREAD: usize = 4;
const PAPIER_PROBES_PER_GRID: usize = 3;
const HIST_CAP: usize = 2048;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CaseKind {
    Repos,
    Grille,
    GrilleMystery,
    Pacte,
    Ardue,
    Gardien,
    Etude,
}

impl CaseKind {
    fn label(self) -> &'static str {
        match self {
            CaseKind::Repos => "Repos",
            CaseKind::Grille => "Grille",
            CaseKind::GrilleMystery => "Grille (« ? »)",
            CaseKind::Pacte => "Pacte",
            CaseKind::Ardue => "Ardue",
            CaseKind::Gardien => "Gardien",
            CaseKind::Etude => "Étude",
        }
    }
}

#[derive(Clone, Copy)]
struct Profile {
    name: &'static str,
    crans: &'static str,
    kind: CaseKind,
    /// Marqué ⚗ dans le verdict (profil nouveau à mesurer en priorité).
    to_measure: bool,
    sizes: (usize, usize),
    k: usize,
    knight: bool,
    /// Technique la plus fine exigée (au moins) et autorisée (au plus).
    /// Pour une Étude : `max_tech` sert de plafond au générateur (`Contradiction`) et `study_target`
    /// fixe la technique visée.
    min_tech: Tech,
    max_tech: Tech,
    score: (u32, u32),
    /// Emplois minimums de `max_tech` (2 pour les profils « exigée deux fois » ⚗, 1 pour la Porte).
    min_uses_of_max: u32,
    /// Pour les profils Étude : la technique visée à partir de son premier emploi.
    study_target: Option<Tech>,
}

/// Histogramme exact à mémoire constante pour les scores et comptes de pas.
#[derive(Clone)]
struct Hist {
    bins: Vec<u64>,
    overflow: Vec<u32>,
    total: u64,
}

impl Hist {
    fn new() -> Self {
        Self { bins: vec![0; HIST_CAP], overflow: Vec::new(), total: 0 }
    }

    fn push(&mut self, v: u32) {
        let idx = v as usize;
        if idx < HIST_CAP {
            self.bins[idx] += 1;
        } else {
            self.overflow.push(v);
        }
        self.total += 1;
    }

    fn merge(&mut self, mut other: Self) {
        for (a, b) in self.bins.iter_mut().zip(other.bins.iter()) {
            *a += *b;
        }
        self.overflow.append(&mut other.overflow);
        self.total += other.total;
    }

    /// Même convention d'indice que `examples/trial.rs` : `((len - 1) * f) as usize`.
    fn quantile(&mut self, f: f64) -> Option<u32> {
        if self.total == 0 {
            return None;
        }
        let target = ((((self.total - 1) as f64) * f) as u64).min(self.total - 1);
        let mut acc = 0u64;
        for (v, &c) in self.bins.iter().enumerate() {
            if c == 0 {
                continue;
            }
            if acc + c > target {
                return Some(v as u32);
            }
            acc += c;
        }
        self.overflow.sort_unstable();
        let idx = (target - acc) as usize;
        self.overflow.get(idx).copied()
    }
}

struct ThreadStats {
    made: u64,
    good: u64,
    all_scores: Hist,
    good_scores: Hist,
    good_bytes_sum: u64,
    good_bytes_n: u64,
    try_bytes_sum: u64,
    try_bytes_n: u64,
    study_appeared: u64,
    study_steps: Hist,
    study_pieces_left: Hist,
    papier_sample: Vec<Puzzle>,
}

impl ThreadStats {
    fn new() -> Self {
        Self {
            made: 0,
            good: 0,
            all_scores: Hist::new(),
            good_scores: Hist::new(),
            good_bytes_sum: 0,
            good_bytes_n: 0,
            try_bytes_sum: 0,
            try_bytes_n: 0,
            study_appeared: 0,
            study_steps: Hist::new(),
            study_pieces_left: Hist::new(),
            papier_sample: Vec::new(),
        }
    }

    fn merge(&mut self, mut other: Self) {
        self.made += other.made;
        self.good += other.good;
        self.all_scores.merge(other.all_scores);
        self.good_scores.merge(other.good_scores);
        self.good_bytes_sum += other.good_bytes_sum;
        self.good_bytes_n += other.good_bytes_n;
        self.try_bytes_sum += other.try_bytes_sum;
        self.try_bytes_n += other.try_bytes_n;
        self.study_appeared += other.study_appeared;
        self.study_steps.merge(other.study_steps);
        self.study_pieces_left.merge(other.study_pieces_left);
        self.papier_sample.append(&mut other.papier_sample);
    }
}

#[derive(Clone, Copy, Debug)]
struct StudyOutcome {
    appeared: bool,
    valid: bool,
    weighted_steps: u32,
    pieces_left: u32,
}

#[derive(Clone, Copy, Debug)]
struct PapierProbe {
    detected: bool,
    max_tech: Tech,
    weighted_steps: u32,
}

struct ProfileSummary {
    profile: Profile,
    avg_bytes: f64,
    good_per_min: f64,
    papier_sample: Vec<Puzzle>,
}

fn tech_fr(t: Tech) -> &'static str {
    match t {
        Tech::Neighbors => "Voisines",
        Tech::Complete => "Complète",
        Tech::LastCells => "Dern. cases",
        Tech::Confined => "Confinement",
        Tech::Squeeze => "Étouffement",
        Tech::Pair => "Paire",
        Tech::Triple => "Triplet",
        Tech::Quad => "Quadruplet",
        Tech::Contradiction => "Impasse",
    }
}

fn exige_fr(t: Tech) -> &'static str {
    match t {
        Tech::Pair | Tech::Contradiction => "exigée",
        _ => "exigé",
    }
}

fn rules_summary(p: &Profile) -> String {
    let size = if p.sizes.0 == p.sizes.1 {
        format!("{}×{}", p.sizes.0, p.sizes.0)
    } else {
        format!("{}×{}–{}×{}", p.sizes.0, p.sizes.0, p.sizes.1, p.sizes.1)
    };
    let variant = if p.k == 2 {
        " ×2"
    } else if p.knight {
        " 🦔"
    } else {
        ""
    };
    let tech = if let Some(t) = p.study_target {
        format!("étude {}", tech_fr(t))
    } else if p.min_tech == p.max_tech {
        if p.min_uses_of_max >= 2 {
            format!("{} ×{} {}", tech_fr(p.max_tech), p.min_uses_of_max, exige_fr(p.max_tech))
        } else {
            format!("{} {}", tech_fr(p.max_tech), exige_fr(p.max_tech))
        }
    } else if p.min_tech == Tech::LastCells {
        format!("≤ {}", tech_fr(p.max_tech))
    } else {
        format!("{}..{}", tech_fr(p.min_tech), tech_fr(p.max_tech))
    };
    let score = if p.score.0 == 0 && p.score.1 >= 9999 {
        String::new()
    } else if p.score.0 == 0 {
        format!(", score ≤ {}", p.score.1)
    } else {
        format!(", score {}–{}", p.score.0, p.score.1)
    };
    format!("{size}{variant}, {tech}{score}")
}

fn fits(p: &Profile, gr: &Grade) -> bool {
    let Some(h) = gr.hardest else { return false };
    gr.solved
        && h >= p.min_tech
        && h <= p.max_tech
        && gr.score >= p.score.0
        && gr.score <= p.score.1
        && gr.uses_of(p.max_tech) >= p.min_uses_of_max
}

fn level_json_bytes(pz: &Puzzle, gr: &Grade) -> usize {
    let lvl = Level {
        p: pz.clone(),
        score: gr.score,
        hardest: gr.hardest.map_or(0, |h| h.index() as u8),
    };
    lvl.serialize_json().len()
}

/// Avance le solveur humain jusqu'au premier emploi de `target`, puis continue jusqu'à la première
/// pièce posée (incluse). L'étude est valide si rien de plus dur que `target` n'est utilisé entre
/// ce premier emploi et cette pièce.
fn evaluate_study(g: &Geom, target: Tech, phase1_max: Tech) -> StudyOutcome {
    let mut st = State::default();
    let limit = 10 * g.n * g.n;
    let total_pieces = (g.n as u32) * g.k;
    let mut started = false;
    let mut pieces_left = 0u32;
    let mut weighted_steps = 0u32;

    for _ in 0..limit {
        if human::solved(g, &st) || human::broken(g, &st) {
            break;
        }
        let max_here = if started { target } else { phase1_max };
        let Some(s) = human::next_step(g, &st, max_here) else {
            break;
        };
        if !started {
            if s.tech == target {
                started = true;
                pieces_left = total_pieces.saturating_sub(count(st.stars));
            } else {
                human::apply(&mut st, &s);
                continue;
            }
        }
        if s.tech.weight() > 0 {
            weighted_steps += 1;
        }
        let placed = (s.stars & !st.stars) != 0;
        human::apply(&mut st, &s);
        if placed {
            return StudyOutcome { appeared: true, valid: true, weighted_steps, pieces_left };
        }
    }
    StudyOutcome { appeared: started, valid: false, weighted_steps, pieces_left }
}

fn respects_visible_rules(g: &Geom, st: &State, c: usize) -> bool {
    if (st.stars | st.crosses) & bit(c) != 0 {
        return false;
    }
    if g.nbr[c] & st.stars != 0 {
        return false;
    }
    let units = [
        Unit::Row(g.row_of(c) as u8),
        Unit::Col(g.col_of(c) as u8),
        Unit::Region(g.region_of[c]),
    ];
    units.iter().all(|&u| count(g.mask(u) & st.stars) < g.k)
}

/// Simule des poses fausses légales en mode Papier dans la première moitié de résolution, puis
/// propage jusqu'à `Tech::Quad` pour mesurer en combien de pas pondérés la casse devient visible.
fn probe_papier(pz: &Puzzle, probes: usize, rng: &mut Rng) -> Vec<PapierProbe> {
    let g = pz.geom();
    let sol = pz.solution_bits();
    let limit = 10 * g.n * g.n;
    let mut st = State::default();
    let mut snaps = Vec::new();
    for _ in 0..limit {
        if human::solved(&g, &st) || human::broken(&g, &st) {
            break;
        }
        snaps.push(st);
        let Some(s) = human::next_step(&g, &st, Tech::Contradiction) else {
            break;
        };
        human::apply(&mut st, &s);
    }
    if snaps.is_empty() {
        return Vec::new();
    }
    let half = (snaps.len() / 2).max(1);
    let mut out = Vec::with_capacity(probes);
    let mut tries = 0;
    while out.len() < probes && tries < probes * 6 {
        tries += 1;
        let snap = snaps[rng.below(half)];
        let wrong_legal: Vec<usize> = cells(human::cands(&g, &snap))
            .filter(|&c| (sol & bit(c)) == 0 && respects_visible_rules(&g, &snap, c))
            .collect();
        if wrong_legal.is_empty() {
            continue;
        }
        let c = *rng.pick(&wrong_legal);
        let mut t = snap;
        t.stars |= bit(c);
        let mut weighted = 0u32;
        let mut max_tech = Tech::Neighbors;
        let mut detected = false;
        let prop_limit = 4 * g.n * g.n;
        for _ in 0..prop_limit {
            if human::broken(&g, &t) {
                detected = true;
                break;
            }
            let Some(s) = human::next_step(&g, &t, Tech::Quad) else {
                break;
            };
            if s.tech > max_tech {
                max_tech = s.tech;
            }
            if s.tech.weight() > 0 {
                weighted += 1;
            }
            human::apply(&mut t, &s);
        }
        if !detected && human::broken(&g, &t) {
            detected = true;
        }
        out.push(PapierProbe { detected, max_tech, weighted_steps: weighted });
    }
    out
}

fn fmt_rate(rate: f64) -> String {
    if rate >= 100.0 {
        format!("{:.0}", rate)
    } else if rate >= 10.0 {
        format!("{:.1}", rate)
    } else {
        format!("{:.2}", rate)
    }
}

fn fmt_time_for_reserve(rate_per_min: f64) -> String {
    if rate_per_min <= 0.0 {
        return String::from("∞ ⚠");
    }
    let mins = RESERVE_PER_PROFILE as f64 / rate_per_min;
    if mins < 1.0 / 60.0 {
        String::from("< 1 s")
    } else if mins < 1.0 {
        format!("{:.0} s", mins * 60.0)
    } else if mins <= 60.0 {
        format!("{:.1} min", mins)
    } else {
        format!("{:.1} h ⚠", mins / 60.0)
    }
}

fn fmt_p10_p50_p90(h: &mut Hist) -> String {
    if h.total == 0 {
        String::from("—")
    } else {
        format!(
            "{}/{}/{}",
            h.quantile(0.1).unwrap_or(0),
            h.quantile(0.5).unwrap_or(0),
            h.quantile(0.9).unwrap_or(0),
        )
    }
}

fn fmt_p50_p90(h: &mut Hist) -> String {
    if h.total == 0 {
        String::from("—")
    } else {
        format!("{}/{}", h.quantile(0.5).unwrap_or(0), h.quantile(0.9).unwrap_or(0))
    }
}

fn fmt_p50(h: &mut Hist) -> String {
    if h.total == 0 {
        String::from("—")
    } else {
        format!("{}", h.quantile(0.5).unwrap_or(0))
    }
}

fn fmt_pct(num: u64, den: u64) -> String {
    if den == 0 {
        String::from("—")
    } else {
        format!("{:.1} %", 100.0 * num as f64 / den as f64)
    }
}

fn fmt_bytes(stats: &ThreadStats) -> (String, f64) {
    if stats.good_bytes_n > 0 {
        let avg = stats.good_bytes_sum as f64 / stats.good_bytes_n as f64;
        (format!("{:.0}", avg), avg)
    } else if stats.try_bytes_n > 0 {
        let avg = stats.try_bytes_sum as f64 / stats.try_bytes_n as f64;
        (format!("~{:.0}", avg), avg)
    } else {
        (String::from("—"), 0.0)
    }
}

fn run_profile(p: Profile, idx: usize, secs: u64) -> (ThreadStats, f64) {
    let stop = Arc::new(AtomicBool::new(false));
    let t0 = Instant::now();
    let threads: Vec<_> = (0..THREADS)
        .map(|th| {
            let stop = stop.clone();
            let seed = 0x7A7E_55EEu64.wrapping_add(idx as u64 * 1_000_003).wrapping_add(th * 7919);
            std::thread::spawn(move || {
                let mut rng = Rng::new(seed);
                let mut st = ThreadStats::new();
                while !stop.load(Ordering::Relaxed) {
                    let n = rng.range(p.sizes.0 as i32, p.sizes.1 as i32) as usize;
                    let (pz, gr) = gen::generate_rules(n, p.k, p.knight, rng.f32(), p.max_tech, &mut rng);
                    let (pz, gr) = if p.study_target.is_none() && !fits(&p, &gr) && gr.score < p.score.0 {
                        gen::harden(&pz, p.max_tech, p.score.1, 120, &mut rng)
                    } else {
                        (pz, gr)
                    };
                    st.made += 1;
                    st.all_scores.push(gr.score);
                    if st.try_bytes_n < 50 {
                        st.try_bytes_sum += level_json_bytes(&pz, &gr) as u64;
                        st.try_bytes_n += 1;
                    }

                    let is_good = if let Some(target) = p.study_target {
                        if gr.uses_of(target) > 0 {
                            let outcome = evaluate_study(&pz.geom(), target, p.max_tech);
                            if outcome.appeared {
                                st.study_appeared += 1;
                            }
                            if outcome.valid {
                                st.study_steps.push(outcome.weighted_steps);
                                st.study_pieces_left.push(outcome.pieces_left);
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    } else {
                        fits(&p, &gr)
                    };

                    if is_good {
                        st.good += 1;
                        st.good_scores.push(gr.score);
                        if st.good_bytes_n < BYTES_SAMPLE_PER_THREAD {
                            st.good_bytes_sum += level_json_bytes(&pz, &gr) as u64;
                            st.good_bytes_n += 1;
                        }
                        if p.kind == CaseKind::Gardien && st.papier_sample.len() < PAPIER_SAMPLE_PER_THREAD {
                            st.papier_sample.push(pz);
                        }
                    }
                }
                st
            })
        })
        .collect();

    std::thread::sleep(Duration::from_secs(secs));
    stop.store(true, Ordering::Relaxed);
    let mut merged = ThreadStats::new();
    for t in threads {
        merged.merge(t.join().unwrap());
    }
    let elapsed_min = t0.elapsed().as_secs_f64().max(1e-9) / 60.0;
    (merged, elapsed_min)
}

fn traversee_profiles() -> Vec<Profile> {
    use CaseKind::*;
    use Tech::*;
    vec![
        // --- Repos (respiration de la v1 §8.1, croix automatiques imposées) ---
        Profile { name: "repos-c1", crans: "1", kind: Repos, to_measure: false, sizes: (5, 6), k: 1, knight: false, min_tech: LastCells, max_tech: Confined, score: (5, 22), min_uses_of_max: 0, study_target: None },
        Profile { name: "repos-c2-c4", crans: "2–4", kind: Repos, to_measure: false, sizes: (6, 7), k: 1, knight: false, min_tech: LastCells, max_tech: Squeeze, score: (15, 35), min_uses_of_max: 0, study_target: None },
        Profile { name: "repos-c5", crans: "5", kind: Repos, to_measure: false, sizes: (7, 7), k: 1, knight: false, min_tech: LastCells, max_tech: Squeeze, score: (20, 45), min_uses_of_max: 0, study_target: None },
        Profile { name: "repos-c6-c10", crans: "6–10", kind: Repos, to_measure: false, sizes: (8, 8), k: 1, knight: false, min_tech: LastCells, max_tech: Pair, score: (35, 65), min_uses_of_max: 0, study_target: None },

        // --- Grille (et « ? » dès le cran 6) ---
        Profile { name: "grille-c1", crans: "1", kind: Grille, to_measure: false, sizes: (6, 7), k: 1, knight: false, min_tech: LastCells, max_tech: Squeeze, score: (15, 45), min_uses_of_max: 0, study_target: None },
        Profile { name: "grille-c2-c3", crans: "2–3", kind: Grille, to_measure: false, sizes: (7, 8), k: 1, knight: false, min_tech: LastCells, max_tech: Pair, score: (30, 65), min_uses_of_max: 0, study_target: None },
        Profile { name: "grille-c4-c5", crans: "4–5", kind: Grille, to_measure: false, sizes: (8, 9), k: 1, knight: false, min_tech: LastCells, max_tech: Pair, score: (50, 90), min_uses_of_max: 0, study_target: None },
        Profile { name: "grille-c6-c10", crans: "6–10", kind: GrilleMystery, to_measure: false, sizes: (10, 10), k: 1, knight: false, min_tech: LastCells, max_tech: Triple, score: (75, 125), min_uses_of_max: 0, study_target: None },

        // --- Pacte (une Grille sous handicap : sans indice ou erreurs ×2, toujours sans Impasse) ---
        Profile { name: "pacte-c1", crans: "1", kind: Pacte, to_measure: false, sizes: (7, 7), k: 1, knight: false, min_tech: Confined, max_tech: Squeeze, score: (20, 45), min_uses_of_max: 0, study_target: None },
        Profile { name: "pacte-c2-c4", crans: "2–4", kind: Pacte, to_measure: false, sizes: (8, 8), k: 1, knight: false, min_tech: Squeeze, max_tech: Pair, score: (40, 75), min_uses_of_max: 0, study_target: None },
        Profile { name: "pacte-c5", crans: "5", kind: Pacte, to_measure: false, sizes: (9, 9), k: 1, knight: false, min_tech: Squeeze, max_tech: Pair, score: (55, 95), min_uses_of_max: 0, study_target: None },
        Profile { name: "pacte-c6-c10", crans: "6–10", kind: Pacte, to_measure: false, sizes: (10, 10), k: 1, knight: false, min_tech: Pair, max_tech: Triple, score: (80, 130), min_uses_of_max: 0, study_target: None },

        // --- Ardue (exige la technique haute du cran) ---
        Profile { name: "ardue-c1", crans: "1", kind: Ardue, to_measure: false, sizes: (6, 7), k: 1, knight: false, min_tech: Squeeze, max_tech: Squeeze, score: (22, 50), min_uses_of_max: 1, study_target: None },
        Profile { name: "ardue-c2-c4", crans: "2–4", kind: Ardue, to_measure: false, sizes: (8, 8), k: 1, knight: false, min_tech: Pair, max_tech: Pair, score: (40, 75), min_uses_of_max: 1, study_target: None },
        Profile { name: "ardue-c5", crans: "5", kind: Ardue, to_measure: false, sizes: (9, 9), k: 1, knight: false, min_tech: Triple, max_tech: Triple, score: (60, 110), min_uses_of_max: 1, study_target: None },
        Profile { name: "ardue-c6-c7", crans: "6–7", kind: Ardue, to_measure: false, sizes: (10, 10), k: 1, knight: false, min_tech: Triple, max_tech: Quad, score: (85, 135), min_uses_of_max: 0, study_target: None },
        Profile { name: "ardue-c8-c10", crans: "8–10", kind: Ardue, to_measure: true, sizes: (10, 10), k: 1, knight: false, min_tech: Quad, max_tech: Quad, score: (90, 150), min_uses_of_max: 1, study_target: None },

        // --- Gardiens (crans 1 à 10 ; crans 9–10 reprennent ceux du cran 8 avec handicap d'outil/flammes) ---
        // Profils « carte du Carnet » (technique exigée deux fois) en 6×6 à 9×9 marqués ⚗ :
        Profile { name: "gardien-c1-conf-x2-6", crans: "1 (G.I)", kind: Gardien, to_measure: true, sizes: (6, 6), k: 1, knight: false, min_tech: Confined, max_tech: Confined, score: (12, 35), min_uses_of_max: 2, study_target: None },
        Profile { name: "gardien-c1-etouf-x2-7", crans: "1–3 (G.II/III)", kind: Gardien, to_measure: true, sizes: (7, 7), k: 1, knight: false, min_tech: Squeeze, max_tech: Squeeze, score: (22, 55), min_uses_of_max: 2, study_target: None },
        Profile { name: "gardien-c2-paire-x2-8", crans: "2–4 (G.III)", kind: Gardien, to_measure: true, sizes: (8, 8), k: 1, knight: false, min_tech: Pair, max_tech: Pair, score: (40, 85), min_uses_of_max: 2, study_target: None },
        Profile { name: "gardien-c5-triplet-x2-9", crans: "5 (var. ⚗)", kind: Gardien, to_measure: true, sizes: (9, 9), k: 1, knight: false, min_tech: Triple, max_tech: Triple, score: (80, 140), min_uses_of_max: 2, study_target: None },
        // Gardiens à profil prouvé au générateur (verdict §4.3) :
        Profile { name: "gardien-c3-x2-8", crans: "3–10 (G.I)", kind: Gardien, to_measure: false, sizes: (8, 8), k: 2, knight: false, min_tech: LastCells, max_tech: Pair, score: (0, 60), min_uses_of_max: 0, study_target: None },
        Profile { name: "gardien-c4-cavalier-9", crans: "4–10 (G.II)", kind: Gardien, to_measure: false, sizes: (9, 9), k: 1, knight: true, min_tech: LastCells, max_tech: Pair, score: (0, 70), min_uses_of_max: 0, study_target: None },
        Profile { name: "gardien-c5-epreuve-9", crans: "5–6 (G.III)", kind: Gardien, to_measure: false, sizes: (9, 9), k: 1, knight: false, min_tech: Triple, max_tech: Triple, score: (100, 120), min_uses_of_max: 1, study_target: None },
        Profile { name: "gardien-c7-tour-11", crans: "7 (G.III)", kind: Gardien, to_measure: false, sizes: (11, 11), k: 1, knight: false, min_tech: LastCells, max_tech: Triple, score: (0, 130), min_uses_of_max: 0, study_target: None },
        Profile { name: "gardien-c8-porte-11", crans: "8–10 (G.III)", kind: Gardien, to_measure: false, sizes: (11, 11), k: 1, knight: false, min_tech: Contradiction, max_tech: Contradiction, score: (0, 9999), min_uses_of_max: 1, study_target: None },

        // --- Études (grilles aléatoires : rendement jusqu'à la pièce suivante sans technique > cible) ---
        Profile { name: "etude-c1-conf-5", crans: "1+", kind: Etude, to_measure: true, sizes: (5, 5), k: 1, knight: false, min_tech: LastCells, max_tech: Contradiction, score: (0, 9999), min_uses_of_max: 0, study_target: Some(Confined) },
        Profile { name: "etude-c1-conf-6", crans: "1+", kind: Etude, to_measure: true, sizes: (6, 6), k: 1, knight: false, min_tech: LastCells, max_tech: Contradiction, score: (0, 9999), min_uses_of_max: 0, study_target: Some(Confined) },
        Profile { name: "etude-c1-etouf-6", crans: "1+", kind: Etude, to_measure: true, sizes: (6, 6), k: 1, knight: false, min_tech: LastCells, max_tech: Contradiction, score: (0, 9999), min_uses_of_max: 0, study_target: Some(Squeeze) },
        Profile { name: "etude-c2-paire-8", crans: "2+", kind: Etude, to_measure: false, sizes: (8, 8), k: 1, knight: false, min_tech: LastCells, max_tech: Contradiction, score: (0, 9999), min_uses_of_max: 0, study_target: Some(Pair) },
        Profile { name: "etude-c5-triplet-9", crans: "5+", kind: Etude, to_measure: false, sizes: (9, 9), k: 1, knight: false, min_tech: LastCells, max_tech: Contradiction, score: (0, 9999), min_uses_of_max: 0, study_target: Some(Triple) },
        Profile { name: "etude-c6-quad-10", crans: "6+", kind: Etude, to_measure: true, sizes: (10, 10), k: 1, knight: false, min_tech: LastCells, max_tech: Contradiction, score: (0, 9999), min_uses_of_max: 0, study_target: Some(Quad) },
        Profile { name: "etude-c8-impasse-11", crans: "8+", kind: Etude, to_measure: false, sizes: (11, 11), k: 1, knight: false, min_tech: LastCells, max_tech: Contradiction, score: (0, 9999), min_uses_of_max: 0, study_target: Some(Contradiction) },
    ]
}

fn matches_filter(p: &Profile, only: &[&String]) -> bool {
    if only.is_empty() {
        return true;
    }
    only.iter().any(|o| p.name.contains(o.as_str()) || (o.as_str() == "⚗" && p.to_measure))
}

fn print_embedded_studies_reference() {
    let mut grids: Vec<Level> = Vec::new();
    for skill in Skill::ALL {
        grids.extend(campaign::load(skill));
    }
    for list in campaign::load_reserve() {
        grids.extend(list);
    }
    let total = grids.len() as u64;
    let techs = [Tech::Confined, Tech::Squeeze, Tech::Pair, Tech::Triple, Tech::Quad, Tech::Contradiction];

    println!();
    println!("## 3. Référence : rendement des études sur les {total} grilles embarquées (verdict §2.2)");
    println!();
    println!("| Technique | Présente | Études valides | Rendement (valides/prés.) | Pas pondérés (p50/p90) | Pièces rest. (p50) | Octets/grille |");
    println!("|---|---:|---:|---:|---:|---:|---:|");

    for target in techs {
        let mut appeared = 0u64;
        let mut valid = 0u64;
        let mut steps = Hist::new();
        let mut pieces = Hist::new();
        let mut bytes_sum = 0u64;
        let mut bytes_n = 0u64;
        for lv in &grids {
            if lv.hardest() < target {
                continue;
            }
            let g = lv.p.geom();
            let outcome = evaluate_study(&g, target, Tech::Contradiction);
            if outcome.appeared {
                appeared += 1;
                if outcome.valid {
                    valid += 1;
                    steps.push(outcome.weighted_steps);
                    pieces.push(outcome.pieces_left);
                    bytes_sum += lv.serialize_json().len() as u64;
                    bytes_n += 1;
                }
            }
        }
        let avg_b = if bytes_n > 0 { format!("{:.0}", bytes_sum as f64 / bytes_n as f64) } else { String::from("—") };
        println!(
            "| {} | {} ({}) | {} | {} | {} | {} | {} |",
            tech_fr(target),
            appeared,
            fmt_pct(appeared, total),
            valid,
            fmt_pct(valid, appeared),
            fmt_p50_p90(&mut steps),
            fmt_p50(&mut pieces),
            avg_b,
        );
    }
    let _ = io::stdout().flush();
}

fn print_reserve_weight_summary(summaries: &[ProfileSummary]) {
    if summaries.is_empty() {
        return;
    }
    println!();
    println!("## 4. Poids estimé des réserves ({} grilles par profil, format JSON `Level`)", RESERVE_PER_PROFILE);
    println!();
    println!("| Ensemble | Profils | Grilles | Poids moyen / grille | Taille totale estimée |");
    println!("|---|---:|---:|---:|---:|");

    let calc = |pred: fn(&ProfileSummary) -> bool| -> (usize, usize, f64, f64) {
        let mut n_prof = 0usize;
        let mut total_bytes = 0.0f64;
        let mut sum_avg = 0.0f64;
        let mut measured = 0usize;
        for s in summaries.iter().filter(|s| pred(*s)) {
            n_prof += 1;
            if s.avg_bytes > 0.0 {
                // Dans un tableau JSON `[l1,l2,...]`, chaque entrée ajoute 1 octet de virgule (+2 pour `[]`).
                total_bytes += RESERVE_PER_PROFILE as f64 * (s.avg_bytes + 1.0) + 2.0;
                sum_avg += s.avg_bytes;
                measured += 1;
            }
        }
        let avg = if measured > 0 { sum_avg / measured as f64 } else { 0.0 };
        (n_prof, n_prof * RESERVE_PER_PROFILE, avg, total_bytes / 1024.0)
    };

    let rows: [(&str, fn(&ProfileSummary) -> bool); 4] = [
        ("Tous les profils mesurés", |_| true),
        ("Sans profils Pacte séparés (Pacte tiré de Grille)", |s| s.profile.kind != CaseKind::Pacte),
        ("Hors Études (Études tirées des réserves)", |s| s.profile.kind != CaseKind::Etude),
        ("Hors Pacte séparés et hors Études (noyau minimal)", |s| s.profile.kind != CaseKind::Pacte && s.profile.kind != CaseKind::Etude),
    ];
    for (label, pred) in rows {
        let (np, ng, avg, kb) = calc(pred);
        if np > 0 {
            println!("| {label} | {np} | {ng} | {:.0} o | {:.1} Ko |", avg, kb);
        }
    }

    let slow: Vec<&ProfileSummary> = summaries
        .iter()
        .filter(|s| s.good_per_min < (RESERVE_PER_PROFILE as f64 / 60.0))
        .collect();
    println!();
    if slow.is_empty() {
        println!(
            "Critère étape 0 (≥ {} grilles/h, soit ≥ 1,0 grille/min sur {} fils) : **tous les profils mesurés passent**.",
            RESERVE_PER_PROFILE,
            THREADS
        );
    } else {
        let names: Vec<&str> = slow.iter().map(|s| s.profile.name).collect();
        println!(
            "Critère étape 0 (≥ {} grilles/h sur {} fils) : **{} profil(s) sous le seuil** ({}).",
            RESERVE_PER_PROFILE,
            THREADS,
            slow.len(),
            names.join(", ")
        );
    }
    let _ = io::stdout().flush();
}

fn print_papier_tail(summaries: &[ProfileSummary]) {
    let guardians: Vec<&ProfileSummary> = summaries
        .iter()
        .filter(|s| s.profile.kind == CaseKind::Gardien && !s.papier_sample.is_empty())
        .collect();
    if guardians.is_empty() {
        return;
    }
    println!();
    println!(
        "## 5. Queue du Papier (sondage sur les gardiens, {} poses fausses légales / grille)",
        PAPIER_PROBES_PER_GRID
    );
    println!();
    println!("| Profil gardien | Grilles | Sondages | Casse ≤ Dern. cases | Casse ≤ Quad | Invisible sans Impasse | Pas pondérés (p50/p90) |");
    println!("|---|---:|---:|---:|---:|---:|---:|");

    let mut rng = Rng::new(0x9A91_E700);
    for s in guardians {
        let mut total = 0u64;
        let mut easy = 0u64;
        let mut quad = 0u64;
        let mut steps = Hist::new();
        for pz in &s.papier_sample {
            for pr in probe_papier(pz, PAPIER_PROBES_PER_GRID, &mut rng) {
                total += 1;
                if pr.detected {
                    quad += 1;
                    if pr.max_tech <= Tech::LastCells {
                        easy += 1;
                    }
                    steps.push(pr.weighted_steps);
                }
            }
        }
        let invisible = total.saturating_sub(quad);
        let mark = if s.profile.to_measure { " ⚗" } else { "" };
        println!(
            "| `{}`{} | {} | {} | {} | {} | {} | {} |",
            s.profile.name,
            mark,
            s.papier_sample.len(),
            total,
            fmt_pct(easy, total),
            fmt_pct(quad, total),
            fmt_pct(invisible, total),
            fmt_p50_p90(&mut steps),
        );
    }
    let _ = io::stdout().flush();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (secs, only): (u64, Vec<&String>) = match args.first().and_then(|a| a.parse::<u64>().ok()) {
        Some(s) => (s.max(1), args.iter().skip(1).collect()),
        None => (40, args.iter().collect()),
    };

    let all = traversee_profiles();
    let selected: Vec<(usize, Profile)> = all
        .into_iter()
        .enumerate()
        .filter(|(_, p)| matches_filter(p, &only))
        .collect();

    println!("# Essai au générateur — La Traversée (étape 0)");
    println!();
    println!(
        "- Paramètres : **{} s par profil**, **{} fils**, objectif **{} grilles / profil** (< 1 h).",
        secs,
        THREADS,
        RESERVE_PER_PROFILE
    );
    if !only.is_empty() {
        let flt: Vec<&str> = only.iter().map(|s| s.as_str()).collect();
        println!("- Filtre actif : `{}` ({} profil(s)).", flt.join("`, `"), selected.len());
    }
    let _ = io::stdout().flush();

    let mut summaries: Vec<ProfileSummary> = Vec::new();

    // --- Section 1 : profils de jeu (Repos, Grille / « ? », Pacte, Ardue, Gardien) ---
    let main_profiles: Vec<(usize, Profile)> = selected.iter().copied().filter(|(_, p)| p.study_target.is_none()).collect();
    if !main_profiles.is_empty() {
        println!();
        println!("## 1. Profils de la Traversée (Repos, Grille, Pacte, Ardue, Gardien)");
        println!();
        println!("| Profil | Crans | Case | Règles | Essais | Bons | Bons/min (10 fils) | Score essais (p10/p50/p90) | Score bons (p10/p50/p90) | Octets/grille | 60 grilles |");
        println!("|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|");
        let _ = io::stdout().flush();

        for (idx, p) in main_profiles {
            let (mut st, elapsed_min) = run_profile(p, idx, secs);
            let rate = st.good as f64 / elapsed_min;
            let (bytes_str, avg_bytes) = fmt_bytes(&st);
            let mark = if p.to_measure { " ⚗" } else { "" };
            println!(
                "| `{}`{} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                p.name,
                mark,
                p.crans,
                p.kind.label(),
                rules_summary(&p),
                st.made,
                st.good,
                fmt_rate(rate),
                fmt_p10_p50_p90(&mut st.all_scores),
                fmt_p10_p50_p90(&mut st.good_scores),
                bytes_str,
                fmt_time_for_reserve(rate),
            );
            let _ = io::stdout().flush();
            summaries.push(ProfileSummary {
                profile: p,
                avg_bytes,
                good_per_min: rate,
                papier_sample: st.papier_sample,
            });
        }
    }

    // --- Section 2 : profils Étude ---
    let study_profiles: Vec<(usize, Profile)> = selected.iter().copied().filter(|(_, p)| p.study_target.is_some()).collect();
    if !study_profiles.is_empty() {
        println!();
        println!("## 2. Profils Étude et rendement des études (arrêt à la pièce suivante, technique ≤ cible)");
        println!();
        println!("| Profil | Crans | Technique | Taille | Essais | T présente | Études valides | Bons/min (10 fils) | Rendement (valides/prés.) | Pas pondérés (p50/p90) | Pièces rest. (p50) | Score bons (p10/p50/p90) | Octets/grille | 60 grilles |");
        println!("|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
        let _ = io::stdout().flush();

        for (idx, p) in study_profiles {
            let target = p.study_target.unwrap();
            let (mut st, elapsed_min) = run_profile(p, idx, secs);
            let rate = st.good as f64 / elapsed_min;
            let (bytes_str, avg_bytes) = fmt_bytes(&st);
            let mark = if p.to_measure { " ⚗" } else { "" };
            let size = if p.sizes.0 == p.sizes.1 {
                format!("{}×{}", p.sizes.0, p.sizes.0)
            } else {
                format!("{}×{}–{}×{}", p.sizes.0, p.sizes.0, p.sizes.1, p.sizes.1)
            };
            println!(
                "| `{}`{} | {} | {} | {} | {} | {} ({}) | {} | {} | {} | {} | {} | {} | {} | {} |",
                p.name,
                mark,
                p.crans,
                tech_fr(target),
                size,
                st.made,
                st.study_appeared,
                fmt_pct(st.study_appeared, st.made),
                st.good,
                fmt_rate(rate),
                fmt_pct(st.good, st.study_appeared),
                fmt_p50_p90(&mut st.study_steps),
                fmt_p50(&mut st.study_pieces_left),
                fmt_p10_p50_p90(&mut st.good_scores),
                bytes_str,
                fmt_time_for_reserve(rate),
            );
            let _ = io::stdout().flush();
            summaries.push(ProfileSummary {
                profile: p,
                avg_bytes,
                good_per_min: rate,
                papier_sample: Vec::new(),
            });
        }
    }

    // --- Section 3 : recoupement sur les 530 grilles embarquées ---
    if only.is_empty() || only.iter().any(|o| o.contains("etude") || o.contains("embarque")) {
        print_embedded_studies_reference();
    }

    // --- Section 4 : poids des réserves ---
    print_reserve_weight_summary(&summaries);

    // --- Section 5 : sondage Papier sur les gardiens ---
    print_papier_tail(&summaries);
}
