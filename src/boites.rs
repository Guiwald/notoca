//! Les trois boîtes d'un niveau (de Facile à Expert) : la règle, le dessin des boîtes, le choix de la version et
//! l'ouverture. Menthe : finir. Lilas : finir la version corsée. Dorée : finir l'ardue sous le temps affiché,
//! sans erreur ni indice.
//!
//! La forme des boîtes tient dans trois fonctions ([`corps`], [`couvercle`], [`ruban_de`]) : la changer ne touche à
//! rien d'autre. Le ruban qui les ferme, et comment il s'enlève : `noeud.rs`.

use macroquad::prelude::*;

use crate::anim::{deforme, part, ressort, sort};
use crate::gfx::*;
use crate::i18n::{fill, tr, T};
use crate::noeud::{self, Ruban};
use crate::play::fmt_time;
use crate::plume::*;
use crate::sfx::Sfx;
use crate::tableau::{eclats, motif, Motif};
use crate::ui::{self, Input};
use crate::univers::{self, Universe};
use crate::Ctx;
use regions::campaign::Skill;
use regions::versions::temps_vise;

/// L'APK d'essai (la fonctionnalité Cargo « boites-essai ») ouvre d'emblée tous les niveaux à boîtes. C'est sa seule
/// différence de jeu avec la version publiée.
pub const TOUT_OUVERT: bool = cfg!(feature = "boites-essai");

/// Les niveaux de cette campagne ont trois versions et trois boîtes : toutes, sauf Lucifer.
pub fn concerne(skill: Skill) -> bool {
    skill != Skill::Lucifer
}

/// Les boîtes que donne une grille finie : celle de sa version, et celles des plus faciles. `version` : 0 normale, 1
/// corsée, 2 ardue. La dorée demande l'ardue dans les temps et propre ([`propre`]). Avec les croix automatiques, aucune
/// (la règle d'aujourd'hui pour les étoiles).
pub fn gagnees(version: u8, dans_les_temps: bool, propre: bool, auto: bool) -> u8 {
    match version {
        _ if auto => 0,
        0 => 1,
        1 => 2,
        _ => 2 + (dans_les_temps && propre) as u8,
    }
}

/// Une grille propre : aucune pose refusée, et aucun indice, même payé par une ampoule. Les cœurs, eux, ne changent
/// pas : on peut finir l'ardue avec une ou deux erreurs, et garder les deux autres boîtes.
pub fn propre(erreurs: u32, indices: u32) -> bool {
    erreurs == 0 && indices == 0
}

/// Pourquoi l'ardue finie n'a pas donné la dorée. Rien si elle l'a donnée.
pub fn manque(dans_les_temps: bool, propre: bool) -> Option<T> {
    match (dans_les_temps, propre) {
        (true, true) => None,
        (false, true) => Some(T::TropTard),
        (true, false) => Some(T::DoreePropre),
        (false, false) => Some(T::DoreeTout),
    }
}

/// La version de ce niveau qui attend d'être reprise, s'il y en a une.
pub fn en_cours(ctx: &Ctx, skill: Skill, i: usize) -> Option<u8> {
    let r = ctx.save.current.as_ref()?;
    let entamee = !(r.stars.is_empty() && r.crosses.is_empty() && r.wrong.is_empty());
    (r.mode == 0 && r.skill as usize == skill.index() && r.level as usize == i && entamee).then_some(r.version)
}

pub fn nom_version(v: u8) -> T {
    [T::VersionNormale, T::VersionCorsee, T::VersionArdue][v.min(2) as usize]
}

// ---------------------------------------------------------------------------------------------------
// Le dessin d'une boîte (1 menthe, 2 lilas, 3 dorée). Origine : le milieu de son pied.
// ---------------------------------------------------------------------------------------------------

/// La hauteur d'une boîte fermée, la plus haute des trois.
const HAUT: f32 = 170.0;

struct Forme {
    /// Largeur et hauteur du corps.
    l: f32,
    h: f32,
    /// Trois nuances, comme trois régions voisines, et leur trait.
    teintes: [Color; 3],
    encre: Color,
    couv: [Color; 2],
    /// Le morceau de grille de la face : colonnes, lignes, côté d'une case, et ses régions.
    cases: (usize, usize, f32),
    regions: &'static [u8],
}

fn forme(b: u8) -> Forme {
    match b {
        1 => Forme {
            l: 150.0,
            h: 80.0,
            teintes: [hex(0xBFEBDA), hex(0x9DDCC4), hex(0xDBF6EC)],
            encre: hex(0x3E7565),
            couv: [hex(0xDDF8EE), hex(0xA0DEC7)],
            cases: (4, 2, 28.0),
            regions: &[0, 0, 1, 1, 0, 2, 2, 1],
        },
        2 => Forme {
            l: 148.0,
            h: 98.0,
            teintes: [hex(0xD6C6F5), hex(0xBFA9EA), hex(0xE8DEFB)],
            encre: hex(0x5A4790),
            couv: [hex(0xE9DFFC), hex(0xC6B2EE)],
            cases: (4, 3, 28.0),
            regions: &[0, 0, 1, 1, 0, 2, 2, 1, 2, 2, 0, 1],
        },
        _ => Forme {
            l: 190.0,
            h: 82.0,
            teintes: [hex(0xFBD368), hex(0xF0B53C), hex(0xFFE59A)],
            encre: hex(0x7B5114),
            couv: [hex(0xFFE491), hex(0xF3B73B)],
            cases: (5, 2, 33.0),
            regions: &[0, 0, 1, 1, 1, 0, 2, 2, 2, 1],
        },
    }
}

