//! Progression et cosmétiques (verdict §4) : ce que le joueur a mérité (le Sentier, la patine, les
//! récompenses de mode, les insignes), le Carnet de déductions, la cérémonie d'un déblocage sur l'écran de
//! fin, la Vitrine et le Sentier.
//!
//! Les règles (seuils, récompenses) sont dans `regions::progress` ; ce module les applique à la sauvegarde
//! et les dessine. Les déblocages sont des identifiants texte : `uni:flotte`, `piece:pre:1`,
//! `saison:geo:2`, `fx:kintsugi`, `fx:etincelles`, `cadre:bois`, `chrono:fantome`, `insigne:4`…

use macroquad::prelude::*;

use regions::campaign::{Level, Skill};
use regions::daily;
use regions::human::{self, Tech};
use regions::progress::{self, Badge, Stats, CARNET_CARDS, STAMP_AFTER};

use crate::effects::{self, Frame, Victory};
use crate::gfx::*;
use crate::i18n::{tr, T};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::{self, Universe, UNIVERSES};
use crate::Ctx;

// -------------------------------------------------------------------------------------------------
// Ce que le joueur a mérité
// -------------------------------------------------------------------------------------------------

/// Les compteurs de la progression, recalculés depuis la sauvegarde.
pub fn stats(ctx: &Ctx) -> Stats {
    let s = &ctx.save;
    let today = crate::platform::today();
    let mut golds = 0;
    let mut perfect_hard = 0;
    for skill in [Skill::Easy, Skill::Medium, Skill::Hard, Skill::Expert] {
        let levels = &ctx.campaigns[skill.index()];
        for (i, l) in levels.iter().enumerate() {
            let best = s.level_best(skill, i);
            if best > 0 && l.medal(best) == 3 {
                golds += 1;
            }
            if matches!(skill, Skill::Hard | Skill::Expert) && s.is_flawless(skill, i) {
                perfect_hard += 1;
            }
        }
    }
    // Les médailles d'or du défi ne comptent que faites à la main (pas avec les croix automatiques).
    let daily_golds = s.daily.iter().filter(|r| r.medal == 3 && !r.auto_cross).count() as u32;
    // Colliers complets : les mois du premier défi à aujourd'hui.
    let res: Vec<(u32, u8, bool)> = s.daily.iter().map(|r| (r.day, r.medal, r.late())).collect();
    let mut necklaces = 0;
    let (y0, m0, _) = daily::ymd(daily::DAY0);
    let (y1, m1, _) = daily::ymd(today.max(daily::DAY0));
    let (mut y, mut m) = (y0, m0);
    while (y, m) <= (y1, m1) {
        if daily::pearls(&daily::necklace(y, m, &res, today)) >= daily::NECKLACE_FULL {
            necklaces += 1;
        }
        if m == 12 {
            y += 1;
            m = 1;
        } else {
            m += 1;
        }
    }
    let lucifer_first_try = (0..s.luc_won.len()).filter(|&i| s.lucifer_golden(i)).count() as u32;
    Stats {
        sentier: s.sentier_stars(),
        golds: golds + daily_golds,
        trial: s.owns(crate::save::OWN_TRIAL),
        chrono_tiers: s.chrono_best,
        chrono_golds: s.chrono.iter().filter(|r| r.medal == 3).count() as u32,
        lucifer_won: s.luc_won.iter().filter(|&&d| d > 0).count() as u32,
        lucifer_first_try,
        stamps: s.carnet.iter().filter(|&&c| c >= STAMP_AFTER).count() as u32,
        necklaces,
        best_streak: daily::streak(&crate::daily_screen::on_time_days(&s.daily), today).best,
        perfect_hard,
        solved: s.solved_total,
        expert_e1: s.first_done(Skill::Expert, 10),
        expert_e2: s.first_done(Skill::Expert, 20),
        expert_e4: (30..40).all(|i| s.level_done(Skill::Expert, i)),
        daily_golds,
    }
}

/// Donne tout ce qui est mérité (sans le présenter : voir [`next_ceremony`]). Rend vrai si quelque chose
/// est nouveau.
pub fn grant(ctx: &mut Ctx) -> bool {
    let st = stats(ctx);
    let mut new = false;
    for id in progress::earned(&st) {
        new |= ctx.save.give(&id);
    }
    for (k, uni) in progress::UNIVERSES.iter().enumerate() {
        let won = ctx.save.patina.get(k).copied().unwrap_or(0);
        for id in progress::patina_earned(uni, won) {
            new |= ctx.save.give(&id);
        }
    }
    for b in Badge::ALL {
        if b.level(&st).0 > 0 {
            new |= ctx.save.give(&b.id());
        }
    }
    if new {
        ctx.save.store();
    }
    new
}

/// Une grille gagnée : la patine de l'univers en cours (chaque victoire compte), et le Carnet (les
/// techniques dont la grille a eu besoin ; sans indice, elles comptent pour le tampon « maîtrisée », mais
/// une seule fois par grille : `first` est faux quand on rejoue une grille déjà gagnée).
pub fn on_grid_won(ctx: &mut Ctx, level: &Level, hints: u32, first: bool) {
    let k = ctx.universe.min(progress::UNIVERSES.len() - 1);
    let s = &mut ctx.save;
    if s.patina.len() < progress::UNIVERSES.len() {
        s.patina.resize(progress::UNIVERSES.len(), 0);
    }
    if s.patina_since.len() < progress::UNIVERSES.len() {
        s.patina_since.resize(progress::UNIVERSES.len(), 0);
    }
    s.patina[k] += 1;
    if s.patina_since[k] == 0 {
        s.patina_since[k] = crate::platform::today();
    }
    let gr = human::grade(&level.p.geom(), Tech::Contradiction);
    if s.carnet.len() < CARNET_CARDS {
        s.carnet.resize(CARNET_CARDS, 0);
    }
    for card in progress::cards_of(&gr.uses, level.p.k, level.p.knight) {
        s.carnet_open |= 1 << card;
        if hints == 0 && first {
            s.carnet[card] += 1;
        }
    }
}

/// Un indice a servi : sa carte du Carnet s'ouvre.
pub fn on_hint(ctx: &mut Ctx, tech: Tech) {
    ctx.save.carnet_open |= 1 << tech.index();
}

/// Les déblocages qu'on présente (pas les clés invisibles ni l'univers de départ).
fn presentable(id: &str) -> bool {
    // Seul le Pré, l'univers de départ, ne se présente pas. L'Atelier se gagne depuis la v1.3 (10 étoiles) :
    // il a sa cérémonie ; qui l'avait déjà ne la voit pas (`SaveData::upgrade`).
    !id.starts_with("cle:") && id != "uni:pre" && parse(id).is_some()
}

/// L'univers d'un objet propre à un univers (variante de pièce, saison), s'il est encore fermé : l'objet
/// attend, marqué d'un cadenas (§4.5).
fn locked_universe(ctx: &Ctx, id: &str) -> Option<usize> {
    match parse(id)? {
        Item::Piece(u, _) | Item::Season(u, _) if !ctx.save.owns(&format!("uni:{}", progress::UNIVERSES[u])) => Some(u),
        _ => None,
    }
}

/// Les déblocages à présenter sur un écran de fin, dans l'ordre de [`rank`] : un seul d'habitude ; trois ou
/// plus à la fois (après une mise à jour, par exemple), une étagère de huit au plus. Ils ne sont marqués vus
/// qu'une fois la cérémonie fermée ([`ceremony_seen`]) : quitter l'écran avant les garde pour la fois suivante.
pub fn next_ceremony(ctx: &Ctx) -> Vec<String> {
    let mut v: Vec<String> = ctx.save.owned.iter().filter(|o| presentable(o) && !ctx.save.seen.contains(o) && locked_universe(ctx, o).is_none()).cloned().collect();
    v.sort_by_key(|id| rank(id));
    v.truncate(if v.len() >= 3 { 8 } else { 1 });
    v
}

/// La cérémonie de `id` a été vue.
pub fn ceremony_seen(ctx: &mut Ctx, id: &str) {
    if !ctx.save.seen.iter().any(|s| s == id) {
        ctx.save.seen.push(id.to_string());
        ctx.save.store();
    }
}

/// Des nouveautés que le joueur n'a pas encore vues dans la Vitrine (le point sur son bouton).
pub fn vitrine_news(ctx: &Ctx) -> bool {
    ctx.save.owned.iter().filter(|o| presentable(o)).count() as u32 > ctx.save.vitrine_seen
}

// -------------------------------------------------------------------------------------------------
// Les objets de la collection
// -------------------------------------------------------------------------------------------------

/// Un objet de la collection, lu dans son identifiant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    Uni(usize),
    /// Variante de pièce (1 à 3, 4 et 5 : prestige).
    Piece(usize, u8),
    Season(usize, u8),
    Fx(Victory),
    /// L'effet de pose « Étincelles ».
    Sparkles,
    Frame(Frame),
    /// Récompenses du Chrono : 0 sablier, 1 Fantôme, 2 comète, 3 chrono doré.
    Chrono(u8),
    Badge(usize),
    /// Un son de pose, pour tous les univers : l'onde de synthèse (0 flûte, 1 sifflet, 2 puce).
    Sound(u8),
    /// La musique d'ambiance d'un univers : 1 à 3 voix (plus tard 4 : la version du soir).
    Music(usize, u8),
}

/// Les sons de pose, dans l'ordre du Sentier : (identifiant, onde de synthèse de `sfx.rs`).
pub const SOUNDS: [(&str, u8); 3] = [("son:flute", 0), ("son:sifflet", 1), ("son:puce", 2)];

pub fn parse(id: &str) -> Option<Item> {
    let mut p = id.split(':');
    let kind = p.next()?;
    let a = p.next().unwrap_or("");
    let b = p.next().unwrap_or("");
    let uni = |s: &str| progress::UNIVERSES.iter().position(|&u| u == s);
    let variant = |s: &str| -> Option<u8> {
        match s {
            "1" | "2" | "3" => s.parse().ok(),
            "porcepic" | "doree" | "intercepteur" | "lanterne" => Some(4),
            "aviateur" => Some(5),
            _ => None,
        }
    };
    match kind {
        "uni" => uni(a).map(Item::Uni),
        "piece" => Some(Item::Piece(uni(a)?, variant(b)?)),
        "saison" => Some(Item::Season(uni(a)?, b.parse().ok()?)),
        "fx" if a == "etincelles" => Some(Item::Sparkles),
        "fx" => Victory::ALL.iter().copied().find(|v| v.id() == id).map(Item::Fx),
        "cadre" => Frame::from_id(id).map(Item::Frame),
        "chrono" => ["sablier", "fantome", "comete", "dore"].iter().position(|&c| c == a).map(|k| Item::Chrono(k as u8)),
        "insigne" => a.parse().ok().filter(|&k: &usize| k < 12).map(Item::Badge),
        "son" => SOUNDS.iter().find(|(s, _)| *s == id).map(|&(_, w)| Item::Sound(w)),
        "mus" => {
            let n = match b {
                "1" | "2" | "3" => b.parse().ok()?,
                _ => return None,
            };
            Some(Item::Music(uni(a)?, n))
        }
        _ => None,
    }
}

/// L'ordre des cérémonies (verdict des musiques §5) : un secret, puis univers, musique, personnage, saison,
/// son, effet, cadre, insigne.
fn rank(id: &str) -> u8 {
    if id.starts_with("secret:") {
        return 0;
    }
    match parse(id) {
        Some(Item::Uni(_)) => 1,
        Some(Item::Music(..)) => 2,
        Some(Item::Piece(..)) => 3,
        Some(Item::Season(..)) => 4,
        Some(Item::Sound(_)) => 5,
        Some(Item::Fx(_) | Item::Sparkles | Item::Chrono(_)) => 6,
        Some(Item::Frame(_)) => 7,
        Some(Item::Badge(_)) => 8,
        None => 9,
    }
}

