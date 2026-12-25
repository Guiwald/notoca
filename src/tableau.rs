//! L'écran d'un tableau, et son image en petit dans la liste des niveaux. Un tableau couvre dix niveaux ; les scènes
//! elles-mêmes, leurs objets et leurs quatre états sont dans `tableaux/`. Une scène pas encore dessinée ne bloque rien :
//! une image « Tableau à venir » tient sa place, et chaque niveau y gagne une étoile ([`Motif`]).
//!
//! Tous pendent dans un cadre doré, comme au musée. Tant que le joueur n'est pas arrivé à ses niveaux, un tableau est
//! derrière son rideau ([`Rideau`], `rideau.rs`), et ni sa scène ni son nom n'apparaissent nulle part.

use std::cell::{Cell, RefCell};

use macroquad::prelude::*;

use crate::anim::part;
use crate::boites;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::objets::OBJETS;
use crate::plume::*;
use crate::rideau::{self, Tissu};
use crate::save::{Rideau, SaveData};
use crate::sfx::Sfx;
use crate::tableaux::{self, noms, Etat, Scene, TABLEAUX};
use crate::ui::{self, Input};
use crate::univers::{self, Universe};
use crate::Ctx;
use regions::campaign::Skill;

/// Les niveaux d'un tableau, et d'une page de la liste.
pub const DIX: usize = 10;

/// Le cadre de la scène, à l'échelle 1.
const CADRE: Rect = Rect { x: 36.0, y: 190.0, w: tableaux::L, h: tableaux::H };

/// Sous la scène : la légende, ou l'objet touché.
const FICHE: Rect = Rect { x: 36.0, y: 1032.0, w: 648.0, h: 188.0 };

/// L'échelle de l'image dans la liste, et son coin.
const PETIT: f32 = 0.54;
const PETIT_COIN: Vec2 = Vec2 { x: (V_W - tableaux::L * PETIT) * 0.5, y: 232.0 };

/// La scène de la dizaine `d` d'une campagne, si elle est dessinée.
fn scene(skill: Skill, d: usize) -> Option<&'static Scene> {
    TABLEAUX.get(skill.index() * 5 + d).copied().flatten()
}

/// « Niveaux 11 à 20 » : tout ce qu'on dit d'un tableau pas encore dévoilé.
fn niveaux(lang: Lang, d: usize) -> String {
    fill(tr(lang, T::NiveauxDeA), &[&(d * DIX + 1).to_string(), &((d + 1) * DIX).to_string()])
}

/// Le titre d'un tableau : son nom, une fois dévoilé ; sinon ses niveaux.
fn titre(lang: Lang, save: &SaveData, skill: Skill, d: usize) -> String {
    match scene(skill, d).filter(|_| save.rideau(skill, d) == Rideau::Leve) {
        Some(s) => noms::dans(lang, s.nom, false).0.to_string(),
        None => niveaux(lang, d),
    }
}

/// Sous l'image, dans la liste : le bouton du tableau, ou l'étiquette du rideau.
fn mot(lang: Lang, save: &SaveData, skill: Skill, d: usize) -> String {
    match save.rideau(skill, d) {
        Rideau::Baisse => fill(tr(lang, T::RideauAu), &[&(d * DIX + 1).to_string()]),
        Rideau::ALever => tr(lang, T::RideauLever).to_string(),
        Rideau::Leve => {
            let boites: u32 = (0..DIX).map(|k| save.level_stars(skill, d * DIX + k).min(3) as u32).sum();
            format!("{} · {} / 30", tr(lang, T::Tableau), boites)
        }
    }
}

fn etat(ctx: &Ctx, skill: Skill, d: usize, t: f32) -> Etat {
    let boites = std::array::from_fn(|k| ctx.save.level_stars(skill, d * DIX + k).min(3));
    Etat { premier: d * DIX, ..Etat::new(boites, t, ctx.save.reduce_motion) }
}

// ---------------------------------------------------------------------------------------------------
// Ce que montre un niveau : son objet, ou une étoile si son tableau n'est pas encore dessiné
// ---------------------------------------------------------------------------------------------------

