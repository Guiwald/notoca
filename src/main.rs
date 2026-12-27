//! Application : menus, écrans, boucle principale.

mod android;
mod anim;
mod apercu;
mod avis; // module-retours : le bouton « Donner mon avis » (src/avis.rs ; débrancher : voir ce fichier)
mod boites;
mod chrono_screen;
mod collection;
mod daily_screen;
mod effects;
mod fetes;
mod fetes_lot2;
mod gfx;
mod haptique;
mod illustrations;
mod i18n;
mod lucifer;
mod noeud;
mod objets;
mod platform;
mod play;
mod plume;
mod rideau;
mod retours; // module-retours : le module Retours, copié tel quel (src/retours/, sa version dans mod.rs)
mod save;
mod tableau;
mod tableaux;
mod tuto;
mod sfx;
mod ui;
mod univers;
mod vies;
mod volumes;

use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;

use regions::campaign::{self, Level, Skill};

use gfx::*;
use i18n::{fill, tr, Lang, T};
use play::{Play, PlayAction, PlayKind};
use save::SaveData;
use sfx::{Audio, Sfx};
use ui::Input;

/// La banque d'ambiance voulue : l'univers, le soir, la musique de base (rien : celle de l'univers).
type AmbKey = (usize, bool, Option<regions::ambiance::Base>);

pub struct Ctx {
    pub fonts: Fonts,
    pub audio: Audio,
    pub save: SaveData,
    pub lang: Lang,
    /// Une campagne par difficulté (indice de `Skill`).
    pub campaigns: Vec<Vec<Level>>,
    /// Les versions corsée et ardue des niveaux à boîtes, par difficulté.
    pub versions: Vec<Vec<[Level; 2]>>,
    /// La réserve de l'Épreuve d'entrée d'Expert.
    pub trial: Vec<Level>,
    /// La réserve de la Porte de Lucifer.
    pub gate: Vec<Level>,
    /// La liste du défi du jour.
    pub daily: Vec<Level>,
    /// Les réserves du Chrono, une par palier.
    pub chrono: Vec<Vec<Level>>,
    /// La réserve libre de chaque difficulté.
    pub reserve: Vec<Vec<Level>>,
    /// Les cartes postales de l'Almanach.
    pub postcards: Vec<regions::cartes::Postcard>,
    /// Univers choisi (indice dans `univers::UNIVERSES`).
    pub universe: usize,
    /// Message court affiché en bas de l'écran, et son âge (secondes).
    pub toast: Option<(String, f32)>,
}

/// L'habillage en cours : l'univers choisi, avec sa variante de pièce et sa saison équipées.
pub fn current_look(ctx: &Ctx) -> univers::Universe {
    current_look_of(ctx, ctx.universe)
}

/// L'univers `k`, habillé de sa variante de pièce et de sa saison équipées.
pub fn current_look_of(ctx: &Ctx, k: usize) -> univers::Universe {
    let u = univers::UNIVERSES[k.min(univers::UNIVERSES.len() - 1)];
    let id = u.id;
    let mut variant = 0u8;
    let mut season = 0u8;
    for e in &ctx.save.equipped {
        let mut parts = e.split(':');
        let (kind, uni, which) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        if uni != id {
            continue;
        }
        let n = match which {
            "1" | "2" | "3" => which.parse().unwrap_or(0),
            "porcepic" | "doree" | "intercepteur" | "lanterne" => 4,
            "aviateur" => 5,
            _ => 0,
        };
        match kind {
            "piece" => variant = n,
            "saison" => season = n,
            _ => {}
        }
    }
    u.dressed(variant, season)
}

pub fn skill_name(s: Skill) -> T {
    [T::Easy, T::Medium, T::Hard, T::Expert, T::Lucifer][s.index()]
}

fn skill_desc(s: Skill) -> T {
    [T::EasyDesc, T::MediumDesc, T::HardDesc, T::ExpertDesc, T::LuciferDesc][s.index()]
}

/// La description de la difficulté, à l'accueil, tient sur une ligne : une deuxième recouvrirait le compteur de
/// grilles. Au-delà de cette largeur (un peu moins que les boutons), elle rapetisse.
const DESC_TAILLE: f32 = 25.0;
const DESC_LARGEUR: f32 = V_W - 60.0;

/// Difficultés ouvertes dès le début.
const OPEN_SKILLS: [Skill; 3] = [Skill::Easy, Skill::Medium, Skill::Hard];
/// Lucifer est prêt (grilles curées, mise en scène) depuis la v0.3.
const LUCIFER_READY: bool = true;

enum Screen {
    Home,
    Levels { skill: Skill, page: usize },
    Settings { scroll: f32, moved: f32, pending: Option<String> },
    Langs,
    Credits,
    /// Les dates à fêter du joueur ; `edit` : celle qu'on règle.
    Dates { edit: Option<usize> },
    /// Le calendrier des défis d'un mois.
    DailyCal(daily_screen::DailyCal),
    /// La Vitrine (la collection) et le Sentier.
    Vitrine(collection::Vitrine),
    Sentier,
    /// L'Épreuve d'entrée d'Expert : la carte qui la présente.
    Trial,
    /// La Porte de Lucifer : la carte qui la présente.
    Gate,
    /// Le défi du jour (le jour regardé).
    Daily(daily_screen::DailyHub),
    /// Le Livre des aurores (Lucifer).
    Book { page: usize },
    /// Le Chrono : l'Échelle des paliers, puis une manche.
    ChronoLadder,
    ChronoRun(Box<chrono_screen::Run>),
    Play(Box<Play>),
    Tuto(Box<tuto::Tuto>),
    /// Les trois versions d'un niveau à boîtes, et le tableau qu'elles remplissent ; `de` : le niveau d'où
    /// l'on vient (sinon, la liste).
    Versions(Skill, usize),
    Tableau { tableau: tableau::Tableau, de: Option<usize> },
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Notoca".to_owned(),
        window_width: 450,
        window_height: 800,
        high_dpi: true,
        sample_count: if cfg!(target_os = "android") { 1 } else { 4 },
        window_resizable: true,
        ..Default::default()
    }
}

/// Caméra qui place le repère virtuel portrait au centre de l'écran, sans déformation.
fn make_camera() -> (Camera2D, Rect) {
    let (sw, sh) = (screen_width().max(1.0), screen_height().max(1.0));
    let scale = (sw / V_W).min(sh / V_H);
    let (vw, vh) = (sw / scale, sh / scale);
    let view = Rect::new((V_W - vw) * 0.5, (V_H - vh) * 0.5, vw, vh);
    let mut cam = Camera2D::from_display_rect(view);
    cam.zoom.y = -cam.zoom.y;
    (cam, view)
}

fn start_level(ctx: &mut Ctx, skill: Skill, i: usize) -> Screen {
    let levels = &ctx.campaigns[skill.index()];
    let i = i.min(levels.len().saturating_sub(1));
    let level = levels[i].clone();
    // (Lucifer : la tentative est comptée au premier geste, dans `Play`.)
    Screen::Play(Box::new(Play::new(level, PlayKind::Campaign(skill, i), ctx)))
}

/// Ouvre un niveau : une grille, ou le choix de sa version s'il a trois boîtes. `reprend` : la version en cours de ce
/// niveau se rouvre directement.
fn ouvre_niveau(ctx: &mut Ctx, skill: Skill, i: usize, reprend: bool) -> Screen {
    if !niveau_ouvert(&ctx.save, skill, i) {
        // Fermé : la liste, à la page du prochain niveau à finir.
        return liste(skill, ctx.save.next_level(skill, ctx.campaigns[skill.index()].len()));
    }
    if !boites::concerne(skill) {
        return start_level(ctx, skill, i);
    }
    match boites::en_cours(ctx, skill, i).filter(|_| reprend) {
        Some(v) => Screen::Play(Box::new(Play::version(skill, i, v, ctx))),
        // La première fois qu'on arrive à un tableau, on lève d'abord son rideau.
        None if ctx.save.rideau(skill, i / tableau::DIX) != save::Rideau::Leve => Screen::Tableau { tableau: tableau::Tableau::avant(ctx, skill, i), de: None },
        None => Screen::Versions(skill, i),
    }
}

/// Les niveaux d'une page de la liste : un tableau par page là où il y a des boîtes.
fn par_page(skill: Skill) -> usize {
    if boites::concerne(skill) { tableau::DIX } else { 25 }
}

/// La liste d'une campagne, ouverte à la page du niveau `i`.
fn liste(skill: Skill, i: usize) -> Screen {
    Screen::Levels { skill, page: i / par_page(skill) }
}

/// Une campagne ouverte.
fn ouverte(save: &SaveData, skill: Skill) -> bool {
    tout_ouvert(skill) || save.skill_open(skill)
}

/// Un niveau où l'on peut entrer. Tous les chemins y passent (la liste, l'accueil, « Suivant », les tableaux) :
/// changer la règle d'ouverture se fait ici, ou dans `SaveData::niveau_ouvert`, la règle du jeu publié.
fn niveau_ouvert(save: &SaveData, skill: Skill, i: usize) -> bool {
    tout_ouvert(skill) || save.niveau_ouvert(skill, i)
}

/// L'APK d'essai ouvre tout ce qui a des boîtes, Expert comprise ; Lucifer se gagne toujours.
fn tout_ouvert(skill: Skill) -> bool {
    boites::TOUT_OUVERT && boites::concerne(skill)
}

/// La leçon du début : au premier lancement, pour qui n'a encore rien joué. (L'APK d'essai ne la montrait pas : ses
/// joueurs n'ont pas à y revenir.)
fn lecon_a_faire(save: &SaveData) -> bool {
    !save.tip_seen("tuto_done") && save.solved_total == 0 && save.current.is_none()
}

/// Un essai de la Porte : comme l'Épreuve, la grille en cours, sinon la suivante de la réserve.
fn start_gate(ctx: &mut Ctx) -> Option<Screen> {
    if ctx.gate.is_empty() {
        return None;
    }
    let i = match &ctx.save.gate_current {
        Some(r) if r.mode == 2 => (r.level as usize).min(ctx.gate.len() - 1),
        _ => {
            let i = ctx.save.gate_tries as usize % ctx.gate.len();
            ctx.save.gate_tries += 1;
            ctx.save.gate_current = Some(save::Resume { mode: 2, skill: Skill::Expert.index() as u8, level: i as u32, ..Default::default() });
            ctx.save.store();
            i
        }
    };
    Some(Screen::Play(Box::new(Play::new(ctx.gate[i].clone(), PlayKind::Gate(i), ctx))))
}

/// La prochaine grille de la réserve libre d'une difficulté (la grille en cours s'il y en a une).
fn start_reserve(ctx: &mut Ctx, skill: Skill) -> Option<Screen> {
    let k = match ctx.save.reserve_open.iter().find(|r| r.mode == 6 && r.skill as usize == skill.index()) {
        Some(r) => save::reserve_rank(r.level),
        None => ctx.save.reserve_count(skill),
    };
    let level = campaign::reserve_level(&ctx.reserve, skill, k)?;
    Some(Screen::Play(Box::new(Play::new(level, PlayKind::Reserve(skill, k), ctx))))
}

/// Une carte postale de l'Almanach (si elle est déjà ouverte).
fn start_postcard(ctx: &mut Ctx, k: usize) -> Option<Screen> {
    let c = ctx.postcards.get(k)?;
    if platform::today() < regions::cartes::opens_on(&c.forme) {
        return None;
    }
    let level = c.level.clone();
    Some(Screen::Play(Box::new(Play::new(level, PlayKind::Postcard(k), ctx))))
}

/// L'Almanach de la Vitrine (après une carte postale).
fn almanac() -> Screen {
    Screen::Vitrine(collection::Vitrine { tab: 5, page: 0, alma: collection::ALMANAC_POSTCARDS, card: None, replay: None, start: None })
}

/// Le défi du jour `day` (aujourd'hui, ou un jour de l'archive).
fn start_daily(ctx: &mut Ctx, day: u32) -> Option<Screen> {
    if day > platform::today() {
        return None;
    }
    let level = regions::daily::level(&ctx.daily, day)?;
    Some(Screen::Play(Box::new(Play::new(level, PlayKind::Daily(day), ctx))))
}

/// Un essai de l'Épreuve : la grille en cours s'il y en a une, sinon la suivante de la réserve (l'essai est
/// compté dès qu'il commence).
fn start_trial(ctx: &mut Ctx) -> Option<Screen> {
    if ctx.trial.is_empty() {
        return None;
    }
    let i = match &ctx.save.trial_current {
        Some(r) if r.mode == 1 => (r.level as usize).min(ctx.trial.len() - 1),
        _ => {
            let i = ctx.save.trial_tries as usize % ctx.trial.len();
            ctx.save.trial_tries += 1;
            // L'essai est compté dès qu'il commence : on le note comme grille en cours de l'Épreuve.
            ctx.save.trial_current = Some(save::Resume { mode: 1, skill: Skill::Hard.index() as u8, level: i as u32, ..Default::default() });
            ctx.save.store();
            i
        }
    };
    Some(Screen::Play(Box::new(Play::new(ctx.trial[i].clone(), PlayKind::Trial(i), ctx))))
}

