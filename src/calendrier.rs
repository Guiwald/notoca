//! Le Calendrier vivant (`docs/idees/oeufs_de_paques.md`, §2 et §3) : un socle purement fonctionnel,
//! sans horloge ni rendu, qui répond à deux questions :
//!
//! 1. **Quels événements du lot 1 sont actifs** pour un jour civil local (jours depuis le 1er janvier
//!    1970) et une heure locale (`evenements`, `evenements_seconde`) ;
//! 2. **À quelles dates tombent les repères mobiles et astronomiques** : Pâques (comput grégorien de
//!    Meeus, Jones et Butcher), Mardi gras, solstices et équinoxes (polynôme et termes périodiques de
//!    Meeus, ch. 27), et pleines lunes (table des 310 instants UT de 2026 à 2050 convertis en date de
//!    Madrid, puis mois synodique moyen au-delà).
//!
//! Règle n° 1 : **décor, jamais règle**. Ce module ne touche jamais `daily::level`, `daily::share_text`,
//! ni la grille, le chrono, les étoiles, les indices ou la série.

use crate::daily;

// -------------------------------------------------------------------------------------------------
// Événements du lot 1
// -------------------------------------------------------------------------------------------------

/// Les numéros de défi qui reçoivent une broderie sur le Rideau du défi (lot 1).
pub const NUMEROS_BRODES: [u32; 5] = [100, 365, 500, 1000, 1470];

/// Minute locale de début de la fenêtre des douze raisins : 23:59 (`23 × 60 + 59 = 1439`).
pub const DOUZE_RAISINS_MINUTE: u16 = 23 * 60 + 59;

/// Les douze raisins, comme à la Puerta del Sol : avant minuit, les « cuartos » (le piège : on n'y mange
/// rien) ; les douze coups de minuit tombent à 00:00:00 puis toutes les [`DOUZE_RAISINS_PAS`] secondes, un
/// grain par coup. Le cadran s'affiche dès 23:59:45 le 31/12, et la gerbe jusqu'à 00:00:45 le 1/1.
pub const DOUZE_RAISINS_DEBUT_SEC: u32 = 23 * 3600 + 59 * 60 + 45;

/// L'intervalle entre deux coups de minuit (secondes).
pub const DOUZE_RAISINS_PAS: u32 = 3;

/// Un événement du Calendrier vivant (lot 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evenement {
    /// Nadal (24–26 décembre) : neige fine, houx au cadre, grelots à la victoire.
    Nadal,
    /// Inocentada (28 décembre) : bonhomme de papier dans le dos d'une pièce à l'écran de fin.
    Inocentada,
    /// Les douze raisins (31 décembre, de 23:59:48 à 00:00, hors grille).
    DouzeRaisins,
    /// Fève et Befana (6 janvier) : fève sous une pièce tirée par la date, balai dans le ciel.
    FeveEtBefana,
    /// Numéro brodé sur le Rideau du défi (#100, #365, #500, #1000, #1470).
    NumeroBrode(u32),
}

/// Seconde locale dans la journée (`0..86_400`), d'après l'heure UTC et le décalage horaire en minutes.
pub fn seconde_locale(unix_secs: f64, offset_min: i32) -> u32 {
    let local = (unix_secs + offset_min as f64 * 60.0).floor() as i64;
    local.rem_euclid(86_400) as u32
}

/// Minute locale dans la journée (`0..1440`), d'après l'heure UTC et le décalage horaire en minutes.
pub fn minute_locale(unix_secs: f64, offset_min: i32) -> u16 {
    (seconde_locale(unix_secs, offset_min) / 60) as u16
}

/// Événements du lot 1 actifs pour le jour local `jour` (jours depuis 1970) et la `minute` locale
/// (`0..1440`).
///
/// Pour les douze raisins du 31 décembre, qui commencent exactement à 23:59:48, cette fonction signale
/// l'événement durant toute la minute `23:59` (`minute == 1439`). Utiliser [`evenements_seconde`] ou
/// [`grain_douze_raisins`] pour le déclenchement exact à la seconde (`23:59:48..24:00:00`).
pub fn evenements(jour: u32, minute: u16) -> Vec<Evenement> {
    let (_, m, d) = daily::ymd(jour);
    let mut out = evenements_du_jour(jour, m, d);
    if (m == 12 && d == 31 && minute == DOUZE_RAISINS_MINUTE) || (m == 1 && d == 1 && minute == 0) {
        out.push(Evenement::DouzeRaisins);
    }
    out
}

/// Événements du lot 1 actifs pour le jour local `jour` (jours depuis 1970) et la `seconde` locale
/// (`0..86_400`). Les douze raisins ne sont actifs que le 31 décembre entre `23:59:48` et `23:59:59`
/// inclus (`86_388..86_400`).
pub fn evenements_seconde(jour: u32, seconde: u32) -> Vec<Evenement> {
    let (_, m, d) = daily::ymd(jour);
    let mut out = evenements_du_jour(jour, m, d);
    if grain_douze_raisins(jour, seconde).is_some() {
        out.push(Evenement::DouzeRaisins);
    }
    out
}

/// Numéro du coup de cloche (`1..=12`) pendant les douze raisins du 31 décembre (`23:59:48..=23:59:59`),
/// ou `None` en dehors de ces douze secondes.
pub fn grain_douze_raisins(jour: u32, seconde: u32) -> Option<u8> {
    let (_, m, d) = daily::ymd(jour);
    let fin = 12 * DOUZE_RAISINS_PAS;
    if m == 12 && d == 31 && (DOUZE_RAISINS_DEBUT_SEC..86_400).contains(&seconde) {
        // Les cuartos : le cadran attend, aucun grain.
        Some(0)
    } else if m == 1 && d == 1 && seconde < fin {
        Some((seconde / DOUZE_RAISINS_PAS + 1) as u8)
    } else if m == 1 && d == 1 && seconde < fin + 9 {
        // Les douze grains mangés : la gerbe.
        Some(12)
    } else {
        None
    }
}

