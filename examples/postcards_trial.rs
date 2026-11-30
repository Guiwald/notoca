//! Essai des cartes postales (`docs/idees/oeufs_de_paques.md`, §4 « À part ») : pour chaque forme de
//! `regions::cartes`, combien de bonnes grilles par minute sur 10 fils, leur difficulté (technique la plus
//! fine, score p10/p50/p90), et les formes impossibles ou trop rares.
//!
//! `cargo run --release --example postcards_trial [secondes par forme] [nom de forme…]`
//!
//! Une « bonne » grille : la forme intacte, une solution unique (solveur exact), finie par le solveur
//! humain avec toutes ses techniques (impasse comprise) ; la répartition des techniques les plus fines dit
//! ce qu'il en reste sous un plafond plus bas. La taille (9 à 11) et la position de la forme sont tirées
//! à chaque essai. Avec 0 seconde, seuls les comptes de placements sont faits.
//!
//! Deux rythmes : à l'horloge (ce que demande l'essai), et par minute de calcul (temps de calcul consommé
//! divisé par les 10 fils), qui reste lisible quand la machine est chargée par ailleurs.

use regions::cartes::{self, Forme, FORMES};
use regions::gen::{self, FixedFail};
use regions::human::Tech;
use regions::rng::Rng;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const FILS: u64 = 10;
/// Sous ce rythme (bonnes grilles par minute de calcul sur 10 fils), une forme est dite trop rare.
const TROP_RARE: f64 = 2.0;

/// Temps de calcul du processus (tous fils), en secondes : la machine peut être chargée par ailleurs, et le
/// rythme à l'horloge n'en dit alors pas grand-chose. `getrusage` (macOS et Linux, 64 bits) ; le champ des
/// microsecondes est lu sur 32 bits, ce qui convient aux deux.
fn cpu_s() -> f64 {
    #[repr(C)]
    struct Tv {
        s: i64,
        us: i32,
        _pad: i32,
    }
    #[repr(C)]
    struct Ru {
        user: Tv,
        sys: Tv,
        _rest: [i64; 32],
    }
    extern "C" {
        fn getrusage(who: i32, r: *mut Ru) -> i32;
    }
    // SAFETY : `Ru` est plus grand que `struct rusage` ; `getrusage(RUSAGE_SELF = 0)` n'écrit que dedans.
    let mut r: Ru = unsafe { std::mem::zeroed() };
    unsafe { getrusage(0, &mut r) };
    r.user.s as f64 + r.user.us as f64 * 1e-6 + r.sys.s as f64 + r.sys.us as f64 * 1e-6
}

const NOMS_TECH: [&str; 9] = ["Voisines", "Complète", "Dernières", "Confinement", "Étouffement", "Paire", "Triplet", "Quadruplet", "Impasse"];

#[derive(Default)]
struct Bilan {
    essais: usize,
    refus: [usize; 4],
    /// (taille, indice de la technique la plus fine, score)
    bonnes: Vec<(usize, usize, u32)>,
    exemple: Option<cartes::Carte>,
}

fn refus_index(e: FixedFail) -> usize {
    match e {
        FixedFail::Masks => 0,
        FixedFail::Placement => 1,
        FixedFail::Unique => 2,
        FixedFail::Logic => 3,
    }
}