/// Un dessin dans son propre repère : l'origine est le milieu du pied, les hauteurs sont négatives.
pub struct Motif {
    pub l: f32,
    pub h: f32,
    pub dessin: fn(&Plume, Option<f32>),
    pub encre: Color,
    pub nom: String,
    /// « Les moufles arrivent », et non « arrive » : dans la langue du jeu.
    pub pluriel: bool,
}

pub fn motif(ctx: &Ctx, skill: Skill, i: usize) -> Motif {
    let (d, k) = (i / DIX, i % DIX);
    match scene(skill, d) {
        Some(s) => {
            let o = &s.objets[k];
            // Les objets du premier tableau ont déjà leur nom dans les six langues.
            let (nom, pluriel) = if skill == Skill::Easy && d == 0 { (tr(ctx.lang, OBJETS[k].nom), false) } else { noms::dans(ctx.lang, o.nom, o.pluriel) };
            Motif { l: o.l, h: o.h, dessin: o.dessin, encre: hex(s.encre), nom: nom.to_string(), pluriel }
        }
        None => Motif { l: 176.0, h: 172.0, dessin: etoile, encre: hex(0x7B5114), nom: tr(ctx.lang, T::ObjEtoile).to_string(), pluriel: false },
    }
}

/// L'étoile qui attend un tableau : ronde, souriante, elle se balance quand elle est dorée.
fn etoile(p: &Plume, vie: Option<f32>) {
    let onde = |periode: f32| vie.map_or(0.0, |t| (t * std::f32::consts::TAU / periode).sin());
    let p = p.plie(vec2(0.0, -4.0), 0.07 * onde(2.6), 1.0 + 0.02 * onde(1.3), 1.0 - 0.02 * onde(1.3));
    let branche = |r: f32, k: usize| {
        let a = k as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
        (a.cos() * r, -84.0 + a.sin() * r)
    };
    let tour = |g: f32| -> Vec<(f32, f32)> {
        // Deux points par pointe, pour l'arrondir.
        (0..5)
            .flat_map(|j| {
                let (a, b) = (branche(88.0 * g, 2 * j), branche(50.0 * g, 2 * j + 1));
                let cote = (-(a.1 + 84.0) * 0.1, a.0 * 0.1);
                [(a.0 - cote.0, a.1 - cote.1), (a.0 + cote.0, a.1 + cote.1), b]
            })
            .collect()
    };
    p.forme(&lisse(&tour(1.0)), hex(0xFFE88F), hex(0xF6B73C));
    p.plein(&ellipse(-22.0, -112.0, 12.0, 6.0, -0.7, 14), hex(0xFFF8D8), hex(0xFFF8D8));
    for s in [-1.0, 1.0] {
        p.plein(&ellipse(s * 19.0, -84.0, 5.0, 7.5, 0.0, 14), hex(0x7B5114), hex(0x7B5114));
        p.plein(&ellipse(s * 34.0, -68.0, 9.0, 5.5, 0.0, 14), hex(0xF79A7A), hex(0xF79A7A));
    }
    p.crayon(&courbe(&[(-12.0, -68.0), (0.0, -59.0), (12.0, -68.0)]), 4.0);
}

