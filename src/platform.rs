//! L'heure, le fuseau horaire et le partage d'un texte, selon la plateforme (web, Android, ordinateur).

/// Secondes depuis le 1er janvier 1970 (UTC).
pub fn now() -> f64 {
    macroquad::miniquad::date::now()
}

thread_local! {
    /// Le décalage horaire, et l'heure où il a été lu : on le relit au plus une fois par minute (le jeu
    /// demande la date à chaque image ; un appel JNI ou un processus à chaque fois coûterait cher).
    static OFFSET: std::cell::Cell<(f64, i32)> = const { std::cell::Cell::new((f64::NEG_INFINITY, 0)) };
}

/// Le décalage horaire local, en minutes (heure d'été comprise), relu au plus une fois par minute.
pub fn tz_offset_min() -> i32 {
    let now = now();
    OFFSET.with(|c| {
        let (at, off) = c.get();
        if now - at < 60.0 && now >= at {
            return off;
        }
        let off = read_offset();
        c.set((now, off));
        off
    })
}

fn read_offset() -> i32 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { regions_tz_offset_min() }
    }
    #[cfg(target_os = "android")]
    {
        crate::android::tz_offset_min().unwrap_or(0)
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        // Ordinateur (essais) : `date +%z` donne « +0100 ».
        std::process::Command::new("date")
            .arg("+%z")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| {
                let s = s.trim();
                let sign = if s.starts_with('-') { -1 } else { 1 };
                let v: i32 = s.trim_start_matches(['+', '-']).parse().ok()?;
                Some(sign * (v / 100 * 60 + v % 100))
            })
            .unwrap_or(0)
    }
}

/// Le jour local (jours depuis 1970).
pub fn today() -> u32 {
    regions::daily::day_of(now(), tz_offset_min())
}

/// Ce qu'a donné un partage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shared {
    /// La feuille de partage du système s'est ouverte.
    Opened,
    /// Pas de feuille de partage : le texte est copié dans le presse-papiers.
    Copied,
    Failed,
}

/// Partage un texte en un toucher : la feuille de partage du système (WhatsApp…), ou le presse-papiers.
pub fn share(text: &str) -> Shared {
    #[cfg(target_arch = "wasm32")]
    {
        match unsafe { regions_share(text.as_ptr(), text.len() as u32) } {
            1 => Shared::Opened,
            2 => Shared::Copied,
            _ => Shared::Failed,
        }
    }
    #[cfg(target_os = "android")]
    {
        if crate::android::share(text) {
            Shared::Opened
        } else {
            Shared::Failed
        }
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        macroquad::miniquad::window::clipboard_set(text);
        Shared::Copied
    }
}

/// Un texte à coller (le code de secours) : sur le web, la boîte de saisie du navigateur (avec `message`) ;
/// sur Android et l'ordinateur, le presse-papiers.
pub fn paste_text(message: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let n = unsafe { regions_prompt(message.as_ptr(), message.len() as u32) };
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        unsafe { regions_storage_take(buf.as_mut_ptr(), n) };
        String::from_utf8(buf).ok()
    }
    #[cfg(target_os = "android")]
    {
        let _ = message;
        crate::android::clipboard_text()
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let _ = message;
        macroquad::miniquad::window::clipboard_get()
    }
}

/// Le système demande-t-il moins d'animations (`prefers-reduced-motion` sur le web, échelle des animations
/// à 0 sur Android) ? Lu une fois, au premier lancement.
pub fn prefers_reduced_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { regions_reduced_motion() != 0 }
    }
    #[cfg(target_os = "android")]
    {
        crate::android::animations_off().unwrap_or(false)
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        false
    }
}

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn regions_reduced_motion() -> u32;
    fn regions_share(ptr: *const u8, len: u32) -> u32;
    fn regions_tz_offset_min() -> i32;
    fn regions_prompt(ptr: *const u8, len: u32) -> u32;
    fn regions_storage_take(dst: *mut u8, len: u32);
}
