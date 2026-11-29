//! Pont vers Android par JNI : la langue du téléphone, son fuseau horaire et la fenêtre de partage
//! (WhatsApp…).
//! Ailleurs, ces fonctions ne font rien (le web passe par `web/regions_storage.js`).

#[cfg(target_os = "android")]
#[allow(dead_code)]
mod imp {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ndk_utils, ACTIVITY};

    unsafe fn clear_exception(env: *mut ndk_sys::JNIEnv) -> bool {
        if (**env).ExceptionCheck.unwrap()(env) != 0 {
            (**env).ExceptionClear.unwrap()(env);
            return true;
        }
        false
    }

    /// Une chaîne Java, construite en UTF-16 : `NewStringUTF` attend de l'UTF-8 « modifié », où les
    /// émojis du message partagé (hors du plan de base) seraient refusés.
    /// Une chaîne Java lue en UTF-16 (pas en « UTF-8 modifié » : un émoji y serait coupé en deux et ferait
    /// planter la conversion). Au-delà d'un million de caractères, on refuse.
    unsafe fn rust_str(env: *mut ndk_sys::JNIEnv, s: ndk_sys::jstring) -> Option<String> {
        let n = (**env).GetStringLength.unwrap()(env, s);
        if clear_exception(env) || !(0..1_000_000).contains(&n) {
            return None;
        }
        let mut buf = vec![0u16; n as usize];
        (**env).GetStringRegion.unwrap()(env, s, 0, n, buf.as_mut_ptr());
        if clear_exception(env) {
            return None;
        }
        Some(String::from_utf16_lossy(&buf))
    }

    unsafe fn jstr(env: *mut ndk_sys::JNIEnv, s: &str) -> ndk_sys::jstring {
        let utf16: Vec<u16> = s.replace('\0', "").encode_utf16().collect();
        (**env).NewString.unwrap()(env, utf16.as_ptr() as _, utf16.len() as _)
    }

    /// Le décalage du fuseau horaire du téléphone (minutes), heure d'été comprise.
    pub fn tz_offset_min() -> Option<i32> {
        unsafe {
            let env = attach_jni_env();
            // Un cadre de références locales : tout ce qu'on crée ici est libéré en sortant.
            if (**env).PushLocalFrame.unwrap()(env, 16) != 0 {
                clear_exception(env);
                return None;
            }
            let r = tz_offset_in_frame(env);
            (**env).PopLocalFrame.unwrap()(env, std::ptr::null_mut());
            r
        }
    }

    unsafe fn tz_offset_in_frame(env: *mut ndk_sys::JNIEnv) -> Option<i32> {
        {
            let cls = (**env).FindClass.unwrap()(env, b"java/util/TimeZone\0".as_ptr() as _);
            if cls.is_null() || clear_exception(env) {
                return None;
            }
            let m = (**env).GetStaticMethodID.unwrap()(env, cls, b"getDefault\0".as_ptr() as _, b"()Ljava/util/TimeZone;\0".as_ptr() as _);
            if m.is_null() || clear_exception(env) {
                return None;
            }
            let tz = (**env).CallStaticObjectMethod.unwrap()(env, cls, m);
            if tz.is_null() || clear_exception(env) {
                return None;
            }
            let now_ms = (macroquad::miniquad::date::now() * 1000.0) as i64;
            let off: i32 = ndk_utils::call_int_method!(env, tz, "getOffset", "(J)I", now_ms);
            if clear_exception(env) {
                return None;
            }
            Some(off / 60_000)
        }
    }

    pub fn locale() -> Option<String> {
        unsafe {
            let env = attach_jni_env();
            let cls = (**env).FindClass.unwrap()(env, b"java/util/Locale\0".as_ptr() as _);
            if cls.is_null() || clear_exception(env) {
                return None;
            }
            let m = (**env).GetStaticMethodID.unwrap()(env, cls, b"getDefault\0".as_ptr() as _, b"()Ljava/util/Locale;\0".as_ptr() as _);
            if m.is_null() || clear_exception(env) {
                return None;
            }
            let loc = (**env).CallStaticObjectMethod.unwrap()(env, cls, m);
            if loc.is_null() || clear_exception(env) {
                return None;
            }
            let tag = ndk_utils::call_object_method!(env, loc, "toLanguageTag", "()Ljava/lang/String;");
            if tag.is_null() || clear_exception(env) {
                return None;
            }
            rust_str(env, tag)
        }
    }

    /// Le texte du presse-papiers (le code de secours copié depuis WhatsApp…).
    pub fn clipboard_text() -> Option<String> {
        unsafe {
            let env = attach_jni_env();
            if (**env).PushLocalFrame.unwrap()(env, 32) != 0 {
                clear_exception(env);
                return None;
            }
            let r = clipboard_in_frame(env);
            (**env).PopLocalFrame.unwrap()(env, std::ptr::null_mut());
            r
        }
    }

    unsafe fn clipboard_in_frame(env: *mut ndk_sys::JNIEnv) -> Option<String> {
        let name = jstr(env, "clipboard");
        let cm = ndk_utils::call_object_method!(env, ACTIVITY, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", name);
        if cm.is_null() || clear_exception(env) {
            return None;
        }
        let clip = ndk_utils::call_object_method!(env, cm, "getPrimaryClip", "()Landroid/content/ClipData;");
        if clip.is_null() || clear_exception(env) {
            return None;
        }
        let item = ndk_utils::call_object_method!(env, clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", 0i32);
        if item.is_null() || clear_exception(env) {
            return None;
        }
        let cs = ndk_utils::call_object_method!(env, item, "coerceToText", "(Landroid/content/Context;)Ljava/lang/CharSequence;", ACTIVITY);
        if cs.is_null() || clear_exception(env) {
            return None;
        }
        let s = ndk_utils::call_object_method!(env, cs, "toString", "()Ljava/lang/String;");
        if s.is_null() || clear_exception(env) {
            return None;
        }
        rust_str(env, s)
    }

    /// Les animations sont-elles coupées dans les réglages d'Android (échelle de durée des animations à 0) ?
    pub fn animations_off() -> Option<bool> {
        unsafe {
            let env = attach_jni_env();
            if (**env).PushLocalFrame.unwrap()(env, 16) != 0 {
                clear_exception(env);
                return None;
            }
            let r = animations_in_frame(env);
            (**env).PopLocalFrame.unwrap()(env, std::ptr::null_mut());
            r
        }
    }

    unsafe fn animations_in_frame(env: *mut ndk_sys::JNIEnv) -> Option<bool> {
        let resolver = ndk_utils::call_object_method!(env, ACTIVITY, "getContentResolver", "()Landroid/content/ContentResolver;");
        if resolver.is_null() || clear_exception(env) {
            return None;
        }
        let cls = (**env).FindClass.unwrap()(env, b"android/provider/Settings$Global\0".as_ptr() as _);
        if cls.is_null() || clear_exception(env) {
            return None;
        }
        let m = (**env).GetStaticMethodID.unwrap()(env, cls, b"getFloat\0".as_ptr() as _, b"(Landroid/content/ContentResolver;Ljava/lang/String;F)F\0".as_ptr() as _);
        if m.is_null() || clear_exception(env) {
            return None;
        }
        let key = jstr(env, "animator_duration_scale");
        let v = (**env).CallStaticFloatMethod.unwrap()(env, cls, m, resolver, key, 1.0f64);
        if clear_exception(env) {
            return None;
        }
        Some(v == 0.0)
    }

    /// Ouvre la fenêtre de partage d'Android avec ce texte. Rend faux en cas d'échec.
    pub fn share(text: &str) -> bool {
        unsafe {
            let env = attach_jni_env();
            if (**env).PushLocalFrame.unwrap()(env, 32) != 0 {
                clear_exception(env);
                return false;
            }
            let ok = share_in_frame(env, text);
            (**env).PopLocalFrame.unwrap()(env, std::ptr::null_mut());
            ok
        }
    }

    unsafe fn share_in_frame(env: *mut ndk_sys::JNIEnv, text: &str) -> bool {
        {
            let action = jstr(env, "android.intent.action.SEND");
            let intent = ndk_utils::new_object!(env, "android/content/Intent", "(Ljava/lang/String;)V", action);
            if intent.is_null() || clear_exception(env) {
                return false;
            }
            let mime = jstr(env, "text/plain");
            ndk_utils::call_object_method!(env, intent, "setType", "(Ljava/lang/String;)Landroid/content/Intent;", mime);
            let key = jstr(env, "android.intent.extra.TEXT");
            let body = jstr(env, text);
            ndk_utils::call_object_method!(env, intent, "putExtra", "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;", key, body);
            if clear_exception(env) {
                return false;
            }
            let cls = (**env).FindClass.unwrap()(env, b"android/content/Intent\0".as_ptr() as _);
            let m = (**env).GetStaticMethodID.unwrap()(
                env,
                cls,
                b"createChooser\0".as_ptr() as _,
                b"(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;\0".as_ptr() as _,
            );
            if m.is_null() || clear_exception(env) {
                return false;
            }
            let chooser = (**env).CallStaticObjectMethod.unwrap()(env, cls, m, intent, std::ptr::null_mut::<std::ffi::c_void>());
            if chooser.is_null() || clear_exception(env) {
                return false;
            }
            ndk_utils::call_void_method!(env, ACTIVITY, "startActivity", "(Landroid/content/Intent;)V", chooser);
            !clear_exception(env)
        }
    }
}

#[cfg(not(target_os = "android"))]
#[allow(dead_code)]
mod imp {
    pub fn locale() -> Option<String> {
        None
    }

    pub fn share(_text: &str) -> bool {
        false
    }

    pub fn clipboard_text() -> Option<String> {
        None
    }

    pub fn animations_off() -> Option<bool> {
        None
    }

    pub fn tz_offset_min() -> Option<i32> {
        None
    }
}

#[allow(unused_imports)]
pub use imp::{animations_off, clipboard_text, locale, share, tz_offset_min};