fn evenements_du_jour(jour: u32, m: u32, d: u32) -> Vec<Evenement> {
    let mut out = Vec::new();
    if m == 12 && (24..=26).contains(&d) {
        out.push(Evenement::Nadal);
    }
    if m == 12 && d == 28 {
        out.push(Evenement::Inocentada);
    }
    if m == 1 && d == 6 {
        out.push(Evenement::FeveEtBefana);
    }
    if jour >= daily::DAY0 {
        let n = daily::number(jour);
        if NUMEROS_BRODES.contains(&n) {
            out.push(Evenement::NumeroBrode(n));
        }
    }
    out
}

// -------------------------------------------------------------------------------------------------
// Pâques (comput grégorien) et Mardi gras
// -------------------------------------------------------------------------------------------------

/// Mois (`3` ou `4`) et jour du dimanche de Pâques dans le calendrier grégorien, par l'algorithme
/// anonyme de Meeus, Jones et Butcher (11 étapes d'entiers, valable pour toute année `>= 1583`).
pub fn paques_md(annee: i32) -> (u32, u32) {
    let a = annee.rem_euclid(19);
    let b = annee.div_euclid(100);
    let c = annee.rem_euclid(100);
    let d = b.div_euclid(4);
    let e = b.rem_euclid(4);
    let f = (b + 8).div_euclid(25);
    let g = (b - f + 1).div_euclid(3);
    let h = (19 * a + b - d - g + 15).rem_euclid(30);
    let i = c.div_euclid(4);
    let k = c.rem_euclid(4);
    let l = (32 + 2 * e + 2 * i - h - k).rem_euclid(7);
    let m = (a + 11 * h + 22 * l).div_euclid(451);
    let n = h + l - 7 * m + 114;
    let mois = n.div_euclid(31) as u32;
    let jour = (n.rem_euclid(31) + 1) as u32;
    (mois, jour)
}

/// Dimanche de Pâques (jours depuis le 1er janvier 1970, pour `annee >= 1970`).
pub fn paques(annee: i32) -> u32 {
    let (m, d) = paques_md(annee);
    daily::days_from_ymd(annee, m, d)
}

/// Mardi gras : 47 jours avant Pâques (jours depuis le 1er janvier 1970, pour `annee >= 1970`).
pub fn mardi_gras(annee: i32) -> u32 {
    paques(annee) - 47
}

// -------------------------------------------------------------------------------------------------
// Solstices et équinoxes (Jean Meeus, Astronomical Algorithms, 2e éd., ch. 27)
// -------------------------------------------------------------------------------------------------

/// Les quatre instants astronomiques de l'année (équinoxes et solstices).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saison {
    EquinoxeMars,
    SolsticeJuin,
    EquinoxeSeptembre,
    SolsticeDecembre,
}

/// Jour julien de l'époque Unix (1970-01-01 00:00:00 UTC).
const JD_UNIX_EPOCH: f64 = 2_440_587.5;

/// Coefficients du polynôme de Meeus (Table 27.B, années 1000 à 3000) pour `JDE₀`.
const MEEUS_27B: [[f64; 5]; 4] = [
    // Équinoxe de mars
    [2_451_623.809_84, 365_242.374_04, 0.051_69, -0.004_11, -0.000_57],
    // Solstice de juin
    [2_451_716.567_67, 365_241.626_03, 0.003_25, 0.008_88, -0.000_30],
    // Équinoxe de septembre
    [2_451_810.217_15, 365_242.017_67, -0.115_75, 0.003_37, 0.000_78],
    // Solstice de décembre
    [2_451_900.059_52, 365_242.740_49, -0.062_23, -0.008_23, 0.000_32],
];

/// Les 24 termes périodiques de Meeus (Table 27.C) : `(A, B°, C°/siècle)`.
const MEEUS_27C: [(f64, f64, f64); 24] = [
    (485.0, 324.96, 1_934.136),
    (203.0, 337.23, 32_964.467),
    (199.0, 342.08, 20.186),
    (182.0, 27.85, 445_267.112),
    (156.0, 73.14, 45_036.886),
    (136.0, 171.52, 22_518.443),
    (77.0, 222.54, 65_928.934),
    (74.0, 296.72, 3_034.906),
    (70.0, 243.58, 9_037.513),
    (58.0, 119.81, 33_718.147),
    (52.0, 297.17, 150.678),
    (50.0, 21.02, 2_281.226),
    (45.0, 247.54, 29_929.562),
    (44.0, 325.15, 31_555.956),
    (29.0, 60.93, 4_443.417),
    (18.0, 155.12, 67_555.328),
    (17.0, 288.79, 4_562.452),
    (16.0, 198.04, 62_894.029),
    (14.0, 199.76, 31_436.921),
    (12.0, 95.39, 14_577.848),
    (12.0, 287.11, 31_931.756),
    (12.0, 320.81, 34_777.259),
    (9.0, 227.73, 1_222.114),
    (8.0, 15.45, 16_859.074),
];

/// Estimation de ΔT = TT − UT en secondes (polynômes d'Espenak & Meeus, NASA).
fn delta_t_secs(annee_decimale: f64) -> f64 {
    if (2005.0..=2050.0).contains(&annee_decimale) {
        let t = annee_decimale - 2000.0;
        62.92 + 0.322_17 * t + 0.005_589 * t * t
    } else if (2050.0..=2150.0).contains(&annee_decimale) {
        let u = (annee_decimale - 1820.0) / 100.0;
        -20.0 + 32.0 * u * u - 0.5628 * (2150.0 - annee_decimale)
    } else if (1986.0..2005.0).contains(&annee_decimale) {
        let t = annee_decimale - 2000.0;
        63.86
            + 0.3345 * t
            - 0.060_374 * t * t
            + 0.001_727_5 * t * t * t
            + 0.000_651_814 * t.powi(4)
            + 0.000_023_735_99 * t.powi(5)
    } else {
        let u = (annee_decimale - 1820.0) / 100.0;
        -20.0 + 32.0 * u * u
    }
}

