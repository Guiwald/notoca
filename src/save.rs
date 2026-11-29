//! Sauvegarde de la progression : localStorage sur le web, un fichier JSON ailleurs.

use nanoserde::{DeJson, SerJson};
use regions::campaign::{Skill, CAMPAIGN_VERSION};

const SKILLS: usize = Skill::COUNT;

#[derive(Clone, Debug, Default, SerJson, DeJson)]
#[nserde(default)]
pub struct DayResult {
    /// Jour (jours depuis le 1er janvier 1970, UTC).
    pub day: u32,
    pub secs: u32,
    pub errors: u32,
    pub hints: u32,
    pub auto_cross: bool,
}

/// Une grille en cours, pour la reprendre si le jeu a été fermé.
#[derive(Clone, Debug, Default, PartialEq, SerJson, DeJson)]
#[nserde(default)]
pub struct Resume {
    /// Le mode : 0 campagne (`skill`, `level`), 1 Épreuve d'entrée, 2 la Porte, 3 défi du jour (`level` est
    /// alors le jour).
    pub mode: u8,
    pub skill: u8,
    pub level: u32,
    pub stars: Vec<u8>,
    pub crosses: Vec<u8>,
    pub auto: Vec<u8>,
    pub wrong: Vec<u8>,
    pub errors: u32,
    pub hints: u32,
    pub elapsed: f32,
    /// Journal des pièces justes, dans l'ordre de pose : la case, puis 0 (rien), 1 (une erreur depuis la
    /// pièce précédente) ou 2 (un indice). Sert aux cases du message partagé.
    pub log: Vec<u8>,
}

#[derive(Clone, Debug, SerJson, DeJson)]
#[nserde(default)]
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
    /// Épreuve d'entrée : essais faits (chaque essai prend la grille suivante de la réserve).
    pub trial_tries: u32,
    /// La Porte de Lucifer : essais faits.
    pub gate_tries: u32,
    /// Grille de l'Épreuve d'entrée en cours (chaque mode a sa grille en cours, pour ne jamais effacer celle
    /// d'un autre).
    pub trial_current: Option<Resume>,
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
            trial_tries: 0,
            gate_tries: 0,
            trial_current: None,
        }
    }
}

const KEY: &str = "regions_save_v1";
/// Copie d'une sauvegarde illisible, gardée avant qu'on écrive par-dessus.
const KEY_BACKUP: &str = "regions_save_v1_illisible";

/// Grilles Difficiles à finir (les trois premiers chapitres, toutes) pour ouvrir Expert.
pub const EXPERT_AFTER: usize = 30;
/// Grilles Expert à finir (les deux premiers chapitres, toutes) pour ouvrir Lucifer.
pub const LUCIFER_AFTER: usize = 20;

impl SaveData {
    pub fn load() -> SaveData {
        let text = backend::read(KEY);
        let mut s = match text.as_deref().map(SaveData::parse) {
            Some(Some(s)) => s,
            Some(None) => {
                // Illisible : on garde le texte de côté plutôt que de le perdre à la prochaine écriture.
                backend::write(KEY_BACKUP, text.as_deref().unwrap_or(""));
                SaveData::default()
            }
            None => SaveData::default(),
        };
        if s.upgrade() {
            s.store();
        }
        s
    }

    /// Lit une sauvegarde (sans la remettre d'aplomb).
    pub fn parse(text: &str) -> Option<SaveData> {
        SaveData::deserialize_json(text).ok()
    }

