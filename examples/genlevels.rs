//! Génère les campagnes dans `assets/levels_*.json`, selon `campaign::spec`.
//! `cargo run --release --example genlevels [easy medium hard expert lucifer epreuve]`
//!
//! Déterministe : chaque niveau a sa propre graine, quel que soit le nombre de fils.
//!
//! ⚠ Easy, Medium et Hard sont publiées et épinglées : ne jamais les régénérer sans monter leur version
//! (`campaign::CAMPAIGN_VERSION`) et leur empreinte dans le test.

use regions::campaign::{self, Level, Skill};
use regions::gen;
use regions::human::{Grade, Tech};
use regions::rng::Rng;
use nanoserde::SerJson;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

fn fits(s: &campaign::Spec, gr: &Grade) -> bool {
    let Some(h) = gr.hardest else { return false };
    let c = gr.uses_of(Tech::Contradiction);
    gr.solved
        && h >= s.min_tech
        && h <= s.max_tech
        && gr.score >= s.score_lo
        && gr.score <= s.score_hi
        && gr.uses_of(s.max_tech) >= s.min_uses_of_max
        && c >= s.min_contra
        && c <= s.max_contra
}

/// Distance à la fenêtre voulue (0 si dedans), pour garder le meilleur repli.
fn miss(s: &campaign::Spec, gr: &Grade) -> u32 {
    let Some(h) = gr.hardest else { return u32::MAX };
    if !gr.solved || h > s.max_tech {
        return u32::MAX;
    }
    let mut d = 0;
    if h < s.min_tech {
        d += 1000;
    }
    if gr.uses_of(s.max_tech) < s.min_uses_of_max {
        d += 500 * (s.min_uses_of_max - gr.uses_of(s.max_tech));
    }
    let c = gr.uses_of(Tech::Contradiction);
    d += 500 * (s.min_contra.saturating_sub(c) + c.saturating_sub(s.max_contra));
    d + s.score_lo.saturating_sub(gr.score) + gr.score.saturating_sub(s.score_hi)
}

/// Symétrie du dessin des régions : la part des frontières qui se retrouvent dans l'image par la meilleure
/// des symétries (miroirs, demi-tour, transposition).
fn symmetry(l: &Level) -> f32 {
    let n = l.p.n as usize;
    let reg = l.p.region_ids();
    let border = |r: usize, c: usize, horiz: bool| -> bool {
        if horiz { reg[r * n + c] != reg[r * n + c + 1] } else { reg[r * n + c] != reg[(r + 1) * n + c] }
    };
    let maps: [fn(usize, usize, usize) -> (usize, usize); 4] = [
        |r, c, n| (r, n - 1 - c),
        |r, c, n| (n - 1 - r, c),
        |r, c, n| (n - 1 - r, n - 1 - c),
        |r, c, _| (c, r),
    ];
    let mut best = 0.0f32;
    for (k, m) in maps.iter().enumerate() {
        let (mut same, mut total) = (0, 0);
        for r in 0..n {
            for c in 0..n {
                // Frontière à droite de (r, c) et en dessous de (r, c), comparées à leurs images.
                for horiz in [true, false] {
                    if (horiz && c + 1 >= n) || (!horiz && r + 1 >= n) {
                        continue;
                    }
                    let (r2, c2) = if horiz { (r, c + 1) } else { (r + 1, c) };
                    let (a, b) = (m(r, c, n), m(r2, c2, n));
                    let img = reg[a.0 * n + a.1] != reg[b.0 * n + b.1];
                    total += 1;
                    if img == border(r, c, horiz) {
                        same += 1;
                    }
                }
            }
        }
        let _ = k;
        best = best.max(same as f32 / total.max(1) as f32);
    }
    best
}

/// L'Épreuve d'entrée (verdict §4.2) : 9×9 Difficile, score de 100 à 120, Triplet exigé.
fn trial_spec() -> campaign::Spec {
    campaign::Spec { n: 9, k: 1, knight: false, min_tech: Tech::Triple, max_tech: Tech::Triple, score_lo: 100, score_hi: 120, min_uses_of_max: 1, min_contra: 0, max_contra: 0, postcard: false }
}

fn make(skill: Skill, i: usize) -> (Level, bool) {
    make_spec(campaign::spec(skill, i), 0x5EED_0000 + 1_000_003 * skill.index() as u64 + 7919 * i as u64)
}