/// La catégorie d'équipement d'un objet : on n'en équipe qu'un par catégorie.
fn category(id: &str) -> Option<String> {
    Some(match parse(id)? {
        Item::Piece(u, _) => format!("piece:{}", progress::UNIVERSES[u]),
        Item::Season(u, _) => format!("saison:{}", progress::UNIVERSES[u]),
        Item::Fx(_) => "fx".into(),
        Item::Sparkles => "pose".into(),
        Item::Frame(_) => "cadre".into(),
        Item::Chrono(0) | Item::Chrono(3) => "cadran".into(),
        Item::Chrono(2) => "comete".into(),
        Item::Sound(_) => "son".into(),
        _ => return None,
    })
}

pub fn equipped(ctx: &Ctx, id: &str) -> bool {
    match parse(id) {
        // Les musiques ne s'équipent pas : un seul interrupteur, « Ambiance ».
        Some(Item::Music(..)) => ctx.save.ambient_level > 0,
        _ => ctx.save.equipped.iter().any(|e| e == id),
    }
}

/// Le son de pose équipé (son onde), s'il y en a un.
pub fn pose_sound(ctx: &Ctx) -> Option<u8> {
    ctx.save.equipped.iter().find_map(|e| match parse(e) {
        Some(Item::Sound(w)) => Some(w),
        _ => None,
    })
}

/// « Essayer », à la cérémonie : équipe l'objet nouveau. Une musique allume l'ambiance, et ne l'éteint jamais
/// (elle peut déjà jouer, avec la musique d'un autre univers).
pub fn try_on(ctx: &mut Ctx, id: &str) {
    if matches!(parse(id), Some(Item::Music(..))) && ctx.save.ambient_level > 0 {
        return;
    }
    equip(ctx, id);
}

/// Équipe un objet (ou change d'univers) ; le toucher à nouveau le retire, sauf un univers.
pub fn equip(ctx: &mut Ctx, id: &str) {
    if !ctx.save.owns(id) || locked_universe(ctx, id).is_some() {
        return;
    }
    if let Some(Item::Uni(k)) = parse(id) {
        ctx.universe = k;
        ctx.save.universe = UNIVERSES[k].id.to_string();
        ctx.save.store();
        return;
    }
    // Une musique : l'interrupteur « Ambiance » (allumé à mi-volume, ou éteint).
    if let Some(Item::Music(..)) = parse(id) {
        ctx.save.ambient_level = if ctx.save.ambient_level > 0 { 0 } else { 2 };
        ctx.save.store();
        return;
    }
    let Some(cat) = category(id) else { return };
    let was = equipped(ctx, id);
    ctx.save.equipped.retain(|e| category(e).as_deref() != Some(&cat));
    if !was {
        ctx.save.equipped.push(id.to_string());
        // Une variante ou une saison d'un autre univers : on passe dans cet univers (§4.9).
        if let Some(Item::Piece(u, _) | Item::Season(u, _)) = parse(id) {
            ctx.universe = u;
            ctx.save.universe = UNIVERSES[u].id.to_string();
        }
    }
    ctx.save.store();
}

/// L'effet de victoire équipé.
pub fn victory(ctx: &Ctx) -> Victory {
    ctx.save.equipped.iter().find_map(|e| match parse(e) {
        Some(Item::Fx(v)) => Some(v),
        _ => None,
    }).unwrap_or(Victory::Default)
}

/// Le cadre équipé.
pub fn frame(ctx: &Ctx) -> Frame {
    ctx.save.equipped.iter().find_map(|e| match parse(e) {
        Some(Item::Frame(f)) => Some(f),
        _ => None,
    }).unwrap_or(Frame::Plain)
}

/// Dessine un objet en vignette (dans un carré de côté `size`) ; `lit` à 0 : sa silhouette.
pub fn draw_item(id: &str, c: Vec2, size: f32, t: f32, lit: f32) {
    let Some(item) = parse(id) else { return };
    match item {
        Item::Uni(k) => {
            let u = UNIVERSES[k];
            let s = size * 0.45;
            for (i, ci) in [0usize, 1, 2, 3].iter().enumerate() {
                let x = c.x - s + (i % 2) as f32 * s;
                let y = c.y - s + (i / 2) as f32 * s;
                draw_rectangle(x, y, s, s, u.regions[u.order[*ci] as usize]);
            }
            draw_rectangle_lines(c.x - s, c.y - s, 2.0 * s, 2.0 * s, 3.0, u.border);
            univers::draw_piece(&u, c + vec2(-s * 0.5, -s * 0.5), s, 1.0, t);
            univers::draw_piece(&u, c + vec2(s * 0.5, s * 0.5), s, 1.0, t + 1.3);
        }
        Item::Piece(k, v) => {
            let u = UNIVERSES[k].dressed(v, 0);
            rrect(c.x - size * 0.45, c.y - size * 0.45, size * 0.9, size * 0.9, size * 0.15, u.regions[u.order[1] as usize]);
            univers::draw_piece(&u, c, size * 0.8, 1.0, t);
        }
        Item::Season(k, s) => {
            let u = UNIVERSES[k].dressed(0, s);
            let r = Rect::new(c.x - size * 0.45, c.y - size * 0.45, size * 0.9, size * 0.9);
            rrect(r.x, r.y, r.w, r.h, size * 0.15, u.bg_bottom);
            rrect(r.x, r.y, r.w, r.h * 0.5, size * 0.15, u.bg_top);
            univers::draw_piece(&u, c + vec2(0.0, size * 0.1), size * 0.5, 1.0, t);
        }
        Item::Fx(v) => effects::draw_victory_thumb(v, c, size, t),
        Item::Sparkles => effects::draw_sparkles_thumb(c, size, t),
        Item::Frame(f) => effects::draw_frame_thumb(f, c, size),
        Item::Chrono(k) => {
            let col = if k == 3 { rgb(242, 194, 48) } else { INK };
            match k {
                0 => {
                    // Sablier.
                    let h = size * 0.35;
                    draw_triangle(c + vec2(-h * 0.7, -h), c + vec2(h * 0.7, -h), c, col);
                    draw_triangle(c + vec2(-h * 0.7, h), c + vec2(h * 0.7, h), c, col);
                }
                1 => {
                    // Le Fantôme : une barre et sa fine ligne.
                    rrect(c.x - size * 0.4, c.y - 6.0, size * 0.8, 12.0, 6.0, alpha(INK, 0.25));
                    rrect(c.x - size * 0.4, c.y - 6.0, size * 0.45, 12.0, 6.0, INK);
                    draw_line(c.x + size * 0.15, c.y - 16.0, c.x + size * 0.15, c.y + 16.0, 3.0, rgb(230, 90, 60));
                }
                2 => effects::draw_comet_thumb(c, size, t),
                _ => {
                    draw_circle(c.x, c.y, size * 0.36, col);
                    draw_circle(c.x, c.y, size * 0.28, WHITE);
                    draw_line(c.x, c.y, c.x, c.y - size * 0.2, 3.0, INK);
                    draw_line(c.x, c.y, c.x + size * 0.14, c.y, 3.0, INK);
                }
            }
        }
        Item::Badge(k) => draw_badge(Badge::ALL[k], c, size * 0.42, 3),
        Item::Sound(w) => {
            // Un haut-parleur et son onde (sinus, triangle ou carré arrondi).
            let s = size * 0.5;
            let col = INK;
            draw_rectangle(c.x - s * 0.8, c.y - s * 0.22, s * 0.3, s * 0.44, col);
            draw_triangle(c + vec2(-s * 0.52, -s * 0.22), c + vec2(-s * 0.15, -s * 0.55), c + vec2(-s * 0.15, s * 0.55), col);
            draw_triangle(c + vec2(-s * 0.52, -s * 0.22), c + vec2(-s * 0.52, s * 0.22), c + vec2(-s * 0.15, s * 0.55), col);
            let mut prev = None;
            for i in 0..=24 {
                let x = i as f32 / 24.0;
                let ph = x * 2.0;
                let y = match w {
                    0 => (ph * std::f32::consts::TAU).sin(),
                    1 => 4.0 * (ph - 0.25 - (ph - 0.25).floor() - 0.5).abs() - 1.0,
                    _ => ((ph * std::f32::consts::TAU).sin() * 3.0).tanh(),
                };
                let p = vec2(c.x + s * (0.05 + 0.8 * x), c.y - y * s * 0.3);
                if let Some(q) = prev {
                    let q: Vec2 = q;
                    draw_line(q.x, q.y, p.x, p.y, (size * 0.05).max(2.0), rgb(214, 160, 30));
                }
                prev = Some(p);
            }
        }
        Item::Music(k, n) => {
            // Une croche aux couleurs de l'univers, et ses voix en points (●○○).
            let u = UNIVERSES[k];
            let s = size * 0.5;
            let col = u.accent;
            draw_circle(c.x - s * 0.3, c.y + s * 0.28, s * 0.2, col);
            draw_circle(c.x + s * 0.32, c.y + s * 0.14, s * 0.2, col);
            let th = (size * 0.06).max(2.0);
            draw_line(c.x - s * 0.12, c.y + s * 0.28, c.x - s * 0.12, c.y - s * 0.5, th, col);
            draw_line(c.x + s * 0.5, c.y + s * 0.14, c.x + s * 0.5, c.y - s * 0.64, th, col);
            draw_line(c.x - s * 0.12, c.y - s * 0.5, c.x + s * 0.5, c.y - s * 0.64, th * 1.8, col);
            for d in 0..3u8 {
                let p = vec2(c.x + (d as f32 - 1.0) * s * 0.3, c.y + s * 0.72);
                if d < n {
                    draw_circle(p.x, p.y, s * 0.08, INK);
                } else {
                    draw_circle_lines(p.x, p.y, s * 0.08, 1.5, INK);
                }
            }
        }
    }
    if lit < 1.0 {
        // La silhouette dans l'ombre : on assombrit la vignette.
        rrect(c.x - size * 0.5, c.y - size * 0.5, size, size, size * 0.18, Color::new(0.05, 0.05, 0.1, 0.85 * (1.0 - lit)));
    }
}

