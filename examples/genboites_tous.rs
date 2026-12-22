//! Génère les versions corsée et ardue des 190 niveaux qui n'en avaient pas : Facile 11 à 50
//! (`assets/boites_easy_suite.json`), Moyen, Difficile et Expert (`assets/boites_medium.json`, etc.). Les dix premiers
//! niveaux de Facile restent dans `assets/boites_easy.json` (`examples/genboites.rs`), que ce programme ne touche pas.
//! `cargo run --release --example genboites_tous [dossier] [fils] [expert:42 : ce niveau seul, sans rien écrire]`
//!
//! Déterministe quel que soit le nombre de fils : une graine par campagne, niveau, version, passe et essai, et aucun
//! arrêt au chronomètre. Le journal (sortie standard) dit quelle passe a trouvé chaque grille.
//!
//! Une passe part d'une grille neuve puis déplace ses frontières en gardant une solution unique (un recuit : une
//! retouche qui baisse un peu le score passe parfois, de moins en moins). Les premières passes refusent l'Impasse ;
//! les autres en acceptent le moins possible, et seulement si la version normale en demande déjà une.

use nanoserde::SerJson;
use regions::campaign::{self, Level, Skill};
use regions::human::{self, Tech};
use regions::puzzle::{Geom, Puzzle};
use regions::rng::Rng;
use regions::{exact, gen, versions};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const GRAINE: u64 = 0xB017_E5_2212;

/// Le nombre de frontières entre cases voisines : une grille ne doit pas être plus déchiquetée que les publiées.
fn bords(n: usize, r: &[u8]) -> usize {
    (0..n * n).map(|i| (i % n + 1 < n && r[i] != r[i + 1]) as usize + (i / n + 1 < n && r[i] != r[i + n]) as usize).sum()
}

/// Ce qu'une passe cherche.
#[derive(Clone, Copy)]
struct Passe {
    max: Tech,
    impasses: u32,
    lo: u32,
    hi: u32,
    /// Grilles de départ, et retouches pour chacune.
    departs: u64,
    pas: usize,
}

fn note(g: &Geom, p: &Passe) -> Option<u32> {
    let gr = human::grade(g, p.max);
    (gr.solved && gr.uses_of(Tech::Contradiction) <= p.impasses && gr.score <= p.hi).then_some(gr.score)
}

fn depart(n: usize, k: usize, cavalier: bool, rng: &mut Rng) -> Option<Puzzle> {
    let sol = gen::random_solution_rules(n, k, cavalier, rng);
    let mut reg = if k == 1 { gen::grow_regions(n, sol, 0.55, rng) } else { gen::grow_regions_k2(n, sol, 0.55, rng)? };
    gen::make_unique_rules(n, k, cavalier, sol, &mut reg, rng, 60).then(|| Puzzle::new(n, k as u32, &reg, sol).with_knight(cavalier))
}

/// Durcit `p` jusqu'à la fenêtre de la passe. Rend la grille si elle y arrive.
fn recuit(p: &Puzzle, passe: &Passe, bords_max: usize, rng: &mut Rng) -> Option<Puzzle> {
    let (n, k, cavalier, sol) = (p.n as usize, p.k as u32, p.knight, p.solution_bits());
    let mut reg = p.region_ids();
    let mut ici = note(&p.geom(), passe)?;
    for t in 0..passe.pas {
        if ici >= passe.lo && bords(n, &reg) <= bords_max {
            return Some(Puzzle::new(n, k, &reg, sol).with_knight(cavalier));
        }
        let i = rng.below(n * n);
        if sol >> i & 1 == 1 {
            continue;
        }
        let (l, c) = (i / n, i % n);
        let cotes = [(l > 0).then(|| i - n), (l + 1 < n).then(|| i + n), (c > 0).then(|| i - 1), (c + 1 < n).then(|| i + 1)];
        let autour: Vec<u8> = cotes.into_iter().flatten().map(|j| reg[j]).filter(|&r| r != reg[i]).collect();
        if autour.is_empty() {
            continue;
        }
        let (avant, vers) = (reg[i], *rng.pick(&autour));
        let bords_avant = bords(n, &reg);
        reg[i] = vers;
        let b = bords(n, &reg);
        let g = Geom::with_rules(n, k, cavalier, &reg);
        let suite = ((b <= bords_max || b < bords_avant) && gen::connected(n, g.regions[avant as usize]) && exact::count_solutions(&g, 2) == 1).then(|| note(&g, passe)).flatten();
        let chaud = 6.0 * (1.0 - t as f32 / passe.pas as f32);
        match suite {
            Some(s) if s >= ici || rng.f32() < ((s as f32 - ici as f32) / chaud.max(0.01)).exp() => ici = s,
            _ => reg[i] = avant,
        }
    }
    None
}

