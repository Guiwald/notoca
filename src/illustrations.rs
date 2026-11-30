#![allow(dead_code)]
//! Illustrations vectorielles du défi du jour (`daily_screen.rs`), dessinées entièrement par le code
//! (formes de `macroquad` et aides de `gfx.rs`, aucun texte, aucune image, aucun état).
//!
//! Chaque jour de la semaine a sa vignette calme qui reflète le profil de `regions::daily::spec`
//! (du petit 6×6 doux du lundi jusqu'au grand 10×10 du samedi, puis les deux variantes du dimanche en
//! alternance : « Deux par ligne » et « Piquants longs »), teintée aux couleurs de la saison.
//! Les jours spéciaux issus de `regions::calendrier` reçoivent une illustration dédiée.
//!
//! Garanties :
//! - Tout est géométriquement rogné à l'intérieur du rectangle arrondi contenu dans `r` : rien ne
//!   déborde jamais de `r`, pas même un nuage, un flocon ou une épaisseur de trait.
//! - Animation douce et lente, intégralement figée sur une image équilibrée quand `calm` vaut `true`.
//! - Aucun rouge saturé qui clignote, et au plus 3 éclats par seconde (WCAG 2.3.1).

use macroquad::prelude::*;

use regions::calendrier::{self, Evenement};
use regions::daily;

use crate::gfx::*;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;
const FRAC_PI_2: f32 = std::f32::consts::FRAC_PI_2;
const FRAC_PI_4: f32 = std::f32::consts::FRAC_PI_4;

/// Cycle de la gerbe douce de la Saint-Sylvestre : 2 bouquets en 1,8 s (~1,11 éclat/s < 3/s).
const NYE_BURST_CYCLE: f32 = 1.8;

// ---------------------------------------------------------------------------------------------------
// Catalogue public : saisons et scènes
// ---------------------------------------------------------------------------------------------------

/// Les quatre saisons qui teintent les vignettes de la semaine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

/// La scène choisie pour un jour donné (jour de la semaine ou jour spécial du calendrier).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    // Les 8 profils de la semaine (`daily::spec`)
    MondaySunrise,
    TuesdayPath,
    WednesdayHills,
    ThursdayForest,
    FridaySea,
    SaturdayMountain,
    SundayTwoHedgehogs,
    SundayLongSpines,
    // Les 15 jours spéciaux (`calendrier.rs` et fêtes du Calendrier vivant)
    Christmas,
    Inocentada,
    NewYearEve,
    Epiphany,
    Valentine,
    Fallas,
    StPatrick,
    Easter,
    AprilFools,
    SantJoan,
    Mocadora,
    Samhain,
    FullMoon,
    Birthday,
    RoundNumber(u32),
}

/// Saison astronomique du jour civil `day` (jours depuis le 1er janvier 1970), d'après `daily::ymd`
/// et les équinoxes/solstices de `calendrier.rs`.
pub fn season_of(day: u32) -> Season {
    let (y, m, _) = daily::ymd(day);
    if (1970..=2999).contains(&y) {
        // Le jour civil à l'heure de Madrid, comme le Calendrier vivant (le jour UT peut différer d'un jour).
        use calendrier::{saison_jour_madrid as jour, Saison};
        let eq_mar = jour(y, Saison::EquinoxeMars);
        let sol_jun = jour(y, Saison::SolsticeJuin);
        let eq_sep = jour(y, Saison::EquinoxeSeptembre);
        let sol_dec = jour(y, Saison::SolsticeDecembre);
        if day < eq_mar {
            Season::Winter
        } else if day < sol_jun {
            Season::Spring
        } else if day < eq_sep {
            Season::Summer
        } else if day < sol_dec {
            Season::Autumn
        } else {
            Season::Winter
        }
    } else {
        match m {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        }
    }
}

/// Détermine la scène du défi du jour `day` (jours depuis 1970).
///
/// Ordre de priorité en cas de rencontre de deux événements le même jour :
/// 1. Jalons brodés uniques de `calendrier::NUMEROS_BRODES` (`#100`, `#365`, `#500`, `#1000`, `#1470`) ;
/// 2. Fêtes nommées du calendrier (avec Pâques prioritaire sur le 1er avril, et Saint-Patrick le 17/3
///    prioritaire sur la semaine des Fallas du 15 au 19/3) ;
/// 3. Autres numéros ronds du défi (multiples de 100 dès `#100`) ;
/// 4. Pleine lune (`calendrier::est_pleine_lune`) ;
/// 5. Vignette du jour de la semaine (et variante du dimanche d'après `daily::spec`).
pub fn scene_of(day: u32) -> Scene {
    let (y, m, d) = daily::ymd(day);

    // 1. Numéros brodés uniques (lot 1 de `calendrier.rs`) : une seule fois dans l'histoire du jeu.
    let ev_noon = calendrier::evenements(day, 720);
    for &e in &ev_noon {
        if let Evenement::NumeroBrode(n) = e {
            return Scene::RoundNumber(n);
        }
    }

    // 2. Fêtes du calendrier (lot 1 + fêtes datées et mobiles).
    if ev_noon.contains(&Evenement::Nadal) {
        return Scene::Christmas;
    }
    if ev_noon.contains(&Evenement::Inocentada) {
        return Scene::Inocentada;
    }
    if calendrier::evenements(day, calendrier::DOUZE_RAISINS_MINUTE).contains(&Evenement::DouzeRaisins) {
        return Scene::NewYearEve;
    }
    if ev_noon.contains(&Evenement::FeveEtBefana) {
        return Scene::Epiphany;
    }
    if m == 11 && d == 30 {
        return Scene::Birthday;
    }
    if (1970..=2999).contains(&y) {
        let easter = calendrier::paques(y);
        if day == easter || (easter > 0 && day == easter - 1) {
            return Scene::Easter;
        }
    }
    if m == 2 && d == 14 {
        return Scene::Valentine;
    }
    if m == 3 && d == 17 {
        return Scene::StPatrick;
    }
    if m == 3 && (15..=19).contains(&d) {
        return Scene::Fallas;
    }
    if m == 4 && d == 1 {
        return Scene::AprilFools;
    }
    if m == 6 && (23..=24).contains(&d) {
        return Scene::SantJoan;
    }
    if m == 10 && d == 9 {
        return Scene::Mocadora;
    }
    if (m == 10 && d == 31) || (m == 11 && d <= 2) {
        return Scene::Samhain;
    }

    // 3. Autres numéros ronds du défi (#200, #300, #400, #600…).
    if day >= daily::DAY0 {
        let n = daily::number(day);
        if n >= 100 && n % 100 == 0 {
            return Scene::RoundNumber(n);
        }
    }

    // 4. Pleine lune.
    if calendrier::est_pleine_lune(day) {
        return Scene::FullMoon;
    }

    // 5. Vignette du jour de la semaine (`daily::spec`).
    weekday_scene(day)
}

fn weekday_scene(day: u32) -> Scene {
    if day >= daily::DAY0 {
        let idx = (day - daily::DAY0) as usize;
        let sp = daily::spec(idx);
        match idx % 7 {
            0 => Scene::MondaySunrise,
            1 => Scene::TuesdayPath,
            2 => Scene::WednesdayHills,
            3 => Scene::ThursdayForest,
            4 => Scene::FridaySea,
            5 => Scene::SaturdayMountain,
            _ if sp.k >= 2 => Scene::SundayTwoHedgehogs,
            _ => Scene::SundayLongSpines,
        }
    } else {
        match daily::weekday(day) {
            0 => Scene::MondaySunrise,
            1 => Scene::TuesdayPath,
            2 => Scene::WednesdayHills,
            3 => Scene::ThursdayForest,
            4 => Scene::FridaySea,
            5 => Scene::SaturdayMountain,
            _ => {
                let week = (day as i64 - daily::DAY0 as i64).div_euclid(7);
                if week.rem_euclid(2) == 0 {
                    Scene::SundayTwoHedgehogs
                } else {
                    Scene::SundayLongSpines
                }
            }
        }
    }
}

/// Dessine l'illustration du défi du jour `day` strictement à l'intérieur du rectangle `r`.
///
/// - `r` : rectangle cible (typiquement environ `560 × 200` dans `daily_screen.rs`), entièrement
///   respecté quelle que soit sa taille ou ses proportions.
/// - `day` : jour civil local (jours depuis le 1er janvier 1970, comme dans `daily.rs`).
/// - `t` : temps continu en secondes pour la petite animation douce.
/// - `calm` : si `true` (Animations réduites), fige l'illustration sur une image calme et équilibrée.
/// - `festive` : faux si le Calendrier vivant est coupé : seulement la vignette du jour de la semaine.
pub fn draw_daily_illustration(r: Rect, day: u32, t: f32, calm: bool, festive: bool) {
    if !r.x.is_finite() || !r.y.is_finite() || !r.w.is_finite() || !r.h.is_finite() || r.w <= 1.0 || r.h <= 1.0 {
        return;
    }
    let time = if calm || !t.is_finite() { 0.0 } else { t };
    let cv = Canvas::new(r);
    let season = season_of(day);
    let pal = SeasonPalette::of(season);
    let scene = if festive { scene_of(day) } else { weekday_scene(day) };
    let (_, _, dom) = daily::ymd(day);

    let dark_sky = match scene {
        Scene::MondaySunrise => {
            scene_monday_sunrise(&cv, &pal, season, day, time);
            false
        }
        Scene::TuesdayPath => {
            scene_tuesday_path(&cv, &pal, season, day, time);
            false
        }
        Scene::WednesdayHills => {
            scene_wednesday_hills(&cv, &pal, season, day, time);
            false
        }
        Scene::ThursdayForest => {
            scene_thursday_forest(&cv, &pal, season, day, time);
            false
        }
        Scene::FridaySea => {
            scene_friday_sea(&cv, &pal, season, day, time);
            false
        }
        Scene::SaturdayMountain => {
            scene_saturday_mountain(&cv, &pal, season, day, time);
            false
        }
        Scene::SundayTwoHedgehogs => {
            scene_sunday_two_hedgehogs(&cv, &pal, season, day, time);
            false
        }
        Scene::SundayLongSpines => {
            scene_sunday_long_spines(&cv, &pal, season, day, time);
            false
        }
        Scene::Christmas => {
            scene_christmas(&cv, day, time);
            true
        }
        Scene::Inocentada => {
            scene_inocentada(&cv, day, time);
            false
        }
        Scene::NewYearEve => {
            scene_new_year_eve(&cv, day, time);
            true
        }
        Scene::Epiphany => {
            scene_epiphany(&cv, day, time);
            true
        }
        Scene::Valentine => {
            scene_valentine(&cv, day, time);
            false
        }
        Scene::Fallas => {
            scene_fallas(&cv, day, dom == 19, time);
            true
        }
        Scene::StPatrick => {
            scene_st_patrick(&cv, day, time);
            false
        }
        Scene::Easter => {
            scene_easter(&cv, day, time);
            false
        }
        Scene::AprilFools => {
            scene_april_fools(&cv, day, time);
            false
        }
        Scene::SantJoan => {
            scene_sant_joan(&cv, day, time);
            true
        }
        Scene::Mocadora => {
            scene_mocadora(&cv, day, time);
            false
        }
        Scene::Samhain => {
            scene_samhain(&cv, day, time);
            true
        }
        Scene::FullMoon => {
            scene_full_moon(&cv, day, time);
            true
        }
        Scene::Birthday => {
            scene_birthday(&cv, day, time);
            false
        }
        Scene::RoundNumber(n) => {
            scene_round_number(&cv, n, season, time);
            true
        }
    };

    cv.draw_frame(dark_sky);
}

// ---------------------------------------------------------------------------------------------------
// Couleurs douces (saisons et fêtes, aucun rouge saturé qui clignote)
// ---------------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct SeasonPalette {
    sky_top: Color,
    sky_mid: Color,
    sky_bot: Color,
    cloud: Color,
    sun: Color,
    sun_halo: Color,
    hill_far: Color,
    hill_mid: Color,
    hill_near: Color,
    foliage_dark: Color,
    foliage_mid: Color,
    foliage_light: Color,
    trunk: Color,
    water_far: Color,
    water_near: Color,
    water_glint: Color,
    path: Color,
    accent_a: Color,
    accent_b: Color,
}

impl SeasonPalette {
    fn of(s: Season) -> Self {
        match s {
            Season::Spring => Self {
                sky_top: rgb(168, 212, 240),
                sky_mid: rgb(206, 232, 247),
                sky_bot: rgb(243, 246, 234),
                cloud: rgb(252, 253, 250),
                sun: rgb(255, 226, 138),
                sun_halo: rgb(255, 240, 186),
                hill_far: rgb(172, 204, 174),
                hill_mid: rgb(142, 188, 132),
                hill_near: rgb(116, 168, 104),
                foliage_dark: rgb(74, 126, 78),
                foliage_mid: rgb(104, 158, 94),
                foliage_light: rgb(156, 200, 124),
                trunk: rgb(118, 86, 62),
                water_far: rgb(114, 174, 204),
                water_near: rgb(88, 152, 186),
                water_glint: rgb(242, 248, 250),
                path: rgb(228, 212, 182),
                accent_a: rgb(242, 178, 194),
                accent_b: rgb(248, 222, 128),
            },
            Season::Summer => Self {
                sky_top: rgb(138, 198, 236),
                sky_mid: rgb(186, 224, 244),
                sky_bot: rgb(244, 242, 218),
                cloud: rgb(255, 253, 246),
                sun: rgb(255, 216, 110),
                sun_halo: rgb(255, 236, 164),
                hill_far: rgb(154, 190, 154),
                hill_mid: rgb(118, 168, 108),
                hill_near: rgb(94, 146, 86),
                foliage_dark: rgb(56, 106, 68),
                foliage_mid: rgb(84, 138, 82),
                foliage_light: rgb(132, 178, 98),
                trunk: rgb(110, 78, 54),
                water_far: rgb(88, 162, 198),
                water_near: rgb(62, 136, 176),
                water_glint: rgb(255, 246, 204),
                path: rgb(232, 212, 168),
                accent_a: rgb(248, 206, 102),
                accent_b: rgb(238, 156, 138),
            },
            Season::Autumn => Self {
                sky_top: rgb(176, 196, 214),
                sky_mid: rgb(222, 214, 204),
                sky_bot: rgb(246, 224, 196),
                cloud: rgb(252, 244, 232),
                sun: rgb(246, 198, 124),
                sun_halo: rgb(250, 222, 172),
                hill_far: rgb(174, 156, 148),
                hill_mid: rgb(178, 142, 102),
                hill_near: rgb(154, 114, 78),
                foliage_dark: rgb(134, 74, 52),
                foliage_mid: rgb(194, 114, 62),
                foliage_light: rgb(228, 172, 82),
                trunk: rgb(96, 68, 52),
                water_far: rgb(120, 148, 172),
                water_near: rgb(92, 122, 148),
                water_glint: rgb(248, 228, 190),
                path: rgb(214, 186, 148),
                accent_a: rgb(214, 112, 74),
                accent_b: rgb(236, 184, 92),
            },
            Season::Winter => Self {
                sky_top: rgb(166, 188, 210),
                sky_mid: rgb(206, 218, 232),
                sky_bot: rgb(238, 236, 238),
                cloud: rgb(246, 249, 252),
                sun: rgb(248, 230, 186),
                sun_halo: rgb(252, 242, 216),
                hill_far: rgb(186, 200, 216),
                hill_mid: rgb(214, 224, 234),
                hill_near: rgb(234, 240, 246),
                foliage_dark: rgb(58, 86, 82),
                foliage_mid: rgb(78, 110, 102),
                foliage_light: rgb(112, 142, 134),
                trunk: rgb(92, 76, 66),
                water_far: rgb(118, 146, 172),
                water_near: rgb(90, 120, 148),
                water_glint: rgb(236, 244, 252),
                path: rgb(206, 206, 214),
                accent_a: rgb(196, 102, 108),
                accent_b: rgb(172, 198, 222),
            },
        }
    }
}

// Couleurs communes (alignées sur `fetes.rs` et `univers.rs`)
const RIM_LIGHT: Color = Color::new(1.0, 0.973, 0.925, 0.62);
const HEDGE_BODY: Color = rgb(146, 106, 80);
const HEDGE_SPINE: Color = rgb(94, 64, 44);
const PORC_BODY: Color = rgb(112, 82, 64);
const PORC_SPINE: Color = rgb(64, 44, 32);
const PORC_TIP: Color = rgb(232, 216, 190);
const HEDGE_FACE: Color = rgb(236, 214, 184);
const HEDGE_INK: Color = rgb(42, 30, 24);
const HEDGE_CHEEK: Color = rgb(234, 146, 152);

const GOLD_BRIGHT: Color = rgb(252, 224, 122);
const GOLD: Color = rgb(232, 182, 58);
const GOLD_DEEP: Color = rgb(168, 118, 30);
const BRONZE_INK: Color = rgb(84, 58, 22);
const RIBBON_WINE: Color = rgb(156, 56, 68);

const NIGHT_TOP: Color = rgb(24, 34, 66);
const NIGHT_MID: Color = rgb(40, 56, 98);
const NIGHT_BOT: Color = rgb(64, 82, 126);

const SNOW_CORE: Color = rgb(252, 253, 255);
const SNOW_SHADE: Color = rgb(210, 222, 236);
const HOLLY_DARK: Color = rgb(34, 88, 56);
const HOLLY_LIGHT: Color = rgb(58, 124, 78);
const BERRY_SOFT: Color = rgb(182, 58, 66);

const PAPER_WHITE: Color = rgb(248, 245, 238);
const PAPER_EDGE: Color = rgb(138, 134, 126);
const PAPER_CREASE: Color = rgb(212, 206, 194);
const PAPER_PENCIL: Color = rgb(94, 98, 114);
const TAPE_CREAM: Color = Color::new(0.95, 0.90, 0.72, 0.74);

const GRAPE_LIGHT: Color = rgb(158, 206, 98);
const GRAPE_MID: Color = rgb(116, 168, 64);
const GRAPE_DARK: Color = rgb(70, 112, 38);
const CLOCK_FACE: Color = rgb(252, 247, 234);
const CLOCK_INK: Color = rgb(44, 48, 72);
const SPARK_CHAMPAGNE: Color = rgb(255, 236, 174);
const SPARK_ICE: Color = rgb(186, 228, 252);
const SPARK_LILAC: Color = rgb(216, 194, 246);

const JEWEL_RUBY: Color = rgb(180, 60, 72);
const JEWEL_SAPPHIRE: Color = rgb(64, 126, 202);
const JEWEL_EMERALD: Color = rgb(56, 152, 94);
const FEVE_CREAM: Color = rgb(245, 232, 204);
const FEVE_GLAZE: Color = rgb(214, 178, 116);
const FEVE_HILUM: Color = rgb(116, 80, 44);

// ---------------------------------------------------------------------------------------------------
// Outils déterministes
// ---------------------------------------------------------------------------------------------------

fn rnd(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x68E3_1DA4;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x >> 8) as f32 / 16_777_216.0
}