/// Les éclats d'un objet doré, chacun à son tour, autour d'un dessin de `l` × `h` posé sur `pied`.
pub fn eclats(pied: Vec2, l: f32, h: f32, t: f32, calme: bool) {
    for (k, (x, y, r)) in [(-0.46, 0.72, 13.0), (0.5, 0.9, 15.0), (0.44, 0.34, 11.0), (-0.3, 1.02, 10.0), (0.06, 0.55, 12.0)].into_iter().enumerate() {
        let u = (t * 0.42 + k as f32 * 0.2).fract();
        let e = match (calme, k) {
            (true, 0..=2) => 0.8,
            (false, _) if u < 0.4167 => (u * std::f32::consts::PI * 2.4).sin(),
            _ => 0.0,
        };
        if e > 0.05 {
            let c = pied + vec2(x * l, -y * h);
            eclat(c, (r + 3.0) * e, alpha(hex(0xF2A93B), 0.55));
            eclat(c, r * e, hex(0xFFF3B0));
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// L'image encadrée, grande ou petite
// ---------------------------------------------------------------------------------------------------

/// Ce que le cadre doré entoure, à l'échelle `g` : l'image de coin `c`, ou son rideau.
fn accroche(c: Vec2, g: f32, dedans: impl FnOnce()) {
    let (l, h) = (tableaux::L * g, tableaux::H * g);
    rideau::fond(c, l, h, g);
    dedans();
    rideau::dorure(c, l, h, g);
}

fn scene_seule(ctx: &Ctx, skill: Skill, d: usize, c: Vec2, g: f32, e: &Etat, view: Rect) {
    match scene(skill, d) {
        Some(s) => s.dessine(&ctx.fonts.main, c, g, e, view),
        None => a_venir(ctx, c, g, e),
    }
}

/// Un tableau pas encore dessiné : un ciel doux, l'étoile qui l'attend, et quelques éclats.
fn a_venir(ctx: &Ctx, c: Vec2, g: f32, e: &Etat) {
    let f = &ctx.fonts.main;
    let (l, h) = (tableaux::L * g, tableaux::H * g);
    let t = e.heure();
    terrain(&[c, c + vec2(l, 0.0)], c.y + h * 0.55, hex(0xCFC4F0), hex(0xF3DDEB));
    terrain(&[c + vec2(0.0, h * 0.55), c + vec2(l, h * 0.55)], c.y + h, hex(0xF3DDEB), hex(0xFFF1D2));
    for k in 0..16u32 {
        let p = c + vec2(0.06 * l + ((k * 197 + 31) % 100) as f32 * 0.0088 * l, 0.05 * h + ((k * 61 + 17) % 100) as f32 * 0.009 * h);
        let s = 0.6 + 0.4 * (t * 1.3 + k as f32 * 1.7).sin();
        eclat(p, (7.0 + (k % 3) as f32 * 3.0) * s * g, alpha(WHITE, 0.85));
    }
    let pied = c + vec2(l * 0.5, h * 0.52);
    let p = |mode: Mode| Plume::new(pied, 1.35 * g, mode).a_l_encre(hex(0x7B5114));
    let vie = (!e.calme).then_some(e.t);
    etoile(&p(Mode::Contour { ep: 14.0, col: alpha(WHITE, 0.9), tirets: false }), vie);
    etoile(&p(Mode::Peint(1.0)), vie);
    let encre = hex(0x5A4790);
    let mot = tr(ctx.lang, T::TableauVenir);
    text_c(f, mot, c.x + l * 0.5, c.y + h * 0.62, fit_size(f, mot, 54.0 * g, l * 0.86), encre);
    let mot = tr(ctx.lang, T::TableauVenirSous);
    text_wrap_c(f, mot, c.x + l * 0.5, c.y + h * 0.68, 31.0 * g, l * 0.8, alpha(encre, 0.8));
}

// ---------------------------------------------------------------------------------------------------
// La petite image, gardée : dessinée une fois, puis recopiée tant que rien n'y change
// ---------------------------------------------------------------------------------------------------

/// Ce qui change la petite image.
#[derive(Clone, PartialEq)]
struct Cle {
    skill: Skill,
    d: usize,
    boites: [u8; 10],
    lang: Lang,
    /// Sa taille en pixels de l'écran.
    px: (u32, u32),
}

struct Gardee {
    /// La texture, deux fois plus grande que l'image : quatre points pour un, qui se fondent à la recopie (c'est le
    /// lissage des bords, que les textures n'ont pas d'elles-mêmes dans un navigateur). Et sa recopie sans mélange : là
    /// où la scène a peint en transparence, la texture n'est pas tout à fait opaque.
    /// Rien si le téléphone refuse cette recopie : l'image se dessine alors à chaque fois, comme les autres.
    rendu: Option<(RenderTarget, Material)>,
    cle: Cle,
    /// Combien de fois la redessiner encore. Deux fois après un changement : à la première, une lettre nouvelle peut
    /// déplacer les autres dans l'atlas de la police.
    reste: u8,
}

thread_local! {
    static GARDEE: RefCell<Option<Gardee>> = const { RefCell::new(None) };
}

/// Au-delà, l'appli revient sans doute de l'arrière-plan : on ne se fie plus à la texture.
const LONGUE_IMAGE: f32 = 0.5;

const COPIE_SOMMET: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    uv = texcoord;
}";
const COPIE_POINT: &str = "#version 100
varying highp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0);
}";

