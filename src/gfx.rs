#![allow(dead_code)]
//! Dessin « jouet » : formes arrondies, ombres, voitures, passagers, icônes, texte.
//!
//! Tout est dessiné dans un repère virtuel portrait de `V_W × V_H` unités (voir `main.rs`).

use macroquad::prelude::*;

pub const V_W: f32 = 720.0;
pub const V_H: f32 = 1280.0;

// ---------------------------------------------------------------------------------------------------
// Couleurs
// ---------------------------------------------------------------------------------------------------

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// Palette des couleurs de jeu (voitures et passagers).
pub const PALETTE: [Color; 8] = [
    rgb(234, 67, 58),   // rouge
    rgb(52, 120, 232),  // bleu
    rgb(247, 197, 40),  // jaune
    rgb(52, 186, 90),   // vert
    rgb(156, 86, 214),  // violet
    rgb(246, 136, 36),  // orange
    rgb(40, 200, 214),  // cyan
    rgb(242, 104, 178), // rose
];

pub fn palette(c: u8) -> Color {
    PALETTE[c as usize % PALETTE.len()]
}

/// Assombrit (`f < 1`) ou éclaircit vers le blanc (`f > 1`).
pub fn shade(c: Color, f: f32) -> Color {
    if f <= 1.0 {
        Color::new(c.r * f, c.g * f, c.b * f, c.a)
    } else {
        let t = (f - 1.0).min(1.0);
        Color::new(c.r + (1.0 - c.r) * t, c.g + (1.0 - c.g) * t, c.b + (1.0 - c.b) * t, c.a)
    }
}

pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

pub const INK: Color = rgb(38, 42, 64);
pub struct Xf {
    pub o: Vec2,
    pub rot: f32,
    pub s: f32,
}

impl Xf {
    pub fn new(o: Vec2, rot: f32, s: f32) -> Xf {
        Xf { o, rot, s }
    }

    #[inline]
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        let (sn, cs) = self.rot.sin_cos();
        let (x, y) = (x * self.s, y * self.s);
        vec2(self.o.x + x * cs - y * sn, self.o.y + x * sn + y * cs)
    }

    pub fn shifted(&self, d: Vec2) -> Xf {
        Xf { o: self.o + d, ..*self }
    }
}

/// Remplit un polygone convexe (éventail de triangles).
pub fn fill_convex(pts: &[Vec2], color: Color) {
    if pts.len() < 3 {
        return;
    }
    for i in 1..pts.len() - 1 {
        draw_triangle(pts[0], pts[i], pts[i + 1], color);
    }
}

fn rrect_local(cx: f32, cy: f32, w: f32, h: f32, r: f32, out: &mut Vec<(f32, f32)>) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let seg = if r < 6.0 { 3 } else if r < 16.0 { 5 } else { 7 };
    let corners = [
        (cx + w * 0.5 - r, cy - h * 0.5 + r, -std::f32::consts::FRAC_PI_2),
        (cx + w * 0.5 - r, cy + h * 0.5 - r, 0.0),
        (cx - w * 0.5 + r, cy + h * 0.5 - r, std::f32::consts::FRAC_PI_2),
        (cx - w * 0.5 + r, cy - h * 0.5 + r, std::f32::consts::PI),
    ];
    for (ccx, ccy, a0) in corners {
        for k in 0..=seg {
            let a = a0 + std::f32::consts::FRAC_PI_2 * k as f32 / seg as f32;
            out.push((ccx + r * a.cos(), ccy + r * a.sin()));
        }
    }
}

/// Rectangle arrondi dans un repère local.
pub fn rrect_xf(xf: &Xf, cx: f32, cy: f32, w: f32, h: f32, r: f32, color: Color) {
    let mut loc = Vec::with_capacity(32);
    rrect_local(cx, cy, w, h, r, &mut loc);
    let pts: Vec<Vec2> = loc.iter().map(|&(x, y)| xf.p(x, y)).collect();
    fill_convex(&pts, color);
}

