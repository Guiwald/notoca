//! Entrées (souris et toucher, unifiés par macroquad) et boutons.

use macroquad::prelude::*;

use crate::gfx::*;
use crate::Ctx;

/// L'état du pointeur pour cette image, dans le repère virtuel.
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub pos: Vec2,
    pub pressed: bool,
    pub down: bool,
    pub released: bool,
    /// Où a commencé l'appui en cours (ou le dernier).
    pub press_pos: Vec2,
    /// Défilement (molette ou glissé vertical hors boutons), en unités virtuelles.
    pub scroll: f32,
}

/// Un bouton est cliqué quand on relâche dessus un appui commencé dessus.
pub fn clicked(inp: &Input, r: Rect) -> bool {
    inp.released && r.contains(inp.pos) && r.contains(inp.press_pos)
}

pub fn pressed_on(inp: &Input, r: Rect) -> bool {
    inp.down && r.contains(inp.pos) && r.contains(inp.press_pos)
}

pub fn round_button_clicked(inp: &Input, c: Vec2, r: f32) -> bool {
    clicked(inp, Rect::new(c.x - r - 8.0, c.y - r - 8.0, 2.0 * r + 16.0, 2.0 * r + 16.0))
}

/// Bouton rond blanc avec une icône dessinée par `icon` (reçoit le centre).
pub fn round_button(inp: &Input, c: Vec2, r: f32, col: Color, icon: impl FnOnce(Vec2)) {
    let rect = Rect::new(c.x - r - 8.0, c.y - r - 8.0, 2.0 * r + 16.0, 2.0 * r + 16.0);
    let p = pressed_on(inp, rect);
    let off = if p { 3.0 } else { 0.0 };
    draw_circle(c.x + 1.0, c.y + 5.0, r, Color::new(0.0, 0.0, 0.1, 0.16));
    draw_circle(c.x, c.y + off, r, col);
    icon(vec2(c.x, c.y + off));
}

/// Bouton à texte ; renvoie vrai s'il est cliqué.
pub fn text_button(inp: &Input, ctx: &Ctx, r: Rect, label: &str, col: Color, ink: Color) -> bool {
    let p = pressed_on(inp, r);
    button_face(r, col, p, (r.h * 0.32).min(30.0));
    let dy = button_content_dy(p);
    let f = &ctx.fonts.main;
    text_c(f, label, r.center().x, r.center().y - 4.0 + dy, fit_size(f, label, (r.h * 0.4).min(42.0), r.w - 30.0), ink);
    clicked(inp, r)
}
