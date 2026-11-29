# Notoca : de la v0.1 à la v1

Ce document sert à reprendre le travail sans relire l'historique. La référence de game design est
`docs/idees/verdict.md` (le verdict du juge). `docs/idees/brief.md` rappelle les décisions prises avec le
propriétaire : elles ne se rediscutent pas.

## Où on en est (v0.1.1, 29/11/2026)

- **Publié** : web sur https://guiwald.github.io/notoca/ ; APK signé dans les Releases (`v0.1.0`, `v0.1.1`).
  La CI (`.github/workflows/`) construit le web à chaque push sur `main`, l'APK à chaque push et l'attache à
  la Release sur un tag `v*`. Clé de signature : secrets du dépôt (copie locale hors dépôt, ne jamais la
  régénérer : les mises à jour ne s'installeraient plus par-dessus).
- **Contenu** :
  - Facile, Moyen, Difficile : 150 grilles en chapitres de 10 (leçon, pratique, respiration, pic, carte
    postale), d'après le verdict §8.1 ;
  - Expert (50) et Lucifer (30) : générés mais d'avant le verdict (une pièce, sans variante), en attente de
    la v1 ;
  - le Pré aux hérissons complet (verdict §3.1) ;
  - tutoriel muet en 7 écrans ;
  - indice en trois temps, erreur expliquée (fil rouge), loupe sur 10×10 et 11×11, Annuler et Refaire ;
  - médailles de temps, reprise d'une grille interrompue, motifs à trois niveaux, six langues.
- **Univers provisoires** : Atelier et Flotte existent dans `src/univers.rs`, mais avec des couleurs d'avant
  le verdict. Ils sont affichés « Bientôt » et verrouillés.
- **Moteur** : le générateur sait faire la variante à deux pièces (`gen::grow_regions_k2`). Le défi du jour a
  sa mécanique de date (`src/daily.rs`), mais pas encore d'écran ni de liste (`assets/daily.json` vide).
  Le partage existe côté JS (`regions_share`) et côté Android (JNI, `android::share`), sans être appelé ni
  testé.

## Vérifié, et pas vérifié

- **Vérifié** :
  - dans le navigateur, et sur l'émulateur Android (Medium_Phone_API_37.0) : démarrage, langue du téléphone
    (français par la langue d'appli), partie, refus expliqué, indice, reprise après fermeture ;
  - la mise à jour v0.1.0 → v0.1.1 garde la progression.
- **Pas vérifié** :
  - les sons (émulateur lancé avec `-no-audio`, panneau du navigateur muet) ;
  - les écrans 4 à 7 du tutoriel, testés seulement par construction (`tuto::tests`) ;
  - le mode hors ligne (service worker) ;
  - les textes italiens, castillans, valenciens et irlandais : ils n'ont pas été relus par quelqu'un qui
    parle ces langues. Le traducteur signale des tournures à relire en valencien et en irlandais.
- **Limite connue** : le bouton (ou geste) retour d'Android ferme le jeu, car miniquad ne le laisse pas
  intercepter. La grille en cours est reprise à la réouverture.

## La v1 (verdict §10)

Dans l'ordre conseillé :

1. **Essai au générateur.** Vérifier qu'il produit assez de grilles aux profils demandés (verdict §10 : Piquants
   longs, Lucifer 11×11 avec 2 Impasses, Deux par ligne 10×10). Ajouter la contrainte « anti-cavalier » aux deux
   solveurs et au générateur.
2. **Expert** : 50 grilles en 5 chapitres avec Deux par ligne et Piquants longs ; l'Épreuve d'entrée
   (verdict §4.2) ; les textes d'indice propres à la variante à deux pièces.
3. **Lucifer** : 30 grilles curées et numérotées, la mise en scène (verdict §7.3), la Porte.
4. **Défi du jour** : liste fixée d'avance et qui ne fait que s'allonger, avec un test qui épingle son
   empreinte. La semaine en pente, le Rideau, le message partagé au format exact du verdict §5.2, la série,
   le Collier.
5. **Chrono** : l'Échelle de 12 paliers, ses récompenses, le Fantôme (verdict §6).
6. **Univers** : Atelier, Flotte et Jardin aux couleurs du verdict (§3.2 à 3.4), avec le test de contraste et de
   daltonisme demandé en §3.0.
7. **Cosmétiques et progression** : le Sentier, la patine, la Vitrine, le Carnet, les insignes, et la
   présentation de chaque déblocage (verdict §4).
8. **Finitions** : le code de secours, le Mode vitesse, le rejeu accéléré, la liste « zéro fuite » (§9).

## Règles de travail

- **Un seul rédacteur** pour `src/main.rs`, `src/play.rs`, `src/i18n.rs` et `src/save.rs`. On peut déléguer à
  des sous-agents le travail de bibliothèque (`src/gen.rs`, les solveurs, les listes de grilles) et le dessin
  des univers (`src/univers.rs`).
- **Les campagnes publiées sont épinglées** (`campaign::tests::published_campaigns_are_pinned`). Régénérer
  une campagne demande d'augmenter sa version dans `CAMPAIGN_VERSION` (la progression de cette campagne
  repart alors de zéro) et de mettre à jour l'empreinte.
- **Une version** :
  1. monter `version` dans `Cargo.toml` ;
  2. lancer `cargo test --release` ;
  3. commiter, poser le tag `vX.Y.Z` et le pousser ;
  4. vérifier l'APK de la Release : `aapt2 dump badging` et `apksigner verify --print-certs` (empreinte
     `88:59:5A:5C:…:E3:01`).
- **Émulateur** :
  - ne pas utiliser `emulator-5554`, qui sert à un autre projet. En démarrer un à soi :
    `emulator -avd Medium_Phone_API_37.0 -no-window -no-audio -no-snapshot -read-only -port 5580 -gpu host`,
    et l'arrêter à la fin (`adb -s emulator-5580 emu kill`) ;
  - pour tester une langue : `adb shell cmd locale set-app-locales fr.guiwald.regions --locales fr-FR`, après
    `pm clear`.
- **Nouveaux textes** : chaque ligne de `src/i18n.rs` porte les six langues. Un test vérifie les `{}`.
