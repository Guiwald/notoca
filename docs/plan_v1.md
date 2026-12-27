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

## Avancement de la v1 (session du 29/11/2026)

### Essai au générateur (`examples/trial.rs`, 40 s par profil sur 10 fils)

| Profil | Bonnes grilles par minute | Score p10 / p50 / p90 |
|---|---|---|
| Dimanche impair : Piquants longs 9×9, Paire au plus, score ≤ 70 | 45 000 | 55 / 108 / 143 |
| Dimanche pair : Deux par ligne 8×8, Paire au plus, score ≤ 60 | 90 000 | 57 / 81 / 101 |
| E4 : Piquants longs 9×9 à 11×11, de la Paire au Triplet | 19 700 | 73 / 124 / 167 |
| Deux par ligne 10×10 (toutes techniques) | 3 500 | 184 / 426 / 738 |
| Lucifer : Deux par ligne 10×10, au moins 1 Impasse | 8 700 | 183 / 423 / 736 |
| Lucifer : une pièce 11×11, au moins 2 Impasses | 54 | 21 / 46 / 85 (sans durcir) |
| Lucifer : Piquants longs 11×11, au moins 2 Impasses | 31 000 | 113 / 253 / 516 |
| Samedi : 10×10, Triplet au plus, score 100 à 150 | 600 | 45 / 76 / 103 (avant durcissement) |
| Chrono palier 11 : 11×11, Triplet au plus, score ≤ 130 | 785 | 20 / 43 / 74 |
| Épreuve : 9×9, Triplet exigé, score 100 à 120 | 550 | 38 / 69 / 95 |
| Porte : 11×11, Impasse exigée | 74 | 21 / 46 / 84 |

Aucun profil ne manque de grilles : aucun plafond n'a été relâché.

### Décisions techniques

- **Piquants longs** : `Puzzle.knight` (absent des anciens fichiers : faux) et `Geom::with_rules`. Le masque
  `Geom.nbr` contient les voisines **et** les cases de cavalier ; `Geom.touch` et `Geom.jump` les gardent
  séparées pour le dessin. Le solveur exact bloque depuis les deux lignes précédentes ; `gen::place_row` ajoute
  les sauts de cavalier. Un test retrouve les comptes du verdict (2 / 20 / 158 / 1 960 en cavalier).
- **Expert** (`campaign::expert_spec`) : un tableau par chapitre, sur le modèle du §8.1. Première grille ≤ 72
  (60 % des 121 de la dernière Difficile). `CAMPAIGN_VERSION` d'Expert : 2.
- **Ouverture d'Expert** : les 30 premières grilles de Difficile toutes finies, ou l'Épreuve (marque
  `epreuve` dans `owned`). Lucifer : les 20 premières d'Expert, ou la Porte (marque `porte`).
- **Épreuve** : `assets/epreuve.json` (5 grilles, 60 depuis la v1.5.0). Chaque essai est compté dès qu'il commence
  (`trial_tries`) ; une grille interrompue reprend au même essai.
- **Défi du jour** : `EPOCH` = lundi 30/11/2026 (jour 20 787). Graine de la grille n° i : `0xDA11_0000 + 7919 i`.
  Liste de 1 470 grilles épinglée (`daily::tests::embedded_list_is_frozen`, empreinte `0x25217346a0980369`).
- **Sauvegarde** : `#[nserde(default)]` sur `SaveData`, `Resume` et `DayResult` ; une sauvegarde illisible est
  copiée sous `regions_save_v1_illisible` avant toute écriture ; un test relit une sauvegarde de la v0.1.1.
- **Expert par lots** (`genlevels::make_pooled`) : chercher grille par grille une fenêtre étroite (une Impasse
  exactement, score précis) prenait plus d'une heure par grille. Un lot de candidates par forme de grille,
  durcies vers une cible au hasard, puis chaque case prend la sienne : 40 s. Les grilles 11×11 à une seule
  Impasse plafonnent vers 160 de score : le chapitre E3 a été recalé dessus (verdict §10 : on relâche le score).
- **Lucifer** (`examples/genlucifer.rs`) : un lot de 240 candidates par type (A : 11×11 ; B : Deux par ligne
  10×10 ; C : Piquants longs 11×11), durcies vers une cible, filtrées au 80e centile du nombre de pas. Les Douze
  alternent A, B, C ; XIII à XXX exigent de 2 à 5 Impasses. Les grilles B ont toutes au moins 4 Impasses.
  Scores : A de 157 à 252, B de 261 à 330, C de 216 à 337. **Non éprouvées par la joueuse experte.**
- **La Porte** : `assets/porte.json`, 5 grilles 11×11, 1 ou 2 Impasses, score de 150 à 260. Depuis la v1.5.0,
  60 grilles : les 55 nouvelles suivent les 5 premières, qui n'ont pas bougé (`genlucifer porte`, `genlevels epreuve`).
- **Chrono** (`src/chrono.rs`, `examples/genchrono.rs`) : réserves de 14 manches par palier (8 au palier 12),
  graine par grille, score de 40 % du plafond au plafond. Après la réserve, les mêmes manches reviennent avec
  une symétrie des grilles.
- **Progression** (`src/progress.rs`) : tout se recalcule depuis les compteurs (Sentier, patine, récompenses,
  insignes, Carnet) ; les déblocages sont des identifiants texte (`uni:flotte`, `fx:kintsugi`…).

### Versions publiées pendant la v1

- **v0.2.0** (29/11/2026) : Expert et ses deux variantes, Épreuve d'entrée, leçon muette, bouton « maison »
  en jeu (demande du propriétaire), sauvegarde blindée. Vérifiée : APK (signature, versionName 0.2.0), mise à jour
  par-dessus la v0.1.1 sur l'émulateur (progression gardée), web (Épreuve, leçon, variante cavalier).
