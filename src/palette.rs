//! Couleurs des régions des six univers (verdict §3) et leur contrôle.
//!
//! Le verdict (§3.0) fixe trois exigences, vérifiées ici par les tests :
//!
//! - écart CIEDE2000 d'au moins 14,9 entre deux couleurs d'un univers en vision normale ;
//! - au moins 7,1 en simulation deutéranope et protanope, et 8,8 en tritanope (matrices de Machado,
//!   Oliveira et Fernandes 2009, sévérité 1,0) ;
//! - contraste WCAG d'au moins 3:1 entre chaque couleur et le « trait » de l'univers, qui sert à la fois
//!   aux frontières et au contour des pièces.
//!
//! Pur calcul, sans rendu : une couleur est un `u32` 0xRRGGBB.

/// La palette d'un univers.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub name: &'static str,
    /// Les 11 couleurs des régions, dans l'ordre du verdict (n° 1 à 11 aux indices 0 à 10).
    pub colors: [u32; 11],
    /// Le nom de chaque couleur, au même indice.
    pub names: [&'static str; 11],
    /// Ordre de prise des couleurs pour une grille de moins de 11 régions (indices dans `colors`).
    pub order: [u8; 11],
    /// Fond de l'écran (la première teinte quand le verdict donne un dégradé).
    pub background: u32,
    /// Le trait : frontières des régions et contour des pièces.
    pub stroke: u32,
    pub accent: u32,
}

/// Le Pré (verdict §3.1).
pub const PRE: Palette = Palette {
    name: "Le Pré",
    colors: [
        0xF6CD97, // 1. Miel
        0xCFE5F4, // 2. Ciel
        0xE9E3D6, // 3. Bouleau
        0xC7CA62, // 4. Pousse
        0xE2A4B5, // 5. Églantine
        0xB4BAEE, // 6. Lavande
        0xC5913A, // 7. Ocre
        0x86B67A, // 8. Mousse
        0xBE6B4E, // 9. Terre cuite
        0x558279, // 10. Sapin
        0x8F70B0, // 11. Bruyère
    ],
    names: [
        "Miel", "Ciel", "Bouleau", "Pousse", "Églantine", "Lavande", "Ocre", "Mousse", "Terre cuite", "Sapin", "Bruyère",
    ],
    order: [0, 10, 9, 1, 8, 7, 6, 5, 2, 4, 3],
    background: 0xF4EEDC,
    stroke: 0x382C23,
    accent: 0xE0663E,
};

/// Atelier (verdict §3.2).
pub const ATELIER: Palette = Palette {
    name: "Atelier",
    colors: [
        0xFAE672, // 1. Jaune
        0xD7E7FA, // 2. Bleu pâle
        0xF6B8C4, // 3. Rose
        0xF79341, // 4. Orange
        0x98DB9A, // 5. Vert tendre
        0x45ACE8, // 6. Azur
        0xD85445, // 7. Vermillon
        0x379185, // 8. Émeraude
        0x5869C3, // 9. Cobalt
        0xB077AE, // 10. Mauve
        0xADA695, // 11. Grège
    ],
    names: [
        "Jaune", "Bleu pâle", "Rose", "Orange", "Vert tendre", "Azur", "Vermillon", "Émeraude", "Cobalt", "Mauve", "Grège",
    ],
    order: [0, 8, 6, 1, 10, 5, 3, 9, 2, 4, 7],
    background: 0xF5F1E8,
    stroke: 0x23262E,
    accent: 0xE4572E,
};

/// Flotte (verdict §3.3).
pub const FLOTTE: Palette = Palette {
    name: "Flotte",
    colors: [
        0xEFD67C, // 1. Or stellaire
        0xC9D9E9, // 2. Givre
        0xEEA6C2, // 3. Nébuleuse
        0xF2804D, // 4. Réacteur
        0x88BE7E, // 5. Menthe
        0x29B1FB, // 6. Cyan
        0xCB4D63, // 7. Grenat
        0x289789, // 8. Sarcelle
        0x5157AD, // 9. Indigo
        0xB660C6, // 10. Magenta
        0x8D92AF, // 11. Lune
    ],
    names: [
        "Or stellaire", "Givre", "Nébuleuse", "Réacteur", "Menthe", "Cyan", "Grenat", "Sarcelle", "Indigo", "Magenta", "Lune",
    ],
    order: [0, 8, 5, 6, 10, 1, 3, 7, 9, 4, 2],
    background: 0x121A33,
    stroke: 0x0A0F22,
    accent: 0xFFB347,
};

