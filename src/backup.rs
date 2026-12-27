//! Le code de secours (verdict §9.4) : toute la progression en un texte qu'on peut s'envoyer (WhatsApp, un
//! courriel) et recoller sur un autre téléphone, ou après une réinstallation.
//!
//! Format : `NOTOCA2-` puis la sauvegarde (JSON) compressée (LZ77 simple), en base64 (`+` et `=` en plus des
//! lettres et des chiffres), puis `-` et une somme de contrôle. Une lettre de travers et le code est refusé
//! (jamais à moitié lu).

/// Le début des codes fabriqués depuis la 1.6.1. Jusqu'à la 1.6.0, le jeu ne lit que [`PREFIX_AVANT`] : il refuse les
/// nouveaux codes. C'est voulu : ces versions remplaçaient la partie sans en garder de copie, et un code pris dans la
/// mauvaise appli l'effaçait.
const PREFIX: &str = "NOTOCA2-";
/// Le début des codes d'avant (de la 0.4.0 à la 1.6.0), le même format : on les lit toujours.
const PREFIX_AVANT: &str = "NOTOCA1-";
/// Ni `_` ni `*` ni `~` (mise en forme de WhatsApp et de Telegram), ni `-` (le séparateur), ni `/`.
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+=";

/// Compression LZ77 : un octet de drapeaux pour 8 éléments ; un élément est un octet littéral ou une
/// référence (distance sur 12 bits, longueur 3 à 18 sur 4 bits) en arrière.
pub fn compress(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2);
    let mut i = 0;
    while i < data.len() {
        let flag_at = out.len();
        out.push(0u8);
        for bit in 0..8 {
            if i >= data.len() {
                break;
            }
            let start = i.saturating_sub(4095);
            let (mut best_len, mut best_dist) = (0usize, 0usize);
            let max = (data.len() - i).min(18);
            if max >= 3 {
                for j in (start..i).rev() {
                    let mut l = 0;
                    while l < max && data[j + l] == data[i + l] {
                        l += 1;
                    }
                    if l > best_len {
                        best_len = l;
                        best_dist = i - j;
                        if l == max {
                            break;
                        }
                    }
                }
            }
            if best_len >= 3 {
                out[flag_at] |= 1 << bit;
                let v = ((best_dist as u16) << 4) | (best_len as u16 - 3);
                out.push((v >> 8) as u8);
                out.push(v as u8);
                i += best_len;
            } else {
                out.push(data[i]);
                i += 1;
            }
        }
    }
    out
}

pub fn decompress(data: &[u8]) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(data.len() * 3);
    let mut i = 0;
    while i < data.len() {
        let flags = data[i];
        i += 1;
        for bit in 0..8 {
            if i >= data.len() {
                break;
            }
            if flags & (1 << bit) != 0 {
                let v = ((*data.get(i)? as u16) << 8) | *data.get(i + 1)? as u16;
                i += 2;
                let (dist, len) = ((v >> 4) as usize, (v & 15) as usize + 3);
                if dist == 0 || dist > out.len() {
                    return None;
                }
                for _ in 0..len {
                    out.push(out[out.len() - dist]);
                }
            } else {
                out.push(data[i]);
                i += 1;
            }
        }
    }
    Some(out)
}

fn b64(data: &[u8]) -> String {
    let mut s = String::with_capacity(data.len() * 4 / 3 + 4);
    for ch in data.chunks(3) {
        let n = (ch[0] as u32) << 16 | (*ch.get(1).unwrap_or(&0) as u32) << 8 | *ch.get(2).unwrap_or(&0) as u32;
        for k in 0..ch.len() + 1 {
            s.push(B64[((n >> (18 - 6 * k)) & 63) as usize] as char);
        }
    }
    s
}

fn unb64(s: &str) -> Option<Vec<u8>> {
    let vals: Vec<u32> = s.bytes().map(|b| B64.iter().position(|&c| c == b).map(|p| p as u32)).collect::<Option<_>>()?;
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    for ch in vals.chunks(4) {
        if ch.len() < 2 {
            return None;
        }
        let n = ch.iter().enumerate().fold(0u32, |n, (k, &v)| n | v << (18 - 6 * k));
        for k in 0..ch.len() - 1 {
            out.push((n >> (16 - 8 * k)) as u8);
        }
    }
    Some(out)
}

fn checksum(data: &[u8]) -> u32 {
    data.iter().fold(0x811c9dc5u32, |h, &b| (h ^ b as u32).wrapping_mul(0x01000193))
}

/// Le code de secours d'une sauvegarde (son texte JSON).
pub fn to_code(json: &str) -> String {
    let packed = compress(json.as_bytes());
    format!("{PREFIX}{}-{:08x}", b64(&packed), checksum(json.as_bytes()))
}