- **v0.3.0** (29/11/2026) : Lucifer (mise en scène de l'étoile du matin, Livre des aurores, la Porte), défi du
  jour (Rideau, archive, message partagé, série, Collier), Brouillon, Chrono (Échelle, pénalités, Fantôme), et le
  dessin des quatre univers (fermés sauf Le Pré jusqu'aux cosmétiques). Vérifiée sur l'émulateur, horloge
  avancée au 01/12 (`cmd time_detector set_time_state_for_tests`) : rideau, erreur et indice, feuille de partage
  Android avec le message exact (émojis compris), pause et rideau au retour d'arrière-plan, la Porte, Lucifer
  (nuit, flammes, aube dorée, défaite), Brouillon, Chrono palier 1. Relue par un sous-agent ; ses huit bogues
  sont corrigés (une grille en cours par jour du défi, chrono du défi qui ne recule plus, 🪄 selon l'usage réel,
  le Chrono qui ne compte plus le temps d'une grille finie, aube dorée figée à la victoire et tentative comptée
  au premier geste, outils inactifs dans le tutoriel, fuseau horaire lu une fois par minute avec des cadres de
  références JNI, « Continuer » sur l'accueil du défi).
- **v0.4.0** (29/11/2026) : la collection (`collection.rs` : patine, Carnet, insignes, Sentier, Vitrine,
  cérémonie des déblocages), les effets équipables (`effects.rs` : cadres, effets de victoire, étincelles,
  comète), la réserve libre de chaque difficulté (`assets/reserve.json`, 5 × 60 grilles, épinglée), les réglages
  de la v1 (Mode vitesse, Animations réduites lues dans le système au premier lancement, rejeu accéléré, gaucher,
  repères « Deux par ligne ») et le code de secours (`backup.rs` : `NOTOCA1-…`, `NOTOCA2-…` depuis la 1.6.1, compressé, somme de contrôle).
  Relue deux fois par des sous-agents ; corrigé après la première relecture : une cérémonie n'est marquée vue
  qu'une fois fermée, et la carte de fin attend qu'elle soit passée ; le son du déblocage part une fois ;
  l'insigne « 50 sans faute » compte les grilles gagnées sans erreur ni indice (`flawless`) ; les récompenses
  d'un univers encore fermé attendent sous cadenas ; le Carnet ne compte qu'une fois chaque grille ; la fin
  d'une manche du Chrono présente ses déblocages ; les Animations réduites coupent aussi les effets équipés.
  Corrigé après la deuxième relecture : le collage sur Android lit le presse-papiers en UTF-16 (un émoji y
  faisait planter le jeu) ; « Rejouer » dans la réserve rejoue la même grille, et chaque difficulté de la
  réserve garde sa propre grille en cours ; les étoiles de la carte de fin sonnent quand elles apparaissent
  (rejeu accéléré, Mode vitesse) ; un glissé ou un geste sous l'en-tête ne bascule plus un réglage ; un code
  fabriqué (`{"x":}`) ne fait plus tomber le jeu ; l'alphabet du code n'a plus `_` ni `.` (mise en forme de
  WhatsApp et de Telegram) ; quitter une manche du Chrono garde la patine et le Carnet ; gaucher : Annuler
  reste à gauche de Refaire. Ajouté : les volumes séparés des effets et de la mélodie (§9.6, trois crans).
  Vérifié sur l'émulateur : défilement des réglages, envoi du code (feuille de partage), copie, collage,
  confirmation et restauration, volumes, langue du système lue en UTF-16. Sur le web : la cérémonie (toucher ignoré pendant l'attente, `seen` écrit à la
  fermeture, patine, Carnet, `flawless`).
- **v1.0.0** (en préparation, 29/11/2026) : après un premier test avec une débutante (retours du propriétaire) :
  - **Tutoriel refait** (`tuto.rs`) : neuf écrans, une règle par écran, avec une phrase (six langues) et la zone
    concernée allumée (liseré qui bat) ; le joueur fait le geste, l'écran suivant vient seul. Toucher (croix,
    puis hérisson), un par ligne, un par colonne, jamais collés, un par couleur (que rien ne disait avant), la
    dernière case d'une couleur, une couleur qui tient dans une ligne, une grille seul, une grille qui demande
    l'écran 7. Il se joue toujours dans le Pré (ses phrases parlent de hérissons).
  - **Croix automatiques à part** (« mode triche ») : une grille gagnée avec elles est finie (la campagne
    avance) mais sans étoiles ; ses temps vont dans un tableau 🪄 (`auto_best`), la carte de fin le dit, la
    liste des niveaux montre une baguette. Chemins ouverts aux deux : finir les grilles, ouvrir Expert et
    Lucifer par la campagne, la patine, les insignes « grilles gagnées », la série et le Collier du défi, la
    réserve libre. Chemins à la main seulement : les étoiles (Sentier et ses déblocages), les médailles d'or (y
    compris celles du défi), les tampons du Carnet, les insignes de maîtrise ; croix automatiques coupées au
    Chrono, à l'Épreuve, à la Porte et en Lucifer.
  - Corrigé après la relecture finale : un joueur de la v0.1.1 garde l'accès à Lucifer ; « Recommencer »
    n'efface plus la grille en cours d'une autre ; au défi, le rideau cache aussi les marques de l'indice et un
    recommencement les efface ; le pas de temps n'est jamais négatif (heure reculée) ; un code fabriqué avec un
    crochet ouvert ne gèle plus le jeu ; deux textes qui débordaient (irlandais sur la carte de fin, compteur
    d'erreurs des grilles « Deux par ligne ») ; le service worker ne met plus en cache une page d'erreur.
  - Relue par deux relecteurs indépendants (un agent Claude et Gemini, par `agy-perso`), qui ont trouvé les
    mêmes défauts (tutoriel bloqué si l'on pose toutes les pièces avant de barrer, phrase sur la carte de fin,
    indice automatique sous la phrase, baguette allumée avant que les croix automatiques aient servi, record
    comparé au mauvais tableau, JSON trafiqué) ; tous corrigés. Un balayage qui barre aussi la case d'un
    hérisson ne valide plus un écran du tutoriel : cette case s'allume.
- **À faire plus tard** : le chemin de sauvegarde Android est écrit en dur (`/data/data/…`), sans doute faux
  pour un second utilisateur ou un profil professionnel ; sur iPhone (web sans écran d'accueil), Safari efface
  le stockage après 7 jours sans visite (`navigator.storage.persist()`, rappeler le code de secours).
- **Pas vérifié** : le partage sur le web (feuille de partage et repli presse-papiers, surtout sur iPhone), les
  sons des nouveaux timbres (Atelier, Flotte, Jardin), WhatsApp en vrai, le code de secours sur le web
  (`window.prompt`) et sur iPhone, le collage d'un texte avec émoji sur Android (le chemin UTF-16 est vérifié
  avec un code normal et la langue du système), les effets sur les univers sombres et les grandes grilles.

### Écrans ajoutés (un module par écran, `main.rs` et `play.rs` ne font que les brancher)

- `daily_screen.rs` : l'accueil du défi (le jour, l'archive, le partage, la série, le Collier du mois).
- `lucifer.rs` : chiffres romains, sceau, flammes, étoile du matin, Livre des aurores.
- `chrono_screen.rs` : l'Échelle et une manche (horloge, pénalités, transitions, Fantôme).
- `platform.rs` : l'heure, le fuseau horaire (JS `regions_tz_offset_min`, JNI `TimeZone`) et le partage
  (JS `regions_share` avec repli presse-papiers, JNI `Intent.ACTION_SEND` en UTF-16).
- Chaque mode a sa grille en cours dans la sauvegarde (`current`, `trial_current`, `gate_current`,
  `daily_current`) : l'un n'efface jamais l'autre.

### Tester un APK sans le publier

Pousser sur `main` publie aussi le web : pour essayer une version avant sa sortie, construire l'APK en local
(arm64 seulement, clé de debug, à désinstaller avant de remettre une Release) :
`cargo install --locked --git https://github.com/not-fl3/cargo-quad-apk --rev d411c8fe… cargo-quad-apk`,
puis un miroir du SDK où `platforms/android-36` pointe vers la plateforme installée, `ANDROID_HOME` et
`NDK_HOME` vers ce miroir, et `cargo quad-apk build --release --nosign` sur une copie de travail.

## Liste « zéro fuite » (verdict §9.10), à repasser avant chaque version

- Aucune barre de progression par région, aucune couleur qui change selon les régions trouvées (les éclairs
  de pose suivent la pièce posée, jamais la solution).
- Le message partagé ne contient ni couleur de région ni position (tests `share_matches_the_verdict` et
  `share_details`) : seulement le numéro, la taille, la variante, le temps, la médaille, les compteurs, une
  case par pièce dans l'ordre de pose, la série.
- Le Brouillon n'est jamais vérifié : ses pions ne passent jamais par `Board` (ni erreur, ni croix
  automatique, ni indice).
