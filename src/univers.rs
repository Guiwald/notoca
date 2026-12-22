//! Les univers : tout l'habillage d'une grille (fond, couleurs des régions, pièces, croix, sons,
//! animation de victoire). Les règles ne changent jamais.
//!
//! Un univers est une donnée ([`Universe`]) et un style de pièce ([`Piece`]) dessiné par le code.
//! Les couleurs des régions, leur ordre, le trait et l'accent viennent de `regions::palette`, dont les
//! tests vérifient les seuils du verdict (§3.0). Le joueur y équipe une variante de pièce et une saison
//! ([`Universe::dressed`]) ; une saison ne touche jamais aux 11 couleurs ni au trait.

use crate::gfx::*;
use crate::sfx::Timbre;
use macroquad::prelude::*;
use regions::palette::{self, Palette};

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;

/// Le style des pièces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Une gemme facettée.
    Gem,
    /// Un hérisson vu de profil.
    Hedgehog,
    /// Une petite fusée.
    Ship,
    /// Le porc-épic, grand cousin du hérisson : les grilles « Piquants longs » du Pré.
    Porcupine,
    /// Un galet sur du sable ratissé.
    Pebble,
}

/// Le dessin des croix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossStyle {
    Plain,
    /// Deux brindilles croisées.
    Twigs,
}

/// Le décor de fond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    /// Formes géométriques pâles qui dérivent.
    Shapes,
    /// Collines, herbes et fleurs.
    Meadow,
    /// Ciel étoilé, planète.
    Space,
    /// Sable ratissé, bordure de mousse, une feuille d'érable.
    Garden,
}

#[derive(Clone, Copy, Debug)]
pub struct Universe {
    pub id: &'static str,
    pub backdrop: Backdrop,
    pub bg_top: Color,
    pub bg_bottom: Color,
    /// Fond du plateau, sous les régions.
    pub board: Color,
    /// Texte et icônes.
    pub ink: Color,
    /// Couleur d'accent (boutons principaux).
    pub accent: Color,
    /// Texte et icônes posés sur l'accent : blanc, sauf sur un accent clair (Flotte, l'or de l'Éclipse…).
    #[allow(dead_code)] // à lire par les écrans à la place de WHITE sur `accent`
    pub on_accent: Color,
    /// Boutons secondaires, cartes, panneaux (le texte y est en `ink`).
    pub panel: Color,
    pub regions: [Color; 11],
    /// Ordre de prise des couleurs quand la grille a moins de 11 régions (indices dans `regions`).
    pub order: [u8; 11],
    /// Traits entre régions.
    pub border: Color,
    pub cross: Color,
    pub piece: Piece,
    pub piece_color: Color,
    pub cross_style: CrossStyle,
    pub timbre: Timbre,
    /// Variante de pièce équipée : 0 standard, 1 à 3 les variantes de patine, 4 le premier prestige,
    /// 5 le second (le Pré seulement). Une valeur sans dessin retombe sur la pièce standard.
    pub variant: u8,
    /// Saison équipée : 0 aucune, 1 ou 2. Passer par [`Universe::dressed`], qui change aussi le fond,
    /// l'encre, les panneaux et l'accent.
    pub season: u8,
}

/// Les 11 couleurs d'une palette du verdict.
const fn colors(p: &Palette) -> [Color; 11] {
    let mut out = [BLACK; 11];
    let mut i = 0;
    while i < 11 {
        out[i] = hex(p.colors[i]);
        i += 1;
    }
    out
}

const LE_PRE: Universe = Universe {
    id: "pre",
    backdrop: Backdrop::Meadow,
    bg_top: hex(0xDCEAF2),
    bg_bottom: hex(palette::PRE.background),
    board: hex(palette::PRE.stroke),
    ink: hex(0x382C23),
    accent: hex(palette::PRE.accent),
    on_accent: WHITE,
    panel: hex(0xFFFBF2),
    regions: colors(&palette::PRE),
    order: palette::PRE.order,
    border: hex(palette::PRE.stroke),
    cross: hex(palette::PRE.stroke),
    piece: Piece::Hedgehog,
    piece_color: hex(0x8A6248),
    cross_style: CrossStyle::Twigs,
    timbre: Timbre { wave: 4, base: 220.0, dur: 0.45 },
    variant: 0,
    season: 0,
};

const ATELIER: Universe = Universe {
    id: "geo",
    backdrop: Backdrop::Shapes,
    bg_top: hex(palette::ATELIER.background),
    bg_bottom: hex(palette::ATELIER.background),
    board: hex(palette::ATELIER.stroke),
    ink: hex(palette::ATELIER.stroke),
    accent: hex(palette::ATELIER.accent),
    on_accent: WHITE,
    panel: WHITE,
    regions: colors(&palette::ATELIER),
    order: palette::ATELIER.order,
    border: hex(palette::ATELIER.stroke),
    cross: hex(palette::ATELIER.stroke),
    piece: Piece::Gem,
    piece_color: WHITE,
    cross_style: CrossStyle::Plain,
    // Marimba : sinus et partiel × 4 à −12 dB, extinction en 300 ms.
    timbre: Timbre { wave: 5, base: 523.25, dur: 0.3 },
    variant: 0,
    season: 0,
};

const FLOTTE: Universe = Universe {
    id: "flotte",
    backdrop: Backdrop::Space,
    bg_top: hex(palette::FLOTTE.background),
    bg_bottom: hex(0x1E2748),
    board: hex(palette::FLOTTE.stroke),
    ink: hex(0xE8ECF5),
    accent: hex(palette::FLOTTE.accent),
    on_accent: hex(0x121A33),
    panel: hex(0x2B3663),
    regions: colors(&palette::FLOTTE),
    order: palette::FLOTTE.order,
    border: hex(palette::FLOTTE.stroke),
    cross: hex(palette::FLOTTE.stroke),
    piece: Piece::Ship,
    piece_color: hex(0xE8ECF5),
    cross_style: CrossStyle::Plain,
    // Bip FM : porteuse sinus, modulante au double, indice de 1,5 à 0 en 150 ms.
    timbre: Timbre { wave: 6, base: 523.25, dur: 0.2 },
    variant: 0,
    season: 0,
};

const JARDIN: Universe = Universe {
    id: "jardin",
    backdrop: Backdrop::Garden,
    bg_top: hex(palette::JARDIN.background),
    bg_bottom: hex(palette::JARDIN.background),
    board: hex(palette::JARDIN.stroke),
    ink: hex(palette::JARDIN.stroke),
    accent: hex(palette::JARDIN.accent),
    on_accent: WHITE,
    panel: hex(0xFAF7F0),
    regions: colors(&palette::JARDIN),
    order: palette::JARDIN.order,
    border: hex(palette::JARDIN.stroke),
    cross: hex(palette::JARDIN.stroke),
    piece: Piece::Pebble,
    piece_color: hex(0x3E3B38),
    cross_style: CrossStyle::Plain,
    // Bloc de bois : bruit en passe-bande (Q 8) à deux fois la note, plus la note en sinus.
    timbre: Timbre { wave: 7, base: 225.0, dur: 0.14 },
    variant: 0,
    season: 0,
};

/// Les univers, dans l'ordre d'accès (le même que `regions::palette::ALL`).
pub const UNIVERSES: [Universe; 4] = [LE_PRE, ATELIER, FLOTTE, JARDIN];

/// Nom affiché de l'univers `k`.
pub fn name(k: usize) -> crate::i18n::T {
    use crate::i18n::T;
    [T::UniPre, T::UniGeo, T::UniFlotte, T::UniJardin].get(k).copied().unwrap_or(T::UniPre)
}