    /// Remet d'aplomb une sauvegarde lue. Renvoie vrai si quelque chose a changé.
    fn upgrade(&mut self) -> bool {
        let mut changed = false;
        self.stars.resize(SKILLS, Vec::new());
        self.best.resize(SKILLS, Vec::new());
        self.campaign_ver.resize(SKILLS, 1);
        self.skill = self.skill.min(SKILLS as u8 - 1);
        // La v0.1 ouvrait Expert après 25 grilles Difficiles quelconques : qui l'avait garde son accès.
        if self.campaign_ver[Skill::Expert.index()] < 2 && self.done_count(Skill::Hard) >= 25 && self.give(OWN_TRIAL) {
            changed = true;
        }
        for sk in 0..SKILLS {
            if self.campaign_ver[sk] != CAMPAIGN_VERSION[sk] {
                // Les niveaux ont changé : leurs étoiles ne valent plus, mais le total gagné reste.
                self.stars[sk].clear();
                self.best[sk].clear();
                self.campaign_ver[sk] = CAMPAIGN_VERSION[sk];
                // Une grille en cours de cette campagne n'est plus la même grille.
                if self.current.as_ref().map_or(false, |r| r.mode == 0 && r.skill as usize == sk) {
                    self.current = None;
                }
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

    /// Les `count` premières grilles d'une campagne sont toutes finies.
    pub fn first_done(&self, skill: Skill, count: usize) -> bool {
        (0..count).all(|i| self.level_stars(skill, i) > 0)
    }

    /// Expert s'ouvre avec les chapitres D1 à D3 finis, ou l'Épreuve d'entrée réussie ; Lucifer avec les
    /// chapitres E1 et E2, ou la Porte franchie.
    pub fn skill_open(&self, skill: Skill) -> bool {
        match skill {
            Skill::Expert => self.first_done(Skill::Hard, EXPERT_AFTER) || self.owns(OWN_TRIAL),
            Skill::Lucifer => self.first_done(Skill::Expert, LUCIFER_AFTER) || self.owns(OWN_GATE),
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

    /// La grille en cours d'un mode (`Resume::mode`) : chacun a la sienne.
    pub fn resume_slot(&mut self, mode: u8) -> &mut Option<Resume> {
        match mode {
            1 => &mut self.trial_current,
            _ => &mut self.current,
        }
    }

    pub fn resume_of(&self, mode: u8) -> Option<&Resume> {
        match mode {
            1 => self.trial_current.as_ref(),
            _ => self.current.as_ref(),
        }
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

/// Marque « Épreuve d'entrée réussie ».
pub const OWN_TRIAL: &str = "epreuve";
/// Marque « Porte de Lucifer franchie ».
pub const OWN_GATE: &str = "porte";

pub fn locale() -> Option<String> {
    backend::locale()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une sauvegarde de la v0.1.1, telle qu'écrite par cette version (grille en cours comprise).
    const V011: &str = r#"{"lang":"fr","sound":true,"auto_cross":false,"show_timer":true,"pattern_level":1,"skill":0,"stars":[[3,2,3],[1],[],[],[]],"best":[[41,60,52],[300],[],[],[]],"campaign_ver":[2,2,2,1,1],"universe":"pre","owned":[],"equipped":[],"seen":[],"daily":[],"chrono_best":0,"stars_total":9,"solved_total":4,"perfect_total":3,"tips":["tuto_done"],"current":{"skill":0,"level":3,"stars":[2],"crosses":[0,1],"auto":[],"wrong":[7],"errors":1,"hints":0,"elapsed":12.5}}"#;

    /// Une sauvegarde v0.1.1 qui avait ouvert Expert (25 grilles Difficiles, pas forcément les premières) et
    /// l'avait choisi.
    fn v011_expert() -> String {
        let hard: Vec<String> = (0..30).map(|i| if [3, 9, 20].contains(&i) { "0".into() } else { "1".into() }).collect();
        V011.replace(r#""stars":[[3,2,3],[1],[],[],[]]"#, &format!(r#""stars":[[3,2,3],[1],[{}],[2,1],[]]"#, hard.join(",")))
            .replace(r#""skill":0"#, r#""skill":3"#)
            .replace(r#""campaign_ver":[2,2,2,1,1]"#, r#""campaign_ver":[2,2,2,1,1]"#)
    }

    #[test]
    fn v011_expert_unlock_survives() {
        let mut s = SaveData::parse(&v011_expert()).expect("lisible");
        assert_eq!(s.done_count(Skill::Hard), 27);
        assert!(!s.first_done(Skill::Hard, EXPERT_AFTER));
        s.upgrade();
        assert!(s.skill_open(Skill::Expert), "Expert, ouvert en v0.1.1, doit le rester");
        assert_eq!(s.sk(), Skill::Expert);
        // La campagne Expert a changé : ses étoiles repartent de zéro, mais l'accès reste.
        assert!(s.stars[Skill::Expert.index()].is_empty());
    }

    #[test]
    fn reads_a_v011_save() {
        let mut s = SaveData::parse(V011).expect("sauvegarde v0.1.1 illisible");
        s.upgrade();
        assert_eq!(s.lang, "fr");
        assert_eq!(s.pattern_level, 1);
        assert_eq!(s.level_stars(Skill::Easy, 0), 3);
        assert_eq!(s.level_best(Skill::Medium, 0), 300);
        assert_eq!(s.stars_total, 9);
        assert!(s.tip_seen("tuto_done"));
        let r = s.current.as_ref().expect("grille en cours perdue");
        assert_eq!((r.mode, r.skill, r.level, r.errors), (0, 0, 3, 1));
        assert!(r.log.is_empty());
        assert_eq!(s.trial_tries, 0);
    }

    /// Ce qu'on écrit se relit à l'identique.
    #[test]
    fn round_trip() {
        let mut s = SaveData::parse(V011).unwrap();
        s.upgrade();
        s.give(OWN_TRIAL);
        let t = s.serialize_json();
        let back = SaveData::parse(&t).unwrap();
        assert_eq!(back.serialize_json(), t);
        assert!(back.skill_open(Skill::Expert));
    }

    /// Une campagne régénérée efface sa grille en cours, pas celle des autres.
    #[test]
    fn regenerated_campaign_drops_its_resume() {
        let mut s = SaveData::parse(V011).unwrap();
        s.campaign_ver[0] = 1;
        s.upgrade();
        assert!(s.current.is_none());
        assert!(s.stars[0].is_empty());
        let mut s = SaveData::parse(V011).unwrap();
        assert_ne!(s.campaign_ver[3], CAMPAIGN_VERSION[3], "Expert est bien régénéré dans ce cas");
        s.upgrade();
        assert!(s.current.is_some(), "la grille Facile en cours reste");
    }

    /// Chaque mode a sa grille en cours : l'Épreuve n'efface pas la campagne.
    #[test]
    fn resume_slots_are_separate() {
        let mut s = SaveData::parse(V011).unwrap();
        *s.resume_slot(1) = Some(Resume { mode: 1, level: 2, ..Default::default() });
        assert!(s.current.is_some());
        assert_eq!(s.resume_of(1).map(|r| r.level), Some(2));
        assert_eq!(s.resume_of(0).map(|r| r.level), Some(3));
    }

    #[test]
    fn expert_opens_after_three_hard_chapters() {
        let mut s = SaveData::default();
        assert!(!s.skill_open(Skill::Expert));
        for i in 0..29 {
            s.campaign_won(Skill::Hard, i, 1, 100, false);
        }
        assert!(!s.skill_open(Skill::Expert));
        s.campaign_won(Skill::Hard, 29, 1, 100, false);
        assert!(s.skill_open(Skill::Expert));
        assert!(!s.skill_open(Skill::Lucifer));
    }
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