fn corps(p: &Plume, b: u8, detail: bool) {
    let f = forme(b);
    let x = -f.l * 0.5;
    let pts = match b {
        1 => arrondi4(x, -f.h, f.l, f.h, [8.0, 8.0, 36.0, 36.0]),
        2 => arrondi(x, -f.h, f.l, f.h, 10.0),
        _ => arrondi4(x, -f.h, f.l, f.h, [6.0, 6.0, 15.0, 15.0]),
    };
    p.forme(&pts, f.teintes[0], mix(f.teintes[0], f.teintes[1], 0.7));
    if !detail {
        if b == 3 {
            // Deux cerclages, pour le coffre en petit.
            for s in [-58.0, 58.0] {
                p.plein(&poly(&[(s - 7.0, -f.h + 3.0), (s + 7.0, -f.h + 3.0), (s + 7.0, -4.0), (s - 7.0, -4.0)]), f.teintes[1], hex(0xD9962A));
            }
        }
        return;
    }
    let (c, l, s) = f.cases;
    let (x0, y0) = (-(c as f32) * s * 0.5, -f.h * 0.5 - l as f32 * s * 0.5 + 2.0);
    for i in 0..c * l {
        let (x, y) = (x0 + (i % c) as f32 * s, y0 + (i / c) as f32 * s);
        let t = f.teintes[f.regions[i] as usize];
        p.plein(&poly(&[(x, y), (x + s, y), (x + s, y + s), (x, y + s)]), t, t);
    }
    for i in 0..c * l {
        let (x, y) = (x0 + (i % c) as f32 * s, y0 + (i / c) as f32 * s);
        let fort = |a: usize, b: usize| if f.regions[a] != f.regions[b] { (3.6, 1.0) } else { (1.4, 0.4) };
        if i % c + 1 < c {
            let (e, a) = fort(i, i + 1);
            p.ligne(&poly(&[(x + s, y), (x + s, y + s)]), e, mix(f.teintes[0], f.encre, a));
        }
        if i / c + 1 < l {
            let (e, a) = fort(i, i + c);
            p.ligne(&poly(&[(x, y + s), (x + s, y + s)]), e, mix(f.teintes[0], f.encre, a));
        }
    }
    let (w, h) = (c as f32 * s, l as f32 * s);
    p.crayon(&poly(&[(x0, y0), (x0 + w, y0), (x0 + w, y0 + h), (x0, y0 + h), (x0, y0)]), 3.0);
}

/// Le couvercle, posé : son origine est le milieu du haut du corps.
fn couvercle(p: &Plume, b: u8) {
    let f = forme(b);
    let [haut, bas] = f.couv;
    match b {
        1 => {
            // Une cloche ronde, son bord et son bouton.
            p.forme(&ellipse(0.0, -76.0, 11.0, 11.0, 0.0, 18), haut, bas);
            let mut dome: Vec<Vec2> = (0..=20)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / 20.0);
                    vec2(a.cos() * 80.0, -4.0 + a.sin() * 64.0)
                })
                .collect();
            dome.push(vec2(80.0, 2.0));
            dome.push(vec2(-80.0, 2.0));
            p.forme(&dome, haut, bas);
            p.ligne(&courbe(&[(-58.0, -24.0), (-46.0, -43.0), (-26.0, -55.0)]), 7.0, WHITE);
            p.forme(&arrondi(-87.0, -10.0, 174.0, 19.0, 9.0), haut, bas);
        }
        2 => {
            // Un couvercle plat (le nœud qui est dessus est celui du ruban).
            p.forme(&arrondi(-84.0, -24.0, 168.0, 32.0, 8.0), haut, bas);
            p.plein(&arrondi(-76.0, -19.0, 152.0, 6.0, 3.0), Color { a: 0.7, ..WHITE }, Color { a: 0.7, ..WHITE });
        }
        _ => {
            // Le dessus d'un coffre, son étoile en fermoir.
            p.forme(&lisse(&[(-101.0, 6.0), (-99.0, -18.0), (-88.0, -42.0), (-64.0, -56.0), (0.0, -59.0), (64.0, -56.0), (88.0, -42.0), (99.0, -18.0), (101.0, 6.0), (0.0, 7.0)]), haut, bas);
            for s in [-1.0, 1.0] {
                p.ligne(&courbe(&[(s * 58.0, -53.0), (s * 63.0, -26.0), (s * 64.0, 1.0)]), 11.0, hex(0xDE9C2C));
            }
            p.ligne(&courbe(&[(-40.0, -47.0), (-10.0, -50.0), (24.0, -49.0)]), 5.0, hex(0xFFF7D6));
            fermoir(p);
        }
    }
}

/// L'étoile du coffre.
fn fermoir(p: &Plume) {
    p.forme(&etoile(0.0, -18.0, 29.0), WHITE, hex(0xFFF3CC));
}