fn wrap(v: f32) -> f32 {
    v.rem_euclid(1.0)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

// ---------------------------------------------------------------------------------------------------
// Canevas rogné sur un rectangle arrondi strictement inscrit dans `r`
// ---------------------------------------------------------------------------------------------------

const CORNER_SEGS: usize = 5;
const NUM_PLANES: usize = 4 + 4 * CORNER_SEGS;

/// Canevas sans état qui garantit mathématiquement que chaque polygone, cercle, ellipse ou trait
/// dessiné reste strictement à l'intérieur du rectangle arrondi inscrit dans `r`.
struct Canvas {
    r: Rect,
    rad: f32,
    /// Facteur d'échelle isotrope pour les motifs nommés (`1.0` autour de `560 × 200`).
    sc: f32,
    planes: [(Vec2, Vec2); NUM_PLANES],
}

impl Canvas {
    fn new(r: Rect) -> Self {
        let rad = (r.w.min(r.h) * 0.11).min(22.0).max(0.0);
        let sc = (r.h / 200.0).min(r.w / 340.0).max(0.05);
        let mut planes = [(Vec2::ZERO, Vec2::ZERO); NUM_PLANES];
        // Quatre demi-plans du rectangle `r`.
        planes[0] = (vec2(r.x, r.y), vec2(1.0, 0.0));
        planes[1] = (vec2(r.right(), r.y), vec2(-1.0, 0.0));
        planes[2] = (vec2(r.x, r.y), vec2(0.0, 1.0));
        planes[3] = (vec2(r.x, r.bottom()), vec2(0.0, -1.0));

        // 4 × 5 cordes inscrites dans les quatre coins arrondis.
        let corners = [
            (vec2(r.right() - rad, r.y + rad), -FRAC_PI_2),
            (vec2(r.right() - rad, r.bottom() - rad), 0.0),
            (vec2(r.x + rad, r.bottom() - rad), FRAC_PI_2),
            (vec2(r.x + rad, r.y + rad), PI),
        ];
        let mut idx = 4;
        for (cc, a0) in corners {
            for k in 0..CORNER_SEGS {
                if rad > 0.5 {
                    let t0 = a0 + FRAC_PI_2 * k as f32 / CORNER_SEGS as f32;
                    let t1 = a0 + FRAC_PI_2 * (k + 1) as f32 / CORNER_SEGS as f32;
                    let q0 = cc + vec2(t0.cos(), t0.sin()) * rad;
                    let q1 = cc + vec2(t1.cos(), t1.sin()) * rad;
                    let mid = (q0 + q1) * 0.5;
                    let n = (cc - mid).normalize_or_zero();
                    planes[idx] = (q0, n);
                } else {
                    planes[idx] = planes[0];
                }
                idx += 1;
            }
        }
        Self { r, rad, sc, planes }
    }

    /// Point en coordonnées normalisées `(u, v) ∈ [0, 1] × [0, 1]` de `r`.
    #[inline]
    fn pt(&self, u: f32, v: f32) -> Vec2 {
        vec2(self.r.x + self.r.w * u, self.r.y + self.r.h * v)
    }

    /// Vrai si `p` est strictement à l'intérieur du polygone convexe arrondi inscrit dans `r`.
    fn contains_pt(&self, p: Vec2) -> bool {
        if p.x < self.r.x || p.x > self.r.right() || p.y < self.r.y || p.y > self.r.bottom() {
            return false;
        }
        if self.rad <= 0.5 {
            return true;
        }
        let dx = (self.r.x + self.rad - p.x).max(0.0).max(p.x - (self.r.right() - self.rad));
        let dy = (self.r.y + self.rad - p.y).max(0.0).max(p.y - (self.r.bottom() - self.rad));
        if dx == 0.0 || dy == 0.0 {
            return true;
        }
        let apothem = self.rad * 0.985;
        dx * dx + dy * dy <= apothem * apothem
    }

    fn contains_box(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        self.contains_pt(vec2(x0, y0))
            && self.contains_pt(vec2(x1, y0))
            && self.contains_pt(vec2(x1, y1))
            && self.contains_pt(vec2(x0, y1))
    }

    /// Rogne le polygone convexe `pts` sur le rectangle arrondi par Sutherland–Hodgman.
    fn clip_poly(&self, pts: &[Vec2]) -> Vec<Vec2> {
        let mut cur: Vec<Vec2> = pts.to_vec();
        let mut next: Vec<Vec2> = Vec::with_capacity(pts.len() + 8);
        let active = if self.rad > 0.5 { NUM_PLANES } else { 4 };
        for &(p0, n) in &self.planes[..active] {
            clip_halfplane(&cur, p0, n, &mut next);
            if next.len() < 3 {
                return Vec::new();
            }
            std::mem::swap(&mut cur, &mut next);
        }
        for p in &mut cur {
            p.x = p.x.clamp(self.r.x, self.r.right());
            p.y = p.y.clamp(self.r.y, self.r.bottom());
        }
        cur
    }

    /// Remplit un polygone convexe rogné à l'intérieur du cadre arrondi.
    fn fill_poly(&self, pts: &[Vec2], col: Color) {
        if pts.len() < 3 || col.a <= 0.004 {
            return;
        }
        if pts.iter().all(|&p| self.contains_pt(p)) {
            fill_convex(pts, col);
        } else {
            let clipped = self.clip_poly(pts);
            if clipped.len() >= 3 {
                fill_convex(&clipped, col);
            }
        }
    }

    fn tri(&self, a: Vec2, b: Vec2, c: Vec2, col: Color) {
        if col.a <= 0.004 {
            return;
        }
        if self.contains_pt(a) && self.contains_pt(b) && self.contains_pt(c) {
            draw_triangle(a, b, c, col);
        } else {
            self.fill_poly(&[a, b, c], col);
        }
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        if w <= 0.0 || h <= 0.0 || col.a <= 0.004 {
            return;
        }
        if self.contains_box(x, y, x + w, y + h) {
            draw_rectangle(x, y, w, h, col);
        } else {
            self.fill_poly(&[vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)], col);
        }
    }

    fn circle(&self, c: Vec2, rad: f32, col: Color) {
        if rad <= 0.15 || col.a <= 0.004 {
            return;
        }
        // Rejet rapide hors boîte englobante.
        if c.x + rad < self.r.x || c.x - rad > self.r.right() || c.y + rad < self.r.y || c.y - rad > self.r.bottom() {
            return;
        }
        if self.contains_box(c.x - rad, c.y - rad, c.x + rad, c.y + rad) {
            draw_circle(c.x, c.y, rad, col);
        } else {
            let sides = if rad > 18.0 { 24 } else { 14 };
            let mut pts = Vec::with_capacity(sides);
            for i in 0..sides {
                let a = i as f32 * TAU / sides as f32;
                pts.push(c + vec2(a.cos(), a.sin()) * rad);
            }
            self.fill_poly(&pts, col);
        }
    }

    fn ellipse(&self, c: Vec2, rx: f32, ry: f32, rot_deg: f32, col: Color) {
        if rx <= 0.15 || ry <= 0.15 || col.a <= 0.004 {
            return;
        }
        let mr = rx.max(ry);
        if c.x + mr < self.r.x || c.x - mr > self.r.right() || c.y + mr < self.r.y || c.y - mr > self.r.bottom() {
            return;
        }
        if self.contains_box(c.x - mr, c.y - mr, c.x + mr, c.y + mr) {
            draw_ellipse(c.x, c.y, rx, ry, rot_deg, col);
        } else {
            let sides = if mr > 18.0 { 24 } else { 14 };
            let (sn, cs) = rot_deg.to_radians().sin_cos();
            let mut pts = Vec::with_capacity(sides);
            for i in 0..sides {
                let a = i as f32 * TAU / sides as f32;
                let lx = a.cos() * rx;
                let ly = a.sin() * ry;
                pts.push(c + vec2(lx * cs - ly * sn, lx * sn + ly * cs));
            }
            self.fill_poly(&pts, col);
        }
    }

    /// Segment d'épaisseur `th`, converti en quadrilatère pour être rogné proprement près des bords.
    fn line(&self, a: Vec2, b: Vec2, th: f32, col: Color) {
        if th <= 0.05 || col.a <= 0.004 {
            return;
        }
        let d = b - a;
        let len2 = d.length_squared();
        if len2 < 1e-6 {
            self.circle(a, th * 0.5, col);
            return;
        }
        let dir = d / len2.sqrt();
        let n = vec2(-dir.y, dir.x) * (th * 0.5);
        let quad = [a + n, b + n, b - n, a - n];
        if quad.iter().all(|&p| self.contains_pt(p)) {
            draw_line(a.x, a.y, b.x, b.y, th, col);
        } else {
            self.fill_poly(&quad, col);
        }
    }

    fn capsule(&self, a: Vec2, b: Vec2, r: f32, col: Color) {
        self.line(a, b, r * 2.0, col);
        self.circle(a, r, col);
        self.circle(b, r, col);
    }

    fn circle_lines(&self, c: Vec2, rad: f32, th: f32, col: Color) {
        if rad <= 0.2 || th <= 0.05 || col.a <= 0.004 {
            return;
        }
        let segs = if rad > 20.0 { 28 } else { 18 };
        for i in 0..segs {
            let a0 = i as f32 * TAU / segs as f32;
            let a1 = (i + 1) as f32 * TAU / segs as f32;
            self.line(c + vec2(a0.cos(), a0.sin()) * rad, c + vec2(a1.cos(), a1.sin()) * rad, th, col);
        }
    }

    fn arc_line(&self, c: Vec2, rad: f32, a0: f32, a1: f32, steps: usize, th: f32, col: Color) {
        let n = steps.max(2);
        for i in 0..n {
            let t0 = a0 + (a1 - a0) * i as f32 / n as f32;
            let t1 = a0 + (a1 - a0) * (i + 1) as f32 / n as f32;
            self.line(c + vec2(t0.cos(), t0.sin()) * rad, c + vec2(t1.cos(), t1.sin()) * rad, th, col);
        }
    }

    /// Dégradé vertical à 3 couleurs remplissant tout le cadre arrondi.
    fn sky_3(&self, top: Color, mid: Color, bot: Color) {
        let steps = 18usize;
        for i in 0..steps {
            let a = i as f32 / steps as f32;
            let b = (i + 1) as f32 / steps as f32;
            let m = 0.5 * (a + b);
            let col = if m < 0.5 { mix(top, mid, m * 2.0) } else { mix(mid, bot, (m - 0.5) * 2.0) };
            let y0 = self.r.y + self.r.h * a;
            let y1 = self.r.y + self.r.h * b;
            let y1_pad = if i + 1 < steps { (y1 + 0.7).min(self.r.bottom()) } else { y1 };
            self.rect(self.r.x, y0, self.r.w, y1_pad - y0, col);
        }
    }

    /// Profil de relief continu de gauche à droite (`u ∈ [0, 1]`), rempli jusqu'au bas de `r`.
    fn terrain(&self, steps: usize, col: Color, y_at: impl Fn(f32) -> f32) {
        let n = steps.max(6);
        let bot = self.r.bottom();
        for i in 0..n {
            let u0 = i as f32 / n as f32;
            let u1 = (i + 1) as f32 / n as f32;
            let x0 = self.r.x + self.r.w * u0;
            let x1 = self.r.x + self.r.w * u1;
            let x1_pad = if i + 1 < n { (x1 + 0.6).min(self.r.right()) } else { x1 };
            let y0 = y_at(u0).clamp(self.r.y, bot);
            let y1 = y_at(u1).clamp(self.r.y, bot);
            if y0 >= bot - 0.1 && y1 >= bot - 0.1 {
                continue;
            }
            self.fill_poly(&[vec2(x0, y0), vec2(x1_pad, y1), vec2(x1_pad, bot), vec2(x0, bot)], col);
        }
    }

    /// Bandeau de relief entre deux courbes `y_top(u)` et `y_bot(u)`.
    fn ribbon(&self, steps: usize, col: Color, y_top: impl Fn(f32) -> f32, y_bot: impl Fn(f32) -> f32) {
        let n = steps.max(6);
        for i in 0..n {
            let u0 = i as f32 / n as f32;
            let u1 = (i + 1) as f32 / n as f32;
            let x0 = self.r.x + self.r.w * u0;
            let x1 = self.r.x + self.r.w * u1;
            let x1_pad = if i + 1 < n { (x1 + 0.6).min(self.r.right()) } else { x1 };
            let yt0 = y_top(u0).clamp(self.r.y, self.r.bottom());
            let yt1 = y_top(u1).clamp(self.r.y, self.r.bottom());
            let yb0 = y_bot(u0).clamp(yt0, self.r.bottom());
            let yb1 = y_bot(u1).clamp(yt1, self.r.bottom());
            if yb0 - yt0 < 0.1 && yb1 - yt1 < 0.1 {
                continue;
            }
            self.fill_poly(&[vec2(x0, yt0), vec2(x1_pad, yt1), vec2(x1_pad, yb1), vec2(x0, yb0)], col);
        }
    }

    /// Contour arrondi discret strictement inscrit dans `r`, lisible sur panneau clair ou sombre.
    fn draw_frame(&self, dark_sky: bool) {
        let th = (1.6 * self.sc).clamp(1.1, 2.2);
        let rim = if dark_sky {
            Color::new(1.0, 0.98, 0.94, 0.30)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.38)
        };
        let border = if dark_sky {
            Color::new(0.06, 0.08, 0.16, 0.36)
        } else {
            Color::new(0.14, 0.16, 0.24, 0.18)
        };
        if self.r.w > 14.0 && self.r.h > 14.0 {
            self.stroke_inset_rrect(th * 1.45, th * 0.85, rim);
        }
        self.stroke_inset_rrect(th * 0.5 + 0.2, th, border);
    }

    fn stroke_inset_rrect(&self, inset: f32, th: f32, col: Color) {
        let w = self.r.w - 2.0 * inset;
        let h = self.r.h - 2.0 * inset;
        if w <= 1.0 || h <= 1.0 || col.a <= 0.004 {
            return;
        }
        let x0 = self.r.x + inset;
        let y0 = self.r.y + inset;
        let rad = (self.rad - inset).max(0.0).min(w * 0.5).min(h * 0.5);
        let seg = CORNER_SEGS;
        let mut pts = Vec::with_capacity(4 * (seg + 1));
        let corners = [
            (x0 + w - rad, y0 + rad, -FRAC_PI_2),
            (x0 + w - rad, y0 + h - rad, 0.0),
            (x0 + rad, y0 + h - rad, FRAC_PI_2),
            (x0 + rad, y0 + rad, PI),
        ];
        for (cx, cy, a0) in corners {
            if rad > 0.4 {
                for k in 0..=seg {
                    let a = a0 + FRAC_PI_2 * k as f32 / seg as f32;
                    pts.push(vec2(cx + rad * a.cos(), cy + rad * a.sin()));
                }
            } else {
                pts.push(vec2(cx, cy));
            }
        }
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            if a.distance_squared(b) > 1e-4 {
                draw_line(a.x, a.y, b.x, b.y, th, col);
            }
        }
    }
}

fn clip_halfplane(inp: &[Vec2], p0: Vec2, n: Vec2, out: &mut Vec<Vec2>) {
    out.clear();
    if inp.is_empty() {
        return;
    }
    let mut prev = inp[inp.len() - 1];
    let mut prev_d = (prev - p0).dot(n);
    for &cur in inp {
        let cur_d = (cur - p0).dot(n);
        let prev_in = prev_d >= 0.0;
        let cur_in = cur_d >= 0.0;
        if cur_in {
            if !prev_in {
                let denom = prev_d - cur_d;
                let u = if denom.abs() > 1e-6 { (prev_d / denom).clamp(0.0, 1.0) } else { 0.0 };
                out.push(prev.lerp(cur, u));
            }
            out.push(cur);
        } else if prev_in {
            let denom = prev_d - cur_d;
            let u = if denom.abs() > 1e-6 { (prev_d / denom).clamp(0.0, 1.0) } else { 0.0 };
            out.push(prev.lerp(cur, u));
        }
        prev = cur;
        prev_d = cur_d;
    }
}

// ---------------------------------------------------------------------------------------------------
// Motifs partagés (nuages, astres, végétation, hérissons, éléments de fêtes)
// ---------------------------------------------------------------------------------------------------

fn draw_sparkle4(cv: &Canvas, c: Vec2, r: f32, rot: f32, col: Color) {
    if r <= 0.3 || col.a <= 0.005 {
        return;
    }
    let pts: [Vec2; 8] = std::array::from_fn(|k| {
        let a = rot + k as f32 * FRAC_PI_4;
        c + vec2(a.cos(), a.sin()) * if k % 2 == 0 { r } else { r * 0.26 }
    });
    for k in 0..8 {
        cv.tri(c, pts[k], pts[(k + 1) % 8], col);
    }
}

fn draw_star5(cv: &Canvas, c: Vec2, r: f32, rot: f32, col: Color) {
    if r <= 0.3 || col.a <= 0.005 {
        return;
    }
    let pts: [Vec2; 10] = std::array::from_fn(|i| {
        let a = -FRAC_PI_2 + rot + i as f32 * PI / 5.0;
        c + vec2(a.cos(), a.sin()) * if i % 2 == 0 { r } else { r * 0.44 }
    });
    for i in 0..10 {
        cv.tri(c, pts[i], pts[(i + 1) % 10], col);
    }
}

fn draw_cloud(cv: &Canvas, c: Vec2, s: f32, col: Color) {
    cv.circle(c + vec2(-18.0, 2.0) * s, 11.0 * s, col);
    cv.circle(c + vec2(-5.0, -5.0) * s, 15.0 * s, col);
    cv.circle(c + vec2(11.0, -2.0) * s, 12.5 * s, col);
    cv.circle(c + vec2(22.0, 3.0) * s, 9.0 * s, col);
    cv.rect(c.x - 19.0 * s, c.y + 1.0 * s, 41.0 * s, 11.0 * s, col);
}

fn draw_drifting_clouds(cv: &Canvas, count: u32, y_lo: f32, y_hi: f32, col: Color, seed: u32, time: f32) {
    let margin = 48.0 * cv.sc;
    let span = cv.r.w + 2.0 * margin;
    for k in 0..count {
        let base_u = (k as f32 + 0.3 + 0.45 * rnd(seed + k, 1)) / count as f32;
        let speed = 0.008 + 0.006 * rnd(seed + k, 2);
        let fx = wrap(base_u + time * speed);
        let x = cv.r.x - margin + span * fx;
        let y = cv.r.y + cv.r.h * (y_lo + (y_hi - y_lo) * rnd(seed + k, 3));
        let s = (0.72 + 0.45 * rnd(seed + k, 4)) * cv.sc;
        let a = 0.78 + 0.16 * rnd(seed + k, 5);
        draw_cloud(cv, vec2(x, y), s, alpha(col, a));
    }
}

fn draw_night_stars(cv: &Canvas, count: u32, y_max: f32, seed: u32, time: f32) {
    for k in 0..count {
        let x = cv.r.x + cv.r.w * (0.04 + 0.92 * rnd(seed + k, 11));
        let y = cv.r.y + cv.r.h * (0.06 + (y_max - 0.06).max(0.1) * rnd(seed + k, 12));
        let phase = rnd(seed + k, 13) * TAU;
        // Respiration très lente (période 4,5 à 8 s, zéro clignotement).
        let freq = 0.75 + 0.55 * rnd(seed + k, 14);
        let tw = 0.65 + 0.35 * (time * freq + phase).sin();
        let rad = (1.1 + 1.5 * rnd(seed + k, 15)) * cv.sc;
        let col = if k % 4 == 0 { SPARK_CHAMPAGNE } else { SNOW_CORE };
        if k % 5 == 0 {
            draw_sparkle4(cv, vec2(x, y), rad * 2.1, 0.0, alpha(col, 0.85 * tw));
        } else {
            cv.circle(vec2(x, y), rad, alpha(col, 0.78 * tw));
        }
    }
}

fn draw_bird(cv: &Canvas, c: Vec2, s: f32, flap: f32, col: Color) {
    let th = (1.6 * s).max(1.0);
    let lift = 3.2 * s * flap;
    let l1 = c + vec2(-4.5 * s, -2.5 * s + lift * 0.5);
    let l2 = c + vec2(-9.5 * s, 0.5 * s + lift);
    let r1 = c + vec2(4.5 * s, -2.5 * s + lift * 0.5);
    let r2 = c + vec2(9.5 * s, 0.5 * s + lift);
    cv.line(c, l1, th, col);
    cv.line(l1, l2, th * 0.85, col);
    cv.line(c, r1, th, col);
    cv.line(r1, r2, th * 0.85, col);
}

fn draw_pine(cv: &Canvas, base: Vec2, h: f32, dark: Color, light: Color, trunk: Color, snow: bool, sway: f32) {
    let w = h * 0.42;
    let th = (h * 0.09).max(1.8);
    cv.line(base, base + vec2(sway * 0.2, -h * 0.24), th, trunk);
    let tiers = [(0.18f32, 0.52f32, 1.0f32), (0.40, 0.78, 0.80), (0.62, 1.00, 0.58)];
    for (y0, y1, wf) in tiers {
        let sw0 = sway * y0;
        let sw1 = sway * y1;
        let top = base + vec2(sw1, -h * y1);
        let bl = base + vec2(-w * wf + sw0, -h * y0);
        let br = base + vec2(w * wf + sw0, -h * y0);
        let mid = base + vec2(sw0, -h * y0);
        cv.tri(top, bl, mid, light);
        cv.tri(top, mid, br, dark);
        if snow {
            let cap_l = top.lerp(bl, 0.42);
            let cap_r = top.lerp(br, 0.42);
            let cap_m = top.lerp(mid, 0.34);
            cv.tri(top, cap_l, cap_m, SNOW_CORE);
            cv.tri(top, cap_m, cap_r, SNOW_SHADE);
        }
    }
}

fn draw_round_tree(cv: &Canvas, base: Vec2, h: f32, trunk: Color, dark: Color, mid: Color, light: Color, snow: bool, sway: f32) {
    let top_trunk = base + vec2(sway * 0.4, -h * 0.46);
    cv.capsule(base, top_trunk, (h * 0.055).max(1.4), trunk);
    let cc = base + vec2(sway, -h * 0.64);
    let r = h * 0.30;
    cv.circle(cc + vec2(r * 0.45, r * 0.14), r * 0.72, dark);
    cv.circle(cc + vec2(-r * 0.45, r * 0.16), r * 0.68, mid);
    cv.circle(cc, r, mid);
    cv.circle(cc + vec2(-r * 0.22, -r * 0.20), r * 0.68, light);
    if snow {
        cv.ellipse(cc + vec2(-r * 0.06, -r * 0.68), r * 0.74, r * 0.32, -5.0, SNOW_CORE);
    }
}

fn draw_flower(cv: &Canvas, base: Vec2, s: f32, stem_col: Color, petal_col: Color, sway: f32) {
    let head = base + vec2(sway, -7.5 * s);
    cv.line(base, head, (1.2 * s).max(0.9), stem_col);
    for p in 0..5 {
        let a = p as f32 * TAU / 5.0;
        cv.circle(head + vec2(a.cos(), a.sin()) * (2.6 * s), 1.9 * s, petal_col);
    }
    cv.circle(head, 1.6 * s, rgb(248, 204, 86));
}

fn draw_ambient_season(cv: &Canvas, season: Season, pal: &SeasonPalette, seed: u32, time: f32) {
    match season {
        Season::Winter => {
            draw_gentle_snow(cv, 18, seed, time);
        }
        Season::Spring => {
            for k in 0..7u32 {
                let speed = 0.022 + 0.012 * rnd(seed + k, 31);
                let fx = wrap(rnd(seed + k, 32) + time * speed);
                let fy = wrap(rnd(seed + k, 33) + time * speed * 0.75);
                let p = vec2(
                    cv.r.x + cv.r.w * fx,
                    cv.r.y + cv.r.h * (0.08 + 0.78 * fy) + 6.0 * cv.sc * (time * 1.1 + k as f32).sin(),
                );
                let rot = (time * 28.0 + rnd(seed + k, 34) * 360.0) % 360.0;
                let col = if k % 2 == 0 { pal.accent_a } else { SNOW_CORE };
                cv.ellipse(p, 3.6 * cv.sc, 2.0 * cv.sc, rot, alpha(col, 0.82));
            }
        }
        Season::Autumn => {
            for k in 0..7u32 {
                let speed = 0.018 + 0.012 * rnd(seed + k, 41);
                let fy = wrap(rnd(seed + k, 42) + time * speed);
                let fx = wrap(rnd(seed + k, 43) + time * 0.008);
                let sway = 14.0 * cv.sc * (time * 0.9 + rnd(seed + k, 44) * TAU).sin();
                let p = vec2(cv.r.x + cv.r.w * fx + sway, cv.r.y + cv.r.h * (0.05 + 0.85 * fy));
                let rot = (0.55 * (time * 0.9 + rnd(seed + k, 44) * TAU).cos()).to_degrees();
                let col = if k % 2 == 0 { pal.accent_a } else { pal.accent_b };
                cv.ellipse(p, 4.4 * cv.sc, 2.3 * cv.sc, rot, alpha(col, 0.85));
            }
        }
        Season::Summer => {
            // Quelques brins de lumière / pollen doré qui flottent doucement.
            for k in 0..7u32 {
                let fx = wrap(rnd(seed + k, 51) + time * 0.008);
                let fy = 0.18 + 0.62 * rnd(seed + k, 52);
                let p = vec2(
                    cv.r.x + cv.r.w * fx,
                    cv.r.y + cv.r.h * fy + 5.0 * cv.sc * (time * 0.7 + k as f32 * 1.4).sin(),
                );
                let a = 0.45 + 0.25 * (time * 0.9 + k as f32).sin();
                cv.circle(p, (1.7 + 0.9 * rnd(seed + k, 53)) * cv.sc, alpha(pal.sun_halo, a));
            }
        }
    }
}

fn draw_gentle_snow(cv: &Canvas, count: u32, seed: u32, time: f32) {
    for k in 0..count {
        let speed = 0.025 + 0.018 * rnd(seed + k, 61);
        let fy = wrap(rnd(seed + k, 62) + time * speed);
        let fx = wrap(rnd(seed + k, 63) + time * (rnd(seed + k, 64) - 0.4) * 0.009);
        let sway = 6.0 * cv.sc * (time * 0.8 + rnd(seed + k, 65) * TAU).sin();
        let p = vec2(cv.r.x + cv.r.w * fx + sway, cv.r.y + cv.r.h * fy);
        let rad = (1.6 + 1.8 * rnd(seed + k, 66)) * cv.sc;
        let a = 0.55 + 0.30 * rnd(seed + k, 67);
        cv.circle(p + vec2(0.4, 0.6) * cv.sc, rad + 0.4 * cv.sc, alpha(SNOW_SHADE, 0.45 * a));
        cv.circle(p, rad, alpha(SNOW_CORE, a));
    }
}

