//! Les musiques de base habillées (retour du 8/12/2026 : « rends-les épiques »), rendues en WAV et
//! mesurées, avant et après.
//!
//! `cargo run --release --example audition_epique -- <dossier>` écrit, pour chaque candidate et chaque
//! habillage (`nue` = la version du 7/12, `retenue`, `epique`) :
//! - `…_partie` : une partie simulée de 37 s au Pré (comme `audition_bases`) : un premier geste à 1 s, 12 pièces
//!   posées avec leur note, la victoire à 31 s ; volumes du jeu, « Ambiance » au 2e cran ;
//! - `…_seule` : la musique seule, à plein, 35 s.
//!
//! Plus la musique du Pré, pour comparer. Toutes les versions « seule » ont **le même gain** (celui qui met la
//! crête du Pré à 0,5) : une version plus ample s'entend donc plus forte ou plus faible, sans tricherie. Les
//! graines sont fixes (celles des extraits du 7/12 : piano 28, harpe 8, électrique 4, Pré 30), pour que avant
//! et après jouent les mêmes phrases.
//!
//! Il écrit aussi `mesures.md` : crêtes, sauts entre échantillons, niveau par rapport au Pré, grave des queues,
//! place des notes des poses, durée et mémoire de la banque, temps de synthèse.
//!
//! Rien de ce qui est écrit n'entre dans le dépôt.

use regions::ambiance::effets::Biquad;
use regions::ambiance::{
    bouquet, etage, figure_pouls, rendre_ambiance_seule, suivre_gain, Banque, Base, Grandeur, Pouls, Role, Sequenceur, Univers, FREQ_ECH,
    GAINS_ETAGES, GAIN_AMBIANCE, INDICE_TEXTURE_DEBUT, INDICE_VOIX1_DEBUT, NB_NOTES_VOIX1,
};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

const DUREE: f32 = 37.0;
const GESTE: f32 = 1.0;
const PREMIERE_POSE: f32 = 3.0;
const ECART_POSES: f32 = 2.4;
const POSES: u32 = 12;
const VICTOIRE: f32 = 31.0;
/// « Ambiance » au 2e cran sur 3 ; « Mélodie » à plein.
const AMB: f32 = 2.0 / 3.0;
const MELODIE: f32 = 1.0;
const FS: f32 = FREQ_ECH as f32;

/// La corde pincée du Pré (`sfx.rs`, `synth_pluck`), recopiée : Karplus-Strong, 0,45 s.
fn corde_pincee(f: f32, dur: f32) -> Vec<f32> {
    let n = |s: f32| (s * FS) as usize;
    let len = ((FS / f).round() as usize).max(2);
    let mut graine = 1234u32 + f as u32;
    let mut bruit = || {
        graine ^= graine << 13;
        graine ^= graine >> 17;
        graine ^= graine << 5;
        (graine as f32 / u32::MAX as f32) * 2.0 - 1.0
    };
    let mut buf: Vec<f32> = (0..len).map(|i| if i < n(0.008).max(len) { bruit() } else { 0.0 }).collect();
    let decay = (0.001f32).powf(1.0 / (dur * f)).min(0.9995);
    let (mut out, mut idx, mut lp) = (Vec::with_capacity(n(dur)), 0usize, 0.0f32);
    for i in 0..n(dur) {
        let (a, b) = (buf[idx], buf[(idx + 1) % len]);
        buf[idx] = 0.5 * (a + b) * decay;
        idx = (idx + 1) % len;
        lp += (a - lp) * 0.6;
        let t = i as f32 / FS;
        let fade = if t > dur - 0.03 { ((dur - t) / 0.03).max(0.0) } else { 1.0 };
        out.push(lp * 0.55 * fade);
    }
    out
}

/// La note de pose d'une ligne (`degree`) au Pré : la pentatonique sur trois octaves depuis La 220 Hz.
fn note_pose(degree: usize) -> Vec<f32> {
    let pas = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26, 28, 31, 33];
    corde_pincee(220.0 * 2f32.powf(pas[degree.min(14)] as f32 / 12.0), 0.45)
}