pub fn by_id(id: &str) -> usize {
    UNIVERSES.iter().position(|u| u.id == id).unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------------
// Saisons
// ---------------------------------------------------------------------------------------------------

/// Ce qu'une saison change : le fond, l'encre et les panneaux qui vont avec, l'accent.
#[derive(Clone, Copy)]
struct Look {
    top: u32,
    bottom: u32,
    ink: u32,
    panel: u32,
    accent: u32,
    on_accent: u32,
}

const fn look(top: u32, bottom: u32, ink: u32, panel: u32, accent: u32, on_accent: u32) -> Look {
    Look { top, bottom, ink, panel, accent, on_accent }
}

/// Les deux saisons de chaque univers (saison 1, saison 2), dans l'ordre de [`UNIVERSES`].
const SEASONS: [[Look; 2]; 4] = [
    // Le Pré : Hiver (neige, ciel gris-bleu) et Printemps (fleurs, ciel clair).
    [
        look(0xC8D3DE, 0xEEF1F4, 0x382C23, 0xFBFCFD, 0xC4513F, 0xFFFFFF),
        look(0xC9E6FA, 0xF1F4DC, 0x382C23, 0xFFFDF5, 0xD5506F, 0xFFFFFF),
    ],
    // Atelier : Nuit (#1C1F27, encre claire) et Kraft (#D9C6A5).
    [
        look(0x1C1F27, 0x1C1F27, 0xECEEF3, 0x2D313C, 0xE8643A, 0xFFFFFF),
        look(0xD9C6A5, 0xD9C6A5, 0x23262E, 0xF2E9D8, 0xC2462A, 0xFFFFFF),
    ],
    // Flotte : Aurore (#2A1E3F) et Éclipse (soleil noir cerclé d'or).
    [
        look(0x2A1E3F, 0x1B2244, 0xE8ECF5, 0x3C2E5C, 0x6FE3B5, 0x121A33),
        look(0x0E1328, 0x1E2748, 0xE8ECF5, 0x2B3663, 0xF2C84B, 0x121A33),
    ],
    // Jardin : Automne et Neige (#F4F6F8).
    [
        look(0xEFE2CB, 0xEFE2CB, 0x3A3632, 0xFBF5EA, 0xB4502A, 0xFFFFFF),
        look(0xF4F6F8, 0xF4F6F8, 0x3A3632, 0xFFFFFF, 0xB23A3A, 0xFFFFFF),
    ],
];

impl Universe {
    /// L'univers habillé de ce que le joueur a équipé : variante de pièce (0 à 5) et saison (0 à 2).
    ///
    /// Les écrans lisent `ink`, `panel`, `accent` et le fond directement : c'est ici qu'une saison les
    /// change (la Nuit d'Atelier passe à l'encre claire). Les 11 couleurs, l'ordre et le trait ne
    /// changent jamais. Une saison inconnue revient à l'habillage d'origine.
    #[allow(dead_code)] // appelée par play.rs / main.rs quand les déblocages s'équipent
    pub fn dressed(self, variant: u8, season: u8) -> Universe {
        let k = by_id(self.id);
        let base = UNIVERSES[k];
        let mut u = self;
        u.variant = variant;
        match SEASONS.get(k).and_then(|s| s.get((season as usize).wrapping_sub(1))) {
            Some(l) => {
                u.season = season;
                u.bg_top = hex(l.top);
                u.bg_bottom = hex(l.bottom);
                u.ink = hex(l.ink);
                u.panel = hex(l.panel);
                u.accent = hex(l.accent);
                u.on_accent = hex(l.on_accent);
            }
            None => {
                u.season = 0;
                u.bg_top = base.bg_top;
                u.bg_bottom = base.bg_bottom;
                u.ink = base.ink;
                u.panel = base.panel;
                u.accent = base.accent;
                u.on_accent = base.on_accent;
            }
        }
        u
    }
}

// ---------------------------------------------------------------------------------------------------
// Fonds
// ---------------------------------------------------------------------------------------------------

/// `v` ramené dans [0, 1[.
fn wrap(v: f32) -> f32 {
    v.rem_euclid(1.0)
}

/// Fond de l'écran : un dégradé vertical et le décor de l'univers (et de sa saison).
pub fn draw_background(u: &Universe, view: Rect, t: f32) {
    let steps = 24;
    for i in 0..steps {
        let a = i as f32 / steps as f32;
        let b = (i + 1) as f32 / steps as f32;
        let y0 = view.y + view.h * a;
        let y1 = view.y + view.h * b;
        draw_rectangle(view.x, y0, view.w, y1 - y0 + 1.0, mix(u.bg_top, u.bg_bottom, (a + b) * 0.5));
    }
    match u.backdrop {
        Backdrop::Shapes => backdrop_shapes(u, view, t),
        Backdrop::Meadow => backdrop_meadow(u, view, t),
        Backdrop::Space => backdrop_space(u, view, t),
        Backdrop::Garden => backdrop_garden(u, view, t),
    }
}

/// Atelier : formes pâles qui dérivent. Nuit : leurs contours, et la lueur d'une lampe. Kraft : des
/// papiers découpés.
fn backdrop_shapes(u: &Universe, view: Rect, t: f32) {
    if u.season == 1 {
        for (k, r) in [300.0f32, 210.0, 130.0].into_iter().enumerate() {
            draw_circle(view.x + view.w * 0.84, view.y + 30.0, r, Color::new(1.0, 0.82, 0.55, 0.03 + 0.015 * k as f32));
        }
    }
    for k in 0..7 {
        let fk = k as f32;
        let x = view.x + view.w * (0.1 + 0.8 * ((fk * 0.37 + t * 0.006 * (1.0 + fk * 0.1)).fract()));
        let y = view.y + view.h * (0.08 + 0.84 * ((fk * 0.61 + 0.13).fract()));
        let r = 40.0 + 25.0 * (fk * 1.7).sin().abs();
        let (rt, rq) = (t * 3.0 + fk * 40.0, t * -2.0 + fk * 25.0);
        let fill = |x: f32, y: f32, col: Color| match k % 3 {
            0 => draw_circle(x, y, r, col),
            1 => draw_poly(x, y, 3, r, rt, col),
            _ => draw_poly(x, y, 4, r * 0.9, rq, col),
        };
        match u.season {
            1 => {
                let col = alpha(shade(u.regions[k % 11], 1.25), 0.32);
                match k % 3 {
                    0 => draw_circle_lines(x, y, r, 3.0, col),
                    1 => draw_poly_lines(x, y, 3, r, rt, 3.0, col),
                    _ => draw_poly_lines(x, y, 4, r * 0.9, rq, 3.0, col),
                }
            }
            2 => {
                let col = if k % 2 == 0 { mix(u.bg_bottom, WHITE, 0.32) } else { shade(u.bg_bottom, 0.9) };
                fill(x + 3.0, y + 5.0, Color::new(0.2, 0.12, 0.02, 0.1));
                fill(x, y, col);
            }
            _ => fill(x, y, alpha(shade(u.regions[k % 11], 0.9), 0.35)),
        }
    }
}

/// Le Pré : nuages, collines, fleurs. Hiver : collines enneigées et flocons. Printemps : plus de fleurs et
/// des pétales qui volent.
fn backdrop_meadow(u: &Universe, view: Rect, t: f32) {
    // Nuages qui passent.
    let cloud = mix(u.bg_top, WHITE, if u.season == 1 { 0.5 } else { 0.75 });
    for k in 0..3 {
        let fk = k as f32;
        let x = view.x + ((fk * 260.0 + t * (8.0 + fk * 3.0)) % (view.w + 300.0)) - 150.0;
        let y = view.y + 60.0 + fk * 70.0;
        draw_circle(x, y, 30.0, cloud);
        draw_circle(x + 34.0, y - 12.0, 38.0, cloud);
        draw_circle(x + 72.0, y, 28.0, cloud);
        draw_rectangle(x, y, 72.0, 28.0, cloud);
    }
    // Collines au pied de l'écran.
    let base = view.bottom();
    let (h1, h2) = match u.season {
        1 => (hex(0xF7F9FB), hex(0xE5EBF1)),
        2 => (mix(u.bg_bottom, hex(0xA9CF7F), 0.35), mix(u.bg_bottom, hex(0x8DBE6C), 0.45)),
        _ => (shade(u.bg_bottom, 0.93), shade(u.bg_bottom, 0.88)),
    };
    draw_circle(view.x + view.w * 0.2, base + 160.0, 330.0, h1);
    draw_circle(view.x + view.w * 0.85, base + 220.0, 360.0, h2);
    if u.season == 1 {
        snowfall(view, t, 46, alpha(WHITE, 0.9), 0.035);
        return;
    }
    // Fleurs.
    let spring = u.season == 2;
    let count = if spring { 22 } else { 14 };
    const FLOWERS: [Color; 3] = [rgb(255, 255, 255), rgb(255, 214, 90), rgb(246, 160, 180)];
    const SPRING_FLOWERS: [Color; 4] = [rgb(255, 255, 255), hex(0xF6A0B4), rgb(255, 214, 90), hex(0xC9B6F0)];
    let petals: &[Color] = if spring { &SPRING_FLOWERS } else { &FLOWERS };
    for k in 0..count {
        let fk = k as f32;
        let x = view.x + view.w * ((fk * 0.37 + 0.05).fract());
        let y = base - 40.0 - 120.0 * ((fk * 0.53).fract());
        let sway = (t * 1.5 + fk).sin() * 3.0;
        draw_line(x, y + 14.0, x + sway, y, 2.5, shade(u.bg_bottom, 0.7));
        let col = petals[k % petals.len()];
        for p in 0..5 {
            let a = p as f32 * TAU / 5.0 + fk;
            draw_circle(x + sway + a.cos() * 6.0, y + a.sin() * 6.0, 4.5, col);
        }
        draw_circle(x + sway, y, 3.5, rgb(250, 196, 60));
    }
    if spring {
        // Pétales portés par le vent.
        for k in 0..8 {
            let fk = k as f32;
            let x = view.x + view.w * wrap(fk * 0.37 + t * 0.02 * (1.0 + fk * 0.1));
            let y = view.y + view.h * (0.1 + 0.55 * wrap(fk * 0.61)) + 30.0 * (t * 0.8 + fk).sin();
            draw_ellipse(x, y, 5.0, 3.0, t * 40.0 + fk * 50.0, alpha(hex(0xF6B3C4), 0.85));
        }
    }
}

/// Des flocons qui tombent doucement (`speed` : fraction de l'écran par seconde).
fn snowfall(view: Rect, t: f32, n: usize, col: Color, speed: f32) {
    for k in 0..n {
        let fk = k as f32;
        let x = view.x + view.w * wrap(fk * 0.618 + 0.015 * (t * 0.7 + fk).sin());
        let y = view.y + view.h * wrap(fk * 0.377 + t * speed * (0.7 + 0.15 * (k % 4) as f32));
        draw_poly(x, y, 6, 1.6 + 1.8 * wrap(fk * 0.71), 0.0, col);
    }
}

/// Flotte : étoiles, planète annelée, étoile filante. Aurore : des rubans d'aurore au lieu de la planète.
/// Éclipse : un soleil noir cerclé d'or.
fn backdrop_space(u: &Universe, view: Rect, t: f32) {
    if u.season == 1 {
        aurora(view, t);
    }
    // Étoiles fixes qui scintillent.
    for k in 0..90 {
        let fk = k as f32;
        let x = view.x + view.w * ((fk * 0.6180339).fract());
        let y = view.y + view.h * ((fk * 0.4142136 + fk * fk * 0.0007).fract());
        let tw = 0.45 + 0.55 * ((t * (0.8 + (k % 5) as f32 * 0.3) + fk).sin() * 0.5 + 0.5);
        let r = if k % 11 == 0 { 2.6 } else { 1.4 };
        draw_circle(x, y, r, alpha(WHITE, tw * 0.9));
    }
    match u.season {
        1 => {}
        2 => eclipse(view, t),
        _ => {
            // Une planète annelée.
            let p = vec2(view.x + view.w * 0.82, view.y + view.h * 0.86);
            draw_circle(p.x, p.y, 120.0, rgb(120, 82, 170));
            draw_circle(p.x - 30.0, p.y - 30.0, 80.0, alpha(rgb(170, 130, 220), 0.6));
            draw_ellipse_lines(p.x, p.y, 200.0, 42.0, -12.0, 8.0, alpha(rgb(255, 200, 230), 0.7));
        }
    }
    // Une étoile filante de temps en temps.
    let ph = (t * 0.13).fract();
    if ph < 0.08 {
        let k = ph / 0.08;
        let a = vec2(view.x + view.w * (0.1 + 0.6 * k), view.y + view.h * (0.1 + 0.15 * k));
        draw_line(a.x, a.y, a.x - 60.0, a.y - 15.0, 3.0, alpha(WHITE, 1.0 - k));
    }
}

/// Trois rubans d'aurore qui ondulent : des rideaux de trois couches, plus denses au pied. Deux en haut,
/// un en bas, hors du plateau de jeu (y de 216 à 888 sur 1280), qui les cacherait.
fn aurora(view: Rect, t: f32) {
    let n = 28;
    for (j, col) in [hex(0x6FE3B5), hex(0x5FC7E0), hex(0xB78BE8)].into_iter().enumerate() {
        let fj = j as f32;
        let base = view.y + view.h * [0.075, 0.15, 0.9][j];
        let at = |x: f32| base + 34.0 * (x * 0.0075 + t * 0.35 + fj * 1.7).sin() + 12.0 * (x * 0.021 - t * 0.6 + fj).sin();
        let fade = |x: f32| (0.55 + 0.45 * (x * 0.0045 + fj * 2.1 + t * 0.15).sin()).max(0.0);
        for i in 0..n {
            let x0 = view.x + view.w * i as f32 / n as f32;
            let x1 = view.x + view.w * (i + 1) as f32 / n as f32;
            let (y0, y1) = (at(x0), at(x1));
            let a = 0.5 * (fade(x0) + fade(x1));
            for (h, k) in [(95.0, 0.07), (45.0, 0.11), (14.0, 0.22)] {
                let c = alpha(col, k * a);
                draw_triangle(vec2(x0, y0 - h), vec2(x1, y1 - h), vec2(x1, y1 + 4.0), c);
                draw_triangle(vec2(x0, y0 - h), vec2(x1, y1 + 4.0), vec2(x0, y0 + 4.0), c);
            }
        }
    }
}

/// Le soleil noir : une couronne d'or qui respire, des rayons lents, un point de diamant sur le bord. À la
/// place de la planète (en bas à droite), là où le plateau ne le cache pas.
fn eclipse(view: Rect, t: f32) {
    let gold = hex(0xF2C84B);
    let p = vec2(view.x + view.w * 0.8, view.y + view.h * 0.86);
    let r = 62.0;
    for (k, a) in [(2.1, 0.035), (1.6, 0.06), (1.3, 0.11), (1.12, 0.28)] {
        draw_poly(p.x, p.y, 40, r * k, 0.0, alpha(gold, a));
    }
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU + t * 0.03;
        let len = r * (1.5 + 0.25 * (t * 0.7 + i as f32 * 1.3).sin());
        let d = vec2(a.cos(), a.sin());
        let side = vec2(-d.y, d.x) * r * 0.06;
        draw_triangle(p + d * r - side, p + d * r + side, p + d * len, alpha(gold, 0.15));
    }
    draw_poly(p.x, p.y, 40, r, 0.0, hex(0x070A14));
    draw_arc(p.x, p.y, 40, r - 1.0, 0.0, 3.0, 360.0, alpha(gold, 0.95));
    let a = -0.8f32;
    let q = p + vec2(a.cos(), a.sin()) * (r + 0.5);
    let tw = 0.75 + 0.25 * (t * 2.0).sin();
    let glow = alpha(hex(0xFFF3C4), 0.9);
    draw_circle(q.x, q.y, 5.0 * tw, glow);
    for d in [vec2(1.0, 0.0), vec2(0.0, 1.0)] {
        let side = vec2(-d.y, d.x) * 1.6;
        let l = 16.0 * tw;
        draw_triangle(q - d * l, q + side, q + d * l, glow);
        draw_triangle(q - d * l, q - side, q + d * l, glow);
    }
}

