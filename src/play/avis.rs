//! module-retours : le lien « Donner mon avis » de la carte de pause d'une grille (voir `src/avis.rs`, qui dit
//! comment débrancher). Il vit sous `play` pour lire l'état de la partie sans rien changer à `Play`.

use macroquad::prelude::*;

use super::{fmt_time, Play, PlayKind};
use crate::gfx::V_W;
use crate::i18n::{fill, tr, Lang, T};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::univers::Universe;
use crate::Ctx;
use regions::campaign::{variant_of, Skill};

/// Le lien, en bas de la carte de pause (agrandie pour lui, voir `draw_pause`) : sous les volumes, ou sous les trois
/// boutons quand le son est coupé.
fn rect(ctx: &Ctx) -> Rect {
    let y = if ctx.save.sound { super::volume_rects()[1].bottom() + 14.0 } else { 870.0 };
    Rect::new(120.0, y, V_W - 240.0, 84.0)
}

impl Play {
    /// Au toucher du lien, ouvre la page. Rend vrai si le toucher était pour lui.
    pub(super) fn avis_toucher(&mut self, ctx: &mut Ctx, inp: &Input) -> bool {
        if !ui::clicked(inp, rect(ctx)) {
            return false;
        }
        ctx.audio.play(Sfx::Click);
        // La partie reste en pause pendant l'avis : elle s'enregistre avant (Android peut fermer le jeu pendant
        // que la page est ouverte).
        self.persist_time(ctx);
        crate::avis::ouvrir(ctx.lang, &self.avis_contexte(ctx), self.look.accent);
        true
    }

    /// Le lien, discret, sous les boutons (jamais sur l'aire de jeu).
    pub(super) fn avis_dessiner(&self, ctx: &Ctx, u: &Universe, inp: &Input) {
        crate::avis::lien(inp, &ctx.fonts.main, rect(ctx), ctx.lang, u.ink);
    }

    /// Ce qui part avec l'avis : le titre de la grille (montré au joueur), puis le détail pour l'auteur, en
    /// français.
    fn avis_contexte(&self, ctx: &Ctx) -> String {
        let p = &self.level.p;
        let variante = match variant_of(p) {
            1 => " · deux par ligne",
            2 => " · piquants longs",
            _ => "",
        };
        let version = match self.boites() {
            Some(_) => format!(" · version {}", ["normale", "corsée", "ardue"][self.version.min(2) as usize]),
            None => String::new(),
        };
        let vies = match self.lives {
            Some(l) if self.hearts => format!(" · vies : {l} cœur(s)"),
            Some(l) => format!(" · flammes : {l}"),
            None => String::new(),
        };
        format!(
            "{}\n{:?}{} · grille {}×{}{} · univers {} · {} pièce(s) · erreurs {} · indices {}{} · temps {}{}",
            self.avis_titre(ctx.lang),
            self.kind,
            version,
            p.n,
            p.n,
            variante,
            tr(Lang::Fr, crate::univers::name(self.uni)),
            self.board.stars.count_ones(),
            self.board.errors,
            self.board.hints,
            vies,
            fmt_time(self.elapsed as u32),
            if self.draft { " · brouillon" } else { "" },
        )
    }

    /// Le titre de l'en-tête (« Normal · Niveau 12 », « Défi du jour · #42 »…), le même que `draw_header`.
    fn avis_titre(&self, lang: Lang) -> String {
        match self.kind {
            PlayKind::Campaign(Skill::Lucifer, i) => format!("{} · {}", tr(lang, T::Lucifer), crate::lucifer::roman(i as u32 + 1)),
            PlayKind::Campaign(skill, i) if self.version > 0 => format!("{} {} · {}", tr(lang, crate::skill_name(skill)), i + 1, tr(lang, crate::boites::nom_version(self.version))),
            PlayKind::Campaign(skill, i) => format!("{} · {}", tr(lang, crate::skill_name(skill)), fill(tr(lang, T::LevelN), &[&(i + 1).to_string()])),
            PlayKind::Trial(_) => tr(lang, T::Trial).to_string(),
            PlayKind::Gate(_) => tr(lang, T::Gate).to_string(),
            PlayKind::Daily(day) => format!("{} · #{}", tr(lang, T::Daily), regions::daily::number(day)),
            PlayKind::Chrono(tier, _) => format!("{} · {}", tr(lang, T::Chrono), tier + 1),
            PlayKind::Reserve(skill, k) => format!("{} · +{}", tr(lang, crate::skill_name(skill)), k + 1),
            PlayKind::Postcard(_) => tr(lang, T::Postcard).to_string(),
            PlayKind::Tutorial(_) => tr(lang, T::Tutorial).to_string(),
        }
    }
}
