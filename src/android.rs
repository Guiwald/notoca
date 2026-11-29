//! Pont vers Android par JNI : la langue du téléphone et la fenêtre de partage (WhatsApp…).
//! Ailleurs, ces fonctions ne font rien (le web passe par `web/regions_storage.js`).

#[cfg(target_os = "android")]
#[allow(dead_code)]
mod imp {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ndk_utils, ACTIVITY};
    use std::ffi::CString;

    unsafe fn clear_exception(env: *mut ndk_sys::JNIEnv) -> bool {
        if (**env).ExceptionCheck.unwrap()(env) != 0 {
            (**env).ExceptionClear.unwrap()(env);
            return true;
        }
        false
    }

    unsafe fn jstr(env: *mut ndk_sys::JNIEnv, s: &str) -> ndk_sys::jstring {
        let c = CString::new(s.replace('\0', "")).unwrap();
        (**env).NewStringUTF.unwrap()(env, c.as_ptr())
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
            Some(ndk_utils::get_utf_str!(env, tag))
        }
    }

    /// Ouvre la fenêtre de partage d'Android avec ce texte. Rend faux en cas d'échec.
    pub fn share(text: &str) -> bool {
        unsafe {
            let env = attach_jni_env();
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
}

#[allow(unused_imports)]
pub use imp::{locale, share};