/// Rectangle arrondi aligné sur les axes (coin haut-gauche `x, y`).
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }
    if color.a >= 0.999 {
        draw_rectangle(x + r, y, w - 2.0 * r, h, color);
        draw_rectangle(x, y + r, r, h - 2.0 * r, color);
        draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, color);
        for (cx, cy) in [(x + r, y + r), (x + w - r, y + r), (x + r, y + h - r), (x + w - r, y + h - r)] {
            draw_circle(cx, cy, r, color);
        }
    } else {
        // Transparence : un seul polygone, sinon les recouvrements se voient.
        rrect_xf(&Xf::new(vec2(0.0, 0.0), 0.0, 1.0), x + w * 0.5, y + h * 0.5, w, h, r, color);
    }
}

/// Contour d'un rectangle arrondi, en tirets.
pub fn dashed_rrect(x: f32, y: f32, w: f32, h: f32, r: f32, thick: f32, dash: f32, color: Color) {
    let mut loc = Vec::with_capacity(32);
    rrect_local(x + w * 0.5, y + h * 0.5, w, h, r, &mut loc);
    loc.push(loc[0]);
    let mut acc = 0.0;
    let mut on = true;
    for i in 0..loc.len() - 1 {
        let a = vec2(loc[i].0, loc[i].1);
        let b = vec2(loc[i + 1].0, loc[i + 1].1);
        let len = a.distance(b);
        let mut t = 0.0;
        while t < len {
            let step = (dash - acc).min(len - t);
            if on {
                let p0 = a + (b - a) * (t / len);
                let p1 = a + (b - a) * ((t + step) / len);
                draw_line(p0.x, p0.y, p1.x, p1.y, thick, color);
            }
            acc += step;
            t += step;
            if acc >= dash - 1e-3 {
                acc = 0.0;
                on = !on;
            }
        }
    }
}

pub fn circle_xf(xf: &Xf, x: f32, y: f32, r: f32, color: Color) {
    let c = xf.p(x, y);
    draw_circle(c.x, c.y, r * xf.s, color);
}

pub fn tri_xf(xf: &Xf, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
    draw_triangle(xf.p(a.0, a.1), xf.p(b.0, b.1), xf.p(c.0, c.1), color);
}

/// Ombre portée douce sous une forme (deux couches).
pub fn soft_shadow_rrect(xf: &Xf, w: f32, h: f32, r: f32, a: f32) {
    let s1 = xf.shifted(vec2(3.0, 6.0) * xf.s.max(0.5));
    rrect_xf(&s1, 0.0, 0.0, w + 4.0, h + 4.0, r + 2.0, Color::new(0.0, 0.0, 0.1, 0.12 * a));
    rrect_xf(&s1, 0.0, 0.0, w, h, r, Color::new(0.0, 0.0, 0.1, 0.18 * a));
}

// ---------------------------------------------------------------------------------------------------
// Véhicules
// ---------------------------------------------------------------------------------------------------

/// Flèche blanche pointant vers le haut, centrée sur `(0, cy)` en local.
pub fn star_xf(xf: &Xf, x: f32, y: f32, r: f32, col: Color) {
    let c = xf.p(x, y);
    for i in 0..10 {
        let a0 = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0 + xf.rot;
        let a1 = a0 + std::f32::consts::PI / 5.0;
        let r0 = if i % 2 == 0 { r } else { r * 0.45 } * xf.s;
        let r1 = if i % 2 == 0 { r * 0.45 } else { r } * xf.s;
        draw_triangle(c, c + vec2(a0.cos(), a0.sin()) * r0, c + vec2(a1.cos(), a1.sin()) * r1, col);
    }
}

/// Cœur plein centré sur `c`.
pub fn heart(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.48, c.y - r * 0.2, r * 0.55, col);
    draw_circle(c.x + r * 0.48, c.y - r * 0.2, r * 0.55, col);
    draw_triangle(vec2(c.x - r * 1.0, c.y - r * 0.02), vec2(c.x + r * 1.0, c.y - r * 0.02), vec2(c.x, c.y + r * 1.05), col);
}