#[macroquad::main(window_conf)]
async fn main() {
    // Nos dessins sont faits de petites formes, sans texture : un appel de dessin s'arrêtait à 5 000 indices (1 666
    // triangles) quand ses sommets n'étaient remplis qu'au sixième. Avec plus d'indices, trois fois moins d'appels.
    gl_set_drawcall_buffer_capacity(10_000, 24_000);
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/LilitaOne-Regular.ttf")).expect("police");
    let mut save = SaveData::load();
    let lang = Lang::from_code(&save.lang).or_else(|| save::locale().as_deref().and_then(Lang::from_code)).unwrap_or(Lang::En);
    if save.lang.is_empty() {
        save.lang = lang.code().to_string();
    }
    let timbres: Vec<sfx::Timbre> = univers::UNIVERSES.iter().map(|u| u.timbre).collect();
    // Les sons se chargent en tâche de fond : dans un navigateur, l'audio attend le premier geste.
    let loader = start_coroutine(Audio::load(timbres));
    let mut audio_ready = false;
    // Le son de pose équipé : la gamme se synthétise en tâche de fond, pour (onde, univers).
    let mut scale_job: Option<((u8, usize), macroquad::experimental::coroutines::Coroutine<Vec<macroquad::audio::Sound>>)> = None;
    // La musique d'ambiance de l'univers en cours, chargée en tâche de fond quand elle est allumée et gagnée.
    let mut ambient_job: Option<(AmbKey, macroquad::experimental::coroutines::Coroutine<sfx::AmbientBank>)> = None;
    rand::srand((get_time() * 1000.0) as u64);
    // v0.1 : seul le Pré est ouvert.
    let universe = 0;
    let campaigns = Skill::ALL.iter().map(|&s| campaign::load(s)).collect();
    let versions = regions::versions::load();
    let trial = campaign::load_trial();
    let gate = campaign::load_gate();
    let daily = regions::daily::load();
    let chrono = regions::chrono::load();
    let reserve = campaign::load_reserve();
    let postcards = regions::cartes::load();
    let mut ctx = Ctx { fonts: Fonts { main: font }, audio: Audio::silent(), save, lang, campaigns, versions, trial, gate, daily, chrono, reserve, postcards, universe, toast: None };
    // Ce que le joueur a mérité (Atelier dès le début, les clés des autres univers…), et son univers.
    collection::grant(&mut ctx);
    // La version d'essai (« Notoca test », construite avec NOTOCA_ESSAI) : les quatre univers et leurs musiques
    // ouverts, l'ambiance allumée, pour écouter la montée en jouant. Jamais dans une version publiée.
    if option_env!("NOTOCA_ESSAI").is_some() {
        for u in ["geo", "flotte", "jardin"] {
            ctx.save.give(&format!("uni:{u}"));
        }
        for u in regions::progress::UNIVERSES {
            ctx.save.give(&format!("mus:{u}:1"));
        }
        if ctx.save.ambient_level == 0 {
            ctx.save.ambient_level = 2;
        }
        ctx.save.store();
    }
    let k = univers::by_id(&ctx.save.universe);
    if ctx.save.owns(&format!("uni:{}", univers::UNIVERSES[k].id)) {
        ctx.universe = k;
    }
    // La préférence du système pour les animations, lue une seule fois : ensuite, c'est le réglage du jeu.
    if !ctx.save.motion_asked {
        ctx.save.motion_asked = true;
        ctx.save.reduce_motion = platform::prefers_reduced_motion();
        ctx.save.store();
    }
    // Premier lancement : le tutoriel (il reste ensuite dans les réglages).
    let mut screen = if lecon_a_faire(&ctx.save) { Screen::Tuto(Box::new(tuto::Tuto::new(0, &ctx))) } else { Screen::Home };
    // Après l'écran de départ : le tutoriel ouvre une grille, qui arrêterait l'aperçu.
    apercu::verification_demandee();
    let mut press_pos = Vec2::ZERO;
    let mut t = 0.0f32;
    let mut last_mouse_y: Option<f32> = None;
    // Les images de l'accueil depuis le lancement, comptées jusqu'au préchauffage des glyphes (à la deuxième). Pas
    // le rang de l'image depuis le lancement : au premier lancement, les premières images sont celles du tutoriel,
    // et le préchauffage n'avait jamais lieu (12/12/2026 : 8 envois de l'atlas à l'entrée de la première grille).
    let mut images_accueil = 0u32;

    loop {
        if !audio_ready && loader.is_done() {
            if let Some(mut a) = loader.retrieve() {
                a.configure(ctx.save.sound, ctx.save.fx_down);
                ctx.audio = a;
            }
            audio_ready = true;
        }
        if audio_ready {
            ctx.audio.amb = regions::ambiance::GAINS_CRANS[ctx.save.ambient_level.min(3) as usize];
            // L'aperçu d'une musique gagnée s'entend même avec « Ambiance » éteinte (rien n'est sauvegardé).
            if apercu::actif() && ctx.audio.amb <= 0.0 {
                ctx.audio.amb = apercu::VOLUME_PRETE;
            }
            // La musique d'ambiance de l'univers : une seule banque en mémoire, une seule tâche de chargement à la
            // fois. On attend la fin de celle qui tourne, et on garde son résultat s'il est encore voulu.
            // Pendant un aperçu, c'est la banque de son univers qui est voulue.
            // Sinon, celle de l'univers si elle est gagnée, ou la musique de base (accordée sur l'univers).
            let have_amb = ctx.audio.ambient.as_ref().map(|b| (b.universe, b.soir, b.base));
            let want_amb: Option<AmbKey> = apercu::banque()
                .map(|(k, b)| (k, false, b))
                // Pas au tutoriel, où elle ne joue jamais : la banque (de 5 à 10 Mo) attend la fin du premier lancement.
                .or_else(|| collection::musique_en_partie(&ctx, ctx.universe).filter(|_| !matches!(screen, Screen::Tuto(_))).map(|b| (ctx.universe, false, b)))
                // Coupée à l'instant dans les volumes : ses sons restent prêts un moment.
                .or_else(|| have_amb.filter(|_| volumes::garde_la_musique()))
                .filter(|_| ctx.save.sound);
            if ambient_job.as_ref().map_or(false, |(_, j)| j.is_done()) {
                if let Some((k, job)) = ambient_job.take() {
                    if let Some(b) = job.retrieve().filter(|_| want_amb == Some(k)) {
                        ctx.audio.ambient = Some(b);
                    }
                }
            }
            let have_amb = ctx.audio.ambient.as_ref().map(|b| (b.universe, b.soir, b.base));
            if want_amb != have_amb {
                // L'ancienne banque se tait et se libère avant que la suivante se charge (pas deux en mémoire).
                if have_amb.is_some() {
                    ctx.audio.ambient_stop();
                    ctx.audio.ambient = None;
                }
                if let (Some(key), None) = (want_amb, &ambient_job) {
                    ambient_job = Some((key, start_coroutine(sfx::ambient_bank(key.0, key.1, key.2))));
                }
            }
            // Hors d'une grille, l'ambiance se tait (on l'a quittée sans pause ni fin), sauf l'aperçu et l'extrait des
            // réglages.
            if !matches!(screen, Screen::Play(_)) && !apercu::actif() && !volumes::actif() {
                ctx.audio.ambient_stop();
            }
            apercu::image(&ctx.audio);
            volumes::image(&ctx.audio);
            // Le son de pose équipé : ses 15 notes, chargées de même.
            let want = collection::pose_sound(&ctx).filter(|_| ctx.save.sound).map(|w| (w, ctx.universe));
            if scale_job.as_ref().map_or(false, |(_, j)| j.is_done()) {
                if let Some((k, job)) = scale_job.take() {
                    if let Some(v) = job.retrieve().filter(|_| want == Some(k)) {
                        ctx.audio.alt = Some((k.0, k.1, v));
                    }
                }
            }
            let have = ctx.audio.alt.as_ref().map(|(w, u, _)| (*w, *u));
            match want {
                None => ctx.audio.alt = None,
                Some(key) if have != Some(key) && scale_job.is_none() => {
                    let base = univers::UNIVERSES[key.1].timbre;
                    let t = sfx::Timbre { wave: key.0, ..base };
                    scale_job = Some((key, start_coroutine(sfx::scale(t))));
                }
                _ => {}
            }
        }
        let (cam, view) = make_camera();
        set_camera(&cam);
        let mouse = cam.screen_to_world(Vec2::from(mouse_position()));
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        if pressed {
            press_pos = mouse;
        }
        let down = is_mouse_button_down(MouseButton::Left);
        // Défilement : positif quand le contenu doit monter (doigt qui glisse vers le haut, molette vers le bas).
        let mut scroll = -mouse_wheel().1 * 0.5;
        if down {
            if let Some(y) = last_mouse_y {
                scroll += y - mouse.y;
            }
            last_mouse_y = Some(mouse.y);
        } else {
            last_mouse_y = None;
        }
        let inp = Input { pos: mouse, pressed, down, released: is_mouse_button_released(MouseButton::Left), press_pos, scroll };
        let inp = avis::gestes(inp); // module-retours : aucun geste tant que la page d'avis est ouverte (web)
        t += get_frame_time().clamp(0.0, 0.1);

        let u = current_look(&ctx);
        // À la deuxième image de l'accueil (au démarrage, ou à la sortie du tutoriel au premier lancement) : les
        // glyphes de la grille que « Jouer » ouvrira (voir `prechauffer_grille`). Une fois par lancement.
        if images_accueil < 2 && matches!(screen, Screen::Home) {
            images_accueil += 1;
            if images_accueil == 2 {
                prechauffer_grille(&ctx, view);
            }
        }
        let next = match &mut screen {
            Screen::Play(p) => {
                let action = p.update(&mut ctx, &inp);
                p.draw(&ctx, &inp, view);
                match action {
                    PlayAction::None => None,
                    PlayAction::Home => match p.kind {
                        PlayKind::Campaign(s, i) => Some(liste(s, i)),
                        PlayKind::Daily(day) => Some(Screen::Daily(daily_screen::DailyHub { day })),
                        PlayKind::Reserve(s, _) => Some(liste(s, s.levels() - 1)),
                        PlayKind::Tutorial(_) | PlayKind::Trial(_) | PlayKind::Gate(_) | PlayKind::Chrono(..) => Some(Screen::Home),
                        PlayKind::Postcard(_) => Some(almanac()),
                    },
                    PlayAction::Menu => Some(Screen::Home),
                    PlayAction::Book => Some(Screen::Book { page: 0 }),
                    PlayAction::Version(v) => match p.kind {
                        PlayKind::Campaign(s, i) => Some(Screen::Play(Box::new(Play::version(s, i, v, &ctx)))),
                        _ => Some(Screen::Home),
                    },
                    PlayAction::Tableau(vu) => match p.kind {
                        // Le tableau du niveau joué.
                        PlayKind::Campaign(s, i) => Some(Screen::Tableau { tableau: tableau::Tableau::new(&ctx, s, i / tableau::DIX, vu), de: None }),
                        _ => Some(Screen::Home),
                    },
                    PlayAction::Replay => match p.kind {
                        PlayKind::Campaign(s, i) => {
                            // N'efface que la grille en cours si c'est bien celle-ci (une autre grille commencée
                            // ailleurs reste à reprendre).
                            if let Some((m, sk, l)) = p.kind.resume_key() {
                                let mine = ctx.save.resume_of(m, l as u32).map_or(false, |r| r.mode == p.kind.mode() && r.skill as usize == sk.index() && r.level as usize == l && r.version == p.version);
                                if mine {
                                    ctx.save.set_resume(m, l as u32, None);
                                    ctx.save.store();
                                }
                            }
                            Some(if p.version > 0 { Screen::Play(Box::new(Play::version(s, i, p.version, &ctx))) } else { start_level(&mut ctx, s, i) })
                        }
                        PlayKind::Trial(_) => {
                            // Un nouvel essai : la grille suivante de la réserve.
                            ctx.save.trial_current = None;
                            start_trial(&mut ctx)
                        }
                        PlayKind::Gate(_) => {
                            ctx.save.gate_current = None;
                            start_gate(&mut ctx)
                        }
                        PlayKind::Daily(day) => Some(Screen::Daily(daily_screen::DailyHub { day })),
                        PlayKind::Reserve(s, k) => {
                            // Rejouer la même grille de la réserve (la reprise est déjà effacée).
                            ctx.save.set_resume(6, save::reserve_key(s, k), None);
                            ctx.save.store();
                            campaign::reserve_level(&ctx.reserve, s, k).map(|l| Screen::Play(Box::new(Play::new(l, PlayKind::Reserve(s, k), &mut ctx))))
                        }
                        PlayKind::Tutorial(_) | PlayKind::Chrono(..) => Some(Screen::Home),
                        PlayKind::Postcard(k) => start_postcard(&mut ctx, k),
                    },
                    PlayAction::Next => match p.kind {
                        PlayKind::Campaign(s, i) if i + 1 < ctx.campaigns[s.index()].len() => Some(ouvre_niveau(&mut ctx, s, i + 1, false)),
                        PlayKind::Campaign(s, _) if ctx.save.reserve_open(s) => start_reserve(&mut ctx, s),
                        PlayKind::Campaign(s, _) => Some(Screen::Levels { skill: s, page: 0 }),
                        PlayKind::Trial(_) if ouverte(&ctx.save, Skill::Expert) => {
                            ctx.save.skill = Skill::Expert.index() as u8;
                            ctx.save.store();
                            Some(Screen::Levels { skill: Skill::Expert, page: 0 })
                        }
                        PlayKind::Gate(_) if ctx.save.skill_open(Skill::Lucifer) => {
                            ctx.save.skill = Skill::Lucifer.index() as u8;
                            ctx.save.store();
                            Some(Screen::Levels { skill: Skill::Lucifer, page: 0 })
                        }
                        PlayKind::Daily(day) => Some(Screen::Daily(daily_screen::DailyHub { day })),
                        PlayKind::Reserve(s, _) => start_reserve(&mut ctx, s),
                        PlayKind::Tutorial(_) | PlayKind::Trial(_) | PlayKind::Gate(_) | PlayKind::Chrono(..) => Some(Screen::Home),
                        PlayKind::Postcard(_) => Some(almanac()),
                    },
                }
            }
            Screen::Tuto(tu) => {
                let action = tu.update(&mut ctx, &inp);
                tu.draw(&ctx, &inp, view);
                match action {
                    tuto::TutoAction::None => None,
                    tuto::TutoAction::Next(k) => Some(Screen::Tuto(Box::new(tuto::Tuto::new(k, &ctx)))),
                    tuto::TutoAction::Home => Some(Screen::Home),
                }
            }
            Screen::Home => home(&mut ctx, &inp, view, t, &u),
            Screen::Levels { skill, page } => levels(&mut ctx, &inp, view, t, &u, *skill, page),
            Screen::Settings { scroll, moved, pending } => settings(&mut ctx, &inp, view, t, &u, scroll, moved, pending),
            Screen::Langs => langs(&mut ctx, &inp, view, t, &u),
            Screen::Credits => credits(&mut ctx, &inp, view, t, &u),
            Screen::Dates { edit } => dates(&mut ctx, &inp, view, t, &u, edit),
            Screen::DailyCal(c) => match daily_screen::calendar(&mut ctx, &inp, view, t, &u, c) {
                daily_screen::CalAction::None => None,
                daily_screen::CalAction::Back => Some(Screen::Daily(daily_screen::DailyHub { day: c.from })),
                daily_screen::CalAction::Open(day) => Some(Screen::Daily(daily_screen::DailyHub { day })),
            },
            Screen::Vitrine(v) => {
                if collection::vitrine(&mut ctx, &inp, view, t, &u, v) {
                    Some(Screen::Home)
                } else if let Some(k) = v.start.take() {
                    start_postcard(&mut ctx, k)
                } else {
                    None
                }
            }
            Screen::Sentier => {
                if collection::sentier(&mut ctx, &inp, view, t, &u) {
                    Some(Screen::Home)
                } else {
                    None
                }
            }
            Screen::Versions(s, i) => {
                let (s, i) = (*s, *i);
                match boites::choix(&mut ctx, &inp, view, t, &u, s, i) {
                    None => None,
                    Some(boites::Choix::Retour) => Some(liste(s, i)),
                    Some(boites::Choix::Jouer(v)) => Some(Screen::Play(Box::new(Play::version(s, i, v, &ctx)))),
                    Some(boites::Choix::Tableau) => Some(Screen::Tableau { tableau: tableau::Tableau::new(&ctx, s, i / tableau::DIX, None), de: Some(i) }),
                }
            }
            Screen::Tableau { tableau, de } => match tableau.ecran(&mut ctx, &inp, view, &u) {
                tableau::Action::None => None,
                tableau::Action::Retour => Some(de.map_or(liste(tableau.skill, tableau.d * tableau::DIX), |i| Screen::Versions(tableau.skill, i))),
                tableau::Action::Niveau(i) => {
                    let skill = tableau.skill;
                    Some(ouvre_niveau(&mut ctx, skill, i, false))
                }
            },
            Screen::Trial => trial_card(&mut ctx, &inp, view, t, &u),
            Screen::Gate => gate_card(&mut ctx, &inp, view, t, &u),
            Screen::Daily(h) => match daily_screen::hub(&mut ctx, &inp, view, t, &u, h) {
                daily_screen::DailyAction::None => None,
                daily_screen::DailyAction::Back => Some(Screen::Home),
                daily_screen::DailyAction::Play(day) => start_daily(&mut ctx, day),
                daily_screen::DailyAction::Calendar(day) => {
                    let (y, m, _) = regions::daily::ymd(day);
                    Some(Screen::DailyCal(daily_screen::DailyCal { year: y, month: m, from: day }))
                }
            },
            Screen::ChronoLadder => match chrono_screen::ladder(&mut ctx, &inp, view, t, &u) {
                chrono_screen::ChronoAction::None => None,
                chrono_screen::ChronoAction::Back => Some(Screen::Home),
                chrono_screen::ChronoAction::Start(tier) => Some(Screen::ChronoRun(Box::new(chrono_screen::Run::new(&mut ctx, tier)))),
            },
            Screen::ChronoRun(run) => match run.update(&mut ctx, &inp, view) {
                chrono_screen::RunAction::None => None,
                chrono_screen::RunAction::Ladder => Some(Screen::ChronoLadder),
                chrono_screen::RunAction::Again => {
                    let tier = run.tier;
                    Some(Screen::ChronoRun(Box::new(chrono_screen::Run::new(&mut ctx, tier))))
                }
            },
            Screen::Book { page } => {
                if lucifer::book(&mut ctx, &inp, view, t, &u, page) {
                    Some(Screen::Levels { skill: Skill::Lucifer, page: 0 })
                } else {
                    None
                }
            }
        };
        if let Some(s) = next {
            // Un autre écran : l'aperçu d'une musique s'arrête.
            apercu::arreter(&ctx.audio);
            volumes::arreter(&ctx.audio);
            screen = s;
        }
        // Message court.
        if let Some((msg, age)) = &mut ctx.toast {
            *age += get_frame_time().clamp(0.0, 0.1);
            let a = (1.0 - (*age - 2.2).max(0.0) / 0.4).clamp(0.0, 1.0);
            let f = &ctx.fonts.main;
            let size = toast_size(f, msg);
            let w = text_size(f, msg, size).x + 60.0;
            // Au tutoriel, en haut, entre le bouton « passer » et la grille : en bas, il couvrirait la phrase
            // de l'écran sur un téléphone 16:9.
            let y = if matches!(screen, Screen::Tuto(_)) { 128.0 } else { view.bottom() - 170.0 };
            let r = Rect::new(V_W * 0.5 - w * 0.5, y, w, 70.0);
            rrect(r.x, r.y, r.w, r.h, 35.0, Color::new(0.1, 0.11, 0.16, 0.88 * a));
            text_c(f, msg, V_W * 0.5, r.center().y - 3.0, size, alpha(WHITE, a));
            if *age > 2.6 {
                ctx.toast = None;
            }
        }
        next_frame().await;
    }
}

