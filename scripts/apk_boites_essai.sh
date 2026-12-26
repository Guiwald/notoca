#!/usr/bin/env bash
# Construit l'APK d'essai des trois boîtes (fonctionnalité Cargo « boites-essai ») pour le téléphone. Il
# s'installe À CÔTÉ du jeu publié (fr.guiwald.notoca), sans toucher à sa sauvegarde :
# - paquet fr.guiwald.boites.notoca (le dernier segment reste « notoca », le nom du binaire), nom affiché
#   « Notoca boîtes », sa propre sauvegarde (src/save.rs, avec la fonctionnalité) ;
# - signé avec la clé de debug locale (~/.android/debug.keystore) : aucun secret.
# Cargo.toml n'est changé que le temps de la construction (package_name, label et res), puis remis tel quel.
#
# scripts/apk_boites_essai.sh   → target/essai/notoca-boites-essai.apk
# Il faut le NDK, cargo-quad-apk (docs/android.md) et Pillow (l'icône).
set -euo pipefail
cd "$(dirname "$0")/.."
PKG=fr.guiwald.boites.notoca
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
export NDK_HOME="${NDK_HOME:-$ANDROID_HOME/ndk/28.2.13676358}"
# La plateforme demandée par Cargo.toml (android_version) manque-t-elle ? Un miroir du SDK dans target/, où elle
# pointe vers la plateforme installée la plus récente (comme l'essai de Bouchon). Le SDK n'est pas modifié.
PLAT=$(sed -n 's/^android_version = \([0-9]*\)/\1/p' Cargo.toml)
if [ ! -f "$ANDROID_HOME/platforms/android-$PLAT/android.jar" ]; then
  REAL="$ANDROID_HOME"
  MIRROR="$PWD/target/sdk-miroir"
  rm -rf "${MIRROR:?}" && mkdir -p "$MIRROR/platforms"
  for d in "$REAL"/*; do [ "$(basename "$d")" = platforms ] || ln -s "$d" "$MIRROR/$(basename "$d")"; done
  for d in "$REAL"/platforms/*; do ln -s "$d" "$MIRROR/platforms/$(basename "$d")"; done
  INSTALLED=$(ls -d "$REAL"/platforms/android-* | sort -V | tail -n 1)
  ln -s "$INSTALLED" "$MIRROR/platforms/android-$PLAT"
  echo "android-$PLAT absente : miroir du SDK, android-$PLAT → $(basename "$INSTALLED")"
  export ANDROID_HOME="$MIRROR"
fi
mkdir -p target/essai
# L'icône de l'essai : celle du jeu avec une pastille à la boîte (une copie sous target/, android/res n'est que
# lu), pour la distinguer du jeu publié sur le téléphone.
python3 scripts/icone_boites.py android/res target/essai/res
# Le commit que « Donner mon avis » envoie, lu avant de toucher à Cargo.toml (sinon il finirait par « -dirty »).
if [ -z "${RETOURS_COMMIT:-}" ]; then
  RETOURS_COMMIT=$(git rev-parse --short=12 HEAD)
  git diff --quiet HEAD || RETOURS_COMMIT="$RETOURS_COMMIT-dirty"
fi
export RETOURS_COMMIT
cp Cargo.toml target/essai/Cargo.toml.avant-apk
trap 'mv target/essai/Cargo.toml.avant-apk Cargo.toml' EXIT
# Tout identifiant est remplacé, quel qu'il soit : un essai ne doit jamais sortir sous le nom du vrai jeu.
sed -i.tmp -e "s/^package_name = \".*\"/package_name = \"$PKG\"/" \
  -e 's/^label = "Notoca"/label = "Notoca boîtes"/' \
  -e 's#^res = "android/res"#res = "target/essai/res"#' Cargo.toml && rm -f Cargo.toml.tmp
for ligne in "package_name = \"$PKG\"" 'label = "Notoca boîtes"' 'res = "target/essai/res"'; do
  grep -qxF "$ligne" Cargo.toml || { echo "ERREUR : Cargo.toml n'a pas reçu « $ligne ». Rien n'est construit." >&2; exit 1; }
done
cargo quad-apk build --release --features boites-essai
APK=target/android-artifacts/release/apk/notoca.apk
# Le paquet, lu dans l'APK elle-même.
VRAI=$("$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -n 1)/aapt2" dump packagename "$APK")
[ "$VRAI" = "$PKG" ] || { echo "ERREUR : l'APK porte le paquet « $VRAI » au lieu de « $PKG »." >&2; exit 1; }
cp "$APK" target/essai/notoca-boites-essai.apk
echo "target/essai/notoca-boites-essai.apk"