- Les croix automatiques ne partent que d'une pièce juste posée, jamais d'un pion fantôme.
- Aucune animation n'« attend » une case : rien ne s'allume sur une case de la solution avant qu'on l'ait
  trouvée (les cases de cavalier s'allument autour d'une pièce posée, l'indice ne montre que sa déduction).
- Le Rideau du défi : la grille n'est jamais visible chrono arrêté (pause, arrière-plan) ; au Chrono, la pause
  cache la grille.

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
  - pour tester une langue : `adb shell cmd locale set-app-locales fr.guiwald.notoca --locales fr-FR`, après
    `pm clear`.
- **Nouveaux textes** : chaque ligne de `src/i18n.rs` porte les six langues. Un test vérifie les `{}`.

## Où reprendre (1/12/2026, 2 h 30)

- **v1.1.0** (publication en cours) :
  - **Calendrier vivant, lot 1** : `calendrier.rs` et `fetes.rs`, par Gemini. Nadal, Inocentada, les douze
    raisins (sur les coups de minuit, pas sur les cuartos), fève et Befana, numéros brodés, moments rares ;
    le réglage.
  - **Almanach** : les fêtes, et les 13 cartes postales, chacune ouverte à sa date.
  - **Dates à fêter** et leur code cadeau ; le logo qui ne se touche pas, et NOTACO.
  - **Correctif** : « Deux par ligne » 8×8 retiré (deux placements seulement). Les 105 dimanches du défi et
    Expert 11 et 14 passent en 9×9 ; Expert v3 garde les autres étoiles.
  - **Relue** par Claude et par Gemini ; leurs bogues sont corrigés.
  - **À installer par toute la famille avant le dimanche 6/12** (défi #7, le premier « Deux par ligne »).
- **v1.1.1 publiée et vérifiée** (30/11/2026, tag `v1.1.1` posé sur la v1.1.0 plus un seul correctif) : sur
  Android, les touches de volume règlent le son en jeu (miniquad gardait toutes les touches ; `quad.toml` et
  `android/main_activity_inject.java`). Vérifié sur l'émulateur : volume inchangé avec la v1.1.0, il suit les
  touches avec la v1.1.1 (versionCode 22).
- **v1.2.0 publiée et vérifiée** (30/11/2026, tag `v1.2.0`, versionCode 24) : installée par-dessus la
  v1.1.1 sur l'émulateur, la sauvegarde est gardée ; le web sert la 1.2.0 et sauvegarde les champs nouveaux.
  Contenu :
  - **Retours de la v1.1** : chaque déblocage est nommé à sa cérémonie ; l'Atelier est présenté ; le Brouillon
    éclaire aussi lignes et colonnes ; le défi du jour se refait (« Refaire », le record à part) ; un
    calendrier des défis ; une illustration par jour (et des jours spéciaux).
  - **Calendrier vivant, lots 2 et 3** (`1e164b1`) : de Brigid (1/2) à l'anniversaire du jeu (30/11), pleine
    lune, nuits, hibernation (dès le 1/11 : visible dès la v1.2). Accueil (ciel, décors autour du logo, œufs
    et hérisson qu'on touche, mascletà sonore), victoire (cœur, poisson, toucher du bois, π, cremà qui brûle
    la falla de l'accueil), Almanach en pages (25 fêtes, puis les cartes postales). Vérifié sur l'émulateur à
    une vingtaine de dates de 2027 et 2028.
  - **Modes secrets, lot 1** (`c5028e4`) : `secrets.rs` (la Gamme, Sans croix), comptés en silence (mode
    ombre, `SaveData.ombre`) tant que les questions du verdict §7 attendent ; la grille du logo jouable (le
    seul secret ouvert) ; la clé dorée de la Vitrine et son tiroir.
  - **Relue** par Claude et par Gemini (code) et par Claude (traductions) ; leurs bogues sont corrigés
    (`1f08af8`, `af50ef4`). Non vérifié : les sons nouveaux à l'oreille, un vrai téléphone ; les deux textes
    irlandais corrigés sont à faire valider par un locuteur.
- **v1.3.0 publiée et vérifiée** (1/12/2026, tag `v1.3.0` sur `df476ac`, versionCode 31,
  https://github.com/Guiwald/notoca/releases/tag/v1.3.0) : signée avec la clé habituelle ; installée sur
  l'émulateur par-dessus une sauvegarde de la v1.2.0 (gardée, l'Atelier reste ouvert) ; le web sert la 1.3.0.
  Contenu :
  - **Cérémonies** : un ordre fixe ; trois déblocages ou plus à la fois, une étagère (`88b1b3d`).
  - **Sons de pose** sur le Sentier (30, 105, 235 étoiles) ; la **musique** de chaque univers gagnée à 10 grilles ;
    un seul réglage « Ambiance », éteint par défaut.
  - **Les ambiances** des quatre univers et la nuit du Pré (Gemini, aimées à l'écoute, `7c670eb`).
  - **La musique qui monte** (`docs/idees/musique_evolutive/verdict.md`, `f962be0`) : silence, bourdon au premier
    geste, ambiance à la première pièce, pouls au tiers (sans le « tic » de bruit), tout à plein aux deux tiers,
    accord à la victoire. Jamais au tutoriel, au Chrono ni en Lucifer.
  - **Retours du propriétaire** (`docs/retours_joueurs.md`) : une grille entamée s'ouvre sur la pause
    (Reprendre ou Recommencer) ; le record dans la liste des niveaux ; la Vitrine dit que tout se gagne en jouant,
    et comment ; l'Atelier se gagne à 10 étoiles (qui l'avait le garde).
  - **Le mode avec vies** (`docs/idees/vies.md`, branche `vies` fusionnée en `a31def1`) : réglage « Vies », 3 cœurs,
    ampoules.
  - **Appli d'essai** « Notoca test » (`fr.guiwald.essai.regions`, construite avec `NOTOCA_ESSAI`) envoyée au
    propriétaire pour écouter la montée en jouant.
  - **Montée gardée** par le propriétaire après l'écoute (1/12, question 1 du verdict).
  - **Retours du propriétaire, suite** : un appui long sur une croix l'efface (0,5 s ; 0,9 s sur les grandes
    grilles, après la loupe ; jamais au tutoriel) ; la grille plus lisible (traits entre les cases, croix).
  - **Relue** par Gemini et par Claude (code) et par Claude (traductions) ; leurs bogues sont corrigés
    (`6a28e50`, `03c96e9`) : l'accord de victoire par univers, une seule banque d'ambiance en mémoire, le fondu
    en pause et à la fin, pas de musique à l'Épreuve ni à la Porte, « Essayer » qui n'éteint plus l'ambiance,
    le Sentier à 16 bornes, l'indice payé une seule fois, les glissés enregistrés, le défi du jour avec la même
    musique pour tous.
  - **Vérifié** sur l'émulateur (sauvegarde neuve et appli d'essai avec les musiques) et sur le web local. Non
    vérifié : la musique à l'oreille dans sa version finale (le séquenceur part au premier geste, les fondus,
    l'accord dans l'Atelier, la Flotte et le Jardin), la loupe d'une grande grille, le son de pose chargé à la
    demande, un vrai téléphone ; les textes irlandais.
  - **Encore ouvert** : le pouls de 3,3 s (la banque dépasse les 30 s d'environ 0,5 Mo) ; l'ambiance ne suit
    pas les volumes Effets et Mélodie (elle a le sien) ; deux étagères si plus de 10 cadeaux attendent.
  - **Reste** : les questions 2 à 5 du verdict (rien ne bloque la publication) ; la version du soir et son thème sombre
    (plus tard) ; relectures (code et textes nouveaux), émulateur et web, publier.
- **Le double toucher** (branche locale `double-toucher`, 6/12/2026 ; demande du propriétaire, voir
  `docs/retours_joueurs.md`) : un toucher met une croix ou l'enlève ; deux touchers rapides (le second appui
  moins de 0,5 s après le lever du premier, appui de moins de 0,5 s, sans loupe) tentent la pièce, et ne font
  qu'un geste à annuler. `DOUBLE_TAP` dans `play.rs` se règle sur appareil. L'appui long et le glissé effacent
  toujours. Tutoriel (main fantôme et `TutoFirst`), `HintBadCross` et deux messages nouveaux (`TapTwice`,
  `TapOnce`) dans les six langues. Vérifié : tests, web local (gestes un par un, sauvegarde relue). Non
  vérifié : une grande grille (loupe, petites cases), un vrai téléphone. Part dans la v1.4.0, avec le
  correctif du plantage.
