//! Les tableaux : un par chapitre de dix niveaux. Chaque tableau tient dans son fichier (son décor, ses dix objets,
//! leurs places) et se décrit par une [`Scene`]. Ici, ce qui leur est commun : les quatre états d'un objet, son
//! arrivée, sa lueur, ses éclats, et le cadre.
//!
//! Pas gagné : une silhouette en pointillés. Boîte menthe : l'objet arrive, en esquisse. Boîte lilas : il prend ses
//! couleurs. Boîte dorée : il s'anime et brille. Trente boîtes : une surprise, que rien n'annonce.

pub mod banquise;
pub mod bivouac;
pub mod chalet;
pub mod chateau;
pub mod coffre;
pub mod ferme;
pub mod fete;
pub mod gouter;
pub mod jungle;
pub mod kiosque;
pub mod machines;
pub mod noms;
pub mod outils;
pub mod petit_moulin;
pub mod pirates;
pub mod plage;
pub mod port;
pub mod recif;
pub mod savane;
pub mod sorciere;
pub mod sous_bois;
pub mod toits;

use macroquad::prelude::*;

use crate::anim::{part, ressort, sort};
use crate::gfx::*;
use crate::plume::{arrondi, arrondi4, courbe, eclat, ellipse, hex, poly, remplis, ruban, terrain, Mode, Plume};

/// La scène va de (0, 0) à (L, H), dans son propre repère.
pub const L: f32 = 648.0;
pub const H: f32 = 800.0;

/// Les vingt tableaux, dans l'ordre du jeu : cinq par campagne (Facile, Moyen, Difficile, Expert), un par dizaine de
/// niveaux. `None` : pas encore dessiné.
pub static TABLEAUX: [Option<&'static Scene>; 20] = [
    // Facile : Le Petit Moulin, Le Goûter, La Plage, La Ferme, Le Coffre à jouets.
    Some(&petit_moulin::SCENE),
    Some(&gouter::SCENE),
    Some(&plage::SCENE),
    Some(&ferme::SCENE),
    Some(&coffre::SCENE),
    // Moyen : Le Bivouac, Le Récif, Le Sous-bois, L'Hiver au chalet, La Fête foraine.
    Some(&bivouac::SCENE),
    Some(&recif::SCENE),
    Some(&sous_bois::SCENE),
    Some(&chalet::SCENE),
    Some(&fete::SCENE),
    // Difficile : Le Port, La Savane, Le Kiosque à musique, Les Toits de la ville, La Banquise.
    Some(&port::SCENE),
    Some(&savane::SCENE),
    Some(&kiosque::SCENE),
    Some(&toits::SCENE),
    Some(&banquise::SCENE),
    // Expert : L'Île aux pirates, La Jungle perdue, Le Château fort, L'Antre de la sorcière, Les Machines volantes.
    Some(&pirates::SCENE),
    Some(&jungle::SCENE),
    Some(&chateau::SCENE),
    Some(&sorciere::SCENE),
    Some(&machines::SCENE),
];

/// Où se tient un objet : cela décide de son ombre et de la couleur de sa silhouette.
#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    /// Posé : une ombre au pied.
    Sol,
    /// En l'air, dans l'eau, au mur : pas d'ombre.
    Air,
}

pub struct Objet {
    /// En français ; les autres langues sont dans `noms.rs`.
    pub nom: &'static str,
    /// « Les moufles arrivent », et non « arrive ».
    pub pluriel: bool,
    /// Sa largeur et sa hauteur au repos, dans son propre repère : l'origine est le milieu du pied, les hauteurs sont
    /// négatives.
    pub l: f32,
    pub h: f32,
    /// Son pied dans la scène, et son échelle.
    pub x: f32,
    pub y: f32,
    pub g: f32,
    pub pose: Pose,
    /// Où écrire le numéro du niveau dans la silhouette.
    pub numero: (f32, f32),
    /// `vie` : l'heure, quand l'objet bouge (boîte dorée) ; sinon il pose.
    pub dessin: fn(&Plume, Option<f32>),
}

