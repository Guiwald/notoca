//! Sauvegarde de la progression : localStorage sur le web, un fichier JSON ailleurs.

use nanoserde::{DeJson, SerJson};
use regions::campaign::{Skill, CAMPAIGN_VERSION};

const SKILLS: usize = Skill::COUNT;

#[derive(Clone, Debug, Default, SerJson, DeJson)]
pub struct DayResult {
    /// Jour (jours depuis le 1er janvier 1970, UTC).
    pub day: u32,
    pub secs: u32,
    pub errors: u32,
    pub hints: u32,
    pub auto_cross: bool,
}

/// Une grille de campagne en cours, pour la reprendre si le jeu a été fermé.
#[derive(Clone, Debug, Default, PartialEq, SerJson, DeJson)]
pub struct Resume {
    pub skill: u8,
    pub level: u32,
    pub stars: Vec<u8>,
    pub crosses: Vec<u8>,
    pub auto: Vec<u8>,
    pub wrong: Vec<u8>,
    pub errors: u32,
    pub hints: u32,
    pub elapsed: f32,
}

#[derive(Clone, Debug, SerJson, DeJson)]
pub struct SaveData {
    /// Code de langue choisi, vide tant que le joueur n'a pas choisi.
    pub lang: String,
    pub sound: bool,
    /// Croix automatiques (désactivées par défaut).
    pub auto_cross: bool,
    /// Chrono affiché pendant la partie.
    pub show_timer: bool,
    /// Motifs dans les régions, en plus des couleurs : 0 discrets, 1 standard, 2 forts.
    #[nserde(default)]
    pub pattern_level: u8,
    /// Difficulté choisie (indice de `Skill`).
    pub skill: u8,
    /// Par difficulté : meilleures étoiles de chaque niveau (0 : pas encore fini).
    pub stars: Vec<Vec<u8>>,
    /// Par difficulté : meilleur temps de chaque niveau, en secondes (0 : pas encore fini).
    pub best: Vec<Vec<u32>>,
    /// Par difficulté : version des niveaux à laquelle se rapportent `stars` et `best`.
    pub campaign_ver: Vec<u32>,
    /// Univers choisi (identifiant).
    pub universe: String,
    /// Ce qui est débloqué (identifiants : univers, variantes, effets…).
    pub owned: Vec<String>,
    /// Ce qui est choisi (identifiants).
    pub equipped: Vec<String>,
    /// Déblocages déjà présentés au joueur.
    pub seen: Vec<String>,
    /// Défis du jour réussis.
    pub daily: Vec<DayResult>,
    /// Mode Chrono : meilleur palier atteint.
    pub chrono_best: u32,
    /// Étoiles gagnées au total (toutes campagnes).
    pub stars_total: u32,
    /// Grilles finies au total (tous modes).
    pub solved_total: u32,
    /// Grilles finies sans erreur ni indice.
    pub perfect_total: u32,
    /// Conseils et tutoriels déjà montrés.
    pub tips: Vec<String>,
    /// Grille de campagne en cours.
    #[nserde(default)]
    pub current: Option<Resume>,
}

impl Default for SaveData {
    fn default() -> SaveData {
        SaveData {
            lang: String::new(),
            sound: true,
            auto_cross: false,
            show_timer: true,
            pattern_level: 0,
            skill: 0,
            stars: vec![Vec::new(); SKILLS],
            best: vec![Vec::new(); SKILLS],
            campaign_ver: CAMPAIGN_VERSION.to_vec(),
            universe: String::new(),
            owned: Vec::new(),
            equipped: Vec::new(),
            seen: Vec::new(),
            daily: Vec::new(),
            chrono_best: 0,
            stars_total: 0,
            solved_total: 0,
            perfect_total: 0,
            tips: Vec::new(),
            current: None,
        }
    }
}

const KEY: &str = "regions_save_v1";

/// Grilles Difficiles à finir pour ouvrir Expert.
pub const EXPERT_AFTER: usize = 25;
/// Grilles Expert à finir pour ouvrir Lucifer.
pub const LUCIFER_AFTER: usize = 20;

impl SaveData {
    pub fn load() -> SaveData {
        let mut s = backend::read(KEY).and_then(|t| SaveData::deserialize_json(&t).ok()).unwrap_or_default();
        if s.upgrade() {
            s.store();
        }
        s
    }

    /// Remet d'aplomb une sauvegarde lue. Renvoie vrai si quelque chose a changé.
    fn upgrade(&mut self) -> bool {
        let mut changed = false;
        self.stars.resize(SKILLS, Vec::new());
        self.best.resize(SKILLS, Vec::new());
        self.campaign_ver.resize(SKILLS, 1);
        self.skill = self.skill.min(SKILLS as u8 - 1);
        for sk in 0..SKILLS {
            if self.campaign_ver[sk] != CAMPAIGN_VERSION[sk] {
                // Les niveaux ont changé : leurs étoiles ne valent plus, mais le total gagné reste.
                self.stars[sk].clear();
                self.best[sk].clear();
                self.campaign_ver[sk] = CAMPAIGN_VERSION[sk];
                changed = true;
            }
        }
        changed
    }

    pub fn store(&self) {
        backend::write(KEY, &self.serialize_json());
    }

    pub fn sk(&self) -> Skill {
        Skill::from_index(self.skill as usize)
    }

