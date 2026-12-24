//! Ambiances musicales génératives : synthèse de banque et séquenceur pur.
//!
//! Module indépendant du rendu et de l'horloge système.
//! Il ne connaît ni le plateau, ni la solution, ni la justesse des coups.
//! Le hasard est entièrement déterministe en `u32`, identique sur le web et sur mobile.
//! Chaque univers possède sa propre banque (en vagues, sans son bouclé) et son phrasé.

use std::f32::consts::{PI, TAU};
use std::f64::consts::TAU as TAU64;

#[path = "ambiance_effets.rs"]
pub mod effets;

/// Fréquence d'échantillonnage commune avec `sfx.rs` (22 050 Hz, mono).
pub const FREQ_ECH: u32 = 22_050;

/// Note de base (Hz) de chaque univers, identique à `Timbre.base`.
pub const BASE_PRE: f32 = 220.0;
pub const BASE_ATELIER: f32 = 523.25;
pub const BASE_FLOTTE: f32 = 523.25;
pub const BASE_JARDIN: f32 = 225.0;

/// Plafond de durée totale d'une banque d'ambiance (secondes).
pub const PLAFOND_BANQUE_SECS: f32 = 30.0;

/// Le volume de la musique à chaque cran du réglage (0 à 3) : coupé, puis 16 dB et 8 dB sous le 3e. Le seul endroit
/// où il se règle. Chaque cran vaut celui d'en dessous d'avant (retour du 24/12/2026 : « Musique à 1 et effets à 3, la
/// musique est trop forte, et on entend à peine les effets »).
pub const GAINS_CRANS: [f32; 4] = [0.0, 0.09, 0.22, 0.56];

/// Le niveau des notes de la voix dans la banque, entendues d'un téléphone ([`niveau_telephone`], dB). Au 3e cran,
/// les notes jouées tombent entre -30 et -24 dB : le niveau des notes des pièces, effets au plein. Le fond en est
/// assez près pour qu'on l'entende (retour du propriétaire, 24/12 : « quand on lance une partie c'est comme s'il n'y a
/// pas de musique »).
pub const NIVEAU_VOIX: f32 = -17.5;
/// Le niveau des bourdons et du pouls, mesuré de même : sous la voix, mais un petit haut-parleur les rend.
pub const NIVEAU_BOURDON: f32 = -32.0;
pub const NIVEAU_POULS: f32 = -26.0;

/// Plafond de crête de la musique seule, au 3e cran : il laisse la place d'une pièce, d'une croix et de la mélodie
/// de fin sans saturer (`rien_ne_sature_tout_ensemble`).
pub const SEUIL_CRETE_AMBIANCE: f32 = 0.65;

/// Plage horaire de la version du soir : de 21 h à 9 h.
pub const HEURE_SOIR_DEBUT: u8 = 21;
pub const HEURE_SOIR_FIN: u8 = 9;

/// Gamme pentatonique majeure des poses (demi-tons sur une octave).
pub const PENTATONIQUE: [i32; 5] = [0, 2, 4, 7, 9];

/// Les 15 degrés des poses sur trois octaves, identiques à `sfx.rs`.
pub const DEGRES_POSES: [i32; 15] = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26, 28, 31, 33];

/// Indices fixes dans toute banque d'ambiance à une voix (13 sons au total).
pub const INDICE_BOURDON_I: usize = 0;
pub const INDICE_BOURDON_VI: usize = 1;
pub const INDICE_VOIX1_DEBUT: usize = 2;
pub const NB_NOTES_VOIX1: usize = 8;
pub const INDICE_TEXTURE_DEBUT: usize = INDICE_VOIX1_DEBUT + NB_NOTES_VOIX1;
pub const NB_TEXTURES: usize = 3;

/// Tessiture de la 1re voix du Pré de jour (degrés pentatoniques 2 à 9 : Do♯4 à Fa♯5).
pub const DEGRE_VOIX1_MIN: i32 = 2;
pub const DEGRE_VOIX1_MAX: i32 = DEGRE_VOIX1_MIN + NB_NOTES_VOIX1 as i32 - 1;

/// Nombre maximal d'airs gagnés gardés en mémoire.
pub const MAX_AIRS_GAGNES: usize = 8;

/// Courtoisie : après une pose, la note suivante de la voix attend au plus ce temps (secondes). Jamais deux fois :
/// qui pose vite ne fait pas taire la musique.
pub const COURTOISIE_SECS: f32 = 0.5;

/// Paramètres de l'écho rare sur une pose (3 poses sur 10, délai minimal 6 s, retard 1,5 s).
const PROBA_ECHO_POSE: f32 = 0.30;
const DELAI_ECHO_POSE_SECS: f32 = 6.0;
const RETARD_ECHO_POSE_SECS: f32 = 1.5;

/// Durées des fondus (secondes) : pause, victoire, reprise, changement d'accord.
const FONDU_PAUSE_SECS: f32 = 0.3;
const FONDU_VICTOIRE_SECS: f32 = 0.5;
const FONDU_REPRISE_SECS: f32 = 0.8;
/// Après une pause, la voix reprend au bout de ce temps.
const REPRISE_VOIX_SECS: f32 = 0.8;
const FONDU_ACCORD_SECS: f32 = 5.0;
const DUREE_BAISSE_INDICE_SECS: f32 = 2.0;
const GAIN_BAISSE_INDICE: f32 = 0.7;

// ---------------------------------------------------------------------------------------------------
// Hasard déterministe en u32
// ---------------------------------------------------------------------------------------------------

/// Générateur pseudo-aléatoire en `u32`, identique sur toutes les plateformes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hasard {
    etat: u32,
}

impl Hasard {
    /// Initialise le générateur depuis une graine `u32`.
    pub fn new(graine: u32) -> Self {
        Self { etat: graine ^ 0x9E37_79B9 }
    }

    /// Entier pseudo-aléatoire sur 32 bits.
    pub fn next_u32(&mut self) -> u32 {
        self.etat = self.etat.wrapping_add(0x9E37_79B9);
        let mut z = self.etat;
        z = (z ^ (z >> 15)).wrapping_mul(0x85EB_CA6B);
        z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
        z ^ (z >> 16)
    }

    /// Flottant dans `[0.0, 1.0)`.
    pub fn unite(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Flottant dans `[-1.0, 1.0)`.
    pub fn signe(&mut self) -> f32 {
        self.unite() * 2.0 - 1.0
    }

    /// Flottant dans `[min, max)`.
    pub fn entre(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.unite()
    }

    /// Entier dans `[0, borne)` (`borne > 0`).
    pub fn indice(&mut self, borne: usize) -> usize {
        debug_assert!(borne > 0);
        (self.next_u32() % (borne as u32)) as usize
    }
}

// ---------------------------------------------------------------------------------------------------
// Gamme, accordage et univers
// ---------------------------------------------------------------------------------------------------

/// Nombre d'échantillons correspondant à `secs` secondes.
pub fn n_ech(secs: f32) -> usize {
    (secs * FREQ_ECH as f32).round().max(0.0) as usize
}

/// Fréquence (Hz) du degré `degre` dans la pentatonique majeure issue de `base`.
/// Les degrés négatifs descendent d'une octave tous les cinq degrés.
pub fn degre_hz(base: f32, degre: i32) -> f32 {
    let oct = degre.div_euclid(5);
    let idx = degre.rem_euclid(5) as usize;
    let demi_tons = PENTATONIQUE[idx] + 12 * oct;
    base * 2.0f32.powf(demi_tons as f32 / 12.0)
}

/// Indique si `hz` appartient à la pentatonique majeure issue de `base`, à `tolerance_cents` près.
pub fn est_dans_gamme(base: f32, hz: f32, tolerance_cents: f32) -> bool {
    if base <= 0.0 || hz <= 0.0 || !base.is_finite() || !hz.is_finite() {
        return false;
    }
    let st = 12.0 * (hz / base).log2();
    let st_mod = st.rem_euclid(12.0);
    for &p in &PENTATONIQUE {
        let diff = (st_mod - p as f32).abs();
        let ecart = diff.min(12.0 - diff);
        if ecart * 100.0 <= tolerance_cents {
            return true;
        }
    }
    false
}

/// Ramène un degré dans la moitié haute de la tessiture (`deg_min + 3..=deg_min + 7`), même classe.
fn plier_dans_tessiture(degre: i32, deg_min: i32) -> i32 {
    let base_oct = deg_min + 3;
    let classe = degre.rem_euclid(5);
    let decal = (classe - base_oct.rem_euclid(5)).rem_euclid(5);
    base_oct + decal
}

/// Univers musicaux disponibles, dans le même ordre que `univers::UNIVERSES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Univers {
    /// Le Pré : prairie et hérissons (La 220 Hz).
    Pre = 0,
    /// L'Atelier : gemmes et géométrie (Do 523,25 Hz).
    Atelier = 1,
    /// Flotte : fusées et espace (Do 523,25 Hz).
    Flotte = 2,
    /// Jardin : galets et jardin zen (225 Hz).
    Jardin = 3,
}

impl Univers {
    /// Les quatre univers dans leur ordre d'accès.
    pub const TOUS: [Univers; 4] = [
        Univers::Pre,
        Univers::Atelier,
        Univers::Flotte,
        Univers::Jardin,
    ];

    /// Identifiant court utilisé dans le jeu et la sauvegarde (`pre`, `geo`, `flotte`, `jardin`).
    pub fn id(self) -> &'static str {
        match self {
            Self::Pre => "pre",
            Self::Atelier => "geo",
            Self::Flotte => "flotte",
            Self::Jardin => "jardin",
        }
    }

    /// Libellé lisible de l'univers.
    pub fn nom(self) -> &'static str {
        match self {
            Self::Pre => "Le Pré",
            Self::Atelier => "Atelier",
            Self::Flotte => "Flotte",
            Self::Jardin => "Jardin",
        }
    }

    /// Nom simple pour les fichiers audio.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Pre => "pre",
            Self::Atelier => "atelier",
            Self::Flotte => "flotte",
            Self::Jardin => "jardin",
        }
    }

    /// Retrouve un univers depuis son identifiant texte.
    pub fn depuis_id(id: &str) -> Option<Self> {
        match id {
            "pre" => Some(Self::Pre),
            "geo" | "atelier" => Some(Self::Atelier),
            "flotte" => Some(Self::Flotte),
            "jardin" => Some(Self::Jardin),
            _ => None,
        }
    }

    /// Note de base (Hz) de la gamme pentatonique des poses de l'univers.
    pub fn base_hz(self) -> f32 {
        match self {
            Self::Pre => BASE_PRE,
            Self::Atelier => BASE_ATELIER,
            Self::Flotte => BASE_FLOTTE,
            Self::Jardin => BASE_JARDIN,
        }
    }

    /// Indique si cet univers possède déjà une ambiance nocturne propre.
    pub fn a_version_soir(self) -> bool {
        matches!(self, Self::Pre)
    }

    /// Indique si l'heure locale `heure` (0 à 23) relève de la version du soir (21 h à 9 h).
    pub fn est_heure_soir(heure: u8) -> bool {
        heure >= HEURE_SOIR_DEBUT || heure < HEURE_SOIR_FIN
    }
}

// ---------------------------------------------------------------------------------------------------
// Les musiques de base (retour du 6/12/2026)
// ---------------------------------------------------------------------------------------------------

/// Une musique de base : elle joue dès le départ, dans tout univers dont la musique n'est pas encore gagnée.
/// Simple et neutre, distincte des quatre ambiances d'univers. Elle s'accorde sur la gamme des poses de
/// l'univers où l'on joue : sa banque et son séquenceur dépendent donc aussi de l'univers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Base {
    /// Piano feutré : de courts gestes de notes douces au médium, nappe de cordes avec la tierce.
    Piano,
    /// Harpe : notes pincées sous les poses, nappe aérée ; arpèges roulés rares.
    Harpe,
    /// Piano électrique : notes rondes, nappe d'orgue doux ; clochettes rares.
    Electrique,
}

/// La musique de base retenue : la harpe, choisie à l'écoute des extraits le 8/12/2026. C'est aussi la plus
/// différente de la musique du Pré, où tout le monde commence (registre, timbre, textures).
pub const BASE_CHOISIE: Base = Base::Harpe;

/// L'habillage de la musique de base : les effets cuits dans ses sons (salle, écho, chorus, doublures).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grandeur {
    /// Sans effet : les sons de la nuit du 7/12, pour comparer.
    Nue,
    /// Une salle courte et discrète, sans écho : le jeu reste calme, les poses restent devant.
    Retenue,
    /// Une grande salle, un écho filtré, des nappes doublées à l'octave : le plus ample.
    Epique,
}

/// L'habillage retenu pour le jeu : l'épique, choisi à l'écoute des extraits le 8/12/2026 (contre la retenue).
pub const GRANDEUR_CHOISIE: Grandeur = Grandeur::Epique;

/// Plafond de durée cumulée d'une banque de musique de base (s) : les queues de salle allongent chaque note.
/// Les ambiances d'univers gardent `PLAFOND_BANQUE_SECS`.
pub const PLAFOND_BANQUE_BASE_SECS: f32 = 50.0;

impl Grandeur {
    /// Les trois habillages, du plus nu au plus ample.
    pub const TOUTES: [Grandeur; 3] = [Grandeur::Nue, Grandeur::Retenue, Grandeur::Epique];

    /// Nom simple pour les fichiers.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Nue => "nue",
            Self::Retenue => "retenue",
            Self::Epique => "epique",
        }
    }
}

impl Base {
    /// Les candidates, dans l'ordre de présentation.
    pub const TOUTES: [Base; 3] = [Base::Piano, Base::Harpe, Base::Electrique];

    /// Nom lisible.
    pub fn nom(self) -> &'static str {
        match self {
            Self::Piano => "Piano feutré",
            Self::Harpe => "Harpe",
            Self::Electrique => "Piano électrique",
        }
    }

    /// Nom simple pour les fichiers et les réglages d'essai.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Piano => "piano",
            Self::Harpe => "harpe",
            Self::Electrique => "electrique",
        }
    }

    /// Retrouve une candidate depuis son nom simple.
    pub fn depuis_slug(slug: &str) -> Option<Self> {
        Self::TOUTES.into_iter().find(|b| b.slug() == slug)
    }

    /// La note la plus grave de la voix (Hz) visée : la harpe, pincée, joue sous les poses (verdict §6.2) ; les
    /// deux autres, à l'attaque lente, dans le médium (le registre de l'ocarina du Pré : leur phrasé et leur
    /// nappe les en distinguent).
    fn plancher_voix_hz(self) -> f32 {
        match self {
            Self::Harpe => 128.0,
            Self::Piano | Self::Electrique => 255.0,
        }
    }

    /// Degré le plus grave de la voix pour la note de base `base_hz` : congru à 2 modulo 5 (comme le Pré, pour
    /// garder les fonctions des accords), au plus bas au-dessus du plancher.
    pub fn degre_voix_min(self, base_hz: f32) -> i32 {
        let plancher = self.plancher_voix_hz();
        let mut d = 2;
        while degre_hz(base_hz, d) < plancher {
            d += 5;
        }
        while degre_hz(base_hz, d - 5) >= plancher {
            d -= 5;
        }
        d
    }
}

/// Degré du bourdon de l'accord I pour la note de base `base_hz` : une tonique entre 90 et 180 Hz.
fn degre_bourdon_base(base_hz: f32) -> i32 {
    let mut d = -5;
    while degre_hz(base_hz, d) >= 180.0 {
        d -= 5;
    }
    while degre_hz(base_hz, d) < 90.0 {
        d += 5;
    }
    d
}

// ---------------------------------------------------------------------------------------------------
// Types publics : variante, voix, banque, événements
// ---------------------------------------------------------------------------------------------------

/// Les deux variantes de bourdon. Toute ambiance d'univers utilise `Vagues` (sans boucle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variante {
    /// Bourdon bouclé (4 s), conservé pour compatibilité.
    Boucle,
    /// Bourdon en vagues finies (sans aucun son bouclé).
    Vagues,
}

/// Voix mélodiques d'une ambiance (débloquées par la patine).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Voix {
    /// 1re voix (palier 10).
    Premiere = 0,
    /// 2e voix (palier 40) : prévue plus tard.
    Deuxieme = 1,
    /// 3e voix (palier 120) : prévue plus tard.
    Troisieme = 2,
}

/// Réglage des voix actives dans le séquenceur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoixActives {
    pub premiere: bool,
    pub deuxieme: bool,
    pub troisieme: bool,
    /// Version du soir active (palier 320, de 21 h à 9 h).
    pub nocturne: bool,
}

impl VoixActives {
    /// Configuration de base : 1re voix seulement, version de jour.
    pub const PREMIERE: Self = Self {
        premiere: true,
        deuxieme: false,
        troisieme: false,
        nocturne: false,
    };

    /// Configuration de base pour la version du soir.
    pub const PREMIERE_SOIR: Self = Self {
        premiere: true,
        deuxieme: false,
        troisieme: false,
        nocturne: true,
    };

    /// Nombre de voix mélodiques actives.
    pub fn compte(self) -> usize {
        self.premiere as usize + self.deuxieme as usize + self.troisieme as usize
    }
}

/// Rôle d'un échantillon dans la banque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Bourdon harmonique (vague finie, ou boucle pour l'ancienne variante).
    Bourdon,
    /// Note d'une voix mélodique.
    Voix(Voix),
    /// Texture ponctuelle propre à l'univers.
    Texture,
}

/// Métadonnées d'un échantillon de la banque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfoSon {
    pub role: Role,
    /// Vrai uniquement pour un bourdon lu en boucle continue.
    pub boucle: bool,
    /// Degré principal dans la gamme pentatonique.
    pub degre: i32,
    /// Fréquence fondamentale synthétisée (Hz).
    pub freq_hz: f32,
    /// Durée effective (secondes).
    pub duree: f32,
}

/// Banque de sons synthétisés pour une ambiance (au plus 30 s au total).
#[derive(Clone, Debug)]
pub struct Banque {
    pub univers: Univers,
    /// Vrai si la version du soir est effectivement active pour cet univers.
    pub soir: bool,
    pub base_hz: f32,
    pub variante: Variante,
    /// Degré minimal de la 1re voix dans la pentatonique de l'univers.
    pub degre_voix1_min: i32,
    /// La musique de base de cette banque, ou rien pour l'ambiance propre de l'univers.
    pub base: Option<Base>,
    /// L'habillage de la musique de base (toujours `Nue` pour une ambiance d'univers).
    pub grandeur: Grandeur,
    pub echantillons: Vec<Vec<f32>>,
    pub infos: Vec<InfoSon>,
}

impl Banque {
    /// Synthétise la banque en vagues de `univers`, en version jour ou soir.
    ///
    /// Les univers sans version nocturne dédiée renvoient leur version de jour. D'un bloc : le jeu, lui, la
    /// fabrique un son par image avec [`FabriqueUnivers`] (c'est la même banque, au bit près).
    pub fn pour(univers: Univers, soir: bool) -> Self {
        FabriqueUnivers::nouvelle(univers, soir).banque()
    }

    /// Banque du Pré de jour (La 220 Hz) dans la variante demandée.
    pub fn pre(variante: Variante) -> Self {
        Self::construire(BASE_PRE, variante)
    }

    /// Synthétise la banque de type Pré accordée sur `base_hz`.
    pub fn construire(base_hz: f32, variante: Variante) -> Self {
        FabriqueUnivers::pre(base_hz, variante).banque()
    }

    /// Synthétise la musique de base `base`, accordée sur la gamme des poses de `univers`, dans l'habillage du
    /// jeu (`GRANDEUR_CHOISIE`).
    pub fn de_base(base: Base, univers: Univers) -> Self {
        Self::de_base_avec(base, univers, GRANDEUR_CHOISIE)
    }

    /// Synthétise la musique de base `base` accordée sur `univers`, dans l'habillage `grandeur`, d'un bloc.
    /// Le jeu, lui, la fabrique un son par image avec [`FabriqueBase`] : c'est la même banque, au bit près.
    pub fn de_base_avec(base: Base, univers: Univers, grandeur: Grandeur) -> Self {
        FabriqueBase::nouvelle(base, univers, grandeur).banque()
    }

    /// Durée cumulée de tous les sons de la banque (secondes).
    pub fn duree_totale(&self) -> f32 {
        self.echantillons.iter().map(|e| e.len() as f32 / FREQ_ECH as f32).sum()
    }

    /// Mémoire estimée en natif (44,1 kHz stéréo f32, en octets).
    pub fn memoire_natif_octets(&self) -> usize {
        (self.duree_totale() as f64 * 44_100.0 * 2.0 * 4.0).round() as usize
    }

    /// Mémoire estimée sur le web (48 kHz mono f32, en octets).
    pub fn memoire_web_octets(&self) -> usize {
        (self.duree_totale() as f64 * 48_000.0 * 4.0).round() as usize
    }

    /// Degré maximal de la 1re voix de cette banque.
    pub fn degre_voix1_max(&self) -> i32 {
        self.degre_voix1_min + NB_NOTES_VOIX1 as i32 - 1
    }

    /// Indice dans la banque d'une note de la 1re voix.
    pub fn indice_voix1(&self, degre: i32) -> usize {
        let d = degre.clamp(self.degre_voix1_min, self.degre_voix1_max());
        INDICE_VOIX1_DEBUT + (d - self.degre_voix1_min) as usize
    }
}

/// La fabrique d'une musique de base : ses sons un à un, dans l'ordre de la banque (les deux nappes, les notes de
/// la voix, les textures).
///
/// L'habillage rend la synthèse d'une banque assez longue pour figer l'image (jusqu'à 0,2 s en wasm). Le jeu
/// fabrique donc un son par image (`sfx::ambient_bank`) : l'image ne porte plus que le son le plus long.
pub struct FabriqueBase {
    base: Base,
    univers: Univers,
    grandeur: Grandeur,
    h: Option<Habillage>,
    base_hz: f32,
    deg_min: i32,
    /// Le degré du bourdon de l'accord I (celui de vi est un degré plus bas).
    d_i: i32,
    echantillons: Vec<Vec<f32>>,
    infos: Vec<InfoSon>,
}

impl FabriqueBase {
    /// Le nombre de sons d'une musique de base.
    pub const NB_SONS: usize = INDICE_TEXTURE_DEBUT + NB_TEXTURES;

    /// Prépare la musique de base `base` accordée sur `univers`, dans l'habillage `grandeur`. Rien n'est
    /// encore synthétisé.
    pub fn nouvelle(base: Base, univers: Univers, grandeur: Grandeur) -> Self {
        let base_hz = univers.base_hz();
        Self {
            base,
            univers,
            grandeur,
            h: habillage(base, grandeur),
            base_hz,
            deg_min: base.degre_voix_min(base_hz),
            d_i: degre_bourdon_base(base_hz),
            echantillons: Vec::with_capacity(Self::NB_SONS),
            infos: Vec::with_capacity(Self::NB_SONS),
        }
    }

    /// Le nombre de sons déjà fabriqués.
    pub fn faits(&self) -> usize {
        self.echantillons.len()
    }

    /// Fabrique le son suivant. Renvoie faux s'il n'en restait plus.
    pub fn suivant(&mut self) -> bool {
        let i = self.echantillons.len();
        if i >= Self::NB_SONS {
            return false;
        }
        let (base, base_hz, d_i, h) = (self.base, self.base_hz, self.d_i, self.h.as_ref());
        let (ech, role, degre, hz) = if i < INDICE_VOIX1_DEBUT {
            // Le bourdon : deux vagues (accords I et vi), comme les ambiances d'univers, chacune avec sa tierce
            // (majeure sur I, mineure sur vi : toutes deux dans la gamme).
            let (d, tierce, secs, att, ext) =
                if i == INDICE_BOURDON_I { (d_i, d_i + 2, 7.2, 2.0, 3.0) } else { (d_i - 1, d_i, 7.8, 2.1, 3.1) };
            let (fond, tierce) = (degre_hz(base_hz, d), degre_hz(base_hz, tierce));
            let sec = synthetiser_nappe_base(base, fond, fond * 1.5, tierce, secs, att, ext);
            let ech = match h {
                None => sec,
                Some(h) => {
                    // La doublure à l'octave : la même nappe, une octave plus haut.
                    let haut = synthetiser_nappe_base(base, 2.0 * fond, 3.0 * fond, 2.0 * tierce, secs, att, ext);
                    habiller_nappe(sec, haut, h)
                }
            };
            (ech, Role::Bourdon, d, fond)
        } else if i < INDICE_TEXTURE_DEBUT {
            // La voix : 8 notes pentatoniques.
            let d = self.deg_min + (i - INDICE_VOIX1_DEBUT) as i32;
            let hz = degre_hz(base_hz, d);
            let ech = match base {
                Base::Piano => synthetiser_piano_feutre(hz, 1.45),
                Base::Harpe => synthetiser_harpe(&[(hz, 0.0)], 1.45),
                Base::Electrique => synthetiser_piano_electrique(hz, 1.45, 1.0),
            };
            let ech = match h {
                None => ech,
                Some(h) => habiller_note(ech, hz, h, h.queue_note),
            };
            (ech, Role::Voix(Voix::Premiere), d, hz)
        } else {
            // Les textures, rares et aiguës : la même famille de sons, au-dessus de la voix.
            let k = (i - INDICE_TEXTURE_DEBUT) as i32;
            let d = self.deg_min + NB_NOTES_VOIX1 as i32 + 1 + 2 * k;
            let hz = limiter_aigu(degre_hz(base_hz, d));
            let ech = match base {
                Base::Piano => synthetiser_piano_feutre(hz, 0.9),
                Base::Harpe => {
                    // Un arpège roulé de trois notes, de la plus grave à la plus aiguë.
                    let notes = [0, 1, 2].map(|j| (limiter_aigu(degre_hz(base_hz, d - 2 + j)), 0.085 * j as f32));
                    synthetiser_harpe(&notes, 0.9)
                }
                Base::Electrique => synthetiser_piano_electrique(hz, 0.9, 2.2),
            };
            let f0 = if base == Base::Harpe { limiter_aigu(degre_hz(base_hz, d - 2)) } else { hz };
            let ech = match h {
                None => ech,
                Some(h) => habiller_note(ech, f0, h, h.queue_texture),
            };
            (ech, Role::Texture, d, f0)
        };
        pousser_son(&mut self.echantillons, &mut self.infos, ech, role, false, degre, hz);
        true
    }

    /// La banque, une fois tous ses sons fabriqués (ceux qui manquent le sont ici, d'un bloc).
    pub fn banque(mut self) -> Banque {
        while self.suivant() {}
        Banque {
            univers: self.univers,
            soir: false,
            base_hz: self.base_hz,
            variante: Variante::Vagues,
            degre_voix1_min: self.deg_min,
            base: Some(self.base),
            grandeur: self.grandeur,
            echantillons: self.echantillons,
            infos: self.infos,
        }
    }
}

/// Ajoute un échantillon et ses métadonnées dans les vecteurs d'une banque.
fn pousser_son(
    echantillons: &mut Vec<Vec<f32>>,
    infos: &mut Vec<InfoSon>,
    ech: Vec<f32>,
    role: Role,
    boucle: bool,
    degre: i32,
    freq_hz: f32,
) {
    let ech = match role {
        Role::Voix(_) => pour_petit_haut_parleur(ech, freq_hz, &CORPS_VOIX, NIVEAU_VOIX),
        Role::Bourdon if !boucle => pour_petit_haut_parleur(ech, freq_hz, &CORPS_BOURDON, NIVEAU_BOURDON),
        _ => ech,
    };
    let duree = ech.len() as f32 / FREQ_ECH as f32;
    echantillons.push(ech);
    infos.push(InfoSon { role, boucle, degre, freq_hz, duree });
}

// ---------------------------------------------------------------------------------------------------
// Les petits haut-parleurs
// ---------------------------------------------------------------------------------------------------