/// Le tableau encadré de la liste. Il pose : seul le grand s'anime.
fn petite_image(ctx: &Ctx, skill: Skill, d: usize, e: &Etat, view: Rect) {
    let k = screen_width() * screen_dpi_scale() / view.w;
    let px = |v: f32| (v * k).round();
    let (l, h) = (px(tableaux::L * PETIT), px(tableaux::H * PETIT));
    let cle = Cle { skill, d, boites: e.boites, lang: ctx.lang, px: (l as u32, h as u32) };
    GARDEE.with_borrow_mut(|g| {
        if g.as_ref().map_or(true, |g| g.cle.px != cle.px) {
            let source = ShaderSource::Glsl { vertex: COPIE_SOMMET, fragment: COPIE_POINT };
            let rendu = load_material(source, MaterialParams::default()).ok().map(|copie| {
                let cible = render_target(2 * cle.px.0, 2 * cle.px.1);
                cible.texture.set_filter(FilterMode::Linear);
                (cible, copie)
            });
            *g = Some(Gardee { rendu, cle: cle.clone(), reste: 2 });
        }
        let Some(Gardee { rendu: Some((cible, copie)), cle: vue, reste }) = g else {
            return scene_seule(ctx, skill, d, PETIT_COIN, PETIT, e, view);
        };
        if *vue != cle || get_frame_time() > LONGUE_IMAGE {
            *vue = cle;
            *reste = 2;
        }
        if *reste > 0 {
            *reste -= 1;
            push_camera_state();
            // La caméra garde les proportions de l'écran et déborde de la texture : les textes se mesurent sur
            // l'écran, et s'étireraient dans un autre cadre.
            let large = (2.0 * l).max(2.0 * h * view.w / view.h).round();
            let haut = (large * view.h / view.w).round();
            let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, large / (2.0 * k), haut / (2.0 * k)));
            cam.zoom.y = -cam.zoom.y;
            cam.viewport = Some((0, 0, large as i32, haut as i32));
            cam.render_target = Some(cible.clone());
            set_camera(&cam);
            clear_background(WHITE);
            // (Cette vue ne sert qu'à découper : un peu plus que la texture entière.)
            scene_seule(ctx, skill, d, Vec2::ZERO, PETIT, e, Rect::new(0.0, 0.0, view.w * 0.49, view.h * 0.49));
            pop_camera_state();
            unsafe { get_internal_gl().quad_gl.viewport(None) };
        }
        // Calée sur les pixels de l'écran, pour ne rien brouiller.
        let c = PETIT_COIN - view.point();
        let c = vec2(px(c.x), px(c.y)) / k + view.point();
        gl_use_material(copie);
        draw_texture_ex(&cible.texture, c.x, c.y, WHITE, DrawTextureParams { dest_size: Some(vec2(l, h) / k), ..Default::default() });
        gl_use_default_material();
    });
    tableaux::coins(PETIT_COIN, PETIT);
}

thread_local! {
    /// Le petit rideau touché en dernier dans la liste : son tableau, et l'heure.
    static FROLE: Cell<(usize, f64)> = const { Cell::new((usize::MAX, 0.0)) };
}

