// Plugin miniquad : sauvegarde dans le localStorage, langue du navigateur, partage d'un texte.
(function () {
    var pending = null;
    function str(ptr, len) {
        return new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
    }
    function give(s) {
        pending = new TextEncoder().encode(String(s));
        return pending.length;
    }
    function register_plugin(importObject) {
        importObject.env.regions_storage_get = function (kp, kl) {
            var v = null;
            try { v = window.localStorage.getItem(str(kp, kl)); } catch (e) { v = null; }
            if (v === null) { pending = null; return 0; }
            return give(v);
        };
        importObject.env.regions_storage_take = function (dst, len) {
            if (pending === null) return;
            new Uint8Array(wasm_memory.buffer, dst, len).set(pending.subarray(0, len));
            pending = null;
        };
        importObject.env.regions_locale_get = function () {
            var langs = (navigator.languages && navigator.languages.length) ? navigator.languages : [navigator.language || ""];
            return give(langs[0] || "");
        };
        importObject.env.regions_storage_set = function (kp, kl, vp, vl) {
            try { window.localStorage.setItem(str(kp, kl), str(vp, vl)); } catch (e) { }
        };
        // Partage : la feuille de partage du téléphone si elle existe, sinon le presse-papiers.
        // Rend 1 (partage ouvert), 2 (copié), 0 (échec).
        importObject.env.regions_share = function (tp, tl) {
            var text = str(tp, tl);
            function copy() {
                try {
                    if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(text).catch(function () { }); return 2; }
                } catch (e) { }
                return 0;
            }
            try {
                // Feuille de partage refusée ou fermée sans choix : on copie quand même le texte.
                if (navigator.share) { navigator.share({ text: text }).catch(function (e) { if (!e || e.name !== "AbortError") copy(); }); return 1; }
            } catch (e) { }
            return copy();
        };
        // Un texte à coller (le code de secours) : la boîte de saisie du navigateur. Rend sa longueur (0 :
        // rien), le texte se lit ensuite avec regions_storage_take.
        importObject.env.regions_prompt = function (mp, ml) {
            var v = null;
            try { v = window.prompt(str(mp, ml), ""); } catch (e) { v = null; }
            if (v === null || v === "") { pending = null; return 0; }
            return give(v);
        };
        // Le navigateur demande-t-il moins d'animations ?
        importObject.env.regions_reduced_motion = function () {
            try { return window.matchMedia("(prefers-reduced-motion: reduce)").matches ? 1 : 0; } catch (e) { return 0; }
        };
        // Jours depuis 1970 en heure locale, et décalage horaire (minutes).
        importObject.env.regions_tz_offset_min = function () {
            return -new Date().getTimezoneOffset();
        };
        // Vibrations (src/haptique.rs) : Chrome sur Android les connaît, Safari sur iPhone non.
        importObject.env.regions_vibrate_ok = function () {
            return (typeof navigator.vibrate === "function") ? 1 : 0;
        };
        importObject.env.regions_vibrate = function (a, b, c, d, e) {
            var m = [a, b, c, d, e];
            while (m.length > 1 && m[m.length - 1] === 0) m.pop();
            try { if (navigator.vibrate) navigator.vibrate(m); } catch (x) { }
        };
    }
    miniquad_add_plugin({ register_plugin: register_plugin, name: "regions_storage", version: 1 });
})();
