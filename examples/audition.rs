//! Rendu hors jeu des ambiances par univers (étape 4 et soir du Pré) en WAV.
//!
//! Produit un extrait de 30 s et une version de 3 min pour chacune des cinq ambiances
//! (Pré jour, Pré soir, Atelier, Flotte, Jardin), avec des poses simulées dans le timbre
//! de chaque univers (comme `Audio::place`) et la mélodie de victoire d'une grille 8×8.
//!
//! Commande : `cargo run --release --example audition`

use regions::ambiance::{
    degre_hz, mesurer_audio, n_ech, Banque, Hasard, Role, Sequenceur, Univers, FREQ_ECH,
    GAIN_AMBIANCE, INDICE_BOURDON_I, INDICE_BOURDON_VI, PLAFOND_BANQUE_SECS, SEUIL_CRETE_AMBIANCE,
};
use std::f32::consts::{PI, TAU};
use std::fs;
use std::io;
use std::path::Path;

/// Durée de la version complète (3 min) et de l'extrait (30 s).
const DUREE_COMPLETE_SECS: f32 = 180.0;
const DUREE_EXTRAIT_SECS: f32 = 30.0;
/// Instant de la victoire (6 s avant la fin de la version 3 min).
const INSTANT_VICTOIRE_SECS: f32 = 174.0;
/// Fréquence d'images simulée (comme la boucle du jeu).
const FPS: f32 = 60.0;
/// Volume d'une pose dans `Audio::place` (`sfx.rs`, mélodie au maximum).
const VOL_POSE: f32 = 0.7;

/// Grille 8×8 valide (une pièce par ligne et colonne, aucune case adjacente).
/// Indice = colonne, valeur = ligne jouée (degré pentatonique).
const SOLUTION_8X8: [usize; 8] = [0, 3, 6, 1, 4, 7, 2, 5];

/// Résumé d'un rendu pour le tableau final.
struct ResumeRendu {
    nom_fichier: &'static str,
    duree_banque: f32,
    ram_natif_mo: f64,
    crete_amb: f32,
    ecart_pose_db: f32,
    part_silence: f32,
}

/// Écrit un fichier WAV mono 16 bits PCM à 22 050 Hz (sans dépendance externe).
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
    octets.extend_from_slice(&1u16.to_le_bytes());
    octets.extend_from_slice(&1u16.to_le_bytes());
    octets.extend_from_slice(&FREQ_ECH.to_le_bytes());
    octets.extend_from_slice(&(FREQ_ECH * 2).to_le_bytes());
    octets.extend_from_slice(&2u16.to_le_bytes());
    octets.extend_from_slice(&16u16.to_le_bytes());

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

/// Enveloppe de pose identique à `env` dans `sfx.rs`.
fn env_pose(t: f32, attaque: f32, dur: f32) -> f32 {
    if t < attaque {
        t / attaque
    } else {
        (1.0 - (t - attaque) / (dur - attaque).max(1e-4)).max(0.0).powf(1.8)
    }
}

/// Pose du Pré : corde pincée boisée (identique à `synth_pluck` dans `sfx.rs`).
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

/// Pose de l'Atelier : marimba (identique à `wave = 5` dans `sfx.rs`).
fn synthetiser_pose_atelier(hz: f32) -> Vec<f32> {
    let dur = 0.30f32;
    let total = n_ech(dur);
    let mut ph = 0.0f32;
    (0..total)
        .map(|i| {
            let tt = i as f32 / FREQ_ECH as f32;
            ph += hz / FREQ_ECH as f32;
            let s = (ph * TAU).sin() + 0.25 * (ph * 4.0 * TAU).sin() * (-tt * 14.0).exp();
            s * env_pose(tt, 0.004, dur) * 0.45
        })
        .collect()
}

/// Pose de Flotte : bip FM (identique à `wave = 6` dans `sfx.rs`).
fn synthetiser_pose_flotte(hz: f32) -> Vec<f32> {
    let dur = 0.20f32;
    let total = n_ech(dur);
    let mut ph = 0.0f32;
    let mut ph2 = 0.0f32;
    (0..total)
        .map(|i| {
            let tt = i as f32 / FREQ_ECH as f32;
            ph += hz / FREQ_ECH as f32;
            ph2 += hz * 2.0 / FREQ_ECH as f32;
            let idx = 1.5 * (1.0 - tt / 0.15).max(0.0);
            let s = (ph * TAU + idx * (ph2 * TAU).sin()).sin();
            s * env_pose(tt, 0.004, dur) * 0.45
        })
        .collect()
}