/// Ce qu'on atteint sans Impasse sans trop chercher, par taille et par règle (mesuré le 22/12).
fn plafond(n: usize, k: usize, cavalier: bool) -> u32 {
    match (n, k, cavalier) {
        (_, 2, _) => if n <= 9 { 185 } else { 240 },
        (_, _, true) => match n { 9 => 190, 10 => 250, _ => 285 },
        (7, ..) => 95,
        (8, ..) => 125,
        (9, ..) => 150,
        (10, ..) => 178,
        (11, ..) => 180,
        _ => 70,
    }
}

/// Les scores visés, corsée et ardue, puis les passes de chacune.
fn passes(sk: Skill, i: usize, normale: &Level, impasses: u32) -> [Vec<Passe>; 2] {
    let s = normale.score as f32;
    let (n, k, c) = (normale.p.n as usize, normale.p.k as usize, normale.p.knight);
    let fenetre = |but: f32, plancher: f32| ((but * 0.95).max(plancher).round() as u32, (but * 1.07).round() as u32);
    if sk == Skill::Easy {
        // Une montée régulière du niveau 11 au niveau 50, qui part de la fin des dix premiers ; le score de la normale
        // ne fait que pousser plus haut. L'ardue s'arrête vers 70.
        let m = (i as f32 - 10.0) / 39.0;
        let ardue = (2.2 * s).max(36.0 + 28.0 * m).min(69.0);
        let corsee = (1.5 * s).max(20.0 + 24.0 * m).min((s.max(20.0 + 20.0 * m) * ardue).sqrt());
        let p = |max, but: f32, departs, pas| { let (lo, hi) = fenetre(but, s * 1.15); Passe { max, impasses: 0, lo, hi: hi.min(71), departs, pas } };
        return [corsee, ardue].map(|but| vec![p(Tech::Squeeze, but, 60, 3000), p(Tech::Pair, but, 200, 6000), p(Tech::Quad, but, 400, 12000)]);
    }
    let haut = plafond(n, k, c) as f32;
    let sans = (2.2 * s).min(haut);
    let p = |max, impasses, (lo, hi): (u32, u32), departs, pas| Passe { max, impasses, lo, hi, departs, pas };
    // L'Impasse n'est permise que là où la normale en demande déjà une, et si l'ardue ne monte pas assez sans elle.
    let assez = impasses == 0 || sans >= 1.45 * s;
    let ardue = if assez { sans } else { 1.75 * s };
    let corsee = (1.5 * s).min((s * ardue).sqrt());
    let mut va = Vec::new();
    if assez {
        va.push(p(Tech::Quad, 0, fenetre(ardue, 1.25 * s), 60, 12000));
        va.push(p(Tech::Quad, 0, ((1.25 * s) as u32, (ardue * 1.07) as u32), 200, 30000));
    }
    // La corsée laisse sa place à l'ardue, surtout là où celle-ci touche son plafond.
    let haut_corsee = (corsee * 1.07).min(ardue * 0.9).round() as u32;
    let mut vc = vec![p(Tech::Quad, 0, (fenetre(corsee, 1.12 * s).0, haut_corsee), if corsee <= haut * 1.05 { 60 } else { 0 }, 12000)];
    vc.push(p(Tech::Quad, 0, ((1.12 * s) as u32, haut_corsee), if 1.12 * s <= haut * 1.1 { 80 } else { 0 }, 30000));
    if impasses > 0 {
        for plus in [1, 2, 3, 4, 6, 9] {
            let plus = plus + impasses;
            va.push(p(Tech::Contradiction, plus, ((1.55 * s) as u32, (1.95 * s) as u32), 40, 6000));
            vc.push(p(Tech::Contradiction, plus - 1, ((1.18 * s) as u32, (1.42 * s) as u32), 40, 6000));
        }
    } else {
        // La normale touche déjà presque le plafond : deux marches plus petites, plutôt qu'une Impasse.
        vc.push(p(Tech::Quad, 0, ((1.07 * s).ceil() as u32, (1.11 * s).round() as u32), 120, 30000));
        va.push(p(Tech::Quad, 0, ((1.17 * s).ceil() as u32, (ardue * 1.07) as u32), 200, 30000));
    }
    [vc, va]
}