/// Jardin (verdict §3.4).
pub const JARDIN: Palette = Palette {
    name: "Jardin",
    colors: [
        0xF1E4C6, // 1. Sable
        0xD6E8EE, // 2. Brume
        0xE0C0BB, // 3. Grès rose
        0xD6A267, // 4. Paille
        0xACCB9A, // 5. Lichen
        0x8FACC3, // 6. Ardoise
        0xB87862, // 7. Argile
        0x719486, // 8. Mousse
        0x7D7FA3, // 9. Glycine
        0xB389A0, // 10. Prune
        0xABA795, // 11. Pierre
    ],
    names: [
        "Sable", "Brume", "Grès rose", "Paille", "Lichen", "Ardoise", "Argile", "Mousse", "Glycine", "Prune", "Pierre",
    ],
    order: [4, 9, 0, 3, 8, 10, 6, 5, 1, 7, 2],
    background: 0xEDE7DA,
    stroke: 0x3A3632,
    accent: 0xC7473A,
};

/// Faïence (verdict §3.5).
pub const FAIENCE: Palette = Palette {
    name: "Faïence",
    colors: [
        0xF4E885, // 1. Jaune
        0xDAE6F8, // 2. Blanc bleuté
        0xE7B8C4, // 3. Rose
        0xFD9F53, // 4. Orange
        0xA0E7B3, // 5. Vert d'eau
        0x59ABDD, // 6. Bleu ciel
        0xBC533F, // 7. Sienne
        0x439070, // 8. Vert cuivre
        0x5568C2, // 9. Cobalt
        0x9C7298, // 10. Manganèse
        0xB1AC97, // 11. Étain
    ],
    names: [
        "Jaune", "Blanc bleuté", "Rose", "Orange", "Vert d'eau", "Bleu ciel", "Sienne", "Vert cuivre", "Cobalt", "Manganèse", "Étain",
    ],
    order: [0, 8, 6, 1, 5, 10, 9, 4, 3, 7, 2],
    background: 0xF7F3EA,
    stroke: 0x162447,
    accent: 0xE0A21C,
};

/// Lanternes (verdict §3.6).
pub const LANTERNES: Palette = Palette {
    name: "Lanternes",
    colors: [
        0xDDD483, // 1. Paille dorée
        0xBFD4E6, // 2. Clair de lune
        0xF9BBC4, // 3. Lotus
        0xD18D4E, // 4. Ambre
        0x84C291, // 5. Roseau
        0x539CD4, // 6. Lagon
        0xC25F50, // 7. Vermillon
        0x598A7E, // 8. Céladon
        0x4D5FB8, // 9. Indigo
        0xA966A0, // 10. Prune
        0x9694A5, // 11. Galet
    ],
    names: [
        "Paille dorée", "Clair de lune", "Lotus", "Ambre", "Roseau", "Lagon", "Vermillon", "Céladon", "Indigo", "Prune", "Galet",
    ],
    order: [0, 8, 6, 1, 7, 10, 4, 3, 2, 9, 5],
    background: 0x151833,
    stroke: 0x080A18,
    accent: 0xFFC86B,
};

/// Les six univers, dans l'ordre d'accès.
pub const ALL: [Palette; 6] = [PRE, ATELIER, FLOTTE, JARDIN, FAIENCE, LANTERNES];

/// Une couleur CIELAB (L*, a*, b*), illuminant D65.
pub type Lab = [f64; 3];

/// Les trois composantes 0..=255 d'une couleur 0xRRGGBB.
pub fn channels(hex: u32) -> [u8; 3] {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
}

