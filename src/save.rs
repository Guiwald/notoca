//! Sauvegarde de la progression : localStorage sur le web, un fichier JSON ailleurs.

use nanoserde::{DeJson, SerJson};
use regions::campaign::{Skill, CAMPAIGN_VERSION};

const SKILLS: usize = Skill::COUNT;

#[derive(Clone, Debug, Default, SerJson, DeJson)]
#[nserde(default)]
pub struct DayResult {
    /// Le jour du défi (jours depuis le 1er janvier 1970, à la date locale).
    pub day: u32,
    pub secs: u32,
    /// Poses refusées (sans les indices).
    pub errors: u32,
    pub hints: u32,
    pub auto_cross: bool,
    /// Le jour où il a été fini (un autre jour : défi rattrapé).
    pub played_on: u32,
    /// Médaille de temps (0 à 3) et étoiles (1 à 3).
    pub medal: u8,
    pub stars: u8,
    /// Une marque par pièce, dans l'ordre de pose finale (cases du message partagé).
    pub marks: Vec<u8>,
    /// Le meilleur temps quand on le refait (0 : jamais refait). Le résultat officiel, celui qu'on partage,
    /// ne change jamais.
    pub replay_best: u32,
}

impl DayResult {
    /// Défi rattrapé un autre jour.
    pub fn late(&self) -> bool {
        self.played_on != 0 && self.played_on != self.day
    }
}

/// Un palier du Chrono : ses manches jouées, sa meilleure médaille et ses records (avec et sans croix
/// automatiques), et le rythme du meilleur record (le Fantôme).
#[derive(Clone, Debug, Default, PartialEq, SerJson, DeJson)]
#[nserde(default)]
pub struct ChronoRecord {
    pub runs: u32,
    pub medal: u8,
    pub best_left: f32,
    pub best_left_auto: f32,
    /// Temps de la manche à chaque pièce posée, dans la meilleure manche.
    pub pace: Vec<f32>,
    pub pace_auto: Vec<f32>,
}

/// Une date à fêter (anniversaire, souvenir…), gardée sur ce seul appareil : un jour, un mois et un
/// pictogramme, jamais de nom.
#[derive(Clone, Debug, Default, PartialEq, SerJson, DeJson)]
#[nserde(default)]
pub struct DateToCelebrate {
    pub month: u8,
    pub day: u8,
    /// 0 gâteau, 1 cœur, 2 étoile, 3 hérisson.
    pub icon: u8,
}

/// La somme de contrôle d'un code cadeau : des poids impairs, donc tout signe changé se voit.
fn gift_sum(d: [u32; 3]) -> u32 {
    (d[0] * 7 + d[1] * 13 + d[2] * 19 + 5) % 32
}

/// Les pictogrammes d'une date à fêter.
pub const DATE_ICONS: u8 = 4;

impl DateToCelebrate {
    /// Le code cadeau de la date : « FETE- » et quatre signes (la date, le pictogramme, une somme de
    /// contrôle), à envoyer en privé.
    pub fn gift_code(&self) -> String {
        const A: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
        let v = ((self.month as u32 - 1) * 31 + (self.day as u32 - 1)) * DATE_ICONS as u32 + self.icon as u32;
        let d = [v / 1024 % 32, v / 32 % 32, v % 32];
        format!("FETE-{}{}{}{}", A[d[0] as usize] as char, A[d[1] as usize] as char, A[d[2] as usize] as char, A[gift_sum(d) as usize] as char)
    }

    /// Relit un code cadeau (espaces, minuscules et texte autour ignorés). Rien si le code est abîmé ou si la
    /// date n'existe pas.
    pub fn from_gift(text: &str) -> Option<DateToCelebrate> {
        const A: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
        let up: String = text.to_uppercase().chars().filter(|c| !c.is_whitespace()).collect();
        // Le dernier « FETE- » du texte (un message peut dire « fête » juste avant le code).
        let body = &up[up.rfind("FETE-")? + 5..];
        let digits: Vec<u32> = body.bytes().take(4).map(|b| A.iter().position(|&c| c == b).map(|p| p as u32)).collect::<Option<_>>()?;
        if digits.len() != 4 {
            return None;
        }
        let v = digits[0] * 1024 + digits[1] * 32 + digits[2];
        if gift_sum([digits[0], digits[1], digits[2]]) != digits[3] {
            return None;
        }
        let icon = (v % DATE_ICONS as u32) as u8;
        let md = v / DATE_ICONS as u32;
        let (month, day) = (md / 31 + 1, md % 31 + 1);
        let days_in = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        (month <= 12 && day <= days_in[month as usize - 1]).then_some(DateToCelebrate { month: month as u8, day: day as u8, icon })
    }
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
    /// Des croix automatiques ont servi pendant la partie (le 🪄 du message), même si le réglage a changé.
    pub auto_used: bool,
    /// Les gestes qui comptent pour les modes secrets (`regions::secrets`) ; absent d'une vieille sauvegarde.
    pub trace: regions::secrets::Trace,
    /// La grille a été ouverte avec les vies (`docs/idees/vies.md`) : elle garde cette règle à la reprise. Faux
    /// pour une grille d'avant le réglage.
    pub lives: bool,
    /// Les indices payés par une ampoule (ils n'ont pas coûté de cœur).
    pub bulb_hints: u32,
    /// Les vies : l'indice payé n'a pas encore servi (la grille n'a pas changé depuis) ; le redemander ne le
    /// paie pas une deuxième fois, même après la fermeture du jeu.
    pub hint_paid: bool,
    /// La version de la grille (les boîtes) : 0 normale, 1 corsée, 2 ardue.
    pub version: u8,
}

/// Un secret trouvé, et le jour où il l'a été.
#[derive(Clone, Debug, Default, PartialEq, SerJson, DeJson)]
#[nserde(default)]
pub struct SecretFound {
    pub id: String,
    pub day: u32,
}

#[derive(Clone, Debug, SerJson, DeJson)]
#[nserde(default)]
pub struct SaveData {
    /// Code de langue choisi, vide tant que le joueur n'a pas choisi.
    pub lang: String,
    pub sound: bool,
    /// Volume des effets, en crans baissés : 0 plein (la valeur d'une sauvegarde qui n'a pas ce champ), 3 coupé.
    pub fx_down: u8,
    /// L'ancien volume des notes des pièces, sans effet depuis le 24/12/2026 (elles suivent les effets) : lu et
    /// réécrit tel quel.
    pub melody_down: u8,
    /// Le « Calendrier vivant » coupé (les décors de certains jours, les moments rares). Allumé par défaut :
    /// le champ absent d'une ancienne sauvegarde vaut faux.
    pub calendar_off: bool,
    /// Les dates à fêter du joueur (huit au plus), sur ce seul appareil.
    pub dates: Vec<DateToCelebrate>,
    /// Les cartes postales faites (leur forme).
    pub postcards_done: Vec<String>,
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
    /// Grille de la Porte en cours.
    pub gate_current: Option<Resume>,
    /// Défis du jour commencés et pas finis : un par jour (l'archive comprise).
    pub daily_open: Vec<Resume>,
    /// Grille Lucifer en cours (à part de la campagne : un geste ailleurs ne l'efface pas).
    pub luc_current: Option<Resume>,
    /// Lucifer : tentatives par grille, le jour de la première victoire (0 : pas encore vaincue), et les
    /// tentatives qu'il avait fallu, figées à cette victoire (1 : aube dorée).
    pub luc_tries: Vec<u32>,
    pub luc_won: Vec<u32>,
    pub luc_won_tries: Vec<u32>,
    /// Chrono : un record par palier.
    pub chrono: Vec<ChronoRecord>,
    /// Le Fantôme du Chrono masqué.
    pub hide_ghost: bool,
    /// La patine (verdict §4.4) : grilles gagnées dans chaque univers (ordre de `progress::UNIVERSES`), et
    /// le jour de la première.
    pub patina: Vec<u32>,
    pub patina_since: Vec<u32>,
    /// Le Carnet (§4.7) : par carte, les grilles qui l'exigeaient résolues sans indice ; et les cartes
    /// ouvertes (un bit par carte).
    pub carnet: Vec<u32>,
    pub carnet_open: u32,
    /// Grilles de campagne gagnées au moins une fois sans erreur ni indice (`difficulté × 10 000 + grille`),
    /// pour l'insigne « 50 sans faute ».
    pub flawless: Vec<u32>,
    /// Meilleurs temps des grilles de campagne gagnées avec les croix automatiques (🪄), par difficulté : un
    /// tableau à part, jamais mêlé aux records ni aux étoiles des parties à la main.
    pub auto_best: Vec<Vec<u32>>,
    /// Les boîtes de Facile 1 à 10 (les premières venues) : le meilleur temps de la version corsée, puis de l'ardue, par niveau (0 : jamais
    /// finie). Vide dans une sauvegarde d'avant.
    pub boites_best: Vec<Vec<u32>>,
    /// Les mêmes temps pour tous les autres niveaux à boîtes : par difficulté, puis corsée et ardue, puis par niveau.
    pub boites_temps: Vec<Vec<Vec<u32>>>,
    /// Les corsées et les ardues finies avec les croix automatiques (`version × 100 000 + difficulté × 10 000 +
    /// niveau`) : ni boîte ni temps, mais le niveau est fini, et ouvre la suite.
    pub versions_auto: Vec<u32>,
    /// Les tableaux dont le joueur a levé le rideau (`difficulté × 5 + dizaine`), pour toujours : [`SaveData::rideau`].
    pub rideaux: Vec<u8>,
    /// Les étoiles d'avant les boîtes sont devenues des boîtes (une seule fois : [`SaveData::etoiles_en_boites`]).
    pub boites_partout: bool,
    /// Ce que le Sentier comptait de plus avant cette conversion : la barre ne baisse pas à la mise à jour. Zéro pour une
    /// partie commencée avec les boîtes. Seul le Sentier l'ajoute ([`SaveData::sentier_stars`]) : ce ne sont pas des boîtes.
    pub sentier_acquis: u32,
    /// Nombre de déblocages déjà vus dans la Vitrine (le point des nouveautés).
    pub vitrine_seen: u32,
    /// La réserve libre (après la dernière grille de chaque campagne) : grilles déjà gagnées, par difficulté,
    /// et la grille en cours.
    pub reserve_won: Vec<u32>,
    /// Les grilles en cours de la réserve libre, une par difficulté (`Resume::level` : [`reserve_key`]).
    pub reserve_open: Vec<Resume>,
    /// Les Fallas : l'année où la falla de l'accueil a brûlé (la première victoire du soir du 19 mars).
    pub crema_year: u16,
    /// Les secrets trouvés (la clé dorée de la Vitrine n'apparaît qu'avec le premier).
    pub secrets: Vec<SecretFound>,
    /// Le mode ombre : combien de fois chaque façon de jouer secrète, encore fermée, s'est vue, par taille
    /// (`regions::secrets::ombre_slot`). Rien ne s'affiche : on le lit dans le code de secours.
    pub ombre: Vec<u32>,
    /// La musique d'ambiance : 0 éteinte, 1 à 3 son volume (2 par défaut depuis la musique de base, 6/12).
    pub ambient_level: u8,
    /// La sauvegarde connaît la musique de base (6/12/2026). Absent d'une sauvegarde plus ancienne (faux) : si
    /// elle n'avait encore aucune musique, son « Ambiance » éteint par défaut s'allume, une fois.
    pub amb_base: bool,
    /// La sauvegarde connaît la v1.3, où l'Atelier se gagne. Absent d'une sauvegarde plus ancienne (faux) : son
    /// joueur avait l'Atelier dès le début ; il le garde, sans cérémonie de « nouvel univers ».
    pub geo_earned: bool,
    /// Le réglage « Vies » (`docs/idees/vies.md`) : trois cœurs par grille, là où les erreurs sont seulement
    /// comptées. Allumé pour une sauvegarde neuve (demande du propriétaire, 12/12/2026). Absent d'une sauvegarde
    /// plus ancienne : faux (nanoserde prend alors le défaut du type, pas celui de `SaveData`), son joueur garde
    /// les vies éteintes.
    pub lives: bool,
    /// Les ampoules en réserve (0 à `vies::BULBS_MAX`) : un indice payé par une ampoule ne coûte pas de cœur.
    pub bulbs: u8,
    /// Les trois ampoules offertes la première fois qu'on allume les vies, déjà données. Une sauvegarde neuve
    /// les reçoit d'emblée, avec les vies allumées.
    pub bulbs_given: bool,
    /// Réglages de la v1 : Mode vitesse, animations réduites, rejeu accéléré, gaucher, repères de « Deux par
    /// ligne ». `motion_asked` : la préférence du système a déjà été lue (premier lancement).
    pub speed: bool,
    pub reduce_motion: bool,
    pub motion_asked: bool,
    pub quick_replay: bool,
    pub left_handed: bool,
    pub pair_dots: bool,
    /// Vibrations coupées (elles sont actives par défaut, et marchent même son coupé).
    pub no_vibrate: bool,
}