/// Un hérisson (ou porc-épic si `long_spines`) dans le style exact de `univers.rs` et `fetes.rs`.
/// `c` est le centre de la silhouette, `s` la taille de référence (~70 à 105 à l'échelle 1).
fn draw_hedgehog(
    cv: &Canvas,
    c: Vec2,
    s: f32,
    facing_right: bool,
    long_spines: bool,
    look_up: bool,
    time: f32,
    phase: f32,
) {
    let dir_x = if facing_right { 1.0f32 } else { -1.0f32 };
    let breathe = 1.0 + 0.022 * (time * TAU / 4.6 + phase).sin();
    let blink = time > 0.0 && wrap((time + phase * 1.7) / 5.4) > 0.97;

    let body_c = if long_spines { PORC_BODY } else { HEDGE_BODY };
    let spine_c = if long_spines { PORC_SPINE } else { HEDGE_SPINE };

    let base_y = c.y + s * 0.16;
    let bc = vec2(c.x - dir_x * s * if long_spines { 0.08 } else { 0.06 }, base_y);
    let (brx, bry) = if long_spines {
        (s * 0.27, s * 0.185 * breathe)
    } else {
        (s * 0.23, s * 0.245 * breathe)
    };
    let head = vec2(c.x + dir_x * s * 0.155, c.y + s * if look_up { 0.03 } else { 0.065 });
    let (hrx, hry) = (s * 0.135, s * 0.105);
    let tip = vec2(c.x + dir_x * s * 0.34, c.y + s * if look_up { 0.01 } else { 0.105 });
    let legs = [
        vec2(c.x - dir_x * s * 0.15, base_y + s * 0.025),
        vec2(c.x + dir_x * s * 0.045, base_y + s * 0.025),
    ];

    // Ombre douce au sol.
    cv.ellipse(vec2(c.x + dir_x * s * 0.01, base_y + s * 0.055), s * 0.34, s * 0.058, 0.0, Color::new(0.05, 0.04, 0.08, 0.22));

    let nsp = if long_spines { 8usize } else { 9usize };
    let spine_len = s * if long_spines { 0.24 } else { 0.12 };
    let spine_w = s * if long_spines { 0.034 } else { 0.052 };

    let spines: Vec<[Vec2; 3]> = (0..nsp)
        .map(|i| {
            let frac = i as f32 / (nsp - 1) as f32;
            let a = PI * (0.96 - if long_spines { 0.58 } else { 0.62 } * frac);
            let d = vec2(dir_x * a.cos(), -a.sin());
            let on = bc + vec2(d.x * brx, d.y * bry);
            let side = vec2(-d.y, d.x) * spine_w;
            let sway = if long_spines {
                0.012 * s * (time * 1.4 + phase + i as f32 * 0.5).sin()
            } else {
                0.0
            };
            let tip_p = on + d * (spine_len * if long_spines { 0.88 + 0.18 * (frac * PI).sin() } else { 1.0 }) + vec2(-d.y, d.x) * sway;
            [on - side, on + side, tip_p]
        })
        .collect();

    // Trois passes (liseré clair, trait sombre, couleurs), fidèle à `univers.rs`.
    let stroke_w = (s * 0.026).clamp(1.2, 2.4);
    let rim_w = stroke_w * 0.75;
    for pass in 0..3 {
        let e = [stroke_w + rim_w, stroke_w, 0.0][pass];
        let col = |base: Color| match pass {
            0 => RIM_LIGHT,
            1 => HEDGE_INK,
            _ => base,
        };
        for &l in &legs {
            cv.ellipse(l, s * 0.052 + e, s * 0.032 + e, 0.0, col(HEDGE_INK));
        }
        for sp in &spines {
            let m = (sp[0] + sp[1] + sp[2]) / 3.0;
            let grow = |p: Vec2| p + (p - m).normalize_or_zero() * e * 1.35;
            cv.tri(grow(sp[0]), grow(sp[1]), grow(sp[2]), col(spine_c));
        }
        // Corps en demi-ellipse.
        let steps = 16;
        let center_b = vec2(bc.x, bc.y + e);
        for k in 0..steps {
            let a0 = PI * k as f32 / steps as f32;
            let a1 = PI * (k + 1) as f32 / steps as f32;
            let p0 = bc + vec2(a0.cos() * (brx + e), -a0.sin() * (bry + e));
            let p1 = bc + vec2(a1.cos() * (brx + e), -a1.sin() * (bry + e));
            cv.tri(center_b, p0, p1, col(body_c));
        }
        cv.rect(bc.x - brx - e, bc.y - 0.5, 2.0 * (brx + e), e + 0.5, col(body_c));
        // Tête et museau.
        cv.ellipse(head, hrx + e, hry + e, 0.0, col(HEDGE_FACE));
        cv.tri(
            vec2(head.x, head.y - hry - e * 0.5),
            vec2(head.x, head.y + hry + e * 0.5),
            tip + vec2(dir_x * e * 1.15, 0.0),
            col(HEDGE_FACE),
        );
    }

    // Pointes crème caractéristiques du porc-épic (« Piquants longs »).
    if long_spines {
        for sp in &spines {
            let a = sp[0].lerp(sp[2], 0.62);
            let b = sp[1].lerp(sp[2], 0.62);
            cv.tri(a, b, sp[2], PORC_TIP);
        }
    }

    // Oreille ronde discrète.
    let ear = vec2(head.x - dir_x * s * 0.07, head.y - s * 0.085);
    cv.circle(ear, s * 0.036, HEDGE_INK);
    cv.circle(ear, s * 0.022, mix(HEDGE_FACE, HEDGE_BODY, 0.35));

    // Museau, œil vif et joue rosée.
    cv.circle(tip, s * 0.034, HEDGE_INK);
    let eye = vec2(head.x + dir_x * s * 0.035, head.y - s * if look_up { 0.035 } else { 0.025 });
    if blink {
        cv.line(eye - vec2(s * 0.028, 0.0), eye + vec2(s * 0.028, 0.0), (s * 0.015).max(1.0), HEDGE_INK);
    } else {
        cv.circle(eye, s * 0.031, HEDGE_INK);
        cv.circle(eye + vec2(dir_x * s * 0.01, -s * 0.01), s * 0.011, WHITE);
    }
    cv.circle(vec2(head.x - dir_x * s * 0.015, head.y + s * 0.04), s * 0.028, alpha(HEDGE_CHEEK, 0.58));
}

fn draw_water_glints(cv: &Canvas, y_top: f32, y_bot: f32, x_center: f32, spread_x: f32, col: Color, count: u32, seed: u32, time: f32) {
    for k in 0..count {
        let f = (k as f32 + 0.5) / count as f32;
        let y = y_top + (y_bot - y_top) * f;
        let drift = 10.0 * cv.sc * (time * 0.85 + k as f32 * 1.15).sin();
        let half_w = (12.0 + 22.0 * (1.0 - f * 0.5) * (0.6 + 0.4 * rnd(seed + k, 71))) * cv.sc;
        let cx = x_center + (rnd(seed + k, 72) - 0.5) * spread_x * (0.5 + 0.9 * f) + drift;
        let a = (0.28 + 0.36 * (1.0 - f * 0.5)) * (0.75 + 0.25 * (time * 1.1 + k as f32 * 0.9).cos());
        let th = (1.6 + 1.1 * f) * cv.sc;
        cv.line(vec2(cx - half_w, y), vec2(cx + half_w, y), th.max(1.0), alpha(col, a));
    }
}

fn draw_maple_leaf_in(cv: &Canvas, c: Vec2, r: f32, rot: f32, col: Color) {
    let dark = shade(col, 0.72);
    let dir = |a: f32| vec2((a + rot).cos(), (a + rot).sin());
    let st = c + dir(FRAC_PI_2) * (r * 0.78);
    cv.line(c, st, (r * 0.09).max(1.0), dark);
    let up = -FRAC_PI_2;
    for (a, l) in [(up, 1.0f32), (up + 0.95, 0.86), (up - 0.95, 0.86), (up + 1.95, 0.55), (up - 1.95, 0.55)] {
        let tip = c + dir(a) * (r * l);
        cv.fill_poly(
            &[
                c,
                c + dir(a - 0.42) * (r * 0.36),
                c + dir(a - 0.20) * (r * l * 0.68),
                tip,
                c + dir(a + 0.20) * (r * l * 0.68),
                c + dir(a + 0.42) * (r * 0.36),
            ],
            col,
        );
        cv.line(c, tip, (r * 0.04).max(0.8), dark);
    }
    cv.circle(c, r * 0.28, col);
}

fn draw_clover(cv: &Canvas, c: Vec2, r: f32, rot: f32, dark: Color, light: Color) {
    let xf = Xf::new(c, rot, r);
    // Petite tige courbée vers le bas.
    let s0 = xf.p(0.0, 0.12);
    let s1 = xf.p(-0.08, 0.68);
    let s2 = xf.p(-0.26, 1.08);
    cv.line(s0, s1, (r * 0.14).max(1.0), dark);
    cv.line(s1, s2, (r * 0.12).max(0.9), dark);
    // Trois folioles en cœur disposées à 120°.
    for k in 0..3 {
        let a = -FRAC_PI_2 + rot + k as f32 * TAU / 3.0;
        let d = vec2(a.cos(), a.sin());
        let n = vec2(-d.y, d.x);
        let tip = c + d * (r * 0.56);
        cv.circle(tip + n * (r * 0.24), r * 0.31, dark);
        cv.circle(tip - n * (r * 0.24), r * 0.31, dark);
        cv.tri(c, tip + n * (r * 0.48), tip - n * (r * 0.48), dark);
        let hi = c + d * (r * 0.52);
        cv.circle(hi + n * (r * 0.20), r * 0.22, light);
        cv.circle(hi - n * (r * 0.20), r * 0.22, light);
        cv.line(c, c + d * (r * 0.55), (r * 0.06).max(0.8), alpha(shade(light, 1.25), 0.7));
    }
}

fn draw_paper_man_in(cv: &Canvas, c: Vec2, s: f32, rot: f32) {
    let xf = Xf::new(c, rot, s);
    let sh_xf = xf.shifted(vec2(0.035, 0.055) * s);
    let ol = 0.026;
    let body_pass = |tr: &Xf, e: f32, col: Color| {
        cv.circle(tr.p(0.0, -0.27), (0.115 + e) * tr.s, col);
        let torso = [
            tr.p(-0.095 - e, -0.17 - e * 0.5),
            tr.p(0.095 + e, -0.17 - e * 0.5),
            tr.p(0.12 + e, 0.13 + e * 0.5),
            tr.p(-0.12 - e, 0.13 + e * 0.5),
        ];
        cv.fill_poly(&torso, col);
        cv.capsule(tr.p(-0.32, -0.09), tr.p(0.32, -0.09), (0.048 + e) * tr.s, col);
        cv.capsule(tr.p(-0.065, 0.10), tr.p(-0.17, 0.36), (0.052 + e) * tr.s, col);
        cv.capsule(tr.p(0.065, 0.10), tr.p(0.17, 0.36), (0.052 + e) * tr.s, col);
    };
    body_pass(&sh_xf, ol * 0.6, Color::new(0.05, 0.06, 0.12, 0.20));
    body_pass(&xf, ol, PAPER_EDGE);
    body_pass(&xf, 0.0, PAPER_WHITE);

    // Pli central et visage au crayon gris.
    cv.line(xf.p(0.0, -0.37), xf.p(0.0, 0.12), (0.012 * s).max(0.9), alpha(PAPER_CREASE, 0.85));
    let pen = alpha(PAPER_PENCIL, 0.84);
    for sx in [-1.0f32, 1.0] {
        cv.circle(xf.p(sx * 0.042, -0.29), (0.016 * s).max(1.0), pen);
    }
    let mth = (0.014 * s).max(1.0);
    cv.line(xf.p(-0.042, -0.235), xf.p(0.0, -0.215), mth, pen);
    cv.line(xf.p(0.0, -0.215), xf.p(0.042, -0.235), mth, pen);

    // Bout de ruban adhésif crème posé de biais.
    let tape_xf = Xf::new(xf.p(0.02, -0.36), rot - 0.32, s);
    let tape = [
        tape_xf.p(-0.11, -0.032),
        tape_xf.p(0.11, -0.032),
        tape_xf.p(0.11, 0.032),
        tape_xf.p(-0.11, 0.032),
    ];
    cv.fill_poly(&tape, TAPE_CREAM);
}

fn draw_paper_fish_in(cv: &Canvas, c: Vec2, s: f32, rot: f32, with_tape: bool) {
    let xf = Xf::new(c, rot, s);
    let sh_xf = xf.shifted(vec2(0.03, 0.05) * s);
    let ol = 0.024;
    const BODY: [(f32, f32); 9] = [
        (0.36, 0.0),
        (0.26, -0.12),
        (0.08, -0.19),
        (-0.10, -0.14),
        (-0.22, -0.04),
        (-0.22, 0.04),
        (-0.10, 0.14),
        (0.08, 0.19),
        (0.26, 0.12),
    ];
    let fish_pass = |tr: &Xf, e: f32, col: Color| {
        cv.tri(tr.p(-0.17 + e * 0.4, 0.0), tr.p(-0.41 - e, -0.19 - e), tr.p(-0.34 - e * 0.5, 0.0), col);
        cv.tri(tr.p(-0.17 + e * 0.4, 0.0), tr.p(-0.34 - e * 0.5, 0.0), tr.p(-0.41 - e, 0.19 + e), col);
        cv.tri(tr.p(0.10 + e * 0.4, -0.16), tr.p(-0.08 - e * 0.6, -0.13), tr.p(-0.10 - e * 0.8, -0.28 - e), col);
        cv.tri(tr.p(0.08 + e * 0.4, 0.16), tr.p(-0.06 - e * 0.6, 0.14), tr.p(-0.08 - e * 0.8, 0.26 + e), col);
        let pts: [Vec2; 9] = std::array::from_fn(|i| {
            let (x, y) = BODY[i];
            let dir = vec2(x - 0.06, y).normalize_or_zero();
            tr.p(x + dir.x * e, y + dir.y * e)
        });
        cv.fill_poly(&pts, col);
    };
    fish_pass(&sh_xf, ol * 0.6, Color::new(0.05, 0.08, 0.16, 0.18));
    fish_pass(&xf, ol, PAPER_EDGE);
    fish_pass(&xf, 0.0, PAPER_WHITE);

    cv.line(xf.p(-0.20, 0.0), xf.p(0.32, 0.0), (0.011 * s).max(0.9), alpha(PAPER_CREASE, 0.78));
    let pen = alpha(PAPER_PENCIL, 0.84);
    let th = (0.014 * s).max(1.0);
    cv.circle(xf.p(0.20, -0.045), (0.022 * s).max(1.2), pen);
    cv.line(xf.p(0.11, -0.09), xf.p(0.08, 0.0), th, pen);
    cv.line(xf.p(0.08, 0.0), xf.p(0.11, 0.09), th, pen);
    cv.line(xf.p(0.32, 0.03), xf.p(0.25, 0.055), th, pen);
    for &(sx, sy) in &[(-0.02f32, -0.045f32), (-0.02, 0.045), (-0.11, 0.0)] {
        cv.line(xf.p(sx + 0.02, sy - 0.04), xf.p(sx - 0.02, sy), th * 0.85, alpha(PAPER_PENCIL, 0.62));
        cv.line(xf.p(sx - 0.02, sy), xf.p(sx + 0.02, sy + 0.04), th * 0.85, alpha(PAPER_PENCIL, 0.62));
    }
    if with_tape {
        let tape_xf = Xf::new(xf.p(0.04, -0.18), rot + 0.28, s);
        let tape = [
            tape_xf.p(-0.11, -0.032),
            tape_xf.p(0.11, -0.032),
            tape_xf.p(0.11, 0.032),
            tape_xf.p(-0.11, 0.032),
        ];
        cv.fill_poly(&tape, TAPE_CREAM);
    }
}

fn draw_crown_in(cv: &Canvas, c: Vec2, s: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    let ol = (s * 0.034).max(1.4);
    cv.ellipse(c + vec2(0.0, 0.24) * s, 0.38 * s, 0.075 * s, 0.0, Color::new(0.04, 0.03, 0.08, 0.24));

    let back_peaks = [
        [p(-0.24, 0.04), p(-0.04, 0.04), p(-0.16, -0.24)],
        [p(0.04, 0.04), p(0.24, 0.04), p(0.16, -0.24)],
    ];
    for tri in back_peaks {
        let ctr = (tri[0] + tri[1] + tri[2]) / 3.0;
        let grow = |q: Vec2| q + (q - ctr).normalize_or_zero() * ol * 1.25;
        cv.tri(grow(tri[0]), grow(tri[1]), grow(tri[2]), BRONZE_INK);
    }
    for tri in back_peaks {
        cv.tri(tri[0], tri[1], tri[2], GOLD_DEEP);
    }

    let crown_pass = |e: f32, col: Color| {
        let base = [
            p(-0.34, 0.22) + vec2(-e, e),
            p(0.34, 0.22) + vec2(e, e),
            p(0.38, -0.02) + vec2(e, -e * 0.4),
            p(-0.38, -0.02) + vec2(-e, -e * 0.4),
        ];
        cv.fill_poly(&base, col);
        let peaks = [
            [p(-0.38, -0.01) + vec2(-e, e * 0.4), p(-0.10, 0.02) + vec2(e * 0.4, e * 0.4), p(-0.37, -0.27) + vec2(-e * 0.7, -e * 1.2)],
            [p(-0.18, 0.02) + vec2(-e * 0.4, e * 0.4), p(0.18, 0.02) + vec2(e * 0.4, e * 0.4), p(0.0, -0.34) + vec2(0.0, -e * 1.3)],
            [p(0.10, 0.02) + vec2(-e * 0.4, e * 0.4), p(0.38, -0.01) + vec2(e, e * 0.4), p(0.37, -0.27) + vec2(e * 0.7, -e * 1.2)],
        ];
        for tri in peaks {
            cv.tri(tri[0], tri[1], tri[2], col);
        }
        for &(tx, ty) in &[(-0.37f32, -0.28f32), (0.0, -0.35), (0.37, -0.28)] {
            cv.circle(p(tx, ty), 0.048 * s + e, col);
        }
    };
    crown_pass(ol, BRONZE_INK);
    crown_pass(0.0, GOLD);

    cv.tri(p(-0.16, 0.02), p(0.0, 0.02), p(0.0, -0.33), GOLD_BRIGHT);
    cv.tri(p(0.0, 0.02), p(0.16, 0.02), p(0.0, -0.33), mix(GOLD, GOLD_DEEP, 0.35));
    cv.tri(p(-0.37, -0.01), p(-0.24, 0.01), p(-0.36, -0.26), GOLD_BRIGHT);
    cv.tri(p(0.24, 0.01), p(0.37, -0.01), p(0.36, -0.26), mix(GOLD, GOLD_DEEP, 0.35));

    cv.fill_poly(&[p(-0.345, 0.05), p(0.345, 0.05), p(0.335, 0.21), p(-0.335, 0.21)], mix(GOLD, GOLD_DEEP, 0.42));
    cv.line(p(-0.35, 0.05), p(0.35, 0.05), (s * 0.024).max(1.1), GOLD_BRIGHT);
    cv.line(p(-0.33, 0.21), p(0.33, 0.21), (s * 0.02).max(1.0), BRONZE_INK);

    for &(tx, ty) in &[(-0.37f32, -0.28f32), (0.0, -0.35), (0.37, -0.28)] {
        cv.circle(p(tx - 0.014, ty - 0.014), 0.018 * s, alpha(WHITE, 0.85));
    }
    for &(jx, jr, col) in &[(-0.20f32, 0.044f32, JEWEL_EMERALD), (0.0, 0.054, JEWEL_RUBY), (0.20, 0.044, JEWEL_SAPPHIRE)] {
        let jp = p(jx, 0.13);
        cv.circle(jp, (jr + 0.014) * s, BRONZE_INK);
        cv.circle(jp, jr * s, col);
        cv.circle(jp - vec2(jr * 0.30, jr * 0.30) * s, jr * 0.30 * s, alpha(WHITE, 0.78));
    }
}

fn draw_feve_in(cv: &Canvas, c: Vec2, s: f32) {
    let xf = Xf::new(c, -0.28, s);
    let ol = 0.042;
    cv.ellipse(c + vec2(0.02, 0.08) * s, 0.29 * s, 0.15 * s, -16.0, Color::new(0.04, 0.03, 0.08, 0.22));
    let bean_pass = |e: f32, col: Color| {
        cv.circle(xf.p(-0.115, 0.015), (0.175 + e) * s, col);
        cv.circle(xf.p(0.125, 0.025), (0.155 + e) * s, col);
        let arch = [
            xf.p(-0.18 - e * 0.5, -0.12 - e * 0.6),
            xf.p(0.0, -0.185 - e),
            xf.p(0.18 + e * 0.5, -0.10 - e * 0.6),
            xf.p(0.12, 0.10 + e * 0.6),
            xf.p(-0.11, 0.10 + e * 0.6),
        ];
        cv.fill_poly(&arch, col);
    };
    bean_pass(ol, BRONZE_INK);
    bean_pass(0.0, FEVE_CREAM);
    cv.circle(xf.p(-0.10, 0.055), 0.13 * s, alpha(FEVE_GLAZE, 0.55));
    cv.circle(xf.p(0.11, 0.060), 0.115 * s, alpha(FEVE_GLAZE, 0.55));
    cv.circle(xf.p(-0.09, -0.015), 0.135 * s, FEVE_CREAM);
    cv.circle(xf.p(0.10, -0.005), 0.118 * s, FEVE_CREAM);
    cv.capsule(xf.p(-0.045, 0.115), xf.p(0.055, 0.115), 0.022 * s, FEVE_HILUM);
    let st = xf.p(0.0, -0.02);
    draw_star5(cv, st, 0.092 * s, 0.0, GOLD_DEEP);
    draw_star5(cv, st, 0.072 * s, 0.0, GOLD_BRIGHT);
    cv.circle(xf.p(-0.13, -0.085), 0.04 * s, alpha(WHITE, 0.85));
}

// ---------------------------------------------------------------------------------------------------
// Les 8 vignettes de la semaine (profils de `daily::spec`, couleurs de saison)
// ---------------------------------------------------------------------------------------------------