/// En haut d'une page de la liste : le nom du tableau, ses boîtes et son image, ou son rideau. Vrai si on la touche et
/// qu'il y a quelque chose à voir.
pub fn vignette(ctx: &Ctx, inp: &Input, u: &Universe, view: Rect, skill: Skill, d: usize) -> bool {
    let f = &ctx.fonts.main;
    let nom = titre(ctx.lang, &ctx.save, skill, d);
    text_c(f, &nom, V_W * 0.5, PETIT_COIN.y - 40.0, fit_size(f, &nom, 40.0, V_W - 120.0), u.ink);
    let r = Rect::new(PETIT_COIN.x, PETIT_COIN.y, tableaux::L * PETIT, tableaux::H * PETIT);
    let b = Rect::new(V_W * 0.5 - 170.0, r.bottom() + 31.0, 340.0, 56.0);
    let sur = ui::pressed_on(inp, r) || ui::pressed_on(inp, b);
    let etat_rideau = ctx.save.rideau(skill, d);
    if etat_rideau == Rideau::Leve {
        let e = Etat { calme: true, ..etat(ctx, skill, d, 0.0) };
        accroche(PETIT_COIN, PETIT, || petite_image(ctx, skill, d, &e, view));
    } else {
        // (Rien de la scène n'est dessiné dessous.)
        let ici = skill.index() * 5 + d;
        if inp.pressed && sur {
            FROLE.set((ici, get_time()));
        }
        let (lequel, quand) = FROLE.get();
        let touche = Some((get_time() - quand) as f32).filter(|_| lequel == ici && !ctx.save.reduce_motion);
        accroche(PETIT_COIN, PETIT, || rideau::dessine(PETIT_COIN, r.w, r.h, PETIT, Tissu { touche, ..Default::default() }));
        if etat_rideau == Rideau::Baisse {
            let e = Rect::new(b.x, b.y - 3.0 + touche.map_or(0.0, rideau::sursaut), b.w, 54.0);
            rideau::etiquette(f, e, &mot(ctx.lang, &ctx.save, skill, d), 28.0);
            return false;
        }
    }
    // Dessous, son bouton : le compte de ses boîtes, ou le rideau à lever.
    let fort = etat_rideau == Rideau::ALever;
    button_face(b, if fort { u.accent } else { u.panel }, sur, 26.0);
    let dy = button_content_dy(sur);
    let mot = mot(ctx.lang, &ctx.save, skill, d);
    text_c(f, &mot, b.center().x, b.center().y - 4.0 + dy, fit_size(f, &mot, 31.0, b.w - 36.0), if fort { u.on_accent } else { u.ink });
    ui::clicked(inp, r) || ui::clicked(inp, b)
}

/// Où commence la première rangée de niveaux sous la vignette.
pub const SOUS_VIGNETTE: f32 = PETIT_COIN.y + tableaux::H * PETIT + 108.0;

// ---------------------------------------------------------------------------------------------------
// L'écran du tableau
// ---------------------------------------------------------------------------------------------------

pub struct Tableau {
    pub skill: Skill,
    /// Sa dizaine dans la campagne : 0 pour les niveaux 1 à 10.
    pub d: usize,
    etat: Etat,
    /// L'objet touché, de 0 à 9.
    choisi: Option<usize>,
    /// Après une ouverture : l'objet qui vient de changer, pas encore changé à l'écran.
    arrive: Option<usize>,
    /// Le rideau, tant qu'il n'a pas fini de s'ouvrir.
    voile: Option<Voile>,
    /// Le niveau qu'on venait ouvrir : le rideau d'abord, puis sa carte.
    puis: Option<usize>,
    /// Depuis quand le nom du tableau est à l'écran (s).
    nomme: f32,
}

/// Le rideau de l'écran du tableau.
struct Voile {
    t: f32,
    /// L'heure du dernier toucher, et celle où il a commencé à s'ouvrir.
    touche: Option<f32>,
    ouvre: Option<f32>,
}

pub enum Action {
    None,
    Retour,
    Niveau(usize),
}

/// L'instant où l'objet qui vient d'être gagné change sous les yeux.
const ARRIVE_A: f32 = 0.55;

