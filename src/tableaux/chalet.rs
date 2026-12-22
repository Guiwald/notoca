//! « L'Hiver au chalet » : la montagne sous la neige, un bel après-midi qui finit. La surprise : la neige se met à
//! tomber, et les fenêtres du chalet s'allument.

use macroquad::prelude::*;

use super::outils::*;
use super::*;

pub const SCENE: Scene = Scene {
    nom: "L'Hiver au chalet",
    objets: [
        Objet { nom: "Les moufles", pluriel: true, l: 158.0, h: 148.0, x: 558.0, y: 184.0, g: 0.96, pose: Pose::Air, numero: (-36.0, -34.0), dessin: moufles },
        Objet { nom: "La luge", pluriel: false, l: 232.0, h: 112.0, x: 285.0, y: 788.0, g: 0.9, pose: Pose::Sol, numero: (8.0, -56.0), dessin: luge },
        Objet { nom: "Les skis", pluriel: true, l: 116.0, h: 212.0, x: 366.0, y: 490.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -13.0), dessin: skis },
        Objet { nom: "Les patins à glace", pluriel: true, l: 164.0, h: 122.0, x: 89.0, y: 768.0, g: 0.92, pose: Pose::Sol, numero: (0.0, -54.0), dessin: patins },
        Objet { nom: "Le rouge-gorge", pluriel: false, l: 126.0, h: 146.0, x: 574.0, y: 786.0, g: 0.94, pose: Pose::Sol, numero: (2.0, -104.0), dessin: rouge_gorge },
        Objet { nom: "Le bonhomme de neige", pluriel: false, l: 176.0, h: 246.0, x: 243.0, y: 652.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -50.0), dessin: bonhomme },
        Objet { nom: "La marmotte", pluriel: false, l: 134.0, h: 158.0, x: 462.0, y: 787.0, g: 0.92, pose: Pose::Sol, numero: (-14.0, -44.0), dessin: marmotte },
        Objet { nom: "Le sapin décoré", pluriel: false, l: 164.0, h: 304.0, x: 93.0, y: 626.0, g: 1.0, pose: Pose::Sol, numero: (0.0, -90.0), dessin: sapin_decore },
        Objet { nom: "Le chasse-neige", pluriel: false, l: 300.0, h: 188.0, x: 488.0, y: 622.0, g: 1.0, pose: Pose::Sol, numero: (36.0, -70.0), dessin: chasse_neige },
        Objet { nom: "Le téléphérique", pluriel: false, l: 222.0, h: 252.0, x: 167.0, y: 284.0, g: 1.0, pose: Pose::Air, numero: (5.0, -40.0), dessin: telepherique },
    ],
    ordre: [9, 0, 2, 7, 8, 5, 3, 6, 4, 1],
    vide: [(0xB8C6E9, 0x5468A4), (0xE2EBF8, 0x5F76B0)],
    encre: 0x34406A,
    ombre: (0x5A74B4, 0.28),
    decor,
    devant,
};

// ---------------------------------------------------------------------------------------------------
// Quelques outils de plus
// ---------------------------------------------------------------------------------------------------

/// Beaucoup de petites formes envoyées d'un coup : les sapins, les flocons, les aiguilles. Le lot part au plus tard quand
/// on le quitte.
struct Lot<'a>(&'a Plume, Vec<Vertex>, Vec<u16>);

impl Drop for Lot<'_> {
    fn drop(&mut self) {
        self.envoie();
    }
}

impl Lot<'_> {
    fn new(p: &Plume) -> Lot<'_> {
        Lot(p, Vec::new(), Vec::new())
    }

    /// Des sommets et leurs triangles, comptés depuis le premier ; faute de place, ce qui est prêt part d'abord.
    fn ajoute(&mut self, v: &[(Vec2, Color)], i: impl IntoIterator<Item = usize>) {
        if self.1.len() + v.len() > 9000 || self.2.len() > 4500 {
            self.envoie();
        }
        let (p, k) = (self.0, self.1.len());
        self.1.extend(v.iter().map(|&(q, c)| (p.p(q.x, q.y), p.teinte(c))).map(|(q, c)| Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, c)));
        self.2.extend(i.into_iter().map(|i| (k + i) as u16));
    }

    /// Une forme remplie autour de son milieu, en dégradé vertical.
    fn forme(&mut self, q: &[Vec2], haut: Color, bas: Color) {
        let n = q.len();
        let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.y), b.max(v.y)));
        let m = q.iter().fold(Vec2::ZERO, |a, b| a + *b) / n as f32;
        let v: Vec<_> = std::iter::once(&m).chain(q).map(|&v| (v, mix(haut, bas, (v.y - lo) / (hi - lo).max(0.01)))).collect();
        self.ajoute(&v, (0..n).flat_map(|i| [0, 1 + i, 1 + (i + 1) % n]));
    }

    fn point(&mut self, x: f32, y: f32, r: f32, c: Color) {
        self.forme(&ellipse(x, y, r, r, 0.0, 12), c, c);
    }

    /// Une tache ronde qui s'éteint vers son bord ; pleine jusqu'à `net` de son rayon.
    fn flou(&mut self, x: f32, y: f32, rx: f32, ry: f32, net: f32, c: Color) {
        let tour = |k: f32, c: Color| ellipse(x, y, rx * k, ry * k, 0.0, 10).into_iter().map(move |v| (v, c));
        let v: Vec<_> = std::iter::once((vec2(x, y), c)).chain(tour(net, c)).chain(tour(1.0, alpha(c, 0.0))).collect();
        self.ajoute(&v, (0..10).map(|j| (1 + j, 1 + (j + 1) % 10)).flat_map(|(a, b)| [0, a, b, a, b, a + 10, b, b + 10, a + 10]));
    }

    /// Un trait droit, de l'épaisseur `ea` à l'épaisseur `eb`.
    fn trait_droit(&mut self, a: Vec2, b: Vec2, ea: f32, eb: f32, ca: Color, cb: Color) {
        let n = (b - a).perp().normalize_or_zero() * 0.5;
        self.ajoute(&[(a - n * ea, ca), (a + n * ea, ca), (b + n * eb, cb), (b - n * eb, cb)], [0, 1, 2, 0, 2, 3]);
    }

    /// Un petit V, la pointe en (x, y) : une maille, une plume, des aiguilles.
    fn chevron(&mut self, x: f32, y: f32, l: f32, h: f32, ep: f32, c: Color) {
        for d in [-l, l] {
            self.trait_droit(vec2(x + d, y - h), vec2(x - d * 0.12, y), ep, ep, c, c);
        }
    }

    fn envoie(&mut self) {
        let (vertices, indices) = (std::mem::take(&mut self.1), std::mem::take(&mut self.2));
        if !indices.is_empty() && matches!(self.0.mode, Mode::Peint(_)) {
            draw_mesh(&Mesh { vertices, indices, texture: None });
        }
    }
}

/// Une étoffe tendue entre deux lignes de même longueur, de la couleur `ca` à la couleur `cb` : un détail, sans trait.
fn etoffe(p: &Plume, a: &[Vec2], b: &[Vec2], ca: Color, cb: Color) {
    let v: Vec<_> = a.iter().zip(b).flat_map(|(u, v)| [(*u, ca), (*v, cb)]).collect();
    let mut l = Lot::new(p);
    l.ajoute(&v, (2..v.len()).flat_map(|k| [k - 2, k - 1, k]));
}

/// La même, entre deux lignes d'horizon, de `x0` à `x1`.
fn nappe(p: &Plume, x0: f32, x1: f32, haut: impl Fn(f32) -> f32, bas: impl Fn(f32) -> f32, ca: Color, cb: Color) {
    let n = ((x1 - x0) / 9.0).ceil().max(2.0);
    let bord = |f: &dyn Fn(f32) -> f32| -> Vec<Vec2> { (0..=n as usize).map(|i| x0 + (x1 - x0) * i as f32 / n).map(|x| vec2(x, f(x))).collect() };
    etoffe(p, &bord(&haut), &bord(&bas), ca, cb);
}

/// Un détail de forme quelconque : comme `creux`, mais sans trait et absent de la silhouette.
fn pan(p: &Plume, pts: &[Vec2], haut: Color, bas: Color) {
    if matches!(p.mode, Mode::Peint(_)) {
        creux(&p.trait_de(0.0), pts, haut, bas);
    }
}

/// Le point d'une ligne à la fraction `k` de ses points.
fn sur(l: &[Vec2], k: f32) -> Vec2 {
    let v = k.clamp(0.0, 1.0) * (l.len() - 1) as f32;
    let i = (v as usize).min(l.len() - 2);
    l[i].lerp(l[i + 1], v - i as f32)
}

/// Un contour aux coins francs : des courbes mises bout à bout, la dernière finit où la première commence.
fn bords(c: &[&[(f32, f32)]]) -> Vec<Vec2> {
    let mut v: Vec<Vec2> = c.iter().flat_map(|c| courbe(c)).collect();
    v.dedup();
    v.pop();
    v
}

/// Une barre ronde et droite, d'épaisseur `ep` sans son trait.
fn barre(p: &Plume, a: (f32, f32), b: (f32, f32), ep: f32, c: Color, d: Color) {
    membre(p, &poly(&[a, b]), |_| ep + p.ep, c, d);
}

/// Des coups de crayon.
fn traits(p: &Plume, ep: f32, l: &[&[(f32, f32)]]) {
    for v in l {
        p.crayon(&courbe(v), ep);
    }
}

/// Des traits droits à l'encre, tous d'un coup.
fn joints(p: &Plume, ep: f32, l: &[(f32, f32, f32, f32)]) {
    let mut lot = Lot::new(p);
    for &(x, y, x1, y1) in l {
        lot.trait_droit(vec2(x, y), vec2(x1, y1), ep, ep, p.encre, p.encre);
    }
}

/// Des taches toutes pareilles : des joues, des rivets.
fn taches(p: &Plume, l: &[(f32, f32)], rx: f32, ry: f32, c: Color) {
    let mut lot = Lot::new(p);
    for &(x, y) in l {
        lot.forme(&ellipse(x, y, rx, ry, 0.0, 14), c, c);
    }
}

/// Des rayures en travers d'un ruban de demi-largeur `d`.
fn rayures(p: &Plume, v: &[Vec2], ou: &[f32], d: f32) {
    let mut l = Lot::new(p);
    for &k in ou {
        let (a, n) = (sur(v, k), (sur(v, k + 0.04) - sur(v, k)).perp().normalize_or_zero() * d);
        l.trait_droit(a - n, a + n, 4.6, 4.6, hex(0xFFF4E2), hex(0xFFF4E2));
    }
}

/// Un peu de poudre qui tombe, des hauteurs `y.0` à `y.1`, sur la largeur de `x.0` à `x.1`.
fn poudre(p: &Plume, vie: Option<f32>, sel: u32, x: (f32, f32), y: (f32, f32)) {
    let (mut l, t) = (Lot::new(p), vie.unwrap_or(0.0));
    for k in 0..if vie.is_some() { 7 } else { 0 } {
        let u = (t * 0.22 + des(k, sel)).fract();
        l.point(x.0 + (x.1 - x.0) * des(k, sel + 1) + 4.0 * (u * 8.0).sin(), y.0 + (y.1 - y.0) * u, 1.8 + 1.6 * des(k, sel + 2), voile(0xFFFFFF, 0.95 * (u * PI).sin()));
    }
}