/// Un tableau. Le décor et le premier plan reçoivent une plume dont le repère est celui de la scène.
pub struct Scene {
    pub nom: &'static str,
    /// Dans l'ordre des niveaux.
    pub objets: [Objet; 10],
    /// Du fond vers l'avant.
    pub ordre: [usize; 10],
    /// Le fond et le bord des silhouettes : posées, puis en l'air.
    pub vide: [(u32, u32); 2],
    /// Le trait des dessins.
    pub encre: u32,
    pub ombre: (u32, f32),
    pub decor: fn(&Plume, &Etat),
    pub devant: fn(&Plume, &Etat),
}

/// Où en est un tableau.
#[derive(Clone)]
pub struct Etat {
    pub t: f32,
    /// Les boîtes de chaque niveau (0 à 3), celles d'avant, et depuis combien de secondes elles ont changé.
    pub boites: [u8; 10],
    pub avant: [u8; 10],
    pub depuis: [f32; 10],
    /// Animations réduites.
    pub calme: bool,
    /// Combien de niveaux de la campagne précèdent ce tableau : ses silhouettes comptent à partir du suivant.
    pub premier: usize,
}

/// Le décalage de l'horloge de l'objet `i` : ils ne bougent pas tous ensemble.
pub fn phase(i: usize) -> f32 {
    i as f32 * 1.37
}

const LONGTEMPS: f32 = 1000.0;

impl Etat {
    pub fn new(boites: [u8; 10], t: f32, calme: bool) -> Etat {
        Etat { t, boites, avant: boites, depuis: [LONGTEMPS; 10], calme, premier: 0 }
    }

    pub fn gagne(&mut self, i: usize, n: u8) {
        self.avant[i] = self.boites[i];
        self.boites[i] = n;
        self.depuis[i] = 0.0;
    }

    pub fn avance(&mut self, dt: f32) {
        self.t += dt;
        for d in &mut self.depuis {
            *d = (*d + dt).min(LONGTEMPS);
        }
    }

    pub fn total(&self) -> u32 {
        self.boites.iter().map(|&b| b as u32).sum()
    }

    /// L'heure du décor : il ne bouge pas quand les animations sont réduites.
    pub fn heure(&self) -> f32 {
        if self.calme { 0.0 } else { self.t }
    }

    /// La surprise du tableau fini : de 0 (rien) à 1 (toute là).
    pub fn surprise(&self) -> f32 {
        if self.total() < 30 {
            return 0.0;
        }
        let k = self.depuis.iter().copied().fold(f32::MAX, f32::min);
        if self.calme { 1.0 } else { sort(part(k, 0.5, 1.6)) }
    }
}

impl Scene {
    /// Le rectangle d'un objet dans la scène.
    pub fn zone(&self, i: usize) -> Rect {
        let o = &self.objets[i];
        Rect::new(o.x - o.l * o.g * 0.5, o.y - o.h * o.g, o.l * o.g, o.h * o.g + 6.0)
    }

    /// Toute la scène, dont le coin est en `c`, à l'échelle `g`. `vue` : la partie du repère que montre l'écran ; rien
    /// ne se dessine hors du cadre.
    pub fn dessine(&self, f: &Font, c: Vec2, g: f32, e: &Etat, vue: Rect) {
        let k = screen_width() * screen_dpi_scale() / vue.w;
        let px = |v: f32| (v * k).round() as i32;
        let clip = (px(c.x - vue.x), px(c.y - vue.y), px(L * g), px(H * g));
        unsafe { get_internal_gl().quad_gl.scissor(Some(clip)) };
        let p = outils::plume(c, g, Mode::Peint(1.0), self.encre);
        (self.decor)(&p, e);
        for i in self.ordre {
            self.objet(f, c, g, e, i);
        }
        (self.devant)(&p, e);
        unsafe { get_internal_gl().quad_gl.scissor(None) };
    }