struct Voix {
    son: Vec<f32>,
    pos: usize,
    vol: f32,
    /// Vrai pour le fond de l'ambiance (bourdons, textures, pouls), qui s'éteint en 1,5 s à la victoire.
    fond: bool,
    /// Vrai pour une note de pose (ou la mélodie de la victoire) : la piste des poses.
    pose: bool,
}

/// Une partie simulée au Pré : `(piste de la musique, piste des poses, instants des poses en s)`.
fn partie(banque: &Banque, mut seq: Sequenceur) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let dt = 1.0 / 60.0;
    let total = (DUREE * FS) as usize;
    let (mut musique, mut poses_piste) = (vec![0.0f32; total], vec![0.0f32; total]);
    let mut voix: Vec<Voix> = Vec::new();
    let pouls_son = figure_pouls(Univers::Pre.base_hz());
    let mut pouls = Pouls::new(7);
    let (mut gain, mut poses, mut fondu) = (0.0f32, 0u32, 1.0f32);
    let lignes = [3usize, 0, 6, 2, 7, 4, 1, 5, 2, 6, 0, 4];
    let mut instants = Vec::new();
    let mut victoire = false;
    let (mut trame, mut i0) = (0usize, 0usize);
    while i0 < total {
        trame += 1;
        let t = trame as f32 * dt;
        let fin = ((t * FS) as usize).min(total);
        while poses < POSES && t >= PREMIERE_POSE + poses as f32 * ECART_POSES {
            let l = lignes[poses as usize];
            seq.on_pose(l);
            voix.push(Voix { son: note_pose(l), pos: 0, vol: 0.7 * MELODIE, fond: false, pose: true });
            instants.push(i0 as f32 / FS);
            poses += 1;
        }
        if !victoire && t >= VICTOIRE {
            victoire = true;
            seq.on_victoire();
            let vol = 0.45 * GAIN_AMBIANCE * gain.max(0.55) * AMB;
            for idx in bouquet(banque) {
                voix.push(Voix { son: banque.echantillons[idx].clone(), pos: 0, vol, fond: false, pose: false });
            }
            for (c, &l) in [3usize, 5, 2, 7, 4, 6, 1, 0].iter().enumerate() {
                let mut son = vec![0.0f32; (c as f32 * 0.22 * FS) as usize];
                son.extend(note_pose(l));
                voix.push(Voix { son, pos: 0, vol: 0.7 * MELODIE, fond: false, pose: true });
            }
        }
        if victoire {
            fondu = (fondu - dt / 1.5).max(0.0);
        } else {
            let e = etage(t >= GESTE, poses, POSES, t);
            gain = suivre_gain(gain, e, dt);
            if e > 0 {
                let g = GAIN_AMBIANCE * gain.max(GAINS_ETAGES[e as usize]) * AMB;
                for note in seq.avancer(dt) {
                    if e <= 1 && note.role != Role::Bourdon {
                        continue;
                    }
                    let fond = note.indice < INDICE_VOIX1_DEBUT || note.indice >= INDICE_TEXTURE_DEBUT;
                    voix.push(Voix { son: banque.echantillons[note.indice].clone(), pos: 0, vol: note.volume * g, fond, pose: false });
                }
                if pouls.avancer(t, e >= 3) {
                    voix.push(Voix { son: pouls_son.clone(), pos: 0, vol: 0.9 * g * seq.gain_courant(), fond: true, pose: false });
                }
            }
        }
        for v in &mut voix {
            let f = if v.fond { fondu } else { 1.0 };
            let piste = if v.pose { &mut poses_piste } else { &mut musique };
            for s in &mut piste[i0..fin] {
                if v.pos < v.son.len() {
                    *s += v.son[v.pos] * v.vol * f;
                    v.pos += 1;
                }
            }
        }
        voix.retain(|v| v.pos < v.son.len());
        i0 = fin;
    }
    let n = (0.4 * FS) as usize;
    for k in 0..n {
        musique[total - 1 - k] *= k as f32 / n as f32;
        poses_piste[total - 1 - k] *= k as f32 / n as f32;
    }
    (musique, poses_piste, instants)
}