/// Un insigne dessiné et chiffré, sans mots (§4.6) ; `level` 1 bronze, 2 argent, 3 or (0 : à venir).
pub fn draw_badge(b: Badge, c: Vec2, r: f32, level: u8) {
    let metal = if level == 0 { rgb(200, 200, 205) } else { medal_color(level) };
    draw_circle(c.x, c.y + r * 0.08, r * 1.05, Color::new(0.0, 0.0, 0.1, 0.22));
    draw_circle(c.x, c.y, r, metal);
    draw_circle(c.x, c.y, r * 0.8, shade(metal, 1.12));
    let ink = shade(metal, 0.5);
    match b {
        Badge::FullSky => {
            for k in 0..5 {
                let a = k as f32 * std::f32::consts::TAU / 5.0;
                icon_star(c + vec2(a.cos(), a.sin()) * r * 0.42, r * 0.2, ink);
            }
        }
        Badge::Hedgehog100 | Badge::Hedgehog300 | Badge::Hedgehog1000 => {
            let n = match b {
                Badge::Hedgehog100 => "100",
                Badge::Hedgehog300 => "300",
                _ => "1000",
            };
            let u = UNIVERSES[0];
            univers::draw_piece(&u, c + vec2(0.0, -r * 0.18), r * 0.9, 1.0, 0.0);
            draw_rectangle(c.x - r * 0.5, c.y + r * 0.25, r, r * 0.3, alpha(ink, 0.25));
            let _ = n;
            for k in 0..n.len() {
                draw_circle(c.x - r * 0.3 + k as f32 * r * 0.2, c.y + r * 0.4, r * 0.06, ink);
            }
        }
        Badge::Lightning | Badge::GoldLightning => {
            let p = |x: f32, y: f32| c + vec2(x, y) * r;
            draw_triangle(p(0.15, -0.7), p(-0.35, 0.1), p(0.05, 0.1), ink);
            draw_triangle(p(-0.05, -0.1), p(0.35, -0.1), p(-0.15, 0.7), ink);
        }
        Badge::Dawn | Badge::GoldenDawn => {
            crate::lucifer::draw_morning_star(c, r * 0.65, 1.0);
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
                let d = vec2(a.cos(), a.sin());
                draw_line(c.x + d.x * r * 0.2, c.y + d.y * r * 0.2, c.x + d.x * r * 0.45, c.y + d.y * r * 0.45, 2.0, ink);
            }
        }
        Badge::Notebook => {
            rrect(c.x - r * 0.4, c.y - r * 0.5, r * 0.8, r, r * 0.1, ink);
            draw_circle_lines(c.x, c.y, r * 0.22, 2.5, metal);
            icon_check(c, r * 0.18, metal);
        }
        Badge::Necklace => {
            for k in 0..7 {
                let a = std::f32::consts::PI * (0.15 + 0.7 * k as f32 / 6.0);
                draw_circle(c.x - a.cos() * r * 0.55, c.y + a.sin() * r * 0.3 - r * 0.1, r * 0.11, ink);
            }
        }
        Badge::Streak30 => {
            crate::daily_screen::icon_flame(c + vec2(0.0, -r * 0.05), r * 0.38, ink);
        }
        Badge::Flawless50 => {
            icon_check(c, r * 0.4, ink);
        }
    }
}

// -------------------------------------------------------------------------------------------------
// La cérémonie (§4.9)
// -------------------------------------------------------------------------------------------------

/// La carte de la cérémonie, et ses boutons « Essayer » et « ✓ ».
pub fn ceremony_rects() -> (Rect, Rect) {
    let card = ceremony_card();
    let a = Rect::new(card.x + 40.0, card.bottom() - 130.0, card.w * 0.6 - 50.0, 96.0);
    let b = Rect::new(a.right() + 20.0, a.y, card.right() - 40.0 - a.right() - 20.0, 96.0);
    (a, b)
}

/// La zone de l'objet de la cérémonie (la croche d'une musique s'y touche pour son aperçu).
pub fn ceremony_item_rect() -> Rect {
    let c = vec2(V_W * 0.5, ceremony_card().y + 330.0 - 90.0);
    Rect::new(c.x - 110.0, c.y - 110.0, 220.0, 220.0)
}

/// La musique d'une grille de l'univers `k` (retour du 6/12) : rien si « Ambiance » est éteint ;
/// sinon celle de l'univers si elle est gagnée (`Some(None)`), ou la musique de base (`Some(Some(..))`).
pub fn musique_en_partie(ctx: &Ctx, k: usize) -> Option<Option<regions::ambiance::Base>> {
    if ctx.save.ambient_level == 0 {
        return None;
    }
    let gagnee = ctx.save.owns(&format!("mus:{}:1", UNIVERSES[k.min(UNIVERSES.len() - 1)].id));
    Some((!gagnee).then(base_choisie))
}

/// La musique de base : `regions::ambiance::BASE_CHOISIE`. Sur l'ordinateur, `NOTOCA_BASE=piano|harpe|electrique`
/// en essaie une autre.
pub fn base_choisie() -> regions::ambiance::Base {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(b) = std::env::var("NOTOCA_BASE").ok().and_then(|s| regions::ambiance::Base::depuis_slug(&s)) {
        return b;
    }
    regions::ambiance::BASE_CHOISIE
}

/// L'univers d'une musique (`mus:<univers>:<voix>`), ou rien.
pub fn music_universe(id: &str) -> Option<usize> {
    match parse(id) {
        Some(Item::Music(k, _)) => Some(k),
        _ => None,
    }
}

fn ceremony_card() -> Rect {
    Rect::new(110.0, 380.0, V_W - 220.0, 520.0)
}

/// Dessine la cérémonie d'un déblocage, `age` secondes après son début (au plus 1,5 s ; un toucher
/// l'écourte), puis ses boutons.
pub fn draw_ceremony(ctx: &Ctx, u: &Universe, id: &str, age: f32, view: Rect) {
    let f = &ctx.fonts.main;
    let k = (age / 0.25).min(1.0);
    draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.05, 0.06, 0.1, 0.5 * k));
    let card = ceremony_card();
    rrect(card.x, card.y + 10.0, card.w, card.h, 36.0, Color::new(0.0, 0.0, 0.1, 0.25 * k));
    rrect(card.x, card.y, card.w, card.h, 36.0, alpha(u.panel, k));
    // L'étagère, et l'objet qui s'éclaire puis saute dessus.
    let shelf = card.y + 330.0;
    draw_rectangle(card.x + 60.0, shelf, card.w - 120.0, 12.0, alpha(shade(u.panel, 0.7), k));
    let lit = ((age - 0.3) / 0.6).clamp(0.0, 1.0);
    let jump = if age > 0.9 && age < 1.5 && !ctx.save.reduce_motion { ((age - 0.9) / 0.6 * std::f32::consts::PI).sin() * 40.0 } else { 0.0 };
    let c = vec2(V_W * 0.5, shelf - 90.0 - jump);
    if lit > 0.0 {
        draw_circle(c.x, c.y, 110.0 * lit, Color::new(1.0, 0.95, 0.7, 0.25 * lit));
    }
    draw_item(id, c, 160.0, age, lit);
    // Ce que c'est, en clair : « Nouvel univers · Flotte », « Nouveau personnage · Le Pré »…
    if lit > 0.3 {
        let uni = |u: usize| tr(ctx.lang, univers::name(u));
        let label = match parse(id) {
            Some(Item::Uni(k)) => format!("{} · {}", tr(ctx.lang, T::NewUniverse), uni(k)),
            Some(Item::Piece(k, _)) => format!("{} · {}", tr(ctx.lang, T::NewPiece), uni(k)),
            Some(Item::Season(k, _)) => format!("{} · {}", tr(ctx.lang, T::NewSeason), uni(k)),
            Some(Item::Fx(_)) => tr(ctx.lang, T::NewEffect).to_string(),
            Some(Item::Sparkles) => tr(ctx.lang, T::NewSparkles).to_string(),
            Some(Item::Frame(_)) => tr(ctx.lang, T::NewFrame).to_string(),
            Some(Item::Chrono(_)) => tr(ctx.lang, T::NewChronoReward).to_string(),
            Some(Item::Badge(_)) => tr(ctx.lang, T::NewBadge).to_string(),
            Some(Item::Sound(_)) => tr(ctx.lang, T::NewSound).to_string(),
            Some(Item::Music(k, _)) => format!("{} · {}", tr(ctx.lang, T::NewMusic), uni(k)),
            None => String::new(),
        };
        let a = ((lit - 0.3) / 0.4).clamp(0.0, 1.0);
        text_c(f, &label, V_W * 0.5, card.y + 66.0, fit_size(f, &label, 40.0, card.w - 60.0), alpha(u.ink, a * k));
    }
    if age > 0.9 {
        icon_star(c + vec2(-110.0, -50.0), 14.0, rgb(255, 196, 40));
        icon_star(c + vec2(105.0, -70.0), 10.0, rgb(255, 196, 40));
    }
    let (a, b) = ceremony_rects();
    // Une musique : un petit ▶ sur la croche dit qu'elle s'écoute (un carré pendant l'aperçu).
    if age > 1.5 && music_universe(id).is_some() {
        let p = c + vec2(62.0, 58.0);
        draw_circle(p.x, p.y, 26.0, u.accent);
        if crate::apercu::actif() {
            draw_rectangle(p.x - 9.0, p.y - 9.0, 18.0, 18.0, u.on_accent);
        } else {
            draw_triangle(vec2(p.x - 7.0, p.y - 11.0), vec2(p.x - 7.0, p.y + 11.0), vec2(p.x + 12.0, p.y), u.on_accent);
        }
    }
    if age > 1.5 {
        if tryable(id) {
            rrect(a.x, a.y, a.w, a.h, 28.0, u.accent);
            text_c(f, tr(ctx.lang, T::TryIt), a.center().x, a.center().y - 2.0, fit_size(f, tr(ctx.lang, T::TryIt), 36.0, a.w - 20.0), u.on_accent);
            rrect(b.x, b.y, b.w, b.h, 28.0, shade(u.panel, 0.92));
            icon_check(b.center(), 22.0, u.ink);
        } else {
            // Rien à essayer (un insigne, le Fantôme qui apparaît de lui-même) : seulement « ✓ ».
            rrect(a.x, a.y, a.w, a.h, 28.0, u.accent);
            icon_check(a.center(), 22.0, u.on_accent);
        }
    }
}

/// L'étagère des cadeaux (trois déblocages ou plus à la fois, après une mise à jour par exemple) : jusqu'à
/// huit vignettes qui s'allument l'une après l'autre, sans un mot, puis « ✓ » (verdict des musiques §5).
pub fn draw_shelf(ctx: &Ctx, u: &Universe, ids: &[String], age: f32, view: Rect) {
    let k = (age / 0.25).min(1.0);
    draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.05, 0.06, 0.1, 0.5 * k));
    let card = ceremony_card();
    rrect(card.x, card.y + 10.0, card.w, card.h, 36.0, Color::new(0.0, 0.0, 0.1, 0.25 * k));
    rrect(card.x, card.y, card.w, card.h, 36.0, alpha(u.panel, k));
    let cols = 4;
    let cell = (card.w - 60.0) / cols as f32;
    let rows = ids.len().div_ceil(cols);
    for r in 0..rows {
        let shelf = card.y + 150.0 + r as f32 * 140.0;
        draw_rectangle(card.x + 30.0, shelf + 52.0, card.w - 60.0, 10.0, alpha(shade(u.panel, 0.7), k));
    }
    for (j, id) in ids.iter().enumerate() {
        let lit = if ctx.save.reduce_motion { ((age - 0.3) / 0.3).clamp(0.0, 1.0) } else { ((age - 0.3 - j as f32 * 0.12) / 0.4).clamp(0.0, 1.0) };
        let row = j / cols;
        let n_row = (ids.len() - row * cols).min(cols);
        let x0 = V_W * 0.5 - n_row as f32 * cell * 0.5;
        let c = vec2(x0 + ((j % cols) as f32 + 0.5) * cell, card.y + 150.0 + row as f32 * 140.0);
        if lit > 0.0 {
            draw_circle(c.x, c.y, 54.0 * lit, Color::new(1.0, 0.95, 0.7, 0.22 * lit));
        }
        draw_item(id, c, 92.0, age, lit);
    }
    if age > 0.9 {
        icon_star(vec2(card.x + 50.0, card.y + 60.0), 14.0, rgb(255, 196, 40));
        icon_star(vec2(card.right() - 56.0, card.y + 76.0), 10.0, rgb(255, 196, 40));
    }
    if age > 1.5 {
        let a = shelf_rect();
        rrect(a.x, a.y, a.w, a.h, 28.0, u.accent);
        icon_check(a.center(), 22.0, u.on_accent);
    }
}

/// Le seul bouton de l'étagère, « ✓ », au milieu.
pub fn shelf_rect() -> Rect {
    let (a, _) = ceremony_rects();
    Rect::new(V_W * 0.5 - 130.0, a.y, 260.0, a.h)
}

/// Un déblocage qu'on peut essayer tout de suite depuis sa cérémonie (pas un insigne, ni le Fantôme).
fn tryable(id: &str) -> bool {
    !matches!(parse(id), Some(Item::Badge(_)) | Some(Item::Chrono(1)) | None)
}