/// Ce qu'un haut-parleur de téléphone rend d'un son (modèle grossier : deux passe-haut simples à 500 Hz). C'est
/// aussi le filtre de l'outil de mesure.
pub fn par_un_telephone(ech: &[f32]) -> Vec<f32> {
    let a = (-TAU * 500.0 / FREQ_ECH as f32).exp();
    let mut v = ech.to_vec();
    for _ in 0..2 {
        let (mut px, mut py) = (0.0f32, 0.0f32);
        for s in v.iter_mut() {
            let y = a * (py + *s - px);
            px = *s;
            py = y;
            *s = y;
        }
    }
    v
}

/// Le niveau d'un son (dB) : ses 50 ms les plus fortes.
pub fn niveau_fort(ech: &[f32]) -> f32 {
    let w = n_ech(0.05);
    let rms = |v: &[f32]| (v.iter().map(|s| s * s).sum::<f32>() / w as f32).sqrt();
    let m = if ech.len() < w { rms(ech) } else { (0..=ech.len() - w).step_by(w / 4).fold(0.0f32, |m, i| m.max(rms(&ech[i..i + w]))) };
    20.0 * m.max(1e-9).log10()
}

/// Le niveau d'un son entendu d'un téléphone (dB).
pub fn niveau_telephone(ech: &[f32]) -> f32 {
    niveau_fort(&par_un_telephone(ech))
}

/// Le niveau entendu d'un téléphone, à chaque échantillon (dB) : l'énergie lissée sur 125 ms. L'oreille entend moins
/// fort un son très court : la croix (95 ms) perd 5 dB sur [`niveau_telephone`], une note de musique 2 environ.
pub fn courbe_entendue(ech: &[f32]) -> Vec<f32> {
    let a = 1.0 - (-1.0 / (0.125 * FREQ_ECH as f32)).exp();
    let mut e = 0.0f32;
    par_un_telephone(ech)
        .into_iter()
        .map(|s| {
            e += a * (s * s - e);
            10.0 * e.max(1e-12).log10()
        })
        .collect()
}

/// Le niveau entendu d'un son seul : le plus fort de sa [`courbe_entendue`].
pub fn niveau_entendu(ech: &[f32]) -> f32 {
    courbe_entendue(ech).into_iter().fold(-120.0, f32::max)
}

/// Les harmoniques qu'un son reçoit pour qu'un petit haut-parleur le rende.
struct Corps {
    /// `(rang, part)` : les octaves d'abord, les quintes à peine (elles changeraient la note entendue).
    rangs: &'static [(f32, f32)],
    /// La force de l'ensemble, pour une note d'amplitude 1.
    force: f32,
    /// Ce qui reste du son d'origine sous `plein_hz` : (part la plus basse, fréquence où il reste entier). Son grave
    /// ne sort pas du téléphone, et au casque il gronderait.
    grave: (f32, f32),
}

const CORPS_VOIX: Corps = Corps { rangs: &[(2.0, 1.0), (3.0, 0.30), (4.0, 1.0), (6.0, 0.25), (8.0, 0.7)], force: 1.5, grave: (0.38, 560.0) };
const CORPS_BOURDON: Corps = Corps { rangs: &[(2.0, 0.6), (3.0, 0.4), (4.0, 1.0), (6.0, 0.6), (8.0, 0.4)], force: 1.0, grave: (0.22, 500.0) };

/// Donne à un son ce qu'un petit haut-parleur sait rendre, puis le met à `niveau` ([`niveau_telephone`]).
///
/// Le grave d'une harpe (de 140 à 370 Hz au Pré) ne sort presque pas d'un téléphone. Monter le volume ne ferait que
/// l'alourdir au casque. On ajoute donc à la note ses propres harmoniques entre 500 et 1 000 Hz, comme la caisse
/// d'un instrument : la note reste la même (l'oreille retrouve le fondamental), et presque rien ne s'ajoute au-dessus de
/// 1,5 kHz, où le son deviendrait dur. Elles suivent l'enveloppe du son et s'éteignent un peu plus vite que lui.
fn pour_petit_haut_parleur(mut ech: Vec<f32>, hz: f32, corps: &Corps, niveau: f32) -> Vec<f32> {
    let fe = FREQ_ECH as f32;
    // Le centre de la caisse monte avec la note : la mélodie garde son dessin.
    let centre = (560.0 * (hz / 139.0).max(0.1).sqrt()).clamp(520.0, 950.0);
    let sinus: Vec<(f64, f64)> = corps
        .rangs
        .iter()
        .filter(|&&(n, _)| n * hz < fe * 0.45)
        .map(|&(n, part)| {
            let ecart = (n * hz / centre).log2() / 0.65;
            ((n * hz) as f64, (corps.force * part * (-ecart * ecart).exp()) as f64)
        })
        .collect();
    let couche = somme_de_sinus(&sinus, ech.len());
    let (lissage, fin) = (1.0 - (-1.0 / (0.015 * fe)).exp(), n_ech(0.06).min(ech.len().max(1)));
    let (garde, len) = ((hz / corps.grave.1).clamp(corps.grave.0, 1.0), ech.len());
    let mut puissance = 0.0f32;
    for (i, (v, c)) in ech.iter_mut().zip(&couche).enumerate() {
        puissance += (*v * *v - puissance) * lissage;
        let bord = ((len - 1 - i) as f32 / fin as f32).min(1.0);
        let env = (2.0 * puissance).sqrt() * (-0.6 * i as f32 / fe).exp() * bord;
        *v = garde * *v + env * c;
    }
    let gain = 10.0f32.powf((niveau - niveau_telephone(&ech)) / 20.0);
    if gain.is_finite() {
        for v in ech.iter_mut() {
            *v *= gain;
        }
    }
    ech
}

/// Descend par octaves si une fréquence aiguë dépasse 4 200 Hz.
fn limiter_aigu(mut hz: f32) -> f32 {
    while hz > 4200.0 {
        hz *= 0.5;
    }
    hz
}

// ---------------------------------------------------------------------------------------------------
// Construction des banques d'univers (toutes en vagues, <= 30 s)
// ---------------------------------------------------------------------------------------------------

/// Quelle ambiance d'univers une [`FabriqueUnivers`] fabrique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ambiance {
    /// Le Pré de jour (ou toute banque de type Pré), dans sa variante de bourdon.
    Pre(Variante),
    PreSoir,
    Atelier,
    Flotte,
    Jardin,
}

/// Un son de banque et ses métadonnées : l'échantillon, son rôle, s'il boucle, son degré et sa fréquence.
type SonBanque = (Vec<f32>, Role, bool, i32, f32);

/// La fabrique d'une ambiance d'univers : ses sons un à un, dans l'ordre de la banque (les deux bourdons, les
/// notes de la 1re voix, les textures).
///
/// Une banque d'univers prend jusqu'à 0,12 s à synthétiser en wasm (la Flotte). Le jeu la fabrique donc un son par
/// image (`sfx::ambient_bank`), comme la musique de base ([`FabriqueBase`]).
pub struct FabriqueUnivers {
    ambiance: Ambiance,
    univers: Univers,
    soir: bool,
    base_hz: f32,
    deg_min: i32,
    echantillons: Vec<Vec<f32>>,
    infos: Vec<InfoSon>,
}

impl FabriqueUnivers {
    /// Le nombre de sons d'une ambiance d'univers.
    pub const NB_SONS: usize = INDICE_TEXTURE_DEBUT + NB_TEXTURES;

    /// Prépare l'ambiance de `univers`, en version jour ou soir (les univers sans version nocturne dédiée
    /// prennent leur version de jour). Rien n'est encore synthétisé.
    pub fn nouvelle(univers: Univers, soir: bool) -> Self {
        let soir_eff = soir && univers.a_version_soir();
        let (ambiance, base_hz, deg_min) = match (univers, soir_eff) {
            (Univers::Pre, false) => (Ambiance::Pre(Variante::Vagues), BASE_PRE, DEGRE_VOIX1_MIN),
            (Univers::Pre, true) => (Ambiance::PreSoir, BASE_PRE, -2),
            // Mi3 (165 Hz) à La4 (440 Hz), sous Do5 (523,25 Hz).
            (Univers::Atelier, _) => (Ambiance::Atelier, BASE_ATELIER, -8),
            // Mi3 (165 Hz) à La4 (440 Hz), couleur mineure de La.
            (Univers::Flotte, _) => (Ambiance::Flotte, BASE_FLOTTE, -8),
            // 168,75 Hz à 450 Hz.
            (Univers::Jardin, _) => (Ambiance::Jardin, BASE_JARDIN, -2),
        };
        Self::avec(ambiance, univers, soir_eff, base_hz, deg_min)
    }

    /// Prépare une banque de type Pré accordée sur `base_hz`, dans la variante de bourdon `variante`.
    pub fn pre(base_hz: f32, variante: Variante) -> Self {
        Self::avec(Ambiance::Pre(variante), Univers::Pre, false, base_hz, DEGRE_VOIX1_MIN)
    }

    fn avec(ambiance: Ambiance, univers: Univers, soir: bool, base_hz: f32, deg_min: i32) -> Self {
        Self {
            ambiance,
            univers,
            soir,
            base_hz,
            deg_min,
            echantillons: Vec::with_capacity(Self::NB_SONS),
            infos: Vec::with_capacity(Self::NB_SONS),
        }
    }

    /// Le nombre de sons déjà fabriqués.
    pub fn faits(&self) -> usize {
        self.echantillons.len()
    }

    /// Fabrique le son suivant. Renvoie faux s'il n'en restait plus.
    pub fn suivant(&mut self) -> bool {
        let i = self.echantillons.len();
        if i >= Self::NB_SONS {
            return false;
        }
        let (base_hz, deg_min) = (self.base_hz, self.deg_min);
        let (ech, role, boucle, degre, hz) = match self.ambiance {
            Ambiance::Pre(variante) => son_pre(base_hz, variante, i),
            Ambiance::PreSoir => son_pre_soir(base_hz, deg_min, i),
            Ambiance::Atelier => son_atelier(base_hz, deg_min, i),
            Ambiance::Flotte => son_flotte(base_hz, deg_min, i),
            Ambiance::Jardin => son_jardin(base_hz, deg_min, i),
        };
        pousser_son(&mut self.echantillons, &mut self.infos, ech, role, boucle, degre, hz);
        true
    }

    /// La banque, une fois tous ses sons fabriqués (ceux qui manquent le sont ici, d'un bloc).
    pub fn banque(mut self) -> Banque {
        while self.suivant() {}
        let variante = match self.ambiance {
            Ambiance::Pre(variante) => variante,
            _ => Variante::Vagues,
        };
        Banque {
            univers: self.univers,
            soir: self.soir,
            base_hz: self.base_hz,
            variante,
            degre_voix1_min: self.deg_min,
            base: None,
            grandeur: Grandeur::Nue,
            echantillons: self.echantillons,
            infos: self.infos,
        }
    }
}

/// Un son de la 1re voix (le `i`-ième de la banque) : la note de degré `deg_min + (i - INDICE_VOIX1_DEBUT)`.
fn degre_voix(deg_min: i32, i: usize) -> i32 {
    deg_min + (i - INDICE_VOIX1_DEBUT) as i32
}

// ---------------------------------------------------------------------------------------------------
// Les sons des banques d'univers (toutes en vagues, <= 30 s), un par un
// ---------------------------------------------------------------------------------------------------

/// Le Pré de jour, son `i` : bourdons I et vi, ocarina doux, trois oiseaux lointains.
fn son_pre(base_hz: f32, variante: Variante, i: usize) -> SonBanque {
    if i < INDICE_VOIX1_DEBUT {
        // Accords du bourdon : I (degré -5) et vi (degré -6).
        let (d, graine) = if i == INDICE_BOURDON_I { (-5, 101) } else { (-6, 202) };
        let fond = degre_hz(base_hz, d);
        let quinte = fond * 1.5;
        match variante {
            Variante::Boucle => {
                let (b, f) = synthetiser_bourdon_boucle(fond, quinte, 4.0, graine);
                (b, Role::Bourdon, true, d, f)
            }
            Variante::Vagues => {
                let (secs, att, ext) = if i == INDICE_BOURDON_I { (7.2, 2.0, 3.0) } else { (7.8, 2.1, 3.1) };
                (synthetiser_bourdon_vague(fond, quinte, secs, att, ext, graine), Role::Bourdon, false, d, fond)
            }
        }
    } else if i < INDICE_TEXTURE_DEBUT {
        // 1re voix du Pré : ocarina doux, 8 notes pentatoniques (degrés 2 à 9).
        let d = degre_voix(DEGRE_VOIX1_MIN, i);
        let hz = degre_hz(base_hz, d);
        let ech = synthetiser_ocarina(hz, 1.40, 300 + (d - DEGRE_VOIX1_MIN) as u32);
        (ech, Role::Voix(Voix::Premiere), false, d, hz)
    } else {
        // Texture : trois oiseaux lointains, accordés sur des degrés aigus.
        let k = i - INDICE_TEXTURE_DEBUT;
        let (d0, d1) = [(16, 18), (17, 19), (19, 17)][k];
        let f0 = limiter_aigu(degre_hz(base_hz, d0));
        let f1 = limiter_aigu(degre_hz(base_hz, d1));
        (synthetiser_oiseau(f0, f1, 700 + k as u32), Role::Texture, false, d0, f0)
    }
}

/// Le Pré — version du soir (« la nuit dans le pré »), son `i` : plus grave, grillons et chouette.
fn son_pre_soir(base_hz: f32, deg_min: i32, i: usize) -> SonBanque {
    if i < INDICE_VOIX1_DEBUT {
        // Bourdons nocturnes plus feutrés : I (110 Hz) et vi (92,5 Hz).
        let (d, secs, att, ext, graine) =
            if i == INDICE_BOURDON_I { (-5, 7.2, 2.2, 3.2, 111) } else { (-6, 7.6, 2.3, 3.3, 212) };
        let fond = degre_hz(base_hz, d);
        (synthetiser_bourdon_nuit_pre(fond, fond * 1.5, secs, att, ext, graine), Role::Bourdon, false, d, fond)
    } else if i < INDICE_TEXTURE_DEBUT {
        // 1re voix nocturne : flûte basse douce (Mi3 à La4, plus grave que le jour).
        let d = degre_voix(deg_min, i);
        let hz = degre_hz(base_hz, d);
        let ech = synthetiser_flute_nuit(hz, 1.40, 320 + (d - deg_min) as u32);
        (ech, Role::Voix(Voix::Premiere), false, d, hz)
    } else {
        // Textures nocturnes : deux grillons doux et une chouette lointaine.
        match i - INDICE_TEXTURE_DEBUT {
            0 => {
                let f = limiter_aigu(degre_hz(base_hz, 20)); // La7 = 3 520 Hz
                (synthetiser_grillons(f, 29.0, 3, 0.52, 0.028, 710), Role::Texture, false, 20, f)
            }
            1 => {
                let f = limiter_aigu(degre_hz(base_hz, 21)); // Si7 = 3 951 Hz
                (synthetiser_grillons(f, 25.0, 2, 0.48, 0.024, 711), Role::Texture, false, 21, f)
            }
            _ => {
                let f_ch0 = degre_hz(base_hz, 5); // La4 = 440 Hz
                let f_ch1 = degre_hz(base_hz, 4); // Fa♯4 = 370 Hz
                (synthetiser_chouette(f_ch0, f_ch1, 712), Role::Texture, false, 5, f_ch0)
            }
        }
    }
}

/// L'Atelier, son `i` : orgue de bois et de verre, cristallin, sous les poses marimba.
fn son_atelier(base_hz: f32, deg_min: i32, i: usize) -> SonBanque {
    if i < INDICE_VOIX1_DEBUT {
        // Bourdons d'orgue de verre : I (Do3 + Sol3) et vi (La2 + Mi3).
        let (d, secs, att, ext) = if i == INDICE_BOURDON_I { (-10, 7.0, 2.0, 3.0) } else { (-11, 7.4, 2.1, 3.1) };
        let fond = degre_hz(base_hz, d);
        (synthetiser_bourdon_atelier(fond, fond * 1.5, secs, att, ext), Role::Bourdon, false, d, fond)
    } else if i < INDICE_TEXTURE_DEBUT {
        // 1re voix : orgue doux boisé et cristallin, sans vibrato.
        let d = degre_voix(deg_min, i);
        let hz = degre_hz(base_hz, d);
        let ech = synthetiser_voix_atelier(hz, 1.35, 400 + (d - deg_min) as u32);
        (ech, Role::Voix(Voix::Premiere), false, d, hz)
    } else {
        // Textures : deux halos cristallins de verre et un trait de crayon discret.
        match i - INDICE_TEXTURE_DEBUT {
            0 | 1 => {
                // Do6 et Sol6, puis Mi6 et La6.
                let (da, db, duree) = if i == INDICE_TEXTURE_DEBUT { (5, 8, 0.72) } else { (7, 9, 0.76) };
                let fa = limiter_aigu(degre_hz(base_hz, da));
                let fb = limiter_aigu(degre_hz(base_hz, db));
                (synthetiser_cristal_atelier(fa, fb, duree), Role::Texture, false, da, fa)
            }
            _ => {
                let f_cr = limiter_aigu(degre_hz(base_hz, 3)); // Sol5
                (synthetiser_crayon_atelier(f_cr, 722), Role::Texture, false, 3, f_cr)
            }
        }
    }
}

/// Flotte, son `i` : science-fiction douce, nappes FM lentes, synthé planant, échos et bips lointains.
fn son_flotte(base_hz: f32, deg_min: i32, i: usize) -> SonBanque {
    if i < INDICE_VOIX1_DEBUT {
        // Nappes FM lentes : La mineur cosmique (La2 + Mi3 + Do4) et Sol suspendu (Sol2 + Ré3 + La3).
        let (d, d_coul, secs, att, ext) =
            if i == INDICE_BOURDON_I { (-11, -5, 7.6, 2.3, 3.3) } else { (-12, -6, 8.0, 2.4, 3.4) };
        let fond = degre_hz(base_hz, d); // La2 = 110 Hz, Sol2 = 98 Hz
        let coul = degre_hz(base_hz, d_coul); // Do4 = 261,6 Hz, La3 = 220 Hz
        (synthetiser_nappe_fm(fond, fond * 1.5, coul, secs, att, ext), Role::Bourdon, false, d, fond)
    } else if i < INDICE_TEXTURE_DEBUT {
        // 1re voix : synthé FM spatial avec échos intégrés.
        let d = degre_voix(deg_min, i);
        let hz = degre_hz(base_hz, d);
        (synthetiser_voix_flotte(hz, 1.42), Role::Voix(Voix::Premiere), false, d, hz)
    } else {
        // Textures : trois bips et balises FM lointains avec échos spatiaux doux (Mi6 → La6, Sol6, Do7 → Sol6).
        let k = i - INDICE_TEXTURE_DEBUT;
        let (da, db) = [(7, 9), (8, 8), (10, 8)][k];
        let fa = limiter_aigu(degre_hz(base_hz, da));
        let fb = limiter_aigu(degre_hz(base_hz, db));
        (synthetiser_bip_spatial(fa, fb, k as u8), Role::Texture, false, da, fa)
    }
}

/// Jardin, son `i` : jardin zen très aéré en 225 Hz — eau, bols chantants et flûte de bambou.
fn son_jardin(base_hz: f32, deg_min: i32, i: usize) -> SonBanque {
    if i < INDICE_VOIX1_DEBUT {
        // Bourdons d'eau courante et résonance grave : I (112,5 Hz) et vi (94,6 Hz).
        let (d, secs, att, ext, graine) =
            if i == INDICE_BOURDON_I { (-5, 7.4, 2.2, 3.2, 131) } else { (-6, 7.8, 2.3, 3.3, 232) };
        let fond = degre_hz(base_hz, d);
        (synthetiser_bourdon_jardin(fond, fond * 1.5, secs, att, ext, graine), Role::Bourdon, false, d, fond)
    } else if i < INDICE_TEXTURE_DEBUT {
        // 1re voix : bols chantants résonants à attaque lente.
        let d = degre_voix(deg_min, i);
        let hz = degre_hz(base_hz, d);
        (synthetiser_bol_zen(hz, 1.40), Role::Voix(Voix::Premiere), false, d, hz)
    } else {
        // Textures : gouttes d'eau et deux souffles de flûte de bambou.
        match i - INDICE_TEXTURE_DEBUT {
            0 => {
                let f_g0 = limiter_aigu(degre_hz(base_hz, 10)); // 900 Hz
                let f_g1 = limiter_aigu(degre_hz(base_hz, 12)); // 1 134 Hz
                (synthetiser_gouttes_eau(f_g0, f_g1), Role::Texture, false, 10, f_g0)
            }
            1 => {
                let f_b0 = degre_hz(base_hz, 8); // 674,2 Hz (quinte)
                (synthetiser_bambou(f_b0, 0.72, 731), Role::Texture, false, 8, f_b0)
            }
            _ => {
                let f_b1 = degre_hz(base_hz, 5); // 450 Hz (tonique)
                (synthetiser_bambou(f_b1, 0.68, 732), Role::Texture, false, 5, f_b1)
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Outils de synthèse (22 050 Hz, mono, f32)
// ---------------------------------------------------------------------------------------------------

/// Enveloppe de vague : attaque et extinction en cosinus doux, dérivée nulle aux bords.
fn env_vague(t: f32, attaque: f32, extinction: f32, duree: f32) -> f32 {
    if t <= 0.0 || t >= duree {
        0.0
    } else if t < attaque {
        let u = t / attaque;
        0.5 - 0.5 * (PI * u).cos()
    } else if t > duree - extinction {
        let u = (duree - t) / extinction;
        0.5 - 0.5 * (PI * u).cos()
    } else {
        1.0
    }
}

/// Bruit filtré en passe-bande doux entre `bas_hz` et `haut_hz`.
fn bruit_passe_bande(len: usize, bas_hz: f32, haut_hz: f32, graine: u32) -> Vec<f32> {
    let mut r = Hasard::new(graine);
    let a_hi = 1.0 - (-TAU * haut_hz / FREQ_ECH as f32).exp();
    let a_lo = 1.0 - (-TAU * bas_hz / FREQ_ECH as f32).exp();
    let (mut lp1, mut lp2, mut lp_lo) = (0.0f32, 0.0f32, 0.0f32);
    // Chauffe le filtre pour éviter un transitoire initial.
    for _ in 0..n_ech(0.25) {
        let x = r.signe();
        lp1 += (x - lp1) * a_hi;
        lp2 += (lp1 - lp2) * a_hi;
        lp_lo += (lp2 - lp_lo) * a_lo;
    }
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        let x = r.signe();
        lp1 += (x - lp1) * a_hi;
        lp2 += (lp1 - lp2) * a_hi;
        lp_lo += (lp2 - lp_lo) * a_lo;
        out.push(lp2 - lp_lo);
    }
    out
}

/// Souffle de brise du Pré (130 à 480 Hz).
fn bruit_brise(len: usize, graine: u32) -> Vec<f32> {
    bruit_passe_bande(len, 130.0, 480.0, graine)
}

/// Filtre passe-bande résonant (second ordre, gain unitaire à `fc`).
fn filtrer_passe_bande_q(entree: &[f32], fc: f32, q: f32) -> Vec<f32> {
    let fc_cl = fc.clamp(40.0, FREQ_ECH as f32 * 0.42);
    let w0 = TAU * fc_cl / FREQ_ECH as f32;
    let al = w0.sin() / (2.0 * q.max(0.5));
    let a0 = 1.0 + al;
    let b0 = al / a0;
    let b2 = -al / a0;
    let a1 = (-2.0 * w0.cos()) / a0;
    let a2 = (1.0 - al) / a0;
    let (mut x1, mut x2, mut y1, mut y2) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut out = Vec::with_capacity(entree.len());
    for &x in entree {
        let y = b0 * x + b2 * x2 - a1 * y1 - a2 * y2;
        x2 = x1;
        x1 = x;
        y2 = y1;
        y1 = y;
        out.push(y);
    }
    out
}

/// Supprime la composante continue sans déplacer les bords nuls.
fn centrer_avec_enveloppe(ech: &mut [f32], env: &[f32]) {
    let somme: f64 = ech.iter().map(|&v| v as f64).sum();
    let somme_env: f64 = env.iter().map(|&e| e as f64).sum();
    if somme_env > 1e-6 {
        let corr = (somme / somme_env) as f32;
        for (v, &e) in ech.iter_mut().zip(env.iter()) {
            *v -= corr * e;
        }
    }
}

/// Fondu en cosinus doux sur les dernières `fondu_secs` secondes.
fn fondu_fin_cosinus(t: f32, duree: f32, fondu_secs: f32) -> f32 {
    if t > duree - fondu_secs {
        let u = ((duree - t) / fondu_secs).clamp(0.0, 1.0);
        0.5 - 0.5 * (PI * u).cos()
    } else {
        1.0
    }
}

// ---------------------------------------------------------------------------------------------------
// Synthèse : les musiques de base
// ---------------------------------------------------------------------------------------------------

/// Ramène la crête d'un son à `crete`.
fn normaliser_crete(ech: &mut [f32], crete: f32) {
    let m = ech.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if m > 1e-9 {
        for v in ech.iter_mut() {
            *v *= crete / m;
        }
    }
}

/// La somme de sinus `(Hz, amplitude)` partant de la phase nulle, sur `len` échantillons. Chaque sinus est un
/// phaseur tourné d'un pas fixe à chaque échantillon (quatre multiplications au lieu d'un sinus), recalé tous
/// les 4 096 échantillons : l'écart avec `sin` reste sous 1e-9.
fn somme_de_sinus(composantes: &[(f64, f64)], len: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; len];
    for &(hz, a) in composantes {
        let w = TAU64 * hz / FREQ_ECH as f64;
        let (pas_s, pas_c) = w.sin_cos();
        let (mut s, mut c) = (0.0f64, 1.0f64);
        for (i, o) in out.iter_mut().enumerate() {
            if i % 4096 == 0 {
                (s, c) = (w * i as f64).sin_cos();
            }
            *o += (a * s) as f32;
            (s, c) = (s * pas_c + c * pas_s, c * pas_c - s * pas_s);
        }
    }
    out
}

/// La nappe d'une musique de base : tonique et quinte, sans bruit ni battue, en vague.
/// Piano : cordes douces (partiels en 1/n², deux voix à peine désaccordées), avec la tierce à la dixième (la
/// nappe du Pré n'a que la quinte). Harpe : son creux de flûte grave
/// (partiels impairs), sans souffle (le souffle est celui du Pré). Piano électrique : orgue doux (tonique,
/// octave, quinte).
fn synthetiser_nappe_base(
    base: Base,
    fond: f32,
    quinte: f32,
    tierce: f32,
    secs: f32,
    attaque: f32,
    extinction: f32,
) -> Vec<f32> {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let (f, q, tz) = (fond as f64, quinte as f64, 2.0 * tierce as f64);
    // Les sinus de la nappe `(Hz, amplitude)`.
    let composantes: Vec<(f64, f64)> = match base {
        Base::Piano => (1..=6)
            .flat_map(|n| {
                let (a, nf) = (1.0 / (n * n) as f64, n as f64);
                [
                    (nf * f, 0.5 * a),
                    (nf * (f + 0.09), 0.5 * a),
                    (nf * q, 0.275 * a),
                    (nf * (q - 0.07), 0.275 * a),
                    (nf * tz, 0.35 * a),
                ]
            })
            .collect(),
        Base::Harpe => vec![(f, 0.6), (3.0 * f, 0.14), (5.0 * f, 0.04), (q, 0.30), (3.0 * q, 0.06)],
        Base::Electrique => vec![(f, 0.55), (f + 0.31, 0.12), (2.0 * f, 0.22), (q, 0.28), (2.0 * q, 0.06)],
    };
    let mut out = somme_de_sinus(&composantes, len);
    let mut env_buf = Vec::with_capacity(len);
    for (i, v) in out.iter_mut().enumerate() {
        let env = env_vague(i as f32 / FREQ_ECH as f32, attaque, extinction, duree_reelle);
        env_buf.push(env);
        *v *= env;
    }
    centrer_avec_enveloppe(&mut out, &env_buf);
    normaliser_crete(&mut out, 0.10);
    out
}

/// Une note de piano feutré : attaque adoucie de 60 ms (une voix d'ambiance ne doit jamais sonner comme une
/// pose), partiels légèrement étirés qui s'éteignent d'autant plus vite qu'ils sont aigus.
fn synthetiser_piano_feutre(hz: f32, duree: f32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let partiels: Vec<(f64, f32, f32)> = (1..=7)
        .map(|n| {
            let nf = n as f32;
            let f = nf * hz * (1.0 + 0.0003 * nf * nf).sqrt();
            (f as f64, (-0.55 * (nf - 1.0)).exp() / nf.sqrt(), 1.3 + 0.9 * nf)
        })
        .filter(|&(f, _, _)| f < FREQ_ECH as f64 * 0.45)
        .collect();
    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let att = if t < 0.06 { 0.5 - 0.5 * (PI * t / 0.06).cos() } else { 1.0 };
        let env = att * fondu_fin_cosinus(t, duree_reelle, 0.12);
        env_buf.push(env);
        let mut s = 0.0f32;
        for &(f, a, r) in &partiels {
            s += a * (-r * t).exp() * (TAU64 * f * t as f64).sin() as f32;
        }
        out.push(s * env);
    }
    centrer_avec_enveloppe(&mut out, &env_buf);
    normaliser_crete(&mut out, 0.20);
    out
}

/// Une ou plusieurs notes de harpe `(Hz, départ en s)` : corde pincée au cinquième de sa longueur, attaque de
/// 15 ms, extinction des aigus plus rapide.
fn synthetiser_harpe(notes: &[(f32, f32)], duree: f32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut out = vec![0.0f32; len];
    let mut env_buf = vec![0.0f32; len];
    for &(hz, depart) in notes {
        let partiels: Vec<(f64, f32, f32)> = (1..=8)
            .map(|n| {
                let nf = n as f32;
                let a = (PI * nf * 0.2).sin().abs() / (nf * nf);
                ((nf * hz) as f64, a, 1.1 + 0.7 * nf)
            })
            .filter(|&(f, _, _)| f < FREQ_ECH as f64 * 0.45)
            .collect();
        for i in n_ech(depart)..len {
            let t_tot = i as f32 / FREQ_ECH as f32;
            let t = t_tot - depart;
            let att = if t < 0.015 { 0.5 - 0.5 * (PI * t / 0.015).cos() } else { 1.0 };
            let env = att * fondu_fin_cosinus(t_tot, duree_reelle, 0.12);
            env_buf[i] = env_buf[i].max(env);
            let mut s = 0.0f32;
            for &(f, a, r) in &partiels {
                s += a * (-r * t).exp() * (TAU64 * f * t as f64).sin() as f32;
            }
            out[i] += s * env;
        }
    }
    centrer_avec_enveloppe(&mut out, &env_buf);
    normaliser_crete(&mut out, 0.20);
    out
}

/// Une note de piano électrique : modulation de fréquence harmonique (rapport 1) dont l'indice retombe, plus
/// une petite lame à l'octave double ; attaque de 60 ms. `brillance` élève l'indice (les clochettes).
fn synthetiser_piano_electrique(hz: f32, duree: f32, brillance: f32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let w = TAU64 * hz as f64;
    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let att = if t < 0.06 { 0.5 - 0.5 * (PI * t / 0.06).cos() } else { 1.0 };
        let env = att * (-1.5 * t).exp() * fondu_fin_cosinus(t, duree_reelle, 0.12);
        env_buf.push(env);
        let indice = (0.35 + 1.1 * brillance * (-3.0 * t).exp()) as f64;
        let td = t as f64;
        let porteuse = (w * td + indice * (w * td).sin()).sin() as f32;
        let lame = (4.0 * w * td).sin() as f32 * 0.10 * brillance * (-6.0 * t).exp();
        out.push((porteuse + lame) * env);
    }
    centrer_avec_enveloppe(&mut out, &env_buf);
    normaliser_crete(&mut out, 0.20);
    out
}

