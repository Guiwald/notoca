//! L'écran d'un tableau, et son image en petit dans la liste des niveaux. Un tableau couvre dix niveaux ; les scènes
//! elles-mêmes, leurs objets et leurs quatre états sont dans `tableaux/`. Une scène pas encore dessinée ne bloque rien :
//! une image « Tableau à venir » tient sa place, et chaque niveau y gagne une étoile ([`Motif`]).

use macroquad::prelude::*;

use crate::boites;
use crate::gfx::*;
use crate::i18n::{fill, tr, T};
use crate::objets::OBJETS;
use crate::plume::*;
use crate::sfx::Sfx;
use crate::tableaux::{self, Etat, Scene, TABLEAUX};
use crate::ui::{self, Input};
use crate::univers::{self, Universe};
use crate::Ctx;
use regions::campaign::Skill;

/// Les niveaux d'un tableau, et d'une page de la liste.
pub const DIX: usize = 10;

/// Le cadre de la scène, à l'échelle 1.
const CADRE: Rect = Rect { x: 36.0, y: 190.0, w: tableaux::L, h: tableaux::H };

/// Sous la scène : la légende, ou l'objet touché.
const FICHE: Rect = Rect { x: 36.0, y: 1020.0, w: 648.0, h: 188.0 };

/// L'échelle de l'image dans la liste, et son coin.
const PETIT: f32 = 0.54;
const PETIT_COIN: Vec2 = Vec2 { x: (V_W - tableaux::L * PETIT) * 0.5, y: 232.0 };

/// La scène de la dizaine `d` d'une campagne, si elle est dessinée.
fn scene(skill: Skill, d: usize) -> Option<&'static Scene> {
    TABLEAUX.get(skill.index() * 5 + d).copied().flatten()
}

/// Le titre d'un tableau : son nom (en français pour l'instant dans toutes les langues), ou ses niveaux.
fn titre(ctx: &Ctx, skill: Skill, d: usize) -> String {
    scene(skill, d).map_or_else(|| fill(tr(ctx.lang, T::NiveauxDeA), &[&(d * DIX + 1).to_string(), &((d + 1) * DIX).to_string()]), |s| s.nom.to_string())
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
    /// « Les moufles arrivent », et non « arrive ».
    pub pluriel: bool,
}

pub fn motif(ctx: &Ctx, skill: Skill, i: usize) -> Motif {
    let (d, k) = (i / DIX, i % DIX);
    match scene(skill, d) {
        Some(s) => {
            let o = &s.objets[k];
            // Les objets du premier tableau ont déjà leur nom dans les six langues.
            let nom = if skill == Skill::Easy && d == 0 { tr(ctx.lang, OBJETS[k].nom).to_string() } else { o.nom.to_string() };
            Motif { l: o.l, h: o.h, dessin: o.dessin, encre: hex(s.encre), nom, pluriel: o.pluriel }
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

/// Le tableau et son cadre blanc, dont le coin est en `c`, à l'échelle `g`.
fn image(ctx: &Ctx, skill: Skill, d: usize, c: Vec2, g: f32, e: &Etat, view: Rect) {
    let f = &ctx.fonts.main;
    tableaux::cadre(c, g);
    match scene(skill, d) {
        Some(s) => s.dessine(f, c, g, e, view),
        None => a_venir(ctx, c, g, e),
    }
    tableaux::coins(c, g);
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

/// En haut d'une page de la liste : le nom du tableau, ses boîtes et son image. Vrai si on la touche.
pub fn vignette(ctx: &Ctx, inp: &Input, u: &Universe, view: Rect, skill: Skill, d: usize, t: f32) -> bool {
    let f = &ctx.fonts.main;
    let e = etat(ctx, skill, d, t);
    let nom = titre(ctx, skill, d);
    text_c(f, &nom, V_W * 0.5, PETIT_COIN.y - 36.0, fit_size(f, &nom, 40.0, V_W - 120.0), u.ink);
    let r = Rect::new(PETIT_COIN.x, PETIT_COIN.y, tableaux::L * PETIT, tableaux::H * PETIT);
    image(ctx, skill, d, PETIT_COIN, PETIT, &e, view);
    // Dessous, son bouton, avec le compte de ses boîtes.
    let b = Rect::new(V_W * 0.5 - 170.0, r.bottom() + 18.0, 340.0, 62.0);
    let p = ui::pressed_on(inp, r) || ui::pressed_on(inp, b);
    button_face(b, u.panel, p, 26.0);
    let dy = button_content_dy(p);
    let mot = format!("{} · {} / 30", tr(ctx.lang, T::Tableau), e.total());
    text_c(f, &mot, b.center().x, b.center().y - 4.0 + dy, fit_size(f, &mot, 31.0, b.w - 36.0), u.ink);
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
}

pub enum Action {
    None,
    Retour,
    Niveau(usize),
}

/// L'instant où l'objet qui vient d'être gagné change sous les yeux.
const ARRIVE_A: f32 = 0.55;

impl Tableau {
    /// `arrive` : le niveau dont l'objet vient de changer, et ses boîtes d'avant.
    pub fn new(ctx: &Ctx, skill: Skill, d: usize, arrive: Option<(usize, u8)>) -> Tableau {
        let mut etat = etat(ctx, skill, d, 0.0);
        let arrive = arrive.filter(|a| a.0 / DIX == d).map(|(i, avant)| {
            etat.boites[i % DIX] = avant.min(etat.boites[i % DIX]);
            etat.avant[i % DIX] = etat.boites[i % DIX];
            i % DIX
        });
        Tableau { skill, d, etat, choisi: None, arrive }
    }

    pub fn ecran(&mut self, ctx: &mut Ctx, inp: &Input, view: Rect, u: &Universe) -> Action {
        self.etat.calme = ctx.save.reduce_motion;
        self.etat.avance(get_frame_time().clamp(0.0, 0.1));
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
        if let Some(k) = self.choisi {
            if ui::clicked(inp, bouton_niveau()) {
                ctx.audio.play(Sfx::Click);
                action = Action::Niveau(self.d * DIX + k);
            }
        }
        self.dessine(ctx, inp, u, view);
        action
    }

    fn dessine(&self, ctx: &Ctx, inp: &Input, u: &Universe, view: Rect) {
        let f = &ctx.fonts.main;
        let nom = titre(ctx, self.skill, self.d);
        text_c(f, &nom, V_W * 0.5, 66.0, fit_size(f, &nom, 56.0, 440.0), u.ink);
        let compte = fill(
            tr(ctx.lang, T::TableauCompte),
            &[tr(ctx.lang, crate::skill_name(self.skill)), &(self.d * DIX + 1).to_string(), &((self.d + 1) * DIX).to_string(), &self.etat.total().to_string()],
        );
        text_c(f, &compte, V_W * 0.5, 132.0, fit_size(f, &compte, 30.0, V_W - 80.0), alpha(u.ink, 0.75));
        image(ctx, self.skill, self.d, vec2(CADRE.x, CADRE.y), 1.0, &self.etat, view);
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
        ui::text_button(inp, ctx, bouton_niveau(), &fill(tr(ctx.lang, T::LevelN), &[&(i + 1).to_string()]), u.accent, u.on_accent);
    }
}

fn bouton_niveau() -> Rect {
    Rect::new(372.0, 1104.0, 284.0, 84.0)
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