fn make_spec(s: campaign::Spec, seed: u64) -> (Level, bool) {
    let mut rng = Rng::new(seed);
    let mut best: Option<(u32, Level)> = None;
    // Carte postale : on garde la plus symétrique de plusieurs candidates qui conviennent.
    let mut postcard: Option<(f32, Level)> = None;
    let mut found = 0;
    for attempt in 0..4000 {
        // Premières grilles faciles : régions de tailles proches, plus lisibles.
        let spread = if s.n <= 5 { rng.f32() * 0.25 } else { rng.f32() };
        // La technique la plus fine permise sert de plafond au solveur : plus rapide, même mesure.
        let (p, gr) = gen::generate_rules(s.n, s.k, s.knight, spread, s.max_tech, &mut rng);
        let (p, gr) = if !fits(&s, &gr) && gr.score < s.score_lo && attempt % 3 == 0 {
            gen::harden(&p, s.max_tech, s.score_hi, 120, &mut rng)
        } else {
            (p, gr)
        };
        let lvl = Level { p, score: gr.score, hardest: gr.hardest.map_or(0, |t| t.index() as u8) };
        if fits(&s, &gr) {
            if !s.postcard {
                return (lvl, true);
            }
            let sym = symmetry(&lvl);
            if postcard.as_ref().map_or(true, |(b, _)| sym > *b) {
                postcard = Some((sym, lvl));
            }
            found += 1;
            if found >= 40 || attempt > 3000 {
                return (postcard.unwrap().1, true);
            }
            continue;
        }
        let m = miss(&s, &gr);
        if best.as_ref().map_or(true, |(bm, _)| m < *bm) {
            best = Some((m, lvl));
        }
    }
    if let Some((_, l)) = postcard {
        return (l, true);
    }
    (best.expect("aucune grille").1, false)
}

/// Expert, par lots : pour chaque forme de grille (taille, pièces, cavalier), un lot de candidates de toutes
/// difficultés (durcies vers une cible tirée au hasard), puis chaque case du chapitre prend la candidate qui
/// lui va, au plus près du milieu de sa fenêtre. Bien plus rapide que de chercher grille par grille quand
/// les fenêtres sont étroites (une Impasse exactement, un score précis).
fn make_pooled(skill: Skill) -> Vec<(Level, bool)> {
    let count = skill.levels();
    let specs: Vec<campaign::Spec> = (0..count).map(|i| campaign::spec(skill, i)).collect();
    let mut shapes: Vec<(usize, usize, bool)> = specs.iter().map(|s| (s.n, s.k, s.knight)).collect();
    shapes.sort();
    shapes.dedup();
    let mut out: Vec<Option<(Level, bool)>> = vec![None; count];
    for (g, &(n, k, knight)) in shapes.iter().enumerate() {
        let slots: Vec<usize> = (0..count).filter(|&i| (specs[i].n, specs[i].k, specs[i].knight) == (n, k, knight)).collect();
        let lo = slots.iter().map(|&i| specs[i].score_lo).min().unwrap();
        let hi = slots.iter().map(|&i| specs[i].score_hi).max().unwrap();
        let mut pool: Vec<(Level, Grade)> = Vec::new();
        let mut round = 0;
        let mut todo: Vec<usize> = slots.clone();
        while !todo.is_empty() && round < 10 {
            let t0 = Instant::now();
            let size = 30 * todo.len();
            let base = 0xE7_0000_0000u64 + 1_000_003 * g as u64 + 100_003 * round as u64;
            let next = AtomicUsize::new(0);
            let res = Mutex::new(Vec::new());
            std::thread::scope(|sc| {
                for _ in 0..10 {
                    sc.spawn(|| loop {
                        let j = next.fetch_add(1, Ordering::SeqCst);
                        if j >= size {
                            break;
                        }
                        let mut rng = Rng::new(base + 7919 * j as u64);
                        let target = lo + rng.below((hi - lo + 1) as usize) as u32;
                        let (p, gr) = gen::generate_rules(n, k, knight, rng.f32(), Tech::Contradiction, &mut rng);
                        let (p, gr) = if gr.score < target { gen::harden(&p, Tech::Contradiction, target, 150, &mut rng) } else { (p, gr) };
                        let lvl = Level { p, score: gr.score, hardest: gr.hardest.map_or(0, |t| t.index() as u8) };
                        res.lock().unwrap().push((j, lvl, gr));
                    });
                }
            });
            let mut v = res.into_inner().unwrap();
            v.sort_by_key(|x| x.0);
            let fresh: Vec<(Level, Grade)> = v.into_iter().map(|(_, l, gr)| (l, gr)).collect();
            pool.extend(fresh);
            // Les cases les plus exigeantes choisissent d'abord (fenêtre la plus étroite).
            let mut order = todo.clone();
            order.sort_by_key(|&i| (specs[i].score_hi - specs[i].score_lo, i));
            let mut left = Vec::new();
            for i in order {
                let s = &specs[i];
                let mid = (s.score_lo + s.score_hi) / 2;
                let pick = pool.iter().enumerate().filter(|(_, (_, gr))| fits(s, gr)).min_by_key(|(_, (l, _))| l.score.abs_diff(mid)).map(|(j, _)| j);
                match pick {
                    Some(j) => out[i] = Some((pool.remove(j).0, true)),
                    None => left.push(i),
                }
            }
            println!("  {n}×{n} k={k}{} : manche {round}, {} candidates en {:.0} s, {} cases sans grille", if knight { " cavalier" } else { "" }, size, t0.elapsed().as_secs_f64(), left.len());
            todo = left;
            round += 1;
        }
        // Repli : la candidate la plus proche (signalé).
        for i in todo {
            let s = &specs[i];
            let j = (0..pool.len()).min_by_key(|&j| miss(s, &pool[j].1)).expect("lot vide");
            out[i] = Some((pool.remove(j).0, false));
        }
    }
    out.into_iter().map(|x| x.unwrap()).collect()
}