/// Instant UT (secondes Unix) d'un équinoxe ou d'un solstice, par le polynôme et les 24 termes
/// périodiques de Meeus (ch. 27, précision < 1 minute autour de 2000–2100).
pub fn saison_instant_ut(annee: i32, saison: Saison) -> f64 {
    let (idx, mois_approx) = match saison {
        Saison::EquinoxeMars => (0, 3.0),
        Saison::SolsticeJuin => (1, 6.0),
        Saison::EquinoxeSeptembre => (2, 9.0),
        Saison::SolsticeDecembre => (3, 12.0),
    };
    let y = (annee as f64 - 2000.0) / 1000.0;
    let c = MEEUS_27B[idx];
    let jde0 = (((c[4] * y + c[3]) * y + c[2]) * y + c[1]) * y + c[0];
    let t = (jde0 - 2_451_545.0) / 36_525.0;
    let w = (35_999.373 * t - 2.47).to_radians();
    let d_lambda = 1.0 + 0.0334 * w.cos() + 0.0007 * (2.0 * w).cos();
    let s: f64 = MEEUS_27C
        .iter()
        .map(|&(a, b, freq)| a * (b + freq * t).to_radians().cos())
        .sum();
    let jde = jde0 + 0.000_01 * s / d_lambda;
    let annee_dec = annee as f64 + (mois_approx - 0.5) / 12.0;
    (jde - JD_UNIX_EPOCH) * 86_400.0 - delta_t_secs(annee_dec)
}

/// Jour civil UT (jours depuis 1970) d'un équinoxe ou d'un solstice.
pub fn saison_jour(annee: i32, saison: Saison) -> u32 {
    daily::day_of(saison_instant_ut(annee, saison), 0)
}

/// Jour civil à l'heure d'Espagne (`Europe/Madrid`) d'un équinoxe ou d'un solstice.
pub fn saison_jour_madrid(annee: i32, saison: Saison) -> u32 {
    jour_madrid(saison_instant_ut(annee, saison).round() as i64)
}

/// Jour civil UT de l'équinoxe de mars.
pub fn equinoxe_mars(annee: i32) -> u32 {
    saison_jour(annee, Saison::EquinoxeMars)
}

/// Jour civil UT du solstice de juin.
pub fn solstice_juin(annee: i32) -> u32 {
    saison_jour(annee, Saison::SolsticeJuin)
}

/// Jour civil UT de l'équinoxe de septembre.
pub fn equinoxe_septembre(annee: i32) -> u32 {
    saison_jour(annee, Saison::EquinoxeSeptembre)
}

/// Jour civil UT du solstice de décembre.
pub fn solstice_decembre(annee: i32) -> u32 {
    saison_jour(annee, Saison::SolsticeDecembre)
}

// -------------------------------------------------------------------------------------------------
// Heure d'Espagne (Europe/Madrid) et pleines lunes (2026–2050 + mois moyen)
// -------------------------------------------------------------------------------------------------

/// Durée du mois synodique moyen en jours (Meeus, ch. 49).
pub const MOIS_SYNODIQUE_JOURS: f64 = 29.530_588_861;
const MOIS_SYNODIQUE_SECS: f64 = MOIS_SYNODIQUE_JOURS * 86_400.0;

/// Instant UT (secondes Unix) de la pleine lune moyenne de référence `k = 0` (21 janvier 2000,
/// `JDE = 2451550.09766 + 0.5 × 29.530588861`, corrigé de ΔT ≈ 64 s en 2000).
const PLEINE_LUNE_MOYENNE_K0_UT: f64 =
    (2_451_550.097_66 + 0.5 * MOIS_SYNODIQUE_JOURS - JD_UNIX_EPOCH) * 86_400.0 - 64.0;

/// Numéro de lunaison Meeus (`k` entier, où la pleine lune vaut `k + 0,5`) de la première entrée de
/// [`PLEINES_LUNES_UT`] (3 janvier 2026).
const LUNATION_DEBUT: i32 = 321;

/// Numéro de lunaison Meeus de la dernière entrée de [`PLEINES_LUNES_UT`] (28 décembre 2050).
const LUNATION_FIN: i32 = 630;

/// Nombre d'entrées de la table 2026–2050 (`310 × 4 = 1 240` octets).
pub const NB_PLEINES_LUNES_TABLE: usize = (LUNATION_FIN - LUNATION_DEBUT + 1) as usize;