- **v1.4.0** (décision du propriétaire, 6/12/2026 : « Tout en v1.4 ») : il n'y aura pas de v1.3.1. Le correctif
  du plantage au démarrage (branche `plantage-demarrage`) et le double toucher (branche `double-toucher`)
  partent ensemble dans la v1.4.0. Le bouton Retours (branche `retours`) reste à part tant que sa page n'est
  pas en ligne. Rien n'est publié avant que le propriétaire le demande.
  - **APK d'essai** (6/12) : trois variantes de `DOUBLE_TAP` (0,3, 0,5 et 0,7 s), construites depuis
    `double-toucher` avec `plantage-demarrage` fusionné. Paquets à part (`fr.guiwald.dt3.regions`, `dt5`,
    `dt7` ; « Notoca 0,3 s »…) : elles s'installent à côté de Notoca, chacune avec sa propre sauvegarde. Elles
    sont signées avec la clé de debug et ne sont construites que pour arm64. Vérifié sur l'émulateur : le
    toucher, le double toucher, le refus et ses messages ; avec un même écart de 0,6 s, la variante 0,3 s
    donne deux touchers simples et la 0,7 s pose la pièce. Attend que le propriétaire choisisse son délai.
  - **Délai choisi** par le propriétaire après avoir réessayé les trois applis (9/12) : « 0.5 est bien ».
    `DOUBLE_TAP` valait déjà 0,5 s : rien à régler.
