//! Rendu hors jeu de l'ambiance du Pré (étape 0 du plan) : deux variantes en WAV.
//!
//! Produit 5 minutes et un extrait de 30 s pour « boucle » et « vagues », avec des poses simulées
//! (intervalles irréguliers de 3 à 12 s) et la mélodie de victoire d'une grille 8×8 à la fin.
//!
//! Commande : `cargo run --release --example audition`

use regions::ambiance::{
    degre_hz, mesurer_audio, n_ech, raccord_boucle, Banque, Hasard, Role, Sequenceur, Variante,
    BASE_PRE, FREQ_ECH, GAIN_AMBIANCE, INDICE_BOURDON_I, INDICE_BOURDON_VI, PLAFOND_BANQUE_SECS,
};
use std::f32::consts::TAU;
use std::fs;
use std::io;
use std::path::Path;

/// Durée des rendus complets et des extraits (secondes).
const DUREE_COMPLETE_SECS: f32 = 300.0;
const DUREE_EXTRAIT_SECS: f32 = 30.0;
/// Instant de la victoire (6 s avant la fin pour laisser la mélodie résonner).
const INSTANT_VICTOIRE_SECS: f32 = 294.0;
/// Fréquence d'images simulée (comme la boucle du jeu).
const FPS: f32 = 60.0;
/// Volume d'une pose dans `Audio::place` (`sfx.rs`, mélodie au maximum).
const VOL_POSE: f32 = 0.7;

/// Grille 8×8 valide (une pièce par ligne et colonne, aucune case adjacente même en diagonale).
/// Indice = colonne, valeur = ligne jouée (degré pentatonique).
const SOLUTION_8X8: [usize; 8] = [0, 3, 6, 1, 4, 7, 2, 5];

/// Écrit un fichier WAV mono 16 bits PCM à 22 050 Hz (en-tête écrit à la main, sans dépendance).
fn ecrire_wav(chemin: &Path, echantillons: &[f32]) -> io::Result<()> {
    let data_len = (echantillons.len() * 2) as u32;
    let mut octets = Vec::with_capacity(44 + data_len as usize);

    // Bloc RIFF.
    octets.extend_from_slice(b"RIFF");
    octets.extend_from_slice(&(36u32 + data_len).to_le_bytes());
    octets.extend_from_slice(b"WAVE");

    // Sous-bloc fmt (PCM linéaire, 1 canal, 22 050 Hz, 16 bits).
    octets.extend_from_slice(b"fmt ");
    octets.extend_from_slice(&16u32.to_le_bytes());
    octets.extend_from_slice(&1u16.to_le_bytes()); // PCM
    octets.extend_from_slice(&1u16.to_le_bytes()); // mono
    octets.extend_from_slice(&FREQ_ECH.to_le_bytes());
    octets.extend_from_slice(&(FREQ_ECH * 2).to_le_bytes()); // octets par seconde
    octets.extend_from_slice(&2u16.to_le_bytes()); // alignement d'un bloc
    octets.extend_from_slice(&16u16.to_le_bytes()); // bits par échantillon

    // Sous-bloc data.
    octets.extend_from_slice(b"data");
    octets.extend_from_slice(&data_len.to_le_bytes());
    for &s in echantillons {
        let propre = if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 };
        let v = (propre * 32_000.0).round() as i16;
        octets.extend_from_slice(&v.to_le_bytes());
    }

    fs::write(chemin, octets)
}

/// Note de pose du Pré : corde pincée boisée (même recette que `synth_pluck` dans `sfx.rs`).
fn synthetiser_pose_pre(hz: f32) -> Vec<f32> {
    let dur = 0.45f32;
    let total = n_ech(dur);
    let len = ((FREQ_ECH as f32 / hz).round() as usize).max(2);
    let mut r = Hasard::new(1234 + hz as u32);
    let mut buf: Vec<f32> = (0..len).map(|_| r.signe()).collect();
    let decay = (0.001f32).powf(1.0 / (dur * hz)).min(0.9995);
    let mut out = Vec::with_capacity(total);
    let mut idx = 0usize;
    let mut lp = 0.0f32;
    for i in 0..total {
        let a = buf[idx];
        let b = buf[(idx + 1) % len];
        buf[idx] = 0.5 * (a + b) * decay;
        idx = (idx + 1) % len;
        lp += (a - lp) * 0.6;
        let t = i as f32 / FREQ_ECH as f32;
        let fade = if t > dur - 0.03 { ((dur - t) / 0.03).max(0.0) } else { 1.0 };
        out.push(lp * 0.55 * fade);
    }
    out
}