fn etoile(x: f32, y: f32, r: f32) -> Vec<Vec2> {
    (0..10)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
            vec2(x + a.cos() * r * if i % 2 == 0 { 1.0 } else { 0.52 }, y + a.sin() * r * if i % 2 == 0 { 1.0 } else { 0.52 })
        })
        .collect()
}

/// Le ruban de chaque boîte. Il laisse voir ce qui la fait reconnaître : le bouton de la cloche, l'étoile du coffre,
/// et presque toute la grille de la face.
fn ruban_de(b: u8) -> Ruban {
    match b {
        // Pêche, sur la menthe : du haut de la cloche au pied, le nœud sur le bord.
        1 => Ruban {
            noeud: vec2(0.0, -82.0),
            g: 0.86,
            l: 12.5,
            tissu: Tissu { clair: hex(0xFFD9C9), ombre: hex(0xF49C86), lisere: None },
            bouts: &[(0.0, 82.0), (0.0, -63.0)],
            sortie: &[(0.0, 0.0), (-44.0, -16.0), (-110.0, -52.0), (-180.0, -84.0), (-262.0, -98.0)],
        },
        // Rose, sur la lilas : le nœud est celui de son couvercle.
        2 => Ruban {
            noeud: vec2(0.0, -129.0),
            g: 1.0,
            l: 13.0,
            tissu: Tissu { clair: hex(0xFFE4F1), ombre: hex(0xF29CC6), lisere: None },
            bouts: &[(0.0, 129.0)],
            sortie: &[(0.0, 0.0), (-48.0, -10.0), (-112.0, -36.0), (-180.0, -58.0), (-262.0, -66.0)],
        },
        // Cramoisi à fil d'or, sur la dorée : autour du couvercle, derrière l'étoile, le nœud de côté. Les cinq
        // colonnes restent libres.
        _ => Ruban {
            noeud: vec2(-66.0, -84.0),
            g: 0.68,
            l: 13.0,
            tissu: Tissu { clair: hex(0xE4486A), ombre: hex(0xA31F45), lisere: Some(hex(0xFFE08A)) },
            bouts: &[(173.0, 0.0), (-42.0, 0.0)],
            sortie: &[(0.0, 0.0), (-34.0, -6.0), (-74.0, -44.0), (-124.0, -92.0), (-196.0, -112.0)],
        },
    }
}

/// Une petite boîte fermée, posée sur `pied`, de hauteur `taille`. Pas gagnée : sa silhouette, dans les gris de
/// `fond` et `encre` ; la forme suffit à la reconnaître.
pub fn icone(b: u8, pied: Vec2, taille: f32, gagnee: bool, fond: Color, encre: Color) {
    let g = taille / HAUT;
    let dessin = |p: &Plume| {
        corps(p, b, taille >= 80.0);
        couvercle(&p.va(0.0, -forme(b).h), b);
        if b == 2 {
            // Son nœud fait sa silhouette. Les deux autres n'ont pas de ruban en petit : on les reconnaîtrait moins.
            let r = ruban_de(b);
            noeud::seul(&p.va(r.noeud.x, r.noeud.y), &r.tissu);
        }
    };
    let mut p = Plume::new(pied, g, Mode::Peint(1.0)).trait_de((1.7 / g).max(4.5));
    p.encre = forme(b).encre;
    if gagnee {
        dessin(&p);
    } else {
        let bord = mix(fond, encre, 0.42);
        p.mode = Mode::Contour { ep: if taille > 50.0 { 5.0 } else { 3.0 }, col: bord, tirets: taille > 50.0 };
        dessin(&p);
        p.mode = Mode::Aplat(mix(fond, encre, 0.1));
        dessin(&p);
        if b == 3 {
            // L'étoile du coffre, dans la silhouette aussi.
            remplis(&etoile(0.0, -100.0, 27.0).iter().map(|q| p.p(q.x, q.y)).collect::<Vec<_>>(), bord, bord);
        }
    }
}