/// L'à-coup à l'entrée de la première grille. macroquad renvoie au GPU l'atlas entier de la police à chaque texte
/// dessiné après des glyphes neufs ; sur l'écran 1080×2400 de l'émulateur, l'atlas fait 4096×4096 (64 Mo), et la
/// première grille, avec ses tailles de texte jamais vues, en demandait 9 d'un coup. Ici, la grille que « Jouer »
/// ouvrira est dessinée une fois en préchauffage, avec sa carte de fin (textes seulement mesurés, voir
/// `gfx::prechauffe`), puis effacée :
/// ses glyphes sont dans l'atlas, qui part en un seul envoi à l'image suivante de l'accueil. Appelée une fois par
/// lancement, à la deuxième image de l'accueil (au premier lancement, après le tutoriel).
fn prechauffer_grille(ctx: &Ctx, view: Rect) {
    let sk = ctx.save.sk();
    let levels = &ctx.campaigns[sk.index()];
    if levels.is_empty() {
        return;
    }
    let i = ctx.save.next_level(sk, levels.len());
    let p = Play::new(levels[i].clone(), PlayKind::Campaign(sk, i), ctx);
    let none = Input { pos: vec2(-1000.0, -1000.0), pressed: false, down: false, released: false, press_pos: vec2(-1000.0, -1000.0), scroll: 0.0 };
    gfx::prechauffe(true);
    p.draw(ctx, &none, view);
    // Et la carte de fin, qui figeait l'image à sa première arrivée.
    p.prechauffer_fin(ctx, &none, view);
    // La phrase des cœurs, en message court à l'entrée de la première grille avec des vies (`Play::update`).
    if ctx.save.lives && vies::applies(PlayKind::Campaign(sk, i)) && !ctx.save.tip_seen("hearts") {
        let msg = tr(ctx.lang, T::LivesDesc);
        text_c(&ctx.fonts.main, msg, V_W * 0.5, 0.0, toast_size(&ctx.fonts.main, msg), WHITE);
    }
    gfx::prechauffe(false);
    // Ce qu'elle a dessiné (fonds, cases) n'est pas montré : l'accueil se dessine par-dessus un écran vidé.
    clear_background(BLACK);
}

/// La taille du texte d'un message court.
fn toast_size(f: &Font, msg: &str) -> f32 {
    fit_size(f, msg, 28.0, V_W - 120.0)
}

fn back_button(ctx: &Ctx, inp: &Input, u: &univers::Universe) -> bool {
    ui::round_button(inp, vec2(64.0, 70.0), 40.0, u.panel, |c| icon_arrow(c, 18.0, u.ink, true));
    let hit = ui::round_button_clicked(inp, vec2(64.0, 70.0), 40.0);
    if hit {
        ctx.audio.play(Sfx::Click);
    }
    hit
}

/// Le Calendrier vivant maintenant : le jour et la seconde locaux, et les événements du jour (aucun s'il est
/// coupé dans les réglages).
pub fn live_now(ctx: &Ctx) -> (u32, u32, Vec<regions::calendrier::Evenement>) {
    let now = platform::now();
    let off = platform::tz_offset_min();
    let day = regions::daily::day_of(now, off);
    let sec = regions::calendrier::seconde_locale(now, off);
    let ev = if ctx.save.calendar_off { Vec::new() } else { regions::calendrier::evenements_seconde(day, sec) };
    (day, sec, ev)
}