/// Décode une composante sRGB (0..=255) en intensité linéaire 0..1 (IEC 61966-2-1).
///
/// Le seuil 0,04045 vaut aussi pour la luminance WCAG : son seuil historique 0,03928 donne le même
/// résultat sur 8 bits, aucune valeur k/255 ne tombant entre les deux.
pub fn srgb_to_linear(c: u8) -> f64 {
    let v = c as f64 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// La couleur 0xRRGGBB en RGB linéaire.
pub fn linear_rgb(hex: u32) -> [f64; 3] {
    channels(hex).map(srgb_to_linear)
}

/// Blanc de référence D65 (Y = 1).
const WHITE: [f64; 3] = [0.95047, 1.0, 1.08883];

/// RGB linéaire → XYZ (primaires sRGB, D65).
pub fn linear_to_xyz(rgb: [f64; 3]) -> [f64; 3] {
    let [r, g, b] = rgb;
    [
        0.4124564 * r + 0.3575761 * g + 0.1804375 * b,
        0.2126729 * r + 0.7151522 * g + 0.0721750 * b,
        0.0193339 * r + 0.1191920 * g + 0.9503041 * b,
    ]
}

/// XYZ → CIELAB, blanc D65.
pub fn xyz_to_lab(xyz: [f64; 3]) -> Lab {
    const EPS: f64 = 216.0 / 24389.0;
    const KAPPA: f64 = 24389.0 / 27.0;
    let f = |t: f64| if t > EPS { t.cbrt() } else { (KAPPA * t + 16.0) / 116.0 };
    let fx = f(xyz[0] / WHITE[0]);
    let fy = f(xyz[1] / WHITE[1]);
    let fz = f(xyz[2] / WHITE[2]);
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// RGB linéaire → CIELAB.
pub fn linear_to_lab(rgb: [f64; 3]) -> Lab {
    xyz_to_lab(linear_to_xyz(rgb))
}

/// La couleur 0xRRGGBB en CIELAB.
pub fn lab(hex: u32) -> Lab {
    linear_to_lab(linear_rgb(hex))
}

/// Écart CIEDE2000 (kL = kC = kH = 1), d'après Sharma, Wu et Dalal (2005).
pub fn ciede2000(lab1: Lab, lab2: Lab) -> f64 {
    let [l1, a1, b1] = lab1;
    let [l2, a2, b2] = lab2;
    let pow25_7 = 25f64.powi(7);

    let c_bar = ((a1 * a1 + b1 * b1).sqrt() + (a2 * a2 + b2 * b2).sqrt()) / 2.0;
    let c_bar7 = c_bar.powi(7);
    let g = 0.5 * (1.0 - (c_bar7 / (c_bar7 + pow25_7)).sqrt());
    let a1p = (1.0 + g) * a1;
    let a2p = (1.0 + g) * a2;
    let c1p = (a1p * a1p + b1 * b1).sqrt();
    let c2p = (a2p * a2p + b2 * b2).sqrt();
    // Teinte en degrés dans [0, 360) ; nulle pour une couleur sans chroma.
    let hue = |b: f64, ap: f64| {
        if b == 0.0 && ap == 0.0 {
            0.0
        } else {
            let h = b.atan2(ap).to_degrees();
            if h < 0.0 {
                h + 360.0
            } else {
                h
            }
        }
    };
    let h1p = hue(b1, a1p);
    let h2p = hue(b2, a2p);

    let dl = l2 - l1;
    let dc = c2p - c1p;
    let chroma_prod = c1p * c2p;
    let dh = if chroma_prod == 0.0 {
        0.0
    } else {
        let d = h2p - h1p;
        if d > 180.0 {
            d - 360.0
        } else if d < -180.0 {
            d + 360.0
        } else {
            d
        }
    };
    let dh_big = 2.0 * chroma_prod.sqrt() * (dh.to_radians() / 2.0).sin();

    let l_bar = (l1 + l2) / 2.0;
    let c_bar_p = (c1p + c2p) / 2.0;
    let h_bar = if chroma_prod == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };

    let cos_deg = |x: f64| x.to_radians().cos();
    let t = 1.0 - 0.17 * cos_deg(h_bar - 30.0) + 0.24 * cos_deg(2.0 * h_bar) + 0.32 * cos_deg(3.0 * h_bar + 6.0)
        - 0.20 * cos_deg(4.0 * h_bar - 63.0);
    let d_theta = 30.0 * (-((h_bar - 275.0) / 25.0).powi(2)).exp();
    let c_bar_p7 = c_bar_p.powi(7);
    let r_c = 2.0 * (c_bar_p7 / (c_bar_p7 + pow25_7)).sqrt();
    let l50 = (l_bar - 50.0).powi(2);
    let s_l = 1.0 + 0.015 * l50 / (20.0 + l50).sqrt();
    let s_c = 1.0 + 0.045 * c_bar_p;
    let s_h = 1.0 + 0.015 * c_bar_p * t;
    let r_t = -(2.0 * d_theta).to_radians().sin() * r_c;

    let (tl, tc, th) = (dl / s_l, dc / s_c, dh_big / s_h);
    (tl * tl + tc * tc + th * th + r_t * tc * th).sqrt()
}

/// Une vision : normale, ou un daltonisme complet simulé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vision {
    Normal,
    Deutan,
    Protan,
    Tritan,
}