/// Bruit filtré en passe-bande (même filtre d'un pôle que `band_noise` dans `sfx.rs`).
fn bruit_bande(graine: u32, bas: f32, haut: f32, dur: f32, vol: f32) -> Vec<f32> {
    let mut r = Hasard::new(graine);
    let a_haut = 1.0 - (-TAU * haut / FREQ_ECH as f32).exp();
    let a_bas = 1.0 - (-TAU * bas / FREQ_ECH as f32).exp();
    let (mut lp1, mut lp2) = (0.0f32, 0.0f32);
    let total = n_ech(dur);
    let mut out = Vec::with_capacity(total);
    for i in 0..total {
        let t = i as f32 / FREQ_ECH as f32;
        let x = r.signe();
        lp1 += (x - lp1) * a_haut;
        lp2 += (lp1 - lp2) * a_bas;
        let env = if t < 0.004 {
            t / 0.004
        } else {
            (1.0 - (t - 0.004) / (dur - 0.004).max(1e-4)).max(0.0).powf(1.8)
        };
        out.push((lp1 - lp2) * env * vol);
    }
    out
}

/// Reniflement du hérisson après la mélodie de victoire (`synth_sniff` dans `sfx.rs`).
fn synthetiser_reniflement() -> Vec<f32> {
    let mut v = bruit_bande(31, 2400.0, 3600.0, 0.05, 1.4);
    v.extend(std::iter::repeat(0.0).take(n_ech(0.04)));
    v.extend(bruit_bande(32, 2400.0, 3600.0, 0.05, 1.4));
    v
}

/// Mixe un échantillon dans `dest` à partir de `debut` avec le gain `vol`.
fn mixer_dans(dest: &mut [f32], debut: usize, source: &[f32], vol: f32) {
    if debut >= dest.len() {
        return;
    }
    let fin = (debut + source.len()).min(dest.len());
    for (o, &s) in dest[debut..fin].iter_mut().zip(source.iter()) {
        *o += s * vol;
    }
}

/// Extrait les `secs` premières secondes avec un doux fondu de sortie de 50 ms.
fn decouper_extrait(source: &[f32], secs: f32) -> Vec<f32> {
    let len = n_ech(secs).min(source.len());
    let mut out = source[..len].to_vec();
    let fondu = n_ech(0.05).min(len);
    for i in 0..fondu {
        let u = (fondu - 1 - i) as f32 / fondu as f32;
        let g = 0.5 - 0.5 * (std::f32::consts::PI * u).cos();
        out[len - fondu + i] *= g;
    }
    out
}

