//! Défi du jour : la même grille pour tout le monde, choisie par la date, dans une liste fixée d'avance
//! (`assets/daily.json`, qui ne fait que s'allonger : une grille déjà servie ne change jamais).

use crate::campaign::Level;
use nanoserde::DeJson;

/// Premier jour du défi (jours depuis le 1er janvier 1970) : le 1er décembre 2026.
pub const DAY0: u32 = 20_788;

/// Le jour local (jours depuis 1970), d'après l'heure UTC et le décalage horaire en minutes.
pub fn day_of(unix_secs: f64, offset_min: i32) -> u32 {
    let local = unix_secs + offset_min as f64 * 60.0;
    (local / 86_400.0).floor().max(0.0) as u32
}

/// Jour de la semaine : 0 = lundi … 6 = dimanche (le 1er janvier 1970 était un jeudi).
pub fn weekday(day: u32) -> u32 {
    (day + 3) % 7
}

/// Numéro du défi (1 = le premier).
pub fn number(day: u32) -> u32 {
    day.saturating_sub(DAY0) + 1
}

pub fn load() -> Vec<Level> {
    Vec::<Level>::deserialize_json(include_str!("../assets/daily.json")).unwrap_or_default()
}

/// La grille du jour `day` (la liste reboucle si elle est épuisée).
pub fn level(list: &[Level], day: u32) -> Option<&Level> {
    if list.is_empty() {
        return None;
    }
    Some(&list[(day.saturating_sub(DAY0) as usize) % list.len()])
}

/// Date du jour `day` (année, mois, jour), calendrier grégorien.
pub fn ymd(day: u32) -> (i32, u32, u32) {
    // Algorithme de Howard Hinnant (civil_from_days).
    let z = day as i64 + 719_468;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(ymd(DAY0), (2026, 12, 1));
        assert_eq!(ymd(0), (1970, 1, 1));
        assert_eq!(weekday(DAY0), 1); // 1er décembre 2026 : un mardi.
        assert_eq!(day_of(DAY0 as f64 * 86_400.0 + 3600.0, 60), DAY0);
        assert_eq!(day_of(DAY0 as f64 * 86_400.0 - 1800.0, 60), DAY0);
        assert_eq!(number(DAY0), 1);
    }
}
