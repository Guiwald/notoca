//! Lucifer (verdict §7.3) et la Porte (§4.2) : `assets/levels_lucifer.json` et `assets/porte.json`.
//! `cargo run --release --example genlucifer [taille du lot par type]`
//!
//! Trois types de grilles :
//! - A : une pièce, 11×11 ;
//! - B : « Deux par ligne », 10×10 ;
//! - C : « Piquants longs », 11×11.
//!
//! Pour chaque type, un grand lot est généré puis filtré : on rejette les grilles dont le nombre total de pas
//! dépasse le 80e centile du lot (dures par lassitude, non par profondeur). Puis :
//! - grilles I à XII, les « Douze » : 4 A (au moins 2 Impasses), 4 B (au moins 1), 4 C (au moins 2), en
//!   alternance, score croissant par type ;
//! - grilles XIII à XXX : les trois types en alternance, Impasses exigées de 2 à 5.
//!
//! Déterministe : chaque candidate a sa graine.

use nanoserde::SerJson;
use regions::campaign::Level;
use regions::gen;
use regions::human::{Grade, Tech};
use regions::puzzle::Puzzle;
use regions::rng::Rng;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Kind {
    name: char,
    n: usize,
    k: usize,
    knight: bool,
    /// Impasses au moins, pour entrer dans le lot.
    min_contra: u32,
    /// Scores visés : de la grille I à la XXX (les grilles à deux pièces comptent deux fois plus de pas).
    lo: u32,
    hi: u32,
}

const A: Kind = Kind { name: 'A', n: 11, k: 1, knight: false, min_contra: 2, lo: 170, hi: 400 };
const B: Kind = Kind { name: 'B', n: 10, k: 2, knight: false, min_contra: 1, lo: 260, hi: 560 };
const C: Kind = Kind { name: 'C', n: 11, k: 1, knight: true, min_contra: 2, lo: 200, hi: 460 };

#[derive(Clone)]
struct Cand {
    level: Level,
    steps: u32,
    contra: u32,
}

fn level(p: Puzzle, gr: &Grade) -> Level {
    Level { p, score: gr.score, hardest: gr.hardest.map_or(0, |t| t.index() as u8) }
}

fn candidate(kind: Kind, seed: u64) -> Cand {
    let mut rng = Rng::new(seed);
    loop {
        let (p, _) = gen::generate_rules(kind.n, kind.k, kind.knight, rng.f32(), Tech::Contradiction, &mut rng);
        // Durcir vers une cible tirée dans la plage du type : des retouches qui gardent l'unicité et font
        // monter le score.
        let target = kind.lo - 30 + rng.below((kind.hi - kind.lo + 90) as usize) as u32;
        let (p, gr) = gen::harden(&p, Tech::Contradiction, target, 150, &mut rng);
        let c = gr.uses_of(Tech::Contradiction);
        if gr.solved && c >= kind.min_contra {
            return Cand { level: level(p, &gr), steps: gr.steps, contra: c };
        }
    }
}