/// Lundi (6×6, doux et petit) : un lever de soleil paisible sur un pré calme.
fn scene_monday_sunrise(cv: &Canvas, pal: &SeasonPalette, season: Season, day: u32, time: f32) {
    let dawn_top = mix(pal.sky_top, rgb(212, 198, 224), 0.28);
    let dawn_mid = mix(pal.sky_mid, rgb(248, 214, 186), 0.42);
    let dawn_bot = mix(pal.sky_bot, rgb(252, 226, 178), 0.55);
    cv.sky_3(dawn_top, dawn_mid, dawn_bot);

    // Soleil naissant à l'horizon, halo concentrique et doux rayons lents.
    let sun_c = cv.pt(0.56, 0.64);
    let sun_r = 34.0 * cv.sc;
    let breath = 1.0 + 0.04 * (time * 0.9).sin();
    cv.circle(sun_c, sun_r * 2.4 * breath, alpha(pal.sun_halo, 0.22));
    cv.circle(sun_c, sun_r * 1.65 * breath, alpha(pal.sun_halo, 0.34));
    for k in 0..7 {
        let a = -PI + (k as f32 + 0.5) * PI / 7.0 + 0.04 * (time * 0.45).sin();
        let d = vec2(a.cos(), a.sin());
        let n = vec2(-d.y, d.x);
        let p0 = sun_c + d * (sun_r * 1.08);
        let p1 = sun_c + d * (sun_r * 2.55);
        cv.fill_poly(
            &[p0 - n * (3.0 * cv.sc), p0 + n * (3.0 * cv.sc), p1 + n * (8.5 * cv.sc), p1 - n * (8.5 * cv.sc)],
            alpha(pal.sun_halo, 0.16),
        );
    }
    cv.circle(sun_c, sun_r, pal.sun);
    cv.circle(sun_c - vec2(4.0, 4.0) * cv.sc, sun_r * 0.72, alpha(WHITE, 0.28));

    // Nuages roses d'aube.
    draw_drifting_clouds(cv, 3, 0.14, 0.38, mix(pal.cloud, dawn_bot, 0.22), day.wrapping_mul(3), time);

    // Colline lointaine, mince ruban de brume matinale, puis pré doux au premier plan.
    cv.terrain(34, pal.hill_far, |u| {
        cv.r.y + cv.r.h * (0.64 + 0.055 * (u * PI * 1.35 + 0.4).sin() - 0.03 * (u * PI * 2.4).cos())
    });
    cv.ribbon(
        28,
        alpha(dawn_bot, 0.34),
        |u| cv.r.y + cv.r.h * (0.70 + 0.025 * (u * PI * 2.0 + time * 0.25).sin()),
        |u| cv.r.y + cv.r.h * (0.79 + 0.02 * (u * PI * 1.8).cos()),
    );
    cv.terrain(36, pal.hill_near, |u| {
        cv.r.y + cv.r.h * (0.75 + 0.05 * (u * PI * 1.15 - 0.5).cos() - 0.02 * (u * PI * 2.2).sin())
    });

    // Petit oiseau qui glisse paisiblement dans le matin.
    let bx = wrap(0.24 + time * 0.018);
    let bird_p = cv.pt(0.10 + 0.80 * bx, 0.30 - 0.04 * (bx * PI).sin());
    draw_bird(cv, bird_p, 0.85 * cv.sc, (time * 3.0).sin(), alpha(rgb(96, 86, 98), 0.55));

    // Petites fleurs / touffes d'herbe sur le pré.
    let grass_c = shade(pal.hill_near, 0.78);
    for k in 0..8u32 {
        let u = 0.09 + 0.82 * (k as f32 / 7.0) + 0.03 * (rnd(day + k, 2) - 0.5);
        let y = cv.r.y + cv.r.h * (0.83 + 0.10 * rnd(day + k, 3));
        let sw = 2.0 * cv.sc * (time * 1.2 + k as f32).sin();
        if season != Season::Winter && k % 2 == 0 {
            draw_flower(cv, vec2(cv.r.x + cv.r.w * u, y), 0.9 * cv.sc, grass_c, if k % 4 == 0 { pal.accent_a } else { pal.accent_b }, sw);
        } else {
            let p = vec2(cv.r.x + cv.r.w * u, y);
            cv.line(p, p + vec2(-2.2 * cv.sc + sw, -7.0 * cv.sc), 1.3 * cv.sc, grass_c);
            cv.line(p, p + vec2(2.4 * cv.sc + sw, -6.0 * cv.sc), 1.3 * cv.sc, grass_c);
        }
    }
    draw_ambient_season(cv, season, pal, day + 11, time);
}

/// Mardi (7×7, Squeeze) : un sentier sinueux qui s'ouvre vers l'horizon.
fn scene_tuesday_path(cv: &Canvas, pal: &SeasonPalette, season: Season, day: u32, time: f32) {
    cv.sky_3(pal.sky_top, pal.sky_mid, pal.sky_bot);
    let sun_c = cv.pt(0.78, 0.24);
    cv.circle(sun_c, 28.0 * cv.sc, alpha(pal.sun_halo, 0.30));
    cv.circle(sun_c, 15.0 * cv.sc, pal.sun);
    draw_drifting_clouds(cv, 3, 0.12, 0.34, pal.cloud, day.wrapping_mul(5), time);

    let winter = season == Season::Winter;
    cv.terrain(34, pal.hill_far, |u| {
        cv.r.y + cv.r.h * (0.50 + 0.06 * (u * PI * 1.7 + 0.6).sin())
    });
    cv.terrain(36, pal.hill_mid, |u| {
        cv.r.y + cv.r.h * (0.58 + 0.065 * (u * PI * 1.4 - 0.8).cos())
    });
    cv.terrain(36, pal.hill_near, |u| {
        cv.r.y + cv.r.h * (0.64 + 0.03 * (u * PI * 2.0 + 0.3).sin())
    });

    // Sentier sinueux en perspective du bas vers la crête.
    let segs = 22usize;
    let path_edge = shade(pal.path, 0.84);
    for i in 0..segs {
        let f0 = i as f32 / segs as f32;
        let f1 = (i + 1) as f32 / segs as f32;
        let y0 = cv.r.y + cv.r.h * (0.63 + 0.37 * f0);
        let y1 = cv.r.y + cv.r.h * (0.63 + 0.37 * f1);
        let y1p = if i + 1 < segs { (y1 + 0.6).min(cv.r.bottom()) } else { y1 };
        let cx0 = cv.r.x + cv.r.w * (0.56 - 0.14 * f0 + 0.08 * (f0 * PI * 1.8).sin());
        let cx1 = cv.r.x + cv.r.w * (0.56 - 0.14 * f1 + 0.08 * (f1 * PI * 1.8).sin());
        let hw0 = (3.5 + 32.0 * f0.powf(1.45)) * cv.sc;
        let hw1 = (3.5 + 32.0 * f1.powf(1.45)) * cv.sc;
        cv.fill_poly(&[vec2(cx0 - hw0 - 2.0 * cv.sc, y0), vec2(cx0 + hw0 + 2.0 * cv.sc, y0), vec2(cx1 + hw1 + 2.0 * cv.sc, y1p), vec2(cx1 - hw1 - 2.0 * cv.sc, y1p)], path_edge);
        cv.fill_poly(&[vec2(cx0 - hw0, y0), vec2(cx0 + hw0, y0), vec2(cx1 + hw1, y1p), vec2(cx1 - hw1, y1p)], pal.path);
    }

    // Petits galets calmes le long du sentier.
    for k in 0..5u32 {
        let f = 0.25 + 0.16 * k as f32;
        let side = if k % 2 == 0 { -1.0f32 } else { 1.0 };
        let cx = cv.r.x + cv.r.w * (0.56 - 0.14 * f + 0.08 * (f * PI * 1.8).sin());
        let hw = (4.0 + 32.0 * f.powf(1.45)) * cv.sc;
        let y = cv.r.y + cv.r.h * (0.63 + 0.37 * f);
        cv.ellipse(vec2(cx + side * (hw + 4.0 * cv.sc), y), (3.5 + 2.5 * f) * cv.sc, (2.2 + 1.2 * f) * cv.sc, 0.0, shade(pal.path, 0.72));
    }

    // Deux arbres paisibles qui encadrent le chemin.
    let sway = 2.0 * cv.sc * (time * 0.9).sin();
    draw_round_tree(cv, cv.pt(0.20, 0.67), 56.0 * cv.sc, pal.trunk, pal.foliage_dark, pal.foliage_mid, pal.foliage_light, winter, sway);
    draw_round_tree(cv, cv.pt(0.80, 0.65), 48.0 * cv.sc, pal.trunk, pal.foliage_dark, pal.foliage_mid, pal.foliage_light, winter, -sway * 0.8);
    draw_pine(cv, cv.pt(0.87, 0.68), 38.0 * cv.sc, pal.foliage_dark, pal.foliage_mid, pal.trunk, winter, sway * 0.5);

    // Petites fleurs de bord de sentier.
    if !winter {
        let stem = shade(pal.hill_near, 0.75);
        for &(u, v, alt) in &[(0.12f32, 0.84f32, false), (0.28, 0.88, true), (0.72, 0.86, false), (0.86, 0.82, true)] {
            let sw = 1.8 * cv.sc * (time * 1.3 + u * 8.0).sin();
            draw_flower(cv, cv.pt(u, v), 0.9 * cv.sc, stem, if alt { pal.accent_a } else { pal.accent_b }, sw);
        }
    }
    draw_ambient_season(cv, season, pal, day + 23, time);
}

/// Mercredi (7×7, Pair) : collines étagées en profondeur et silhouettes paisibles.
fn scene_wednesday_hills(cv: &Canvas, pal: &SeasonPalette, season: Season, day: u32, time: f32) {
    cv.sky_3(pal.sky_top, pal.sky_mid, pal.sky_bot);
    let sun_c = cv.pt(0.22, 0.24);
    cv.circle(sun_c, 32.0 * cv.sc, alpha(pal.sun_halo, 0.28));
    cv.circle(sun_c, 16.0 * cv.sc, pal.sun);
    draw_drifting_clouds(cv, 3, 0.10, 0.32, pal.cloud, day.wrapping_mul(7), time);

    let winter = season == Season::Winter;
    // Quatre plans de collines qui montent doucement de gauche à droite.
    let hill_0 = mix(pal.sky_bot, pal.hill_far, 0.55);
    cv.terrain(36, hill_0, |u| {
        cv.r.y + cv.r.h * (0.48 - 0.06 * u + 0.055 * (u * PI * 2.1 + 0.4).sin())
    });
    let hill_far_y = |u: f32| cv.r.y + cv.r.h * (0.58 - 0.04 * u + 0.065 * (u * PI * 1.8 - 0.9).cos());
    cv.terrain(36, pal.hill_far, hill_far_y);

    // Petite maison tranquille et trois cyprès posés sur la crête de la colline du milieu.
    let house = vec2(cv.r.x + cv.r.w * 0.66, hill_far_y(0.66) + 2.0 * cv.sc);
    let hs = cv.sc;
    cv.rect(house.x - 10.0 * hs, house.y - 11.0 * hs, 20.0 * hs, 12.0 * hs, rgb(246, 238, 224));
    cv.tri(house + vec2(-12.5, -10.5) * hs, house + vec2(12.5, -10.5) * hs, house + vec2(0.0, -20.0) * hs, rgb(186, 102, 74));
    cv.rect(house.x - 2.5 * hs, house.y - 6.0 * hs, 5.0 * hs, 6.0 * hs, pal.trunk);
    for dx in [-19.0f32, -14.0, 16.0] {
        let base = house + vec2(dx, 2.0) * hs;
        cv.ellipse(base + vec2(0.0, -10.0) * hs, 3.2 * hs, 11.0 * hs, 0.0, pal.foliage_dark);
    }

    cv.terrain(38, pal.hill_mid, |u| {
        cv.r.y + cv.r.h * (0.68 + 0.06 * (u * PI * 1.5 + 0.2).sin() - 0.03 * u)
    });
    cv.terrain(38, pal.hill_near, |u| {
        cv.r.y + cv.r.h * (0.81 - 0.05 * (u * PI * 1.3 - 0.6).cos() + 0.03 * u)
    });

    // Trois oiseaux qui planent tranquillement dans le ciel.
    for k in 0..3u32 {
        let u = wrap(0.45 + k as f32 * 0.06 + time * 0.015);
        let p = cv.pt(0.12 + 0.76 * u, 0.24 + 0.04 * k as f32 - 0.03 * (u * PI).sin());
        draw_bird(cv, p, (0.78 - 0.08 * k as f32) * cv.sc, (time * 2.8 + k as f32 * 1.1).sin(), alpha(rgb(76, 86, 108), 0.58));
    }

    // Petit bosquet sur la colline de devant à gauche.
    let sway = 1.6 * cv.sc * (time * 0.85).sin();
    draw_round_tree(cv, cv.pt(0.16, 0.80), 42.0 * cv.sc, pal.trunk, pal.foliage_dark, pal.foliage_mid, pal.foliage_light, winter, sway);
    draw_ambient_season(cv, season, pal, day + 31, time);
}

/// Jeudi (8×8, Pair) : une clairière calme dans la forêt, traversée de rais de lumière.
fn scene_thursday_forest(cv: &Canvas, pal: &SeasonPalette, season: Season, day: u32, time: f32) {
    cv.sky_3(pal.sky_top, pal.sky_mid, pal.sky_bot);
    let winter = season == Season::Winter;

    // Lisière lointaine brumeuse.
    let mist_tree = mix(pal.sky_bot, pal.foliage_dark, 0.42);
    cv.terrain(32, mist_tree, |u| {
        cv.r.y + cv.r.h * (0.52 + 0.04 * (u * PI * 5.0).sin().abs())
    });

    // Doux rais de lumière obliques filtrant dans la clairière.
    for k in 0..3 {
        let shift = 5.0 * cv.sc * (time * 0.45 + k as f32 * 1.4).sin();
        let top_x = cv.r.x + cv.r.w * (0.28 + 0.19 * k as f32) + shift;
        let bot_x = top_x + 56.0 * cv.sc;
        let hw = (14.0 + 4.0 * k as f32) * cv.sc;
        let a = 0.13 + 0.04 * (time * 0.6 + k as f32).cos();
        cv.fill_poly(
            &[vec2(top_x - hw * 0.6, cv.r.y), vec2(top_x + hw * 0.6, cv.r.y), vec2(bot_x + hw * 1.3, cv.r.bottom()), vec2(bot_x - hw * 1.3, cv.r.bottom())],
            alpha(pal.sun_halo, a),
        );
    }

    // Plan moyen d'arbres variés (sapins et feuillus).
    let back_dark = mix(pal.sky_bot, pal.foliage_dark, 0.72);
    let back_mid = mix(pal.sky_bot, pal.foliage_mid, 0.72);
    for &(u, h, pine) in &[
        (0.08f32, 74.0f32, true),
        (0.19, 64.0, false),
        (0.31, 68.0, true),
        (0.44, 54.0, true),
        (0.60, 58.0, false),
        (0.73, 72.0, true),
        (0.86, 66.0, false),
        (0.95, 76.0, true),
    ] {
        let base = cv.pt(u, 0.78);
        let sw = 1.4 * cv.sc * (time * 0.75 + u * 9.0).sin();
        if pine {
            draw_pine(cv, base, h * cv.sc, back_dark, back_mid, pal.trunk, winter, sw);
        } else {
            draw_round_tree(cv, base, h * cv.sc, pal.trunk, back_dark, back_mid, pal.foliage_light, winter, sw);
        }
    }

    // Sol de clairière moussu / enneigé.
    cv.terrain(34, pal.hill_near, |u| {
        cv.r.y + cv.r.h * (0.76 + 0.03 * (u * PI * 2.2 + 0.4).sin())
    });

    // Arbres encadrants au premier plan (laissent la clairière lumineuse au centre).
    let sw_l = 2.0 * cv.sc * (time * 0.85).sin();
    let sw_r = 2.0 * cv.sc * (time * 0.85 + 1.5).sin();
    draw_pine(cv, cv.pt(0.09, 0.90), 94.0 * cv.sc, pal.foliage_dark, pal.foliage_mid, pal.trunk, winter, sw_l);
    draw_round_tree(cv, cv.pt(0.23, 0.88), 76.0 * cv.sc, pal.trunk, pal.foliage_dark, pal.foliage_mid, pal.foliage_light, winter, sw_l * 0.7);
    draw_round_tree(cv, cv.pt(0.79, 0.88), 80.0 * cv.sc, pal.trunk, pal.foliage_dark, pal.foliage_mid, pal.foliage_light, winter, sw_r * 0.7);
    draw_pine(cv, cv.pt(0.91, 0.91), 96.0 * cv.sc, pal.foliage_dark, pal.foliage_mid, pal.trunk, winter, sw_r);

    // Deux petits champignons / touffes paisibles dans la clairière.
    if !winter {
        for &(u, v, s) in &[(0.43f32, 0.89f32, 1.0f32), (0.47, 0.91, 0.72), (0.62, 0.88, 0.85)] {
            let p = cv.pt(u, v);
            let k = s * cv.sc;
            cv.rect(p.x - 1.8 * k, p.y - 6.0 * k, 3.6 * k, 6.5 * k, rgb(244, 236, 220));
            cv.ellipse(p + vec2(0.0, -6.5 * k), 6.2 * k, 3.8 * k, 0.0, rgb(194, 98, 76));
            cv.circle(p + vec2(-2.0 * k, -7.2 * k), 1.0 * k, SNOW_CORE);
            cv.circle(p + vec2(2.2 * k, -6.8 * k), 0.9 * k, SNOW_CORE);
        }
    }
    draw_ambient_season(cv, season, pal, day + 43, time);
}

/// Vendredi (9×9, Triple) : vaste horizon marin, petit voilier et phare lointain.
fn scene_friday_sea(cv: &Canvas, pal: &SeasonPalette, season: Season, day: u32, time: f32) {
    let sea_sky_bot = mix(pal.sky_bot, pal.sun_halo, 0.25);
    cv.sky_3(pal.sky_top, pal.sky_mid, sea_sky_bot);

    let sun_c = cv.pt(0.72, 0.30);
    cv.circle(sun_c, 36.0 * cv.sc, alpha(pal.sun_halo, 0.28));
    cv.circle(sun_c, 18.0 * cv.sc, pal.sun);
    draw_drifting_clouds(cv, 3, 0.09, 0.30, pal.cloud, day.wrapping_mul(11), time);

    // Horizon marin.
    let horiz_y = cv.r.y + cv.r.h * 0.50;
    let steps = 10usize;
    for i in 0..steps {
        let a = i as f32 / steps as f32;
        let b = (i + 1) as f32 / steps as f32;
        let y0 = horiz_y + (cv.r.bottom() - horiz_y) * a;
        let y1 = horiz_y + (cv.r.bottom() - horiz_y) * b;
        let y1p = if i + 1 < steps { (y1 + 0.6).min(cv.r.bottom()) } else { y1 };
        cv.rect(cv.r.x, y0, cv.r.w, y1p - y0, mix(pal.water_far, pal.water_near, 0.5 * (a + b)));
    }

    // Petit cap et phare calme sur l'horizon gauche.
    let cape_y = horiz_y + 1.0 * cv.sc;
    cv.fill_poly(
        &[
            vec2(cv.r.x, cape_y + 3.0 * cv.sc),
            cv.pt(0.06, 0.455),
            cv.pt(0.15, 0.465),
            cv.pt(0.22, 0.505),
            vec2(cv.r.x, cape_y + 6.0 * cv.sc),
        ],
        shade(pal.hill_far, 0.85),
    );
    let lh = cv.pt(0.135, 0.465);
    let ls = cv.sc;
    cv.fill_poly(
        &[lh + vec2(-4.5, 0.0) * ls, lh + vec2(4.5, 0.0) * ls, lh + vec2(3.0, -24.0) * ls, lh + vec2(-3.0, -24.0) * ls],
        SNOW_CORE,
    );
    cv.fill_poly(
        &[lh + vec2(-3.8, -8.0) * ls, lh + vec2(3.8, -8.0) * ls, lh + vec2(3.4, -15.0) * ls, lh + vec2(-3.4, -15.0) * ls],
        rgb(188, 76, 72),
    );
    cv.rect(lh.x - 3.6 * ls, lh.y - 28.0 * ls, 7.2 * ls, 4.5 * ls, pal.sun);
    cv.tri(lh + vec2(-4.5, -28.0) * ls, lh + vec2(4.5, -28.0) * ls, lh + vec2(0.0, -33.0) * ls, rgb(188, 76, 72));
    // Doux halo de lanterne (respiration lente, jamais clignotant).
    let lh_glow = 0.20 + 0.08 * (time * 1.1).sin();
    cv.circle(lh + vec2(0.0, -26.0) * ls, 12.0 * ls, alpha(pal.sun_halo, lh_glow));

    // Reflets scintillants doux du soleil sur l'eau.
    draw_water_glints(cv, horiz_y + 8.0 * cv.sc, cv.r.bottom() - 10.0 * cv.sc, sun_c.x, 86.0 * cv.sc, pal.water_glint, 10, day, time);

    // Petit voilier calme au large, qui tangue doucement.
    let boat_x = cv.r.x + cv.r.w * 0.42 + 6.0 * cv.sc * (time * 0.35).sin();
    let boat_y = horiz_y + cv.r.h * 0.19 + 2.2 * cv.sc * (time * 1.35).sin();
    let rock = 0.055 * (time * 1.35 + 0.4).cos();
    let bxf = Xf::new(vec2(boat_x, boat_y), rock, cv.sc);
    // Reflet discret dans l'eau.
    cv.ellipse(vec2(boat_x, boat_y + 10.0 * cv.sc), 22.0 * cv.sc, 4.0 * cv.sc, 0.0, alpha(shade(pal.water_near, 0.72), 0.38));
    // Mât et deux voiles crème.
    cv.line(bxf.p(0.0, 2.0), bxf.p(0.0, -34.0), 2.0 * cv.sc, pal.trunk);
    cv.tri(bxf.p(1.5, -32.0), bxf.p(1.5, -5.0), bxf.p(20.0, -6.0), SNOW_CORE);
    cv.tri(bxf.p(-1.5, -27.0), bxf.p(-1.5, -6.0), bxf.p(-14.0, -7.0), mix(SNOW_CORE, pal.sun_halo, 0.25));
    // Coque bois.
    cv.fill_poly(&[bxf.p(-19.0, -2.0), bxf.p(21.0, -2.0), bxf.p(15.0, 7.0), bxf.p(-14.0, 7.0)], rgb(144, 86, 62));
    cv.line(bxf.p(-18.0, 0.5), bxf.p(20.0, 0.5), 1.4 * cv.sc, SNOW_CORE);

    // Deux houles douces superposées au premier plan.
    let wave1 = mix(pal.water_near, pal.water_far, 0.25);
    let wave2 = shade(pal.water_near, 0.86);
    cv.terrain(40, alpha(wave1, 0.72), |u| {
        cv.r.y + cv.r.h * (0.76 + 0.025 * (u * TAU * 2.2 - time * 0.9).sin())
    });
    cv.terrain(40, alpha(wave2, 0.85), |u| {
        cv.r.y + cv.r.h * (0.86 + 0.022 * (u * TAU * 2.6 + time * 0.75).cos())
    });

    // Deux mouettes planant au loin.
    for k in 0..2u32 {
        let u = wrap(0.28 + k as f32 * 0.14 + time * 0.016);
        let p = cv.pt(0.14 + 0.72 * u, 0.20 + 0.06 * k as f32 + 0.02 * (time * 1.4 + k as f32).sin());
        draw_bird(cv, p, (0.95 - 0.15 * k as f32) * cv.sc, (time * 3.1 + k as f32 * 1.4).sin(), alpha(rgb(64, 82, 108), 0.62));
    }
    if season == Season::Winter {
        draw_gentle_snow(cv, 14, day + 55, time);
    }
}