/// Les étapes de la cérémonie : rien, sauter à la fin, ou fermer (en ayant équipé ou non).
pub enum CeremonyAction {
    None,
    Skip,
    Close { equip: bool },
}

/// `rects` : « Essayer » puis « ✓ ». Pour un déblocage qu'on ne peut pas essayer, le premier bouton est
/// aussi un « ✓ » (et `equip` n'y fait rien).
pub fn ceremony_input(inp: &Input, age: f32, rects: (Rect, Rect)) -> CeremonyAction {
    if age < 1.5 {
        return if inp.released && age > 0.2 { CeremonyAction::Skip } else { CeremonyAction::None };
    }
    if ui::clicked(inp, rects.0) {
        CeremonyAction::Close { equip: true }
    } else if ui::clicked(inp, rects.1) {
        CeremonyAction::Close { equip: false }
    } else {
        CeremonyAction::None
    }
}

// -------------------------------------------------------------------------------------------------
// Le Sentier (§4.3)
// -------------------------------------------------------------------------------------------------

/// La fine barre de l'accueil : la prochaine borne en silhouette, et « 14/20 ★ ». Rend vrai si on la touche.
pub fn sentier_bar(ctx: &Ctx, inp: &Input, u: &Universe, y: f32, t: f32) -> bool {
    let f = &ctx.fonts.main;
    let stars = ctx.save.sentier_stars();
    let r = Rect::new(150.0, y - 28.0, V_W - 300.0, 56.0);
    rrect(r.x, r.y, r.w, r.h, 28.0, alpha(u.panel, 0.85));
    // La prochaine borne qu'on n'a pas déjà (un ancien joueur garde l'Atelier avant ses 10 étoiles).
    let Some((next, id)) = progress::SENTIER.iter().copied().find(|&(s, id)| s > stars && !ctx.save.owns(id)) else {
        icon_star(vec2(r.center().x, r.center().y), 18.0, rgb(255, 196, 40));
        return ui::clicked(inp, r);
    };
    let prev = progress::SENTIER.iter().rev().map(|m| m.0).find(|&s| s <= stars).unwrap_or(0);
    let frac = (stars - prev) as f32 / (next - prev).max(1) as f32;
    let bar = Rect::new(r.x + 70.0, r.center().y - 6.0, r.w - 200.0, 12.0);
    rrect(bar.x, bar.y, bar.w, bar.h, 6.0, alpha(u.ink, 0.15));
    rrect(bar.x, bar.y, bar.w * frac, bar.h, 6.0, rgb(255, 196, 40));
    draw_item(id, vec2(r.x + 34.0, r.center().y), 44.0, t, 0.0);
    icon_star(vec2(r.right() - 30.0, r.center().y), 12.0, rgb(255, 196, 40));
    draw_text_right(f, &format!("{stars}/{next}"), r.right() - 48.0, r.center().y, 24.0, u.ink);
    ui::clicked(inp, r)
}

/// L'écran du Sentier : le chemin et ses bornes. Rend vrai pour revenir.
pub fn sentier(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &Universe) -> bool {
    univers::draw_background(u, view, t);
    let font = ctx.fonts.main.clone();
    let f = &font;
    if crate::back_button(ctx, inp, u) {
        return true;
    }
    text_c(f, tr(ctx.lang, T::Sentier), V_W * 0.5, 70.0, 52.0, u.ink);
    let stars = ctx.save.sentier_stars();
    icon_star(vec2(V_W * 0.5 - 40.0, 140.0), 18.0, rgb(255, 196, 40));
    draw_text_left(f, &stars.to_string(), V_W * 0.5 - 16.0, 140.0, 34.0, u.ink);
    // Le chemin serpente du bas vers le haut ; une borne par palier d'étoiles.
    // Le pas se resserre quand les bornes sont nombreuses (16 depuis la v1.3) : la plus haute reste sous le
    // compteur d'étoiles, et les pastilles rapetissent pour ne pas se toucher.
    let n = progress::SENTIER.len();
    let step = (950.0 / (n.max(2) - 1) as f32).min(82.0);
    let k_size = (step / 82.0).max(0.7);
    let pos = |k: usize| {
        let y = 1180.0 - k as f32 * step;
        let x = V_W * 0.5 + (k as f32 * 1.3).sin() * 170.0;
        vec2(x, y)
    };
    for k in 0..n - 1 {
        let (a, b) = (pos(k), pos(k + 1));
        let reached = stars >= progress::SENTIER[k + 1].0;
        draw_line(a.x, a.y, b.x, b.y, 10.0, alpha(u.ink, if reached { 0.45 } else { 0.15 }));
    }
    for (k, &(need, id)) in progress::SENTIER.iter().enumerate() {
        let c = pos(k);
        // Un ancien joueur garde l'Atelier qu'il avait avant de l'atteindre sur le Sentier.
        let got = stars >= need || ctx.save.owns(id);
        draw_circle(c.x, c.y, 40.0 * k_size, if got { u.panel } else { shade(u.panel, 0.8) });
        draw_item(id, c, 58.0 * k_size, t, if got { 1.0 } else { 0.0 });
        let side = if c.x > V_W * 0.5 { -1.0 } else { 1.0 };
        let label = format!("{need}");
        let tx = c.x + side * (30.0 + 40.0 * k_size);
        icon_star(vec2(tx, c.y), 11.0, if got { rgb(255, 196, 40) } else { alpha(u.ink, 0.3) });
        if side > 0.0 {
            draw_text_left(f, &label, tx + 18.0, c.y, 26.0, alpha(u.ink, if got { 0.9 } else { 0.5 }));
        } else {
            draw_text_right(f, &label, tx - 18.0, c.y, 26.0, alpha(u.ink, if got { 0.9 } else { 0.5 }));
        }
    }
    false
}

// -------------------------------------------------------------------------------------------------
// La Vitrine (§4.8)
// -------------------------------------------------------------------------------------------------

/// L'écran de la Vitrine : l'onglet ouvert et l'univers regardé.
pub struct Vitrine {
    pub tab: usize,
    pub page: usize,
    /// La page de l'Almanach (les fêtes, puis les cartes postales).
    pub alma: usize,
    /// Carte du Carnet retournée (sa phrase).
    pub card: Option<usize>,
    /// Almanach : la fête qu'on revoit, et depuis quand.
    pub replay: Option<(usize, f32)>,
    /// Almanach : la carte postale à ouvrir (lue par l'écran principal).
    pub start: Option<usize>,
}

/// La condition d'un objet verrouillé, en mots (au toucher) : rien ne s'achète, tout se gagne en jouant.
fn condition_text(ctx: &Ctx, id: &str) -> String {
    use crate::i18n::fill;
    if let Some(&(need, _)) = progress::SENTIER.iter().find(|(_, s)| *s == id) {
        return fill(tr(ctx.lang, T::HowSentier), &[&need.to_string()]);
    }
    if let Some(Item::Piece(_, v @ 1..=3)) | Some(Item::Season(_, v @ 1..=2)) | Some(Item::Music(_, v)) = parse(id) {
        let kind = if id.starts_with("piece") {
            format!("piece:{v}")
        } else if id.starts_with("mus") {
            format!("mus:{v}")
        } else {
            format!("saison:{v}")
        };
        if let Some(&(need, _)) = progress::PATINA.iter().find(|(_, k)| *k == kind) {
            return fill(tr(ctx.lang, T::HowPatina), &[&need.to_string()]);
        }
    }
    if let Some(&(tier, _)) = progress::CHRONO_REWARDS.iter().find(|(_, s)| *s == id) {
        return fill(tr(ctx.lang, T::HowChrono), &[&tier.to_string()]);
    }
    tr(ctx.lang, T::HowPlay).to_string()
}

/// La condition d'un objet verrouillé, en pictogramme et en chiffres : (étoiles, autre).
fn draw_condition(ctx: &Ctx, id: &str, c: Vec2, ink: Color) {
    let f = &ctx.fonts.main;
    let small = |txt: &str, x: f32| text_c(f, txt, x, c.y, 22.0, ink);
    // Le Sentier.
    if let Some(&(need, _)) = progress::SENTIER.iter().find(|(_, s)| *s == id) {
        icon_star(vec2(c.x - 22.0, c.y), 10.0, rgb(255, 196, 40));
        small(&format!("{}/{need}", ctx.save.sentier_stars().min(need)), c.x + 14.0);
        return;
    }
    // La patine.
    if let Some(Item::Piece(u, v @ 1..=3)) | Some(Item::Season(u, v @ 1..=2)) | Some(Item::Music(u, v)) = parse(id) {
        let kind = if id.starts_with("piece") {
            format!("piece:{v}")
        } else if id.starts_with("mus") {
            format!("mus:{v}")
        } else {
            format!("saison:{v}")
        };
        if let Some(&(need, _)) = progress::PATINA.iter().find(|(_, k)| *k == kind) {
            let won = ctx.save.patina.get(u).copied().unwrap_or(0);
            univers::draw_piece(&UNIVERSES[u], vec2(c.x - 26.0, c.y), 30.0, 1.0, 0.0);
            small(&format!("{}/{need}", won.min(need)), c.x + 14.0);
            return;
        }
    }
    // Le Chrono.
    if let Some(&(tier, _)) = progress::CHRONO_REWARDS.iter().find(|(_, s)| *s == id) {
        icon_clock(vec2(c.x - 26.0, c.y), 10.0, ink);
        small(&format!("{}/{tier}", ctx.save.chrono_best.min(tier)), c.x + 14.0);
        return;
    }
    icon_lock(vec2(c.x, c.y - 4.0), 26.0, ink, 5.0);
}

/// Les objets d'un univers, dans l'ordre du tiroir : variantes 1 à 3, prestiges, saisons.
fn universe_items(k: usize) -> Vec<String> {
    let id = progress::UNIVERSES[k];
    let mut v: Vec<String> = (1..=3).map(|n| format!("piece:{id}:{n}")).collect();
    match id {
        "pre" => {
            v.push("piece:pre:porcepic".into());
            v.push("piece:pre:aviateur".into());
        }
        "geo" => v.push("piece:geo:doree".into()),
        "flotte" => v.push("piece:flotte:intercepteur".into()),
        _ => v.push("piece:jardin:lanterne".into()),
    }
    v.extend((1..=2).map(|n| format!("saison:{id}:{n}")));
    v.push(format!("mus:{id}:1"));
    v
}