/// Relit un code de secours (les espaces et retours à la ligne ajoutés par une messagerie sont ignorés, comme le texte
/// collé avant ou après lui). Le code n'a qu'un tiret après son préfixe : ceux d'après sont dans le texte qui le suit.
/// De deux codes collés ensemble, c'est le premier qui compte.
pub fn from_code(code: &str) -> Option<String> {
    let clean: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    let (debut, prefixe) = [PREFIX, PREFIX_AVANT].iter().filter_map(|p| Some((clean.find(p)?, p))).min()?;
    let body = &clean[debut + prefixe.len()..];
    let (data, sum) = body.split_once('-')?;
    let json = String::from_utf8(decompress(&unb64(data)?)?).ok()?;
    if format!("{:08x}", checksum(json.as_bytes())) != sum.get(..8)? {
        return None;
    }
    Some(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_compression() {
        let json = r#"{"lang":"fr","sound":true,"stars":[[3,2,3,3,3,2,1,3],[1,1,1],[],[],[]],"best":[[41,60,52,48,33],[300],[],[],[]],"owned":["uni:pre","uni:geo","piece:pre:1"],"tips":["tuto_done","lesson_x2"]}"#.repeat(6);
        let code = to_code(&json);
        assert!(code.starts_with("NOTOCA2-"));
        assert!(code.len() < json.len(), "{} ≥ {}", code.len(), json.len());
        assert_eq!(from_code(&code).as_deref(), Some(json.as_str()));
        // Coupé en lignes par une messagerie : toujours lisible.
        let wrapped: String = code.as_bytes().chunks(40).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("\n ");
        assert_eq!(from_code(&format!("Voici : {wrapped}")).as_deref(), Some(json.as_str()));
        for s in ["", "a", "ab", "abc", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "€ héhé 🦔"] {
            assert_eq!(from_code(&to_code(s)).as_deref(), Some(s));
        }
    }

    /// Deux messages copiés ensemble : ce qui suit le code ne le fait plus refuser, même avec un tiret.
    #[test]
    fn le_texte_autour_du_code_ne_gene_pas() {
        let json = r#"{"stars":[[3,3,3]]}"#;
        let c = to_code(json);
        for t in [format!("Mon code - Notoca : {c}"), format!("{c}\nbisous"), format!("{c}\nà tout-à-l'heure"), format!("[26/12 21:03] Moi : {c}\n[26/12 21:04] Moi : c'est-à-dire")] {
            assert_eq!(from_code(&t).as_deref(), Some(json), "{t}");
        }
    }

    /// La lecture des codes de la 1.6.0, telle quelle (celle de la 1.2.0 et de la 1.5.0 est la même).
    fn from_code_1_6_0(code: &str) -> Option<String> {
        let clean: String = code.chars().filter(|c| !c.is_whitespace()).collect();
        let body = &clean[clean.find("NOTOCA1-")? + "NOTOCA1-".len()..];
        let (data, sum) = body.rsplit_once('-')?;
        let json = String::from_utf8(decompress(&unb64(data)?)?).ok()?;
        if format!("{:08x}", checksum(json.as_bytes())) != sum.get(..8)? {
            return None;
        }
        Some(json)
    }

    /// Un code fabriqué par la 1.6.0 (sa propre fonction, sur ce texte).
    const JSON_1_6_0: &str = r#"{"stars":[[3,3,3]]}"#;
    const CODE_1_6_0: &str = "NOTOCA1-AHsic3RhcnMiIDpbWzMsACBdXQB9-aea986ed";

    /// Un nouveau code collé dans une vieille appli y est refusé : la partie de là-bas reste. Les vieux codes, eux, se
    /// lisent toujours ici.
    #[test]
    fn les_vieilles_versions_refusent_les_nouveaux_codes() {
        assert_eq!(from_code_1_6_0(CODE_1_6_0).as_deref(), Some(JSON_1_6_0));
        assert_eq!(from_code(CODE_1_6_0).as_deref(), Some(JSON_1_6_0));
        for json in [JSON_1_6_0, "", r#"{"solved_total":0}"#] {
            let code = to_code(json);
            assert_eq!(from_code_1_6_0(&code), None);
            assert_eq!(from_code(&code).as_deref(), Some(json));
        }
        // Collés ensemble, le premier compte, quel que soit son âge.
        let nouveau = to_code("autre");
        assert_eq!(from_code(&format!("{CODE_1_6_0}\n{nouveau}")).as_deref(), Some(JSON_1_6_0));
        assert_eq!(from_code(&format!("{nouveau}\n{CODE_1_6_0}")).as_deref(), Some("autre"));
    }

    #[test]
    fn damaged_codes_are_refused() {
        let code = to_code(r#"{"stars":[[3,3,3]]}"#);
        let mut b = code.clone().into_bytes();
        let k = PREFIX.len() + 3;
        b[k] = if b[k] == b'A' { b'B' } else { b'A' };
        assert_eq!(from_code(&String::from_utf8(b).unwrap()), None);
        assert_eq!(from_code(&code[..code.len() - 3]), None);
        assert_eq!(from_code("bonjour"), None);
    }
}