/// Motif de carrosserie : 1 bandes, 2 pois, 3 damier, 4 flammes, 5 étoiles. Repère : x en travers,
/// y en long, l'avant vers y négatif. Le motif garde la teinte du véhicule (couleur de jeu).
fn draw_pattern(xf: &Xf, pattern: u8, cells: i32, len: f32, wid: f32, color: Color, a: f32) {
    if pattern == 0 {
        return;
    }
    let lum = 0.299 * color.r + 0.587 * color.g + 0.114 * color.b;
    let pc = if lum > 0.62 { alpha(shade(color, 0.6), 0.9 * a) } else { Color::new(1.0, 1.0, 1.0, 0.5 * a) };
    let (hl, hw) = (len * 0.5 - 4.0, wid * 0.5 - 4.0);
    match pattern {
        1 => {
            for sx in [-1.0f32, 1.0] {
                rrect_xf(xf, sx * wid * 0.13, -1.0, wid * 0.1, len - 12.0, 2.0, pc);
            }
        }
        2 => {
            let step = wid * 0.34;
            let n = ((len - 10.0) / step) as i32;
            for i in 0..n {
                let y = -hl + step * 0.6 + i as f32 * step;
                let xs: &[f32] = if i % 2 == 0 { &[-0.25, 0.25] } else { &[0.0] };
                for &x in xs {
                    circle_xf(xf, x * wid, y, wid * 0.075, pc);
                }
            }
        }
        3 => {
            let sq = wid * 0.15;
            let cols = ((2.0 * hw) / sq) as i32;
            for (band, y0) in [(0, -hl + 2.0), (1, hl - 2.0 * sq - 2.0)] {
                for row in 0..2 {
                    for c in 0..cols {
                        if (row + c + band) % 2 == 0 {
                            let x = -hw + sq * 0.5 + c as f32 * sq;
                            rrect_xf(xf, x, y0 + sq * (row as f32 + 0.5), sq, sq, 0.5, pc);
                        }
                    }
                }
            }
        }
        4 => {
            let depth = len * if cells == 1 { 0.42 } else { 0.28 };
            for (x, d) in [(-0.3f32, 0.75f32), (0.0, 1.0), (0.3, 0.75)] {
                tri_xf(xf, (x * wid - wid * 0.14, -hl), (x * wid + wid * 0.14, -hl), (x * wid, -hl + depth * d), pc);
            }
        }
        _ => {
            let n = cells.max(1) * 2;
            for i in 0..n {
                let y = -hl + (i as f32 + 0.5) * (2.0 * hl) / n as f32;
                let x = if i % 2 == 0 { -wid * 0.2 } else { wid * 0.2 };
                star_xf(xf, x, y, wid * 0.11, pc);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Texte
// ---------------------------------------------------------------------------------------------------

pub struct Fonts {
    pub main: Font,
}

thread_local! {
    /// Préchauffage des glyphes (voir `prechauffer_grille` dans main.rs) : les textes sont seulement mesurés, ce qui
    /// rastérise leurs glyphes dans l'atlas de la police sans l'envoyer au GPU. L'atlas modifié part en une fois,
    /// au premier vrai texte dessiné ensuite.
    static PRECHAUFFE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Allume ou éteint le préchauffage des glyphes (voir `PRECHAUFFE`).
pub fn prechauffe(on: bool) {
    PRECHAUFFE.with(|p| p.set(on));
}

/// Pendant le préchauffage : mesure le texte, et les chiffres à la même taille (le chrono et les compteurs les
/// demandent un à un, chacun au prix d'un envoi de l'atlas entier). Renvoie vrai si le texte ne doit pas être dessiné.
fn prechauffer(font: &Font, text: &str, fs: u16, sc: f32) -> bool {
    if !PRECHAUFFE.with(|p| p.get()) {
        return false;
    }
    measure_text(text, Some(font), fs, sc);
    measure_text("0123456789:", Some(font), fs, sc);
    true
}

/// Mesure d'un texte à une taille « monde » donnée.
pub fn text_size(font: &Font, text: &str, size: f32) -> Vec2 {
    let (fs, sc, _) = camera_font_scale(size);
    let d = measure_text(text, Some(font), fs, sc);
    vec2(d.width, d.height)
}

/// Texte centré sur `(x, y)`.
pub fn text_c(font: &Font, text: &str, x: f32, y: f32, size: f32, color: Color) {
    let (fs, sc, asp) = camera_font_scale(size);
    if prechauffer(font, text, fs, sc) {
        return;
    }
    let d = measure_text(text, Some(font), fs, sc);
    draw_text_ex(
        text,
        x - d.width * 0.5,
        y + size * 0.36,
        TextParams { font: Some(font), font_size: fs, font_scale: sc, font_scale_aspect: asp, rotation: 0.0, color },
    );
}

/// Texte centré avec contour et ombre (titres, chiffres).
pub fn text_c_outline(font: &Font, text: &str, x: f32, y: f32, size: f32, color: Color, outline: Color) {
    // Contour un peu plus épais sur les grands titres : à 0,07, l'ouverture du « c » de « Bouchon ! »
    // restait une petite île de fond dans le contour.
    let o = (size * if size >= 80.0 { 0.085 } else { 0.07 }).max(1.5);
    text_c(font, text, x + o * 0.4, y + o * 1.6, size, Color::new(0.0, 0.0, 0.1, 0.25 * color.a));
    // Contour : copies décalées sur deux anneaux (16 directions au rayon `o`, 8 à mi-rayon), pour
    // boucher aussi les creux étroits des lettres (l'ouverture du « c » des grands titres).
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.0;
        text_c(font, text, x + a.cos() * o, y + a.sin() * o, size, outline);
    }
    for i in 0..8 {
        let a = (i as f32 + 0.5) * std::f32::consts::TAU / 8.0;
        text_c(font, text, x + a.cos() * o * 0.5, y + a.sin() * o * 0.5, size, outline);
    }
    text_c(font, text, x, y, size, color);
}

// ---------------------------------------------------------------------------------------------------
// Icônes (dessinées dans un carré de côté `s` centré sur `c`)
// ---------------------------------------------------------------------------------------------------

pub fn icon_home(c: Vec2, s: f32, col: Color) {
    let h = s * 0.5;
    draw_triangle(vec2(c.x, c.y - h * 0.9), vec2(c.x + h * 0.95, c.y - h * 0.05), vec2(c.x - h * 0.95, c.y - h * 0.05), col);
    rrect(c.x - h * 0.65, c.y - h * 0.15, h * 1.3, h * 0.95, 3.0, col);
}

pub fn icon_restart(c: Vec2, s: f32, col: Color, th: f32) {
    let r = s * 0.34;
    let n = 18;
    let a0 = -0.6f32;
    let a1 = a0 + 5.0;
    for i in 0..n {
        let t0 = a0 + (a1 - a0) * i as f32 / n as f32;
        let t1 = a0 + (a1 - a0) * (i + 1) as f32 / n as f32;
        draw_line(c.x + r * t0.cos(), c.y + r * t0.sin(), c.x + r * t1.cos(), c.y + r * t1.sin(), th, col);
    }
    let tip = vec2(c.x + r * a0.cos(), c.y + r * a0.sin());
    let tang = vec2(-a0.sin(), a0.cos()) * -1.0;
    let nrm = vec2(a0.cos(), a0.sin());
    draw_triangle(tip + tang * s * 0.2, tip + nrm * s * 0.17 - tang * s * 0.05, tip - nrm * s * 0.17 - tang * s * 0.05, col);
}

pub fn icon_undo(c: Vec2, s: f32, col: Color, th: f32) {
    let r = s * 0.28;
    let center = vec2(c.x + s * 0.05, c.y + s * 0.05);
    let n = 14;
    for i in 0..n {
        let t0 = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / n as f32;
        let t1 = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * (i + 1) as f32 / n as f32;
        draw_line(center.x + r * t0.cos(), center.y + r * t0.sin(), center.x + r * t1.cos(), center.y + r * t1.sin(), th, col);
    }
    let top = vec2(center.x, center.y - r);
    draw_line(top.x, top.y, center.x - s * 0.18, top.y, th, col);
    let tip = vec2(center.x - s * 0.36, top.y);
    draw_triangle(tip, tip + vec2(s * 0.2, -s * 0.15), tip + vec2(s * 0.2, s * 0.15), col);
    let bot = vec2(center.x, center.y + r);
    draw_line(bot.x, bot.y, center.x - s * 0.22, bot.y, th, col);
}

/// Une clé (le tiroir des secrets de la Vitrine) : un anneau à gauche, la tige et deux dents à droite.
pub fn icon_key(c: Vec2, s: f32, col: Color) {
    let th = (s * 0.11).max(2.0);
    let ring = vec2(c.x - s * 0.28, c.y);
    draw_circle_lines(ring.x, ring.y, s * 0.2, th, col);
    draw_line(ring.x + s * 0.2, c.y, c.x + s * 0.46, c.y, th, col);
    draw_line(c.x + s * 0.3, c.y, c.x + s * 0.3, c.y + s * 0.2, th, col);
    draw_line(c.x + s * 0.43, c.y, c.x + s * 0.43, c.y + s * 0.15, th, col);
}

pub fn icon_lock(c: Vec2, s: f32, col: Color, th: f32) {
    let w = s * 0.56;
    rrect(c.x - w * 0.5, c.y - s * 0.05, w, s * 0.44, s * 0.08, col);
    let r = s * 0.17;
    let cy = c.y - s * 0.05;
    let n = 10;
    for i in 0..n {
        let t0 = std::f32::consts::PI + std::f32::consts::PI * i as f32 / n as f32;
        let t1 = std::f32::consts::PI + std::f32::consts::PI * (i + 1) as f32 / n as f32;
        draw_line(c.x + r * t0.cos(), cy - s * 0.04 + r * t0.sin(), c.x + r * t1.cos(), cy - s * 0.04 + r * t1.sin(), th, col);
    }
    draw_line(c.x - r, cy - s * 0.04, c.x - r, cy + 1.0, th, col);
    draw_line(c.x + r, cy - s * 0.04, c.x + r, cy + 1.0, th, col);
}

pub fn icon_magnet(c: Vec2, s: f32, col: Color, tip: Color) {
    let th = s * 0.2;
    let r = s * 0.26;
    let cy = c.y - s * 0.02;
    let n = 12;
    for i in 0..n {
        let t0 = std::f32::consts::PI * i as f32 / n as f32;
        let t1 = std::f32::consts::PI * (i + 1) as f32 / n as f32;
        draw_line(c.x + r * t0.cos(), cy + r * t0.sin(), c.x + r * t1.cos(), cy + r * t1.sin(), th, col);
    }
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * r;
        draw_line(x, cy, x, cy - s * 0.22, th, col);
        draw_rectangle(x - th * 0.5, cy - s * 0.36, th, s * 0.12, tip);
    }
}

pub fn icon_plus(c: Vec2, s: f32, col: Color, th: f32) {
    draw_line(c.x - s * 0.3, c.y, c.x + s * 0.3, c.y, th, col);
    draw_line(c.x, c.y - s * 0.3, c.x, c.y + s * 0.3, th, col);
}

pub fn icon_sound(c: Vec2, s: f32, col: Color, on: bool) {
    rrect(c.x - s * 0.34, c.y - s * 0.12, s * 0.18, s * 0.24, 2.0, col);
    draw_triangle(vec2(c.x - s * 0.2, c.y - s * 0.12), vec2(c.x + s * 0.04, c.y - s * 0.32), vec2(c.x + s * 0.04, c.y + s * 0.32), col);
    draw_triangle(vec2(c.x - s * 0.2, c.y - s * 0.12), vec2(c.x + s * 0.04, c.y + s * 0.32), vec2(c.x - s * 0.2, c.y + s * 0.12), col);
    if on {
        for (i, r) in [s * 0.2, s * 0.34].iter().enumerate() {
            let n = 8;
            for k in 0..n {
                let t0 = -0.7 + 1.4 * k as f32 / n as f32;
                let t1 = -0.7 + 1.4 * (k + 1) as f32 / n as f32;
                draw_line(c.x + 0.08 * s + r * t0.cos(), c.y + r * t0.sin(), c.x + 0.08 * s + r * t1.cos(), c.y + r * t1.sin(), s * 0.07, alpha(col, 1.0 - i as f32 * 0.2));
            }
        }
    } else {
        draw_line(c.x + s * 0.14, c.y - s * 0.14, c.x + s * 0.38, c.y + s * 0.14, s * 0.08, col);
        draw_line(c.x + s * 0.38, c.y - s * 0.14, c.x + s * 0.14, c.y + s * 0.14, s * 0.08, col);
    }
}

/// La baguette des croix automatiques (🪄) : un bâton en biais, une étoile au bout. `s` : demi-hauteur.
pub fn icon_wand(c: Vec2, s: f32, col: Color) {
    let a = c + vec2(-s * 0.8, s * 0.8);
    let b = c + vec2(s * 0.35, -s * 0.35);
    draw_line(a.x, a.y, b.x, b.y, (s * 0.22).max(2.0), col);
    icon_star(c + vec2(s * 0.5, -s * 0.5), s * 0.55, rgb(255, 196, 40));
}

pub fn icon_star(c: Vec2, r: f32, col: Color) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push(c + vec2(a.cos(), a.sin()) * rr);
    }
    for i in 0..10 {
        draw_triangle(c, pts[i], pts[(i + 1) % 10], col);
    }
}

// ---------------------------------------------------------------------------------------------------
// Boutons
// ---------------------------------------------------------------------------------------------------

/// Bouton « jouet » : face colorée sur une tranche plus sombre. `pressed` l'enfonce.
pub fn button_face(r: Rect, color: Color, pressed: bool, radius: f32) {
    let depth = 7.0;
    let off = if pressed { depth - 2.0 } else { 0.0 };
    rrect(r.x + 2.0, r.y + 6.0, r.w, r.h, radius, Color::new(0.0, 0.0, 0.1, 0.18));
    rrect(r.x, r.y + off, r.w, r.h, radius, shade(color, 0.68));
    rrect(r.x, r.y + off - depth + off * 0.0, r.w, r.h - 0.0, radius, color);
    rrect(r.x + 8.0, r.y + off - depth + 5.0, r.w - 16.0, (r.h * 0.32).min(18.0), radius * 0.6, Color::new(1.0, 1.0, 1.0, 0.2));
}

/// Décalage vertical du contenu d'un bouton (pour suivre la face).
pub fn button_content_dy(pressed: bool) -> f32 {
    if pressed {
        -2.0
    } else {
        -7.0
    }
}

pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Rotation la plus courte de `a` vers `b`, d'une fraction `t`.
pub fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut d = (b - a) % std::f32::consts::TAU;
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    a + d * t
}

