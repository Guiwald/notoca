//! Vibrations : le vibreur du téléphone sur Android (par JNI), `navigator.vibrate` dans un navigateur qui le
//! connaît (Chrome sur Android ; pas Safari sur iPhone). Rien ailleurs. Repris de Bouchon ! (`src/haptics.rs`),
//! avec en plus le double coup.
//!
//! La force se règle par la durée : le navigateur ne dose pas l'intensité, et beaucoup de téléphones non plus.

/// Le téléphone ou le navigateur sait vibrer : sur Android, oui ; dans un navigateur, si `navigator.vibrate`
/// existe (pas sur iPhone) ; ailleurs, non. Le réglage « Vibrations » ne se montre que là.
pub fn possible() -> bool {
    #[cfg(target_arch = "wasm32")]
    return unsafe { regions_vibrate_ok() != 0 };
    #[cfg(target_os = "android")]
    return true;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    false
}

/// Un coup de `ms` millisecondes.
pub fn coup(ms: u32) {
    motif(&[ms]);
}

/// Deux coups de `ms` millisecondes, séparés de `pause` millisecondes.
pub fn double(ms: u32, pause: u32) {
    motif(&[ms, pause, ms]);
}

/// Vibre, se tait, vibre… (durées en millisecondes, la première est une vibration). Au plus 5 durées.
fn motif(d: &[u32]) {
    if d.is_empty() || d[0] == 0 {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    unsafe {
        let g = |i: usize| d.get(i).copied().unwrap_or(0);
        regions_vibrate(g(0), g(1), g(2), g(3), g(4));
    }
    #[cfg(target_os = "android")]
    android::motif(d);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    let _ = d;
}

#[cfg(target_arch = "wasm32")]
extern "C" {
    /// `web/regions_storage.js` : `navigator.vibrate([a, b, c, d, e])` sans les zéros de fin.
    fn regions_vibrate(a: u32, b: u32, c: u32, d: u32, e: u32);
    /// 1 si `navigator.vibrate` existe.
    fn regions_vibrate_ok() -> u32;
}

#[cfg(target_os = "android")]
mod android {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
    use ndk_sys::{jint, jlong, jobject, JNIEnv};
    use std::ffi::CString;

    /// Références locales JNI, effacées à la fin de l'appel.
    struct Locals {
        env: *mut JNIEnv,
        del: unsafe extern "C" fn(*mut JNIEnv, jobject),
        refs: Vec<jobject>,
    }

    impl Locals {
        fn keep(&mut self, o: jobject) -> Option<jobject> {
            if o.is_null() {
                None
            } else {
                self.refs.push(o);
                Some(o)
            }
        }
    }

    impl Drop for Locals {
        fn drop(&mut self) {
            for &r in &self.refs {
                unsafe { (self.del)(self.env, r) };
            }
        }
    }

    fn c(s: &str) -> CString {
        CString::new(s).unwrap()
    }

    /// Toute erreur Java est effacée : une vibration manquée ne doit jamais arrêter le jeu. À n'appeler que depuis
    /// la boucle du jeu (le thread principal, déjà attaché à la JVM).
    pub fn motif(d: &[u32]) {
        unsafe {
            let env = attach_jni_env();
            let activity = ACTIVITY;
            if env.is_null() || (*env).is_null() || activity.is_null() {
                return;
            }
            let _ = motif_in(env, activity, d);
        }
    }

    /// L'effet : `createOneShot(ms, -1)` pour un coup, `createWaveform([0, a, b, c…], -1)` sinon (Android 8+,
    /// le minimum du jeu). Amplitude par défaut : le réglage d'intensité du téléphone s'applique.
    /// Android 13 et plus : `vibrate(effet, VibrationAttributes(USAGE_MEDIA))`, la vibration d'un jeu. Sans usage,
    /// Android 14 la range en retour tactile, et le réglage système des vibrations au toucher, souvent coupé, la
    /// fait taire (Bouchon ! v0.4.2). Avant Android 13 : `vibrate(effet)`.
    unsafe fn motif_in(env: *mut JNIEnv, activity: jobject, d: &[u32]) -> Option<()> {
        let f = &**env;
        let get_class = f.GetObjectClass?;
        let get_method = f.GetMethodID?;
        let new_string = f.NewStringUTF?;
        let call_object = f.CallObjectMethod?;
        let call_void = f.CallVoidMethod?;
        let exc_check = f.ExceptionCheck?;
        let exc_clear = f.ExceptionClear?;
        let find_class = f.FindClass?;
        let get_static_method = f.GetStaticMethodID?;
        let call_static_object = f.CallStaticObjectMethod?;
        let get_static_field = f.GetStaticFieldID?;
        let get_static_int = f.GetStaticIntField?;
        let new_long_array = f.NewLongArray?;
        let set_long_region = f.SetLongArrayRegion?;
        let mut l = Locals { env, del: f.DeleteLocalRef?, refs: Vec::new() };
        // Une exception Java déjà pendante n'est pas la nôtre : on n'appelle rien.
        if exc_check(env) != 0 {
            return None;
        }
        let ok = || {
            if exc_check(env) != 0 {
                exc_clear(env);
                None
            } else {
                Some(())
            }
        };
        let some = |p: *mut std::ffi::c_void| (!p.is_null()).then_some(());

        // Le vibreur.
        let cls = l.keep(get_class(env, activity));
        ok()?;
        let mid = get_method(env, cls?, c("getSystemService").as_ptr(), c("(Ljava/lang/String;)Ljava/lang/Object;").as_ptr());
        ok()?;
        some(mid as _)?;
        let name = l.keep(new_string(env, c("vibrator").as_ptr()));
        ok()?;
        let vib = l.keep(call_object(env, activity, mid, name?));
        ok()?;
        let vib = vib?;
        let vcls = l.keep(get_class(env, vib));
        ok()?;
        let vcls = vcls?;

        // L'effet.
        let ecls = l.keep(find_class(env, c("android/os/VibrationEffect").as_ptr()));
        ok()?;
        let ecls = ecls?;
        let effect = if d.len() == 1 {
            let one_shot = get_static_method(env, ecls, c("createOneShot").as_ptr(), c("(JI)Landroid/os/VibrationEffect;").as_ptr());
            ok()?;
            some(one_shot as _)?;
            l.keep(call_static_object(env, ecls, one_shot, d[0] as jlong, -1 as jint))
        } else {
            // Le motif commence par un silence : [0, vibre, tais-toi, vibre…].
            let t: Vec<jlong> = std::iter::once(0).chain(d.iter().map(|&x| x as jlong)).collect();
            let arr = l.keep(new_long_array(env, t.len() as _));
            ok()?;
            let arr = arr?;
            set_long_region(env, arr as _, 0, t.len() as _, t.as_ptr());
            ok()?;
            let waveform = get_static_method(env, ecls, c("createWaveform").as_ptr(), c("([JI)Landroid/os/VibrationEffect;").as_ptr());
            ok()?;
            some(waveform as _)?;
            l.keep(call_static_object(env, ecls, waveform, arr, -1 as jint))
        };
        ok()?;
        let effect = effect?;

        // Android 13 et plus : usage MEDIA.
        let media = (|| -> Option<()> {
            // Absente avant Android 13 : l'exception est effacée et l'on vibre sans usage.
            let acls = l.keep(find_class(env, c("android/os/VibrationAttributes").as_ptr()));
            ok()?;
            let acls = acls?;
            let fid = get_static_field(env, acls, c("USAGE_MEDIA").as_ptr(), c("I").as_ptr());
            ok()?;
            some(fid as _)?;
            let usage = get_static_int(env, acls, fid);
            ok()?;
            let for_usage = get_static_method(env, acls, c("createForUsage").as_ptr(), c("(I)Landroid/os/VibrationAttributes;").as_ptr());
            ok()?;
            some(for_usage as _)?;
            let attrs = l.keep(call_static_object(env, acls, for_usage, usage));
            ok()?;
            let attrs = attrs?;
            let vmid = get_method(env, vcls, c("vibrate").as_ptr(), c("(Landroid/os/VibrationEffect;Landroid/os/VibrationAttributes;)V").as_ptr());
            ok()?;
            some(vmid as _)?;
            call_void(env, vib, vmid, effect, attrs);
            ok()
        })();
        if media.is_some() {
            return Some(());
        }

        // Avant Android 13 : vibrate(effet).
        let vmid = get_method(env, vcls, c("vibrate").as_ptr(), c("(Landroid/os/VibrationEffect;)V").as_ptr());
        ok()?;
        some(vmid as _)?;
        call_void(env, vib, vmid, effect);
        ok()
    }
}