fn batch(kind: Kind, count: usize, base: u64) -> Vec<Cand> {
    let out: Arc<Mutex<Vec<Option<Cand>>>> = Arc::new(Mutex::new(vec![None; count]));
    let next = Arc::new(AtomicUsize::new(0));
    let threads: Vec<_> = (0..10)
        .map(|_| {
            let (out, next) = (out.clone(), next.clone());
            std::thread::spawn(move || loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= count {
                    break;
                }
                let c = candidate(kind, base + 7919 * i as u64);
                out.lock().unwrap()[i] = Some(c);
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    let v: Vec<Cand> = out.lock().unwrap().iter().map(|c| c.clone().unwrap()).collect();
    v
}

/// Le lot, sans les grilles au-delà du 80e centile du nombre de pas.
fn filtered(mut v: Vec<Cand>) -> (Vec<Cand>, u32) {
    let mut steps: Vec<u32> = v.iter().map(|c| c.steps).collect();
    steps.sort();
    let p80 = steps[((steps.len() - 1) as f32 * 0.8) as usize];
    v.retain(|c| c.steps <= p80);
    (v, p80)
}

/// Prend dans `pool` une grille d'au moins `need` Impasses, au plus près de `need` et du score visé.
fn take(pool: &mut Vec<Cand>, need: u32, target: u32) -> Option<Cand> {
    let best = pool.iter().enumerate().filter(|(_, c)| c.contra >= need).min_by_key(|(_, c)| 40 * (c.contra - need) + c.level.score.abs_diff(target)).map(|(i, _)| i)?;
    Some(pool.remove(best))
}

fn main() {
    let per: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(240);
    let t0 = Instant::now();
    let mut pools = Vec::new();
    for (k, kind) in [A, B, C].into_iter().enumerate() {
        let t = Instant::now();
        let all = batch(kind, per, 0x1C1F_0000 + 1_000_003 * k as u64);
        let (pool, p80) = filtered(all);
        let mut hist = [0usize; 8];
        for c in &pool {
            hist[(c.contra as usize).min(7)] += 1;
        }
        println!("type {} : {} candidates, {} gardées (pas ≤ {p80}) en {:.0} s ; Impasses {:?}", kind.name, per, pool.len(), t.elapsed().as_secs_f64(), hist);
        pools.push(pool);
    }
    // Les Douze : A, B, C en alternance.
    let mut slots: Vec<(usize, u32)> = Vec::new();
    for j in 0..12 {
        let t = j % 3;
        slots.push((t, [A, B, C][t].min_contra));
    }
    // XIII à XXX : alternance, Impasses de 2 à 5.
    for j in 0..18 {
        slots.push((j % 3, (2 + j as u32 / 5).min(5)));
    }
    let mut picked: Vec<(usize, Cand)> = Vec::new();
    for (s, &(t, need)) in slots.iter().enumerate() {
        let kind = [A, B, C][t];
        let target = kind.lo + (kind.hi - kind.lo) * s as u32 / 29;
        // Si le lot n'a plus de grille assez profonde, on prend la plus profonde qui reste (signalé).
        let c = take(&mut pools[t], need, target).or_else(|| {
            let max = pools[t].iter().map(|c| c.contra).max()?;
            println!("⚠ type {} : pas de grille à {need} Impasses, on prend {max}", kind.name);
            take(&mut pools[t], max, target)
        });
        picked.push((t, c.expect("lot épuisé")));
    }
    // Difficulté croissante par type, en gardant les places : les Douze par score, puis XIII-XXX par
    // Impasses et score.
    for (from, to) in [(0usize, 12usize), (12, 30)] {
        for t in 0..3 {
            let idx: Vec<usize> = (from..to).filter(|&i| picked[i].0 == t).collect();
            let mut cands: Vec<Cand> = idx.iter().map(|&i| picked[i].1.clone()).collect();
            if from == 0 {
                cands.sort_by_key(|c| c.level.score);
            } else {
                cands.sort_by_key(|c| (c.contra, c.level.score));
            }
            for (&i, c) in idx.iter().zip(cands) {
                picked[i].1 = c;
            }
        }
    }
    let levels: Vec<Level> = picked.iter().map(|(_, c)| c.level.clone()).collect();
    for l in &levels {
        assert!(gen::check(&l.p));
    }
    std::fs::write("assets/levels_lucifer.json", levels.serialize_json()).unwrap();
    let roman = |i: usize| ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"][i % 10].to_string();
    let _ = roman;
    let summary: Vec<String> = picked.iter().map(|(t, c)| format!("{}{}:{}", [A, B, C][*t].name, c.contra, c.level.score)).collect();
    println!("Lucifer : 30 grilles → assets/levels_lucifer.json\n  {}", summary.join(" "));

    // La Porte : 5 grilles 11×11 à une pièce, Impasse exigée, au profil d'Expert (score de 150 à 260).
    let t = Instant::now();
    let gate: Vec<Level> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..5u64)
            .map(|i| {
                sc.spawn(move || {
                    let mut rng = Rng::new(0x9047_E000 + 7919 * i);
                    loop {
                        let (p, gr) = gen::generate_rules(11, 1, false, rng.f32(), Tech::Contradiction, &mut rng);
                        let (p, gr) = if gr.score < 150 { gen::harden(&p, Tech::Contradiction, 260, 150, &mut rng) } else { (p, gr) };
                        let c = gr.uses_of(Tech::Contradiction);
                        if gr.solved && (1..=2).contains(&c) && (150..=260).contains(&gr.score) {
                            return level(p, &gr);
                        }
                    }
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for l in &gate {
        assert!(gen::check(&l.p));
    }
    std::fs::write("assets/porte.json", gate.serialize_json()).unwrap();
    println!("Porte : 5 grilles en {:.0} s → assets/porte.json ; scores {:?}", t.elapsed().as_secs_f64(), gate.iter().map(|l| l.score).collect::<Vec<_>>());
    println!("total {:.0} s", t0.elapsed().as_secs_f64());
}