    fn objet(&self, f: &Font, c: Vec2, g: f32, e: &Etat, i: usize) {
        let o = &self.objets[i];
        let (pied, go) = (c + vec2(o.x, o.y) * g, o.g * g);
        let k = e.depuis[i];
        let (boites, avant) = (e.boites[i].min(3), e.avant[i]);
        // L'objet qu'on vient de gagner change sous les yeux.
        let neuf = k < 1.5 && boites > avant && !e.calme;
        let coul = if neuf && boites >= 2 && avant < 2 { sort(part(k, 0.05, 0.7)) } else { 1.0 };
        let rebond = if neuf { 0.2 * ressort(k, 0.32, 260.0) } else { 0.0 };
        dessine_objet(f, o, i, pied, go, boites, coul, rebond, e, self);
        if neuf && k < 0.8 {
            let m = pied - vec2(0.0, o.h * go * 0.5);
            let r = o.h.max(o.l) * go * 0.5;
            for j in 0..12 {
                let a = j as f32 / 12.0 * std::f32::consts::TAU + 0.2;
                let q = sort(part(k, 0.0, 0.7));
                eclat(m + vec2(a.cos(), a.sin()) * (r * 0.6 + 70.0 * q * g), (13.0 * (1.0 - q) + 2.0) * g, if j % 2 == 0 { hex(0xFFD45E) } else { WHITE });
            }
        }
    }
}

/// Un objet dans l'un de ses quatre états.
#[allow(clippy::too_many_arguments)]
pub fn dessine_objet(f: &Font, o: &Objet, i: usize, pied: Vec2, g: f32, boites: u8, coul: f32, rebond: f32, e: &Etat, s: &Scene) {
    let phase = phase(i);
    let vie = (boites >= 3 && !e.calme).then_some(e.t + phase);
    let plume = |mode: Mode| outils::plume(pied, g, mode, s.encre).plie(Vec2::ZERO, 0.0, 1.0 + 0.5 * rebond, 1.0 - rebond);
    if boites == 0 {
        let (fond, bord) = s.vide[(o.pose == Pose::Air) as usize];
        let ep = 7.0 * g / o.g;
        (o.dessin)(&plume(Mode::Contour { ep, col: hex(bord), tirets: true }), None);
        (o.dessin)(&plume(Mode::Aplat(hex(fond))), None);
        // Le numéro du niveau, cerné du fond pour rester lisible sur une forme étroite.
        let (n, m, u) = ((e.premier + i + 1).to_string(), pied + vec2(o.numero.0, o.numero.1) * g, g / o.g);
        for k in 0..12 {
            let d = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 12.0) * 3.2 * u;
            text_c(f, &n, m.x + d.x, m.y + d.y, 33.0 * u, hex(fond));
        }
        text_c(f, &n, m.x, m.y, 33.0 * u, hex(bord));
        return;
    }
    if o.pose == Pose::Sol {
        draw_ellipse(pied.x, pied.y - 1.0, o.l * g * 0.42, 9.0 * g / o.g, 0.0, alpha(hex(s.ombre.0), s.ombre.1));
    }
    if boites >= 3 {
        let k = if e.calme { 0.5 } else { 0.5 + 0.5 * (e.t * 1.7 + phase).sin() };
        (o.dessin)(&plume(Mode::Contour { ep: (13.0 + 4.0 * k) * g / o.g, col: mix(hex(0xFFE28A), hex(0xFFF4C8), k), tirets: false }), vie);
    }
    (o.dessin)(&plume(Mode::Peint(if boites == 1 { 0.0 } else { coul })), vie);
    if boites >= 3 {
        eclats(pied, o, g, e.t + phase, e.calme);
    }
}

/// Les éclats d'un objet doré, chacun à son tour, sur son bord : jamais au milieu, où sont les visages.
fn eclats(pied: Vec2, o: &Objet, g: f32, t: f32, calme: bool) {
    for (k, (x, y, r)) in [(-0.46, 0.72, 13.0), (0.5, 0.9, 15.0), (0.44, 0.34, 11.0), (-0.3, 1.02, 10.0), (-0.48, 0.3, 12.0)].into_iter().enumerate() {
        let u = (t * 0.42 + k as f32 * 0.2).fract();
        let e = match (calme, k) {
            (true, 0..=2) => 0.8,
            (true, _) => 0.0,
            (false, _) if u < 0.4167 => (u * std::f32::consts::PI * 2.4).sin(),
            _ => 0.0,
        };
        if e > 0.05 {
            let (c, r) = (pied + vec2(x * o.l * g, -y * o.h * g), r * g / o.g);
            eclat(c, (r + 3.0 * g / o.g) * e, alpha(hex(0xF2A93B), 0.55));
            eclat(c, r * e, hex(0xFFF3B0));
        }
    }
}

