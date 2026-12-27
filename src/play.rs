//! L'écran de jeu : plateau, gestes, chrono, erreurs, indices, carte de fin.

use macroquad::prelude::*;

use regions::campaign::{variant_of, Level, Skill};
use regions::daily::PlaceLog;
use regions::game::{Board, Hint, Tap};
use regions::human::{Step, Tech};
use regions::puzzle::{bit, cells, Unit};

use crate::gfx::*;
use crate::i18n::{fill, tr, T};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::{self, Universe};
use crate::Ctx;
mod avis; // module-retours : le lien « Donner mon avis » de la carte de pause (src/play/avis.rs)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayKind {
    Campaign(Skill, usize),
    /// Écran du tutoriel (0 à `tuto::STEPS - 1`).
    Tutorial(u8),
    /// Épreuve d'entrée d'Expert : la grille n° i de sa réserve.
    Trial(usize),
    /// La Porte de Lucifer : la grille n° i de sa réserve.
    Gate(usize),
    /// Défi du jour : le jour (jours depuis 1970).
    Daily(u32),
    /// Chrono : le palier et la grille de la manche.
    Chrono(usize, usize),
    /// La réserve libre d'une difficulté : la grille n° k (sans fin, après la dernière de la campagne).
    Reserve(Skill, u32),
    /// Une carte postale de l'Almanach (son rang dans `cartes::RETENUES`) : ni étoiles ni record ; sa forme
    /// s'illumine à la victoire.
    Postcard(usize),
}

impl PlayKind {
    /// Le mode, tel qu'il est noté dans la grille en cours sauvegardée (`Resume::mode`).
    pub fn mode(self) -> u8 {
        match self {
            PlayKind::Campaign(Skill::Lucifer, _) => 5,
            PlayKind::Campaign(..) | PlayKind::Tutorial(_) => 0,
            PlayKind::Trial(_) => 1,
            PlayKind::Gate(_) => 2,
            PlayKind::Daily(_) => 3,
            PlayKind::Chrono(..) => 4,
            PlayKind::Reserve(..) => 6,
            PlayKind::Postcard(_) => 7,
        }
    }

    /// Ce qui identifie la grille en cours dans la sauvegarde : (mode, difficulté, numéro). Rien pour le
    /// tutoriel et le Chrono, qui ne se reprennent pas.
    pub fn resume_key(self) -> Option<(u8, Skill, usize)> {
        match self {
            PlayKind::Campaign(Skill::Lucifer, i) => Some((5, Skill::Lucifer, i)),
            PlayKind::Campaign(s, i) => Some((0, s, i)),
            PlayKind::Trial(i) => Some((1, Skill::Hard, i)),
            PlayKind::Gate(i) => Some((2, Skill::Expert, i)),
            PlayKind::Daily(d) => Some((3, Skill::Easy, d as usize)),
            PlayKind::Reserve(s, k) => Some((6, s, crate::save::reserve_key(s, k) as usize)),
            PlayKind::Tutorial(_) | PlayKind::Chrono(..) | PlayKind::Postcard(_) => None,
        }
    }
}

/// Ce que la manche du Chrono affiche sur l'écran de jeu.
#[derive(Clone, Copy, Debug)]
pub struct ChronoHud {
    /// Temps restant et budget (s).
    pub left: f32,
    pub budget: u32,
    /// Part des pièces de la manche posées, et celle du record au même instant (le Fantôme).
    pub mine: f32,
    pub ghost: Option<f32>,
    pub grid: usize,
    pub grids: usize,
}

/// Ce que l'écran demande au menu.
pub enum PlayAction {
    None,
    /// Retour à l'écran d'où l'on vient (la liste des grilles, l'accueil du défi…).
    Home,
    Next,
    Replay,
    /// Le Livre des aurores (Lucifer).
    Book,
    /// L'accueil du jeu.
    Menu,
    /// Les boîtes : jouer une version de ce niveau, ou aller voir le tableau (avec l'objet qui vient de changer et ses
    /// boîtes d'avant).
    Version(u8),
    Tableau(Option<(usize, u8)>),
}

struct Drag {
    start: usize,
    /// Instant de l'appui.
    t0: f32,
    /// Geste annulé (la loupe a quitté sa case).
    cancelled: bool,
    erase: bool,
    moved: bool,
    last: usize,
    /// Cases changées pendant ce glissé (le tic monte d'un cran à chacune).
    count: usize,
    /// Cet appui suit de près un toucher : s'il reste un toucher rapide, il fait le double toucher sur cette
    /// case (celle du premier toucher).
    double: Option<usize>,
    /// La loupe s'est ouverte pendant cet appui : ce n'est plus un toucher rapide.
    looked: bool,
}

/// Le système a repris le geste (volet des notifications, geste Retour) : le doigt n'appuie plus, sans s'être levé.
/// Ce n'est pas un toucher : le geste s'arrête là.
fn geste_repris(en_cours: bool, down: bool, released: bool) -> bool {
    en_cours && !down && !released
}

/// Le double toucher pose une pièce (demande du propriétaire, 06/12/2026 : « appuyer 2 fois par exemple en
/// moins de 0.5 ou 0.7 secondes, à tester/régler au mieux »). Le second appui doit venir au plus tard
/// `DOUBLE_TAP` secondes après que le doigt s'est levé du premier toucher (Android compte 0,3 s ; un peu plus
/// large ici, pour les doigts lents).
const DOUBLE_TAP: f32 = 0.5;
/// Un second appui tenu plus longtemps (ou qui ouvre la loupe) n'est plus un toucher rapide : c'est un
/// toucher simple.
const QUICK_PRESS: f32 = 0.5;
/// Sur les grandes grilles (10×10 et plus, petites cases), un second toucher qui déborde sur une case voisine
/// compte pour la case du premier s'il tombe à moins de cette fraction de case de lui. Deux cases voisines
/// touchées l'une après l'autre en leur milieu sont à une case d'écart : elles restent deux touchers. Pas sur
/// les petites grilles : leurs cases sont assez grandes, et un faux double toucher coûte une erreur.
const DOUBLE_SLOP: f32 = 0.3;

/// Le dernier toucher simple, en attente d'un éventuel second toucher.
#[derive(Clone, Copy)]
struct LastTap {
    cell: usize,
    /// Instant où le doigt s'est levé.
    t: f32,
    pos: Vec2,
    /// Ce toucher a enlevé une croix (si aucun second toucher ne suit, le jeu dit une fois comment on pose
    /// une pièce).
    uncrossed: bool,
}

/// Un son programmé : une note de ligne, ou un effet.
#[derive(Clone, Copy)]
enum Ev {
    Note(usize),
    Fx(Sfx),
    /// Une pièce saute (victoire) et soulève des feuilles.
    Envol(usize),
}

struct Outcome {
    won: bool,
    /// Gagnée avec les croix automatiques (🪄) : ni étoiles ni record à la main, un tableau à part.
    wand: bool,
    stars: u8,
    secs: u32,
    errors: u32,
    record: bool,
    under: bool,
    /// Ni erreur ni indice (`crate::boites::propre`) : la boîte dorée le demande.
    propre: bool,
    t: f32,
}

struct Particle {
    p: Vec2,
    v: Vec2,
    life: f32,
    col: Color,
    r: f32,
    /// Feuille qui tourbillonne (sinon un rond).
    leaf: bool,
}

/// Une pièce refusée : la case, l'instant, et la pièce avec laquelle elle entre en conflit (s'il y en a une
/// visible : même ligne, colonne, région, ou voisine).
struct Refusal {
    cell: usize,
    t: f32,
    conflict: Option<usize>,
    /// Les cases de la contrainte en conflit (ligne, colonne ou région), ou les deux cases voisines.
    zone: regions::puzzle::Bits,
}

thread_local! {
    /// « Recommencer » une grille (après une pause ou une défaite) : la partie suivante n'ouvre pas de secret,
    /// sa solution est en partie connue.
    static NO_SECRETS_NEXT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// La musique d'une partie qui commence : celle de l'univers `uk` si elle est gagnée, sinon la musique de base
/// (6/12). Rien si elle est éteinte.
fn musique(ctx: &Ctx, kind: PlayKind, uk: usize) -> Option<regions::ambiance::Musique> {
    use regions::ambiance::{Musique, Sequenceur, Univers};
    crate::collection::musique_en_partie(ctx, uk).map(|base| {
        // Le défi du jour : la même graine pour toute la famille (le numéro du jour).
        let graine = if let PlayKind::Daily(d) = kind { d.wrapping_mul(2_654_435_761).max(1) } else { rand::gen_range(1u32, u32::MAX) };
        let u = Univers::TOUS[uk.min(3)];
        Musique::new(base.map_or_else(|| Sequenceur::pour(u, false, graine), |b| Sequenceur::de_base(b, u, graine)), graine)
    })
}

/// Les décors du Calendrier vivant pour une partie (décor seulement, jamais une règle).
#[derive(Clone, Copy, Default)]
struct Fete {
    /// Nadal : neige, houx au cadre, grelots à la victoire.
    nadal: bool,
    /// Inocentada : un bonhomme de papier dans le dos d'une pièce, à la victoire.
    inocentada: bool,
    /// Fève et Befana : une pièce couronnée à la victoire.
    feve: bool,
    /// Le 14/2 : les deux pièces les plus proches s'envoient un cœur de papier.
    coeur: bool,
    /// Le 1/4 : un poisson de papier dans le dos d'une pièce.
    poisson: bool,
    /// Toca madera : chaque pièce touche du bois (du fer en italien).
    toca: bool,
    /// En italien, on touche du fer.
    iron: bool,
    /// Le 14/3 : un cercle tracé sur la grille.
    pi: bool,
    /// Le soir du 19/3, si la falla n'a pas encore brûlé cette année : la victoire l'embrase.
    crema: bool,
    /// Le ciel du fond (la seule chose qui change pendant une grille) : la lune, l'éclipse, les étoiles
    /// filantes, les lucioles.
    moon: bool,
    eclipse: bool,
    shooting: bool,
    fireflies: bool,
    /// Le jour (pour tirer la pièce couronnée ou décorée).
    day: u32,
}

impl Fete {
    fn of(ctx: &Ctx, kind: &PlayKind) -> Fete {
        if matches!(kind, PlayKind::Tutorial(_)) {
            return Fete::default();
        }
        use regions::calendrier::Evenement as E;
        let (day, _, ev) = crate::live_now(ctx);
        let has = |e: E| ev.contains(&e);
        let (y, _, _) = regions::daily::ymd(day);
        Fete {
            nadal: has(E::Nadal),
            inocentada: has(E::Inocentada),
            feve: has(E::FeveEtBefana),
            coeur: has(E::Coeur),
            poisson: has(E::PoissonDavril),
            toca: has(E::TocaMadera),
            iron: ctx.lang == crate::i18n::Lang::It,
            pi: has(E::JourDePi),
            crema: has(E::FallasCrema) && ctx.save.crema_year != y as u16,
            moon: has(E::PleineLune) && !has(E::Eclipse),
            eclipse: has(E::Eclipse),
            shooting: has(E::EtoilesFilantes),
            fireflies: has(E::HerissonsNoctambules) && !has(E::Hibernation),
            day,
        }
    }

    /// Un événement se joue à la victoire (au lieu de l'animation de l'univers).
    fn at_victory(&self) -> bool {
        self.nadal || self.inocentada || self.feve || self.coeur || self.poisson || self.toca || self.pi || self.crema
    }
}

/// La cérémonie d'un déblocage sur l'écran de fin : elle s'ouvre quand la carte de fin devient active, au
/// plus tôt à `at` ; `skip` avance son horloge (un toucher l'écourte) ; `sounded` : le son est parti.
#[derive(Clone)]
struct Ceremony {
    /// Un déblocage, ou plusieurs à la fois : l'étagère.
    ids: Vec<String>,
    at: f32,
    skip: f32,
    sounded: bool,
}

pub struct Play {
    pub kind: PlayKind,
    pub level: Level,
    pub board: Board,
    /// Cases qui pulsent doucement (tutoriel).
    pub pulse: regions::puzzle::Bits,
    /// Cases éclairées (tutoriel).
    pub glow: regions::puzzle::Bits,
    /// Tutoriel : les cases allumées attendent une pièce (et pas une croix).
    pub glow_place: bool,
    /// Tutoriel : la grille de cet écran est finie.
    pub tutorial_won: bool,
    elapsed: f32,
    /// Temps depuis l'ouverture (animations).
    t: f32,
    /// Instant de pose de chaque pièce (pour l'animation d'apparition).
    placed_at: Vec<f32>,
    /// Case refusée qui tremble, et depuis quand.
    refusal: Option<Refusal>,
    drag: Option<Drag>,
    last_tap: Option<LastTap>,
    hint: Option<(Hint, f32)>,
    /// Étape de l'indice affiché : 1 la zone et le nom, 2 la phrase, 3 les marques qui en découlent.
    hint_stage: u8,
    /// Loupe : active pendant l'appui en cours (grandes grilles).
    loupe: bool,
    paused: bool,
    outcome: Option<Outcome>,
    particles: Vec<Particle>,
    /// Sons programmés (instant, son).
    sched: Vec<(f32, Ev)>,
    lives: Option<u32>,
    /// Le mode « avec vies » (`docs/idees/vies.md`) : les cœurs (dans `lives` et `flames_out`, comme les
    /// flammes de Lucifer), les indices payés par une ampoule, et l'ampoule gagnée à la victoire.
    hearts: bool,
    bulb_hints: u32,
    bulb_won: bool,
    /// Les vies : la grille (pièces, croix, cases refusées) au moment où le dernier indice a été payé. Tant
    /// qu'elle n'a pas changé, ce même indice se revoit sans être payé une deuxième fois.
    paid_hint: Option<[regions::puzzle::Bits; 3]>,
    /// Couleur de chaque région (indice dans les couleurs de l'univers).
    colors: Vec<usize>,
    hints_free: bool,
    hints_allowed: bool,
    /// Une seule erreur perd la grille (Épreuve d'entrée).
    sudden_death: bool,
    /// Variante cavalier : les cases de cavalier s'allument une seconde à chaque pose (pas en Lucifer).
    show_jumps: bool,
    /// Leçon muette d'une variante en cours : son instant de départ.
    lesson: Option<f32>,
    /// L'habillage de cette grille (l'univers, avec le porc-épic pour « Piquants longs » au Pré).
    look: Universe,
    /// L'univers de la partie (le Pré pour le tutoriel) : ses notes, ses particules, sa victoire.
    uni: usize,
    best_before: u32,
    /// La grille a changé depuis le dernier enregistrement (un glissé l'enregistre quand le doigt se lève).
    unsaved: bool,
    /// Lucifer : la nuit, les flammes pour vies, l'aube à la victoire.
    lucifer: bool,
    /// Lucifer : l'instant où chaque flamme s'est éteinte (la première à gauche).
    flames_out: [f32; 3],
    /// Défi du jour : le rideau cache la grille ; l'instant où on l'a levé (rien : il est baissé).
    curtain: Option<Option<f32>>,
    /// Le journal des poses (les cases du message partagé du défi).
    pub log: PlaceLog,
    /// Les gestes qui comptent pour les modes secrets.
    trace: regions::secrets::Trace,
    /// La musique d'ambiance (allumée, gagnée pour cet univers ; jamais au tutoriel, au Chrono ni en Lucifer).
    amb: Option<regions::ambiance::Musique>,
    /// Une partie qui n'a jamais de musique d'ambiance (Lucifer, tutoriel, Chrono, Épreuve, Porte).
    sans_musique: bool,
    /// Brouillon : activé, et ses pions fantômes (jamais vérifiés).
    draft: bool,
    ghosts: regions::puzzle::Bits,
    /// Heure réelle de la dernière image : un grand saut veut dire un retour d'arrière-plan.
    last_real: f64,
    /// Chrono : la barre de temps et le Fantôme ; l'instant où la grille a été finie.
    pub hud: Option<ChronoHud>,
    chrono_done: Option<f32>,
    /// Lucifer : la tentative est comptée au premier geste (pas à la simple ouverture).
    try_counted: bool,
    /// Des croix automatiques ont servi (le 🪄 du message partagé), quel que soit le réglage à la fin.
    auto_used: bool,
    /// Défi du jour : dernier enregistrement du temps (le chrono ne recule jamais).
    saved_at: f32,
    /// Ce que le joueur a équipé : l'effet de victoire, le cadre, les étincelles de pose, la comète du
    /// Chrono et son cadran (0 horloge, 1 sablier, 2 doré).
    victory: crate::effects::Victory,
    frame: crate::effects::Frame,
    sparkles: bool,
    comet: bool,
    dial: u8,
    /// La traînée du doigt (comète du Chrono) : positions et instants.
    trail: Vec<(Vec2, f32)>,
    /// Un déblocage à présenter sur l'écran de fin, et l'instant où sa cérémonie commence.
    ceremony: Option<Ceremony>,
    /// Le Calendrier vivant de cette partie : les décors du jour (lus à l'ouverture), et le moment rare tiré
    /// à la victoire.
    fete: Fete,
    rare: Option<crate::fetes::Rare>,
    /// Carte postale : les cases qui dessinent sa forme (révélées à la victoire).
    shape: regions::puzzle::Bits,
    /// Étoiles de la carte de fin déjà sonnées (chacune sonne quand elle apparaît).
    stars_rung: u8,
    /// Réglages : Mode vitesse, animations réduites, rejeu accéléré, gaucher, repères de « Deux par ligne ».
    speed: bool,
    calm: bool,
    quick_replay: bool,
    left_handed: bool,
    pair_dots: bool,
    /// Les marques après chaque geste (le rejeu accéléré), et l'instant où le rejeu a commencé.
    history: Vec<(regions::puzzle::Bits, regions::puzzle::Bits)>,
    replay: Option<f32>,
    /// L'histoire récente de chaque case, pour le dessin.
    marques: crate::anim::Marques,
    /// Un niveau à boîtes : la version jouée (0 normale, 1 corsée, 2 ardue), l'ouverture de la boîte gagnée, et si elle
    /// a été vue jusqu'au bout.
    pub version: u8,
    ouverture: Option<crate::boites::Ouverture>,
    ouverte: bool,
}

/// La vague de victoire laisse d'abord la dernière pièce se poser.
const VAGUE_DEBUT: f32 = 0.16;

/// La durée du rejeu accéléré.
const REPLAY_SECS: f32 = 3.0;

/// Le temps que met la carte de fin à être presque en place : ses boutons répondent à partir de là.
const CARTE_VUE: f32 = 0.2;

/// Identifiant du conseil « leçon vue » d'une variante.
fn lesson_tip(variant: u8) -> &'static str {
    if variant == 1 {
        "lesson_x2"
    } else {
        "lesson_knight"
    }
}

/// Le bouton « maison » de l'en-tête : retour au menu.
const HOME_BUTTON: Vec2 = vec2(V_W - 64.0, 70.0);

/// Le plateau : un carré centré sous l'en-tête.
fn board_rect() -> Rect {
    Rect::new(24.0, 216.0, V_W - 48.0, V_W - 48.0)
}