impl Tableau {
    /// Le tableau du niveau `i`, dont le rideau reste à lever avant d'y entrer.
    pub fn avant(ctx: &Ctx, skill: Skill, i: usize) -> Tableau {
        Tableau { puis: Some(i), ..Tableau::new(ctx, skill, i / DIX, None) }
    }

    /// `arrive` : le niveau dont l'objet vient de changer, et ses boîtes d'avant.
    pub fn new(ctx: &Ctx, skill: Skill, d: usize, arrive: Option<(usize, u8)>) -> Tableau {
        let mut etat = etat(ctx, skill, d, 0.0);
        let arrive = arrive.filter(|a| a.0 / DIX == d).map(|(i, avant)| {
            etat.boites[i % DIX] = avant.min(etat.boites[i % DIX]);
            etat.avant[i % DIX] = etat.boites[i % DIX];
            i % DIX
        });
        let voile = (ctx.save.rideau(skill, d) != Rideau::Leve).then_some(Voile { t: 0.0, touche: None, ouvre: None });
        Tableau { skill, d, etat, choisi: None, arrive, voile, puis: None, nomme: 1.0 }
    }

    pub fn ecran(&mut self, ctx: &mut Ctx, inp: &Input, view: Rect, u: &Universe) -> Action {
        let dt = get_frame_time().clamp(0.0, 0.1);
        self.etat.calme = ctx.save.reduce_motion;
        if self.voile.is_some() {
            return self.ecran_voile(ctx, inp, view, u, dt);
        }
        self.nomme += dt;
        self.etat.avance(dt);
        // (Un toucher n'attend pas.)
        if let Some(k) = self.arrive.filter(|_| self.etat.t >= ARRIVE_A || inp.pressed) {
            let n = ctx.save.level_stars(self.skill, self.d * DIX + k).min(3);
            self.etat.gagne(k, n);
            ctx.audio.play(if n >= 3 { Sfx::Unlock } else { Sfx::Star });
            ctx.save.vibre(if n >= 3 { 30 } else { 18 });
            self.choisi = Some(k);
            self.arrive = None;
        }
        univers::draw_background(u, view, self.etat.heure());
        let mut action = Action::None;
        if crate::back_button(ctx, inp, u) {
            action = Action::Retour;
        }
        if ui::clicked(inp, CADRE) {
            // Le plus en avant d'abord : c'est lui qu'on touche.
            let q = inp.pos - vec2(CADRE.x, CADRE.y);
            let touche = scene(self.skill, self.d).and_then(|s| s.ordre.iter().rev().copied().find(|&k| s.zone(k).contains(q)));
            if touche.is_some() {
                ctx.audio.play(Sfx::Click);
            }
            self.choisi = touche;
        }
        if let Some(k) = self.choisi.filter(|k| crate::niveau_ouvert(&ctx.save, self.skill, self.d * DIX + k)) {
            if ui::clicked(inp, bouton_niveau()) {
                ctx.audio.play(Sfx::Click);
                action = Action::Niveau(self.d * DIX + k);
            }
        }
        self.dessine(ctx, inp, u, view);
        action
    }