pub fn vitrine(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &Universe, v: &mut Vitrine) -> bool {
    univers::draw_background(u, view, t);
    let font = ctx.fonts.main.clone();
    let f = &font;
    if crate::back_button(ctx, inp, u) {
        return true;
    }
    // Ouvrir la Vitrine éteint le point des nouveautés.
    let count = ctx.save.owned.iter().filter(|o| presentable(o)).count() as u32;
    if ctx.save.vitrine_seen != count {
        ctx.save.vitrine_seen = count;
        ctx.save.store();
    }
    text_c(f, tr(ctx.lang, T::Vitrine), V_W * 0.5, 70.0, 52.0, u.ink);
    // Rien ne s'achète : tout se gagne en jouant.
    let free = tr(ctx.lang, T::VitrineFree);
    text_c(f, free, V_W * 0.5, 112.0, fit_size(f, free, 22.0, V_W - 220.0), alpha(u.ink, 0.6));
    // La petite clé dorée : elle n'existe qu'après le premier secret, et ouvre leur tiroir.
    if !ctx.save.secrets.is_empty() {
        let c = vec2(V_W - 66.0, 70.0);
        let sel = v.tab == TAB_SECRETS;
        ui::round_button(inp, c, 32.0, if sel { u.accent } else { u.panel }, |p| icon_key(p, 34.0, rgb(214, 160, 30)));
        if ui::round_button_clicked(inp, c, 32.0) {
            ctx.audio.play(Sfx::Click);
            v.tab = TAB_SECRETS;
            v.replay = None;
        }
    }
    // Les onglets.
    let tabs = [T::Universes, T::TabEffects, T::TabBadges, T::TabNotebook, T::TabNecklaces, T::TabAlmanac];
    let tw = (V_W - 48.0) / tabs.len() as f32;
    for (k, &tk) in tabs.iter().enumerate() {
        let r = Rect::new(24.0 + k as f32 * tw, 130.0, tw - 8.0, 64.0);
        let sel = v.tab == k;
        rrect(r.x, r.y, r.w, r.h, 20.0, if sel { u.accent } else { alpha(u.panel, 0.9) });
        let label = tr(ctx.lang, tk);
        text_c(f, label, r.center().x, r.center().y - 2.0, fit_size(f, label, 24.0, r.w - 10.0), if sel { u.on_accent } else { u.ink });
        if ui::clicked(inp, r) {
            ctx.audio.play(Sfx::Click);
            v.tab = k;
            v.card = None;
            v.replay = None;
        }
    }
    match v.tab {
        0 => tab_universes(ctx, inp, t, u, v),
        1 => tab_effects(ctx, inp, t, u),
        2 => tab_badges(ctx, u),
        3 => tab_notebook(ctx, inp, u, v),
        4 => tab_necklaces(ctx, u),
        TAB_SECRETS => tab_secrets(ctx, t, u),
        _ => tab_almanac(ctx, inp, t, u, v),
    }
    false
}

/// L'onglet caché des secrets (ouvert par la clé dorée).
const TAB_SECRETS: usize = 6;

/// Le tiroir des secrets : seulement ceux qu'on a trouvés, chacun avec son jour. Ni total, ni case vide, ni
/// silhouette (`docs/idees/modes_secrets/verdict.md` §4.5).
fn tab_secrets(ctx: &Ctx, t: f32, u: &Universe) {
    let f = &ctx.fonts.main;
    let cell = vec2((V_W - 48.0 - 2.0 * 16.0) / 3.0, 196.0);
    for (k, found) in ctx.save.secrets.iter().enumerate() {
        let r = Rect::new(24.0 + (k % 3) as f32 * (cell.x + 16.0), 216.0 + (k / 3) as f32 * (cell.y + 14.0), cell.x, cell.y);
        rrect(r.x, r.y, r.w, r.h, 26.0, alpha(u.panel, 0.92));
        let c = vec2(r.center().x, r.y + 82.0);
        match found.id.as_str() {
            "secret:logo" => {
                // La petite grille du logo, résolue.
                let s = 26.0;
                let x0 = c.x - 2.0 * s;
                let y0 = c.y - 2.0 * s;
                for i in 0..16 {
                    let reg = crate::LOGO_REGIONS[i / 4][i % 4];
                    draw_rectangle(x0 + (i % 4) as f32 * s, y0 + (i / 4) as f32 * s, s, s, u.regions[reg]);
                }
                draw_rectangle_lines(x0 - 2.0, y0 - 2.0, 4.0 * s + 4.0, 4.0 * s + 4.0, 4.0, u.border);
                for (row, &col) in crate::LOGO_SOLUTION.iter().enumerate() {
                    univers::draw_piece(u, vec2(x0 + col as f32 * s + s * 0.5, y0 + row as f32 * s + s * 0.5), s, 1.0, t + row as f32);
                }
            }
            _ => icon_key(c, 70.0, rgb(214, 160, 30)),
        }
        let (y, m, d) = daily::ymd(found.day);
        let label = format!("{d:02}/{m:02}/{:02}", y % 100);
        text_c(f, &label, r.center().x, r.bottom() - 28.0, 30.0, u.ink);
    }
}

/// Les fêtes de l'Almanach, dans l'ordre de l'année du jeu (il est né le 30/11), puis celles qui reviennent
/// souvent. Le numéro brodé suit les défis ronds.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Alma {
    Nadal,
    Inocentada,
    Raisins,
    Feve,
    Brigid,
    Chandeleur,
    Carnaval,
    Coeur,
    Pi,
    Padraig,
    Fallas,
    Paques,
    Cachirulos,
    Poisson,
    SantJoan,
    Eclipse,
    Etoiles,
    Mocadora,
    Samhain,
    Hibernation,
    Anniversaire,
    TocaMadera,
    Lune,
    Noctambules,
    Numero,
}

const ALMANAC: [Alma; 25] = [
    Alma::Nadal,
    Alma::Inocentada,
    Alma::Raisins,
    Alma::Feve,
    Alma::Brigid,
    Alma::Chandeleur,
    Alma::Carnaval,
    Alma::Coeur,
    Alma::Pi,
    Alma::Padraig,
    Alma::Fallas,
    Alma::Paques,
    Alma::Cachirulos,
    Alma::Poisson,
    Alma::SantJoan,
    Alma::Eclipse,
    Alma::Etoiles,
    Alma::Mocadora,
    Alma::Samhain,
    Alma::Hibernation,
    Alma::Anniversaire,
    Alma::TocaMadera,
    Alma::Lune,
    Alma::Noctambules,
    Alma::Numero,
];

/// Neuf fêtes par page ; la dernière page est celle des cartes postales.
const ALMANAC_PER_PAGE: usize = 9;
pub const ALMANAC_POSTCARDS: usize = ALMANAC.len().div_ceil(ALMANAC_PER_PAGE);

impl Alma {
    /// L'événement du calendrier qui fait la fête (le numéro brodé se cherche à part).
    fn event(self) -> Option<regions::calendrier::Evenement> {
        use regions::calendrier::Evenement as E;
        Some(match self {
            Alma::Nadal => E::Nadal,
            Alma::Inocentada => E::Inocentada,
            Alma::Raisins => E::DouzeRaisins,
            Alma::Feve => E::FeveEtBefana,
            Alma::Brigid => E::Brigid,
            Alma::Chandeleur => E::Chandeleur,
            Alma::Carnaval => E::Carnaval,
            Alma::Coeur => E::Coeur,
            Alma::Pi => E::JourDePi,
            Alma::Padraig => E::PadraigHarpe,
            Alma::Fallas => E::FallasCrema,
            Alma::Paques => E::Paques,
            Alma::Cachirulos => E::Cachirulos,
            Alma::Poisson => E::PoissonDavril,
            Alma::SantJoan => E::SantJoan,
            Alma::Eclipse => E::Eclipse,
            Alma::Etoiles => E::EtoilesFilantes,
            Alma::Mocadora => E::Mocadora,
            Alma::Samhain => E::Samhain,
            Alma::Hibernation => E::Hibernation,
            Alma::Anniversaire => E::Anniversaire,
            Alma::TocaMadera => E::TocaMadera,
            Alma::Lune => E::PleineLune,
            Alma::Noctambules => E::HerissonsNoctambules,
            Alma::Numero => return None,
        })
    }

    /// La fête a lieu parmi ces événements. Les hérissons noctambules ne sortent pas l'hiver : ils hibernent
    /// (comme sur l'accueil et en partie).
    fn happens(self, ev: &[regions::calendrier::Evenement]) -> bool {
        use regions::calendrier::Evenement as E;
        match self.event() {
            Some(E::HerissonsNoctambules) => ev.contains(&E::HerissonsNoctambules) && !ev.contains(&E::Hibernation),
            Some(e) => ev.contains(&e),
            None => false,
        }
    }

    /// La durée de son animation quand on la revoit : 1,5 s pour celles qui se jouent une fois.
    fn replay_secs(self) -> f32 {
        match self {
            Alma::Nadal | Alma::Inocentada | Alma::Poisson | Alma::Coeur | Alma::Pi | Alma::TocaMadera => 1.45,
            _ => 2.0,
        }
    }
}

/// Les jours où chaque fête a lieu, sondés à 23:59 (la minute où les fêtes du soir ont toutes lieu) : un
/// masque par jour, un bit par fête, d'un an avant le premier défi (ou aujourd'hui) à 800 jours après
/// aujourd'hui (l'éclipse du 31/12/2028). Calculé une fois par jour : `(premier jour, masques)`.
fn almanac_occ(today: u32) -> (u32, std::rc::Rc<Vec<u32>>) {
    thread_local! {
        static CACHE: std::cell::RefCell<(u32, u32, std::rc::Rc<Vec<u32>>)> = std::cell::RefCell::new((0, 0, std::rc::Rc::new(Vec::new())));
    }
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.0 != today || c.2.is_empty() {
            let lo = daily::DAY0.min(today).saturating_sub(370);
            let probe = regions::calendrier::DOUZE_RAISINS_MINUTE;
            let days = (lo..=today.saturating_add(800))
                .map(|d| {
                    let ev = regions::calendrier::evenements(d, probe);
                    ALMANAC.iter().enumerate().fold(0u32, |m, (k, a)| if a.happens(&ev) { m | 1 << k } else { m })
                })
                .collect();
            *c = (today, lo, std::rc::Rc::new(days));
        }
        (c.1, c.2.clone())
    })
}

/// Pour chaque fête de l'Almanach : est-elle déjà passée (depuis le premier défi, jusqu'à maintenant), et son
/// jour de référence (la dernière fois si elle est passée, sinon la prochaine). Le jour de référence est le
/// premier jour de sa fenêtre (Nadal le 24/12, l'hibernation le 1/11), sauf Pâques (le dimanche) et la pleine
/// lune (le jour même, au milieu de ses trois jours). `now` : les événements de cet instant (une fête du soir
/// n'est passée qu'une fois commencée).
fn almanac_dates(today: u32, now: &[regions::calendrier::Evenement]) -> Vec<(bool, Option<u32>)> {
    let (lo, days) = almanac_occ(today);
    let hi = lo + days.len() as u32;
    ALMANAC
        .iter()
        .enumerate()
        .map(|(k, a)| {
            if a.event().is_none() {
                return (false, None);
            }
            let occ = |d: u32| d >= lo && d < hi && days[(d - lo) as usize] & (1 << k) != 0;
            let last = if a.happens(now) { Some(today) } else { (daily::DAY0..today).rev().find(|&d| occ(d)) };
            let past = last.is_some();
            let Some(mut d) = last.or_else(|| (today..hi).find(|&d| occ(d))) else { return (false, None) };
            // Le début de la fenêtre.
            let mut steps = 0;
            while d > lo && occ(d - 1) && steps < 366 {
                d -= 1;
                steps += 1;
            }
            if matches!(a, Alma::Paques | Alma::Lune) {
                d += 1;
            }
            (past, Some(d))
        })
        .collect()
}