/// Jardin : sable ratissé en longues lignes, un rocher dans ses cercles, une bordure de mousse et une
/// feuille d'érable rouge. Automne : la mousse rousse et des feuilles tombées. Neige : la mousse et le
/// rocher sous la neige, des flocons.
fn backdrop_garden(u: &Universe, view: Rect, t: f32) {
    let (autumn, snow) = (u.season == 1, u.season == 2);
    let groove = if snow { alpha(hex(0xC3CDD8), 0.6) } else { alpha(shade(u.bg_bottom, 0.84), 0.55) };
    let ridge = alpha(WHITE, if snow { 0.55 } else { 0.4 });
    // Sable ratissé : des sillons à peine ondulés, chacun avec son arête claire.
    let gap = 28.0;
    let rows = (view.h / gap).ceil() as usize;
    let segs = 9;
    for j in 0..rows {
        let y0 = view.y + gap * (j as f32 + 0.5);
        let ph = j as f32 * 0.55;
        let mut last = vec2(view.x, y0 + 3.0 * (view.x * 0.011 + ph).sin());
        for i in 1..=segs {
            let x = view.x + view.w * i as f32 / segs as f32;
            let p = vec2(x, y0 + 3.0 * (x * 0.011 + ph).sin());
            draw_line(last.x, last.y + 2.0, p.x, p.y + 2.0, 1.5, ridge);
            draw_line(last.x, last.y, p.x, p.y, 2.0, groove);
            last = p;
        }
    }
    // Un rocher, et ses cercles ratissés qui effacent les lignes.
    let rock = vec2(view.x + view.w * 0.17, view.bottom() - 175.0);
    draw_poly(rock.x, rock.y, 48, 132.0, 0.0, mix(u.bg_top, u.bg_bottom, ((rock.y - view.y) / view.h).clamp(0.0, 1.0)));
    for k in 0..4 {
        let r = 62.0 + 22.0 * k as f32;
        draw_arc(rock.x, rock.y + 2.0, 48, r, 0.0, 1.5, 360.0, ridge);
        draw_arc(rock.x, rock.y, 48, r - 2.0, 0.0, 2.0, 360.0, groove);
    }
    let stone = hex(0x8F8A80);
    draw_ellipse(rock.x + 6.0, rock.y + 16.0, 50.0, 20.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.1));
    draw_ellipse(rock.x, rock.y, 48.0, 34.0, -8.0, shade(stone, 0.8));
    draw_ellipse(rock.x - 4.0, rock.y - 4.0, 42.0, 28.0, -8.0, stone);
    draw_ellipse(rock.x - 14.0, rock.y - 14.0, 18.0, 8.0, -15.0, alpha(WHITE, 0.25));
    if snow {
        draw_ellipse(rock.x - 4.0, rock.y - 22.0, 34.0, 11.0, -8.0, WHITE);
    }
    // Bordure de mousse au pied de l'écran.
    let moss: [Color; 3] = if autumn {
        [hex(0xA08A3E), hex(0x8C7734), hex(0xB59D4F)]
    } else {
        [hex(0x7E9A5A), hex(0x6C8A4C), hex(0x93AE6A)]
    };
    let base = view.bottom();
    for k in 0..16 {
        let fk = k as f32;
        let x = view.x + view.w * fk / 15.0;
        let r = 34.0 + 16.0 * (fk * 2.3).sin().abs();
        let y = base + 6.0 - 10.0 * (fk * 1.7).sin().abs();
        draw_circle(x, y, r, moss[k % 3]);
        if snow {
            draw_ellipse(x, y - r * 0.72, r * 0.78, r * 0.34, 0.0, WHITE);
        }
    }
    if !snow {
        for k in 0..22 {
            let fk = k as f32;
            draw_circle(view.x + view.w * wrap(fk * 0.4142), base - 14.0 - 14.0 * wrap(fk * 0.618), 3.0, alpha(shade(moss[2], 1.25), 0.8));
        }
    }
    // L'érable : une feuille posée sur le sable (Automne : plusieurs, et une qui tombe en zigzag).
    let red = hex(0xC7473A);
    let sway = 0.04 * (t * 0.5).sin();
    maple_leaf(vec2(view.x + view.w * 0.86, view.y + 150.0), 26.0, 0.35 + sway, red);
    if autumn {
        let leaves = [
            (0.1, 0.12, 20.0, -0.6, hex(0xD9822B)),
            (0.62, 0.935, 22.0, 0.9, hex(0xE3B23C)),
            (0.36, 0.955, 18.0, -1.2, red),
            (0.9, 0.9, 20.0, 2.2, hex(0xB5402F)),
        ];
        for (x, y, r, rot, col) in leaves {
            maple_leaf(vec2(view.x + view.w * x, view.y + view.h * y), r, rot, col);
        }
        let ph = wrap(t / 16.0);
        let zig = (ph * TAU * 3.0).sin();
        let p = vec2(view.x + view.w * 0.3 + 60.0 * zig, view.y - 30.0 + (view.h + 60.0) * ph);
        maple_leaf(p, 22.0, 0.6 * (ph * TAU * 3.0).cos(), hex(0xD9822B));
    }
    if snow {
        snowfall(view, t, 36, alpha(hex(0xB9C6D3), 0.8), 0.03);
    }
}

/// Une feuille d'érable : cinq lobes pointus, une nervure par lobe et une tige. `rot` en radians.
fn maple_leaf(c: Vec2, r: f32, rot: f32, col: Color) {
    let dark = shade(col, 0.72);
    let dir = |a: f32| vec2((a + rot).cos(), (a + rot).sin());
    let st = c + dir(PI * 0.5) * r * 0.75;
    draw_line(c.x, c.y, st.x, st.y, (r * 0.08).max(1.0), dark);
    let up = -0.5 * PI;
    for (a, l) in [(up, 1.0), (up + 0.95, 0.86), (up - 0.95, 0.86), (up + 1.95, 0.55), (up - 1.95, 0.55)] {
        let tip = c + dir(a) * r * l;
        // Contour étoilé autour du centre : l'éventail de `fill_convex` le remplit sans faute.
        fill_convex(
            &[c, c + dir(a - 0.42) * r * 0.36, c + dir(a - 0.2) * r * l * 0.68, tip, c + dir(a + 0.2) * r * l * 0.68, c + dir(a + 0.42) * r * 0.36],
            col,
        );
        draw_line(c.x, c.y, tip.x, tip.y, (r * 0.035).max(0.8), dark);
    }
    draw_circle(c.x, c.y, r * 0.3, col);
}

// ---------------------------------------------------------------------------------------------------
// Pièces
// ---------------------------------------------------------------------------------------------------

/// Effets passagers sur une pièce.
#[derive(Clone, Copy, Debug, Default)]
pub struct PieceFx {
    /// 0 à 1 : piquants hérissés (refus).
    pub bristle: f32,
    /// Décalage vertical en fraction de case (sursaut, saut de victoire), vers le haut.
    pub lift: f32,
}

/// Épaisseur du trait autour d'une pièce (§3.0 : 2 à 2,5 px).
const LINE: f32 = 2.5;
/// Le liseré clair extérieur des pièces à corps sombre : #FFF8EC à 60 %, 1,5 px.
const RIM: Color = Color::new(1.0, 0.973, 0.925, 0.6);
const RIM_W: f32 = 1.5;
/// L'ombre portée des pièces claires : noir à 22 %, décalée de 0,05c vers le bas.
const DROP: Color = Color::new(0.0, 0.0, 0.0, 0.22);