/// Un cristal à six branches.
fn cristal(p: &Plume, x: f32, y: f32, r: f32, ep: f32, c: Color) {
    let (mut l, o) = (Lot::new(p), vec2(x, y));
    for d in (0..6).map(|k| Vec2::from_angle(PI / 6.0 + k as f32 * PI / 3.0) * r) {
        for (u, a, k) in [(0.0, 0.0, 1.0), (0.55, -0.95, 0.36), (0.55, 0.95, 0.36)] {
            l.trait_droit(o + d * u, o + d * u + Vec2::from_angle(a).rotate(d) * k, ep, ep, c, c);
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Le décor
// ---------------------------------------------------------------------------------------------------

/// Le câble : il passe d'un pylône à l'autre en creusant un peu, et descend vers la vallée.
fn cable(x: f32) -> f32 {
    const P: [(f32, f32, f32); 4] = [(-60.0, -22.0, 0.0), (352.0, 118.0, 5.0), (462.0, 160.0, 2.0), (720.0, 238.0, 5.0)];
    let i = (1..3).find(|&i| x < P[i].0).unwrap_or(3);
    let (a, b) = (P[i - 1], P[i]);
    let k = (x - a.0) / (b.0 - a.0);
    a.1 + (b.1 - a.1) * k + b.2 * 4.0 * k * (1.0 - k)
}

/// Les trois pentes de neige : la grande, celle qui la croise devant, et la neige à nos pieds.
fn pente(n: usize, x: f32) -> f32 {
    const P: [[f32; 8]; 3] = [[332.0, 0.24, 9.0, 0.0125, 0.4, 3.0, 0.041, 0.0], [688.0, -0.2, 8.0, 0.011, 2.0, 2.4, 0.037, 1.0], [738.0, 0.0, -12.0, 0.0085, 0.2, 2.4, 0.034, 0.0]];
    let [y, k, a, f, u, b, g, v] = P[n];
    y + k * x + a * (x * f + u).sin() + b * (x * g + v).sin()
}

fn ciel(p: &Plume, t: f32) {
    degrade(p, 0.0, L, &[(0.0, 0x9FC6EC), (90.0, 0xBFDAF3), (175.0, 0xDDE3F5), (245.0, 0xF6DDE8), (350.0, 0xFFE3DC)]);
    lueur(p, 60.0, 250.0, 330.0, 190.0, voile(0xFFE8D2, 0.85));
    // De longs nuages minces, que le soir teinte de rose.
    const N: [(f32, f32, f32, f32); 7] = [(420.0, 38.0, 120.0, 15.0), (318.0, 62.0, 80.0, 9.0), (620.0, 26.0, 90.0, 12.0), (40.0, 74.0, 90.0, 11.0), (480.0, 92.0, 70.0, 7.0), (20.0, 176.0, 110.0, 10.0), (330.0, 150.0, 90.0, 6.0)];
    for (k, (x, y, l, h)) in N.into_iter().enumerate() {
        let x = x + (8.0 + h * 0.5) * (t * 0.06 + k as f32 * 1.9).sin();
        p.plein(&bosses(x, y, l, h, 9, 0.24, 0.5 + k as f32), voile(0xFFFDFC, 0.45 + 0.026 * h), voile(0xFBD3DC, 0.3 + 0.02 * h));
    }
}

/// Un pic : son versant au soleil et son versant à l'ombre, de part et d'autre d'une arête en zigzag.
fn pic(p: &Plume, s: Vec2, g: f32, d: f32, base: f32, sel: u32, clair: (u32, u32), sombre: (u32, u32)) {
    // Du sommet au pied, en cassures : un pas raide, un pas plat.
    let ligne = |f: f32, l: f32, n: u32| -> Vec<Vec2> {
        (0..=9u32).map(|i| {
            let (k, z) = (i as f32 / 9.0, if i % 2 == 0 { l } else { -l } * (0.4 + des(i + n * 20, sel)));
            vec2(s.x + (f - s.x) * k.powf(1.1) + z * (k * 4.0).min(1.0), s.y + (base - s.y) * k)
        }).collect()
    };
    let e = d - g;
    let (ga, ar, dr) = (ligne(g, e * 0.022, 0), ligne(s.x + e * 0.1, e * 0.05, 1), ligne(d, e * 0.022, 2));
    let mut l = Lot::new(p);
    for (n, a, b, c, autre) in [(0u32, &ga, &ar, clair, sombre.0), (1, &ar, &dr, sombre, clair.0)] {
        let v: Vec<Vec2> = a.iter().chain(b[1..].iter().rev()).copied().collect();
        pan(p, &v, hex(c.0), hex(c.1));
        // Des facettes : de l'ombre au soleil, du soleil à l'ombre.
        let v = |k: f32, f: f32| sur(a, k.min(0.99)).lerp(sur(b, k.min(0.99)), f.clamp(0.01, 0.99));
        for j in (n..18).step_by(2) {
            let r = |n: u32| des(j, sel + n);
            let (k, f, dk, df) = (0.08 + 0.78 * (j as f32 + r(7)) / 18.0, 0.1 - 0.08 * n as f32 + 0.6 * r(8), 0.12 + 0.16 * r(9), 0.14 + 0.16 * r(10));
            l.forme(&[v(k, f), v(k + dk * 0.55, f + df * 0.45), v(k + dk, f + df), v(k + dk * 0.8, f + df * 0.2), v(k + dk * 0.45, f - 0.02)], voile(autre, 0.75), voile(autre, 0.25));
        }
    }
}

fn montagnes(p: &Plume) {
    // Tout au fond, une chaîne pâle ; puis les trois grands.
    for (k, (x, y, g, d)) in [(-10.0f32, 214.0f32, -120.0f32, 90.0f32), (96.0, 236.0, 20.0, 180.0), (262.0, 204.0, 170.0, 350.0), (478.0, 212.0, 400.0, 560.0), (640.0, 196.0, 540.0, 760.0)].into_iter().enumerate() {
        pic(p, vec2(x, y), g, d, 350.0, 40 + k as u32, (0xF7E3EE, 0xF6E1E8), (0xCFD6EF, 0xE3DCEC));
    }
    nappe(p, 0.0, L, |_| 260.0, |_| 345.0, voile(0xFBE6E8, 0.0), voile(0xFBE6E8, 0.75));
    for (x, y, g, d, sel) in [(160.0, 156.0, -20.0, 330.0, 3), (576.0, 150.0, 440.0, 760.0, 11), (408.0, 112.0, 236.0, 590.0, 6)] {
        pic(p, vec2(x, y), g, d, 400.0, sel, (0xFFF4EE, 0xFAC8D4), (0xA7BAE7, 0xC7CBEC));
    }
    nappe(p, 0.0, L, |_| 290.0, |_| 400.0, voile(0xFCE4E8, 0.0), voile(0xFCE4E8, 0.85));
}

/// Un sapin poudré : quatre étages sombres, chacun sous sa neige. `c` : le vert en haut et en bas ; `n` : la neige.
fn sapin(l: &mut Lot, x: f32, y: f32, h: f32, c: (u32, u32), n: (u32, u32)) {
    l.trait_droit(vec2(x, y - h * 0.16), vec2(x, y), h * 0.06, h * 0.07, hex(c.1), hex(c.1));
    for (k, (b, s, w)) in [(0.08f32, 0.46f32, 0.27f32), (0.28, 0.66, 0.215), (0.48, 0.84, 0.16), (0.66, 1.0, 0.105)].into_iter().enumerate() {
        let d = 0.04 * (des(k as u32, x.abs() as u32 + 1) - 0.5) * h;
        let q = |f: f32, v: f32| vec2(x + f * h * w + d * v, y - h * (s + (b - s) * v));
        l.forme(&[q(0.0, 0.0), q(0.36, 0.46), q(1.0, 1.0), q(0.62, 0.98), q(0.4, 1.08), q(0.1, 1.0), q(-0.16, 1.09), q(-0.5, 0.99), q(-1.0, 1.02), q(-0.36, 0.46)], hex(c.0), hex(c.1));
        l.forme(&[q(0.0, -0.03), q(0.32, 0.42), q(0.72, 0.8), q(0.44, 0.7), q(0.26, 0.82), q(0.02, 0.62), q(-0.2, 0.84), q(-0.46, 0.74), q(-0.99, 0.99), q(-0.4, 0.42)], hex(n.0), hex(n.1));
    }
}

/// Un pylône : deux jambes, des croisillons, une traverse qui suit le câble.
fn pylone(p: &Plume, x: f32, h: f32, w: f32, c: Color, d: Color) {
    let (y, e) = (cable(x) + 2.0, w * 0.17);
    let g = |s: f32, k: f32| vec2(x + s * w * (0.22 + 0.78 * k), y + h * k);
    let m = |k: f32, v: f32| vec2(x + k * w, cable(x + k * w) + v * e);
    let mut l = Lot::new(p);
    for k in 0..7 {
        let (a, b, s) = (k as f32 / 7.0, (k + 1) as f32 / 7.0, if k % 2 == 0 { 1.0 } else { -1.0 });
        l.trait_droit(g(s, a), g(-s, b), e * 0.55, e * 0.55, d, d);
        l.trait_droit(g(-1.0, b), g(1.0, b), e * 0.5, e * 0.5, d, d);
    }
    l.trait_droit(g(-1.0, 0.0), g(-1.0, 1.0), e, e * 1.2, c, c);
    l.trait_droit(g(1.0, 0.0), g(1.0, 1.0), e, e * 1.2, d, d);
    l.trait_droit(m(-1.3, 1.5), m(1.3, 1.5), e * 1.5, e * 1.5, c, d);
    l.trait_droit(m(-1.36, 0.55), m(1.36, 0.55), e * 0.5, e * 0.5, hex(0xFFFFFF), hex(0xF3F4FD));
}

/// Un rang de sapins, `n` tous les `pas`, plantés sur `sol` ; leur hauteur, de `h.0` à `h.0 + h.1`, baisse vers le chalet.
fn rang(p: &Plume, n: u32, pas: f32, sol: impl Fn(f32) -> f32, h: (f32, f32), c: (u32, u32), sel: u32) {
    let mut l = Lot::new(p);
    for k in 0..n {
        let x = -8.0 + (k as f32 + 0.75 * des(k, sel)) * pas;
        sapin(&mut l, x, sol(x), (h.0 + h.1 * des(k, sel + 2)) * (1.12 - x / 900.0), c, (0xFFFAFA, 0xDFE5F6));
    }
}

/// Une fenêtre et ses rideaux ; `k` : le soir, quand elle s'allume.
fn vitre(p: &Plume, x: f32, y: f32, l: f32, h: f32, k: f32) {
    p.plein(&arrondi(x - 2.6, y - 2.6, l + 5.2, h + 5.2, 1.6), hex(0xFFF6EC), hex(0xF1E2DC));
    p.plein(&arrondi(x, y, l, h, 1.0), mele(0xAFC8E8, 0xFFF0B4, k), mele(0xD7E3F4, 0xFFC36E, k));
    let mut q = Lot::new(p);
    for (a, b) in [(x, x + l * 0.28), (x + l, x + l * 0.72)] {
        q.forme(&poly(&[(a, y), (b, y), (a + (b - a) * 0.4, y + h * 0.7), (a, y + h)]), voile(0xFFFFFF, 0.6 - 0.15 * k), voile(0xFFFFFF, 0.35));
    }
    q.trait_droit(vec2(x + l * 0.5, y), vec2(x + l * 0.5, y + h), 1.8, 1.8, hex(0xFFF6EC), hex(0xFFF6EC));
    q.trait_droit(vec2(x, y + h * 0.42), vec2(x + l, y + h * 0.42), 1.8, 1.8, hex(0xFFF6EC), hex(0xFFF6EC));
}

/// Le chalet : sa façade au soleil, son long côté à l'ombre, et toute la neige de l'hiver sur le toit.
fn chalet(p: &Plume, t: f32, feu: f32) {
    let mut l = Lot::new(p);
    let mur = |v: &[(f32, f32)], a: u32, b: u32| p.plein(&poly(v), hex(a), hex(b));
    let boite = |x: f32, y: f32, w: f32, h: f32, r: f32, a: u32, b: u32| p.plein(&arrondi4(x, y, w, h, [r, r, 1.0, 1.0]), hex(a), hex(b));
    // La fumée, qui penche au vent ; la cheminée.
    for k in 0..9 {
        let u = (t * 0.045 + k as f32 / 9.0).fract();
        let (x, y, a) = (557.0 - 150.0 * u.powf(1.3) + 5.0 * (u * 9.0 + k as f32).sin(), 206.0 - 70.0 * u.powf(0.7), (u * PI).sin().max(0.0).powf(0.5) * (1.0 - 0.4 * u));
        l.flou(x + 2.0, y + 5.0, 9.0 + 17.0 * u, 8.0 + 13.0 * u, 0.5, voile(0x9C9FD0, 0.5 * a));
        l.flou(x, y, 9.0 + 16.0 * u, 8.0 + 12.0 * u, 0.55, voile(0xFFFFFF, 0.95 * a));
    }
    l.envoie();
    mur(&[(546.0, 218.0), (568.0, 218.0), (568.0, 292.0), (546.0, 292.0)], 0xE6D2D4, 0xCDBBC8);
    p.plein(&lisse(&[(542.0, 221.0), (544.0, 213.0), (557.0, 209.0), (570.0, 213.0), (572.0, 221.0), (557.0, 223.0)]), hex(0xFFFFFF), hex(0xDDE6F7));
    // Le long côté, et les bûches rangées contre lui.
    mur(&[(588.0, 340.0), (660.0, 336.0), (660.0, 466.0), (588.0, 478.0)], 0xBE8F86, 0xB48B8C);
    mur(&[(588.0, 424.0), (660.0, 420.0), (660.0, 466.0), (588.0, 478.0)], 0xC6BACB, 0xB9B2CB);
    for y in [352.0, 366.0, 380.0, 394.0, 408.0] {
        l.trait_droit(vec2(588.0, y + 4.0), vec2(660.0, y), 1.6, 1.6, voile(0x8E6470, 0.4), voile(0x8E6470, 0.4));
    }
    for k in 0..32 {
        let (r, c) = ((k / 8) as f32, (k % 8) as f32);
        let (x, y) = (601.0 + 9.4 * c + 4.7 * (r % 2.0), 468.0 - 8.6 * r - 0.85 * c);
        l.forme(&ellipse(x, y, 4.9, 4.9, 0.0, 10), hex(0xF3D6B8), hex(0xDDB596));
        l.point(x, y, 2.4, hex(0xD2A488));
    }
    l.forme(&lisse(&[(594.0, 437.0), (612.0, 428.0), (640.0, 427.0), (664.0, 425.0), (664.0, 435.0), (620.0, 439.0)]), hex(0xFFFFFF), hex(0xDCE5F6));
    // La façade : le pignon de bois, le bas en pierre, l'ombre du toit.
    mur(&[(508.0, 262.0), (590.0, 344.0), (590.0, 424.0), (426.0, 424.0), (426.0, 344.0)], 0xF1C6A4, 0xDDA786);
    mur(&[(426.0, 420.0), (590.0, 420.0), (590.0, 478.0), (426.0, 476.0)], 0xF1E4E2, 0xD9CFDC);
    for x in (0..19).map(|k| 431.0 + 8.6 * k as f32) {
        l.trait_droit(vec2(x, 268.0 + (x - 508.0).abs()), vec2(x, 420.0), 1.5, 1.5, voile(0xB57A62, 0.36), voile(0xB57A62, 0.36));
    }
    l.envoie();
    pan(p, &poly(&[(508.0, 262.0), (590.0, 344.0), (590.0, 366.0), (508.0, 284.0), (426.0, 366.0), (426.0, 344.0)]), voile(0x8A5A74, 0.42), voile(0x8A5A74, 0.1));
    // Les fenêtres et leurs volets rouges, la porte et sa lanterne.
    for (x, y, w, h) in [(441.0, 366.0, 22.0, 28.0), (553.0, 366.0, 22.0, 28.0), (443.0, 433.0, 24.0, 22.0), (547.0, 433.0, 24.0, 22.0)] {
        boite(x - 11.8, y - 2.0, 8.8, h + 4.0, 1.0, 0xF09A94, 0xDC7F80);
        boite(x + w + 3.0, y - 2.0, 8.8, h + 4.0, 1.0, 0xF09A94, 0xDC7F80);
        vitre(p, x, y, w, h, feu);
        p.plein(&bosses(x + w * 0.5, y + h + 2.0, w * 0.72, 3.4, 7, 0.2, 0.3), hex(0xFFFFFF), hex(0xE3EAF8));
    }
    vitre(p, 494.0, 362.0, 28.0, 44.0, feu);
    vitre(p, 497.0, 310.0, 22.0, 18.0, feu);
    boite(496.0, 434.0, 24.0, 44.0, 11.0, 0xE58F86, 0xCE7276);
    p.plein(&arrondi4(502.0, 441.0, 12.0, 12.0, [6.0, 6.0, 1.0, 1.0]), mele(0xBFD3EE, 0xFFE9A4, feu), mele(0xBFD3EE, 0xFFC36E, feu));
    p.plein(&arrondi(527.0, 438.0, 7.0, 10.0, 2.0), mele(0xD9E3F2, 0xFFF2BE, feu), mele(0xC3D1E8, 0xFFC96E, feu));
    // Le balcon et sa guirlande de sapin.
    p.plein(&poly(&[(416.0, 422.0), (598.0, 422.0), (590.0, 431.0), (424.0, 431.0)]), voile(0x7C5A78, 0.4), voile(0x7C5A78, 0.05));
    boite(414.0, 396.0, 186.0, 5.0, 2.0, 0xE9B896, 0xD39C7E);
    boite(412.0, 416.0, 190.0, 7.0, 2.0, 0xE2AC8A, 0xC68C74);
    for x in (0..19).map(|k| 417.0 + 10.0 * k as f32) {
        l.trait_droit(vec2(x, 401.0), vec2(x, 416.0), 3.4, 5.6, hex(0xDDA684), hex(0xC98F76));
    }
    l.forme(&lisse(&[(412.0, 397.0), (418.0, 391.0), (450.0, 393.0), (500.0, 391.0), (560.0, 393.0), (596.0, 391.0), (602.0, 397.0), (506.0, 398.6)]), hex(0xFFFFFF), hex(0xE3EAF8));
    let feston = |u: f32| vec2(418.0 + 178.0 * u, 401.0 + 7.0 * (u * PI * 5.0).sin().abs());
    for k in 0..46u32 {
        let v = feston(k as f32 / 45.0);
        l.trait_droit(v, v + Vec2::from_angle(0.6 + 2.0 * des(k, 94)) * 6.0, 2.6, 1.2, hex(0x86B2A4), hex(0x6C9C98));
    }
    for k in 0..11 {
        let (v, s) = (feston((k as f32 + 0.5) / 11.0), feu * (0.75 + 0.25 * (t * 1.1 + k as f32 * 1.9).sin()));
        l.flou(v.x, v.y + 3.0, 7.0, 7.0, 0.1, voile(0xFFDC86, 0.8 * s));
        l.point(v.x, v.y + 3.0, 1.9, mele(0xEFACA4, 0xFFEAA4, s));
    }
    l.envoie();
    // Le toit et sa neige : le grand pan qui fuit, le bord épais de la façade, les glaçons.
    mur(&[(508.0, 256.0), (660.0, 250.0), (660.0, 352.0), (614.0, 364.0)], 0xB0867F, 0xA37C80);
    p.plein(&lisse(&[(506.0, 236.0), (560.0, 243.0), (610.0, 238.0), (670.0, 240.0), (672.0, 348.0), (656.0, 344.0), (640.0, 354.0), (624.0, 350.0), (610.0, 360.0), (580.0, 326.0), (540.0, 282.0)]), hex(0xFFFFFF), hex(0xC9D6F1));
    p.ligne(&poly(&[(406.0, 360.0), (508.0, 258.0), (610.0, 360.0)]), 7.0, hex(0xC58F76));
    pan(p, &lisse(&[(508.0, 233.0), (530.0, 248.0), (566.0, 286.0), (600.0, 322.0), (620.0, 344.0), (621.0, 357.0), (610.0, 361.0), (596.0, 350.0), (578.0, 336.0), (560.0, 312.0), (536.0, 291.0), (522.0, 272.0), (508.0, 263.0), (494.0, 273.0), (478.0, 294.0), (456.0, 312.0), (440.0, 334.0), (420.0, 350.0), (406.0, 361.0), (395.0, 357.0), (396.0, 344.0), (416.0, 322.0), (450.0, 286.0), (486.0, 248.0)]), hex(0xFFFFFF), hex(0xE2E8F8));
    p.ligne(&courbe(&[(402.0, 346.0), (450.0, 296.0), (488.0, 256.0), (507.0, 242.0)]), 5.0, voile(0xFFE9E4, 0.95));
    for (k, (x, y)) in [(402.0f32, 359.0f32), (411.0, 356.0), (428.0, 344.0), (446.0, 325.0), (569.0, 324.0), (586.0, 343.0), (603.0, 355.0), (614.0, 359.0), (630.0, 350.0), (645.0, 349.0)].into_iter().enumerate() {
        l.trait_droit(vec2(x, y), vec2(x, y + 8.0 + 9.0 * des(k as u32, 95)), 4.4, 1.0, hex(0xF7FBFF), hex(0xBBD0EE));
    }
    // La lumière du soir, quand elle s'allume.
    for (x, y, r) in [(508.0, 384.0, 40.0), (452.0, 380.0, 34.0), (564.0, 380.0, 34.0), (455.0, 444.0, 34.0), (559.0, 444.0, 34.0), (508.0, 319.0, 28.0), (530.0, 443.0, 26.0)] {
        l.flou(x, y, r, r, 0.1, voile(0xFFD27A, 0.52 * feu * (1.0 + 0.05 * (t * 1.3).sin())));
    }
}

/// La longue ombre bleue d'une chose posée en (x, y) : le soleil est bas, à gauche.
fn ombre_longue(l: &mut Lot, x: f32, y: f32, larg: f32, long: f32, a: f32) {
    for w in [larg * 0.56, larg * 0.48, larg * 0.38] {
        let (x1, y1) = (x + long, y + long * 0.3);
        l.forme(&poly(&[(x - w, y - 2.0), (x + w, y - 2.0), (x1 + w * 0.7, y1 + 4.0), (x1 - w * 0.7, y1 - 4.0)]), voile(0x6F8BD0, a * 0.42), voile(0x6F8BD0, 0.0));
    }
}

/// Les deux traces d'un skieur, le long de `pts` ; elles s'élargissent en venant vers nous, de `a` à `b`.
fn traces(p: &Plume, pts: &[(f32, f32)], a: f32, b: f32) {
    let c = courbe(pts);
    let n = c.len() - 1;
    for (s, dy, e, col) in [(-1.9, 0.6, 0.42, voile(0xFFFFFF, 0.9)), (-1.9, 0.0, 0.34, voile(0x8FA6DC, 0.62)), (1.9, 0.6, 0.42, voile(0xFFFFFF, 0.9)), (1.9, 0.0, 0.34, voile(0x8FA6DC, 0.62))] {
        let bord = |e: f32| -> Vec<Vec2> {
            (0..=n).map(|i| {
                let d = (c[(i + 1).min(n)] - c[i.saturating_sub(1)]).normalize_or_zero().perp();
                c[i] + (vec2(d.x, d.y * 0.6) * s + vec2(0.0, dy) + d * e) * (a + (b - a) * i as f32 / n as f32)
            }).collect()
        };
        etoffe(p, &bord(-e), &bord(e), col, col);
    }
}

/// Une barrière de bois, coiffée de neige, qui suit la pente.
fn barriere(p: &Plume) {
    let q = |x: f32, h: f32| vec2(x, pente(0, x) + 38.0 - h);
    let mut l = Lot::new(p);
    for (a, b) in (0..6).map(|k| (190.0 + 36.0 * k as f32, 226.0 + 36.0 * k as f32)) {
        for h in [24.0, 12.0] {
            l.trait_droit(q(a, h), q(b, h - 1.0), 5.0, 5.0, hex(0xD9B2A0), hex(0xC79F96));
            l.trait_droit(q(a, h + 3.2), q(b, h + 2.2), 3.4, 3.4, hex(0xFFFFFF), hex(0xF1F3FC));
        }
    }
    for v in (0..7).map(|k| q(190.0 + 36.0 * k as f32, 0.0)) {
        ombre_longue(&mut l, v.x, v.y, 8.0, 44.0, 0.4);
        l.trait_droit(v - vec2(0.0, 32.0), v + vec2(0.0, 2.0), 7.2, 7.6, hex(0xE2BCA8), hex(0xBE958F));
        l.forme(&ellipse(v.x, v.y - 33.0, 6.6, 4.8, 0.0, 12), hex(0xFFFFFF), hex(0xDFE7F7));
        l.forme(&ellipse(v.x, v.y + 3.0, 9.0, 3.6, 0.0, 12), hex(0xFFFFFF), hex(0xE6ECF9));
    }
}

/// Un rameau de sapin givré : sa tige, ses aiguilles, la neige qu'il porte.
fn rameau(p: &Plume, pts: &[(f32, f32)], ep: f32, aig: f32, sel: u32) {
    let (c, q, mut l) = (courbe(pts), p.trait_de(0.0), Lot::new(p));
    let n = (c.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() / 3.2) as u32;
    for k in 0..2 * n {
        let u = (k / 2) as f32 / n as f32;
        let (a, r) = (sur(&c, u), des(k, sel + 1));
        let d = (sur(&c, u + 0.02) - a).normalize_or_zero() * aig * (1.0 - 0.45 * u) * (0.75 + 0.4 * des(k, sel + 2));
        let v = Vec2::from_angle(if k % 2 == 0 { 0.75 + 0.4 * r } else { -0.75 - 0.4 * r }).rotate(d);
        l.trait_droit(a, a + v, 3.2, 1.0, mele(0x5D8E98, 0x79A9AC, r), mele(0x86B4B8, 0xCFE3EA, r));
    }
    l.envoie();
    membre(&q, &c, |k| ep * (1.0 - 0.6 * k), hex(0xA98A92), hex(0x9A8A98));
    let haut: Vec<Vec2> = c.iter().map(|v| *v - vec2(0.0, ep * 0.36)).collect();
    membre(&q, &haut, |k| ep * (0.75 + 0.35 * (k * c.len() as f32 * 0.55 + sel as f32).sin()) * (1.0 - 0.35 * k), hex(0xF1F4FD), hex(0xFFFFFF));
}

/// La mare gelée, au coin : on y a déjà patiné.
fn mare(p: &Plume) {
    p.plein(&lisse(&[(-80.0, 786.0), (-20.0, 738.0), (60.0, 729.0), (150.0, 735.0), (220.0, 756.0), (252.0, 786.0), (230.0, 830.0), (-60.0, 830.0)]), hex(0xFFFFFF), hex(0xD5E1F6));
    p.plein(&lisse(&[(-80.0, 790.0), (-20.0, 749.0), (58.0, 739.0), (142.0, 744.0), (206.0, 762.0), (234.0, 788.0), (214.0, 830.0), (-60.0, 830.0)]), hex(0xA9CBE9), hex(0xD3EBF6));
    p.ligne(&courbe(&[(-24.0, 751.0), (58.0, 741.0), (142.0, 746.0), (204.0, 763.0), (230.0, 786.0)]), 4.0, voile(0x7FA6D6, 0.4));
    for (x, y, r) in [(22.0, 790.0, 30.0), (122.0, 772.0, 44.0), (180.0, 788.0, 36.0), (72.0, 800.0, 26.0)] {
        p.ligne(&poly(&[(x, y), (x + r, y - r * 0.42)]), 6.0, voile(0xFFFFFF, 0.36));
    }
    for v in [&[(-6.0, 776.0), (40.0, 764.0), (100.0, 768.0), (150.0, 786.0), (196.0, 780.0)][..], &[(20.0, 795.0), (70.0, 784.0), (130.0, 764.0), (184.0, 768.0)]] {
        p.ligne(&courbe(v), 1.5, voile(0xFFFFFF, 0.85));
    }
}

/// La grande pente, rose là où le soleil la frôle, ses creux bleus, les ombres de la lisière et la trace d'un skieur.
fn neige(p: &Plume) {
    nappe(p, 0.0, L, |x| pente(0, x), |_| 700.0, hex(0xFDF1F3), hex(0xBFD0EF));
    for (y, h, a) in [(34.0f32, 46.0f32, 0.3f32), (96.0, 60.0, 0.34), (168.0, 60.0, 0.34)] {
        let l = move |x: f32| pente(0, x) + y + 12.0 * (x * 0.011 + y).sin() + 4.0 * (x * 0.031 + y).sin();
        nappe(p, 0.0, L, l, move |x| l(x) + h, voile(0x9DB4E4, a), voile(0x9DB4E4, 0.0));
        nappe(p, 0.0, L, move |x| l(x) - 13.0, l, voile(0xFFF4F2, 0.0), voile(0xFFF4F2, a * 2.2));
    }
    let mut l = Lot::new(p);
    for x in (0..13u32).map(|k| -8.0 + k as f32 * 32.0 + 10.0 * des(k, 85)) {
        ombre_longue(&mut l, x, pente(0, x) + 9.0, 26.0, 70.0, 0.3);
    }
    traces(p, &[(196.0, 398.0), (232.0, 416.0), (292.0, 424.0), (312.0, 446.0), (270.0, 470.0), (196.0, 486.0), (178.0, 512.0), (214.0, 544.0), (330.0, 576.0), (372.0, 606.0)], 1.2, 3.4);
}

/// Des flocons sur une profondeur : `n` d'entre eux, de rayon `r0` à `r1`, qui tombent à la vitesse `v`.
fn flocons(p: &Plume, t: f32, n: u32, sel: u32, r0: f32, r1: f32, v: f32, a: f32) {
    let mut l = Lot::new(p);
    for k in 0..n {
        let r = r0 + (r1 - r0) * des(k, sel);
        let y = (des(k, sel + 1) * (H + 30.0) + t * v * (0.8 + 0.4 * des(k, sel + 2))).rem_euclid(H + 30.0) - 15.0;
        let x = (des(k, sel + 3) * (L + 40.0) - t * v * 0.24 + r * 3.0 * (t * 0.7 + k as f32 * 1.7).sin()).rem_euclid(L + 40.0) - 20.0;
        l.flou(x, y, r, r, 0.55, voile(0xFFFFFF, a));
    }
}

fn decor(p: &Plume, e: &Etat) {
    let (t, fini) = (e.heure(), e.surprise());
    ciel(p, t);
    montagnes(p);
    // Des collines de sapins minuscules, dans la brume.
    let colline = |x: f32| 356.0 + 0.1 * x + 7.0 * (x * 0.017 + 1.0).sin();
    for (d, a, c) in [(0.0, 0xE9E3F2, (0xAFC3DC, 0xC5D2E6)), (16.0, 0xE4E6F6, (0x9DB8D2, 0xB4C9DE))] {
        nappe(p, 0.0, L, |x| colline(x) - 14.0 + d, |_| 470.0, hex(a), hex(0xDCE4F6));
        rang(p, 44, 15.2, |x| colline(x) - 10.0 + d, (34.0 + 0.4 * d, 17.0), c, 81 + d as u32);
    }
    nappe(p, 0.0, L, |_| 340.0, |_| 440.0, voile(0xF6E9F2, 0.0), voile(0xF6E9F2, 0.6));
    pylone(p, 462.0, 176.0, 13.0, hex(0xA9B9DC), hex(0xBECAE6));
    pylone(p, 352.0, 316.0, 23.0, hex(0x8A9DCB), hex(0xA7B7DB));
    flocons(p, t, if fini > 0.0 { 150 } else { 0 }, 201, 1.2, 2.2, 22.0, 0.85 * fini);
    for (d, ep, a) in [(0.0, 2.6, 0.9), (6.0, 1.7, 0.7)] {
        let v: Vec<Vec2> = (0..=40).map(|i| i as f32 * (L + 12.0) / 40.0 - 6.0).map(|x| vec2(x, cable(x) + d * (1.0 - 0.5 * x / L))).collect();
        p.ligne(&v, ep, voile(0x6E80B2, a));
    }
    rang(p, 17, 25.0, |x| pente(0, x) + 4.0, (62.0, 34.0), (0x84A9BE, 0xA5C2D2), 85);
    rang(p, 13, 32.5, |x| pente(0, x) + 9.0, (70.0, 34.0), (0x6896A6, 0x8DB4C0), 86);
    neige(p);
    chalet(p, t, fini);
    barriere(p);
    // Une congère au pied du chalet, où tombe la lumière des fenêtres, puis la pente qui croise l'autre.
    nappe(p, 392.0, L, |x| 474.0 + 7.0 * (x * 0.03).sin() - 14.0 * ((x - 392.0) / 256.0).powf(2.0) + 26.0 * (1.0 - (x - 392.0) / 40.0).max(0.0), |_| 560.0, hex(0xFFF8F8), voile(0xCAD8F2, 0.0));
    lueur(p, 508.0, 486.0, 110.0, 19.0, voile(0xFFD890, 0.6 * fini));
    nappe(p, 0.0, L, |x| pente(1, x) - 26.0, |x| pente(1, x), voile(0x8FA8DE, 0.0), voile(0x8FA8DE, 0.33));
    nappe(p, 0.0, L, |x| pente(1, x), |_| H, hex(0xF6F5FC), hex(0xB6C9EC));
    nappe(p, 0.0, L, |x| pente(1, x) + 1.0, |x| pente(1, x) + 15.0, voile(0xFFEDEC, 0.95), voile(0xFFEDEC, 0.0));
    traces(p, &[(652.0, 604.0), (560.0, 640.0), (430.0, 668.0), (330.0, 676.0), (300.0, 696.0), (372.0, 716.0), (420.0, 736.0)], 2.2, 4.6);
    nappe(p, 0.0, L, |x| pente(2, x) - 24.0, |x| pente(2, x), voile(0x8FA8DE, 0.0), voile(0x8FA8DE, 0.33));
    nappe(p, 0.0, L, |x| pente(2, x), |_| H, hex(0xF1F4FD), hex(0xAFC4EA));
    mare(p);
    // Les ombres des objets déjà là.
    let mut l = Lot::new(p);
    for (i, larg, long) in [(7usize, 0.5f32, 120.0f32), (5, 0.6, 110.0), (8, 0.86, 90.0), (2, 0.6, 90.0), (3, 0.7, 60.0), (6, 0.7, 70.0), (4, 0.5, 60.0), (1, 0.8, 60.0)] {
        let o = &SCENE.objets[i];
        ombre_longue(&mut l, o.x, o.y, o.l * larg, long, [0.0, 0.26, 0.5, 0.5][e.boites[i].min(3) as usize]);
    }
    // Des paillettes, partout où la neige est fine ; quelques-unes s'allument.
    for k in 0..130u32 {
        let x = des(k, 101) * L;
        let y = pente(0, x) + 12.0 + (H - pente(0, x)) * des(k, 102);
        l.forme(&ellipse(x, y, 0.9 + 0.9 * des(k, 104), 0.9 + 0.9 * des(k, 104), 0.0, 6), voile(0xFFFFFF, 0.95), voile(0xFFFFFF, 0.95));
        if k % 5 == 0 {
            let s = (0.5 + 0.5 * (t * (0.6 + des(k, 103)) + k as f32 * 2.3).sin()).powi(3);
            l.forme(&etoile(x, y, 2.0 + 5.0 * s, 0.2, 4, 0.0), voile(0xFFFFFF, 0.3 + 0.7 * s), voile(0xFFF6EE, 0.3 + 0.7 * s));
        }
    }
    l.envoie();
    // La branche des moufles, qui entre par le coin.
    let q = p.plie(vec2(680.0, 0.0), 0.008 * (t * 0.7).sin(), 1.0, 1.0);
    for (k, v) in [[(664.0, 52.0), (640.0, 66.0), (626.0, 88.0)], [(612.0, 26.0), (596.0, 10.0), (574.0, -2.0)], [(546.0, 40.0), (522.0, 54.0), (504.0, 72.0)], [(536.0, 40.0), (512.0, 28.0), (494.0, 12.0)]].iter().enumerate() {
        rameau(&q, v, 5.4, 17.0, 5 + k as u32);
    }
    rameau(&q, &[(676.0, 10.0), (630.0, 26.0), (580.0, 40.0), (530.0, 42.0), (478.0, 36.0)], 10.0, 21.0, 4);
    flocons(p, t, if fini > 0.0 { 80 } else { 0 }, 211, 2.2, 3.6, 34.0, 0.9 * fini);
}

fn devant(p: &Plume, e: &Etat) {
    let (t, fini) = (e.heure(), e.surprise());
    // Une bosse de neige sur la branche, là où passe le cordon des moufles.
    p.plie(vec2(680.0, 0.0), 0.008 * (t * 0.7).sin(), 1.0, 1.0).plein(&lisse(&[(539.0, 40.0), (547.0, 33.0), (560.0, 30.0), (573.0, 33.0), (580.0, 39.0), (569.0, 41.0), (560.0, 44.0), (549.0, 42.0)]), hex(0xFFFFFF), hex(0xE3EAF8));
    // Une congère dans chaque coin, et son rameau givré.
    for (s, sel) in [(0.0f32, 21u32), (1.0, 22)] {
        let m = |x: f32| if s > 0.5 { L - x } else { x };
        nappe(p, m(0.0).min(m(84.0)), m(0.0).max(m(84.0)), |x| H - 24.0 * (1.0 - m(x) / 84.0).max(0.0).powf(1.5), |_| H + 2.0, hex(0xFFFFFF), hex(0xC6D5F1));
        let q = p.plie(vec2(m(-20.0), 820.0), 0.014 * (t * 0.8 + s).sin(), 1.0, 1.0);
        rameau(&q, &[(m(-10.0), 796.0), (m(8.0), 786.0), (m(24.0), 785.0), (m(36.0), 791.0)], 5.0, 11.0, sel);
    }
    flocons(p, t, if fini > 0.0 { 22 } else { 0 }, 221, 3.4, 5.2, 52.0, 0.85 * fini);
}

// ---------------------------------------------------------------------------------------------------
// Les objets
// ---------------------------------------------------------------------------------------------------

/// Une moufle qui pend, son poignet en (0, 0) ; `s` : le côté du pouce.
fn moufle(p: &Plume, s: f32) {
    soude(p, |q| {
        membre(q, &courbe(&[(s * 14.0, 30.0), (s * 27.0, 38.0), (s * 33.0, 53.0)]), |_| 20.0, hex(0xE4636A), hex(0xE4636A));
        q.forme(&lisse(&[(-20.0, 10.0), (-25.0, 30.0), (-27.0, 56.0), (-19.0, 78.0), (0.0, 86.0), (19.0, 78.0), (27.0, 56.0), (25.0, 30.0), (20.0, 10.0)]), hex(0xF58079), hex(0xD0444F));
    });
    traits(p, 3.0, &[&[(s * 23.6, 47.0), (s * 24.4, 40.0), (s * 22.4, 33.0)]]);
    // Les mailles, puis le jacquard : un cristal entre deux frises.
    let mut l = Lot::new(p);
    for k in 0..63 {
        let (x, y) = (6.6 * (k % 7 - 3) as f32, 22.0 + 7.0 * (k / 7) as f32);
        if x.abs() < 23.0 - 0.022 * (y - 47.0).max(0.0).powi(2) {
            l.chevron(x, y, 2.5, 4.0, 1.4, voile(0xA82F44, 0.3));
        }
    }
    for x in (-3..=3).map(|k| 6.6 * k as f32) {
        l.forme(&poly(&[(x, 23.0), (x + 2.9, 26.4), (x, 29.8), (x - 2.9, 26.4)]), hex(0xFFF6EE), hex(0xFFE9E2));
        if x.abs() < 15.0 {
            l.chevron(x, 70.4, 3.3, -4.6, 2.6, hex(0xFFF0EA));
        }
    }
    l.envoie();
    cristal(p, 0.0, 50.0, 14.5, 2.8, hex(0xFFF6EE));
    p.ligne(&courbe(&[(-21.6, 34.0), (-23.0, 52.0), (-18.6, 68.0)]), 3.4, voile(0xFFFFFF, 0.45));
    // Le poignet, épais et côtelé.
    p.trait_de(4.0).forme(&lisse(&[(-25.0, 13.0), (-27.0, 4.0), (-23.0, -6.0), (0.0, -8.0), (23.0, -6.0), (27.0, 4.0), (25.0, 13.0), (0.0, 15.0)]), hex(0xFFFFFF), hex(0xE3E6F5));
    for x in [-18.0, -9.0, 0.0, 9.0, 18.0] {
        p.ligne(&courbe(&[(x, -3.0), (x * 1.06, 4.0), (x, 10.0)]), 2.4, hex(0xC3CBE6));
    }
}

fn moufles(p: &Plume, vie: Option<f32>) {
    // Un cordon passé par-dessus la branche ; chacune se balance à son heure.
    let q = p.plie(vec2(0.0, -144.0), 0.05 * onde(vie, 3.4, 0.0), 1.0, 1.0);
    for (s, x, y, rot, ph) in [(-1.0f32, -34.0f32, -101.0f32, 0.1f32, 0.0f32), (1.0, 32.0, -88.0, -0.07, 1.3)] {
        let a = q.plie(vec2(0.0, -144.0), 0.035 * onde(vie, 2.9, ph), 1.0, 1.0);
        let c = courbe(&[(-s, -146.0), (s * 6.0, -144.0), (x * 0.56, -133.0), (x * 0.92, y - 14.0), (x, y - 2.0)]);
        a.trait_de(3.0).tige(&c, 3.4, hex(0xF58079));
        moufle(&a.va(x, y).plie(Vec2::ZERO, rot + 0.07 * onde(vie, 2.9, ph + 0.8), 1.0, 1.0), s);
    }
    poudre(p, vie, 31, (-40.0, 40.0), (-146.0, -10.0));
}

fn luge(p: &Plume, vie: Option<f32>) {
    // `u` : de l'avant à l'arrière ; `w` : de notre côté au côté du fond ; `v` : la hauteur.
    let q = |u: f32, w: f32, v: f32| (u + w * 0.44 - 12.0, -v - w * 0.6 - 1.0);
    let p = &p.va(3.5 * onde(vie, 4.2, 0.0), 0.0).plie(vec2(40.0, 0.0), 0.012 * onde(vie, 4.2, 0.9), 1.0, 1.0);
    let (p4, clair, bois) = (p.trait_de(3.8), hex(0xF3CD9B), hex(0xD9AC7E));
    let patin = |w: f32, ep: f32, a: Color, b: Color| {
        for u in [-40.0, 16.0, 70.0] {
            barre(&p4, q(u, w, 6.0), q(u - 2.0, w, 35.0), ep, a, b);
        }
        let v: Vec<_> = [(92.0, 5.0), (44.0, 3.0), (-34.0, 3.0), (-66.0, 6.0), (-86.0, 18.0), (-93.0, 36.0), (-84.0, 51.0), (-69.0, 50.0), (-66.0, 41.0)].iter().map(|v| q(v.0, w, v.1)).collect();
        membre(&p4, &courbe(&v), |k| 12.0 - 2.5 * k, a, b);
        courbe(&v)
    };
    // Le patin du fond, la traverse, puis les lattes.
    patin(62.0, 6.0, hex(0xC8986E), bois);
    barre(&p4, q(-72.0, 64.0, 46.0), q(-72.0, -2.0, 46.0), 5.0, bois, hex(0xE9BE8C));
    for w in [50.2, 33.8, 17.4, 1.0] {
        p.trait_de(3.4).forme(&poly(&[q(-69.0, w - 1.0, 40.0), q(84.0, w - 1.0, 40.0), q(84.0, w + 11.6, 40.0), q(-69.0, w + 11.6, 40.0)]), hex(0xFFE2B6), hex(0xEFC48E));
        p.ligne(&poly(&[q(-55.0, w + 3.0, 40.6), q(82.0, w + 3.0, 40.6)]), 1.5, voile(0xBE8A5A, 0.6));
    }
    barre(&p4, q(84.0, 62.0, 41.0), q(84.0, 0.0, 41.0), 5.0, bois, hex(0xE9BE8C));
    // Le coussin écossais, un peu dodu.
    let c = |a: f32, b: f32| q(-22.0 + 102.0 * a, 3.0 + 54.0 * b, 49.0 + 6.0 * ((a * PI).sin().max(0.0) * (b * PI).sin().max(0.0)).sqrt());
    let dessus = lisse_fine(&[(0.02, 0.0), (0.3, -0.03), (0.7, -0.03), (0.98, 0.0), (1.03, 0.3), (1.03, 0.7), (0.98, 1.0), (0.7, 1.03), (0.3, 1.03), (0.02, 1.0), (-0.03, 0.7), (-0.03, 0.3)].map(|(a, b)| c(a, b)));
    soude(p, |r| {
        for (y, a, b) in [(9.0, 0xC94A55, 0xB53E4E), (5.0, 0xC94A55, 0xB53E4E), (0.0, 0xF27B73, 0xDD5A5E)] {
            r.va(0.0, y).forme(&dessus, hex(a), hex(b));
        }
    });
    let fil = |a: (f32, f32), b: (f32, f32)| -> Vec<Vec2> { poly(&(0..=10).map(|i| i as f32 / 10.0).map(|k| c(a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)).collect::<Vec<_>>()) };
    let vert = voile(0x4E8F86, 0.7);
    for (k, debout) in [(0.17f32, true), (0.5, true), (0.83, true), (0.25, false), (0.75, false)] {
        let l = |d: f32| if debout { fil((k + d, 0.02), (k + d, 0.98)) } else { fil((0.01, k + 1.6 * d), (0.99, k + 1.6 * d)) };
        etoffe(p, &l(-0.06), &l(0.06), vert, vert);
        p.ligne(&l(0.105), 1.5, voile(0xFFF2DC, 0.9));
    }
    p.crayon(&dessus[2..28], 2.0);
    p.ligne(&fil((0.06, 0.88), (0.42, 0.93)), 3.0, voile(0xFFFFFF, 0.55));
    // Notre côté : le longeron, le patin et sa lame.
    let v = patin(0.0, 7.0, hex(0xDFAE7A), hex(0xF9D8A8));
    barre(&p4, q(-76.0, 0.0, 36.0), q(90.0, 0.0, 33.0), 7.0, clair, hex(0xE3B27E));
    p.ligne(&poly(&[q(-70.0, 0.0, 37.6), q(86.0, 0.0, 34.6)]), 1.8, voile(0xFFFFFF, 0.6));
    p.ligne(&v[2..34].iter().map(|v| *v + vec2(0.0, -2.0)).collect::<Vec<_>>(), 1.8, voile(0xFFFFFF, 0.6));
    p.ligne(&v[2..26].iter().map(|v| *v + vec2(0.0, 3.4)).collect::<Vec<_>>(), 1.8, hex(0xB9C7E4));
    // La corde et sa poignée, qui balancent devant.
    let (b, d) = (3.0 * onde(vie, 2.6, 0.0), 2.0 * onde(vie, 2.6, 1.0));
    let corde = courbe(&[(-90.0, -48.0), (-106.0, -39.0), (-115.0 + d, -20.0), (-105.0 + b, -5.0), (-92.0 + b, -12.0), (-80.0 + d, -42.0), (-63.0, -82.0)]);
    membre(&p.trait_de(3.0), &corde, |_| 6.4, hex(0xFFF3DC), hex(0xEFD8BC));
    let m = corde[18];
    barre(&p.trait_de(3.4), (m.x - 10.0, m.y - 4.0), (m.x + 10.0, m.y + 4.0), 5.6, hex(0xF27B73), hex(0xD9535C));
}

/// Un ski debout, son talon en (0, 0).
fn ski(p: &Plume, s: f32) {
    p.forme(&lisse(&symetrie(&[(9.5, 0.0), (9.0, -40.0), (8.4, -90.0), (9.4, -140.0), (11.4, -168.0), (10.4, -184.0), (5.4, -199.0), (0.0, -206.0)])), hex(0xA5E3E0), hex(0x3F9FB4));
    // Ses bandes, sa petite montagne, un reste de neige, la fixation.
    for (y, h, c) in [(-160.0, 7.0, 0xFFF6EA), (-148.0, 4.0, 0xF9A29B), (-52.0, 5.0, 0xF9A29B), (-42.0, 8.0, 0xFFF6EA)] {
        p.plein(&poly(&[(-7.0, y + 4.0 * s), (7.0, y - 4.0 * s), (7.0, y + h - 4.0 * s), (-7.0, y + h + 4.0 * s)]), hex(c), hex(c));
    }
    p.plein(&poly(&[(-7.2, -112.0), (-2.0, -126.0), (1.0, -120.0), (3.4, -124.0), (7.2, -112.0)]), hex(0xFFF6EA), hex(0xFFD5CF));
    p.ligne(&courbe(&[(-6.2, -136.0), (-7.8, -166.0), (-5.6, -183.0)]), 2.2, voile(0xFFFFFF, 0.8));
    p.plein(&lisse(&[(0.0, -202.0), (5.0, -194.0), (7.6, -182.0), (3.0, -186.0), (-1.0, -181.0), (-5.0, -187.0), (-4.6, -195.0)]), hex(0xFFFFFF), hex(0xE8EFFB));
    for (y, h, a, b, c) in [(-106.0, 15.0, 0x7F8DBE, 0x5A689C, 0xC8D2EE), (-80.0, 17.0, 0xF58079, 0xD0444F, 0xFFE3DC)] {
        p.trait_de(3.0).forme(&arrondi(-9.0, y, 18.0, h, 4.0), hex(a), hex(b));
        p.ligne(&poly(&[(-4.0, y + 6.0), (4.0, y + 6.0)]), 2.2, hex(c));
    }
}

fn skis(p: &Plume, vie: Option<f32>) {
    // Ils vibrent encore un peu, comme si on venait de les planter.
    let v = |ph: f32| {
        let u = vie.map_or(0.0, |t| (t / 4.8 + ph).fract() * 4.8);
        0.035 * (-1.3 * u).exp() * (u * 13.0).sin() * (u * 5.0).min(1.0) + 0.008 * onde(vie, 3.0, ph * 5.0)
    };
    for (x, a) in [(-34.0, -0.14 + v(0.2)), (34.0, 0.13 + v(0.6))] {
        let q = p.plie(vec2(x, -6.0), a, 1.0, 1.0).trait_de(3.2);
        q.tige(&poly(&[(x, 0.0), (x, -136.0)]), 3.2, hex(0xE4EAF8));
        q.forme(&ellipse(x, -26.0, 11.0, 4.6, 0.0, 20), hex(0x7F8DBE), hex(0x5A689C));
        q.tige(&courbe(&[(x + 1.0, -152.0), (x + 9.0, -146.0), (x + 9.0, -130.0), (x + 2.0, -128.0)]), 1.6, hex(0xF58079));
        membre(&q, &poly(&[(x, -128.0), (x, -152.0)]), |k| 11.0 + 1.5 * k, hex(0x5A689C), hex(0x8391C2));
        for y in [-133.0, -139.0, -145.0] {
            q.ligne(&poly(&[(x - 3.0, y), (x + 3.0, y)]), 1.6, hex(0xB9C4E6));
        }
    }
    ski(&p.va(-13.0, -6.0).plie(Vec2::ZERO, -0.055 + v(0.0), 1.0, 1.0), 1.0);
    ski(&p.va(14.0, -4.0).plie(Vec2::ZERO, 0.05 + v(0.04), 1.0, 1.0), -1.0);
    poudre(p, vie, 41, (-34.0, 34.0), (-196.0, -24.0));
    // Le tas de neige où tout est planté.
    p.forme(&lisse(&[(-54.0, 2.0), (-50.0, -10.0), (-37.0, -17.0), (-22.0, -25.0), (-4.0, -29.0), (16.0, -28.0), (30.0, -20.0), (45.0, -14.0), (54.0, 2.0), (28.0, 6.0), (-28.0, 6.0)]), hex(0xFFFFFF), hex(0xC9D7F2));
    p.ligne(&courbe(&[(-40.0, -11.0), (-22.0, -18.0), (-4.0, -22.0)]), 3.6, voile(0xFFFFFF, 0.9));
    p.plein(&lisse(&[(4.0, -4.0), (22.0, -16.0), (36.0, -11.0), (48.0, -2.0), (28.0, 2.4)]), voile(0x9FB6E4, 0.5), voile(0x9FB6E4, 0.4));
}

/// Un patin à glace, sa lame posée en (0, 0), la pointe à gauche ; `vie` : un éclat court le long de l'acier.
fn patin(p: &Plume, vie: Option<f32>, k: f32) {
    let (p3, rouge, fonce) = (p.trait_de(3.6), hex(0xF58079), hex(0xDB5158));
    // La lame : deux montants, une longue pièce d'acier qui remonte devant.
    for (x, l) in [(-36.0, 7.0), (22.0, 8.0)] {
        p3.forme(&poly(&[(x - l, -30.0), (x + l, -30.0), (x + l * 0.6, -10.0), (x - l * 0.6, -10.0)]), hex(0xE6ECF9), hex(0xAEBEE0));
    }
    creux(&p3, &bords(&[&[(-58.0, -14.0), (-20.0, -13.0), (44.0, -13.0)], &[(44.0, -13.0), (47.0, -8.0), (44.0, -2.0)], &[(44.0, -2.0), (0.0, 0.0), (-48.0, -1.0), (-62.0, -5.0), (-71.0, -16.0), (-70.0, -24.0)], &[(-70.0, -24.0), (-64.0, -20.0), (-58.0, -14.0)]]), hex(0xF7FAFF), hex(0x9DB0DA));
    p.ligne(&poly(&[(-50.0, -9.6), (38.0, -9.0)]), 1.8, voile(0xFFFFFF, 0.95));
    let u = vie.map_or(1.0, |t| (t / 3.4).fract() * 1.7);
    if u < 1.0 {
        let (x, k) = (-58.0 + 100.0 * u, (u * PI).sin());
        lueur(p, x, -8.0, 18.0 * k, 9.0 * k, voile(0xFFFFFF, 0.95));
        p.plein(&etoile(x, -8.0, 13.0 * k + 0.1, 0.22, 4, 0.0), WHITE, WHITE);
    }
    // La bottine, sa semelle et son talon.
    creux(p, &bords(&[&[(33.0, -105.0), (29.0, -114.0), (14.0, -117.0), (-6.0, -112.0)], &[(-6.0, -112.0), (-8.0, -92.0), (-17.0, -76.0), (-38.0, -66.0), (-57.0, -57.0), (-65.0, -44.0), (-63.0, -33.0)], &[(-63.0, -33.0), (38.0, -33.0)], &[(38.0, -33.0), (39.0, -48.0), (31.0, -68.0), (30.0, -88.0), (33.0, -105.0)]]), hex(0xFFFFFF), hex(0xDDE2F4));
    pan(p, &lisse(&[(22.0, -108.0), (31.0, -108.0), (27.6, -88.0), (28.6, -66.0), (36.0, -48.0), (35.6, -37.0), (20.0, -37.0), (24.0, -56.0), (19.0, -80.0)]), voile(0xA9B6DE, 0.55), voile(0xA9B6DE, 0.6));
    p.plein(&lisse(&[(-60.0, -43.0), (-53.0, -55.0), (-41.0, -61.0), (-35.0, -52.0), (-38.0, -38.0), (-60.0, -37.0)]), voile(0xCDD5EE, 0.55), voile(0xCDD5EE, 0.55));
    traits(p, 2.2, &[&[(-40.0, -62.0), (-33.0, -50.0), (-35.0, -36.0)], &[(14.0, -36.0), (16.0, -50.0), (26.0, -58.0)]]);
    p.ligne(&courbe(&[(-52.0, -53.0), (-46.0, -57.6), (-41.0, -59.0)]), 2.8, WHITE);
    p3.forme(&bords(&[&[(-65.0, -37.0), (0.0, -35.0), (40.0, -37.0)], &[(40.0, -37.0), (41.0, -24.0)], &[(41.0, -24.0), (12.0, -24.0)], &[(12.0, -24.0), (8.0, -29.0), (-20.0, -28.0), (-62.0, -28.0)], &[(-62.0, -28.0), (-65.0, -37.0)]]), hex(0x98A3CF), hex(0x707DB2));
    // Les lacets : quatre rangs, deux bouts qui pendent, un nœud.
    let mut l = Lot::new(p);
    for a in [vec2(-6.6, -100.0), vec2(-9.6, -86.0), vec2(-17.0, -76.0), vec2(-29.0, -69.0)] {
        let d = (vec2(20.0, -40.0) - a).normalize();
        l.trait_droit(a - d * 2.0, a + d * 15.0, 6.4, 6.4, p.encre, p.encre);
        l.trait_droit(a - d, a + d * 14.0, 3.2, 3.2, hex(0xF0686A), hex(0xF0686A));
        l.point(a.x + d.x * 14.0, a.y + d.y * 14.0, 2.7, hex(0x7C88BA));
    }
    l.envoie();
    let p2 = p.trait_de(2.9);
    for (x, y, x1, y1) in [(-17.0, -99.0, -28.0, -86.0), (-19.0, -93.0, -20.0, -70.0)] {
        membre(&p2, &courbe(&[(-7.0, -104.0), (x, y), (x1 - 3.0 * k, y1 + 1.6 * k)]), |_| 5.8, rouge, fonce);
    }
    for (x, y, a) in [(-17.0f32, -113.0f32, 0.5f32), (6.0, -112.0, -0.45)] {
        p2.forme(&ellipse(x, y, 11.0, 5.8, a, 18), rouge, fonce);
        p.plein(&ellipse(x, y, 5.0, 1.8, a, 12), hex(0xB23A4C), hex(0xB23A4C));
    }
    p2.forme(&ellipse(-6.0, -108.0, 5.0, 4.8, 0.0, 14), rouge, fonce);
}

fn patins(p: &Plume, vie: Option<f32>) {
    let r = 0.012 * onde(vie, 3.8, 0.0);
    patin(&p.va(33.0, -11.0).plie(Vec2::ZERO, 0.05 - r, 0.96, 0.96), None, onde(vie, 2.5, 1.4));
    patin(&p.va(-12.0, 0.0).plie(Vec2::ZERO, r, 1.0, 1.0), vie, onde(vie, 2.2, 0.0));
}

fn rouge_gorge(p: &Plume, vie: Option<f32>) {
    let (p3, brun, roux) = (p.trait_de(3.6), hex(0xB58D7C), hex(0x86666E));
    // Le poteau, ses veines ; un brin de houx y est accroché.
    p.forme(&lisse(&[(-17.0, -54.0), (17.0, -54.0), (16.0, -26.0), (18.0, 0.0), (0.0, 3.0), (-18.0, 0.0), (-16.0, -26.0)]), hex(0xDDB294), hex(0xA97F74));
    p.plein(&poly(&[(6.0, -50.0), (14.0, -50.0), (13.0, -26.0), (14.6, -2.0), (7.0, 0.0)]), voile(0x7A5672, 0.3), voile(0x7A5672, 0.3));
    traits(p, 2.2, &[&[(-9.0, -40.0), (-7.4, -27.0), (-9.6, -14.0)], &[(-2.0, -26.0), (-0.4, -16.0), (-2.6, -6.0)], &[(3.0, -44.0), (4.6, -37.0), (2.4, -30.0)]]);
    for (a, l) in [(-0.5f32, 25.0f32), (0.62, 24.0)] {
        let q = p3.plie(vec2(12.0, -34.0), a + 0.03 * onde(vie, 3.0, a), 1.0, 1.0);
        q.forme(&lisse(&[(12.0, -34.0), (12.0 + l * 0.24, -41.0), (12.0 + l * 0.46, -39.0), (12.0 + l * 0.72, -41.6), (12.0 + l, -33.6), (12.0 + l * 0.72, -27.0), (12.0 + l * 0.46, -29.4), (12.0 + l * 0.24, -27.0)]), hex(0x8CC4A6), hex(0x4F9284));
        q.ligne(&poly(&[(17.0, -34.0), (12.0 + l * 0.82, -33.8)]), 1.8, voile(0xE4F5E4, 0.8));
    }
    for (x, y) in [(8.0, -31.0), (17.0, -29.0), (13.0, -39.0)] {
        p3.trait_de(3.0).forme(&ellipse(x, y, 5.6, 5.6, 0.0, 16), hex(0xF77F78), hex(0xCF4350));
        p.rond(x - 1.8, y - 2.0, 1.5, voile(0xFFFFFF, 0.9));
    }
    // La neige au pied, et sur la tête du poteau.
    p3.forme(&lisse(&[(-36.0, 3.0), (-30.0, -6.0), (-16.0, -9.0), (2.0, -7.0), (18.0, -11.0), (31.0, -6.0), (37.0, 3.0), (0.0, 6.0)]), hex(0xFFFFFF), hex(0xCFDCF4));
    p.forme(&lisse(&[(-28.0, -52.0), (-26.0, -62.0), (-10.0, -68.0), (10.0, -68.0), (26.0, -62.0), (28.0, -52.0), (20.0, -46.0), (12.0, -49.0), (4.0, -43.0), (-6.0, -48.0), (-16.0, -44.0), (-24.0, -47.0)]), hex(0xFFFFFF), hex(0xD3DFF5));
    // L'oiseau sautille, puis gonfle ses plumes.
    let saut = geste(vie, 4.6, 0.42, 0.0) + geste(vie, 4.6, 0.38, 4.1);
    let (g, r) = (geste(vie, 4.6, 1.5, 2.8), 0.01 * onde(vie, 1.6, 0.0));
    let v = p.va(0.0, -7.0 * saut);
    for x in [-9.0f32, 9.0] {
        let y = -64.0 + 3.0 * saut;
        traits(&v, 3.0, &[&[(x * 0.8, -72.0), (x, y)], &[(x, y), (x - 6.0, y + 3.0)], &[(x, y), (x, y + 3.4)], &[(x, y), (x + 5.0, y + 3.0)]]);
    }
    let q = v.plie(vec2(0.0, -68.0), 0.03 * onde(vie, 2.3, 0.0), 1.0 + 0.07 * g + r, 1.0 + 0.05 * g + r);
    let u = q.plie(vec2(34.0, -92.0), -0.1 * onde(vie, 1.5, 0.6), 1.0, 1.0).trait_de(3.8);
    u.forme(&lisse(&[(30.0, -102.0), (43.0, -112.0), (54.0, -122.0), (60.0, -115.0), (51.0, -100.0), (36.0, -88.0)]), brun, roux);
    traits(&u, 2.0, &[&[(42.0, -103.0), (49.0, -109.0), (55.0, -116.0)]]);
    // Le bec ; puis une boule : le dos brun, la gorge orange jusqu'au-dessus de l'œil, le ventre blanc.
    q.trait_de(3.4).forme(&lisse(&[(-34.0, -126.0), (-46.0, -122.0), (-60.0, -112.0), (-47.0, -107.0), (-34.0, -104.0)]), hex(0xFFDC90), hex(0xEFA24C));
    traits(&q, 2.0, &[&[(-40.0, -113.0), (-48.0, -113.4), (-56.0, -112.4)]]);
    let tour = lisse(&[(0.0, -65.0), (-22.0, -69.0), (-38.0, -83.0), (-43.0, -102.0), (-41.0, -121.0), (-30.0, -136.0), (-12.0, -144.0), (8.0, -142.0), (27.0, -132.0), (40.0, -113.0), (42.0, -92.0), (28.0, -72.0)]);
    q.forme(&tour, hex(0xC79C84), hex(0xA98078));
    q.plein(&lisse(&[(0.0, -65.6), (-21.0, -69.6), (-37.0, -83.0), (-41.6, -97.0), (-14.0, -100.0), (10.0, -106.0), (27.0, -94.0), (31.0, -78.0), (24.0, -70.4)]), hex(0xFFFDF8), hex(0xE6E3F0));
    q.plein(&lisse(&[(-20.0, -77.0), (-34.0, -83.0), (-41.8, -99.0), (-41.6, -112.0), (-39.6, -123.0), (-31.0, -133.6), (-17.0, -136.0), (-3.0, -131.0), (6.0, -119.0), (7.0, -103.0), (-1.0, -87.0)]), hex(0xFFAE72), hex(0xEE6B4E));
    for (x, y) in [(-29.0, -88.0), (-17.0, -84.0), (-7.0, -91.0), (-22.0, -95.0)] {
        q.ligne(&poly(&[(x - 3.4, y - 3.2), (x, y), (x + 3.4, y - 3.2)]), 1.9, voile(0xFFDDB8, 0.85));
    }
    q.plein(&ellipse(-4.0, -139.0, 14.0, 3.2, 0.06, 16), voile(0xFFFFFF, 0.42), voile(0xFFFFFF, 0.25));
    cercle(&q, &tour, 4.5);
    yeux(&q, -21.0, -118.0, 0.0, 6.4, vie, 4.3);
    taches(&q, &[(-8.0, -106.0)], 6.4, 4.5, voile(0xFF7F8E, 0.85));
    // L'aile, qui frémit quand il se gonfle.
    let a = q.plie(vec2(16.0, -112.0), -0.24 * g, 1.0, 1.0).trait_de(3.8);
    a.forme(&lisse(&[(12.0, -110.0), (25.0, -118.0), (39.0, -108.0), (49.0, -88.0), (51.0, -74.0), (36.0, -76.0), (20.0, -86.0)]), brun, roux);
    traits(&a, 2.2, &[&[(21.0, -98.0), (30.0, -88.0), (41.0, -83.0)], &[(29.0, -106.0), (37.0, -95.0), (45.0, -89.0)]]);
    a.ligne(&courbe(&[(18.0, -109.0), (25.0, -113.0), (32.0, -109.0)]), 2.4, voile(0xFFFFFF, 0.4));
}

fn bonhomme(p: &Plume, vie: Option<f32>) {
    let (blanc, bleu, rouge, fonce) = (hex(0xFFFFFF), hex(0xC4D2F0), hex(0xF58079), hex(0xD0444F));
    let ombre = |q: &Plume, v: &[(f32, f32)]| pan(q, &lisse(v), voile(0x93ABDF, 0.4), voile(0x93ABDF, 0.4));
    // La boule du bas, dans sa neige.
    p.forme(&ellipse(0.0, -44.0, 61.0, 47.0, 0.0, 44), blanc, bleu);
    ombre(p, &[(37.0, -75.0), (50.0, -61.0), (55.0, -43.0), (48.0, -22.0), (36.0, -11.0), (14.0, -5.0), (33.0, -22.0), (42.0, -46.0)]);
    p.ligne(&courbe(&[(-49.0, -36.0), (-43.0, -57.0), (-29.0, -73.0)]), 5.0, voile(0xFFFFFF, 0.95));
    p.trait_de(3.8).forme(&lisse(&[(-68.0, 3.0), (-62.0, -8.0), (-48.0, -14.0), (-32.0, -10.0), (-14.0, -13.0), (6.0, -8.0), (28.0, -12.0), (48.0, -15.0), (64.0, -7.0), (70.0, 3.0), (0.0, 6.0)]), blanc, hex(0xCFDCF4));
    // Le haut penche un peu, et se balance ; il fait signe.
    let q = p.plie(vec2(0.0, -78.0), 0.05 + 0.018 * onde(vie, 3.6, 0.0), 1.0, 1.0);
    let p3 = q.trait_de(3.6);
    for (a, x, bras, doigts) in [
        (0.2 * onde(vie, 1.1, 0.0) * (0.35 + 0.65 * geste(vie, 5.2, 3.0, 0.0)), -34.0, [(-32.0, -122.0), (-58.0, -134.0), (-70.0, -158.0), (-75.0, -174.0)], [(-83.0, -164.0), (-62.0, -172.0)]),
        (0.04 * onde(vie, 3.6, 1.0), 36.0, [(34.0, -114.0), (58.0, -102.0), (71.0, -82.0), (77.0, -67.0)], [(82.0, -78.0), (64.0, -70.0)]),
    ] {
        let g = p3.plie(vec2(x, -122.0), a, 1.0, 1.0);
        for d in doigts {
            barre(&g, bras[2], d, 3.4, hex(0xB58878), hex(0xB58878));
        }
        membre(&g, &courbe(&bras), |k| 10.6 - 3.4 * k, hex(0x9A7070), hex(0xB58878));
    }
    // Le pan de l'écharpe, qui flotte derrière.
    let o = |k: f32| 5.0 * onde(vie, 1.9, -k);
    let pan1 = courbe(&[(24.0, -142.0), (42.0, -144.0 + o(0.6) * 0.5), (58.0, -135.0 + o(1.4)), (74.0, -137.0 + o(2.4))]);
    membre(&p3, &pan1, |k| 17.0 + 4.0 * k, hex(0x54A79F), hex(0x7CCBBE));
    rayures(&q, &pan1, &[0.45, 0.65, 0.85], 7.4);
    q.forme(&ellipse(1.0, -114.0, 41.0, 38.0, 0.0, 40), blanc, bleu);
    ombre(&q, &[(26.0, -139.0), (37.0, -122.0), (36.0, -101.0), (22.0, -84.0), (2.0, -79.0), (18.0, -92.0), (26.0, -112.0)]);
    q.ligne(&courbe(&[(-32.0, -108.0), (-29.0, -122.0), (-20.0, -132.0)]), 4.4, voile(0xFFFFFF, 0.95));
    for (x, y) in [(-8.0, -116.0), (-9.0, -98.0)] {
        q.trait_de(2.6).forme(&ellipse(x, y, 4.8, 4.8, 0.0, 14), rouge, fonce);
        q.rond(x - 1.4, y - 1.6, 1.4, voile(0xFFFFFF, 0.9));
    }
    // La tête : du charbon, une carotte, deux joues roses.
    let t = q.plie(vec2(2.0, -146.0), 0.04 * onde(vie, 3.6, 0.9), 1.0, 1.0);
    t.forme(&ellipse(2.0, -170.0, 36.0, 34.0, 0.0, 36), blanc, hex(0xD3DDF4));
    ombre(&t, &[(25.0, -190.0), (33.0, -174.0), (30.0, -156.0), (16.0, -143.0), (2.0, -140.0), (18.0, -154.0), (24.0, -172.0)]);
    yeux(&t, -1.5, -180.0, 13.5, 5.3, vie, 4.1);
    taches(&t, &[(-24.0, -165.0), (25.0, -165.0)], 5.6, 3.9, voile(0xF9A3A6, 0.85));
    taches(&t, &[(-13.0, -157.0), (-6.6, -152.8), (1.0, -151.4), (8.6, -152.8), (15.0, -157.0)], 2.2, 2.2, t.encre);
    t.trait_de(3.4).forme(&bords(&[&[(0.0, -174.0), (5.6, -167.6), (0.0, -161.0)], &[(0.0, -161.0), (-18.0, -160.6), (-41.0, -159.0)], &[(-41.0, -159.0), (-20.0, -168.0), (0.0, -174.0)]]), hex(0xFFB56A), hex(0xEE7F48));
    traits(&t, 1.8, &[&[(-7.0, -170.6), (-5.4, -168.0), (-6.0, -165.4)], &[(-17.0, -167.4), (-15.8, -165.0), (-16.4, -163.0)]]);
    // Le tour de l'écharpe et son bout court.
    let tour = courbe(&[(-28.0, -147.0), (-12.0, -139.0), (6.0, -137.0), (24.0, -141.0), (33.0, -149.0)]);
    let court = courbe(&[(16.0, -139.0), (19.0 + 0.4 * o(0.4), -122.0), (16.0 + o(1.0), -104.0)]);
    membre(&p3, &court, |k| 17.0 + 3.0 * k, hex(0x54A79F), hex(0x7CCBBE));
    rayures(&q, &court, &[0.45, 0.72], 7.0);
    membre(&p3, &tour, |_| 17.0, hex(0x7CCBBE), hex(0x54A79F));
    rayures(&q, &tour, &[0.14, 0.38, 0.62, 0.88], 6.4);
    // Le chapeau, un peu de travers, son ruban et sa neige.
    let c = t.va(0.0, -11.0).plie(vec2(4.0, -192.0), 0.13 + 0.03 * onde(vie, 3.6, 1.8), 1.0, 1.0);
    c.forme(&bords(&[&[(-20.0, -192.0), (-19.0, -212.0), (-23.0, -230.0)], &[(-23.0, -230.0), (4.0, -234.0), (30.0, -230.0)], &[(30.0, -230.0), (26.0, -212.0), (27.0, -192.0)], &[(27.0, -192.0), (4.0, -188.0), (-20.0, -192.0)]]), hex(0x8792C6), hex(0x5B679F));
    c.plein(&poly(&[(-17.6, -207.0), (4.0, -205.0), (24.6, -207.0), (24.8, -196.0), (4.0, -193.0), (-17.8, -196.0)]), rouge, fonce);
    c.ligne(&courbe(&[(-15.0, -225.0), (-13.4, -216.0), (-13.8, -210.0)]), 3.2, voile(0xFFFFFF, 0.55));
    c.trait_de(4.0).forme(&lisse(&[(-36.0, -190.0), (-22.0, -195.0), (4.0, -193.0), (30.0, -195.0), (44.0, -190.0), (30.0, -184.0), (4.0, -182.0), (-22.0, -184.0)]), hex(0x7E8AC0), hex(0x5B679F));
    c.trait_de(3.4).forme(&lisse(&[(-24.0, -230.0), (-14.0, -238.0), (6.0, -240.0), (24.0, -237.0), (31.0, -230.0), (20.0, -226.0), (8.0, -229.0), (-6.0, -225.0), (-16.0, -228.0)]), blanc, hex(0xDCE5F7));
}

fn marmotte(p: &Plume, vie: Option<f32>) {
    let (p3, poil, brun, patte) = (p.trait_de(3.7), hex(0xD9A87E), hex(0xAE7C62), hex(0x99706A));
    // Le terrier : un dôme de neige, son entrée sombre.
    p.forme(&lisse(&[(-66.0, 3.0), (-60.0, -7.0), (-44.0, -10.0), (-26.0, -22.0), (-14.0, -46.0), (6.0, -62.0), (30.0, -60.0), (52.0, -42.0), (62.0, -16.0), (66.0, 3.0), (0.0, 5.0)]), hex(0xFFFFFF), hex(0xC4D3F1));
    p.ligne(&courbe(&[(24.0, -56.0), (38.0, -49.0), (49.0, -36.0)]), 4.0, voile(0xFFFFFF, 0.95));
    p3.forme(&lisse(&[(-6.0, 0.0), (-4.0, -26.0), (8.0, -42.0), (26.0, -44.0), (40.0, -32.0), (46.0, -14.0), (46.0, 0.0), (20.0, 2.0)]), hex(0x5C6AA2), hex(0x8D9BCB));
    // Elle respire, regarde d'un côté, puis de l'autre, et siffle.
    let r = 0.012 * onde(vie, 2.4, 0.0);
    let q = p.va(-20.0, 0.0).plie(Vec2::ZERO, 0.012 * onde(vie, 4.8, 0.0), 1.0 - r, 1.0 + r);
    let q3 = q.trait_de(3.7);
    membre(&q3, &courbe(&[(20.0, -8.0), (38.0, -4.0), (52.0, -12.0 + 3.0 * onde(vie, 2.0, 0.0)), (59.0, -24.0 + 5.0 * onde(vie, 2.0, 0.4))]), |k| 13.0 + 6.0 * (k * PI).sin(), brun, hex(0x7C5A62));
    q.forme(&lisse(&symetrie(&[(0.0, 1.0), (30.0, -4.0), (36.0, -26.0), (32.0, -54.0), (22.0, -78.0), (0.0, -88.0)])), poil, brun);
    q.plein(&lisse(&symetrie(&[(0.0, -4.0), (20.0, -8.0), (24.0, -30.0), (18.0, -56.0), (0.0, -66.0)])), hex(0xFFE7C6), hex(0xF1CBA0));
    for (x, y) in [(-10.0, -22.0), (4.0, -18.0), (12.0, -28.0), (-4.0, -30.0)] {
        q.ligne(&poly(&[(x - 3.4, y - 3.2), (x, y), (x + 3.4, y - 3.2)]), 1.9, voile(0xCF9A72, 0.85));
    }
    // Où elle regarde : -1 à gauche, 1 à droite.
    let (sif, l) = (geste(vie, 6.4, 1.2, 3.9), vie.map_or(-0.35, |t| (3.0 * (t * TAU / 6.4).sin()).clamp(-1.0, 1.0)));
    for s in [-1.0f32, 1.0] {
        q3.forme(&ellipse(s * 17.0, -3.0, 14.0, 6.6, 0.0, 20), hex(0xC08E70), patte);
        traits(&q, 1.8, &[&[(s * 17.0 - 5.0, -5.0), (s * 17.0 - 6.0, 0.0)], &[(s * 17.0 + 2.0, -5.0), (s * 17.0 + 1.0, 0.0)]]);
        membre(&q3, &courbe(&[(s * 28.0, -58.0), (s * 27.0, -42.0), (s * 9.0, -40.0 - 2.0 * sif)]), |_| 14.0, hex(0xC4926F), hex(0xC4926F));
    }
    let h = q.plie(vec2(0.0, -80.0), 0.05 * l, 1.0, 1.0);
    for s in [-1.0f32, 1.0] {
        let x = s * 30.0 - 3.0 * l;
        h.trait_de(3.7).forme(&ellipse(x, -112.0, 9.0, 9.6, 0.0, 18), poil, brun);
        h.plein(&ellipse(x + s, -111.0, 4.4, 5.0, 0.0, 14), hex(0xF3B9A6), hex(0xE59E93));
    }
    h.forme(&lisse(&symetrie(&[(0.0, -66.0), (22.0, -71.0), (34.0, -86.0), (31.0, -106.0), (18.0, -121.0), (0.0, -125.0)])), poil, hex(0xC08E6E));
    // Le masque brun, le museau clair, la truffe, les deux dents.
    let f = h.va(7.0 * l, 0.0);
    f.plein(&lisse(&symetrie(&[(0.0, -90.0), (9.0, -96.0), (15.0, -112.0), (0.0, -118.0)])), voile(0x94685E, 0.75), voile(0x94685E, 0.55));
    f.plein(&lisse(&symetrie(&[(0.0, -69.6), (12.0, -72.0), (20.0, -82.0), (13.0, -93.0), (0.0, -96.0)])), hex(0xFFF1DC), hex(0xF6D7B4));
    f.trait_de(2.2).forme(&arrondi(-4.6, -81.0, 9.2, 8.6, 2.0), hex(0xFFFFFF), hex(0xF1EDF4));
    traits(&f, 1.5, &[&[(0.0, -80.0), (0.0, -73.0)]]);
    traits(&f, 2.6, &[&[(-11.0, -84.0), (-6.0, -80.0), (0.0, -83.0), (6.0, -80.0), (11.0, -84.0)]]);
    let o = 7.4 * (2.0 * sif).min(1.0);
    f.plein(&ellipse(0.0, -78.0, o, o, 0.0, 18), hex(0x7C4A5C), hex(0xC4606C));
    f.plein(&lisse(&symetrie(&[(0.0, -86.0), (3.4, -87.6), (6.0, -93.0), (0.0, -95.0)])), f.encre, f.encre);
    yeux(&f, 0.0, -99.0, 16.0, 5.0, vie, 4.1);
    taches(&f, &[(-24.0, -87.0), (24.0, -87.0)], 5.0, 3.5, voile(0xF58F86, 0.7));
    // Le bonnet et son pompon.
    let b = h.plie(vec2(0.0, -116.0), 0.03 * onde(vie, 2.4, 0.7), 1.0, 1.0).trait_de(4.0);
    b.forme(&ellipse(3.0, -148.0, 9.6, 9.2, 0.0, 20), hex(0xFFFFFF), hex(0xE2DDF0));
    b.forme(&lisse(&[(-27.0, -112.0), (-24.0, -128.0), (-10.0, -140.0), (8.0, -141.0), (22.0, -130.0), (27.0, -112.0), (0.0, -108.0)]), hex(0xC9B4EE), hex(0x9880CC));
    for (x, y) in [(-12.0f32, -128.0f32), (3.0, -132.0), (16.0, -126.0)] {
        b.plein(&etoile(x, y, 5.0, 0.3, 4, 0.0), hex(0xFFF6EA), hex(0xFFF6EA));
    }
    b.forme(&lisse(&symetrie(&[(0.0, -111.0), (16.0, -110.0), (31.0, -108.0), (30.0, -117.0), (16.0, -121.0), (0.0, -122.0)])), hex(0xFFFFFF), hex(0xE2DDF0));
    // Son coup de sifflet : trois petites ondes.
    for k in 0..3 {
        let a = (geste(vie, 6.4, 1.2, 3.9 - 0.16 * k as f32) * 1.4).min(1.0);
        q.ligne(&(-3..=3).map(|i| vec2(4.0, -80.0) + Vec2::from_angle(-0.16 + 0.1 * i as f32) * (40.0 + 7.5 * k as f32)).collect::<Vec<_>>(), 3.0, voile(0x5C6AA2, 0.95 * a));
    }
}

/// Un cadeau : sa boîte, son ruban, son nœud.
fn cadeau(p: &Plume, x: f32, l: f32, h: f32, c: (u32, u32), r: (u32, u32)) {
    let (q, c, r) = (p.trait_de(3.4), (hex(c.0), hex(c.1)), (hex(r.0), hex(r.1)));
    q.forme(&arrondi(x - l * 0.5, -h, l, h, 3.0), c.0, c.1);
    q.plein(&arrondi(x + l * 0.28, -h + 2.0, l * 0.22 - 2.0, h - 4.0, 1.0), voile(0x4A4A86, 0.18), voile(0x4A4A86, 0.18));
    q.forme(&arrondi(x - l * 0.55, -h - 3.0, l * 1.1, 9.0, 3.0), c.0, c.0);
    q.plein(&arrondi(x - 3.6, -h + 7.6, 7.2, h - 9.2, 0.5), r.0, r.1);
    q.plein(&arrondi(x - 3.6, -h - 1.4, 7.2, 5.8, 0.5), r.0, r.0);
    for s in [-1.0f32, 1.0] {
        q.forme(&ellipse(x + s * 7.4, -h - 8.0, 8.0, 5.0, -s * 0.5, 16), r.0, r.1);
    }
    q.forme(&ellipse(x, -h - 5.0, 3.8, 3.8, 0.0, 12), r.0, r.1);
}

fn sapin_decore(p: &Plume, vie: Option<f32>) {
    p.forme(&poly(&[(-11.0, -44.0), (11.0, -44.0), (13.0, -2.0), (-13.0, -2.0)]), hex(0xC4947E), hex(0x96706C));
    let vent = |k: f32| p.plie(vec2(0.0, -40.0), 0.012 * onde(vie, 4.4, -0.5 * k) * (0.4 + 0.3 * k), 1.0, 1.0);
    // Quatre étages, d'en bas vers le haut ; à chacun ses boules : rouge, or, bleu, rose.
    const C: [(u32, u32); 4] = [(0xF58079, 0xCB3F4C), (0xFFE08E, 0xE9A948), (0x9CC8F2, 0x5B8ED0), (0xF6B9D2, 0xDA7FA8)];
    let boules: [&[(f32, usize)]; 4] = [&[(-15.0, 0), (13.0, 2)], &[(-38.0, 2), (12.0, 0), (46.0, 1)], &[(-30.0, 1), (2.0, 3), (30.0, 0)], &[(-14.0, 0), (14.0, 2)]];
    for (n, (h, b, l)) in [(-150.0f32, -40.0f32, 80.0f32), (-206.0, -100.0, 66.0), (-250.0, -158.0, 51.0), (-284.0, -210.0, 35.0)].into_iter().enumerate() {
        let (q, e) = (&vent(n as f32), b - h);
        let m = |x: f32, y: f32| (l * x, h + e * y);
        let bas: Vec<_> = (0..=20).map(|i| i as f32 / 20.0).map(|k| (l * (1.0 - 2.0 * k), b + e * 0.2 * k * (1.0 - k) + 7.0 * (k * 5.0 * PI).sin().abs())).collect();
        let c = bords(&[&[m(-1.0, 1.0), m(-0.62, 0.7), m(-0.34, 0.38), (-4.0, h)], &[(4.0, h), m(0.34, 0.38), m(0.62, 0.7), m(1.0, 1.0)], &bas]);
        creux(q, &c, hex(0x8CC8AC), hex(0x3F8379));
        // Quelques aiguilles, puis la neige posée sur les branches.
        let mut lot = Lot::new(q);
        for k in 0..(l * 0.32) as u32 {
            let v = 0.36 + 0.56 * des(k, 51 + n as u32);
            let v = m((des(k, 55 + n as u32) - 0.5) * 1.4 * (0.2 + 0.72 * v), v);
            lot.chevron(v.0, v.1, 4.4, -5.0, 1.7, voile(0x2F6E6C, 0.5));
        }
        lot.envoie();
        for s in [-1.0f32, 1.0] {
            pan(q, &lisse(&[(0.97, 0.985), (0.8, 0.83), (0.62, 0.68), (0.52, 0.64), (0.5, 0.74), (0.6, 0.78), (0.62, 0.9), (0.74, 0.88), (0.82, 1.0)].map(|(x, y)| m(s * x, y))), hex(0xFFFFFF), hex(0xD9E4F7));
        }
        if n < 3 {
            pan(q, &lisse(&[m(-0.3, 0.62), m(-0.12, 0.55), m(0.12, 0.56), m(0.3, 0.63), m(0.22, 0.71), m(0.12, 0.66), m(0.02, 0.75), m(-0.1, 0.67), m(-0.2, 0.72)]), hex(0xFFFFFF), hex(0xDCE6F8));
        }
        cercle(q, &c, 4.5);
        // La guirlande d'un bord à l'autre, ses lumières qui respirent l'une après l'autre, les boules.
        let g = courbe(&[m(-0.66, 0.76), m(-0.3, 0.9), m(0.12, 0.88), m(0.6, 0.7)]);
        q.crayon(&g, 5.6);
        q.ligne(&g, 3.0, hex(0xFFE29A));
        for &(x, c) in boules[n] {
            q.trait_de(3.2).forme(&ellipse(x + 1.2 * onde(vie, 2.6, x), b + 9.0 - 0.0016 * x * x, 7.8, 7.8, 0.0, 20), hex(C[c].0), hex(C[c].1));
        }
        for &(x, _) in boules[n] {
            let (x, y) = (x + 1.2 * onde(vie, 2.6, x), b + 9.0 - 0.0016 * x * x);
            lot.trait_droit(vec2(x - 3.4, y - 8.6), vec2(x + 3.4, y - 8.6), 4.4, 4.4, q.encre, q.encre);
            lot.point(x - 2.4, y - 2.8, 2.1, voile(0xFFFFFF, 0.85));
        }
        for k in 0..5 {
            let (v, s) = (sur(&g, 0.08 + 0.21 * k as f32), vie.map_or(0.0, |t| (0.5 + 0.5 * (t * 1.5 - (k + 2 * n) as f32 * 0.9).sin()).powi(2)));
            let c = [0xFFF0A0, 0xFFC9BC, 0xBFE6FF][(k + n) % 3];
            lot.flou(v.x, v.y + 1.0, 5.0 + 11.0 * s, 5.0 + 11.0 * s, 0.05, voile(c, 0.95 * s));
            lot.point(v.x, v.y + 1.0, 4.4, q.encre);
            lot.point(v.x, v.y + 1.0, 2.9, mele(c, 0xFFFFFF, 0.3 + 0.5 * s));
        }
    }
    let q = vent(4.0);
    lueur(&q, 0.0, -286.0, 40.0, 40.0, voile(0xFFE9A0, if vie.is_some() { 0.6 + 0.25 * onde(vie, 3.4, 0.0) } else { 0.0 }));
    q.trait_de(4.0).forme(&etoile(0.0, -284.0, 20.0, 0.5, 5, 0.0), hex(0xFFF3B0), hex(0xFFC65A));
    q.plein(&poly(&[(0.0, -300.0), (-4.6, -289.0), (0.0, -284.0)]), voile(0xFFFFFF, 0.8), voile(0xFFFFFF, 0.5));
    // La neige au pied et les cadeaux.
    p.trait_de(3.4).forme(&lisse(&[(-58.0, 3.0), (-50.0, -8.0), (-26.0, -13.0), (0.0, -11.0), (28.0, -14.0), (54.0, -8.0), (62.0, 3.0), (0.0, 6.0)]), hex(0xFFFFFF), hex(0xCFDCF4));
    cadeau(p, -42.0, 34.0, 26.0, (0xF7A7A0, 0xDE6B6E), (0xFFF6E4, 0xF3DFC8));
    cadeau(&p.va(0.0, 2.0), 40.0, 40.0, 20.0, (0xBFD0F4, 0x8BA0D8), (0xFFE08E, 0xEDB556));
}

/// Un lapin blanc, derrière une vitre : il tient dans 30 unités. `d` : de quel côté va son regard.
fn lapin(p: &Plume, vie: Option<f32>, d: f32) {
    let q = p.trait_de(3.0);
    for (x, a) in [(6.0f32, 0.34f32), (-2.0, 0.02)] {
        let o = q.plie(vec2(x, -28.0), a - 0.2 * geste(vie, 4.4, 0.5, x), 1.0, 1.0);
        o.forme(&ellipse(x, -38.0, 4.6, 11.0, 0.0, 18), WHITE, hex(0xE6E8F6));
        o.plein(&ellipse(x, -37.0, 1.8, 7.0, 0.0, 12), hex(0xF9BFC4), hex(0xF9BFC4));
    }
    q.forme(&lisse(&[(-13.0, 0.0), (-11.0, -9.0), (0.0, -13.0), (12.0, -9.0), (15.0, 0.0)]), hex(0x7CCBBE), hex(0x54A79F));
    q.forme(&ellipse(0.0, -19.0, 15.6, 13.0, 0.0, 26), WHITE, hex(0xE3E6F5));
    yeux(&q, 5.6 * d + 0.5, -20.0, 5.5, 2.8, vie, 4.4);
    taches(&q, &[(5.6 * d + 0.4, -16.0)], 2.2, 1.5, hex(0xF08A90));
}

/// La chenille : ses crampons défilent, ses galets tournent.
fn chenille(p: &Plume, t: f32) {
    p.forme(&arrondi(-62.0, -50.0, 190.0, 50.0, 25.0), hex(0x7683B8), hex(0x46528A));
    let mut lot = Lot::new(p);
    for k in 0..36 {
        let (l, c) = (140.0, PI * 25.0);
        let d = ((k as f32 - t * 1.6) * (l + c) / 18.0).rem_euclid(2.0 * (l + c));
        let (s, d) = if d < l + c { (1.0, d) } else { (-1.0, d - l - c) };
        let n = if d < l { vec2(0.0, -s) } else { Vec2::from_angle((d - l) / 25.0 - PI * 0.5) * s };
        let v = vec2(33.0 + s * (d.min(l) - 70.0), -25.0) + n * 23.0;
        lot.trait_droit(v, v - n * 6.0, 5.4, 4.4, hex(0xB9C5E8), hex(0x8E9BCB));
    }
    lot.envoie();
    let s3 = p.trait_de(3.0);
    s3.forme(&arrondi(-51.0, -40.0, 168.0, 31.0, 15.0), hex(0x5A689C), hex(0x7F8DBE));
    for x in (0..6).map(|k| -35.0 + 27.2 * k as f32) {
        s3.forme(&ellipse(x, -24.0, 12.0, 12.0, 0.0, 24), hex(0xF1F5FD), hex(0xAEBCE0));
        for d in (0..3).map(|j| Vec2::from_angle(-t * 2.2 + j as f32 * TAU / 3.0) * 7.2) {
            lot.point(x + d.x, -24.0 + d.y, 1.8, hex(0x7F8DBE));
        }
        lot.point(x, -24.0, 4.2, hex(0xF08A4A));
    }
}

fn chasse_neige(p: &Plume, vie: Option<f32>) {
    let (t, sol, acier, gris) = (vie.unwrap_or(0.0), p.va(9.0, 0.0), hex(0xDCE4F6), hex(0xA9B6DA));
    let (orange, brique, sombre) = (hex(0xFFB765), hex(0xE8703F), hex(0x6A77AC));
    // Le moteur fait vibrer la caisse ; le pot d'échappement fume, un fanion flotte derrière.
    let q = &sol.va(0.0, 0.7 * onde(vie, 0.42, 0.0) + 0.8 * onde(vie, 2.3, 0.0));
    let q3 = q.trait_de(3.6);
    membre(&q3, &courbe(&[(82.0, -94.0), (82.0, -128.0), (84.0, -141.0), (94.0, -146.0)]), |_| 11.0, gris, acier);
    let mut lot = Lot::new(q);
    for u in (0..if vie.is_some() { 4 } else { 0 }).map(|k| (t * 0.5 + k as f32 * 0.25).fract()) {
        lot.flou(98.0 + 24.0 * u, -149.0 - 20.0 * u, 5.0 + 10.0 * u, 5.0 + 9.0 * u, 0.2, voile(0xFFFFFF, 0.8 * (1.0 - u)));
    }
    let f = 2.6 * onde(vie, 1.2, 0.0);
    q3.tige(&poly(&[(125.0, -94.0), (125.0, -172.0)]), 2.0, hex(0xE4EAF8));
    q3.forme(&poly(&[(126.0, -175.0), (112.0, -172.0 + f * 0.4), (95.0, -163.0 + f), (112.0, -156.0 + f * 0.6), (126.0, -153.0)]), hex(0x7CCBBE), hex(0x54A79F));
    q3.forme(&arrondi(92.0, -114.0, 36.0, 20.0, 4.0), hex(0x98A3CF), sombre);
    q3.forme(&lisse(&[(89.0, -112.0), (94.0, -121.0), (108.0, -124.0), (124.0, -120.0), (131.0, -112.0), (121.0, -108.0), (110.0, -111.0), (99.0, -108.0)]), hex(0xFFFFFF), hex(0xDCE5F7));
    // La cabine vitrée, un lapin au volant ; le toit, ses phares, le gyrophare.
    q.forme(&poly(&[(-28.0, -92.0), (-12.0, -158.0), (64.0, -158.0), (72.0, -92.0)]), orange, hex(0xF08A4A));
    let vitres = [poly(&[(-17.0, -98.0), (-4.0, -149.0), (9.0, -149.0), (6.0, -98.0)]), poly(&[(14.0, -98.0), (17.0, -149.0), (56.0, -149.0), (62.0, -98.0)])];
    for v in &vitres {
        q3.forme(v, hex(0xE9F6FD), hex(0xA9D3EF));
    }
    lapin(&q.va(37.0, -98.0), vie, -1.0);
    for (v, x) in vitres.iter().zip([-6.0f32, 48.0]) {
        q.plein(&poly(&[(x - 1.0, -147.0), (x + 7.0, -147.0), (x + 3.0, -100.0), (x - 6.0, -100.0)]), voile(0xFFFFFF, 0.65), voile(0xFFFFFF, 0.25));
        cercle(&q3, v, 3.6);
    }
    let k = 0.5 + 0.5 * onde(vie, 2.6, 0.0);
    lot.flou(46.0, -180.0, 20.0 + 12.0 * k, 18.0 + 10.0 * k, 0.1, voile(0xFFC45E, if vie.is_some() { 0.3 + 0.4 * k } else { 0.0 }));
    lot.flou(-92.0, -76.0, 58.0, 30.0, 0.1, voile(0xFFF0B0, if vie.is_some() { 0.55 } else { 0.0 }));
    lot.envoie();
    q3.forme(&arrondi4(37.0, -188.0, 18.0, 18.0, [9.0, 9.0, 1.0, 1.0]), hex(0xFFE3A0), hex(0xF7A548));
    q3.forme(&arrondi(-22.0, -169.0, 96.0, 13.0, 6.0), hex(0xFFF8EC), hex(0xE9DDE2));
    // La caisse : un capot court, une bande crème, une portière, des ouïes ; quatre phares.
    q.forme(&bords(&[&[(-70.0, -42.0), (-74.0, -66.0), (-66.0, -88.0), (-54.0, -97.0)], &[(-54.0, -97.0), (128.0, -97.0)], &[(128.0, -97.0), (134.0, -88.0), (133.0, -42.0)], &[(133.0, -42.0), (-70.0, -42.0)]]), orange, brique);
    q.plein(&poly(&[(-71.4, -66.0), (131.4, -66.0), (131.4, -57.0), (-70.6, -57.0)]), hex(0xFFF4E0), hex(0xF6DFC8));
    q.ligne(&courbe(&[(-62.0, -84.0), (-52.0, -91.6), (-34.0, -92.4), (4.0, -92.6)]), 3.4, voile(0xFFFFFF, 0.65));
    joints(q, 2.6, &[(96.0, -88.0, 94.0, -73.0), (104.4, -88.0, 102.4, -73.0), (112.8, -88.0, 110.8, -73.0), (121.2, -88.0, 119.2, -73.0), (14.0, -96.0, 14.0, -50.0), (66.0, -96.0, 66.0, -50.0), (50.0, -80.0, 59.0, -80.0)]);
    for (x, y, r) in [(-34.0, -78.0, 8.6), (-56.0, -78.0, 7.6), (-10.0, -173.0, 6.2), (6.0, -173.0, 6.2)] {
        q3.forme(&ellipse(x, y, r, r * 1.05, 0.0, 20), hex(0xFFFBE2), hex(0xFFD77E));
        lot.point(x - r * 0.3, y - r * 0.35, r * 0.28, WHITE);
    }
    lot.envoie();
    chenille(&sol, t);
    // Les vérins, puis la lame : concave, rayée en haut, son tranchant en bas.
    barre(&q3, (-58.0, -58.0), (-92.0, -48.0), 7.4, acier, gris);
    barre(&q3, (-56.0, -30.0), (-90.0, -24.0), 8.4, hex(0xF08A4A), brique);
    let l = &sol.va(0.0, 0.9 * onde(vie, 2.3, 0.9));
    let pres = courbe(&[(-70.0, -100.0), (-84.0, -78.0), (-88.0, -47.0), (-83.0, -18.0), (-70.0, 3.0)]);
    let loin = courbe(&[(-139.0, -113.0), (-152.0, -90.0), (-156.0, -59.0), (-151.0, -31.0), (-139.0, -10.0)]);
    let b = |a: f32, k: f32| sur(&pres, k).lerp(sur(&loin, k), a);
    let rang = |k: f32, a0: f32, a1: f32| -> Vec<Vec2> { (0..=6).map(|i| b(a0 + (a1 - a0) * i as f32 / 6.0, k)).collect() };
    let lame: Vec<Vec2> = pres.iter().chain(loin.iter().rev()).copied().collect();
    creux(l, &lame, hex(0xF4F7FE), hex(0xB4C2E6));
    for (k0, k1, a, c, d) in [(0.24, 0.56, 0x7F93CC, 0.0, 0.5), (0.56, 0.86, 0x7F93CC, 0.5, 0.0), (0.02, 0.17, 0xFFC974, 1.0, 1.0), (0.88, 0.98, 0x7C89BC, 1.0, 1.0)] {
        etoffe(l, &rang(k0, 0.03, 0.97), &rang(k1, 0.03, 0.97), voile(a, c), voile(a, d));
    }
    for a in [0.06, 0.3, 0.54, 0.78] {
        etoffe(l, &[b(a, 0.02), b(a + 0.12, 0.02)], &[b(a + 0.08, 0.17), b(a + 0.2, 0.17)], hex(0xEE6A4C), hex(0xDB5046));
    }
    l.crayon(&rang(0.18, 0.0, 1.0), 2.6);
    l.ligne(&(1..9).map(|i| b(0.86, 0.22 + 0.06 * i as f32)).collect::<Vec<_>>(), 3.0, voile(0xFFFFFF, 0.9));
    cercle(l, &lame, 4.5);
    // Le bourrelet de neige qu'elle pousse, et la gerbe qui en jaillit.
    for k in 0..if vie.is_some() { 16u32 } else { 0 } {
        let u = (t * (0.6 + 0.3 * des(k, 61)) + (k * 7 % 16) as f32 / 16.0).fract();
        let (x, h) = (-104.0 - 2.6 * k as f32 - (6.0 + 8.0 * des(k, 65)) * u, 14.0 + 40.0 * des(k, 64));
        let (y, r) = (-14.0 - h * 4.0 * u * (1.0 - u), (3.8 - 2.0 * des(k, 66)) * (1.0 - 0.4 * u));
        lot.point(x + 0.6, y + 1.0, r + 1.2, voile(0x7C93CE, 0.7 * (1.0 - u * u)));
        lot.point(x, y, r, voile(0xFFFFFF, 1.0 - u * u));
    }
    lot.envoie();
    let g = 1.6 * onde(vie, 1.1, 0.0);
    sol.trait_de(4.0).forme(&lisse(&[(-154.0, 4.0), (-157.0, -8.0), (-149.0, -20.0 - g), (-136.0, -18.0), (-125.0, -27.0 + g), (-109.0, -23.0), (-99.0, -14.0 - g * 0.6), (-84.0, -14.0), (-71.0, -7.0), (-66.0, 4.0), (-112.0, 7.0)]), hex(0xFFFFFF), hex(0xCBD8F3));
    sol.ligne(&courbe(&[(-142.0, -11.0 - g * 0.6), (-133.0, -10.0), (-123.0, -17.0 + g * 0.6)]), 2.8, voile(0xA9BCE6, 0.8));
}

fn telepherique(p: &Plume, vie: Option<f32>) {
    // Le câble passe à la hauteur `C`, avec sa pente ; le chariot la suit.
    const C: f32 = -221.0;
    let (p, metal, sombre) = (&p.va(9.0, 0.0), hex(0x98A3CF), hex(0x6A77AC));
    let k = p.plie(vec2(0.0, C), 0.333f32.atan(), 1.0, 1.0).trait_de(3.6);
    k.trait_de(3.0).tige(&poly(&[(-101.0, C), (101.0, C)]), 2.6, hex(0xC6D1EC));
    for x in [-37.0f32, -15.0, 15.0, 37.0] {
        k.forme(&ellipse(x, C - 9.0, 9.0, 9.0, 0.0, 22), hex(0xF1F5FD), hex(0xA9B8DE));
    }
    k.forme(&poly(&[(-46.0, C - 13.0), (46.0, C - 13.0), (49.0, C - 8.5), (46.0, C - 4.0), (26.0, C - 1.0), (13.0, C + 11.0), (-13.0, C + 11.0), (-26.0, C - 1.0), (-46.0, C - 4.0), (-49.0, C - 8.5)]), metal, sombre);
    taches(&k, &[(-37.0, C - 8.4), (-15.0, C - 8.4), (15.0, C - 8.4), (37.0, C - 8.4)], 1.9, 1.9, hex(0xDCE4F6));
    // La cabine se balance dessous.
    let q = &p.plie(vec2(0.0, C + 2.0), 0.04 * onde(vie, 4.8, 0.0), 1.0, 1.0);
    let q3 = q.trait_de(3.6);
    membre(q, &courbe(&[(0.0, C + 2.0), (9.0, C + 14.0), (12.0, C + 32.0), (4.0, C + 50.0), (0.0, C + 66.0)]), |k| 12.0 + 3.0 * k, metal, hex(0x7683B8));
    q3.forme(&ellipse(0.0, C + 2.0, 7.0, 7.0, 0.0, 18), hex(0xF1F5FD), hex(0xA9B8DE));
    // Les skis, dans leur panier, dehors.
    for (x, h, c, d) in [(-109.0f32, -122.0f32, 0xFFE08Eu32, 0xF1B354u32), (-100.0, -130.0, 0xA5E3E0, 0x4FAABB)] {
        q3.forme(&lisse(&[(x - 4.6, -20.0), (x - 4.6, -60.0), (x - 5.2, h + 14.0), (x, h), (x + 5.2, h + 14.0), (x + 4.6, -60.0), (x + 4.6, -20.0), (x, -17.0)]), hex(c), hex(d));
    }
    q.ligne(&poly(&[(-111.0, -102.0), (-110.8, -44.0)]), 1.3, voile(0xFFFFFF, 0.75));
    q3.forme(&arrondi(-117.0, -38.0, 30.0, 26.0, 5.0), metal, sombre);
    q3.forme(&arrondi(-116.0, -84.0, 28.0, 8.0, 4.0), metal, sombre);
    // Le corps crème, ses quatre vitres et leurs passagers.
    let corps = bords(&[&[(-94.0, -150.0), (0.0, -152.0), (92.0, -148.0)], &[(92.0, -148.0), (96.0, -90.0), (90.0, -30.0), (78.0, -6.0)], &[(78.0, -6.0), (60.0, 0.0), (-66.0, 0.0), (-82.0, -6.0)], &[(-82.0, -6.0), (-93.0, -30.0), (-98.0, -90.0), (-94.0, -150.0)]]);
    q.forme(&corps, hex(0xFFFBF2), hex(0xF1E4E4));
    let vitres = [(-87.0f32, 40.0f32), (-41.0, 42.0), (7.0, 40.0), (57.0, 30.0)].map(|(x, l)| arrondi4(x, -135.0, l, 72.0, [7.0, 7.0, 1.0, 1.0]));
    for v in &vitres {
        q3.forme(v, hex(0xDDF0FB), hex(0xA5CFEE));
    }
    passagers(q, vie);
    let u = 3.0 * onde(vie, 4.8, 0.8);
    let mut l = Lot::new(q);
    for x in [-76.0f32, -9.0, 34.0, 74.0].map(|x| x + u) {
        l.forme(&poly(&[(x - 1.0, -133.0), (x + 8.0, -133.0), (x - 2.0, -73.0), (x - 9.0, -73.0)]), voile(0xFFFFFF, 0.42), voile(0xFFFFFF, 0.12));
    }
    l.envoie();
    for v in &vitres {
        cercle(&q3, v, 3.6);
    }
    // Le bas rouge, sa bande, le bout à l'ombre, les portes, le cristal.
    q.forme(&bords(&[&[(-97.0, -66.0), (0.0, -64.0), (95.0, -66.0)], &[(95.0, -66.0), (90.0, -30.0), (78.0, -6.0)], &[(78.0, -6.0), (60.0, 0.0), (-66.0, 0.0), (-82.0, -6.0)], &[(-82.0, -6.0), (-93.0, -30.0), (-97.0, -66.0)]]), hex(0xF5817A), hex(0xCE4450));
    let mut l = Lot::new(q);
    l.forme(&poly(&[(-86.0, -20.0), (0.0, -18.0), (82.6, -20.0), (79.0, -13.0), (0.0, -11.0), (-83.0, -13.0)]), hex(0xFFF4E6), hex(0xF3DCD2));
    l.forme(&poly(&[(53.0, -62.6), (92.0, -63.6), (87.0, -30.0), (75.6, -8.0), (60.0, -2.6), (53.0, -2.6)]), voile(0x8C2F55, 0.24), voile(0x8C2F55, 0.3));
    l.forme(&poly(&[(52.0, -146.0), (90.0, -145.0), (92.6, -90.0), (92.0, -69.0), (52.0, -69.0)]), voile(0x8F9BD0, 0.2), voile(0x8F9BD0, 0.24));
    l.forme(&arrondi(-90.0, -58.5, 40.0, 3.2, 1.6), voile(0xFFFFFF, 0.6), voile(0xFFFFFF, 0.5));
    l.envoie();
    joints(q, 2.8, &[(52.0, -148.0, 52.0, -2.0), (-44.0, -64.0, -44.0, -2.0), (4.0, -64.0, 4.0, -2.0)]);
    q3.forme(&ellipse(-20.0, -40.0, 14.6, 14.6, 0.0, 26), hex(0xFFFDF6), hex(0xF1E4E8));
    cristal(q, -20.0, -40.0, 10.0, 2.2, hex(0xE0606A));
    // Le toit et sa neige, dont il tombe un peu de poudre.
    q.forme(&arrondi(-101.0, -162.0, 200.0, 17.0, 8.0), hex(0xE8666A), hex(0xB93C4E));
    q3.forme(&lisse(&[(-94.0, -160.0), (-86.0, -172.0), (-60.0, -175.0), (-34.0, -172.0), (-14.0, -164.0), (6.0, -162.0), (26.0, -168.0), (56.0, -174.0), (82.0, -171.0), (93.0, -160.0), (78.0, -154.0), (62.0, -158.0), (40.0, -152.0), (14.0, -156.0), (-16.0, -152.0), (-40.0, -157.0), (-64.0, -152.0), (-82.0, -156.0)]), hex(0xFFFFFF), hex(0xD3DFF5));
    poudre(p, vie, 71, (-90.0, 90.0), (-60.0, 40.0));
}

/// Un enfant casqué, un ours en bonnet qui salue, et un lapin qui se baisse parfois pour rire.
fn passagers(p: &Plume, vie: Option<f32>) {
    let q = p.trait_de(3.0);
    let e = q.plie(vec2(-67.0, -66.0), 0.05 * onde(vie, 3.4, 0.0), 1.0, 1.0);
    e.forme(&lisse(&[(-84.0, -64.0), (-81.0, -76.0), (-67.0, -80.0), (-53.0, -76.0), (-50.0, -64.0)]), hex(0xC9B4EE), hex(0x9880CC));
    e.forme(&ellipse(-67.0, -91.0, 13.4, 13.0, 0.0, 24), hex(0xFFE3CC), hex(0xF6C3A8));
    e.forme(&lisse(&[(-82.0, -93.0), (-79.0, -106.0), (-67.0, -112.0), (-55.0, -106.0), (-52.0, -93.0), (-67.0, -98.0)]), hex(0xFFD98A), hex(0xF1AE52));
    e.trait_de(2.6).forme(&arrondi(-78.0, -99.0, 22.0, 9.0, 4.4), hex(0x9FD8F0), hex(0x5F9CD0));
    e.ligne(&poly(&[(-74.0, -96.6), (-68.0, -96.6)]), 1.3, voile(0xFFFFFF, 0.9));
    sourire(&e, -67.0, -85.0, 4.0, 2.2);
    let (o, poil, brun) = (q.plie(vec2(-28.0, -64.0), 0.04 * onde(vie, 3.9, 1.0), 0.92, 0.92), hex(0xD0A080), hex(0xAE7C68));
    o.forme(&lisse(&[(-39.0, -64.0), (-36.0, -76.0), (-20.0, -81.0), (-6.0, -76.0), (-3.0, -64.0)]), hex(0x7CCBBE), hex(0x54A79F));
    for x in [-33.0, -9.0] {
        o.forme(&ellipse(x, -107.0, 5.0, 5.0, 0.0, 14), poil, brun);
    }
    o.forme(&ellipse(-21.0, -93.0, 16.0, 16.0, 0.0, 26), poil, brun);
    taches(&o, &[(-22.0, -86.0)], 8.6, 6.6, hex(0xFAE0C4));
    taches(&o, &[(-22.0, -89.6)], 3.2, 2.2, o.encre);
    sourire(&o, -22.0, -85.0, 3.4, 1.8);
    yeux(&o, -21.5, -94.0, 7.5, 2.4, vie, 4.4);
    o.forme(&lisse(&[(-36.0, -102.0), (-32.0, -113.0), (-21.0, -118.0), (-10.0, -113.0), (-6.0, -102.0), (-21.0, -105.0)]), hex(0xF58079), hex(0xD0444F));
    o.forme(&ellipse(-21.0, -121.0, 5.0, 4.8, 0.0, 14), WHITE, hex(0xE6E3F0));
    let m = q.plie(vec2(-5.0, -68.0), 0.2 * onde(vie, 1.2, 0.0) * geste(vie, 5.6, 2.8, 0.0), 1.0, 1.0);
    membre(&m, &courbe(&[(-9.0, -66.0), (-5.0, -77.0), (-6.0, -92.0)]), |_| 11.0, brun, poil);
    let y = 58.0 * geste(vie, 7.0, 2.4, 3.0).sqrt();
    lapin(&q.va(27.0, -62.0 + y).plie(Vec2::ZERO, 0.0, 0.9, 0.9), vie, -0.2);
}