/// Taille de police réduite pour que `text` tienne dans `max_w` (traductions longues).
pub fn fit_size(font: &Font, text: &str, size: f32, max_w: f32) -> f32 {
    let w = text_size(font, text, size).x;
    if w > max_w && w > 0.0 {
        (size * max_w / w).max(size * 0.45)
    } else {
        size
    }
}

/// Texte centré sur plusieurs lignes, coupé aux espaces pour tenir dans `max_w`. Renvoie la hauteur.
pub fn text_wrap_c(font: &Font, text: &str, x: f32, y_top: f32, size: f32, max_w: f32, color: Color) -> f32 {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for w in text.split(' ') {
        let cand = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        if text_size(font, &cand, size).x > max_w && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = w.to_string();
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    let lh = size * 1.3;
    for (i, l) in lines.iter().enumerate() {
        text_c(font, l, x, y_top + lh * (i as f32 + 0.5), size, color);
    }
    lh * lines.len() as f32
}

// ---------------------------------------------------------------------------------------------------
// Ajouts : texte aligné, icônes du jeu
// ---------------------------------------------------------------------------------------------------

/// Texte aligné à gauche, centré verticalement sur `y`.
pub fn draw_text_left(font: &Font, text: &str, x: f32, y: f32, size: f32, color: Color) {
    let (fs, sc, asp) = camera_font_scale(size);
    if prechauffer(font, text, fs, sc) {
        return;
    }
    draw_text_ex(text, x, y + size * 0.36, TextParams { font: Some(font), font_size: fs, font_scale: sc, font_scale_aspect: asp, rotation: 0.0, color });
}

/// Texte aligné à droite (sur `x`), centré verticalement sur `y`.
pub fn draw_text_right(font: &Font, text: &str, x: f32, y: f32, size: f32, color: Color) {
    let w = text_size(font, text, size).x;
    draw_text_left(font, text, x - w, y, size, color);
}

pub fn icon_pause(c: Vec2, s: f32, col: Color) {
    rrect(c.x - s * 0.7, c.y - s, s * 0.5, s * 2.0, s * 0.18, col);
    rrect(c.x + s * 0.2, c.y - s, s * 0.5, s * 2.0, s * 0.18, col);
}

pub fn icon_clock(c: Vec2, s: f32, col: Color) {
    draw_circle_lines(c.x, c.y, s, s * 0.22, col);
    draw_line(c.x, c.y, c.x, c.y - s * 0.6, s * 0.2, col);
    draw_line(c.x, c.y, c.x + s * 0.45, c.y, s * 0.2, col);
}

pub fn icon_bulb(c: Vec2, s: f32, col: Color) {
    draw_circle(c.x, c.y - s * 0.25, s * 0.85, col);
    draw_circle(c.x, c.y - s * 0.25, s * 0.5, alpha(WHITE, 0.35));
    rrect(c.x - s * 0.45, c.y + s * 0.45, s * 0.9, s * 0.55, s * 0.12, col);
    draw_line(c.x - s * 0.4, c.y + s * 1.15, c.x + s * 0.4, c.y + s * 1.15, s * 0.22, col);
}

pub fn icon_check(c: Vec2, s: f32, col: Color) {
    let th = s * 0.35;
    draw_line(c.x - s * 0.8, c.y, c.x - s * 0.2, c.y + s * 0.6, th, col);
    draw_line(c.x - s * 0.2, c.y + s * 0.6, c.x + s * 0.9, c.y - s * 0.7, th, col);
    draw_circle(c.x - s * 0.2, c.y + s * 0.6, th * 0.5, col);
}

pub fn icon_gear(c: Vec2, s: f32, col: Color) {
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        let d = vec2(a.cos(), a.sin());
        draw_line(c.x + d.x * s * 0.6, c.y + d.y * s * 0.6, c.x + d.x * s * 1.05, c.y + d.y * s * 1.05, s * 0.38, col);
    }
    draw_circle(c.x, c.y, s * 0.75, col);
    draw_circle(c.x, c.y, s * 0.3, WHITE);
}