// ---------------------------------------------------------------------------------------------------
// L'habillage des musiques de base (effets cuits, voir `ambiance_effets.rs`)
// ---------------------------------------------------------------------------------------------------

/// Les effets d'une musique de base dans un habillage donné.
#[derive(Clone, Copy, Debug)]
struct Habillage {
    /// La salle des notes et des textures.
    salle: effets::ParamsReverb,
    /// Niveau de la salle des notes.
    humide: f32,
    /// La queue gardée après chaque note et chaque texture (s) : c'est elle qui coûte en mémoire.
    queue_note: f32,
    queue_texture: f32,
    /// L'« air » : une doublure à l'octave et à la double octave envoyée dans la salle seulement (une
    /// réverbération qui scintille, sans changer la note entendue).
    air: f32,
    /// L'écho filtré `(retard s, réinjection, niveau)`, ou rien.
    echo: Option<(f32, f32, f32)>,
    /// Le trémolo de la note `(vitesse Hz, profondeur)`, ou rien.
    tremolo: Option<(f32, f32)>,
    /// Le chorus de la note `(retard ms, profondeur ms, vitesse Hz, mélange)`, ou rien.
    chorus_note: Option<(f32, f32, f32, f32)>,
    /// La salle de la nappe, son niveau, la doublure à l'octave et le chorus de la nappe.
    salle_nappe: effets::ParamsReverb,
    humide_nappe: f32,
    octave_nappe: f32,
    chorus_nappe: (f32, f32, f32, f32),
}

/// Fréquence du creux laissé dans la salle et la nappe pour les notes des poses (Hz) : le médium où elles
/// chantent (de 220 à 1 480 Hz au Pré).
const CREUX_POSES_HZ: f32 = 600.0;

/// L'habillage de `base` dans `grandeur`, ou rien pour la version nue.
///
/// Ce qui a servi (les techniques seulement, aucune musique copiée) : une salle longue avec un pré-délai de 20
/// à 30 ms (l'attaque reste nette), des aigus amortis vers 3,5 à 4,5 kHz, un passe-haut de 220 à 280 Hz à
/// l'entrée de la salle (150 Hz pour la harpe, qui joue grave : la queue ne bave pas dans le grave) ; un écho filtré comme une bande ; un chorus lent
/// (0,2 à 0,6 Hz, quelques ms) sur la nappe et le piano électrique ; un trémolo doux pour le piano électrique ;
/// une nappe doublée à l'octave ; un scintillement à l'octave dans la salle.
fn habillage(base: Base, grandeur: Grandeur) -> Option<Habillage> {
    use effets::ParamsReverb as P;
    let epique = match grandeur {
        Grandeur::Nue => return None,
        Grandeur::Retenue => false,
        Grandeur::Epique => true,
    };
    let mut h = match base {
        Base::Piano => Habillage {
            salle: P { rt60: 3.4, pre_delai: 0.025, amorti_hz: 4000.0, passe_haut_hz: 250.0 },
            humide: 1.6,
            queue_note: 1.8,
            queue_texture: 1.7,
            air: 0.25,
            echo: Some((0.75, 0.25, 0.18)),
            tremolo: None,
            chorus_note: None,
            salle_nappe: P { rt60: 4.5, pre_delai: 0.03, amorti_hz: 3500.0, passe_haut_hz: 160.0 },
            humide_nappe: 1.0,
            octave_nappe: 0.22,
            chorus_nappe: (18.0, 3.0, 0.25, 0.6),
        },
        Base::Harpe => Habillage {
            salle: P { rt60: 3.6, pre_delai: 0.030, amorti_hz: 3500.0, passe_haut_hz: 150.0 },
            humide: 1.8,
            queue_note: 1.8,
            queue_texture: 1.7,
            air: 0.30,
            echo: Some((0.42, 0.35, 0.22)),
            tremolo: None,
            chorus_note: None,
            salle_nappe: P { rt60: 4.5, pre_delai: 0.03, amorti_hz: 3500.0, passe_haut_hz: 160.0 },
            humide_nappe: 1.0,
            octave_nappe: 0.18,
            chorus_nappe: (20.0, 3.0, 0.2, 0.5),
        },
        Base::Electrique => Habillage {
            salle: P { rt60: 3.0, pre_delai: 0.020, amorti_hz: 4500.0, passe_haut_hz: 220.0 },
            humide: 1.3,
            queue_note: 1.8,
            queue_texture: 1.7,
            air: 0.10,
            echo: Some((0.55, 0.30, 0.16)),
            tremolo: Some((1.3, 0.18)),
            chorus_note: Some((16.0, 2.5, 0.35, 0.5)),
            salle_nappe: P { rt60: 4.0, pre_delai: 0.02, amorti_hz: 4000.0, passe_haut_hz: 160.0 },
            humide_nappe: 0.9,
            octave_nappe: 0.15,
            chorus_nappe: (22.0, 3.5, 0.6, 0.7),
        },
    };
    if !epique {
        // Retenue : une salle plus petite et plus basse, ni écho ni scintillement, une doublure discrète.
        h.salle.rt60 *= 0.6;
        h.salle_nappe.rt60 *= 0.6;
        h.humide *= 0.4;
        h.humide_nappe *= 0.5;
        h.queue_note = 0.95;
        h.queue_texture = 0.9;
        h.air = 0.0;
        h.echo = None;
        h.octave_nappe *= 0.5;
        h.chorus_nappe.3 *= 0.5;
    }
    Some(h)
}

/// Habille une note sèche (sa queue comprise) : trémolo et chorus éventuels, salle, écho, fondu de sortie.
fn habiller_note(sec: Vec<f32>, hz: f32, h: &Habillage, queue: f32) -> Vec<f32> {
    let n_sec = sec.len();
    let len = n_sec + n_ech(queue);
    let mut sec = sec;
    if let Some((v, p)) = h.tremolo {
        effets::tremolo(&mut sec, v, p);
    }
    if let Some((r, p, v, m)) = h.chorus_note {
        sec = effets::chorus(&sec, r, p, v, m);
        normaliser_crete(&mut sec, 0.20);
    }
    // L'envoi vers la salle : la note, et son « air » (l'octave et la double octave, qui naissent lentement).
    let crete = sec.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let mut envoi = sec.clone();
    if h.air > 0.0 {
        for (i, e) in envoi.iter_mut().enumerate() {
            let t = i as f32 / FREQ_ECH as f32;
            let env = (1.0 - (-t / 0.15).exp()) * (-t / 0.9).exp();
            let mut s = (TAU * 2.0 * hz * t).sin();
            if 4.0 * hz < FREQ_ECH as f32 * 0.45 {
                s += 0.4 * (TAU * 4.0 * hz * t).sin();
            }
            *e += h.air * crete * env * s;
        }
    }
    let mut humide = effets::reverberer(&envoi, &h.salle, len);
    // Le retour de la salle aussi passe par le passe-haut : une salle amortie dans l'aigu garde son grave le plus
    // longtemps, et la queue s'alourdirait en s'éteignant.
    effets::Biquad::passe_haut(h.salle.passe_haut_hz, 0.707).appliquer(&mut humide);
    effets::Biquad::cloche(CREUX_POSES_HZ, 0.7, -3.0).appliquer(&mut humide);
    let mut out = sec;
    out.resize(len, 0.0);
    for (o, w) in out.iter_mut().zip(&humide) {
        *o += h.humide * w;
    }
    if let Some((retard, reinj, niveau)) = h.echo {
        let e = effets::echo(&out[..n_sec], retard, reinj, 2800.0, 300.0, len);
        for (o, w) in out.iter_mut().zip(&e) {
            *o += niveau * w;
        }
    }
    effets::fondu_sortie(&mut out, (0.5 * queue).min(0.6));
    out
}

/// Habille une nappe : doublure à l'octave (adoucie), chorus lent, salle, creux pour les poses ; même crête
/// que la nappe nue.
fn habiller_nappe(sec: Vec<f32>, octave: Vec<f32>, h: &Habillage) -> Vec<f32> {
    let mut octave = octave;
    effets::Biquad::passe_bas(2500.0, 0.707).appliquer(&mut octave);
    let mut s: Vec<f32> = sec.iter().zip(&octave).map(|(a, b)| a + h.octave_nappe * b).collect();
    let (r, p, v, m) = h.chorus_nappe;
    s = effets::chorus(&s, r, p, v, m);
    let humide = effets::reverberer(&s, &h.salle_nappe, s.len());
    for (o, w) in s.iter_mut().zip(&humide) {
        *o += h.humide_nappe * w;
    }
    effets::Biquad::cloche(CREUX_POSES_HZ, 0.7, -2.0).appliquer(&mut s);
    effets::fondu_sortie(&mut s, 1.2);
    normaliser_crete(&mut s, 0.10);
    s
}

// ---------------------------------------------------------------------------------------------------
// Synthèse : Le Pré (jour et soir)
// ---------------------------------------------------------------------------------------------------

/// Bourdon bouclable (conservé pour l'ancienne variante `Boucle`).
fn synthetiser_bourdon_boucle(fond: f32, quinte: f32, secs: f32, graine: u32) -> (Vec<f32>, f32) {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let quant = |f: f32| (f * duree_reelle).round() / duree_reelle;
    let f_fond = quant(fond);
    let f_quinte = quant(quinte);
    let partiels = [
        (f_fond, 0.52f32),
        (f_quinte, 0.34),
        (quant(fond * 2.0), 0.14),
        (quant(quinte * 2.0), 0.05),
    ];
    let lfo = 1.0f64 / duree_reelle as f64;

    let xf = n_ech(0.5).min(len / 2);
    let brut = bruit_brise(len + xf, graine);
    let mut souffle = brut[..len].to_vec();
    for i in 0..xf {
        let w = i as f32 / xf as f32;
        let c = 0.5 - 0.5 * (PI * w).cos();
        souffle[i] = brut[len + i] * (1.0 - c) + brut[i] * c;
    }

    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f64 / FREQ_ECH as f64;
        let mut s = 0.0f32;
        for (k, &(f, amp)) in partiels.iter().enumerate() {
            let ph = TAU64 * f as f64 * t;
            let resp = 0.78 + 0.22 * (TAU64 * lfo * t + k as f64 * 1.7).sin() as f32;
            s += (ph.sin() as f32) * amp * resp;
        }
        out.push(s * 0.15 + souffle[i] * 0.28);
    }

    let moy = (out.iter().map(|&v| v as f64).sum::<f64>() / out.len() as f64) as f32;
    for v in &mut out {
        *v -= moy;
    }
    (out, f_fond)
}