fn ecrire_wav(chemin: &Path, ech: &[f32]) {
    let data = (ech.len() * 2) as u32;
    let mut o = Vec::with_capacity(44 + data as usize);
    o.extend_from_slice(b"RIFF");
    o.extend_from_slice(&(36 + data).to_le_bytes());
    o.extend_from_slice(b"WAVEfmt ");
    o.extend_from_slice(&16u32.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&FREQ_ECH.to_le_bytes());
    o.extend_from_slice(&(FREQ_ECH * 2).to_le_bytes());
    o.extend_from_slice(&2u16.to_le_bytes());
    o.extend_from_slice(&16u16.to_le_bytes());
    o.extend_from_slice(b"data");
    o.extend_from_slice(&data.to_le_bytes());
    for &v in ech {
        o.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(chemin, o).expect("écriture du WAV");
}

fn crete(e: &[f32]) -> f32 {
    e.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

fn rms_db(e: &[f32]) -> f32 {
    let r = (e.iter().map(|v| (v * v) as f64).sum::<f64>() / e.len().max(1) as f64).sqrt();
    20.0 * (r.max(1e-12) as f32).log10()
}

fn filtre(e: &[f32], f: impl Fn() -> Vec<Biquad>) -> Vec<f32> {
    let mut v = e.to_vec();
    for b in f() {
        b.appliquer(&mut v);
    }
    v
}

/// Le médium où chantent les poses : 200 à 2 000 Hz.
fn medium(e: &[f32]) -> Vec<f32> {
    filtre(e, || vec![Biquad::passe_haut(200.0, 0.707), Biquad::passe_haut(200.0, 0.707), Biquad::passe_bas(2000.0, 0.707), Biquad::passe_bas(2000.0, 0.707)])
}

/// Le grave : sous 150 Hz, filtre raide (48 dB par octave : une fondamentale à 255 Hz y fuit à −39 dB).
fn grave(e: &[f32]) -> Vec<f32> {
    filtre(e, || vec![Biquad::passe_bas(150.0, 0.707); 4])
}

/// La place des poses : pour chaque pose, l'écart (dB) entre la pose et la musique dans le médium, sur les 0,3 s
/// qui suivent. Rend `(le pire, la médiane)`.
fn place_des_poses(musique: &[f32], poses: &[f32], instants: &[f32]) -> (f32, f32) {
    let (m, p) = (medium(musique), medium(poses));
    let mut ecarts: Vec<f32> = instants
        .iter()
        .map(|&t| {
            let a = (t * FS) as usize;
            let b = (a + (0.3 * FS) as usize).min(m.len());
            rms_db(&p[a..b]) - rms_db(&m[a..b])
        })
        .collect();
    ecarts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (ecarts[0], ecarts[ecarts.len() / 2])
}

/// Le plus grand saut entre deux échantillons voisins de toute la banque (un clic se voit ici), et le pire bord.
fn sauts(b: &Banque) -> (f32, f32) {
    let mut saut = 0.0f32;
    let mut bord = 0.0f32;
    for e in &b.echantillons {
        saut = e.windows(2).fold(saut, |m, w| m.max((w[1] - w[0]).abs()));
        bord = bord.max(e[0].abs()).max(e[e.len() - 1].abs());
    }
    (saut, bord)
}

/// Ce que l'habillage ajoute aux notes de la voix (la salle, l'écho, le chorus), en dB sous l'énergie des notes
/// nues : `énergie(habillée − nue) / énergie(nue)`. Rien pour la version nue.
fn salle_ajoutee(b: &Banque, nue: &Banque) -> Option<f32> {
    if b.grandeur == Grandeur::Nue {
        return None;
    }
    let (mut ajout, mut sec) = (0.0f64, 0.0f64);
    for i in INDICE_VOIX1_DEBUT..INDICE_VOIX1_DEBUT + NB_NOTES_VOIX1 {
        let (h, n) = (&b.echantillons[i], &nue.echantillons[i]);
        ajout += h.iter().enumerate().map(|(k, v)| ((v - n.get(k).copied().unwrap_or(0.0)) as f64).powi(2)).sum::<f64>();
        sec += n.iter().map(|v| (v * v) as f64).sum::<f64>();
    }
    Some(10.0 * ((ajout / sec) as f32).log10())
}

/// La part du grave (sous 150 Hz) des notes de la voix, en dB sous leur énergie : `(dans la note sèche, de 0 à
/// 1,45 s ; dans la queue, après)`. La queue ne bave pas dans le grave si sa part est sous celle de la note.
fn grave_des_queues(b: &Banque) -> (f32, Option<f32>) {
    let sec = (1.45 * FS) as usize;
    let (mut tot, mut gr, mut tot_s, mut gr_s) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut queue = true;
    let e2 = |v: &[f32]| v.iter().map(|x| (x * x) as f64).sum::<f64>();
    for e in &b.echantillons[INDICE_VOIX1_DEBUT..INDICE_VOIX1_DEBUT + NB_NOTES_VOIX1] {
        let g = grave(e);
        let s = sec.min(e.len());
        tot_s += e2(&e[..s]);
        gr_s += e2(&g[..s]);
        if e.len() <= sec + 100 {
            queue = false;
            continue;
        }
        tot += e2(&e[sec..]);
        gr += e2(&g[sec..]);
    }
    let db = |a: f64, b: f64| 10.0 * ((a / b.max(1e-20)) as f32).log10();
    (db(gr_s, tot_s), queue.then(|| db(gr, tot)))
}

fn main() {
    let dossier = std::env::args().nth(1).expect("usage : audition_epique <dossier>");
    let dossier = Path::new(&dossier);
    std::fs::create_dir_all(dossier).expect("dossier");
    let graines = [28u32, 8, 4];
    let g_pre = 30u32;

    let pre = Banque::pour(Univers::Pre, false);
    let pre_seule = rendre_ambiance_seule(&pre, 35.0, 60.0, g_pre);
    let gain_seule = 0.5 / crete(&pre_seule);
    let rms_pre = rms_db(&pre_seule);
    let (pre_mus, pre_poses, pre_t) = partie(&pre, Sequenceur::pour(Univers::Pre, false, g_pre));
    let rms_pre_partie = rms_db(&pre_mus);
    let (pire_pre, med_pre) = place_des_poses(&pre_mus, &pre_poses, &pre_t);

    let mut md = String::new();
    let _ = writeln!(md, "# Mesures (rendu du {})\n", "8/12/2026");
    let _ = writeln!(
        md,
        "Niveaux par rapport au Pré ; « poses » = écart pose − musique dans 200–2 000 Hz sur les 0,3 s après chaque pose \
         (le pire / la médiane des 12) ; « salle ajoutée » = énergie que l'habillage ajoute aux notes de la voix, sous celle des notes nues ; « grave notes / queues » = part sous 150 Hz de l'énergie des notes sèches (0 à 1,45 s), puis de leurs queues.\n"
    );
    let _ = writeln!(
        md,
        "| Musique | Seule, niveau / Pré | Crête seule | Partie, niveau / Pré | Crête partie | Poses pire / médiane | Salle ajoutée | Grave notes / queues | Plus grand saut | Pire bord | Banque | Mémoire natif / web | Synthèse (4 univers) |"
    );
    let _ = writeln!(md, "|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    let _ = writeln!(
        md,
        "| Pré (référence) | 0,0 dB | 0.500 | 0,0 dB | {:.3} | {:+.1} / {:+.1} dB | – | – | {:.4} | – | {:.1} s | {:.1} / {:.1} Mo | – |",
        crete(&pre_mus.iter().zip(&pre_poses).map(|(a, b)| a + b).collect::<Vec<_>>()),
        pire_pre,
        med_pre,
        sauts(&pre).0,
        pre.duree_totale(),
        pre.memoire_natif_octets() as f64 / 1e6,
        pre.memoire_web_octets() as f64 / 1e6
    );

    for (k, base) in Base::TOUTES.into_iter().enumerate() {
        for grandeur in Grandeur::TOUTES {
            // Le temps de synthèse : la banque pour chacun des 4 univers (le pire compte : c'est une image figée).
            let mut pire_ms = 0.0f64;
            // (le meilleur de 5 essais pour chaque univers : la machine fait aussi autre chose).
            for u in Univers::TOUS {
                let mut meilleur = f64::MAX;
                for _ in 0..5 {
                    let t0 = Instant::now();
                    let _ = Banque::de_base_avec(base, u, grandeur);
                    meilleur = meilleur.min(t0.elapsed().as_secs_f64() * 1000.0);
                }
                pire_ms = pire_ms.max(meilleur);
            }
            let b = Banque::de_base_avec(base, Univers::Pre, grandeur);
            let seule = rendre_ambiance_seule(&b, 35.0, 60.0, graines[k]);
            let (mus, poses, inst) = partie(&b, Sequenceur::de_base_avec(base, Univers::Pre, grandeur, graines[k]));
            let mix: Vec<f32> = mus.iter().zip(&poses).map(|(a, p)| a + p).collect();
            let (pire, med) = place_des_poses(&mus, &poses, &inst);
            let (saut, bord) = sauts(&b);
            let _ = writeln!(
                md,
                "| {} {} | {:+.1} dB | {:.3} | {:+.1} dB | {:.3} | {:+.1} / {:+.1} dB | {} | {} | {:.4} | {:.5} | {:.1} s | {:.1} / {:.1} Mo | {:.0} ms |",
                base.slug(),
                grandeur.slug(),
                rms_db(&seule) - rms_pre,
                crete(&seule) * gain_seule,
                rms_db(&mus) - rms_pre_partie,
                crete(&mix),
                pire,
                med,
                salle_ajoutee(&b, &Banque::de_base_avec(base, Univers::Pre, Grandeur::Nue)).map_or("–".to_string(), |a| format!("{a:.1} dB")),
                {
                    let (n, q) = grave_des_queues(&b);
                    format!("{n:.1} / {}", q.map_or("–".to_string(), |q| format!("{q:.1} dB")))
                },
                saut,
                bord,
                b.duree_totale(),
                b.memoire_natif_octets() as f64 / 1e6,
                b.memoire_web_octets() as f64 / 1e6,
                pire_ms
            );
            let rang = match grandeur {
                Grandeur::Nue => 1,
                Grandeur::Retenue => 3,
                Grandeur::Epique => 5,
            };
            let nom = match grandeur {
                Grandeur::Nue => "avant",
                g => g.slug(),
            };
            let seule: Vec<f32> = seule.iter().map(|v| v * gain_seule).collect();
            ecrire_wav(&dossier.join(format!("{}_{}_{}_seule.wav", base.slug(), rang, nom)), &fondu(seule));
            ecrire_wav(&dossier.join(format!("{}_{}_{}_partie.wav", base.slug(), rang + 1, nom)), &mix);
        }
    }
    let pre_mix: Vec<f32> = pre_mus.iter().zip(&pre_poses).map(|(a, p)| a + p).collect();
    ecrire_wav(&dossier.join("pre_1_seule.wav"), &fondu(pre_seule.iter().map(|v| v * gain_seule).collect()));
    ecrire_wav(&dossier.join("pre_2_partie.wav"), &pre_mix);
    std::fs::write(dossier.join("mesures.md"), &md).expect("mesures");
    print!("{md}");
}

/// Les 0,4 dernières secondes en fondu.
fn fondu(mut e: Vec<f32>) -> Vec<f32> {
    let n = (0.4 * FS) as usize;
    let len = e.len();
    for k in 0..n {
        e[len - 1 - k] *= k as f32 / n as f32;
    }
    e
}