pub fn fmt_time(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

impl Play {
    pub fn new(level: Level, kind: PlayKind, ctx: &Ctx) -> Play {
        Play::avec_version(level, kind, 0, ctx)
    }

    /// Une version d'un niveau à boîtes.
    pub fn version(skill: Skill, i: usize, version: u8, ctx: &Ctx) -> Play {
        let level = match version {
            0 => ctx.campaigns[skill.index()][i].clone(),
            v => ctx.versions[skill.index()][i][v as usize - 1].clone(),
        };
        Play::avec_version(level, PlayKind::Campaign(skill, i), version, ctx)
    }

    fn avec_version(level: Level, kind: PlayKind, version: u8, ctx: &Ctx) -> Play {
        // Une grille commence : l'aperçu d'une musique s'arrête.
        crate::apercu::arreter(&ctx.audio);
        let (skill, tutorial) = match kind {
            PlayKind::Campaign(s, _) | PlayKind::Reserve(s, _) => (s, false),
            PlayKind::Postcard(_) => (Skill::Medium, false),
            PlayKind::Tutorial(_) => (Skill::Easy, true),
            PlayKind::Trial(_) | PlayKind::Daily(_) => (Skill::Hard, false),
            PlayKind::Gate(_) => (Skill::Expert, false),
            PlayKind::Chrono(..) => (Skill::Medium, false),
        };
        // Épreuve et Porte : une erreur perd la grille, aucun indice.
        let trial = matches!(kind, PlayKind::Trial(_) | PlayKind::Gate(_));
        let chrono = matches!(kind, PlayKind::Chrono(..));
        let campaign = matches!(kind, PlayKind::Campaign(..) | PlayKind::Reserve(..));
        let variant = variant_of(&level.p);
        // Le tutoriel se joue toujours dans le Pré, avec ses hérissons (ses phrases en parlent).
        let uk = if tutorial { 0 } else { ctx.universe };
        // Au tutoriel, le Pré d'origine (sans variante de pièce équipée : ses phrases parlent de hérissons).
        let mut look = if tutorial { univers::UNIVERSES[0] } else { crate::current_look_of(ctx, uk) };
        if level.p.knight && look.piece == univers::Piece::Hedgehog {
            look.piece = univers::Piece::Porcupine;
        }
        let lucifer = skill == Skill::Lucifer;
        // Pas de croix automatiques en Lucifer, à l'Épreuve, à la Porte ni au Chrono : ces chemins se font à la
        // main.
        let auto = ctx.save.auto_cross && !lucifer && !trial && !matches!(kind, PlayKind::Chrono(..));
        let n = level.p.n as usize;
        let colors = univers::assign_colors(&level.p.region_ids(), n, &univers::UNIVERSES[uk]);
        let mut play = Play {
            colors,
            kind,
            board: Board::new(&level.p, auto && !tutorial),
            pulse: 0,
            glow: 0,
            glow_place: false,
            tutorial_won: false,
            level,
            elapsed: 0.0,
            t: 0.0,
            placed_at: vec![-1.0; n * n],
            refusal: None,
            drag: None,
            last_tap: None,
            hint: None,
            hint_stage: 0,
            loupe: false,
            paused: false,
            outcome: None,
            particles: Vec::new(),
            sched: Vec::new(),
            lives: if lucifer || (ctx.save.lives && crate::vies::applies(kind)) { Some(3) } else { None },
            hearts: !lucifer && ctx.save.lives && crate::vies::applies(kind),
            bulb_hints: 0,
            bulb_won: false,
            paid_hint: None,
            // (La corsée et l'ardue se paient, comme les autres campagnes : gratuits, ils donneraient la boîte dorée.)
            hints_free: skill == Skill::Easy && campaign && version == 0,
            hints_allowed: !lucifer && !tutorial && !trial && !chrono,
            sudden_death: trial,
            show_jumps: !lucifer,
            lesson: if variant != 0 && !tutorial && !ctx.save.tip_seen(lesson_tip(variant)) { Some(0.0) } else { None },
            look,
            uni: uk,
            best_before: match kind {
                PlayKind::Campaign(s, i) if version > 0 => ctx.save.version_best(s, i, version),
                PlayKind::Campaign(s, i) if auto => ctx.save.level_auto_best(s, i),
                PlayKind::Campaign(s, i) => ctx.save.level_best(s, i),
                _ => 0,
            },
            unsaved: false,
            lucifer,
            flames_out: [-1.0; 3],
            curtain: if matches!(kind, PlayKind::Daily(_)) { Some(None) } else { None },
            log: PlaceLog::default(),
            trace: if NO_SECRETS_NEXT.with(|c| c.replace(false)) { regions::secrets::Trace::default() } else { regions::secrets::Trace::new() },
            amb: if lucifer || tutorial || chrono || trial { None } else { musique(ctx, kind, uk) },
            sans_musique: lucifer || tutorial || chrono || trial,
            draft: false,
            ghosts: 0,
            last_real: 0.0,
            hud: None,
            chrono_done: None,
            try_counted: !lucifer,
            auto_used: false,
            saved_at: 0.0,
            victory: crate::collection::victory(ctx),
            frame: crate::collection::frame(ctx),
            sparkles: crate::collection::equipped(ctx, "fx:etincelles"),
            comet: chrono && crate::collection::equipped(ctx, "chrono:comete"),
            dial: if crate::collection::equipped(ctx, "chrono:dore") {
                2
            } else if crate::collection::equipped(ctx, "chrono:sablier") {
                1
            } else {
                0
            },
            trail: Vec::new(),
            ceremony: None,
            stars_rung: 0,
            fete: Fete::of(ctx, &kind),
            rare: None,
            shape: match kind {
                PlayKind::Postcard(k) => ctx.postcards.get(k).map_or(0, regions::cartes::shape_cells),
                _ => 0,
            },
            speed: ctx.save.speed,
            calm: ctx.save.reduce_motion,
            quick_replay: ctx.save.quick_replay && !tutorial && !chrono,
            left_handed: ctx.save.left_handed,
            pair_dots: ctx.save.pair_dots,
            history: vec![(0, 0)],
            replay: None,
            marques: crate::anim::Marques::new(n * n, 0, 0),
            version,
            ouverture: None,
            ouverte: false,
        };
        play.restore(ctx);
        play.marques = crate::anim::Marques::new(n * n, play.board.stars, play.board.crosses);
        play
    }

    pub fn cell_at(&self, p: Vec2) -> Option<usize> {
        let r = board_rect();
        if !r.contains(p) {
            return None;
        }
        let n = self.board.n();
        let s = r.w / n as f32;
        let c = ((p.x - r.x) / s) as usize;
        let row = ((p.y - r.y) / s) as usize;
        if c < n && row < n {
            Some(row * n + c)
        } else {
            None
        }
    }

    pub fn cell_center(&self, i: usize) -> Vec2 {
        let r = board_rect();
        let n = self.board.n();
        let s = r.w / n as f32;
        vec2(r.x + (i % n) as f32 * s + s * 0.5, r.y + (i / n) as f32 * s + s * 0.5)
    }

    fn errors_total(&self) -> u32 {
        self.board.errors + if self.hints_free { 0 } else { self.board.hints }
    }

    /// La musique d'ambiance, à chaque image (`regions::ambiance::Musique`) : elle joue dès l'ouverture, jamais
    /// pendant la pause, le rideau, la leçon, ni après la victoire.
    fn ambient_tick(&mut self, ctx: &Ctx, dt: f32) {
        let Some(a) = self.amb.as_mut() else { return };
        let image = a.image(
            dt,
            regions::ambiance::Partie {
                arret: self.paused || self.curtain == Some(None) || self.lesson.is_some(),
                finie: self.outcome.is_some(),
                geste: self.board.stars != 0 || self.board.crosses != 0,
                poses: self.board.stars.count_ones(),
                total: self.board.n() as u32 * self.board.g.k,
                secs: self.elapsed,
                t: self.t,
                prete: ctx.audio.ambient.as_ref().is_some_and(|b| b.universe == self.uni && b.base == a.seq.base()),
            },
        );
        ctx.audio.musique(&image);
    }

    /// Un toucher simple (`double` faux) ou un double toucher sur la case `i`. Rend ce qu'il a produit.
    fn handle_tap(&mut self, i: usize, double: bool, ctx: &mut Ctx) -> Tap {
        let r = if double { self.board.double_tap(i) } else { self.board.tap(i) };
        match r {
            Tap::Crossed => {
                self.trace.crossed(i);
                ctx.audio.play(Sfx::Cross);
            }
            Tap::Uncrossed => {
                self.trace.uncrossed(i);
                ctx.audio.uncross();
            }
            Tap::Placed => {
                self.trace.placed(i);
                if let Some(a) = &mut self.amb {
                    a.seq.on_pose(i / self.board.n());
                }
                // Les croix automatiques ont servi (pas seulement été permises) : la grille sera 🪄.
                self.auto_used |= self.board.auto != 0;
                self.placed_at[i] = self.t;
                self.log.placed(i, self.board.errors, self.board.hints);
                ctx.audio.place(self.uni, i / self.board.n());
                ctx.save.vibre(10);
                self.burst(i, 8, ctx);
            }
            Tap::Won => {
                self.trace.placed(i);
                if let Some(a) = &mut self.amb {
                    a.seq.on_pose(i / self.board.n());
                }
                self.auto_used |= self.board.auto != 0;
                self.placed_at[i] = self.t;
                self.log.placed(i, self.board.errors, self.board.hints);
                ctx.audio.place(self.uni, i / self.board.n());
                // La grille est résolue : un coup franc (puis un petit à chaque étoile).
                ctx.save.vibre(35);
                if matches!(self.kind, PlayKind::Tutorial(k) if k + 1 < crate::tuto::STEPS) {
                    self.tutorial_won = true;
                } else if matches!(self.kind, PlayKind::Chrono(..)) {
                    // Chrono : la manche continue ; la grille saute, puis la suivante arrive.
                    self.chrono_done = Some(self.t);
                    self.burst(i, 14, ctx);
                } else {
                    self.finish(true, ctx);
                }
            }
            Tap::Wrong => {
                self.trace.other();
                // Deux touchers vite ont tenté une pièce : peut-être voulait-on seulement enlever une croix tout
                // juste posée. Une fois, dire comment on l'enlève.
                // Pas quand ce refus fait perdre la grille (Épreuve, Porte, dernier cœur ou dernière flamme) : le
                // message passerait sur la carte de fin.
                let ends = self.sudden_death || self.lives == Some(1);
                if !matches!(self.kind, PlayKind::Tutorial(_)) && !ends && !ctx.save.tip_seen("tap_once") {
                    ctx.save.mark_tip("tap_once");
                    ctx.toast = Some((tr(ctx.lang, T::TapOnce).to_string(), 0.0));
                }
                if matches!(self.kind, PlayKind::Tutorial(_)) {
                    // Le tutoriel ne compte pas d'erreur, et la case n'est pas barrée de rouge : elle garde une
                    // croix, « pas de hérisson ici ».
                    self.board.errors = 0;
                    self.board.wrong &= !bit(i);
                    self.board.crosses |= bit(i);
                }
                let (conflict, zone) = self.conflict_with(i);
                self.refusal = Some(Refusal { cell: i, t: self.t, conflict, zone });
                ctx.audio.play(Sfx::Wrong);
                // Une pièce refusée : un coup appuyé ; deux quand elle coûte un cœur.
                if self.hearts {
                    ctx.save.vibre_double(50, 70);
                } else {
                    ctx.save.vibre(40);
                }
                // Les vies : une pièce refusée coûte un cœur, même quand l'indice de Facile s'ouvre de lui-même.
                if self.hearts && self.lose_heart(ctx) {
                    self.hint = None;
                    return r;
                }
                // Pas de conflit visible : la pose respectait les règles, mais n'est pas la solution. En
                // Facile, l'indice se propose de lui-même.
                if conflict.is_none() && self.hints_free && self.hints_allowed {
                    if let Some(h) = self.board.take_hint() {
                        if let Some(a) = &mut self.amb {
                            a.seq.on_indice();
                        }
                        if let Hint::Step(st) = &h {
                            crate::collection::on_hint(ctx, st.tech);
                        }
                        self.hint = Some((h, self.t));
                        self.hint_stage = 1;
                        return r;
                    }
                }
                if let (false, Some(l)) = (self.hearts, &mut self.lives) {
                    *l = l.saturating_sub(1);
                    // Une flamme s'éteint (la plus à droite d'abord), avec un « pff ».
                    self.flames_out[*l as usize] = self.t;
                    ctx.audio.play_vol(Sfx::Erase, 0.8);
                    if *l == 0 {
                        self.finish(false, ctx);
                    }
                }
                if self.sudden_death {
                    self.finish(false, ctx);
                }
            }
            Tap::Nothing => {}
        }
        self.hint = None;
        r
    }

    /// Un toucher a enlevé une croix, et aucun second toucher n'a suivi : peut-être voulait-on poser une pièce.
    /// Le dire une fois (au tutoriel, chaque fois, mais seulement aux écrans où l'on pose une pièce : ailleurs,
    /// on y barre des cases, et enlever une croix n'a rien d'une pièce manquée).
    fn tip_tap_twice(&mut self, ctx: &mut Ctx) {
        let tuto = match self.kind {
            PlayKind::Tutorial(k) if !crate::tuto::places_a_piece(k) => return,
            PlayKind::Tutorial(_) => true,
            _ => false,
        };
        if tuto || !ctx.save.tip_seen("tap_twice") {
            ctx.save.mark_tip("tap_twice");
            ctx.toast = Some((tr(ctx.lang, T::TapTwice).to_string(), 0.0));
        }
    }

    /// Les vies : un cœur s'éteint (le plus à droite d'abord), avec le « pff » des flammes de Lucifer. Vrai si
    /// c'était le dernier : la grille est perdue.
    fn lose_heart(&mut self, ctx: &mut Ctx) -> bool {
        let Some(l) = &mut self.lives else { return false };
        *l = l.saturating_sub(1);
        let left = *l;
        self.flames_out[left as usize] = self.t;
        ctx.audio.play_vol(Sfx::Erase, 0.8);
        if left == 0 {
            self.finish(false, ctx);
            return true;
        }
        false
    }

    /// Les vies : un nouvel indice est-il permis ? Montrer l'étape suivante d'un indice déjà pris ne coûte
    /// rien ; sinon, l'indice est gratuit (Facile), payé par une ampoule, ou payé par un cœur qui n'est pas le
    /// dernier.
    fn hint_ok(&self, ctx: &Ctx) -> bool {
        !self.hearts || self.hint.is_some() || self.hint_again() || crate::vies::hint_ok(self.lives.unwrap_or(0), ctx.save.bulbs, self.hints_free)
    }

    /// Les vies : la grille telle que l'indice la voit (pièces, croix, cases refusées).
    fn board_state(&self) -> [regions::puzzle::Bits; 3] {
        [self.board.stars, self.board.crosses, self.board.wrong]
    }

    /// Les vies : l'indice déjà payé a été refermé (un toucher sans effet, Annuler puis Refaire), mais la
    /// grille n'a pas changé : le redemander le rouvre sans le payer encore.
    fn hint_again(&self) -> bool {
        self.hearts && self.hint.is_none() && self.paid_hint == Some(self.board_state())
    }

    /// Les vies : paie l'indice qu'on vient de prendre (rien en Facile ; une ampoule s'il en reste ; sinon un
    /// cœur).
    fn pay_hint(&mut self, ctx: &mut Ctx) {
        if !self.hearts || self.hints_free {
            return;
        }
        if ctx.save.bulbs > 0 {
            ctx.save.bulbs -= 1;
            self.bulb_hints += 1;
        } else {
            self.lose_heart(ctx);
        }
        self.paid_hint = Some(self.board_state());
        // La réserve d'ampoules est dans la sauvegarde : l'écrire tout de suite (une carte postale n'a pas de
        // grille en cours).
        if self.kind.resume_key().is_some() {
            self.persist(ctx);
        } else {
            ctx.save.store();
        }
    }

    /// Tutoriel : la case `i` reçoit une pièce, avec son animation.
    pub fn demo_place(&mut self, i: usize, ctx: &Ctx) {
        self.placed_at[i] = self.t;
        ctx.audio.place(self.uni, i / self.board.n());
    }

    /// En quittant : met à jour le temps de la grille en cours, si c'est bien elle qui est enregistrée (une
    /// grille seulement regardée n'efface jamais celle qu'on avait commencée).
    fn persist_time(&self, ctx: &mut Ctx) {
        let Some((mode, skill, i)) = self.kind.resume_key() else { return };
        let mine = ctx.save.resume_of(mode, i as u32).map_or(false, |r| r.mode == mode && r.skill as usize == skill.index() && r.level as usize == i && r.version == self.version);
        // Le défi du jour s'enregistre toujours dès que le rideau est levé : son chrono ne recule jamais.
        let daily_started = matches!(self.kind, PlayKind::Daily(_)) && matches!(self.curtain, Some(Some(_)));
        if mine || daily_started {
            self.persist(ctx);
        }
    }

    /// Mémorise la grille en cours dans la sauvegarde (reprise après fermeture du jeu).
    fn persist(&self, ctx: &mut Ctx) {
        let Some((mode, skill, i)) = self.kind.resume_key() else { return };
        if self.outcome.is_some() {
            return;
        }
        let list = |b: regions::puzzle::Bits| cells(b).map(|i| i as u8).collect::<Vec<u8>>();
        ctx.save.set_resume(mode, i as u32, Some(crate::save::Resume {
            mode: self.kind.mode(),
            skill: skill.index() as u8,
            level: i as u32,
            stars: list(self.board.stars),
            crosses: list(self.board.crosses),
            auto: list(self.board.auto),
            wrong: list(self.board.wrong),
            errors: self.board.errors,
            hints: self.board.hints,
            elapsed: self.elapsed,
            log: self.log.flat(),
            auto_used: self.auto_used || self.board.auto != 0,
            trace: self.trace.clone(),
            lives: self.hearts,
            bulb_hints: self.bulb_hints,
            hint_paid: self.hearts && self.paid_hint == Some(self.board_state()),
            version: self.version,
        }));
        ctx.save.store();
    }

    /// Reprend la grille enregistrée si c'est celle-ci.
    fn restore(&mut self, ctx: &Ctx) {
        let Some((mode, skill, i)) = self.kind.resume_key() else { return };
        let Some(r) = ctx.save.resume_of(mode, i as u32) else { return };
        if r.mode != self.kind.mode() || r.skill as usize != skill.index() || r.level as usize != i || r.version != self.version {
            return;
        }
        let bits = |v: &Vec<u8>| v.iter().fold(0u128, |m, &c| m | bit(c as usize));
        // On ne reprend que des pièces justes.
        self.board.stars = bits(&r.stars) & self.board.solution;
        self.board.crosses = bits(&r.crosses) & !self.board.stars;
        self.board.auto = bits(&r.auto) & self.board.crosses;
        self.board.wrong = bits(&r.wrong) & !self.board.solution;
        self.board.errors = r.errors;
        self.board.hints = r.hints;
        self.elapsed = r.elapsed;
        self.log = PlaceLog::from_flat(&r.log);
        self.auto_used |= r.auto_used;
        // La trace des secrets : reprise telle quelle ; une partie entamée sous une version sans trace ne
        // déclenche rien.
        if r.trace.live {
            self.trace = r.trace.clone();
        } else if !(r.stars.is_empty() && r.crosses.is_empty() && r.elapsed == 0.0) {
            self.trace = regions::secrets::Trace::default();
        }
        // Une grille reprise a déjà compté sa tentative.
        self.try_counted = true;
        // Les vies : la grille garde la règle de son ouverture (une grille d'avant le réglage n'en a pas).
        if !self.lucifer {
            self.hearts = r.lives && crate::vies::applies(self.kind);
            self.bulb_hints = r.bulb_hints;
            self.lives = if self.hearts { Some(crate::vies::HEARTS) } else { None };
        }
        if let Some(l) = &mut self.lives {
            *l = if self.hearts { crate::vies::hearts_left(r.errors, r.hints, r.bulb_hints, self.hints_free) } else { l.saturating_sub(r.errors) };
            for k in (*l as usize)..3 {
                self.flames_out[k] = -10.0;
            }
        }
        // Une grille reprise a déjà montré sa leçon.
        self.lesson = None;
        // Une grille déjà entamée s'ouvre sur la pause : « Reprendre » ou « Recommencer » (on ne retombe pas en
        // silence sur une erreur faite plus tôt ; retour du propriétaire, 30/11/2026).
        if !r.stars.is_empty() || !r.crosses.is_empty() || !r.wrong.is_empty() || r.errors > 0 || r.hints > 0 {
            self.paused = true;
        }
        // Les vies : l'indice payé avant la fermeture se rouvre sans être payé encore.
        if self.hearts && r.hint_paid {
            self.paid_hint = Some(self.board_state());
        }
    }

    /// La carte de fin est ouverte.
    pub fn has_outcome(&self) -> bool {
        self.outcome.is_some()
    }

    pub fn time(&self) -> f32 {
        self.t
    }

    /// En pause (le Chrono arrête alors la manche).
    pub fn is_paused(&self) -> bool {
        self.paused || self.lesson.is_some()
    }

    /// La pièce posée avec laquelle une pièce en `i` serait en conflit visible, et la zone du conflit.
    fn conflict_with(&self, i: usize) -> (Option<usize>, regions::puzzle::Bits) {
        let g = &self.board.g;
        let k = g.k;
        for j in cells(self.board.stars) {
            if g.nbr[i] & bit(j) != 0 {
                return (Some(j), bit(i) | bit(j));
            }
        }
        for u in [Unit::Row(g.row_of(i) as u8), Unit::Col(g.col_of(i) as u8), Unit::Region(g.region_of[i])] {
            let m = g.mask(u);
            if (m & self.board.stars).count_ones() >= k {
                return (cells(m & self.board.stars).next(), m);
            }
        }
        (None, 0)
    }

    fn burst(&mut self, i: usize, count: usize, _ctx: &Ctx) {
        if self.calm {
            return;
        }
        let c = self.cell_center(i);
        let u = &univers::UNIVERSES[self.uni];
        for k in 0..count {
            let a = k as f32 / count as f32 * std::f32::consts::TAU + rand::gen_range(-0.3, 0.3);
            let sp = rand::gen_range(120.0, 260.0);
            self.particles.push(Particle {
                p: c,
                v: vec2(a.cos(), a.sin()) * sp,
                life: rand::gen_range(0.35, 0.6),
                col: shade(u.regions[self.colors[self.board.g.region_of[i] as usize]], 0.8),
                r: rand::gen_range(3.0, 7.0),
                leaf: false,
            });
        }
    }

    fn finish(&mut self, won: bool, ctx: &mut Ctx) {
        if self.outcome.is_some() {
            return;
        }
        // Au moins une seconde : 0 veut dire « pas de record » dans la sauvegarde.
        let secs = (self.elapsed.round() as u32).max(1);
        let errors = self.errors_total();
        let under = secs <= self.temps_vise();
        // Les croix automatiques (🪄) : la grille compte comme finie, mais sans étoiles ; ses temps vont dans un
        // tableau à part. Seuls la campagne (hors Lucifer), la réserve et le défi les permettent (une reprise
        // d'avant la v1.0 ne compte pas ailleurs).
        let auto_ok = matches!(self.kind, PlayKind::Daily(_) | PlayKind::Reserve(..) | PlayKind::Postcard(_)) || matches!(self.kind, PlayKind::Campaign(s, _) if s != Skill::Lucifer);
        let wand = auto_ok && (self.auto_used || self.board.auto != 0);
        let postcard = matches!(self.kind, PlayKind::Postcard(_));
        // Un niveau à boîtes : le compte est celui des boîtes que donne cette version.
        let boites = self.boites();
        let stars = match boites {
            Some(_) if won => crate::boites::gagnees(self.version, under, self.propre(), wand),
            _ if won && !wand && !postcard => 1 + (errors == 0) as u8 + under as u8,
            _ => 0,
        };
        // Le record à battre : celui du tableau où va cette victoire (à la main ou 🪄), lu maintenant (le
        // réglage a pu changer depuis l'ouverture de la grille, et une reprise rapporter des croix 🪄).
        if let PlayKind::Campaign(s, i) = self.kind {
            self.best_before = match self.version {
                0 if wand => ctx.save.level_auto_best(s, i),
                0 => ctx.save.level_best(s, i),
                // La corsée et l'ardue n'ont pas de tableau 🪄 : leur seul record est à la main.
                v => ctx.save.version_best(s, i, v),
            };
        }
        let record = won && matches!(self.kind, PlayKind::Campaign(..)) && !(wand && self.version > 0) && (self.best_before == 0 || secs < self.best_before);
        if won {
            // La musique d'ambiance s'efface, et laisse un bouquet : trois notes en accord sous la mélodie.
            if let Some(a) = &mut self.amb {
                a.seq.on_victoire();
                // Pas en mode vitesse : les étoiles sonnent tout de suite, l'accord frotterait.
                if let Some(b) = ctx.audio.ambient.as_ref().filter(|b| b.universe == self.uni && b.base == a.seq.base() && !self.speed) {
                    for idx in b.bouquet {
                        ctx.audio.ambient_note(idx, regions::ambiance::VOLUME_BOUQUET);
                    }
                }
            }
            // La grille joue sa mélodie, colonne par colonne : la note de la ligne de chaque pièce.
            let n = self.board.n();
            // La dernière pièce finit d'arriver, puis chacune saute sur sa propre note.
            let depart = if self.vague() { VAGUE_DEBUT } else { 0.0 };
            for c in 0..n {
                for i in cells(self.board.stars & self.board.g.cols[c]) {
                    self.sched.push((self.t + depart + c as f32 * 0.09, Ev::Note(i / n)));
                    if self.vague() && !self.calm {
                        self.sched.push((self.t + depart + c as f32 * 0.09, Ev::Envol(i)));
                    }
                }
            }
            if univers::UNIVERSES[self.uni].piece == univers::Piece::Hedgehog {
                self.sched.push((self.t + depart + n as f32 * 0.09 + 0.15, Ev::Fx(Sfx::Sniff)));
            }
            if let Some((m, _, l)) = self.kind.resume_key() {
                ctx.save.set_resume(m, l as u32, None);
            }
            // Les vies : une grille sans faute rapporte une ampoule (trois au plus en réserve).
            if self.hearts && crate::vies::earns_bulb(self.board.errors, self.board.hints, wand) && ctx.save.bulbs < crate::vies::BULBS_MAX {
                ctx.save.bulbs += 1;
                self.bulb_won = true;
            }
            // Une grille déjà gagnée ne compte qu'une fois au Carnet.
            let boites_avant = boites.map_or(0, |(s, i)| ctx.save.level_stars(s, i));
            let first = match self.kind {
                // Chaque version est une grille à elle.
                PlayKind::Campaign(s, i) if boites.is_some() => ctx.save.version_best(s, i, self.version) == 0,
                PlayKind::Campaign(skill, i) => ctx.save.level_stars(skill, i) == 0,
                PlayKind::Daily(day) => ctx.save.day_result(day).is_none(),
                PlayKind::Reserve(s, k) => k as u32 >= ctx.save.reserve_won.get(s.index()).copied().unwrap_or(0),
                PlayKind::Postcard(k) => ctx.postcards.get(k).map_or(false, |c| !ctx.save.postcards_done.contains(&c.forme)),
                _ => true,
            };
            // Et jamais finie, même avec les croix automatiques : pour les modes secrets, plus bas. Lu ici, avant que la
            // victoire soit enregistrée (jusqu'à la v1.4.2, lu après : aucune grille de campagne ne comptait).
            let first_secret = match self.kind {
                PlayKind::Campaign(skill, i) if self.version == 0 => first && !ctx.save.level_done(skill, i),
                PlayKind::Campaign(skill, i) => first && !ctx.save.version_finie_auto(skill, i, self.version),
                _ => first,
            };
            match self.kind {
                PlayKind::Campaign(s, i) if wand && self.version > 0 => ctx.save.version_won_auto(s, i, self.version),
                PlayKind::Campaign(s, i) if self.version > 0 => ctx.save.version_won(s, i, self.version, stars, secs, errors == 0),
                PlayKind::Campaign(skill, i) if wand => {
                    ctx.save.campaign_won_auto(skill, i, secs);
                }
                PlayKind::Campaign(skill, i) => {
                    ctx.save.campaign_won(skill, i, stars, secs, errors == 0);
                    if self.board.errors == 0 && self.board.hints == 0 {
                        ctx.save.mark_flawless(skill, i);
                    }
                }
                PlayKind::Tutorial(_) => ctx.save.mark_tip("tuto_done"),
                PlayKind::Trial(_) => {
                    ctx.save.give(crate::save::OWN_TRIAL);
                    ctx.save.solved_total += 1;
                    ctx.save.perfect_total += 1;
                }
                PlayKind::Gate(_) => {
                    ctx.save.give(crate::save::OWN_GATE);
                    ctx.save.solved_total += 1;
                    ctx.save.perfect_total += 1;
                }
                PlayKind::Daily(day) if ctx.save.day_result(day).is_some() => {
                    // Refait : le résultat officiel (le message partagé) ne bouge pas, seul le temps refait.
                    // Un défi refait avec les croix automatiques ne touche pas au temps refait à la main.
                    if !wand {
                        ctx.save.daily_replayed(day, secs);
                    }
                }
                PlayKind::Daily(day) => {
                    let today = crate::platform::today();
                    ctx.save.daily_won(crate::save::DayResult {
                        day,
                        secs,
                        errors: self.board.errors,
                        hints: self.board.hints,
                        auto_cross: wand,
                        played_on: today,
                        medal: self.level.medal(secs),
                        stars,
                        marks: self.log.marks(self.board.stars),
                        replay_best: 0,
                    });
                }
                PlayKind::Chrono(..) => {}
                PlayKind::Postcard(k) => {
                    // Une carte postale : ni étoiles ni record, seulement « faite » (et comptée une fois).
                    if let Some(c) = ctx.postcards.get(k) {
                        if !ctx.save.postcards_done.contains(&c.forme) {
                            ctx.save.postcards_done.push(c.forme.clone());
                            ctx.save.solved_total += 1;
                        }
                    }
                }
                PlayKind::Reserve(s, k) => {
                    // La réserve libre : pas d'étoiles, mais la patine et les insignes.
                    if ctx.save.reserve_won.len() < Skill::COUNT {
                        ctx.save.reserve_won.resize(Skill::COUNT, 0);
                    }
                    let won = &mut ctx.save.reserve_won[s.index()];
                    *won = (*won).max(k + 1);
                    ctx.save.solved_total += 1;
                    if errors == 0 && !wand {
                        ctx.save.perfect_total += 1;
                    }
                }
            }
            if self.quick_replay {
                self.replay = Some(self.t);
            }
            if let Some((s, i)) = boites.filter(|_| stars > boites_avant) {
                let notes = (0..n).flat_map(|c| cells(self.board.stars & self.board.g.cols[c]).map(move |i| i / n)).collect();
                self.ouverture = Some(crate::boites::Ouverture::new(stars, boites_avant, i, crate::tableau::motif(ctx, s, i), notes, self.speed, self.calm));
            }
            if let PlayKind::Campaign(Skill::Lucifer, i) = self.kind {
                ctx.save.lucifer_won(i, crate::platform::today());
            }
            if !matches!(self.kind, PlayKind::Tutorial(_)) {
                // La patine, le Carnet, puis ce qui est mérité ; une seule cérémonie par écran de fin, après
                // les étoiles (l'aube de Lucifer d'abord).
                // Le Carnet ne compte que les grilles faites à la main.
                crate::collection::on_grid_won(ctx, &self.level, self.board.hints, first && !wand);
                crate::collection::grant(ctx);
                // Une boîte s'ouvre d'abord : l'objet gagné attend qu'elle ait fini (`update_outcome`).
                let at = self.t + if self.ouverture.is_some() { f32::MAX } else if self.lucifer { 3.6 } else if self.speed { 0.3 } else { self.carte_a(true) + 1.05 };
                let ids = crate::collection::next_ceremony(ctx);
                self.ceremony = (!ids.is_empty()).then(|| Ceremony { ids, at, skip: 0.0, sounded: false });
            }
            // Les modes secrets : encore fermés, comptés en silence (le mode ombre, verdict §6). Seulement à la
            // première victoire d'une grille (même gagnée avec les croix automatiques) : rejouée, sa solution est
            // connue.
            if first_secret && !matches!(self.kind, PlayKind::Tutorial(_) | PlayKind::Chrono(..)) {
                let order: Vec<usize> = self.log.entries.iter().map(|&(c, _)| c as usize).collect();
                let won = regions::secrets::Won {
                    n: self.board.n(),
                    k: self.board.g.k,
                    helped: self.auto_used || self.board.auto != 0 || self.board.errors > 0 || self.board.hints > 0,
                    order: &order,
                    trace: &self.trace,
                };
                for sec in regions::secrets::found(&won) {
                    ctx.save.ombre_seen(regions::secrets::ombre_slot(sec, self.board.n()));
                }
            }
            // La première victoire du soir du 19 mars brûle la falla (celle de l'accueil disparaît).
            if self.fete.crema && !self.lucifer && !self.speed {
                ctx.save.crema_year = regions::daily::ymd(self.fete.day).0 as u16;
            }
            if self.fete.toca && !self.lucifer && !self.speed {
                // Après le rejeu accéléré, s'il y en a un (le bois arrive avec la fête).
                self.sched.push((self.t + self.extra_delay(true), Ev::Fx(Sfx::Knock)));
            }
            ctx.save.store();
            // Un moment rare, environ une victoire sur 40 (hors tutoriel, Chrono et Lucifer ; jamais un jour de
            // fête). Au défi du jour, la graine est le numéro du défi : toute la famille voit le même.
            let rare_ok = !ctx.save.calendar_off && !self.lucifer && !self.fete.at_victory() && !matches!(self.kind, PlayKind::Tutorial(_) | PlayKind::Chrono(..));
            if rare_ok {
                let roll = match self.kind {
                    PlayKind::Daily(day) => (regions::daily::number(day) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32,
                    _ => rand::gen_range(0u64, 1 << 32),
                };
                if roll % 40 == 0 {
                    use crate::fetes::Rare;
                    self.rare = Some(match self.uni {
                        0 if roll % 80 == 0 => Rare::Swallow,
                        0 => Rare::BabyHedgehog,
                        1 => Rare::Fish,
                        2 => Rare::Comet,
                        _ => Rare::MapleLeaf,
                    });
                }
            }
            let u = &univers::UNIVERSES[self.uni];
            let own_effect = self.victory != crate::effects::Victory::Default && !self.lucifer;
            // L'événement du jour ou le moment rare remplace les feuilles et les confettis.
            let fete_shown = (self.fete.at_victory() || self.rare.is_some()) && !self.speed && !self.lucifer;
            if own_effect || self.calm || fete_shown || self.vague() {
                // L'effet de victoire équipé remplace les feuilles et les confettis. (Sinon, elles s'envolent de
                // chaque pièce quand elle saute.)
            } else if u.piece == univers::Piece::Hedgehog {
                // Douze feuilles qui tourbillonnent au-dessus du plateau.
                let r = board_rect();
                for k in 0..12 {
                    self.particles.push(Particle {
                        p: vec2(r.x + r.w * (k as f32 + 0.5) / 12.0, r.y + rand::gen_range(0.0, r.h * 0.6)),
                        v: vec2(rand::gen_range(-80.0, 80.0), rand::gen_range(-260.0, -140.0)),
                        life: rand::gen_range(1.1, 1.6),
                        col: [univers::hex(0x86B67A), univers::hex(0xC5913A), univers::hex(0xC7CA62)][k % 3],
                        r: rand::gen_range(9.0, 14.0),
                        leaf: true,
                    });
                }
            } else {
                // Confettis aux couleurs des régions.
                for k in 0..90 {
                    let x = rand::gen_range(0.0, V_W);
                    self.particles.push(Particle {
                        p: vec2(x, rand::gen_range(-200.0, 0.0)),
                        v: vec2(rand::gen_range(-60.0, 60.0), rand::gen_range(200.0, 420.0)),
                        life: rand::gen_range(1.6, 3.0),
                        col: u.regions[k % 11],
                        r: rand::gen_range(5.0, 10.0),
                        leaf: false,
                    });
                }
            }
        } else {
            ctx.audio.play(Sfx::Lose);
            ctx.save.vibre_double(50, 70);
            if let Some((m, _, l)) = self.kind.resume_key() {
                ctx.save.set_resume(m, l as u32, None);
            }
            ctx.save.store();
        }
        self.outcome = Some(Outcome { won, wand: won && wand, stars, secs, errors, record, under, propre: self.propre(), t: self.t });
    }

    /// Dessine d'avance la carte de fin, pendant le préchauffage des glyphes (`prechauffer_grille`) : sans cela, la
    /// première de chaque lancement figeait l'image, le temps de fabriquer ses lettres. Deux fois : avec un record
    /// et sa médaille, puis sans médaille.
    pub fn prechauffer_fin(&self, ctx: &Ctx, inp: &Input, view: Rect) {
        for secs in [1, 5999] {
            let o = Outcome { won: true, wand: false, stars: 3, secs, errors: 0, record: secs == 1, under: true, propre: true, t: -100.0 };
            self.draw_outcome(ctx, &univers::UNIVERSES[self.uni], inp, view, &o);
        }
        if let Some((s, i)) = self.boites() {
            crate::boites::prechauffe(ctx, &univers::UNIVERSES[self.uni], s, i);
        }
    }

    /// Le niveau, s'il a trois versions et trois boîtes.
    fn boites(&self) -> Option<(Skill, usize)> {
        match self.kind {
            PlayKind::Campaign(s, i) if crate::boites::concerne(s) => Some((s, i)),
            _ => None,
        }
    }

    /// La grille est encore propre : ni erreur ni indice.
    fn propre(&self) -> bool {
        crate::boites::propre(self.board.errors, self.board.hints)
    }

    /// Le temps à tenir, en secondes : celui de la boîte dorée pour l'ardue, celui de la troisième étoile ailleurs.
    fn temps_vise(&self) -> u32 {
        match self.boites() {
            Some((s, _)) => regions::versions::temps_vise(s, self.version, &self.level),
            None => self.level.target_secs(),
        }
    }

    /// Le temps écoulé depuis que la carte de fin est en place : l'horloge de l'ouverture d'une boîte.
    fn boite_depuis(&self, o: &Outcome) -> f32 {
        self.t - o.t - self.extra_delay(true) - self.carte_a(true) - if self.speed { 0.1 } else { 0.3 }
    }

    pub fn update(&mut self, ctx: &mut Ctx, inp: &Input) -> PlayAction {
        let dt = get_frame_time().clamp(0.0, 0.1);
        self.t += dt;
        self.marques.suit(self.t, self.board.n(), self.board.stars, self.board.crosses, self.board.auto);
        // Sons programmés.
        let now = self.t;
        let due: Vec<Ev> = self.sched.iter().filter(|(t, _)| *t <= now).map(|(_, e)| *e).collect();
        self.sched.retain(|(t, _)| *t > now);
        for e in due {
            match e {
                Ev::Note(row) => ctx.audio.place(self.uni, row),
                Ev::Fx(f) => ctx.audio.play(f),
                Ev::Envol(i) => self.envol(i),
            }
        }
        for p in &mut self.particles {
            p.p += p.v * dt;
            if p.leaf {
                p.v.y += 260.0 * dt;
                p.v.x += (p.life * 9.0).sin() * 400.0 * dt;
            } else {
                p.v.y += 500.0 * dt;
            }
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);

        // Un grand saut d'horloge : le jeu revient de l'arrière-plan. La partie se met en pause (et le rideau
        // du défi se referme : personne n'étudie la grille hors du chrono).
        let real = get_time();
        if self.last_real > 0.0 && real - self.last_real > 1.5 && self.outcome.is_none() && !matches!(self.kind, PlayKind::Tutorial(_)) {
            self.paused = true;
        }
        self.last_real = real;
        // La musique, après la pause d'un retour d'arrière-plan (pas une note juste avant elle).
        self.ambient_tick(ctx, dt);
        if let Some(o) = &self.outcome {
            let _ = o;
            return self.update_outcome(ctx, inp);
        }
        if self.paused {
            if self.curtain.is_some() {
                self.curtain = Some(None);
            }
            // La pause coupe un double toucher.
            self.last_tap = None;
            return self.update_pause(ctx, inp);
        }
        if let Some(t0) = self.lesson {
            // La leçon muette dure 5 s ; un toucher la passe (après un court instant).
            let age = self.t - t0;
            if age > 5.4 || (age > 0.8 && inp.released) {
                self.lesson = None;
                ctx.save.mark_tip(lesson_tip(variant_of(&self.level.p)));
                ctx.save.store();
            }
            return PlayAction::None;
        }
        // Les vies, allumées d'emblée pour un nouveau joueur (12/12/2026) : à sa première grille avec des cœurs,
        // une phrase dit ce qu'ils sont, avant toute erreur (au premier refus, la place est au « Un seul toucher
        // enlève une croix »). Ici, pas dans `Play::new` : le préchauffage de l'accueil en construit une.
        if self.hearts && !ctx.save.tip_seen("hearts") {
            ctx.save.mark_tip("hearts");
            ctx.save.store();
            ctx.toast = Some((tr(ctx.lang, T::LivesDesc).to_string(), 0.0));
        }
        // En-tête : retour au menu, en un toucher (la grille en cours reste enregistrée et se reprend).
        if !matches!(self.kind, PlayKind::Tutorial(_)) && ui::round_button_clicked(inp, HOME_BUTTON, 40.0) {
            ctx.audio.play(Sfx::Click);
            self.persist_time(ctx);
            return PlayAction::Home;
        }
        if !matches!(self.kind, PlayKind::Tutorial(_)) && ui::round_button_clicked(inp, vec2(64.0, 70.0), 40.0) {
            ctx.audio.play(Sfx::Click);
            self.paused = true;
            return PlayAction::None;
        }
        // Défi du jour : le rideau. Le chrono ne part que quand on le touche.
        if self.curtain == Some(None) {
            let r = board_rect();
            if inp.released && r.contains(inp.pos) && r.contains(inp.press_pos) {
                self.curtain = Some(Some(self.t));
                ctx.audio.play(Sfx::Click);
                // Le rideau est levé : le défi est commencé, il s'enregistre.
                self.persist(ctx);
                self.saved_at = self.t;
            }
            return PlayAction::None;
        }
        // Chrono : la grille finie saute un instant, puis la manche passe à la suivante.
        if let Some(t0) = self.chrono_done {
            if self.t - t0 > 0.6 {
                self.chrono_done = Some(f32::MAX);
                return PlayAction::Next;
            }
            return PlayAction::None;
        }
        self.elapsed += dt;
        let before = (self.board.stars, self.board.crosses, self.board.wrong, self.board.hints);
        // Outils du bas : Annuler, Refaire, Brouillon, Indice (pas dans le tutoriel, où ils sont cachés).
        let tools = if matches!(self.kind, PlayKind::Tutorial(_)) { [Rect::new(-1e4, -1e4, 0.0, 0.0); 4] } else { self.tool_rects() };
        if ui::clicked(inp, tools[0]) && self.board.can_undo() {
            ctx.audio.play(Sfx::Click);
            self.board.undo();
            self.trace.rewound();
            self.hint = None;
        }
        if ui::clicked(inp, tools[1]) && self.board.can_redo() {
            ctx.audio.play(Sfx::Click);
            self.board.redo();
            self.trace.rewound();
            self.hint = None;
        }
        if ui::clicked(inp, tools[2]) {
            // Le Brouillon : des pions fantômes, jamais vérifiés. Le couper les efface.
            ctx.audio.play(Sfx::Click);
            self.draft = !self.draft;
            if self.draft {
                self.trace.rewound();
            } else {
                self.ghosts = 0;
            }
        }
        if self.hints_allowed && self.hint_ok(ctx) && ui::clicked(inp, tools[3]) {
            ctx.audio.play(Sfx::Hint);
            if self.hint.is_some() {
                // Le même indice, une étape plus loin : il ne coûte rien de plus. À la 3e étape, rien de plus
                // à montrer tant que la grille n'a pas changé.
                self.hint_stage = (self.hint_stage + 1).min(3);
            } else if self.hint_again() {
                // Les vies : le même indice, sur la même grille, ne se paie pas deux fois.
                if let Some(h) = self.board.hint() {
                    self.hint = Some((h, self.t));
                    self.hint_stage = 1;
                }
            } else if let Some(h) = self.board.take_hint() {
                if let Some(a) = &mut self.amb {
                    a.seq.on_indice();
                }
                if let Hint::Step(st) = &h {
                    crate::collection::on_hint(ctx, st.tech);
                }
                self.hint = Some((h, self.t));
                self.hint_stage = 1;
                self.pay_hint(ctx);
            }
        }
        // Chrono : la comète suit le doigt pendant qu'on glisse.
        if self.comet {
            // Un nouveau toucher commence une nouvelle traînée (pas de trait entre deux touchers).
            if inp.pressed {
                self.trail.clear();
            }
            if inp.down && self.cell_at(inp.pos).is_some() {
                self.trail.push((inp.pos, self.t));
            }
            let now = self.t;
            self.trail.retain(|(_, t)| now - *t < crate::effects::COMET_SECS);
        }

        // Gestes sur le plateau.
        // Le délai du double toucher passé sans second appui : le toucher reste simple.
        if let Some(l) = self.last_tap.filter(|l| self.t - l.t > DOUBLE_TAP) {
            self.last_tap = None;
            if l.uncrossed {
                self.tip_tap_twice(ctx);
            }
        }
        if inp.pressed {
            // Tout appui prend le toucher en attente : il en fait un double toucher, ou il l'oublie (un outil, la
            // pause, une autre case).
            let last = self.last_tap.take();
            if let Some(i) = self.cell_at(inp.pos) {
                let n = self.board.n();
                let slop = if n >= 10 { DOUBLE_SLOP * board_rect().w / n as f32 } else { 0.0 };
                let double = last
                    .filter(|l| !self.draft && self.t - l.t <= DOUBLE_TAP && (l.cell == i || l.pos.distance(inp.pos) <= slop))
                    .map(|l| l.cell);
                self.drag = Some(Drag { start: i, t0: self.t, cancelled: false, erase: self.board.is_cross(i), moved: false, last: i, count: 0, double, looked: false });
                self.loupe = false;
            }
        }
        let big = self.board.n() >= 10;
        if inp.down {
            let here = self.cell_at(inp.pos);
            let mut sound = None;
            let mut erased = false;
            if let Some(d) = &mut self.drag {
                if self.loupe && here != Some(d.start) {
                    // La loupe se ferme dès que le doigt quitte sa case : le geste devient un glissé.
                    self.loupe = false;
                }
                // Une croix qu'un appui long peut effacer (pas une croix rouge, pas en Brouillon, pas au tutoriel où
                // l'on apprend à toucher deux fois). Le seuil est celui d'Android (0,5 s). Sur les grandes grilles,
                // la loupe s'ouvre d'abord (0,3 s), et l'effacement attend 0,9 s. Depuis le double toucher, un
                // toucher simple enlève aussi une croix : l'appui long reste, pour qui l'a appris en v1.3.
                let erasable = self.board.is_cross(d.start) && !self.board.is_wrong(d.start) && !self.draft && !matches!(self.kind, PlayKind::Tutorial(_));
                let hold = if big { 0.9 } else { 0.5 };
                if !d.moved && !d.cancelled && here == Some(d.start) && erasable && self.t - d.t0 > hold {
                    // Un appui long sur une croix l'efface (retour d'une joueuse, 30/11/2026). Le doigt qui bouge
                    // ensuite continue d'effacer, comme un glissé parti de cette croix.
                    if self.board.paint(d.start, true) {
                        d.moved = true;
                        d.erase = true;
                        d.last = d.start;
                        d.count += 1;
                        erased = true;
                    }
                    self.loupe = false;
                } else if !d.moved && !d.cancelled && big && here == Some(d.start) && self.t - d.t0 > 0.3 {
                    self.loupe = true;
                    d.looked = true;
                } else if let Some(i) = here {
                    if i != d.last && !d.cancelled {
                        if !d.moved {
                            d.moved = true;
                            if self.board.paint(d.start, d.erase) {
                                d.count += 1;
                                sound = Some(d.count);
                            }
                        }
                        if self.board.paint(i, d.erase) {
                            d.count += 1;
                            sound = Some(d.count);
                        }
                        d.last = i;
                    }
                }
            }
            if let Some(step) = sound {
                ctx.audio.tick(step - 1);
                self.trace.other();
                self.hint = None;
            }
            if erased {
                ctx.audio.uncross();
                self.trace.other();
                self.hint = None;
            }
        }
        if inp.released {
            self.loupe = false;
            if let Some(d) = self.drag.take() {
                if !d.moved && !d.cancelled {
                    self.marques.lache = Some((d.start, self.t));
                }
                if d.moved {
                    self.board.end_drag();
                } else if !d.cancelled && self.cell_at(inp.pos) == Some(d.start) {
                    if self.draft && !self.board.is_star(d.start) {
                        self.ghosts ^= bit(d.start);
                        ctx.audio.tick(0);
                    } else if let Some(c) = d.double.filter(|_| !d.looked && self.t - d.t0 < QUICK_PRESS) {
                        // Le second toucher, rapide : la pièce est tentée.
                        self.handle_tap(c, true, ctx);
                    } else {
                        let r = self.handle_tap(d.start, false, ctx);
                        // Seul un toucher qui a changé la case attend un second toucher : après un toucher sans
                        // effet (une pièce, une case refusée), un toucher vite à côté, sur une grande grille, ne
                        // doit pas être pris pour son double (relecture de Gemini, 9/12/2026).
                        if matches!(r, Tap::Crossed | Tap::Uncrossed) {
                            self.last_tap = Some(LastTap { cell: d.start, t: self.t, pos: inp.pos, uncrossed: r == Tap::Uncrossed });
                        }
                    }
                }
            }
        }
        let repris = geste_repris(self.drag.is_some(), inp.down, inp.released);
        if repris {
            // Les croix déjà peintes restent (en un seul geste à annuler) ; rien de plus n'est joué.
            self.drag = None;
            self.loupe = false;
            self.board.end_drag();
        }
        self.ghosts &= !self.board.stars;
        self.marques.suit(self.t, self.board.n(), self.board.stars, self.board.crosses, self.board.auto);
        let changed = (self.board.stars, self.board.crosses, self.board.wrong, self.board.hints) != before;
        if changed && !self.try_counted {
            // Lucifer : la tentative compte au premier geste (au Livre des aurores).
            if let PlayKind::Campaign(Skill::Lucifer, i) = self.kind {
                ctx.save.lucifer_try(i);
            }
            self.try_counted = true;
        }
        if changed {
            self.history.push((self.board.stars, self.board.crosses));
        }
        // Un glissé (ou un appui long) change la grille doigt posé : on enregistre quand il se lève, ou quand le système
        // reprend le geste.
        self.unsaved |= changed;
        if (inp.released || repris) && self.unsaved {
            self.unsaved = false;
            self.persist(ctx);
            self.saved_at = self.t;
        } else if matches!(self.kind, PlayKind::Daily(_)) && self.t - self.saved_at > 5.0 {
            // Le défi garde son temps même si l'on ne touche à rien (fermeture brutale du jeu).
            self.persist(ctx);
            self.saved_at = self.t;
        }
        PlayAction::None
    }

    fn update_pause(&mut self, ctx: &mut Ctx, inp: &Input) -> PlayAction {
        let (resume, restart, quit) = pause_rects();
        if self.avis_toucher(ctx, inp) { return PlayAction::None; } // module-retours
        if let Some((_, v)) = volume_rects().into_iter().zip(crate::volumes::RANGEES).find(|(r, _)| ctx.save.sound && ui::clicked(inp, *r)) {
            crate::volumes::toucher(ctx, v);
            // La musique rallumée en cours de partie : elle commence à la reprise.
            if self.amb.is_none() && !self.sans_musique {
                self.amb = musique(ctx, self.kind, self.uni);
            }
        } else if ui::clicked(inp, resume) || ui::round_button_clicked(inp, vec2(64.0, 70.0), 40.0) {
            ctx.audio.play(Sfx::Click);
            crate::volumes::lacher();
            self.paused = false;
        } else if ui::clicked(inp, restart) {
            ctx.audio.play(Sfx::Click);
            if matches!(self.kind, PlayKind::Daily(_)) {
                // Le défi recommence sur place : les erreurs et indices déjà comptés restent (le message
                // partagé ne ment pas), le rideau se rebaisse.
                crate::volumes::lacher();
                self.board.clear();
                // Recommencée, la grille n'ouvre plus de secret (sa solution est en partie connue).
                self.trace = regions::secrets::Trace::default();
                self.ghosts = 0;
                self.hint = None;
                self.hint_stage = 0;
                self.refusal = None;
                self.paused = false;
                self.curtain = Some(None);
                self.persist(ctx);
                return PlayAction::None;
            }
            NO_SECRETS_NEXT.with(|c| c.set(true));
            return PlayAction::Replay;
        } else if ui::clicked(inp, quit) {
            ctx.audio.play(Sfx::Click);
            self.persist_time(ctx);
            return PlayAction::Home;
        }
        PlayAction::None
    }

    /// L'âge de la cérémonie en cours (négatif tant qu'elle attend) : elle s'ouvre quand la carte de fin
    /// devient active (après le rejeu accéléré), au plus tôt à son heure.
    fn ceremony_age(&self) -> Option<f32> {
        let c = self.ceremony.as_ref()?;
        let o = self.outcome.as_ref()?;
        let start = c.at.max(o.t + self.outcome_delay(true));
        Some(self.t - start + c.skip)
    }

    /// L'heure où la carte de fin commence à se montrer, après la fin de la grille et hors rejeu accéléré (l'aube
    /// de Lucifer est plus longue). Le dessin et les boutons la lisent tous les deux.
    fn carte_a(&self, won: bool) -> f32 {
        if self.speed {
            return 0.0;
        }
        let fete = won && !self.lucifer && (self.fete.at_victory() || self.rare.is_some()) && !self.calm;
        match (won, self.lucifer) {
            (true, true) => 2.6,
            (true, false) if fete => 1.6,
            (true, false) if self.calm => 0.6,
            // Quand la dernière pièce retombe.
            (true, false) => (VAGUE_DEBUT + self.board.n() as f32 * 0.09 + 0.2).min(1.1),
            _ => 0.3,
        }
    }

    /// Délai avant que la carte de fin réponde : jamais avant qu'on la voie. (Jusqu'à la v1.4.2, ses boutons
    /// répondaient 0,3 s avant son arrivée : un toucher à ce moment lançait la grille suivante.)
    fn outcome_delay(&self, won: bool) -> f32 {
        self.extra_delay(won) + self.carte_a(won) + if self.speed { 0.05 } else { CARTE_VUE }
    }

    /// La victoire ordinaire, où les pièces sautent chacune sur sa note.
    fn vague(&self) -> bool {
        !self.speed && !self.lucifer && !matches!(self.kind, PlayKind::Chrono(..))
    }

    /// Ce que soulève une pièce qui saute : trois feuilles au Pré, des éclats de sa région ailleurs.
    fn envol(&mut self, i: usize) {
        let own_effect = self.victory != crate::effects::Victory::Default;
        if self.calm || own_effect || self.fete.at_victory() || self.rare.is_some() {
            return;
        }
        let u = &univers::UNIVERSES[self.uni];
        let s = board_rect().w / self.board.n() as f32;
        let c = self.cell_center(i) + vec2(0.0, s * 0.25);
        let pre = u.piece == univers::Piece::Hedgehog;
        let region = u.regions[self.colors[self.board.g.region_of[i] as usize]];
        for k in 0..if pre { 3 } else { 6 } {
            let cote = if k % 2 == 0 { -1.0 } else { 1.0 };
            self.particles.push(Particle {
                p: c + vec2(cote * s * 0.2, 0.0),
                v: vec2(cote * rand::gen_range(50.0, 170.0), rand::gen_range(-330.0, -190.0)),
                life: rand::gen_range(0.7, 1.05),
                col: if pre { [univers::hex(0x86B67A), univers::hex(0xC5913A), univers::hex(0xC7CA62)][(k + i) % 3] } else { mix(region, WHITE, 0.25 * (k % 3) as f32) },
                r: if pre { rand::gen_range(8.0, 13.0) } else { rand::gen_range(4.0, 8.0) },
                leaf: pre,
            });
        }
    }

    /// Le rejeu accéléré retarde la carte de fin (un toucher le passe).
    fn extra_delay(&self, won: bool) -> f32 {
        match (won, self.replay, &self.outcome) {
            (true, Some(r), Some(o)) => (r - o.t + REPLAY_SECS).max(0.0),
            (true, Some(_), None) => REPLAY_SECS,
            _ => 0.0,
        }
    }

    /// Les pièces et les croix à montrer : pendant le rejeu, l'état de la partie à cet instant.
    fn shown_marks(&self) -> (regions::puzzle::Bits, regions::puzzle::Bits) {
        if let (Some(r), Some(o)) = (self.replay, &self.outcome) {
            let k = (self.t - r) / REPLAY_SECS;
            if o.won && (0.0..1.0).contains(&k) && self.history.len() > 1 {
                let i = ((k * self.history.len() as f32) as usize).min(self.history.len() - 1);
                return self.history[i];
            }
        }
        (self.board.stars, self.board.crosses)
    }

    /// À la victoire, l'événement du jour (ou un moment rare) pendant ses 1,5 s, avant la carte de fin.
    fn draw_fete_victory(&self, view: Rect) {
        let Some(o) = self.outcome.as_ref().filter(|o| o.won) else { return };
        if self.speed || self.lucifer {
            return;
        }
        // Après le rejeu accéléré, s'il y en a un : la fête se joue sur la grille finie.
        let age = self.t - o.t - self.extra_delay(true);
        if age < 0.0 {
            return;
        }
        let stars: Vec<usize> = cells(self.board.stars).collect();
        if stars.is_empty() {
            return;
        }
        let s = board_rect().w / self.board.n() as f32;
        let pick = stars[self.fete.day as usize % stars.len()];
        let c = self.cell_center(pick);
        if self.fete.feve {
            crate::fetes::draw_crown(c - vec2(0.0, s * 0.44), s * 0.62);
        }
        if self.fete.inocentada {
            crate::fetes::draw_paper_figure(c + vec2(s * 0.1, s * 0.05), s * 0.7, if self.calm { 0.0 } else { age }, crate::fetes::Paper::Man);
        }
        if self.fete.nadal && !self.calm {
            crate::fetes::draw_bells(vec2(V_W * 0.5, 130.0), 120.0, age);
        }
        use crate::fetes_lot2 as f2;
        if self.fete.poisson {
            crate::fetes::draw_paper_figure(c + vec2(s * 0.1, s * 0.05), s * 0.7, if self.calm { 0.0 } else { age }, crate::fetes::Paper::Fish);
        }
        if self.fete.coeur {
            let pts: Vec<Vec2> = stars.iter().map(|&i| self.cell_center(i)).collect();
            if let Some((a, b)) = f2::closest_pair(&pts) {
                f2::draw_paper_heart(a, b, s * 0.6, age, self.calm);
            }
        }
        if self.fete.toca {
            for &i in &stars {
                f2::draw_touch_wood(self.cell_center(i), s, age, self.fete.iron, self.calm);
            }
        }
        if self.fete.pi {
            let r = board_rect();
            f2::draw_pi_circle(r.center(), r.w * 0.34, age, self.calm);
        }
        if self.fete.crema {
            // Dans les collines, sous les boutons (pas sur l'en-tête ni la grille).
            f2::draw_falla(vec2(V_W * 0.5, 1236.0), 150.0, 1.0, Some(age), self.t, self.calm);
        }
        if let Some(kind) = self.rare {
            if !self.calm {
                crate::fetes::draw_rare_moment(kind, view, age);
            }
        }
    }

    /// L'heure où la première étoile de la carte de fin apparaît (après le rejeu accéléré).
    fn stars_start(&self, o: &Outcome) -> f32 {
        o.t + self.extra_delay(true) + if self.speed { 0.1 } else { self.carte_a(true) + 0.3 }
    }

    fn update_outcome(&mut self, ctx: &mut Ctx, inp: &Input) -> PlayAction {
        let o = self.outcome.as_ref().unwrap();
        let won = o.won;
        let o_t = o.t;
        // Chaque étoile sonne quand elle apparaît.
        let depuis = self.boite_depuis(o);
        if let Some(b) = self.ouverture.as_mut().filter(|_| won) {
            b.sonne(ctx, self.uni, depuis);
        }
        if won && !self.lucifer && self.boites().is_none() {
            let start = self.stars_start(o);
            while self.stars_rung < o.stars && self.t >= start + self.stars_rung as f32 * 0.17 + 0.1 {
                self.stars_rung += 1;
                ctx.audio.play(Sfx::Star);
                ctx.save.vibre(15);
            }
        }
        if self.t - o_t < self.outcome_delay(won) {
            // Un toucher passe la fête, la carte arrive tout de suite (pas le toucher qui vient de poser la
            // dernière pièce).
            if self.vague() && won && self.replay.is_none() && inp.released && self.t - o_t > 0.25 {
                // La carte part d'où elle en est (jamais en arrière), et l'objet gagné avance d'autant.
                let d = self.extra_delay(won) + self.carte_a(won);
                let saut = (o_t - (self.t - d)).max(0.0);
                if let Some(o) = self.outcome.as_mut() {
                    o.t -= saut;
                }
                if let Some(c) = self.ceremony.as_mut() {
                    c.at -= saut;
                }
                self.sched.clear();
            }
            // Un toucher passe le rejeu accéléré.
            if self.replay.is_some() && inp.released && self.t - o_t > 0.3 {
                self.replay = Some(o_t - REPLAY_SECS);
            }
            return PlayAction::None;
        }
        // La boîte s'ouvre toute seule. Un toucher passe tout, même donné un peu avant qu'elle bouge.
        if let Some(b) = self.ouverture.as_mut().filter(|_| won && !self.ouverte) {
            if inp.released && self.t - o_t > 0.25 && !b.finie(depuis) {
                b.passe(depuis);
            } else if b.finie(depuis) {
                self.ouverte = true;
                if let Some(c) = self.ceremony.as_mut() {
                    c.at = self.t + 0.35;
                }
            }
            return PlayAction::None;
        }
        if let Some(age) = self.ceremony_age() {
            // La cérémonie d'un déblocage : un toucher l'écourte, puis « Essayer » ou « ✓ ». Tant qu'elle
            // attend ou se montre, la carte de fin ne répond pas (elle ne peut pas être passée sans être vue).
            if age < 0.0 {
                return PlayAction::None;
            }
            let c = self.ceremony.as_mut().unwrap();
            if !c.sounded {
                c.sounded = true;
                ctx.audio.play(Sfx::Unlock);
                ctx.save.vibre(25);
            }
            // Toucher la croche d'une musique nouvelle : son aperçu (ou l'arrêter).
            if c.ids.len() == 1 && age >= 1.5 {
                if let Some(k) = crate::collection::music_universe(&c.ids[0]) {
                    if ui::clicked(inp, crate::collection::ceremony_item_rect()) {
                        crate::apercu::basculer(k, &ctx.audio);
                    }
                }
            }
            match crate::collection::ceremony_input(inp, age, if c.ids.len() > 1 {
                let r = crate::collection::shelf_rect();
                (r, r)
            } else {
                crate::collection::ceremony_rects()
            }) {
                crate::collection::CeremonyAction::None => {}
                crate::collection::CeremonyAction::Skip => c.skip += (1.5 - age).max(0.0),
                crate::collection::CeremonyAction::Close { equip } => {
                    ctx.audio.play(Sfx::Click);
                    crate::apercu::arreter(&ctx.audio);
                    let ids = c.ids.clone();
                    for id in &ids {
                        crate::collection::ceremony_seen(ctx, id);
                    }
                    // « Essayer » : seulement pour un déblocage seul (l'étagère n'a que « ✓ »).
                    if equip && ids.len() == 1 {
                        crate::collection::try_on(ctx, &ids[0]);
                    }
                    self.ceremony = None;
                }
            }
            return PlayAction::None;
        }
        if let Some((s, i)) = self.boites().filter(|_| won) {
            let n = ctx.save.level_stars(s, i);
            for (r, (_, action)) in boites_rects().into_iter().zip(self.boites_boutons(n)) {
                if ui::clicked(inp, r) {
                    ctx.audio.play(Sfx::Click);
                    return action;
                }
            }
            return PlayAction::None;
        }
        let (a, b, c) = outcome_rects();
        // Les vies : une grille perdue n'a que « Réessayer » et « Menu », centré.
        let c = if self.hearts && !won { Rect::new((V_W - c.w) * 0.5, c.y, c.w, c.h) } else { c };
        let daily = matches!(self.kind, PlayKind::Daily(_));
        if ui::clicked(inp, a) {
            ctx.audio.play(Sfx::Click);
            if let (true, PlayKind::Daily(day)) = (won, self.kind) {
                // Partager le message du défi, sans quitter la carte.
                if let Some(r) = ctx.save.day_result(day).cloned() {
                    let text = crate::daily_screen::share_text(&ctx.save.daily, &r, &self.level);
                    crate::daily_screen::share(ctx, &text);
                }
                return PlayAction::None;
            }
            if !won {
                NO_SECRETS_NEXT.with(|c| c.set(true));
            }
            return if won { PlayAction::Next } else { PlayAction::Replay };
        }
        // Une grille perdue avec les vies n'a pas de 2e bouton : « Réessayer » suffit.
        if !(self.hearts && !won) && ui::clicked(inp, b) {
            ctx.audio.play(Sfx::Click);
            return if self.lucifer {
                PlayAction::Book
            } else if daily {
                PlayAction::Home
            } else {
                PlayAction::Replay
            };
        }
        if ui::clicked(inp, c) {
            ctx.audio.play(Sfx::Click);
            return if daily { PlayAction::Menu } else { PlayAction::Home };
        }
        PlayAction::None
    }

    /// Les boutons de la carte de fin d'un niveau à boîtes, avec `n` boîtes gagnées : d'abord la boîte qui manque.
    fn boites_boutons(&self, n: u8) -> [(T, PlayAction); 4] {
        let vu = self.ouverture.as_ref().map(|b| (b.niveau, b.avant));
        let auto = self.outcome.as_ref().map_or(false, |o| o.wand);
        let tableau = (T::Tableau, PlayAction::Tableau(vu));
        let menu = (T::Menu, PlayAction::Home);
        match n {
            1 if !auto => [(T::SuiteLilas, PlayAction::Version(1)), tableau, (T::Next, PlayAction::Next), menu],
            2 if !auto => [(T::SuiteDoree, PlayAction::Version(2)), tableau, (T::Next, PlayAction::Next), menu],
            _ => [(T::Next, PlayAction::Next), tableau, (T::Replay, PlayAction::Replay), menu],
        }
    }

    /// Les outils du bas : Annuler, Refaire, Brouillon, Indice.
    fn tool_rects(&self) -> [Rect; 4] {
        let y = board_rect().bottom() + 40.0;
        let w = 156.0;
        let gap = (V_W - 48.0 - 4.0 * w) / 3.0;
        // Gaucher : Annuler et Refaire passent à droite, toujours dans cet ordre.
        [0, 1, 2, 3].map(|k| {
            let slot = if self.left_handed { [2, 3, 0, 1][k] } else { k };
            Rect::new(24.0 + slot as f32 * (w + gap), y, w, 96.0)
        })
    }

    // -------------------------------------------------------------------------------------------
    // Dessin
    // -------------------------------------------------------------------------------------------

    pub fn draw(&self, ctx: &Ctx, inp: &Input, view: Rect) {
        let u = &self.look;
        univers::draw_background(u, view, self.t);
        if self.fete.nadal && !self.lucifer {
            crate::fetes::draw_snow(view, self.t, self.calm);
        }
        // Le ciel du fond, derrière l'en-tête et la grille.
        if !self.lucifer {
            use crate::fetes_lot2 as f2;
            // La bande du haut de la mise en page (pas l'encoche des téléphones allongés).
            let view = Rect::new(view.x, 0.0, view.w, V_H);
            if self.fete.eclipse {
                f2::draw_eclipse(vec2(V_W * 0.84, 92.0), 34.0, self.t, self.calm);
            } else if self.fete.moon {
                f2::draw_full_moon(view, self.t, self.calm);
            }
            if self.fete.shooting {
                f2::draw_shooting_stars(view, self.t, self.calm);
            }
            if self.fete.fireflies {
                f2::draw_fireflies(view, self.t, self.calm);
            }
        }
        if self.lucifer {
            self.draw_night(view);
            let night = self.night_look();
            self.draw_header(ctx, &night, inp);
        } else {
            self.draw_header(ctx, u, inp);
        }
        self.draw_board(ctx, u);
        if self.fete.nadal && !self.lucifer {
            crate::fetes::draw_holly(board_rect(), if self.calm { 0.0 } else { self.t });
        }
        self.draw_fete_victory(view);
        if self.lucifer {
            self.draw_flames_halo(view);
        }
        // Les étincelles de pose, l'effet de victoire et la comète équipés (pas en animations réduites).
        if self.sparkles && !self.calm {
            let s = board_rect().w / self.board.n() as f32;
            for i in cells(self.board.stars) {
                let age = self.t - self.placed_at[i];
                if self.placed_at[i] >= 0.0 && age < crate::effects::SPARKLES_SECS {
                    crate::effects::draw_sparkles(self.cell_center(i), s, age);
                }
            }
        }
        if let Some(o) = &self.outcome {
            // L'effet équipé cède la place à la fête du jour ou au moment rare (une seule animation à la fois).
            let fete_shown = (self.fete.at_victory() || self.rare.is_some()) && !self.speed;
            if o.won && !self.lucifer && !self.calm && !fete_shown && self.victory != crate::effects::Victory::Default {
                let stars: Vec<usize> = cells(self.board.stars).collect();
                crate::effects::draw_victory(self.victory, board_rect(), self.board.n(), &self.board.g.region_of, &stars, self.t - o.t);
            }
        }
        if self.comet && !self.calm && !self.trail.is_empty() {
            let pts: Vec<Vec2> = self.trail.iter().map(|p| p.0).collect();
            let times: Vec<f32> = self.trail.iter().map(|p| p.1).collect();
            crate::effects::draw_comet(&pts, self.t, &times);
        }
        if !matches!(self.kind, PlayKind::Tutorial(_)) {
            self.draw_tools(ctx, u, inp);
        }
        self.draw_hint_text(ctx, u);
        if self.loupe {
            self.draw_loupe(ctx, u, inp, view);
        }
        if let Some(t0) = self.lesson {
            self.draw_lesson(ctx, u, view, self.t - t0);
        }
        for p in &self.particles {
            let a = (p.life * 2.0).min(1.0);
            if p.leaf {
                let rot = p.life * 7.0 + p.r;
                draw_ellipse(p.p.x, p.p.y, p.r, p.r * 0.45, rot.to_degrees(), alpha(p.col, a));
                let d = vec2(rot.cos(), rot.sin()) * p.r;
                draw_line(p.p.x - d.x, p.p.y - d.y, p.p.x + d.x, p.p.y + d.y, 1.5, alpha(shade(p.col, 0.6), a));
            } else {
                draw_circle(p.p.x, p.p.y, p.r, alpha(p.col, a));
            }
        }
        if self.paused {
            if matches!(self.kind, PlayKind::Chrono(..)) || self.version == 2 {
                // Chrono, et version ardue (la boîte dorée se gagne au temps) : la pause cache la grille (le temps arrêté ne sert pas à réfléchir).
                let r = board_rect();
                rrect(r.x - 10.0, r.y - 10.0, r.w + 20.0, r.h + 20.0, 22.0, u.border);
            }
            self.draw_pause(ctx, u, inp, view);
        }
        if let Some(o) = &self.outcome {
            self.draw_outcome(ctx, u, inp, view, o);
            if let (Some(c), Some(age)) = (&self.ceremony, self.ceremony_age()) {
                if age >= 0.0 {
                    if c.ids.len() == 1 {
                        crate::collection::draw_ceremony(ctx, u, &c.ids[0], age, view);
                    } else {
                        crate::collection::draw_shelf(ctx, u, &c.ids, age, view);
                    }
                }
            }
        }
    }

    fn draw_header(&self, ctx: &Ctx, u: &Universe, inp: &Input) {
        let f = &ctx.fonts.main;
        let title = match self.kind {
            PlayKind::Campaign(Skill::Lucifer, i) => format!("{} · {}", tr(ctx.lang, T::Lucifer), crate::lucifer::roman(i as u32 + 1)),
            PlayKind::Campaign(skill, i) if self.version > 0 => format!("{} {} · {}", tr(ctx.lang, crate::skill_name(skill)), i + 1, tr(ctx.lang, crate::boites::nom_version(self.version))),
            PlayKind::Campaign(skill, i) => format!("{} · {}", tr(ctx.lang, crate::skill_name(skill)), fill(tr(ctx.lang, T::LevelN), &[&(i + 1).to_string()])),
            PlayKind::Trial(_) => tr(ctx.lang, T::Trial).to_string(),
            PlayKind::Gate(_) => tr(ctx.lang, T::Gate).to_string(),
            PlayKind::Daily(day) => format!("{} · #{}", tr(ctx.lang, T::Daily), regions::daily::number(day)),
            PlayKind::Chrono(tier, _) => format!("{} · {}", tr(ctx.lang, T::Chrono), tier + 1),
            PlayKind::Reserve(skill, k) => format!("{} · +{}", tr(ctx.lang, crate::skill_name(skill)), k + 1),
            PlayKind::Postcard(_) => tr(ctx.lang, T::Postcard).to_string(),
            PlayKind::Tutorial(step) => {
                // Tutoriel : un point par écran, celui de l'écran en cours plus gros.
                let mid = (crate::tuto::STEPS - 1) as f32 * 0.5;
                for k in 0..crate::tuto::STEPS {
                    let c = vec2(V_W * 0.5 + (k as f32 - mid) * 34.0, 120.0);
                    if k == step {
                        draw_circle(c.x, c.y, 11.0, u.accent);
                    } else {
                        draw_circle(c.x, c.y, 7.0, alpha(u.ink, if k < step { 0.6 } else { 0.2 }));
                    }
                }
                return;
            }
        };
        ui::round_button(inp, vec2(64.0, 70.0), 40.0, u.panel, |c| icon_pause(c, 18.0, u.ink));
        ui::round_button(inp, HOME_BUTTON, 40.0, u.panel, |c| icon_home(c, 36.0, u.ink));
        text_c(f, &title, V_W * 0.5, 70.0, fit_size(f, &title, 44.0, 440.0), u.ink);
        // Ligne d'infos : chrono, erreurs ou vies.
        let y = 140.0;
        if let Some(h) = &self.hud {
            self.draw_chrono_bar(ctx, u, h);
            return;
        }
        // Les pièces restantes, au milieu (jusqu'à 22 en « Deux par ligne ») : leur écart et la première.
        let n = self.board.solution.count_ones();
        let mut ecart = if n > 11 { 14.0 } else { 22.0 };
        let mut x0 = V_W * 0.5 - (n as f32 - 1.0) * ecart * 0.5;
        if self.version == 2 {
            // L'ardue : le temps de la boîte dorée, toujours à l'écran. Passé ce temps, le coffre s'éteint et le temps
            // rougit ; à la première erreur ou au premier indice, seul le coffre s'éteint.
            let secs = self.outcome.as_ref().map_or(self.elapsed.round() as u32, |o| o.secs);
            let but = self.temps_vise();
            let encore = secs <= but;
            crate::boites::icone(3, vec2(58.0, y + 20.0), 42.0, encore && self.propre(), u.bg_top, u.ink);
            let txt = format!("{} / {}", fmt_time(secs), fmt_time(but));
            let taille = fit_size(f, &txt, 32.0, 176.0);
            draw_text_left(f, &txt, 90.0, y, taille, if encore { u.ink } else { rgb(200, 60, 60) });
            // Il lui faut plus de place qu'au chrono : la rangée des pièces se pousse, et se serre au besoin.
            let gauche = 90.0 + text_size(f, &txt, taille).x + 26.0;
            if x0 < gauche {
                x0 = gauche;
                ecart = ecart.min((V_W - 208.0 - gauche) / (n as f32 - 1.0));
            }
        } else if ctx.save.show_timer {
            let secs = self.outcome.as_ref().map_or(self.elapsed as u32, |o| o.secs);
            icon_clock(vec2(60.0, y), 20.0, u.ink);
            draw_text_left(f, &fmt_time(secs), 92.0, y, 38.0, u.ink);
        }
        if self.lives.is_some() {
            // Trois flammes ; une erreur en éteint une, qui rétrécit.
            for k in 0..3 {
                let c = vec2(V_W - 164.0 + k as f32 * 52.0, y - 10.0);
                let out = self.flames_out[k];
                let life = if out < -5.0 { 0.0 } else if out < 0.0 { 1.0 } else { (1.0 - (self.t - out) / 0.4).clamp(0.0, 1.0) };
                if self.hearts {
                    // Les vies : des cœurs ; le dernier bat.
                    let beat = self.lives == Some(1) && k == 0 && self.outcome.is_none() && !self.calm;
                    crate::vies::draw_life(c, 20.0, life, self.t, beat, u.ink);
                } else {
                    crate::lucifer::draw_flame(c, 26.0, life, self.t + k as f32);
                }
            }
        } else {
            let e = self.errors_total();
            let txt = fill(tr(ctx.lang, T::Errors), &[&e.to_string()]);
            // Le compteur ne doit pas mordre sur les pièces restantes.
            let room = V_W - 40.0 - (x0 + (n as f32 - 1.0) * ecart + 24.0);
            draw_text_right(f, &txt, V_W - 40.0, y, fit_size(f, &txt, 34.0, room), if e > 0 { rgb(200, 60, 60) } else { alpha(u.ink, 0.7) });
        }
        // Pièces restantes.
        let left = self.board.remaining();
        for k in 0..n {
            let c = vec2(x0 + k as f32 * ecart, 140.0);
            if k < n - left {
                // La dernière posée arrive aussi ici, en petit.
                let pop = if k + 1 == n - left && !self.calm { ((self.t - self.marques.derniere) / 0.25).clamp(0.05, 1.0) } else { 1.0 };
                univers::draw_piece(u, c, 30.0, pop, self.t);
            } else {
                draw_circle(c.x, c.y, 5.0, alpha(u.ink, 0.25));
            }
        }
    }

    fn draw_board(&self, ctx: &Ctx, u: &Universe) {
        let r = board_rect();
        let n = self.board.n();
        let s = r.w / n as f32;
        let g = &self.board.g;
        // Cadre et ombre.
        rrect(r.x - 10.0 + 4.0, r.y - 10.0 + 10.0, r.w + 20.0, r.h + 20.0, 22.0, Color::new(0.0, 0.0, 0.1, 0.16));
        if self.frame == crate::effects::Frame::Plain {
            rrect(r.x - 10.0, r.y - 10.0, r.w + 20.0, r.h + 20.0, 22.0, u.border);
        } else {
            crate::effects::draw_frame(self.frame, r, u.border, self.t);
        }
        // La variante, gravée sur le cadre : « ×2 » ou le cavalier piquant.
        let variant = variant_of(&self.level.p);
        if variant != 0 {
            let b = Rect::new(r.right() - 96.0, r.y - 46.0, 96.0, 44.0);
            rrect(b.x, b.y, b.w, b.h + 20.0, 16.0, u.border);
            let ink = alpha(WHITE, 0.92);
            if variant == 1 {
                text_c(&ctx.fonts.main, "×2", b.center().x, b.center().y + 2.0, 34.0, ink);
            } else {
                icon_knight(vec2(b.center().x, b.center().y + 4.0), 15.0, ink);
            }
        }
        // Cases.
        let focus = match &self.hint {
            Some((Hint::Step(st), _)) => st.focus | st.crosses | st.stars,
            Some((Hint::BadCross(b), _)) => *b,
            None => 0,
        };
        let pulse = 0.5 + 0.5 * (self.t * 6.0).sin();
        for i in 0..n * n {
            let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
            let reg = g.region_of[i] as usize;
            let ci = self.colors[reg];
            let mut col = u.regions[ci];
            if focus != 0 && focus & bit(i) == 0 {
                // Hors de l'indice : couleur éteinte (grisée et un peu plus sombre).
                let l = 0.3 * col.r + 0.59 * col.g + 0.11 * col.b;
                col = shade(mix(col, Color::new(l, l, l, 1.0), 0.75), 0.88);
            }
            draw_rectangle(x, y, s + 0.5, s + 0.5, col);
            // La lumière part de la pièce et court le long de sa région, de sa ligne et de sa colonne.
            let mut flash = 0.0f32;
            for j in cells(self.board.stars) {
                let loin = (i / n).abs_diff(j / n) + (i % n).abs_diff(j % n);
                let age = self.t - self.marques.piece_a[j] - loin as f32 * 0.022;
                if !(0.0..0.4).contains(&age) {
                    continue;
                }
                let k = (1.0 - age / 0.4).powi(2);
                if g.region_of[j] as usize == reg {
                    flash = flash.max(0.38 * k);
                } else if j / n == i / n || j % n == i % n {
                    flash = flash.max(0.2 * k);
                }
            }
            if let Some(o) = self.outcome.as_ref().filter(|o| o.won && self.vague()) {
                // Victoire : la région s'éclaire quand sa pièce saute.
                for j in cells(self.board.stars).filter(|&j| g.region_of[j] as usize == reg) {
                    let d = self.t - o.t - self.extra_delay(true) - VAGUE_DEBUT - (j % n) as f32 * 0.09;
                    if (0.0..0.45).contains(&d) {
                        flash = flash.max(0.34 * (1.0 - d / 0.45).powi(2));
                    }
                }
            }
            if flash > 0.0 {
                draw_rectangle(x, y, s + 0.5, s + 0.5, alpha(WHITE, flash));
            }
            univers::draw_region_pattern(u, ci, x, y, s, [0.12, 0.22, 0.35][ctx.save.pattern_level.min(2) as usize]);
            // Relief : lumière en haut à gauche, ombre en bas à droite, le long des frontières.
            let (row, c) = (i / n, i % n);
            let same = |j: Option<usize>| j.map_or(false, |j| g.region_of[j] as usize == reg);
            let b = s * 0.07;
            let light = alpha(WHITE, 0.16);
            let dark = Color::new(0.0, 0.0, 0.08, 0.09);
            if !same(if row > 0 { Some(i - n) } else { None }) {
                draw_rectangle(x, y, s, b, light);
            }
            if !same(if c > 0 { Some(i - 1) } else { None }) {
                draw_rectangle(x, y, b, s, light);
            }
            if !same(if row + 1 < n { Some(i + n) } else { None }) {
                draw_rectangle(x, y + s - b, s, b, dark);
            }
            if !same(if c + 1 < n { Some(i + 1) } else { None }) {
                draw_rectangle(x + s - b, y, b, s, dark);
            }
        }
        // La case touchée s'enfonce dès que le doigt se pose, et remonte quand il part.
        let appui = self.appui();
        if let Some((i, p)) = appui {
            let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
            let b = s * 0.075 * p;
            draw_rectangle(x, y, s, s, Color::new(0.0, 0.0, 0.08, 0.10 * p));
            draw_rectangle(x, y, s, b, Color::new(0.0, 0.0, 0.08, 0.26 * p));
            draw_rectangle(x, y + b, b, s - b, Color::new(0.0, 0.0, 0.08, 0.17 * p));
            draw_rectangle(x + b, y + s - b, s - b, b, alpha(WHITE, 0.24 * p));
            draw_rectangle(x + s - b, y + b, b, s - 2.0 * b, alpha(WHITE, 0.14 * p));
        }
        // Coins arrondis du plateau.
        let rc = (s * 0.3).min(22.0);
        for (cx, cy, sx, sy) in [(r.x, r.y, 1.0, 1.0), (r.right(), r.y, -1.0, 1.0), (r.x, r.bottom(), 1.0, -1.0), (r.right(), r.bottom(), -1.0, -1.0)] {
            let corner = vec2(cx, cy);
            let center = vec2(cx + sx * rc, cy + sy * rc);
            let mut pts = vec![corner];
            for k in 0..=8 {
                let a = std::f32::consts::FRAC_PI_2 * k as f32 / 8.0;
                pts.push(center + vec2(-sx * a.cos(), -sy * a.sin()) * rc);
            }
            for k in 1..pts.len() - 1 {
                draw_triangle(pts[0], pts[k], pts[k + 1], u.border);
            }
        }
        // Fines lignes de grille : bien visibles entre les cases d'une même région (retours de joueuses,
        // v1.3), toujours plus discrètes que les frontières des régions.
        for k in 1..n {
            let o = k as f32 * s;
            let gt = (s * 0.022).max(1.5);
            draw_line(r.x + o, r.y, r.x + o, r.bottom(), gt, alpha(u.border, 0.4));
            draw_line(r.x, r.y + o, r.right(), r.y + o, gt, alpha(u.border, 0.4));
        }
        // Frontières des régions.
        let th = (s * 0.055).max(3.0);
        for row in 0..n {
            for c in 0..n {
                let i = row * n + c;
                let (x, y) = (r.x + c as f32 * s, r.y + row as f32 * s);
                if c + 1 < n && g.region_of[i] != g.region_of[i + 1] {
                    draw_line(x + s, y - th * 0.5, x + s, y + s + th * 0.5, th, u.border);
                }
                if row + 1 < n && g.region_of[i] != g.region_of[i + n] {
                    draw_line(x - th * 0.5, y + s, x + s + th * 0.5, y + s, th, u.border);
                }
            }
        }
        // Surlignage de l'indice.
        if focus != 0 {
            for i in cells(focus) {
                let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
                draw_rectangle_lines(x + 3.0, y + 3.0, s - 6.0, s - 6.0, 4.0, alpha(WHITE, 0.4 + 0.5 * pulse));
            }
            if let Some((Hint::Step(Step { pivot: Some(p), .. }), _)) = &self.hint {
                let c = self.cell_center(*p);
                draw_circle_lines(c.x, c.y, s * 0.36, 5.0, alpha(u.accent, 0.5 + 0.5 * pulse));
            }
        }
        // Carte postale gagnée : sa forme s'illumine en or.
        if self.shape != 0 && self.outcome.as_ref().map_or(false, |o| o.won) {
            for i in cells(self.shape) {
                let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
                draw_rectangle(x, y, s, s, Color::new(1.0, 0.8, 0.25, 0.42 + 0.12 * pulse));
            }
        }
        // Tutoriel : la règle en jeu pulse doucement ; les cases du geste attendu (encore libres) s'éclairent
        // et portent un liseré qui bat, bien visible sur les couleurs claires.
        for i in cells(self.pulse | self.glow) {
            let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
            let done = if self.glow_place { self.board.stars } else { self.board.crosses | self.board.stars };
            let todo = self.glow & bit(i) != 0 && done & bit(i) == 0;
            let a = if todo { 0.28 + 0.14 * pulse } else { 0.14 + 0.18 * pulse };
            draw_rectangle(x, y, s, s, alpha(WHITE, a));
            if todo {
                draw_rectangle_lines(x + 5.0, y + 5.0, s - 10.0, s - 10.0, 6.0, alpha(u.accent, 0.55 + 0.4 * pulse));
            }
        }
        // Piquants longs : à chaque pose, les cases de cavalier s'allument une seconde, en pointillé.
        if g.knight && self.show_jumps {
            for j in cells(self.board.stars) {
                let age = self.t - self.placed_at[j];
                if self.placed_at[j] < 0.0 || age > 1.0 {
                    continue;
                }
                let a = 1.0 - age;
                for i in cells(g.jump[j] & !self.board.stars) {
                    let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
                    draw_rectangle(x, y, s, s, alpha(WHITE, 0.22 * a));
                    dashed_rrect(x + s * 0.12, y + s * 0.12, s * 0.76, s * 0.76, s * 0.14, (s * 0.04).max(2.0), s * 0.11, alpha(u.border, 0.75 * a));
                }
            }
        }
        // Refus : zone du conflit en rouge pâle, fil rouge vers la pièce en conflit.
        if let Some(rf) = &self.refusal {
            let age = self.t - rf.t;
            if age < 1.6 {
                let a = 1.0 - age / 1.6;
                for i in cells(rf.zone) {
                    let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
                    draw_rectangle(x, y, s, s, Color::new(0.85, 0.15, 0.15, 0.16 * a));
                }
                if let Some(j) = rf.conflict {
                    let (p0, p1) = (self.cell_center(rf.cell), self.cell_center(j));
                    let red = Color::new(0.86, 0.12, 0.14, 0.85 * a);
                    let w = (s * 0.06).max(3.0);
                    if g.jump[rf.cell] & bit(j) != 0 {
                        // Saut de cavalier : le fil rouge dessine le « L » (deux cases, puis une).
                        let (dr, dc) = ((j / n) as i32 - (rf.cell / n) as i32, (j % n) as i32 - (rf.cell % n) as i32);
                        let corner = if dr.abs() == 2 { vec2(p0.x, p1.y) } else { vec2(p1.x, p0.y) };
                        let _ = dc;
                        draw_line(p0.x, p0.y, corner.x, corner.y, w, red);
                        draw_line(corner.x, corner.y, p1.x, p1.y, w, red);
                        draw_circle(corner.x, corner.y, w * 0.5, red);
                    } else {
                        draw_line(p0.x, p0.y, p1.x, p1.y, w, red);
                    }
                    draw_circle(p0.x, p0.y, s * 0.06, Color::new(0.86, 0.12, 0.14, 0.85 * a));
                    draw_circle(p1.x, p1.y, s * 0.06, Color::new(0.86, 0.12, 0.14, 0.85 * a));
                }
            }
        }
        // Croix et pièces (pendant le rejeu accéléré, celles de l'instant rejoué).
        let (shown_stars, shown_crosses) = self.shown_marks();
        let rejeu = shown_stars != self.board.stars || shown_crosses != self.board.crosses;
        let vite = if self.speed { 2.0 } else { 1.0 };
        for i in 0..n * n {
            let c = self.cell_center(i);
            let enfonce = appui.filter(|a| a.0 == i).map_or(0.0, |a| a.1);
            // Une croix qui s'en va : elle se retire en 100 ms, ou la pièce qui arrive la chasse.
            if !rejeu && !self.board.is_wrong(i) && shown_crosses & bit(i) == 0 {
                if let Some((k, chassee)) = self.marques.depart(i, self.t) {
                    let reste = 1.0 - k;
                    if self.calm {
                        univers::draw_cross_fx(u, c, s, false, false, (1.0, 1.0), reste);
                    } else if chassee {
                        let e = crate::anim::sort(k);
                        for (cote, traits) in [(-1.0, (1.0, 0.0)), (1.0, (0.0, 1.0))] {
                            crate::anim::deforme(c, 1.0, 1.0, cote * 0.5 * e, vec2(cote * 0.3 * e, 0.12 * e) * s, || univers::draw_cross_fx(u, c, s, false, false, traits, reste));
                        }
                    } else {
                        univers::draw_cross_fx(u, c, s, false, false, (reste, reste * reste), reste);
                    }
                }
            }
            if shown_stars & bit(i) != 0 {
                self.draw_piece_posee(u, i, c, s, enfonce, rejeu);
            } else if self.board.is_wrong(i) {
                let age = self.refusal.as_ref().filter(|rf| rf.cell == i).map_or(9.0, |rf| self.t - rf.t);
                if age < 0.45 {
                    // La pièce refusée arrive, se hérisse, fait « non » de la tête, puis laisse une croix rouge.
                    let k = 1.0 - age / 0.45;
                    let fx = univers::PieceFx { bristle: k, lift: 0.0 };
                    let (mut non, mut g) = (0.0, 1.0);
                    if !self.calm {
                        non = 0.085 * (age * std::f32::consts::TAU * 7.5).sin() * (1.0 - age / 0.4).max(0.0);
                        g = (0.7 + 0.3 * crate::anim::part(age, 0.0, 0.06)) * (1.0 - 0.75 * crate::anim::part(age, 0.37, 0.08));
                    }
                    crate::anim::deforme(c + vec2(0.0, s * 0.3), g, g, non * 1.2, vec2(non * s, 0.0), || univers::draw_piece_fx(u, c, s, 1.0, self.t, fx));
                    if self.refusal.as_ref().map_or(false, |rf| rf.conflict.is_none()) {
                        text_c(&ctx.fonts.main, "?", c.x + s * 0.3, c.y - s * 0.35, s * 0.4, rgb(214, 48, 49));
                    }
                } else {
                    let k = if self.calm { (1.0, 1.0) } else { crate::anim::trace_croix((age - 0.45) * vite) };
                    univers::draw_cross_fx(u, c, s, false, true, k, 1.0);
                }
            } else if shown_crosses & bit(i) != 0 {
                let k = self.marques.trace(i, if rejeu { 9e3 } else { self.t });
                let k = if self.speed { crate::anim::trace_croix(1.0) } else { k };
                // Une pièce qui se pose à côté pousse les croix voisines d'un souffle.
                let mut d = Vec2::ZERO;
                if !self.calm && !rejeu {
                    for j in cells(g.nbr[i] & self.board.stars) {
                        let a = (self.t - self.marques.piece_a[j] - 0.03) / 0.2;
                        if (0.0..1.0).contains(&a) {
                            d += (c - self.cell_center(j)).normalize_or_zero() * s * 0.07 * (a * std::f32::consts::PI).sin();
                        }
                    }
                }
                let e = 1.0 - 0.1 * enfonce;
                let (k, fondu) = if self.calm { ((1.0, 1.0), k.0) } else { (k, 1.0) };
                crate::anim::deforme(c, e, e, 0.0, d, || univers::draw_cross_fx(u, c, s, self.board.auto & bit(i) != 0, false, k, fondu));
            } else if !self.calm && !rejeu {
                // Une pièce annulée : elle rentre dans sa case.
                let k = (self.t - self.marques.retiree_a[i]) / 0.12;
                if (0.0..1.0).contains(&k) {
                    let e = 1.0 - k * k;
                    crate::anim::deforme(c + vec2(0.0, s * 0.3), e, e, 0.0, Vec2::ZERO, || univers::draw_piece(u, c, s, 1.0, self.t + i as f32));
                }
            }
        }
        // Repères de « Deux par ligne » : deux points au bout de chaque ligne et de chaque colonne, qui
        // s'éteignent à mesure qu'on pose.
        if self.pair_dots && g.k == 2 {
            for k in 0..n {
                let row_left = 2 - (g.rows[k] & self.board.stars).count_ones().min(2);
                let col_left = 2 - (g.cols[k] & self.board.stars).count_ones().min(2);
                let ry = r.y + (k as f32 + 0.5) * s;
                let cx = r.x + (k as f32 + 0.5) * s;
                for j in 0..2u32 {
                    let off = (j as f32 - 0.5) * 9.0;
                    draw_circle(r.right() + 5.0, ry + off, 3.0, if j < row_left { WHITE } else { alpha(WHITE, 0.15) });
                    draw_circle(cx + off, r.bottom() + 5.0, 3.0, if j < col_left { WHITE } else { alpha(WHITE, 0.15) });
                }
            }
        }
        // Brouillon : les pions fantômes, à moitié effacés, avec leur halo (jamais vérifiés).
        // Ce qu'un pion exclurait : ses voisines (plus clair), sa ligne et sa colonne (en « Deux par ligne », une
        // deuxième pièce y reste permise : seulement les voisines).
        for i in cells(self.ghosts) {
            let line = if g.k == 1 { (g.rows[i / n] | g.cols[i % n]) & !g.nbr[i] & !bit(i) } else { 0 };
            for j in cells(g.nbr[i] & !self.board.stars) {
                let (x, y) = (r.x + (j % n) as f32 * s, r.y + (j / n) as f32 * s);
                draw_rectangle(x, y, s, s, alpha(WHITE, 0.14));
            }
            for j in cells(line & !self.board.stars) {
                let (x, y) = (r.x + (j % n) as f32 * s, r.y + (j / n) as f32 * s);
                draw_rectangle(x, y, s, s, alpha(WHITE, 0.08));
            }
        }
        for i in cells(self.ghosts) {
            let c = self.cell_center(i);
            univers::draw_piece(u, c, s, 1.0, self.t + i as f32);
            let (x, y) = (r.x + (i % n) as f32 * s, r.y + (i / n) as f32 * s);
            draw_rectangle(x + s * 0.08, y + s * 0.08, s * 0.84, s * 0.84, alpha(u.regions[self.colors[g.region_of[i] as usize]], 0.5));
            draw_circle_lines(c.x, c.y, s * 0.38, 2.0, alpha(u.border, 0.5));
        }
        // Indice, 3e étape : les marques qui découlent du raisonnement.
        if self.hint_stage >= 3 {
            if let Some((Hint::Step(st), _)) = &self.hint {
                for i in cells((st.crosses | self.board.implied()) & !self.board.crosses & !self.board.stars) {
                    univers::draw_cross(u, self.cell_center(i), s, true, false);
                }
                for i in cells(st.stars) {
                    let c = self.cell_center(i);
                    draw_circle_lines(c.x, c.y, s * 0.3, 4.0, alpha(u.accent, 0.5 + 0.5 * pulse));
                }
            }
        }
        // Défi du jour : le rideau, baissé tant qu'on ne l'a pas touché, puis qui se lève (dessiné après les
        // marques de l'indice : rideau baissé, rien de la grille ne se voit).
        let lift = match self.curtain {
            Some(None) => Some(0.0),
            Some(Some(t0)) if self.t - t0 < 0.5 => Some((self.t - t0) / 0.5),
            _ => None,
        };
        if let Some(k) = lift {
            let e = ease_in_out(k);
            let h = r.h * (1.0 - e);
            let curtain = shade(u.accent, 0.8);
            rrect(r.x - 6.0, r.y - 6.0, r.w + 12.0, h + 12.0, 18.0, curtain);
            // Les plis.
            let folds = 9;
            for f in 0..folds {
                let x = r.x + (f as f32 + 0.5) * r.w / folds as f32;
                draw_line(x, r.y, x, r.y + h, 10.0, alpha(BLACK, 0.12));
                draw_line(x + 7.0, r.y, x + 7.0, r.y + h, 4.0, alpha(WHITE, 0.12));
            }
            if k == 0.0 {
                let c = r.center();
                // Les numéros ronds du défi (#100, #365…) sont brodés sur le rideau.
                if let PlayKind::Daily(day) = self.kind {
                    let n = regions::daily::number(day);
                    if !ctx.save.calendar_off && regions::calendrier::NUMEROS_BRODES.contains(&n) {
                        crate::fetes::draw_embroidered_number(&ctx.fonts.main, vec2(c.x, c.y - 165.0), n, 54.0, rgb(248, 220, 126));
                    }
                }
                draw_circle(c.x, c.y, 70.0, alpha(WHITE, 0.25 + 0.1 * (self.t * 3.0).sin()));
                icon_play(c, 34.0, WHITE);
                text_wrap_c(&ctx.fonts.main, tr(ctx.lang, T::CurtainHint), c.x, c.y + 110.0, 30.0, r.w - 80.0, WHITE);
            }
        }
    }

    /// La case sous le doigt et sa profondeur (0 à 1), dès l'image de l'appui ; puis son retour.
    fn appui(&self) -> Option<(usize, f32)> {
        if let Some(d) = self.drag.as_ref().filter(|d| !d.moved && !d.cancelled && !self.loupe) {
            return Some((d.start, 0.6 + 0.4 * crate::anim::part(self.t, d.t0, 0.05)));
        }
        let (i, t0) = self.marques.lache?;
        let k = 1.0 - (self.t - t0) / 0.14;
        (k > 0.0).then_some((i, k * k))
    }

    /// Une pièce posée. Elle arrive écrasée et se redresse en ressort, selon sa matière.
    fn draw_piece_posee(&self, u: &Universe, i: usize, c: Vec2, s: f32, enfonce: f32, rejeu: bool) {
        use crate::anim::{part, ressort};
        let mut fx = univers::PieceFx::default();
        let (mut sx, mut sy, mut pop) = (1.0f32, 1.0f32, 1.0f32);
        // La pièce en conflit avec une pose refusée se hérisse et sursaute.
        if let Some(rf) = self.refusal.as_ref().filter(|rf| rf.conflict == Some(i)) {
            let age = self.t - rf.t;
            if age < 0.45 {
                fx.bristle = 1.0 - age / 0.45;
                fx.lift = if self.calm { 0.0 } else { 0.08 * (age / 0.45 * std::f32::consts::PI).sin() };
            }
        }
        // (écrasement, amortissement, raideur) : le hérisson est souple, la gemme sèche, le galet lourd.
        let (amp, z, k) = match u.piece {
            univers::Piece::Hedgehog | univers::Piece::Porcupine => (0.42, 0.42, 620.0),
            univers::Piece::Gem => (0.24, 0.5, 1500.0),
            univers::Piece::Ship => (0.2, 0.45, 700.0),
            univers::Piece::Pebble => (0.24, 0.8, 900.0),
        };
        let age = self.t - self.marques.piece_a[i];
        if !self.calm && !rejeu {
            let vite = if self.speed { 2.0 } else { 1.0 };
            let a = age * vite;
            if a < 0.6 {
                let ship = u.piece == univers::Piece::Ship;
                let e = amp * ressort(if ship { a - 0.12 } else { a }, z, k);
                if ship {
                    pop = part(a, 0.0, 0.2).max(0.25);
                }
                let g = 0.72 + 0.28 * part(a, 0.0, 0.05);
                sy = (1.0 - e) * g;
                sx = (1.0 + 0.55 * e) * g;
            }
            sy *= 1.0 - 0.1 * enfonce;
            sx *= 1.0 + 0.05 * enfonce;
            // Victoire : elle se tasse, saute sur sa note, et retombe.
            if let Some(o) = self.outcome.as_ref().filter(|o| o.won && self.vague()) {
                let col = (i % self.board.n()) as f32;
                let d = self.t - o.t - self.extra_delay(true) - VAGUE_DEBUT - col * 0.09;
                let e = if d < -0.07 {
                    0.0
                } else if d < 0.0 {
                    0.16 * (1.0 + d / 0.07)
                } else if d < 0.32 {
                    fx.lift = (d / 0.32 * std::f32::consts::PI).sin() * 0.24;
                    -0.12 * (1.0 - d / 0.32).powi(2)
                } else {
                    0.2 * ressort(d - 0.32, z, k)
                };
                if d < 0.9 {
                    sy *= 1.0 - e;
                    sx *= 1.0 + 0.55 * e;
                }
            }
        }
        crate::anim::deforme(c + vec2(0.0, s * 0.32), sx, sy, 0.0, Vec2::ZERO, || univers::draw_piece_fx(u, c, s, pop, self.t + i as f32, fx));
    }

    /// Loupe : les 3×3 cases autour du doigt, agrandies, au-dessus du doigt.
    fn draw_loupe(&self, ctx: &Ctx, u: &Universe, inp: &Input, view: Rect) {
        let Some(d) = &self.drag else { return };
        let n = self.board.n();
        let g = &self.board.g;
        let cs = 70.0;
        let size = cs * 3.0;
        let mut x0 = inp.pos.x - size * 0.5;
        let mut y0 = inp.pos.y - size - 90.0;
        x0 = x0.clamp(view.x + 8.0, view.right() - size - 8.0);
        if y0 < view.y + 8.0 {
            y0 = inp.pos.y + 90.0;
        }
        rrect(x0 - 10.0, y0 - 6.0, size + 20.0, size + 20.0, 22.0, Color::new(0.0, 0.0, 0.1, 0.22));
        rrect(x0 - 10.0, y0 - 10.0, size + 20.0, size + 20.0, 22.0, u.border);
        let (r0, c0) = ((d.start / n) as i32, (d.start % n) as i32);
        for dr in -1..=1 {
            for dc in -1..=1 {
                let (rr, cc) = (r0 + dr, c0 + dc);
                let (x, y) = (x0 + (dc + 1) as f32 * cs, y0 + (dr + 1) as f32 * cs);
                if rr < 0 || cc < 0 || rr >= n as i32 || cc >= n as i32 {
                    draw_rectangle(x, y, cs, cs, shade(u.border, 1.3));
                    continue;
                }
                let i = rr as usize * n + cc as usize;
                let ci = self.colors[g.region_of[i] as usize];
                draw_rectangle(x, y, cs + 0.5, cs + 0.5, u.regions[ci]);
                univers::draw_region_pattern(u, ci, x, y, cs, [0.12, 0.22, 0.35][ctx.save.pattern_level.min(2) as usize]);
                let c = vec2(x + cs * 0.5, y + cs * 0.5);
                if self.board.is_star(i) {
                    univers::draw_piece(u, c, cs, 1.0, self.t + i as f32);
                } else if self.board.is_wrong(i) {
                    univers::draw_cross(u, c, cs, false, true);
                } else if self.board.is_cross(i) {
                    univers::draw_cross(u, c, cs, self.board.auto & bit(i) != 0, false);
                }
                // Frontières de régions dans la loupe.
                let th = 4.0;
                if cc + 1 < n as i32 && dc < 1 && g.region_of[i] != g.region_of[i + 1] {
                    draw_line(x + cs, y, x + cs, y + cs, th, u.border);
                }
                if rr + 1 < n as i32 && dr < 1 && g.region_of[i] != g.region_of[i + n] {
                    draw_line(x, y + cs, x + cs, y + cs, th, u.border);
                }
            }
        }
        draw_rectangle_lines(x0 + cs + 2.0, y0 + cs + 2.0, cs - 4.0, cs - 4.0, 5.0, u.accent);
    }

    fn draw_tools(&self, ctx: &Ctx, u: &Universe, inp: &Input) {
        let f = &ctx.fonts.main;
        let tools = self.tool_rects();
        let labels = [T::Undo, T::Redo, T::Draft, T::Hint];
        for (k, r) in tools.iter().enumerate() {
            let enabled = match k {
                0 => self.board.can_undo(),
                1 => self.board.can_redo(),
                2 => true,
                _ => self.hints_allowed && self.hint_ok(ctx),
            };
            let col = if k == 2 && self.draft {
                mix(u.panel, u.accent, 0.35)
            } else if enabled {
                u.panel
            } else {
                shade(u.panel, 0.88)
            };
            let pressed = enabled && ui::pressed_on(inp, *r) && self.outcome.is_none() && !self.paused;
            button_face(*r, col, pressed, 26.0);
            let dy = button_content_dy(pressed);
            let ic = vec2(r.center().x, r.y + 32.0 + dy);
            let ink = if enabled { u.ink } else { alpha(u.ink, 0.3) };
            match k {
                0 => icon_turn(ic, 20.0, ink, -1.0),
                1 => icon_turn(ic, 20.0, ink, 1.0),
                2 => {
                    // Un pion fantôme : un cercle en pointillé.
                    for a in 0..8 {
                        let t0 = a as f32 * std::f32::consts::TAU / 8.0;
                        let t1 = t0 + 0.45;
                        draw_line(ic.x + 15.0 * t0.cos(), ic.y + 15.0 * t0.sin(), ic.x + 15.0 * t1.cos(), ic.y + 15.0 * t1.sin(), 3.5, ink);
                    }
                    if self.draft {
                        draw_circle(ic.x, ic.y, 7.0, ink);
                    }
                }
                _ => icon_bulb(ic, 18.0, ink),
            }
            let label = tr(ctx.lang, labels[k]);
            text_c(f, label, r.center().x, r.y + 68.0 + dy, fit_size(f, label, 28.0, r.w - 16.0), ink);
            if k == 3 && self.hints_allowed {
                // Les vies : un indice déjà payé (l'étape suivante, ou rouvert sur la même grille) est gratuit.
                let paid = self.hearts && (self.hint.is_some() || self.hint_again());
                let sub = tr(ctx.lang, if self.hints_free || paid { T::HintFree } else if self.hearts { if ctx.save.bulbs > 0 { T::HintBulb } else { T::HintHeart } } else { T::HintCost });
                text_c(f, sub, r.center().x, r.bottom() + 22.0, fit_size(f, sub, 20.0, r.w + 30.0), alpha(u.ink, 0.55));
                // Les vies : les ampoules en réserve, ou un petit cœur (l'indice coûtera un cœur).
                if self.hearts && !self.hints_free {
                    crate::vies::draw_bulb_badge(f, vec2(r.right() - 12.0, r.y + 12.0 + dy), ctx.save.bulbs, u.accent, u.on_accent);
                }
            }
        }
    }

    fn hint_text(&self, ctx: &Ctx) -> Option<String> {
        let (h, _) = self.hint.as_ref()?;
        let lang = ctx.lang;
        let s = match h {
            Hint::BadCross(_) => tr(lang, T::HintBadCross).to_string(),
            Hint::Step(st) => {
                let kind = |u: &Unit| match u {
                    Unit::Row(_) => 0,
                    Unit::Col(_) => 1,
                    Unit::Region(_) => 2,
                };
                let g = &self.board.g;
                // Pièces qui manquent à une contrainte (les phrases de « Deux par ligne » le disent).
                let need = |u: &Unit| g.k.saturating_sub((g.mask(*u) & self.board.stars).count_ones());
                match st.tech {
                    Tech::Neighbors if g.knight => tr(lang, T::HintNeighborsKnight).to_string(),
                    Tech::Neighbors => tr(lang, T::HintNeighbors).to_string(),
                    Tech::Complete if g.k > 1 => fill(tr(lang, [T::HintCompleteRowK, T::HintCompleteColK, T::HintCompleteRegionK][kind(&st.units[0])]), &[&g.k.to_string()]),
                    Tech::Complete => tr(lang, [T::HintCompleteRow, T::HintCompleteCol, T::HintCompleteRegion][kind(&st.units[0])]).to_string(),
                    Tech::LastCells if st.stars.count_ones() > 1 => {
                        fill(tr(lang, [T::HintLastRowK, T::HintLastColK, T::HintLastRegionK][kind(&st.units[0])]), &[&st.stars.count_ones().to_string()])
                    }
                    Tech::LastCells => tr(lang, [T::HintLastRow, T::HintLastCol, T::HintLastRegion][kind(&st.units[0])]).to_string(),
                    Tech::Confined => {
                        let nd = need(&st.units[0]);
                        let key = match (kind(&st.units[0]), kind(&st.units[1]), nd > 1) {
                            (2, 0, false) => T::HintRegionInRow,
                            (2, 1, false) => T::HintRegionInCol,
                            (0, 2, false) => T::HintRowInRegion,
                            (1, 2, false) => T::HintColInRegion,
                            (2, 0, true) => T::HintRegionInRowK,
                            (2, 1, true) => T::HintRegionInColK,
                            (0, 2, true) => T::HintRowInRegionK,
                            (1, 2, true) => T::HintColInRegionK,
                            (0, 1, _) => T::HintRowsInCols,
                            _ => T::HintColsInRows,
                        };
                        if nd > 1 {
                            fill(tr(lang, key), &[&nd.to_string()])
                        } else {
                            fill(tr(lang, key), &["1", "1"])
                        }
                    }
                    Tech::Pair | Tech::Triple | Tech::Quad => {
                        let k0 = kind(&st.units[0]);
                        let mx = st.units.iter().filter(|x| kind(x) == k0).count();
                        let (m, my) = (mx.to_string(), (st.units.len() - mx).to_string());
                        let key = match (kind(&st.units[0]), kind(st.units.last().unwrap())) {
                            (2, 0) => T::HintRegionsInRows,
                            (2, 1) => T::HintRegionsInCols,
                            (0, 2) => T::HintRowsInRegions,
                            (1, 2) => T::HintColsInRegions,
                            (0, 1) => T::HintRowsInCols,
                            _ => T::HintColsInRows,
                        };
                        fill(tr(lang, key), &[&m, &my])
                    }
                    Tech::Squeeze if g.k > 1 => tr(lang, T::HintSqueezeK).to_string(),
                    Tech::Squeeze => tr(lang, T::HintSqueeze).to_string(),
                    Tech::Contradiction => tr(lang, if st.stars != 0 { T::HintContraStar } else { T::HintContraCross }).to_string(),
                }
            }
        };
        Some(s)
    }

    /// Nom de la technique de l'indice affiché.
    fn hint_title(&self) -> Option<T> {
        let (h, _) = self.hint.as_ref()?;
        Some(match h {
            Hint::BadCross(_) => T::TechBadCross,
            Hint::Step(st) => [
                T::TechNeighbors,
                T::TechComplete,
                T::TechLastCells,
                T::TechConfined,
                T::TechSqueeze,
                T::TechPair,
                T::TechTriple,
                T::TechQuad,
                T::TechContradiction,
            ][st.tech.index()],
        })
    }

    fn draw_hint_text(&self, ctx: &Ctx, u: &Universe) {
        let Some(title) = self.hint_title() else { return };
        let f = &ctx.fonts.main;
        let y = board_rect().bottom() + 180.0;
        let r = Rect::new(24.0, y, V_W - 48.0, 165.0);
        rrect(r.x, r.y, r.w, r.h, 24.0, alpha(u.panel, 0.94));
        icon_bulb(vec2(r.x + 40.0, r.y + 32.0), 14.0, u.accent);
        draw_text_left(f, tr(ctx.lang, title), r.x + 66.0, r.y + 32.0, 30.0, u.accent);
        if self.hint_stage >= 2 {
            if let Some(txt) = self.hint_text(ctx) {
                text_wrap_c(f, &txt, r.center().x, r.y + 56.0, 24.0, r.w - 40.0, u.ink);
            }
        } else {
            text_wrap_c(f, tr(ctx.lang, T::HintMore), r.center().x, r.y + 70.0, 24.0, r.w - 40.0, alpha(u.ink, 0.6));
        }
    }

    /// Leçon muette d'une variante, 5 s (verdict §7.1).
    ///
    /// - Deux par ligne : une ligne s'allume ; deux pièces s'y posent, puis une troisième est refusée.
    /// - Piquants longs : une pièce est posée ; ses 16 cases interdites s'allument ; une pièce à un saut de
    ///   cavalier est refusée, et le fil rouge dessine le « L ».
    fn draw_lesson(&self, ctx: &Ctx, u: &Universe, view: Rect, age: f32) {
        let f = &ctx.fonts.main;
        let k = (age / 0.25).min(1.0);
        draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.55 * k));
        let card = Rect::new(50.0, 230.0, V_W - 100.0, 820.0);
        rrect(card.x, card.y + 10.0, card.w, card.h, 36.0, Color::new(0.0, 0.0, 0.1, 0.2 * k));
        rrect(card.x, card.y, card.w, card.h, 36.0, alpha(u.panel, k));
        let variant = variant_of(&self.level.p);
        let title = tr(ctx.lang, if variant == 1 { T::VariantTwo } else { T::VariantKnight });
        text_c(f, title, V_W * 0.5, card.y + 70.0, 52.0, alpha(u.ink, k));
        // Une mini-grille d'une seule couleur : la règle, sans les régions.
        let (rows, cols) = if variant == 1 { (3usize, 6usize) } else { (5, 5) };
        let cs = 88.0;
        let x0 = V_W * 0.5 - cols as f32 * cs * 0.5;
        let y0 = card.y + 140.0;
        let base = u.regions[u.order[1] as usize];
        rrect(x0 - 8.0, y0 - 8.0, cols as f32 * cs + 16.0, rows as f32 * cs + 16.0, 18.0, alpha(u.border, k));
        let at = |r: usize, c: usize| vec2(x0 + (c as f32 + 0.5) * cs, y0 + (r as f32 + 0.5) * cs);
        let red = Color::new(0.86, 0.12, 0.14, 0.85);
        for r in 0..rows {
            for c in 0..cols {
                let (x, y) = (x0 + c as f32 * cs, y0 + r as f32 * cs);
                let mut col = base;
                if variant == 1 && r == 1 && age > 0.5 {
                    col = mix(base, WHITE, 0.45 * ((age - 0.5) / 0.3).min(1.0));
                }
                draw_rectangle(x, y, cs + 0.5, cs + 0.5, alpha(col, k));
                draw_rectangle_lines(x, y, cs, cs, 1.5, alpha(u.border, 0.25 * k));
            }
        }
        let refused = |p: Vec2, t: f32| {
            // La pièce refusée tremble, puis s'efface.
            let a = (1.0 - (t - 0.6).max(0.0) / 0.6).clamp(0.0, 1.0);
            let shake = (t * 40.0).sin() * 6.0 * (1.0 - t / 0.6).max(0.0);
            if a > 0.0 {
                univers::draw_piece_fx(u, p + vec2(shake, 0.0), cs, 1.0, self.t, univers::PieceFx { bristle: 1.0, lift: 0.0 });
            }
            a
        };
        if variant == 1 {
            let pieces = [(1.2, 0usize), (2.0, 3usize)];
            for (t, c) in pieces {
                if age > t {
                    univers::draw_piece(u, at(1, c), cs, ((age - t) / 0.28).min(1.0), self.t + c as f32);
                }
            }
            if age > 3.0 {
                let a = refused(at(1, 5), age - 3.0);
                if a > 0.0 {
                    let w = 5.0;
                    for (_, c) in pieces {
                        let (p0, p1) = (at(1, 5), at(1, c));
                        draw_line(p0.x, p0.y, p1.x, p1.y, w, alpha(red, a));
                    }
                }
            }
        } else {
            let mid = (2usize, 2usize);
            if age > 0.6 {
                univers::draw_piece(u, at(mid.0, mid.1), cs, ((age - 0.6) / 0.28).min(1.0), self.t);
            }
            if age > 1.3 {
                let a = ((age - 1.3) / 0.3).min(1.0);
                let i = mid.0 * 5 + mid.1;
                let touch = regions::puzzle::touching(5, i);
                let jump = regions::puzzle::knight_jumps(5, i);
                for j in cells(touch | jump) {
                    let (x, y) = (x0 + (j % 5) as f32 * cs, y0 + (j / 5) as f32 * cs);
                    draw_rectangle(x, y, cs, cs, alpha(WHITE, 0.3 * a));
                    if jump & bit(j) != 0 {
                        dashed_rrect(x + 10.0, y + 10.0, cs - 20.0, cs - 20.0, 12.0, 3.5, 10.0, alpha(u.border, 0.8 * a));
                    } else {
                        univers::draw_cross(u, vec2(x + cs * 0.5, y + cs * 0.5), cs, true, false);
                    }
                }
            }
            if age > 3.0 {
                let (pr, pc) = (0usize, 1usize);
                let a = refused(at(pr, pc), age - 3.0);
                if a > 0.0 {
                    let (p0, p1) = (at(pr, pc), at(mid.0, mid.1));
                    let corner = vec2(p0.x, p1.y);
                    draw_line(p0.x, p0.y, corner.x, corner.y, 5.0, alpha(red, a));
                    draw_line(corner.x, corner.y, p1.x, p1.y, 5.0, alpha(red, a));
                }
            }
        }
        let rule = tr(ctx.lang, if variant == 1 { T::VariantTwoRule } else { T::VariantKnightRule });
        text_wrap_c(f, rule, V_W * 0.5, y0 + rows as f32 * cs + 50.0, 30.0, card.w - 70.0, alpha(u.ink, 0.85 * k));
        // Le temps qui reste, en fine barre.
        let left = (1.0 - age / 5.4).clamp(0.0, 1.0);
        rrect(card.x + 60.0, card.bottom() - 36.0, (card.w - 120.0) * left, 10.0, 5.0, alpha(u.accent, 0.8 * k));
    }

    fn draw_pause(&self, ctx: &Ctx, u: &Universe, inp: &Input, view: Rect) {
        if crate::avis::ouvert() { return; } // module-retours : sous la page d'avis (web), l'image jointe montre la grille, pas la carte
        let f = &ctx.fonts.main;
        draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.55));
        let [haut, bas] = volume_rects();
        let card = Rect::new(80.0, 380.0, V_W - 160.0, if ctx.save.sound { bas.bottom() + 34.0 - 380.0 } else { 520.0 });
        let card = Rect { h: card.h + 80.0, ..card }; // module-retours : la place du lien « Donner mon avis »
        rrect(card.x, card.y, card.w, card.h, 34.0, u.panel);
        if ctx.save.sound {
            // Les volumes, sous les boutons : les mêmes rangées que dans les Réglages.
            draw_line(haut.x, haut.y - 23.0, haut.right(), haut.y - 23.0, 2.0, alpha(u.ink, 0.12));
            for (r, v) in volume_rects().into_iter().zip(crate::volumes::RANGEES) {
                crate::volumes::dessiner(ctx, u, r, shade(u.panel, 0.94), v);
            }
        }
        text_c(f, tr(ctx.lang, T::Paused), V_W * 0.5, card.y + 70.0, 56.0, u.ink);
        let (a, b, c) = pause_rects();
        ui::text_button(inp, ctx, a, tr(ctx.lang, T::Resume), u.accent, u.on_accent);
        ui::text_button(inp, ctx, b, tr(ctx.lang, T::Restart), shade(u.panel, 0.94), u.ink);
        ui::text_button(inp, ctx, c, tr(ctx.lang, T::Quit), shade(u.panel, 0.94), u.ink);
        self.avis_dessiner(ctx, u, inp); // module-retours
    }

    /// La nuit de Lucifer : un voile sur tout sauf la grille, les étoiles des pièces justes, et l'aube à la
    /// victoire (le voile passe de la nuit à l'aurore, puis à la couleur de l'univers ; l'étoile du matin se
    /// lève).
    fn draw_night(&self, view: Rect) {
        use crate::lucifer::{DAWN, NIGHT};
        let fall = (self.t / 0.8).min(1.0);
        let dawn = match &self.outcome {
            Some(o) if o.won => ((self.t - o.t) / 2.5).clamp(0.0, 1.0),
            _ => 0.0,
        };
        let (col, a) = if dawn < 0.5 { (mix(NIGHT, DAWN, dawn * 2.0), 0.75) } else { (DAWN, 0.75 * (1.0 - (dawn - 0.5) * 2.0)) };
        draw_rectangle(view.x, view.y, view.w, view.h, alpha(col, a * fall));
        // Une étoile par pièce juste, dans le ciel autour de la grille.
        let r = board_rect();
        for i in cells(self.board.stars) {
            let age = (self.t - self.placed_at[i]).max(0.0);
            let p = crate::lucifer::sky_star(i, view, r);
            let tw = 0.7 + 0.3 * (self.t * 2.0 + i as f32).sin();
            let k = (age / 0.5).min(1.0) * (1.0 - dawn);
            icon_star(p, 7.0 + 3.0 * k, Color::new(1.0, 0.97, 0.85, 0.9 * k * tw));
        }
        if dawn > 0.0 {
            let rise = ease_in_out(dawn);
            let c = vec2(V_W * 0.5, view.bottom() - 120.0 + (300.0 - view.bottom()) * rise);
            crate::lucifer::draw_morning_star(c, 46.0, (dawn * 3.0).min(1.0) * (1.0 - (dawn - 0.85).max(0.0) / 0.15 * 0.6));
        }
    }

    /// L'habillage de l'en-tête la nuit : encre claire.
    fn night_look(&self) -> Universe {
        let mut u = self.look;
        let dawn = match &self.outcome {
            Some(o) if o.won => (self.t - o.t) / 2.5,
            _ => 0.0,
        };
        if dawn < 0.6 {
            u.ink = Color::new(0.93, 0.92, 0.88, 1.0);
            u.panel = Color::new(0.18, 0.2, 0.36, 1.0);
        }
        u
    }

    /// À la dernière flamme, le cadre de l'écran respire lentement, d'un halo de braise.
    fn draw_flames_halo(&self, view: Rect) {
        if self.lives != Some(1) || self.outcome.is_some() {
            return;
        }
        let a = 0.25 + 0.2 * (self.t * 1.6).sin();
        for k in 0..4 {
            let w = 10.0 + k as f32 * 10.0;
            draw_rectangle_lines(view.x, view.y, view.w, view.h, w, Color::new(1.0, 0.42, 0.12, a / (k as f32 + 1.5)));
        }
    }

    /// Chrono : le temps restant en chiffres et en barre, la grille de la manche, et le Fantôme.
    fn draw_chrono_bar(&self, ctx: &Ctx, u: &Universe, h: &ChronoHud) {
        let f = &ctx.fonts.main;
        let low = h.left < 15.0;
        let pulse = 0.5 + 0.5 * (self.t * 5.0).sin();
        let warm = Color::new(1.0, 0.68, 0.18, 1.0);
        let gold = rgb(214, 160, 30);
        let dial_col = if low { warm } else if self.dial == 2 { gold } else { u.ink };
        if self.dial == 1 {
            // Le cadran « sablier ».
            let c = vec2(60.0, 132.0);
            draw_triangle(c + vec2(-13.0, -18.0), c + vec2(13.0, -18.0), c, dial_col);
            draw_triangle(c + vec2(-13.0, 18.0), c + vec2(13.0, 18.0), c, dial_col);
        } else {
            icon_clock(vec2(60.0, 132.0), 20.0, dial_col);
        }
        draw_text_left(f, &fmt_time(h.left.max(0.0).ceil() as u32), 92.0, 132.0, 38.0, if low { warm } else { u.ink });
        draw_text_right(f, &format!("{} / {}", h.grid + 1, h.grids), V_W - 40.0, 132.0, 34.0, alpha(u.ink, 0.7));
        let bar = Rect::new(40.0, 164.0, V_W - 80.0, 14.0);
        rrect(bar.x, bar.y, bar.w, bar.h, 7.0, alpha(u.ink, 0.12));
        let frac = (h.left / h.budget.max(1) as f32).clamp(0.0, 1.0);
        rrect(bar.x, bar.y, bar.w * frac, bar.h, 7.0, if low { mix(warm, WHITE, 0.3 * pulse) } else { u.accent });
        // Pièces posées dans la manche, et la fine ligne du record au même instant.
        let prog = Rect::new(40.0, 186.0, V_W - 80.0, 6.0);
        rrect(prog.x, prog.y, prog.w, prog.h, 3.0, alpha(u.ink, 0.1));
        rrect(prog.x, prog.y, prog.w * h.mine.clamp(0.0, 1.0), prog.h, 3.0, alpha(u.ink, 0.55));
        if let Some(g) = h.ghost {
            let x = prog.x + prog.w * g.clamp(0.0, 1.0);
            draw_line(x, prog.y - 6.0, x, prog.y + prog.h + 6.0, 3.0, alpha(u.ink, 0.8));
        }
        if low {
            // Sous 15 s, le cadre de la grille pulse doucement en ambre.
            let r = board_rect();
            draw_rectangle_lines(r.x - 14.0, r.y - 14.0, r.w + 28.0, r.h + 28.0, 6.0, alpha(warm, 0.35 + 0.4 * pulse));
        }
    }

    fn draw_outcome(&self, ctx: &Ctx, u: &Universe, inp: &Input, view: Rect, o: &Outcome) {
        let f = &ctx.fonts.main;
        let delay = self.extra_delay(o.won) + self.carte_a(o.won);
        let k = ((self.t - o.t - delay) / 0.36).clamp(0.0, 1.0);
        if k <= 0.0 {
            return;
        }
        draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.45 * k));
        let e = ease_out_back(k);
        // La carte d'un niveau à boîtes est un peu plus haute : la boîte s'y ouvre.
        let boites = self.boites().filter(|_| o.won);
        let (haut, h) = if boites.is_some() { (230.0, 860.0) } else { (300.0, 790.0) };
        let card = Rect::new(60.0, haut + if self.calm { 0.0 } else { (1.0 - e) * 260.0 }, V_W - 120.0, h);
        rrect(card.x, card.y + 10.0, card.w, card.h, 36.0, Color::new(0.0, 0.0, 0.1, 0.2));
        rrect(card.x, card.y, card.w, card.h, 36.0, u.panel);
        let cx = V_W * 0.5;
        if let (true, PlayKind::Campaign(Skill::Lucifer, i)) = (o.won, self.kind) {
            // Une page du Livre des aurores : le sceau, la date, les tentatives, le temps.
            let tries = ctx.save.lucifer_tries_shown(i).max(1);
            let golden = ctx.save.lucifer_golden(i);
            let gold = rgb(214, 160, 30);
            text_c(f, tr(ctx.lang, if golden { T::GoldenDawn } else { T::Dawn }), cx, card.y + 80.0, 62.0, if golden { gold } else { u.ink });
            text_c(f, &crate::lucifer::roman(i as u32 + 1), cx, card.y + 150.0, 44.0, alpha(u.ink, 0.7));
            crate::lucifer::draw_seal(&self.level, vec2(cx, card.y + 295.0), 100.0, if golden { gold } else { u.ink }, ((self.t - o.t - delay) / 1.2).clamp(0.0, 1.0));
            let (y, m, d) = regions::daily::ymd(crate::platform::today());
            text_c(f, &format!("{d:02}/{m:02}/{y}"), cx, card.y + 440.0, 32.0, u.ink);
            let line = format!("{} · {}", fmt_time(o.secs), fill(tr(ctx.lang, T::Attempts), &[&tries.to_string()]));
            text_c(f, &line, cx, card.y + 484.0, 30.0, alpha(u.ink, 0.7));
        } else if o.won {
            text_c(f, tr(ctx.lang, T::Bravo), cx, card.y + 80.0, 70.0, u.ink);
            // Les vies : les cœurs qui restent, en haut à gauche ; l'ampoule gagnée, en haut à droite. Au-dessus
            // du titre, qui est long dans certaines langues (« ¡Bien hecho! »).
            if self.hearts {
                let left = self.lives.unwrap_or(0);
                for k in 0..crate::vies::HEARTS {
                    crate::vies::draw_life(vec2(card.x + 56.0 + k as f32 * 38.0, card.y + 30.0), 14.0, if k < left { 1.0 } else { 0.0 }, self.t, false, u.ink);
                }
                if self.bulb_won {
                    icon_bulb(vec2(card.right() - 52.0, card.y + 28.0), 14.0, u.accent);
                    draw_text_right(f, "+1", card.right() - 76.0, card.y + 30.0, 30.0, u.accent);
                }
            }
            if let Some(i) = boites {
                self.fin_boites(ctx, u, inp, card, o, i);
                return;
            }
            // Trois étoiles qui apparaissent l'une après l'autre (pas pour une carte postale).
            let postcard = matches!(self.kind, PlayKind::Postcard(_));
            for s in 0..if postcard { 0 } else { 3 } {
                let age = self.t - self.stars_start(o) - s as f32 * 0.17;
                let c = vec2(cx + (s as f32 - 1.0) * 130.0, card.y + 200.0 - if s == 1 { 18.0 } else { 0.0 });
                icon_star(c, 52.0, rgb(230, 230, 236));
                if (s as u8) >= o.stars || age <= 0.0 {
                    continue;
                }
                let or = rgb(255, 196, 40);
                if self.calm {
                    icon_star(c, 52.0, alpha(or, crate::anim::part(age, 0.0, 0.2)));
                    continue;
                }
                // L'étoile tombe dans son creux, s'écrase un peu, et sonne à ce moment-là.
                let chute = crate::anim::part(age, 0.0, 0.1);
                let e = if age < 0.1 { 0.0 } else { 0.2 * crate::anim::ressort(age - 0.1, 0.35, 900.0) };
                if age > 0.1 && age < 0.42 {
                    // Cinq petits rayons, entre les branches.
                    let q = crate::anim::sort(crate::anim::part(age, 0.1, 0.32));
                    for b in 0..5 {
                        let a = std::f32::consts::FRAC_PI_2 + b as f32 * std::f32::consts::TAU / 5.0;
                        let d = vec2(a.cos(), a.sin());
                        let (p, q2) = (c + d * (34.0 + 30.0 * q), c + d * (42.0 + 36.0 * q));
                        draw_line(p.x, p.y, q2.x, q2.y, 6.0 * (1.0 - q) + 1.0, alpha(or, 1.0 - q));
                    }
                }
                let g = 1.0 + 0.9 * (1.0 - chute) * (1.0 - chute);
                crate::anim::deforme(c, g * (1.0 + e), g * (1.0 - e), 0.35 * (1.0 - chute), vec2(0.0, -40.0 * (1.0 - chute)), || icon_star(c, 52.0, alpha(or, 0.35 + 0.65 * chute)));
            }
            let lines = [
                (true, tr(ctx.lang, T::Solved).to_string()),
                (o.errors == 0, tr(ctx.lang, T::NoMistake).to_string()),
                (o.under, fill(tr(ctx.lang, T::UnderTime), &[&fmt_time(self.temps_vise())])),
            ];
            // Croix automatiques : à la place des étoiles, la baguette et une phrase ; le temps compte dans
            // le tableau 🪄, à part.
            let lines: Vec<(bool, String)> = if o.wand || postcard { Vec::new() } else { lines.to_vec() };
            if o.wand {
                icon_wand(vec2(card.x + 96.0, card.y + 318.0), 22.0, u.ink);
                let txt = tr(ctx.lang, T::AutoNoStars);
                text_wrap_c(f, txt, cx + 30.0, card.y + 290.0, 30.0, card.w - 200.0, u.ink);
            }
            match self.kind {
                PlayKind::Trial(_) => text_c(f, tr(ctx.lang, T::TrialWon), cx, card.y + 270.0, 40.0, u.accent),
                PlayKind::Gate(_) => text_c(f, tr(ctx.lang, T::GateWon), cx, card.y + 270.0, 40.0, u.accent),
                _ => {}
            }
            for (j, (ok, txt)) in lines.iter().enumerate() {
                let y = card.y + 310.0 + j as f32 * 52.0;
                let col = if *ok { rgb(46, 160, 90) } else { alpha(u.ink, 0.35) };
                if *ok {
                    icon_check(vec2(card.x + 90.0, y), 16.0, col);
                } else {
                    draw_circle_lines(card.x + 90.0, y, 14.0, 3.0, col);
                }
                draw_text_left(f, txt, card.x + 124.0, y, 34.0, if *ok { u.ink } else { alpha(u.ink, 0.45) });
            }
            let t_line = if o.record {
                format!("{} · {}", fmt_time(o.secs), tr(ctx.lang, T::NewRecord))
            } else if self.best_before > 0 {
                format!("{} · {}", fmt_time(o.secs), fill(tr(ctx.lang, T::BestTime), &[&fmt_time(self.best_before)]))
            } else {
                fmt_time(o.secs)
            };
            let medal = if postcard { 0 } else { self.level.medal(o.secs) };
            if medal > 0 {
                // Médaille de temps, et son nom.
                let my = card.y + 480.0;
                icon_medal(vec2(card.x + 110.0, my + 6.0), 26.0, medal);
                if o.wand {
                    // Une médaille du tableau 🪄 : elle ne compte pas avec celles faites à la main.
                    icon_wand(vec2(card.x + 66.0, my + 4.0), 14.0, u.ink);
                }
                let name = tr(ctx.lang, [T::MedalBronze, T::MedalSilver, T::MedalGold][medal as usize - 1]);
                draw_text_left(f, name, card.x + 152.0, my, 34.0, shade(medal_color(medal), 0.7));
                // Le temps et « record » tiennent dans ce qui reste à droite du nom de la médaille.
                let room = card.right() - 50.0 - (card.x + 152.0 + text_size(f, name, 34.0).x + 18.0);
                draw_text_right(f, &t_line, card.right() - 50.0, my, fit_size(f, &t_line, 30.0, room), if o.record { u.accent } else { u.ink });
            } else {
                text_c(f, &t_line, cx, card.y + 490.0, 34.0, if o.record { u.accent } else { u.ink });
            }
        } else {
            text_c(f, tr(ctx.lang, T::Lost), cx, card.y + 90.0, 70.0, u.ink);
            let why = match self.kind {
                PlayKind::Gate(_) => T::GateLost,
                PlayKind::Trial(_) => T::TrialLost,
                _ if self.hearts => T::LivesLost,
                _ => T::LostReason,
            };
            text_wrap_c(f, tr(ctx.lang, why), cx, card.y + 170.0, 34.0, card.w - 80.0, u.ink);
        }
        let (a, b, c) = outcome_rects();
        // Les vies : une grille perdue n'a que « Réessayer » et « Menu », centré.
        let c = if self.hearts && !o.won { Rect::new((V_W - c.w) * 0.5, c.y, c.w, c.h) } else { c };
        let shift = card.y - 300.0;
        let mv = |r: Rect| Rect::new(r.x, r.y + shift, r.w, r.h);
        let daily = matches!(self.kind, PlayKind::Daily(_));
        let la = if !o.won {
            T::Retry
        } else if daily {
            T::Share
        } else {
            T::Next
        };
        let lb = if self.lucifer {
            T::Book
        } else if daily {
            T::Daily
        } else {
            T::Replay
        };
        ui::text_button(inp, ctx, mv(a), tr(ctx.lang, la), u.accent, u.on_accent);
        if !(self.hearts && !o.won) {
            ui::text_button(inp, ctx, mv(b), tr(ctx.lang, lb), shade(u.panel, 0.94), u.ink);
        }
        ui::text_button(inp, ctx, mv(c), tr(ctx.lang, T::Menu), shade(u.panel, 0.94), u.ink);
        let _ = o.errors;
    }

    /// Le bas de la carte de fin d'un niveau à boîtes : la boîte qui s'ouvre, ce qu'elle change, le temps, puis les
    /// boutons, quand tout est en place.
    fn fin_boites(&self, ctx: &Ctx, u: &Universe, inp: &Input, card: Rect, o: &Outcome, (skill, i): (Skill, usize)) {
        let f = &ctx.fonts.main;
        let cx = V_W * 0.5;
        let depuis = self.boite_depuis(o);
        // Dans la sauvegarde, la grille est déjà comptée ; au préchauffage, elle ne l'est pas.
        let n = ctx.save.level_stars(skill, i).max(o.stars).min(3);
        let mut la = 1.0;
        match &self.ouverture {
            Some(b) => {
                b.dessine(u, card, depuis, self.t);
                let (txt, a) = b.phrase(ctx, depuis);
                crate::boites::phrase(ctx, &txt, card.y + 507.0, alpha(u.ink, a));
                la = if b.finie(depuis) { 1.0 } else { 0.0 };
            }
            None => {
                let objet = crate::tableau::motif(ctx, skill, i);
                crate::boites::sans_ouverture(u, card, &objet, n, self.t, self.calm);
                let txt = if o.wand { tr(ctx.lang, T::BoitesAutoFin) } else { &objet.nom };
                crate::boites::phrase(ctx, txt, card.y + 507.0, u.ink);
            }
        }
        // L'ardue finie sans donner la dorée : dire ce qui a manqué.
        let manque = if self.version == 2 && !o.wand && n < 3 { crate::boites::manque(o.under, o.propre) } else { None };
        let (txt, col) = if let Some(m) = manque {
            (format!("{} · {}", fmt_time(o.secs), fill(tr(ctx.lang, m), &[&fmt_time(self.temps_vise())])), rgb(190, 66, 52))
        } else if o.record {
            (format!("{} · {}", fmt_time(o.secs), tr(ctx.lang, T::NewRecord)), u.accent)
        } else if self.best_before > 0 {
            (format!("{} · {}", fmt_time(o.secs), fill(tr(ctx.lang, T::BestTime), &[&fmt_time(self.best_before)])), alpha(u.ink, 0.75))
        } else {
            (fmt_time(o.secs), alpha(u.ink, 0.75))
        };
        text_c(f, &txt, cx, card.y + 556.0, fit_size(f, &txt, 29.0, card.w - 70.0), col);
        if la <= 0.0 {
            return;
        }
        let shift = card.y - 230.0;
        for (k, (r, (mot, action))) in boites_rects().into_iter().zip(self.boites_boutons(n)).enumerate() {
            let r = Rect::new(r.x, r.y + shift, r.w, r.h);
            let mot = tr(ctx.lang, mot);
            if k > 0 {
                ui::text_button(inp, ctx, r, mot, shade(u.panel, 0.94), u.ink);
            } else if let PlayAction::Version(v) = action {
                crate::boites::bouton_suite(ctx, inp, u, r, v + 1, mot);
            } else {
                ui::text_button(inp, ctx, r, mot, u.accent, u.on_accent);
            }
        }
    }
}