/// Pose du Jardin : bloc de bois (identique à `synth_wood` dans `sfx.rs`).
fn synthetiser_pose_jardin(hz: f32) -> Vec<f32> {
    let dur = 0.14f32;
    let fc = (2.0 * hz).min(FREQ_ECH as f32 * 0.4);
    let q = 8.0f32;
    let w0 = TAU * fc / FREQ_ECH as f32;
    let al = w0.sin() / (2.0 * q);
    let (a0, a1, a2) = (1.0 + al, -2.0 * w0.cos(), 1.0 - al);
    let (b0, b2) = (al / a0, -al / a0);
    let (a1, a2) = (a1 / a0, a2 / a0);
    let gain = 0.22 / ((fc / q) / (FREQ_ECH as f32 * 0.5)).sqrt();
    let mut r = Hasard::new(4321 + hz as u32);
    let (mut x1, mut x2, mut y1, mut y2) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut ph = 0.0f32;
    (0..n_ech(dur))
        .map(|i| {
            let t = i as f32 / FREQ_ECH as f32;
            let x = if t < 0.06 { r.signe() * (1.0 - t / 0.06) } else { 0.0 };
            let y = b0 * x + b2 * x2 - a1 * y1 - a2 * y2;
            x2 = x1;
            x1 = x;
            y2 = y1;
            y1 = y;
            ph += hz / FREQ_ECH as f32;
            let body = (ph * TAU).sin() * (-t / 0.035).exp();
            let fade = if t > dur - 0.01 { ((dur - t) / 0.01).max(0.0) } else { 1.0 };
            ((y * gain).clamp(-0.6, 0.6) + 0.4 * body) * fade
        })
        .collect()
}

/// Synthétise les 8 notes de pose (grille 8×8) dans le timbre de `univers`.
fn synthetiser_poses_univers(univers: Univers) -> Vec<Vec<f32>> {
    let base = univers.base_hz();
    (0..8)
        .map(|r| {
            let hz = degre_hz(base, r);
            match univers {
                Univers::Pre => synthetiser_pose_pre(hz),
                Univers::Atelier => synthetiser_pose_atelier(hz),
                Univers::Flotte => synthetiser_pose_flotte(hz),
                Univers::Jardin => synthetiser_pose_jardin(hz),
            }
        })
        .collect()
}

/// Bruit filtré en passe-bande (identique à `band_noise` dans `sfx.rs`).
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
        let e = env_pose(t, 0.004, dur);
        out.push((lp1 - lp2) * e * vol);
    }
    out
}

/// Reniflement du hérisson après la victoire du Pré (`synth_sniff` dans `sfx.rs`).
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

/// Extrait les `secs` premières secondes avec un fondu de sortie en cosinus de 50 ms.
fn decouper_extrait(source: &[f32], secs: f32) -> Vec<f32> {
    let len = n_ech(secs).min(source.len());
    let mut out = source[..len].to_vec();
    let fondu = n_ech(0.05).min(len);
    for i in 0..fondu {
        let u = (fondu - 1 - i) as f32 / fondu as f32;
        let g = 0.5 - 0.5 * (PI * u).cos();
        out[len - fondu + i] *= g;
    }
    out
}