fn comptes(f: &Forme) -> String {
    let mut s = String::new();
    for n in f.tailles.0..=f.tailles.1 {
        if f.hauteur() > n || f.largeur() > n {
            s.push_str(&format!("  {n}: ne tient pas"));
            continue;
        }
        let (r0, c0) = f.centre(n);
        let c = gen::count_fixed_placements(n, &f.masques(n, r0, c0), 10_000_000);
        s.push_str(&format!("  {n}: {c:>8} ({} positions)", f.placements(n).len()));
    }
    s
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let secs: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(40);
    let only: Vec<&String> = args.iter().skip(1).collect();
    let formes: Vec<&'static Forme> = FORMES.iter().filter(|f| only.is_empty() || only.iter().any(|o| f.nom == o.as_str())).collect();

    println!("Placements compatibles, forme centrée (sur 47 622 en 9×9, 479 306 en 10×10, 5 296 790 en 11×11) :");
    for f in &formes {
        let t = Instant::now();
        let cases: Vec<String> = f.cases().iter().map(|c| c.to_string()).collect();
        println!("{:12} {}×{} cases {:8} trous {}{}   ({:.1} s)", f.nom, f.largeur(), f.hauteur(), cases.join("+"), f.trous(), comptes(f), t.elapsed().as_secs_f64());
    }
    if secs == 0 {
        return;
    }
    println!();
    println!("Essai : {secs} s par forme, {FILS} fils, techniques jusqu'à l'impasse.");
    for f in formes {
        let stop = Arc::new(AtomicBool::new(false));
        let t0 = Instant::now();
        let c0 = cpu_s();
        let fils: Vec<_> = (0..FILS)
            .map(|th| {
                let stop = stop.clone();
                std::thread::spawn(move || {
                    let mut rng = Rng::new(0xCA27E5 + th * 7919);
                    let mut b = Bilan::default();
                    while !stop.load(Ordering::Relaxed) {
                        let n = rng.range(f.tailles.0 as i32, f.tailles.1 as i32) as usize;
                        b.essais += 1;
                        match cartes::essai(f, n, Tech::Contradiction, &mut rng) {
                            Ok(c) => {
                                // La forme intacte et la solution unique, revérifiées ici.
                                let g = c.puzzle.geom();
                                assert!(c.masques.iter().enumerate().all(|(i, &m)| g.regions[i] == m), "{} déformée", f.nom);
                                assert!(gen::check(&c.puzzle), "{} : grille invalide", f.nom);
                                b.bonnes.push((n, c.grade.hardest.map_or(0, |t| t.index()), c.grade.score));
                                if b.exemple.is_none() {
                                    b.exemple = Some(c);
                                }
                            }
                            Err(e) => b.refus[refus_index(e)] += 1,
                        }
                    }
                    b
                })
            })
            .collect();
        std::thread::sleep(Duration::from_secs(secs));
        stop.store(true, Ordering::Relaxed);
        let mut tout = Bilan::default();
        for t in fils {
            let b = t.join().unwrap();
            tout.essais += b.essais;
            for k in 0..4 {
                tout.refus[k] += b.refus[k];
            }
            tout.bonnes.extend(b.bonnes);
            if tout.exemple.is_none() {
                tout.exemple = b.exemple;
            }
        }
        let minutes = t0.elapsed().as_secs_f64() / 60.0;
        // Minutes de 10 fils pleins : le temps de calcul consommé, divisé par 10.
        let minutes_cpu = (cpu_s() - c0) / 60.0 / FILS as f64;
        let bons = tout.bonnes.len();
        let rythme = bons as f64 / minutes;
        let rythme_cpu = bons as f64 / minutes_cpu;
        let mut scores: Vec<u32> = tout.bonnes.iter().map(|b| b.2).collect();
        scores.sort();
        let q = |x: f64| scores.get(((scores.len() as f64 - 1.0) * x).round() as usize).copied().unwrap_or(0);
        let mut techs = [0usize; 9];
        for b in &tout.bonnes {
            techs[b.1] += 1;
        }
        let mut tailles = String::new();
        for n in f.tailles.0..=f.tailles.1 {
            tailles.push_str(&format!(" {n}:{}", tout.bonnes.iter().filter(|b| b.0 == n).count()));
        }
        let sans_impasse = tout.bonnes.iter().filter(|b| b.1 < Tech::Contradiction.index()).count();
        let verdict = if bons == 0 {
            "IMPOSSIBLE (aucune en ce temps)"
        } else if rythme_cpu < TROP_RARE {
            "TROP RARE"
        } else {
            "tient"
        };
        println!(
            "{:12} {:6} essais {:5} bonnes ({:4.1} %)  {:7.1}/min à l'horloge  {:7.1}/min de calcul (dont {:7.1} sans impasse)  score p10/p50/p90 {}/{}/{}  [{}]",
            f.nom,
            tout.essais,
            bons,
            100.0 * bons as f64 / tout.essais.max(1) as f64,
            rythme,
            rythme_cpu,
            sans_impasse as f64 / minutes_cpu,
            q(0.1),
            q(0.5),
            q(0.9),
            verdict
        );
        let hist: Vec<String> = (0..9).filter(|&k| techs[k] > 0).map(|k| format!("{} {}", NOMS_TECH[k], techs[k])).collect();
        println!(
            "             refus : masques {}, placement {}, unicité {}, logique {} ; par taille{} ; plus fine : {}",
            tout.refus[0],
            tout.refus[1],
            tout.refus[2],
            tout.refus[3],
            tailles,
            hist.join(", ")
        );
        if let Some(c) = &tout.exemple {
            println!("             exemple {}×{}, score {} :", c.puzzle.n, c.puzzle.n, c.grade.score);
            for l in cartes::apercu(c).lines() {
                println!("               {l}");
            }
        }
    }
}