/// L'objet d'un niveau, tenu dans `l` × `h` au-dessus de `pied`, avec `n` boîtes gagnées.
#[allow(clippy::too_many_arguments)]
fn objet(o: &Motif, n: u8, pied: Vec2, l: f32, h: f32, t: f32, calme: bool, fond: Color, encre: Color) {
    let g = (l / o.l).min(h / o.h);
    let vie = (n >= 3 && !calme).then_some(t);
    let p = |mode: Mode| Plume::new(pied, g, mode).a_l_encre(o.encre);
    match n {
        0 => {
            (o.dessin)(&p(Mode::Contour { ep: 6.0, col: mix(fond, encre, 0.4), tirets: true }), None);
            (o.dessin)(&p(Mode::Aplat(mix(fond, encre, 0.07))), None);
        }
        1 | 2 => (o.dessin)(&p(Mode::Peint((n - 1) as f32)), None),
        _ => {
            (o.dessin)(&p(Mode::Contour { ep: 13.0, col: hex(0xFFE9A6), tirets: false }), vie);
            (o.dessin)(&p(Mode::Peint(1.0)), vie);
            eclats(pied, o.l * g, o.h * g, t, calme);
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// L'ouverture
// ---------------------------------------------------------------------------------------------------

/// Où est posée la boîte dans la carte de fin, depuis le haut de la carte.
pub const SOL: f32 = 462.0;

pub struct Ouverture {
    /// La plus belle des boîtes gagnées, et le nombre de boîtes d'avant.
    pub boite: u8,
    pub avant: u8,
    pub niveau: usize,
    objet: Motif,
    /// Les notes de la grille gagnée : la dorée les rejoue, une par colonne.
    notes: Vec<usize>,
    sons: u8,
    /// Le temps sauté par un toucher.
    avance: f32,
    vite: f32,
    calme: bool,
}

/// Les temps forts, en secondes.
struct Temps {
    /// On tire le ruban, le couvercle part, l'objet sort, tout est en place.
    ruban: f32,
    couvercle: f32,
    objet: f32,
    fin: f32,
}

impl Ouverture {
    pub fn new(boite: u8, avant: u8, niveau: usize, objet: Motif, notes: Vec<usize>, vite: bool, calme: bool) -> Ouverture {
        Ouverture { boite, avant, niveau, objet, notes, sons: 0, avance: 0.0, vite: if vite { 2.0 } else { 1.0 }, calme }
    }

    fn temps(&self) -> Temps {
        if self.calme {
            Temps { ruban: 0.0, couvercle: 0.0, objet: 0.0, fin: 0.4 }
        } else if self.boite == 3 {
            Temps { ruban: 0.48, couvercle: 0.48 + noeud::DUREE, objet: 1.02, fin: 1.88 }
        } else {
            Temps { ruban: 0.08, couvercle: 0.08 + noeud::DUREE, objet: 0.6, fin: 1.3 }
        }
    }

    /// Son âge, d'après le temps écoulé depuis l'arrivée de la carte.
    fn age(&self, depuis: f32) -> f32 {
        if depuis <= 0.0 && self.avance == 0.0 {
            return -1.0;
        }
        depuis.max(0.0) * self.vite + self.avance
    }

    pub fn finie(&self, depuis: f32) -> bool {
        self.age(depuis) >= self.temps().fin
    }

    /// Un toucher va tout droit à la fin.
    pub fn passe(&mut self, depuis: f32) {
        self.avance += (self.temps().fin - self.age(depuis).max(0.0)).max(0.0);
        self.sons = self.sons.max(COLONNES + 2);
    }

    /// Les sons et les vibrations, chacun sur son image.
    pub fn sonne(&mut self, ctx: &Ctx, uni: usize, depuis: f32) {
        let (a, h) = (self.age(depuis), self.temps());
        if a < 0.0 {
            return;
        }
        if self.boite < 3 || self.calme {
            self.sons = self.sons.max(COLONNES);
        }
        while self.sons < COLONNES && a >= 0.04 + self.sons as f32 * 0.075 {
            let k = self.sons as usize * self.notes.len().max(1) / COLONNES as usize;
            ctx.audio.place(uni, self.notes.get(k).copied().unwrap_or(self.sons as usize));
            self.sons += 1;
        }
        for (rang, quand) in [h.ruban + noeud::LACHE, h.couvercle, h.objet + 0.14].into_iter().enumerate() {
            if self.sons == COLONNES + rang as u8 && a >= quand {
                self.sons += 1;
                match rang {
                    // Le nœud lâche : on le sent, sans son.
                    0 if !self.calme => ctx.save.vibre(12),
                    2 => {
                        ctx.audio.play_vol(if self.boite == 3 { Sfx::Unlock } else { Sfx::Star }, 0.9);
                        ctx.save.vibre(if self.boite == 3 { 30 } else { 18 });
                    }
                    _ => {}
                }
            }
        }
    }

    /// La scène de l'ouverture, dans la carte de fin (`carte`), posée à [`SOL`].
    pub fn dessine(&self, u: &Universe, carte: Rect, depuis: f32, t: f32) {
        let a = self.age(depuis);
        if !self.calme {
            self.scene(u, carte, a, t);
            return;
        }
        // « Animations réduites » : la boîte fermée fond dans la boîte ouverte, sans mouvement.
        let k = part(a, 0.0, 0.35);
        self.scene(u, carte, if k < 0.5 { -1.0 } else { 9.0 }, t);
        let voile = if k < 0.5 { 2.0 * k } else { 2.0 - 2.0 * k };
        if voile > 0.0 {
            draw_rectangle(carte.x + 20.0, carte.y + 128.0, carte.w - 40.0, SOL - 104.0, alpha(u.panel, voile));
        }
    }

    fn scene(&self, u: &Universe, carte: Rect, a: f32, t: f32) {
        let h = self.temps();
        let b = self.boite;
        let f = forme(b);
        let sol = vec2(V_W * 0.5, carte.y + SOL);
        let or = b == 3;
        // Les deux autres boîtes, de chaque côté : celles gagnées du même coup arrivent quand celle-ci s'ouvre.
        for (k, autre) in (1..=3u8).filter(|&x| x != b).enumerate() {
            let pied = vec2(V_W * 0.5 + if k == 0 { -196.0 } else { 196.0 }, sol.y);
            let neuve = autre < b && autre > self.avant;
            let la = autre < b && (!neuve || a > h.couvercle + 0.12);
            let e = if neuve && la && !self.calme { 0.22 * ressort(a - h.couvercle - 0.12, 0.35, 420.0) } else { 0.0 };
            draw_ellipse(pied.x, pied.y + 2.0, 44.0, 7.0, 0.0, Color::new(0.0, 0.0, 0.1, 0.1));
            deforme(pied, 1.0 + 0.5 * e, 1.0 - e, 0.0, Vec2::ZERO, || icone(autre, pied, 92.0, la, u.panel, u.ink));
        }
        // La boîte se tasse avant de s'ouvrir, puis se détend.
        let (mut sx, mut sy, mut dx) = (1.0f32, 1.0f32, 0.0f32);
        if a >= 0.0 && !self.calme {
            let avant = part(a, h.couvercle - 0.13, 0.13);
            if a < h.couvercle {
                sy -= 0.11 * avant;
                sx += 0.05 * avant;
                if or {
                    dx = 2.2 * (a * 62.0).sin() * part(a, 0.3, 0.2);
                }
            } else {
                let r = 0.15 * ressort(a - h.couvercle, 0.33, 620.0);
                sy += r;
                sx -= 0.5 * r;
            }
        }
        draw_ellipse(sol.x, sol.y + 4.0, f.l * 0.6 * sx, 12.0, 0.0, Color::new(0.0, 0.0, 0.1, 0.14));
        let ouverte = a >= h.couvercle;
        // La lumière de la dorée : un disque doux et des rayons.
        if or && ouverte {
            let k = sort(part(a, h.couvercle, 0.35));
            let c = sol + vec2(0.0, -f.h - 92.0);
            for r in 0..14 {
                let g = r as f32 / 14.0 * std::f32::consts::TAU + 0.11;
                let (d, n) = (vec2(g.cos(), g.sin()), vec2(-g.sin(), g.cos()));
                let r1 = 118.0 + 40.0 * k;
                draw_triangle(c + d * 60.0, c + d * r1 + n * 15.0, c + d * r1 - n * 15.0, alpha(hex(0xFFE08A), 0.42 * k));
            }
            draw_circle(c.x, c.y, 118.0 * k, alpha(hex(0xFFF3C6), 0.7 * k));
        }
        let mut p = Plume::new(sol + vec2(dx, 0.0), 1.0, Mode::Peint(1.0)).plie(Vec2::ZERO, 0.0, sx, sy);
        p.encre = f.encre;
        if ouverte {
            // L'intérieur, derrière l'objet.
            p.forme(&arrondi(-f.l * 0.5 + 3.0, -f.h - 13.0, f.l - 6.0, 34.0, 9.0), mix(f.encre, BLACK, 0.25), f.encre);
        }
        // L'objet sort, et prend sa place au-dessus de la boîte.
        if a >= h.objet {
            let k = a - h.objet;
            let m = if self.calme { 1.0 } else { 1.0 - ressort(k, 0.46, 190.0) };
            let g = if self.calme { 1.0 } else { 0.35 + 0.65 * sort(part(k, 0.0, 0.2)) };
            let o = &self.objet;
            let pied = sol + vec2(0.0, -f.h + 62.0 - 78.0 * m);
            let go = (226.0 / o.l).min(196.0 / o.h) * g;
            let vie = (or && !self.calme && k > 0.35).then_some(t);
            let pl = |mode: Mode| Plume::new(pied, go, mode).a_l_encre(o.encre);
            // Lilas : la couleur monte sous les yeux. Dorée : il arrive en couleurs, puis s'anime.
            let coul = match b {
                1 => 0.0,
                2 if !self.calme => sort(part(k, 0.12, 0.5)),
                _ => 1.0,
            };
            if or {
                (o.dessin)(&pl(Mode::Contour { ep: 13.0, col: hex(0xFFDF82), tirets: false }), vie);
            }
            (o.dessin)(&pl(Mode::Peint(coul)), vie);
            if or && k > 0.3 {
                eclats(pied, o.l * go, o.h * go, t, self.calme);
            }
        }
        // Le corps, puis le couvercle : posé, ou qui saute et s'efface.
        corps(&p, b, true);
        if or && a >= 0.0 && !self.calme {
            // Dorée : chaque colonne s'allume sur sa note.
            let (c, l, s) = f.cases;
            for k in 0..c {
                let d = a - 0.04 - k as f32 * 0.075;
                if (0.0..0.4).contains(&d) {
                    let q = p.p(-(c as f32) * s * 0.5 + k as f32 * s, -f.h * 0.5 - l as f32 * s * 0.5 + 2.0);
                    draw_rectangle(q.x, q.y, s, l as f32 * s, alpha(WHITE, 0.8 * (1.0 - d / 0.4).powi(2)));
                }
            }
        }
        if !ouverte {
            couvercle(&p.va(0.0, -f.h), b);
            ruban_de(b).dessine(&p, if self.calme { -1.0 } else { a - h.ruban });
            if or {
                fermoir(&p.va(0.0, -f.h));
            }
        } else if !self.calme {
            let k = part(a, h.couvercle, 0.42);
            if k < 1.0 {
                let d = vec2(120.0 * k, -f.h - 250.0 * k + 90.0 * k * k);
                let q = p.va(d.x, d.y).plie(vec2(0.0, -24.0), 1.5 * k, 1.0 - 0.55 * k, 1.0 - 0.55 * k);
                couvercle(&q, b);
            }
        }
        // De petites cases s'éparpillent.
        if ouverte && !self.calme && a < h.couvercle + 0.8 {
            let k = a - h.couvercle;
            for j in 0..if or { 18 } else { 11 } {
                let q = j as f32 * 2.399;
                let v = vec2(q.cos() * (150.0 + 23.0 * (j % 5) as f32), -330.0 - 41.0 * (j % 4) as f32);
                let ou = sol + vec2(v.x * 0.25, -f.h - 8.0) + vec2(v.x * k * 1.4, v.y * k + 620.0 * k * k);
                let t = 9.0 + (j % 3) as f32 * 3.0;
                rrect_xf(&Xf::new(ou, q + k * 7.0, 1.0), 0.0, 0.0, t, t, 2.0, alpha(if j % 4 == 0 { WHITE } else { f.teintes[j % 3] }, 1.0 - part(k, 0.45, 0.35)));
            }
        }
    }

    /// Ce que l'ouverture vient de changer, en une phrase, et son opacité.
    pub fn phrase(&self, ctx: &Ctx, depuis: f32) -> (String, f32) {
        let (a, h) = (self.age(depuis), self.temps());
        let cles = if self.objet.pluriel { [T::ObjArrivent, T::ObjColorent, T::ObjBrillent] } else { [T::ObjArrive, T::ObjColore, T::ObjBrille] };
        let cle = cles[self.boite.clamp(1, 3) as usize - 1];
        (fill(tr(ctx.lang, cle), &[&self.objet.nom]), if self.calme { part(a, 0.18, 0.2) } else { part(a, h.objet + 0.2, 0.25) })
    }
}

/// La carte de fin sans boîte nouvelle : l'objet comme il est, et les trois boîtes.
pub fn sans_ouverture(u: &Universe, carte: Rect, o: &Motif, n: u8, t: f32, calme: bool) {
    let cx = V_W * 0.5;
    objet(o, n, vec2(cx, carte.y + 338.0), 250.0, 200.0, t, calme, u.panel, u.ink);
    for b in 1..=3u8 {
        let pied = vec2(cx + (b as f32 - 2.0) * 128.0, carte.y + SOL);
        draw_ellipse(pied.x, pied.y + 2.0, 40.0, 6.0, 0.0, Color::new(0.0, 0.0, 0.1, 0.1));
        icone(b, pied, 84.0, b <= n, u.panel, u.ink);
    }
}

pub fn phrase(ctx: &Ctx, txt: &str, y: f32, col: Color) {
    let f = &ctx.fonts.main;
    text_c(f, txt, V_W * 0.5, y, fit_size(f, txt, 40.0, V_W - 190.0), col);
}

/// Le grand bouton de la carte de fin : la boîte qui manque encore, et sa version.
pub fn bouton_suite(ctx: &Ctx, inp: &Input, u: &Universe, r: Rect, b: u8, mot: &str) {
    let f = &ctx.fonts.main;
    let p = ui::pressed_on(inp, r);
    button_face(r, u.accent, p, 30.0);
    let dy = button_content_dy(p);
    icone(b, vec2(r.x + 62.0, r.y + 80.0 + dy), 66.0, true, u.accent, u.on_accent);
    let x = r.x + 116.0;
    let s = fit_size(f, mot, 36.0, r.right() - 24.0 - x);
    text_c(f, mot, (x + r.right() - 24.0) * 0.5, r.center().y - 4.0 + dy, s, u.on_accent);
}

/// Les textes de l'ouverture et du choix de la version, pour le préchauffage des glyphes.
pub fn prechauffe(ctx: &Ctx, u: &Universe, skill: Skill, i: usize) {
    let loin = vec2(-1000.0, -1000.0);
    let none = Input { pos: loin, pressed: false, down: false, released: false, press_pos: loin, scroll: 0.0 };
    for b in 1..=3 {
        let (txt, _) = Ouverture::new(b, 0, i, motif(ctx, skill, i), Vec::new(), false, true).phrase(ctx, 9.0);
        phrase(ctx, &txt, 0.0, u.ink);
    }
    for (b, mot) in [(2, T::SuiteLilas), (3, T::SuiteDoree)] {
        bouton_suite(ctx, &none, u, Rect::new(110.0, 836.0, 500.0, 104.0), b, tr(ctx.lang, mot));
    }
    dessine_choix(ctx, &none, u, skill, i, 0.0);
}

/// La dorée rejoue cinq notes, une par colonne de sa face.
const COLONNES: u8 = 5;

// ---------------------------------------------------------------------------------------------------
// Avant de jouer : les trois versions
// ---------------------------------------------------------------------------------------------------

pub enum Choix {
    Retour,
    Jouer(u8),
    Tableau,
}

fn carte_version(v: u8) -> Rect {
    Rect::new(36.0, 372.0 + v as f32 * 232.0, V_W - 72.0, 214.0)
}

fn bouton_tableau() -> Rect {
    Rect::new(V_W - 262.0, 236.0, 226.0, 84.0)
}

/// L'écran d'un niveau : ses trois versions, et ce que chacune fait gagner. La règle est écrite avant de jouer.
pub fn choix(ctx: &mut Ctx, inp: &Input, view: Rect, t: f32, u: &Universe, skill: Skill, i: usize) -> Option<Choix> {
    univers::draw_background(u, view, if ctx.save.reduce_motion { 0.0 } else { t });
    let mut sortie = None;
    if crate::back_button(ctx, inp, u) {
        sortie = Some(Choix::Retour);
    }
    dessine_choix(ctx, inp, u, skill, i, t);
    for v in 0..3u8 {
        if ui::clicked(inp, carte_version(v)) {
            ctx.audio.play(Sfx::Click);
            sortie = Some(Choix::Jouer(v));
        }
    }
    if ui::clicked(inp, bouton_tableau()) {
        ctx.audio.play(Sfx::Click);
        sortie = Some(Choix::Tableau);
    }
    sortie
}

fn dessine_choix(ctx: &Ctx, inp: &Input, u: &Universe, skill: Skill, i: usize, t: f32) {
    let f = &ctx.fonts.main;
    let n = ctx.save.level_stars(skill, i).min(3);
    let titre = format!("{} · {}", tr(ctx.lang, crate::skill_name(skill)), fill(tr(ctx.lang, T::LevelN), &[&(i + 1).to_string()]));
    text_c(f, &titre, V_W * 0.5, 66.0, fit_size(f, &titre, 52.0, 480.0), u.ink);
    let sous = tr(ctx.lang, T::VersionsSous);
    text_c(f, sous, V_W * 0.5, 126.0, fit_size(f, sous, 30.0, V_W - 80.0), alpha(u.ink, 0.75));
    // L'objet du niveau, comme il est aujourd'hui dans le tableau.
    objet(&motif(ctx, skill, i), n, vec2(V_W * 0.5 - 60.0, 346.0), 230.0, 184.0, t, ctx.save.reduce_motion, u.bg_top, u.ink);
    let b = bouton_tableau();
    ui::text_button(inp, ctx, b, tr(ctx.lang, T::Tableau), u.panel, u.ink);
    let en_cours = en_cours(ctx, skill, i);
    // La première boîte qui manque : c'est la version mise en avant.
    let vedette = n.min(2);
    for v in 0..3u8 {
        let r = carte_version(v);
        let gagnee = n > v;
        let p = ui::pressed_on(inp, r);
        let dy = if p { 3.0 } else { 0.0 };
        rrect(r.x, r.y + 7.0, r.w, r.h, 32.0, Color::new(0.0, 0.0, 0.1, 0.13));
        rrect(r.x, r.y + dy, r.w, r.h, 32.0, u.panel);
        let boite = vec2(r.x + 104.0, r.y + 178.0 + dy);
        draw_ellipse(boite.x, boite.y + 2.0, 66.0, 8.0, 0.0, Color::new(0.0, 0.0, 0.1, 0.1));
        icone(v + 1, boite, 142.0, gagnee, u.panel, u.ink);
        // Le nom, et sa difficulté en points. L'ardue a deux lignes de règle : tout remonte un peu, au-dessus du bouton.
        let haut = if v == 2 { 41.0 } else { 44.0 };
        let x = r.x + 206.0;
        let nom = tr(ctx.lang, nom_version(v));
        let s = fit_size(f, nom, 42.0, 260.0);
        draw_text_left(f, nom, x, r.y + haut + dy, s, u.ink);
        let fin = x + text_size(f, nom, s).x + 26.0;
        for k in 0..3u8 {
            draw_circle(fin + k as f32 * 22.0, r.y + haut + 2.0 + dy, 7.0, if k <= v { u.accent } else { alpha(u.ink, 0.16) });
        }
        let regle = if v == 2 { fill(tr(ctx.lang, T::CondArdue), &[&fmt_time(temps_vise(skill, 2, &ctx.versions[skill.index()][i][1]))]) } else { tr(ctx.lang, T::CondFinir).to_string() };
        let large = r.right() - 28.0 - x;
        match regle.rsplit_once(", ") {
            // L'ardue : ce qu'il faut éviter, puis le temps, chacun sur sa ligne.
            Some((sans, temps)) if v == 2 => {
                let sans = format!("{sans},");
                let s = fit_size(f, &sans, 27.0, large).min(fit_size(f, temps, 27.0, large));
                draw_text_left(f, &sans, x, r.y + 77.0 + dy, s, alpha(u.ink, 0.85));
                draw_text_left(f, temps, x, r.y + 105.0 + dy, s, alpha(u.ink, 0.85));
            }
            _ => {
                draw_text_left(f, &regle, x, r.y + 92.0 + dy, fit_size(f, &regle, 30.0, large), alpha(u.ink, 0.85));
            }
        }
        // Le meilleur temps, ou « Gagnée » quand elle l'a été par une version plus dure.
        let best = ctx.save.version_best(skill, i, v);
        let bouton = Rect::new(r.right() - 224.0, r.y + 128.0 + dy, 200.0, 66.0);
        if gagnee {
            icon_check(vec2(x + 12.0, bouton.center().y - 4.0), 15.0, rgb(46, 160, 90));
        }
        let etat = if best > 0 { fmt_time(best) } else if gagnee { tr(ctx.lang, T::BoiteGagnee).to_string() } else { String::new() };
        let xe = if gagnee { x + 38.0 } else { x };
        draw_text_left(f, &etat, xe, bouton.center().y - 4.0, fit_size(f, &etat, 30.0, bouton.x - 12.0 - xe), alpha(u.ink, 0.8));
        let mot = if en_cours == Some(v) { T::Resume } else if best > 0 { T::Replay } else { T::Play };
        let fort = v == vedette && !(n == 3);
        button_face(bouton, if fort { u.accent } else { shade(u.panel, 0.93) }, p, 24.0);
        let mot = tr(ctx.lang, mot);
        text_c(f, mot, bouton.center().x, bouton.center().y - 5.0 + button_content_dy(p) * 0.4, fit_size(f, mot, 31.0, bouton.w - 24.0), if fort { u.on_accent } else { u.ink });
    }
    let y = carte_version(2).bottom() + 22.0;
    if ctx.save.auto_cross {
        // Le réglage qui empêche de gagner se dit avant de jouer.
        let txt = tr(ctx.lang, T::BoitesAuto);
        let r = Rect::new(36.0, y + 4.0, V_W - 72.0, 72.0);
        rrect(r.x, r.y, r.w, r.h, 24.0, rgb(255, 232, 214));
        icon_wand(vec2(r.x + 42.0, r.center().y), 18.0, rgb(150, 70, 30));
        draw_text_left(f, txt, r.x + 78.0, r.center().y - 2.0, fit_size(f, txt, 28.0, r.w - 100.0), rgb(140, 60, 24));
    } else {
        text_wrap_c(f, tr(ctx.lang, T::VersionsAussi), V_W * 0.5, y, 26.0, V_W - 120.0, alpha(u.ink, 0.7));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_version_donne_ses_boites() {
        for p in [false, true] {
            assert_eq!(gagnees(0, false, p, false), 1);
            assert_eq!(gagnees(0, true, p, false), 1, "la normale ne donne que la menthe, même vite");
            assert_eq!(gagnees(1, false, p, false), 2);
            assert_eq!(gagnees(1, true, p, false), 2, "la corsée ne demande ni temps ni grille propre");
        }
        for v in 0..3 {
            assert_eq!(gagnees(v, true, true, true), 0, "croix automatiques : aucune boîte");
        }
    }

    /// La dorée : dans les temps, sans erreur et sans indice. Sinon les deux pastel, et la phrase de fin dit pourquoi.
    #[test]
    fn la_doree_demande_ni_erreur_ni_indice() {
        let fin = |a_l_heure: bool, erreurs: u32, indices: u32| {
            let p = propre(erreurs, indices);
            (gagnees(2, a_l_heure, p, false), manque(a_l_heure, p))
        };
        assert_eq!(fin(true, 0, 0), (3, None));
        assert_eq!(fin(true, 1, 0), (2, Some(T::DoreePropre)), "une erreur, à l'heure");
        assert_eq!(fin(true, 0, 1), (2, Some(T::DoreePropre)), "un indice, payé par une ampoule ou par un cœur");
        assert_eq!(fin(false, 0, 0), (2, Some(T::TropTard)));
        assert_eq!(fin(false, 2, 1), (2, Some(T::DoreeTout)));
    }

    /// La carte coupe la règle de l'ardue à sa dernière virgule : il en faut une dans chaque langue, avant le temps.
    #[test]
    fn la_regle_de_l_ardue_se_coupe_en_deux() {
        for l in crate::i18n::Lang::ALL {
            let (sans, temps) = tr(l, T::CondArdue).rsplit_once(", ").unwrap();
            assert!(!sans.contains("{}") && temps.contains("{}"), "{sans} / {temps}");
        }
    }

    /// Difficile 4 : 73 secondes gagnent la dorée, 74 non.
    #[test]
    fn la_doree_se_gagne_a_la_seconde_pres() {
        let l = &regions::versions::load()[Skill::Hard.index()][3][1];
        let boites = |secs: u32| gagnees(2, secs <= temps_vise(Skill::Hard, 2, l), true, false);
        assert_eq!((boites(73), boites(74)), (3, 2));
    }

    #[test]
    fn partout_sauf_lucifer() {
        for s in Skill::ALL {
            assert_eq!(concerne(s), s != Skill::Lucifer);
        }
    }

    /// Une pastel dure moins de 1,4 s, la dorée moins de 2,1 s, et un toucher finit tout.
    #[test]
    fn les_ouvertures_sont_courtes_et_se_passent() {
        for (b, max) in [(1u8, 1.4f32), (2, 1.4), (3, 2.1)] {
            let objet = Motif { l: 1.0, h: 1.0, dessin: |_, _| {}, encre: BLACK, nom: String::new(), pluriel: false };
            let mut o = Ouverture::new(b, 0, 3, objet, vec![0, 2, 4, 1, 3], false, false);
            assert!(!o.finie(0.0));
            assert!(o.finie(max), "la boîte {b} est trop longue");
            let h = o.temps();
            assert!(h.couvercle >= h.ruban + noeud::DUREE, "le couvercle de la boîte {b} part avant la fin du ruban");
            o.passe(0.1);
            assert!(o.finie(0.1));
        }
    }
}