thread_local! {
    /// Le dernier grain des douze raisins qui a sonné (un coup de cloche par grain).
    static GRAPE_RUNG: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// L'état des fêtes de l'accueil qu'on touche : les œufs de Pâques ouverts (l'instant), l'éternuement du
/// hérisson qui hiberne, la dernière mascletà tirée (le jour) et son instant.
#[derive(Default)]
struct HomeFete {
    eggs: [Option<f32>; 3],
    sneeze: Option<f32>,
    mascleta_day: u32,
    mascleta_at: Option<f32>,
}

thread_local! {
    static HOME_FETE: std::cell::RefCell<HomeFete> = std::cell::RefCell::new(HomeFete::default());
}

/// Les places des décors de l'accueil, autour de la petite grille du logo (x 235–485, y 147–397) : en
/// haut à gauche, en bas à gauche et en bas à droite ; et les trois œufs de Pâques.
const SLOT_UL: Vec2 = vec2(105.0, 150.0);
const SLOT_LL: Vec2 = vec2(112.0, 330.0);
const SLOT_LR: Vec2 = vec2(610.0, 330.0);
/// (Le troisième prend la place du bas à droite, libre à Pâques : la falla a brûlé le 19/3.)
const EGG_SPOTS: [Vec2; 3] = [vec2(62.0, 236.0), vec2(658.0, 236.0), vec2(612.0, 350.0)];

/// Le ciel de l'accueil : la bande du haut de la mise en page (pas celle de l'écran, qui peut dépasser
/// sur les téléphones allongés).
fn home_sky(view: Rect) -> Rect {
    Rect::new(view.x, 0.0, view.w, V_H)
}

/// Le fond de l'accueil les jours de fête : la neige de Nadal, le ciel (lune, éclipse, étoiles filantes,
/// lucioles, loups, trèfles, cerfs-volants), les décors autour du logo, et les confettis d'une date à fêter
/// du joueur (même Calendrier vivant coupé : c'est la sienne), avec son pictogramme sur la petite grille.
fn home_fetes_back(ctx: &Ctx, view: Rect, t: f32) {
    use fetes_lot2 as f2;
    use regions::calendrier::{self as cal, Evenement as E, Saison};
    let (day, _, ev) = live_now(ctx);
    let calm = ctx.save.reduce_motion;
    let sky = home_sky(view);
    let has = |e: E| ev.contains(&e);
    if has(E::Nadal) {
        fetes::draw_snow(view, t, calm);
    }
    // Le ciel. L'éclipse du 31/12/2028 tombe une nuit de pleine lune : elle prend sa place.
    if has(E::Eclipse) {
        f2::draw_eclipse(vec2(V_W * 0.84, 92.0), 34.0, t, calm);
    } else if has(E::PleineLune) {
        f2::draw_full_moon(sky, t, calm);
    }
    if has(E::EtoilesFilantes) {
        f2::draw_shooting_stars(sky, t, calm);
    }
    let hibernating = has(E::Hibernation);
    // Les lucioles et le hérisson noctambule, la nuit, sauf l'hiver (il dort).
    if has(E::HerissonsNoctambules) && !hibernating {
        f2::draw_fireflies(view, t, calm);
        f2::draw_night_hedgehog(SLOT_LL, 96.0, t, calm);
    }
    if has(E::Carnaval) {
        f2::draw_carnival_masks(sky, t, calm);
    }
    if has(E::Padraig) {
        f2::draw_shamrocks(sky, t, calm);
    }
    if has(E::Cachirulos) {
        f2::draw_cachirulos(sky, t, calm);
    }
    // En haut à gauche.
    if has(E::Brigid) {
        f2::draw_brigid_cross(SLOT_UL, 86.0, t, calm);
    }
    if has(E::PadraigHarpe) {
        f2::draw_harp(SLOT_UL, 100.0, t, calm);
    }
    // En bas à gauche : le hérisson qui hiberne (au printemps, il s'étire).
    if hibernating {
        let wake = has(E::Saison(Saison::EquinoxeMars));
        let sneeze = HOME_FETE.with(|h| h.borrow().sneeze.map(|t0| t - t0));
        f2::draw_hibernation(SLOT_LL, 108.0, sneeze, wake, t, calm);
    }
    // En bas à droite : la falla (qui grandit, puis brûle au soir du 19), la crêpe, le feu de la Saint-Jean,
    // le mouchoir de la Mocadorà, le navet de Samhain.
    if has(E::Fallas) {
        let (y, _, _) = regions::daily::ymd(day);
        if ctx.save.crema_year != y as u16 {
            let growth = cal::fallas_progression(day).unwrap_or(1.0);
            f2::draw_falla(SLOT_LR + vec2(0.0, 64.0), 120.0, growth, None, t, calm);
        }
    }
    if has(E::Chandeleur) {
        f2::draw_crepe(SLOT_LR, 118.0, t, calm);
    }
    if has(E::SantJoan) {
        f2::draw_sant_joan_fire(SLOT_LR, 118.0, t, calm);
    }
    if has(E::Mocadora) {
        f2::draw_mocadora(SLOT_LR, 112.0, t, calm);
    }
    if has(E::Samhain) {
        f2::draw_samhain_turnip(SLOT_LR, 108.0, t, calm);
    }
    if has(E::Paques) {
        let opened = HOME_FETE.with(|h| h.borrow().eggs);
        for (k, &c) in EGG_SPOTS.iter().enumerate() {
            let open = opened[k].map_or(0.0, |t0| if calm { 1.0 } else { ((t - t0) / 0.6).clamp(0.0, 1.0) });
            f2::draw_easter_egg(c, 58.0, open, k as u8, t, calm);
        }
    }
    let (y, mm, dd) = regions::daily::ymd(day);
    // Le 29/02 se fête le 28 les années non bissextiles.
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let mine = |d: &save::DateToCelebrate| (d.month as u32, d.day as u32) == (mm, dd) || (!leap && (d.month, d.day) == (2, 29) && (mm, dd) == (2, 28));
    if let Some(d) = ctx.save.dates.iter().find(|d| mine(d)) {
        let cols = [rgb(240, 120, 140), rgb(255, 196, 40), rgb(110, 180, 240), rgb(130, 200, 120), rgb(190, 140, 230)];
        let tt = if calm { 0.0 } else { t };
        for k in 0..70u32 {
            let h = (k.wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0;
            let h2 = (k.wrapping_mul(40_503) % 997) as f32 / 997.0;
            let speed = 40.0 + 50.0 * h2;
            let y = view.y + ((h * view.h + tt * speed) % (view.h + 40.0)) - 20.0;
            let x = view.x + h2 * view.w + 12.0 * (tt * 1.3 + k as f32).sin();
            let a = tt * 2.0 + k as f32;
            let d2 = vec2(a.cos(), a.sin()) * 7.0;
            draw_line(x - d2.x, y - d2.y, x + d2.x, y + d2.y, 5.0, cols[k as usize % cols.len()]);
        }
        // À côté de la petite grille du logo, sans cacher de case (elle se joue).
        draw_date_icon(d.icon, vec2(V_W * 0.5 + 152.0, 160.0), 70.0, &univers::UNIVERSES[0], tt);
    }
}

/// Le devant de l'accueil les jours de fête (au-dessus du logo et de la barre du Sentier) : la Befana qui
/// passe, le chat noir, la bougie d'anniversaire, la mascletà, les douze raisins de minuit ; et ce qu'on
/// touche (les œufs de Pâques, le hérisson qui éternue).
fn home_fetes_front(ctx: &Ctx, inp: &Input, view: Rect, t: f32) {
    use fetes_lot2 as f2;
    use regions::calendrier::{self as cal, Evenement as E};
    if ctx.save.calendar_off {
        return;
    }
    let (day, sec, ev) = live_now(ctx);
    let calm = ctx.save.reduce_motion;
    let has = |e: E| ev.contains(&e);
    if has(E::FeveEtBefana) && !calm {
        // La Befana traverse le ciel toutes les 18 s, en 4 s.
        let k = t.rem_euclid(18.0) / 4.0;
        if k < 1.0 {
            fetes::draw_broom(view, k);
        }
    }
    if has(E::TocaMadera) {
        // Le chat noir passe toutes les 20 s, en 4,5 s, entre la barre du Sentier et la petite grille.
        let k = t.rem_euclid(20.0) / 4.5;
        if calm || k < 1.0 {
            f2::draw_black_cat(Rect::new(view.x, 0.0, view.w, 875.0), k.min(1.0), calm);
        }
    }
    if has(E::Anniversaire) {
        f2::draw_birthday_candle(vec2(V_W * 0.5, 147.0), 76.0, t, calm);
    }
    // La mascletà : une salve de 2 s, une fois par jour et par lancement, dès 14:00 ou à l'ouverture.
    // La salve finit son dessin même si 14:15 passe entre-temps.
    let age = HOME_FETE.with(|h| {
        let mut h = h.borrow_mut();
        // Seulement une fois les sons chargés (au lancement, ils arrivent quelques images plus tard).
        if has(E::FallasMascleta) && ctx.audio.ready() && h.mascleta_day != day {
            h.mascleta_day = day;
            h.mascleta_at = Some(t);
            ctx.audio.play(Sfx::Mascleta);
        }
        h.mascleta_at.map(|t0| t - t0)
    });
    if let Some(age) = age.filter(|&a| (0.0..f2::MASCLETA_SECS).contains(&a)) {
        f2::draw_mascleta(view, age, calm);
    }
    // Ce qu'on touche : un œuf (il s'ouvre), le hérisson qui dort (il éternue).
    if has(E::Paques) {
        for (k, &c) in EGG_SPOTS.iter().enumerate() {
            if ui::clicked(inp, Rect::new(c.x - 40.0, c.y - 44.0, 80.0, 88.0)) {
                HOME_FETE.with(|h| {
                    let mut h = h.borrow_mut();
                    if h.eggs[k].is_none() {
                        h.eggs[k] = Some(t);
                        ctx.audio.play(Sfx::Star);
                    }
                });
            }
        }
    }
    // Le jour de l'équinoxe, il s'étire (réveillé) : il n'éternue plus.
    let waking = has(E::Saison(cal::Saison::EquinoxeMars));
    if has(E::Hibernation) && !waking && ui::clicked(inp, Rect::new(SLOT_LL.x - 60.0, SLOT_LL.y - 50.0, 120.0, 100.0)) {
        HOME_FETE.with(|h| {
            let mut h = h.borrow_mut();
            if h.sneeze.map_or(true, |t0| t - t0 > f2::SNEEZE_SECS) {
                h.sneeze = Some(t);
                ctx.audio.play(Sfx::Sniff);
            }
        });
    }
    // Les douze raisins : le cadran attend pendant les cuartos, puis un grain par coup de minuit (un coup de
    // cloche chacun), puis la gerbe. La phase suit l'horloge, pas le temps de l'appli.
    if let Some(g) = cal::grain_douze_raisins(day, sec) {
        let frac = platform::now().fract() as f32;
        let pas = cal::DOUZE_RAISINS_PAS;
        let tg = if calm {
            0.5
        } else if g >= 12 && sec >= 12 * pas {
            (sec - 12 * pas) as f32 + frac
        } else if g == 0 {
            frac
        } else {
            ((sec % pas) as f32 + frac).min(0.99)
        };
        fetes::draw_grapes(view, g, tg);
        GRAPE_RUNG.with(|r| {
            if g > 0 && r.get() != g {
                r.set(g);
                ctx.audio.play(Sfx::Star);
            } else if g == 0 {
                r.set(0);
            }
        });
    }
}

/// Le logo dont les lettres refusent de se toucher (le nom est la règle) : on peut en saisir une et la
/// pousser, les autres s'écartent ; au lâcher, tout revient. Et, un lancement sur mille, « NOTACO » : deux
/// lettres interverties qui se remettent en place.
struct LogoPlay {
    /// Décalage horizontal de chaque lettre, et la lettre tenue (avec l'écart au doigt).
    off: Vec<f32>,
    held: Option<(usize, f32)>,
    /// NOTACO : jusqu'à quand les deux lettres restent interverties (temps de l'accueil).
    swap_until: f32,
    /// Le secret du logo : la petite grille, touchée, devient jouable.
    grid: Option<LogoGrid>,
}

/// La petite grille du logo, jouable : les pièces posées (une case par bit), la pièce fausse qui tremble
/// (sa case, depuis quand), la victoire (depuis quand), le dernier toucher.
struct LogoGrid {
    pieces: u16,
    wrong: Option<(usize, f32)>,
    won: Option<f32>,
    last: f32,
}

/// La petite grille du logo : ses régions et sa solution (une colonne par ligne). Une vraie grille à
/// solution unique (test `logo_unique`).
pub const LOGO_REGIONS: [[usize; 4]; 4] = [[0, 0, 1, 1], [0, 2, 2, 1], [3, 2, 2, 1], [3, 3, 2, 1]];
pub const LOGO_SOLUTION: [usize; 4] = [1, 3, 0, 2];

thread_local! {
    static LOGO: std::cell::RefCell<LogoPlay> = std::cell::RefCell::new(LogoPlay {
        off: Vec::new(),
        held: None,
        swap_until: if (platform::now() * 1000.0) as u64 % 1000 == 0 { 2.4 } else { 0.0 },
        grid: None,
    });
}

/// Le logo de l'accueil. Vrai quand la petite grille vient d'être résolue (le secret du logo).
fn title_logo(ctx: &Ctx, inp: &Input, u: &univers::Universe, y: f32, t: f32) -> bool {
    let f = &ctx.fonts.main;
    let name = tr(ctx.lang, T::GameName);
    // Une petite grille 4×4 au-dessus du nom : animée ; touchée, elle se vide et se joue (le secret du logo).
    let s = 46.0;
    let x0 = V_W * 0.5 - 2.0 * s;
    let y0 = y - 250.0;
    let grid_r = Rect::new(x0 - 3.0, y0 - 3.0, 4.0 * s + 6.0, 4.0 * s + 6.0);
    let mut solved_now = false;
    let playing = LOGO.with(|cell| {
        let mut lp = cell.borrow_mut();
        let tapped = ui::clicked(inp, grid_r);
        match &mut lp.grid {
            None if tapped => {
                lp.grid = Some(LogoGrid { pieces: 0, wrong: None, won: None, last: t });
                ctx.audio.play(Sfx::Click);
            }
            Some(g) if tapped && g.won.is_none() => {
                g.last = t;
                let c = (((inp.pos.x - x0) / s).floor().clamp(0.0, 3.0)) as usize;
                let r = (((inp.pos.y - y0) / s).floor().clamp(0.0, 3.0)) as usize;
                let b = 1u16 << (r * 4 + c);
                if g.pieces & b != 0 {
                    g.pieces &= !b;
                    ctx.audio.play(Sfx::Erase);
                } else if LOGO_SOLUTION[r] == c {
                    g.pieces |= b;
                    ctx.audio.place(ctx.universe, r);
                    if g.pieces.count_ones() == 4 {
                        g.won = Some(t);
                        solved_now = true;
                        ctx.audio.play(Sfx::Secret);
                        ctx.save.vibre(25);
                    }
                } else {
                    // Une pièce fausse tremble, puis s'en va : pas de compteur, c'est un jouet.
                    g.wrong = Some((r * 4 + c, t));
                    ctx.audio.play(Sfx::Wrong);
                }
            }
            _ => {}
        }
        // La grille redevient animée 2,4 s après la victoire, ou 10 s sans toucher.
        if let Some(g) = &lp.grid {
            if g.won.map_or(t - g.last > 10.0, |w| t - w > 2.4) {
                lp.grid = None;
            }
        }
        lp.grid.as_ref().map(|g| (g.pieces, g.wrong, g.won))
    });
    for r in 0..4 {
        for c in 0..4 {
            draw_rectangle(x0 + c as f32 * s, y0 + r as f32 * s, s, s, u.regions[LOGO_REGIONS[r][c]]);
        }
    }
    draw_rectangle_lines(x0 - 3.0, y0 - 3.0, 4.0 * s + 6.0, 4.0 * s + 6.0, 6.0, u.border);
    let center = |i: usize| vec2(x0 + (i % 4) as f32 * s + s * 0.5, y0 + (i / 4) as f32 * s + s * 0.5);
    match playing {
        None => {
            for r in 0..4 {
                let k = ((t * 1.2 - r as f32 * 0.35).rem_euclid(4.0)).min(1.0);
                univers::draw_piece(u, center(r * 4 + LOGO_SOLUTION[r]), s, k, t + r as f32);
            }
        }
        Some((pieces, wrong, _)) => {
            for i in 0..16 {
                if pieces & (1 << i) != 0 {
                    univers::draw_piece(u, center(i), s, 1.0, t + i as f32);
                }
            }
            if let Some((i, t0)) = wrong {
                let age = t - t0;
                if age < 0.45 {
                    let shake = if ctx.save.reduce_motion { 0.0 } else { (age * 60.0).sin() * 5.0 * (1.0 - age / 0.45) };
                    univers::draw_piece(u, center(i) + vec2(shake, 0.0), s, 1.0 - age / 0.45, t);
                }
            }
        }
    }
    let jump = playing.and_then(|(_, _, won)| won).map(|w| t - w);
    // Les lettres, une par une.
    let size = 112.0;
    let letters: Vec<String> = name.chars().map(|c| c.to_string()).collect();
    let widths: Vec<f32> = letters.iter().map(|l| text_size(f, l, size).x).collect();
    let total: f32 = widths.iter().sum();
    let mut base = Vec::with_capacity(letters.len());
    let mut x = V_W * 0.5 - total * 0.5;
    for w in &widths {
        base.push(x + w * 0.5);
        x += w;
    }
    LOGO.with(|cell| {
        let mut lp = cell.borrow_mut();
        lp.off.resize(letters.len(), 0.0);
        // La bande des lettres elles-mêmes (la petite grille au-dessus reste à part).
        let band = inp.press_pos.y > y - 55.0 && inp.press_pos.y < y + 55.0;
        if inp.pressed && band {
            lp.held = (0..letters.len()).find(|&k| (inp.pos.x - (base[k] + lp.off[k])).abs() < widths[k] * 0.5).map(|k| (k, inp.pos.x - base[k] - lp.off[k]));
        }
        if !inp.down {
            lp.held = None;
        }
        if let Some((k, grab)) = lp.held {
            lp.off[k] = inp.pos.x - grab - base[k];
            // Les autres s'écartent : jamais deux lettres collées (un écart d'au moins 4 points).
            let gap = 4.0;
            for j in (0..k).rev() {
                let limit = base[j + 1] + lp.off[j + 1] - widths[j + 1] * 0.5 - gap - widths[j] * 0.5;
                if base[j] + lp.off[j] > limit {
                    lp.off[j] = limit - base[j];
                }
            }
            for j in k + 1..letters.len() {
                let limit = base[j - 1] + lp.off[j - 1] + widths[j - 1] * 0.5 + gap + widths[j] * 0.5;
                if base[j] + lp.off[j] < limit {
                    lp.off[j] = limit - base[j];
                }
            }
        } else {
            for o in lp.off.iter_mut() {
                *o *= 0.82;
            }
        }
        // NOTACO : les lettres 4 et 6 (« o » et « a ») échangées, puis qui glissent à leur place.
        let mut xs: Vec<f32> = (0..letters.len()).map(|k| base[k] + lp.off[k]).collect();
        if t < lp.swap_until && letters.len() >= 6 {
            let k = ((lp.swap_until - t) / 0.6).clamp(0.0, 1.0);
            let (a, b) = (xs[3], xs[5]);
            xs[3] = b + (a - b) * (1.0 - k);
            xs[5] = a + (b - a) * (1.0 - k);
        }
        let lift = |k: usize| {
            let held = if lp.held.map_or(false, |(h, _)| h == k) { -8.0 } else { 0.0 };
            // Le secret du logo : les lettres sautent l'une après l'autre, sur l'accord.
            let hop = match jump {
                Some(a) if !ctx.save.reduce_motion => {
                    let p = ((a - k as f32 * 0.08) / 0.45).clamp(0.0, 1.0);
                    -34.0 * (p * std::f32::consts::PI).sin()
                }
                _ => 0.0,
            };
            held + hop
        };
        for k in 0..letters.len() {
            text_c_outline(f, &letters[k], xs[k], y + lift(k), size, WHITE, u.border);
        }
    });
    solved_now
}

/// Une difficulté choisie mais fermée (sauvegarde ancienne, Lucifer pas encore prêt) : on revient à Difficile.
fn fix_skill(ctx: &mut Ctx) {
    let sk = ctx.save.sk();
    if !ouverte(&ctx.save, sk) || (sk == Skill::Lucifer && !LUCIFER_READY) {
        ctx.save.skill = Skill::Hard.index() as u8;
        ctx.save.store();
    }
}

fn home(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &univers::Universe) -> Option<Screen> {
    fix_skill(ctx);
    univers::draw_background(u, view, t);
    home_fetes_back(ctx, view, t);
    let font = ctx.fonts.main.clone();
    let f = &font;
    if title_logo(ctx, inp, u, 400.0, t) {
        let today = platform::today();
        if ctx.save.find_secret("secret:logo", today) {
            ctx.save.store();
        }
    }
    // Le prochain but, toujours visible : la fine barre du Sentier.
    let to_sentier = collection::sentier_bar(ctx, inp, u, view.y.max(0.0) + 60.0, t);
    home_fetes_front(ctx, inp, view, t);
    if to_sentier {
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Sentier);
    }
    text_wrap_c(f, tr(ctx.lang, T::Tagline), V_W * 0.5, 470.0, 28.0, V_W - 120.0, alpha(u.ink, 0.75));

    // Choix de la difficulté : trois au choix, puis Expert et Lucifer à débloquer.
    let sk = ctx.save.sk();
    let w = (V_W - 48.0 - 2.0 * 14.0) / 3.0;
    let mut next = None;
    let mut pick = None;
    for (k, &s) in OPEN_SKILLS.iter().enumerate() {
        let r = Rect::new(24.0 + k as f32 * (w + 14.0), 580.0, w, 84.0);
        let sel = s == sk;
        if ui::text_button(inp, ctx, r, tr(ctx.lang, skill_name(s)), if sel { u.accent } else { u.panel }, if sel { u.on_accent } else { u.ink }) {
            pick = Some(s);
        }
    }
    let w2 = (V_W - 48.0 - 14.0) / 2.0;
    for (k, &s) in [Skill::Expert, Skill::Lucifer].iter().enumerate() {
        let r = Rect::new(24.0 + k as f32 * (w2 + 14.0), 680.0, w2, 74.0);
        let open = ouverte(&ctx.save, s) && (s != Skill::Lucifer || LUCIFER_READY);
        // Expert fermé : un bouton discret sur le cadenas mène à l'Épreuve d'entrée ; Lucifer fermé, à la Porte.
        let leap = vec2(r.right() - 40.0, r.center().y);
        if !open && ui::round_button_clicked(inp, leap, 26.0) {
            ctx.audio.play(Sfx::Click);
            next = Some(if s == Skill::Expert { Screen::Trial } else { Screen::Gate });
            continue;
        }
        let sel = s == sk;
        let col = if !open { shade(u.panel, 0.85) } else if sel { if s == Skill::Lucifer { rgb(150, 24, 40) } else { u.accent } } else { u.panel };
        let ink = if !open { alpha(u.ink, 0.45) } else if sel && s == Skill::Lucifer { WHITE } else if sel { u.on_accent } else if s == Skill::Lucifer { rgb(200, 40, 60) } else { u.ink };
        let label = tr(ctx.lang, skill_name(s));
        if ui::text_button(inp, ctx, r, label, col, ink) {
            if open {
                pick = Some(s);
            } else if s == Skill::Lucifer && !LUCIFER_READY {
                ctx.audio.play(Sfx::Wrong);
                ctx.toast = Some((format!("{} · {}", tr(ctx.lang, T::Lucifer), tr(ctx.lang, T::Soon)), 0.0));
            } else {
                ctx.audio.play(Sfx::Wrong);
                let (key, n) = if s == Skill::Expert { (T::ExpertLocked, save::EXPERT_AFTER) } else { (T::LuciferLocked, save::LUCIFER_AFTER) };
                ctx.toast = Some((fill(tr(ctx.lang, key), &[&n.to_string()]), 0.0));
            }
        }
        if !open {
            icon_lock(vec2(r.x + 38.0, r.center().y - 4.0), 14.0, ink, 5.0);
        }
        if !open {
            if s == Skill::Expert {
                ui::round_button(inp, leap, 26.0, u.accent, |c| icon_leap(c, 16.0, u.on_accent));
            } else {
                ui::round_button(inp, leap, 26.0, rgb(150, 24, 40), |c| icon_door(c, 16.0, WHITE));
            }
        }
    }
    if let Some(s) = pick {
        ctx.audio.play(Sfx::Click);
        ctx.save.skill = s.index() as u8;
        ctx.save.store();
    }
    let sk = ctx.save.sk();
    let desc = tr(ctx.lang, skill_desc(sk));
    text_c(f, desc, V_W * 0.5, 788.25, fit_size(f, desc, DESC_TAILLE, DESC_LARGEUR), alpha(u.ink, 0.7));
    let count = ctx.campaigns[sk.index()].len();
    let done = ctx.save.done_count(sk);
    let prog = fill(tr(ctx.lang, T::LevelsDone), &[&done.to_string(), &count.to_string()]);
    text_c(f, &prog, V_W * 0.5, 840.0, 30.0, u.ink);

    // Jouer : le prochain niveau.
    let play = Rect::new(110.0, 880.0, V_W - 220.0, 120.0);
    let nl = ctx.save.next_level(sk, count);
    let free = done >= count && ctx.save.reserve_open(sk);
    let label = if free {
        format!("{} · +{}", tr(ctx.lang, T::FreeReserve), ctx.save.reserve_count(sk) + 1)
    } else {
        format!("{} · {}", tr(ctx.lang, if done > 0 { T::Continue } else { T::Play }), nl + 1)
    };
    if ui::text_button(inp, ctx, play, &label, if sk == Skill::Lucifer { rgb(150, 24, 40) } else { u.accent }, if sk == Skill::Lucifer { WHITE } else { u.on_accent }) {
        ctx.audio.play(Sfx::Click);
        next = if free { start_reserve(ctx, sk) } else { Some(ouvre_niveau(ctx, sk, nl, true)) };
    }
    let bw = (V_W - 48.0 - 2.0 * 14.0) / 3.0;
    let row = [T::Campaign, T::Rewards, T::Settings];
    for (k, key) in row.iter().enumerate() {
        let r = Rect::new(24.0 + k as f32 * (bw + 14.0), 1030.0, bw, 96.0);
        if ui::text_button(inp, ctx, r, tr(ctx.lang, *key), u.panel, u.ink) {
            ctx.audio.play(Sfx::Click);
            next = Some(match k {
                0 => liste(sk, nl),
                1 => Screen::Vitrine(collection::Vitrine { tab: 0, page: ctx.universe, alma: 0, card: None, replay: None, start: None }),
                _ => Screen::Settings { scroll: 0.0, moved: 0.0, pending: None },
            });
        }
        if k == 1 && collection::vitrine_news(ctx) {
            // Une nouveauté pas encore vue dans la Vitrine : un point.
            draw_circle(r.right() - 20.0, r.y + 12.0, 10.0, u.accent);
        }
    }
    // Modes à venir.
    // Le défi du jour, et le Chrono (bientôt).
    let today = platform::today();
    let dr = Rect::new(24.0, 1146.0, (V_W - 62.0) * 0.6, 90.0);
    if ui::text_button(inp, ctx, dr, tr(ctx.lang, T::Daily), u.panel, u.ink) {
        ctx.audio.play(Sfx::Click);
        next = Some(Screen::Daily(daily_screen::DailyHub { day: today }));
    }
    if ctx.save.day_result(today).is_none() && !ctx.daily.is_empty() {
        // Le défi du jour n'est pas encore fait : un point.
        draw_circle(dr.right() - 22.0, dr.y + 14.0, 10.0, u.accent);
    }
    let streak = regions::daily::streak(&daily_screen::on_time_days(&ctx.save.daily), today).current;
    if streak > 0 {
        daily_screen::icon_flame(vec2(dr.x + 36.0, dr.center().y - 4.0), 14.0, u.accent);
        draw_text_left(f, &streak.to_string(), dr.x + 52.0, dr.center().y - 2.0, 26.0, u.accent);
    }
    let cr = Rect::new(dr.right() + 14.0, 1146.0, V_W - 48.0 - dr.w - 14.0, 90.0);
    if ui::text_button(inp, ctx, cr, tr(ctx.lang, T::Chrono), u.panel, u.ink) {
        ctx.audio.play(Sfx::Click);
        next = Some(Screen::ChronoLadder);
    }
    next
}

fn levels(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &univers::Universe, skill: Skill, page: &mut usize) -> Option<Screen> {
    univers::draw_background(u, view, t);
    let font = ctx.fonts.main.clone();
    let f = &font;
    if back_button(ctx, inp, u) {
        return Some(Screen::Home);
    }
    let title = tr(ctx.lang, skill_name(skill));
    text_c(f, title, V_W * 0.5, 70.0, 56.0, u.ink);
    let stars = ctx.save.skill_stars(skill);
    let count = ctx.campaigns[skill.index()].len();
    let a_boites = boites::concerne(skill);
    if a_boites {
        // Là où il y a des boîtes, ce sont elles qu'on compte.
        boites::icone(3, vec2(V_W * 0.5 - 70.0, 158.0), 38.0, true, u.bg_top, u.ink);
    } else {
        icon_star(vec2(V_W * 0.5 - 50.0, 140.0), 20.0, rgb(255, 196, 40));
    }
    draw_text_left(f, &format!("{} / {}", stars, 3 * count), V_W * 0.5 - if a_boites { 38.0 } else { 22.0 }, 140.0, 32.0, u.ink);
    // Les vies allumées : un petit cœur témoin (pas en Lucifer, qui a ses flammes).
    if ctx.save.lives && skill != Skill::Lucifer {
        vies::draw_heart(vec2(V_W - 64.0, 70.0), 18.0, vies::HEART);
    }
    let par = par_page(skill);
    let pages = count.div_ceil(par);
    *page = (*page).min(pages.saturating_sub(1));
    let cell = 118.0;
    let gap = 14.0;
    let x0 = (V_W - (5.0 * cell + 4.0 * gap)) * 0.5;
    let y0 = if a_boites { tableau::SOUS_VIGNETTE } else { 210.0 };
    let mut next = None;
    if a_boites && tableau::vignette(ctx, inp, u, view, skill, *page) {
        // En haut de la page, le tableau de ses dix niveaux.
        ctx.audio.play(Sfx::Click);
        next = Some(Screen::Tableau { tableau: tableau::Tableau::new(ctx, skill, *page, None), de: None });
    }
    for k in 0..par {
        let i = *page * par + k;
        if i >= count {
            break;
        }
        let r = Rect::new(x0 + (k % 5) as f32 * (cell + gap), y0 + (k / 5) as f32 * (cell + gap + 26.0), cell, cell);
        let open = niveau_ouvert(&ctx.save, skill, i);
        let st = ctx.save.level_stars(skill, i);
        let done = ctx.save.level_done(skill, i);
        let col = if !open { shade(u.panel, 0.85) } else if done { u.panel } else { u.accent };
        let ink = if !open { alpha(u.ink, 0.35) } else if done { u.ink } else { u.on_accent };
        let p = open && ui::pressed_on(inp, r);
        button_face(r, col, p, 26.0);
        let dy = button_content_dy(p);
        if open {
            let num = if skill == Skill::Lucifer { lucifer::roman(i as u32 + 1) } else { (i + 1).to_string() };
            text_c(f, &num, r.center().x, r.center().y - 10.0 + dy, fit_size(f, &num, 46.0, r.w - 16.0), ink);
            let p = &ctx.campaigns[skill.index()][i].p;
            let n = p.n;
            // Le record (meilleur temps à la main) d'une grille finie ; sinon sa taille.
            let best = ctx.save.level_best(skill, i);
            if best > 0 {
                let txt = crate::play::fmt_time(best);
                let w = text_size(f, &txt, 20.0).x;
                icon_clock(vec2(r.center().x - w * 0.5 - 6.0, r.bottom() - 27.0 + dy), 7.0, alpha(ink, 0.6));
                text_c(f, &txt, r.center().x + 7.0, r.bottom() - 26.0 + dy, 20.0, alpha(ink, 0.7));
            } else {
                text_c(f, &format!("{n}×{n}"), r.center().x, r.bottom() - 26.0 + dy, 20.0, alpha(ink, 0.6));
            }
            match campaign::variant_of(p) {
                1 => draw_text_left(f, "×2", r.x + 12.0, r.y + 22.0 + dy, 22.0, alpha(ink, 0.75)),
                2 => icon_knight(vec2(r.x + 22.0, r.y + 24.0 + dy), 8.0, alpha(ink, 0.75)),
                _ => {}
            }
        } else {
            icon_lock(vec2(r.center().x, r.center().y - 6.0), 20.0, ink, 6.0);
        }
        // Médaille de temps du meilleur temps.
        let best = ctx.save.level_best(skill, i);
        let medal = if best > 0 { ctx.campaigns[skill.index()][i].medal(best) } else { 0 };
        if open && medal > 0 && !a_boites {
            icon_medal(vec2(r.right() - 16.0, r.y + 22.0), 13.0, medal);
        }
        if a_boites {
            for b in 1..=3u8 {
                boites::icone(b, vec2(r.center().x + (b as f32 - 2.0) * 39.0, r.bottom() + 29.5), 25.0, b <= st, u.bg_top, u.ink);
            }
        } else if st == 0 && done {
            // Finie seulement avec les croix automatiques : la baguette, pas d'étoiles.
            icon_wand(vec2(r.center().x, r.bottom() + 16.0), 13.0, alpha(u.ink, 0.6));
        } else {
            for s in 0..3 {
                let c = vec2(r.center().x + (s as f32 - 1.0) * 30.0, r.bottom() + 16.0);
                icon_star(c, 12.0, if (s as u8) < st { rgb(255, 196, 40) } else { alpha(u.ink, 0.15) });
            }
        }
        if open && ui::clicked(inp, r) {
            ctx.audio.play(Sfx::Click);
            next = Some(ouvre_niveau(ctx, skill, i, false));
        }
    }
    // Pages.
    if pages > 1 {
        let y = if a_boites { 1168.0 } else { 1130.0 };
        if *page > 0 {
            ui::round_button(inp, vec2(120.0, y), 40.0, u.panel, |c| icon_arrow(c, 18.0, u.ink, true));
            if ui::round_button_clicked(inp, vec2(120.0, y), 40.0) {
                ctx.audio.play(Sfx::Click);
                *page -= 1;
            }
        }
        if *page + 1 < pages {
            ui::round_button(inp, vec2(V_W - 120.0, y), 40.0, u.panel, |c| icon_arrow(c, 18.0, u.ink, false));
            if ui::round_button_clicked(inp, vec2(V_W - 120.0, y), 40.0) {
                ctx.audio.play(Sfx::Click);
                *page += 1;
            }
        }
        text_c(f, &format!("{} / {}", *page + 1, pages), V_W * 0.5, y, 32.0, u.ink);
    }
    next
}

/// Ligne de réglage à trois niveaux : le niveau s'affiche en texte à droite.
fn choice_row(ctx: &Ctx, inp: &Input, u: &univers::Universe, y: f32, label: &str, desc: &str, value: &str) -> bool {
    let f = &ctx.fonts.main;
    let r = Rect::new(40.0, y, V_W - 80.0, 110.0);
    rrect(r.x, r.y, r.w, r.h, 26.0, alpha(u.panel, 0.9));
    draw_text_left(f, label, r.x + 30.0, r.y + if desc.is_empty() { 55.0 } else { 38.0 }, 34.0, u.ink);
    draw_text_left(f, desc, r.x + 30.0, r.y + 80.0, fit_size(f, desc, 21.0, r.w - 230.0), alpha(u.ink, 0.6));
    let pill = Rect::new(r.right() - 190.0, r.y + 30.0, 160.0, 50.0);
    rrect(pill.x, pill.y, pill.w, pill.h, 25.0, u.accent);
    text_c(f, value, pill.center().x, pill.center().y - 2.0, fit_size(f, value, 26.0, pill.w - 20.0), u.on_accent);
    let hit = ui::clicked(inp, r);
    if hit {
        ctx.audio.play(Sfx::Click);
    }
    hit
}

fn toggle_row(ctx: &Ctx, inp: &Input, u: &univers::Universe, y: f32, label: &str, desc: Option<&str>, on: bool) -> bool {
    let f = &ctx.fonts.main;
    let r = Rect::new(40.0, y, V_W - 80.0, 110.0);
    rrect(r.x, r.y, r.w, r.h, 26.0, alpha(u.panel, 0.9));
    draw_text_left(f, label, r.x + 30.0, r.y + if desc.is_some() { 38.0 } else { 55.0 }, fit_size(f, label, 34.0, r.w - 190.0), u.ink);
    if let Some(d) = desc {
        draw_text_left(f, d, r.x + 30.0, r.y + 80.0, fit_size(f, d, 21.0, r.w - 200.0), alpha(u.ink, 0.6));
    }
    // Interrupteur.
    let sw = Rect::new(r.right() - 130.0, r.y + 30.0, 100.0, 50.0);
    rrect(sw.x, sw.y, sw.w, sw.h, 25.0, if on { u.accent } else { rgb(200, 202, 212) });
    let kx = if on { sw.right() - 25.0 } else { sw.x + 25.0 };
    draw_circle(kx, sw.center().y, 20.0, WHITE);
    let hit = ui::clicked(inp, r);
    if hit {
        ctx.audio.play(Sfx::Click);
    }
    hit
}

/// Les rangées des volumes, dans la liste des réglages : `VOLUMES` et les suivantes.
const VOLUMES: u8 = 100;

/// Les réglages : une liste qui défile (glisser ou molette), puis le code de secours. `pending` : un code
/// collé et valable, qui attend la confirmation avant de remplacer la progression.
fn settings(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &univers::Universe, scroll: &mut f32, moved: &mut f32, pending: &mut Option<String>) -> Option<Screen> {
    univers::draw_background(u, view, t);
    let font = ctx.fonts.main.clone();
    let f = &font;
    if let Some(json) = pending.clone() {
        return backup_confirm(ctx, inp, view, u, &json, pending);
    }
    *scroll -= inp.scroll;
    // Un glissé n'est pas un toucher : rien ne bascule si le doigt a bougé (même s'il est revenu à son point
    // de départ), ni si le geste a commencé ou fini sous l'en-tête.
    if inp.pressed {
        *moved = 0.0;
    }
    *moved += inp.scroll.abs();
    let still = *moved < 24.0 && inp.pos.distance(inp.press_pos) < 24.0;
    let header = inp.pos.y <= 150.0 || inp.press_pos.y <= 150.0;
    let raw = *inp;
    let inp = &Input { released: inp.released && still && !header, ..*inp };
    let mut y = 180.0 + *scroll;
    let step = 130.0;
    let toggles: Vec<(T, Option<T>, bool, u8)> = {
        let s = &ctx.save;
        let mut v = vec![(T::Sound, None, s.sound, 0)];
        if s.sound {
            // Les volumes (`volumes::RANGEES`), les mêmes que sur la carte de pause.
            v.extend((0..volumes::RANGEES.len() as u8).map(|k| (T::Sound, None, false, VOLUMES + k)));
        }
        // Les vibrations : seulement là où le téléphone ou le navigateur sait vibrer.
        if haptique::possible() {
            v.push((T::Vibrations, None, !s.no_vibrate, 15));
        }
        v.extend([
            (T::AutoCross, Some(T::AutoCrossDesc), s.auto_cross, 1),
            // Les vies (docs/idees/vies.md).
            (T::Lives, Some(T::LivesDesc), s.lives, 14),
            (T::ShowTimer, None, s.show_timer, 2),
        ]);
        v.push((T::Patterns, Some(T::PatternsDesc), false, 3));
        if s.owns("chrono:fantome") {
            v.push((T::Ghost, Some(T::GhostDesc), !s.hide_ghost, 4));
        }
        v.extend([
            (T::SpeedMode, Some(T::SpeedModeDesc), s.speed, 5),
            (T::ReducedMotion, Some(T::ReducedMotionDesc), s.reduce_motion, 6),
            (T::QuickReplay, Some(T::QuickReplayDesc), s.quick_replay, 7),
            (T::LeftHanded, Some(T::LeftHandedDesc), s.left_handed, 8),
            (T::PairDots, Some(T::PairDotsDesc), s.pair_dots, 9),
            (T::LiveCalendar, Some(T::LiveCalendarDesc), !s.calendar_off, 12),
        ]);
        v
    };
    for (label, desc, on, id) in toggles {
        let hit = if let Some(&v) = id.checked_sub(VOLUMES).and_then(|k| volumes::RANGEES.get(k as usize)) {
            let r = Rect::new(40.0, y, V_W - 80.0, 110.0);
            volumes::dessiner(ctx, u, r, alpha(u.panel, 0.9), v);
            if ui::clicked(inp, r) && inp.pos.y > 150.0 {
                volumes::toucher(ctx, v);
            }
            false
        } else if id == 3 {
            let level = tr(ctx.lang, [T::PatternLow, T::PatternMid, T::PatternHigh][ctx.save.pattern_level.min(2) as usize]);
            choice_row(ctx, inp, u, y, tr(ctx.lang, label), tr(ctx.lang, T::PatternsDesc), level)
        } else {
            let hit = toggle_row(ctx, inp, u, y, tr(ctx.lang, label), desc.map(|d| tr(ctx.lang, d)), on);
            if id == 1 {
                // Croix automatiques : la baguette 🪄 dit qu'elles ont leurs records à part, sans étoiles.
                icon_wand(vec2(V_W - 200.0, y + 52.0), 16.0, alpha(u.ink, 0.7));
            }
            hit
        };
        if hit && inp.pos.y > 150.0 {
            let s = &mut ctx.save;
            match id {
                0 => {
                    s.sound = !s.sound;
                    ctx.audio.configure(s.sound, s.fx_down);
                }
                12 => s.calendar_off = !s.calendar_off,
                1 => s.auto_cross = !s.auto_cross,
                14 => {
                    // Les vies : trois ampoules offertes la première fois qu'on les allume.
                    s.lives = !s.lives;
                    if s.lives && !s.bulbs_given {
                        s.bulbs = vies::BULBS_MAX;
                        s.bulbs_given = true;
                    }
                }
                2 => s.show_timer = !s.show_timer,
                3 => s.pattern_level = (s.pattern_level + 1) % 3,
                4 => s.hide_ghost = !s.hide_ghost,
                5 => s.speed = !s.speed,
                6 => s.reduce_motion = !s.reduce_motion,
                7 => s.quick_replay = !s.quick_replay,
                8 => s.left_handed = !s.left_handed,
                15 => {
                    s.no_vibrate = !s.no_vibrate;
                    s.vibre(30);
                }
                _ => s.pair_dots = !s.pair_dots,
            }
            ctx.save.store();
        }
        y += step;
    }
    y += 20.0;
    let half = (V_W - 100.0) / 2.0;
    let mut next = None;
    let lr = Rect::new(40.0, y, half, 100.0);
    if ui::text_button(inp, ctx, lr, &format!("{}{} {}", tr(ctx.lang, T::Language), if ctx.lang == Lang::Fr { " :" } else { ":" }, ctx.lang.name()), u.panel, u.ink) && inp.pos.y > 150.0 {
        ctx.audio.play(Sfx::Click);
        next = Some(Screen::Langs);
    }
    let cr = Rect::new(60.0 + half, y, half, 100.0);
    if ui::text_button(inp, ctx, cr, tr(ctx.lang, T::Credits), u.panel, u.ink) && inp.pos.y > 150.0 {
        ctx.audio.play(Sfx::Click);
        next = Some(Screen::Credits);
    }
    y += 124.0;
    let tr_rect = Rect::new(40.0, y, V_W - 80.0, 100.0);
    if ui::text_button(inp, ctx, tr_rect, tr(ctx.lang, T::Tutorial), u.panel, u.ink) && inp.pos.y > 150.0 {
        ctx.audio.play(Sfx::Click);
        next = Some(Screen::Tuto(Box::new(tuto::Tuto::new(0, ctx))));
    }
    y += 124.0;
    let dr = Rect::new(40.0, y, V_W - 80.0, 100.0);
    if ui::text_button(inp, ctx, dr, tr(ctx.lang, T::DatesToCelebrate), u.panel, u.ink) && inp.pos.y > 150.0 {
        ctx.audio.play(Sfx::Click);
        next = Some(Screen::Dates { edit: None });
    }
    y = avis::reglages(ctx, inp, u, y); // module-retours : le lien « Donner mon avis », sous les boutons
    // Le code de secours : l'envoyer (feuille de partage), ou en coller un.
    y += 150.0;
    draw_text_left(f, tr(ctx.lang, T::Backup), 50.0, y, 34.0, u.ink);
    let h = text_wrap_c(f, tr(ctx.lang, T::BackupDesc), V_W * 0.5, y + 24.0, 22.0, V_W - 100.0, alpha(u.ink, 0.65));
    y += 40.0 + h;
    let sr = Rect::new(40.0, y, half, 100.0);
    if ui::text_button(inp, ctx, sr, tr(ctx.lang, T::BackupSave), u.accent, u.on_accent) && inp.pos.y > 150.0 {
        ctx.audio.play(Sfx::Click);
        let code = regions::backup::to_code(&ctx.save.to_json());
        daily_screen::share(ctx, &code);
    }
    let pr = Rect::new(60.0 + half, y, half, 100.0);
    if ui::text_button(inp, ctx, pr, tr(ctx.lang, T::BackupLoad), u.panel, u.ink) && inp.pos.y > 150.0 {
        ctx.audio.play(Sfx::Click);
        match platform::paste_text(tr(ctx.lang, T::BackupPrompt)) {
            None => ctx.toast = Some((tr(ctx.lang, T::BackupNone).to_string(), 0.0)),
            Some(text) => match regions::backup::from_code(&text).filter(|j| save::SaveData::parse(j).is_some()) {
                Some(json) => *pending = Some(json),
                None => ctx.toast = Some((tr(ctx.lang, T::BackupBad).to_string(), 0.0)),
            },
        }
    }
    y += 140.0;
    // Le défilement s'arrête aux bords de la liste.
    let content = y - *scroll - 180.0;
    let room = view.bottom() - 200.0;
    *scroll = scroll.clamp(-(content - room).max(0.0), 0.0);
    // L'en-tête reste en place, au-dessus de la liste.
    draw_rectangle(view.x, view.y, view.w, 150.0 - view.y, u.bg_top);
    if back_button(ctx, &raw, u) {
        return Some(Screen::Home);
    }
    text_c(f, tr(ctx.lang, T::Settings), V_W * 0.5, 70.0, 56.0, u.ink);
    next
}

/// Confirmer avant de remplacer la progression par celle d'un code de secours.
fn backup_confirm(ctx: &mut Ctx, inp: &Input, view: Rect, u: &univers::Universe, json: &str, pending: &mut Option<String>) -> Option<Screen> {
    let font = ctx.fonts.main.clone();
    let f = &font;
    draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.5));
    let card = Rect::new(70.0, 420.0, V_W - 140.0, 420.0);
    rrect(card.x, card.y, card.w, card.h, 34.0, u.panel);
    text_wrap_c(f, tr(ctx.lang, T::BackupConfirm), V_W * 0.5, card.y + 50.0, 36.0, card.w - 80.0, u.ink);
    let a = Rect::new(card.x + 40.0, card.bottom() - 140.0, (card.w - 100.0) / 2.0, 100.0);
    let b = Rect::new(a.right() + 20.0, a.y, a.w, 100.0);
    if ui::text_button(inp, ctx, a, tr(ctx.lang, T::Replace), u.accent, u.on_accent) {
        ctx.audio.play(Sfx::Unlock);
        if let Some(mut s) = save::SaveData::parse(json) {
            s.upgrade_public();
            ctx.save.garder_avant_remplacement();
            ctx.save = s;
            ctx.save.store();
            ctx.audio.configure(ctx.save.sound, ctx.save.fx_down);
            ctx.lang = Lang::from_code(&ctx.save.lang).unwrap_or(ctx.lang);
            collection::grant(ctx);
            let k = univers::by_id(&ctx.save.universe);
            ctx.universe = if ctx.save.owns(&format!("uni:{}", univers::UNIVERSES[k].id)) { k } else { 0 };
            ctx.toast = Some((tr(ctx.lang, T::BackupDone).to_string(), 0.0));
        }
        *pending = None;
        return Some(Screen::Home);
    }
    if ui::text_button(inp, ctx, b, tr(ctx.lang, T::Cancel), shade(u.panel, 0.92), u.ink) {
        ctx.audio.play(Sfx::Click);
        *pending = None;
    }
    None
}