/// Dessine une pièce en passes : liseré clair (corps sombres), trait, puis couleurs. `f(e, col)` dessine
/// toutes les formes de la silhouette élargies de `e`, chaque couleur passant par `col`.
fn layers(dark: bool, stroke: Color, mut f: impl FnMut(f32, &dyn Fn(Color) -> Color)) {
    if dark {
        f(LINE + RIM_W, &|_| RIM);
    }
    f(LINE, &|_| stroke);
    f(0.0, &|c| c);
}

/// Le polygone convexe `p` élargi de `e` (onglets plafonnés à 3e pour les angles aigus).
fn grown<const N: usize>(p: [Vec2; N], e: f32) -> [Vec2; N] {
    if e == 0.0 {
        return p;
    }
    let mut area = 0.0;
    for i in 0..N {
        let (a, b) = (p[i], p[(i + 1) % N]);
        area += a.x * b.y - b.x * a.y;
    }
    let sgn = if area >= 0.0 { 1.0 } else { -1.0 };
    let normal = |a: Vec2, b: Vec2| {
        let d = (b - a).normalize_or_zero();
        vec2(d.y, -d.x) * sgn
    };
    let mut out = p;
    for i in 0..N {
        let (prev, cur, next) = (p[(i + N - 1) % N], p[i], p[(i + 1) % N]);
        let (n1, n2) = (normal(prev, cur), normal(cur, next));
        let m = (n1 + n2) / (1.0 + n1.dot(n2)).max(0.11);
        out[i] = cur + m.clamp_length_max(3.0) * e;
    }
    out
}

/// Un secteur d'ellipse, en éventail, de l'angle `a0` à `a1` (radians, sens de l'écran).
fn sector(c: Vec2, rx: f32, ry: f32, a0: f32, a1: f32, col: Color) {
    let n = ((a1 - a0).abs() / TAU * 32.0).ceil().max(2.0) as usize;
    let mut last = c + vec2(a0.cos() * rx, a0.sin() * ry);
    for i in 1..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        let p = c + vec2(a.cos() * rx, a.sin() * ry);
        draw_triangle(c, last, p, col);
        last = p;
    }
}

/// Un anneau de `r0` à `r1`, de l'angle `from` (degrés) sur `span` degrés.
fn band(c: Vec2, r0: f32, r1: f32, from: f32, span: f32, col: Color) {
    draw_arc(c.x, c.y, 40, r0, from, r1 - r0, span, col);
}

