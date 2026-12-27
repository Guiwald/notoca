# Notoca sur Android

L'APK Android est construit par GitHub Actions. On n'a rien à installer sur le Mac pour l'obtenir :
on pousse sur `main` (ou on pose un tag `v*`) et on télécharge l'APK sur le téléphone.

![Icône](../android/res/mipmap-xxxhdpi/ic_launcher.png)

## Comment l'APK est construit

- **Workflow** : [`.github/workflows/android.yml`](../.github/workflows/android.yml), sur un runner `ubuntu-24.04`.
- **Outil** : [cargo-quad-apk](https://github.com/not-fl3/cargo-quad-apk), la colle Android de miniquad/macroquad
  (`cargo quad-apk build --release`). Il est installé depuis GitHub à un commit épinglé : la version de crates.io
  (2022) et l'image Docker `notfl3/cargo-apk` (2024, Rust 1.79) sont trop anciennes pour nos dépendances
  (nanoserde 0.2 demande Rust 1.81).
- **Versions épinglées** (en tête du workflow) : Rust `1.99.1`, NDK r28c (`28.2.13676358`), SDK Android 36.
  Pour les monter : changer la valeur, pousser, vérifier que le run reste vert.
- **Un seul APK** contenant les deux architectures : `arm64-v8a` (tous les téléphones récents) et
  `armeabi-v7a` (vieux téléphones 32 bits). Android 8.0 minimum.
- **Version** : `versionCode` = numéro du run GitHub (il ne fait que croître, donc chaque APK s'installe
  par-dessus le précédent) ; `versionName` = le tag (`0.2.0` pour `v0.2.0`), ou sinon la version de
  `Cargo.toml` suivie de `-dev.<run>+<commit>`. La CI injecte ces deux valeurs dans sa copie de `Cargo.toml` ;
  rien à faire à la main.
- **Réglages Android** : section `[package.metadata.android]` de `Cargo.toml` (nom du paquet
  `fr.guiwald.notoca`, nom affiché, portrait, plein écran, icône…). Pas de dossier `assets` : le jeu embarque
  ses ressources avec `include_bytes!`.
- **Icône** : `android/res/` est généré par `python3 android/make_icon.py` (Pillow). Icône adaptative
  (Android 8+), variante ronde et calque monochrome (icônes à thème d'Android 13+). Pour la changer : modifier
  le script, le relancer, commiter `android/`.
- **Signature** : voir plus bas. Sans clé configurée, l'APK est signé avec une clé de debug jetable et le
  run le signale par un avertissement (annotation et encadré dans le résumé).

Chaque run affiche un résumé (onglet *Summary*) : nom du fichier, taille, versions, architectures, type de
signature et empreinte du certificat.

## Quand l'APK est-il produit ?

| Événement | Résultat |
|---|---|
| push sur `main` | APK en **artefact** du run, gardé 30 jours |
| lancement manuel (*Actions* → *Android* → *Run workflow*) | idem |
| tag `v*` poussé | artefact **et** `notoca-<tag>.apk` attaché à la **Release** du tag |

Publier une version :

```sh
# 1. Mettre la même version dans Cargo.toml (version = "0.2.0"), commiter, pousser sur main.
# 2. Poser le tag et le pousser :
git tag v0.2.0
git push origin v0.2.0
```

La Release est créée si elle n'existe pas encore (sinon l'APK y est ajouté ou remplacé). Si le tag ne
correspond pas à la version de `Cargo.toml`, le run le signale par un avertissement.

## Télécharger l'APK sur le téléphone

- **Version publiée (le plus simple)** : sur le téléphone, ouvrir
  <https://github.com/Guiwald/notoca/releases>, prendre la dernière Release, déplier *Assets* et toucher
  `notoca-vX.Y.Z.apk`. Pas besoin d'être connecté : le dépôt est public.
- **Dernier build de `main`** : <https://github.com/Guiwald/notoca/actions/workflows/android.yml>, ouvrir le
  dernier run vert, section *Artifacts*, toucher `notoca-<version>-dev.<run>.apk`. Il faut être connecté à
  GitHub. Le fichier se télécharge directement en `.apk` (pas de zip).
- **Depuis le Mac, par câble** (dernier build vert de `main`). Ne pas utiliser `gh run download` : il prend
  l'APK pour un zip et le décompresse. On passe par l'API :

  ```sh
  RUN=$(gh run list -R Guiwald/notoca -w android.yml -b main -s success -L 1 --json databaseId --jq '.[0].databaseId')
  ID=$(gh api "repos/Guiwald/notoca/actions/runs/$RUN/artifacts" --jq '.artifacts[0].id')
  gh api "repos/Guiwald/notoca/actions/artifacts/$ID/zip" > notoca.apk   # malgré « zip », c'est bien l'APK
  ~/Library/Android/sdk/platform-tools/adb install -r notoca.apk
  ```

## Installer

1. Ouvrir le `.apk` téléchargé (notification du navigateur, ou appli *Fichiers* → *Téléchargements*).
2. La première fois, Android bloque : « Pour votre sécurité, votre téléphone n'est pas autorisé à installer
   des applis inconnues provenant de cette source ». Toucher *Paramètres* et activer **Autoriser cette source**
   pour le navigateur (ou *Fichiers*), puis revenir et toucher *Installer*.
   (Réglage permanent : *Paramètres* → *Applis* → *Accès spécial des applis* → *Installer des applis inconnues*.)
3. Play Protect peut afficher « Appli non reconnue » : *Plus de détails* → *Installer quand même*.

**Mises à jour** : installer le nouvel APK par-dessus l'ancien. Android l'accepte si l'APK est signé avec la
**même clé** et a un `versionCode` plus grand (la CI s'en charge). Avec la clé de debug jetable, chaque build a
une clé différente : il faut d'abord désinstaller Notoca (on perd alors la progression enregistrée sur le
téléphone). C'est pour éviter ça qu'il faut une vraie clé.

## Passer de la 1.5.0 (ou d'avant) à la 1.6.0 ou après

Jusqu'à la 1.5.0, l'identifiant du jeu était `fr.guiwald.regions`. Depuis la 1.6.0, c'est `fr.guiwald.notoca`. Pour
Android, ce sont deux applis : la nouvelle s'installe **à côté** de l'ancienne, elle ne la remplace pas, et elle commence
avec une partie vide. La partie passe de l'une à l'autre par le code de secours :

1. Installer la nouvelle, sans désinstaller l'ancienne. Il y a alors deux icônes « Notoca » pareilles : l'ancienne montre
   sa partie, la nouvelle s'ouvre sur le tutoriel. Une fois la partie passée, c'est le bouton entre « Campagne » et
   « Réglages » qui les distingue : « Univers » dans l'ancienne, « Récompenses » dans la nouvelle (en espagnol, « Mundos »
   et « Premios »). « Infos sur l'appli », dans Android, donne aussi la version.