/// Le texte est un JSON bien formé, d'au plus 64 niveaux d'imbrication. nanoserde 0.2 panique (`{"x":}`), tourne
/// sans fin (`{"x":[1`) ou s'enfonce trop loin (`[[[[…`) sur certains textes mal formés dans un champ inconnu, et
/// le jeu s'arrête alors net : un code de secours fabriqué ne doit pas pouvoir le faire tomber.
fn json_values_complete(text: &str) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    fn ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && b[*i].is_ascii_whitespace() {
            *i += 1;
        }
    }
    fn string(b: &[u8], i: &mut usize) -> bool {
        if b.get(*i) != Some(&b'"') {
            return false;
        }
        *i += 1;
        while *i < b.len() {
            match b[*i] {
                b'\\' => *i += 2,
                b'"' => {
                    *i += 1;
                    return true;
                }
                _ => *i += 1,
            }
        }
        false
    }
    fn value(b: &[u8], i: &mut usize, depth: u32) -> bool {
        if depth > 64 {
            return false;
        }
        ws(b, i);
        match b.get(*i) {
            Some(b'"') => string(b, i),
            Some(b'{') => {
                *i += 1;
                ws(b, i);
                if b.get(*i) == Some(&b'}') {
                    *i += 1;
                    return true;
                }
                loop {
                    ws(b, i);
                    if !string(b, i) {
                        return false;
                    }
                    ws(b, i);
                    if b.get(*i) != Some(&b':') {
                        return false;
                    }
                    *i += 1;
                    if !value(b, i, depth + 1) {
                        return false;
                    }
                    ws(b, i);
                    match b.get(*i) {
                        Some(b',') => *i += 1,
                        Some(b'}') => {
                            *i += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            Some(b'[') => {
                *i += 1;
                ws(b, i);
                if b.get(*i) == Some(&b']') {
                    *i += 1;
                    return true;
                }
                loop {
                    if !value(b, i, depth + 1) {
                        return false;
                    }
                    ws(b, i);
                    match b.get(*i) {
                        Some(b',') => *i += 1,
                        Some(b']') => {
                            *i += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            Some(c) if c.is_ascii_digit() || *c == b'-' => {
                let start = *i;
                while *i < b.len() && matches!(b[*i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
                    *i += 1;
                }
                *i > start
            }
            Some(_) => {
                for word in [&b"true"[..], b"false", b"null"] {
                    if b[*i..].starts_with(word) {
                        *i += word.len();
                        return true;
                    }
                }
                false
            }
            None => false,
        }
    }
    if !value(b, &mut i, 0) {
        return false;
    }
    ws(b, &mut i);
    i == b.len()
}

/// La clé d'une grille de la réserve libre dans les reprises : difficulté × 100 000 + rang.
const RESERVE_KEY: u32 = 100_000;

pub fn reserve_key(skill: Skill, k: u32) -> u32 {
    skill.index() as u32 * RESERVE_KEY + k
}

/// La grille en cours de la réserve d'une difficulté : son rang.
pub fn reserve_rank(key: u32) -> u32 {
    key % RESERVE_KEY
}

impl Default for SaveData {
    fn default() -> SaveData {
        SaveData {
            lang: String::new(),
            sound: true,
            fx_down: 0,
            melody_down: 0,
            calendar_off: false,
            dates: Vec::new(),
            postcards_done: Vec::new(),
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
            gate_current: None,
            daily_open: Vec::new(),
            luc_current: None,
            luc_tries: Vec::new(),
            luc_won: Vec::new(),
            luc_won_tries: Vec::new(),
            chrono: Vec::new(),
            hide_ghost: false,
            patina: Vec::new(),
            patina_since: Vec::new(),
            carnet: Vec::new(),
            carnet_open: 0,
            flawless: Vec::new(),
            auto_best: Vec::new(),
            boites_best: Vec::new(),
            boites_temps: Vec::new(),
            versions_auto: Vec::new(),
            rideaux: Vec::new(),
            boites_partout: false,
            sentier_acquis: 0,
            vitrine_seen: 0,
            reserve_won: Vec::new(),
            reserve_open: Vec::new(),
            crema_year: 0,
            secrets: Vec::new(),
            ombre: Vec::new(),
            ambient_level: 2,
            amb_base: true,
            geo_earned: true,
            // Les vies, allumées d'emblée (12/12/2026), avec leurs trois ampoules : les éteindre puis les
            // rallumer n'en redonne pas.
            lives: true,
            bulbs: crate::vies::BULBS_MAX,
            bulbs_given: true,
            speed: false,
            reduce_motion: false,
            motion_asked: false,
            quick_replay: false,
            left_handed: false,
            pair_dots: false,
            no_vibrate: false,
        }
    }
}

const KEY: &str = "regions_save_v1";
/// Copie d'une sauvegarde illisible, gardée avant qu'on écrive par-dessus.
const KEY_BACKUP: &str = "regions_save_v1_illisible";
/// Deux parties remplacées par un code de secours : la dernière d'abord, puis une plus ancienne, celle qui a le plus de
/// grilles finies ([`SaveData::copies_a_garder`]). Les réglages les rendent ([`SaveData::copies`]) : elles rattrapent un
/// code collé dans la mauvaise appli.
const KEYS_REMPLACEES: [&str; 2] = ["regions_save_v1_remplacee", "regions_save_v1_remplacee_2"];
/// La copie qu'on est en train de rendre, le temps que la partie en cours prenne sa place ([`SaveData::echange`]). Vide
/// sinon.
const KEY_ATTENTE: &str = "regions_save_v1_echange";

/// Une partie remplacée, qu'on peut reprendre.
pub struct Copie {
    cle: &'static str,
    texte: String,
    pub partie: SaveData,
}

/// Grilles Difficiles à finir (les trois premiers chapitres, toutes) pour ouvrir Expert.
pub const EXPERT_AFTER: usize = 30;
/// Grilles Expert à finir (les deux premiers chapitres, toutes) pour ouvrir Lucifer.
pub const LUCIFER_AFTER: usize = 20;

/// Une copie attend : l'échange s'est-il arrêté après que la partie en cours a pris sa place, et avant que la copie prenne
/// la sienne ? Alors la même partie est aux deux endroits, et c'est la copie en attente qu'il faut rendre.
fn echange_coupe(partie: Option<&str>, copies: &[Option<String>]) -> bool {
    partie.is_some() && copies.iter().any(|c| c.as_deref() == partie)
}

impl SaveData {
    /// Un coup de vibration de `ms` millisecondes, si le joueur ne les a pas coupées.
    pub fn vibre(&self, ms: u32) {
        if !self.no_vibrate {
            crate::haptique::coup(ms);
        }
    }

    /// Deux coups de vibration, si le joueur ne les a pas coupées.
    pub fn vibre_double(&self, ms: u32, pause: u32) {
        if !self.no_vibrate {
            crate::haptique::double(ms, pause);
        }
    }

    pub fn load() -> SaveData {
        let mut text = backend::read(KEY);
        if let Some(attente) = backend::read(KEY_ATTENTE).filter(|t| !t.is_empty()) {
            if echange_coupe(text.as_deref(), &KEYS_REMPLACEES.map(backend::read)) {
                backend::write(KEY, &attente);
                text = Some(attente);
            }
            backend::write(KEY_ATTENTE, "");
        }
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

    /// La sauvegarde en texte (pour le code de secours).
    pub fn to_json(&self) -> String {
        self.serialize_json()
    }

    /// Rien n'a encore été joué ni noté : cette partie peut être remplacée sans rien perdre. (Tous les modes comptent
    /// dans `solved_total` ; ceux qui se gagnent demandent d'autres grilles d'abord.)
    pub fn est_vide(&self) -> bool {
        self.solved_total == 0 && self.current.is_none() && self.daily_open.is_empty() && self.dates.is_empty()
    }

    /// Avant qu'un code de secours remplace cette partie : la garder de côté.
    pub fn garder_avant_remplacement(&self) {
        for (cle, texte) in self.copies_a_garder(KEYS_REMPLACEES.map(backend::read)) {
            backend::write(cle, &texte);
        }
    }

    /// Ce qu'il faut écrire pour garder cette partie, à la place de la dernière copie. Celle-ci recule d'une place, sauf si
    /// l'ancienne a plus de grilles finies : c'est toujours la plus petite des deux qui s'en va. Le même petit code collé
    /// dix fois ne chasse donc pas la vraie partie. Une partie où rien n'a été joué, ou déjà gardée, n'en chasse aucune.
    fn copies_a_garder(&self, [derniere, ancienne]: [Option<String>; 2]) -> Vec<(&'static str, String)> {
        if self.est_vide() {
            return Vec::new();
        }
        let texte = self.to_json();
        if derniere.as_ref() == Some(&texte) {
            return Vec::new();
        }
        let finies = |t: &Option<String>| t.as_deref().and_then(SaveData::parse).map(|p| p.solved_total);
        let recule = finies(&derniere) >= finies(&ancienne);
        let mut v: Vec<_> = derniere.filter(|_| recule).into_iter().map(|t| (KEYS_REMPLACEES[1], t)).collect();
        v.push((KEYS_REMPLACEES[0], texte));
        v
    }

    /// Les parties d'avant qu'on peut reprendre, la plus récente d'abord.
    pub fn copies(&self) -> Vec<Copie> {
        self.copies_lisibles(KEYS_REMPLACEES.map(backend::read))
    }

    /// Une copie illisible, vide, ou pareille à la partie en cours n'a rien à rendre.
    fn copies_lisibles(&self, lues: [Option<String>; 2]) -> Vec<Copie> {
        let ici = self.to_json();
        let lisible = |(cle, texte): (&'static str, Option<String>)| {
            let texte = texte.filter(|t| *t != ici)?;
            let partie = SaveData::parse(&texte).filter(|p| !p.est_vide())?;
            Some(Copie { cle, texte, partie })
        };
        KEYS_REMPLACEES.into_iter().zip(lues).filter_map(lisible).collect()
    }

    /// Avant de rendre cette copie : la partie en cours prend sa place. L'autre copie ne bouge pas.
    pub fn garder_a_la_place(&self, copie: &Copie) {
        for (cle, texte) in self.echange(copie) {
            backend::write(cle, &texte);
        }
    }

    /// Ce qu'il faut écrire pour cela, dans cet ordre : la copie attend sous une autre clé avant de laisser sa place. Le
    /// jeu peut s'arrêter entre deux écritures, chaque partie existe toujours quelque part ([`echange_coupe`]).
    fn echange(&self, copie: &Copie) -> Vec<(&'static str, String)> {
        if self.est_vide() {
            return Vec::new();
        }
        let ici = self.to_json();
        vec![(KEY_ATTENTE, copie.texte.clone()), (KEY, ici.clone()), (copie.cle, ici)]
    }

    /// La partie rendue est enregistrée : l'échange est fini.
    pub fn echange_fini() {
        backend::write(KEY_ATTENTE, "");
    }

    /// Remet d'aplomb une sauvegarde venue d'ailleurs (un code de secours).
    pub fn upgrade_public(&mut self) {
        self.upgrade();
    }

    /// Lit une sauvegarde (sans la remettre d'aplomb).
    pub fn parse(text: &str) -> Option<SaveData> {
        if !json_values_complete(text) {
            return None;
        }
        SaveData::deserialize_json(text).ok()
    }

    /// Remet d'aplomb une sauvegarde lue. Renvoie vrai si quelque chose a changé.
    fn upgrade(&mut self) -> bool {
        let mut changed = false;
        // Les vies : jamais plus de trois ampoules en réserve (un code de secours trafiqué non plus).
        if self.bulbs > crate::vies::BULBS_MAX {
            self.bulbs = crate::vies::BULBS_MAX;
            changed = true;
        }
        // L'ambiance a quatre crans (0 : éteinte).
        if self.ambient_level > 3 {
            self.ambient_level = 3;
            changed = true;
        }
        // Des dates à fêter lisibles (une sauvegarde trafiquée ne doit pas faire tomber l'éditeur).
        let days_in = [31u8, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        let before = self.dates.len();
        self.dates.retain(|d| (1..=12).contains(&d.month) && d.day >= 1 && d.day <= days_in[d.month as usize - 1]);
        self.dates.truncate(8);
        for d in &mut self.dates {
            d.icon = d.icon.min(DATE_ICONS - 1);
        }
        changed |= self.dates.len() != before;
        // La musique de base (6/12) : « Ambiance » s'allume pour qui n'avait encore aucune musique (il n'a jamais vu
        // l'interrupteur, éteint par défaut). Qui en avait une garde son réglage : son « éteint » est peut-être un
        // choix.
        if !self.amb_base {
            if self.ambient_level == 0 && !self.owned.iter().any(|o| o.starts_with("mus:")) {
                self.ambient_level = 2;
            }
            self.amb_base = true;
            changed = true;
        }
        // v1.3 : l'Atelier se gagne. Qui l'avait déjà (toute sauvegarde plus ancienne) le garde, déjà présenté.
        if !self.geo_earned {
            if self.owned.iter().any(|o| o == "uni:geo") && !self.seen.iter().any(|s| s == "uni:geo") {
                self.seen.push("uni:geo".to_string());
            }
            self.geo_earned = true;
            changed = true;
        }
        self.stars.resize(SKILLS, Vec::new());
        self.best.resize(SKILLS, Vec::new());
        self.auto_best.resize(SKILLS, Vec::new());
        self.campaign_ver.resize(SKILLS, 1);
        self.skill = self.skill.min(SKILLS as u8 - 1);
        // La v0.1 ouvrait Expert après 25 grilles Difficiles quelconques : qui l'avait garde son accès.
        if self.campaign_ver[Skill::Expert.index()] < 2 && self.done_count(Skill::Hard) >= 25 && self.give(OWN_TRIAL) {
            changed = true;
        }
        // Et Lucifer après 20 grilles Expert quelconques : les étoiles d'Expert vont être effacées (nouvelle
        // campagne), l'accès reste.
        if self.campaign_ver[Skill::Expert.index()] < 2 && self.campaign_ver[Skill::Lucifer.index()] < 2 && self.done_count(Skill::Expert) >= 20 && self.give(OWN_GATE) {
            changed = true;
        }
        // Expert, de la version 2 à la 3 : seules deux grilles ont changé, on n'efface qu'elles.
        let ex = Skill::Expert.index();
        if self.campaign_ver[ex] == 2 && CAMPAIGN_VERSION[ex] == 3 {
            for &i in &regions::campaign::EXPERT_V3_CHANGED {
                if let Some(x) = self.stars[ex].get_mut(i) {
                    *x = 0;
                }
                for v in [&mut self.best[ex], &mut self.auto_best[ex]] {
                    if let Some(x) = v.get_mut(i) {
                        *x = 0;
                    }
                }
                self.flawless.retain(|&k| k != ex as u32 * 10_000 + i as u32);
                if self.current.as_ref().map_or(false, |r| r.mode == 0 && r.skill as usize == ex && r.level as usize == i) {
                    self.current = None;
                }
            }
            self.campaign_ver[ex] = 3;
            changed = true;
        }
        for sk in 0..SKILLS {
            if self.campaign_ver[sk] != CAMPAIGN_VERSION[sk] {
                // Les niveaux ont changé : leurs étoiles ne valent plus, mais le total gagné reste.
                self.stars[sk].clear();
                self.best[sk].clear();
                self.auto_best[sk].clear();
                self.campaign_ver[sk] = CAMPAIGN_VERSION[sk];
                // Une grille en cours de cette campagne n'est plus la même grille.
                if self.current.as_ref().map_or(false, |r| r.mode == 0 && r.skill as usize == sk) {
                    self.current = None;
                }
                if sk == Skill::Lucifer.index() {
                    // Le Livre des aurores parlait des anciennes grilles.
                    self.luc_current = None;
                    self.luc_tries.clear();
                    self.luc_won.clear();
                    self.luc_won_tries.clear();
                }
                changed = true;
            }
        }
        if self.etoiles_en_boites() {
            changed = true;
        }
        changed
    }

    /// L'arrivée des boîtes (v1.5). Le compte des boîtes tient dans `stars`, où une sauvegarde d'avant a de vraies
    /// étoiles : trois étoiles y deviendraient trois boîtes, la dorée comprise. Un niveau fini vaut une boîte menthe,
    /// pas plus. Une seule fois : ensuite, ce sont des boîtes. Lucifer n'en a pas, ses étoiles restent. Une boîte lilas
    /// ou dorée gagnée dans l'essai se reconnaît au temps de sa version : elle reste. Le Sentier garde la différence
    /// comme un acquis.
    fn etoiles_en_boites(&mut self) -> bool {
        if self.boites_partout {
            return false;
        }
        let sentier = self.sentier_stars();
        for skill in Skill::ALL {
            if skill == Skill::Lucifer {
                continue;
            }
            for i in 0..self.stars[skill.index()].len() {
                let gagnees = (1..=2).rev().find(|&v| self.version_best(skill, i, v) > 0).map_or(1, |v| v + 1);
                let s = &mut self.stars[skill.index()][i];
                *s = (*s).min(gagnees);
            }
        }
        self.sentier_acquis += sentier - self.sentier_stars();
        self.boites_partout = true;
        true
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

    /// Le meilleur temps 🪄 (croix automatiques) d'une grille, 0 s'il n'y en a pas.
    pub fn level_auto_best(&self, skill: Skill, i: usize) -> u32 {
        self.auto_best.get(skill.index()).and_then(|v| v.get(i)).copied().unwrap_or(0)
    }

    /// Un niveau est fini, à la main (il a des étoiles, ou des boîtes) ou avec les croix automatiques (sans étoiles),
    /// quelle que soit la version : tout cela ouvre la suite de la campagne.
    pub fn level_done(&self, skill: Skill, i: usize) -> bool {
        self.level_stars(skill, i) > 0 || self.level_auto_best(skill, i) > 0 || (1..=2).any(|v| self.version_finie_auto(skill, i, v))
    }

    /// Niveaux finis dans une campagne.
    pub fn done_count(&self, skill: Skill) -> usize {
        (0..skill.levels()).filter(|&i| self.level_done(skill, i)).count()
    }

    /// Étoiles de la campagne.
    pub fn skill_stars(&self, skill: Skill) -> u32 {
        self.stars[skill.index()].iter().map(|&s| s as u32).sum()
    }

    /// Premier niveau pas encore fini (le niveau suivant à jouer), ou le dernier.
    pub fn next_level(&self, skill: Skill, count: usize) -> usize {
        (0..count).find(|&i| !self.level_done(skill, i)).unwrap_or(count.saturating_sub(1))
    }

    /// Un niveau est ouvert si tous les précédents sont finis, à trois niveaux d'avance près (on peut
    /// sauter une grille qui résiste).
    pub fn level_open(&self, skill: Skill, i: usize) -> bool {
        i <= self.next_level(skill, usize::MAX) + 2
    }

    /// La règle d'ouverture du jeu : la difficulté est ouverte (Expert et Lucifer se gagnent), et le niveau aussi. (Le
    /// jeu demande à `crate::niveau_ouvert`, qui y ajoute l'APK d'essai.)
    pub fn niveau_ouvert(&self, skill: Skill, i: usize) -> bool {
        self.skill_open(skill) && self.level_open(skill, i)
    }

    /// Où en est le rideau du tableau `d` (0 pour les niveaux 1 à 10). La règle est celle du jeu, même dans l'APK d'essai
    /// où tout est ouvert : sinon rien n'y resterait caché.
    pub fn rideau(&self, skill: Skill, d: usize) -> Rideau {
        let niveaux = d * 10..(d + 1) * 10;
        if self.rideaux.contains(&cle_tableau(skill, d)) {
            Rideau::Leve
        } else if self.niveau_ouvert(skill, niveaux.start) || niveaux.clone().any(|i| self.level_done(skill, i)) {
            Rideau::ALever
        } else {
            Rideau::Baisse
        }
    }

    pub fn leve_rideau(&mut self, skill: Skill, d: usize) {
        if !self.rideaux.contains(&cle_tableau(skill, d)) {
            self.rideaux.push(cle_tableau(skill, d));
        }
    }

    /// Enregistre une grille de campagne finie. Renvoie les étoiles nouvellement gagnées.
    pub fn campaign_won(&mut self, skill: Skill, i: usize, stars: u8, secs: u32, perfect: bool) -> u32 {
        let sk = skill.index();
        if self.stars[sk].len() <= i {
            self.stars[sk].resize(i + 1, 0);
        }
        // À part : dans un fichier abîmé, les deux listes peuvent n'avoir pas la même longueur.
        if self.best[sk].len() <= i {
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

    /// Une grille de campagne gagnée avec les croix automatiques : ni étoiles ni record « à la main », mais
    /// son meilleur temps 🪄 et le compte des grilles gagnées. Rend vrai si c'est un nouveau record 🪄.
    pub fn campaign_won_auto(&mut self, skill: Skill, i: usize, secs: u32) -> bool {
        let sk = skill.index();
        if self.auto_best.len() <= sk {
            self.auto_best.resize(SKILLS, Vec::new());
        }
        let v = &mut self.auto_best[sk];
        if v.len() <= i {
            v.resize(i + 1, 0);
        }
        let record = v[i] == 0 || secs < v[i];
        if record {
            v[i] = secs;
        }
        self.solved_total += 1;
        record
    }

    /// Les temps d'une version (1 corsée, 2 ardue), et où y lire le niveau : les dix premiers de Facile ont gardé leur
    /// champ, celui du premier essai.
    fn temps_de(&self, skill: Skill, i: usize, version: u8) -> Option<&Vec<u32>> {
        let v = version as usize - 1;
        if skill == Skill::Easy && i < regions::versions::NIVEAUX {
            self.boites_best.get(v)
        } else {
            self.boites_temps.get(skill.index()).and_then(|t| t.get(v))
        }
    }

    /// Le meilleur temps à la main d'une version (0 normale, 1 corsée, 2 ardue) d'un niveau à boîtes, 0 s'il n'y en a
    /// pas.
    pub fn version_best(&self, skill: Skill, i: usize, version: u8) -> u32 {
        match version {
            0 => self.level_best(skill, i),
            v => self.temps_de(skill, i, v).and_then(|t| t.get(i)).copied().unwrap_or(0),
        }
    }

    /// Une version d'un niveau à boîtes finie à la main. Les boîtes tiennent dans le compte des étoiles (0 à 3), qui
    /// ne baisse jamais.
    pub fn version_won(&mut self, skill: Skill, i: usize, version: u8, boites: u8, secs: u32, perfect: bool) {
        if version == 0 {
            self.campaign_won(skill, i, boites, secs, perfect);
            return;
        }
        let sk = skill.index();
        if self.stars[sk].len() <= i {
            self.stars[sk].resize(i + 1, 0);
            self.best[sk].resize(i + 1, 0);
        }
        let old = self.stars[sk][i];
        self.stars[sk][i] = old.max(boites);
        self.stars_total += boites.saturating_sub(old) as u32;
        let par_version = if skill == Skill::Easy && i < regions::versions::NIVEAUX {
            &mut self.boites_best
        } else {
            if self.boites_temps.len() <= sk {
                self.boites_temps.resize(sk + 1, Vec::new());
            }
            &mut self.boites_temps[sk]
        };
        let v = version as usize - 1;
        if par_version.len() <= v {
            par_version.resize(v + 1, Vec::new());
        }
        let b = &mut par_version[v];
        if b.len() <= i {
            b.resize(i + 1, 0);
        }
        if b[i] == 0 || secs < b[i] {
            b[i] = secs;
        }
        self.solved_total += 1;
        if perfect {
            self.perfect_total += 1;
        }
    }

    /// Une corsée (1) ou une ardue (2) finie avec les croix automatiques.
    pub fn version_won_auto(&mut self, skill: Skill, i: usize, version: u8) {
        if !self.version_finie_auto(skill, i, version) {
            self.versions_auto.push(cle_version(skill, i, version));
        }
        self.solved_total += 1;
    }

    pub fn version_finie_auto(&self, skill: Skill, i: usize, version: u8) -> bool {
        self.versions_auto.contains(&cle_version(skill, i, version))
    }

    /// Le secret `id` est-il trouvé ?
    pub fn has_secret(&self, id: &str) -> bool {
        self.secrets.iter().any(|f| f.id == id)
    }

    /// Le secret `id` vient d'être trouvé le jour `day` (la première fois seulement) : vrai s'il est nouveau.
    pub fn find_secret(&mut self, id: &str, day: u32) -> bool {
        if self.has_secret(id) {
            return false;
        }
        self.secrets.push(SecretFound { id: id.to_string(), day });
        true
    }

    /// Le mode ombre : une façon de jouer secrète s'est vue.
    pub fn ombre_seen(&mut self, slot: usize) {
        if self.ombre.len() < regions::secrets::OMBRE_SLOTS {
            self.ombre.resize(regions::secrets::OMBRE_SLOTS, 0);
        }
        if let Some(c) = self.ombre.get_mut(slot) {
            *c = c.saturating_add(1);
        }
    }

    /// Note une grille de campagne gagnée sans erreur ni indice.
    pub fn mark_flawless(&mut self, skill: Skill, i: usize) {
        let key = skill.index() as u32 * 10_000 + i as u32;
        if !self.flawless.contains(&key) {
            self.flawless.push(key);
        }
    }

    pub fn is_flawless(&self, skill: Skill, i: usize) -> bool {
        self.flawless.contains(&(skill.index() as u32 * 10_000 + i as u32))
    }

    /// Les `count` premières grilles d'une campagne sont toutes finies.
    pub fn first_done(&self, skill: Skill, count: usize) -> bool {
        (0..count).all(|i| self.level_done(skill, i))
    }

    /// Expert s'ouvre avec les chapitres D1 à D3 finis, ou l'Épreuve d'entrée réussie ; Lucifer avec les
    /// chapitres E1 et E2, ou la Porte franchie. (Les grilles Lucifer gagnées n'entrent pas au Sentier.)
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

    /// La grille en cours d'un mode (`Resume::mode`) : chaque mode a la sienne, et le défi du jour une par
    /// jour (`level` est alors le jour). Le Chrono (4) ne se reprend pas.
    pub fn resume_of(&self, mode: u8, level: u32) -> Option<&Resume> {
        match mode {
            0 => self.current.as_ref(),
            1 => self.trial_current.as_ref(),
            2 => self.gate_current.as_ref(),
            3 => self.daily_open.iter().find(|r| r.level == level),
            5 => self.luc_current.as_ref(),
            6 => self.reserve_open.iter().find(|r| r.level == level),
            _ => None,
        }
    }

    /// Range (ou efface, avec `None`) la grille en cours d'un mode.
    pub fn set_resume(&mut self, mode: u8, level: u32, r: Option<Resume>) {
        match mode {
            0 => self.current = r,
            1 => self.trial_current = r,
            2 => self.gate_current = r,
            3 => {
                self.daily_open.retain(|x| x.level != level);
                self.daily_open.extend(r);
            }
            5 => self.luc_current = r,
            6 => {
                // Une seule grille en cours par difficulté de la réserve.
                let skill = level / RESERVE_KEY;
                self.reserve_open.retain(|x| x.level / RESERVE_KEY != skill);
                self.reserve_open.extend(r);
            }
            _ => {}
        }
    }

    /// La campagne est finie jusqu'à sa dernière grille : la réserve libre s'ouvre.
    pub fn reserve_open(&self, skill: Skill) -> bool {
        self.level_done(skill, skill.levels() - 1)
    }

    pub fn reserve_count(&self, skill: Skill) -> u32 {
        self.reserve_won.get(skill.index()).copied().unwrap_or(0)
    }

    /// Le résultat du défi du jour `day`, s'il est fini.
    pub fn day_result(&self, day: u32) -> Option<&DayResult> {
        self.daily.iter().find(|r| r.day == day)
    }

    /// Un défi refait (déjà fini) : seul son meilleur temps refait change. Rend vrai si c'est un nouveau record.
    pub fn daily_replayed(&mut self, day: u32, secs: u32) -> bool {
        let Some(r) = self.daily.iter_mut().find(|r| r.day == day) else { return false };
        let record = r.replay_best == 0 || secs < r.replay_best;
        if record {
            r.replay_best = secs;
        }
        record
    }

    /// Enregistre un défi fini (une seule fois : il rapporte ses étoiles une seule fois).
    pub fn daily_won(&mut self, r: DayResult) -> bool {
        if self.day_result(r.day).is_some() {
            return false;
        }
        self.solved_total += 1;
        if r.errors + r.hints == 0 && !r.auto_cross {
            self.perfect_total += 1;
        }
        self.daily.push(r);
        true
    }

    /// Les étoiles du Sentier : la campagne (Facile à Expert, une par boîte), les défis du jour (verdict §4.1), et
    /// l'acquis d'avant les boîtes. Recalculées depuis les grilles : une campagne régénérée ne fausse rien.
    pub fn sentier_stars(&self) -> u32 {
        [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert].iter().map(|&s| self.skill_stars(s)).sum::<u32>() + self.daily.iter().map(|r| r.stars as u32).sum::<u32>() + self.sentier_acquis
    }

    /// Une tentative de plus sur la grille Lucifer `i`.
    pub fn lucifer_try(&mut self, i: usize) {
        if self.luc_tries.len() <= i {
            self.luc_tries.resize(i + 1, 0);
        }
        self.luc_tries[i] += 1;
    }

    /// La grille Lucifer `i` est vaincue le jour `day` (la première victoire seulement est notée, avec les
    /// tentatives qu'il a fallu).
    pub fn lucifer_won(&mut self, i: usize, day: u32) {
        if self.luc_won.len() <= i {
            self.luc_won.resize(i + 1, 0);
        }
        if self.luc_won_tries.len() <= i {
            self.luc_won_tries.resize(i + 1, 0);
        }
        if self.luc_won[i] == 0 {
            self.luc_won[i] = day.max(1);
            self.luc_won_tries[i] = self.luc_tries.get(i).copied().unwrap_or(1).max(1);
        }
    }

    /// La grille Lucifer `i` a été gagnée au premier essai : l'aube dorée.
    pub fn lucifer_golden(&self, i: usize) -> bool {
        self.luc_won.get(i).copied().unwrap_or(0) > 0 && self.luc_won_tries.get(i).copied().unwrap_or(0) == 1
    }

    /// Les tentatives d'une grille Lucifer : figées à la victoire, sinon le compte en cours.
    pub fn lucifer_tries_shown(&self, i: usize) -> u32 {
        if self.luc_won.get(i).copied().unwrap_or(0) > 0 {
            self.luc_won_tries.get(i).copied().unwrap_or(1)
        } else {
            self.luc_tries.get(i).copied().unwrap_or(0)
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

/// Les trois états d'un tableau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rideau {
    /// Caché : son premier niveau est encore fermé. Rien n'en montre ni la scène ni le nom.
    Baisse,
    /// À dévoiler : son premier niveau est ouvert, le joueur n'a pas encore levé le rideau.
    ALever,
    /// Dévoilé, pour toujours.
    Leve,
}

fn cle_tableau(skill: Skill, d: usize) -> u8 {
    (skill.index() * 5 + d) as u8
}

fn cle_version(skill: Skill, i: usize, version: u8) -> u32 {
    version as u32 * 100_000 + skill.index() as u32 * 10_000 + i as u32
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

    /// Les boîtes : une ancienne sauvegarde se lit (aucun temps de corsée ni d'ardue, une grille en cours normale), et
    /// une nouvelle se relit telle quelle.
    #[test]
    fn les_boites_dans_la_sauvegarde() {
        let mut s = SaveData::parse(V011).unwrap();
        assert_eq!(s.current.as_ref().unwrap().version, 0);
        assert_eq!((s.version_best(Skill::Easy, 0, 0), s.version_best(Skill::Easy, 0, 1), s.version_best(Skill::Easy, 0, 2)), (41, 0, 0));
        let etoiles = s.stars_total;
        // L'ardue du niveau 7, jamais ouvert avant : les trois boîtes d'un coup.
        s.version_won(Skill::Easy, 6, 2, 3, 58, true);
        assert_eq!(s.level_stars(Skill::Easy, 6), 3);
        assert_eq!(s.stars_total, etoiles + 3);
        assert_eq!((s.version_best(Skill::Easy, 6, 0), s.version_best(Skill::Easy, 6, 2)), (0, 58), "le record de la normale n'est pas touché");
        // Rejouer moins bien ne retire rien.
        s.version_won(Skill::Easy, 6, 2, 2, 90, false);
        s.version_won(Skill::Easy, 6, 1, 2, 70, false);
        s.version_won(Skill::Easy, 6, 0, 1, 33, true);
        assert_eq!((s.level_stars(Skill::Easy, 6), s.version_best(Skill::Easy, 6, 2), s.version_best(Skill::Easy, 6, 1), s.version_best(Skill::Easy, 6, 0)), (3, 58, 70, 33));
        assert_eq!(s.stars_total, etoiles + 3);
        s.current = Some(Resume { level: 6, version: 2, stars: vec![3], ..Default::default() });
        let relue = SaveData::parse(&s.to_json()).unwrap();
        assert_eq!(relue.boites_best, s.boites_best);
        assert_eq!(relue.current, s.current);
        assert_eq!(relue.level_stars(Skill::Easy, 6), 3);
    }

    /// Une boîte dorée gagnée avant que le temps de l'ardue raccourcisse (essai n° 7) reste gagnée, et son temps aussi,
    /// même rejouée trop lentement pour le nouveau, ou avec une erreur.
    #[test]
    fn une_doree_d_avant_le_nouveau_temps_reste() {
        let l = &regions::versions::load()[Skill::Hard.index()][3][1];
        let (vise, avant) = (regions::versions::temps_vise(Skill::Hard, 2, l), 150);
        assert!(avant > vise && avant <= l.target_secs());
        let mut s = SaveData::parse(V011).unwrap();
        s.version_won(Skill::Hard, 3, 2, 3, avant, true);
        let mut s = SaveData::parse(&s.to_json()).unwrap();
        let etoiles = s.stars_total;
        assert_eq!((s.level_stars(Skill::Hard, 3), s.version_best(Skill::Hard, 3, 2)), (3, avant));
        s.version_won(Skill::Hard, 3, 2, crate::boites::gagnees(2, false, false, false), 160, false);
        assert_eq!((s.level_stars(Skill::Hard, 3), s.version_best(Skill::Hard, 3, 2), s.stars_total), (3, avant, etoiles));
    }

    /// Une ardue quittée après une erreur ou un indice les garde à la reprise : la dorée reste perdue.
    #[test]
    fn une_ardue_reprise_garde_ses_erreurs_et_ses_indices() {
        for (errors, hints, bulb_hints, boites) in [(0, 0, 0, 3), (1, 0, 0, 2), (0, 1, 1, 2), (0, 1, 0, 2)] {
            let mut s = SaveData::parse(V011).unwrap();
            s.current = Some(Resume { skill: 2, level: 3, version: 2, stars: vec![4], errors, hints, bulb_hints, elapsed: 20.0, ..Default::default() });
            let r = SaveData::parse(&s.to_json()).unwrap().current.unwrap();
            assert_eq!(crate::boites::gagnees(r.version, true, crate::boites::propre(r.errors, r.hints), false), boites);
        }
    }

    /// Une sauvegarde telle que l'écrivait l'essai n° 2 : des boîtes aux dix premiers niveaux de Facile (0, 1, 2 et 3),
    /// de vraies étoiles partout ailleurs, une corsée en cours. Aucun des champs nouveaux.
    const ESSAI_2: &str = r#"{"lang":"fr","skill":1,"stars":[[1,2,3,0,3,1,0,0,0,2,3,2,3],[3,2,0,1],[3],[2,3],[1,3]],"best":[[41,60,52,0,70,33,0,0,0,80,90,95,99],[120,130,0,140],[300],[400,410],[500,600]],"campaign_ver":CAMPAGNES,"universe":"pre","owned":["uni:pre"],"stars_total":40,"solved_total":22,"perfect_total":9,"tips":["tuto_done"],"auto_best":[[0,0,0,0,0,0,0,0,0,0,0,0,0,77],[],[],[],[]],"boites_best":[[0,71,66,0,80,0,0,0,0,88],[0,0,58,0,64]],"geo_earned":true,"amb_base":true,"current":{"mode":0,"skill":0,"level":5,"version":1,"stars":[2],"crosses":[0,1],"auto":[],"wrong":[],"errors":0,"hints":0,"elapsed":12.5}}"#;

    fn essai_2() -> SaveData {
        SaveData::parse(&ESSAI_2.replace("CAMPAGNES", &format!("{CAMPAIGN_VERSION:?}"))).unwrap()
    }

    /// Les boîtes gagnées avec l'essai n° 2 restent toutes, leur temps le dit ; les étoiles d'ailleurs deviennent une
    /// boîte menthe, pas plus, une seule fois ; Lucifer garde les siennes.
    #[test]
    fn les_etoiles_deviennent_une_seule_boite() {
        let avant = essai_2();
        assert!(!avant.boites_partout && avant.boites_temps.is_empty());
        let mut s = avant.clone();
        assert!(s.etoiles_en_boites());
        assert_eq!(s.stars[0], [1, 2, 3, 0, 3, 1, 0, 0, 0, 2, 1, 1, 1], "les dix premiers gardent leurs boîtes");
        assert_eq!((&s.stars[1][..], &s.stars[2][..], &s.stars[3][..]), (&[1, 1, 0, 1][..], &[1][..], &[1, 1][..]));
        assert_eq!(s.stars[4], [1, 3], "Lucifer n'a pas de boîtes");
        assert_eq!((&s.best, &s.boites_best, &s.auto_best), (&avant.best, &avant.boites_best, &avant.auto_best), "aucun temps ne bouge");
        assert_eq!((s.stars_total, &s.owned, &s.current), (avant.stars_total, &avant.owned, &avant.current));
        // Une corsée gagnée ensuite n'est pas reprise à la lecture suivante.
        s.version_won(Skill::Medium, 0, 1, 2, 99, true);
        s.version_won(Skill::Expert, 49, 2, 3, 321, false);
        let mut relue = SaveData::parse(&s.to_json()).unwrap();
        assert!(!relue.etoiles_en_boites(), "une seule fois");
        assert_eq!((relue.level_stars(Skill::Medium, 0), relue.level_stars(Skill::Expert, 49)), (2, 3));
        assert_eq!((relue.version_best(Skill::Medium, 0, 1), relue.version_best(Skill::Expert, 49, 2), relue.version_best(Skill::Expert, 49, 1)), (99, 321, 0));
        assert_eq!((relue.version_best(Skill::Easy, 4, 1), relue.version_best(Skill::Easy, 4, 2)), (80, 64), "les temps de l'essai n° 2");
        assert_eq!(relue.boites_best, avant.boites_best);
    }

    /// La même sauvegarde, par le vrai chemin (l'ouverture du jeu, ou un code de secours), lue deux fois.
    #[test]
    fn la_sauvegarde_de_l_essai_2_se_lit_deux_fois() {
        let mut s = essai_2();
        assert!(s.upgrade());
        assert!(s.boites_partout);
        assert_eq!((s.level_stars(Skill::Easy, 2), s.level_stars(Skill::Easy, 11)), (3, 1));
        let mut deux = SaveData::parse(&s.to_json()).unwrap();
        assert!(!deux.upgrade());
        assert_eq!(deux.to_json(), s.to_json());
        let c = deux.current.as_ref().unwrap();
        assert_eq!((c.skill, c.level, c.version), (0, 5, 1), "la corsée en cours se reprend");
    }

    /// Une sauvegarde telle que l'écrit la v1.4.2 : des étoiles partout, Facile 1 à 10 compris, une grille finie avec les
    /// croix automatiques, une autre en cours, un univers gagné, des réglages changés. Aucun des champs des boîtes.
    const V142: &str = r#"{"lang":"es","sound":true,"skill":2,"stars":[[3,2,1,3,3,0,2,3,3,3,3,2],[3,3,0,1],[2],[],[]],"best":[[41,60,52,70,33,0,44,45,46,47,48,49],[120,130,0,140],[300],[],[]],"campaign_ver":CAMPAGNES,"universe":"geo","owned":["uni:pre","uni:geo"],"seen":["uni:geo"],"stars_total":37,"solved_total":17,"perfect_total":9,"tips":["tuto_done"],"auto_best":[[0,0,0,0,0,77],[],[],[],[]],"flawless":[0,10001],"speed":true,"show_timer":false,"geo_earned":true,"amb_base":true,"ambient_level":1,"current":{"mode":0,"skill":2,"level":1,"stars":[2],"crosses":[0,1],"auto":[],"wrong":[],"errors":1,"hints":0,"elapsed":12.5}}"#;

    /// La mise à jour 1.4.2 → 1.5 : chaque niveau fini vaut une boîte menthe, rien d'autre ne bouge, et rien ne bouge plus
    /// au lancement suivant.
    #[test]
    fn la_sauvegarde_de_la_v142() {
        let avant = SaveData::parse(&V142.replace("CAMPAGNES", &format!("{CAMPAIGN_VERSION:?}"))).unwrap();
        let mut s = avant.clone();
        assert!(s.upgrade());
        assert_eq!((&s.stars[0][..], &s.stars[1][..], &s.stars[2][..]), (&[1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1][..], &[1, 1, 0, 1][..], &[1][..]));
        assert!(s.level_done(Skill::Easy, 5), "finie avec les croix automatiques : toujours finie, sans boîte");
        for skill in Skill::ALL {
            for i in 0..skill.levels() {
                assert_eq!(s.niveau_ouvert(skill, i), avant.niveau_ouvert(skill, i), "{skill:?} {i} : ce qui était ouvert le reste");
            }
        }
        // Remis tel quel, il ne reste aucune différence.
        let mut egal = s.clone();
        egal.stars = avant.stars.clone();
        egal.boites_partout = false;
        egal.sentier_acquis = 0;
        assert_eq!(egal.to_json(), avant.to_json());
        let mut deux = SaveData::parse(&s.to_json()).unwrap();
        assert!(!deux.upgrade());
        assert_eq!(deux.to_json(), s.to_json());
    }

    /// Le Sentier ne baisse pas à la mise à jour : la différence reste un acquis, compté une seule fois. Une boîte gagnée
    /// ensuite vaut une étoile de plus, et les comptes de boîtes restent ceux des vraies boîtes.
    #[test]
    fn le_sentier_ne_baisse_pas() {
        let objets = |s: &SaveData| regions::progress::earned(&regions::progress::Stats { sentier: s.sentier_stars(), ..Default::default() });
        let mut v142 = SaveData::parse(&V142.replace("CAMPAGNES", &format!("{CAMPAIGN_VERSION:?}"))).unwrap();
        v142.daily_won(DayResult { day: 20_790, played_on: 20_790, stars: 3, medal: 2, ..Default::default() });
        for (avant, total, acquis) in [(v142.clone(), 40, 22), (essai_2(), 34, 13)] {
            assert_eq!(avant.sentier_stars(), total);
            let mut s = avant.clone();
            assert!(s.upgrade());
            assert_eq!((s.sentier_stars(), s.sentier_acquis), (total, acquis));
            assert_eq!(objets(&s), objets(&avant), "la mise à jour seule ne donne rien, et ne reprend rien");
            // Le lancement suivant, puis le code de secours sur un autre téléphone.
            let code = regions::backup::to_code(&s.to_json());
            for texte in [s.to_json(), regions::backup::from_code(&code).unwrap()] {
                let mut relue = SaveData::parse(&texte).unwrap();
                assert!(!relue.upgrade());
                assert_eq!((relue.sentier_stars(), relue.to_json()), (total, s.to_json()));
            }
            // Un code fait avec la v1.4.2, collé dans la nouvelle version.
            let mut colle = SaveData::parse(&regions::backup::from_code(&regions::backup::to_code(&avant.to_json())).unwrap()).unwrap();
            colle.upgrade_public();
            assert_eq!(colle.to_json(), s.to_json());
        }
        // Les boîtes gagnées ensuite, l'une après l'autre : +1 chacune ; la liste, elle, ne compte que les vraies.
        let mut s = v142;
        s.upgrade();
        assert_eq!(s.skill_stars(Skill::Easy), 11, "onze boîtes menthe, pas une de plus");
        s.version_won(Skill::Easy, 0, 1, 2, 90, true);
        assert_eq!((s.sentier_stars(), s.skill_stars(Skill::Easy)), (41, 12), "la lilas");
        s.version_won(Skill::Easy, 0, 2, 3, 60, true);
        assert_eq!((s.sentier_stars(), s.skill_stars(Skill::Easy)), (42, 13), "la dorée");
        s.version_won(Skill::Easy, 12, 0, 1, 60, true);
        assert_eq!((s.sentier_stars(), s.skill_stars(Skill::Easy)), (43, 14), "un nouveau niveau");
        // Une sauvegarde de l'essai, déjà convertie, et une partie neuve : pas d'acquis.
        let mut essai = essai_2();
        essai.boites_partout = true;
        let total = essai.sentier_stars();
        essai.upgrade();
        assert_eq!((essai.sentier_acquis, essai.sentier_stars()), (0, total));
        let mut neuve = SaveData::default();
        neuve.upgrade();
        assert_eq!((neuve.sentier_acquis, neuve.sentier_stars()), (0, 0));
    }

    /// Peu à peu : un niveau fini ouvre la suite, quelle que soit la version, même avec les croix automatiques. Expert et
    /// Lucifer se gagnent.
    #[test]
    fn les_niveaux_s_ouvrent_peu_a_peu() {
        let mut s = SaveData::default();
        let ouverts = |s: &SaveData, skill| (0..50).filter(|&i| s.niveau_ouvert(skill, i)).count();
        assert_eq!(Skill::ALL.map(|k| ouverts(&s, k)), [3, 3, 3, 0, 0]);
        s.version_won(Skill::Easy, 0, 0, 1, 90, true);
        assert_eq!(ouverts(&s, Skill::Easy), 4);
        s.version_won(Skill::Easy, 1, 2, 2, 90, false);
        assert_eq!(ouverts(&s, Skill::Easy), 5, "l'ardue seule, sans la dorée");
        s.version_won_auto(Skill::Easy, 2, 1);
        s.version_won_auto(Skill::Easy, 2, 1);
        assert_eq!((ouverts(&s, Skill::Easy), s.level_stars(Skill::Easy, 2), s.version_best(Skill::Easy, 2, 1)), (6, 0, 0));
        assert_eq!((s.versions_auto.len(), s.solved_total), (1, 4));
        assert!(!s.level_done(Skill::Medium, 2) && !s.version_finie_auto(Skill::Easy, 2, 2));
        let relue = SaveData::parse(&s.to_json()).unwrap();
        assert_eq!(ouverts(&relue, Skill::Easy), 6);
        s.give(OWN_TRIAL);
        assert_eq!((ouverts(&s, Skill::Expert), ouverts(&s, Skill::Lucifer)), (3, 0));
    }

    /// Un tableau est caché, puis à dévoiler quand son premier niveau s'ouvre, puis dévoilé pour toujours.
    #[test]
    fn les_tableaux_se_devoilent_un_a_un() {
        use Rideau::*;
        let etats = |s: &SaveData, skill| (0..5).map(|d| s.rideau(skill, d)).collect::<Vec<_>>();
        let mut s = SaveData::default();
        assert_eq!(etats(&s, Skill::Easy), [ALever, Baisse, Baisse, Baisse, Baisse]);
        assert_eq!(etats(&s, Skill::Expert), [Baisse; 5], "Expert fermé : même son premier tableau");
        s.leve_rideau(Skill::Easy, 0);
        s.leve_rideau(Skill::Easy, 0);
        for i in 0..8 {
            assert_eq!(s.rideau(Skill::Easy, 1), if s.niveau_ouvert(Skill::Easy, 10) { ALever } else { Baisse }, "{i} niveaux finis");
            s.version_won(Skill::Easy, i, 0, 1, 90, true);
        }
        assert_eq!(etats(&s, Skill::Easy), [Leve, ALever, Baisse, Baisse, Baisse], "le niveau 11 vient de s'ouvrir");
        assert_eq!(etats(&s, Skill::Medium)[0], ALever, "chaque difficulté a les siens");
        s.leve_rideau(Skill::Easy, 1);
        // Levé une fois, il l'est encore après un nouveau lancement.
        let mut relue = SaveData::parse(&s.to_json()).unwrap();
        relue.upgrade();
        assert_eq!((etats(&relue, Skill::Easy), relue.rideaux.len()), (vec![Leve, Leve, Baisse, Baisse, Baisse], 2));
        // L'APK d'essai laisse jouer plus loin : un niveau joué suffit à rendre son tableau « à dévoiler ».
        s.version_won(Skill::Expert, 34, 2, 3, 90, true);
        assert_eq!(etats(&s, Skill::Expert), [Baisse, Baisse, Baisse, ALever, Baisse]);
        s.version_won_auto(Skill::Hard, 25, 1);
        assert_eq!(etats(&s, Skill::Hard), [ALever, Baisse, ALever, Baisse, Baisse]);
    }

    /// Une progression de la v1.4.2 : les tableaux déjà atteints sont à dévoiler, les autres cachés, aucun n'est dévoilé.
    #[test]
    fn les_rideaux_d_une_sauvegarde_v142() {
        use Rideau::*;
        let mut s = SaveData::parse(&V142.replace("CAMPAGNES", &format!("{CAMPAIGN_VERSION:?}"))).unwrap();
        s.upgrade();
        assert!(s.rideaux.is_empty());
        let etats = Skill::ALL.map(|skill| (0..5).map(|d| s.rideau(skill, d)).collect::<Vec<_>>());
        assert_eq!(etats[0], [ALever, ALever, Baisse, Baisse, Baisse]);
        assert_eq!((&etats[1], &etats[2]), (&etats[2], &vec![ALever, Baisse, Baisse, Baisse, Baisse]));
        assert_eq!(etats[3], [Baisse; 5]);
    }

    /// Une partie neuve n'a rien à convertir : les boîtes gagnées ensuite restent aux lancements suivants.
    #[test]
    fn une_partie_neuve_garde_ses_boites() {
        // Comme à l'ouverture du jeu sans sauvegarde.
        let mut s = SaveData::default();
        s.upgrade();
        s.version_won(Skill::Medium, 0, 2, 3, 80, true);
        s.version_won(Skill::Easy, 11, 1, 2, 60, true);
        for _ in 0..2 {
            s = SaveData::parse(&s.to_json()).unwrap();
            s.upgrade();
        }
        assert_eq!((s.level_stars(Skill::Medium, 0), s.level_stars(Skill::Easy, 11)), (3, 2));
    }

    /// Une grille en cours d'un niveau qui n'avait pas de boîtes est sa version normale.
    #[test]
    fn une_grille_en_cours_devient_la_normale() {
        let mut s = essai_2();
        s.current = SaveData::parse(r#"{"current":{"mode":0,"skill":3,"level":10,"stars":[2],"crosses":[0],"elapsed":9.0}}"#).unwrap().current;
        s.upgrade();
        let c = s.current.as_ref().unwrap();
        assert_eq!((c.skill, c.level, c.version, &c.stars[..]), (3, 10, 0, &[2u8][..]));
    }

    /// Le code de secours rend la même progression (et l'insigne « sans faute » s'y retrouve).
    #[test]
    fn backup_code_round_trip() {
        let mut s = SaveData::default();
        s.campaign_won(Skill::Hard, 3, 3, 50, true);
        s.mark_flawless(Skill::Hard, 3);
        s.speed = true;
        let code = regions::backup::to_code(&s.to_json());
        let back = SaveData::parse(&regions::backup::from_code(&code).unwrap()).unwrap();
        assert!(back.is_flawless(Skill::Hard, 3));
        assert!(!back.is_flawless(Skill::Hard, 4));
        assert_eq!(back.level_stars(Skill::Hard, 3), 3);
        assert!(back.speed);
    }

    /// Un champ disparu (ici la reprise unique de la réserve d'une version d'essai) n'empêche pas de lire.
    #[test]
    fn unknown_fields_are_skipped() {
        for extra in [r#""reserve_current":null"#, r#""vol_fx":3"#, r#""zz":{"a":[1,2],"b":"c"}"#, r#""zz":[]"#, r#""zz":true"#] {
            let text = format!(r#"{{"lang":"fr",{extra},"tips":["tuto_done"]}}"#);
            let s = SaveData::parse(&text);
            assert!(s.is_some(), "{text}");
            assert!(s.unwrap().tip_seen("tuto_done"), "{text}");
        }
    }

    /// Les croix automatiques : la grille est finie (la campagne avance), sans étoiles, et son temps va dans le
    /// tableau 🪄, sans toucher au record à la main.
    #[test]
    fn auto_cross_wins_are_kept_apart() {
        let mut s = SaveData::default();
        s.campaign_won(Skill::Easy, 0, 3, 40, true);
        assert!(s.campaign_won_auto(Skill::Easy, 0, 12));
        assert!(s.campaign_won_auto(Skill::Easy, 1, 20));
        assert!(!s.campaign_won_auto(Skill::Easy, 1, 25));
        assert_eq!((s.level_stars(Skill::Easy, 0), s.level_best(Skill::Easy, 0)), (3, 40));
        assert_eq!(s.level_auto_best(Skill::Easy, 0), 12);
        assert_eq!((s.level_stars(Skill::Easy, 1), s.level_best(Skill::Easy, 1), s.level_auto_best(Skill::Easy, 1)), (0, 0, 20));
        assert!(s.level_done(Skill::Easy, 1));
        assert_eq!(s.done_count(Skill::Easy), 2);
        assert_eq!(s.next_level(Skill::Easy, 50), 2);
        assert_eq!(s.skill_stars(Skill::Easy), 3);
    }

    /// Le code cadeau d'une date à fêter fait l'aller-retour, et refuse un code abîmé ou une date impossible.
    #[test]
    fn gift_codes() {
        for (m, d, i) in [(1u8, 1u8, 0u8), (2, 29, 3), (12, 31, 1), (7, 14, 2)] {
            let x = DateToCelebrate { month: m, day: d, icon: i };
            let code = x.gift_code();
            assert_eq!(DateToCelebrate::from_gift(&format!("Pour toi : {} !", code.to_lowercase())), Some(x), "{code}");
        }
        let good = DateToCelebrate { month: 3, day: 9, icon: 0 }.gift_code();
        let mut bad = good.clone().into_bytes();
        bad[6] = if bad[6] == b'2' { b'3' } else { b'2' };
        assert_eq!(DateToCelebrate::from_gift(&String::from_utf8(bad).unwrap()), None);
        assert_eq!(DateToCelebrate::from_gift("bonjour"), None);
    }

    /// Un JSON trafiqué est refusé sans faire tomber le jeu.
    #[test]
    fn crafted_json_is_refused() {
        assert!(SaveData::parse(r#"{"zz":}"#).is_none());
        assert!(SaveData::parse(r#"{"zz":,"lang":"fr"}"#).is_none());
        assert!(SaveData::parse(r#"{"lang":"fr","zz":[1"#).is_none());
        assert!(SaveData::parse(r#"{"lang":"fr","zz":[1}"#).is_none());
        for bad in [r#"{"zz":[,]}"#, r#"{"zz":[1,,2]}"#, r#"{"zz":[:1]}"#, r#"{"zz":{:1}}"#, r#"{"zz":1,}"#] {
            assert!(SaveData::parse(bad).is_none(), "{bad}");
        }
        let deep = format!(r#"{{"zz":{}1{}}}"#, "[".repeat(5000), "]".repeat(5000));
        assert!(SaveData::parse(&deep).is_none());
        let ok = SaveData::default().to_json();
        assert!(SaveData::parse(&ok).is_some());
        assert!(SaveData::parse(r#"{"lang":"a:}\"b"}"#).is_some());
        assert!(SaveData::parse(r#"{"lang":"fr","stars":[[1,2]]}"#).is_some());
    }

    /// Une sauvegarde d'avant les volumes séparés garde le son au plein.
    #[test]
    fn old_saves_keep_full_volume() {
        let s = SaveData::parse(r#"{"lang":"fr","sound":true}"#).unwrap();
        assert_eq!((s.fx_down, s.melody_down), (0, 0));
    }

    /// L'ancien volume des notes des pièces ne règle plus rien, mais une sauvegarde qui l'a le garde.
    #[test]
    fn l_ancien_volume_des_notes_reste_dans_la_sauvegarde() {
        let s = SaveData::parse(r#"{"lang":"fr","sound":true,"fx_down":1,"melody_down":2}"#).unwrap();
        let relue = SaveData::parse(&s.to_json()).unwrap();
        assert_eq!((relue.fx_down, relue.melody_down), (1, 2));
    }

    /// Les vibrations : actives dans une sauvegarde d'avant le réglage (champ absent), comme dans une neuve ;
    /// coupées, elles le restent après une relecture.
    #[test]
    fn old_saves_vibrate() {
        let s = SaveData::parse(r#"{"lang":"fr","sound":true}"#).unwrap();
        assert!(!s.no_vibrate);
        assert!(!SaveData::default().no_vibrate);
        let mut off = SaveData::default();
        off.no_vibrate = true;
        assert!(SaveData::parse(&off.serialize_json()).unwrap().no_vibrate);
    }

    /// La musique de base (6/12) : une ancienne sauvegarde sans musique allume « Ambiance », une fois ; une qui en
    /// avait une garde son réglage ; une neuve l'a allumée au 2e cran.
    #[test]
    fn ambiance_allumee_pour_la_musique_de_base() {
        let mut s = SaveData::parse(r#"{"lang":"fr","owned":["uni:pre"],"ambient_level":0}"#).unwrap();
        assert!(!s.amb_base);
        assert!(s.upgrade());
        assert_eq!(s.ambient_level, 2);
        // Éteinte ensuite par le joueur : elle le reste.
        s.ambient_level = 0;
        assert!(!s.upgrade());
        assert_eq!(s.ambient_level, 0);
        let mut avec = SaveData::parse(r#"{"lang":"fr","owned":["mus:pre:1"],"ambient_level":0}"#).unwrap();
        avec.upgrade();
        assert_eq!(avec.ambient_level, 0);
        let mut fresh = SaveData::default();
        assert_eq!(fresh.ambient_level, 2);
        fresh.ambient_level = 0;
        fresh.upgrade();
        assert_eq!(fresh.ambient_level, 0);
    }

    /// v1.3 : l'Atelier se gagne. Une sauvegarde plus ancienne l'a déjà : elle le garde, déjà présenté (pas de
    /// « Nouvel univers »). Une sauvegarde neuve ne l'a pas, et n'est pas touchée.
    #[test]
    fn old_saves_keep_the_atelier() {
        let mut s = SaveData::parse(r#"{"lang":"fr","owned":["uni:geo","uni:pre"],"seen":[]}"#).unwrap();
        assert!(!s.geo_earned);
        assert!(s.upgrade());
        assert!(s.owns("uni:geo"));
        assert!(s.seen.iter().any(|x| x == "uni:geo"));
        assert!(s.geo_earned);
        // Une seconde lecture ne change plus rien.
        assert!(!s.upgrade());
        let mut fresh = SaveData::default();
        assert!(fresh.geo_earned);
        fresh.upgrade();
        assert!(!fresh.owns("uni:geo") && !fresh.seen.iter().any(|x| x == "uni:geo"));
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

    /// Expert, de la version 2 à la 3 : seules les grilles 11 et 14 perdent leurs étoiles.
    #[test]
    fn expert_v3_keeps_other_stars() {
        let mut s = SaveData::default();
        s.campaign_ver = vec![2, 2, 2, 2, 2];
        s.stars.resize(SKILLS, Vec::new());
        s.best.resize(SKILLS, Vec::new());
        s.stars[Skill::Expert.index()] = vec![3; 20];
        s.best[Skill::Expert.index()] = vec![100; 20];
        s.upgrade();
        let st = &s.stars[Skill::Expert.index()];
        // (Un niveau fini vaut ensuite une boîte : `etoiles_en_boites`.)
        assert_eq!((st[9], st[10], st[12], st[13], st[14]), (1, 0, 1, 0, 1));
        assert_eq!(s.best[Skill::Expert.index()][10], 0);
        assert_eq!(s.campaign_ver[Skill::Expert.index()], 3);
    }

    /// Un joueur de la v0.1.1 qui avait ouvert Lucifer (20 grilles Expert quelconques) le garde.
    #[test]
    fn v011_lucifer_unlock_survives() {
        let mut s = SaveData::parse(&v011_expert()).expect("lisible");
        s.campaign_ver = vec![1, 1, 1, 1, 1];
        s.stars[Skill::Expert.index()] = (0..22).map(|i| if i == 3 { 0 } else { 2 }).collect();
        assert!(!s.first_done(Skill::Expert, LUCIFER_AFTER));
        s.upgrade();
        assert!(s.skill_open(Skill::Lucifer), "Lucifer, ouvert en v0.1.1, doit le rester");
        assert!(s.stars[Skill::Expert.index()].is_empty());
    }

    #[test]
    fn reads_a_v011_save() {
        let mut s = SaveData::parse(V011).expect("sauvegarde v0.1.1 illisible");
        s.upgrade();
        assert_eq!(s.lang, "fr");
        assert_eq!(s.pattern_level, 1);
        assert_eq!(s.level_stars(Skill::Easy, 0), 1, "trois étoiles : le niveau est fini, une boîte menthe");
        assert_eq!(s.level_best(Skill::Medium, 0), 300);
        assert_eq!(s.stars_total, 9);
        assert!(s.tip_seen("tuto_done"));
        let r = s.current.as_ref().expect("grille en cours perdue");
        assert_eq!((r.mode, r.skill, r.level, r.errors), (0, 0, 3, 1));
        assert!(r.log.is_empty());
        assert_eq!(s.trial_tries, 0);
    }

    /// Les vies : une sauvegarde d'avant le réglage se relit sans vies ni ampoules, et sa grille en cours
    /// reste sans vies ; une sauvegarde neuve les a, avec ses trois ampoules ; ce qu'on écrit se relit.
    #[test]
    fn lives_fields_default_and_round_trip() {
        let mut s = SaveData::parse(V011).unwrap();
        s.upgrade();
        assert!(!s.lives);
        assert_eq!((s.bulbs, s.bulbs_given), (0, false));
        let r = s.current.as_ref().unwrap();
        assert!(!r.lives);
        assert_eq!(r.bulb_hints, 0);
        let fresh = SaveData::default();
        assert!(fresh.lives);
        assert_eq!((fresh.bulbs, fresh.bulbs_given), (crate::vies::BULBS_MAX, true));
        // Une sauvegarde neuve, écrite puis relue, garde ses vies.
        assert!(SaveData::parse(&fresh.to_json()).unwrap().lives);
        // Un joueur de la v1.3 ou de la v1.4 qui n'avait pas allumé les vies : le champ écrit à faux reste faux.
        let off = SaveData::parse(r#"{"lang":"fr","lives":false,"bulbs":0,"bulbs_given":false,"tips":["tuto_done"]}"#).unwrap();
        assert_eq!((off.lives, off.bulbs, off.bulbs_given), (false, 0, false));
        // Sans aucun des trois champs (d'avant la v1.3) : rien ne s'allume.
        let old = SaveData::parse(r#"{"lang":"fr","tips":["tuto_done"]}"#).unwrap();
        assert_eq!((old.lives, old.bulbs, old.bulbs_given), (false, 0, false));
        s.lives = true;
        s.bulbs = 2;
        s.bulbs_given = true;
        if let Some(r) = s.current.as_mut() {
            r.lives = true;
            r.bulb_hints = 1;
        }
        let back = SaveData::parse(&s.to_json()).unwrap();
        assert!(back.lives && back.bulbs_given);
        assert_eq!(back.bulbs, 2);
        let r = back.current.as_ref().unwrap();
        assert!(r.lives);
        assert_eq!(r.bulb_hints, 1);
        // Un code trafiqué ne donne pas plus de trois ampoules.
        let mut forged = SaveData::parse(&s.to_json().replace(r#""bulbs":2"#, r#""bulbs":200"#)).unwrap();
        forged.upgrade();
        assert_eq!(forged.bulbs, crate::vies::BULBS_MAX);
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

    #[test]
    fn daily_results() {
        let mut s = SaveData::default();
        let r = DayResult { day: 20_790, played_on: 20_790, stars: 3, medal: 2, ..Default::default() };
        assert!(s.daily_won(r.clone()));
        assert!(!s.daily_won(r), "un défi ne rapporte qu'une fois");
        assert_eq!(s.sentier_stars(), 3);
        let late = DayResult { day: 20_788, played_on: 20_790, ..Default::default() };
        assert!(late.late());
        assert!(!DayResult { day: 5, played_on: 0, ..Default::default() }.late());
        s.lucifer_try(4);
        s.lucifer_try(4);
        s.lucifer_won(4, 20_790);
        s.lucifer_won(4, 20_800);
        assert_eq!((s.luc_tries[4], s.luc_won[4]), (2, 20_790));
        assert!(!s.lucifer_golden(4));
        // Aube dorée : gagnée au premier essai, et elle le reste même si l'on rejoue la grille.
        s.lucifer_try(7);
        s.lucifer_won(7, 20_791);
        s.lucifer_try(7);
        s.lucifer_try(7);
        assert!(s.lucifer_golden(7));
        assert_eq!(s.lucifer_tries_shown(7), 1);
    }

    /// Chaque mode a sa grille en cours : l'Épreuve, la Porte, Lucifer et chaque défi du jour n'effacent
    /// jamais celle d'un autre. Le Chrono ne se reprend pas.
    #[test]
    fn resume_slots_are_separate() {
        let mut s = SaveData::parse(V011).unwrap();
        for (mode, level) in [(1u8, 2u32), (2, 4), (3, 20_790), (3, 20_791), (5, 6)] {
            s.set_resume(mode, level, Some(Resume { mode, level, ..Default::default() }));
        }
        s.set_resume(4, 0, Some(Resume { mode: 4, ..Default::default() }));
        assert_eq!(s.resume_of(0, 0).map(|r| r.level), Some(3), "la campagne garde sa grille");
        assert_eq!(s.resume_of(1, 0).map(|r| r.level), Some(2));
        assert_eq!(s.resume_of(2, 0).map(|r| r.level), Some(4));
        assert_eq!(s.resume_of(3, 20_790).map(|r| r.level), Some(20_790));
        assert_eq!(s.resume_of(3, 20_791).map(|r| r.level), Some(20_791));
        assert_eq!(s.resume_of(5, 0).map(|r| r.level), Some(6));
        assert!(s.resume_of(4, 0).is_none());
        s.set_resume(3, 20_790, None);
        assert!(s.resume_of(3, 20_790).is_none());
        assert!(s.resume_of(3, 20_791).is_some());
    }

    /// Un fichier abîmé où les temps (ou les tentatives de Lucifer) manquent : gagner ne fait pas tomber le jeu.
    #[test]
    fn des_listes_de_longueurs_inegales_ne_font_pas_tomber_le_jeu() {
        let mut s = SaveData::default();
        s.upgrade();
        s.stars[0] = vec![1, 2, 1];
        s.best[0] = vec![41];
        s.campaign_won(Skill::Easy, 2, 3, 50, true);
        assert_eq!((s.stars[0].clone(), s.best[0].clone()), (vec![1, 2, 3], vec![41, 0, 50]));
        s.luc_won = vec![0, 0, 0];
        s.luc_won_tries = vec![];
        s.lucifer_won(1, 20_800);
        assert_eq!((s.luc_won[1], s.luc_won_tries[1]), (20_800, 1));
    }

    /// Un code collé dans la mauvaise appli : la partie remplacée reste de côté, entière, même après un second code.
    #[test]
    fn la_partie_remplacee_est_gardee() {
        let [recente, ancienne] = KEYS_REMPLACEES;
        let mut s = SaveData::default();
        s.campaign_won(Skill::Easy, 0, 3, 41, true);
        let copies = s.copies_a_garder([None, None]);
        assert_eq!(copies, vec![(recente, s.to_json())]);
        assert_eq!(SaveData::parse(&copies[0].1).unwrap().stars, s.stars);
        let mut autre = SaveData::default();
        autre.campaign_won(Skill::Medium, 0, 1, 90, false);
        assert_eq!(autre.copies_a_garder([Some(s.to_json()), None]), vec![(ancienne, s.to_json()), (recente, autre.to_json())]);
        assert!(SaveData::default().copies_a_garder([Some(s.to_json()), None]).is_empty(), "une partie vide n'en chasse aucune");
        assert!(s.copies_a_garder([Some(s.to_json()), None]).is_empty(), "une partie déjà gardée non plus");
        assert!(!KEYS_REMPLACEES.contains(&KEY) && !KEYS_REMPLACEES.contains(&KEY_BACKUP));
    }

    /// Une partie où l'on a fini `n` grilles, sous forme de texte.
    fn partie_de(n: usize) -> String {
        let mut s = SaveData::default();
        for i in 0..n {
            s.campaign_won(Skill::Easy, i, 3, 41, true);
        }
        s.to_json()
    }

    /// Le téléphone, en mémoire : ce que `backend` écrirait.
    type Disque = std::collections::HashMap<&'static str, String>;

    fn lues(d: &Disque) -> [Option<String>; 2] {
        KEYS_REMPLACEES.map(|k| d.get(k).cloned())
    }

    /// Le même petit code collé encore et encore, en jouant un peu ou en relançant le jeu entre deux : la vraie partie reste
    /// parmi les copies, et la dernière remplacée aussi.
    #[test]
    fn la_plus_grosse_copie_ne_part_jamais() {
        let (vraie, petite) = (partie_de(9), partie_de(1));
        let mut d = Disque::new();
        let mut ici = SaveData::parse(&vraie).unwrap();
        for tour in 0..6 {
            let avant = ici.to_json();
            d.extend(ici.copies_a_garder(lues(&d)));
            ici = SaveData::parse(&petite).unwrap();
            assert!(lues(&d).contains(&Some(vraie.clone())), "tour {tour}");
            assert_eq!(d[KEYS_REMPLACEES[0]], avant, "tour {tour}");
            // Un lancement ou une grille plus tard, ce n'est plus tout à fait la même partie.
            ici.motion_asked = tour % 2 == 0;
            for i in 0..tour {
                ici.campaign_won(Skill::Easy, i, 3, 41, true);
            }
        }
        // Une copie abîmée ne garde pas sa place contre une bonne.
        assert_eq!(ici.copies_a_garder([Some(petite.clone()), Some("abîmée".into())])[0], (KEYS_REMPLACEES[1], petite));
        assert_eq!(ici.copies_a_garder([Some("abîmée".into()), Some(vraie)]), vec![(KEYS_REMPLACEES[0], ici.to_json())]);
    }

    /// Reprendre la partie d'avant est un échange : aller, retour, et la seconde copie ne bouge pas.
    #[test]
    fn reprendre_la_partie_d_avant_est_un_echange() {
        let (vraie, x, y) = (partie_de(9), partie_de(2), partie_de(1));
        let mut d = Disque::new();
        let mut ici = SaveData::parse(&vraie).unwrap();
        // Deux mauvais codes de suite : la vraie partie est la seconde copie, et on peut toujours la reprendre.
        for code in [&x, &y] {
            let gardees = ici.copies_a_garder(lues(&d));
            d.extend(gardees);
            ici = SaveData::parse(code).unwrap();
        }
        assert_eq!(ici.copies_lisibles(lues(&d)).iter().map(|c| c.partie.solved_total).collect::<Vec<_>>(), vec![2, 9]);
        for (place, attendu, reste) in [(1, &vraie, [&x, &y]), (1, &y, [&x, &vraie]), (0, &x, [&y, &vraie]), (0, &y, [&x, &vraie])] {
            let copies = ici.copies_lisibles(lues(&d));
            let copie = &copies[place];
            d.extend(ici.echange(copie));
            ici = SaveData::parse(&copie.texte).unwrap();
            assert_eq!(&ici.to_json(), attendu);
            assert_eq!(lues(&d), reste.map(|t| Some(t.clone())), "les deux autres parties restent, entières");
        }
    }

    /// Le jeu s'arrête au milieu d'un échange : après chaque écriture, les trois parties existent encore, et le lancement
    /// suivant sait laquelle rendre.
    #[test]
    fn un_echange_coupe_ne_perd_rien() {
        let (ici, copie, autre) = (partie_de(9), partie_de(2), partie_de(1));
        let partie = SaveData::parse(&ici).unwrap();
        let avant = [Some(copie.clone()), Some(autre.clone())];
        let ecritures = partie.echange(&partie.copies_lisibles(avant.clone())[0]);
        assert_eq!(ecritures.len(), 3);
        for n in 0..=ecritures.len() {
            let mut d: Disque = KEYS_REMPLACEES.into_iter().zip(avant.clone().map(Option::unwrap)).collect();
            d.insert(KEY, ici.clone());
            d.extend(ecritures[..n].to_vec());
            for t in [&ici, &copie, &autre] {
                assert!(d.values().any(|v| v == t), "une partie perdue après {n} écritures");
            }
            assert_eq!(echange_coupe(d.get(KEY).map(String::as_str), &lues(&d)), n == 3, "après {n} écritures");
        }
        // L'échange est allé au bout, sauf l'attente à vider : rien à refaire.
        assert!(!echange_coupe(Some(&copie), &[Some(ici), Some(autre)]));
        assert!(!echange_coupe(None, &[None, None]));
    }

    /// Pas de bouton pour une copie illisible, vide ou pareille à la partie en cours. Une partie vide ne prend la place
    /// d'aucune copie.
    #[test]
    fn les_copies_sans_interet_ne_se_montrent_pas() {
        let (trois, neuf) = (partie_de(3), partie_de(9));
        let ici = SaveData::parse(&trois).unwrap();
        let vide = SaveData::default();
        for t in [None, Some("".to_string()), Some("{\"stars\":[[3".to_string()), Some(neuf[..neuf.len() / 2].to_string()), Some(vide.to_json()), Some(trois.clone())] {
            let c = ici.copies_lisibles([t.clone(), Some(neuf.clone())]);
            assert_eq!(c.iter().map(|c| (c.cle, c.partie.solved_total)).collect::<Vec<_>>(), vec![(KEYS_REMPLACEES[1], 9)], "{t:?}");
            assert!(ici.copies_lisibles([t, None]).is_empty());
        }
        assert!(vide.echange(&vide.copies_lisibles([Some(neuf), None])[0]).is_empty());
        assert!(![KEY, KEY_BACKUP, KEYS_REMPLACEES[0], KEYS_REMPLACEES[1]].contains(&KEY_ATTENTE));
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

    /// Le dossier du jeu sous Android : celui de son `package_name` (Cargo.toml), le seul où l'appli peut écrire.
    /// Ailleurs, l'écriture échoue sans un mot et la partie est perdue à la fermeture : le test
    /// `le_dossier_android_suit_le_nom_de_l_appli` les compare.
    const DOSSIER_ANDROID: &str = "/data/data/fr.guiwald.notoca/files";
    /// Celui de l'APK d'essai des boîtes (`PKG` de scripts/apk_boites_essai.sh) : son propre paquet, donc son propre
    /// dossier ; il ne lit ni n'écrit la sauvegarde du jeu publié.
    const DOSSIER_ANDROID_ESSAI: &str = "/data/data/fr.guiwald.boites.notoca/files";

    fn dir() -> Option<PathBuf> {
        if cfg!(target_os = "android") {
            return Some(PathBuf::from(if cfg!(feature = "boites-essai") { DOSSIER_ANDROID_ESSAI } else { DOSSIER_ANDROID }));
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

    /// La valeur d'une ligne `clé = "valeur"` (Cargo.toml) ou `clé=valeur` (un script).
    #[cfg(test)]
    fn valeur<'a>(texte: &'a str, debut: &str) -> &'a str {
        let mut lignes = texte.lines().filter_map(|l| l.strip_prefix(debut));
        let v = lignes.next().unwrap_or_else(|| panic!("aucune ligne « {debut}… »"));
        assert!(lignes.next().is_none(), "plusieurs lignes « {debut}… »");
        v.trim_matches('"')
    }

    /// Changer l'identifiant Android sans changer le dossier de la sauvegarde (ou l'inverse) ferait perdre toutes les
    /// parties à la fermeture, sans aucun message. Et l'outil qui fait l'APK veut le même nom partout.
    #[test]
    fn le_dossier_android_suit_le_nom_de_l_appli() {
        const CARGO: &str = include_str!("../Cargo.toml");
        const ESSAI: &str = include_str!("../scripts/apk_boites_essai.sh");
        let jeu = valeur(CARGO, "package_name = ");
        let essai = valeur(ESSAI, "PKG=");
        assert_eq!(DOSSIER_ANDROID, format!("/data/data/{jeu}/files"));
        assert_eq!(DOSSIER_ANDROID_ESSAI, format!("/data/data/{essai}/files"));
        assert_ne!(jeu, essai, "l'APK d'essai s'installerait par-dessus le jeu");
        // Le paquet cargo, le binaire et la fin des deux identifiants.
        let nom = env!("CARGO_PKG_NAME");
        assert!(CARGO.contains(&format!("[[bin]]\nname = \"{nom}\"\n")), "le binaire ne s'appelle pas {nom}");
        for id in [jeu, essai] {
            assert_eq!(id.rsplit('.').next(), Some(nom), "{id}");
        }
    }
}