/// Les 310 instants UT (secondes Unix) des pleines lunes de 2026 à 2050 (lunaisons `k = 321..=630`),
/// calculés selon Meeus (*Astronomical Algorithms*, 2e éd., ch. 49 : 25 termes périodiques + 14 termes
/// planétaires) et ΔT d'Espenak & Meeus. Taille brute : 1 240 octets (~1,24 Ko).
pub const PLEINES_LUNES_UT: [u32; NB_PLEINES_LUNES_TABLE] = [
    // 2026 (13 pleines lunes)
    1_767_434_570, 1_769_983_752, 1_772_537_871, 1_775_095_916, 1_777_656_190,
    1_780_217_111, 1_782_777_398, 1_785_335_738, 1_787_890_705, 1_790_441_337,
    1_792_987_903, 1_795_532_006, 1_798_075_688,
    // 2027 (12 pleines lunes)
    1_800_620_235, 1_803_165_808, 1_805_712_220, 1_808_260_022, 1_810_810_733,
    1_813_365_857, 1_815_925_491, 1_818_487_715, 1_821_049_410, 1_823_608_018,
    1_826_162_746, 1_828_714_122,
    // 2028 (13 pleines lunes)
    1_831_262_578, 1_833_807_815, 1_836_349_560, 1_838_888_792, 1_841_428_125,
    1_843_970_921, 1_846_519_845, 1_849_075_783, 1_851_637_653, 1_854_203_098,
    1_856_769_435, 1_859_334_006, 1_861_894_103,
    // 2029 (12 pleines lunes)
    1_864_447_409, 1_866_993_010, 1_869_531_980, 1_872_067_002, 1_874_601_445,
    1_877_138_532, 1_879_680_939, 1_882_230_674, 1_884_788_957, 1_887_355_652,
    1_889_928_178, 1_892_501_185,
    // 2030 (12 pleines lunes)
    1_895_068_459, 1_897_625_992, 1_900_173_386, 1_902_712_793, 1_905_247_143,
    1_907_779_250, 1_910_311_904, 1_912_848_255, 1_915_391_866, 1_917_945_997,
    1_920_511_813, 1_923_086_425,
    // 2031 (13 pleines lunes)
    1_925_663_147, 1_928_234_777, 1_930_796_983, 1_933_348_878, 1_935_891_590,
    1_938_427_105, 1_940_958_071, 1_943_487_927, 1_946_020_824, 1_948_561_066,
    1_951_111_957, 1_953_674_301, 1_956_245_572,
    // 2032 (12 pleines lunes)
    1_958_820_741, 1_961_394_188, 1_963_961_175, 1_966_518_579, 1_969_065_430,
    1_971_603_147, 1_974_135_083, 1_976_665_597, 1_979_199_009, 1_981_738_688,
    1_984_286_521, 1_986_842_937,
    // 2033 (12 pleines lunes)
    1_989_407_222, 1_991_977_443, 1_994_549_835, 1_997_119_040, 1_999_680_163,
    2_002_231_151, 2_004_773_312, 2_007_310_056, 2_009_845_223, 2_012_381_881,
    2_014_921_923, 2_017_466_522,
    // 2034 (13 pleines lunes)
    2_020_016_826, 2_022_573_875, 2_025_137_408, 2_027_704_725, 2_030_271_336,
    2_032_833_234, 2_035_388_665, 2_037_938_065, 2_040_482_951, 2_043_024_998,
    2_045_565_739, 2_048_106_720, 2_050_649_658,
    // 2035 (12 pleines lunes)
    2_053_196_186, 2_055_747_225, 2_058_302_515, 2_060_860_832, 2_063_420_736,
    2_065_981_038, 2_068_540_602, 2_071_098_008, 2_073_651_803, 2_076_201_325,
    2_078_747_321, 2_081_291_580,
    // 2036 (12 pleines lunes)
    2_083_835_759, 2_086_380_513, 2_088_925_761, 2_091_471_748, 2_094_019_767,
    2_096_571_717, 2_099_128_759, 2_101_690_128, 2_104_253_123, 2_106_814_498,
    2_109_372_241, 2_111_926_097,
    // 2037 (13 pleines lunes)
    2_114_476_507, 2_117_023_434, 2_119_566_476, 2_122_106_004, 2_124_644_021,
    2_127_183_838, 2_129_728_795, 2_132_280_907, 2_134_840_154, 2_137_404_695,
    2_139_971_779, 2_142_538_499, 2_145_101_906,
    // 2038 (12 pleines lunes)
    2_147_659_186, 2_150_208_553, 2_152_750_164, 2_155_286_149, 2_157_819_803,
    2_160_354_623, 2_162_893_684, 2_165_439_401, 2_167_993_455, 2_170_556_495,
    2_173_127_221, 2_175_701_417,
    // 2039 (13 pleines lunes)
    2_178_272_721, 2_180_835_549, 2_183_387_691, 2_185_930_352, 2_188_466_392,
    2_190_998_855, 2_193_530_597, 2_196_064_588, 2_198_604_207, 2_201_152_983,
    2_203_713_361, 2_206_284_563, 2_208_861_447,
    // 2040 (12 pleines lunes)
    2_211_436_467, 2_214_003_563, 2_216_560_288, 2_219_107_061, 2_221_645_616,
    2_224_178_345, 2_226_708_323, 2_229_239_369, 2_231_775_758, 2_234_321_385,
    2_236_878_363, 2_239_445_733,
    // 2041 (12 pleines lunes)
    2_242_019_467, 2_244_594_059, 2_247_164_334, 2_249_726_430, 2_252_278_333,
    2_254_820_312, 2_257_354_837, 2_259_885_864, 2_262_417_816, 2_264_954_553,
    2_267_498_601, 2_270_050_922,
    // 2042 (13 pleines lunes)
    2_272_611_225, 2_275_178_253, 2_277_749_379, 2_280_320_141, 2_282_885_304,
    2_285_441_285, 2_287_987_753, 2_290_527_189, 2_293_063_326, 2_295_599_645,
    2_298_138_494, 2_300_681_150, 2_303_228_550,
    // 2043 (12 pleines lunes)
    2_305_781_781, 2_308_341_459, 2_310_906_355, 2_313_472_961, 2_316_037_003,
    2_318_595_622, 2_321_148_238, 2_323_695_862, 2_326_240_015, 2_328_782_132,
    2_331_323_540, 2_333_865_708,
    // 2044 (12 pleines lunes)
    2_336_410_252, 2_338_958_491, 2_341_510_853, 2_344_066_732, 2_346_624_987,
    2_349_184_558, 2_351_744_510, 2_354_303_621, 2_356_860_253, 2_359_412_994,
    2_361_961_594, 2_364_507_221,
    // 2045 (13 pleines lunes)
    2_367_051_613, 2_369_595_913, 2_372_140_340, 2_374_684_963, 2_377_230_716,
    2_379_779_533, 2_382_333_343, 2_384_892_631, 2_387_455_653, 2_390_019_087,
    2_392_579_861, 2_395_136_597, 2_397_689_344,
    // 2046 (12 pleines lunes)
    2_400_238_265, 2_402_783_039, 2_405_323_603, 2_407_861_250, 2_410_398_896,
    2_412_940_184, 2_415_488_088, 2_418_043_794, 2_420_606_355, 2_423_173_272,
    2_425_741_456, 2_428_307_714,
    // 2047 (12 pleines lunes)
    2_430_868_867, 2_433_422_375, 2_435_967_405, 2_438_505_303, 2_441_039_054,
    2_443_572_278, 2_446_108_409, 2_448_650_292, 2_451_200_043, 2_453_758_914,
    2_456_326_682, 2_458_900_499,
    // 2048 (13 pleines lunes)
    2_461_474_609, 2_464_042_444, 2_466_599_878, 2_469_146_648, 2_471_685_163,
    2_474_218_623, 2_476_750_069, 2_479_282_414, 2_481_818_817, 2_484_362_783,
    2_486_917_488, 2_489_483_972, 2_492_059_150,
    // 2049 (12 pleines lunes)
    2_494_636_136, 2_497_207_639, 2_499_769_386, 2_502_320_666, 2_504_862_809,
    2_507_397_987, 2_509_928_955, 2_512_459_154, 2_514_992_644, 2_517_533_578,
    2_520_085_059, 2_522_647_669,
    // 2050 (13 pleines lunes)
    2_525_218_729, 2_527_793_237, 2_530_365_782, 2_532_931_913, 2_535_488_749,
    2_538_035_449, 2_540_573_438, 2_543_106_007, 2_545_637_426, 2_548_171_888,
    2_550_712_541, 2_553_260_969, 2_555_817_321,
];