pub fn icon_arrow(c: Vec2, s: f32, col: Color, left: bool) {
    let d = if left { -1.0 } else { 1.0 };
    draw_line(c.x - d * s * 0.4, c.y - s * 0.7, c.x + d * s * 0.35, c.y, s * 0.3, col);
    draw_line(c.x + d * s * 0.35, c.y, c.x - d * s * 0.4, c.y + s * 0.7, s * 0.3, col);
}

/// Flèche courbe (annuler : `dir = -1`, refaire : `dir = 1`), de taille `s` (rayon environ).
pub fn icon_turn(c: Vec2, s: f32, col: Color, dir: f32) {
    let th = s * 0.26;
    let r = s * 0.72;
    let center = vec2(c.x, c.y + s * 0.25);
    let n = 16;
    // Arc du haut, de 200° à 340° (vu à l'écran), parcouru dans le sens de la flèche.
    let a0 = std::f32::consts::PI * 1.08;
    let a1 = std::f32::consts::PI * 1.92;
    for i in 0..n {
        let t0 = a0 + (a1 - a0) * i as f32 / n as f32;
        let t1 = a0 + (a1 - a0) * (i + 1) as f32 / n as f32;
        let p0 = center + vec2(dir * -t0.cos(), t0.sin()) * r;
        let p1 = center + vec2(dir * -t1.cos(), t1.sin()) * r;
        draw_line(p0.x, p0.y, p1.x, p1.y, th, col);
    }
    // Pointe au bout de l'arc.
    let end = center + vec2(dir * -a1.cos(), a1.sin()) * r;
    let tangent = vec2(dir * 1.0, 0.35).normalize();
    let normal = vec2(-tangent.y, tangent.x);
    let tip = end + tangent * s * 0.42;
    draw_triangle(tip, end + normal * s * 0.36 - tangent * s * 0.05, end - normal * s * 0.36 - tangent * s * 0.05, col);
}