/// L'Almanach (`docs/idees/oeufs_de_paques.md`) : les fêtes de l'année, sans un mot, neuf par page, puis les
/// cartes postales. Celles déjà passées depuis le premier défi sont en couleur et se revoient d'un toucher ;
/// celles à venir, en silhouette, avec leur date. Les secrets n'y sont jamais listés.
fn tab_almanac(ctx: &mut Ctx, inp: &Input, t: f32, u: &Universe, v: &mut Vitrine) {
    let font = ctx.fonts.main.clone();
    let f = &font;
    let today = crate::platform::today();
    let (ty, _, _) = daily::ymd(today);
    let pages = ALMANAC_POSTCARDS + 1;
    v.alma = v.alma.min(pages - 1);
    // Les flèches et les points des pages, en bas.
    let nav_y = 216.0 + 3.0 * (196.0 + 14.0) + 40.0;
    for (dir, c) in [(-1i32, vec2(80.0, nav_y)), (1, vec2(V_W - 80.0, nav_y))] {
        let target = v.alma as i32 + dir;
        if target < 0 || target >= pages as i32 {
            continue;
        }
        ui::round_button(inp, c, 34.0, u.panel, |p| icon_arrow(p, 15.0, u.ink, dir < 0));
        if ui::round_button_clicked(inp, c, 34.0) {
            ctx.audio.play(Sfx::Click);
            v.alma = target as usize;
            v.replay = None;
        }
    }
    for p in 0..pages {
        let c = vec2(V_W * 0.5 + (p as f32 - (pages - 1) as f32 * 0.5) * 34.0, nav_y);
        if p == ALMANAC_POSTCARDS {
            // La page des cartes postales : un petit carré.
            let s = if p == v.alma { 11.0 } else { 8.0 };
            draw_rectangle(c.x - s, c.y - s, 2.0 * s, 2.0 * s, if p == v.alma { u.accent } else { alpha(u.ink, 0.3) });
        } else {
            draw_circle(c.x, c.y, if p == v.alma { 10.0 } else { 7.0 }, if p == v.alma { u.accent } else { alpha(u.ink, 0.3) });
        }
        if ui::clicked(inp, Rect::new(c.x - 17.0, c.y - 24.0, 34.0, 48.0)) && p != v.alma {
            ctx.audio.play(Sfx::Click);
            v.alma = p;
            v.replay = None;
        }
    }
    if v.alma == ALMANAC_POSTCARDS {
        almanac_postcards(ctx, inp, u, v, today, ty);
        return;
    }
    let (now_day, sec, _) = crate::live_now(ctx);
    let now = if now_day == today { regions::calendrier::evenements(today, (sec / 60).min(1439) as u16) } else { Vec::new() };
    let dates = almanac_dates(today, &now);
    // Le défi rond : le dernier déjà passé (en couleur), sinon le prochain (en silhouette).
    let n_today = if today >= daily::DAY0 { daily::number(today) } else { 0 };
    let rounds = regions::calendrier::NUMEROS_BRODES;
    let round = rounds.iter().rev().copied().find(|&n| n <= n_today).or(rounds.iter().copied().find(|&n| n > n_today)).unwrap_or(100);
    let round_day = daily::DAY0 + round - 1;
    let cell = vec2((V_W - 48.0 - 2.0 * 16.0) / 3.0, 196.0);
    let first = v.alma * ALMANAC_PER_PAGE;
    for k in first..(first + ALMANAC_PER_PAGE).min(ALMANAC.len()) {
        let j = k - first;
        let a = ALMANAC[k];
        let r = Rect::new(24.0 + (j % 3) as f32 * (cell.x + 16.0), 216.0 + (j / 3) as f32 * (cell.y + 14.0), cell.x, cell.y);
        let (past, when) = if a == Alma::Numero { (round_day <= today, Some(round_day)) } else { dates[k] };
        rrect(r.x, r.y, r.w, r.h, 26.0, alpha(u.panel, 0.92));
        let c = vec2(r.center().x, r.y + 82.0);
        // Revoir : l'animation dure 2 s, puis la case revient à sa pose de repos.
        // En Animations réduites, une image fixe.
        let replay = match v.replay {
            Some((i, t0)) if i == k && t - t0 < a.replay_secs() && !ctx.save.reduce_motion => Some(t - t0),
            _ => None,
        };
        draw_almanac_fete(ctx, f, a, c, r, replay, round, t, u);
        // À venir : en silhouette (voilé).
        if !past {
            rrect(r.x, r.y, r.w, r.h, 26.0, alpha(u.panel, 0.72));
        }
        // La date : la dernière fois, sinon la prochaine (avec l'année si elle est loin) ; les noctambules
        // reviennent chaque nuit, à 22:00.
        let label = match (a, when) {
            (Alma::Numero, _) => format!("#{round}"),
            (Alma::Noctambules, _) => "22:00".to_string(),
            (_, Some(d)) => {
                let (dy, m, dd) = daily::ymd(d);
                if !past && dy > ty + 1 { format!("{dd:02}/{m:02}/{:02}", dy % 100) } else { format!("{dd:02}/{m:02}") }
            }
            (_, None) => String::new(),
        };
        text_c(f, &label, r.center().x, r.bottom() - 28.0, fit_size(f, &label, 30.0, r.w - 12.0), if past { u.ink } else { alpha(u.ink, 0.45) });
        if past && ui::clicked(inp, r) {
            ctx.audio.play(Sfx::Click);
            v.replay = Some((k, t));
        }
    }
}

/// Une fête de l'Almanach dans sa case : au repos, une image fixe ; revue (`replay` : depuis quand),
/// l'animation de la fête pendant 2 s.
#[allow(clippy::too_many_arguments)]
fn draw_almanac_fete(ctx: &Ctx, f: &Font, a: Alma, c: Vec2, r: Rect, replay: Option<f32>, round: u32, t: f32, u: &Universe) {
    use crate::fetes;
    use crate::fetes_lot2 as f2;
    // Au repos : figé (comme en Animations réduites) ; revu : animé, sauf si les animations sont réduites.
    let calm = replay.is_none() || ctx.save.reduce_motion;
    let age = replay.unwrap_or(0.25);
    let one_shot = |x: f32| if replay.is_some() { x } else { 0.0 };
    match a {
        Alma::Nadal => fetes::draw_bells(c, 96.0, age.min(fetes::BELLS_SECS - 0.01)),
        // Le bonhomme et le poisson de papier se décollent, sans tomber hors de la case.
        Alma::Inocentada => fetes::draw_paper_figure(c, 70.0, one_shot(age).min(fetes::PAPER_PEEL_AT + 0.3), fetes::Paper::Man),
        Alma::Raisins => {
            // Les douze raisins, en petit : un cadran et ses grains.
            draw_circle(c.x, c.y, 38.0, rgb(250, 246, 232));
            draw_circle_lines(c.x, c.y, 38.0, 4.0, u.ink);
            draw_line(c.x, c.y, c.x, c.y - 28.0, 4.0, u.ink);
            let eaten = if age > 0.3 { ((age - 0.3) * 8.0) as usize } else { 0 };
            for g in 0..12 {
                if g < eaten {
                    continue;
                }
                let a = g as f32 / 12.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                draw_circle(c.x + a.cos() * 52.0, c.y + a.sin() * 52.0, 7.0, rgb(120, 170, 70));
            }
        }
        Alma::Feve => {
            fetes::draw_crown(c - vec2(0.0, 24.0), 70.0);
            fetes::draw_feve(c + vec2(0.0, 30.0), 40.0);
        }
        Alma::Brigid => f2::draw_brigid_cross(c, 108.0, t, calm),
        Alma::Chandeleur => f2::draw_crepe(c, 118.0, t, calm),
        Alma::Carnaval => f2::draw_venetian_mask(c, 116.0, -0.08, rgb(118, 56, 114), t, calm),
        Alma::Coeur => f2::draw_paper_heart(c - vec2(48.0, 0.0), c + vec2(48.0, 0.0), 46.0, one_shot(age).max(if replay.is_some() { 0.0 } else { f2::HEART_SECS * 0.6 }), calm),
        Alma::Pi => f2::draw_pi_circle(c, 48.0, if replay.is_some() { age } else { f2::PI_CIRCLE_SECS }, calm),
        Alma::Padraig => {
            f2::draw_shamrock(c - vec2(32.0, 0.0), 54.0, -0.2);
            f2::draw_harp(c + vec2(26.0, 0.0), 84.0, t, calm);
        }
        Alma::Fallas => f2::draw_falla(c + vec2(0.0, 48.0), 108.0, 1.0, replay, t, calm),
        Alma::Paques => f2::draw_easter_egg(c, 92.0, if replay.is_some() { (age / 0.6).clamp(0.0, 1.0) } else { 0.0 }, 0, t, calm),
        Alma::Cachirulos => f2::draw_cachirulo(c - vec2(0.0, 14.0), 92.0, -0.12, rgb(66, 142, 216), rgb(248, 204, 72), t, calm),
        Alma::Poisson => fetes::draw_paper_figure(c, 80.0, one_shot(age).min(fetes::PAPER_PEEL_AT + 0.3), fetes::Paper::Fish),
        Alma::SantJoan => f2::draw_sant_joan_fire(c, 110.0, t, calm),
        Alma::Eclipse => f2::draw_eclipse(c, 36.0, t, calm),
        Alma::Etoiles => f2::draw_shooting_stars(Rect::new(r.x, r.y, r.w, 160.0 / 0.16), t, calm),
        Alma::Mocadora => f2::draw_mocadora(c, 118.0, t, calm),
        Alma::Samhain => f2::draw_samhain_turnip(c, 112.0, t, calm),
        Alma::Hibernation => f2::draw_hibernation(c, 104.0, replay, false, t, calm),
        Alma::Anniversaire => f2::draw_birthday_candle(c + vec2(0.0, 44.0), 96.0, t, calm),
        Alma::TocaMadera => {
            // Une pièce de l'univers, qui touche du bois (du fer en italien).
            univers::draw_piece(u, c, 96.0, 1.0, if calm { 0.0 } else { t });
            f2::draw_touch_wood(c, 96.0, if replay.is_some() { age } else { f2::TOUCH_WOOD_SECS }, ctx.lang == crate::i18n::Lang::It, calm);
        }
        Alma::Lune => f2::draw_moon_disc(c, 42.0, t, calm),
        Alma::Noctambules => f2::draw_night_hedgehog(c, 106.0, t, calm),
        Alma::Numero => fetes::draw_embroidered_number(f, c, round, 38.0, rgb(248, 220, 126)),
    }
}

/// La page des cartes postales : chacune s'ouvre à sa date (une fête, une pleine lune, un défi rond), puis
/// reste pour toujours ; avant, sa silhouette et sa date. Faite : la forme en or.
fn almanac_postcards(ctx: &mut Ctx, inp: &Input, u: &Universe, v: &mut Vitrine, today: u32, ty: i32) {
    let font = ctx.fonts.main.clone();
    let f = &font;
    let top = 236.0;
    let pw = (V_W - 48.0 - 4.0 * 12.0) / 5.0;
    for (k, card) in ctx.postcards.iter().enumerate() {
        let r = Rect::new(24.0 + (k % 5) as f32 * (pw + 12.0), top + (k / 5) as f32 * (pw + 40.0), pw, pw + 28.0);
        let opens = regions::cartes::opens_on(&card.forme);
        let done = ctx.save.postcards_done.contains(&card.forme);
        // Une carte faite reste ouverte (même si l'horloge recule).
        let open = today >= opens || done;
        rrect(r.x, r.y, r.w, r.h, 18.0, alpha(u.panel, 0.92));
        // La forme, en petit : une case de la grille par carré.
        let n = card.level.p.n as usize;
        let shape = regions::cartes::shape_cells(card);
        let s = (pw - 24.0) / n as f32;
        let col = if done { rgb(255, 196, 40) } else if open { u.accent } else { alpha(u.ink, 0.2) };
        for i in regions::puzzle::cells(shape) {
            draw_rectangle(r.x + 12.0 + (i % n) as f32 * s, r.y + 10.0 + (i / n) as f32 * s, s - 0.6, s - 0.6, col);
        }
        if done {
            icon_check(vec2(r.right() - 18.0, r.y + 18.0), 10.0, rgb(46, 160, 90));
        }
        if !open {
            // La date d'ouverture, avec l'année si ce n'est pas celle-ci ni la suivante.
            let (oy, m, d) = daily::ymd(opens);
            let label = if oy > ty + 1 { format!("{d:02}/{m:02}/{:02}", oy % 100) } else { format!("{d:02}/{m:02}") };
            text_c(f, &label, r.center().x, r.bottom() - 14.0, fit_size(f, &label, 20.0, r.w - 8.0), alpha(u.ink, 0.5));
        } else if ui::clicked(inp, r) {
            ctx.audio.play(Sfx::Click);
            v.start = Some(k);
        }
    }
}