/// Un quadrilatère aligné, de coins `(x0, y0)` et `(x1, y1)` en fractions de `s` autour de `c`.
fn quad(c: Vec2, s: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> [Vec2; 4] {
    [c + vec2(x0, y0) * s, c + vec2(x1, y0) * s, c + vec2(x1, y1) * s, c + vec2(x0, y1) * s]
}

/// Une pièce, centrée en `c`, dans une case de côté `s`. `pop` va de 0 à 1 pendant l'apparition.
pub fn draw_piece(u: &Universe, c: Vec2, s: f32, pop: f32, t: f32) {
    draw_piece_fx(u, c, s, pop, t, PieceFx::default());
}

pub fn draw_piece_fx(u: &Universe, c: Vec2, s: f32, pop: f32, t: f32, fx: PieceFx) {
    let k = if pop < 1.0 { ease_out_back(pop.clamp(0.0, 1.0)) } else { 1.0 };
    if s * k <= 1.0 {
        return;
    }
    let cell = c;
    let c = vec2(c.x, c.y - fx.lift * s);
    match u.piece {
        Piece::Gem => draw_gem(u, c, s * k, t),
        Piece::Hedgehog => draw_hedgehog(u, c, s * k, t, fx.bristle, u.variant == 4, u.variant),
        Piece::Porcupine => draw_hedgehog(u, c, s * k, t, fx.bristle, true, u.variant),
        Piece::Ship => draw_ship(u, cell, c, s, k, pop, t, fx),
        Piece::Pebble => draw_pebble(u, cell, c, s, k, t, fx.bristle),
    }
}

/// Petit losange blanc de reflet, centré en `p`, pour une pièce de rayon `r`.
fn glint(p: Vec2, r: f32, a: f32) {
    let (h, w) = (r * 0.17, r * 0.1);
    let col = alpha(WHITE, a);
    draw_triangle(p + vec2(0.0, -h), p + vec2(w, 0.0), p + vec2(0.0, h), col);
    draw_triangle(p + vec2(0.0, -h), p + vec2(0.0, h), p + vec2(-w, 0.0), col);
}

/// La gemme d'Atelier (§3.2) : hexagone pointe en haut de rayon 0,36c, six facettes du centre aux
/// sommets (trois claires : blanc à 92, 78 et 64 % ; trois sombres : trait à 18, 30 et 42 % sur blanc),
/// contour de 2,5 px, ombre portée de 0,05c, losange de reflet. Variantes : 1 disque, 2 losange,
/// 3 anneau, 4 gemme dorée.
fn draw_gem(u: &Universe, c: Vec2, s: f32, t: f32) {
    let r = s * 0.36;
    let ink = u.border;
    let w = |k: f32| mix(WHITE, ink, k);
    let drop = vec2(0.0, s * 0.05);
    let shine = 0.78 + 0.22 * (t * 0.8).sin();
    match u.variant {
        1 => {
            // Disque : un cabochon, bord clair en haut à gauche, sombre en bas à droite.
            let r = r * 0.94;
            draw_circle(c.x + drop.x, c.y + drop.y, r + LINE, DROP);
            draw_circle(c.x, c.y, r + LINE, ink);
            sector(c, r, r, 0.75 * PI, 1.75 * PI, w(0.08));
            sector(c, r, r, -0.25 * PI, 0.75 * PI, w(0.34));
            draw_circle(c.x, c.y, r * 0.64, w(0.2));
            glint(c + vec2(-0.3, -0.34) * r, r, shine);
        }
        2 => {
            // Losange : quatre facettes.
            let p = [c + vec2(0.0, -1.08 * r), c + vec2(0.74 * r, 0.0), c + vec2(0.0, 1.08 * r), c + vec2(-0.74 * r, 0.0)];
            fill_convex(&grown(p, LINE).map(|q| q + drop), DROP);
            fill_convex(&grown(p, LINE), ink);
            for (i, k) in [0.22, 0.42, 0.18, 0.08].into_iter().enumerate() {
                draw_triangle(c, p[i], p[(i + 1) % 4], w(k));
            }
            glint(c + vec2(-0.26, -0.36) * r, r, shine);
        }
        3 => {
            // Anneau : le bord extérieur bombé, le creux intérieur éclairé à l'inverse.
            let (ri, ro) = (r * 0.5, r * 0.98);
            let mid = ri + (ro - ri) * 0.42;
            band(c + drop, ri - LINE, ro + LINE, 0.0, 360.0, DROP);
            band(c, ri - LINE, ro + LINE, 0.0, 360.0, ink);
            band(c, mid, ro, 135.0, 180.0, w(0.08));
            band(c, mid, ro, 315.0, 180.0, w(0.34));
            band(c, ri, mid, 135.0, 180.0, w(0.3));
            band(c, ri, mid, 315.0, 180.0, w(0.12));
            let a = 1.25 * PI;
            glint(c + vec2(a.cos(), a.sin()) * (mid + ro) * 0.5, r, shine);
        }
        v => {
            let pts: [Vec2; 6] = std::array::from_fn(|i| {
                let a = (-90.0 + 60.0 * i as f32).to_radians();
                c + vec2(a.cos(), a.sin()) * r
            });
            let edge = r + LINE * 1.155;
            draw_poly(c.x + drop.x, c.y + drop.y, 6, edge, 30.0, DROP);
            draw_poly(c.x, c.y, 6, edge, 30.0, ink);
            // Facettes, du sommet vers la droite : haut-droite, droite, bas-droite, bas-gauche, gauche,
            // haut-gauche (la lumière vient d'en haut à gauche).
            let faces = if v == 4 {
                let (a, b, d) = (hex(0xF2C84B), hex(0xC99A2E), hex(0x8F6A1C));
                [a, mix(b, d, 0.4), d, b, mix(a, b, 0.5), mix(a, WHITE, 0.4)]
            } else {
                [w(0.22), w(0.3), w(0.42), w(0.18), w(0.36), w(0.08)]
            };
            for i in 0..6 {
                draw_triangle(c, pts[i], pts[(i + 1) % 6], faces[i]);
            }
            glint(c + vec2(-0.29, -0.5) * r, r, shine);
            if v == 4 {
                // L'or scintille de temps en temps.
                let ph = wrap(t * 0.25);
                if ph < 0.12 {
                    let k = (ph / 0.12 * PI).sin();
                    let q = c + vec2(0.28, -0.3) * r;
                    let l = r * 0.32 * k;
                    for d in [vec2(1.0, 0.0), vec2(0.0, 1.0)] {
                        let side = vec2(-d.y, d.x) * r * 0.04;
                        draw_triangle(q - d * l, q + side, q + d * l, alpha(WHITE, 0.95));
                        draw_triangle(q - d * l, q - side, q + d * l, alpha(WHITE, 0.95));
                    }
                }
            }
        }
    }
}

/// Une croix dans une case de côté `s`. `faint` pour les croix automatiques, `wrong` pour une pièce refusée.
pub fn draw_cross(u: &Universe, c: Vec2, s: f32, faint: bool, wrong: bool) {
    draw_cross_fx(u, c, s, faint, wrong, (1.0, 1.0), 1.0);
}

/// La même, en train de se tracer : `k` dit la part dessinée de chaque trait, `fondu` l'opacité.
pub fn draw_cross_fx(u: &Universe, c: Vec2, s: f32, faint: bool, wrong: bool, k: (f32, f32), fondu: f32) {
    let base = if wrong { rgb(214, 48, 49) } else { u.cross };
    // v1.3 : plus opaques, plus épaisses, avec un halo clair dessous (elles se voyaient mal sur les couleurs
    // moyennes du Pré ; retours de joueuses). Les croix automatiques restent pâles.
    let a = if wrong { 1.0 } else if faint { 0.4 } else { 0.92 };
    let col = alpha(base, a * fondu);
    let halo = alpha(WHITE, if faint { 0.15 } else { 0.38 } * fondu);
    // Les segments (début, fin, épaisseur, bouts ronds) : les halos d'abord, puis les traits par-dessus.
    let mut segs: Vec<(Vec2, Vec2, f32, bool)> = Vec::with_capacity(3);
    match u.cross_style {
        CrossStyle::Plain => {
            let d = s * 0.19;
            let th = (s * 0.09).max(3.0);
            segs.push((vec2(c.x - d, c.y - d), vec2(c.x + d, c.y + d), th, false));
            segs.push((vec2(c.x - d, c.y + d), vec2(c.x + d, c.y - d), th, false));
        }
        CrossStyle::Twigs => {
            // Deux brindilles de 0,56 case, bouts arrondis, avec une petite fourche.
            let half = s * 0.28 * std::f32::consts::FRAC_1_SQRT_2;
            let th = (s * 0.085).max(3.0);
            for (sx, tilt) in [(1.0f32, 0.0f32), (-1.0, 0.08)] {
                let p0 = vec2(c.x - half * sx, c.y - half + tilt * s);
                let p1 = vec2(c.x + half * sx, c.y + half - tilt * s * 0.5);
                segs.push((p0, p1, th, true));
            }
            // Fourche sur la première brindille.
            let f0 = vec2(c.x + half * 0.35, c.y + half * 0.35);
            let f1 = vec2(f0.x + s * 0.11, f0.y - s * 0.02);
            segs.push((f0, f1, th * 0.6, false));
        }
    }
    if k != (1.0, 1.0) {
        // Le premier trait (et sa fourche, une fois passée), puis le second.
        for (j, sg) in segs.iter_mut().enumerate() {
            let q = match j {
                0 => k.0,
                1 => k.1,
                _ => ((k.0 - 0.7) / 0.3).clamp(0.0, 1.0),
            };
            sg.1 = sg.0 + (sg.1 - sg.0) * q;
        }
        let mut j = 0;
        segs.retain(|_| {
            j += 1;
            match j {
                1 => k.0 > 0.0,
                2 => k.1 > 0.0,
                _ => k.0 > 0.7,
            }
        });
    }
    for &(p0, p1, th, round) in &segs {
        draw_line(p0.x, p0.y, p1.x, p1.y, th + 3.0, halo);
        if round {
            draw_circle(p0.x, p0.y, (th + 3.0) * 0.5, halo);
            draw_circle(p1.x, p1.y, (th + 3.0) * 0.5, halo);
        }
    }
    for &(p0, p1, th, round) in &segs {
        draw_line(p0.x, p0.y, p1.x, p1.y, th, col);
        if round {
            draw_circle(p0.x, p0.y, th * 0.5, col);
            draw_circle(p1.x, p1.y, th * 0.5, col);
        }
    }
}

/// Motif n° `kind` (0 à 10, celui de la couleur de même numéro) dans la case de coin `(x, y)` et de côté
/// `s`. Les motifs sont des carreaux : ils se raccordent d'une case à l'autre.
pub fn draw_pattern(kind: usize, x: f32, y: f32, s: f32, col: Color, opacity: f32) {
    pattern(kind, x, y, s, col, opacity, false);
}

/// Le motif n° `kind` dans le style de l'univers, couleur du trait. Au Jardin, chaque ligne devient un
/// sillon de râteau (deux dents fines) et chaque point un petit cercle ratissé : même géométrie (§3.0).
#[allow(dead_code)] // à appeler par play.rs à la place de `draw_pattern(…, u.border, …)`
pub fn draw_region_pattern(u: &Universe, kind: usize, x: f32, y: f32, s: f32, opacity: f32) {
    pattern(kind, x, y, s, u.border, opacity, u.backdrop == Backdrop::Garden);
}

fn pattern(kind: usize, x: f32, y: f32, s: f32, col: Color, opacity: f32, rake: bool) {
    let col = alpha(col, opacity);
    let th = (s * 0.035).max(1.2);
    let sp = s / 3.0;
    let seg = |x0: f32, y0: f32, x1: f32, y1: f32| {
        let (a, b) = (vec2(x + x0 * s, y + y0 * s), vec2(x + x1 * s, y + y1 * s));
        if rake {
            let n = (b - a).perp().normalize_or_zero() * th * 0.8;
            draw_line(a.x + n.x, a.y + n.y, b.x + n.x, b.y + n.y, th * 0.6, col);
            draw_line(a.x - n.x, a.y - n.y, b.x - n.x, b.y - n.y, th * 0.6, col);
        } else {
            draw_line(a.x, a.y, b.x, b.y, th, col);
        }
    };
    match kind % 11 {
        0 => {}
        1 => {
            for i in 0..3 {
                for j in 0..3 {
                    let (cx, cy) = (x + (i as f32 + 0.5) * sp, y + (j as f32 + 0.5) * sp);
                    if rake {
                        draw_circle_lines(cx, cy, s * 0.045, th * 0.6, col);
                    } else {
                        draw_circle(cx, cy, s * 0.035, col);
                    }
                }
            }
        }
        2 => {
            // Obliques « / » : x + y = constante.
            for k in 1..6 {
                let d = k as f32 / 3.0;
                if d <= 1.0 {
                    seg(0.0, d, d, 0.0);
                } else {
                    seg(d - 1.0, 1.0, 1.0, d - 1.0);
                }
            }
        }
        3 => {
            for k in 0..3 {
                let v = (k as f32 + 0.5) / 3.0;
                seg(0.0, v, 1.0, v);
            }
        }
        4 => {
            for k in 0..3 {
                let v = (k as f32 + 0.5) / 3.0;
                seg(0.0, v, 1.0, v);
                seg(v, 0.0, v, 1.0);
            }
        }
        5 => {
            // Chevrons.
            for k in 0..3 {
                let v = (k as f32 + 0.35) / 3.0;
                for h in 0..3 {
                    let x0 = h as f32 / 3.0;
                    seg(x0, v + 0.1, x0 + 1.0 / 6.0, v);
                    seg(x0 + 1.0 / 6.0, v, x0 + 1.0 / 3.0, v + 0.1);
                }
            }
        }
        6 => {
            // Vagues.
            for k in 0..3 {
                let v = (k as f32 + 0.5) / 3.0;
                let steps = 12;
                for i in 0..steps {
                    let a = i as f32 / steps as f32;
                    let b2 = (i + 1) as f32 / steps as f32;
                    let ya = v + 0.05 * (a * TAU * 2.0).sin();
                    let yb = v + 0.05 * (b2 * TAU * 2.0).sin();
                    seg(a, ya, b2, yb);
                }
            }
        }
        7 => {
            for i in 0..2 {
                for j in 0..2 {
                    let (cx, cy) = (x + (i as f32 + 0.5) * s * 0.5, y + (j as f32 + 0.5) * s * 0.5);
                    if rake {
                        draw_circle_lines(cx, cy, s * 0.11, th * 0.6, col);
                        draw_circle_lines(cx, cy, s * 0.07, th * 0.6, col);
                    } else {
                        draw_circle_lines(cx, cy, s * 0.1, th, col);
                    }
                }
            }
        }
        8 => {
            // Obliques « \ » : x - y = constante.
            for k in -2..3 {
                let d = k as f32 / 3.0;
                let (x0, y0) = if d >= 0.0 { (d, 0.0) } else { (0.0, -d) };
                let (x1, y1) = if d >= 0.0 { (1.0, 1.0 - d) } else { (1.0 + d, 1.0) };
                seg(x0, y0, x1, y1);
            }
        }
        9 => {
            // Damier fin.
            let q = s / 4.0;
            for i in 0..4 {
                for j in 0..4 {
                    if (i + j) % 2 == 0 {
                        draw_rectangle(x + i as f32 * q + q * 0.25, y + j as f32 * q + q * 0.25, q * 0.5, q * 0.5, col);
                    }
                }
            }
        }
        _ => {
            // Tirets verticaux.
            for i in 0..3 {
                for j in 0..3 {
                    let xv = (i as f32 + 0.5) / 3.0;
                    let y0 = j as f32 / 3.0 + 0.08;
                    seg(xv, y0, xv, y0 + 0.17);
                }
            }
        }
    }
}

/// Un hérisson de profil, tourné vers la droite, dans une case de côté `s` (il tient dans 70 % de la case).
/// Cerné du trait (et d'un liseré clair à l'extérieur) pour se détacher de toutes les couleurs.
/// `long` en fait le porc-épic (corps allongé, 7 piquants de 0,30c). Variantes (§3.1) : 1 albinos,
/// 2 pomme sur le dos, 3 bonnet d'hiver, 5 lunettes d'aviateur (4, le porc-épic, passe par `long`).
fn draw_hedgehog(u: &Universe, c: Vec2, s: f32, t: f32, bristle: f32, long: bool, variant: u8) {
    // Respiration (période 4 s) et clignement (toutes les 4 à 7 s selon la pièce).
    let breathe = 1.0 + 0.02 * (t * TAU / 4.0).sin();
    let period = 4.0 + 3.0 * ((t.floor() * 0.618).fract());
    let blink = (t / period).fract() > 1.0 - 0.13 / period;
    let albino = variant == 1;
    let (body_c, spine_c) = match (albino, long) {
        (true, false) => (hex(0xEDE3D6), hex(0xCBBBA8)),
        (true, true) => (hex(0xE4D8C8), hex(0xB8A790)),
        (false, true) => (hex(0x6E5240), hex(0x3E2A1E)),
        (false, false) => (u.piece_color, hex(0x5A3E2B)),
    };
    let face_c = hex(0xE9D2B0);
    let ink = hex(0x2A1E18);
    let eye_c = if albino { hex(0xC86B7A) } else { ink };
    let stroke = u.border;
    // Géométrie, en fractions de case.
    let base_y = c.y + s * 0.16;
    let bc = vec2(c.x - s * if long { 0.08 } else { 0.06 }, base_y);
    let (brx, bry) = if long { (s * 0.25, s * 0.17 * breathe) } else { (s * 0.22, s * 0.25 * breathe) };
    let spine_len = s * if long { 0.19 } else { 0.12 } * (1.0 + 0.3 * bristle);
    let nsp = if long { 7 } else { 9 };
    let spine_w = s * if long { 0.035 } else { 0.055 };
    let head = vec2(c.x + s * 0.15, c.y + s * 0.07);
    let (hrx, hry) = (s * 0.13, s * 0.10);
    let tip = vec2(c.x + s * 0.33, c.y + s * 0.11);
    let legs = [vec2(c.x - s * 0.15, base_y + s * 0.02), vec2(c.x + s * 0.04, base_y + s * 0.02)];
    // Piquants : triangles posés sur le bord du dos, de l'arrière (gauche) au sommet.
    let spines: Vec<[Vec2; 3]> = (0..nsp)
        .map(|i| {
            let a = PI * (0.97 - if long { 0.55 } else { 0.62 } * i as f32 / (nsp - 1) as f32);
            let dir = vec2(a.cos(), -a.sin());
            let on = bc + vec2(dir.x * brx, dir.y * bry);
            let side = vec2(-dir.y, dir.x) * spine_w;
            [on - side, on + side, on + dir * spine_len]
        })
        .collect();
    // Accessoires, dessinés dans les passes : ils sont cernés eux aussi.
    let apple = vec2(bc.x - s * 0.02, bc.y - bry - s * 0.045);
    let leaf = apple + vec2(s * 0.04, -s * 0.095);
    let cone = [head + vec2(-0.095, -0.085) * s, head + vec2(0.085, -0.085) * s, head + vec2(-0.075, -0.27) * s];
    let lens = [head + vec2(-0.04, -0.105) * s, head + vec2(0.035, -0.1) * s];
    // Trois passes : liseré clair, trait, puis couleurs.
    for pass in 0..3 {
        let e = [2.0 + RIM_W, 2.0, 0.0][pass];
        let col = |c: Color| if pass == 0 { RIM } else if pass == 1 { stroke } else { c };
        for &l in &legs {
            draw_ellipse(l.x, l.y, s * 0.05 + e, s * 0.03 + e, 0.0, col(ink));
        }
        for sp in &spines {
            let m = (sp[0] + sp[1] + sp[2]) / 3.0;
            let grow = |p: Vec2| p + (p - m).normalize_or_zero() * e * 1.4;
            draw_triangle(grow(sp[0]), grow(sp[1]), grow(sp[2]), col(spine_c));
        }
        // Corps : demi-ellipse (le haut d'une ellipse, coupée à la base).
        let steps = 20;
        for k in 0..steps {
            let a0 = PI * k as f32 / steps as f32;
            let a1 = PI * (k + 1) as f32 / steps as f32;
            let p0 = bc + vec2(a0.cos() * (brx + e), -a0.sin() * (bry + e));
            let p1 = bc + vec2(a1.cos() * (brx + e), -a1.sin() * (bry + e));
            draw_triangle(vec2(bc.x, bc.y + e), p0, p1, col(body_c));
        }
        draw_rectangle(bc.x - brx - e, bc.y - 0.5, 2.0 * (brx + e), e + 0.5, col(body_c));
        // Tête et museau.
        draw_ellipse(head.x, head.y, hrx + e, hry + e, 0.0, col(face_c));
        let te = tip + vec2(e * 1.2, 0.0);
        draw_triangle(vec2(head.x, head.y - hry - e * 0.6), vec2(head.x, head.y + hry + e * 0.6), te, col(face_c));
        match variant {
            2 => {
                // La pomme piquée sur le dos, et sa feuille.
                draw_circle(apple.x, apple.y, s * 0.075 + e, col(hex(0xD2483C)));
                draw_ellipse(leaf.x, leaf.y, s * 0.036 + e, s * 0.016 + e, -30.0, col(hex(0x6E9A3A)));
            }
            3 => {
                // Bonnet : cône rabattu en arrière, revers, pompon.
                fill_convex(&grown(cone, e), col(hex(0xC8463B)));
                let (bw, bh) = (s * 0.21, s * 0.055);
                let bcx = head + vec2(-0.005, -0.085) * s;
                rrect(bcx.x - bw * 0.5 - e, bcx.y - bh * 0.5 - e, bw + 2.0 * e, bh + 2.0 * e, s * 0.025 + e, col(hex(0xF4EBDD)));
                draw_circle(cone[2].x, cone[2].y, s * 0.04 + e, col(WHITE));
            }
            5 => {
                // Lunettes d'aviateur relevées sur le front ; la sangle passe sous les verres.
                if pass == 2 {
                    let (a, b) = (head + vec2(-0.13, -0.045) * s, lens[1]);
                    draw_line(a.x, a.y, b.x, b.y, s * 0.028, hex(0x6B4A33));
                }
                draw_circle(lens[0].x, lens[0].y, s * 0.048 + e, col(hex(0xB07A3C)));
                draw_circle(lens[1].x, lens[1].y, s * 0.056 + e, col(hex(0xC08A3E)));
            }
            _ => {}
        }
    }
    // Détails.
    draw_circle(tip.x, tip.y, s * 0.035, ink);
    let eye = vec2(head.x + s * 0.03, head.y - s * 0.025);
    if blink {
        draw_line(eye.x - s * 0.03, eye.y, eye.x + s * 0.03, eye.y, (s * 0.012).max(1.0), eye_c);
    } else {
        draw_circle(eye.x, eye.y, s * 0.03, eye_c);
        draw_circle(eye.x + s * 0.01, eye.y - s * 0.01, s * 0.01, WHITE);
    }
    draw_circle(head.x - s * 0.02, head.y + s * 0.04, s * 0.025, rgba(236, 140, 140, 0.55));
    match variant {
        2 => {
            let top = apple - vec2(0.0, s * 0.075);
            draw_line(top.x, top.y + s * 0.01, top.x + s * 0.008, top.y - s * 0.03, (s * 0.018).max(1.0), hex(0x5A3E2B));
            draw_circle(apple.x - s * 0.025, apple.y - s * 0.025, s * 0.02, alpha(WHITE, 0.55));
        }
        3 => {
            // Rayures crème sur le cône.
            let (l0, r0, a) = (cone[0], cone[1], cone[2]);
            let at = |p: Vec2, k: f32| p + (a - p) * k;
            for (k0, k1) in [(0.28, 0.42), (0.58, 0.7)] {
                fill_convex(&[at(l0, k0), at(r0, k0), at(r0, k1), at(l0, k1)], hex(0xF4EBDD));
            }
        }
        5 => {
            for (p, r) in [(lens[0], 0.032), (lens[1], 0.038)] {
                draw_circle(p.x, p.y, s * r, hex(0x8FD3F0));
                draw_circle(p.x - s * r * 0.35, p.y - s * r * 0.35, s * r * 0.35, alpha(WHITE, 0.8));
            }
        }
        _ => {}
    }
}

const HULL_GLASS: Color = hex(0x6FC3FF);
const FIN: Color = hex(0xFF6B5B);
const FLAME_OUT: Color = hex(0xFFB347);
const FLAME_IN: Color = hex(0xFFE08A);

/// Une flamme de réacteur : deux triangles, pied en `(x, y)` (fractions de `s` autour de `c`), largeur `w`,
/// hauteur `h`. Rend le triangle extérieur (pour le trait) ; l'intérieur se dessine avec `inner_flame`.
fn flame(c: Vec2, s: f32, x: f32, y: f32, w: f32, h: f32) -> [Vec2; 3] {
    [c + vec2(x - w, y) * s, c + vec2(x + w, y) * s, c + vec2(x, y + h) * s]
}

fn inner_flame(c: Vec2, s: f32, x: f32, y: f32, w: f32, h: f32) {
    let p = flame(c, s, x, y, w * 0.55, h * 0.6);
    draw_triangle(p[0], p[1], p[2], FLAME_IN);
}

/// La fusée de Flotte (§3.3) et ses variantes : 1 soucoupe, 2 sonde, 3 cargo, 4 intercepteur. Elle flotte
/// de ±0,03c à 0,5 Hz, sa flamme scintille de ±15 % à 8 Hz et double au saut de victoire. Un bouclier
/// apparaît à la pose (pendant `pop`) et crépite au refus (`bristle`).
fn draw_ship(u: &Universe, cell: Vec2, c: Vec2, s0: f32, k: f32, pop: f32, t: f32, fx: PieceFx) {
    let s = s0 * k;
    let c = vec2(c.x, c.y + (t * TAU * 0.5).sin() * 0.03 * s);
    let boost = if fx.bristle == 0.0 { 1.0 + (fx.lift / 0.15).clamp(0.0, 1.0) } else { 1.0 };
    let fl = (1.0 + 0.15 * (t * TAU * 8.0).sin()) * boost;
    let stroke = u.border;
    let hull = u.piece_color;
    let ground = vec2(cell.x, cell.y + s * 0.05);
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    match u.variant {
        1 => {
            // Soucoupe : coque plate, dôme de verre, feux qui clignotent.
            draw_ellipse(ground.x, ground.y + s * 0.14, s * 0.25, s * 0.05, 0.0, alpha(DROP, 0.8));
            let (dome, coque, belly) = (p(0.0, -0.03), p(0.0, 0.04), p(0.0, 0.1));
            layers(false, stroke, |e, col| {
                draw_ellipse(belly.x, belly.y, s * 0.15 + e, s * 0.06 + e, 0.0, col(shade(hull, 0.82)));
                draw_ellipse(coque.x, coque.y, s * 0.32 + e, s * 0.095 + e, 0.0, col(hull));
                sector(dome, s * 0.13 + e, s * 0.15 + e, PI, TAU, col(HULL_GLASS));
            });
            draw_ellipse(dome.x - s * 0.045, dome.y - s * 0.07, s * 0.035, s * 0.02, -30.0, alpha(WHITE, 0.7));
            for i in 0..5 {
                let q = p(-0.22 + 0.11 * i as f32, 0.055);
                let on = 0.35 + 0.65 * ((t * 4.0 + i as f32 * 1.3).sin() * 0.5 + 0.5);
                draw_circle(q.x, q.y, s * 0.022, alpha(if i % 2 == 0 { FLAME_OUT } else { FIN }, on));
            }
        }
        2 => {
            // Sonde : corps doré, deux panneaux solaires, antenne parabolique, petit réacteur.
            draw_ellipse(ground.x, ground.y + s * 0.02, s * 0.12, s * 0.1, 0.0, DROP);
            let panels = [quad(c, s, -0.35, -0.075, -0.15, 0.075), quad(c, s, 0.15, -0.075, 0.35, 0.075)];
            let struts = quad(c, s, -0.16, -0.014, 0.16, 0.014);
            let mast = quad(c, s, -0.013, -0.18, 0.013, -0.09);
            let jet = flame(c, s, 0.0, 0.1, 0.035, 0.09 * fl);
            let dish = p(0.0, -0.17);
            layers(false, stroke, |e, col| {
                fill_convex(&grown(jet, e), col(FLAME_OUT));
                fill_convex(&grown(struts, e), col(hex(0x8D92AF)));
                for q in panels {
                    fill_convex(&grown(q, e), col(hex(0x3B5DC9)));
                }
                fill_convex(&grown(mast, e), col(hex(0x8D92AF)));
                draw_poly(c.x, c.y, 8, s * 0.11 + e * 1.08, 22.5, col(hex(0xE9C46A)));
                sector(dish, s * 0.09 + e, s * 0.045 + e, 0.0, PI, col(hull));
            });
            inner_flame(c, s, 0.0, 0.1, 0.035, 0.09 * fl);
            let grid = alpha(HULL_GLASS, 0.5);
            for sx in [-1.0f32, 1.0] {
                for x in [0.217, 0.283] {
                    let (a, b) = (p(sx * x, -0.075), p(sx * x, 0.075));
                    draw_line(a.x, a.y, b.x, b.y, 1.0, grid);
                }
                let (a, b) = (p(sx * 0.15, 0.0), p(sx * 0.35, 0.0));
                draw_line(a.x, a.y, b.x, b.y, 1.0, grid);
            }
            draw_circle(c.x - s * 0.035, c.y - s * 0.035, s * 0.03, alpha(WHITE, 0.45));
            let feed = p(0.0, -0.26);
            draw_line(dish.x, dish.y, feed.x, feed.y, (s * 0.015).max(1.0), stroke);
            draw_circle(feed.x, feed.y, s * 0.022, alpha(FIN, 0.4 + 0.6 * ((t * 3.0).sin() * 0.5 + 0.5)));
        }
        3 => {
            // Cargo : coque carrée à bandes, cockpit, deux réacteurs.
            let (w, h, r) = (s * 0.36, s * 0.4, s * 0.07);
            let hc = p(0.0, -0.01);
            rrect(ground.x - w * 0.5 - LINE, ground.y - s * 0.01 - h * 0.5 - LINE, w + 2.0 * LINE, h + 2.0 * LINE, r + LINE, DROP);
            let nozzles = [[p(-0.15, 0.19), p(-0.05, 0.19), p(-0.065, 0.24), p(-0.135, 0.24)], [p(0.05, 0.19), p(0.15, 0.19), p(0.135, 0.24), p(0.065, 0.24)]];
            let jets = [flame(c, s, -0.1, 0.235, 0.032, 0.12 * fl), flame(c, s, 0.1, 0.235, 0.032, 0.12 * fl)];
            layers(false, stroke, |e, col| {
                for j in jets {
                    fill_convex(&grown(j, e), col(FLAME_OUT));
                }
                for n in nozzles {
                    fill_convex(&grown(n, e), col(hex(0x8D92AF)));
                }
                rrect(hc.x - w * 0.5 - e, hc.y - h * 0.5 - e, w + 2.0 * e, h + 2.0 * e, r + e, col(hull));
            });
            for x in [-0.1, 0.1] {
                inner_flame(c, s, x, 0.235, 0.032, 0.12 * fl);
            }
            for (y0, y1, col) in [(-0.035, 0.005, FIN), (0.05, 0.09, FLAME_OUT)] {
                fill_convex(&quad(c, s, -0.18, y0, 0.18, y1), col);
            }
            let (cw, ch) = (s * 0.2, s * 0.075);
            let cp = p(0.0, -0.13);
            rrect(cp.x - cw * 0.5 - 2.0, cp.y - ch * 0.5 - 2.0, cw + 4.0, ch + 4.0, s * 0.03 + 2.0, stroke);
            rrect(cp.x - cw * 0.5, cp.y - ch * 0.5, cw, ch, s * 0.03, HULL_GLASS);
            draw_ellipse(cp.x - cw * 0.25, cp.y - ch * 0.15, cw * 0.12, ch * 0.18, 0.0, alpha(WHITE, 0.7));
        }
        4 => {
            // Intercepteur : aile delta, fuselage fin, bouts d'aile rouges, deux réacteurs.
            let wing = [p(0.0, -0.36), p(0.3, 0.2), p(-0.3, 0.2)];
            fill_convex(&grown(wing, LINE).map(|q| q + (ground - c)), DROP);
            let tips = [[p(0.3, 0.2), p(0.19, 0.2), p(0.236, 0.08)], [p(-0.3, 0.2), p(-0.236, 0.08), p(-0.19, 0.2)]];
            let jets = [flame(c, s, -0.06, 0.2, 0.035, 0.14 * fl), flame(c, s, 0.06, 0.2, 0.035, 0.14 * fl)];
            let fus = p(0.0, -0.02);
            layers(false, stroke, |e, col| {
                for j in jets {
                    fill_convex(&grown(j, e), col(FLAME_OUT));
                }
                fill_convex(&grown(wing, e), col(hull));
                draw_ellipse(fus.x, fus.y, s * 0.075 + e, s * 0.3 + e, 0.0, col(hex(0xC5CBDA)));
            });
            for j in tips {
                fill_convex(&j, FIN);
            }
            for x in [-0.06, 0.06] {
                inner_flame(c, s, x, 0.2, 0.035, 0.14 * fl);
            }
            let cp = p(0.0, -0.12);
            draw_ellipse(cp.x, cp.y, s * 0.04 + 2.0, s * 0.085 + 2.0, 0.0, stroke);
            draw_ellipse(cp.x, cp.y, s * 0.04, s * 0.085, 0.0, HULL_GLASS);
            draw_ellipse(cp.x - s * 0.012, cp.y - s * 0.035, s * 0.012, s * 0.025, 0.0, alpha(WHITE, 0.75));
        }
        _ => {
            // La fusée : corps 0,30c × 0,56c, nez arrondi, ailerons, hublot cerclé de trait.
            draw_ellipse(ground.x, ground.y - s * 0.02, s * 0.15 + LINE, s * 0.28 + LINE, 0.0, DROP);
            let jet = flame(c, s, 0.0, 0.21, 0.075, 0.17 * fl);
            let fins = [[p(-0.13, 0.03), p(-0.1, 0.21), p(-0.26, 0.26)], [p(0.13, 0.03), p(0.26, 0.26), p(0.1, 0.21)]];
            let nose = [p(-0.11, -0.19), p(0.11, -0.19), p(0.026, -0.37), p(-0.026, -0.37)];
            let (body, tip) = (p(0.0, -0.02), p(0.0, -0.355));
            layers(false, stroke, |e, col| {
                fill_convex(&grown(jet, e), col(FLAME_OUT));
                for f in fins {
                    fill_convex(&grown(f, e), col(FIN));
                }
                draw_ellipse(body.x, body.y, s * 0.15 + e, s * 0.28 + e, 0.0, col(hull));
                fill_convex(&grown(nose, e), col(FIN));
                draw_circle(tip.x, tip.y, s * 0.03 + e, col(FIN));
            });
            inner_flame(c, s, 0.0, 0.21, 0.075, 0.17 * fl);
            // Un peu de volume sur le flanc droit.
            draw_ellipse(c.x + s * 0.075, c.y + s * 0.01, s * 0.04, s * 0.17, 0.0, Color::new(0.04, 0.06, 0.13, 0.1));
            let h = p(0.0, -0.05);
            draw_circle(h.x, h.y, s * 0.07 + LINE, stroke);
            draw_circle(h.x, h.y, s * 0.07, HULL_GLASS);
            draw_circle(h.x - s * 0.022, h.y - s * 0.022, s * 0.022, alpha(WHITE, 0.8));
        }
    }
    shield(c, s0, pop, fx.bristle, t);
}

/// Le bouclier ovale (#29B1FB) : visible à la pose, s'efface en 300 ms ; au refus, il crépite de trois
/// arcs brisés blancs.
fn shield(c: Vec2, s: f32, pop: f32, bristle: f32, t: f32) {
    let a = (0.4 * (1.0 - pop)).max(0.4 * bristle);
    if a <= 0.01 {
        return;
    }
    let grow = 0.9 + 0.1 * pop.clamp(0.0, 1.0);
    let (rx, ry) = (s * 0.36 * grow, s * 0.44 * grow);
    let blue = hex(0x29B1FB);
    draw_ellipse(c.x, c.y, rx, ry, 0.0, alpha(blue, a * 0.25));
    draw_ellipse_lines(c.x, c.y, rx, ry, 0.0, (s * 0.03).max(2.0), alpha(blue, a));
    if bristle > 0.0 {
        let jolt = (t * 13.0).floor() * 0.9;
        for j in 0..3 {
            let a0 = j as f32 * TAU / 3.0 + jolt;
            let mut last = c + vec2(a0.cos() * rx, a0.sin() * ry);
            for i in 1..4 {
                let ang = a0 + i as f32 * 0.22;
                let rr = if i % 2 == 0 { 1.0 } else { 0.86 };
                let q = c + vec2(ang.cos() * rx * rr, ang.sin() * ry * rr);
                draw_line(last.x, last.y, q.x, q.y, 2.0, alpha(WHITE, bristle));
                last = q;
            }
        }
    }
}

/// Le galet du Jardin (§3.4) : ellipse 0,60c × 0,44c #3E3B38, contour #2A2725, reflet #8A857F à 35 %, et
/// deux cercles de sable ratissé #F7F2E8 à 55 % (rayons 0,40c et 0,48c), ancrés sur la case : ils ne
/// sautent pas avec la pièce et ne débordent jamais de la case. Au refus, ils se brouillent.
/// Variantes : 1 galet moussu, 2 pierre fendue, 3 galet blanc, 4 lanterne de pierre.
fn draw_pebble(u: &Universe, cell: Vec2, c: Vec2, s0: f32, k: f32, t: f32, bristle: f32) {
    let sand = Color::new(0.969, 0.949, 0.91, 0.55);
    let th = (s0 * 0.025).max(1.2);
    let edge = s0 * 0.5 - th * 0.5;
    for r in [0.4, 0.48] {
        let rr = (s0 * r * k.min(1.0)).min(edge);
        if bristle > 0.0 {
            let n = 32;
            let at = |i: usize| {
                let a = i as f32 / n as f32 * TAU;
                let d = rr * (1.0 + 0.07 * bristle * (a * 5.0 + t * 30.0).sin()) + bristle * s0 * 0.02 * (a * 3.0 - t * 20.0).sin();
                cell + vec2(a.cos(), a.sin()) * d.min(edge)
            };
            for i in 0..n {
                let (a, b) = (at(i), at(i + 1));
                draw_line(a.x, a.y, b.x, b.y, th, sand);
            }
        } else {
            draw_arc(cell.x, cell.y, 40, rr - th * 0.5, 0.0, th, 360.0, sand);
        }
    }
    let s = s0 * k;
    let stroke = hex(0x2A2725);
    if u.variant == 4 {
        draw_lantern(c, s, t, stroke);
        return;
    }
    let white = u.variant == 3;
    let body = if white { hex(0xE9E4DA) } else { u.piece_color };
    let (rx, ry, rot) = (s * 0.3, s * 0.22, -6.0);
    // Ombre de contact, sur le sable.
    draw_ellipse(cell.x + s * 0.02, cell.y + s * 0.07, rx, ry * 0.8, rot, Color::new(0.0, 0.0, 0.0, if white { 0.22 } else { 0.14 }));
    layers(!white, stroke, |e, col| draw_ellipse(c.x, c.y, rx + e, ry + e, rot, col(body)));
    if white {
        draw_ellipse(c.x + s * 0.03, c.y + s * 0.06, s * 0.24, s * 0.13, rot, hex(0xD6CFC2));
        draw_ellipse(c.x - s * 0.005, c.y + s * 0.005, s * 0.25, s * 0.17, rot, body);
        draw_ellipse(c.x - s * 0.09, c.y - s * 0.08, s * 0.1, s * 0.045, -18.0, alpha(WHITE, 0.6));
    } else {
        draw_ellipse(c.x - s * 0.09, c.y - s * 0.075, s * 0.12, s * 0.055, -18.0, alpha(hex(0x8A857F), 0.35));
    }
    match u.variant {
        1 => {
            // Taches de mousse sur le dessus.
            for (x, y, r) in [(-0.12, -0.1, 0.045), (-0.03, -0.15, 0.035), (0.06, -0.12, 0.04), (0.14, -0.05, 0.03), (-0.19, -0.02, 0.025)] {
                draw_circle(c.x + x * s, c.y + y * s, r * s, hex(0x7E9A5A));
            }
            for (x, y) in [(-0.13, -0.11), (0.05, -0.13), (-0.04, -0.16)] {
                draw_circle(c.x + x * s, c.y + y * s, s * 0.014, hex(0x9DB878));
            }
        }
        2 => {
            // La fente, d'un bord à l'autre, avec son arête claire.
            let pts = [(-0.06, -0.2), (-0.02, -0.08), (-0.07, 0.02), (0.0, 0.11), (0.02, 0.2)].map(|(x, y)| c + vec2(x, y) * s);
            for w in pts.windows(2) {
                draw_line(w[0].x + s * 0.012, w[0].y, w[1].x + s * 0.012, w[1].y, (s * 0.012).max(1.0), alpha(hex(0x8A857F), 0.7));
                draw_line(w[0].x, w[0].y, w[1].x, w[1].y, (s * 0.03).max(1.5), stroke);
            }
        }
        _ => {}
    }
}

/// La lanterne de pierre (prestige du Jardin) : socle, fût, plateau, foyer allumé, toit aux bords relevés.
fn draw_lantern(c: Vec2, s: f32, t: f32, stroke: Color) {
    let stone = hex(0x8F8A80);
    let roof_c = hex(0x77726A);
    let base = [c + vec2(-0.17, 0.34) * s, c + vec2(0.17, 0.34) * s, c + vec2(0.13, 0.27) * s, c + vec2(-0.13, 0.27) * s];
    let post = quad(c, s, -0.055, 0.08, 0.055, 0.27);
    let deck = [c + vec2(-0.15, 0.08) * s, c + vec2(0.15, 0.08) * s, c + vec2(0.11, 0.02) * s, c + vec2(-0.11, 0.02) * s];
    let fire = quad(c, s, -0.1, -0.13, 0.1, 0.02);
    let roof = [(-0.26, -0.12), (0.26, -0.12), (0.22, -0.165), (0.08, -0.25), (-0.08, -0.25), (-0.22, -0.165)].map(|(x, y)| c + vec2(x, y) * s);
    let top = c + vec2(0.0, -0.285) * s;
    layers(true, stroke, |e, col| {
        fill_convex(&grown(base, e), col(stone));
        fill_convex(&grown(post, e), col(stone));
        fill_convex(&grown(deck, e), col(stone));
        fill_convex(&grown(fire, e), col(stone));
        fill_convex(&grown(roof, e), col(roof_c));
        draw_circle(top.x, top.y, s * 0.04 + e, col(roof_c));
    });
    // La fenêtre du foyer, qui vacille.
    let fl = 0.8 + 0.2 * (t * 9.0).sin() * (t * 5.3).sin();
    fill_convex(&quad(c, s, -0.05, -0.1, 0.05, -0.005), mix(hex(0xF2A93B), hex(0xFFE7A8), fl));
    draw_circle(c.x, c.y - s * 0.05, s * 0.09, alpha(hex(0xFFD27A), 0.2 * fl));
    // Arêtes claires.
    let light = alpha(hex(0xB9B4AA), 0.9);
    let lw = (s * 0.012).max(1.0);
    for (a, b) in [(roof[4], roof[3]), (deck[3], deck[2]), (base[3], base[2])] {
        draw_line(a.x, a.y + lw, b.x, b.y + lw, lw, light);
    }
}

pub const fn hex(v: u32) -> Color {
    rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

// ---------------------------------------------------------------------------------------------------
// Couleurs des régions d'une grille
// ---------------------------------------------------------------------------------------------------

fn lin(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Couleur vue par un deutéranope (matrice de Machado 2009, sévérité maximale), en Lab.
fn deutan_lab(c: Color) -> [f32; 3] {
    let (r, g, b) = (lin(c.r), lin(c.g), lin(c.b));
    let dr = (0.367322 * r + 0.860646 * g - 0.227968 * b).clamp(0.0, 1.0);
    let dg = (0.280085 * r + 0.672501 * g + 0.047413 * b).clamp(0.0, 1.0);
    let db = (-0.011820 * r + 0.042940 * g + 0.968881 * b).clamp(0.0, 1.0);
    lab(dr, dg, db)
}

/// sRGB linéaire → CIE Lab (D65).
fn lab(r: f32, g: f32, b: f32) -> [f32; 3] {
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Couleur de chaque région (indice dans `u.regions`) : on prend les `n` premières couleurs de `u.order`,
/// puis coloriage glouton, la région la plus entourée d'abord, chacune recevant la couleur la plus éloignée
/// (vue par un deutéranope) de ses voisines déjà colorées. Déterministe.
pub fn assign_colors(regions: &[u8], n: usize, u: &Universe) -> Vec<usize> {
    let count = regions.iter().map(|&r| r as usize + 1).max().unwrap_or(0);
    let mut adj = vec![0u32; count];
    for i in 0..n * n {
        let (r, c) = (i / n, i % n);
        for j in [if c + 1 < n { Some(i + 1) } else { None }, if r + 1 < n { Some(i + n) } else { None }].into_iter().flatten() {
            let (a, b) = (regions[i] as usize, regions[j] as usize);
            if a != b {
                adj[a] |= 1 << b;
                adj[b] |= 1 << a;
            }
        }
    }
    let palette: Vec<usize> = u.order.iter().take(count.min(11)).map(|&k| k as usize).collect();
    let labs: Vec<[f32; 3]> = u.regions.iter().map(|&c| deutan_lab(c)).collect();
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&g| (std::cmp::Reverse(adj[g].count_ones()), g));
    let mut out = vec![usize::MAX; count];
    let mut used = vec![false; palette.len()];
    for &g in &order {
        let mut best = None;
        let mut best_d = -1.0f32;
        for (pi, &col) in palette.iter().enumerate() {
            if used[pi] {
                continue;
            }
            let mut d = f32::MAX;
            for h in 0..count {
                if adj[g] & (1 << h) != 0 && out[h] != usize::MAX {
                    d = d.min(dist(labs[col], labs[out[h]]));
                }
            }
            if d > best_d + 0.01 {
                best_d = d;
                best = Some(pi);
            }
        }
        let pi = best.unwrap_or(0);
        used[pi] = true;
        out[g] = palette[pi];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use regions::palette::{contrast, ALL};

    fn h(c: Color) -> u32 {
        let q = |v: f32| (v * 255.0).round() as u32;
        (q(c.r) << 16) | (q(c.g) << 8) | q(c.b)
    }

    /// Les couleurs des univers sont celles du verdict, contrôlées dans `regions::palette`.
    #[test]
    fn colors_follow_the_verdict() {
        assert_eq!(UNIVERSES.len(), SEASONS.len());
        for (u, p) in UNIVERSES.iter().zip(ALL.iter()) {
            assert_eq!(u.regions.map(h), p.colors, "{}", u.id);
            assert_eq!(u.order, p.order, "{}", u.id);
            assert_eq!(h(u.border), p.stroke, "{}", u.id);
            assert_eq!(h(u.cross), p.stroke, "{}", u.id);
            assert_eq!(h(u.accent), p.accent, "{}", u.id);
            assert!(h(u.bg_top) == p.background || h(u.bg_bottom) == p.background, "{}", u.id);
        }
        assert_eq!(by_id("jardin"), 3);
    }

    /// Dans chaque saison, le texte reste lisible sur le fond et sur les panneaux, celui des boutons
    /// principaux sur l'accent ; les 11 couleurs et le trait ne bougent pas.
    #[test]
    fn every_season_stays_readable() {
        for base in UNIVERSES {
            for season in 0..4 {
                for variant in 0..7 {
                    let u = base.dressed(variant, season);
                    let id = format!("{} saison {season}", u.id);
                    assert_eq!(u.regions.map(h), base.regions.map(h), "{id}");
                    assert_eq!(h(u.border), h(base.border), "{id}");
                    assert_eq!(u.variant, variant);
                    for bg in [u.bg_top, u.bg_bottom] {
                        let k = contrast(h(u.ink), h(bg));
                        assert!(k >= 4.5, "{id} : encre sur fond {k:.2}");
                    }
                    let k = contrast(h(u.ink), h(u.panel));
                    assert!(k >= 4.5, "{id} : encre sur panneau {k:.2}");
                    let k = contrast(h(u.on_accent), h(u.accent));
                    assert!(k >= 3.0, "{id} : texte sur accent {k:.2}");
                }
            }
            // Revenir à la saison 0 rend l'habillage d'origine.
            let back = base.dressed(0, 2).dressed(0, 0);
            assert_eq!(h(back.ink), h(base.ink));
            assert_eq!(h(back.bg_top), h(base.bg_top));
            assert_eq!(back.season, 0);
        }
    }

    /// Le contour du galet (#2A2725, plus sombre que le trait du Jardin) tient lui aussi le 3:1.
    #[test]
    fn pebble_outline_contrast() {
        for &c in &ALL[3].colors {
            assert!(contrast(0x2A2725, c) >= 3.0, "{c:06X}");
        }
    }
}
