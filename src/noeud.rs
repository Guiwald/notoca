//! Le ruban qui ferme une boîte : une bande de tissu, un nœud à deux boucles et ses deux bouts. Il s'enlève : on tire
//! le bout gauche, les boucles rentrent dans le nœud, le nœud lâche, puis la bande glisse et s'en va en ondulant.
//!
//! Le tissu est une seule bande sur un seul chemin : le long de la boîte jusqu'au nœud, puis dehors. L'enlever, c'est
//! la faire avancer sur ce chemin ; rien ne se coupe et rien ne saute d'une image à l'autre.

use macroquad::prelude::*;

use crate::anim::part;
use crate::gfx::alpha;
use crate::plume::*;

/// Le temps qu'il faut pour l'enlever, et le moment où le nœud lâche.
pub const DUREE: f32 = 0.46;
pub const LACHE: f32 = 0.18;

pub struct Ruban {
    /// Le milieu du nœud, dans le repère de la boîte (l'origine est le milieu de son pied).
    pub noeud: Vec2,
    /// La taille du nœud, et la demi-largeur de la bande.
    pub g: f32,
    pub l: f32,
    pub tissu: Tissu,
    /// Les bouts de la bande sur la boîte, chacun tout droit depuis le nœud. Le premier part avec le bout tiré.
    pub bouts: &'static [(f32, f32)],
    /// Le chemin de sortie, depuis le nœud.
    pub sortie: &'static [(f32, f32)],
}