fn tab_universes(ctx: &mut Ctx, inp: &Input, t: f32, u: &Universe, v: &mut Vitrine) {
    let font = ctx.fonts.main.clone();
    let f = &font;
    let n = UNIVERSES.len();
    v.page = v.page.min(n - 1);
    let k = v.page;
    let uid = format!("uni:{}", progress::UNIVERSES[k]);
    let open = ctx.save.owns(&uid);
    let un = crate::current_look_of(ctx, k);
    // L'univers, en grand : un diorama vivant 4×4 (on le touche pour le choisir).
    let d = Rect::new(V_W * 0.5 - 170.0, 230.0, 340.0, 340.0);
    rrect(d.x - 14.0, d.y - 14.0, d.w + 28.0, d.h + 28.0, 30.0, un.bg_bottom);
    let s = d.w / 4.0;
    let reg = [0usize, 0, 1, 1, 2, 0, 3, 1, 2, 2, 3, 3, 4, 2, 4, 3];
    for i in 0..16 {
        draw_rectangle(d.x + (i % 4) as f32 * s, d.y + (i / 4) as f32 * s, s + 0.5, s + 0.5, un.regions[un.order[reg[i]] as usize]);
    }
    draw_rectangle_lines(d.x, d.y, d.w, d.h, 6.0, un.border);
    for (j, &cell) in [1usize, 7, 8, 14].iter().enumerate() {
        univers::draw_piece(&un, vec2(d.x + (cell % 4) as f32 * s + s * 0.5, d.y + (cell / 4) as f32 * s + s * 0.5), s, 1.0, t + j as f32 * 1.7);
    }
    let sel = ctx.universe == k;
    if sel {
        draw_rectangle_lines(d.x - 20.0, d.y - 20.0, d.w + 40.0, d.h + 40.0, 6.0, u.accent);
    }
    if !open {
        // Verrouillé : en silhouette, et ses deux clés avec leur progression.
        rrect(d.x - 14.0, d.y - 14.0, d.w + 28.0, d.h + 28.0, 30.0, Color::new(0.05, 0.05, 0.1, 0.78));
        icon_lock(d.center(), 40.0, WHITE, 8.0);
        let st = stats(ctx);
        let keys: Vec<(String, f32)> = match progress::UNIVERSES[k] {
            "geo" => vec![(format!("★ {}/10", st.sentier.min(10)), st.sentier as f32 / 10.0)],
            "flotte" => vec![(format!("★ {}/20", st.sentier.min(20)), st.sentier as f32 / 20.0), ("⏭".to_string(), if st.trial { 1.0 } else { 0.0 })],
            "jardin" => vec![(format!("★ {}/60", st.sentier.min(60)), st.sentier as f32 / 60.0), (format!("{}/10", st.golds.min(10)), st.golds as f32 / 10.0)],
            _ => vec![],
        };
        for (j, (label, frac)) in keys.iter().enumerate() {
            let y = d.bottom() + 50.0 + j as f32 * 56.0;
            let bar = Rect::new(V_W * 0.5 - 40.0, y - 8.0, 200.0, 16.0);
            rrect(bar.x, bar.y, bar.w, bar.h, 8.0, alpha(u.ink, 0.15));
            rrect(bar.x, bar.y, bar.w * frac.clamp(0.0, 1.0), bar.h, 8.0, u.accent);
            if label.starts_with('★') {
                icon_star(vec2(V_W * 0.5 - 200.0, y), 14.0, rgb(255, 196, 40));
                draw_text_left(f, label.trim_start_matches("★ "), V_W * 0.5 - 180.0, y, 26.0, u.ink);
            } else if label == "⏭" {
                icon_leap(vec2(V_W * 0.5 - 180.0, y), 14.0, u.ink);
            } else {
                icon_medal(vec2(V_W * 0.5 - 196.0, y + 4.0), 12.0, 3);
                draw_text_left(f, label, V_W * 0.5 - 170.0, y, 26.0, u.ink);
            }
        }
        // Ce qui est déjà gagné pour cet univers attend, sous cadenas, qu'il s'ouvre.
        let waiting: Vec<String> = universe_items(k).into_iter().filter(|id| ctx.save.owns(id)).collect();
        let cell = 120.0;
        let x0 = V_W * 0.5 - waiting.len() as f32 * cell * 0.5;
        for (j, id) in waiting.iter().enumerate() {
            let c = vec2(x0 + (j as f32 + 0.5) * cell, d.bottom() + 260.0);
            rrect(c.x - cell * 0.42, c.y - cell * 0.42, cell * 0.84, cell * 0.84, 20.0, alpha(u.panel, 0.9));
            draw_item(id, c, cell * 0.7, t, 0.55);
            icon_lock(c + vec2(cell * 0.3, cell * 0.3), 14.0, u.ink, 4.0);
        }
    } else if !sel && ui::clicked(inp, d) {
        ctx.audio.play(Sfx::Unlock);
        equip(ctx, &uid);
    }
    let name = tr(ctx.lang, univers::name(k));
    text_c(f, name, V_W * 0.5, d.bottom() + if open { 46.0 } else { 160.0 }, 40.0, u.ink);
    // Les flèches d'un univers à l'autre.
    for (dir, c) in [(-1i32, vec2(60.0, d.center().y)), (1, vec2(V_W - 60.0, d.center().y))] {
        let target = k as i32 + dir;
        if target < 0 || target >= n as i32 {
            continue;
        }
        ui::round_button(inp, c, 34.0, u.panel, |p| icon_arrow(p, 15.0, u.ink, dir < 0));
        if ui::round_button_clicked(inp, c, 34.0) {
            ctx.audio.play(Sfx::Click);
            v.page = target as usize;
        }
    }
    if !open {
        return;
    }
    // Le tiroir : variantes, prestiges, saisons, et la patine.
    let items = universe_items(k);
    let cols = 4;
    let cell = 130.0;
    let x0 = V_W * 0.5 - cols as f32 * cell * 0.5;
    let y0 = d.bottom() + 90.0;
    for (j, id) in items.iter().enumerate() {
        let c = vec2(x0 + (j % cols) as f32 * cell + cell * 0.5, y0 + (j / cols) as f32 * (cell + 40.0) + cell * 0.5);
        let r = Rect::new(c.x - cell * 0.45, c.y - cell * 0.45, cell * 0.9, cell * 0.9);
        let owned = ctx.save.owns(id);
        let on = equipped(ctx, id);
        rrect(r.x, r.y, r.w, r.h, 22.0, if on { mix(u.panel, u.accent, 0.3) } else { alpha(u.panel, 0.9) });
        draw_item(id, c, cell * 0.8, t, if owned { 1.0 } else { 0.0 });
        if on {
            draw_rectangle_lines(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, 4.0, u.accent);
        }
        if !owned {
            draw_condition(ctx, id, vec2(c.x, r.bottom() + 20.0), alpha(u.ink, 0.7));
            if ui::clicked(inp, r) {
                ctx.toast = Some((condition_text(ctx, id), 0.0));
            }
        } else if ui::clicked(inp, r) {
            ctx.audio.play(Sfx::Click);
            equip(ctx, id);
            // Une musique qu'on allume s'entend tout de suite : son aperçu (éteinte, il s'arrête).
            if let Some(k) = music_universe(id) {
                if ctx.save.ambient_level > 0 {
                    crate::apercu::arreter(&ctx.audio);
                    crate::apercu::lancer(k);
                } else {
                    crate::apercu::arreter(&ctx.audio);
                }
            }
        }
    }
    // La patine : « 🦔 47 · 03/2027 ».
    let won = ctx.save.patina.get(k).copied().unwrap_or(0);
    let since = ctx.save.patina_since.get(k).copied().unwrap_or(0);
    let py = y0 + 2.0 * (cell + 40.0) + 30.0;
    univers::draw_piece(&UNIVERSES[k], vec2(V_W * 0.5 - 120.0, py), 50.0, 1.0, t);
    let mut line = won.to_string();
    if since > 0 {
        let (y, m, _) = daily::ymd(since);
        line.push_str(&format!(" · {m:02}/{y}"));
    }
    draw_text_left(f, &line, V_W * 0.5 - 80.0, py, 32.0, u.ink);
}

fn tab_effects(ctx: &mut Ctx, inp: &Input, t: f32, u: &Universe) {
    let mut ids: Vec<&str> = Victory::ALL.iter().skip(1).map(|v| v.id()).collect();
    ids.push("fx:etincelles");
    ids.extend(Frame::ALL.iter().skip(1).map(|f| f.id()));
    ids.extend(["chrono:sablier", "chrono:fantome", "chrono:comete", "chrono:dore"]);
    ids.extend(SOUNDS.iter().map(|(s, _)| *s));
    let cols = 4;
    let cell = 150.0;
    let x0 = V_W * 0.5 - cols as f32 * cell * 0.5;
    for (j, id) in ids.iter().enumerate() {
        let c = vec2(x0 + (j % cols) as f32 * cell + cell * 0.5, 280.0 + (j / cols) as f32 * (cell + 40.0));
        let r = Rect::new(c.x - cell * 0.44, c.y - cell * 0.44, cell * 0.88, cell * 0.88);
        let owned = ctx.save.owns(id);
        let on = equipped(ctx, id) || (*id == "chrono:fantome" && owned && !ctx.save.hide_ghost);
        rrect(r.x, r.y, r.w, r.h, 22.0, if on { mix(u.panel, u.accent, 0.3) } else { alpha(u.panel, 0.9) });
        draw_item(id, c, cell * 0.72, t, if owned { 1.0 } else { 0.0 });
        if on {
            draw_rectangle_lines(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, 4.0, u.accent);
        }
        if !owned {
            draw_condition(ctx, id, vec2(c.x, r.bottom() + 20.0), alpha(u.ink, 0.7));
            if ui::clicked(inp, r) {
                ctx.toast = Some((condition_text(ctx, id), 0.0));
            }
        } else if ui::clicked(inp, r) {
            ctx.audio.play(Sfx::Click);
            if *id == "chrono:fantome" {
                ctx.save.hide_ghost = !ctx.save.hide_ghost;
                ctx.save.store();
            } else {
                equip(ctx, id);
            }
        }
    }
}

fn tab_badges(ctx: &mut Ctx, u: &Universe) {
    let f = &ctx.fonts.main;
    let st = stats(ctx);
    for (j, b) in Badge::ALL.iter().enumerate() {
        let c = vec2(150.0 + (j % 3) as f32 * 210.0, 300.0 + (j / 3) as f32 * 215.0);
        let (level, v, need) = b.level(&st);
        draw_badge(*b, c, 62.0, level);
        if level == 0 {
            draw_circle(c.x, c.y, 64.0, Color::new(0.05, 0.05, 0.1, 0.55));
        }
        text_c(f, &format!("{v}/{need}"), c.x, c.y + 95.0, 26.0, alpha(u.ink, if level > 0 { 0.9 } else { 0.55 }));
    }
}