/// Rend une ambiance sur 3 min et en extrait 30 s, vérifie les mesures et écrit les WAV.
fn rendre_ambiance(
    nom_fichier: &'static str,
    titre: &str,
    univers: Univers,
    soir: bool,
    graine: u32,
    reniflement: &[f32],
    dossier: &Path,
) -> io::Result<ResumeRendu> {
    let banque = Banque::pour(univers, soir);
    let duree_banque = banque.duree_totale();
    assert!(
        duree_banque <= PLAFOND_BANQUE_SECS,
        "banque {nom_fichier} dépasse {:.1} s ({duree_banque:.2} s)",
        PLAFOND_BANQUE_SECS
    );

    // Poses simulées dans le timbre propre de l'univers.
    let poses = synthetiser_poses_univers(univers);
    let crete_pose = poses
        .iter()
        .flat_map(|p| p.iter())
        .fold(0.0f32, |m, &v| m.max(v.abs()))
        * VOL_POSE;

    let len = n_ech(DUREE_COMPLETE_SECS);
    let mut piste_amb = vec![0.0f32; len];
    let mut piste_jeu = vec![0.0f32; len];

    let mut seq = Sequenceur::pour(univers, soir, graine);
    let mut actives: Vec<(usize, usize, f32)> = Vec::new();

    // Quelques poses simulées à intervalles irréguliers (7 à 15,5 s).
    let mut hasard_poses = Hasard::new(graine ^ 0xA5A5_5A5A);
    let mut prochaine_pose = hasard_poses.entre(6.5, 10.5);
    let mut victoire_declenchee = false;
    let mut nb_poses = 0usize;
    let mut nb_notes_voix = 0usize;
    let mut nb_textures = 0usize;
    let mut max_actives = 0usize;

    let mut i0 = 0usize;
    let mut trame = 0usize;

    while i0 < len {
        trame += 1;
        let fin = (((trame as f64) * (FREQ_ECH as f64) / (FPS as f64)).round() as usize).min(len);
        let dt = (fin - i0) as f32 / FREQ_ECH as f32;
        let t_reel = i0 as f32 / FREQ_ECH as f32;

        // Pose simulée dans le timbre de l'univers (comme `Audio::place`).
        if !victoire_declenchee && t_reel >= prochaine_pose && t_reel < INSTANT_VICTOIRE_SECS - 2.0
        {
            let ligne = hasard_poses.indice(poses.len());
            seq.on_pose(ligne);
            mixer_dans(&mut piste_jeu, i0, &poses[ligne], VOL_POSE);
            nb_poses += 1;
            prochaine_pose = t_reel + hasard_poses.entre(7.0, 15.5);
        }

        // Victoire à la fin : effacement en 0,5 s et mélodie de la grille colonne par colonne.
        if !victoire_declenchee && t_reel >= INSTANT_VICTOIRE_SECS {
            victoire_declenchee = true;
            seq.on_victoire();
            for (col, &ligne) in SOLUTION_8X8.iter().enumerate() {
                let dep = i0 + n_ech(col as f32 * 0.09);
                mixer_dans(&mut piste_jeu, dep, &poses[ligne], VOL_POSE);
            }
            if univers == Univers::Pre {
                let dep_sniff = i0 + n_ech(SOLUTION_8X8.len() as f32 * 0.09 + 0.15);
                mixer_dans(&mut piste_jeu, dep_sniff, reniflement, 1.0);
            }
        }

        // Avancement du séquenceur (mode vagues : aucun son bouclé).
        for ev in seq.avancer(dt) {
            if ev.indice < banque.echantillons.len() {
                actives.push((ev.indice, 0, ev.volume));
                match ev.role {
                    Role::Voix(_) => nb_notes_voix += 1,
                    Role::Texture => nb_textures += 1,
                    Role::Bourdon => {}
                }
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

    // Mesures et contrôles sur l'ambiance seule.
    let mes_amb = mesurer_audio(&piste_amb);
    let ecart_pose_db = if mes_amb.crete > 1e-9 && crete_pose > 1e-9 {
        20.0 * (mes_amb.crete / crete_pose).log10()
    } else {
        -120.0
    };
    assert!(!mes_amb.a_nan, "{nom_fichier} : NaN ou Inf dans l'ambiance");
    assert!(
        mes_amb.crete <= SEUIL_CRETE_AMBIANCE && ecart_pose_db <= -6.0,
        "{nom_fichier} : crête {:.3} trop proche de la pose {:.3} ({ecart_pose_db:.1} dB)",
        mes_amb.crete,
        crete_pose
    );
    assert!(
        mes_amb.composante_continue.abs() < 1e-3,
        "{nom_fichier} : composante continue {:.6} >= 1e-3",
        mes_amb.composante_continue
    );

    // Mélange final (ambiance + poses + victoire).
    let mut mix_complet = Vec::with_capacity(len);
    for (&a, &j) in piste_amb.iter().zip(piste_jeu.iter()) {
        mix_complet.push(a + j);
    }
    let mes_mix = mesurer_audio(&mix_complet);
    assert!(!mes_mix.a_nan, "{nom_fichier} : NaN ou Inf dans le mix final");
    assert!(mes_mix.crete < 1.0, "{nom_fichier} : saturation détectée ({:.3})", mes_mix.crete);

    // Écriture des deux fichiers WAV (3 min et extrait 30 s).
    let chemin_3m = dossier.join(format!("{nom_fichier}_3min.wav"));
    let chemin_30s = dossier.join(format!("{nom_fichier}_30s.wav"));
    ecrire_wav(&chemin_3m, &mix_complet)?;
    let extrait = decouper_extrait(&mix_complet, DUREE_EXTRAIT_SECS);
    ecrire_wav(&chemin_30s, &extrait)?;

    // Affichage détaillé des mesures.
    let ram_natif_mo = banque.memoire_natif_octets() as f64 / 1_000_000.0;
    let ram_web_mo = banque.memoire_web_octets() as f64 / 1_000_000.0;
    println!("=== {titre} ({:.2} Hz) ===", univers.base_hz());
    println!(
        "  Banque   : {} sons, {:.2} s (natif {:.2} Mo, web ~{:.2} Mo)",
        banque.echantillons.len(),
        duree_banque,
        ram_natif_mo,
        ram_web_mo
    );
    for k in [INDICE_BOURDON_I, INDICE_BOURDON_VI] {
        let e = &banque.echantillons[k];
        println!(
            "  Vague {k}  : {:.2} s, {:.1} Hz, bords ({:.6}, {:.6})",
            banque.infos[k].duree,
            banque.infos[k].freq_hz,
            e[0],
            e[e.len() - 1]
        );
    }
    println!(
        "  Ambiance : crête {:.3} ({ecart_pose_db:.1} dB sous pose {:.3}), RMS {:.1} dBFS, DC {:.2e}, silence {:.0} %",
        mes_amb.crete,
        crete_pose,
        mes_amb.rms_db,
        mes_amb.composante_continue,
        mes_amb.part_silence * 100.0
    );
    println!(
        "  Activité : {} phrases, {} notes voix 1, {} textures, {} poses simulées, {} sons max",
        seq.phrases_jouees(),
        nb_notes_voix,
        nb_textures,
        nb_poses,
        max_actives
    );
    println!(
        "  Fichiers : {} et {} (crête mix {:.3})",
        chemin_30s.display(),
        chemin_3m.display(),
        mes_mix.crete
    );

    Ok(ResumeRendu {
        nom_fichier,
        duree_banque,
        ram_natif_mo,
        crete_amb: mes_amb.crete,
        ecart_pose_db,
        part_silence: mes_amb.part_silence,
    })
}

fn main() -> io::Result<()> {
    let dossier = Path::new("audition");
    fs::create_dir_all(dossier)?;
    let reniflement = synthetiser_reniflement();

    let programme = [
        ("pre_jour", "Le Pré — jour", Univers::Pre, false, 7u32),
        ("pre_soir", "Le Pré — soir (nuit dans le pré)", Univers::Pre, true, 19u32),
        ("atelier", "Atelier", Univers::Atelier, false, 31u32),
        ("flotte", "Flotte", Univers::Flotte, false, 43u32),
        ("jardin", "Jardin", Univers::Jardin, false, 59u32),
    ];

    let mut resumes = Vec::with_capacity(programme.len());
    for (nom, titre, univers, soir, graine) in programme {
        resumes.push(rendre_ambiance(nom, titre, univers, soir, graine, &reniflement, dossier)?);
    }

    println!();
    println!("--- Synthèse des cinq ambiances ---");
    println!(
        "{:<10} {:>8} {:>9} {:>8} {:>10} {:>9}",
        "Ambiance", "Banque", "RAM natif", "Crête", "vs Pose", "Silence"
    );
    for r in &resumes {
        println!(
            "{:<10} {:>6.2} s {:>6.2} Mo {:>8.3} {:>7.1} dB {:>7.0} %",
            r.nom_fichier,
            r.duree_banque,
            r.ram_natif_mo,
            r.crete_amb,
            r.ecart_pose_db,
            r.part_silence * 100.0
        );
    }
    Ok(())
}
