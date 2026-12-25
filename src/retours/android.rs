//! Retours — sous Android, ouvre la page d'avis dans un onglet Chrome personnalisé **partiel** : un panneau qui
//! monte du bas de l'écran, le jeu reste visible au-dessus et vivant dessous ; le retour ou la croix y ramène.
//! Pour un jeu macroquad (miniquad 0.4) : JNI brut, sans Java à injecter, dans le style de `bouchon/src/haptics.rs`.
//! Partie du module Retours (`mod.rs` l'appelle depuis `retours::ouvrir`) : rien à faire chez l'hôte.
//!
//! - Chrome 107 et plus montre le panneau partiel (hauteur de départ : 72 % de l'écran, que le joueur peut agrandir).
//!   Ailleurs, ou si Chrome refuse le panneau, la page s'ouvre en onglet personnalisé plein écran, puis en simple
//!   navigateur. Une erreur Java est toujours effacée : un bouton d'avis ne doit jamais arrêter le jeu.
//! - L'activité du jeu passe en pause pendant que le panneau est ouvert (onPause) : le jeu doit se mettre en pause
//!   lui-même (miniquad : `EventHandler::window_minimized_event` / perte du focus), comme pour un appel entrant.
//! - À n'appeler que depuis la boucle du jeu (le thread principal de miniquad, déjà attaché à la JVM).

use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
use ndk_sys::{jint, jobject, JNIEnv};
use std::ffi::CString;

struct Locales {
    env: *mut JNIEnv,
    del: unsafe extern "C" fn(*mut JNIEnv, jobject),
    refs: Vec<jobject>,
}

impl Locales {
    fn garder(&mut self, o: jobject) -> Option<jobject> {
        if o.is_null() {
            None
        } else {
            self.refs.push(o);
            Some(o)
        }
    }
}

impl Drop for Locales {
    fn drop(&mut self) {
        for &r in &self.refs {
            unsafe { (self.del)(self.env, r) };
        }
    }
}

fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}

/// Ouvre `url` (rendue par `retours::lien`) ; `barre` : la couleur de la barre du panneau (ARGB). Rend vrai si une
/// activité s'est ouverte.
pub fn ouvrir(url: &str, barre: u32) -> bool {
    unsafe {
        let env = attach_jni_env();
        if env.is_null() || (*env).is_null() || ACTIVITY.is_null() {
            return false;
        }
        ouvrir_dans(env, ACTIVITY, url, barre, true).is_some() || ouvrir_dans(env, ACTIVITY, url, barre, false).is_some()
    }
}

