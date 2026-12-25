// Service worker : le jeu marche hors ligne. CACHE change à chaque version (voir scripts/build_web.sh),
// ce qui remplace l'ancienne copie.
const CACHE = "notoca-__VERSION__";
const FILES = ["./", "index.html", "regions.wasm", "mq_js_bundle.js", "regions_storage.js", "manifest.webmanifest", "icon-192.png", "icon-512.png"];
FILES.push("retours_calque.js"); // module-retours : le calque de la page d'avis, gardé hors ligne

self.addEventListener("install", (e) => {
    e.waitUntil(caches.open(CACHE).then((c) => c.addAll(FILES)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
    e.waitUntil(caches.keys().then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k)))).then(() => self.clients.claim()));
});

// Réseau d'abord (pour recevoir les mises à jour), copie en cache si hors ligne.
self.addEventListener("fetch", (e) => {
    if (e.request.method !== "GET") return;
    e.respondWith(
        fetch(e.request).then((r) => {
            // Une erreur du site (404, 5xx pendant un déploiement) : la copie en cache si on l'a.
            if (!r.ok) return caches.match(e.request, { ignoreSearch: true }).then((c) => c || r);
            // On ne garde que les vraies réponses du site (pas la page d'un portail Wi-Fi redirigé).
            if (r.type === "basic" && !r.redirected) {
                const copy = r.clone();
                caches.open(CACHE).then((c) => c.put(e.request, copy));
            }
            return r;
        }).catch(() => caches.match(e.request, { ignoreSearch: true }))
    );
});
