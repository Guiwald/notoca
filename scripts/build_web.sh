#!/usr/bin/env bash
# Construit la version web dans dist/ : regions.wasm + index.html + le JS de macroquad + le plugin de
# sauvegarde + le service worker (hors ligne), dont le cache prend la version de Cargo.toml.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown --bin regions
MQ_DIR=$(cargo metadata --format-version 1 | python3 -c 'import json,sys; m=json.load(sys.stdin); print([p["manifest_path"] for p in m["packages"] if p["name"]=="macroquad"][0].rsplit("/",1)[0])')
VERSION=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["packages"][0]["version"])')
rm -rf dist && mkdir -p dist
cp target/wasm32-unknown-unknown/release/regions.wasm dist/
cp "$MQ_DIR/js/mq_js_bundle.js" dist/
cp web/index.html web/regions_storage.js web/manifest.webmanifest dist/
cp src/retours/retours_calque.js dist/  # module-retours : le calque de la page d'avis
sed "s/__VERSION__/$VERSION-$(date +%s)/" web/sw.js > dist/sw.js
cp web/icon-*.png dist/ 2>/dev/null || true
ls -la dist