/// Rend une variante sur 5 minutes, vérifie les mesures et écrit le complet et l'extrait 30 s.
fn rendre_variante(
    nom: &str,
    variante: Variante,
    graine: u32,
    poses: &[Vec<f32>],
    reniflement: &[f32],
    crete_pose: f32,
    dossier: &Path,
) -> io::Result<()> {
    let banque = Banque::pre(variante);
    let duree_banque = banque.duree_totale();
    assert!(
        duree_banque <= PLAFOND_BANQUE_SECS,
        "banque {} dépasse le plafond de {:.1} s ({:.2} s)",
        nom,
        PLAFOND_BANQUE_SECS,
        duree_banque
    );

    let len = n_ech(DUREE_COMPLETE_SECS);
    let mut piste_amb = vec![0.0f32; len];
    let mut piste_jeu = vec![0.0f32; len];

    let mut seq = Sequenceur::new(variante, graine);
    let mut actives: Vec<(usize, usize, f32)> = Vec::new();
    let mut pos_bourdon = [0usize; 2];

    // Générateur séparé pour les poses simulées (intervalles irréguliers de 3 à 12 s).
    let mut hasard_poses = Hasard::new(graine ^ 0xA5A5_5A5A);
    let mut prochaine_pose = hasard_poses.entre(4.0, 7.5);
    let mut victoire_declenchee = false;
    let mut nb_poses = 0usize;
    let mut nb_notes_voix = 0usize;
    let mut max_actives = 0usize;

    let mut i0 = 0usize;
    let mut trame = 0usize;

    while i0 < len {
        trame += 1;
        let fin = (((trame as f64) * (FREQ_ECH as f64) / (FPS as f64)).round() as usize).min(len);
        let dt = (fin - i0) as f32 / FREQ_ECH as f32;
        let t_reel = i0 as f32 / FREQ_ECH as f32;

        // Poses simulées avant la victoire (une ligne au hasard dans 0..8, toutes les 3 à 12 s).
        if !victoire_declenchee && t_reel >= prochaine_pose && t_reel < INSTANT_VICTOIRE_SECS - 1.5
        {
            let ligne = hasard_poses.indice(poses.len());
            seq.on_pose(ligne);
            mixer_dans(&mut piste_jeu, i0, &poses[ligne], VOL_POSE);
            nb_poses += 1;
            prochaine_pose = t_reel + hasard_poses.entre(3.0, 12.0);
        }

        // Victoire à la fin : effacement en 0,5 s et mélodie colonne par colonne (comme `finish`).
        if !victoire_declenchee && t_reel >= INSTANT_VICTOIRE_SECS {
            victoire_declenchee = true;
            seq.on_victoire();
            for (col, &ligne) in SOLUTION_8X8.iter().enumerate() {
                let dep = i0 + n_ech(col as f32 * 0.09);
                mixer_dans(&mut piste_jeu, dep, &poses[ligne], VOL_POSE);
            }
            let dep_sniff = i0 + n_ech(SOLUTION_8X8.len() as f32 * 0.09 + 0.15);
            mixer_dans(&mut piste_jeu, dep_sniff, reniflement, 1.0);
        }

        // Avancement du séquenceur et mélange de l'ambiance sur cette image.
        for ev in seq.avancer(dt) {
            if ev.indice < banque.echantillons.len() {
                actives.push((ev.indice, 0, ev.volume));
                if matches!(ev.role, Role::Voix(_)) {
                    nb_notes_voix += 1;
                }
            }
        }
        let vols_b = seq.volumes_bourdon();
        for k in 0..2 {
            let v = vols_b[k] * 0.9;
            let d = &banque.echantillons[k];
            for sample in &mut piste_amb[i0..fin] {
                if v > 0.0 {
                    *sample += d[pos_bourdon[k]] * v;
                }
                pos_bourdon[k] = (pos_bourdon[k] + 1) % d.len();
            }
        }
        for voix in &mut actives {
            let s = &banque.echantillons[voix.0];
            for sample in &mut piste_amb[i0..fin] {
                if voix.1 < s.len() {
                    *sample += s[voix.1] * voix.2;
                    voix.1 += 1;
                }
            }
        }
        actives.retain(|v| v.1 < banque.echantillons[v.0].len());
        max_actives = max_actives.max(actives.len());
        i0 = fin;
    }

    for s in &mut piste_amb {
        *s *= GAIN_AMBIANCE;
    }

    // Mesures et vérifications sur l'ambiance seule (verdict §6.7).
    let mes_amb = mesurer_audio(&piste_amb);
    assert!(!mes_amb.a_nan, "{nom} : NaN ou Inf dans l'ambiance");
    assert!(
        mes_amb.crete < 0.25 && mes_amb.crete < crete_pose,
        "{nom} : crête ambiance {:.3} trop élevée (pose {:.3})",
        mes_amb.crete,
        crete_pose
    );
    assert!(
        mes_amb.composante_continue.abs() < 1e-3,
        "{nom} : composante continue {:.6} >= 1e-3",
        mes_amb.composante_continue
    );

    // Mélange final (ambiance + poses + victoire).
    let mut mix_complet = Vec::with_capacity(len);
    for (&a, &j) in piste_amb.iter().zip(piste_jeu.iter()) {
        mix_complet.push(a + j);
    }
    let mes_mix = mesurer_audio(&mix_complet);
    assert!(!mes_mix.a_nan, "{nom} : NaN ou Inf dans le mix final");
    assert!(mes_mix.crete < 1.0, "{nom} : saturation détectée ({:.3})", mes_mix.crete);

    // Écriture des deux fichiers WAV (5 min et extrait 30 s).
    let chemin_5m = dossier.join(format!("pre_{nom}_5min.wav"));
    let chemin_30s = dossier.join(format!("pre_{nom}_30s.wav"));
    ecrire_wav(&chemin_5m, &mix_complet)?;
    let extrait = decouper_extrait(&mix_complet, DUREE_EXTRAIT_SECS);
    ecrire_wav(&chemin_30s, &extrait)?;

    // Compte-rendu clair pour l'écoute et la comparaison mémoire.
    let ram_natif_mo = duree_banque as f64 * 44_100.0 * 2.0 * 4.0 / 1_000_000.0;
    let ram_web_mo = duree_banque as f64 * 48_000.0 * 4.0 / 1_000_000.0;
    println!("=== Le Pré — variante « {nom} » ===");
    println!(
        "  Banque   : {} sons, {:.2} s (natif {:.2} Mo, web ~{:.2} Mo)",
        banque.echantillons.len(),
        duree_banque,
        ram_natif_mo,
        ram_web_mo
    );
    match variante {
        Variante::Boucle => {
            for k in [INDICE_BOURDON_I, INDICE_BOURDON_VI] {
                let (saut, max_pas) = raccord_boucle(&banque.echantillons[k]);
                println!("  Raccord bourdon {k} : saut {saut:.5} (pas max {max_pas:.5})");
            }
        }
        Variante::Vagues => {
            for k in [INDICE_BOURDON_I, INDICE_BOURDON_VI] {
                let e = &banque.echantillons[k];
                println!(
                    "  Vague bourdon {k}   : {:.2} s, bords ({:.6}, {:.6})",
                    banque.infos[k].duree,
                    e[0],
                    e[e.len() - 1]
                );
            }
        }
    }
    println!(
        "  Ambiance : crête {:.3} (pose {:.3}), RMS {:.1} dBFS, DC {:.2e}, silence {:.0} %",
        mes_amb.crete,
        crete_pose,
        mes_amb.rms_db,
        mes_amb.composante_continue,
        mes_amb.part_silence * 100.0
    );
    println!(
        "  Activité : {} phrases, {} notes de 1re voix, {} poses simulées, {} voix simultanées max",
        seq.phrases_jouees(),
        nb_notes_voix,
        nb_poses,
        max_actives
    );
    println!(
        "  Mix WAV  : crête {:.3} ; écrit {} et {}",
        mes_mix.crete,
        chemin_5m.display(),
        chemin_30s.display()
    );
    Ok(())
}

fn main() -> io::Result<()> {
    let dossier = Path::new("audition");
    fs::create_dir_all(dossier)?;

    // Prépare les 8 notes de pose du Pré (grille 8×8) et le reniflement de victoire.
    let poses: Vec<Vec<f32>> = (0..8).map(|r| synthetiser_pose_pre(degre_hz(BASE_PRE, r))).collect();
    let reniflement = synthetiser_reniflement();
    let crete_pose = poses
        .iter()
        .flat_map(|p| p.iter())
        .fold(0.0f32, |m, &v| m.max(v.abs()))
        * VOL_POSE;

    rendre_variante("boucle", Variante::Boucle, 7, &poses, &reniflement, crete_pose, dossier)?;
    rendre_variante("vagues", Variante::Vagues, 7, &poses, &reniflement, crete_pose, dossier)?;
    Ok(())
}