/// Couleur d'une médaille : 1 bronze, 2 argent, 3 or.
pub fn medal_color(tier: u8) -> Color {
    match tier {
        3 => rgb(242, 194, 48),
        2 => rgb(192, 198, 207),
        _ => rgb(205, 127, 50),
    }
}

/// Médaille ronde avec un ruban.
pub fn icon_medal(c: Vec2, r: f32, tier: u8) {
    let col = medal_color(tier);
    draw_triangle(vec2(c.x - r * 0.7, c.y - r * 1.9), vec2(c.x - r * 0.05, c.y - r * 1.9), vec2(c.x - r * 0.2, c.y - r * 0.5), rgb(70, 110, 200));
    draw_triangle(vec2(c.x + r * 0.7, c.y - r * 1.9), vec2(c.x + r * 0.05, c.y - r * 1.9), vec2(c.x + r * 0.2, c.y - r * 0.5), rgb(220, 70, 70));
    draw_circle(c.x, c.y + r * 0.08, r * 1.02, Color::new(0.0, 0.0, 0.1, 0.25));
    draw_circle(c.x, c.y, r, col);
    draw_circle(c.x, c.y, r * 0.72, shade(col, 1.18));
    draw_circle(c.x - r * 0.25, c.y - r * 0.25, r * 0.2, alpha(WHITE, 0.6));
}