/// Le nom et la phrase d'une carte du Carnet.
fn card_text(ctx: &Ctx, k: usize) -> (&'static str, String) {
    let l = ctx.lang;
    let tech = [T::TechNeighbors, T::TechComplete, T::TechLastCells, T::TechConfined, T::TechSqueeze, T::TechPair, T::TechTriple, T::TechQuad, T::TechContradiction];
    let sentence = |key: T, args: &[&str]| crate::i18n::fill(tr(l, key), args);
    match k {
        0 => (tr(l, tech[0]), tr(l, T::HintNeighbors).to_string()),
        1 => (tr(l, tech[1]), tr(l, T::HintCompleteRegion).to_string()),
        2 => (tr(l, tech[2]), tr(l, T::HintLastRegion).to_string()),
        3 => (tr(l, tech[3]), tr(l, T::HintRegionInRow).to_string()),
        4 => (tr(l, tech[4]), tr(l, T::HintSqueeze).to_string()),
        5 => (tr(l, tech[5]), sentence(T::HintRegionsInRows, &["2", "2"])),
        6 => (tr(l, tech[6]), sentence(T::HintRegionsInRows, &["3", "3"])),
        7 => (tr(l, tech[7]), sentence(T::HintRegionsInRows, &["4", "4"])),
        8 => (tr(l, tech[8]), tr(l, T::HintContraCross).to_string()),
        9 => (tr(l, T::VariantTwo), tr(l, T::VariantTwoRule).to_string()),
        _ => (tr(l, T::VariantKnight), tr(l, T::VariantKnightRule).to_string()),
    }
}

fn tab_notebook(ctx: &mut Ctx, inp: &Input, u: &Universe, v: &mut Vitrine) {
    let font = ctx.fonts.main.clone();
    let f = &font;
    for k in 0..CARNET_CARDS {
        let r = Rect::new(36.0 + (k % 3) as f32 * 220.0, 230.0 + (k / 3) as f32 * 190.0, 204.0, 170.0);
        let open = ctx.save.carnet_open & (1 << k) != 0;
        let count = ctx.save.carnet.get(k).copied().unwrap_or(0);
        let stamped = count >= STAMP_AFTER;
        rrect(r.x, r.y, r.w, r.h, 22.0, if open { u.panel } else { shade(u.panel, 0.85) });
        if open {
            let (name, _) = card_text(ctx, k);
            text_c(f, name, r.center().x, r.y + 40.0, fit_size(f, name, 28.0, r.w - 20.0), u.ink);
            // Trois points : les grilles résolues sans indice qui l'exigeaient.
            for j in 0..STAMP_AFTER {
                let c = vec2(r.center().x + (j as f32 - 1.0) * 30.0, r.y + 90.0);
                if j < count {
                    draw_circle(c.x, c.y, 9.0, u.accent);
                } else {
                    draw_circle_lines(c.x, c.y, 9.0, 2.0, alpha(u.ink, 0.35));
                }
            }
            if stamped {
                // Le tampon « maîtrisée ».
                let c = vec2(r.right() - 34.0, r.bottom() - 34.0);
                draw_circle_lines(c.x, c.y, 24.0, 4.0, rgb(200, 60, 60));
                icon_check(c, 12.0, rgb(200, 60, 60));
            }
            if ui::clicked(inp, r) {
                ctx.audio.play(Sfx::Click);
                v.card = if v.card == Some(k) { None } else { Some(k) };
            }
        } else {
            text_c(f, "?", r.center().x, r.center().y, 60.0, alpha(u.ink, 0.25));
        }
    }
    if let Some(k) = v.card {
        let (name, sentence) = card_text(ctx, k);
        let card = Rect::new(50.0, 980.0, V_W - 100.0, 260.0);
        rrect(card.x, card.y, card.w, card.h, 26.0, u.panel);
        draw_rectangle_lines(card.x + 4.0, card.y + 4.0, card.w - 8.0, card.h - 8.0, 3.0, u.accent);
        text_c(f, name, V_W * 0.5, card.y + 40.0, 32.0, u.accent);
        text_wrap_c(f, &sentence, V_W * 0.5, card.y + 72.0, 24.0, card.w - 50.0, u.ink);
    }
}

fn tab_necklaces(ctx: &mut Ctx, u: &Universe) {
    let f = &ctx.fonts.main;
    let today = crate::platform::today();
    let res: Vec<(u32, u8, bool)> = ctx.save.daily.iter().map(|r| (r.day, r.medal, r.late())).collect();
    let (y0, m0, _) = daily::ymd(daily::DAY0);
    let (y1, m1, _) = daily::ymd(today.max(daily::DAY0));
    let mut months = Vec::new();
    let (mut y, mut m) = (y1, m1);
    // Du mois en cours vers le passé.
    while (y, m) >= (y0, m0) && months.len() < 5 {
        months.push((y, m));
        if m == 1 {
            y -= 1;
            m = 12;
        } else {
            m -= 1;
        }
    }
    for (j, &(y, m)) in months.iter().enumerate() {
        let neck = daily::necklace(y, m, &res, today);
        let top = 230.0 + j as f32 * 200.0;
        let full = daily::pearls(&neck) >= daily::NECKLACE_FULL;
        text_c(f, &format!("{m:02}/{y} · {}/{}", daily::pearls(&neck), daily::NECKLACE_FULL), V_W * 0.5, top, 28.0, if full { u.accent } else { u.ink });
        crate::daily_screen::draw_necklace(&neck, vec2(V_W * 0.5, top + 40.0), 290.0, u.ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'Almanach trouve chaque fête : au premier défi, toutes ont une prochaine date (l'éclipse du 2/8/2027,
    /// l'anniversaire du 30/11/2027) ; un an plus tard, toutes sont passées.
    #[test]
    fn almanac_finds_every_fete() {
        use regions::calendrier::evenements;
        let day0 = daily::DAY0;
        let noon = |d: u32| evenements(d, 720);
        let at0 = almanac_dates(day0, &noon(day0));
        for (k, a) in ALMANAC.iter().enumerate() {
            if *a != Alma::Numero {
                assert!(at0[k].1.is_some(), "{a:?} sans date");
            }
        }
        let ymd = |d: Option<u32>| d.map(daily::ymd);
        let idx = |a: Alma| ALMANAC.iter().position(|&b| b == a).unwrap();
        // Au premier défi : l'hibernation a commencé le 1/11 (passée) ; le reste est à venir.
        assert_eq!(at0[idx(Alma::Hibernation)], (true, Some(daily::days_from_ymd(2026, 11, 1))));
        assert!(!at0[idx(Alma::Raisins)].0);
        assert_eq!(ymd(at0[idx(Alma::Raisins)].1), Some((2026, 12, 31)));
        assert_eq!(ymd(at0[idx(Alma::Nadal)].1), Some((2026, 12, 24)));
        assert_eq!(ymd(at0[idx(Alma::Eclipse)].1), Some((2027, 8, 2)));
        assert_eq!(ymd(at0[idx(Alma::Anniversaire)].1), Some((2027, 11, 30)));
        assert_eq!(ymd(at0[idx(Alma::SantJoan)].1), Some((2027, 6, 23)));
        assert_eq!(ymd(at0[idx(Alma::Fallas)].1), Some((2027, 3, 19)));
        assert_eq!(ymd(at0[idx(Alma::Paques)].1), Some((2027, 3, 28)));
        // La pleine lune de Noël 2026 (fenêtre du 23 au 25/12) : le 24.
        assert_eq!(ymd(at0[idx(Alma::Lune)].1), Some((2026, 12, 24)));
        // Les douze raisins, le 31/12 à 10:00 : pas encore passés ; à 23:59, passés.
        let eve = daily::days_from_ymd(2026, 12, 31);
        assert!(!almanac_dates(eve, &evenements(eve, 600))[idx(Alma::Raisins)].0);
        assert!(almanac_dates(eve, &evenements(eve, 1439))[idx(Alma::Raisins)].0);
        // La même date avant et après : Nadal reste le 24/12, Pâques le dimanche.
        let after = daily::days_from_ymd(2027, 4, 10);
        let d_after = almanac_dates(after, &noon(after));
        assert_eq!(ymd(d_after[idx(Alma::Paques)].1), Some((2027, 3, 28)));
        assert_eq!(ymd(d_after[idx(Alma::Nadal)].1), Some((2026, 12, 24)));
        // Un an plus tard, tout est passé ; en 2030, l'éclipse garde sa dernière date.
        let later = almanac_dates(day0 + 366, &noon(day0 + 366));
        for (k, a) in ALMANAC.iter().enumerate() {
            if *a != Alma::Numero {
                assert!(later[k].0, "{a:?} pas encore passée après un an");
            }
        }
        let y2030 = daily::days_from_ymd(2030, 2, 10);
        assert_eq!(almanac_dates(y2030, &noon(y2030))[idx(Alma::Eclipse)], (true, Some(daily::days_from_ymd(2028, 12, 31))));
    }

    /// La sauvegarde, la Vitrine et la patine rangent les univers dans le même ordre.
    #[test]
    fn universe_order() {
        assert_eq!(progress::UNIVERSES.len(), UNIVERSES.len());
        for (k, id) in progress::UNIVERSES.iter().enumerate() {
            assert_eq!(UNIVERSES[k].id, *id);
            assert_eq!(univers::by_id(id), k);
            // Chaque déblocage de patine de cet univers figure dans son tiroir de la Vitrine.
            for pid in progress::patina_earned(id, 1000) {
                assert!(universe_items(k).contains(&pid), "{pid}");
            }
        }
    }

    #[test]
    fn ids_parse() {
        assert_eq!(parse("uni:flotte"), Some(Item::Uni(2)));
        assert_eq!(parse("piece:pre:porcepic"), Some(Item::Piece(0, 4)));
        assert_eq!(parse("piece:pre:aviateur"), Some(Item::Piece(0, 5)));
        assert_eq!(parse("saison:jardin:2"), Some(Item::Season(3, 2)));
        assert_eq!(parse("fx:kintsugi"), Some(Item::Fx(Victory::Kintsugi)));
        assert_eq!(parse("fx:etincelles"), Some(Item::Sparkles));
        assert_eq!(parse("cadre:laiton"), Some(Item::Frame(Frame::Brass)));
        assert_eq!(parse("son:flute"), Some(Item::Sound(0)));
        assert_eq!(parse("son:puce"), Some(Item::Sound(2)));
        assert_eq!(parse("mus:jardin:1"), Some(Item::Music(3, 1)));
        assert_eq!(parse("mus:boite"), None);
        assert_eq!(parse("son:inconnu"), None);
        // L'ordre des cérémonies : univers, musique, personnage, saison, son, effet, cadre, insigne.
        let mut ids = vec!["insigne:0", "cadre:bois", "son:flute", "fx:feu", "saison:pre:1", "mus:pre:1", "piece:pre:1", "uni:flotte"];
        ids.sort_by_key(|id| rank(id));
        assert_eq!(ids, vec!["uni:flotte", "mus:pre:1", "piece:pre:1", "saison:pre:1", "son:flute", "fx:feu", "cadre:bois", "insigne:0"]);
        // Chaque son et chaque musique du Sentier et de la patine se lit.
        for (_, id) in progress::SENTIER {
            assert!(parse(id).is_some(), "{id}");
        }
        for u in progress::UNIVERSES {
            for id in progress::patina_earned(u, 1000) {
                assert!(parse(&id).is_some(), "{id}");
            }
        }
        assert_eq!(parse("chrono:fantome"), Some(Item::Chrono(1)));
        assert_eq!(parse("insigne:11"), Some(Item::Badge(11)));
        assert_eq!(parse("cle:lanternes"), None);
        assert_eq!(parse("piece:faience:lustre"), None);
        // Chaque borne du Sentier et chaque récompense du Chrono est un objet connu.
        for (_, id) in progress::SENTIER {
            assert!(parse(id).is_some(), "{id}");
        }
        for (_, id) in progress::CHRONO_REWARDS {
            assert!(parse(id).is_some(), "{id}");
        }
    }

    #[test]
    fn one_per_category() {
        assert_eq!(category("piece:pre:1"), category("piece:pre:porcepic"));
        assert_ne!(category("piece:pre:1"), category("piece:geo:1"));
        assert_eq!(category("chrono:sablier"), category("chrono:dore"));
        assert_ne!(category("fx:kintsugi"), category("fx:etincelles"));
        assert_eq!(category("uni:pre"), None);
    }
}
