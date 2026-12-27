//! Le code de secours à l'écran (réglages et premier lancement) : l'envoyer, le coller, et les cartes qui disent ce qui
//! arrive à la partie en cours. Son format est dans `src/backup.rs`.

use macroquad::prelude::*;

use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::save::{Copie, SaveData};
use crate::sfx::Sfx;
use crate::ui::{self, Input};
use crate::{collection, daily_screen, platform, univers, Ctx};

/// La carte posée au milieu de l'écran : Android y montre son propre message (« Notoca a collé… ») tout en bas.
pub enum Carte {
    /// Au premier lancement : où prendre le code de sa partie, et le coller.
    DejaUnePartie,
    /// Un titre, quelques phrases, et « Retour ».
    Message(T, Vec<T>),
    /// Remplacer la partie en cours par celle-ci ?
    Remplacer(Box<Venue>),
}

/// Une partie qui peut prendre la place de celle en cours : d'où elle vient.
pub enum Venue {
    Code(SaveData),
    Copie(Copie),
}

impl Venue {
    fn partie(&self) -> &SaveData {
        match self {
            Venue::Code(p) => p,
            Venue::Copie(c) => &c.partie,
        }
    }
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
    reponse(&ctx.save, platform::paste_text(tr(ctx.lang, T::BackupPrompt)).as_deref())
}

/// La carte qui répond au texte collé, quand `ici` est la partie en cours. Elle ne change rien : seul [`prendre`] remplace.
fn reponse(ici: &SaveData, texte: Option<&str>) -> Carte {
    let (titre, conseil) = match lire(texte) {
        Lu::Bon(partie) => return Carte::Remplacer(Box::new(Venue::Code(*partie))),
        Lu::Rien => (T::RienAColler, T::CopieEntier),
        Lu::Refuse => (T::BackupBad, T::CopieEntier),
        Lu::Vide => (T::CodeVide, T::CodeOuEst),
    };
    // La première chose à dire : rien n'est perdu.
    let mut phrases = vec![conseil];
    if !ici.est_vide() {
        phrases.insert(0, T::PartieInchangee);
    }
    Carte::Message(titre, phrases)
}

/// Les grilles finies ici et dans l'autre partie, et si l'on y perdrait.
fn compte(ici: &SaveData, venue: &Venue) -> (u32, u32, bool) {
    let (a, b) = (ici.solved_total, venue.partie().solved_total);
    (a, b, b < a)
}

/// Le bouton « Reprendre la partie d'avant », avec ses grilles finies.
pub fn bouton_reprendre(ctx: &Ctx, inp: &Input, u: &univers::Universe, r: Rect, copie: &Copie) -> bool {
    let f = &ctx.fonts.main;
    let p = ui::pressed_on(inp, r);
    button_face(r, u.panel, p, 30.0);
    let y = r.center().y - 4.0 + button_content_dy(p);
    let titre = tr(ctx.lang, T::ReprendreAvant);
    text_c(f, titre, r.center().x, y - 18.0, fit_size(f, titre, 36.0, r.w - 40.0), u.ink);
    let deux_points = if ctx.lang == Lang::Fr { " :" } else { ":" };
    let total = format!("{}{deux_points} {}", tr(ctx.lang, T::GrillesFinies), copie.partie.solved_total);
    text_c(f, &total, r.center().x, y + 22.0, fit_size(f, &total, 26.0, r.w - 40.0), alpha(u.ink, 0.7));
    ui::clicked(inp, r)
}

/// Met cette partie à la place de celle en cours, qui reste de côté : la seule façon de remplacer une partie.
fn prendre(ctx: &mut Ctx, venue: &Venue) {
    let mut partie = venue.partie().clone();
    partie.upgrade_public();
    match venue {
        Venue::Code(_) => ctx.save.garder_avant_remplacement(),
        Venue::Copie(c) => ctx.save.garder_a_la_place(c),
    }
    ctx.save = partie;
    if crate::lecon_a_faire(&ctx.save) {
        // Une partie sans grille finie (des dates à fêter, un défi commencé) : qui l'apporte a fini avec le tutoriel.
        ctx.save.mark_tip("tuto_done");
    }
    ctx.save.store();
    SaveData::echange_fini();
    ctx.audio.play(Sfx::Unlock);
    ctx.audio.configure(ctx.save.sound, ctx.save.fx_down);
    ctx.lang = Lang::from_code(&ctx.save.lang).unwrap_or(ctx.lang);
    collection::grant(ctx);
    let k = univers::by_id(&ctx.save.universe);
    ctx.universe = if ctx.save.owns(&format!("uni:{}", univers::UNIVERSES[k].id)) { k } else { 0 };
    ctx.toast = Some((tr(ctx.lang, T::BackupDone).to_string(), 0.0));
}