/// Doux au départ et à l'arrivée.
fn doux(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

/// Le point à la distance `d` du début d'une ligne ; au-delà, elle continue tout droit.
fn le_long(q: &[Vec2], mut d: f32) -> Vec2 {
    for w in q.windows(2) {
        let l = w[0].distance(w[1]);
        if d <= l && l > 0.0 {
            return w[0].lerp(w[1], d / l);
        }
        d -= l;
    }
    let n = q.len();
    q[n - 1] + (q[n - 1] - q[n - 2]).normalize_or_zero() * d
}

fn longueur(q: &[Vec2]) -> f32 {
    q.windows(2).map(|w| w[0].distance(w[1])).sum()
}

impl Ruban {
    /// Le ruban, `r` secondes après qu'on a commencé à le tirer (négatif : bien fermé).
    pub fn dessine(&self, p: &Plume, r: f32) {
        if r >= DUREE {
            return;
        }
        let r = r.max(0.0);
        let p = &p.va(self.noeud.x, self.noeud.y);
        let sortie = courbe(self.sortie);
        let pend = |s: f32| -> Vec<Vec2> { courbe(&[(0.0, 2.0), (s * 13.0, 17.0), (s * 19.0, 33.0), (s * 31.0, 46.0)]).into_iter().map(|v| v * self.g).collect() };
        let (gauche, droite) = (pend(-1.0), pend(1.0));
        let repos = longueur(&gauche);
        let loin = longueur(&sortie);
        // Le bout tiré avance tout du long. L'autre extrémité ne part que quand le nœud a lâché.
        let tete = repos + (loin - repos) * doux(part(r, 0.0, DUREE * 0.96));
        let tendu = doux(part(r, 0.0, 0.15));
        let grand = self.bouts.iter().map(|&(x, y)| vec2(x, y).length()).fold(0.0, f32::max);
        let glisse = (grand + loin - 105.0) * part(r, LACHE, DUREE - LACHE).powf(1.3);
        // Il s'efface dehors, en s'amincissant.
        let reste = 1.0 - part(r, DUREE - 0.085, 0.085);
        let dehors = |s: f32| -> Vec2 {
            let q = le_long(&gauche, s).lerp(le_long(&sortie, s), tendu);
            let t = (le_long(&sortie, s + 2.0) - le_long(&sortie, s)).normalize_or_zero();
            q + vec2(-t.y, t.x) * 13.0 * doux(part(s, 12.0, 90.0)) * tendu * onde(s, r).sin()
        };
        for (k, &(x, y)) in self.bouts.iter().enumerate().rev() {
            let (b, long) = (vec2(x, y), vec2(x, y).length());
            // L'extrémité de ce bout : négative sur la boîte, positive dehors.
            let fin = if glisse < grand { -long * (1.0 - glisse / grand) } else { glisse - grand };
            // Le premier bout ne fait qu'un avec le bout tiré ; les autres disparaissent sous lui, au nœud.
            let tete = if k == 0 { tete } else { 10.0 * (1.0 - glisse / grand) };
            if tete - fin < 4.0 {
                continue;
            }
            let point = |s: f32| if s < 0.0 { b * (-s / long) } else { dehors(s) };
            let arrondi = 15.0;
            let n = ((tete - fin) / 5.0).ceil() as usize;
            let plis: Vec<Pli> = (0..=n)
                .map(|i| {
                    let s = tete + (fin - tete) * i as f32 / n as f32;
                    // Le virage au nœud, arrondi.
                    let q = if s.abs() < arrondi {
                        let u = (s + arrondi) / (2.0 * arrondi);
                        let (a, c) = (point(-arrondi), point(arrondi));
                        a.lerp(Vec2::ZERO, u).lerp(Vec2::ZERO.lerp(c, u), u)
                    } else {
                        point(s)
                    };
                    let vague = tendu * part(s, 5.0, 60.0);
                    let o = onde(s, r).cos();
                    let creux = 1.0 - 0.7 * (1.0 - part(s.abs(), 8.0 * self.g, 30.0 * self.g)) * (1.0 - part(r, LACHE, 0.06));
                    Pli {
                        p: q,
                        l: self.l * (1.0 - 0.14 * part(s, 0.0, 20.0)) * (1.0 - 0.24 * vague * (0.5 - 0.5 * o)) * (0.45 + 0.55 * reste),
                        jour: creux * (1.0 - vague * (0.5 - 0.5 * o)),
                    }
                })
                .collect();
            p.etoffe(&plis, &self.tissu, k == 0, reste);
        }
        // L'autre bout remonte dans le nœud, avec sa boucle.
        let rentre = |retard: f32| part(r, retard, LACHE - 0.035).powf(1.3);
        let d = repos * 0.9 * (1.0 - rentre(0.035));
        if d > 6.0 {
            let n = 10;
            let plis: Vec<Pli> = (0..=n)
                .map(|i| {
                    let s = d * (1.0 - i as f32 / n as f32);
                    Pli { p: le_long(&droite, s), l: self.l * 0.86, jour: 0.35 + 0.65 * part(s, 8.0 * self.g, 30.0 * self.g) }
                })
                .collect();
            p.etoffe(&plis, &self.tissu, true, 1.0);
        }
        boucles(&p.echelle(self.g), &self.tissu, [rentre(0.0), rentre(0.035)]);
        // Le nœud se serre un peu, puis s'aplatit et se fond dans la bande.
        let k = part(r, LACHE - 0.01, 0.06);
        if k < 1.0 {
            let serre = 1.0 - 0.13 * (std::f32::consts::PI * part(r, 0.05, LACHE - 0.06)).sin();
            let plat = self.l / (13.0 * self.g);
            let c = dehors(14.0 * k);
            let mut q = p.va(c.x * k, c.y * k).echelle(self.g).plie(Vec2::ZERO, 0.0, serre * (1.0 + 0.35 * k), serre + (0.8 * plat - 1.0) * k);
            q.encre = alpha(q.encre, 1.0 - k);
            coeur(&q, &self.tissu, 1.0 - k);
        }
    }
}

/// L'ondulation : elle court le long du tissu, vers le bout tiré.
fn onde(s: f32, r: f32) -> f32 {
    s / 104.0 * std::f32::consts::TAU - r * 21.0 + 0.6
}

/// Les deux boucles, autour du milieu du nœud ; `k` : de combien chacune est rentrée (gauche, droite).
fn boucles(p: &Plume, t: &Tissu, k: [f32; 2]) {
    for (s, k) in [(-1.0f32, k[0]), (1.0, k[1])] {
        if k >= 0.9 {
            continue;
        }
        let q = p.plie(vec2(s * 3.0, 0.0), 0.0, 1.0 - k, 1.0 - 0.6 * k);
        q.forme(&lisse(&[(s * 5.0, 7.0), (s * 16.0, -21.0), (s * 42.0, -37.0), (s * 60.0, -25.0), (s * 54.0, -3.0), (s * 28.0, 7.0)]), t.clair, t.milieu());
        // Le creux de la boucle, et son reflet.
        q.plein(&lisse(&[(s * 15.0, -2.0), (s * 25.0, -15.0), (s * 40.0, -20.0), (s * 46.0, -13.0), (s * 38.0, -4.0), (s * 26.0, 0.0)]), t.ombre, t.ombre);
        q.ligne(&courbe(&[(s * 22.0, -23.0), (s * 33.0, -29.0), (s * 44.0, -30.0)]), 4.0, WHITE);
    }
}

/// Le cœur du nœud.
fn coeur(p: &Plume, t: &Tissu, a: f32) {
    p.forme(&arrondi(-13.0, -13.0, 26.0, 26.0, 9.0), alpha(t.clair, a), alpha(t.milieu(), a));
    p.ligne(&courbe(&[(-6.0, -5.0), (-1.0, -7.0), (5.0, -6.0)]), 3.5, alpha(WHITE, a));
}

/// Le nœud seul, fermé : la silhouette de la boîte lilas.
pub fn seul(p: &Plume, t: &Tissu) {
    boucles(p, t, [0.0; 2]);
    coeur(p, t, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_chemin_se_parcourt_a_vitesse_constante() {
        let q = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 20.0)]);
        assert_eq!(longueur(&q), 30.0);
        assert_eq!(le_long(&q, 0.0), vec2(0.0, 0.0));
        assert_eq!(le_long(&q, 15.0), vec2(10.0, 5.0));
        assert_eq!(le_long(&q, 35.0), vec2(10.0, 25.0), "au-delà, tout droit");
    }
}
