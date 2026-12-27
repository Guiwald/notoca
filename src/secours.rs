//! Le code de secours à l'écran (réglages et premier lancement) : l'envoyer, le coller, et les cartes qui disent ce qui
//! arrive à la partie en cours. Son format est dans `src/backup.rs`.

use macroquad::prelude::*;

use crate::gfx::*;
use crate::i18n::{tr, Lang, T};
use crate::save::SaveData;
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::{collection, daily_screen, platform, univers, Ctx};

/// La carte posée au milieu de l'écran : Android y montre son propre message (« Notoca a collé… ») tout en bas.
pub enum Carte {
    /// Un titre, quelques phrases, et « Retour ».
    Message(T, Vec<T>),
    /// Remplacer la partie en cours par celle-ci ?
    Remplacer(Box<SaveData>),
}

/// Ce qu'on a lu dans le texte collé.
enum Lu {
    /// Rien à coller (sur le web : la saisie fermée sans rien écrire).
    Rien,
    Refuse,
    /// Un code valable, mais d'une partie où rien n'a été joué : il ne rendrait rien à personne.
    Vide,
    Bon(Box<SaveData>),
}

fn lire(texte: Option<&str>) -> Lu {
    let Some(texte) = texte.filter(|t| !t.trim().is_empty()) else { return Lu::Rien };
    match regions::backup::from_code(texte).and_then(|j| SaveData::parse(&j)) {
        None => Lu::Refuse,
        Some(p) if p.est_vide() => Lu::Vide,
        Some(p) => Lu::Bon(Box::new(p)),
    }
}

/// « Envoyer mon code ». Une partie vide n'en donne pas : collé ailleurs, il ferait croire que la partie est perdue.
pub fn envoyer(ctx: &mut Ctx) -> Option<Carte> {
    if ctx.save.est_vide() {
        return Some(Carte::Message(T::PartieVide, vec![T::CodeOuEst]));
    }
    let code = regions::backup::to_code(&ctx.save.to_json());
    daily_screen::share(ctx, &code);
    None
}

/// « Coller un code » : la carte à montrer.
pub fn coller(ctx: &Ctx) -> Carte {
    let texte = platform::paste_text(tr(ctx.lang, T::BackupPrompt));
    let (titre, conseil) = match lire(texte.as_deref()) {
        Lu::Bon(partie) => return Carte::Remplacer(partie),
        Lu::Rien => (T::RienAColler, T::CopieEntier),
        Lu::Refuse => (T::BackupBad, T::CopieEntier),
        Lu::Vide => (T::CodeVide, T::CodeOuEst),
    };
    // La première chose à dire : rien n'est perdu.
    let mut phrases = vec![conseil];
    if !ctx.save.est_vide() {
        phrases.insert(0, T::PartieInchangee);
    }
    Carte::Message(titre, phrases)
}

/// Met cette partie à la place de celle en cours, qui reste de côté.
fn prendre(ctx: &mut Ctx, mut partie: SaveData) {
    partie.upgrade_public();
    ctx.save.garder_avant_remplacement();
    ctx.save = partie;
    ctx.save.store();
    ctx.audio.play(Sfx::Unlock);
    ctx.audio.configure(ctx.save.sound, ctx.save.fx_down);
    ctx.lang = Lang::from_code(&ctx.save.lang).unwrap_or(ctx.lang);
    collection::grant(ctx);
    let k = univers::by_id(&ctx.save.universe);
    ctx.universe = if ctx.save.owns(&format!("uni:{}", univers::UNIVERSES[k].id)) { k } else { 0 };
    ctx.toast = Some((tr(ctx.lang, T::BackupDone).to_string(), 0.0));
}

/// Ce qui s'écrit sur une carte, de haut en bas.
struct Texte(String, f32, f32);

const MARGE: f32 = 40.0;
const LARGEUR: f32 = V_W - 140.0;
const BOUTON: f32 = 96.0;