/// Samedi (10×10, Triple) : grande chaîne de montagnes enneigées et lac alpin calme.
fn scene_saturday_mountain(cv: &Canvas, pal: &SeasonPalette, season: Season, day: u32, time: f32) {
    cv.sky_3(pal.sky_top, pal.sky_mid, pal.sky_bot);
    let sun_c = cv.pt(0.24, 0.22);
    cv.circle(sun_c, 34.0 * cv.sc, alpha(pal.sun_halo, 0.26));
    cv.circle(sun_c, 16.0 * cv.sc, pal.sun);
    draw_drifting_clouds(cv, 3, 0.08, 0.26, pal.cloud, day.wrapping_mul(13), time);

    let lake_y = cv.r.y + cv.r.h * 0.76;
    let winter = season == Season::Winter;
    let rock_far = mix(pal.sky_top, rgb(124, 138, 162), 0.58);
    let rock_lit = match season {
        Season::Autumn => rgb(156, 142, 144),
        Season::Winter => rgb(158, 174, 194),
        _ => rgb(132, 150, 170),
    };
    let rock_sh = shade(rock_lit, 0.76);
    let snow_ratio = if winter { 0.56 } else { 0.34 };

    // Chaîne lointaine.
    let draw_peak = |u_peak: f32, v_peak: f32, half_u: f32, lit: Color, dark: Color, snow: f32| {
        let apex = cv.pt(u_peak, v_peak);
        let bl = vec2(cv.r.x + cv.r.w * (u_peak - half_u), lake_y + 2.0 * cv.sc);
        let br = vec2(cv.r.x + cv.r.w * (u_peak + half_u), lake_y + 2.0 * cv.sc);
        let ridge = vec2(apex.x + half_u * cv.r.w * 0.10, lake_y + 2.0 * cv.sc);
        cv.tri(apex, bl, ridge, lit);
        cv.tri(apex, ridge, br, dark);
        if snow > 0.05 {
            let sl = apex.lerp(bl, snow);
            let sr = apex.lerp(br, snow);
            let sm = apex.lerp(ridge, snow * 0.86);
            let zig_l = sl.lerp(sm, 0.5) + vec2(0.0, 5.0 * cv.sc);
            let zig_r = sm.lerp(sr, 0.5) + vec2(0.0, 4.0 * cv.sc);
            cv.tri(apex, sl, zig_l, SNOW_CORE);
            cv.tri(apex, zig_l, sm, SNOW_CORE);
            cv.tri(apex, sm, zig_r, SNOW_SHADE);
            cv.tri(apex, zig_r, sr, SNOW_SHADE);
        }
    };

    draw_peak(0.24, 0.30, 0.26, mix(rock_far, pal.sky_bot, 0.25), rock_far, snow_ratio * 0.8);
    draw_peak(0.78, 0.26, 0.28, mix(rock_far, pal.sky_bot, 0.20), rock_far, snow_ratio * 0.85);

    // Écharpe de nuage lent passant devant les pics lointains.
    let mist_u = wrap(0.38 + time * 0.007);
    draw_cloud(cv, cv.pt(-0.08 + 1.16 * mist_u, 0.45), 0.9 * cv.sc, alpha(pal.cloud, 0.45));

    // Trois sommets principaux majestueux.
    draw_peak(0.14, 0.40, 0.22, rock_lit, rock_sh, snow_ratio);
    draw_peak(0.50, 0.16, 0.27, mix(rock_lit, pal.sun_halo, 0.14), rock_sh, snow_ratio + 0.06);
    draw_peak(0.86, 0.38, 0.24, rock_lit, rock_sh, snow_ratio);

    // Lac alpin calme au pied des cimes, reflétant le sommet central.
    cv.rect(cv.r.x, lake_y, cv.r.w, cv.r.bottom() - lake_y, mix(pal.water_far, pal.sky_mid, 0.22));
    // Reflet inversé pâle du pic central dans le lac.
    cv.tri(
        vec2(cv.r.x + cv.r.w * 0.32, lake_y),
        vec2(cv.r.x + cv.r.w * 0.68, lake_y),
        vec2(cv.r.x + cv.r.w * 0.50, cv.r.bottom() - 4.0 * cv.sc),
        alpha(SNOW_CORE, 0.22),
    );
    draw_water_glints(cv, lake_y + 4.0 * cv.sc, cv.r.bottom() - 5.0 * cv.sc, cv.r.center().x, cv.r.w * 0.58, pal.water_glint, 7, day + 3, time);

    // Rives latérales et petits sapins alpins.
    cv.fill_poly(&[vec2(cv.r.x, lake_y - 2.0 * cv.sc), cv.pt(0.23, 0.77), cv.pt(0.17, 0.85), vec2(cv.r.x, cv.r.y + cv.r.h * 0.86)], pal.hill_near);
    cv.fill_poly(&[vec2(cv.r.right(), lake_y - 2.0 * cv.sc), cv.pt(0.77, 0.77), cv.pt(0.83, 0.85), vec2(cv.r.right(), cv.r.y + cv.r.h * 0.86)], pal.hill_near);
    for &(u, h) in &[(0.06f32, 34.0f32), (0.12, 26.0), (0.17, 20.0), (0.83, 22.0), (0.89, 28.0), (0.94, 35.0)] {
        draw_pine(cv, vec2(cv.r.x + cv.r.w * u, lake_y + 3.0 * cv.sc), h * cv.sc, pal.foliage_dark, pal.foliage_mid, pal.trunk, winter, 0.0);
    }
    draw_ambient_season(cv, season, pal, day + 67, time);
}

/// Dimanche semaine paire (9×9, « Deux par ligne ») : deux hérissons côte à côte, sans se toucher.
fn scene_sunday_two_hedgehogs(cv: &Canvas, pal: &SeasonPalette, season: Season, day: u32, time: f32) {
    cv.sky_3(pal.sky_top, pal.sky_mid, pal.sky_bot);
    let sun_c = cv.pt(0.50, 0.22);
    cv.circle(sun_c, 34.0 * cv.sc, alpha(pal.sun_halo, 0.30));
    cv.circle(sun_c, 16.0 * cv.sc, pal.sun);
    draw_drifting_clouds(cv, 2, 0.14, 0.30, pal.cloud, day.wrapping_mul(17), time);

    let winter = season == Season::Winter;
    cv.terrain(34, pal.hill_far, |u| {
        cv.r.y + cv.r.h * (0.56 + 0.045 * (u * PI * 1.6 + 0.4).sin())
    });
    cv.terrain(36, pal.hill_mid, |u| {
        cv.r.y + cv.r.h * (0.68 + 0.03 * (u * PI * 2.0 - 0.5).cos())
    });
    cv.terrain(36, pal.hill_near, |u| {
        cv.r.y + cv.r.h * (0.77 + 0.018 * (u * PI * 1.4).sin())
    });

    // Deux petits arbres discrets aux extrémités (écho au « ×2 »).
    let sw = 1.6 * cv.sc * (time * 0.9).sin();
    draw_round_tree(cv, cv.pt(0.11, 0.78), 52.0 * cv.sc, pal.trunk, pal.foliage_dark, pal.foliage_mid, pal.foliage_light, winter, sw);
    draw_round_tree(cv, cv.pt(0.89, 0.78), 52.0 * cv.sc, pal.trunk, pal.foliage_dark, pal.foliage_mid, pal.foliage_light, winter, -sw);

    // Deux fleurs jumelles dans l'espace libre au centre (rappel que les deux hérissons ne se touchent pas).
    let stem = shade(pal.hill_near, 0.74);
    for &(u, col) in &[(0.485f32, pal.accent_a), (0.515, pal.accent_b)] {
        let fsw = 1.6 * cv.sc * (time * 1.3 + u * 12.0).sin();
        draw_flower(cv, cv.pt(u, 0.84), 0.95 * cv.sc, stem, col, fsw);
    }

    // Les deux hérissons sur la même ligne d'herbe, nettement séparés (Notoca!).
    let hs = 88.0 * cv.sc;
    draw_hedgehog(cv, cv.pt(0.34, 0.67), hs, true, false, false, time, 0.0);
    draw_hedgehog(cv, cv.pt(0.66, 0.67), hs, false, false, false, time, 1.9);

    draw_ambient_season(cv, season, pal, day + 79, time);
}

/// Dimanche semaine impaire (9×9, « Piquants longs ») : le porc-épic fier sur sa butte de saison.
fn scene_sunday_long_spines(cv: &Canvas, pal: &SeasonPalette, season: Season, day: u32, time: f32) {
    let warm_bot = mix(pal.sky_bot, pal.sun_halo, 0.25);
    cv.sky_3(pal.sky_top, pal.sky_mid, warm_bot);
    let sun_c = cv.pt(0.76, 0.24);
    cv.circle(sun_c, 32.0 * cv.sc, alpha(pal.sun_halo, 0.28));
    cv.circle(sun_c, 15.0 * cv.sc, pal.sun);
    draw_drifting_clouds(cv, 3, 0.12, 0.32, pal.cloud, day.wrapping_mul(19), time);

    let winter = season == Season::Winter;
    cv.terrain(34, pal.hill_far, |u| {
        cv.r.y + cv.r.h * (0.58 + 0.05 * (u * PI * 1.5 - 0.3).sin())
    });
    // Butte centrale qui met en majesté le porc-épic.
    cv.terrain(36, pal.hill_near, |u| {
        let d = (u - 0.50) * 2.0;
        cv.r.y + cv.r.h * (0.72 + 0.11 * (d * d).min(1.0))
    });

    // Petits sapins lointains sur les flancs.
    let sw = 1.4 * cv.sc * (time * 0.8).sin();
    draw_pine(cv, cv.pt(0.14, 0.80), 46.0 * cv.sc, pal.foliage_dark, pal.foliage_mid, pal.trunk, winter, sw);
    draw_pine(cv, cv.pt(0.22, 0.81), 34.0 * cv.sc, pal.foliage_dark, pal.foliage_mid, pal.trunk, winter, -sw * 0.6);
    draw_pine(cv, cv.pt(0.84, 0.80), 48.0 * cv.sc, pal.foliage_dark, pal.foliage_mid, pal.trunk, winter, -sw);

    // Hauts brins d'herbe élancés qui font écho aux longs piquants.
    let blade_c = shade(pal.hill_near, 0.72);
    for &(u, v, h) in &[(0.31f32, 0.84f32, 16.0f32), (0.33, 0.86, 12.0), (0.68, 0.85, 15.0), (0.71, 0.87, 11.0)] {
        let p = cv.pt(u, v);
        let bsw = 2.2 * cv.sc * (time * 1.1 + u * 10.0).sin();
        cv.line(p, p + vec2(bsw - 2.0 * cv.sc, -h * cv.sc), 1.6 * cv.sc, blade_c);
        cv.line(p, p + vec2(bsw + 3.0 * cv.sc, -h * 0.82 * cv.sc), 1.4 * cv.sc, blade_c);
    }

    // Le grand porc-épic aux piquants longs.
    draw_hedgehog(cv, cv.pt(0.50, 0.61), 108.0 * cv.sc, true, true, false, time, 0.4);
    draw_ambient_season(cv, season, pal, day + 89, time);
}

// ---------------------------------------------------------------------------------------------------
// Les 15 jours spéciaux (`calendrier.rs` et fêtes du Calendrier vivant)
// ---------------------------------------------------------------------------------------------------

/// 1. Noël / Nadal (24–26 décembre) : nuit neigeuse, sapin décoré, étoile dorée et houx.
fn scene_christmas(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(20, 32, 62), rgb(34, 52, 92), rgb(58, 78, 118));
    draw_night_stars(cv, 20, 0.64, day + 101, time);

    // Collines enneigées douces.
    cv.terrain(34, rgb(188, 204, 224), |u| {
        cv.r.y + cv.r.h * (0.70 + 0.05 * (u * PI * 1.6 + 0.3).sin())
    });
    cv.terrain(36, SNOW_CORE, |u| {
        cv.r.y + cv.r.h * (0.78 + 0.04 * (u * PI * 1.3 - 0.7).cos())
    });

    // Petits sapins lointains enneigés sur les côtés.
    for &(u, v, h) in &[(0.14f32, 0.81f32, 46.0f32), (0.24, 0.80, 34.0), (0.78, 0.80, 36.0), (0.87, 0.82, 48.0)] {
        draw_pine(cv, cv.pt(u, v), h * cv.sc, rgb(32, 66, 62), rgb(48, 92, 82), rgb(82, 58, 44), true, 0.0);
    }

    // Grand sapin de Noël central.
    let base = cv.pt(0.50, 0.87);
    let h = 128.0 * cv.sc;
    let w = 54.0 * cv.sc;
    cv.ellipse(base + vec2(0.0, 2.0 * cv.sc), 42.0 * cv.sc, 6.0 * cv.sc, 0.0, alpha(rgb(96, 118, 150), 0.35));
    cv.rect(base.x - 7.5 * cv.sc, base.y - 20.0 * cv.sc, 15.0 * cv.sc, 21.0 * cv.sc, rgb(104, 68, 44));

    let tiers = [
        (0.14f32, 0.48f32, 1.00f32),
        (0.34, 0.68, 0.82),
        (0.54, 0.86, 0.62),
        (0.72, 1.00, 0.42),
    ];
    for (y0, y1, wf) in tiers {
        let top = base + vec2(0.0, -h * y1);
        let bl = base + vec2(-w * wf, -h * y0);
        let br = base + vec2(w * wf, -h * y0);
        let mid = base + vec2(0.0, -h * y0);
        cv.tri(top, bl, mid, HOLLY_LIGHT);
        cv.tri(top, mid, br, HOLLY_DARK);
    }

    // Guirlandes dorées en feston.
    for &(y0, y1, hw) in &[(0.32f32, 0.25f32, 0.72f32), (0.54, 0.46, 0.56), (0.74, 0.67, 0.38)] {
        let p0 = base + vec2(-w * hw, -h * y0);
        let p1 = base + vec2(w * hw, -h * y1);
        let segs = 8usize;
        for i in 0..segs {
            let f0 = i as f32 / segs as f32;
            let f1 = (i + 1) as f32 / segs as f32;
            let a = p0.lerp(p1, f0) + vec2(0.0, 5.5 * cv.sc * (f0 * PI).sin());
            let b = p0.lerp(p1, f1) + vec2(0.0, 5.5 * cv.sc * (f1 * PI).sin());
            cv.line(a, b, 1.8 * cv.sc, alpha(GOLD_BRIGHT, 0.82));
        }
    }

    // Boules douces (or, baie douce, bleu glacé — jamais de clignotement).
    let baubles = [
        (-0.36f32, 0.26f32, BERRY_SOFT),
        (0.28, 0.24, GOLD),
        (-0.04, 0.36, SPARK_ICE),
        (0.32, 0.45, BERRY_SOFT),
        (-0.28, 0.50, GOLD_BRIGHT),
        (0.08, 0.60, SPARK_ICE),
        (-0.18, 0.68, BERRY_SOFT),
        (0.14, 0.78, GOLD),
    ];
    for (bx, by, col) in baubles {
        let bp = base + vec2(w * bx, -h * by);
        let br = 4.2 * cv.sc;
        cv.circle(bp, br + 0.8 * cv.sc, alpha(HOLLY_DARK, 0.7));
        cv.circle(bp, br, col);
        cv.circle(bp - vec2(1.2, 1.2) * cv.sc, br * 0.32, alpha(WHITE, 0.72));
    }

    // Étoile dorée au sommet avec halo respirant doucement.
    let star_p = base + vec2(0.0, -h - 6.0 * cv.sc);
    let glow = 0.24 + 0.08 * (time * 1.2).sin();
    cv.circle(star_p, 19.0 * cv.sc, alpha(GOLD_BRIGHT, glow));
    draw_star5(cv, star_p, 11.5 * cv.sc, 0.0, GOLD_DEEP);
    draw_star5(cv, star_p, 9.5 * cv.sc, 0.0, GOLD_BRIGHT);

    // Deux discrets brins de houx posés sur la neige au pied de la scène (clin d'œil à `fetes.rs`).
    for (u, sx) in [(0.30f32, -1.0f32), (0.70, 1.0)] {
        let hc = cv.pt(u, 0.90);
        let s = cv.sc;
        for ang in [-0.45f32, 0.45] {
            let d = vec2(sx * ang.cos(), ang.sin() - 0.15).normalize_or_zero();
            let n = vec2(-d.y, d.x);
            let tip = hc + d * (18.0 * s);
            let mid = hc.lerp(tip, 0.5);
            cv.fill_poly(&[hc, mid + n * (5.0 * s), tip, mid - n * (5.0 * s)], HOLLY_DARK);
            cv.tri(hc, mid + n * (4.2 * s), tip, HOLLY_LIGHT);
        }
        for &(bx, by) in &[(-2.6f32, 1.0f32), (2.6, 1.2), (0.0, -2.0)] {
            let bp = hc + vec2(bx, by) * s;
            cv.circle(bp, 3.1 * s, HOLLY_DARK);
            cv.circle(bp, 2.3 * s, BERRY_SOFT);
            cv.circle(bp - vec2(0.7, 0.7) * s, 0.8 * s, alpha(WHITE, 0.7));
        }
    }

    // Neige fine qui tombe doucement.
    draw_gentle_snow(cv, 28, day + 107, time);
}

/// 2. Inocentada (28 décembre) : ciel hivernal doux et bonhomme de papier blanc (« monigote »).
fn scene_inocentada(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(180, 198, 220), rgb(212, 224, 236), rgb(238, 238, 240));
    draw_drifting_clouds(cv, 2, 0.14, 0.34, SNOW_CORE, day + 201, time);

    cv.terrain(34, rgb(214, 224, 236), |u| {
        cv.r.y + cv.r.h * (0.72 + 0.04 * (u * PI * 1.5 + 0.4).sin())
    });
    cv.terrain(36, rgb(236, 241, 246), |u| {
        cv.r.y + cv.r.h * (0.81 + 0.03 * (u * PI * 1.8 - 0.4).cos())
    });

    // Petits confettis de papier découpé oscillant doucement.
    let confetti_cols = [PAPER_WHITE, rgb(184, 206, 228), rgb(238, 206, 152), rgb(216, 178, 198)];
    for k in 0..10u32 {
        let fx = 0.08 + 0.84 * rnd(day + k, 211);
        let fy = wrap(rnd(day + k, 212) + time * (0.02 + 0.012 * rnd(day + k, 213)));
        let p = cv.pt(fx, 0.08 + 0.72 * fy) + vec2(6.0 * cv.sc * (time * 1.1 + k as f32).sin(), 0.0);
        let rot = (time * 24.0 + rnd(day + k, 214) * 180.0) % 360.0;
        cv.ellipse(p, 4.2 * cv.sc, 2.2 * cv.sc, rot, alpha(confetti_cols[k as usize % 4], 0.85));
    }

    // Petit hérisson surpris à gauche.
    draw_hedgehog(cv, cv.pt(0.31, 0.68), 84.0 * cv.sc, true, false, true, time, 0.3);

    // Le grand bonhomme de papier blanc découpé collé de travers à droite, léger frémissement.
    let flutter = 0.035 * (time * 1.6).sin();
    let bob = 2.0 * cv.sc * (time * 1.2).cos();
    draw_paper_man_in(cv, cv.pt(0.62, 0.47) + vec2(0.0, bob), 134.0 * cv.sc, 0.20 + flutter);
}

/// 3. Saint-Sylvestre (31 décembre) : horloge de minuit, douze raisins et gerbe douce (< 2 éclats/s).
fn scene_new_year_eve(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(22, 28, 58), rgb(40, 44, 84), rgb(74, 62, 98));
    draw_night_stars(cv, 22, 0.78, day + 301, time);

    // Silhouette douce de collines/toits en bas.
    cv.terrain(32, rgb(28, 32, 54), |u| {
        cv.r.y + cv.r.h * (0.86 + 0.03 * (u * PI * 2.2 + 0.5).sin())
    });

    // Deux gerbes lentes et douces de part et d'autre (2 bouquets en 1,8 s = 1,11 éclat/s < 3/s).
    let spots = [
        (cv.pt(0.21, 0.38), SPARK_CHAMPAGNE, 0.0f32),
        (cv.pt(0.79, 0.36), SPARK_ICE, 0.9f32),
    ];
    let max_rad = 44.0 * cv.sc;
    let ph = time.rem_euclid(NYE_BURST_CYCLE);
    for (b, (o, col, t0)) in spots.into_iter().enumerate() {
        // À `time == 0.0` (mode calme), les deux bouquets s'affichent figés en plein épanouissement.
        let k = if time == 0.0 {
            if b == 0 { 0.48 } else { 0.62 }
        } else {
            let mut age = ph - t0;
            if age < 0.0 {
                age += NYE_BURST_CYCLE;
            }
            let life = 1.15f32;
            if age >= life {
                continue;
            }
            age / life
        };
        let env = (k / 0.18).min(1.0) * (1.0 - k).powf(1.25);
        cv.circle(o, max_rad * 0.45 * (0.5 + 0.5 * k), alpha(col, 0.16 * env));
        let rays = 10u32;
        for p in 0..rays {
            let a = p as f32 / rays as f32 * TAU + 0.12 * b as f32;
            let sp = 0.74 + 0.26 * rnd(b as u32 * 29 + p, 311);
            let d = vec2(a.cos(), a.sin());
            let at = |u: f32| o + d * (max_rad * sp * ease_out(u)) + vec2(0.0, 10.0 * cv.sc * u * u);
            let head = at(k);
            let tail = at((k - 0.24).max(0.0));
            let c2 = if p % 3 == 0 { SPARK_LILAC } else { col };
            cv.line(tail, head, (2.0 * cv.sc).max(1.1), alpha(c2, 0.72 * env));
            if p % 2 == 0 {
                draw_sparkle4(cv, head, 4.2 * cv.sc * (1.0 - 0.25 * k), a, alpha(mix(c2, WHITE, 0.5), 0.9 * env));
            } else {
                cv.circle(head, 2.0 * cv.sc, alpha(mix(c2, WHITE, 0.45), 0.85 * env));
            }
        }
    }

    // Cadran d'horloge central entouré des douze raisins.
    let c = cv.pt(0.50, 0.51);
    let r_ring = 66.0 * cv.sc;
    let r_dial = r_ring * 0.66;
    let gr = r_ring * 0.145;
    cv.circle(c, r_ring * 1.14, alpha(GOLD_BRIGHT, 0.10 + 0.04 * (time * 1.0).sin()));
    cv.circle(c, r_dial + 3.5 * cv.sc, BRONZE_INK);
    cv.circle(c, r_dial + 1.8 * cv.sc, GOLD);
    cv.circle(c, r_dial - 2.4 * cv.sc, CLOCK_FACE);
    for h in 0..12 {
        let a = -FRAC_PI_2 + h as f32 * TAU / 12.0;
        let d = vec2(a.cos(), a.sin());
        let r0 = r_dial - (if h % 3 == 0 { 10.5 } else { 7.5 }) * cv.sc;
        let r1 = r_dial - 4.2 * cv.sc;
        cv.line(c + d * r0, c + d * r1, (if h % 3 == 0 { 2.0 } else { 1.2 }) * cv.sc, CLOCK_INK);
    }
    // Aiguilles à une minute de minuit, trotteuse continue (vitesse réelle, sans saut).
    let a_min = -FRAC_PI_2 - 0.08;
    let a_hr = -FRAC_PI_2 - 0.015;
    let a_sec = -FRAC_PI_2 - 0.24 + time * (TAU / 60.0);
    cv.line(c, c + vec2(a_hr.cos(), a_hr.sin()) * (r_dial * 0.46), 3.0 * cv.sc, CLOCK_INK);
    cv.line(c, c + vec2(a_min.cos(), a_min.sin()) * (r_dial * 0.66), 2.2 * cv.sc, CLOCK_INK);
    cv.line(c, c + vec2(a_sec.cos(), a_sec.sin()) * (r_dial * 0.72), 1.4 * cv.sc, GOLD_DEEP);
    cv.circle(c, 2.8 * cv.sc, BRONZE_INK);
    cv.circle(c, 1.7 * cv.sc, GOLD_BRIGHT);

    // Les douze grains de raisin vert muscat en couronne.
    for i in 0..12 {
        let a = -FRAC_PI_2 + (i as f32 + 1.0) * TAU / 12.0;
        let d = vec2(a.cos(), a.sin());
        let p = c + d * r_ring;
        cv.line(p - d * (gr * 0.78), p - d * (gr * 1.15), (1.3 * cv.sc).max(0.9), GRAPE_DARK);
        cv.circle(p, gr + 1.1 * cv.sc, GRAPE_DARK);
        cv.circle(p, gr, GRAPE_MID);
        cv.circle(p - vec2(gr * 0.15, gr * 0.15), gr * 0.72, GRAPE_LIGHT);
        cv.circle(p - vec2(gr * 0.34, gr * 0.34), gr * 0.25, alpha(WHITE, 0.72));
    }
}