fn langs(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &univers::Universe) -> Option<Screen> {
    univers::draw_background(u, view, t);
    let f = &ctx.fonts.main;
    if back_button(ctx, inp, u) {
        return Some(Screen::Settings { scroll: 0.0, moved: 0.0, pending: None });
    }
    text_c(f, tr(ctx.lang, T::Language), V_W * 0.5, 70.0, 56.0, u.ink);
    for (k, &l) in Lang::ALL.iter().enumerate() {
        let r = Rect::new(120.0, 200.0 + k as f32 * 130.0, V_W - 240.0, 104.0);
        let sel = l == ctx.lang;
        if ui::text_button(inp, ctx, r, l.name(), if sel { u.accent } else { u.panel }, if sel { u.on_accent } else { u.ink }) {
            ctx.audio.play(Sfx::Click);
            ctx.lang = l;
            ctx.save.lang = l.code().to_string();
            ctx.save.store();
            return Some(Screen::Settings { scroll: 0.0, moved: 0.0, pending: None });
        }
    }
    None
}

/// Le pictogramme d'une date à fêter : 0 gâteau, 1 cœur, 2 étoile, 3 hérisson.
fn draw_date_icon(k: u8, c: Vec2, s: f32, u: &univers::Universe, t: f32) {
    match k {
        0 => {
            rrect(c.x - s * 0.42, c.y - s * 0.05, s * 0.84, s * 0.45, s * 0.08, rgb(240, 170, 190));
            rrect(c.x - s * 0.42, c.y - s * 0.05, s * 0.84, s * 0.12, s * 0.06, rgb(255, 245, 235));
            for j in 0..3 {
                let x = c.x + (j as f32 - 1.0) * s * 0.24;
                draw_rectangle(x - s * 0.03, c.y - s * 0.3, s * 0.06, s * 0.25, rgb(120, 170, 230));
                draw_circle(x, c.y - s * 0.36 - 0.02 * s * (t * 7.0 + j as f32).sin(), s * 0.06, rgb(255, 190, 60));
            }
        }
        1 => {
            let col = rgb(220, 70, 90);
            draw_circle(c.x - s * 0.17, c.y - s * 0.1, s * 0.2, col);
            draw_circle(c.x + s * 0.17, c.y - s * 0.1, s * 0.2, col);
            draw_triangle(vec2(c.x - s * 0.36, c.y - s * 0.03), vec2(c.x + s * 0.36, c.y - s * 0.03), vec2(c.x, c.y + s * 0.38), col);
        }
        2 => icon_star(c, s * 0.42, rgb(255, 196, 40)),
        _ => univers::draw_piece(&univers::UNIVERSES[0], c, s, 1.0, t),
    }
    let _ = u;
}