/// Ce qui se dessine sur une carte, de haut en bas.
enum Bloc {
    /// Un texte, sa taille et son opacité.
    Texte(std::borrow::Cow<'static, str>, f32, f32),
    /// Les grilles finies de deux parties, côte à côte : le nom de chacune et son total.
    Totaux([(&'static str, u32); 2]),
}

fn texte(t: &'static str, taille: f32, opacite: f32) -> Bloc {
    Bloc::Texte(t.into(), taille, opacite)
}

const TOTAUX: f32 = 176.0;

/// Les deux totaux, avec les mêmes mots : le plus grand se lit d'un coup d'œil.
fn totaux(ctx: &Ctx, u: &univers::Universe, r: Rect, parties: &[(&str, u32); 2]) {
    let f = &ctx.fonts.main;
    let titre = tr(ctx.lang, T::GrillesFinies);
    text_c(f, titre, r.center().x, r.y + 16.0, fit_size(f, titre, 28.0, r.w), alpha(u.ink, 0.8));
    let l = (r.w - 16.0) / 2.0;
    for (k, (nom, n)) in parties.iter().enumerate() {
        let c = Rect::new(r.x + k as f32 * (l + 16.0), r.y + 44.0, l, r.h - 44.0);
        rrect(c.x, c.y, c.w, c.h, 22.0, shade(u.panel, 0.94));
        text_c(f, nom, c.center().x, c.y + 30.0, fit_size(f, nom, 28.0, c.w - 24.0), alpha(u.ink, 0.8));
        let n = n.to_string();
        text_c(f, &n, c.center().x, c.y + 84.0, fit_size(f, &n, 56.0, c.w - 24.0), u.ink);
    }
}

const MARGE: f32 = 40.0;
const LARGEUR: f32 = V_W - 140.0;
const BOUTON: f32 = 96.0;

/// Dessine une carte à la hauteur de ses textes, au milieu de l'écran, avec ses boutons l'un sous l'autre : le premier
/// est celui qu'on conseille. Rend le bouton touché.
fn dessiner(ctx: &Ctx, inp: &Input, view: Rect, u: &univers::Universe, blocs: &[Bloc], boutons: &[&str]) -> Option<usize> {
    let f = &ctx.fonts.main;
    let (x, large) = (V_W * 0.5, LARGEUR - 2.0 * MARGE);
    let haut = |b: &Bloc| match b {
        Bloc::Texte(t, taille, _) => text_wrap_c(f, t, x, 0.0, *taille, large, Color::new(0.0, 0.0, 0.0, 0.0)) + 18.0,
        Bloc::Totaux(_) => TOTAUX + 22.0,
    };
    let h = MARGE + blocs.iter().map(haut).sum::<f32>() + 12.0 + boutons.len() as f32 * (BOUTON + 16.0) - 16.0 + MARGE;
    draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.08, 0.09, 0.14, 0.5));
    let card = Rect::new((V_W - LARGEUR) * 0.5, (V_H - h) * 0.5, LARGEUR, h);
    rrect(card.x, card.y, card.w, card.h, 34.0, u.panel);
    let mut y = card.y + MARGE;
    for b in blocs {
        match b {
            Bloc::Texte(t, taille, a) => _ = text_wrap_c(f, t, x, y, *taille, large, alpha(u.ink, *a)),
            Bloc::Totaux(parties) => totaux(ctx, u, Rect::new(card.x + MARGE, y, large, TOTAUX), parties),
        }
        y += haut(b);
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
    let lang = ctx.lang;
    let dit = |t: T| tr(lang, t);
    // Au premier lancement, on revient d'un refus à « J'ai déjà une partie », pas au tutoriel.
    let premier_lancement = crate::lecon_a_faire(&ctx.save);
    match carte {
        None => false,
        Some(Carte::DejaUnePartie) => {
            let ou = fill(dit(T::DejaAide), &[dit(T::Settings), dit(T::BackupSave)]);
            let blocs = [texte(dit(T::DejaUnePartie), 38.0, 1.0), Bloc::Texte(ou.into(), 28.0, 0.8)];
            match dessiner(ctx, inp, view, u, &blocs, &[dit(T::BackupLoad), dit(T::RetourTuto)]) {
                Some(0) => {
                    ctx.audio.play(Sfx::Click);
                    *carte = Some(coller(ctx));
                }
                Some(_) => {
                    ctx.audio.play(Sfx::Click);
                    *carte = None;
                }
                None => {}
            }
            false
        }
        // Rien à perdre ici : on prend la partie sans rien demander.
        Some(Carte::Remplacer(venue)) if ctx.save.est_vide() => {
            prendre(ctx, venue);
            *carte = None;
            true
        }
        Some(Carte::Message(titre, phrases)) => {
            let mut blocs = vec![texte(dit(*titre), 38.0, 1.0)];
            // « Ta partie n'a pas changé » : ce qu'on veut savoir d'abord.
            blocs.extend(phrases.iter().map(|&t| if t == T::PartieInchangee { texte(dit(t), 32.0, 1.0) } else { texte(dit(t), 28.0, 0.8) }));
            if dessiner(ctx, inp, view, u, &blocs, &[dit(T::Back)]).is_some() {
                ctx.audio.play(Sfx::Click);
                *carte = premier_lancement.then_some(Carte::DejaUnePartie);
            }
            false
        }
        Some(Carte::Remplacer(venue)) => {
            let (titre, nom, oui) = match **venue {
                Venue::Code(_) => (T::BackupConfirm, T::DansLeCode, T::Replace),
                Venue::Copie(_) => (T::ReprendreAvantQ, T::PartieDAvant, T::Resume),
            };
            let (ici, venue_finies, moins) = compte(&ctx.save, venue);
            let mut blocs = vec![texte(dit(titre), 36.0, 1.0), Bloc::Totaux([(dit(T::Ici), ici), (dit(nom), venue_finies)])];
            // On y perdrait : le dire, et conseiller d'annuler.
            if moins {
                blocs.push(texte(dit(T::PlusIci), 32.0, 1.0));
            }
            blocs.push(texte(dit(T::GardeeIci), 26.0, 0.8));
            let boutons = if moins { [T::Cancel, oui] } else { [oui, T::Cancel] };
            match dessiner(ctx, inp, view, u, &blocs, &boutons.map(dit)).map(|k| boutons[k]) {
                Some(b) if b == oui => {
                    prendre(ctx, venue);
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

    /// Une partie de `n` grilles finies.
    fn partie(n: usize) -> SaveData {
        let mut s = SaveData::default();
        for i in 0..n {
            s.campaign_won(Skill::Easy, i, 3, 41, true);
        }
        s
    }

    /// « Remplacer » compte les mêmes grilles des deux côtés, et n'avertit que si le code en a moins.
    #[test]
    fn remplacer_montre_les_deux_totaux() {
        for (ici, la) in [(5, 2), (2, 5), (3, 3)] {
            let Carte::Remplacer(venue) = reponse(&partie(ici), Some(&to_code(&partie(la).to_json()))) else { panic!("un bon code") };
            assert_eq!(compte(&partie(ici), &venue), (ici as u32, la as u32, la < ici));
        }
    }

    /// Un code refusé, vide ou absent : un message qui commence par « Ta partie n'a pas changé », et la sauvegarde est la
    /// même, octet pour octet.
    #[test]
    fn un_code_refuse_ne_change_rien() {
        let (ici, code) = (partie(3), to_code(&partie(1).to_json()));
        let (avant, vide) = (ici.to_json(), to_code(&SaveData::default().to_json()));
        for (t, attendu) in [(None, T::RienAColler), (Some("bonjour"), T::BackupBad), (Some(&code[..code.len() - 1]), T::BackupBad), (Some(vide.as_str()), T::CodeVide)] {
            let Carte::Message(titre, phrases) = reponse(&ici, t) else { panic!("{t:?} ne peut rien remplacer") };
            assert!(titre == attendu && phrases[0] == T::PartieInchangee, "{t:?}");
            assert_eq!(ici.to_json(), avant);
        }
        let Carte::Message(_, phrases) = reponse(&SaveData::default(), Some("bonjour")) else { panic!() };
        assert!(!phrases.contains(&T::PartieInchangee), "rien à rassurer quand la partie est vide");
    }
}