/// 4. Épiphanie (6 janvier) : étoile d'Orient, couronne, fève et Befana sur son balai.
fn scene_epiphany(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(24, 34, 68), rgb(44, 58, 102), rgb(78, 86, 132));
    draw_night_stars(cv, 18, 0.68, day + 401, time);

    // Grande étoile d'Épiphanie en haut à droite, avec traînée lumineuse douce.
    let star_c = cv.pt(0.79, 0.27);
    let pulse = 1.0 + 0.06 * (time * 1.1).sin();
    cv.tri(
        star_c,
        star_c + vec2(-68.0, 22.0) * cv.sc,
        star_c + vec2(-58.0, 34.0) * cv.sc,
        alpha(GOLD_BRIGHT, 0.22),
    );
    cv.circle(star_c, 22.0 * cv.sc * pulse, alpha(GOLD_BRIGHT, 0.22));
    draw_sparkle4(cv, star_c, 19.0 * cv.sc * pulse, 0.0, GOLD_BRIGHT);
    draw_sparkle4(cv, star_c, 11.0 * cv.sc, FRAC_PI_4, SPARK_CHAMPAGNE);

    // Silhouette poétique de la Befana sur son balai dans le haut à gauche.
    let bk = if time == 0.0 { 0.35 } else { wrap(0.35 + time * 0.04) };
    let bx = cv.r.x + cv.r.w * (0.10 + 0.38 * bk);
    let by = cv.r.y + cv.r.h * (0.29 - 0.06 * (bk * PI).sin()) + 2.5 * cv.sc * (time * 2.0).sin();
    let bxf = Xf::new(vec2(bx, by), -0.06, 0.62 * cv.sc);
    for i in 0..5u32 {
        let f = (i as f32 + 1.0) / 5.0;
        let sp = vec2(bx - (24.0 + 38.0 * f) * cv.sc, by + 5.0 * cv.sc + (rnd(i, 409) - 0.5) * 9.0 * cv.sc);
        draw_sparkle4(cv, sp, (3.4 - 1.5 * f) * cv.sc, time * 1.5 + i as f32, alpha(GOLD_BRIGHT, 0.8 * (1.0 - f)));
    }
    // Balai + manteau + châle ocre.
    cv.line(bxf.p(-24.0, 9.0), bxf.p(40.0, 3.0), 3.2 * cv.sc, rgb(128, 84, 48));
    cv.fill_poly(&[bxf.p(-21.0, 9.0), bxf.p(-52.0, -1.0), bxf.p(-48.0, 19.0)], rgb(216, 176, 92));
    cv.fill_poly(&[bxf.p(9.0, -12.0), bxf.p(14.0, 13.0), bxf.p(-20.0, 13.0), bxf.p(-6.0, -6.0)], rgb(52, 46, 76));
    cv.fill_poly(&[bxf.p(10.0, -12.0), bxf.p(15.0, -3.0), bxf.p(-2.0, 0.0), bxf.p(-9.0, -6.0)], rgb(192, 104, 66));
    cv.circle(bxf.p(10.0, -18.0), 6.0 * 0.62 * cv.sc, rgb(236, 202, 174));
    cv.fill_poly(&[bxf.p(14.0, -23.0), bxf.p(4.0, -25.0), bxf.p(-8.0, -20.0), bxf.p(4.0, -14.0)], rgb(192, 104, 66));

    // Collines d'hiver enneigées.
    cv.terrain(34, rgb(186, 202, 224), |u| {
        cv.r.y + cv.r.h * (0.72 + 0.045 * (u * PI * 1.5 + 0.5).sin())
    });
    cv.terrain(36, SNOW_CORE, |u| {
        cv.r.y + cv.r.h * (0.80 + 0.03 * (u * PI * 1.4 - 0.5).cos())
    });

    // Couronne dorée et fève en porcelaine crème posées sur la colline centrale.
    draw_crown_in(cv, cv.pt(0.47, 0.64), 108.0 * cv.sc);
    draw_feve_in(cv, cv.pt(0.67, 0.77), 56.0 * cv.sc);
}

/// 5. Saint-Valentin (14 février) : deux hérissons qui s'envoient un cœur de papier sans se toucher.
fn scene_valentine(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(218, 190, 214), rgb(246, 212, 216), rgb(252, 232, 218));
    draw_drifting_clouds(cv, 3, 0.12, 0.34, rgb(255, 245, 244), day + 501, time);

    cv.terrain(34, rgb(196, 174, 190), |u| {
        cv.r.y + cv.r.h * (0.66 + 0.05 * (u * PI * 1.5 + 0.2).sin())
    });
    cv.terrain(36, rgb(146, 176, 134), |u| {
        cv.r.y + cv.r.h * (0.76 + 0.03 * (u * PI * 1.4 - 0.5).cos())
    });

    // Petits cœurs pastel montant très lentement.
    let heart_draw = |c: Vec2, r: f32, col: Color| {
        cv.circle(c + vec2(-r * 0.46, -r * 0.18), r * 0.54, col);
        cv.circle(c + vec2(r * 0.46, -r * 0.18), r * 0.54, col);
        cv.tri(c + vec2(-r * 0.96, -r * 0.02), c + vec2(r * 0.96, -r * 0.02), c + vec2(0.0, r * 1.02), col);
    };
    for k in 0..4u32 {
        let f = wrap(rnd(day + k, 511) + time * 0.045);
        let x = cv.r.x + cv.r.w * (0.42 + 0.16 * rnd(day + k, 512)) + 8.0 * cv.sc * (time * 0.9 + k as f32 * 1.6).sin();
        let y = cv.r.y + cv.r.h * (0.58 - 0.46 * f);
        let a = (f / 0.2).min(1.0) * ((1.0 - f) / 0.25).min(1.0) * 0.72;
        heart_draw(vec2(x, y), (5.5 + 2.5 * rnd(day + k, 513)) * cv.sc, alpha(rgb(232, 136, 152), a));
    }

    // Grand cœur de papier plié flottant entre les deux hérissons (rose-corail doux, jamais rouge criard).
    let hc = cv.pt(0.50, 0.37) + vec2(0.0, 3.5 * cv.sc * (time * 1.3).sin());
    let hr = 22.0 * cv.sc;
    heart_draw(hc + vec2(1.5, 2.5) * cv.sc, hr, Color::new(0.18, 0.08, 0.14, 0.16));
    heart_draw(hc, hr + 1.5 * cv.sc, rgb(166, 76, 92));
    heart_draw(hc, hr, rgb(224, 114, 132));
    // Facette gauche plus claire (papier plié au centre).
    cv.circle(hc + vec2(-hr * 0.46, -hr * 0.18), hr * 0.44, rgb(242, 150, 166));
    cv.tri(hc + vec2(-hr * 0.86, -hr * 0.02), hc + vec2(0.0, -hr * 0.18), hc + vec2(0.0, hr * 0.94), rgb(242, 150, 166));
    cv.line(hc + vec2(0.0, -hr * 0.22), hc + vec2(0.0, hr * 0.96), 1.2 * cv.sc, alpha(SNOW_CORE, 0.55));

    // Deux hérissons face à face, séparés par un espace net (ils ne se touchent pas).
    let hs = 86.0 * cv.sc;
    draw_hedgehog(cv, cv.pt(0.32, 0.67), hs, true, false, true, time, 0.0);
    draw_hedgehog(cv, cv.pt(0.68, 0.67), hs, false, false, true, time, 1.4);
}

/// 6. Fallas (15–19 mars, hors 17/3) : falla sculpturale de gemmes et lueur ambrée douce (Cremà le 19).
fn scene_fallas(cv: &Canvas, day: u32, is_crema: bool, time: f32) {
    let bot_col = if is_crema { rgb(174, 108, 76) } else { rgb(138, 102, 116) };
    cv.sky_3(rgb(30, 38, 74), rgb(64, 62, 104), bot_col);
    draw_night_stars(cv, 14, 0.52, day + 601, time);

    // Halo chaud doux derrière la falla.
    let base = cv.pt(0.50, 0.86);
    let glow_a = if is_crema { 0.26 } else { 0.16 } + 0.04 * (time * 1.6).sin();
    cv.circle(base + vec2(0.0, -54.0 * cv.sc), 86.0 * cv.sc, alpha(rgb(252, 198, 102), glow_a));

    // Place / silhouette de toits valenciens en arrière-plan.
    cv.terrain(28, rgb(42, 42, 68), |u| {
        cv.r.y + cv.r.h * (0.82 + 0.03 * (u * PI * 4.0).cos().abs())
    });

    // La falla : socle architectural + empilement joyeux de gemmes facettées façon Atelier.
    let s = cv.sc;
    // Socle.
    cv.fill_poly(
        &[base + vec2(-58.0, 8.0) * s, base + vec2(58.0, 8.0) * s, base + vec2(48.0, -14.0) * s, base + vec2(-48.0, -14.0) * s],
        rgb(236, 224, 200),
    );
    cv.fill_poly(
        &[base + vec2(-44.0, -14.0) * s, base + vec2(44.0, -14.0) * s, base + vec2(36.0, -30.0) * s, base + vec2(-36.0, -30.0) * s],
        rgb(220, 204, 176),
    );
    // Arche décorative au centre du socle.
    cv.circle(base + vec2(0.0, -14.0) * s, 11.0 * s, rgb(124, 96, 86));
    cv.rect(base.x - 11.0 * s, base.y - 14.0 * s, 22.0 * s, 16.0 * s, rgb(124, 96, 86));

    // Gemmes hexagonales empilées composant la sculpture.
    let draw_gem_piece = |c: Vec2, r: f32, main_col: Color| {
        let pts: [Vec2; 6] = std::array::from_fn(|i| {
            let a = -FRAC_PI_2 + i as f32 * PI / 3.0;
            c + vec2(a.cos(), a.sin()) * r
        });
        let outline: [Vec2; 6] = std::array::from_fn(|i| {
            let a = -FRAC_PI_2 + i as f32 * PI / 3.0;
            c + vec2(a.cos(), a.sin()) * (r + 1.8 * s)
        });
        cv.fill_poly(&outline, BRONZE_INK);
        for i in 0..6 {
            let fcol = match i {
                0 | 5 => mix(main_col, WHITE, 0.32),
                1 | 4 => main_col,
                _ => shade(main_col, 0.74),
            };
            cv.tri(c, pts[i], pts[(i + 1) % 6], fcol);
        }
    };
    draw_gem_piece(base + vec2(-22.0, -44.0) * s, 17.0 * s, rgb(86, 168, 198));
    draw_gem_piece(base + vec2(22.0, -44.0) * s, 17.0 * s, rgb(172, 134, 212));
    draw_gem_piece(base + vec2(0.0, -56.0) * s, 24.0 * s, rgb(242, 186, 74));
    draw_gem_piece(base + vec2(0.0, -90.0) * s, 17.0 * s, rgb(236, 146, 88));
    draw_star5(cv, base + vec2(0.0, -116.0) * s, 11.0 * s, 0.0, GOLD_BRIGHT);

    // Flammes ambrées/dorées douces (plus amples le 19 pour la Cremà, toujours calmes et sans rouge vif).
    let flame_scale = if is_crema { 1.15 } else { 0.72 };
    let flames = [
        (-36.0f32, -8.0f32, 12.0f32, 28.0f32, 0.0f32),
        (36.0, -8.0, 12.0, 26.0, 1.4),
        (-16.0, -6.0, 14.0, 34.0, 2.6),
        (16.0, -6.0, 13.0, 32.0, 0.8),
        (0.0, -4.0, 16.0, 40.0, 1.9),
    ];
    for (fx, fy, fw, fh, ph) in flames {
        let sway = 3.0 * s * (time * 2.1 + ph).sin();
        let h_cur = fh * flame_scale * s * (0.92 + 0.08 * (time * 1.8 + ph).cos());
        let w_cur = fw * flame_scale * s;
        let o = base + vec2(fx * s, fy * s);
        cv.circle(o, w_cur * 0.65, alpha(rgb(236, 146, 62), 0.85));
        cv.tri(o + vec2(-w_cur * 0.65, 0.0), o + vec2(w_cur * 0.65, 0.0), o + vec2(sway, -h_cur), alpha(rgb(236, 146, 62), 0.85));
        cv.tri(o + vec2(-w_cur * 0.36, 0.0), o + vec2(w_cur * 0.36, 0.0), o + vec2(sway * 0.6, -h_cur * 0.68), alpha(GOLD_BRIGHT, 0.90));
    }

    // Braises dorées lentes qui montent dans la nuit.
    let n_sparks = if is_crema { 14u32 } else { 8u32 };
    for k in 0..n_sparks {
        let f = wrap(rnd(day + k, 611) + time * (0.06 + 0.04 * rnd(day + k, 612)));
        let x = base.x + (rnd(day + k, 613) - 0.5) * 140.0 * s + 9.0 * s * (time * 1.2 + k as f32).sin();
        let y = base.y - 16.0 * s - f * 140.0 * s;
        let a = (1.0 - f).powf(1.2) * 0.85;
        cv.circle(vec2(x, y), (1.6 + 1.2 * (1.0 - f)) * s, alpha(GOLD_BRIGHT, a));
    }
}

/// 7. Saint-Patrick (17 mars) : collines émeraude, arc-en-ciel pastel, harpe dorée et trèfles.
fn scene_st_patrick(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(156, 208, 238), rgb(198, 232, 246), rgb(240, 248, 234));

    // Arc-en-ciel pastel discret dans le ciel droit.
    let rb_c = cv.pt(0.70, 0.86);
    let rb_cols = [
        rgb(238, 152, 146),
        rgb(246, 194, 128),
        rgb(246, 230, 142),
        rgb(150, 206, 148),
        rgb(138, 192, 232),
        rgb(184, 162, 218),
    ];
    for (i, col) in rb_cols.into_iter().enumerate() {
        let rad = (138.0 - i as f32 * 5.2) * cv.sc;
        cv.arc_line(rb_c, rad, PI + 0.15, TAU - 0.15, 24, 5.4 * cv.sc, alpha(col, 0.38));
    }

    draw_drifting_clouds(cv, 3, 0.12, 0.30, SNOW_CORE, day + 701, time);

    // Collines d'Irlande vert émeraude doux.
    cv.terrain(34, rgb(126, 184, 128), |u| {
        cv.r.y + cv.r.h * (0.62 + 0.055 * (u * PI * 1.5 + 0.3).sin())
    });
    cv.terrain(36, rgb(76, 148, 92), |u| {
        cv.r.y + cv.r.h * (0.74 + 0.045 * (u * PI * 1.3 - 0.8).cos())
    });

    // Harpe celtique dorée au centre-gauche.
    let hc = cv.pt(0.42, 0.56);
    let s = cv.sc;
    let bot = hc + vec2(-2.0, 44.0) * s;
    let top_l = hc + vec2(-22.0, -40.0) * s;
    let top_r = hc + vec2(32.0, -24.0) * s;
    // Caisse de résonance inclinée (côté droit).
    cv.fill_poly(
        &[bot + vec2(-6.0, 2.0) * s, bot + vec2(7.0, 2.0) * s, top_r + vec2(5.0, 4.0) * s, top_r + vec2(-4.0, -2.0) * s],
        BRONZE_INK,
    );
    cv.fill_poly(
        &[bot + vec2(-4.0, 0.0) * s, bot + vec2(5.0, 0.0) * s, top_r + vec2(3.5, 3.0) * s, top_r + vec2(-2.5, -1.0) * s],
        GOLD,
    );
    // Cordes dorées qui scintillent imperceptiblement.
    for i in 0..7 {
        let f = (i as f32 + 1.0) / 8.0;
        let a = top_l.lerp(top_r, f) + vec2(0.0, 5.0 * s * (f * PI).sin());
        let b = bot.lerp(top_r, f * 0.88);
        let shimmer = 0.65 + 0.25 * (time * 1.5 + i as f32 * 0.7).sin();
        cv.line(a, b, (1.1 * s).max(0.8), alpha(GOLD_BRIGHT, shimmer));
    }
    // Pilier avant galbé et console supérieure.
    let pillar_mid = hc + vec2(-32.0, 4.0) * s;
    cv.capsule(bot, pillar_mid, 4.2 * s, BRONZE_INK);
    cv.capsule(pillar_mid, top_l, 4.2 * s, BRONZE_INK);
    cv.capsule(bot, pillar_mid, 2.8 * s, GOLD);
    cv.capsule(pillar_mid, top_l, 2.8 * s, GOLD);
    let arch_mid = top_l.lerp(top_r, 0.45) + vec2(0.0, 7.0 * s);
    cv.capsule(top_l, arch_mid, 4.4 * s, BRONZE_INK);
    cv.capsule(arch_mid, top_r, 4.0 * s, BRONZE_INK);
    cv.capsule(top_l, arch_mid, 2.9 * s, GOLD_BRIGHT);
    cv.capsule(arch_mid, top_r, 2.6 * s, GOLD_BRIGHT);
    cv.circle(top_l, 4.6 * s, GOLD_BRIGHT);

    // Trèfles sur la colline et quelques trèfles portés par la brise.
    for &(u, v, r, rot) in &[
        (0.18f32, 0.83f32, 14.0f32, -0.2f32),
        (0.64, 0.78, 16.0, 0.15),
        (0.75, 0.85, 13.0, -0.18),
        (0.86, 0.81, 15.0, 0.22),
    ] {
        let sw = 0.08 * (time * 1.2 + u * 8.0).sin();
        draw_clover(cv, cv.pt(u, v), r * s, rot + sw, rgb(42, 114, 62), rgb(82, 168, 94));
    }
    for k in 0..4u32 {
        let fx = wrap(rnd(day + k, 711) + time * 0.022);
        let fy = 0.22 + 0.36 * rnd(day + k, 712);
        let p = cv.pt(fx, fy) + vec2(0.0, 6.0 * s * (time * 1.1 + k as f32).sin());
        draw_clover(cv, p, (7.0 + 2.5 * rnd(day + k, 713)) * s, time * 0.5 + k as f32, alpha(rgb(48, 128, 68), 0.78), alpha(rgb(104, 186, 108), 0.85));
    }
}