/// Les 310 dates civiles (jours depuis 1970, heure de Madrid) des pleines lunes de 2026 à 2050,
/// converties une fois à la compilation depuis [`PLEINES_LUNES_UT`].
pub const PLEINES_LUNES_MADRID: [u32; NB_PLEINES_LUNES_TABLE] = convertir_table_madrid();

const fn convertir_table_madrid() -> [u32; NB_PLEINES_LUNES_TABLE] {
    let mut out = [0u32; NB_PLEINES_LUNES_TABLE];
    let mut i = 0;
    while i < NB_PLEINES_LUNES_TABLE {
        out[i] = jour_madrid(PLEINES_LUNES_UT[i] as i64);
        i += 1;
    }
    out
}

/// Version `const` de `daily::ymd` (Hinnant, valable sur tout `i64`, y compris avant 1970).
const fn ymd_const(day: i64) -> (i32, u32, u32) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((y + (m <= 2) as i64) as i32, m, d)
}

/// Version `const` de `daily::days_from_ymd` (en `i64`, valable avant 1970).
const fn days_from_ymd_const(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - (m <= 2) as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Instant UT (secondes Unix) du dernier dimanche à 01:00 UTC d'un mois de 31 jours (`mois` = 3 ou 10).
const fn dernier_dimanche_1h_ut(annee: i32, mois: u32) -> i64 {
    let d31 = days_from_ymd_const(annee, mois, 31);
    // 0 = lundi … 6 = dimanche (le 1er janvier 1970 était un jeudi).
    let wd = (d31 + 3).rem_euclid(7);
    let recul = (wd + 1) % 7;
    let dimanche = d31 - recul;
    dimanche * 86_400 + 3_600
}

/// Décalage horaire légal de l'Espagne péninsulaire (`Europe/Madrid`) en minutes par rapport à UTC :
/// `+120` (CEST) du dernier dimanche de mars à 01:00 UT au dernier dimanche d'octobre à 01:00 UT
/// (directive européenne 2000/84/CE), `+60` (CET) le reste de l'année.
pub const fn decalage_madrid_min(instant_ut: i64) -> i32 {
    let day_ut = instant_ut.div_euclid(86_400);
    let annee = ymd_const(day_ut).0;
    let debut_ete = dernier_dimanche_1h_ut(annee, 3);
    let fin_ete = dernier_dimanche_1h_ut(annee, 10);
    if instant_ut >= debut_ete && instant_ut < fin_ete {
        120
    } else {
        60
    }
}

/// Date civile signée (jours depuis 1970) à l'heure de Madrid (`Europe/Madrid`).
const fn jour_madrid_i64(instant_ut: i64) -> i64 {
    let off = decalage_madrid_min(instant_ut) as i64 * 60;
    (instant_ut + off).div_euclid(86_400)
}

/// Date civile (jours depuis 1970) à l'heure de Madrid (`Europe/Madrid`) d'un instant UT (secondes Unix).
pub const fn jour_madrid(instant_ut: i64) -> u32 {
    let d = jour_madrid_i64(instant_ut);
    if d < 0 { 0 } else { d as u32 }
}

/// Instant UT (secondes Unix) de la pleine lune de lunaison `lunaison` (`k` entier de Meeus, ch. 49) :
/// table exacte pour `321..=630` (2026–2050), mois synodique moyen au-delà (et avant 2026).
pub fn pleine_lune_instant_ut(lunaison: i32) -> i64 {
    if (LUNATION_DEBUT..=LUNATION_FIN).contains(&lunaison) {
        PLEINES_LUNES_UT[(lunaison - LUNATION_DEBUT) as usize] as i64
    } else {
        (PLEINE_LUNE_MOYENNE_K0_UT + lunaison as f64 * MOIS_SYNODIQUE_SECS).round() as i64
    }
}

fn pleine_lune_jour_i64(lunaison: i32) -> i64 {
    if (LUNATION_DEBUT..=LUNATION_FIN).contains(&lunaison) {
        PLEINES_LUNES_MADRID[(lunaison - LUNATION_DEBUT) as usize] as i64
    } else {
        jour_madrid_i64(pleine_lune_instant_ut(lunaison))
    }
}

/// Date civile (jours depuis 1970, heure de Madrid) de la pleine lune de lunaison `lunaison` :
/// issue de [`PLEINES_LUNES_MADRID`] pour 2026–2050, puis du mois synodique moyen converti en date de
/// Madrid au-delà (et avant 2026).
pub fn pleine_lune_jour(lunaison: i32) -> u32 {
    pleine_lune_jour_i64(lunaison).max(0) as u32
}

/// Numéro de lunaison approximatif le plus proche du milieu du jour `jour`.
fn lunaison_proche(jour: u32) -> i32 {
    let milieu = jour as f64 * 86_400.0 + 43_200.0;
    ((milieu - PLEINE_LUNE_MOYENNE_K0_UT) / MOIS_SYNODIQUE_SECS).round() as i32
}

/// Vrai si `jour` (jours depuis 1970) est la date de Madrid d'une pleine lune.
pub fn est_pleine_lune(jour: u32) -> bool {
    distance_pleine_lune(jour) == 0
}

/// Écart signé en jours entre `jour` et la pleine lune la plus proche (heure de Madrid) :
/// `0` le jour même, `-1` la veille, `+1` le lendemain (toujours dans `-15..=15`).
pub fn distance_pleine_lune(jour: u32) -> i32 {
    let k0 = lunaison_proche(jour);
    let mut best = i32::MAX;
    for k in (k0 - 1)..=(k0 + 1) {
        let diff = (jour as i64 - pleine_lune_jour_i64(k)) as i32;
        if diff.abs() < best.abs() {
            best = diff;
        }
    }
    best
}

/// Date (heure de Madrid, jours depuis 1970) de la prochaine pleine lune `>= jour`.
pub fn prochaine_pleine_lune(jour: u32) -> u32 {
    let mut k = lunaison_proche(jour) - 1;
    loop {
        let d = pleine_lune_jour_i64(k);
        if d >= jour as i64 {
            return d as u32;
        }
        k += 1;
    }
}

/// Toutes les dates de pleine lune (heure de Madrid, jours depuis 1970) tombant dans l'année civile
/// `annee` (`12` ou `13` dates).
pub fn pleines_lunes_annee(annee: i32) -> Vec<u32> {
    let debut = daily::days_from_ymd(annee, 1, 1) as i64;
    let fin = daily::days_from_ymd(annee + 1, 1, 1) as i64;
    let mut k = lunaison_proche(debut as u32) - 1;
    let mut out = Vec::with_capacity(13);
    loop {
        let d = pleine_lune_jour_i64(k);
        if d >= fin {
            break;
        }
        if d >= debut {
            out.push(d as u32);
        }
        k += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(y: i32, m: u32, d: u32) -> u32 {
        daily::days_from_ymd(y, m, d)
    }

    /// Les dates épinglées dans `docs/idees/oeufs_de_paques.md` §3 :
    /// Pâques 2027–2030, Mardi gras 29/02/2028, solstice de juin 2028 le 20/06.
    #[test]
    fn dates_epinglees_du_document() {
        assert_eq!(daily::ymd(paques(2027)), (2027, 3, 28));
        assert_eq!(daily::ymd(paques(2028)), (2028, 4, 16));
        assert_eq!(daily::ymd(paques(2029)), (2029, 4, 1));
        assert_eq!(daily::ymd(paques(2030)), (2030, 4, 21));

        assert_eq!(daily::ymd(mardi_gras(2028)), (2028, 2, 29));
        assert_eq!(daily::weekday(mardi_gras(2028)), 1, "Mardi gras est un mardi");

        assert_eq!(daily::ymd(solstice_juin(2028)), (2028, 6, 20));
        assert_eq!(daily::ymd(saison_jour_madrid(2028, Saison::SolsticeJuin)), (2028, 6, 20));
    }

    /// Vérifications étendues sur Pâques et Mardi gras (1970–2100).
    #[test]
    fn paques_et_mardi_gras_proprietes() {
        // Quelques jalons supplémentaires connus (dont l'extrême tardif du 25 avril 2038).
        assert_eq!(paques_md(2026), (4, 5));
        assert_eq!(paques_md(2038), (4, 25));
        assert_eq!(paques_md(1818), (3, 22));
        assert_eq!(paques_md(2285), (3, 22));

        for annee in 1970..=2100 {
            let p = paques(annee);
            let mg = mardi_gras(annee);
            assert_eq!(daily::weekday(p), 6, "Pâques {annee} doit être un dimanche");
            assert_eq!(daily::weekday(mg), 1, "Mardi gras {annee} doit être un mardi");
            assert_eq!(p - mg, 47);
            let (py, pm, pd) = daily::ymd(p);
            assert_eq!(py, annee);
            assert!((pm == 3 && pd >= 22) || (pm == 4 && pd <= 25));
        }
    }

    /// Équinoxes et solstices 2026–2030 face aux valeurs UT de référence (USNO / IMCCE).
    #[test]
    fn solstices_et_equinoxes_2026_2030() {
        let attendus = [
            // (année, (mar, jun, sep, dec))
            (2026, [(3, 20), (6, 21), (9, 23), (12, 21)]),
            (2027, [(3, 20), (6, 21), (9, 23), (12, 22)]),
            (2028, [(3, 20), (6, 20), (9, 22), (12, 21)]),
            (2029, [(3, 20), (6, 21), (9, 22), (12, 21)]),
            (2030, [(3, 20), (6, 21), (9, 22), (12, 21)]),
        ];
        for (y, [(m1, d1), (m2, d2), (m3, d3), (m4, d4)]) in attendus {
            assert_eq!(daily::ymd(equinoxe_mars(y)), (y, m1, d1), "équinoxe mars {y}");
            assert_eq!(daily::ymd(solstice_juin(y)), (y, m2, d2), "solstice juin {y}");
            assert_eq!(daily::ymd(equinoxe_septembre(y)), (y, m3, d3), "équinoxe sept {y}");
            assert_eq!(daily::ymd(solstice_decembre(y)), (y, m4, d4), "solstice déc {y}");
        }
        // Le solstice de juin 2028 tombe vers 20:02 UT (soit 22:02 CEST à Madrid : même jour).
        let ut = saison_instant_ut(2028, Saison::SolsticeJuin);
        let sec_du_jour = seconde_locale(ut, 0);
        assert!((20 * 3600..20 * 3600 + 180).contains(&sec_du_jour));
    }

    /// Tous les événements du lot 1, leurs bornes exactes et leurs non-déclenchements.
    #[test]
    fn evenements_lot_1() {
        // Nadal : 24–26 décembre.
        assert!(evenements(j(2026, 12, 23), 720).is_empty());
        for d in 24..=26 {
            assert_eq!(evenements(j(2026, 12, d), 0), vec![Evenement::Nadal]);
            assert_eq!(evenements(j(2026, 12, d), 1439), vec![Evenement::Nadal]);
        }
        assert!(evenements(j(2026, 12, 27), 720).is_empty());

        // Inocentada : 28 décembre.
        assert_eq!(evenements(j(2026, 12, 28), 720), vec![Evenement::Inocentada]);
        assert!(evenements(j(2026, 12, 29), 720).is_empty());

        // Douze raisins : les cuartos de 23:59:45 à minuit (aucun grain), puis un grain par coup de minuit,
        // à 00:00:00 et toutes les 3 s, et la gerbe jusqu'à 00:00:45.
        let dec31 = j(2026, 12, 31);
        let jan01 = j(2027, 1, 1);
        assert!(evenements(dec31, 23 * 60 + 58).is_empty());
        assert_eq!(evenements(dec31, 23 * 60 + 59), vec![Evenement::DouzeRaisins]);
        assert_eq!(evenements(jan01, 0), vec![Evenement::DouzeRaisins]);
        assert!(evenements(jan01, 1).is_empty());

        assert!(evenements_seconde(dec31, 23 * 3600 + 59 * 60 + 44).is_empty());
        for s in 86_385..86_400 {
            assert_eq!(grain_douze_raisins(dec31, s), Some(0), "cuartos à {s}");
            assert_eq!(evenements_seconde(dec31, s), vec![Evenement::DouzeRaisins]);
        }
        assert_eq!(grain_douze_raisins(jan01, 0), Some(1));
        assert_eq!(grain_douze_raisins(jan01, 2), Some(1));
        assert_eq!(grain_douze_raisins(jan01, 3), Some(2));
        assert_eq!(grain_douze_raisins(jan01, 33), Some(12));
        assert_eq!(grain_douze_raisins(jan01, 44), Some(12));
        assert_eq!(grain_douze_raisins(jan01, 45), None);
        assert!(evenements(dec31, 1440).is_empty(), "minute hors borne ignorée");

        // Fève et Befana : 6 janvier.
        assert!(evenements(j(2027, 1, 5), 600).is_empty());
        assert_eq!(evenements(j(2027, 1, 6), 600), vec![Evenement::FeveEtBefana]);
        assert!(evenements(j(2027, 1, 7), 600).is_empty());

        // Numéros brodés : #100 (9/3/2027), #365, #500, #1000, #1470.
        assert_eq!(daily::ymd(daily::day_of_number(100)), (2027, 3, 9));
        for n in NUMEROS_BRODES {
            let jour = daily::day_of_number(n);
            assert_eq!(evenements(jour, 720), vec![Evenement::NumeroBrode(n)], "défi #{n}");
            assert!(evenements(jour - 1, 720).is_empty(), "veille du défi #{n}");
            assert!(evenements(jour + 1, 720).is_empty(), "lendemain du défi #{n}");
        }
        // Avant le lancement du défi (jour < DAY0), aucun numéro brodé ne se déclenche.
        assert!(evenements(daily::DAY0 - 1, 720).is_empty());
        assert!(evenements(daily::DAY0, 720).is_empty(), "le défi #1 n'est pas brodé au lot 1");
    }

    /// Helpers d'heure locale alignés sur `daily::day_of`.
    #[test]
    fn heure_locale() {
        let dec31 = j(2026, 12, 31) as f64 * 86_400.0;
        // 22:59:45 UTC en Espagne l'hiver (+60 min) = 23:59:45 locale le 31/12.
        let instant = dec31 + (22 * 3600 + 59 * 60 + 45) as f64;
        let jour = daily::day_of(instant, 60);
        let sec = seconde_locale(instant, 60);
        let min = minute_locale(instant, 60);
        assert_eq!(daily::ymd(jour), (2026, 12, 31));
        assert_eq!(sec, DOUZE_RAISINS_DEBUT_SEC);
        assert_eq!(min, DOUZE_RAISINS_MINUTE);
        assert_eq!(evenements_seconde(jour, sec), vec![Evenement::DouzeRaisins]);
    }

    /// Conversion UT → heure de Madrid (changements d'heure printemps/automne) et cohérence avec `daily`.
    #[test]
    fn fuseau_madrid_et_dates_const() {
        for d in [0, 10_000, daily::DAY0, j(2028, 2, 29), j(2050, 12, 31), 40_000] {
            let (y, m, dd) = daily::ymd(d);
            assert_eq!(ymd_const(d as i64), (y, m, dd));
            assert_eq!(days_from_ymd_const(y, m, dd), d as i64);
        }
        // Avant 1970 : le 31/12/1969 vaut -1, et le 01/01/1970 n'est pas confondu avec une pleine lune.
        assert_eq!(ymd_const(-1), (1969, 12, 31));
        assert_eq!(days_from_ymd_const(1969, 12, 31), -1);
        assert!(!est_pleine_lune(0));
        assert!(distance_pleine_lune(0).abs() >= 7);
        // En 2026 : dernier dimanche de mars = 29 mars, dernier dimanche d'octobre = 25 octobre.
        let bascule_ete = j(2026, 3, 29) as i64 * 86_400 + 3_600;
        assert_eq!(decalage_madrid_min(bascule_ete - 1), 60);
        assert_eq!(decalage_madrid_min(bascule_ete), 120);

        let bascule_hiver = j(2026, 10, 25) as i64 * 86_400 + 3_600;
        assert_eq!(decalage_madrid_min(bascule_hiver - 1), 120);
        assert_eq!(decalage_madrid_min(bascule_hiver), 60);

        // 22:30 UTC en été (CEST, +2h) passe au lendemain à Madrid ; en hiver (CET, +1h) reste le même jour.
        let ete_22h30 = j(2026, 7, 10) as i64 * 86_400 + 22 * 3600 + 1800;
        assert_eq!(daily::ymd(jour_madrid(ete_22h30)), (2026, 7, 11));
        let hiver_22h30 = j(2026, 1, 10) as i64 * 86_400 + 22 * 3600 + 1800;
        assert_eq!(daily::ymd(jour_madrid(hiver_22h30)), (2026, 1, 10));
    }

    /// Table des pleines lunes 2026–2050 (taille, passages de minuit à Madrid, continuité avec le mois moyen).
    #[test]
    fn pleines_lunes_table_et_mois_moyen() {
        assert_eq!(PLEINES_LUNES_UT.len(), 310);
        assert_eq!(std::mem::size_of_val(&PLEINES_LUNES_UT), 1_240);

        // Ordre strict, années 2026–2050, et espacement de 29 ou 30 jours entre deux pleines lunes consécutives.
        let mut passages_minuit = 0;
        for i in 0..PLEINES_LUNES_UT.len() {
            let ut = PLEINES_LUNES_UT[i] as i64;
            let j_ut = (ut / 86_400) as u32;
            let j_mad = PLEINES_LUNES_MADRID[i];
            assert_eq!(j_mad, jour_madrid(ut));
            let y_mad = daily::ymd(j_mad).0;
            assert!((2026..=2050).contains(&y_mad));
            if j_mad != j_ut {
                assert_eq!(j_mad, j_ut + 1);
                passages_minuit += 1;
            }
            if i > 0 {
                assert!(PLEINES_LUNES_UT[i] > PLEINES_LUNES_UT[i - 1]);
                let ecart = j_mad - PLEINES_LUNES_MADRID[i - 1];
                assert!(ecart == 29 || ecart == 30, "écart inattendu {ecart} à l'indice {i}");
            }
        }
        assert_eq!(passages_minuit, 15, "15 pleines lunes passent minuit entre UT et Madrid sur 2026–2050");

        // Quelques pleines lunes épinglées (éclipses lunaires et passages de minuit UT → Madrid).
        assert!(est_pleine_lune(j(2026, 3, 3)));  // éclipse totale du 03/03/2026
        assert!(est_pleine_lune(j(2026, 5, 31))); // lune bleue de mai 2026
        assert!(est_pleine_lune(j(2026, 6, 30))); // 29/06 23:56 UT → 30/06 01:56 CEST
        assert!(!est_pleine_lune(j(2026, 6, 29)));
        assert_eq!(distance_pleine_lune(j(2026, 6, 29)), -1);
        assert_eq!(distance_pleine_lune(j(2026, 6, 30)), 0);
        assert_eq!(distance_pleine_lune(j(2026, 7, 1)), 1);
        assert!(est_pleine_lune(j(2027, 2, 21))); // 20/02 23:23 UT → 21/02 00:23 CET
        assert!(est_pleine_lune(j(2027, 4, 21))); // 20/04 22:27 UT → 21/04 00:27 CEST
        assert!(est_pleine_lune(j(2028, 12, 31))); // éclipse totale du 31/12/2028
        assert!(est_pleine_lune(j(2029, 12, 20))); // éclipse totale du 20/12/2029 22:46 UT → 23:46 CET
        assert!(est_pleine_lune(j(2045, 7, 29)));  // 28/07 22:10 UT → 29/07 00:10 CEST (cas le plus proche de minuit)
        assert!(est_pleine_lune(j(2050, 5, 7)));   // éclipse totale du 06/05/2050 22:25 UT → 07/05 00:25 CEST
        assert!(est_pleine_lune(j(2050, 12, 28))); // dernière entrée de la table

        // Raccord sans saut ni doublon avec le mois synodique moyen avant 2026 et après 2050.
        let avant = pleine_lune_jour(LUNATION_DEBUT - 1);
        let debut = pleine_lune_jour(LUNATION_DEBUT);
        assert!((29..=30).contains(&(debut - avant)));

        let fin = pleine_lune_jour(LUNATION_FIN);
        let apres = pleine_lune_jour(LUNATION_FIN + 1);
        assert!((29..=30).contains(&(apres - fin)));
        assert_eq!(daily::ymd(apres), (2051, 1, 27));
        assert!(est_pleine_lune(apres));

        // Cohérence globale de `est_pleine_lune`, `distance_pleine_lune`, `prochaine_pleine_lune`
        // et `pleines_lunes_annee` sur 2025–2055 (table + mois moyen de part et d'autre).
        for annee in 2025..=2055 {
            let lunes = pleines_lunes_annee(annee);
            assert!(lunes.len() == 12 || lunes.len() == 13, "année {annee} : {} lunes", lunes.len());
            for &d in &lunes {
                assert_eq!(daily::ymd(d).0, annee);
                assert!(est_pleine_lune(d));
                assert_eq!(distance_pleine_lune(d), 0);
                assert_eq!(prochaine_pleine_lune(d), d);
                assert_eq!(prochaine_pleine_lune(d - 1), d);
            }
        }
        // Chaque jour de 2025 à 2055 a une distance cohérente et bornée par 15 jours.
        for d in j(2025, 1, 1)..=j(2055, 12, 31) {
            let dist = distance_pleine_lune(d);
            assert!((-15..=15).contains(&dist));
            assert!(est_pleine_lune((d as i32 - dist) as u32));
        }
    }

    /// Règle n° 1 et n° 2 : le Calendrier vivant ne touche ni `daily::level` ni `daily::share_text`.
    #[test]
    fn ne_touche_ni_daily_level_ni_share_text() {
        let list = daily::load();
        assert!(list.len() >= daily::LIST_LEN);

        // Sur chaque jour porteur d'un événement du lot 1, `daily::level` rend exactement la grille
        // figée de la liste, sans altération.
        let jours_speciaux = [
            (j(2026, 12, 24), 720, Evenement::Nadal),
            (j(2026, 12, 25), 720, Evenement::Nadal),
            (j(2026, 12, 26), 720, Evenement::Nadal),
            (j(2026, 12, 28), 720, Evenement::Inocentada),
            (j(2026, 12, 31), DOUZE_RAISINS_MINUTE, Evenement::DouzeRaisins),
            (j(2027, 1, 6), 720, Evenement::FeveEtBefana),
            (daily::day_of_number(100), 720, Evenement::NumeroBrode(100)),
            (daily::day_of_number(365), 720, Evenement::NumeroBrode(365)),
            (daily::day_of_number(500), 720, Evenement::NumeroBrode(500)),
            (daily::day_of_number(1000), 720, Evenement::NumeroBrode(1000)),
            (daily::day_of_number(1470), 720, Evenement::NumeroBrode(1470)),
        ];

        for (jour, minute, ev) in jours_speciaux {
            assert!(evenements(jour, minute).contains(&ev));
            let idx = (jour - daily::DAY0) as usize;
            let attendu = &list[idx % list.len()];
            let obtenu = daily::level(&list, jour).expect("défi présent");
            assert_eq!(obtenu.p, attendu.p, "la grille du défi #{} reste intacte", idx + 1);
            assert_eq!(obtenu.score, attendu.score);
        }

        // `daily::share_text` reste inchangé, même pour un défi tombant un jour d'événement (#25 = Nadal,
        // #100 = numéro brodé).
        let noel = daily::Shared {
            number: 25,
            n: 8,
            secs: 95,
            medal: 3,
            errors: 0,
            hints: 0,
            marks: vec![0; 8],
            streak: 5,
            ..Default::default()
        };
        assert_eq!(
            daily::share_text(&noel),
            "Notoca #25 · 8×8\n⏱ 1:35 🥇 · ❌ 0 · 💡 0\n🟩🟩🟩🟩🟩🟩🟩🟩\n🔥 5"
        );
        let cent = daily::Shared {
            number: 100,
            n: 7,
            secs: 120,
            medal: 2,
            errors: 1,
            hints: 0,
            marks: vec![0, 0, 1, 0, 0, 0, 0],
            streak: 10,
            ..Default::default()
        };
        assert_eq!(
            daily::share_text(&cent),
            "Notoca #100 · 7×7\n⏱ 2:00 🥈 · ❌ 1 · 💡 0\n🟩🟩🟧🟩🟩🟩🟩\n🔥 10"
        );
    }
}