/// Dessine une carte à la hauteur de ses textes, au milieu de l'écran, avec ses boutons l'un sous l'autre : le premier
/// est celui qu'on conseille. Rend le bouton touché.
fn dessiner(ctx: &Ctx, inp: &Input, view: Rect, u: &univers::Universe, textes: &[Texte], boutons: &[&str]) -> Option<usize> {
    let f = &ctx.fonts.main;
    let (x, large) = (V_W * 0.5, LARGEUR - 2.0 * MARGE);
    let haut = |t: &Texte| text_wrap_c(f, &t.0, x, 0.0, t.1, large, Color::new(0.0, 0.0, 0.0, 0.0)) + 18.0;
    let h = MARGE + textes.iter().map(haut).sum::<f32>() + 12.0 + boutons.len() as f32 * (BOUTON + 16.0) - 16.0 + MARGE;
    draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.5));
    let card = Rect::new((V_W - LARGEUR) * 0.5, (V_H - h) * 0.5, LARGEUR, h);
    rrect(card.x, card.y, card.w, card.h, 34.0, u.panel);
    let mut y = card.y + MARGE;
    for t in textes {
        y += text_wrap_c(f, &t.0, x, y, t.1, large, alpha(u.ink, t.2)) + 18.0;
    }
    y += 12.0;
    let mut touche = None;
    for (k, b) in boutons.iter().enumerate() {
        let r = Rect::new(card.x + MARGE, y, large, BOUTON);
        let (fond, encre) = if k == 0 { (u.accent, u.on_accent) } else { (shade(u.panel, 0.92), u.ink) };
        if ui::text_button(inp, ctx, r, b, fond, encre) {
            touche = Some(k);
        }
        y += BOUTON + 16.0;
    }
    touche
}

/// Montre la carte et suit ses boutons. Rend vrai si une partie vient d'être prise : l'accueil l'attend.
pub fn montrer(ctx: &mut Ctx, inp: &Input, view: Rect, u: &univers::Universe, carte: &mut Option<Carte>) -> bool {
    let dit = |t: T| tr(ctx.lang, t);
    match carte {
        None => false,
        Some(Carte::Message(titre, phrases)) => {
            let mut textes = vec![Texte(dit(*titre).to_string(), 38.0, 1.0)];
            textes.extend(phrases.iter().map(|&t| Texte(dit(t).to_string(), 28.0, 0.8)));
            if dessiner(ctx, inp, view, u, &textes, &[dit(T::Back)]).is_some() {
                ctx.audio.play(Sfx::Click);
                *carte = None;
            }
            false
        }
        Some(Carte::Remplacer(partie)) => {
            let textes = [Texte(dit(T::BackupConfirm).to_string(), 36.0, 1.0)];
            match dessiner(ctx, inp, view, u, &textes, &[dit(T::Replace), dit(T::Cancel)]) {
                Some(0) => {
                    let partie = std::mem::take(&mut **partie);
                    prendre(ctx, partie);
                    *carte = None;
                    true
                }
                Some(_) => {
                    ctx.audio.play(Sfx::Click);
                    *carte = None;
                    false
                }
                None => false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use regions::backup::to_code;
    use regions::campaign::Skill;

    /// Seul un code entier, d'une partie où l'on a joué, peut remplacer quelque chose. Lire ne touche à rien : la partie
    /// en cours n'est même pas donnée à `lire`.
    #[test]
    fn ce_qu_on_lit_dans_le_texte_colle() {
        let mut s = SaveData::default();
        assert!(s.est_vide());
        let vide = to_code(&s.to_json());
        assert!(matches!(lire(Some(&vide)), Lu::Vide));
        assert!(matches!(lire(Some(&vide.replacen("NOTOCA2-", "NOTOCA1-", 1))), Lu::Vide), "celui d'une vieille appli non plus");
        s.campaign_won(Skill::Easy, 0, 3, 41, true);
        let code = to_code(&s.to_json());
        match lire(Some(&format!("Voici : {code}"))) {
            Lu::Bon(p) => assert_eq!(p.to_json(), s.to_json()),
            _ => panic!("un bon code"),
        }
        for t in [None, Some(""), Some(" \n ")] {
            assert!(matches!(lire(t), Lu::Rien), "{t:?}");
        }
        for t in ["bonjour", &code[..code.len() - 1], &code[..40], &to_code("pas une partie"), &to_code(r#"{"stars":[[3"#)] {
            assert!(matches!(lire(Some(t)), Lu::Refuse), "{t}");
        }
    }
}