/// 8. Pâques (dimanche de Pâques et veille) : pré fleuri, trois œufs peints et bébé hérisson éclos.
fn scene_easter(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(164, 214, 244), rgb(208, 236, 250), rgb(248, 248, 232));
    let sun_c = cv.pt(0.82, 0.22);
    cv.circle(sun_c, 30.0 * cv.sc, alpha(rgb(255, 240, 178), 0.34));
    cv.circle(sun_c, 15.0 * cv.sc, rgb(255, 224, 128));
    draw_drifting_clouds(cv, 3, 0.12, 0.30, SNOW_CORE, day + 801, time);

    cv.terrain(34, rgb(156, 202, 144), |u| {
        cv.r.y + cv.r.h * (0.64 + 0.045 * (u * PI * 1.6 + 0.3).sin())
    });
    cv.terrain(36, rgb(120, 178, 106), |u| {
        cv.r.y + cv.r.h * (0.76 + 0.03 * (u * PI * 1.4 - 0.5).cos())
    });

    let s = cv.sc;
    // Œuf gauche (bleu ciel à chevrons crème) et œuf droit (lilas à pois beurre).
    let draw_egg = |c: Vec2, rx: f32, ry: f32, base_col: Color, deco_col: Color, dots: bool| {
        cv.ellipse(c + vec2(0.0, ry * 0.92), rx * 1.02, ry * 0.18, 0.0, Color::new(0.05, 0.10, 0.05, 0.20));
        cv.ellipse(c, rx + 1.8 * s, ry + 1.8 * s, 0.0, rgb(66, 62, 74));
        cv.ellipse(c, rx, ry, 0.0, base_col);
        if dots {
            for &(dx, dy, r) in &[(-0.42f32, -0.22f32, 0.16f32), (0.34, -0.30, 0.14), (0.0, 0.05, 0.18), (-0.38, 0.36, 0.15), (0.40, 0.30, 0.16)] {
                cv.circle(c + vec2(dx * rx, dy * ry), r * rx, deco_col);
            }
        } else {
            for i in -2..=2 {
                let x0 = c.x + (i as f32 - 0.5) * rx * 0.36;
                let x1 = c.x + i as f32 * rx * 0.36;
                let x2 = c.x + (i as f32 + 0.5) * rx * 0.36;
                let y_hi = c.y - ry * 0.10;
                let y_lo = c.y + ry * 0.14;
                cv.line(vec2(x0, y_lo), vec2(x1, y_hi), 2.4 * s, deco_col);
                cv.line(vec2(x1, y_hi), vec2(x2, y_lo), 2.4 * s, deco_col);
            }
        }
        cv.ellipse(c + vec2(-rx * 0.32, -ry * 0.34), rx * 0.22, ry * 0.14, -28.0, alpha(WHITE, 0.55));
    };

    draw_egg(cv.pt(0.28, 0.67), 24.0 * s, 31.0 * s, rgb(146, 198, 230), rgb(252, 246, 224), false);
    draw_egg(cv.pt(0.72, 0.67), 24.0 * s, 31.0 * s, rgb(196, 174, 226), rgb(252, 228, 138), true);

    // Œuf central fissuré d'où sort un bébé hérisson curieux !
    let ec = cv.pt(0.50, 0.67);
    let erx = 29.0 * s;
    let ery = 35.0 * s;
    let peek = 2.5 * s * (time * 1.4).sin();
    // Intérieur sombre de la coquille + bébé hérisson qui dépasse.
    cv.ellipse(ec + vec2(0.0, ery * 0.92), erx * 1.05, ery * 0.18, 0.0, Color::new(0.05, 0.10, 0.05, 0.22));
    cv.ellipse(ec + vec2(0.0, -4.0 * s), erx * 0.88, ery * 0.45, 0.0, rgb(94, 76, 68));
    draw_hedgehog(cv, ec + vec2(0.0, -18.0 * s - peek), 64.0 * s, true, false, false, time, 0.2);

    // Demi-coquille inférieure peinte en pêche-crème avec bord brisé en zigzag.
    let shell_col = rgb(250, 226, 186);
    let shell_ink = rgb(74, 62, 58);
    let steps = 16;
    for pass in 0..2 {
        let e = if pass == 0 { 1.8 * s } else { 0.0 };
        let col = if pass == 0 { shell_ink } else { shell_col };
        for k in 0..steps {
            let a0 = PI * k as f32 / steps as f32;
            let a1 = PI * (k + 1) as f32 / steps as f32;
            let p0 = ec + vec2(a0.cos() * (erx + e), a0.sin() * (ery + e));
            let p1 = ec + vec2(a1.cos() * (erx + e), a1.sin() * (ery + e));
            cv.tri(ec, p0, p1, col);
        }
        // Dents du zigzag au bord de la coquille.
        for j in 0..4 {
            let f0 = -1.0 + j as f32 * 0.5;
            let fm = f0 + 0.25;
            let f1 = f0 + 0.5;
            cv.tri(
                ec + vec2(f0 * erx, 2.0 * s),
                ec + vec2(f1 * erx, 2.0 * s),
                ec + vec2(fm * erx, -10.0 * s - e),
                col,
            );
        }
    }
    // Bandeau pastel sur la coquille.
    cv.line(ec + vec2(-erx * 0.85, ery * 0.42), ec + vec2(erx * 0.85, ery * 0.42), 4.2 * s, rgb(242, 168, 182));

    // Pâquerettes et pétales printaniers.
    let stem = rgb(78, 134, 72);
    for &(u, v) in &[(0.14f32, 0.86f32), (0.39, 0.89), (0.61, 0.88), (0.85, 0.85)] {
        let sw = 1.6 * s * (time * 1.4 + u * 9.0).sin();
        draw_flower(cv, cv.pt(u, v), 0.9 * s, stem, SNOW_CORE, sw);
    }
    let spring_pal = SeasonPalette::of(Season::Spring);
    draw_ambient_season(cv, Season::Spring, &spring_pal, day + 811, time);
}

/// 9. Poisson d'avril (1er avril) : onde aquatique douce, poisson de papier blanc et bulles.
fn scene_april_fools(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(156, 212, 236), rgb(188, 228, 242), rgb(134, 194, 216));

    // Ondulations douces d'eau en arrière-plan.
    cv.terrain(38, alpha(rgb(108, 174, 202), 0.45), |u| {
        cv.r.y + cv.r.h * (0.62 + 0.03 * (u * TAU * 2.0 - time * 0.7).sin())
    });
    cv.terrain(38, alpha(rgb(88, 156, 188), 0.55), |u| {
        cv.r.y + cv.r.h * (0.78 + 0.028 * (u * TAU * 2.4 + time * 0.85).cos())
    });

    // Petites bulles translucides montant tranquillement.
    let s = cv.sc;
    for k in 0..10u32 {
        let f = wrap(rnd(day + k, 901) + time * (0.05 + 0.03 * rnd(day + k, 902)));
        let x = cv.r.x + cv.r.w * (0.08 + 0.84 * rnd(day + k, 903)) + 5.0 * s * (time * 1.3 + k as f32).sin();
        let y = cv.r.y + cv.r.h * (0.92 - 0.84 * f);
        let br = (2.8 + 3.2 * rnd(day + k, 904)) * s;
        cv.circle_lines(vec2(x, y), br, (1.2 * s).max(0.9), alpha(SNOW_CORE, 0.58 * (1.0 - f * 0.4)));
        cv.circle(vec2(x - br * 0.32, y - br * 0.32), br * 0.25, alpha(WHITE, 0.65));
    }

    // Deux petits poissons de papier joueurs en arrière-plan.
    let sway1 = 4.0 * s * (time * 1.1).sin();
    let sway2 = 4.0 * s * (time * 1.0 + 1.8).cos();
    draw_paper_fish_in(cv, cv.pt(0.20, 0.34) + vec2(0.0, sway1), 62.0 * s, 0.14 + 0.04 * (time * 1.2).cos(), false);
    draw_paper_fish_in(cv, cv.pt(0.81, 0.64) + vec2(0.0, sway2), 58.0 * s, -0.18 + 0.04 * (time * 1.1).sin(), false);

    // Grand poisson de papier blanc découpé au centre, collé de biais avec son ruban adhésif.
    let rot = -0.16 + 0.035 * (time * 1.3).sin();
    let bob = 3.0 * s * (time * 1.1).sin();
    draw_paper_fish_in(cv, cv.pt(0.50, 0.49) + vec2(0.0, bob), 148.0 * s, rot, true);
}

/// 10. Sant Joan (23–24 juin) : nuit d'été méditerranéenne, feu de joie sur la plage et étoiles.
fn scene_sant_joan(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(22, 34, 68), rgb(38, 56, 98), rgb(78, 86, 124));
    draw_night_stars(cv, 24, 0.54, day + 1001, time);

    // Fin croissant de lune d'été à gauche.
    let mc = cv.pt(0.18, 0.24);
    cv.circle(mc, 13.0 * cv.sc, SPARK_CHAMPAGNE);
    cv.circle(mc + vec2(5.5, -2.5) * cv.sc, 11.5 * cv.sc, rgb(28, 42, 78));

    // Mer nocturne calme et reflets chauds du feu de joie.
    let sea_y = cv.r.y + cv.r.h * 0.56;
    cv.rect(cv.r.x, sea_y, cv.r.w, cv.r.h * 0.24, rgb(32, 62, 92));
    draw_water_glints(cv, sea_y + 4.0 * cv.sc, sea_y + cv.r.h * 0.20, cv.r.center().x, 120.0 * cv.sc, rgb(248, 198, 112), 8, day + 7, time);

    // Plage de sable tiède au premier plan.
    cv.terrain(34, rgb(186, 152, 114), |u| {
        cv.r.y + cv.r.h * (0.76 + 0.035 * (u * PI * 1.4 - 0.5).cos())
    });

    // Feu de joie de Sant Joan (flammes ambrées/dorées qui ondulent calmement, zéro rouge agressif).
    let fc = cv.pt(0.50, 0.80);
    let s = cv.sc;
    let breath = 1.0 + 0.06 * (time * 1.8).sin();
    cv.circle(fc + vec2(0.0, -24.0 * s), 72.0 * s * breath, alpha(rgb(252, 194, 96), 0.16));
    cv.circle(fc + vec2(0.0, -20.0 * s), 42.0 * s * breath, alpha(rgb(252, 212, 120), 0.22));
    cv.ellipse(fc + vec2(0.0, 5.0 * s), 48.0 * s, 10.0 * s, 0.0, alpha(rgb(246, 184, 92), 0.26));

    // Flammes sculptées en trois langues douces.
    let tongues = [(-14.0f32, 34.0f32, 13.0f32, 0.6f32), (14.0, 32.0, 12.0, 2.0), (0.0, 52.0, 18.0, 0.0)];
    for (dx, fh, fw, ph) in tongues {
        let sway = 3.5 * s * (time * 2.1 + ph).sin();
        let h_cur = fh * s * (0.93 + 0.07 * (time * 1.7 + ph).cos());
        let o = fc + vec2(dx * s, -3.0 * s);
        cv.circle(o, fw * 0.72 * s, rgb(236, 140, 58));
        cv.tri(o + vec2(-fw * 0.72 * s, 0.0), o + vec2(fw * 0.72 * s, 0.0), o + vec2(sway, -h_cur), rgb(236, 140, 58));
        cv.circle(o + vec2(0.0, -2.0 * s), fw * 0.44 * s, GOLD_BRIGHT);
        cv.tri(o + vec2(-fw * 0.44 * s, -2.0 * s), o + vec2(fw * 0.44 * s, -2.0 * s), o + vec2(sway * 0.65, -h_cur * 0.66), GOLD_BRIGHT);
    }

    // Bûches croisées au pied du feu.
    let wood = rgb(104, 68, 46);
    let wood_hi = rgb(138, 94, 62);
    cv.capsule(fc + vec2(-32.0, 5.0) * s, fc + vec2(26.0, -4.0) * s, 4.5 * s, wood);
    cv.capsule(fc + vec2(-26.0, -4.0) * s, fc + vec2(32.0, 5.0) * s, 4.5 * s, wood_hi);
    cv.capsule(fc + vec2(-20.0, 7.0) * s, fc + vec2(20.0, 7.0) * s, 3.8 * s, wood);

    // Étincelles dorées lentes montant vers le ciel étoilé.
    for k in 0..10u32 {
        let f = wrap(rnd(day + k, 1011) + time * (0.055 + 0.035 * rnd(day + k, 1012)));
        let x = fc.x + (rnd(day + k, 1013) - 0.5) * 90.0 * s + 10.0 * s * (time * 1.1 + k as f32).sin();
        let y = fc.y - 22.0 * s - f * 124.0 * s;
        let a = (1.0 - f).powf(1.25) * 0.88;
        cv.circle(vec2(x, y), (1.7 + 1.0 * (1.0 - f)) * s, alpha(SPARK_CHAMPAGNE, a));
    }
}

/// 11. Mocadorà (9 octobre, Sant Dionís à Valence) : foulard de soie noué et fruits en pâte d'amande.
fn scene_mocadora(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(206, 198, 212), rgb(240, 218, 196), rgb(248, 232, 206));

    // Deux feuilles d'automne planant calmement dans le fond.
    let s = cv.sc;
    for k in 0..3u32 {
        let fy = wrap(rnd(day + k, 1101) + time * 0.022);
        let fx = 0.10 + 0.80 * rnd(day + k, 1102);
        let p = cv.pt(fx, 0.08 + 0.58 * fy) + vec2(10.0 * s * (time * 0.9 + k as f32).sin(), 0.0);
        draw_maple_leaf_in(cv, p, 10.5 * s, 0.5 * (time * 0.9 + k as f32).cos(), if k % 2 == 0 { rgb(206, 110, 68) } else { rgb(228, 174, 82) });
    }

    // Table de bois clair chaleureux au premier plan.
    let table_y = cv.r.y + cv.r.h * 0.72;
    cv.rect(cv.r.x, table_y, cv.r.w, cv.r.bottom() - table_y, rgb(226, 204, 174));
    cv.line(vec2(cv.r.x, table_y), vec2(cv.r.right(), table_y), 2.0 * s, rgb(186, 158, 126));

    // Le foulard de soie noué (« mocador ») en bleu-canard et motifs or doux.
    let c = cv.pt(0.50, 0.62);
    let silk = rgb(62, 116, 134);
    let silk_dark = rgb(42, 84, 100);
    let silk_hi = rgb(94, 152, 168);
    let sway = 2.0 * s * (time * 0.9).sin();

    // Ombre sous le baluchon de soie.
    cv.ellipse(c + vec2(0.0, 32.0 * s), 76.0 * s, 12.0 * s, 0.0, Color::new(0.16, 0.11, 0.08, 0.18));

    // Deux pans noués en haut du foulard (légèrement animés par la brise).
    let knot = c + vec2(0.0, -34.0 * s);
    cv.fill_poly(&[knot, knot + vec2(-28.0 + sway, -34.0) * s, knot + vec2(-42.0 + sway, -14.0) * s, knot + vec2(-14.0, -1.0) * s], silk_dark);
    cv.fill_poly(&[knot, knot + vec2(-24.0 + sway, -30.0) * s, knot + vec2(-35.0 + sway, -14.0) * s, knot + vec2(-12.0, -2.0) * s], silk_hi);
    cv.fill_poly(&[knot, knot + vec2(28.0 + sway, -32.0) * s, knot + vec2(44.0 + sway, -10.0) * s, knot + vec2(14.0, -1.0) * s], silk_dark);
    cv.fill_poly(&[knot, knot + vec2(24.0 + sway, -28.0) * s, knot + vec2(36.0 + sway, -11.0) * s, knot + vec2(12.0, -2.0) * s], silk);

    // Corps du foulard ouvert en berceau.
    cv.ellipse(c + vec2(0.0, 2.0 * s), 64.0 * s, 34.0 * s, 0.0, silk_dark);
    cv.ellipse(c, 60.0 * s, 31.0 * s, 0.0, silk);
    // Creux intérieur clair présentant les pâtes d'amande.
    cv.ellipse(c + vec2(0.0, 4.0 * s), 48.0 * s, 21.0 * s, 0.0, rgb(246, 236, 214));
    // Nœud central de soie.
    cv.circle(knot, 9.5 * s, silk_dark);
    cv.circle(knot, 7.5 * s, silk_hi);

    // Petits fruits en pâte d'amande (« fruites de massapà ») nichés dans le foulard.
    // 1. Mandarine orange (gauche).
    let mand = c + vec2(-24.0, 7.0) * s;
    cv.circle(mand, 11.5 * s, rgb(236, 152, 62));
    cv.circle(mand + vec2(-3.0, -3.5) * s, 3.6 * s, alpha(WHITE, 0.42));
    cv.ellipse(mand + vec2(4.0, -11.5) * s, 4.5 * s, 2.0 * s, -22.0, rgb(84, 146, 74));

    // 2. Poire dorée (centre-gauche).
    let pear = c + vec2(-4.0, 1.0) * s;
    cv.circle(pear + vec2(0.0, 5.0) * s, 10.5 * s, rgb(238, 206, 88));
    cv.circle(pear + vec2(0.0, -5.0) * s, 7.2 * s, rgb(238, 206, 88));
    cv.line(pear + vec2(0.0, -11.5) * s, pear + vec2(2.0, -17.0) * s, 1.8 * s, rgb(110, 76, 48));
    cv.circle(pear + vec2(-3.5, 3.0) * s, 3.0 * s, alpha(WHITE, 0.42));

    // 3. Figue prune (centre-droite).
    let fig = c + vec2(17.0, 6.0) * s;
    cv.circle(fig + vec2(0.0, 3.0) * s, 10.0 * s, rgb(126, 82, 134));
    cv.circle(fig + vec2(0.0, -5.0) * s, 6.2 * s, rgb(126, 82, 134));
    cv.circle(fig + vec2(-3.0, 1.0) * s, 2.8 * s, alpha(WHITE, 0.35));

    // 4. Fraise rose douce (devant-centre).
    let straw = c + vec2(5.0, 14.0) * s;
    cv.circle(straw + vec2(-4.0, -2.0) * s, 6.5 * s, rgb(216, 102, 110));
    cv.circle(straw + vec2(4.0, -2.0) * s, 6.5 * s, rgb(216, 102, 110));
    cv.tri(straw + vec2(-9.5, -1.0) * s, straw + vec2(9.5, -1.0) * s, straw + vec2(0.0, 10.5) * s, rgb(216, 102, 110));
    cv.ellipse(straw + vec2(0.0, -7.5) * s, 5.5 * s, 2.4 * s, 0.0, rgb(84, 146, 74));

    // 5. Petits motifs dorés discrets brodés sur le bord du foulard.
    for dx in [-44.0f32, -32.0, 32.0, 44.0] {
        cv.circle(c + vec2(dx, 14.0) * s, 2.2 * s, alpha(GOLD_BRIGHT, 0.78));
    }

    // Deux petits « piuleta / tronador » rayés posés sur la table de chaque côté.
    for sx in [-1.0f32, 1.0] {
        let p0 = c + vec2(sx * 76.0, 22.0) * s;
        let p1 = c + vec2(sx * 96.0, 28.0) * s;
        cv.capsule(p0, p1, 4.5 * s, rgb(242, 222, 178));
        cv.line(p0.lerp(p1, 0.35), p0.lerp(p1, 0.65), 4.0 * s, rgb(214, 126, 112));
    }
}

/// 12. Samhain (31 octobre – 2 novembre) : crépuscule celtique, brume et navet creusé illuminé.
fn scene_samhain(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(36, 28, 58), rgb(68, 48, 86), rgb(134, 88, 92));
    draw_night_stars(cv, 14, 0.50, day + 1201, time);

    // Fin croissant de lune pâle.
    let s = cv.sc;
    let mc = cv.pt(0.78, 0.24);
    cv.circle(mc, 14.0 * s, rgb(246, 232, 192));
    cv.circle(mc + vec2(-5.5, -2.5) * s, 12.5 * s, rgb(48, 36, 70));

    // Branches automnales dénudées sur les côtés.
    let branch_c = rgb(36, 26, 42);
    cv.line(cv.pt(0.0, 0.42), cv.pt(0.14, 0.32), 3.6 * s, branch_c);
    cv.line(cv.pt(0.08, 0.36), cv.pt(0.16, 0.24), 2.2 * s, branch_c);
    cv.line(cv.pt(1.0, 0.48), cv.pt(0.86, 0.36), 3.4 * s, branch_c);
    cv.line(cv.pt(0.92, 0.41), cv.pt(0.84, 0.28), 2.0 * s, branch_c);

    // Colline sombre et ruban de brume lente.
    cv.terrain(34, rgb(44, 38, 58), |u| {
        cv.r.y + cv.r.h * (0.70 + 0.045 * (u * PI * 1.5 + 0.3).sin())
    });
    cv.ribbon(
        30,
        alpha(rgb(186, 168, 198), 0.20),
        |u| cv.r.y + cv.r.h * (0.71 + 0.025 * (u * TAU * 1.5 + time * 0.3).sin()),
        |u| cv.r.y + cv.r.h * (0.81 + 0.02 * (u * TAU * 1.2 - time * 0.25).cos()),
    );
    cv.terrain(36, rgb(34, 30, 46), |u| {
        cv.r.y + cv.r.h * (0.80 + 0.03 * (u * PI * 1.4 - 0.5).cos())
    });

    // Le navet creusé de Samhain (racine ivoire à collet violet doux + lueur de bougie calme).
    let tc = cv.pt(0.50, 0.65);
    let glow = 0.86 + 0.14 * (time * 1.4).sin();
    cv.circle(tc, 62.0 * s, alpha(rgb(252, 198, 102), 0.16 * glow));
    cv.ellipse(tc + vec2(0.0, 34.0 * s), 36.0 * s, 7.5 * s, 0.0, Color::new(0.02, 0.01, 0.04, 0.36));

    // Plumet de feuilles au sommet du navet.
    let top = tc + vec2(0.0, -34.0 * s);
    let leaf_sway = 2.0 * s * (time * 0.9).sin();
    for &(ang, len, col) in &[(-0.65f32, 24.0f32, rgb(76, 102, 72)), (0.0, 28.0, rgb(104, 128, 78)), (0.65, 23.0, rgb(138, 118, 68))] {
        let tip = top + vec2(ang.sin() * len * s + leaf_sway, -ang.cos() * len * s);
        let d = (tip - top).normalize_or_zero();
        let n = vec2(-d.y, d.x) * (6.0 * s);
        cv.fill_poly(&[top, top.lerp(tip, 0.5) + n, tip, top.lerp(tip, 0.5) - n], col);
    }

    // Corps du navet (contour sombre, base ivoire crème, épaules violet-mauve doux, petite pointe radicelle).
    let rx = 36.0 * s;
    let ry = 33.0 * s;
    cv.tri(tc + vec2(-12.0, 26.0) * s, tc + vec2(12.0, 26.0) * s, tc + vec2(0.0, 41.0) * s, rgb(32, 24, 38));
    cv.ellipse(tc, rx + 2.2 * s, ry + 2.2 * s, 0.0, rgb(32, 24, 38));
    cv.tri(tc + vec2(-10.0, 26.0) * s, tc + vec2(10.0, 26.0) * s, tc + vec2(0.0, 38.0) * s, rgb(232, 220, 194));
    cv.ellipse(tc, rx, ry, 0.0, rgb(236, 224, 198));
    // Collet pourpre-violet caractéristique du navet (haut du bulbe).
    cv.ellipse(tc + vec2(0.0, -15.0 * s), rx * 0.88, ry * 0.54, 0.0, alpha(rgb(138, 92, 134), 0.72));
    cv.ellipse(tc + vec2(0.0, 4.0 * s), rx * 0.90, ry * 0.68, 0.0, rgb(236, 224, 198));

    // Visage sculpté rayonnant d'une douce bougie ambrée.
    let lamp = mix(rgb(246, 178, 72), rgb(255, 232, 152), glow);
    let lamp_core = mix(GOLD_BRIGHT, WHITE, 0.35 * glow);
    for sx in [-1.0f32, 1.0] {
        let e = tc + vec2(sx * 13.0, -4.0) * s;
        cv.tri(e + vec2(-6.5, 4.5) * s, e + vec2(6.5, 4.5) * s, e + vec2(0.0, -6.5) * s, lamp);
        cv.tri(e + vec2(-3.5, 3.0) * s, e + vec2(3.5, 3.0) * s, e + vec2(0.0, -3.5) * s, lamp_core);
    }
    // Sourire découpé en croissant chaleureux (trois segments convexes + cœur lumineux).
    let sm_segs = [
        [tc + vec2(-16.0, 9.0) * s, tc + vec2(-6.0, 12.5) * s, tc + vec2(-7.0, 17.5) * s, tc + vec2(-14.5, 13.5) * s],
        [tc + vec2(-6.0, 12.5) * s, tc + vec2(6.0, 12.5) * s, tc + vec2(7.0, 17.5) * s, tc + vec2(-7.0, 17.5) * s],
        [tc + vec2(6.0, 12.5) * s, tc + vec2(16.0, 9.0) * s, tc + vec2(14.5, 13.5) * s, tc + vec2(7.0, 17.5) * s],
    ];
    for q in &sm_segs {
        cv.fill_poly(q, lamp);
    }
    cv.line(tc + vec2(-13.0, 11.5) * s, tc + vec2(-6.0, 15.0) * s, 2.2 * s, lamp_core);
    cv.line(tc + vec2(-6.0, 15.0) * s, tc + vec2(6.0, 15.0) * s, 2.2 * s, lamp_core);
    cv.line(tc + vec2(6.0, 15.0) * s, tc + vec2(13.0, 11.5) * s, 2.2 * s, lamp_core);

    // Quelques lucioles d'automne flottant paisiblement.
    for k in 0..5u32 {
        let x = cv.r.x + cv.r.w * (0.18 + 0.64 * rnd(day + k, 1211)) + 12.0 * s * (time * 0.7 + k as f32 * 1.4).sin();
        let y = cv.r.y + cv.r.h * (0.38 + 0.40 * rnd(day + k, 1212)) + 7.0 * s * (time * 0.9 + k as f32).cos();
        let a = 0.45 + 0.35 * (time * 1.1 + k as f32 * 1.8).sin();
        cv.circle(vec2(x, y), 5.0 * s, alpha(GOLD_BRIGHT, 0.22 * a));
        cv.circle(vec2(x, y), 1.9 * s, alpha(SPARK_CHAMPAGNE, a));
    }
}