/// Le cavalier piquant (« Piquants longs ») : un « L » de deux cases puis une, et des piquants au bout.
pub fn icon_knight(c: Vec2, s: f32, col: Color) {
    let a = c + vec2(-0.55 * s, -0.95 * s);
    let b = c + vec2(-0.55 * s, 0.75 * s);
    let e = c + vec2(0.75 * s, 0.75 * s);
    let th = (0.3 * s).max(2.0);
    draw_line(a.x, a.y, b.x, b.y, th, col);
    draw_line(b.x, b.y, e.x, e.y, th, col);
    draw_circle(b.x, b.y, th * 0.5, col);
    draw_circle(a.x, a.y, 0.32 * s, col);
    draw_circle(e.x, e.y, 0.32 * s, col);
    for k in 0..5 {
        let ang = -std::f32::consts::FRAC_PI_2 + (k as f32 - 2.0) * 0.55;
        let d = vec2(ang.cos(), ang.sin());
        let side = vec2(-d.y, d.x) * 0.12 * s;
        let base = e + d * 0.25 * s;
        draw_triangle(base - side, base + side, e + d * 0.85 * s, col);
    }
}

/// Le saut de marches (Épreuve d'entrée) : trois marches et une flèche qui passe par-dessus.
pub fn icon_leap(c: Vec2, s: f32, col: Color) {
    let w = 0.5 * s;
    for k in 0..3 {
        let h = (k + 1) as f32 * 0.32 * s;
        draw_rectangle(c.x - 0.75 * s + k as f32 * w, c.y + 0.85 * s - h, w - 2.0, h, col);
    }
    let th = (0.16 * s).max(2.0);
    let n = 12;
    let (cx, cy, r) = (c.x, c.y + 0.1 * s, 0.85 * s);
    let mut last = vec2(cx - r, cy);
    for i in 1..=n {
        let a = std::f32::consts::PI * (1.0 - i as f32 / n as f32);
        let p = vec2(cx + r * a.cos(), cy - r * 0.9 * a.sin());
        draw_line(last.x, last.y, p.x, p.y, th, col);
        last = p;
    }
    draw_triangle(last + vec2(-0.3 * s, -0.12 * s), last + vec2(0.3 * s, -0.12 * s), last + vec2(0.0, 0.3 * s), col);
}

/// Lecture : un triangle pointé à droite.
pub fn icon_play(c: Vec2, s: f32, col: Color) {
    draw_triangle(c + vec2(-0.6 * s, -0.75 * s), c + vec2(-0.6 * s, 0.75 * s), c + vec2(0.85 * s, 0.0), col);
}

/// Une porte en arc (la Porte de Lucifer).
pub fn icon_door(c: Vec2, s: f32, col: Color) {
    let w = 0.62 * s;
    let top = c.y - 0.35 * s;
    draw_rectangle(c.x - w, top, 2.0 * w, 1.2 * s, col);
    draw_circle(c.x, top, w, col);
    draw_circle(c.x + 0.3 * s, c.y + 0.35 * s, 0.1 * s, Color::new(0.0, 0.0, 0.0, 0.45));
}