    /// Le tableau derrière son rideau : le joueur le lève en le touchant. Un toucher pendant l'ouverture la termine.
    fn ecran_voile(&mut self, ctx: &mut Ctx, inp: &Input, view: Rect, u: &Universe, dt: f32) -> Action {
        let calme = ctx.save.reduce_motion;
        univers::draw_background(u, view, self.etat.heure());
        let mut action = Action::None;
        if crate::back_button(ctx, inp, u) {
            action = Action::Retour;
        }
        let Some(v) = &mut self.voile else { return action };
        v.t += dt;
        // (Un tableau encore caché ne s'ouvre que par l'un de ses niveaux, dans l'APK d'essai.)
        let a_lever = self.puis.is_some() || v.ouvre.is_some() || ctx.save.rideau(self.skill, self.d) == Rideau::ALever;
        if inp.pressed && CADRE.contains(inp.pos) && v.ouvre.is_none() && !calme {
            v.touche = Some(v.t);
        }
        if ui::clicked(inp, CADRE) || ui::clicked(inp, FICHE) {
            match v.ouvre {
                Some(_) => v.ouvre = Some(f32::MIN),
                None if a_lever => {
                    v.ouvre = Some(v.t);
                    ctx.audio.play(Sfx::Rideau);
                    ctx.save.vibre(18);
                    ctx.save.leve_rideau(self.skill, self.d);
                    ctx.save.store();
                }
                None => {}
            }
        }
        let k = v.ouvre.map_or(0.0, |t0| part(v.t, t0, if calme { rideau::FONDU } else { rideau::OUVRE }));
        let (t, touche) = (v.t, v.touche.map(|t0| v.t - t0));
        if k >= 1.0 {
            // Ouvert : son nom apparaît, et la carte du niveau attend dessous.
            self.voile = None;
            self.nomme = 0.0;
            self.choisi = self.puis.map(|i| i % DIX);
            self.dessine(ctx, inp, u, view);
            return action;
        }
        let f = &ctx.fonts.main;
        let nom = niveaux(ctx.lang, self.d);
        text_c(f, &nom, V_W * 0.5, 66.0, fit_size(f, &nom, 56.0, 440.0), u.ink);
        text_c(f, tr(ctx.lang, crate::skill_name(self.skill)), V_W * 0.5, 132.0, 30.0, alpha(u.ink, 0.75));
        let c = CADRE.point();
        accroche(c, 1.0, || {
            // La scène n'est dessinée qu'une fois le rideau en mouvement.
            if k > 0.0 && (!calme || k >= 0.5) {
                scene_seule(ctx, self.skill, self.d, c, 1.0, &self.etat, view);
                tableaux::coins(c, 1.0);
            }
            if !calme || k < 0.5 {
                let tissu = Tissu { ouvert: if calme { 0.0 } else { k }, touche, t: if calme || !a_lever { 0.0 } else { t } };
                rideau::dessine(c, CADRE.w, CADRE.h, 1.0, tissu);
            }
            if calme && k > 0.0 {
                rideau::voile(c, CADRE.w, CADRE.h, 1.0, k);
            }
        });
        let mot = if a_lever { tr(ctx.lang, T::CurtainHint).to_string() } else { mot(ctx.lang, &ctx.save, self.skill, self.d) };
        // L'étiquette s'en va par le bas, d'un geste.
        let y = FICHE.y + 34.0;
        let part_en_bas = part(k, 0.0, 0.3).powi(2) * (view.bottom() + 10.0 - y);
        if k < 0.3 {
            rideau::etiquette(f, Rect::new(74.0, y + part_en_bas, V_W - 148.0, 88.0), &mot, 34.0);
        }
        action
    }

    fn dessine(&self, ctx: &Ctx, inp: &Input, u: &Universe, view: Rect) {
        let f = &ctx.fonts.main;
        let nom = titre(ctx.lang, &ctx.save, self.skill, self.d);
        text_c(f, &nom, V_W * 0.5, 66.0, fit_size(f, &nom, 56.0, 440.0), alpha(u.ink, part(self.nomme, 0.0, 0.5)));
        let compte = fill(
            tr(ctx.lang, T::TableauCompte),
            &[tr(ctx.lang, crate::skill_name(self.skill)), &(self.d * DIX + 1).to_string(), &((self.d + 1) * DIX).to_string(), &self.etat.total().to_string()],
        );
        text_c(f, &compte, V_W * 0.5, 132.0, fit_size(f, &compte, 30.0, V_W - 80.0), alpha(u.ink, 0.75));
        let c = CADRE.point();
        accroche(c, 1.0, || {
            scene_seule(ctx, self.skill, self.d, c, 1.0, &self.etat, view);
            tableaux::coins(c, 1.0);
        });
        match self.choisi {
            Some(k) => self.fiche(ctx, inp, u, k),
            None => legende(ctx, u),
        }
    }