/// `onglet` : vrai = onglet personnalisé partiel (startActivityForResult, exigé par Chrome pour le panneau partiel
/// sans session) ; faux = simple ACTION_VIEW (le navigateur par défaut).
unsafe fn ouvrir_dans(env: *mut JNIEnv, activite: jobject, url: &str, barre: u32, onglet: bool) -> Option<()> {
    let f = &**env;
    let find_class = f.FindClass?;
    let get_method = f.GetMethodID?;
    let get_static_method = f.GetStaticMethodID?;
    let get_field = f.GetFieldID?;
    let get_int_field = f.GetIntField?;
    let new_object = f.NewObject?;
    let new_string = f.NewStringUTF?;
    let call_object = f.CallObjectMethod?;
    let call_static_object = f.CallStaticObjectMethod?;
    let call_void = f.CallVoidMethod?;
    let exc_check = f.ExceptionCheck?;
    let exc_clear = f.ExceptionClear?;
    let mut l = Locales { env, del: f.DeleteLocalRef?, refs: Vec::new() };
    if exc_check(env) != 0 {
        return None; // une exception Java pendante n'est pas la nôtre
    }
    let ok = || {
        if exc_check(env) != 0 {
            exc_clear(env);
            None
        } else {
            Some(())
        }
    };
    let s = |l: &mut Locales, t: &str| l.garder(new_string(env, c(t).as_ptr()));

    // Uri.parse(url)
    let cls_uri = l.garder(find_class(env, c("android/net/Uri").as_ptr()));
    ok()?;
    let parse = get_static_method(env, cls_uri?, c("parse").as_ptr(), c("(Ljava/lang/String;)Landroid/net/Uri;").as_ptr());
    ok()?;
    let j_url = s(&mut l, url)?;
    let uri = l.garder(call_static_object(env, cls_uri?, parse, j_url));
    ok()?;

    // new Intent(ACTION_VIEW, uri)
    let cls_intent = l.garder(find_class(env, c("android/content/Intent").as_ptr()));
    ok()?;
    let init = get_method(env, cls_intent?, c("<init>").as_ptr(), c("(Ljava/lang/String;Landroid/net/Uri;)V").as_ptr());
    ok()?;
    let action = s(&mut l, "android.intent.action.VIEW")?;
    let intent = l.garder(new_object(env, cls_intent?, init, action, uri?))?;
    ok()?;

    if !onglet {
        let start = get_method(env, f.GetObjectClass?(env, activite), c("startActivity").as_ptr(), c("(Landroid/content/Intent;)V").as_ptr());
        ok()?;
        call_void(env, activite, start, intent);
        return ok();
    }

    // Onglet personnalisé : un Bundle avec EXTRA_SESSION = null suffit (pas besoin de la bibliothèque androidx.browser).
    let cls_bundle = l.garder(find_class(env, c("android/os/Bundle").as_ptr()));
    ok()?;
    let b_init = get_method(env, cls_bundle?, c("<init>").as_ptr(), c("()V").as_ptr());
    ok()?;
    let bundle = l.garder(new_object(env, cls_bundle?, b_init))?;
    ok()?;
    let put_binder = get_method(env, cls_bundle?, c("putBinder").as_ptr(), c("(Ljava/lang/String;Landroid/os/IBinder;)V").as_ptr());
    ok()?;
    let k_session = s(&mut l, "android.support.customtabs.extra.SESSION")?;
    call_void(env, bundle, put_binder, k_session, std::ptr::null_mut::<std::ffi::c_void>());
    ok()?;
    let put_extras = get_method(env, cls_intent?, c("putExtras").as_ptr(), c("(Landroid/os/Bundle;)Landroid/content/Intent;").as_ptr());
    ok()?;
    l.garder(call_object(env, intent, put_extras, bundle));
    ok()?;

    // Hauteur du panneau : 72 % de l'écran.
    let cls_act = l.garder(f.GetObjectClass?(env, activite))?;
    let get_res = get_method(env, cls_act, c("getResources").as_ptr(), c("()Landroid/content/res/Resources;").as_ptr());
    ok()?;
    let res = l.garder(call_object(env, activite, get_res))?;
    let cls_res = l.garder(f.GetObjectClass?(env, res))?;
    let get_dm = get_method(env, cls_res, c("getDisplayMetrics").as_ptr(), c("()Landroid/util/DisplayMetrics;").as_ptr());
    ok()?;
    let dm = l.garder(call_object(env, res, get_dm))?;
    let cls_dm = l.garder(f.GetObjectClass?(env, dm))?;
    let champ_h = get_field(env, cls_dm, c("heightPixels").as_ptr(), c("I").as_ptr());
    ok()?;
    let hauteur: jint = (get_int_field(env, dm, champ_h) as f32 * 0.72) as jint;

    let put_int = get_method(env, cls_intent?, c("putExtra").as_ptr(), c("(Ljava/lang/String;I)Landroid/content/Intent;").as_ptr());
    ok()?;
    for (cle, valeur) in [
        ("androidx.browser.customtabs.extra.INITIAL_ACTIVITY_HEIGHT_PX", hauteur),
        ("androidx.browser.customtabs.extra.ACTIVITY_HEIGHT_RESIZE_BEHAVIOR", 0), // le joueur peut agrandir
        ("android.support.customtabs.extra.TOOLBAR_COLOR", barre as jint),
        ("androidx.browser.customtabs.extra.SHARE_STATE", 2),                    // pas de bouton « partager »
        ("android.support.customtabs.extra.TITLE_VISIBILITY", 0),
    ] {
        let k = s(&mut l, cle)?;
        l.garder(call_object(env, intent, put_int, k, valeur));
        ok()?;
    }

    let start = get_method(env, cls_act, c("startActivityForResult").as_ptr(), c("(Landroid/content/Intent;I)V").as_ptr());
    ok()?;
    call_void(env, activite, start, intent, 4242 as jint);
    ok()
}
