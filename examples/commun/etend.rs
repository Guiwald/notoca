//! Allonge une réserve déjà publiée (la Porte, l'Épreuve) sans toucher aux grilles qu'elle a : l'ancien fichier, moins son
//! crochet final, reste le début du nouveau, octet pour octet. Un joueur à son cinquième essai continue donc à la sixième.

use nanoserde::{DeJson, SerJson};
use regions::campaign::Level;
use regions::gen;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// Porte `assets/{nom}.json` à `total` grilles ; `grille(i)` fabrique la grille n° i, toujours la même. Avec `mesure`, n'écrit
/// rien : c'est pour savoir combien de temps cela prendra. Quatre fils, pas un de plus : la machine sert à autre chose.
pub fn etend(nom: &str, total: usize, mesure: bool, grille: impl Fn(u64) -> Level + Sync) {
    let t0 = Instant::now();
    let chemin = format!("assets/{nom}.json");
    let avant = std::fs::read_to_string(&chemin).unwrap();
    let mut grilles: Vec<Level> = DeJson::deserialize_json(&avant).unwrap();
    let deja = grilles.len();
    let (prochaine, faites) = (AtomicUsize::new(deja), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = prochaine.fetch_add(1, Ordering::SeqCst);
                if i >= total {
                    break;
                }
                let t = Instant::now();
                let l = grille(i as u64);
                println!("{nom} {} : score {}, {:.0} s", i + 1, l.score, t.elapsed().as_secs_f64());
                faites.lock().unwrap().push((i, l));
            });
        }
    });
    let mut faites = faites.into_inner().unwrap();
    faites.sort_by_key(|f| f.0);
    grilles.extend(faites.into_iter().map(|f| f.1));
    for (i, l) in grilles.iter().enumerate() {
        assert!(gen::check(&l.p), "{nom} {}", i + 1);
        assert!(grilles[..i].iter().all(|a| a.p.solution != l.p.solution), "{nom} {} : une solution déjà vue", i + 1);
    }
    let texte = grilles.serialize_json();
    assert!(texte.starts_with(&avant[..avant.len() - 1]), "les grilles publiées ne bougent pas");
    println!("{nom} : {deja} grilles, puis {} en {:.0} s", grilles.len(), t0.elapsed().as_secs_f64());
    if !mesure {
        std::fs::write(&chemin, texte).unwrap();
    }
}