    /// L'objet touché : son nom, ses boîtes, et le chemin vers son niveau.
    fn fiche(&self, ctx: &Ctx, inp: &Input, u: &Universe, k: usize) {
        let f = &ctx.fonts.main;
        let i = self.d * DIX + k;
        let n = ctx.save.level_stars(self.skill, i);
        let r = FICHE;
        rrect(r.x, r.y + 6.0, r.w, r.h, 30.0, Color::new(0.0, 0.0, 0.1, 0.14));
        rrect(r.x, r.y, r.w, r.h, 30.0, u.panel);
        let nom = if n == 0 { tr(ctx.lang, T::ObjAttend).to_string() } else { motif(ctx, self.skill, i).nom };
        text_c(f, &nom, V_W * 0.5, r.y + 46.0, fit_size(f, &nom, 38.0, r.w - 60.0), u.ink);
        for b in 1..=3u8 {
            boites::icone(b, vec2(r.x + 78.0 + (b - 1) as f32 * 84.0, r.y + 160.0), 60.0, b <= n, u.panel, u.ink);
        }
        let (b, mot) = (bouton_niveau(), fill(tr(ctx.lang, T::LevelN), &[&(i + 1).to_string()]));
        if crate::niveau_ouvert(&ctx.save, self.skill, i) {
            ui::text_button(inp, ctx, b, &mot, u.accent, u.on_accent);
        } else {
            // Fermé, comme dans la liste : un cadenas, et rien à toucher.
            button_face(b, shade(u.panel, 0.85), false, 26.0);
            let y = b.center().y + button_content_dy(false);
            icon_lock(vec2(b.x + 46.0, y - 4.0), 40.0, alpha(u.ink, 0.5), 5.0);
            text_c(f, &mot, b.center().x + 22.0, y - 4.0, fit_size(f, &mot, 33.0, b.w - 100.0), alpha(u.ink, 0.5));
        }
    }
}

fn bouton_niveau() -> Rect {
    Rect::new(372.0, FICHE.y + 84.0, 284.0, 84.0)
}

/// Sous la scène : ce que fait chaque boîte.
fn legende(ctx: &Ctx, u: &Universe) {
    let f = &ctx.fonts.main;
    let r = FICHE;
    rrect(r.x, r.y + 6.0, r.w, r.h, 30.0, Color::new(0.0, 0.0, 0.1, 0.14));
    rrect(r.x, r.y, r.w, r.h, 30.0, u.panel);
    for (k, cle) in [T::TableauMenthe, T::TableauLilas, T::TableauDoree].into_iter().enumerate() {
        let y = r.y + 36.0 + k as f32 * 58.0;
        boites::icone(k as u8 + 1, vec2(r.x + 92.0, y + 22.0), 46.0, true, u.panel, u.ink);
        let txt = tr(ctx.lang, cle);
        draw_text_left(f, txt, r.x + 152.0, y, fit_size(f, txt, 31.0, r.w - 190.0), u.ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tant que son rideau est baissé, rien de ce que la liste écrit ne nomme un tableau ni l'un de ses objets.
    #[test]
    fn un_tableau_cache_ne_dit_pas_son_nom() {
        let mut s = SaveData::default();
        for skill in [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert] {
            for d in 0..5 {
                let sc = scene(skill, d).expect("les vingt tableaux sont dessinés");
                for lang in Lang::ALL {
                    let textes = [titre(lang, &s, skill, d), mot(lang, &s, skill, d)];
                    assert_eq!(textes[0], niveaux(lang, d));
                    let secrets = std::iter::once(noms::dans(lang, sc.nom, false).0).chain(sc.objets.iter().map(|o| noms::dans(lang, o.nom, o.pluriel).0));
                    for secret in secrets {
                        assert!(textes.iter().all(|t| !t.to_lowercase().contains(&secret.to_lowercase())), "{lang:?} {textes:?} : {secret}");
                    }
                }
                s.leve_rideau(skill, d);
                assert_eq!(titre(Lang::Fr, &s, skill, d), noms::dans(Lang::Fr, sc.nom, false).0);
            }
        }
    }
}