    pub fn level_stars(&self, skill: Skill, i: usize) -> u8 {
        self.stars[skill.index()].get(i).copied().unwrap_or(0)
    }

    pub fn level_best(&self, skill: Skill, i: usize) -> u32 {
        self.best[skill.index()].get(i).copied().unwrap_or(0)
    }

    /// Niveaux finis dans une campagne.
    pub fn done_count(&self, skill: Skill) -> usize {
        self.stars[skill.index()].iter().filter(|&&s| s > 0).count()
    }

    /// Étoiles de la campagne.
    pub fn skill_stars(&self, skill: Skill) -> u32 {
        self.stars[skill.index()].iter().map(|&s| s as u32).sum()
    }

    /// Premier niveau pas encore fini (le niveau suivant à jouer), ou le dernier.
    pub fn next_level(&self, skill: Skill, count: usize) -> usize {
        (0..count).find(|&i| self.level_stars(skill, i) == 0).unwrap_or(count.saturating_sub(1))
    }

    /// Un niveau est ouvert si tous les précédents sont finis, à trois niveaux d'avance près (on peut
    /// sauter une grille qui résiste).
    pub fn level_open(&self, skill: Skill, i: usize) -> bool {
        i <= self.next_level(skill, usize::MAX) + 2
    }

    /// Enregistre une grille de campagne finie. Renvoie les étoiles nouvellement gagnées.
    pub fn campaign_won(&mut self, skill: Skill, i: usize, stars: u8, secs: u32, perfect: bool) -> u32 {
        let sk = skill.index();
        if self.stars[sk].len() <= i {
            self.stars[sk].resize(i + 1, 0);
            self.best[sk].resize(i + 1, 0);
        }
        let old = self.stars[sk][i];
        let gained = stars.saturating_sub(old) as u32;
        self.stars[sk][i] = old.max(stars);
        let b = &mut self.best[sk][i];
        if *b == 0 || secs < *b {
            *b = secs;
        }
        self.stars_total += gained;
        self.solved_total += 1;
        if perfect {
            self.perfect_total += 1;
        }
        gained
    }

    /// Expert s'ouvre avec 25 grilles Difficiles finies ; Lucifer avec 20 grilles Expert.
    pub fn skill_open(&self, skill: Skill) -> bool {
        match skill {
            Skill::Expert => self.done_count(Skill::Hard) >= EXPERT_AFTER,
            Skill::Lucifer => self.done_count(Skill::Expert) >= LUCIFER_AFTER,
            _ => true,
        }
    }

    pub fn owns(&self, id: &str) -> bool {
        self.owned.iter().any(|o| o == id)
    }

    pub fn give(&mut self, id: &str) -> bool {
        if self.owns(id) {
            return false;
        }
        self.owned.push(id.to_string());
        true
    }

    pub fn tip_seen(&self, id: &str) -> bool {
        self.tips.iter().any(|t| t == id)
    }

    pub fn mark_tip(&mut self, id: &str) {
        if !self.tip_seen(id) {
            self.tips.push(id.to_string());
        }
    }
}

pub fn locale() -> Option<String> {
    backend::locale()
}

#[cfg(target_arch = "wasm32")]
mod backend {
    /// Version du plugin JS `regions_storage` (vérifiée par le chargeur de miniquad).
    #[no_mangle]
    pub extern "C" fn regions_storage_crate_version() -> u32 {
        1
    }

    extern "C" {
        fn regions_storage_get(key_ptr: *const u8, key_len: u32) -> u32;
        fn regions_storage_take(dst: *mut u8, len: u32);
        fn regions_storage_set(key_ptr: *const u8, key_len: u32, val_ptr: *const u8, val_len: u32);
        fn regions_locale_get() -> u32;
    }

    fn take(n: u32) -> Option<String> {
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        unsafe { regions_storage_take(buf.as_mut_ptr(), n) };
        String::from_utf8(buf).ok()
    }

    pub fn read(key: &str) -> Option<String> {
        take(unsafe { regions_storage_get(key.as_ptr(), key.len() as u32) })
    }

    pub fn write(key: &str, value: &str) {
        unsafe { regions_storage_set(key.as_ptr(), key.len() as u32, value.as_ptr(), value.len() as u32) }
    }

    pub fn locale() -> Option<String> {
        take(unsafe { regions_locale_get() })
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod backend {
    use std::path::PathBuf;

    fn dir() -> Option<PathBuf> {
        if cfg!(target_os = "android") {
            return Some(PathBuf::from("/data/data/fr.guiwald.regions/files"));
        }
        let home = std::env::var_os("HOME")?;
        let mut p = PathBuf::from(home);
        if cfg!(target_os = "macos") {
            p.push("Library/Application Support/regions");
        } else {
            p.push(".local/share/regions");
        }
        Some(p)
    }

    pub fn read(key: &str) -> Option<String> {
        std::fs::read_to_string(dir()?.join(format!("{key}.json"))).ok()
    }

    pub fn write(key: &str, value: &str) {
        if let Some(d) = dir() {
            let _ = std::fs::create_dir_all(&d);
            let tmp = d.join(format!("{key}.json.tmp"));
            if std::fs::write(&tmp, value).is_ok() {
                let _ = std::fs::rename(&tmp, d.join(format!("{key}.json")));
            }
        }
    }

    pub fn locale() -> Option<String> {
        if cfg!(target_os = "android") {
            return crate::android::locale();
        }
        ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty() && v != "C" && v != "POSIX")
    }
}