2. Dans l'**ancienne** : « Réglages », descendre tout en bas, « Envoyer mon code ». Dans la feuille de partage, toucher
   l'icône « Copier » ; s'il n'y en a pas, s'envoyer le code par message, puis copier ce message en entier.
3. Dans la **nouvelle**, depuis la 1.6.1 : elle s'ouvre sur le tutoriel ; « J'ai déjà une partie », en haut à gauche, puis
   « Coller un code ». « Progression restaurée ! » s'affiche. (Dans la 1.6.0 : le rond ⏭, puis « Réglages », tout en bas,
   « Coller un code », « Remplacer ».)
4. Vérifier sa partie dans la nouvelle, et alors seulement désinstaller l'ancienne : sa partie disparaît avec elle.

Tout passe : niveaux, boîtes, tableaux, récompenses, défis, records, réglages et grille en cours. Une partie de la 1.4.2
passe aussi : ses étoiles deviennent des boîtes, comme avec la 1.5.0. Le code existe depuis la 0.4.0. Il est long (6 000
caractères pour une partie bien avancée, 21 000 pour un jeu presque entièrement fini), et refusé s'il en manque un bout.
Sur le site, rien à faire : la partie y est toujours.

Le code ne va que dans ce sens : ceux de la 1.6.1 commencent par `NOTOCA2-`, et les versions d'avant les refusent. Elles
remplaçaient la partie sans rien garder ; un code collé du mauvais côté ne peut donc plus l'effacer.

Ensuite, les mises à jour se font de nouveau par-dessus. La clé de signature n'a pas changé.

## Créer la clé de signature (une seule fois)

La clé prouve à Android que chaque nouvelle version vient du même auteur. **Si elle est perdue, plus aucune mise
à jour ne pourra s'installer par-dessus** : il faudra désinstaller. On la range dans
`~/.secrets-perso/regions/`, hors du dépôt, et on en garde une copie ailleurs (gestionnaire de mots de passe,
sauvegarde chiffrée).

```sh
mkdir -p ~/.secrets-perso/regions && chmod 700 ~/.secrets-perso/regions
cd ~/.secrets-perso/regions

# Magasin PKCS12 : un seul mot de passe, pour le magasin et la clé (keytool le demande deux fois).
keytool -genkeypair -v \
  -storetype PKCS12 -keystore notoca-release.p12 \
  -alias cle-release-notoca -keyalg RSA -keysize 4096 -validity 10000 \
  -dname "CN=Notoca, O=Guiwald, C=FR"
chmod 600 notoca-release.p12
```