/// Le cadre blanc d'une image encadrée, sous la scène ; `coins` se dessine par-dessus.
pub fn cadre(c: Vec2, g: f32) {
    let (l, h) = (L * g, H * g);
    rrect(c.x - 10.0 * g, c.y - 2.0 * g, l + 20.0 * g, h + 20.0 * g, 34.0 * g, Color::new(0.0, 0.0, 0.1, 0.14));
    rrect(c.x - 10.0 * g, c.y - 10.0 * g, l + 20.0 * g, h + 20.0 * g, 34.0 * g, WHITE);
}

/// Le bord du cadre et ses quatre coins arrondis, pris dans le blanc : rien de la scène n'en dépasse.
pub fn coins(c: Vec2, g: f32) {
    let (r, l, h) = (26.0 * g, L * g, H * g);
    let (x1, y1) = (c.x + l, c.y + h);
    for (x, y, sx, sy) in [(c.x, c.y, 1.0, 1.0), (x1, c.y, -1.0, 1.0), (c.x, y1, 1.0, -1.0), (x1, y1, -1.0, -1.0)] {
        let coin = vec2(x - sx, y - sy);
        let m = vec2(x + sx * r, y + sy * r);
        let p = |k: i32| {
            let a = std::f32::consts::FRAC_PI_2 * k as f32 / 10.0;
            m - vec2(sx * a.cos(), sy * a.sin()) * r
        };
        for k in 0..10 {
            draw_triangle(coin, p(k), p(k + 1), WHITE);
        }
        draw_triangle(coin, p(0), vec2(x - sx, y + sy * r), WHITE);
        draw_triangle(coin, p(10), vec2(x + sx * r, y - sy), WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenes() -> Vec<&'static Scene> {
        TABLEAUX.iter().flatten().copied().collect()
    }

    /// Du fond vers l'avant, chaque objet une fois et une seule.
    #[test]
    fn chaque_objet_a_sa_place() {
        for s in scenes() {
            let mut o = s.ordre;
            o.sort_unstable();
            assert_eq!(o, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9], "{}", s.nom);
            for i in 0..10 {
                let z = s.zone(i);
                assert!(z.x > -8.0 && z.right() < L + 8.0 && z.y > -8.0 && z.bottom() < H + 8.0, "{} : {} sort du cadre", s.nom, s.objets[i].nom);
            }
        }
    }

    /// « Les » au pluriel, et lui seul.
    #[test]
    fn le_pluriel_suit_le_nom() {
        for o in scenes().iter().flat_map(|s| &s.objets) {
            assert_eq!(o.pluriel, o.nom.starts_with("Les "), "{}", o.nom);
        }
    }

    /// Aucun objet deux fois, d'un tableau à l'autre.
    #[test]
    fn pas_deux_fois_le_meme_objet() {
        let mut noms: Vec<&str> = scenes().iter().flat_map(|s| s.objets.iter().map(|o| o.nom)).collect();
        let n = noms.len();
        noms.sort_unstable();
        noms.dedup();
        assert_eq!(noms.len(), n);
    }

    /// Un objet qu'on ne voit pas ne se touche pas : personne n'en cache un autre à plus de la moitié.
    #[test]
    fn aucun_objet_cache() {
        for s in scenes() {
            for (k, &i) in s.ordre.iter().enumerate() {
                let z = s.zone(i);
                for &j in &s.ordre[k + 1..] {
                    if let Some(c) = z.intersect(s.zone(j)) {
                        assert!(c.w * c.h < 0.5 * z.w * z.h, "{} : {} cache {}", s.nom, s.objets[j].nom, s.objets[i].nom);
                    }
                }
            }
        }
    }

    /// La découpe d'une forme creuse couvre exactement son aire.
    #[test]
    fn la_decoupe_couvre_la_forme() {
        let q = outils::croissant(0.0, 0.0, 60.0, vec2(26.0, -8.0), 48.0);
        let aire = |t: &[Vec2]| (0..t.len()).map(|i| t[i].perp_dot(t[(i + 1) % t.len()])).sum::<f32>() * 0.5;
        let total: f32 = outils::oreilles(&q).chunks(3).map(|t| aire(&[q[t[0] as usize], q[t[1] as usize], q[t[2] as usize]]).abs()).sum();
        assert!((total - aire(&q).abs()).abs() < 1.0, "{total} contre {}", aire(&q));
    }
}