fn main() {
    let dossier = std::env::args().nth(1).unwrap_or_else(|| "assets".into());
    let fils: usize = std::env::args().nth(2).and_then(|a| a.parse().ok()).unwrap_or(5);
    let campagnes = [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert].map(|s| (s, campaign::load(s)));
    let mut bords_max = std::collections::BTreeMap::new();
    for l in campagnes.iter().flat_map(|c| &c.1) {
        let e = bords_max.entry((l.p.n, l.p.k, l.p.knight)).or_insert(0);
        *e = bords(l.p.n as usize, &l.p.region_ids()).max(*e);
    }
    // « expert:42 » en troisième : ce niveau seul, pour voir, sans rien écrire.
    let seul = std::env::args().nth(3);
    let choisi = |c: usize, i: usize| seul.as_ref().map_or(true, |s| *s == format!("{}:{}", campagnes[c].0.file_stem(), i + 1));
    let travail: Vec<(usize, usize)> = (0..4).flat_map(|c| (if c == 0 { versions::NIVEAUX } else { 0 }..campagnes[c].1.len()).map(move |i| (c, i))).filter(|&(c, i)| choisi(c, i)).collect();
    let faites: Mutex<Vec<Option<[Level; 2]>>> = Mutex::new(vec![None; travail.len()]);
    let rang = AtomicUsize::new(0);
    std::thread::scope(|f| {
        for _ in 0..fils {
            f.spawn(|| 'niveaux: loop {
                let j = rang.fetch_add(1, Ordering::Relaxed);
                let Some(&(c, i)) = travail.get(j) else { break };
                let (sk, normales) = &campagnes[c];
                let normale = &normales[i];
                let (n, k, cavalier) = (normale.p.n as usize, normale.p.k as usize, normale.p.knight);
                let impasses = human::grade(&normale.p.geom(), Tech::Contradiction).uses_of(Tech::Contradiction);
                let mut prises = vec![normale.p.solution_bits()];
                let mut paire: Vec<Level> = Vec::new();
                for (v, liste) in passes(*sk, i, normale, impasses).into_iter().enumerate() {
                    let trouve = liste.iter().enumerate().find_map(|(q, passe)| {
                        // Nettement plus dure que la version d'avant.
                        let plancher = paire.last().map_or(normale.score + 4, |l| (l.score as f32 * 1.08).ceil() as u32 + 3);
                        let passe = Passe { lo: passe.lo.max(plancher), ..*passe };
                        let mut partis = 0;
                        (0..passe.departs * 400).find_map(|a| {
                            if partis >= passe.departs || passe.lo > passe.hi {
                                return None;
                            }
                            let mut rng = Rng::new(GRAINE ^ ((c as u64) << 56) ^ ((i as u64) << 48) ^ ((v as u64) << 44) ^ ((q as u64) << 40) ^ a);
                            let d = depart(n, k, cavalier, &mut rng)?;
                            note(&d.geom(), &passe)?;
                            partis += 1;
                            let p = recuit(&d, &passe, bords_max[&(normale.p.n, normale.p.k, cavalier)], &mut rng)?;
                            let g = human::grade(&p.geom(), Tech::Contradiction);
                            let bonne = g.solved && (passe.lo..=passe.hi).contains(&g.score) && g.uses_of(Tech::Contradiction) <= passe.impasses && !prises.contains(&p.solution_bits()) && gen::check(&p);
                            bonne.then(|| (q, a, g.uses_of(Tech::Contradiction), Level { p, score: g.score, hardest: g.hardest.map_or(0, |t| t.index() as u8) }))
                        })
                    });
                    let Some((q, a, imp, l)) = trouve else {
                        println!("RIEN {} {} version {} (normale {})", sk.file_stem(), i + 1, v + 2, normale.score);
                        continue 'niveaux;
                    };
                    println!("{} {:2} {} : {:3} -> {:3} (x{:.2}), {:?}, {imp} impasses (normale {impasses}), passe {q} essai {a}", sk.file_stem(), i + 1, ["corsée", "ardue "][v], normale.score, l.score, l.score as f32 / normale.score as f32, l.hardest());
                    prises.push(l.p.solution_bits());
                    paire.push(l);
                }
                faites.lock().unwrap()[j] = paire.try_into().ok();
            });
        }
    });
    let faites = faites.into_inner().unwrap();
    if faites.iter().any(|f| f.is_none()) {
        println!("INCOMPLET : rien n'est écrit");
        std::process::exit(1);
    }
    if seul.is_some() {
        return;
    }
    for (c, nom) in ["boites_easy_suite", "boites_medium", "boites_hard", "boites_expert"].iter().enumerate() {
        let lignes: Vec<String> = travail.iter().zip(&faites).filter(|(t, _)| t.0 == c).flat_map(|(_, f)| f.as_ref().unwrap()).map(|l| l.serialize_json()).collect();
        std::fs::write(format!("{dossier}/{nom}.json"), format!("[\n{}\n]\n", lignes.join(",\n"))).unwrap();
    }
    println!("ÉCRIT");
}