/// Matrices de Machado, Oliveira et Fernandes (2009), sévérité 1,0, à appliquer au RGB **linéaire**.
const PROTAN: [[f64; 3]; 3] = [
    [0.152286, 1.052583, -0.204868],
    [0.114503, 0.786281, 0.099216],
    [-0.003882, -0.048116, 1.051998],
];
const DEUTAN: [[f64; 3]; 3] = [
    [0.367322, 0.860646, -0.227968],
    [0.280085, 0.672501, 0.047413],
    [-0.011820, 0.042940, 0.968881],
];
const TRITAN: [[f64; 3]; 3] = [
    [1.255528, -0.076749, -0.178779],
    [-0.078411, 0.930809, 0.147602],
    [0.004733, 0.691367, 0.303900],
];

/// La matrice de simulation d'une vision (`None` pour la vision normale).
pub fn machado(v: Vision) -> Option<&'static [[f64; 3]; 3]> {
    match v {
        Vision::Normal => None,
        Vision::Deutan => Some(&DEUTAN),
        Vision::Protan => Some(&PROTAN),
        Vision::Tritan => Some(&TRITAN),
    }
}

/// Ce que voit `v` d'une couleur en RGB linéaire : la matrice, puis un écrêtage dans [0, 1].
pub fn simulate(v: Vision, rgb: [f64; 3]) -> [f64; 3] {
    match machado(v) {
        None => rgb,
        Some(m) => {
            m.map(|row| (row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2]).clamp(0.0, 1.0))
        }
    }
}

/// La couleur 0xRRGGBB telle que la voit `v`, en CIELAB.
pub fn lab_seen(v: Vision, hex: u32) -> Lab {
    linear_to_lab(simulate(v, linear_rgb(hex)))
}