/// Une liste à part (Épreuve d'entrée) : `count` grilles au même profil, toutes dans la fenêtre.
fn make_list(name: &str, count: usize, spec: campaign::Spec, seed: u64) {
    let t0 = Instant::now();
    let res: Vec<(Level, bool)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..count).map(|i| sc.spawn(move || make_spec(spec, seed + 7919 * i as u64))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert!(res.iter().all(|(_, ok)| *ok), "{name} : grille hors profil");
    let levels: Vec<Level> = res.into_iter().map(|(l, _)| l).collect();
    for l in &levels {
        assert!(gen::check(&l.p));
    }
    let path = format!("assets/{name}.json");
    std::fs::write(&path, levels.serialize_json()).unwrap();
    println!("{name} : {count} grilles en {:.0} s → {path} ; scores {:?}", t0.elapsed().as_secs_f64(), levels.iter().map(|l| l.score).collect::<Vec<_>>());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "epreuve") {
        make_list("epreuve", 5, trial_spec(), 0xE9_0000);
    }
    // Rien par défaut : les campagnes publiées ne se régénèrent pas par mégarde.
    let skills: Vec<Skill> = Skill::ALL.iter().copied().filter(|s| args.iter().any(|a| a == s.file_stem())).collect();
    for skill in skills {
        if skill == Skill::Lucifer {
            println!("Lucifer se génère avec `cargo run --release --example genlucifer` (grilles curées, variantes).");
            continue;
        }
        let t0 = Instant::now();
        let count = skill.levels();
        if skill == Skill::Expert {
            let res = make_pooled(skill);
            write(skill, res, t0);
            continue;
        }
        let out: Arc<Mutex<Vec<Option<(Level, bool)>>>> = Arc::new(Mutex::new(vec![None; count]));
        let next = Arc::new(AtomicUsize::new(0));
        let threads: Vec<_> = (0..10)
            .map(|_| {
                let out = out.clone();
                let next = next.clone();
                std::thread::spawn(move || loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= count {
                        break;
                    }
                    let r = make(skill, i);
                    out.lock().unwrap()[i] = Some(r);
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        let res: Vec<(Level, bool)> = out.lock().unwrap().iter().map(|x| x.clone().unwrap()).collect();
        write(skill, res, t0);
    }
}

fn write(skill: Skill, res: Vec<(Level, bool)>, t0: Instant) {
    let count = res.len();
    let misses: Vec<usize> = res.iter().enumerate().filter(|(_, (_, ok))| !ok).map(|(i, _)| i + 1).collect();
    let levels: Vec<Level> = res.into_iter().map(|(l, _)| l).collect();
    for (i, l) in levels.iter().enumerate() {
        assert!(gen::check(&l.p), "{skill:?} {i}");
    }
    let path = format!("assets/levels_{}.json", skill.file_stem());
    std::fs::write(&path, levels.serialize_json()).unwrap();
    let summary: Vec<String> = levels
        .iter()
        .map(|l| format!("{}{}:{}{}", l.p.n, ["", "×2", "♞"][campaign::variant_of(&l.p) as usize], l.score, ["", "", "l", "c", "s", "P", "T", "Q", "X"][l.hardest as usize]))
        .collect();
    println!("{skill:?} : {count} niveaux en {:.0} s → {path}", t0.elapsed().as_secs_f64());
    println!("  {}", summary.join(" "));
    if !misses.is_empty() {
        println!("  ⚠ hors fenêtre (meilleur repli gardé) : niveaux {misses:?}");
    }
}