/// Bourdon en vague du Pré de jour : quinte grave chaleureuse et souffle de brise.
fn synthetiser_bourdon_vague(
    fond: f32,
    quinte: f32,
    secs: f32,
    attaque: f32,
    extinction: f32,
    graine: u32,
) -> Vec<f32> {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let souffle = bruit_brise(len, graine);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let env = env_vague(t, attaque, extinction, duree_reelle);
        env_buf.push(env);

        let p0 = (TAU64 * fond as f64 * t_f64).sin() as f32;
        let p0b = (TAU64 * (fond as f64 + 0.14) * t_f64).sin() as f32;
        let p5 = (TAU64 * quinte as f64 * t_f64).sin() as f32;
        let p8 = (TAU64 * (fond as f64 * 2.0) * t_f64).sin() as f32;
        let p12 = (TAU64 * (quinte as f64 * 2.0) * t_f64).sin() as f32;

        let s = p0 * 0.48 + p0b * 0.06 + p5 * 0.33 + p8 * 0.14 * env.sqrt() + p12 * 0.05 * env;
        out.push((s * 0.15 + souffle[i] * 0.26) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// 1re voix du Pré de jour : ocarina doux, attaque 90 ms, vibrato tardif.
fn synthetiser_ocarina(hz: f32, duree: f32, graine: u32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let souffle = bruit_brise(len, graine);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let att = if t < 0.09 { 0.5 - 0.5 * (PI * t / 0.09).cos() } else { 1.0 };
        let rel = (-(t - 0.09).max(0.0) * 2.15).exp();
        let fin = fondu_fin_cosinus(t, duree_reelle, 0.08);
        let env = att * rel * fin;
        env_buf.push(env);

        let prof_vib = ((t - 0.28) / 0.38).clamp(0.0, 1.0);
        let vib = 1.0 + 0.0035 * (TAU * 4.7 * t).sin() * prof_vib;
        ph += (hz as f64 * vib as f64) / FREQ_ECH as f64;

        let ang = TAU64 * ph;
        let ton = (ang.sin() as f32)
            + 0.14 * ((2.0 * ang).sin() as f32) * rel.sqrt()
            + 0.04 * ((3.0 * ang).sin() as f32) * rel;
        let air = souffle[i] * 0.03 * (-t * 7.0).exp();
        out.push((ton * 0.20 + air) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Texture du Pré de jour : deux petites notes d'oiseau lointain, dans la gamme.
fn synthetiser_oiseau(f0: f32, f1: f32, graine: u32) -> Vec<f32> {
    let mut r = Hasard::new(graine);
    let duree = 0.24f32;
    let len = n_ech(duree);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;
    let deplace = r.entre(0.93, 0.96);

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let (f_cible, u, actif) = if t < 0.10 {
            (f0, t / 0.10, true)
        } else if t >= 0.12 && t < 0.235 {
            (f1, (t - 0.12) / 0.115, true)
        } else {
            (f0, 0.0, false)
        };
        if !actif {
            out.push(0.0);
            env_buf.push(0.0);
            continue;
        }
        let f = f_cible * (deplace + (1.0 - deplace) * u.sqrt());
        ph += f as f64 / FREQ_ECH as f64;
        let att = (u / 0.18).min(1.0);
        let env = (0.5 - 0.5 * (PI * att).cos()) * (1.0 - u).powf(1.8);
        env_buf.push(env);
        let ang = TAU64 * ph;
        let s = (ang + 0.30 * (2.0 * ang).sin()).sin() as f32;
        out.push(s * env * 0.055);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Bourdon nocturne du Pré : timbre plus sombre et brise de nuit feutrée.
fn synthetiser_bourdon_nuit_pre(
    fond: f32,
    quinte: f32,
    secs: f32,
    attaque: f32,
    extinction: f32,
    graine: u32,
) -> Vec<f32> {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let brise = bruit_passe_bande(len, 85.0, 290.0, graine);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let env = env_vague(t, attaque, extinction, duree_reelle);
        env_buf.push(env);

        let p0 = (TAU64 * fond as f64 * t_f64).sin() as f32;
        let p0b = (TAU64 * (fond as f64 + 0.09) * t_f64).sin() as f32;
        let p5 = (TAU64 * quinte as f64 * t_f64).sin() as f32;
        let p8 = (TAU64 * (fond as f64 * 2.0) * t_f64).sin() as f32;

        let s = p0 * 0.56 + p0b * 0.08 + p5 * 0.28 + p8 * 0.07 * env.sqrt();
        out.push((s * 0.135 + brise[i] * 0.18) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// 1re voix du Pré de soir : flûte basse veloutée, attaque lente de 130 ms.
fn synthetiser_flute_nuit(hz: f32, duree: f32, graine: u32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let souffle = bruit_passe_bande(len, 85.0, 290.0, graine);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let att = if t < 0.13 { 0.5 - 0.5 * (PI * t / 0.13).cos() } else { 1.0 };
        let rel = (-(t - 0.13).max(0.0) * 1.85).exp();
        let fin = fondu_fin_cosinus(t, duree_reelle, 0.11);
        let env = att * rel * fin;
        env_buf.push(env);

        let prof_vib = ((t - 0.36) / 0.42).clamp(0.0, 1.0);
        let vib = 1.0 + 0.0028 * (TAU * 3.7 * t).sin() * prof_vib;
        ph += (hz as f64 * vib as f64) / FREQ_ECH as f64;

        let ang = TAU64 * ph;
        let ton = (ang.sin() as f32)
            + 0.06 * ((2.0 * ang).sin() as f32) * rel.sqrt()
            + 0.015 * ((3.0 * ang).sin() as f32) * rel;
        let air = souffle[i] * 0.022 * (-t * 6.0).exp();
        out.push((ton * 0.185 + air) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Texture nocturne du Pré : stridulation douce de grillons, accordée dans la gamme.
fn synthetiser_grillons(
    hz: f32,
    freq_puls: f32,
    nb_trilles: usize,
    duree: f32,
    amp: f32,
    graine: u32,
) -> Vec<f32> {
    let mut r = Hasard::new(graine);
    let len = n_ech(duree);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;
    let pas_trille = (duree - 0.02) / nb_trilles.max(1) as f32;
    let dur_trille = (pas_trille * 0.68).min(0.14);
    let dec_phase = r.entre(0.0, TAU);

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let k = ((t - 0.01).max(0.0) / pas_trille).floor() as usize;
        let t_loc = t - 0.01 - k as f32 * pas_trille;
        if k >= nb_trilles || t_loc < 0.0 || t_loc >= dur_trille {
            out.push(0.0);
            env_buf.push(0.0);
            continue;
        }
        let u = t_loc / dur_trille;
        let fen = (PI * u).sin().powf(1.2);
        let puls = (0.5 - 0.5 * (TAU * freq_puls * t_loc + dec_phase).cos()).powf(1.4);
        let env = fen * puls;
        env_buf.push(env);

        let f = hz * (1.0 - 0.003 * (1.0 - u));
        ph += f as f64 / FREQ_ECH as f64;
        let ang = TAU64 * ph;
        let s = (ang.sin() as f32) + 0.10 * ((2.0 * ang).sin() as f32);
        out.push(s * env * amp);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Texture nocturne du Pré : hululement lointain de chouette sur deux degrés justes.
fn synthetiser_chouette(f0: f32, f1: f32, graine: u32) -> Vec<f32> {
    let duree = 1.15f32;
    let len = n_ech(duree);
    let souffle = bruit_passe_bande(len, 220.0, 700.0, graine);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let (f, env) = if t < 0.28 {
            let u = t / 0.28;
            let att = if u < 0.25 { 0.5 - 0.5 * (PI * u / 0.25).cos() } else { 1.0 };
            let ext = if u > 0.72 { 0.5 - 0.5 * (PI * (1.0 - u) / 0.28).cos() } else { 1.0 };
            (f0 * (0.96 + 0.04 * u.sqrt()), att * ext * (1.0 - 0.25 * u))
        } else if t >= 0.46 && t < 1.12 {
            let u = (t - 0.46) / 0.66;
            let att = if u < 0.16 { 0.5 - 0.5 * (PI * u / 0.16).cos() } else { 1.0 };
            let ext = if u > 0.68 { 0.5 - 0.5 * (PI * (1.0 - u) / 0.32).cos() } else { 1.0 };
            let trem = 0.88 + 0.12 * (TAU * 5.8 * t).sin();
            let vib = 1.0 + 0.004 * (TAU * 5.5 * t).sin();
            (f1 * vib, att * ext * (1.0 - 0.35 * u) * trem)
        } else {
            (f0, 0.0)
        };

        env_buf.push(env);
        if env <= 0.0 {
            out.push(0.0);
            continue;
        }
        ph += f as f64 / FREQ_ECH as f64;
        let ang = TAU64 * ph;
        let ton = (ang.sin() as f32) + 0.04 * ((2.0 * ang).sin() as f32);
        let air = souffle[i] * 0.014;
        out.push((ton * 0.068 + air) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

// ---------------------------------------------------------------------------------------------------
// Synthèse : L'Atelier (boisé et cristallin)
// ---------------------------------------------------------------------------------------------------

/// Bourdon en vague de l'Atelier : orgue de bois et de verre, sans souffle de vent.
fn synthetiser_bourdon_atelier(
    fond: f32,
    quinte: f32,
    secs: f32,
    attaque: f32,
    extinction: f32,
) -> Vec<f32> {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let env = env_vague(t, attaque, extinction, duree_reelle);
        env_buf.push(env);

        let p1 = (TAU64 * fond as f64 * t_f64).sin() as f32;
        let p5 = (TAU64 * quinte as f64 * t_f64).sin() as f32;
        let p8a = (TAU64 * (fond as f64 * 2.0) * t_f64).sin() as f32;
        let p8b = (TAU64 * (fond as f64 * 2.0 + 0.26) * t_f64).sin() as f32;
        let p12 = (TAU64 * (quinte as f64 * 2.0) * t_f64).sin() as f32;
        let p15 = (TAU64 * (fond as f64 * 4.0 + 0.42) * t_f64).sin() as f32;

        let s = p1 * 0.44
            + p5 * 0.30
            + p8a * 0.15 * env.powf(0.7)
            + p8b * 0.06 * env
            + p12 * 0.09 * env.powf(1.3)
            + p15 * 0.035 * env * env;
        out.push(s * 0.145 * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// 1re voix de l'Atelier : tuyau boisé doux au halo cristallin, sans vibrato.
fn synthetiser_voix_atelier(hz: f32, duree: f32, graine: u32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut r = Hasard::new(graine);
    let brut: Vec<f32> = (0..len).map(|_| r.signe()).collect();
    let bois_chiff = filtrer_passe_bande_q(&brut, hz * 2.0, 5.0);

    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let att = if t < 0.068 { 0.5 - 0.5 * (PI * t / 0.068).cos() } else { 1.0 };
        let rel = (-(t - 0.068).max(0.0) * 2.10).exp();
        let fin = fondu_fin_cosinus(t, duree_reelle, 0.09);
        let env = att * rel * fin;
        env_buf.push(env);

        let ang = TAU64 * hz as f64 * t_f64;
        let halo_env = (0.5 - 0.5 * (PI * (t / 0.14).min(1.0)).cos())
            * (-t * 2.3).exp()
            * (0.85 + 0.15 * (TAU * 2.1 * t).sin());
        let ton = (ang.sin() as f32)
            + 0.24 * ((2.0 * ang).sin() as f32) * (-t * 1.4).exp()
            + 0.12 * ((3.0 * ang + 0.4).sin() as f32) * halo_env
            + 0.05 * ((4.0 * ang).sin() as f32) * (-t * 4.2).exp();
        let chiff = bois_chiff[i] * 0.015 * (-t * 18.0).exp();
        out.push((ton * 0.180 + chiff) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Texture cristalline de l'Atelier : deux éclats de verre doux à attaque lente.
fn synthetiser_cristal_atelier(f0: f32, f1: f32, duree: f32) -> Vec<f32> {
    let len = n_ech(duree);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let dep2 = 0.18f32;

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let mut s = 0.0f32;
        let mut env_max = 0.0f32;

        // Premier éclat de verre (0 à 0,52 s).
        if t < 0.52 {
            let att = if t < 0.08 { 0.5 - 0.5 * (PI * t / 0.08).cos() } else { 1.0 };
            let rel = (-(t - 0.08).max(0.0) * 5.2).exp();
            let fin = fondu_fin_cosinus(t, 0.52, 0.06);
            let e = att * rel * fin;
            let a = TAU64 * f0 as f64 * t_f64;
            let b = TAU64 * (f0 as f64 + 1.4) * t_f64;
            s += (0.72 * a.sin() as f32 + 0.28 * b.sin() as f32 + 0.08 * (2.0 * a).sin() as f32) * e;
            env_max = env_max.max(e);
        }

        // Second éclat qui s'emboîte (à partir de 0,18 s).
        if t >= dep2 && t < duree {
            let t2 = t - dep2;
            let d2 = duree - dep2;
            let att = if t2 < 0.085 { 0.5 - 0.5 * (PI * t2 / 0.085).cos() } else { 1.0 };
            let rel = (-(t2 - 0.085).max(0.0) * 4.8).exp();
            let fin = fondu_fin_cosinus(t2, d2, 0.07);
            let e = att * rel * fin * 0.85;
            let a = TAU64 * f1 as f64 * t2 as f64;
            let b = TAU64 * (f1 as f64 + 1.7) * t2 as f64;
            s += (0.74 * a.sin() as f32 + 0.26 * b.sin() as f32) * e;
            env_max = env_max.max(e);
        }

        env_buf.push(env_max);
        out.push(s * 0.050);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Texture discrète de l'Atelier : deux petits traits de crayon filtrés sur la gamme.
fn synthetiser_crayon_atelier(hz: f32, graine: u32) -> Vec<f32> {
    let duree = 0.40f32;
    let len = n_ech(duree);
    let mut r = Hasard::new(graine);
    let brut: Vec<f32> = (0..len).map(|_| r.signe()).collect();
    let b1 = filtrer_passe_bande_q(&brut, hz, 6.0);
    let b2 = filtrer_passe_bande_q(&brut, hz * 2.0, 5.0);

    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let env = if t < 0.17 {
            let u = t / 0.17;
            (PI * u).sin().powf(1.4)
        } else if t >= 0.21 && t < 0.39 {
            let u = (t - 0.21) / 0.18;
            (PI * u).sin().powf(1.4) * 0.78
        } else {
            0.0
        };
        env_buf.push(env);
        out.push((b1[i] * 0.7 + b2[i] * 0.5) * 0.14 * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

// ---------------------------------------------------------------------------------------------------
// Synthèse : Flotte (science-fiction douce, FM et échos spatiaux)
// ---------------------------------------------------------------------------------------------------

/// Nappe synthétique FM lente de Flotte : couleur spatiale évolutive et non agressive.
fn synthetiser_nappe_fm(
    fond: f32,
    quinte: f32,
    couleur: f32,
    secs: f32,
    attaque: f32,
    extinction: f32,
) -> Vec<f32> {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let env = env_vague(t, attaque, extinction, duree_reelle);
        env_buf.push(env);

        // Indice FM lent : ouvre une brillance synthétique au sommet puis s'adoucit.
        let lfo1 = 0.72 + 0.28 * (TAU64 * 0.21 * t_f64).sin() as f32;
        let idx1 = (0.10 + 0.58 * env.powf(1.5) * lfo1) as f64;
        let v1 = (TAU64 * fond as f64 * t_f64 + idx1 * (TAU64 * fond as f64 * 2.0 * t_f64).sin())
            .sin() as f32;

        // Quinte spatiale avec léger dédoublement cosmique.
        let idx2 = (0.08 + 0.36 * env.powf(1.3)) as f64;
        let v2a = (TAU64 * (quinte as f64 + 0.18) * t_f64
            + idx2 * (TAU64 * quinte as f64 * t_f64).sin())
        .sin() as f32;
        let v2b = (TAU64 * (quinte as f64 - 0.16) * t_f64).sin() as f32;

        // Couche stellaire mineure / suspendue.
        let lfo3 = 0.5 + 0.5 * (TAU64 * 0.33 * t_f64).sin() as f32;
        let idx3 = (0.14 * env * lfo3) as f64;
        let v3 = (TAU64 * couleur as f64 * t_f64
            + idx3 * (TAU64 * couleur as f64 * 2.0 * t_f64).sin())
        .sin() as f32;

        let s = v1 * 0.44 + v2a * 0.24 + v2b * 0.14 + v3 * 0.16 * env.powf(0.8);
        out.push(s * 0.155 * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// 1re voix de Flotte : onde FM planante avec léger glissé et deux échos spatiaux intégrés.
fn synthetiser_voix_flotte(hz: f32, duree: f32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut coeur = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let att = if t < 0.115 { 0.5 - 0.5 * (PI * t / 0.115).cos() } else { 1.0 };
        let rel = (-(t - 0.115).max(0.0) * 3.10).exp();
        let env = att * rel * fondu_fin_cosinus(t, duree_reelle, 0.10);

        // Doux glissé d'entrée et vibrato cosmique lent.
        let glisse = 0.985 + 0.015 * (t / 0.09).min(1.0).sqrt();
        let prof_vib = ((t - 0.25) / 0.30).clamp(0.0, 1.0);
        let vib = 1.0 + 0.0040 * (TAU * 3.4 * t).sin() * prof_vib;
        ph += (hz as f64 * glisse as f64 * vib as f64) / FREQ_ECH as f64;

        let ang = TAU64 * ph;
        let idx = (0.62
            * (0.5 - 0.5 * (PI * (t / 0.22).min(1.0)).cos())
            * (-t * 2.2).exp()) as f64;
        let ton = (ang + idx * (2.0 * ang).sin()).sin() as f32
            + 0.16 * (0.5 * ang).sin() as f32;
        coeur.push(ton * env * 0.175);
    }

    // Ajoute deux répétitions spatiales adoucies dans la queue du son.
    let d1 = n_ech(0.42);
    let d2 = n_ech(0.82);
    let mut out = Vec::with_capacity(len);
    let mut lp1 = 0.0f32;
    let mut lp2 = 0.0f32;
    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let c1 = if i >= d1 { coeur[i - d1] } else { 0.0 };
        let c2 = if i >= d2 { coeur[i - d2] } else { 0.0 };
        lp1 += (c1 - lp1) * 0.22;
        lp2 += (c2 - lp2) * 0.14;
        let fin = fondu_fin_cosinus(t, duree_reelle, 0.10);
        let env_glob = (if t < 0.04 { t / 0.04 } else { 1.0 }) * fin;
        env_buf.push(env_glob);
        out.push((coeur[i] + lp1 * 0.34 + lp2 * 0.16) * fin);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Ajoute une impulsion FM douce à l'instant `deb` dans `out` et met à jour `env_buf`.
fn melanger_impulsion_fm(
    out: &mut [f32],
    env_buf: &mut [f32],
    deb: f32,
    dur: f32,
    freq: f32,
    idx_fm: f32,
    gain: f32,
) {
    let i0 = n_ech(deb);
    let n = n_ech(dur);
    let len = out.len();
    for j in 0..n {
        let idx = i0 + j;
        if idx >= len {
            break;
        }
        let t = j as f32 / FREQ_ECH as f32;
        let u = t / dur;
        let att = if t < 0.020 { 0.5 - 0.5 * (PI * t / 0.020).cos() } else { 1.0 };
        let ext = (1.0 - u).max(0.0).powf(1.6) * fondu_fin_cosinus(t, dur, 0.025);
        let e = att * ext;
        let ang = TAU64 * freq as f64 * t as f64;
        let fm = (idx_fm * (1.0 - 0.6 * u)) as f64;
        let s = (ang + fm * (2.0 * ang).sin()).sin() as f32;
        out[idx] += s * e * gain;
        if e > env_buf[idx] {
            env_buf[idx] = e;
        }
    }
}

/// Textures spatiales de Flotte : bips et balises FM lointains, jamais agressifs.
fn synthetiser_bip_spatial(f0: f32, f1: f32, mode: u8) -> Vec<f32> {
    let duree = if mode == 1 { 0.46f32 } else { 0.42f32 };
    let len = n_ech(duree);
    let mut out = vec![0.0f32; len];
    let mut env_buf = vec![0.0f32; len];

    match mode {
        0 => {
            // Double bip télémétrique ascendant et écho lointain.
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.00, 0.095, f0, 0.35, 0.048);
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.10, 0.110, f1, 0.32, 0.052);
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.24, 0.140, f1, 0.14, 0.018);
        }
        1 => {
            // Balise en triple écho décroissant.
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.00, 0.110, f0, 0.45, 0.048);
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.15, 0.120, f0, 0.25, 0.024);
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.30, 0.140, f0, 0.10, 0.011);
        }
        _ => {
            // Signal orbital descendant et écho spatial.
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.00, 0.105, f0, 0.30, 0.045);
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.11, 0.115, f1, 0.28, 0.042);
            melanger_impulsion_fm(&mut out, &mut env_buf, 0.25, 0.145, f1, 0.12, 0.015);
        }
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

// ---------------------------------------------------------------------------------------------------
// Synthèse : Jardin (eau, bols chantants et bambou, en 225 Hz)
// ---------------------------------------------------------------------------------------------------

/// Bourdon en vague du Jardin : ruisseau calme et résonance grave de bol zen.
fn synthetiser_bourdon_jardin(
    fond: f32,
    quinte: f32,
    secs: f32,
    attaque: f32,
    extinction: f32,
    graine: u32,
) -> Vec<f32> {
    let len = n_ech(secs);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let eau = bruit_passe_bande(len, 520.0, 2100.0, graine);
    let mut r = Hasard::new(graine ^ 0x55AA);
    let p1 = r.entre(0.0, TAU);
    let p2 = r.entre(0.0, TAU);

    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let env = env_vague(t, attaque, extinction, duree_reelle);
        env_buf.push(env);

        // Remous doux du courant sur des galets.
        let remous = 0.58
            + 0.22 * (TAU * 0.41 * t + p1).sin()
            + 0.14 * (TAU * 0.77 * t + p2).sin()
            + 0.06 * (TAU * 1.31 * t).sin();

        let p0 = (TAU64 * fond as f64 * t_f64).sin() as f32 * 0.44
            + (TAU64 * (fond as f64 + 0.30) * t_f64).sin() as f32 * 0.12;
        let p5 = (TAU64 * quinte as f64 * t_f64).sin() as f32 * 0.32;
        let p8 = (TAU64 * (fond as f64 * 2.0) * t_f64).sin() as f32 * 0.10 * env;

        let s = p0 + p5 + p8;
        out.push((s * 0.125 + eau[i] * remous * 0.19) * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// 1re voix du Jardin : bol chantant résonant, attaque lente 95 ms et battement doux.
fn synthetiser_bol_zen(hz: f32, duree: f32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);

    for i in 0..len {
        let t_f64 = i as f64 / FREQ_ECH as f64;
        let t = t_f64 as f32;
        let att = if t < 0.095 { 0.5 - 0.5 * (PI * t / 0.095).cos() } else { 1.0 };
        let rel = (-(t - 0.095).max(0.0) * 1.55).exp();
        let fin = fondu_fin_cosinus(t, duree_reelle, 0.12);
        let env = att * rel * fin;
        env_buf.push(env);

        let b1 = 0.62 * (TAU64 * hz as f64 * t_f64).sin() as f32
            + 0.38 * (TAU64 * (hz as f64 + 0.92) * t_f64).sin() as f32;
        let b2 = (0.15 * (TAU64 * (hz as f64 * 2.0) * t_f64).sin() as f32
            + 0.09 * (TAU64 * (hz as f64 * 2.0 + 1.80) * t_f64).sin() as f32)
            * (-t * 1.2).exp();
        let b3 = 0.085 * (TAU64 * (hz as f64 * 3.0) * t_f64).sin() as f32 * (-t * 2.5).exp();
        let b4 = 0.030 * (TAU64 * (hz as f64 * 4.0) * t_f64).sin() as f32 * (-t * 6.0).exp();

        out.push((b1 + b2 + b3 + b4) * 0.180 * env);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Texture du Jardin : deux gouttes d'eau limpides, accordées dans la gamme 225 Hz.
fn synthetiser_gouttes_eau(f0: f32, f1: f32) -> Vec<f32> {
    let duree = 0.44f32;
    let len = n_ech(duree);
    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let (f_cible, u, gain, actif) = if t < 0.095 {
            (f0, t / 0.095, 0.072f32, true)
        } else if t >= 0.21 && t < 0.32 {
            (f1, (t - 0.21) / 0.11, 0.056f32, true)
        } else {
            (f0, 0.0, 0.0, false)
        };
        if !actif {
            out.push(0.0);
            env_buf.push(0.0);
            continue;
        }
        // Remontée rapide de hauteur propre à une goutte qui touche l'eau.
        let f = f_cible * (0.76 + 0.24 * u.powf(0.45));
        ph += f as f64 / FREQ_ECH as f64;
        let att = (u / 0.14).min(1.0);
        let env = (0.5 - 0.5 * (PI * att).cos()) * (1.0 - u).powf(2.4);
        env_buf.push(env);
        out.push((TAU64 * ph).sin() as f32 * env * gain);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

/// Texture du Jardin : souffle aérien de flûte de bambou.
fn synthetiser_bambou(hz: f32, duree: f32, graine: u32) -> Vec<f32> {
    let len = n_ech(duree);
    let duree_reelle = len as f32 / FREQ_ECH as f32;
    let mut r = Hasard::new(graine);
    let brut: Vec<f32> = (0..len).map(|_| r.signe()).collect();
    let air1 = filtrer_passe_bande_q(&brut, hz, 7.0);
    let air2 = filtrer_passe_bande_q(&brut, hz * 2.0, 5.0);

    let mut out = Vec::with_capacity(len);
    let mut env_buf = Vec::with_capacity(len);
    let mut ph = 0.0f64;

    for i in 0..len {
        let t = i as f32 / FREQ_ECH as f32;
        let fin = fondu_fin_cosinus(t, duree_reelle, 0.11);
        let att_ton = if t < 0.135 { 0.5 - 0.5 * (PI * t / 0.135).cos() } else { 1.0 };
        let rel_ton = (-(t - 0.135).max(0.0) * 2.3).exp();
        let env_ton = att_ton * rel_ton * fin;

        let att_air = if t < 0.065 { 0.5 - 0.5 * (PI * t / 0.065).cos() } else { 1.0 };
        let env_air = att_air * (-t * 2.8).exp() * fin;
        env_buf.push(env_ton.max(env_air));

        let glisse = 0.975 + 0.025 * (t / 0.12).min(1.0).sqrt();
        let prof_vib = ((t - 0.25) / 0.25).clamp(0.0, 1.0);
        let vib = 1.0 + 0.0032 * (TAU * 4.2 * t).sin() * prof_vib;
        ph += (hz as f64 * glisse as f64 * vib as f64) / FREQ_ECH as f64;

        let ang = TAU64 * ph;
        let ton = (ang.sin() as f32)
            + 0.13 * ((2.0 * ang).sin() as f32) * rel_ton
            + 0.05 * ((3.0 * ang).sin() as f32) * rel_ton * rel_ton;
        let souffle = (air1[i] + 0.5 * air2[i]) * 0.16 * env_air;
        out.push(ton * 0.095 * env_ton + souffle);
    }

    centrer_avec_enveloppe(&mut out, &env_buf);
    out
}

// ---------------------------------------------------------------------------------------------------
// Profils de phrasé par univers
// ---------------------------------------------------------------------------------------------------

/// Style de construction mélodique de la 1re voix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StylePhrase {
    /// Arches montantes puis descendantes (Le Pré, jour et soir).
    Arche,
    /// Motifs géométriques en deux cellules qui s'emboîtent (Atelier).
    Emboite,
    /// Dérive spatiale à intervalles amples et couleur mineure (Flotte).
    Derive,
    /// Gestes brefs et espacés de bols chantants (Jardin).
    Zen,
}

/// Paramètres musicaux du séquenceur pour un univers et un moment.
#[derive(Clone, Copy, Debug)]
struct ProfilSeq {
    degre_min: i32,
    accord_initial: usize,
    accord_min: f32,
    accord_max: f32,
    premier_silence: f32,
    premiere_vague: f32,
    vague_min: f32,
    vague_max: f32,
    vague_vol_min: f32,
    vague_vol_max: f32,
    phrase_min: usize,
    phrase_max: usize,
    note_esp_min: f32,
    note_esp_max: f32,
    note_vol_min: f32,
    note_vol_max: f32,
    echo_retard: f32,
    echo_gain: f32,
    silence_min: f32,
    silence_max: f32,
    tex_premier_min: f32,
    tex_premier_max: f32,
    tex_base: f32,
    tex_vol_min: f32,
    tex_vol_max: f32,
    tex_double_proba: f32,
    tex_double_retard: f32,
    style: StylePhrase,
    cibles_accord0: [i32; 4],
    cibles_accord1: [i32; 4],
    proba_fin_stable: f32,
}

/// Renvoie le profil musical calibré pour `(univers, soir)`.
fn profil_pour(univers: Univers, soir: bool) -> ProfilSeq {
    let soir_eff = soir && univers.a_version_soir();
    match (univers, soir_eff) {
        (Univers::Pre, false) => ProfilSeq {
            degre_min: DEGRE_VOIX1_MIN,
            accord_initial: 0,
            accord_min: 45.0,
            accord_max: 110.0,
            premier_silence: 1.0,
            premiere_vague: 0.4,
            vague_min: 8.6,
            vague_max: 12.8,
            vague_vol_min: 0.75,
            vague_vol_max: 0.90,
            phrase_min: 3,
            phrase_max: 7,
            note_esp_min: 1.10,
            note_esp_max: 1.90,
            note_vol_min: 0.55,
            note_vol_max: 0.78,
            echo_retard: 0.90,
            echo_gain: 0.28,
            silence_min: 1.6,
            silence_max: 3.4,
            tex_premier_min: 10.0,
            tex_premier_max: 18.0,
            tex_base: 23.9,
            tex_vol_min: 0.65,
            tex_vol_max: 0.85,
            tex_double_proba: 0.35,
            tex_double_retard: 0.38,
            style: StylePhrase::Arche,
            cibles_accord0: [2, 3, 5, 8],
            cibles_accord1: [4, 5, 7, 9],
            proba_fin_stable: 0.55,
        },
        (Univers::Pre, true) => ProfilSeq {
            degre_min: -2,
            accord_initial: 1, // Couleur nocturne sur vi dès l'ouverture.
            accord_min: 55.0,
            accord_max: 110.0,
            premier_silence: 1.2,
            premiere_vague: 0.5,
            vague_min: 11.4,
            vague_max: 16.6,
            vague_vol_min: 0.68,
            vague_vol_max: 0.84,
            phrase_min: 3,
            phrase_max: 5,
            note_esp_min: 1.45,
            note_esp_max: 2.45,
            note_vol_min: 0.52,
            note_vol_max: 0.72,
            echo_retard: 1.10,
            echo_gain: 0.26,
            silence_min: 2.4,
            silence_max: 3.8,
            tex_premier_min: 4.0,
            tex_premier_max: 7.5,
            tex_base: 13.0,
            tex_vol_min: 0.68,
            tex_vol_max: 0.88,
            tex_double_proba: 0.40,
            tex_double_retard: 0.58,
            style: StylePhrase::Arche,
            cibles_accord0: [-2, 0, 3, 5],
            cibles_accord1: [-1, 0, 2, 4],
            proba_fin_stable: 0.60,
        },
        (Univers::Atelier, _) => ProfilSeq {
            degre_min: -8,
            accord_initial: 0,
            accord_min: 48.0,
            accord_max: 100.0,
            premier_silence: 1.0,
            premiere_vague: 0.3,
            vague_min: 8.4,
            vague_max: 12.4,
            vague_vol_min: 0.72,
            vague_vol_max: 0.88,
            phrase_min: 4,
            phrase_max: 6,
            note_esp_min: 0.82,
            note_esp_max: 1.18,
            note_vol_min: 0.54,
            note_vol_max: 0.75,
            echo_retard: 0.75,
            echo_gain: 0.26,
            silence_min: 1.6,
            silence_max: 3.2,
            tex_premier_min: 5.0,
            tex_premier_max: 9.0,
            tex_base: 19.0,
            tex_vol_min: 0.65,
            tex_vol_max: 0.85,
            tex_double_proba: 0.20,
            tex_double_retard: 0.55,
            style: StylePhrase::Emboite,
            cibles_accord0: [-7, -5, -3, -2],
            cibles_accord1: [-8, -6, -3, -1],
            proba_fin_stable: 0.60,
        },
        (Univers::Flotte, _) => ProfilSeq {
            degre_min: -8,
            accord_initial: 0,
            accord_min: 50.0,
            accord_max: 105.0,
            premier_silence: 1.0,
            premiere_vague: 0.3,
            vague_min: 8.8,
            vague_max: 13.2,
            vague_vol_min: 0.74,
            vague_vol_max: 0.90,
            phrase_min: 3,
            phrase_max: 5,
            note_esp_min: 1.35,
            note_esp_max: 2.25,
            note_vol_min: 0.54,
            note_vol_max: 0.74,
            echo_retard: 1.15,
            echo_gain: 0.30,
            silence_min: 1.8,
            silence_max: 3.6,
            tex_premier_min: 4.5,
            tex_premier_max: 8.5,
            tex_base: 16.5,
            tex_vol_min: 0.65,
            tex_vol_max: 0.85,
            tex_double_proba: 0.30,
            tex_double_retard: 0.72,
            style: StylePhrase::Derive,
            cibles_accord0: [-8, -6, -3, -1],
            cibles_accord1: [-7, -6, -4, -2],
            proba_fin_stable: 0.60,
        },
        (Univers::Jardin, _) => ProfilSeq {
            degre_min: -2,
            accord_initial: 0,
            accord_min: 55.0,
            accord_max: 110.0,
            premier_silence: 1.0,
            premiere_vague: 0.3,
            vague_min: 8.6,
            vague_max: 12.6,
            vague_vol_min: 0.70,
            vague_vol_max: 0.85,
            phrase_min: 2,
            phrase_max: 4,
            note_esp_min: 1.65,
            note_esp_max: 2.65,
            note_vol_min: 0.54,
            note_vol_max: 0.74,
            echo_retard: 1.25,
            echo_gain: 0.22,
            silence_min: 2.0,
            silence_max: 3.8,
            tex_premier_min: 4.0,
            tex_premier_max: 7.5,
            tex_base: 14.5,
            tex_vol_min: 0.65,
            tex_vol_max: 0.85,
            tex_double_proba: 0.18,
            tex_double_retard: 0.85,
            style: StylePhrase::Zen,
            cibles_accord0: [-2, 0, 3, 5],
            cibles_accord1: [-1, 0, 2, 4],
            proba_fin_stable: 0.70,
        },
    }
}

/// Le phrasé d'une musique de base, sa voix commençant au degré `deg_min` (congru à 2 modulo 5, comme le Pré :
/// les cibles des accords gardent leur fonction).
fn profil_base(base: Base, deg_min: i32) -> ProfilSeq {
    let mut p = profil_pour(Univers::Pre, false);
    p.degre_min = deg_min;
    p.cibles_accord0 = [0, 1, 3, 6].map(|d| deg_min + d);
    p.cibles_accord1 = [2, 3, 5, 7].map(|d| deg_min + d);
    match base {
        Base::Piano => {
            // De courts gestes de 2 à 4 notes, plus rapprochés que ceux du Jardin (pas les arches du Pré).
            p.style = StylePhrase::Zen;
            p.phrase_min = 2;
            p.phrase_max = 4;
            p.note_esp_min = 0.85;
            p.note_esp_max = 1.40;
            p.silence_min = 1.6;
            p.silence_max = 3.2;
            p.tex_base = 21.0;
            p.tex_premier_min = 8.0;
            p.tex_premier_max = 14.0;
            p.tex_double_proba = 0.20;
            p.tex_double_retard = 0.60;
        }
        Base::Harpe => {
            p.phrase_min = 4;
            p.phrase_max = 7;
            p.note_esp_min = 0.62;
            p.note_esp_max = 1.05;
            p.silence_min = 1.6;
            p.silence_max = 3.4;
            p.tex_base = 19.0;
            p.tex_premier_min = 6.0;
            p.tex_premier_max = 12.0;
            p.tex_double_proba = 0.10;
            p.tex_double_retard = 1.20;
            p.echo_retard = 0.70;
            p.echo_gain = 0.22;
        }
        Base::Electrique => {
            p.phrase_min = 3;
            p.phrase_max = 5;
            p.note_esp_min = 1.25;
            p.note_esp_max = 2.05;
            p.silence_min = 1.8;
            p.silence_max = 3.6;
            p.tex_base = 17.0;
            p.tex_premier_min = 5.0;
            p.tex_premier_max = 10.0;
            p.tex_double_proba = 0.25;
            p.tex_double_retard = 0.80;
            p.echo_retard = 1.10;
            p.style = StylePhrase::Derive;
        }
    }
    p
}

/// Génère une phrase d'Atelier composée de deux cellules géométriques qui s'emboîtent.
fn generer_phrase_emboitee(
    hasard: &mut Hasard,
    deg_min: i32,
    deg_max: i32,
    cibles: [i32; 4],
    proba_fin_stable: f32,
) -> Vec<i32> {
    let taille_cell = if hasard.unite() < 0.45 { 2 } else { 3 };
    let mut cell_a = Vec::with_capacity(taille_cell);
    let dep = deg_min + hasard.indice((deg_max - deg_min + 1) as usize) as i32;
    cell_a.push(dep);

    let pas_cell = [-2i32, -1, 1, 2, 3];
    let mut cur = dep;
    let mut pas_faits = Vec::with_capacity(taille_cell - 1);
    for _ in 1..taille_cell {
        let p = pas_cell[hasard.indice(pas_cell.len())];
        let cand = (cur + p).clamp(deg_min, deg_max);
        let suiv = if cand == cur {
            (cur - p.signum()).clamp(deg_min, deg_max)
        } else {
            cand
        };
        pas_faits.push(suiv - cur);
        cur = suiv;
        cell_a.push(cur);
    }

    let mut cell_b = Vec::with_capacity(taille_cell);
    match hasard.indice(3) {
        0 => {
            // Translation complémentaire juste au-dessus ou au-dessous.
            let decs = [-2i32, -1, 1, 2];
            let mut d = decs[hasard.indice(decs.len())];
            let min_a = *cell_a.iter().min().unwrap_or(&deg_min);
            let max_a = *cell_a.iter().max().unwrap_or(&deg_max);
            if min_a + d < deg_min || max_a + d > deg_max {
                d = -d;
            }
            for &n in &cell_a {
                cell_b.push((n + d).clamp(deg_min, deg_max));
            }
        }
        1 => {
            // Miroir renversé légèrement décalé.
            let d = if cur > (deg_min + deg_max) / 2 { -1 } else { 1 };
            for &n in cell_a.iter().rev() {
                cell_b.push((n + d).clamp(deg_min, deg_max));
            }
        }
        _ => {
            // Inversion des intervalles en réponse à la première cellule.
            let saut = if cur > (deg_min + deg_max) / 2 { -1 } else { 1 };
            let mut x = (cur + saut).clamp(deg_min, deg_max);
            cell_b.push(x);
            for &p in &pas_faits {
                let cand = (x - p).clamp(deg_min, deg_max);
                x = if cand == x {
                    (x + p.signum()).clamp(deg_min, deg_max)
                } else {
                    cand
                };
                cell_b.push(x);
            }
        }
    }

    if hasard.unite() < proba_fin_stable {
        if let Some(dern) = cell_b.last_mut() {
            *dern = cibles[hasard.indice(cibles.len())].clamp(deg_min, deg_max);
        }
    }

    let mut phrase = Vec::with_capacity(taille_cell * 2);
    phrase.extend(cell_a);
    phrase.extend(cell_b);
    phrase
}

// ---------------------------------------------------------------------------------------------------
// Séquenceur pur
// ---------------------------------------------------------------------------------------------------

/// Note ou texture à lancer à l'image courante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteJouee {
    /// Indice dans `Banque::echantillons`.
    pub indice: usize,
    /// Volume relatif dans `[0.0, 1.0]` (à multiplier par la montée, [`volume_note`], et le volume choisi).
    pub volume: f32,
    /// Rôle sonore.
    pub role: Role,
}

/// Air d'une grille déjà gagnée (jamais celle à l'écran).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AirGagne {
    /// Identifiant opaque de la grille (sert uniquement à exclure la grille en cours).
    pub id: u64,
    /// Suite de degrés de lignes joués lors de sa victoire.
    pub degres: Vec<u8>,
}

/// État interne d'une voix mélodique (extensible aux voix 2 et 3).
#[derive(Clone, Debug)]
struct EtatVoix {
    restantes: usize,
    longueur_phrase: usize,
    sommet: usize,
    arche: bool,
    prochaine_note: f32,
    degre: i32,
    silence_jusqua: f32,
    /// L'heure prévue de la prochaine note, sans le retard d'une pose : ce retard ne se cumule jamais.
    echeance: f32,
    notes_prevues: Vec<i32>,
    index_prevue: usize,
    en_citation: bool,
    phrases_sans_pause: u32,
    apres_grande_pause: bool,
}

impl EtatVoix {
    fn new(premier_silence: f32, degre_init: i32) -> Self {
        Self {
            restantes: 0,
            longueur_phrase: 0,
            sommet: 1,
            arche: true,
            prochaine_note: 0.0,
            degre: degre_init,
            silence_jusqua: premier_silence,
            echeance: premier_silence,
            notes_prevues: Vec::new(),
            index_prevue: 0,
            en_citation: false,
            phrases_sans_pause: 0,
            // Évite une grande pause dès la toute première phrase.
            apres_grande_pause: true,
        }
    }

    /// La prochaine note (dans la phrase, ou la première de la suivante) tombera à `t`.
    fn attendre(&mut self, t: f32) {
        if self.restantes > 0 {
            self.prochaine_note = t;
        } else {
            self.silence_jusqua = t;
        }
        self.echeance = t;
    }

    /// Une pose : la prochaine note attend `t`, sans jamais dépasser son heure de plus de [`COURTOISIE_SECS`].
    fn retarder(&mut self, t: f32) {
        let t = t.min(self.echeance + COURTOISIE_SECS);
        let heure = if self.restantes > 0 { &mut self.prochaine_note } else { &mut self.silence_jusqua };
        *heure = heure.max(t);
    }
}

/// Séquenceur pur d'une ambiance.
///
/// Appelé à chaque image via [`Sequenceur::avancer`]. Ne reçoit ni plateau ni solution.
#[derive(Clone, Debug)]
pub struct Sequenceur {
    univers: Univers,
    /// La musique de base jouée, ou rien pour l'ambiance propre de l'univers.
    base: Option<Base>,
    soir: bool,
    variante: Variante,
    profil: ProfilSeq,
    hasard: Hasard,
    voix: VoixActives,
    temps: f32,
    vol_bourdon: [f32; 2],
    cible_bourdon: [f32; 2],
    accord: usize,
    prochain_accord: f32,
    prochaine_vague: f32,
    grande_pause: bool,
    voix1: EtatVoix,
    prochaine_texture: f32,
    derniere_texture: Option<usize>,
    differees: Vec<(f32, NoteJouee)>,
    derniere_reponse: f32,
    courtoisie_jusqua: f32,
    fondu: f32,
    cible_fondu: f32,
    vitesse_fondu: f32,
    en_pause: bool,
    en_victoire: bool,
    baisse_indice: f32,
    airs_gagnes: Vec<AirGagne>,
    citer_prochain: bool,
    phrases_jouees: u32,
}

impl Sequenceur {
    /// Crée un séquenceur en vagues adapté à `univers` et au mode `soir` (1re voix).
    pub fn pour(univers: Univers, soir: bool, graine: u32) -> Self {
        let soir_eff = soir && univers.a_version_soir();
        let voix = if soir_eff { VoixActives::PREMIERE_SOIR } else { VoixActives::PREMIERE };
        Self::pour_avec_voix(univers, soir_eff, graine, voix)
    }

    /// Crée un séquenceur en vagues adapté à `univers` et au mode `soir`, avec voix explicites.
    pub fn pour_avec_voix(univers: Univers, soir: bool, graine: u32, voix: VoixActives) -> Self {
        let soir_eff = soir && univers.a_version_soir();
        let profil = profil_pour(univers, soir_eff);
        Self::initialiser(univers, soir_eff, Variante::Vagues, profil, graine, voix)
    }

    /// Crée le séquenceur de la musique de base `base`, accordée sur `univers` (voir [`Banque::de_base`]).
    pub fn de_base(base: Base, univers: Univers, graine: u32) -> Self {
        Self::de_base_avec(base, univers, GRANDEUR_CHOISIE, graine)
    }

    /// Crée le séquenceur de la musique de base `base` dans l'habillage `grandeur` (l'écho cuit de l'habillage
    /// épique remplace l'écho rejoué du séquenceur).
    pub fn de_base_avec(base: Base, univers: Univers, grandeur: Grandeur, graine: u32) -> Self {
        let mut profil = profil_base(base, base.degre_voix_min(univers.base_hz()));
        if habillage(base, grandeur).is_some_and(|h| h.echo.is_some()) {
            profil.echo_gain = 0.0;
        }
        let mut s = Self::initialiser(univers, false, Variante::Vagues, profil, graine, VoixActives::PREMIERE);
        s.base = Some(base);
        s
    }

    /// La musique de base jouée, ou rien pour l'ambiance propre de l'univers.
    pub fn base(&self) -> Option<Base> {
        self.base
    }

    /// Vrai pour l'ambiance du Pré (de jour ou du soir), dont les textures ont leurs règles.
    fn est_pre(&self, soir: bool) -> bool {
        self.base.is_none() && self.univers == Univers::Pre && self.soir == soir
    }

    /// Crée un séquenceur du Pré de jour dans la variante demandée (compatibilité).
    pub fn new(variante: Variante, graine: u32) -> Self {
        Self::avec_voix(variante, graine, VoixActives::PREMIERE)
    }

    /// Crée un séquenceur du Pré de jour avec un ensemble explicite de voix actives.
    pub fn avec_voix(variante: Variante, graine: u32, voix: VoixActives) -> Self {
        let soir_eff = variante == Variante::Vagues && voix.nocturne;
        let profil = profil_pour(Univers::Pre, soir_eff);
        Self::initialiser(Univers::Pre, soir_eff, variante, profil, graine, voix)
    }

    /// Construction interne commune à tous les constructeurs.
    fn initialiser(
        univers: Univers,
        soir: bool,
        variante: Variante,
        profil: ProfilSeq,
        graine: u32,
        voix: VoixActives,
    ) -> Self {
        let mut hasard = Hasard::new(graine);
        let prochain_accord = hasard.entre(profil.accord_min, profil.accord_max.min(95.0));
        let prochaine_texture = hasard.entre(profil.tex_premier_min, profil.tex_premier_max);
        let (cible_bourdon, premier_silence, prochaine_vague) = match variante {
            Variante::Boucle => ([1.0, 0.0], 2.8, 0.0),
            Variante::Vagues => ([0.0, 0.0], profil.premier_silence, profil.premiere_vague),
        };
        let degre_init = profil.degre_min + 3;
        Self {
            univers,
            base: None,
            soir,
            variante,
            profil,
            hasard,
            voix,
            temps: 0.0,
            vol_bourdon: [0.0, 0.0],
            cible_bourdon,
            accord: profil.accord_initial,
            prochain_accord,
            prochaine_vague,
            grande_pause: false,
            voix1: EtatVoix::new(premier_silence, degre_init),
            prochaine_texture,
            derniere_texture: None,
            differees: Vec::new(),
            derniere_reponse: -100.0,
            courtoisie_jusqua: 0.0,
            fondu: 1.0,
            cible_fondu: 1.0,
            vitesse_fondu: 1.0 / FONDU_REPRISE_SECS,
            en_pause: false,
            en_victoire: false,
            baisse_indice: 0.0,
            airs_gagnes: Vec::new(),
            citer_prochain: false,
            phrases_jouees: 0,
        }
    }

    /// Univers actif du séquenceur.
    pub fn univers(&self) -> Univers {
        self.univers
    }

    /// Vrai si le mode nocturne est effectivement actif.
    pub fn est_soir(&self) -> bool {
        self.soir
    }

    /// Variante en cours (`Boucle` ou `Vagues`).
    pub fn variante(&self) -> Variante {
        self.variante
    }

    /// Voix actives configurées.
    pub fn voix_actives(&self) -> VoixActives {
        self.voix
    }

    /// Temps musical écoulé (secondes, figé en pause).
    pub fn temps(&self) -> f32 {
        self.temps
    }

    /// Nombre de phrases déjà lancées par la 1re voix.
    pub fn phrases_jouees(&self) -> u32 {
        self.phrases_jouees
    }

    /// Gain courant (fondu de pause/victoire × baisse d'indice de −3 dB : la voix s'écarte, elle ne disparaît pas).
    pub fn gain_courant(&self) -> f32 {
        let ind = if self.baisse_indice > 0.0 { GAIN_BAISSE_INDICE } else { 1.0 };
        self.fondu * ind
    }

    /// Volumes courants des deux bourdons bouclés (`[0.0, 0.0]` en variante `Vagues`).
    pub fn volumes_bourdon(&self) -> [f32; 2] {
        let g = self.gain_courant();
        [self.vol_bourdon[0] * g, self.vol_bourdon[1] * g]
    }

    /// Charge des airs déjà gagnés en excluant impérativement la grille à l'écran.
    pub fn charger_airs(&mut self, airs: &[AirGagne], id_grille_en_cours: Option<u64>) {
        self.airs_gagnes.clear();
        for a in airs {
            if Some(a.id) == id_grille_en_cours || a.degres.is_empty() {
                continue;
            }
            self.airs_gagnes.push(a.clone());
        }
        if self.airs_gagnes.len() > MAX_AIRS_GAGNES {
            let debut = self.airs_gagnes.len() - MAX_AIRS_GAGNES;
            self.airs_gagnes.drain(0..debut);
        }
    }

    /// Nombre d'airs gagnés retenus en mémoire.
    pub fn airs_retenus(&self) -> usize {
        self.airs_gagnes.len()
    }

    /// Indique si un air donné figure dans la mémoire du séquenceur.
    pub fn contient_air(&self, id: u64) -> bool {
        self.airs_gagnes.iter().any(|a| a.id == id)
    }

    /// Prépare le séquenceur pour une nouvelle grille (exclut son identifiant si présent).
    pub fn nouvelle_grille(&mut self, id_grille: Option<u64>) {
        if let Some(id) = id_grille {
            self.airs_gagnes.retain(|a| a.id != id);
        }
        self.en_victoire = false;
        self.cible_fondu = 1.0;
        self.vitesse_fondu = 1.0 / FONDU_REPRISE_SECS;
        self.citer_prochain = !self.airs_gagnes.is_empty();
        self.voix1.restantes = 0;
        self.voix1.attendre(self.temps + self.profil.premier_silence);
    }

    /// Met en pause ou reprend (arrêt en 0,3 s, aucune note émise en pause).
    pub fn on_pause(&mut self, pause: bool) {
        if pause == self.en_pause {
            return;
        }
        self.en_pause = pause;
        if pause {
            self.differees.clear();
            self.cible_fondu = 0.0;
            self.vitesse_fondu = 1.0 / FONDU_PAUSE_SECS;
        } else {
            self.cible_fondu = 1.0;
            self.vitesse_fondu = 1.0 / FONDU_REPRISE_SECS;
            // La voix revient tout de suite, où qu'elle en était.
            self.voix1.attendre(self.temps + REPRISE_VOIX_SECS);
        }
    }

    /// Signale la victoire : l'ambiance s'efface en 0,5 s pour laisser la grille jouer seule.
    pub fn on_victoire(&mut self) {
        self.en_victoire = true;
        self.differees.clear();
        self.voix1.restantes = 0;
        self.cible_fondu = 0.0;
        self.vitesse_fondu = 1.0 / FONDU_VICTOIRE_SECS;
    }

    /// Signale un indice : baisse l'ambiance de 6 dB pendant 2 s.
    pub fn on_indice(&mut self) {
        self.baisse_indice = DUREE_BAISSE_INDICE_SECS;
    }

    /// Signale une pose sur la ligne `degre` (jamais la justesse).
    ///
    /// Applique la courtoisie (0,5 s, une seule fois par note) et l'écho rare (3 poses sur 10, délai 6 s, retour à
    /// +1,5 s).
    pub fn on_pose(&mut self, degre: usize) {
        if self.en_pause || self.en_victoire {
            return;
        }
        let limite = self.temps + COURTOISIE_SECS;
        self.courtoisie_jusqua = limite;
        self.voix1.retarder(limite);

        // Écho rare : ne dépend que du geste, jamais de la justesse. Seulement s'il tient dans le silence en cours :
        // il ne repousse pas la phrase suivante.
        let echo = self.temps + RETARD_ECHO_POSE_SECS;
        if self.voix.premiere
            && self.voix1.restantes == 0
            && echo <= self.voix1.echeance
            && self.temps - self.derniere_reponse >= DELAI_ECHO_POSE_SECS
            && self.hasard.unite() < PROBA_ECHO_POSE
        {
            self.derniere_reponse = self.temps;
            let d = plier_dans_tessiture(degre as i32, self.profil.degre_min);
            let indice = INDICE_VOIX1_DEBUT + (d - self.profil.degre_min) as usize;
            self.differees.push((
                echo,
                NoteJouee {
                    indice,
                    volume: 0.48,
                    role: Role::Voix(Voix::Premiere),
                },
            ));
            self.voix1.retarder(echo + COURTOISIE_SECS);
        }
    }

    /// Fait avancer le séquenceur de `dt` secondes et renvoie les notes à lancer.
    pub fn avancer(&mut self, dt: f32) -> Vec<NoteJouee> {
        if dt <= 0.0 || !dt.is_finite() {
            return Vec::new();
        }

        // Mise à jour du fondu global (pause, victoire, reprise).
        let pas_fondu = self.vitesse_fondu * dt;
        let ecart = self.cible_fondu - self.fondu;
        self.fondu += ecart.clamp(-pas_fondu, pas_fondu);

        if self.baisse_indice > 0.0 {
            self.baisse_indice = (self.baisse_indice - dt).max(0.0);
        }

        // Aucune note émise en pause ou pendant la mélodie de victoire.
        if self.en_pause || self.en_victoire {
            return Vec::new();
        }

        self.temps += dt;
        let now = self.temps;
        let gain_global = self.gain_courant();
        let mut out = Vec::new();

        // 1. Notes différées (écho final de phrase, réponse à une pose, seconde texture).
        let mut restantes_diff = Vec::new();
        for (t, mut ev) in self.differees.drain(..) {
            if t <= now {
                ev.volume *= gain_global;
                out.push(ev);
            } else {
                restantes_diff.push((t, ev));
            }
        }
        self.differees = restantes_diff;

        // 2. Harmonie et bourdon : nouvel accord toutes les 45 à 110 s.
        if now >= self.prochain_accord && !self.grande_pause {
            self.accord = 1 - self.accord;
            if self.variante == Variante::Boucle {
                self.cible_bourdon = if self.accord == 0 { [1.0, 0.0] } else { [0.0, 1.0] };
            }
            self.prochain_accord = now + self.hasard.entre(self.profil.accord_min, self.profil.accord_max);
        }

        match self.variante {
            Variante::Boucle => {
                let pas = dt / FONDU_ACCORD_SECS;
                for k in 0..2 {
                    let d = self.cible_bourdon[k] - self.vol_bourdon[k];
                    self.vol_bourdon[k] += d.clamp(-pas, pas);
                }
            }
            Variante::Vagues => {
                self.vol_bourdon = [0.0, 0.0];
                if !self.grande_pause && now >= self.prochaine_vague {
                    let vol = self.hasard.entre(self.profil.vague_vol_min, self.profil.vague_vol_max)
                        * gain_global;
                    out.push(NoteJouee {
                        indice: self.accord,
                        volume: vol,
                        role: Role::Bourdon,
                    });
                    self.prochaine_vague = now + self.hasard.entre(self.profil.vague_min, self.profil.vague_max);
                }
            }
        }

        // 3. 1re voix : phrases sans battue, entrecoupées de courts silences (jamais plus de 5 s entre deux notes).
        if self.voix.premiere {
            if self.voix1.restantes == 0 && now >= self.voix1.silence_jusqua {
                self.demarrer_phrase_voix1(now);
            }
            if self.voix1.restantes > 0 && now >= self.voix1.prochaine_note {
                self.jouer_note_voix1(now, gain_global, &mut out);
            }
        }

        // 4. Textures ponctuelles sur horloge indépendante, hors phrase et hors pose.
        if now >= self.prochaine_texture {
            if !self.grande_pause && self.voix1.restantes == 0 && now >= self.courtoisie_jusqua {
                self.jouer_texture(now, gain_global, &mut out);
                self.prochaine_texture = now + self.profil.tex_base * self.hasard.entre(0.7, 1.3);
            } else if !self.grande_pause && !self.est_pre(false) {
                // Reporte légèrement pour entrer dans l'espace calme juste après la phrase.
                self.prochaine_texture = now + self.hasard.entre(2.5, 4.5);
            } else {
                self.prochaine_texture = now + self.profil.tex_base * self.hasard.entre(0.7, 1.3);
            }
        }

        out
    }

    /// Déclenche une texture propre à l'univers et éventuellement une réponse différée.
    fn jouer_texture(&mut self, now: f32, gain_global: f32, out: &mut Vec<NoteJouee>) {
        let mut k = self.hasard.indice(NB_TEXTURES);
        if !self.est_pre(false) && Some(k) == self.derniere_texture {
            k = (k + 1) % NB_TEXTURES;
        }
        self.derniere_texture = Some(k);

        let vol = self.hasard.entre(self.profil.tex_vol_min, self.profil.tex_vol_max) * gain_global;
        out.push(NoteJouee {
            indice: INDICE_TEXTURE_DEBUT + k,
            volume: vol,
            role: Role::Texture,
        });

        // Seconde texture en réponse : pour le Pré de soir, deux grillons se répondent (jamais deux chouettes).
        let autoriser_double = !(self.est_pre(true) && k == 2);
        if autoriser_double && self.hasard.unite() < self.profil.tex_double_proba {
            let k2 = if self.est_pre(true) {
                1 - k
            } else {
                (k + 1) % NB_TEXTURES
            };
            self.differees.push((
                now + self.profil.tex_double_retard,
                NoteJouee {
                    indice: INDICE_TEXTURE_DEBUT + k2,
                    volume: 0.55,
                    role: Role::Texture,
                },
            ));
        }
    }

    /// Lance une nouvelle phrase de la 1re voix (générée ou citant un air déjà gagné).
    fn demarrer_phrase_voix1(&mut self, now: f32) {
        if self.grande_pause {
            self.grande_pause = false;
            self.cible_bourdon[self.accord] = 1.0;
        }

        let deg_min = self.profil.degre_min;
        let deg_max = deg_min + NB_NOTES_VOIX1 as i32 - 1;

        // Une phrase sur trois (ou la première après une victoire) cite un air déjà gagné.
        let doit_citer = !self.airs_gagnes.is_empty()
            && (self.citer_prochain || self.hasard.unite() < (1.0 / 3.0));
        if doit_citer {
            let idx_air = if self.citer_prochain {
                self.airs_gagnes.len() - 1
            } else {
                self.hasard.indice(self.airs_gagnes.len())
            };
            self.citer_prochain = false;
            let nb_cible = 4 + self.hasard.indice(3); // 4 à 6 notes
            let degres_air = &self.airs_gagnes[idx_air].degres;
            let len_cit = nb_cible.min(degres_air.len());
            let max_dep = degres_air.len().saturating_sub(len_cit);
            let dep = if max_dep > 0 { self.hasard.indice(max_dep + 1) } else { 0 };

            self.voix1.notes_prevues.clear();
            for &d in &degres_air[dep..dep + len_cit] {
                self.voix1.notes_prevues.push(plier_dans_tessiture(d as i32, deg_min));
            }
            self.voix1.index_prevue = 0;
            self.voix1.en_citation = true;
            self.voix1.longueur_phrase = len_cit;
            self.voix1.restantes = len_cit;
            self.voix1.sommet = len_cit / 2;
            self.voix1.arche = true;
            self.voix1.prochaine_note = now;
            self.phrases_jouees += 1;
            return;
        }

        self.voix1.notes_prevues.clear();
        self.voix1.index_prevue = 0;
        self.voix1.en_citation = false;

        if self.variante == Variante::Vagues && self.profil.style == StylePhrase::Emboite {
            let cibles = if self.accord == 0 {
                self.profil.cibles_accord0
            } else {
                self.profil.cibles_accord1
            };
            let motif = generer_phrase_emboitee(
                &mut self.hasard,
                deg_min,
                deg_max,
                cibles,
                self.profil.proba_fin_stable,
            );
            let len = motif.len();
            self.voix1.notes_prevues = motif;
            self.voix1.longueur_phrase = len;
            self.voix1.restantes = len;
            self.voix1.sommet = len / 2;
            self.voix1.arche = true;
            self.voix1.prochaine_note = now;
            self.phrases_jouees += 1;
            return;
        }

        let span = self.profil.phrase_max - self.profil.phrase_min + 1;
        let len = self.profil.phrase_min + self.hasard.indice(span);
        self.voix1.longueur_phrase = len;
        self.voix1.restantes = len;
        if self.variante == Variante::Vagues {
            self.voix1.arche = self.hasard.unite() < 0.75;
            self.voix1.sommet = if len <= 3 { 1 } else { 1 + self.hasard.indice(len - 2) };
            self.voix1.degre = match self.profil.style {
                StylePhrase::Arche => {
                    if self.voix1.arche {
                        deg_min + self.hasard.indice(6) as i32
                    } else {
                        (deg_min + 3 + self.hasard.indice(5) as i32).min(deg_max)
                    }
                }
                StylePhrase::Derive | StylePhrase::Zen | StylePhrase::Emboite => {
                    deg_min + self.hasard.indice(NB_NOTES_VOIX1) as i32
                }
            };
        }
        self.voix1.prochaine_note = now;
        self.phrases_jouees += 1;
    }

    /// Joue la note courante de la phrase et prépare la suivante ou le silence.
    fn jouer_note_voix1(&mut self, now: f32, gain_global: f32, out: &mut Vec<NoteJouee>) {
        let idx_note = self.voix1.longueur_phrase - self.voix1.restantes;
        let est_derniere = self.voix1.restantes == 1;
        let a_prevue = self.voix1.index_prevue < self.voix1.notes_prevues.len();

        if a_prevue {
            self.voix1.degre = self.voix1.notes_prevues[self.voix1.index_prevue];
            self.voix1.index_prevue += 1;
        } else {
            self.choisir_degre_voix1(idx_note, est_derniere);
        }

        let vol_base = self.hasard.entre(self.profil.note_vol_min, self.profil.note_vol_max);
        let vol = match self.variante {
            Variante::Boucle => vol_base,
            Variante::Vagues => {
                let denom = self.voix1.longueur_phrase.max(2) as f32;
                let dist = (idx_note as f32 - self.voix1.sommet as f32).abs() / denom;
                vol_base * (1.0 - 0.25 * dist.clamp(0.0, 1.0))
            }
        };

        let indice = INDICE_VOIX1_DEBUT + (self.voix1.degre - self.profil.degre_min) as usize;
        out.push(NoteJouee {
            indice,
            volume: vol * gain_global,
            role: Role::Voix(Voix::Premiere),
        });

        self.voix1.restantes -= 1;
        if self.voix1.restantes == 0 {
            if self.profil.echo_gain > 0.0 {
                self.differees.push((
                    now + self.profil.echo_retard,
                    NoteJouee {
                        indice,
                        volume: vol * self.profil.echo_gain,
                        role: Role::Voix(Voix::Premiere),
                    },
                ));
            }
            self.planifier_silence(now);
        } else {
            let delai = if self.voix1.en_citation {
                self.hasard.entre(
                    self.profil.note_esp_min.max(1.10),
                    self.profil.note_esp_max.max(1.85),
                )
            } else {
                match self.variante {
                    Variante::Boucle => self.hasard.entre(1.00, 1.75),
                    Variante::Vagues => {
                        if self.profil.style == StylePhrase::Emboite
                            && idx_note + 1 == self.voix1.longueur_phrase / 2
                        {
                            // Courte respiration entre la première cellule et sa réponse.
                            self.hasard.entre(1.38, 1.82)
                        } else {
                            let base = self
                                .hasard
                                .entre(self.profil.note_esp_min, self.profil.note_esp_max);
                            if idx_note == self.voix1.sommet { base + 0.18 } else { base }
                        }
                    }
                }
            };
            self.voix1.attendre(now + delai);
        }
    }

    /// Choisit le prochain degré de la 1re voix, dans la tessiture de l'univers.
    fn choisir_degre_voix1(&mut self, idx_note: usize, est_derniere: bool) {
        let deg_min = self.profil.degre_min;
        let deg_max = deg_min + NB_NOTES_VOIX1 as i32 - 1;
        match self.variante {
            Variante::Boucle => {
                let pas_possibles = [-3, -2, -1, -1, 1, 1, 2, 3];
                let pas = pas_possibles[self.hasard.indice(pas_possibles.len())];
                let cand = (self.voix1.degre + pas).clamp(deg_min, deg_max);
                self.voix1.degre = if cand == self.voix1.degre {
                    (self.voix1.degre - pas).clamp(deg_min, deg_max)
                } else {
                    cand
                };
                if est_derniere && self.hasard.unite() < 0.65 {
                    let cibles = if self.accord == 0 { [5, 8, 3] } else { [4, 5, 8] };
                    self.voix1.degre = cibles[self.hasard.indice(cibles.len())];
                }
            }
            Variante::Vagues => {
                if idx_note > 0 {
                    let pas = match self.profil.style {
                        StylePhrase::Arche | StylePhrase::Emboite => {
                            let liste = if self.voix1.arche {
                                if idx_note <= self.voix1.sommet {
                                    [1, 2, 3, -1]
                                } else {
                                    [-1, -2, -3, 1]
                                }
                            } else {
                                [-1, -2, -3, 1]
                            };
                            liste[self.hasard.indice(liste.len())]
                        }
                        StylePhrase::Derive => {
                            // Grands intervalles spatiaux.
                            let liste = [-4, -3, -2, -1, 1, 2, 3, 4];
                            liste[self.hasard.indice(liste.len())]
                        }
                        StylePhrase::Zen => {
                            // Quintes, octaves et pas sobres de bol chantant.
                            let liste = [-5, -3, -2, -1, 2, 3, 5, 1];
                            liste[self.hasard.indice(liste.len())]
                        }
                    };
                    let cand = (self.voix1.degre + pas).clamp(deg_min, deg_max);
                    self.voix1.degre = if cand == self.voix1.degre {
                        (self.voix1.degre - pas.signum()).clamp(deg_min, deg_max)
                    } else {
                        cand
                    };
                }
                if est_derniere && self.hasard.unite() < self.profil.proba_fin_stable {
                    let cibles = if self.accord == 0 {
                        self.profil.cibles_accord0
                    } else {
                        self.profil.cibles_accord1
                    };
                    self.voix1.degre = cibles[self.hasard.indice(cibles.len())].clamp(deg_min, deg_max);
                }
            }
        }
    }

    /// Choisit le silence après la fin d'une phrase : court (l'ancienne variante `Boucle` garde ses grandes pauses).
    fn planifier_silence(&mut self, now: f32) {
        if self.variante == Variante::Vagues {
            let silence = self.hasard.entre(self.profil.silence_min, self.profil.silence_max);
            self.voix1.attendre(now + silence);
            return;
        }
        self.voix1.phrases_sans_pause += 1;
        self.grande_pause = !self.voix1.apres_grande_pause
            && (self.voix1.phrases_sans_pause >= 5 || self.hasard.unite() < 0.36);
        self.voix1.apres_grande_pause = self.grande_pause;
        let silence = if self.grande_pause {
            self.voix1.phrases_sans_pause = 0;
            self.cible_bourdon = [0.0, 0.0];
            self.hasard.entre(32.0, 66.0)
        } else {
            self.hasard.entre(6.0, 20.0)
        };
        self.voix1.attendre(now + silence);
    }
}

// ---------------------------------------------------------------------------------------------------
// Outils purs de mesure et de rendu hors jeu
// ---------------------------------------------------------------------------------------------------

/// Mesures objectives sur un tampon audio mono.
#[derive(Clone, Copy, Debug)]
pub struct MesuresAudio {
    pub crete: f32,
    pub rms_db: f32,
    pub composante_continue: f32,
    /// Part des fenêtres de 1 s sous −50 dBFS.
    pub part_silence: f32,
    pub a_nan: bool,
}

/// Mesure la crête, le niveau RMS, la composante continue, le silence et la validité numérique.
pub fn mesurer_audio(echantillons: &[f32]) -> MesuresAudio {
    if echantillons.is_empty() {
        return MesuresAudio {
            crete: 0.0,
            rms_db: -120.0,
            composante_continue: 0.0,
            part_silence: 1.0,
            a_nan: false,
        };
    }
    let mut crete = 0.0f32;
    let mut somme = 0.0f64;
    let mut somme_carre = 0.0f64;
    let mut a_nan = false;
    for &v in echantillons {
        if !v.is_finite() {
            a_nan = true;
            continue;
        }
        let av = v.abs();
        if av > crete {
            crete = av;
        }
        let vd = v as f64;
        somme += vd;
        somme_carre += vd * vd;
    }
    let n = echantillons.len() as f64;
    let rms = (somme_carre / n).sqrt();
    let rms_db = if rms > 1e-12 { 20.0 * (rms as f32).log10() } else { -120.0 };
    let dc = (somme / n) as f32;

    // Fenêtres d'une seconde : silence sous −50 dBFS.
    let seuil = 10.0f64.powf(-50.0 / 20.0);
    let fen = FREQ_ECH as usize;
    let mut total_fen = 0usize;
    let mut silencieuses = 0usize;
    for bloc in echantillons.chunks(fen) {
        total_fen += 1;
        let sc: f64 = bloc.iter().map(|&v| (v as f64) * (v as f64)).sum();
        let r = (sc / bloc.len() as f64).sqrt();
        if r < seuil {
            silencieuses += 1;
        }
    }
    let part_silence = silencieuses as f32 / total_fen.max(1) as f32;

    MesuresAudio {
        crete,
        rms_db,
        composante_continue: dc,
        part_silence,
        a_nan,
    }
}

/// Raccord d'une boucle : `(saut entre fin et début, plus grand pas interne)`.
pub fn raccord_boucle(ech: &[f32]) -> (f32, f32) {
    if ech.len() < 2 {
        return (0.0, 0.0);
    }
    let saut = (ech[0] - ech[ech.len() - 1]).abs();
    let max_pas = ech.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    (saut, max_pas)
}

/// Rend l'ambiance seule sur `secs` secondes (à `fps` images par seconde), à plein (dernier étage, 3e cran), pour
/// tests ou mesures.
pub fn rendre_ambiance_seule(banque: &Banque, secs: f32, fps: f32, graine: u32) -> Vec<f32> {
    let len = n_ech(secs);
    let mut mix = vec![0.0f32; len];
    let mut seq = if let Some(base) = banque.base {
        Sequenceur::de_base_avec(base, banque.univers, banque.grandeur, graine)
    } else if banque.variante == Variante::Boucle {
        Sequenceur::new(Variante::Boucle, graine)
    } else {
        Sequenceur::pour(banque.univers, banque.soir, graine)
    };
    let mut actives: Vec<(usize, usize, f32)> = Vec::new();
    let mut pos_bourdon = [0usize; 2];
    let mut i0 = 0usize;
    let mut trame = 0usize;

    while i0 < len {
        trame += 1;
        let fin = (((trame as f64) * (FREQ_ECH as f64) / (fps as f64)).round() as usize).min(len);
        let dt = (fin - i0) as f32 / FREQ_ECH as f32;
        for ev in seq.avancer(dt) {
            if ev.indice < banque.echantillons.len() {
                actives.push((ev.indice, 0, ev.volume));
            }
        }
        let vols_b = seq.volumes_bourdon();
        for k in 0..2 {
            let v = vols_b[k] * 0.9;
            let d = &banque.echantillons[k];
            for sample in &mut mix[i0..fin] {
                if v > 0.0 {
                    *sample += d[pos_bourdon[k]] * v;
                }
                pos_bourdon[k] = (pos_bourdon[k] + 1) % d.len();
            }
        }
        for voix in &mut actives {
            let s = &banque.echantillons[voix.0];
            for sample in &mut mix[i0..fin] {
                if voix.1 < s.len() {
                    *sample += s[voix.1] * voix.2;
                    voix.1 += 1;
                }
            }
        }
        actives.retain(|v| v.1 < banque.echantillons[v.0].len());
        i0 = fin;
    }

    mix
}

// ---------------------------------------------------------------------------------------------------
// Tests unitaires
// ---------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------
// La montée (`docs/idees/musique_evolutive/verdict.md`) : du silence à la victoire, au fil des pièces posées
// ---------------------------------------------------------------------------------------------------

/// Les étages de la montée : 0 l'ouverture, 1 le premier geste, 2 la première pièce (ou après 90 s), 3 le pouls (au
/// tiers des pièces), 4 tout à plein (aux deux tiers).
///
/// La voix, elle, joue dès l'ouverture et toujours aussi fort (retour du propriétaire, 24/12/2026) : ce sont les
/// bourdons, les textures et le pouls qui montent.
///
/// Seules comptent les pièces posées par le joueur (jamais la solution, ni la justesse, ni les croix, ni la
/// vitesse) : `poses` sur `total`. Réfléchir ne fait jamais rien baisser.
pub fn etage(geste: bool, poses: u32, total: u32, secs: f32) -> u8 {
    if !geste && poses == 0 {
        return 0;
    }
    let total = total.max(1);
    if poses * 3 >= total * 2 {
        4
    } else if poses * 3 >= total {
        3
    } else if poses > 0 || secs >= 90.0 {
        2
    } else {
        1
    }
}

/// Le volume du fond (bourdons, textures, pouls) à chaque étage.
pub const GAINS_ETAGES: [f32; 5] = [0.35, 0.35, 0.55, 0.8, 1.0];

/// Le volume d'une note du séquenceur quand le fond est à `montee` : la voix n'en dépend pas.
pub fn volume_note(note: &NoteJouee, montee: f32) -> f32 {
    match note.role {
        Role::Voix(_) => note.volume,
        _ => note.volume * montee,
    }
}

/// Le volume de chaque note du bouquet de victoire : l'accord reste sous la mélodie de la grille.
pub const VOLUME_BOUQUET: f32 = 0.25;

/// Ce que la musique sait de la partie, à une image.
#[derive(Clone, Copy, Debug, Default)]
pub struct Partie {
    /// Rien ne doit sonner : pause, rideau du défi, leçon.
    pub arret: bool,
    /// La grille est finie.
    pub finie: bool,
    /// Une croix ou une pièce est sur la grille.
    pub geste: bool,
    /// Les pièces posées, sur toutes celles de la grille.
    pub poses: u32,
    pub total: u32,
    /// Le temps de jeu (s).
    pub secs: f32,
    /// L'horloge du pouls (s), qui ne s'arrête jamais.
    pub t: f32,
    /// La banque est chargée.
    pub prete: bool,
}

/// Ce que la musique lance à une image : des volumes d'avant le réglage du joueur.
#[derive(Clone, Debug, Default)]
pub struct Image {
    /// `(indice dans la banque, volume)`.
    pub notes: Vec<(usize, f32)>,
    /// Une mesure de pouls.
    pub pouls: Option<f32>,
    /// Le fond qui joue encore passe à cette part de son volume.
    pub fondu: Option<f32>,
}

/// La musique d'une partie : elle joue dès l'ouverture, et son fond monte au fil des pièces posées.
#[derive(Clone, Debug)]
pub struct Musique {
    pub seq: Sequenceur,
    pouls: Pouls,
    /// La montée du fond (elle suit l'étage : vite en montant, lentement en descendant).
    montee: f32,
    /// Un premier geste a eu lieu.
    geste: bool,
    /// L'arrêt est signalé au séquenceur.
    arret: bool,
    /// Le fondu de ce qui joue encore, en pause et à la fin de la grille (1 : plein).
    fondu: f32,
}

impl Musique {
    pub fn new(seq: Sequenceur, graine: u32) -> Self {
        Self { seq, pouls: Pouls::new(graine), montee: GAINS_ETAGES[0], geste: false, arret: false, fondu: 1.0 }
    }

    /// Une image de `dt` secondes.
    pub fn image(&mut self, dt: f32, p: Partie) -> Image {
        let mut out = Image::default();
        if p.arret != self.arret {
            self.seq.on_pause(p.arret);
            self.arret = p.arret;
        }
        // En pause et à la fin de la grille, ce qui joue encore (bourdons, textures, pouls : de 3 à 8 s)
        // s'éteint en 1,5 s.
        if p.arret || p.finie {
            if self.fondu > 0.0 {
                self.fondu = (self.fondu - dt / 1.5).max(0.0);
                out.fondu = Some(self.fondu);
            }
        } else {
            self.fondu = 1.0;
        }
        self.geste |= p.geste;
        let e = etage(self.geste, p.poses, p.total, p.secs);
        self.montee = suivre_gain(self.montee, e, dt);
        if !p.prete || p.finie {
            return out;
        }
        // Une note garde jusqu'au bout le volume qu'elle a en commençant : elle prend tout de suite celui de
        // l'étage atteint (la montée ne fait que descendre lentement après une annulation).
        let montee = self.montee.max(GAINS_ETAGES[(e as usize).min(4)]);
        out.notes = self.seq.avancer(dt).iter().map(|n| (n.indice, volume_note(n, montee))).collect();
        if self.pouls.avancer(p.t, e >= 3 && !p.arret) {
            // Le pouls suit la baisse de l'indice et les fondus du séquenceur, comme les autres voix.
            out.pouls = Some(0.9 * montee * self.seq.gain_courant());
        }
        out
    }
}

/// Le gain qui suit l'étage : il monte vite (en 1 s) et descend lentement (en 10 s : une annulation ne fait
/// pas tomber la musique).
pub fn suivre_gain(gain: f32, etage: u8, dt: f32) -> f32 {
    let cible = GAINS_ETAGES[(etage as usize).min(4)];
    if cible > gain {
        (gain + dt).min(cible)
    } else {
        (gain - dt * 0.1).max(cible)
    }
}

/// Le tempo du pouls (battements par minute), le même pour tous les univers : lent, il n'accélère jamais.
pub const TEMPO_POULS: f32 = 80.0;

/// Le pouls : une mesure de huit croches pincées, douces et graves, dans la gamme de l'univers (sans aucun
/// bruit : un bruit blanc sur les temps sonnait comme un tic stressant). Le rythme est exact dans le son
/// lui-même ; le moteur n'a qu'à le lancer.
pub fn figure_pouls(base_hz: f32) -> Vec<f32> {
    let croche = 60.0 / TEMPO_POULS / 2.0;
    let total = n_ech(croche * 8.0 + 0.3);
    let mut out = vec![0.0f32; total];
    // Degrés sous les poses : la tonique grave, la tierce, la quinte.
    let motif: [(i32, f32); 8] = [(-5, 1.0), (-3, 0.55), (-2, 0.7), (-3, 0.5), (-5, 0.85), (-3, 0.55), (-2, 0.65), (-4, 0.45)];
    // Les univers aigus (Atelier, Flotte) descendent d'une octave pour rester sous les poses.
    let base = if base_hz > 400.0 { base_hz * 0.5 } else { base_hz };
    for (k, &(deg, acc)) in motif.iter().enumerate() {
        let hz = degre_hz(base, deg);
        let d0 = n_ech(k as f32 * croche);
        let mut ph = 0.0f32;
        for i in 0..n_ech(0.55) {
            let t = i as f32 / FREQ_ECH as f32;
            ph += hz / FREQ_ECH as f32;
            let att = (t / 0.012).min(1.0);
            // Les octaves font la part qu'un téléphone rend ; elles s'éteignent plus vite que le grave.
            let octaves = 0.35 * (ph * 2.0 * TAU).sin() + 0.55 * (ph * 4.0 * TAU).sin();
            let v = (0.3 * (ph * TAU).sin() + octaves * (-t * 4.0).exp()) * att * (-t * 5.5).exp();
            if let Some(o) = out.get_mut(d0 + i) {
                *o += v * acc * 0.30;
            }
        }
    }
    let len = out.len();
    let f = n_ech(0.03);
    for (i, o) in out.iter_mut().enumerate() {
        if i + f > len {
            *o *= (len - i) as f32 / f as f32;
        }
    }
    let gain = 10.0f32.powf((NIVEAU_POULS - niveau_telephone(&out)) / 20.0);
    out.iter_mut().for_each(|v| *v *= gain);
    out
}

/// Quand lancer le pouls : par bouffées de trois à cinq mesures, séparées de deux à quatre mesures de silence
/// (jamais un battement continu).
#[derive(Clone, Debug)]
pub struct Pouls {
    hasard: Hasard,
    /// L'instant (temps de la partie) de la prochaine mesure.
    prochaine: f32,
    /// Les mesures qui restent dans la bouffée en cours.
    reste: u8,
}

impl Pouls {
    pub fn new(graine: u32) -> Pouls {
        Pouls { hasard: Hasard::new(graine ^ 0x5EED_0001), prochaine: -1.0, reste: 0 }
    }

    /// À l'instant `t` : vrai s'il faut lancer une mesure maintenant. `actif` : l'étage du pouls est atteint.
    pub fn avancer(&mut self, t: f32, actif: bool) -> bool {
        let mesure = 60.0 / TEMPO_POULS * 4.0;
        if !actif {
            self.prochaine = -1.0;
            self.reste = 0;
            return false;
        }
        if self.prochaine < 0.0 {
            // Le pouls arrive après une mesure de silence.
            self.prochaine = t + mesure;
            self.reste = 3 + self.hasard.indice(3) as u8;
            return false;
        }
        if t < self.prochaine {
            return false;
        }
        if self.reste > 0 {
            self.reste -= 1;
            self.prochaine += mesure;
            true
        } else {
            // Une respiration de deux à quatre mesures, puis une nouvelle bouffée.
            self.prochaine += mesure * (2 + self.hasard.indice(3)) as f32;
            self.reste = 3 + self.hasard.indice(3) as u8;
            false
        }
    }
}

/// Le bouquet de victoire : trois notes de la 1re voix en accord (indices dans la banque), sous la mélodie de
/// la grille. Elles s'éteignent seules avant la première étoile.
///
/// L'accord est quinte, tonique, tierce (degrés ≡ 3, 0, 2 modulo 5 dans la pentatonique de l'univers), pris
/// dans la tessiture de la voix de chaque banque : un cran au-dessus de sa note la plus grave quand il y tient
/// (Pré : Mi4, La4, Do♯5), sinon dès sa note la plus grave.
pub fn bouquet(banque: &Banque) -> [usize; 3] {
    let (bas, haut) = (banque.degre_voix1_min, banque.degre_voix1_max());
    let quinte_des = |depuis: i32| depuis + (3 - depuis).rem_euclid(5);
    let d = [bas + 1, bas].into_iter().map(quinte_des).find(|&d| d + 4 <= haut).unwrap_or(bas);
    [banque.indice_voix1(d), banque.indice_voix1(d + 2), banque.indice_voix1(d + 4)]
}

#[cfg(test)]
mod tests_montee {
    use super::*;

    #[test]
    fn les_etages_suivent_les_pieces() {
        assert_eq!(etage(false, 0, 9, 500.0), 0);
        assert_eq!(etage(true, 0, 9, 10.0), 1);
        assert_eq!(etage(true, 0, 9, 95.0), 2);
        assert_eq!(etage(true, 1, 9, 0.0), 2);
        assert_eq!(etage(true, 3, 9, 0.0), 3);
        assert_eq!(etage(true, 6, 9, 0.0), 4);
        assert_eq!(etage(true, 9, 9, 0.0), 4);
        // Une 5×5 : 2 pièces font le tiers, 4 les deux tiers.
        assert_eq!(etage(true, 2, 5, 0.0), 3);
        assert_eq!(etage(true, 4, 5, 0.0), 4);
    }

    #[test]
    fn le_gain_monte_vite_et_descend_lentement() {
        let mut g = 0.0;
        for _ in 0..60 {
            g = suivre_gain(g, 4, 1.0 / 60.0);
        }
        assert!((g - 1.0).abs() < 1e-3);
        let g2 = suivre_gain(g, 2, 1.0);
        assert!(g2 > 0.85, "descend lentement : {g2}");
    }

    /// Les musiques qu'une partie peut jouer : la harpe de base et la musique propre, dans chaque univers.
    fn musiques_du_jeu() -> Vec<(Option<Base>, Univers)> {
        [Some(BASE_CHOISIE), None].into_iter().flat_map(|b| Univers::TOUS.map(|u| (b, u))).collect()
    }

    fn musique(base: Option<Base>, u: Univers, graine: u32) -> Musique {
        Musique::new(base.map_or_else(|| Sequenceur::pour(u, false, graine), |b| Sequenceur::de_base(b, u, graine)), graine)
    }

    fn banque(base: Option<Base>, u: Univers) -> Banque {
        base.map_or_else(|| Banque::pour(u, false), |b| Banque::de_base(b, u))
    }

    fn est_voix(indice: usize) -> bool {
        (INDICE_VOIX1_DEBUT..INDICE_TEXTURE_DEBUT).contains(&indice)
    }

    /// Une partie de `duree` secondes, une pièce aux instants `poses`, en pause aux instants `pauses` (début, fin),
    /// un indice toutes les 12 s si `indices` : les `(temps de jeu, indice, volume)` lancés.
    fn partie(m: &mut Musique, duree: f32, poses: &[f32], pauses: &[(f32, f32)], indices: bool) -> Vec<(f32, usize, f32)> {
        const DT: f32 = 1.0 / 60.0;
        let (mut t, mut secs, mut faites, mut out) = (0.0f32, 0.0f32, 0usize, Vec::new());
        while secs < duree {
            let arret = pauses.iter().any(|&(a, b)| t >= a && t < b);
            while !arret && faites < poses.len() && secs >= poses[faites] {
                m.seq.on_pose(faites * 3 % 9);
                faites += 1;
            }
            if indices && !arret && (secs / 12.0) as u32 != ((secs + DT) / 12.0) as u32 {
                m.seq.on_indice();
            }
            let i = m.image(DT, Partie { arret, geste: faites > 0, poses: faites as u32, total: poses.len() as u32, secs, t, prete: true, ..Default::default() });
            assert!(!arret || (i.notes.is_empty() && i.pouls.is_none()), "un son en pause");
            out.extend(i.notes.into_iter().map(|(k, v)| (secs, k, v)));
            t += DT;
            secs += if arret { 0.0 } else { DT };
        }
        out
    }

    /// Commande du 24/12/2026 : la première note avant 3 s, sans attendre un geste, puis jamais plus de 5 s entre
    /// deux notes, quelle que soit la façon de jouer.
    #[test]
    fn la_voix_joue_des_l_ouverture_et_ne_se_tait_jamais() {
        let facile = [15.0f32, 24.0, 32.0, 40.0, 47.0, 54.0];
        let vite: Vec<f32> = (0..220).map(|k| 1.0 + 0.4 * k as f32).collect();
        let pauses = [(8.0f32, 12.0f32), (20.0, 21.0), (41.0, 60.0)];
        for (base, u) in musiques_du_jeu() {
            for graine in 1..=25u32 {
                let cas: [(&str, &[f32], &[(f32, f32)], bool); 5] =
                    [("sans toucher", &[], &[], false), ("facile", &facile, &[], false), ("vite", &vite, &[], false), ("pauses", &facile, &pauses, false), ("indices", &facile, &[], true)];
                for (nom, poses, pauses, indices) in cas {
                    let lances = partie(&mut musique(base, u, graine), 90.0, poses, pauses, indices);
                    // L'écho d'une fin de phrase, tout bas, ne comble pas un silence.
                    let notes: Vec<f32> = lances.iter().filter(|n| est_voix(n.1) && n.2 >= 0.3).map(|n| n.0).collect();
                    assert!(notes[0] < 3.0, "{base:?} {u:?} {nom} graine {graine} : première note à {:.1} s", notes[0]);
                    let trou = notes.windows(2).map(|w| w[1] - w[0]).fold(90.0 - notes[notes.len() - 1], f32::max);
                    assert!(trou <= 5.0, "{base:?} {u:?} {nom} graine {graine} : {trou:.1} s sans une note");
                }
            }
        }
    }

    /// Même commande : chaque note de la voix s'entend d'un téléphone, à 8 dB près la même du début à la fin (de -25 à
    /// -17 dB avant le réglage du volume). C'est le fond qui monte avec les pièces, pas la voix. Les crans se
    /// distinguent, et le 1er reste devant l'ancienne musique, qu'on n'entendait pas (-54 à -48 dB au 2e cran).
    #[test]
    fn la_voix_s_entend_d_un_telephone_et_le_fond_monte() {
        let db = |v: f32| 20.0 * v.log10();
        assert!(db(GAINS_CRANS[3] / GAINS_CRANS[2]) >= 6.0 && db(GAINS_CRANS[2] / GAINS_CRANS[1]) >= 6.0 && GAINS_CRANS[0] == 0.0);
        let poses: Vec<f32> = (0..9).map(|k| 20.0 + 8.0 * k as f32).collect();
        for (base, u) in musiques_du_jeu() {
            let b = banque(base, u);
            let niveaux: Vec<f32> = b.echantillons.iter().map(|e| niveau_telephone(e)).collect();
            let (mut debut, mut fin) = (Vec::new(), Vec::new());
            for graine in 1..=8 {
                for (t, k, v) in partie(&mut musique(base, u, graine), 100.0, &poses, &[], false) {
                    if est_voix(k) && v >= 0.3 {
                        let n = niveaux[k] + db(v);
                        assert!((-25.0..=-17.0).contains(&n), "{base:?} {u:?} à {t:.0} s : {n:.1} dB");
                        assert!(n + db(GAINS_CRANS[1]) > -54.0, "{base:?} {u:?} au 1er cran : {:.1} dB", n + db(GAINS_CRANS[1]));
                    } else if !est_voix(k) && t < 20.0 {
                        debut.push(v);
                    } else if !est_voix(k) && t > 75.0 {
                        fin.push(v);
                    }
                }
            }
            let moyenne = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
            assert!(moyenne(&fin) > 1.8 * moyenne(&debut), "{base:?} {u:?} : le fond passe de {:.2} à {:.2}", moyenne(&debut), moyenne(&fin));
        }
    }

    /// Ce que la caisse ajoute aux notes reste doux : au-dessus de 1,5 kHz, là où un son devient dur, il y a au moins
    /// 9 dB de moins que dans la note.
    #[test]
    fn la_voix_reste_douce() {
        for (base, u) in musiques_du_jeu() {
            let b = banque(base, u);
            for k in INDICE_VOIX1_DEBUT..INDICE_TEXTURE_DEBUT {
                let e = &b.echantillons[k];
                // Ce qui reste au-dessus de 1,5 kHz (deux passe-haut simples, comme le modèle du téléphone).
                let a = (-TAU * 1500.0 / FREQ_ECH as f32).exp();
                let mut v = e.clone();
                for _ in 0..2 {
                    let (mut px, mut py) = (0.0f32, 0.0f32);
                    for s in v.iter_mut() {
                        let y = a * (py + *s - px);
                        (px, py) = (*s, y);
                        *s = y;
                    }
                }
                assert!(niveau_fort(&v) < niveau_fort(e) - 9.0, "{base:?} {u:?} note {k} : {:.1} dB d'aigu sur {:.1}", niveau_fort(&v), niveau_fort(e));
                assert!(mesurer_audio(e).crete < 0.7);
            }
        }
    }

    #[test]
    fn le_pouls_respire() {
        let mut p = Pouls::new(7);
        let mut lances = 0;
        let mut t = 0.0;
        while t < 120.0 {
            if p.avancer(t, true) {
                lances += 1;
            }
            t += 1.0 / 60.0;
        }
        // 120 s = 40 mesures ; des bouffées de 3 à 5 mesures et des silences de 2 à 4 : ni rien, ni tout.
        assert!((10..=30).contains(&lances), "{lances} mesures lancées");
        assert!(!Pouls::new(7).avancer(5.0, false));
    }

    #[test]
    fn le_pouls_est_doux_et_sans_bruit() {
        for u in Univers::TOUS {
            let f = figure_pouls(u.base_hz());
            let crete = f.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(crete < SEUIL_CRETE_AMBIANCE, "{u:?} : {crete}");
            assert!(f.iter().all(|v| v.is_finite()));
            assert!((f.len() as f32 / FREQ_ECH as f32) < 3.5);
        }
    }

    #[test]
    fn le_bouquet_est_dans_la_banque() {
        for u in Univers::TOUS {
            for soir in [false, true] {
                let b = Banque::pour(u, soir);
                let [x, y, z] = bouquet(&b);
                // Trois notes différentes, dans la 1re voix, de la plus grave à la plus aiguë.
                assert!(x < y && y < z, "{u:?} soir={soir} : {x} {y} {z}");
                assert!(x >= INDICE_VOIX1_DEBUT && z < INDICE_TEXTURE_DEBUT);
                // Quinte, tonique, tierce de la pentatonique de l'univers.
                let deg = |i: usize| (i - INDICE_VOIX1_DEBUT) as i32 + b.degre_voix1_min;
                assert_eq!([deg(x), deg(y), deg(z)].map(|d| d.rem_euclid(5)), [3, 0, 2], "{u:?} soir={soir}");
            }
        }
        // Le Pré de jour garde l'accord écouté : Mi4, La4, Do♯5.
        let pre = Banque::pour(Univers::Pre, false);
        assert_eq!(bouquet(&pre), [pre.indice_voix1(3), pre.indice_voix1(5), pre.indice_voix1(7)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Les cinq ambiances distinctes implémentées : quatre de jour et le soir du Pré.
    const CINQ_AMBIANCES: [(Univers, bool); 5] = [
        (Univers::Pre, false),
        (Univers::Pre, true),
        (Univers::Atelier, false),
        (Univers::Flotte, false),
        (Univers::Jardin, false),
    ];

    /// Simule `secs` secondes de séquenceur et mesure la part de silence sous −50 dBFS (tranches 0,25 s).
    fn simuler_part_silence(banque: &Banque, secs: f32, graine: u32) -> f32 {
        let pas = 0.25f32;
        let ech_par_tranche = n_ech(pas).max(1);
        let nb_cases = (secs / pas).ceil() as usize;
        let mut energie = vec![0.0f32; nb_cases];

        // Précalcule le RMS de chaque échantillon par tranche de 0,25 s.
        let rms_tranches: Vec<Vec<f32>> = banque
            .echantillons
            .iter()
            .map(|e| {
                e.chunks(ech_par_tranche)
                    .map(|ch| {
                        let sc: f64 = ch.iter().map(|&v| (v as f64) * (v as f64)).sum();
                        (sc / ch.len().max(1) as f64).sqrt() as f32
                    })
                    .collect()
            })
            .collect();
        let rms_bourdon: [f32; 2] = [
            (banque.echantillons[0].iter().map(|&v| (v as f64) * (v as f64)).sum::<f64>()
                / banque.echantillons[0].len().max(1) as f64)
                .sqrt() as f32,
            (banque.echantillons[1].iter().map(|&v| (v as f64) * (v as f64)).sum::<f64>()
                / banque.echantillons[1].len().max(1) as f64)
                .sqrt() as f32,
        ];

        let mut seq = if banque.variante == Variante::Boucle {
            Sequenceur::new(Variante::Boucle, graine)
        } else {
            Sequenceur::pour(banque.univers, banque.soir, graine)
        };
        let dt = 1.0 / 60.0;
        let trames = (secs * 60.0) as usize;
        let mut derniere_case_b = usize::MAX;

        for _ in 0..trames {
            let t0 = seq.temps();
            let notes = seq.avancer(dt);
            let c0 = (t0 / pas).floor().max(0.0) as usize;
            if banque.variante == Variante::Boucle && c0 < nb_cases && c0 != derniere_case_b {
                derniere_case_b = c0;
                let vols = seq.volumes_bourdon();
                for k in 0..2 {
                    let r = vols[k] * 0.9 * rms_bourdon[k];
                    energie[c0] += r * r;
                }
            }
            for ev in notes {
                if ev.indice >= rms_tranches.len() {
                    continue;
                }
                let gain = ev.volume;
                for (j, &r_seg) in rms_tranches[ev.indice].iter().enumerate() {
                    let c = c0 + j;
                    if c < nb_cases {
                        let r = r_seg * gain;
                        energie[c] += r * r;
                    }
                }
            }
        }

        let seuil_carre = 10.0f32.powf(-50.0 / 10.0);
        let sil = energie.iter().filter(|&&e| e < seuil_carre).count();
        sil as f32 / nb_cases as f32
    }

    /// Transformée spectrale rapide en place sur `N` puissance de 2 (parties réelle et imaginaire).
    fn fft_en_place(re: &mut [f64], im: &mut [f64]) {
        let n = re.len();
        let mut j = 0usize;
        for i in 1..n {
            let mut bit = n >> 1;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j ^= bit;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut taille = 2usize;
        while taille <= n {
            let ang = -TAU64 / taille as f64;
            let (w_re, w_im) = (ang.cos(), ang.sin());
            let demi = taille / 2;
            let mut debut = 0usize;
            while debut < n {
                let (mut cur_re, mut cur_im) = (1.0f64, 0.0f64);
                for k in 0..demi {
                    let u = debut + k;
                    let v = u + demi;
                    let t_re = cur_re * re[v] - cur_im * im[v];
                    let t_im = cur_re * im[v] + cur_im * re[v];
                    re[v] = re[u] - t_re;
                    im[v] = im[u] - t_im;
                    re[u] += t_re;
                    im[u] += t_im;
                    let nr = cur_re * w_re - cur_im * w_im;
                    let ni = cur_re * w_im + cur_im * w_re;
                    cur_re = nr;
                    cur_im = ni;
                }
                debut += taille;
            }
            taille <<= 1;
        }
    }

    /// Profil spectral normalisé sur 7 bandes d'octave (60 Hz à 7 680 Hz).
    fn spectre_bandes(ech: &[f32], debut: usize) -> [f64; 7] {
        const N: usize = 2048;
        let mut re = [0.0f64; N];
        let mut im = [0.0f64; N];
        let dep = debut.min(ech.len().saturating_sub(N));
        let dispo = ech.len().saturating_sub(dep).min(N);
        for i in 0..dispo {
            // Fenêtre en cosinus doux.
            let w = 0.5 - 0.5 * (TAU64 * i as f64 / N as f64).cos();
            re[i] = ech[dep + i] as f64 * w;
        }
        fft_en_place(&mut re, &mut im);

        let bornes = [60.0f64, 120.0, 240.0, 480.0, 960.0, 1920.0, 3840.0, 7680.0];
        let mut bandes = [0.0f64; 7];
        for k in 1..(N / 2) {
            let hz = k as f64 * FREQ_ECH as f64 / N as f64;
            if hz < bornes[0] || hz >= bornes[7] {
                continue;
            }
            let p = re[k] * re[k] + im[k] * im[k];
            for b in 0..7 {
                if hz >= bornes[b] && hz < bornes[b + 1] {
                    bandes[b] += p;
                    break;
                }
            }
        }
        let total: f64 = bandes.iter().sum();
        if total > 1e-18 {
            for v in &mut bandes {
                *v /= total;
            }
        }
        bandes
    }

    /// Profil spectral cumulé des trois textures d'une banque (centré sur le pic de chacune).
    fn spectre_textures(banque: &Banque) -> [f64; 7] {
        let mut acc = [0.0f64; 7];
        for k in 0..NB_TEXTURES {
            let e = &banque.echantillons[INDICE_TEXTURE_DEBUT + k];
            let (idx_pic, _) = e
                .iter()
                .enumerate()
                .fold((0usize, 0.0f32), |best, (i, &v)| {
                    if v.abs() > best.1 { (i, v.abs()) } else { best }
                });
            let dep = idx_pic.saturating_sub(1024);
            let s = spectre_bandes(e, dep);
            for b in 0..7 {
                acc[b] += s[b] / NB_TEXTURES as f64;
            }
        }
        acc
    }

    /// Distance L1 entre deux profils spectraux normalisés.
    fn dist_l1(a: &[f64; 7], b: &[f64; 7]) -> f64 {
        a.iter().zip(b.iter()).map(|(x, y)| (x - y).abs()).sum()
    }

    #[test]
    fn determinisme_tous_univers_et_soir() {
        for (univers, soir) in CINQ_AMBIANCES {
            // La synthèse de la banque est déterministe.
            let b1 = Banque::pour(univers, soir);
            let b2 = Banque::pour(univers, soir);
            assert_eq!(b1.echantillons, b2.echantillons, "banque non déterministe : {univers:?}");

            for graine in [0u32, 42] {
                let mut a = Sequenceur::pour(univers, soir, graine);
                let mut b = Sequenceur::pour(univers, soir, graine);
                let mut c = Sequenceur::pour(univers, soir, graine.wrapping_add(1));
                let dt = 1.0 / 60.0;
                let mut diff_autre_graine = false;

                for k in 0..18_000 {
                    if k == 600 || k == 2400 {
                        let deg = (k / 600) % 8;
                        a.on_pose(deg);
                        b.on_pose(deg);
                        c.on_pose(deg);
                    }
                    let ea = a.avancer(dt);
                    let eb = b.avancer(dt);
                    let ec = c.avancer(dt);
                    assert_eq!(ea, eb, "divergence pour {univers:?} (soir={soir}), trame {k}");
                    if ea != ec {
                        diff_autre_graine = true;
                    }
                }
                assert!(diff_autre_graine, "deux graines distinctes doivent diverger ({univers:?})");
            }
        }

        // Vérifie aussi l'ancienne variante Boucle.
        let mut a = Sequenceur::new(Variante::Boucle, 1337);
        let mut b = Sequenceur::new(Variante::Boucle, 1337);
        for _ in 0..6_000 {
            assert_eq!(a.avancer(1.0 / 60.0), b.avancer(1.0 / 60.0));
            assert_eq!(a.volumes_bourdon(), b.volumes_bourdon());
        }

        // Vérifie la plage horaire du soir (21 h à 9 h) et le repli jour des autres univers.
        for h in [21u8, 22, 23, 0, 4, 8] {
            assert!(Univers::est_heure_soir(h), "{h} h devrait être le soir");
        }
        for h in [9u8, 10, 14, 18, 20] {
            assert!(!Univers::est_heure_soir(h), "{h} h devrait être le jour");
        }
        for u in [Univers::Atelier, Univers::Flotte, Univers::Jardin] {
            let jour = Banque::pour(u, false);
            let soir = Banque::pour(u, true);
            assert!(!soir.soir);
            assert_eq!(jour.echantillons, soir.echantillons);
        }
        assert!(Banque::pour(Univers::Pre, true).soir);
    }

    #[test]
    fn proportion_de_silence_tous_univers_et_soir() {
        let mut sil_pre_jour_moy = 0.0f32;
        let mut sil_pre_soir_moy = 0.0f32;
        let graines = [1u32, 3, 7];

        for univers in Univers::TOUS {
            let banque = Banque::pour(univers, false);
            for &graine in &graines {
                let part = simuler_part_silence(&banque, 1800.0, graine);
                // Une musique qu'on entend (24/12/2026) : elle respire, sans jamais disparaître.
                assert!(
                    part <= 0.15,
                    "plus de 15 % de silence pour {univers:?} (graine {graine}) : {:.1}%",
                    part * 100.0
                );
                if univers == Univers::Pre {
                    sil_pre_jour_moy += part / graines.len() as f32;
                }
            }
        }

        let banque_soir = Banque::pour(Univers::Pre, true);
        for &graine in &graines {
            let part = simuler_part_silence(&banque_soir, 1800.0, graine);
            assert!(
                part <= 0.25,
                "plus de 25 % de silence pour Le Pré soir (graine {graine}) : {:.1}%",
                part * 100.0
            );
            sil_pre_soir_moy += part / graines.len() as f32;
        }
        assert!(
            sil_pre_soir_moy > sil_pre_jour_moy,
            "le soir du Pré ({:.1}%) doit avoir plus de silence que le jour ({:.1}%)",
            sil_pre_soir_moy * 100.0,
            sil_pre_jour_moy * 100.0
        );

        // Maintient le contrôle de la variante Boucle.
        let b_boucle = Banque::pre(Variante::Boucle);
        let p_boucle = simuler_part_silence(&b_boucle, 1800.0, 7);
        assert!((0.30..=0.60).contains(&p_boucle), "silence Boucle : {:.1}%", p_boucle * 100.0);
    }

    #[test]
    fn aucune_note_hors_de_la_gamme_tous_univers_et_soir() {
        for (univers, soir) in CINQ_AMBIANCES {
            let banque = Banque::pour(univers, soir);
            let base = univers.base_hz();
            assert_eq!(banque.base_hz, base);
            assert_eq!(banque.variante, Variante::Vagues);
            assert_eq!(banque.echantillons.len(), banque.infos.len());

            for (idx, info) in banque.infos.iter().enumerate() {
                assert!(!info.boucle, "aucun son ne doit boucler ({univers:?}, idx {idx})");
                assert!(
                    est_dans_gamme(base, info.freq_hz, 5.0),
                    "{univers:?} (soir={soir}) éch. {idx} ({:?}, {:.2} Hz) hors gamme de {base} Hz",
                    info.role,
                    info.freq_hz
                );
            }

            // Vérifie toutes les notes émises sur 30 min avec poses et airs gagnés.
            let mut seq = Sequenceur::pour(univers, soir, 99);
            let airs = [AirGagne { id: 1, degres: vec![0, 3, 6, 1, 4, 7, 2, 5] }];
            seq.charger_airs(&airs, Some(2));
            let dt = 1.0 / 60.0;
            let mut total_emises = 0usize;
            for k in 0..108_000 {
                if k % 420 == 200 {
                    seq.on_pose((k / 420) % 11);
                }
                for ev in seq.avancer(dt) {
                    assert!(ev.indice < banque.infos.len());
                    let hz = banque.infos[ev.indice].freq_hz;
                    assert!(
                        est_dans_gamme(base, hz, 5.0),
                        "{univers:?} note émise {:.2} Hz hors gamme de {base} Hz",
                        hz
                    );
                    total_emises += 1;
                }
            }
            assert!(total_emises > 50, "trop peu de notes émises pour {univers:?}");
        }
    }

    /// Jusqu'au 24/12/2026, la musique devait rester 6 dB sous une pose : un téléphone ne la rendait pas. Son plafond
    /// est maintenant ce qui laisse sonner le reste sans saturer.
    #[test]
    fn volume_crete_sous_plafond_et_budget_30s() {
        for (univers, soir) in CINQ_AMBIANCES {
            let banque = Banque::pour(univers, soir);
            let dur = banque.duree_totale();
            assert!(
                dur <= PLAFOND_BANQUE_SECS,
                "banque {univers:?} (soir={soir}) dépasse 30 s : {dur:.2} s"
            );

            let mix = rendre_ambiance_seule(&banque, 180.0, 60.0, 7);
            let m = mesurer_audio(&mix);
            assert!(!m.a_nan, "NaN ou Inf détecté pour {univers:?} (soir={soir})");
            assert!(
                m.crete <= SEUIL_CRETE_AMBIANCE,
                "crête {univers:?} (soir={soir}) trop forte ({:.3} > {:.3})",
                m.crete,
                SEUIL_CRETE_AMBIANCE
            );
            assert!(
                m.crete > 0.025,
                "signal {univers:?} (soir={soir}) quasi muet ({:.4})",
                m.crete
            );
            assert!(
                m.composante_continue.abs() < 1e-3,
                "composante continue trop forte pour {univers:?} : {:.6}",
                m.composante_continue
            );
        }

        // Vérifie aussi Boucle.
        let b_boucle = Banque::pre(Variante::Boucle);
        assert!(b_boucle.duree_totale() <= 20.0);
        let m_boucle = mesurer_audio(&rendre_ambiance_seule(&b_boucle, 120.0, 60.0, 7));
        assert!(!m_boucle.a_nan && m_boucle.crete <= SEUIL_CRETE_AMBIANCE);
    }

    #[test]
    fn raccords_et_enveloppes() {
        let b_boucle = Banque::pre(Variante::Boucle);
        for k in [INDICE_BOURDON_I, INDICE_BOURDON_VI] {
            assert!(b_boucle.infos[k].boucle);
            let (saut, max_pas) = raccord_boucle(&b_boucle.echantillons[k]);
            assert!(
                saut <= max_pas * 1.1,
                "raccord brusque sur bourdon {k} : saut {saut:.5} > pas max {max_pas:.5}"
            );
        }

        for (univers, soir) in CINQ_AMBIANCES {
            let banque = Banque::pour(univers, soir);
            assert!(banque.duree_totale() <= PLAFOND_BANQUE_SECS);
            for k in [INDICE_BOURDON_I, INDICE_BOURDON_VI] {
                assert!(!banque.infos[k].boucle);
                let dur = banque.infos[k].duree;
                assert!(
                    (6.5..=11.0).contains(&dur),
                    "{univers:?} vague {k} hors [6,5, 11] s : {dur:.2}"
                );
                let ech = &banque.echantillons[k];
                assert!(ech[0].abs() < 1e-4, "{univers:?} début de vague non nul");
                assert!(ech[ech.len() - 1].abs() < 1e-4, "{univers:?} fin de vague non nulle");
            }
            for (idx, ech) in banque.echantillons.iter().enumerate() {
                assert!(!ech.is_empty());
                assert!(ech[0].abs() < 1e-3, "{univers:?} éch. {idx} début non nul");
                assert!(ech[ech.len() - 1].abs() < 1e-3, "{univers:?} éch. {idx} fin non nulle");
                let m = mesurer_audio(ech);
                assert!(!m.a_nan, "{univers:?} éch. {idx} contient NaN");
                assert!(
                    m.composante_continue.abs() < 1e-3,
                    "{univers:?} éch. {idx} DC {:.6}",
                    m.composante_continue
                );
            }
        }
    }

    /// Les musiques de base (6/12) : dans chaque univers, les mêmes règles que les ambiances d'univers.
    #[test]
    fn musiques_de_base_dans_la_gamme_et_le_budget() {
        // La voix au médium (harpe : sous les poses), congrue à 2 modulo 5.
        assert_eq!(Base::Piano.degre_voix_min(BASE_PRE), 2);
        assert_eq!(Base::Piano.degre_voix_min(BASE_ATELIER), -3);
        assert_eq!(Base::Electrique.degre_voix_min(BASE_PRE), 2);
        assert_eq!(Base::Harpe.degre_voix_min(BASE_PRE), -3);
        assert_eq!(Base::Harpe.degre_voix_min(BASE_FLOTTE), -8);
        for base in Base::TOUTES {
            assert_eq!(Base::depuis_slug(base.slug()), Some(base));
            for univers in Univers::TOUS {
                let b = Banque::de_base(base, univers);
                let hz = univers.base_hz();
                assert_eq!(b.base, Some(base));
                assert_eq!(b.univers, univers);
                assert_eq!(b.echantillons.len(), INDICE_TEXTURE_DEBUT + NB_TEXTURES);
                assert!(b.duree_totale() <= PLAFOND_BANQUE_BASE_SECS, "{base:?} {univers:?} : {:.2} s", b.duree_totale());
                assert_eq!(b.echantillons, Banque::de_base(base, univers).echantillons, "banque non déterministe");
                for (i, (ech, info)) in b.echantillons.iter().zip(&b.infos).enumerate() {
                    assert!(!info.boucle);
                    assert!(est_dans_gamme(hz, info.freq_hz, 5.0), "{base:?} {univers:?} éch. {i} : {:.2} Hz", info.freq_hz);
                    assert!(ech[0].abs() < 1e-3 && ech[ech.len() - 1].abs() < 1e-3, "{base:?} {univers:?} éch. {i} : bords");
                    let m = mesurer_audio(ech);
                    assert!(!m.a_nan && m.composante_continue.abs() < 1e-3, "{base:?} {univers:?} éch. {i} : DC {:.6}", m.composante_continue);
                }
                for k in [INDICE_BOURDON_I, INDICE_BOURDON_VI] {
                    assert!((6.5..=11.0).contains(&b.infos[k].duree));
                    assert!((80.0..200.0).contains(&b.infos[k].freq_hz), "{base:?} {univers:?} bourdon {:.1} Hz", b.infos[k].freq_hz);
                }
                // L'accord de la victoire reste quinte, tonique, tierce.
                let deg = |i: usize| (i - INDICE_VOIX1_DEBUT) as i32 + b.degre_voix1_min;
                assert_eq!(bouquet(&b).map(|i| deg(i).rem_euclid(5)), [3, 0, 2], "{base:?} {univers:?}");

                // Toutes les notes émises en 30 min, avec des poses, sont dans la gamme ; le séquenceur est
                // déterministe.
                let (mut s1, mut s2) = (Sequenceur::de_base(base, univers, 5), Sequenceur::de_base(base, univers, 5));
                assert_eq!(s1.base(), Some(base));
                let mut emises = 0usize;
                for k in 0..108_000 {
                    if k % 420 == 200 {
                        s1.on_pose((k / 420) % 11);
                        s2.on_pose((k / 420) % 11);
                    }
                    let (e1, e2) = (s1.avancer(1.0 / 60.0), s2.avancer(1.0 / 60.0));
                    assert_eq!(e1, e2);
                    for ev in e1 {
                        assert!(ev.indice < b.infos.len());
                        assert!(est_dans_gamme(hz, b.infos[ev.indice].freq_hz, 5.0));
                        emises += 1;
                    }
                }
                assert!(emises > 50, "{base:?} {univers:?} : {emises} notes");
            }
        }
    }

    /// La musique de base telle qu'elle se synthétisait d'un bloc avant `FabriqueBase` (8/12/2026), recopiée
    /// telle quelle : la référence du test `fabrique_son_par_son_identique`.
    fn de_base_d_un_bloc(base: Base, univers: Univers, grandeur: Grandeur) -> Banque {
        let h = habillage(base, grandeur);
        let base_hz = univers.base_hz();
        let deg_min = base.degre_voix_min(base_hz);
        let d_i = degre_bourdon_base(base_hz);
        let (fond_i, fond_vi) = (degre_hz(base_hz, d_i), degre_hz(base_hz, d_i - 1));
        let mut echantillons = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);
        let mut infos = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);
        let (tierce_i, tierce_vi) = (degre_hz(base_hz, d_i + 2), degre_hz(base_hz, d_i));
        let nappe = |fond: f32, tierce: f32, secs: f32, att: f32, ext: f32| {
            let sec = synthetiser_nappe_base(base, fond, fond * 1.5, tierce, secs, att, ext);
            match &h {
                None => sec,
                Some(h) => {
                    let haut = synthetiser_nappe_base(base, 2.0 * fond, 3.0 * fond, 2.0 * tierce, secs, att, ext);
                    habiller_nappe(sec, haut, h)
                }
            }
        };
        let b0 = nappe(fond_i, tierce_i, 7.2, 2.0, 3.0);
        let b1 = nappe(fond_vi, tierce_vi, 7.8, 2.1, 3.1);
        pousser_son(&mut echantillons, &mut infos, b0, Role::Bourdon, false, d_i, fond_i);
        pousser_son(&mut echantillons, &mut infos, b1, Role::Bourdon, false, d_i - 1, fond_vi);
        for d in deg_min..deg_min + NB_NOTES_VOIX1 as i32 {
            let hz = degre_hz(base_hz, d);
            let ech = match base {
                Base::Piano => synthetiser_piano_feutre(hz, 1.45),
                Base::Harpe => synthetiser_harpe(&[(hz, 0.0)], 1.45),
                Base::Electrique => synthetiser_piano_electrique(hz, 1.45, 1.0),
            };
            let ech = match &h {
                None => ech,
                Some(h) => habiller_note(ech, hz, h, h.queue_note),
            };
            pousser_son(&mut echantillons, &mut infos, ech, Role::Voix(Voix::Premiere), false, d, hz);
        }
        let haut = deg_min + NB_NOTES_VOIX1 as i32;
        for k in 0..NB_TEXTURES as i32 {
            let d = haut + 1 + 2 * k;
            let hz = limiter_aigu(degre_hz(base_hz, d));
            let ech = match base {
                Base::Piano => synthetiser_piano_feutre(hz, 0.9),
                Base::Harpe => {
                    let notes = [0, 1, 2].map(|j| (limiter_aigu(degre_hz(base_hz, d - 2 + j)), 0.085 * j as f32));
                    synthetiser_harpe(&notes, 0.9)
                }
                Base::Electrique => synthetiser_piano_electrique(hz, 0.9, 2.2),
            };
            let f0 = if base == Base::Harpe { limiter_aigu(degre_hz(base_hz, d - 2)) } else { hz };
            let ech = match &h {
                None => ech,
                Some(h) => habiller_note(ech, f0, h, h.queue_texture),
            };
            pousser_son(&mut echantillons, &mut infos, ech, Role::Texture, false, d, f0);
        }
        Banque {
            univers,
            soir: false,
            base_hz,
            variante: Variante::Vagues,
            degre_voix1_min: deg_min,
            base: Some(base),
            grandeur,
            echantillons,
            infos,
        }
    }

    /// Les ambiances d'univers telles qu'elles se synthétisaient d'un bloc avant `FabriqueUnivers` (8/12/2026),
    /// recopiées telles quelles : la référence du test `fabrique_univers_son_par_son_identique`.
    fn pour_d_un_bloc(univers: Univers, soir: bool) -> Banque {
        let soir_eff = soir && univers.a_version_soir();
        match (univers, soir_eff) {
            (Univers::Pre, false) => construire_d_un_bloc(BASE_PRE, Variante::Vagues),
            (Univers::Pre, true) => construire_banque_pre_soir(BASE_PRE),
            (Univers::Atelier, _) => construire_banque_atelier(BASE_ATELIER),
            (Univers::Flotte, _) => construire_banque_flotte(BASE_FLOTTE),
            (Univers::Jardin, _) => construire_banque_jardin(BASE_JARDIN),
        }
    }

    /// Le Pré de jour d'un bloc, recopié tel quel (voir `pour_d_un_bloc`).
    fn construire_d_un_bloc(base_hz: f32, variante: Variante) -> Banque {
        let mut echantillons = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);
        let mut infos = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);

        // Accords du bourdon : I (degré -5) et vi (degré -6).
        let fond_i = degre_hz(base_hz, -5);
        let fond_vi = degre_hz(base_hz, -6);
        let quinte_i = fond_i * 1.5;
        let quinte_vi = fond_vi * 1.5;

        match variante {
            Variante::Boucle => {
                let (b0, f0) = synthetiser_bourdon_boucle(fond_i, quinte_i, 4.0, 101);
                let (b1, f1) = synthetiser_bourdon_boucle(fond_vi, quinte_vi, 4.0, 202);
                pousser_son(&mut echantillons, &mut infos, b0, Role::Bourdon, true, -5, f0);
                pousser_son(&mut echantillons, &mut infos, b1, Role::Bourdon, true, -6, f1);
            }
            Variante::Vagues => {
                let b0 = synthetiser_bourdon_vague(fond_i, quinte_i, 7.2, 2.0, 3.0, 101);
                let b1 = synthetiser_bourdon_vague(fond_vi, quinte_vi, 7.8, 2.1, 3.1, 202);
                pousser_son(&mut echantillons, &mut infos, b0, Role::Bourdon, false, -5, fond_i);
                pousser_son(&mut echantillons, &mut infos, b1, Role::Bourdon, false, -6, fond_vi);
            }
        }

        // 1re voix du Pré : ocarina doux, 8 notes pentatoniques (degrés 2 à 9).
        for d in DEGRE_VOIX1_MIN..=DEGRE_VOIX1_MAX {
            let hz = degre_hz(base_hz, d);
            let ech = synthetiser_ocarina(hz, 1.40, 300 + (d - DEGRE_VOIX1_MIN) as u32);
            pousser_son(&mut echantillons, &mut infos, ech, Role::Voix(Voix::Premiere), false, d, hz);
        }

        // Texture : trois oiseaux lointains, accordés sur des degrés aigus.
        let motifs_oiseaux = [(16, 18), (17, 19), (19, 17)];
        for (k, &(d0, d1)) in motifs_oiseaux.iter().enumerate() {
            let f0 = limiter_aigu(degre_hz(base_hz, d0));
            let f1 = limiter_aigu(degre_hz(base_hz, d1));
            let ech = synthetiser_oiseau(f0, f1, 700 + k as u32);
            pousser_son(&mut echantillons, &mut infos, ech, Role::Texture, false, d0, f0);
        }

        Banque {
            univers: Univers::Pre,
            soir: false,
            base_hz,
            variante,
            degre_voix1_min: DEGRE_VOIX1_MIN,
            base: None,
            grandeur: Grandeur::Nue,
            echantillons,
            infos,
        }
    }

    /// Le Pré — version du soir (« la nuit dans le pré ») : plus grave, grillons et chouette.
    fn construire_banque_pre_soir(base_hz: f32) -> Banque {
        let deg_min = -2;
        let deg_max = deg_min + NB_NOTES_VOIX1 as i32 - 1;
        let mut echantillons = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);
        let mut infos = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);

        // Bourdons nocturnes plus feutrés : I (110 Hz) et vi (92,5 Hz).
        let fond_i = degre_hz(base_hz, -5);
        let fond_vi = degre_hz(base_hz, -6);
        let b0 = synthetiser_bourdon_nuit_pre(fond_i, fond_i * 1.5, 7.2, 2.2, 3.2, 111);
        let b1 = synthetiser_bourdon_nuit_pre(fond_vi, fond_vi * 1.5, 7.6, 2.3, 3.3, 212);
        pousser_son(&mut echantillons, &mut infos, b0, Role::Bourdon, false, -5, fond_i);
        pousser_son(&mut echantillons, &mut infos, b1, Role::Bourdon, false, -6, fond_vi);

        // 1re voix nocturne : flûte basse douce (Mi3 à La4, plus grave que le jour).
        for d in deg_min..=deg_max {
            let hz = degre_hz(base_hz, d);
            let ech = synthetiser_flute_nuit(hz, 1.40, 320 + (d - deg_min) as u32);
            pousser_son(&mut echantillons, &mut infos, ech, Role::Voix(Voix::Premiere), false, d, hz);
        }

        // Textures nocturnes : deux grillons doux et une chouette lointaine.
        let f_grillon_a = limiter_aigu(degre_hz(base_hz, 20)); // La7 = 3 520 Hz
        let f_grillon_b = limiter_aigu(degre_hz(base_hz, 21)); // Si7 = 3 951 Hz
        let g0 = synthetiser_grillons(f_grillon_a, 29.0, 3, 0.52, 0.028, 710);
        let g1 = synthetiser_grillons(f_grillon_b, 25.0, 2, 0.48, 0.024, 711);
        pousser_son(&mut echantillons, &mut infos, g0, Role::Texture, false, 20, f_grillon_a);
        pousser_son(&mut echantillons, &mut infos, g1, Role::Texture, false, 21, f_grillon_b);

        let f_ch0 = degre_hz(base_hz, 5); // La4 = 440 Hz
        let f_ch1 = degre_hz(base_hz, 4); // Fa♯4 = 370 Hz
        let ch = synthetiser_chouette(f_ch0, f_ch1, 712);
        pousser_son(&mut echantillons, &mut infos, ch, Role::Texture, false, 5, f_ch0);

        Banque {
            univers: Univers::Pre,
            soir: true,
            base_hz,
            variante: Variante::Vagues,
            degre_voix1_min: deg_min,
            base: None,
            grandeur: Grandeur::Nue,
            echantillons,
            infos,
        }
    }

    /// L'Atelier : orgue de bois et de verre, cristallin, sous les poses marimba.
    fn construire_banque_atelier(base_hz: f32) -> Banque {
        let deg_min = -8; // Mi3 (165 Hz) à La4 (440 Hz), sous Do5 (523,25 Hz)
        let deg_max = deg_min + NB_NOTES_VOIX1 as i32 - 1;
        let mut echantillons = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);
        let mut infos = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);

        // Bourdons d'orgue de verre : I (Do3 + Sol3) et vi (La2 + Mi3).
        let fond_i = degre_hz(base_hz, -10);
        let fond_vi = degre_hz(base_hz, -11);
        let b0 = synthetiser_bourdon_atelier(fond_i, fond_i * 1.5, 7.0, 2.0, 3.0);
        let b1 = synthetiser_bourdon_atelier(fond_vi, fond_vi * 1.5, 7.4, 2.1, 3.1);
        pousser_son(&mut echantillons, &mut infos, b0, Role::Bourdon, false, -10, fond_i);
        pousser_son(&mut echantillons, &mut infos, b1, Role::Bourdon, false, -11, fond_vi);

        // 1re voix : orgue doux boisé et cristallin, sans vibrato.
        for d in deg_min..=deg_max {
            let hz = degre_hz(base_hz, d);
            let ech = synthetiser_voix_atelier(hz, 1.35, 400 + (d - deg_min) as u32);
            pousser_son(&mut echantillons, &mut infos, ech, Role::Voix(Voix::Premiere), false, d, hz);
        }

        // Textures : deux halos cristallins de verre et un trait de crayon discret.
        let f_c0a = limiter_aigu(degre_hz(base_hz, 5)); // Do6
        let f_c0b = limiter_aigu(degre_hz(base_hz, 8)); // Sol6
        let c0 = synthetiser_cristal_atelier(f_c0a, f_c0b, 0.72);
        pousser_son(&mut echantillons, &mut infos, c0, Role::Texture, false, 5, f_c0a);

        let f_c1a = limiter_aigu(degre_hz(base_hz, 7)); // Mi6
        let f_c1b = limiter_aigu(degre_hz(base_hz, 9)); // La6
        let c1 = synthetiser_cristal_atelier(f_c1a, f_c1b, 0.76);
        pousser_son(&mut echantillons, &mut infos, c1, Role::Texture, false, 7, f_c1a);

        let f_cr = limiter_aigu(degre_hz(base_hz, 3)); // Sol5
        let cr = synthetiser_crayon_atelier(f_cr, 722);
        pousser_son(&mut echantillons, &mut infos, cr, Role::Texture, false, 3, f_cr);

        Banque {
            univers: Univers::Atelier,
            soir: false,
            base_hz,
            variante: Variante::Vagues,
            degre_voix1_min: deg_min,
            base: None,
            grandeur: Grandeur::Nue,
            echantillons,
            infos,
        }
    }

    /// Flotte : science-fiction douce, nappes FM lentes, synthé planant, échos et bips lointains.
    fn construire_banque_flotte(base_hz: f32) -> Banque {
        let deg_min = -8; // Mi3 (165 Hz) à La4 (440 Hz), couleur mineure de La
        let deg_max = deg_min + NB_NOTES_VOIX1 as i32 - 1;
        let mut echantillons = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);
        let mut infos = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);

        // Nappes FM lentes : La mineur cosmique (La2 + Mi3 + Do4) et Sol suspendu (Sol2 + Ré3 + La3).
        let fond_am = degre_hz(base_hz, -11); // La2 = 110 Hz
        let coul_am = degre_hz(base_hz, -5);  // Do4 = 261,6 Hz
        let fond_g = degre_hz(base_hz, -12);  // Sol2 = 98 Hz
        let coul_g = degre_hz(base_hz, -6);   // La3 = 220 Hz

        let b0 = synthetiser_nappe_fm(fond_am, fond_am * 1.5, coul_am, 7.6, 2.3, 3.3);
        let b1 = synthetiser_nappe_fm(fond_g, fond_g * 1.5, coul_g, 8.0, 2.4, 3.4);
        pousser_son(&mut echantillons, &mut infos, b0, Role::Bourdon, false, -11, fond_am);
        pousser_son(&mut echantillons, &mut infos, b1, Role::Bourdon, false, -12, fond_g);

        // 1re voix : synthé FM spatial avec échos intégrés.
        for d in deg_min..=deg_max {
            let hz = degre_hz(base_hz, d);
            let ech = synthetiser_voix_flotte(hz, 1.42);
            pousser_son(&mut echantillons, &mut infos, ech, Role::Voix(Voix::Premiere), false, d, hz);
        }

        // Textures : trois bips et balises FM lointains avec échos spatiaux doux.
        let f_t0a = limiter_aigu(degre_hz(base_hz, 7)); // Mi6
        let f_t0b = limiter_aigu(degre_hz(base_hz, 9)); // La6
        let t0 = synthetiser_bip_spatial(f_t0a, f_t0b, 0);
        pousser_son(&mut echantillons, &mut infos, t0, Role::Texture, false, 7, f_t0a);

        let f_t1 = limiter_aigu(degre_hz(base_hz, 8)); // Sol6
        let t1 = synthetiser_bip_spatial(f_t1, f_t1, 1);
        pousser_son(&mut echantillons, &mut infos, t1, Role::Texture, false, 8, f_t1);

        let f_t2a = limiter_aigu(degre_hz(base_hz, 10)); // Do7
        let f_t2b = limiter_aigu(degre_hz(base_hz, 8));  // Sol6
        let t2 = synthetiser_bip_spatial(f_t2a, f_t2b, 2);
        pousser_son(&mut echantillons, &mut infos, t2, Role::Texture, false, 10, f_t2a);

        Banque {
            univers: Univers::Flotte,
            soir: false,
            base_hz,
            variante: Variante::Vagues,
            degre_voix1_min: deg_min,
            base: None,
            grandeur: Grandeur::Nue,
            echantillons,
            infos,
        }
    }

    /// Jardin : jardin zen très aéré en 225 Hz — eau, bols chantants et flûte de bambou.
    fn construire_banque_jardin(base_hz: f32) -> Banque {
        let deg_min = -2; // 168,75 Hz à 450 Hz
        let deg_max = deg_min + NB_NOTES_VOIX1 as i32 - 1;
        let mut echantillons = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);
        let mut infos = Vec::with_capacity(INDICE_TEXTURE_DEBUT + NB_TEXTURES);

        // Bourdons d'eau courante et résonance grave : I (112,5 Hz) et vi (94,6 Hz).
        let fond_i = degre_hz(base_hz, -5);
        let fond_vi = degre_hz(base_hz, -6);
        let b0 = synthetiser_bourdon_jardin(fond_i, fond_i * 1.5, 7.4, 2.2, 3.2, 131);
        let b1 = synthetiser_bourdon_jardin(fond_vi, fond_vi * 1.5, 7.8, 2.3, 3.3, 232);
        pousser_son(&mut echantillons, &mut infos, b0, Role::Bourdon, false, -5, fond_i);
        pousser_son(&mut echantillons, &mut infos, b1, Role::Bourdon, false, -6, fond_vi);

        // 1re voix : bols chantants résonants à attaque lente.
        for d in deg_min..=deg_max {
            let hz = degre_hz(base_hz, d);
            let ech = synthetiser_bol_zen(hz, 1.40);
            pousser_son(&mut echantillons, &mut infos, ech, Role::Voix(Voix::Premiere), false, d, hz);
        }

        // Textures : gouttes d'eau et deux souffles de flûte de bambou.
        let f_g0 = limiter_aigu(degre_hz(base_hz, 10)); // 900 Hz
        let f_g1 = limiter_aigu(degre_hz(base_hz, 12)); // 1 134 Hz
        let g = synthetiser_gouttes_eau(f_g0, f_g1);
        pousser_son(&mut echantillons, &mut infos, g, Role::Texture, false, 10, f_g0);

        let f_b0 = degre_hz(base_hz, 8); // 674,2 Hz (quinte)
        let bam0 = synthetiser_bambou(f_b0, 0.72, 731);
        pousser_son(&mut echantillons, &mut infos, bam0, Role::Texture, false, 8, f_b0);

        let f_b1 = degre_hz(base_hz, 5); // 450 Hz (tonique)
        let bam1 = synthetiser_bambou(f_b1, 0.68, 732);
        pousser_son(&mut echantillons, &mut infos, bam1, Role::Texture, false, 5, f_b1);

        Banque {
            univers: Univers::Jardin,
            soir: false,
            base_hz,
            variante: Variante::Vagues,
            degre_voix1_min: deg_min,
            base: None,
            grandeur: Grandeur::Nue,
            echantillons,
            infos,
        }
    }

    /// Compare deux banques au bit près : métadonnées, échantillons et infos de chaque son.
    fn assert_banques_identiques(b: &Banque, r: &Banque, quoi: &str) {
        assert_eq!((b.univers, b.soir, b.base, b.grandeur, b.variante), (r.univers, r.soir, r.base, r.grandeur, r.variante), "{quoi}");
        assert_eq!((b.base_hz.to_bits(), b.degre_voix1_min), (r.base_hz.to_bits(), r.degre_voix1_min), "{quoi}");
        assert_eq!((b.echantillons.len(), b.infos.len()), (r.echantillons.len(), r.infos.len()), "{quoi}");
        for (k, (e, f)) in b.echantillons.iter().zip(&r.echantillons).enumerate() {
            assert_eq!(e.len(), f.len(), "{quoi}, son {k}");
            assert!(e.iter().zip(f).all(|(x, y)| x.to_bits() == y.to_bits()), "{quoi}, son {k} différent");
            let (i, j) = (&b.infos[k], &r.infos[k]);
            assert_eq!((i.role, i.boucle, i.degre), (j.role, j.boucle, j.degre), "{quoi}, son {k}");
            assert_eq!((i.freq_hz.to_bits(), i.duree.to_bits()), (j.freq_hz.to_bits(), j.duree.to_bits()), "{quoi}, son {k}");
        }
    }

    #[test]
    fn fabrique_univers_son_par_son_identique() {
        // L'ambiance de chaque univers, de jour et « de soir » (les univers sans version du soir gardent celle du
        // jour), fabriquée un son à la fois comme dans le jeu, est celle d'avant, au bit près.
        for univers in Univers::TOUS {
            for soir in [false, true] {
                let quoi = format!("{univers:?} soir={soir}");
                let reference = pour_d_un_bloc(univers, soir);
                let mut f = FabriqueUnivers::nouvelle(univers, soir);
                let mut n = 0;
                while f.suivant() {
                    n += 1;
                    assert_eq!(f.faits(), n, "{quoi}");
                }
                assert!(!f.suivant(), "{quoi} : un son de trop");
                assert_eq!(n, FabriqueUnivers::NB_SONS, "{quoi}");
                assert_banques_identiques(&f.banque(), &reference, &quoi);
                assert_eq!(reference.soir, soir && univers.a_version_soir(), "{quoi}");
                // Et Banque::pour passe par la fabrique.
                assert_banques_identiques(&Banque::pour(univers, soir), &reference, &quoi);
            }
        }
        // Les banques de type Pré, dans les deux variantes de bourdon (la boucle n'est pas jouée, mais testée).
        for variante in [Variante::Vagues, Variante::Boucle] {
            let quoi = format!("Pré {variante:?}");
            let reference = construire_d_un_bloc(BASE_PRE, variante);
            assert_banques_identiques(&FabriqueUnivers::pre(BASE_PRE, variante).banque(), &reference, &quoi);
            assert_banques_identiques(&Banque::pre(variante), &reference, &quoi);
        }
    }

    #[test]
    fn fabrique_son_par_son_identique() {
        // La banque fabriquée un son à la fois (comme dans le jeu) est celle d'avant, échantillon par échantillon
        // et au bit près, pour chaque candidate, chaque habillage et chaque univers.
        for base in Base::TOUTES {
            for grandeur in Grandeur::TOUTES {
                for univers in Univers::TOUS {
                    let reference = de_base_d_un_bloc(base, univers, grandeur);
                    let mut f = FabriqueBase::nouvelle(base, univers, grandeur);
                    let mut n = 0;
                    while f.suivant() {
                        n += 1;
                        assert_eq!(f.faits(), n);
                    }
                    assert!(!f.suivant(), "un son de trop");
                    assert_eq!(n, FabriqueBase::NB_SONS);
                    let b = f.banque();
                    let quoi = format!("{base:?} {grandeur:?} {univers:?}");
                    assert_eq!((b.univers, b.soir, b.base, b.grandeur), (univers, false, Some(base), grandeur), "{quoi}");
                    assert_eq!((b.base_hz.to_bits(), b.degre_voix1_min), (reference.base_hz.to_bits(), reference.degre_voix1_min), "{quoi}");
                    assert_eq!(b.variante, reference.variante, "{quoi}");
                    assert_eq!(b.echantillons.len(), reference.echantillons.len(), "{quoi}");
                    for (k, (e, r)) in b.echantillons.iter().zip(&reference.echantillons).enumerate() {
                        assert_eq!(e.len(), r.len(), "{quoi}, son {k}");
                        assert!(e.iter().zip(r).all(|(x, y)| x.to_bits() == y.to_bits()), "{quoi}, son {k} différent");
                        let (i, j) = (&b.infos[k], &reference.infos[k]);
                        assert_eq!((i.role, i.boucle, i.degre), (j.role, j.boucle, j.degre), "{quoi}, son {k}");
                        assert_eq!((i.freq_hz.to_bits(), i.duree.to_bits()), (j.freq_hz.to_bits(), j.duree.to_bits()), "{quoi}, son {k}");
                    }
                    // Et Banque::de_base_avec passe par la fabrique.
                    let d = Banque::de_base_avec(base, univers, grandeur);
                    assert!(d.echantillons.iter().flatten().zip(b.echantillons.iter().flatten()).all(|(x, y)| x.to_bits() == y.to_bits()));
                }
            }
        }
    }

    #[test]
    fn habillages_budget_bords_et_queues() {
        // Chaque habillage, au Pré : dans son budget, sans clic aux bords, sans composante continue ; la version
        // nue garde le budget des ambiances ; plus l'habillage est ample, plus la banque est longue.
        for base in Base::TOUTES {
            let mut durees = Vec::new();
            for grandeur in Grandeur::TOUTES {
                let b = Banque::de_base_avec(base, Univers::Pre, grandeur);
                assert_eq!(b.grandeur, grandeur);
                let plafond = if grandeur == Grandeur::Nue { PLAFOND_BANQUE_SECS } else { PLAFOND_BANQUE_BASE_SECS };
                assert!(b.duree_totale() <= plafond, "{base:?} {grandeur:?} : {:.2} s", b.duree_totale());
                durees.push(b.duree_totale());
                for (i, ech) in b.echantillons.iter().enumerate() {
                    assert!(ech[0].abs() < 1e-3 && ech[ech.len() - 1].abs() < 1e-3, "{base:?} {grandeur:?} éch. {i} : bords");
                    let m = mesurer_audio(ech);
                    assert!(!m.a_nan && m.composante_continue.abs() < 1e-3, "{base:?} {grandeur:?} éch. {i} : DC");
                    assert!(m.crete <= 0.70, "{base:?} {grandeur:?} éch. {i} : crête {:.3}", m.crete);
                }
                // La queue d'une note s'éteint : sa dernière demi-seconde est au moins 30 dB sous la note.
                let note = &b.echantillons[INDICE_VOIX1_DEBUT + 3];
                let fin = mesurer_audio(&note[note.len() - n_ech(0.5)..]).rms_db;
                if grandeur != Grandeur::Nue {
                    assert!(fin < mesurer_audio(&note[..n_ech(0.5)]).rms_db - 30.0, "{base:?} {grandeur:?} : queue {fin:.1} dB");
                }
            }
            assert!(durees[0] < durees[1] && durees[1] < durees[2], "{base:?} : {durees:?}");
        }
        // Le séquenceur de l'habillage épique ne rejoue pas l'écho (il est cuit dans les sons).
        for base in Base::TOUTES {
            assert_eq!(Sequenceur::de_base_avec(base, Univers::Pre, Grandeur::Epique, 1).profil.echo_gain, 0.0);
        }
        assert_eq!(Sequenceur::de_base_avec(Base::Harpe, Univers::Pre, Grandeur::Retenue, 1).profil.echo_gain, 0.22);
    }

    #[test]
    fn musiques_de_base_crete_et_silence() {
        for base in Base::TOUTES {
            for univers in Univers::TOUS {
                let b = Banque::de_base(base, univers);
                let m = mesurer_audio(&rendre_ambiance_seule(&b, 180.0, 60.0, 7));
                assert!(!m.a_nan);
                assert!(m.crete <= SEUIL_CRETE_AMBIANCE, "{base:?} {univers:?} : crête {:.3}", m.crete);
                assert!(m.crete > 0.025, "{base:?} {univers:?} quasi muette ({:.4})", m.crete);
                assert!(m.composante_continue.abs() < 1e-3);
            }
            let b = Banque::de_base(base, Univers::Pre);
            for graine in [1u32, 3, 7] {
                let part = simuler_part_silence(&b, 1800.0, graine);
                assert!(part <= 0.15, "{base:?} graine {graine} : silence {:.1} %", part * 100.0);
            }
        }
    }

    /// Les musiques de base se distinguent des ambiances d'univers (dans le même univers) et entre elles, avec la
    /// mesure des quatre ambiances de jour.
    #[test]
    fn musiques_de_base_vraiment_differentes() {
        let specs = |b: &Banque| {
            (
                spectre_bandes(&b.echantillons[INDICE_BOURDON_I], n_ech(2.5)),
                spectre_bandes(&b.echantillons[INDICE_VOIX1_DEBUT + 4], n_ech(0.08)),
                spectre_textures(b),
            )
        };
        let distance = |a: &Banque, b: &Banque| {
            let ((ab, av, at), (bb, bv, bt)) = (specs(a), specs(b));
            (dist_l1(&ab, &bb), dist_l1(&av, &bv), dist_l1(&at, &bt))
        };
        for u in Univers::TOUS {
            let propre = Banque::pour(u, false);
            let bases: Vec<Banque> = Base::TOUTES.iter().map(|&b| Banque::de_base(b, u)).collect();
            for b in &bases {
                let (db, dv, dt) = distance(b, &propre);
                if std::env::var("NOTOCA_DISTANCES").is_ok() {
                    eprintln!("{:?} / {u:?} : d_b={db:.2} d_v={dv:.2} d_t={dt:.2} total={:.2}", b.base.unwrap(), db + dv + dt);
                }
                assert!(db + dv + dt > 0.55, "{:?} trop proche de {u:?} ({db:.2} {dv:.2} {dt:.2})", b.base);
            }
            for i in 0..bases.len() {
                for j in i + 1..bases.len() {
                    let (db, dv, dt) = distance(&bases[i], &bases[j]);
                    if std::env::var("NOTOCA_DISTANCES").is_ok() {
                        eprintln!("{:?} / {:?} ({u:?}) : total={:.2}", bases[i].base.unwrap(), bases[j].base.unwrap(), db + dv + dt);
                    }
                    assert!(db + dv + dt > 0.55, "{:?} et {:?} trop proches dans {u:?}", bases[i].base, bases[j].base);
                }
            }
        }
        // Pour comparer : les distances entre les quatre ambiances de jour.
        if std::env::var("NOTOCA_DISTANCES").is_ok() {
            for (i, a) in Univers::TOUS.iter().enumerate() {
                for b in &Univers::TOUS[i + 1..] {
                    let (db, dv, dt) = distance(&Banque::pour(*a, false), &Banque::pour(*b, false));
                    eprintln!("{a:?} / {b:?} : total={:.2}", db + dv + dt);
                }
            }
        }
    }

    #[test]
    fn quatre_ambiances_jour_vraiment_differentes() {
        let banques: Vec<Banque> = Univers::TOUS.iter().map(|&u| Banque::pour(u, false)).collect();
        let specs_bourdon: Vec<[f64; 7]> = banques
            .iter()
            .map(|b| spectre_bandes(&b.echantillons[INDICE_BOURDON_I], n_ech(2.5)))
            .collect();
        let specs_voix: Vec<[f64; 7]> = banques
            .iter()
            .map(|b| spectre_bandes(&b.echantillons[INDICE_VOIX1_DEBUT + 4], n_ech(0.08)))
            .collect();
        let specs_tex: Vec<[f64; 7]> = banques.iter().map(spectre_textures).collect();

        // Chaque paire des quatre univers de jour doit présenter des spectres nettement distincts.
        for i in 0..banques.len() {
            for j in (i + 1)..banques.len() {
                let db = dist_l1(&specs_bourdon[i], &specs_bourdon[j]);
                let dv = dist_l1(&specs_voix[i], &specs_voix[j]);
                let dt = dist_l1(&specs_tex[i], &specs_tex[j]);
                let total = db + dv + dt;
                assert!(
                    total > 0.55,
                    "ambiances {:?} et {:?} trop proches (d_b={db:.2}, d_v={dv:.2}, d_t={dt:.2})",
                    banques[i].univers,
                    banques[j].univers
                );
                assert_ne!(
                    banques[i].echantillons[INDICE_VOIX1_DEBUT],
                    banques[j].echantillons[INDICE_VOIX1_DEBUT],
                    "voix 1 identique entre {:?} et {:?}",
                    banques[i].univers,
                    banques[j].univers
                );
            }
        }

        // Vérifie aussi que les suites émises par le séquenceur diffèrent entre les quatre univers.
        let mut suites: Vec<Vec<usize>> = Vec::new();
        for &u in &Univers::TOUS {
            let mut seq = Sequenceur::pour(u, false, 17);
            let mut evs = Vec::new();
            for _ in 0..18_000 {
                for ev in seq.avancer(1.0 / 60.0) {
                    if ev.role == Role::Voix(Voix::Premiere) {
                        evs.push(ev.indice);
                    }
                }
            }
            suites.push(evs);
        }
        for i in 0..suites.len() {
            for j in (i + 1)..suites.len() {
                assert_ne!(
                    suites[i], suites[j],
                    "phrasé identique entre {:?} et {:?}",
                    Univers::TOUS[i],
                    Univers::TOUS[j]
                );
            }
        }

        // Vérifie que la version du soir du Pré est plus grave et spectralement distincte du jour.
        let pre_jour = &banques[0];
        let pre_soir = Banque::pour(Univers::Pre, true);
        let freq_moy = |b: &Banque| -> f32 {
            let s: f32 = (INDICE_VOIX1_DEBUT..INDICE_VOIX1_DEBUT + NB_NOTES_VOIX1)
                .map(|idx| b.infos[idx].freq_hz)
                .sum();
            s / NB_NOTES_VOIX1 as f32
        };
        assert!(
            freq_moy(&pre_soir) < freq_moy(pre_jour) * 0.75,
            "le soir du Pré doit être plus grave que le jour ({:.1} Hz vs {:.1} Hz)",
            freq_moy(&pre_soir),
            freq_moy(pre_jour)
        );
        let d_tex_soir = dist_l1(&spectre_textures(pre_jour), &spectre_textures(&pre_soir));
        assert!(
            d_tex_soir > 0.50,
            "les textures du Pré soir (grillons/chouette) doivent différer des oiseaux ({d_tex_soir:.2})"
        );
    }

    #[test]
    fn rien_en_pause_et_effacement_victoire() {
        for (univers, soir) in CINQ_AMBIANCES {
            let mut seq = Sequenceur::pour(univers, soir, 5);
            let dt = 1.0 / 60.0;
            for _ in 0..600 {
                seq.avancer(dt);
            }
            seq.on_pause(true);
            for _ in 0..300 {
                assert!(seq.avancer(dt).is_empty(), "note émise en pause ({univers:?})");
            }
            assert!(seq.gain_courant() <= 1e-5, "fondu de pause incomplet");

            seq.on_pause(false);
            for _ in 0..120 {
                seq.avancer(dt);
            }
            assert!(seq.gain_courant() > 0.95);

            seq.on_victoire();
            for _ in 0..35 {
                assert!(seq.avancer(dt).is_empty(), "note émise après victoire ({univers:?})");
            }
            assert!(seq.gain_courant() <= 1e-5, "effacement de victoire > 0,5 s");
        }
    }

    /// Une pose retarde la note suivante de 0,5 s au plus (2 s au moins jusqu'au 24/12/2026 : qui jouait vite
    /// n'entendait plus rien), et y répond parfois, 1,5 s plus tard, seulement dans un silence.
    #[test]
    fn courtoisie_et_echo_pose() {
        let dt = 1.0 / 60.0;
        let voix = |evs: Vec<NoteJouee>| evs.into_iter().find(|e| matches!(e.role, Role::Voix(_)) && e.volume >= 0.35).map(|e| e.indice);
        let (mut echos, mut poses) = (0usize, 0usize);
        for (univers, soir) in CINQ_AMBIANCES {
            for graine in 0..60u32 {
                let mut avec = Sequenceur::pour(univers, soir, graine);
                for _ in 0..(400 + 37 * graine) {
                    avec.avancer(dt);
                }
                // Le même séquenceur, sans la pose : l'heure qu'aurait eue la note suivante.
                let mut sans = avec.clone();
                let t_pose = avec.temps();
                avec.on_pose(3);
                poses += 1;
                let prevue = loop {
                    if voix(sans.avancer(dt)).is_some() {
                        break sans.temps();
                    }
                };
                let repond = plier_dans_tessiture(3, avec.profil.degre_min) - avec.profil.degre_min;
                let entendue = loop {
                    if let Some(indice) = voix(avec.avancer(dt)) {
                        let t = avec.temps();
                        if (t - t_pose - RETARD_ECHO_POSE_SECS).abs() < 0.03 && indice == INDICE_VOIX1_DEBUT + repond as usize && t < prevue - dt {
                            echos += 1;
                            continue;
                        }
                        break t;
                    }
                };
                assert!(entendue >= prevue - 2.0 * dt, "{univers:?} graine {graine} : la pose avance la note");
                assert!(entendue <= prevue + COURTOISIE_SECS + 2.0 * dt, "{univers:?} graine {graine} : {:.2} s de retard", entendue - prevue);
                assert!(entendue >= t_pose + COURTOISIE_SECS - 2.0 * dt || entendue >= prevue + COURTOISIE_SECS - 2.0 * dt, "{univers:?} graine {graine} : pas de courtoisie");
            }
        }
        assert!((3..=poses / 5).contains(&echos), "taux d'écho inhabituel : {echos}/{poses}");
    }

    #[test]
    fn jamais_air_grille_en_cours() {
        let air_courant = AirGagne { id: 42, degres: vec![0, 2, 4, 1, 3] };
        let air_ancien = AirGagne { id: 99, degres: vec![4, 1, 3, 0, 2] };

        let mut seq = Sequenceur::pour(Univers::Atelier, false, 7);
        seq.charger_airs(&[air_courant.clone(), air_ancien.clone()], Some(42));
        assert!(!seq.contient_air(42));
        assert!(seq.contient_air(99));
        assert_eq!(seq.airs_retenus(), 1);

        seq.charger_airs(&[air_courant], Some(42));
        assert_eq!(seq.airs_retenus(), 0);

        seq.charger_airs(&[air_ancien], None);
        assert!(seq.contient_air(99));
        seq.nouvelle_grille(Some(99));
        assert!(!seq.contient_air(99));
    }

    #[test]
    fn variete_suites_cinq_notes() {
        for (univers, soir) in CINQ_AMBIANCES {
            let mut seq = Sequenceur::pour(univers, soir, 21);
            let dt = 1.0 / 60.0;
            let mut notes = Vec::new();
            for _ in 0..108_000 {
                for ev in seq.avancer(dt) {
                    // Ignore l'écho final plus bas (vol < 0,35) pour compter les notes de phrases.
                    if ev.role == Role::Voix(Voix::Premiere) && ev.volume >= 0.35 {
                        notes.push(ev.indice);
                    }
                }
            }
            let total = notes.len().saturating_sub(4);
            assert!(
                total >= 150,
                "trop peu de notes sur 30 min pour {univers:?} (soir={soir}) : {total}"
            );
            let mut uniques = HashSet::new();
            for w in notes.windows(5) {
                uniques.insert([w[0], w[1], w[2], w[3], w[4]]);
            }
            let ratio = uniques.len() as f32 / total as f32;
            assert!(
                ratio > 0.85,
                "variété trop faible pour {univers:?} (soir={soir}) : {:.1}% ({}/{})",
                ratio * 100.0,
                uniques.len(),
                total
            );
        }
    }

    #[test]
    fn baisse_indice_et_polyphonie() {
        for (univers, soir) in CINQ_AMBIANCES {
            let banque = Banque::pour(univers, soir);
            let mut seq = Sequenceur::pour(univers, soir, 15);
            assert_eq!(seq.voix_actives().compte(), 1);

            let dt = 1.0 / 60.0;
            seq.on_indice();
            seq.avancer(dt);
            assert!((seq.gain_courant() - GAIN_BAISSE_INDICE).abs() < 1e-4, "baisse d'indice attendue à −3 dB");
            for _ in 0..130 {
                seq.avancer(dt);
            }
            assert!((seq.gain_courant() - 1.0).abs() < 1e-4, "retour après 2 s attendu");

            // Vérifie la polyphonie maximale de la 1re voix sur 10 minutes.
            let mut fin_notes: Vec<f32> = Vec::new();
            let mut max_simultanee = 0usize;
            for _ in 0..36_000 {
                let notes = seq.avancer(dt);
                let now = seq.temps();
                fin_notes.retain(|&t_fin| t_fin > now);
                for ev in notes {
                    if matches!(ev.role, Role::Voix(_)) {
                        fin_notes.push(now + banque.infos[ev.indice].duree);
                    }
                }
                max_simultanee = max_simultanee.max(fin_notes.len());
            }
            assert!(
                max_simultanee <= 2,
                "polyphonie de la 1re voix dépassée pour {univers:?} (soir={soir}) : {max_simultanee}"
            );
        }
    }
}