/// Luminance relative WCAG 2 d'une couleur 0xRRGGBB.
pub fn relative_luminance(hex: u32) -> f64 {
    let [r, g, b] = linear_rgb(hex);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Rapport de contraste WCAG 2 entre deux couleurs, de 1 à 21.
pub fn contrast(a: u32, b: u32) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Le plus petit écart CIEDE2000 entre deux couleurs de `colors` vues par `v`, avec la paire en cause.
pub fn min_distance(colors: &[u32], v: Vision) -> (f64, usize, usize) {
    let labs: Vec<Lab> = colors.iter().map(|&c| lab_seen(v, c)).collect();
    let mut best = (f64::INFINITY, 0, 0);
    for i in 0..labs.len() {
        for j in i + 1..labs.len() {
            let d = ciede2000(labs[i], labs[j]);
            if d < best.0 {
                best = (d, i, j);
            }
        }
    }
    best
}

/// Les minima d'une palette, à comparer aux seuils du verdict.
#[derive(Clone, Copy, Debug)]
pub struct Minima {
    /// Plus petit écart CIEDE2000 entre deux couleurs, en vision normale.
    pub normal: f64,
    pub deutan: f64,
    pub protan: f64,
    pub tritan: f64,
    /// Plus petit contraste WCAG entre une couleur et le trait.
    pub contrast: f64,
}

/// Seuils du verdict (§3.0), dans l'ordre des champs de [`Minima`].
pub const THRESHOLDS: Minima = Minima { normal: 14.9, deutan: 7.1, protan: 7.1, tritan: 8.8, contrast: 3.0 };

/// Mesure une palette.
pub fn minima(p: &Palette) -> Minima {
    let d = |v| min_distance(&p.colors, v).0;
    Minima {
        normal: d(Vision::Normal),
        deutan: d(Vision::Deutan),
        protan: d(Vision::Protan),
        tritan: d(Vision::Tritan),
        contrast: p.colors.iter().map(|&c| contrast(c, p.stroke)).fold(f64::INFINITY, f64::min),
    }
}

/// Les minima de chaque univers, dans l'ordre de [`ALL`].
pub fn all_minima() -> [(&'static str, Minima); 6] {
    ALL.map(|p| (p.name, minima(&p)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les 34 paires de Sharma, Wu et Dalal (2005), table 1 : L1 a1 b1, L2 a2 b2, ΔE00.
    const SHARMA: [[f64; 7]; 34] = [
        [50.0000, 2.6772, -79.7751, 50.0000, 0.0000, -82.7485, 2.0425],
        [50.0000, 3.1571, -77.2803, 50.0000, 0.0000, -82.7485, 2.8615],
        [50.0000, 2.8361, -74.0200, 50.0000, 0.0000, -82.7485, 3.4412],
        [50.0000, -1.3802, -84.2814, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, -1.1848, -84.8006, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, -0.9009, -85.5211, 50.0000, 0.0000, -82.7485, 1.0000],
        [50.0000, 0.0000, 0.0000, 50.0000, -1.0000, 2.0000, 2.3669],
        [50.0000, -1.0000, 2.0000, 50.0000, 0.0000, 0.0000, 2.3669],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0009, 7.1792],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0010, 7.1792],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0011, 7.2195],
        [50.0000, 2.4900, -0.0010, 50.0000, -2.4900, 0.0012, 7.2195],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0009, -2.4900, 4.8045],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0010, -2.4900, 4.8045],
        [50.0000, -0.0010, 2.4900, 50.0000, 0.0011, -2.4900, 4.7461],
        [50.0000, 2.5000, 0.0000, 50.0000, 0.0000, -2.5000, 4.3065],
        [50.0000, 2.5000, 0.0000, 73.0000, 25.0000, -18.0000, 27.1492],
        [50.0000, 2.5000, 0.0000, 61.0000, -5.0000, 29.0000, 22.8977],
        [50.0000, 2.5000, 0.0000, 56.0000, -27.0000, -3.0000, 31.9030],
        [50.0000, 2.5000, 0.0000, 58.0000, 24.0000, 15.0000, 19.4535],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.1736, 0.5854, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.2972, 0.0000, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 1.8634, 0.5757, 1.0000],
        [50.0000, 2.5000, 0.0000, 50.0000, 3.2592, 0.3350, 1.0000],
        [60.2574, -34.0099, 36.2677, 60.4626, -34.1751, 39.4387, 1.2644],
        [63.0109, -31.0961, -5.8663, 62.8187, -29.7946, -4.0864, 1.2630],
        [61.2901, 3.7196, -5.3901, 61.4292, 2.2480, -4.9620, 1.8731],
        [35.0831, -44.1164, 3.7933, 35.0232, -40.0716, 1.5901, 1.8645],
        [22.7233, 20.0904, -46.6940, 23.0331, 14.9730, -42.5619, 2.0373],
        [36.4612, 47.8580, 18.3852, 36.2715, 50.5065, 21.2231, 1.4146],
        [90.8027, -2.0831, 1.4410, 91.1528, -1.6435, 0.0447, 1.4441],
        [90.9257, -0.5406, -0.9208, 88.6381, -0.8985, -0.7239, 1.5381],
        [6.7747, -0.2908, -2.4247, 5.8714, -0.0985, -2.2286, 0.6377],
        [2.0776, 0.0795, -1.1350, 0.9033, -0.0636, -0.5514, 0.9082],
    ];

    #[test]
    fn ciede2000_sharma_pairs() {
        for (k, p) in SHARMA.iter().enumerate() {
            let (x, y) = ([p[0], p[1], p[2]], [p[3], p[4], p[5]]);
            let d = ciede2000(x, y);
            assert!((d - p[6]).abs() < 5e-5, "paire {} : {d:.6} au lieu de {}", k + 1, p[6]);
            // Symétrie.
            assert!((ciede2000(y, x) - d).abs() < 1e-9, "paire {} non symétrique", k + 1);
        }
        assert_eq!(ciede2000([50.0, 10.0, -5.0], [50.0, 10.0, -5.0]), 0.0);
    }

    #[test]
    fn lab_anchors() {
        let w = lab(0xFFFFFF);
        assert!((w[0] - 100.0).abs() < 1e-4 && w[1].abs() < 1e-3 && w[2].abs() < 1e-3, "{w:?}");
        let k = lab(0x000000);
        assert!(k.iter().all(|x| x.abs() < 1e-9), "{k:?}");
        // Rouge sRGB pur : L* 53,24, a* 80,09, b* 67,20 (valeurs usuelles, D65).
        let r = lab(0xFF0000);
        assert!((r[0] - 53.24).abs() < 0.01 && (r[1] - 80.09).abs() < 0.02 && (r[2] - 67.20).abs() < 0.02, "{r:?}");
    }

    #[test]
    fn machado_simulation() {
        for v in [Vision::Deutan, Vision::Protan, Vision::Tritan] {
            for row in machado(v).unwrap() {
                assert!((row.iter().sum::<f64>() - 1.0).abs() < 2e-6, "{v:?} : ligne {row:?}");
            }
            for g in [0x000000, 0x808080, 0xC0C0C0, 0xFFFFFF] {
                let (a, b) = (lab(g), lab_seen(v, g));
                assert!(ciede2000(a, b) < 0.01, "{v:?} change le gris {g:06X}");
            }
        }
        // Un orange et un vert-olive : nets en vision normale, confondus en deutéranope et protanope,
        // à peine changés en tritanope.
        let (r, g) = (0xE07040, 0x80A040);
        let d = |v| ciede2000(lab_seen(v, r), lab_seen(v, g));
        let normal = d(Vision::Normal);
        assert!(normal > 40.0, "{normal:.2}");
        assert!(d(Vision::Deutan) < normal / 4.0, "deutan {:.2}", d(Vision::Deutan));
        assert!(d(Vision::Protan) < normal / 4.0, "protan {:.2}", d(Vision::Protan));
        assert!(d(Vision::Tritan) > normal * 0.8, "tritan {:.2}", d(Vision::Tritan));
    }

    #[test]
    fn wcag_contrast_anchors() {
        assert!((contrast(0x000000, 0xFFFFFF) - 21.0).abs() < 1e-9);
        assert_eq!(contrast(0x777777, 0x777777), 1.0);
        assert_eq!(contrast(0x123456, 0xABCDEF), contrast(0xABCDEF, 0x123456));
        // Le verdict (§3.0, Traits) : hérisson #8A6248 sur Sapin #558279, 1,2:1.
        let c = contrast(0x8A6248, 0x558279);
        assert!((c - 1.2).abs() < 0.05, "{c:.3}");
    }

    #[test]
    fn orders_are_permutations() {
        for p in ALL {
            let mut seen = [false; 11];
            for &k in &p.order {
                assert!((k as usize) < 11 && !seen[k as usize], "{} : ordre {:?}", p.name, p.order);
                seen[k as usize] = true;
            }
        }
    }

    /// Le contrôle du verdict (§3.0) : chaque univers tient les cinq seuils, sans marge de tolérance.
    #[test]
    fn verdict_thresholds() {
        let t = THRESHOLDS;
        for (name, m) in all_minima() {
            assert!(m.normal >= t.normal, "{name} : écart normal {:.3} < {}", m.normal, t.normal);
            assert!(m.deutan >= t.deutan, "{name} : écart deutéranope {:.3} < {}", m.deutan, t.deutan);
            assert!(m.protan >= t.protan, "{name} : écart protanope {:.3} < {}", m.protan, t.protan);
            assert!(m.tritan >= t.tritan, "{name} : écart tritanope {:.3} < {}", m.tritan, t.tritan);
            assert!(m.contrast >= t.contrast, "{name} : contraste au trait {:.3} < {}", m.contrast, t.contrast);
        }
    }

    /// Affiche les minima (`cargo test --lib palette -- --nocapture`).
    #[test]
    fn print_minima() {
        println!("{:<10} {:>8} {:>8} {:>8} {:>8} {:>8}", "univers", "normal", "deutan", "protan", "tritan", "trait");
        for p in ALL {
            let m = minima(&p);
            println!(
                "{:<10} {:>8.3} {:>8.3} {:>8.3} {:>8.3} {:>8.3}",
                p.name, m.normal, m.deutan, m.protan, m.tritan, m.contrast
            );
            for v in [Vision::Normal, Vision::Deutan, Vision::Protan, Vision::Tritan] {
                let (d, i, j) = min_distance(&p.colors, v);
                println!("    {v:?} : {d:.3} entre {} et {}", p.names[i], p.names[j]);
            }
            let (k, c) = p
                .colors
                .iter()
                .enumerate()
                .map(|(k, &c)| (k, contrast(c, p.stroke)))
                .fold((0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
            println!("    trait : {c:.3} avec {}", p.names[k]);
        }
    }
}