fn boites_rects() -> [Rect; 4] {
    let w = (500.0 - 2.0 * 14.0) / 3.0;
    [Rect::new(110.0, 836.0, 500.0, 104.0), Rect::new(110.0, 962.0, w, 88.0), Rect::new(110.0 + w + 14.0, 962.0, w, 88.0), Rect::new(110.0 + 2.0 * (w + 14.0), 962.0, w, 88.0)]
}

fn pause_rects() -> (Rect, Rect, Rect) {
    let w = V_W - 240.0;
    (Rect::new(120.0, 510.0, w, 100.0), Rect::new(120.0, 630.0, w, 100.0), Rect::new(120.0, 750.0, w, 100.0))
}

/// Les rangées des volumes sur la carte de pause, sous « Quitter ».
fn volume_rects() -> [Rect; 2] {
    [0.0, 1.0].map(|k| Rect::new(120.0, 896.0 + 84.0 * k, V_W - 240.0, 74.0))
}

fn outcome_rects() -> (Rect, Rect, Rect) {
    let w = V_W - 220.0;
    (Rect::new(110.0, 840.0, w, 100.0), Rect::new(110.0, 960.0, (w - 20.0) / 2.0, 90.0), Rect::new(110.0 + (w + 20.0) / 2.0, 960.0, (w - 20.0) / 2.0, 90.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un geste repris par le système s'arrête sans compter comme un doigt levé.
    #[test]
    fn un_geste_repris_n_est_pas_un_toucher() {
        assert!(geste_repris(true, false, false));
        assert!(!geste_repris(true, true, false), "le doigt appuie encore");
        assert!(!geste_repris(true, false, true), "le doigt s'est levé");
        assert!(!geste_repris(false, false, false), "aucun geste");
    }
}