- **v1.4.0 publiée et vérifiée** (11/12/2026, tag `v1.4.0` sur `5d8f0f1`, versionCode 35,
  https://github.com/Guiwald/notoca/releases/tag/v1.4.0 ; feu vert du propriétaire : « Publie »). `Cargo.toml`
  passe en 1.4.0. Contenu :
  - **La musique de base** (`b517990`, `66f0801`) : la harpe en habillage épique, retenue à l'écoute le 8/12,
    accordée sur l'univers. Dans une grille, la musique de l'univers si elle est gagnée, sinon celle-ci ;
    jamais au tutoriel, au Chrono, en Lucifer, à l'Épreuve ni à la Porte. « Ambiance » toujours visible,
    allumée au 2e cran pour une sauvegarde neuve ; une ancienne sauvegarde sans aucune musique l'allume une
    fois (champ `amb_base`, migration testée).
  - **L'aperçu d'une musique gagnée** (`d63806d`) : le ▶ sur la croche de la cérémonie fait entendre la
    montée de l'univers à plein pendant 12 s ; allumer une musique dans la Vitrine lance son aperçu. Rien
    n'est sauvegardé.
  - **Les banques fabriquées un son par image** (`9d18351`) : la musique de base et les musiques gagnées ne se
    synthétisent plus d'un bloc (pire image en wasm : harpe épique 148 → 18 ms ; Flotte 47 ms, Atelier 30 ms,
    les autres sous 16 ms). La musique démarre environ 13 images plus tard. Deux tests comparent les banques,
    au bit près, à l'ancienne synthèse.
  - **Le double toucher** (branche `double-toucher`, fusionnée en `e03e2cc`) : voir plus haut ; délai 0,5 s.
  - **Le correctif du plantage au démarrage** (branche `plantage-demarrage`, fusionnée en `a515eff`) :
    - quad-snd 0.2.8 copié dans `vendor/` et corrigé (`vendor/quad-snd/NOTOCA.md`) : sans sortie audio, le jeu
      démarre sans son au lieu d'un SIGSEGV ;
    - l'activité Android recréée dans le même processus (mode sombre, langue…) relance l'appli dans un
      processus neuf, au lieu d'une double libération dans macroquad.
  - La branche `retours` (le bouton Retours) reste à part tant que sa page n'est pas en ligne.
  - **Relue** : le double toucher et le correctif du plantage (`vendor/quad-snd` compris), par Claude et par
    Gemini (par `agy-perso`, sur le code seul). Corrigé (`460b42b`) : « Sans croix » tient quand on touche deux
    fois, vite, la croix qui attend (le premier toucher l'enlevait et perdait le secret) ; un toucher sans effet
    n'attend plus de second toucher (sur une grande grille, un toucher vite sur la case voisine était perdu).
    Écarté ou laissé pour plus tard, avec la raison :
    - la relance en processus neuf pourrait être bloquée sur certains Android (lancement d'activité en
      arrière-plan) ou prise pour une boucle de plantage : pas vu sur l'émulateur Android 17 (bascules répétées,
      jeu en arrière-plan) ; Android 8 à 16 non vérifiés. La vraie parade (déclarer `uiMode`, `locale`… dans
      `configChanges`) demande que cargo-quad-apk le permette ;
    - la partie en cours au moment de la relance : la sauvegarde s'écrit par fichier temporaire puis
      `rename`, elle ne peut pas être tronquée ; le dernier geste non sauvegardé peut se perdre (avant : un
      plantage) ;
    - le délai du double toucher compte en temps de jeu (`self.t`, 0,1 s au plus par image) : après un gel
      d'image entre 0,5 et 1,5 s, deux touchers peuvent faire un double toucher. Rare ; à revoir avec l'horloge
      réelle, sans casser la main du tutoriel ;
    - sur une grande grille, un second toucher qui déborde sur la voisine puis revient sur la case peut devenir
      un glissé ; la pause ne lâche pas un appui en cours (comme avant le double toucher) ;
    - quad-snd : si la lecture ne démarre pas alors que le lecteur s'est ouvert, les messages du mixeur
      s'accumulent ; un interblocage possible à la destruction du lecteur ; quelques sons d'attente rejoués à la
      reprise. Non vus ; le correctif reste celui de Bouchon !, déjà éprouvé.
  - **Vérifié** sur main fusionné : `cargo test --release` (101 + 49), le build wasm, `cargo check` arm64 et
    armv7 ; clippy `--all-targets` donne la même liste qu'avant les fusions (99 avertissements, 0 erreur,
    comparés sans les numéros de ligne). Essai de `c141faa` sur l'émulateur (10/12, Android 17, APK release
    arm64) : les 7 étapes passent (démarrage avec la musique de base, tutoriel, double toucher dans un niveau,
    grille 10×10 avec loupe et débord, mode sombre et langue du système changés pendant une partie : le jeu
    se relance sans plantage, sauvegarde intacte ; une musique gagnée allumée dans la Vitrine). L'à-coup à l'entrée de la
    première grille après un démarrage à froid existait déjà en v1.3.0 (167 à 185 ms contre 167 à 184 ms, même
    émulateur, sauvegarde neuve). Non vérifié : la musique à l'oreille sur Android, un vrai téléphone, un APK
    armv7.
  - **Publiée** le 11/12 : main poussé à `5d8f0f1`, runs Web et Android au vert, site redéployé ; tag annoté
    `v1.4.0`, run Android du tag au vert (APK et Release). Release marquée Latest : `notoca-v1.4.0.apk`
    (2 624 525 octets, `fr.guiwald.regions`, versionCode 35, versionName 1.4.0, arm64-v8a et armeabi-v7a,
    alignement LOAD arm64 0x10000), signée avec la clé de release, même certificat que la v1.3.0 : elle
    s'installe par-dessus. Non vérifié : la musique à l'oreille, un vrai téléphone.