Noter le mot de passe dans le gestionnaire de mots de passe. L'alias `cle-release-notoca` est voulu : GitHub
masque partout la valeur des secrets, et un alias `notoca` effacerait le nom de l'APK des journaux et des sorties
du workflow. Ensuite, les trois secrets du dépôt :

```sh
cd ~/.secrets-perso/regions
base64 < notoca-release.p12 | gh secret set ANDROID_KEYSTORE_B64 -R Guiwald/notoca   # base64 GNU ou macOS : les deux conviennent
gh secret set ANDROID_KEYSTORE_PASSWORD -R Guiwald/notoca   # gh demande la valeur : rien dans l'historique du shell
gh secret set ANDROID_KEY_ALIAS -R Guiwald/notoca --body cle-release-notoca
gh secret list -R Guiwald/notoca
```

(Un secret facultatif `ANDROID_KEY_PASSWORD` existe pour une clé dont le mot de passe diffère de celui du
magasin, cas d'un vieux magasin JKS. Inutile avec la commande ci-dessus.)

Vérifier : relancer le workflow (*Run workflow*, ou `gh workflow run android.yml -R Guiwald/notoca`) ; le
résumé du run doit afficher **Signature : release** et une empreinte SHA-256 égale à celle-ci :

```sh
keytool -list -v -keystore ~/.secrets-perso/regions/notoca-release.p12 -alias cle-release-notoca | grep SHA256
```

Le premier APK signé avec la vraie clé ne s'installe pas par-dessus un APK de debug : désinstaller Notoca
une fois, puis installer. Ensuite, les mises à jour passent toutes seules.

## Tester sur l'émulateur du Mac

L'émulateur Apple Silicon fait tourner la version `arm64-v8a` de l'APK. Il faut le GPU du Mac (`-gpu host`) :
avec le rendu logiciel (`-gpu swiftshader_indirect`), le jeu s'arrête au lancement : miniquad ne trouve aucune
configuration EGL qui lui convient (`assertion failed: cfg_count > 0` dans `egl.rs`). Cause probable, non vérifiée :
la configuration par défaut (`sample_count: 1`) demande un tampon multi-échantillonné que ce rendu n'offre pas.

```sh
SDK=~/Library/Android/sdk
$SDK/emulator/emulator -list-avds
$SDK/emulator/emulator -avd Pixel_8 -gpu host -read-only -no-snapshot &   # -read-only : l'AVD n'est pas modifié
$SDK/platform-tools/adb wait-for-device
$SDK/platform-tools/adb install -r notoca.apk
$SDK/platform-tools/adb shell am start -n fr.guiwald.notoca/.MainActivity
$SDK/platform-tools/adb logcat -d | grep -iE 'notoca|FATAL|libc' | tail -50   # un plantage s'affiche ici
$SDK/platform-tools/adb exec-out screencap -p > capture.png
```

## Construire en local (facultatif, non testé sur ce Mac)

Il faut le NDK (environ 1 Go, via Android Studio → *SDK Manager* → *SDK Tools* → *NDK (Side by side)* 28.2) et
la plateforme Android 36 (*SDK Platforms* → Android 16). Puis :

```sh
cargo install --locked --git https://github.com/not-fl3/cargo-quad-apk \
  --rev d411c8fe1c08339e46d7dc6b40ac04ea5e3a01b6 cargo-quad-apk
rustup target add aarch64-linux-android armv7-linux-androideabi
export ANDROID_HOME=~/Library/Android/sdk NDK_HOME=~/Library/Android/sdk/ndk/28.2.13676358
cargo quad-apk build --release   # → target/android-artifacts/release/apk/notoca.apk (clé de debug locale)
```

## Dépannage

- **« Application non installée » / « conflit avec un paquet existant »** : la version installée est signée avec
  une autre clé (typiquement un APK de debug). Désinstaller Notoca, puis réinstaller.
- **Le jeu s'ouvre puis se ferme** : brancher le téléphone (ou l'émulateur) et lire
  `adb logcat -d | grep -iE 'notoca|FATAL|panic'`.
- **Le run échoue à « Compiler l'APK »** après une mise à jour de dépendance : vérifier la version minimale de
  Rust demandée (`rust-version`) et monter `RUST_TOOLCHAIN` dans le workflow si besoin.
- **Le dernier segment de `package_name`** (`notoca`) doit rester égal au nom du binaire Cargo et à celui du paquet
  Cargo : cargo-quad-apk en tire le nom de la bibliothèque native chargée au lancement, et n'applique
  `[package.metadata.android]` qu'au binaire qui porte le nom du paquet. La bibliothèque Rust, elle, s'appelle toujours
  `regions`.
- **La partie n'est plus gardée d'un lancement à l'autre** : le dossier de la sauvegarde est écrit en dur dans
  `src/save.rs` (`DOSSIER_ANDROID`) et doit suivre `package_name`. Un échec d'écriture ne dit rien ; un test compare les
  deux.