/// Les dates à fêter (anniversaires, souvenirs) : jour, mois et pictogramme, jamais de nom, gardés sur ce
/// seul appareil. On peut en offrir une par un code cadeau, ou en recevoir une.
fn dates(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &univers::Universe, edit: &mut Option<usize>) -> Option<Screen> {
    univers::draw_background(u, view, t);
    let font = ctx.fonts.main.clone();
    let f = &font;
    if back_button(ctx, inp, u) {
        if edit.is_some() {
            *edit = None;
            return None;
        }
        return Some(Screen::Settings { scroll: 0.0, moved: 0.0, pending: None });
    }
    text_c(f, tr(ctx.lang, T::DatesToCelebrate), V_W * 0.5, 70.0, fit_size(f, tr(ctx.lang, T::DatesToCelebrate), 48.0, 480.0), u.ink);
    // L'éditeur d'une date : le jour et le mois avec leurs flèches, puis le pictogramme.
    if let Some(i) = *edit {
        let Some(d) = ctx.save.dates.get(i).cloned() else {
            *edit = None;
            return None;
        };
        let mut d = d;
        let days_in = [31u8, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        let card = Rect::new(40.0, 200.0, V_W - 80.0, 700.0);
        rrect(card.x, card.y, card.w, card.h, 30.0, alpha(u.panel, 0.94));
        draw_date_icon(d.icon, vec2(V_W * 0.5, card.y + 110.0), 120.0, u, t);
        let mut changed = false;
        for (col, x) in [(0, V_W * 0.5 - 170.0), (1, V_W * 0.5 + 170.0)] {
            let v = if col == 0 { d.day } else { d.month };
            text_c(f, &format!("{v:02}"), x, card.y + 300.0, 90.0, u.ink);
            // ◀ moins un, ▶ plus un, de part et d'autre du nombre.
            for (dir, dx) in [(-1i32, -100.0), (1, 100.0)] {
                let c = vec2(x + dx, card.y + 300.0);
                ui::round_button(inp, c, 34.0, u.panel, |p| icon_arrow(p.into(), 14.0, u.ink, dir < 0));
                if ui::round_button_clicked(inp, c, 34.0) {
                    ctx.audio.play(Sfx::Click);
                    changed = true;
                    if col == 0 {
                        let max = days_in.get((d.month as usize).wrapping_sub(1)).copied().unwrap_or(31);
                        d.day = ((d.day as i32 - 1 + dir).rem_euclid(max as i32) + 1) as u8;
                    } else {
                        d.month = ((d.month as i32 - 1 + dir).rem_euclid(12) + 1) as u8;
                        d.day = d.day.min(days_in[d.month as usize - 1]).max(1);
                    }
                }
            }
        }
        text_c(f, "/", V_W * 0.5, card.y + 300.0, 90.0, alpha(u.ink, 0.5));
        for k in 0..save::DATE_ICONS {
            let c = vec2(V_W * 0.5 + (k as f32 - 1.5) * 130.0, card.y + 540.0);
            let r = Rect::new(c.x - 55.0, c.y - 55.0, 110.0, 110.0);
            rrect(r.x, r.y, r.w, r.h, 24.0, if k == d.icon { mix(u.panel, u.accent, 0.35) } else { shade(u.panel, 0.95) });
            draw_date_icon(k, c, 80.0, u, t);
            if ui::clicked(inp, r) {
                ctx.audio.play(Sfx::Click);
                d.icon = k;
                changed = true;
            }
        }
        let ok = Rect::new(V_W * 0.5 - 150.0, card.bottom() + 30.0, 300.0, 100.0);
        let done = ui::text_button(inp, ctx, ok, "", u.accent, u.on_accent);
        icon_check(ok.center(), 22.0, u.on_accent);
        if done {
            ctx.audio.play(Sfx::Click);
            *edit = None;
        }
        if changed {
            ctx.save.dates[i] = d;
            ctx.save.store();
        }
        return None;
    }
    let h = text_wrap_c(f, tr(ctx.lang, T::DatesDesc), V_W * 0.5, 150.0, 26.0, V_W - 120.0, alpha(u.ink, 0.7));
    let mut y = 170.0 + h;
    let mut remove = None;
    for (i, d) in ctx.save.dates.clone().iter().enumerate() {
        let r = Rect::new(40.0, y, V_W - 80.0, 96.0);
        rrect(r.x, r.y, r.w, r.h, 24.0, alpha(u.panel, 0.92));
        draw_date_icon(d.icon, vec2(r.x + 60.0, r.center().y), 64.0, u, t);
        draw_text_left(f, &format!("{:02}/{:02}", d.day, d.month), r.x + 110.0, r.center().y, 44.0, u.ink);
        // Offrir (le code cadeau par la feuille de partage), puis effacer.
        let gift = Rect::new(r.right() - 330.0, r.y + 16.0, 240.0, 64.0);
        if ui::text_button(inp, ctx, gift, tr(ctx.lang, T::GiftSend), shade(u.panel, 0.92), u.ink) {
            ctx.audio.play(Sfx::Click);
            let code = d.gift_code();
            daily_screen::share(ctx, &code);
        }
        let del = vec2(r.right() - 44.0, r.center().y);
        ui::round_button(inp, del, 26.0, shade(u.panel, 0.9), |p| {
            draw_line(p.x - 9.0, p.y - 9.0, p.x + 9.0, p.y + 9.0, 4.0, u.ink);
            draw_line(p.x - 9.0, p.y + 9.0, p.x + 9.0, p.y - 9.0, 4.0, u.ink);
        });
        if ui::round_button_clicked(inp, del, 26.0) {
            ctx.audio.play(Sfx::Erase);
            remove = Some(i);
        } else if ui::clicked(inp, Rect::new(r.x, r.y, r.w - 350.0, r.h)) {
            ctx.audio.play(Sfx::Click);
            *edit = Some(i);
        }
        y += 110.0;
    }
    if let Some(i) = remove {
        ctx.save.dates.remove(i);
        ctx.save.store();
    }
    // Ajouter (aujourd'hui, à régler), ou coller un code cadeau.
    let half = (V_W - 100.0) / 2.0;
    if ctx.save.dates.len() < 8 {
        let add = Rect::new(40.0, y + 10.0, half, 100.0);
        if ui::text_button(inp, ctx, add, "+", u.accent, u.on_accent) {
            ctx.audio.play(Sfx::Click);
            let (_, m, d) = regions::daily::ymd(platform::today());
            ctx.save.dates.push(save::DateToCelebrate { month: m as u8, day: d as u8, icon: 0 });
            ctx.save.store();
            *edit = Some(ctx.save.dates.len() - 1);
        }
    }
    // Coller un code cadeau (tant qu'il reste de la place).
    let paste = Rect::new(60.0 + half, y + 10.0, half, 100.0);
    if ctx.save.dates.len() < 8 && ui::text_button(inp, ctx, paste, tr(ctx.lang, T::BackupLoad), u.panel, u.ink) {
        ctx.audio.play(Sfx::Click);
        let text = platform::paste_text(tr(ctx.lang, T::GiftPrompt));
        match text.as_deref().map(save::DateToCelebrate::from_gift) {
            None => ctx.toast = Some((tr(ctx.lang, T::BackupNone).to_string(), 0.0)),
            Some(None) => ctx.toast = Some((tr(ctx.lang, T::BackupBad).to_string(), 0.0)),
            Some(Some(d)) => {
                if !ctx.save.dates.iter().any(|x| (x.month, x.day) == (d.month, d.day)) {
                    ctx.save.dates.push(d);
                    ctx.save.store();
                }
                ctx.toast = Some((tr(ctx.lang, T::GiftAdded).to_string(), 0.0));
            }
        }
    }
    None
}

fn credits(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &univers::Universe) -> Option<Screen> {
    univers::draw_background(u, view, t);
    if back_button(ctx, inp, u) {
        return Some(Screen::Settings { scroll: 0.0, moved: 0.0, pending: None });
    }
    if title_logo(ctx, inp, u, 480.0, t) && ctx.save.find_secret("secret:logo", platform::today()) {
        ctx.save.store();
    }
    let f = &ctx.fonts.main;
    text_wrap_c(f, tr(ctx.lang, T::Dedication), V_W * 0.5, 600.0, 40.0, V_W - 120.0, u.accent);
    text_wrap_c(f, tr(ctx.lang, T::CreditsBody), V_W * 0.5, 720.0, 28.0, V_W - 140.0, alpha(u.ink, 0.75));
    text_c(f, &format!("v{}", env!("CARGO_PKG_VERSION")), V_W * 0.5, 1180.0, 24.0, alpha(u.ink, 0.4));
    None
}


/// L'Épreuve d'entrée : ce qu'elle est, et le bouton pour la tenter.
fn trial_card(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &univers::Universe) -> Option<Screen> {
    univers::draw_background(u, view, t);
    let f = &ctx.fonts.main;
    if back_button(ctx, inp, u) {
        return Some(Screen::Home);
    }
    let card = Rect::new(60.0, 260.0, V_W - 120.0, 640.0);
    rrect(card.x, card.y + 10.0, card.w, card.h, 36.0, Color::new(0.0, 0.0, 0.1, 0.16));
    rrect(card.x, card.y, card.w, card.h, 36.0, u.panel);
    icon_leap(vec2(V_W * 0.5, card.y + 110.0), 46.0, u.accent);
    text_c(f, tr(ctx.lang, T::Trial), V_W * 0.5, card.y + 220.0, 54.0, u.ink);
    text_wrap_c(f, tr(ctx.lang, T::TrialDesc), V_W * 0.5, card.y + 280.0, 32.0, card.w - 80.0, alpha(u.ink, 0.8));
    // Ce qui ouvre aussi Expert : les trois premiers chapitres de Difficile.
    let done = (0..save::EXPERT_AFTER).filter(|&i| ctx.save.level_done(Skill::Hard, i)).count();
    let prog = format!("{} · {} / {}", tr(ctx.lang, T::Hard), done, save::EXPERT_AFTER);
    text_c(f, &prog, V_W * 0.5, card.y + 470.0, 28.0, alpha(u.ink, 0.55));
    let go = Rect::new(card.x + 60.0, card.bottom() - 140.0, card.w - 120.0, 104.0);
    if ui::text_button(inp, ctx, go, tr(ctx.lang, T::TrialGo), u.accent, u.on_accent) {
        ctx.audio.play(Sfx::Click);
        return start_trial(ctx);
    }
    None
}

/// La Porte de Lucifer : ce qu'elle est, et le bouton pour la franchir.
fn gate_card(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &univers::Universe) -> Option<Screen> {
    univers::draw_background(u, view, t);
    draw_rectangle(view.x, view.y, view.w, view.h, alpha(lucifer::NIGHT, 0.6));
    let f = &ctx.fonts.main;
    if back_button(ctx, inp, u) {
        return Some(Screen::Home);
    }
    let card = Rect::new(60.0, 240.0, V_W - 120.0, 720.0);
    rrect(card.x, card.y, card.w, card.h, 36.0, rgb(28, 32, 70));
    let ink = rgb(238, 234, 224);
    icon_door(vec2(V_W * 0.5, card.y + 110.0), 46.0, lucifer::FLAME);
    text_c(f, tr(ctx.lang, T::Gate), V_W * 0.5, card.y + 220.0, 54.0, ink);
    text_wrap_c(f, tr(ctx.lang, T::GateDesc), V_W * 0.5, card.y + 280.0, 30.0, card.w - 80.0, alpha(ink, 0.85));
    // Ce qui ouvre aussi Lucifer : les deux premiers chapitres d'Expert.
    let done = (0..save::LUCIFER_AFTER).filter(|&i| ctx.save.level_done(Skill::Expert, i)).count();
    let prog = format!("{} · {} / {}", tr(ctx.lang, T::Expert), done, save::LUCIFER_AFTER);
    text_c(f, &prog, V_W * 0.5, card.y + 520.0, 28.0, alpha(ink, 0.55));
    let go = Rect::new(card.x + 60.0, card.bottom() - 140.0, card.w - 120.0, 100.0);
    if ui::text_button(inp, ctx, go, tr(ctx.lang, T::GateGo), rgb(150, 24, 40), WHITE) {
        ctx.audio.play(Sfx::Click);
        return start_gate(ctx);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La petite grille du logo se joue (le secret du logo) : elle doit avoir une seule solution, la sienne.
    #[test]
    fn logo_unique() {
        let regions: Vec<u8> = LOGO_REGIONS.iter().flatten().map(|&r| r as u8).collect();
        let g = regions::puzzle::Geom::new(4, 1, &regions);
        let sols = regions::exact::solutions(&g, 0, 3);
        assert_eq!(sols.len(), 1);
        let mine = LOGO_SOLUTION.iter().enumerate().fold(0u128, |m, (r, &c)| m | (1u128 << (r * 4 + c)));
        assert_eq!(sols[0], mine);
    }

    /// La description de chaque difficulté tient sur sa ligne dans toutes les langues, presque sans rapetisser.
    #[test]
    fn descriptions_sur_une_ligne() {
        let police = fontdue::Font::from_bytes(include_bytes!("../assets/fonts/LilitaOne-Regular.ttf").as_slice(), Default::default()).unwrap();
        for s in Skill::ALL {
            for lang in Lang::ALL {
                let texte = tr(lang, skill_desc(s));
                let l: f32 = texte.chars().map(|c| police.metrics(c, DESC_TAILLE).advance_width).sum();
                assert!(l * 0.95 <= DESC_LARGEUR, "{s:?} {lang:?} : {l:.0} points pour {DESC_LARGEUR}, « {texte} »");
            }
        }
    }

    /// Le jeu publié s'ouvre peu à peu ; l'APK d'essai ouvre tout, sauf Lucifer.
    #[test]
    fn ce_qui_est_ouvert() {
        let s = SaveData::default();
        assert!(niveau_ouvert(&s, Skill::Easy, 2) && ouverte(&s, Skill::Hard));
        for (skill, i) in [(Skill::Easy, 3), (Skill::Hard, 49), (Skill::Expert, 0)] {
            assert_eq!(niveau_ouvert(&s, skill, i), boites::TOUT_OUVERT, "{skill:?} {i}");
        }
        assert_eq!(ouverte(&s, Skill::Expert), boites::TOUT_OUVERT);
        assert!(!ouverte(&s, Skill::Lucifer) && !niveau_ouvert(&s, Skill::Lucifer, 0));
    }

    /// La leçon : pour une partie neuve, jamais pour qui a déjà joué (l'APK d'essai ne la marquait pas faite).
    #[test]
    fn la_lecon_du_debut() {
        let mut s = SaveData::default();
        assert!(lecon_a_faire(&s));
        s.version_won(Skill::Easy, 0, 0, 1, 90, true);
        assert!(!lecon_a_faire(&s));
        let mut s = SaveData::default();
        s.mark_tip("tuto_done");
        assert!(!lecon_a_faire(&s));
    }
}