- **v1.4.1 publiée et vérifiée** (12/12/2026, tag `v1.4.1` sur `13a38f1`, versionCode 37,
  https://github.com/Guiwald/notoca/releases/tag/v1.4.1 ; feu vert du propriétaire : « ok vasy »). `Cargo.toml`
  passe en 1.4.1. Contenu : main tel qu'il était après la v1.4.0, plus la correction de l'à-coup (`e00a177`),
  rien d'autre.
  - **L'à-coup à l'entrée de la première grille est corrigé** (11/12/2026 ; feu vert du propriétaire pour la
    prendre dans la prochaine version : « Oui, prends-la »).
    - **La cause.** macroquad garde les glyphes de la police dans un atlas, et le renvoie **en entier** au GPU
      (`texture_update`) chaque fois qu'un texte est dessiné après l'arrivée de glyphes neufs. Sur l'écran
      1080×2400 de l'émulateur, l'atlas fait 4096×4096 (64 Mo) : il double trois fois dès la première image de
      l'accueil, à cause des grands titres. La première grille affiche des textes à des tailles jamais vues
      (titre, chrono, erreurs, boutons) et déclenchait **9 envois complets dans la même image**. Ensuite, chaque
      nouveau chiffre du chrono en déclenchait un de plus, une fois par seconde. Aux entrées suivantes, tout est
      déjà dans l'atlas : c'est pourquoi l'à-coup ne venait qu'une fois, avec ou sans ambiance, déjà en v1.3.0.
    - **La correction** (`prechauffer_grille` dans `main.rs`, mode `gfx::prechauffe`). À la 2e image de
      l'accueil, la grille que « Jouer » ouvrira est dessinée une fois en préchauffage, puis l'écran est vidé.
      Les textes sont seulement *mesurés* (`measure_text`), et les chiffres aussi, à chaque taille : leurs
      glyphes entrent dans l'atlas sans rien envoyer. L'atlas part alors en un seul envoi, sur l'accueil, juste
      après l'écran de démarrage.
    - **La mesure.** Elle a été faite sur l'émulateur, avec une branche locale de mesure (jamais publiée) : le jeu
      y était instrumenté, avec des compteurs d'envois ajoutés dans une copie de macroquad. Sur 4 démarrages à
      froid par variante, en alternance : l'image d'entrée dans la grille passe de **224–449 ms (9 envois
      complets) à 8–18 ms (0 envoi)**. La rastérisation des glyphes ne pesait que 0,2 ms, `Play::new` et le son
      moins de 0,1 ms. Le préchauffage coûte un envoi sur la 2e image de l'accueil, environ 20 ms. Le Mac était
      très chargé : les temps sont bruités, mais les nombres d'envois sont exacts.
    - **Vérifié** sur `e00a177` : `cargo test --release` (101 + 49), le build wasm, `cargo check` arm64 et
      armv7 ; clippy `--all-targets` donne la même liste qu'avant (99 avertissements, 0 erreur). Sur
      l'émulateur (11/12), le code exact de `e00a177` avec seulement des compteurs ajoutés : 0 envoi à l'entrée
      de la grille et sous le chrono, contre 9 puis 1 par chiffre neuf avant. L'effacement ne se voit pas : une
      variante d'essai qui préchauffe à chaque image de l'accueil montre un accueil normal, et un enregistrement
      d'écran d'un démarrage à froid n'a aucune image d'accueil plus sombre.
    - **Non vérifié** :
      - un vrai téléphone ;
      - le gain sur le web. Le web a été essayé en local sur `e00a177` (12/12) : avec une sauvegarde neuve, le
        tutoriel démarre ; après un rechargement sur l'accueil, l'accueil est normal ; « Jouer » ouvre Facile 1
        avec tous ses textes et le chrono qui tourne ; dans la console, seulement l'erreur `register_plugin`
        déjà connue ;
      - la première carte de victoire et les autres écrans vus pour la première fois (liste des niveaux,
        réglages, défi) : même mécanisme, non mesurés et non couverts ;
      - le tutoriel du tout premier lancement, dont la grille vient avant l'accueil : non couvert.

      Une piste plus large, non essayée : corriger macroquad pour qu'il n'envoie que la zone modifiée de l'atlas.
  - **Publiée** le 12/12 : main poussé à `13a38f1`, runs Web et Android au vert, site redéployé (cache du
    service worker en 1.4.1). L'APK du push (1.4.1-dev.36, clé de release) essayé sur l'émulateur : le
    tutoriel s'ouvre ; après un démarrage à froid, l'accueil, et « Jouer » ouvre Facile 1 avec tous ses
    textes ; aucun plantage. Tag annoté `v1.4.1`, run Android du tag au vert (APK et Release). Release marquée
    Latest : `notoca-v1.4.1.apk` (2 628 621 octets, `fr.guiwald.regions`, versionCode 37, versionName 1.4.1,
    arm64-v8a et armeabi-v7a), signée avec la clé de release, même certificat que la v1.3.0 et la v1.4.0 :
    elle s'installe par-dessus. Non vérifié : un vrai téléphone, le gain sur le web.
- **v1.4.2 publiée et vérifiée** (20/12/2026, tag `v1.4.2` sur `aa13a4a`, versionCode 39,
  https://github.com/Guiwald/notoca/releases/tag/v1.4.2 ; feu vert du propriétaire : « Publie »). `Cargo.toml`
  passe en 1.4.2. Contenu : main tel qu'il était après la v1.4.1, plus les trois changements ci-dessous, rien
  d'autre.
  - **Les vies sont allumées pour une sauvegarde neuve** (`e2bda00`, demande du propriétaire du 12/12 : « Il faut
    mettre le système de vies par défault. »). Trois ampoules d'emblée ; à la première grille avec des cœurs, la
    phrase « Une erreur coûte un cœur. Tu en as trois. » passe une fois. Une sauvegarde existante garde son
    réglage. Règles dans `docs/idees/vies.md`.
  - **L'à-coup du tout premier lancement est corrigé** (`29f57d2`). Le préchauffage des glyphes de la v1.4.1
    n'avait pas lieu quand le jeu s'ouvre sur le tutoriel : c'est le chemin de tout nouveau joueur. Il attend
    maintenant la deuxième image de l'accueil, une fois par lancement. Mesuré sur l'émulateur, sauvegarde
    neuve : à l'entrée de la première grille après le tutoriel, 8 envois de l'atlas avant la correction, 0
    après ; le démarrage sur l'accueil ne change pas.
  - **Les vibrations** (`cc4f8f4`, `6b17131`) : poser une pièce ; une pièce refusée (deux coups quand elle coûte
    un cœur) ; une partie perdue ou le temps écoulé au contre-la-montre ; une grille résolue, puis un coup par
    étoile ; un déblocage ; le secret de l'accueil. Sur Android (permission VIBRATE, accordée à
    l'installation) et dans un navigateur qui sait vibrer (pas sur iPhone).
    - **Elles se coupent dans les réglages** : « Vibrations », actif par défaut, sauvegardé, indépendant du son.
      Une sauvegarde d'avant ce réglage garde les vibrations.
    - **Essayées sur émulateur seulement**, pas encore sur un vrai téléphone.
  - **Publiée** le 20/12 : main poussé à `aa13a4a`, runs Web et Android au vert, site redéployé (cache du
    service worker en 1.4.2). L'APK du push (1.4.2-dev.38, clé de release) installée sur l'émulateur par-dessus
    la v1.4.1 publiée : la sauvegarde est gardée (grilles et étoiles), les vies restent éteintes pour cette
    sauvegarde, « Vibrations » est actif ; poser une pièce vibre (10 ms), rallumer le réglage aussi (30 ms), et
    réglage éteint, une pièce refusée ne vibre pas ; aucun plantage. Tag annoté `v1.4.2`, run Android du tag
    au vert (APK et Release). Release marquée Latest, avec ses notes : `notoca-v1.4.2.apk` (2 636 813 octets,
    `fr.guiwald.regions`, versionCode 39, versionName 1.4.2, arm64-v8a et armeabi-v7a, permission VIBRATE),
    signée avec la clé de release, même certificat que la v1.4.1 : elle s'installe par-dessus et garde la
    sauvegarde. Non vérifié : un vrai téléphone ; sur Android, la vibration d'une pièce refusée réglage
    allumé et celle d'une grille résolue (vue seulement dans le navigateur).
- **v1.5.0 publiée et vérifiée** (26/12/2026, tag `v1.5.0` sur `c60fbea`, versionCode 42,
  https://github.com/Guiwald/notoca/releases/tag/v1.5.0 ; feu vert du propriétaire : « tu peux publier la 1.5 »).
  Préparée le 25/12 sur la branche `version-1.5` ; sa demande : les boîtes et « Donner mon avis », « Oui, les deux ».
  - **Trois boîtes par niveau**, de Facile à Expert : la même grille en version normale, corsée, puis ardue, au lieu des
    étoiles. La dorée se gagne sans erreur ni indice, et dans le temps affiché. Lucifer garde ses flammes. Un niveau fini
    dans n'importe quelle version ouvre la suite, comme en v1.4.2 (`SaveData::niveau_ouvert`, seule règle).
  - **Une sauvegarde de la v1.4.2** : chaque niveau fini y vaut une boîte menthe, une seule fois ; ses temps, son univers, ses
    réglages et sa grille en cours ne bougent pas. Ce qui était ouvert le reste. Le compteur du Sentier ne baisse
    pas : la différence entre les étoiles et les boîtes reste un acquis (`SaveData::sentier_acquis`), compté une seule fois.
  - **Vingt tableaux**, un par dizaine de niveaux, dans un cadre doré. Chacun est derrière un rideau de musée jusqu'à
    son premier niveau, et c'est le joueur qui le lève (`SaveData::rideau`, `src/rideau.rs`).
  - **« Donner mon avis »** dans la pause et les réglages (module `src/retours/`, lignes marquées `module-retours`).
  - **Le son** : la croix est une goutte douce, la musique s'entend dès l'ouverture, et il reste deux réglages, « Musique » et
    « Effets sonores », aussi sur la pause.
  - **La Porte et l'Épreuve** : 60 grilles chacune, au lieu de 5.
  - **La mémoire** : le jeu en prend moins que la v1.4.2 (86 Mo au lieu de 144 à l'accueil, sur l'émulateur). macroquad
    doublait sans raison l'image qui contient les lettres ; après la leçon d'un nouveau joueur, la 1.5.0 montait à 1,1 Go, et
    le titre de l'accueil devenait noir. Le défaut était déjà dans la v1.4.2, moins fort (343 Mo). Corrigé par une copie de
    macroquad 0.4.16 avec sa propre correction, pas encore publiée (`vendor/macroquad/NOTOCA.md`).
  - L'option de compilation `boites-essai` ne fait plus que l'APK d'essai (`scripts/apk_boites_essai.sh`) : son paquet, son
    dossier de sauvegarde, son icône, et tous les niveaux ouverts. L'option `croix-essai` n'existe plus.
  - **Publiée** le 26/12 : main poussé à `c60fbea`, runs Web et Android au vert, site redéployé (cache du service worker
    en 1.5.0, le jeu se recharge hors ligne). L'APK du push (1.5.0-dev.41, clé de release) installée sur l'émulateur
    par-dessus la v1.4.2 publiée, avec une sauvegarde jouée dans la v1.4.2 : chaque niveau fini vaut une boîte menthe, le
    Sentier reste à 40 puis passe à 41 à la boîte suivante, la grille en cours reprend et se finit, les niveaux s'ouvrent
    peu à peu, le rideau se lève, « Donner mon avis » part de la pause et des réglages avec la bonne version et le bon
    commit ; aucun plantage. Tag annoté `v1.5.0`, run Android du tag au vert (APK et Release). Release marquée Latest,
    avec ses notes : `notoca-v1.5.0.apk` (7 531 533 octets, `fr.guiwald.regions`, versionCode 42, versionName 1.5.0,
    arm64-v8a et armeabi-v7a, permission VIBRATE), signée avec la clé de release, même certificat que la v1.4.2 : elle
    s'installe par-dessus et garde la sauvegarde. Ses `libregions.so` et son `classes.dex` sont identiques, octet pour
    octet, à ceux de l'APK essayée. La page d'avis a servi sur un vrai téléphone le 25/12, depuis l'APK d'essai
    n° 8 (même code, autre paquet ; Pixel 8, Android 17, Chrome) : un avis vocal et un avis écrit du propriétaire,
    envoyés par le lien des réglages, sont arrivés avec la bonne version et le bon commit. Non vérifié : l'APK publiée
    elle-même sur un vrai téléphone, envoi d'un avis compris ; le lien d'avis de la pause sur un vrai téléphone ; la
    version 32 bits ; un premier lancement sur un vrai téléphone.
- **v1.6.0 publiée et vérifiée** (26/12/2026, tag `v1.6.0` sur `3595cea`, versionCode 44,
  https://github.com/Guiwald/notoca/releases/tag/v1.6.0 ; feu vert du propriétaire : « Oui, publie »).
  - **Le bouton « Univers » de l'accueil devient « Récompenses »** (`T::Rewards`), dans les six langues. Demandé le
    06/12, prêt depuis le 07/12 et oublié dans la v1.5.0 ; nom tranché par le propriétaire le 26/12 : « Oui,
    « Récompenses » me va ». Il ouvre toujours la Vitrine, qui garde son titre et son onglet « Univers ».
  - **La description de la difficulté tient sur une ligne** à l'accueil. Trop longue (Difficile en français et en espagnol,
    Facile en espagnol), elle passait sur deux lignes et recouvrait le compteur de grilles ; le défaut était dans la
    v1.5.0. Le texte a un peu plus de largeur, et rapetisse au-delà. Un test la mesure dans les six langues. Accord du
    propriétaire le 26/12 : « Oui, corrige ».
  - **L'identifiant Android devient `fr.guiwald.notoca`** (`9f66a9f`, demandé par le propriétaire le 26/12). Pour
    Android, c'est une autre appli : elle s'installe à côté de l'ancienne, vide, et la partie passe par le code de secours
    (marche à suivre dans [android.md](android.md)). Même clé de signature. Le paquet Cargo, le binaire et le wasm
    s'appellent aussi `notoca` ; la bibliothèque Rust et les clés de sauvegarde gardent `regions`.
    - **Vérifié avant la publication** : 208 tests, avec et sans `boites-essai`. Sur l'émulateur (Android 15), avec un
      APK local en clé de debug : installation à côté de la 1.4.2 et de la 1.5.0 publiées, partie gardée après une fermeture forcée, code de
      la 1.5.0 collé dans la 1.6.0 (sauvegardes identiques à l'octet près, sur une partie avancée et sur un jeu presque
      fini), code de la 1.4.2 (même résultat que la mise à jour de la 1.4.2 vers la 1.5.0), partie gardée une fois
      l'ancienne désinstallée. Sur le web, la 1.6.0 mise à la place des fichiers du site publié : partie identique, jeu
      relancé hors ligne.
  - **Publiée** le 26/12 : main poussé à `3595cea`, site en 1.6.0. L'APK du push (1.6.0-dev.43, clé de release) essayée sur
    un émulateur Android 15 qui n'avait jamais eu l'APK de debug, à côté de la v1.5.0 publiée : code envoyé, copié, collé,
    « Remplacer » ; les 65 champs de la sauvegarde sont identiques, et gardés après une fermeture forcée puis après la désinstallation de l'ancienne. Tag annoté
    `v1.6.0`, run Android du tag au vert. Release marquée Latest, avec ses notes : `notoca-v1.6.0.apk` (7 531 531 octets,
    `fr.guiwald.notoca`, versionCode 44, sha256 `0c716e7a…`), même certificat que les versions d'avant, même code que l'APK
    essayée ; elle s'installe par-dessus la dev.43.
  - **Non vérifié** : un vrai téléphone, et la copie du code depuis une messagerie.
- **v1.6.1, prête, pas publiée** (27/12/2026, branche `corrections-1.6`) : ne plus pouvoir perdre sa partie avec un code.
  Demandée par le propriétaire le 27/12 ; elle attend son feu vert.
  - **« Remplacer » montre les deux totaux** de grilles finies (`solved_total`, présent depuis la v0.1.0). Si le code en
    contient moins, un avertissement, et « Annuler » passe devant. Partie en cours vide : aucune question.
  - **La partie remplacée est gardée** : la dernière, et la plus avancée de celles d'avant. Le même petit code collé
    plusieurs fois ne la chasse pas. « Reprendre la partie d'avant », dans les Réglages, est un échange (`save::echange`) :
    la partie en cours prend la place de la copie. Coupé au milieu, il se termine au lancement suivant.
  - **Un code refusé** s'affiche dans une carte (`src/secours.rs`), avec « Ta partie n'a pas changé ». Pareil pour un
    presse-papiers vide et pour le code d'une partie vide. « Envoyer mon code » ne donne plus de code pour une partie vide.
  - **Les codes commencent par `NOTOCA2-`** : les versions jusqu'à la 1.6.0, qui remplaçaient sans rien garder, les
    refusent. Les codes `NOTOCA1-` sont toujours lus. Un code de la 1.6.1 ne va donc plus vers une version d'avant.
  - **« J'ai déjà une partie »**, sur le premier écran du tutoriel, seulement quand aucune partie n'existe.
  - **Aussi** : un code collé avec du texte autour est lu ; une sauvegarde abîmée ne fait plus tomber le jeu ; un geste
    interrompu par Android s'arrête là, et ses croix sont enregistrées.
  - **Vérifié** : 220 tests en `--release`. Dans le navigateur, écrans court et long, six langues. Sur l'émulateur
    (Android 15), avec un APK d'essai en clé de debug : partie passée depuis les v1.5.0 et v1.2.0 publiées ; codes de la
    1.6.1 refusés par ces deux versions, leur partie intacte ; remplacer, reprendre, fermer de force ; mise à jour
    par-dessus une 1.6.0 en clé de debug.
  - **Non vérifié** : l'APK en clé de release par-dessus la v1.6.0 publiée, un vrai téléphone, la version 32 bits.
- **Plus tard** : allumer la Gamme et Sans croix (et le Papier) selon les réponses du verdict des secrets.
- **Rogue-like** : prototype de 9 grilles (et une version courte).