/// 13. Pleine lune (`calendrier::est_pleine_lune`) : grande lune nacrée, hérisson noctambule et lucioles.
fn scene_full_moon(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(NIGHT_TOP, NIGHT_MID, NIGHT_BOT);
    draw_night_stars(cv, 22, 0.68, day + 1301, time);

    let s = cv.sc;
    // Grande pleine lune nacrée avec halos et mers lunaires douces.
    let mc = cv.pt(0.64, 0.34);
    let mr = 36.0 * s;
    let breath = 1.0 + 0.03 * (time * 0.8).sin();
    cv.circle(mc, mr * 2.15 * breath, alpha(rgb(218, 228, 248), 0.11));
    cv.circle(mc, mr * 1.50 * breath, alpha(rgb(236, 240, 250), 0.18));
    cv.circle(mc, mr, rgb(246, 244, 232));
    // Taches douces des mers lunaires.
    let maria = alpha(rgb(184, 190, 206), 0.44);
    cv.circle(mc + vec2(-10.0, -8.0) * s, 9.5 * s, maria);
    cv.circle(mc + vec2(8.0, -4.0) * s, 11.0 * s, maria);
    cv.circle(mc + vec2(-4.0, 11.0) * s, 7.5 * s, maria);
    cv.circle(mc + vec2(12.0, 12.0) * s, 5.5 * s, maria);
    cv.circle(mc + vec2(-16.0, 6.0) * s, 4.5 * s, maria);

    // Fin voile de nuage argenté glissant lentement devant le ciel.
    draw_drifting_clouds(cv, 2, 0.22, 0.44, alpha(rgb(176, 194, 224), 0.36), day + 1307, time);

    // Collines nocturnes argentées par la lune.
    cv.terrain(34, rgb(44, 58, 92), |u| {
        cv.r.y + cv.r.h * (0.68 + 0.05 * (u * PI * 1.5 + 0.4).sin())
    });
    cv.terrain(36, rgb(32, 46, 74), |u| {
        cv.r.y + cv.r.h * (0.78 + 0.04 * (u * PI * 1.3 - 0.6).cos())
    });

    // Hérisson noctambule sur la colline gauche, museau levé vers la pleine lune.
    draw_hedgehog(cv, cv.pt(0.32, 0.67), 86.0 * s, true, false, true, time, 0.6);

    // Lucioles dorées paisibles (période 4 à 6 s, zéro clignotement).
    for k in 0..8u32 {
        let x = cv.r.x + cv.r.w * (0.14 + 0.72 * rnd(day + k, 1311)) + 10.0 * s * (time * 0.65 + k as f32 * 1.3).sin();
        let y = cv.r.y + cv.r.h * (0.50 + 0.38 * rnd(day + k, 1312)) + 6.0 * s * (time * 0.8 + k as f32 * 1.7).cos();
        let pulse = 0.45 + 0.40 * (time * (0.9 + 0.35 * rnd(day + k, 1313)) + k as f32 * 2.1).sin();
        cv.circle(vec2(x, y), 6.0 * s, alpha(GOLD_BRIGHT, 0.20 * pulse));
        cv.circle(vec2(x, y), 2.1 * s, alpha(SPARK_CHAMPAGNE, pulse));
    }
}

/// 14. Anniversaire du jeu (30 novembre) : fanions pastel, gâteau, bougie et hérisson en fête.
fn scene_birthday(cv: &Canvas, day: u32, time: f32) {
    cv.sky_3(rgb(168, 194, 224), rgb(222, 214, 220), rgb(252, 232, 206));
    let s = cv.sc;

    // Deux guirlandes de fanions pastel dans les coins supérieurs (strictement dans `r`).
    let flag_cols = [rgb(238, 152, 166), rgb(246, 208, 114), rgb(138, 192, 226), rgb(146, 202, 148), rgb(198, 166, 224)];
    for side in [0usize, 1] {
        let p0 = if side == 0 { cv.pt(0.03, 0.04) } else { cv.pt(0.97, 0.04) };
        let p1 = if side == 0 { cv.pt(0.36, 0.14) } else { cv.pt(0.64, 0.14) };
        let segs = 5usize;
        for i in 0..segs {
            let f0 = i as f32 / segs as f32;
            let f1 = (i + 1) as f32 / segs as f32;
            let a = p0.lerp(p1, f0) + vec2(0.0, 12.0 * s * (f0 * PI).sin());
            let b = p0.lerp(p1, f1) + vec2(0.0, 12.0 * s * (f1 * PI).sin());
            cv.line(a, b, 1.3 * s, alpha(rgb(112, 98, 108), 0.55));
            let mid = a.lerp(b, 0.5);
            let sw = 1.6 * s * (time * 1.4 + i as f32 + side as f32 * 2.0).sin();
            let tip = mid + vec2(sw, 13.0 * s);
            cv.tri(a.lerp(b, 0.12), a.lerp(b, 0.88), tip, flag_cols[(i + side * 2) % flag_cols.len()]);
        }
    }

    // Doux confettis pastel descendant lentement.
    for k in 0..10u32 {
        let fx = 0.08 + 0.84 * rnd(day + k, 1401);
        let fy = wrap(rnd(day + k, 1402) + time * (0.025 + 0.015 * rnd(day + k, 1403)));
        let p = cv.pt(fx, 0.12 + 0.68 * fy) + vec2(7.0 * s * (time * 1.1 + k as f32).sin(), 0.0);
        let rot = (time * 30.0 + rnd(day + k, 1404) * 180.0) % 360.0;
        cv.ellipse(p, 3.8 * s, 1.9 * s, rot, alpha(flag_cols[k as usize % flag_cols.len()], 0.82));
    }

    // Table festive en bois crème.
    let table_y = cv.r.y + cv.r.h * 0.77;
    cv.rect(cv.r.x, table_y, cv.r.w, cv.r.bottom() - table_y, rgb(236, 218, 192));
    cv.line(vec2(cv.r.x, table_y), vec2(cv.r.right(), table_y), 1.8 * s, rgb(196, 172, 142));

    // Gâteau d'anniversaire à deux étages au centre.
    let cc = cv.pt(0.56, 0.77);
    cv.ellipse(cc + vec2(0.0, 4.0 * s), 52.0 * s, 8.0 * s, 0.0, Color::new(0.14, 0.10, 0.12, 0.16));
    // Assiette.
    cv.ellipse(cc + vec2(0.0, 1.0 * s), 48.0 * s, 7.0 * s, 0.0, SNOW_CORE);
    // Étage bas.
    cv.rect(cc.x - 38.0 * s, cc.y - 30.0 * s, 76.0 * s, 30.0 * s, rgb(236, 174, 186));
    cv.rect(cc.x - 38.0 * s, cc.y - 16.0 * s, 76.0 * s, 5.0 * s, rgb(252, 244, 232));
    // Glaçage coulant de l'étage bas.
    cv.rect(cc.x - 39.0 * s, cc.y - 32.0 * s, 78.0 * s, 8.0 * s, rgb(252, 246, 238));
    for i in -3..=3 {
        let dx = i as f32 * 11.0 * s;
        let dr = if i % 2 == 0 { 5.2 } else { 3.8 } * s;
        cv.circle(cc + vec2(dx, -24.0 * s), dr, rgb(252, 246, 238));
    }
    // Étage haut.
    cv.rect(cc.x - 24.0 * s, cc.y - 54.0 * s, 48.0 * s, 23.0 * s, rgb(246, 206, 144));
    cv.rect(cc.x - 25.0 * s, cc.y - 56.0 * s, 50.0 * s, 7.0 * s, rgb(252, 246, 238));
    for i in -2..=2 {
        cv.circle(cc + vec2(i as f32 * 10.0 * s, -49.0 * s), 4.0 * s, rgb(252, 246, 238));
    }

    // Bougie dorée et flamme douce qui vacille calmement.
    let candle_base = cc + vec2(0.0, -56.0 * s);
    cv.rect(candle_base.x - 4.0 * s, candle_base.y - 26.0 * s, 8.0 * s, 26.0 * s, rgb(124, 174, 226));
    cv.line(candle_base + vec2(-3.5, -6.0) * s, candle_base + vec2(3.5, -12.0) * s, 2.0 * s, SNOW_CORE);
    cv.line(candle_base + vec2(-3.5, -16.0) * s, candle_base + vec2(3.5, -22.0) * s, 2.0 * s, SNOW_CORE);
    let fl_c = candle_base + vec2(0.0, -33.0 * s);
    let fl_sway = 1.6 * s * (time * 2.4).sin();
    let fl_glow = 0.24 + 0.06 * (time * 1.9).cos();
    cv.circle(fl_c, 20.0 * s, alpha(GOLD_BRIGHT, fl_glow));
    cv.circle(fl_c + vec2(0.0, 2.0 * s), 5.2 * s, rgb(244, 166, 62));
    cv.tri(fl_c + vec2(-5.0, 2.0) * s, fl_c + vec2(5.0, 2.0) * s, fl_c + vec2(fl_sway, -10.0 * s), rgb(244, 166, 62));
    cv.circle(fl_c + vec2(fl_sway * 0.3, 1.5 * s), 2.8 * s, SPARK_CHAMPAGNE);

    // Petit hérisson ravi devant le gâteau !
    draw_hedgehog(cv, cv.pt(0.34, 0.65), 82.0 * s, true, false, true, time, 0.5);
}

/// 15. Numéros ronds du défi (`#100`, `#200`, `#365`, `#500`, `#1000`, `#1470`…) :
/// rideau tissé brodé d'or (sans texte), couronne de laurier et étoile-médaillon.
fn scene_round_number(cv: &Canvas, number: u32, season: Season, time: f32) {
    let base_fabric = match season {
        Season::Spring => rgb(42, 68, 86),
        Season::Summer => rgb(36, 60, 92),
        Season::Autumn => rgb(72, 48, 66),
        Season::Winter => rgb(34, 48, 82),
    };
    cv.sky_3(shade(base_fabric, 0.85), base_fabric, shade(base_fabric, 1.15));

    // Plis verticaux très doux du tissu du Rideau du défi.
    let folds = 12usize;
    let fw = cv.r.w / folds as f32;
    for i in 0..folds {
        let x = cv.r.x + i as f32 * fw;
        let col = if i % 2 == 0 {
            Color::new(1.0, 0.98, 0.92, 0.045)
        } else {
            Color::new(0.0, 0.0, 0.04, 0.065)
        };
        cv.rect(x, cv.r.y, fw * 0.55, cv.r.h, col);
    }

    let s = cv.sc;
    // Frise de points de croix brodés en haut et en bas (clin d'œil à `fetes.rs`).
    let cross_half = 3.6 * s;
    let cross_th = (1.6 * s).max(1.0);
    let step = 18.0 * s;
    let margin_x = 28.0 * s;
    let span = (cv.r.w - 2.0 * margin_x).max(step);
    let count = ((span / step).floor() as usize).clamp(5, 28);
    let x0 = cv.r.center().x - (count as f32 - 1.0) * 0.5 * step;
    for y in [cv.r.y + 15.0 * s, cv.r.bottom() - 15.0 * s] {
        for i in 0..count {
            let p = vec2(x0 + i as f32 * step, y);
            let col = if i % 2 == 0 { alpha(GOLD_BRIGHT, 0.78) } else { alpha(GOLD, 0.62) };
            cv.line(p + vec2(-cross_half, -cross_half), p + vec2(cross_half, cross_half), cross_th, col);
            cv.line(p + vec2(-cross_half, cross_half), p + vec2(cross_half, -cross_half), cross_th, col);
        }
    }

    // Couronne de laurier dorée encadrant le médaillon central.
    let c = cv.r.center();
    let breath = 1.0 + 0.03 * (time * 0.9).sin();
    cv.circle(c, 72.0 * s * breath, alpha(GOLD_BRIGHT, 0.11));

    for side in [-1.0f32, 1.0] {
        let n_leaves = 8usize;
        for i in 0..n_leaves {
            let f = i as f32 / (n_leaves - 1) as f32;
            // Arc de bas en haut sur le flanc gauche ou droit.
            let ang = FRAC_PI_2 - side * (0.28 + 2.25 * f);
            let r_arc = 54.0 * s;
            let pos = c + vec2(ang.cos() * r_arc * 1.15, ang.sin() * r_arc);
            let tang = vec2(-ang.sin(), ang.cos()) * (-side);
            let out_n = vec2(ang.cos(), ang.sin());
            let leaf_len = (13.0 - 2.5 * f) * s;
            let leaf_w = 4.2 * s;
            for sign_n in [-1.0f32, 1.0] {
                let d = (tang * 0.78 + out_n * (0.48 * sign_n)).normalize_or_zero();
                let n = vec2(-d.y, d.x) * leaf_w;
                let tip = pos + d * leaf_len;
                let mid = pos.lerp(tip, 0.48);
                let lcol = if sign_n > 0.0 { GOLD_BRIGHT } else { GOLD };
                cv.fill_poly(&[pos, mid + n, tip, mid - n], lcol);
            }
        }
    }

    // Ruban bordeaux noué sous la couronne de laurier.
    let bow = c + vec2(0.0, 52.0 * s);
    for sx in [-1.0f32, 1.0] {
        cv.fill_poly(&[bow, bow + vec2(sx * 24.0, -7.0) * s, bow + vec2(sx * 28.0, 5.0) * s, bow + vec2(sx * 8.0, 5.0) * s], RIBBON_WINE);
        cv.fill_poly(&[bow + vec2(sx * 3.0, 2.0) * s, bow + vec2(sx * 16.0, 19.0) * s, bow + vec2(sx * 7.0, 21.0) * s], shade(RIBBON_WINE, 0.85));
    }
    cv.circle(bow, 5.5 * s, GOLD);

    // Médaillon central brodé : anneau d'or et étoile facettée à 8 pointes.
    let med_r = 34.0 * s;
    cv.circle(c, med_r + 3.0 * s, BRONZE_INK);
    cv.circle(c, med_r, GOLD_DEEP);
    cv.circle(c, med_r * 0.86, mix(base_fabric, GOLD_DEEP, 0.28));
    cv.circle_lines(c, med_r * 0.76, 1.4 * s, alpha(GOLD_BRIGHT, 0.72));

    let rot = 0.08 * (time * 0.5).sin();
    draw_sparkle4(cv, c, med_r * 0.68, rot + FRAC_PI_4, GOLD);
    draw_sparkle4(cv, c, med_r * 0.76, rot, GOLD_BRIGHT);
    cv.circle(c, 5.2 * s, SPARK_CHAMPAGNE);

    // Rosaces brodées latérales (enrichies pour les grands jalons >= 365).
    let grand = number >= 365;
    let flanks: &[f32] = if grand { &[-155.0, -108.0, 108.0, 155.0] } else { &[-124.0, 124.0] };
    for (idx, &dx) in flanks.iter().enumerate() {
        let fc = c + vec2(dx * s, 0.0);
        let tw = 0.72 + 0.28 * (time * 0.9 + idx as f32 * 1.4).sin();
        draw_sparkle4(cv, fc, (if idx % 2 == 0 { 11.0 } else { 8.0 }) * s, 0.0, alpha(GOLD_BRIGHT, 0.85 * tw));
        for off in [vec2(0.0, -16.0), vec2(0.0, 16.0)] {
            cv.circle(fc + off * s, 2.2 * s, alpha(SPARK_CHAMPAGNE, 0.65 * tw));
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Tests unitaires (logique pure, sans contexte OpenGL)
// ---------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn j(y: i32, m: u32, d: u32) -> u32 {
        daily::days_from_ymd(y, m, d)
    }

    #[test]
    fn jours_speciaux_et_priorites() {
        // Noël (24–26/12), Inocentada (28/12), Saint-Sylvestre (31/12), Épiphanie (6/1).
        for d in 24..=26 {
            assert_eq!(scene_of(j(2026, 12, d)), Scene::Christmas);
        }
        assert_eq!(scene_of(j(2026, 12, 28)), Scene::Inocentada);
        assert_eq!(scene_of(j(2026, 12, 31)), Scene::NewYearEve);
        assert_eq!(scene_of(j(2027, 1, 6)), Scene::Epiphany);

        // Saint-Valentin, Fallas, Saint-Patrick (prioritaire le 17/3).
        assert_eq!(scene_of(j(2027, 2, 14)), Scene::Valentine);
        assert_eq!(scene_of(j(2027, 3, 15)), Scene::Fallas);
        assert_eq!(scene_of(j(2027, 3, 16)), Scene::Fallas);
        assert_eq!(scene_of(j(2027, 3, 17)), Scene::StPatrick);
        assert_eq!(scene_of(j(2027, 3, 18)), Scene::Fallas);
        assert_eq!(scene_of(j(2027, 3, 19)), Scene::Fallas);

        // Pâques (et la veille) sur 2027–2030, et priorité sur le 1er avril en 2029.
        assert_eq!(scene_of(j(2027, 3, 27)), Scene::Easter);
        assert_eq!(scene_of(j(2027, 3, 28)), Scene::Easter);
        assert_eq!(scene_of(j(2027, 4, 1)), Scene::AprilFools);
        assert_eq!(scene_of(j(2028, 4, 16)), Scene::Easter);
        assert_eq!(scene_of(j(2029, 4, 1)), Scene::Easter);
        assert_eq!(scene_of(j(2030, 4, 21)), Scene::Easter);

        // Sant Joan, Mocadorà, Samhain, anniversaire du jeu (30/11).
        assert_eq!(scene_of(j(2027, 6, 23)), Scene::SantJoan);
        assert_eq!(scene_of(j(2027, 6, 24)), Scene::SantJoan);
        assert_eq!(scene_of(j(2027, 10, 9)), Scene::Mocadora);
        assert_eq!(scene_of(j(2027, 10, 31)), Scene::Samhain);
        assert_eq!(scene_of(j(2027, 11, 1)), Scene::Samhain);
        assert_eq!(scene_of(j(2027, 11, 2)), Scene::Samhain);
        assert_eq!(scene_of(daily::DAY0), Scene::Birthday);
        assert_eq!(scene_of(j(2027, 11, 30)), Scene::Birthday);

        // Numéros brodés et multiples de 100.
        for n in calendrier::NUMEROS_BRODES {
            assert_eq!(scene_of(daily::day_of_number(n)), Scene::RoundNumber(n));
        }
        assert_eq!(scene_of(daily::day_of_number(200)), Scene::RoundNumber(200));
        assert_eq!(scene_of(daily::day_of_number(300)), Scene::RoundNumber(300));

        // Pleine lune ordinaire (21/02/2027 est pleine lune sans autre fête).
        assert_eq!(scene_of(j(2027, 2, 21)), Scene::FullMoon);
    }

    #[test]
    fn semaine_et_alternance_du_dimanche() {
        // Semaine ordinaire sans fête ni pleine lune (8–14 février 2027 sauf le 14 = Saint-Valentin ;
        // prenons 1–7 février 2027 : lundi 1/2 au dimanche 7/2, vérifions qu'il n'y a pas de pleine lune).
        let mon = j(2027, 2, 1);
        assert_eq!(daily::weekday(mon), 0);
        assert!(!calendrier::est_pleine_lune(mon));
        assert_eq!(scene_of(mon), Scene::MondaySunrise);
        assert_eq!(scene_of(mon + 1), Scene::TuesdayPath);
        assert_eq!(scene_of(mon + 2), Scene::WednesdayHills);
        assert_eq!(scene_of(mon + 3), Scene::ThursdayForest);
        assert_eq!(scene_of(mon + 4), Scene::FridaySea);
        assert_eq!(scene_of(mon + 5), Scene::SaturdayMountain);

        // Alternance exacte des deux variantes du dimanche d'après `daily::spec`.
        let sun1 = daily::DAY0 + 6; // semaine 0 (paire) : 6/12/2026 -> Deux par ligne
        let sun2 = daily::DAY0 + 13; // semaine 1 (impaire) : 13/12/2026 -> Piquants longs
        assert_eq!(daily::spec(6).k, 2);
        assert!(daily::spec(13).knight);
        assert_eq!(scene_of(sun1), Scene::SundayTwoHedgehogs);
        assert_eq!(scene_of(sun2), Scene::SundayLongSpines);
        // Aucun débordement ni panique avant `DAY0`.
        let _ = scene_of(0);
        let _ = season_of(0);
    }

    #[test]
    fn saisons_astronomiques() {
        assert_eq!(season_of(j(2027, 1, 15)), Season::Winter);
        assert_eq!(season_of(j(2027, 4, 15)), Season::Spring);
        assert_eq!(season_of(j(2027, 7, 15)), Season::Summer);
        assert_eq!(season_of(j(2027, 10, 15)), Season::Autumn);
        assert_eq!(season_of(j(2027, 12, 25)), Season::Winter);
    }

    #[test]
    fn rognage_strict_dans_le_rectangle() {
        let r = Rect::new(80.0, 290.0, 560.0, 200.0);
        let cv = Canvas::new(r);
        let huge = [
            vec2(r.x - 120.0, r.y - 80.0),
            vec2(r.right() + 140.0, r.y - 40.0),
            vec2(r.right() + 90.0, r.bottom() + 110.0),
            vec2(r.x - 60.0, r.bottom() + 90.0),
        ];
        let clipped = cv.clip_poly(&huge);
        assert!(clipped.len() >= 4);
        for p in &clipped {
            assert!(p.x >= r.x - 1e-4 && p.x <= r.right() + 1e-4, "x hors r: {}", p.x);
            assert!(p.y >= r.y - 1e-4 && p.y <= r.bottom() + 1e-4, "y hors r: {}", p.y);
            // Vérifie aussi que le point reste dans les coins arrondis.
            let dx = (r.x + cv.rad - p.x).max(0.0).max(p.x - (r.right() - cv.rad));
            let dy = (r.y + cv.rad - p.y).max(0.0).max(p.y - (r.bottom() - cv.rad));
            assert!(dx * dx + dy * dy <= (cv.rad + 0.05) * (cv.rad + 0.05), "coin dépassé: {p:?}");
        }
    }

    #[test]
    fn plafonds_accessibilite() {
        // 2 bouquets par cycle de `NYE_BURST_CYCLE` secondes : strictement sous 3 éclats/s (WCAG 2.3.1).
        let rate = 2.0 / NYE_BURST_CYCLE;
        assert!(rate <= 3.0, "fréquence trop élevée : {rate}/s");
    }
}
