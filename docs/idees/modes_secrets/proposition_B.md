# Des modes secrets dans Notoca : jouer d'une certaine façon

> Recherche en game design et architecture moteur pour **Notoca** (Rust + macroquad). Prolonge les décisions de la v1 (`docs/idees/verdict.md`) et complète, sans le recouvrir, le *Calendrier vivant* (`docs/idees/oeufs_de_paques.md`).

Le *Calendrier vivant* répond au **quand** : des décors datés ou rares, toujours hors règles. Cette étude répond au **comment** : des façons de jouer cachées, déclenchées par un geste, une discipline auto-imposée ou un rythme, qui ouvrent un modificateur, une variante de règles, un défi ou un habillage.

Une boussole guide chaque choix : **Notoca se joue en famille** (trois adultes passionnés, dont une joueuse très rapide, et un créateur débutant), hors ligne, en six langues, sans compte, sans serveur et sans pression. Les secrets doivent être taillés pour une table familiale — jamais pour un forum de décryptage collectif.

---

## 1. Précédents : ce qui enchante, ce qui frustre

### 1.1 Codes d'entrée et raccourcis patrimoniaux

- **Code Konami (*Gradius*, 1986 ; *Contra*, 1988).** Outil de test oublié par Kazuhisa Hashimoto dans *Gradius* ([Wikipedia](https://en.wikipedia.org/wiki/Konami_Code)), devenu le modèle du secret transmis oralement sans apparaître dans un menu.
- **Seconde quête de *The Legend of Zelda* (1986).** Double accès exemplaire : finir le jeu **ou** nommer sa partie `ZELDA` ([Wikipedia](https://en.wikipedia.org/wiki/The_Legend_of_Zelda_%28video_game%29), [Zelda Wiki](https://zeldawiki.wiki/wiki/Second_Quest)). Un secret partagé en famille peut ouvrir directement une variante corsée sans imposer des heures de prérequis.
- ***Tetris* (Game Boy, 1989), mode « Cœur ».** Maintenir `Bas + Start` à l'écran titre affiche un cœur (`♥`) près du niveau et ajoute dix crans de vitesse ([Hard Drop Wiki](https://harddrop.com/wiki/Tetris_%28Game_Boy%29)). Zéro encombrement pour le débutant, défi immédiat pour les vétérans.
- ***Minesweeper* (`xyzzy`).** Hommage à *Colossal Cave Adventure*, la saisie `xyzzy` allumait un pixel révélant les mines ([Wikipedia — Minesweeper](https://en.wikipedia.org/wiki/Minesweeper_%28video_game%29), [Wikipedia — XYZZY](https://en.wikipedia.org/wiki/XYZZY_%28computing%29)). C'est l'**anti-modèle** : un secret qui fuit la solution détruit la logique.

### 1.2 Secrets déclenchés par *la façon de jouer*

- ***Celeste* (2018) : Fraise dorée ailée et Mode Variante.** Contrairement aux fraises dorées classiques (sans mort, fin de jeu), la **Fraise dorée ailée** de *Forsaken City* s'obtient dès une sauvegarde neuve en finissant le chapitre **sans jamais faire de dash** ([Wikipedia](https://en.wikipedia.org/wiki/Celeste_%28video_game%29), [Celeste Wiki — Strawberries](https://celeste.ink/wiki/Strawberries)). Le jeu observe une contrainte volontaire et la récompense sans avantage de jeu. En parallèle, le **Mode Variante** offre des modificateurs ludiques (miroir, vitesse, physique) débloqués tardivement ou par code au Prologue ([Celeste Wiki — Variant Mode](https://celeste.ink/wiki/Variant_Mode)).
- ***Tetris: The Grand Master* (Arika, 1998+) : le *M-Roll* invisible.** Tenir des critères de grade et de vitesse jusqu'au niveau 999 fait basculer le générique en mode **invisible** où les pièces posées disparaissent ([Wikipedia](https://en.wikipedia.org/wiki/Tetris:_The_Grand_Master), [Hard Drop Wiki](https://harddrop.com/wiki/Tetris_The_Grand_Master)) : la maîtrise transforme l'épreuve elle-même.
- ***Wordle* : mode difficile et astérisque `*`.** Imposer la réutilisation des indices verts et jaunes ajoute un seul `*` au score partagé (`4/6*`) ([Wikipedia](https://en.wikipedia.org/wiki/Wordle)) — assez pour piquer la curiosité sociale sans rien divulguer.

### 1.3 Secrets systémiques et jeux « à connaissance »

- ***Baba Is You* (2019).** Les mondes cachés (*???*, *Meta*) appliquent les règles du jeu à la carte des niveaux ([Wikipedia](https://en.wikipedia.org/wiki/Baba_Is_You)). Écho direct dans Notoca : le logo `NOTOCA` dont les lettres refusent de se toucher (`src/main.rs`) et les mini-grilles 4×4 obéissent déjà à la règle.
- ***The Witness* (2016).** En plus des énigmes environnementales et de *The Challenge* (épreuve aléatoire chronométrée validant la maîtrise pure), sa fin secrète est faisable **dès le premier portail** en alignant le soleil sur le cadre ([Wikipedia](https://en.wikipedia.org/wiki/The_Witness_%282016_video_game%29)).
- ***Tunic* (2022).** Dans sa conférence GDC 2023 (*« This Was Here the Whole Time »*, [GDC Vault](https://gdcvault.com/play/1029384/-TUNIC-This-Was-Here)), Andrew Shouldice montre comment la « Sainte Croix » (séquences directionnelles lues dans le décor et le manuel) et le *Golden Path* créent l'émerveillement : seul le regard change ([Wikipedia](https://en.wikipedia.org/wiki/Tunic_%28video_game%29)).
- ***Outer Wilds* (2019).** Tout est ouvert dès la première boucle ; seule la connaissance déverrouille les chemins ([Wikipedia](https://en.wikipedia.org/wiki/Outer_Wilds)).
- ***Animal Well* (2024).** Billy Basso a pensé le jeu en trois couches — jeu principal, complétion, énigmes cryptiques collectives — prolongées par une « quatrième couche » communautaire ([Thinky Games](https://thinkygames.com/news/interview-how-animal-well-is-using-secrets-and-mysteries-to-be-a-different-kind-of-metroidvania), [Wikipedia](https://en.wikipedia.org/wiki/Animal_Well)). Pour quatre joueurs en famille, il faut rester aux **couches 1 et 2**.
- ***Fez* (2012).** Si le New Game+ (lunettes 3D et vue subjective) recontextualise brillamment le jeu, le **Monolithe Noir** — résolu par force brute et extraction du code sans piste logique nette — montre combien l'arbitraire frustre ([Wikipedia](https://en.wikipedia.org/wiki/Fez_%28video_game%29), [Kill Screen](https://killscreen.com/previously/articles/immortal-mystery-fezs-black-monolith/), [Kotaku](https://kotaku.com/a-look-back-at-fezs-unsolvable-black-monolith-puzzle-1794367980)).

### 1.4 Picross et Sudoku à modes cachés

- ***Mario's Super Picross* (SNES, 1995).** Le mode **Wario** coupe la vérification immédiate des erreurs et la remplace par un outil d'hypothèse (`? Start / ? End`), cousin du **Brouillon** de Notoca ; tout finir ouvre les séries cachées *Ultra* puis *EX* ([Wikipedia](https://en.wikipedia.org/wiki/Mario%27s_Super_Picross), [Picross Wiki](https://picross.miraheze.org/wiki/Mario_no_Super_Picross)).
- ***Picross S* (Switch).** Distingue chaque grille finie sans assistance par un badge « No Assist » ([Picross Wiki](https://picross.miraheze.org/wiki/Picross_S)), miroir exact du partage à la main / 🪄.
- ***Cracking the Cryptic — Fog of War* (Sudoku).** Le brouillard qui se lève au fil des poses séduit ([Steam](https://store.steampowered.com/app/3165770/Cracking_the_Cryptic__Fog_of_War_1/)), mais exige des grilles conçues *exprès* pour rester déductibles : plaqué sur des grilles Notoca ordinaires, il casserait la logique.

### 1.5 Synthèse : plaisir vs frustration

| Enchante | Frustre |
|---|---|
| *« C'était là depuis le début »* (*Tunic*, *The Witness*, *Baba Is You*) | Arbitraire ou force brute (*Fez* — Monolithe Noir) |
| Reconnaissance d'une discipline volontaire (*Celeste*, *TGM*) | Compteur `2/12` ou cadenas vides anxiogènes |
| Bouche-à-oreille familial en une phrase (*Zelda*, *Wordle* `*`) | Déclenchement fortuit incompréhensible |
| Nouveau regard sur des grilles connues (*Wario's Picross*) | Fuite de solution (*Minesweeper* `xyzzy`) ou devinette |
| Zéro date limite, zéro avantage de score | Clavier-seul sur mobile ; mélange 🪄 et scores à la main |

---

## 2. Détecter « une certaine façon de jouer »

### 2.1 Audit réel du moteur (vérifié dans le code)

La lecture directe de `src/daily.rs`, `src/game.rs`, `src/play.rs`, `src/save.rs` et `src/main.rs` révèle plusieurs **écarts concrets** avec ce qu'on pourrait croire déjà enregistré :

1. **`PlaceLog` (`src/daily.rs:223-266`) ne stocke ni les instants ni les croix.** Il ne garde que `entries: Vec<(u8, u8)>` (`(case, marque)` de chaque pièce juste en ordre final) plus `errors_seen` et `hints_seen`.
2. **`Play::placed_at` (`src/play.rs:168`) lit `self.t`, pas `self.elapsed`.** Or `self.t` avance pendant la pause, le Rideau et la leçon muette, et disparaît à la reprise (`Resume` ne le sauvegarde pas : il repart à `-1.0`). Toute mesure de rythme ou d'attente doit lire `self.elapsed`.
3. **`Play::history` (`src/play.rs:241`) n'existe qu'en mémoire**, sans horodatage ni persistance.
4. **Le piège du double-toucher (`src/game.rs:171-186`).** Dans `Board::tap(i)`, toucher une case vide met **toujours** une croix (`Tap::Crossed`), et la toucher à nouveau pose la pièce (`Tap::Placed`/`Tap::Won`). Un détecteur naïf `croix_posées == 0` serait **impossible à déclencher** ! Une vraie partie « sans aucune croix » doit vérifier : (a) zéro glissé `paint`, (b) chaque `Tap::Crossed` sur `i` immédiatement suivi de `Tap::Placed`/`Won` sur `i` (aucune croix ailleurs, même effacée ensuite), et (c) `board.crosses == 0` et `!auto_used` à la fin.
5. **Brouillon et Annuler ne persistent pas** dans `Resume` (`draft`/`ghosts` en `play.rs:208`, `undo` en `game.rs:57`).
6. **Entrées :** pas d'accéléromètre (miniquad n'en expose pas) ni de clavier garanti sur Android — tout geste secret majeur doit être **tactile**.

**Ajout minimal nécessaire :** une structure `PlayTrace` (~50 octets dans `Resume` avec `#[nserde(default)]`) sur `elapsed` en dixièmes de seconde (`ds`) : `places: Vec<(u8, u32)>`, `pending_cross: Option<u8>` (pour isoler le double-toucher), `cross_non_star: u16`, `erased_crosses: u16`, `undos: u16`, `draft_max: u8`, `draft_matched_sol: bool`, `first_action_ds: u32`, `paused: bool`.

### 2.2 Signatures, corpus réel et faux positifs

Mesures effectuées sur les **1 470 grilles de `assets/daily.json`** et les **230 grilles des cinq campagnes** (`assets/levels_*.json`) :

| Signature | Faisabilité mesurée | Risque fortuit | Garde-fous |
|---|---|---|---|
| **Ordre des lignes** (`0 → N-1`, k=1) | 100 % (k=1) | 1/N! : **0,83 %** en 5×5, 0,14 % en 6×6, **0,02 %** en 7×7 | N ≥ 7, 0 erreur, 0 indice, `!auto_used` |
| **Ordre des colonnes** (`0 → N-1`, k=1) | 100 % (k=1) | ≤ 0,02 % dès N ≥ 7 ; suit la mélodie finale | N ≥ 7, 0 erreur |
| **Sans aucune croix** (`cross_non_star == 0`) | 100 % | Fréquent en 5×5–6×6, très rare en N ≥ 8 | N ≥ 8, 0 erreur, 0 indice, 0 Brouillon, `!auto_used` |
| **« Coins d'abord »** | **Piège :** au plus 2 coins opposés (k=1) ; **38,2 %** ≥ 1 coin, **2,6 %** (38/1 470) ont 2 coins (**0 %** Moyen/Difficile/Lucifer) | Inapplicable sur la plupart des grilles | **Écarter** ; préférer **Bordure d'abord** |
| **Bordure d'abord** (bord avant intérieur) | ≥ 3 bord et ≥ 3 dedans : **100 %** Moyen/Difficile/Lucifer, **89,5 %** Défi | 4 bord / 4 dedans : 1,4 % sur 1 grille, **0,02 %** sur 2 de suite | N ≥ 8 (≥ 3 bord, ≥ 3 dedans), **2 grilles d'affilée**, 0 erreur |
| **Toutes les croix d'abord** (N²−kN croix avant 1re pièce) | 100 % | Quasi **0 %** | N ≥ 6, 0 erreur, `!auto_used` |
| **Observation puis rafale** (≥ 20 s puis 0 croix en < 1,5·N s) | 100 % | Quasi **0 %** | Sur `elapsed`, N ≥ 7, `!paused`, 0 croix, 0 erreur |
| **Rythme régulier** (écart-type < 15 %, 0,8–4 s) | 100 % | Très faible (fin de grille naturellement plus rapide) | N ≥ 7, `!paused`, 0 erreur |
| **Temps exact / palindrome** (`1:11`, `secs == N²`) | 100 % | **1–2 %** sur 50 grilles (hasard élevé) | **Clin d'œil cosmétique** uniquement |
| **Brouillon complet** (`draft_matched_sol`) | 100 % | Quasi **0 %** | N ≥ 7, 0 erreur |
| **Zéro retour arrière** (`undos == 0`, `erased_crosses == 0`) | 100 % | Faible dès N ≥ 8 avec ≥ N croix | N ≥ 8, `cross_non_star >= N`, 0 erreur, 0 indice |
| **Symétrie centrale des poses** | **11,2 %** des défis symétriques à 180° (0 % Moyen/Difficile/Lucifer) | Dépend trop du tirage | Préférer un geste sur le logo |
| **Gestes hors grille** (logo `NOTOCA`, diorama) | Permanent | **0 %** si geste net | Toujours tactile (Android + web) |

### 2.3 Tester les détecteurs

Isoler toute la logique dans un module pur `regions::secrets` (sans macroquad, testé par `cargo test`) avec trois volets :
1. **Cas limites unitaires :** double-toucher de `Board::tap`, contournement par effacement de croix, pause neutre, aller-retour `Resume` JSON, exclusion de `auto_used`.
2. **Test statistique anti-faux-positifs :** simuler l'ordre de `human::grade` et 1 000 permutations aléatoires sur les 230 grilles de campagne et un échantillon de `daily.json` ; vérifier un taux fortuit < 0,5 % par mode.
3. **Contrôle « zéro fuite » :** vérifier qu'en modes *Sans filet* et *Sculpteur*, aucun retour ne trahit une case avant la solution exacte.

---

## 3. Catalogue : 20 idées concrètes

> Coûts (un développeur, Rust + macroquad, vectoriel + audio synthétisé) : **S** = 1–2 soirées (< 250 lignes, logique inchangée) ; **M** = 3–6 soirées (nouvelle boucle ou retouche moteur) ; **L** = 1–2 semaines (`Geom`/`exact.rs`, génération et curage).

### Famille A — Variantes de règles et modificateurs de plateau

1. **Monde rond (Tore)** — **L** · *À la main (hors Sentier).*
   - *Déclencheur :* Glisser une croix continue tout autour du périmètre extérieur d'une grille (4N−4 cases), ou pousser le `N` de `NOTOCA` hors du bord gauche jusqu'à son retour par la droite.
   - *Ouvre & effet :* Mode **Monde rond** (15 grilles dédiées 7×7–9×9 + option Réserve libre) où haut↔bas et gauche↔droite se touchent. Seul `Geom::nbr` change + fantômes discrets en marge ; 4 lignes ajoutées à `exact.rs` pour boucler ligne N−1 ↔ 0 ; `human.rs` inchangé. Comptage exact vérifié : **10** placements (5×5), **36** (6×6), **322** (7×7), **2 832** (8×8), **27 954** (9×9).
   - *Risque :* Lisibilité faible au-delà de 9×9 (`verdict.md` §7.1) → limiter à 7×7–9×9.

2. **Sans filet (Mode Wario)** — **S** · *À la main.*
   - *Déclencheur :* Sur N ≥ 7, poser en Brouillon tous les fantômes de la solution (`ghosts == solution`), puis valider sans erreur.
   - *Ouvre & effet :* Modificateur **Sans filet** (hommage à *Mario's Super Picross*) : aucune vérification à la pose, une pièce fausse reste posée (retirable d'un toucher), victoire seulement quand `g.is_solution(stars)` est vrai. Zéro fuite, solveur inchangé.
   - *Risque :* Erreur ancienne silencieuse → retrait simple et bouton Recommencer visibles.

3. **Mains nues (Pose directe)** — **S** · *À la main.*
   - *Déclencheur :* Finir une grille N ≥ 8 avec `cross_non_star == 0`, 0 erreur, 0 indice, 0 Brouillon, `!auto_used` (façon Fraise dorée ailée de *Celeste*).
   - *Ouvre & effet :* Modificateur **Mains nues** : un toucher pose directement la pièce ; croix et Brouillon désactivés. Branche simple dans `Board::tap`, très fluide pour la joueuse rapide.
   - *Risque :* Erreur de doigt sur grandes grilles → garder la loupe sur 10×10–11×11.

4. **Cascade (De haut en bas)** — **S** · *À la main.*
   - *Déclencheur :* Finir N ≥ 7 (k=1, 0 erreur, `!auto_used`) dans l'ordre strict des lignes `0 → N-1`.
   - *Ouvre & effet :* Modificateur **Cascade** (façon *Wordle Hard Mode*) : croix libres partout, mais pose de pièce autorisée seulement sur la plus haute ligne incomplète (filet lumineux). Ailleurs : rebond doux `Tap::LockedRow` (jamais une erreur).
   - *Risque :* Confusion avec une erreur → retour neutre distinct du fil rouge.

5. **Encre fantôme (Croix éphémères)** — **S** · *À la main.*
   - *Déclencheur :* Médaille d'or sur N ≥ 7, 0 erreur, 0 indice, `!auto_used`.
   - *Ouvre & effet :* Modificateur **Encre fantôme** (clin d'œil au *M-Roll* de *TGM*) : les croix s'effacent visuellement après 3 s (état logique conservé). Pur rendu dans `play.rs` ; entraîne la mémoire de travail.
   - *Risque :* Si un cran 2 rend les pièces translucides, garder une silhouette pâle pour ne pas punir à l'excès.

6. **Girouette (Grille tournante)** — **M** · *À la main.*
   - *Déclencheur :* Toucher les 4 pièces de la mini-grille 4×4 de l'accueil dans le sens horaire (deux tours), ou poser les pièces d'une grille en spirale.
   - *Ouvre & effet :* Modificateur **Girouette** : après chaque pièce juste, le plateau pivote de 90° horaire via `daily::symmetry(&p, 1)` (déjà en `src/daily.rs`). Grille isomorphe, pur défi spatial.
   - *Risque :* Inconfort cinétique → rotation sèche sans animation si `reduce_motion` est actif.

7. **Encre indélébile (Stylo bille)** — **S** · *À la main.*
   - *Déclencheur :* Finir N ≥ 8 avec `cross_non_star >= N`, `undos == 0`, `erased_crosses == 0`, 0 erreur, 0 indice, `!auto_used`.
   - *Ouvre & effet :* Modificateur **Encre indélébile** : Annuler, Refaire et effacement de croix bloqués dans `play.rs`. Sans risque de blocage vérifié (`src/game.rs:176`) : toucher une croix sur une case de solution y pose toujours la pièce.
   - *Risque :* Faible ; griser Annuler/Refaire.

8. **Piquants en croix (Anti-Alfil)** — **M** · *À la main (hors Sentier).*
   - *Déclencheur :* Finir 3 grilles « Piquants longs » sans erreur ni indice.
   - *Ouvre & effet :* Lot secret de 10 grilles interdisant en plus les 4 diagonales à distance 2 (`(±2, ±2)`). Comptage exact vérifié : **10** (5×5), **32** (6×6), **164** (7×7), **1 290** (8×8), **10 404** (9×9). Seul `Geom::nbr` change (`src/puzzle.rs:55`), solveurs inchangés.
   - *Risque :* Éparpillement en micro-variantes → à réserver loin après le Monde rond.

### Famille B — Modes de défi et variantes de rythme

9. **Le Sculpteur (Soustraction pure)** — **S** · *À la main.*
   - *Déclencheur :* Sur N ≥ 6 (`!auto_used`), barrer toutes les N²−kN fausses cases avant la première pièce, puis poser sans erreur.
   - *Ouvre & effet :* Mode **Sculpteur** : on ne pose que des croix ; dès que `g.all & !board.crosses == board.solution`, toutes les pièces surgissent en un accord. Aucune vérification intermédiaire (zéro fuite).
   - *Risque :* Ne jamais désigner la croix fautive s'il reste kN cases non valides.

10. **Coup d'œil (Lecture puis rafale)** — **S** · *À la main.*
    - *Déclencheur :* Sur N ≥ 7 (`!paused`), 20 s sans geste (`elapsed`), puis toutes les pièces posées sans croix ni erreur en < 1,5·N s.
    - *Ouvre & effet :* Mode **Coup d'œil** : phase d'observation libre, puis dès le 1er toucher, compte à rebours serré (1,8·N s) en pose directe. Formalise la résolution mentale pure.
    - *Risque :* Faux positif d'absence neutralisé par le critère « 0 croix + rafale ».

11. **Métronome (Tempo régulier)** — **M** · *À la main.*
    - *Déclencheur :* Poser les N pièces (N ≥ 7, `!paused`, 0 erreur) avec écart-type relatif < 15 % sur cadence 0,8–4 s.
    - *Ouvre & effet :* Modificateur **Métronome** : pouls doux (sonore et visuel) toutes les 3 s ; poser sur le temps ajoute une quinte harmonique et une onde dorée. Aucun malus hors temps.
    - *Risque :* Pulsation visuelle obligatoire sur le cadre pour les joueurs sans son.

12. **Le Miroir du jour** — **S** · *Hors score du jour.*
    - *Déclencheur :* Rejouer le Défi du jour fini dans l'ordre *inverse* des poses (ou toucher 3 fois `#n` sur la carte terminée).
    - *Ouvre & effet :* Bouton **Miroir** sur toute carte de défi fini : relance la grille sous une symétrie non triviale (`daily::symmetry`) et des couleurs décalées. Ne touche ni `daily.json`, ni série, ni Collier.
    - *Risque :* Bien distinguer sa carte de fin du défi officiel.

13. **La Course (Chrono sans fin)** — **M** · *À la main (record de distance à part).*
    - *Déclencheur :* Réussir un palier Chrono (≥ 4) avec 0 erreur et > 50 % du budget restant, ou franchir le palier 12.
    - *Ouvre & effet :* Variante **La Course** (`verdict.md` §10) : 60 s au départ, bonus de temps par grille enchaînée, −10 s par erreur, grilles tirées de `assets/chrono.json`. Boucle dédiée dans `chrono_screen.rs`.
    - *Risque :* Calibrer les bonus sur les temps réels de la joueuse rapide.

14. **Une seule flamme (Lucifer)** — **S** · *À la main.*
    - *Déclencheur :* Vaincre une grille Lucifer sans erreur et sans Brouillon.
    - *Ouvre & effet :* Bascule **1 flamme** dans le Livre des aurores (mort subite sur toute grille Lucifer ; réussite marquée d'une petite étoile blanche près du sceau). `lives = Some(1)` + bitmask dans `SaveData`.
    - *Risque :* Aucun si exclu de tout insigne.

### Famille C — Habillages, lecture visuelle et audio secrets

15. **Gravure (Monochrome)** — **S** · *À la main.*
    - *Déclencheur :* Finir 3 grilles avec motifs de région sur « Fort » (niveau 2).
    - *Ouvre & effet :* Habillage **Gravure** (tous univers) : papier ivoire `#F5F1E8`, encre sombre, zéro couleur de région — seules restent les frontières (`0,055c`) et les 11 motifs. Contraste maximal, 100 % daltonien.
    - *Risque :* Désactivable d'un toucher dans la Vitrine.

16. **Le Carillon (Boîte à musique)** — **S** · *À la main.*
    - *Déclencheur :* Finir N ≥ 7 (k=1, 0 erreur) en posant les pièces dans l'ordre strict des colonnes (`col 0 → col N-1`), ordre exact de la mélodie finale (`src/play.rs:608-612`).
    - *Ouvre & effet :* Les pièces de l'écran de fin et des dioramas deviennent des touches musicales cliquables avec choix parmi les 4 timbres de `sfx.rs`, et la mélodie gagne un écho à la quinte.
    - *Risque :* Ajouter une onde visuelle par touche pour les joueurs sans son.

17. **Enluminure / Vitrail et Voile crépusculaire** — **S** · *À la main.*
    - *Déclencheur :* 2 grilles d'affilée (N ≥ 8, ≥ 3 bord et ≥ 3 dedans, 0 erreur, `!auto_used`) bord avant intérieur → cadre **Enluminure** (doré) ; intérieur avant bord → cadre **Vitrail**. Parallèlement, 3 victoires sans erreur après 22 h (`calendrier::minute_locale`) ou 1 victoire soir dans Flotte → **Voile crépusculaire** (réutilise le voile `#0B1030` de Lucifer sur tous les univers, couleurs de grille à 100 %).
    - *Ouvre & effet :* Cosmétiques purs (`effects::Frame` et `draw_night`), zéro date limite.
    - *Risque :* Taux fortuit < 0,03 % sur 2 grilles consécutives ; contraste préservé.

### Famille D — Interface, outils et partage familial

18. **`ACOTON` (Mode Miroir par le logo)** — **S** · *À la main.*
    - *Déclencheur :* Pousser la rangée de lettres de `NOTOCA` (`src/main.rs:451-525`) contre le bord gauche puis le bord droit en < 4 s. Les lettres se hérissent et s'inversent un instant en `ACOTON`.
    - *Ouvre & effet :* Modificateur **Miroir (`ACOTON`)** : toute grille est jouée en miroir horizontal (`daily::symmetry(&p, 4)`). 100 % transmissible à table (*« essaie d'écraser les lettres du titre ! »*).
    - *Risque :* Exiger les deux extrémités pour éviter tout glissé fortuit.

19. **L'Atelier de graines (façon *Tunic*)** — **M** · *Hors Sentier.*
    - *Déclencheur :* Toucher les 4 pièces de la mini-grille 4×4 de l'accueil dans l'ordre gravé discrètement aux coins de 4 cartes du Carnet.
    - *Ouvre & effet :* **Établi de graines** : choisir taille, variante et code à 4 caractères pour générer la même grille sur tous les téléphones de la famille (`verdict.md` §10). Génération directe via `gen::generate_rules` jusqu'à 8×8 ; tirage déterministe dans `assets/reserve.json` + symétrie dès 9×9 pour rester fluide en WebAssembly.
    - *Risque :* Aucune lenteur mobile grâce au plafond 8×8 en génération directe.

20. **La Salle d'étude (Secret côté 🪄) — et option Brouillon bicolore** — **S** · ***Strictement 🪄** (Brouillon bicolore à trancher en §6).*
    - *Déclencheur :* Avec croix automatiques 🪄, demander 3 indices sur une même grille (ou finir 5 grilles 🪄). *(Pour un Brouillon ambre/cyan : finir une grille Expert/Lucifer après ≥ 5 fantômes.)*
    - *Ouvre & effet :* **Salle d'étude (🪄)** : exclusions simples en filigrane et bouton « Pas logique » déroulant `human::next_step`, **hors étoiles, hors records à la main et hors tampons du Carnet**. Transforme le « mode triche » en laboratoire d'apprentissage.
    - *Risque :* Isoler totalement sa fin de partie de `campaign_won` et `on_grid_won`.

---

## 4. La façon de les montrer : discrétion, cérémonie et partage familial

### 4.1 L'indice discret, sans mots ni compteur

- **Jamais de `2/12` ni de cadenas vides.** Avant le 1er secret trouvé, rien n'indique qu'il existe des secrets.
- **Micro-réactions d'approche (« le frisson »).** Effleurer un motif (ex. 4 poses consécutives en ordre de lignes `0, 1, 2, 3` sans erreur, ou les lettres de `NOTOCA` poussées presque au bord) produit un discret signal sensoriel (note plus cristalline, lueur fugace sur le cadre) qui intrigue sans rien imposer.
- **Gravures muettes après la 1re découverte.** Une fois un premier secret ouvert, de minuscules icônes-rébus (flèche `↓` sur 3 lignes, croix barrée `⊘`, miroir) peuvent orner discrètement le dos du Carnet — zéro mot à traduire.

### 4.2 Cérémonie et place dans la Vitrine

- **Jamais pendant une grille** (seul un geste d'accueil comme `ACOTON` réagit sur place). Sur l'écran de fin, le secret passe par la file `Play::ceremony` (`src/play.rs:688`, une cérémonie par écran, après les étoiles et les bornes du Sentier).
- **Signature propre :** un **cachet s'ouvre** (ou l'étagère pivote vers une alcôve ambrée) sur un accord mystérieux synthétisé `Sfx::Secret` (`src/sfx.rs`), durée ≤ 1,5 s, écourtable d'un toucher, suivi de **« Essayer »** et **« ✓ »** (`src/collection.rs:446`).
- **Vitrine vs Almanach :** l'Almanach montre les fêtes à venir en silhouette (`oeufs_de_paques.md` §6.5) ; les secrets ne dévoilent jamais ce qui reste caché. Dès le 1er identifiant `"secret:..."` dans `ctx.save.owned`, une **petite clé dorée** apparaît en haut à droite de la Vitrine et ouvre le tiroir des seuls secrets découverts : interrupteurs ON/OFF pour les modificateurs (un seul modificateur de règles actif à la fois), bouton `▶` pour les modes autonomes, et rangement des habillages secrets dans leurs onglets naturels avec un discret `✦`.

### 4.3 Partage en famille : le signe `✦`

Comme l'astérisque `*` de *Wordle*, réussir le Défi du jour avec un modificateur secret **durcissant** ajoute `· ✦` en ligne 2 du message partagé (`src/daily.rs:182`) :

```text
Notoca #131 · 9×9
⏱ 2:47 🥈 · ❌ 0 · 💡 0 · ✦
🟩🟩🟩🟩🟩🟩🟩🟩🟩
🔥 12
```

Zéro fuite, zéro spoiler, zéro traduction — et une question immédiate dans la discussion familiale : *« C'est quoi ce losange à côté de ton temps ? »*. Un mode d'aide porte toujours `🪄`, jamais `✦`.

---

## 5. Premier lot recommandé et plan d'implémentation

### 5.1 Premier lot recommandé (6 secrets, coût global S/M)

Sans toucher au solveur ni au générateur, ce lot couvre tous les profils familiaux et valide tout le socle :

1. **Mains nues** (#03, **S**) — défi mental sans croix (pour la joueuse rapide).
2. **Cascade** (#04, **S**) — discipline ligne par ligne façon *Wordle*.
3. **Sans filet** (#02, **S**) — jeu sans vérification immédiate façon *Wario*.
4. **Le Sculpteur** (#09, **S**) — soustraction pure par croix, pendant inversé de *Mains nues*.
5. **`ACOTON` (Miroir)** (#18, **S**) — secret tactile du logo `NOTOCA`, partageable à table.
6. **Gravure (Monochrome)** (#15, **S**) — habillage papier/encre accessible dès le début.

> **Lot 2 (après retour familial) :** *Monde rond* (#01, **L**), *Le Carillon* (#16, **S**), *Coup d'œil* (#10, **S**), *Girouette* (#06, **M**), *Encre indélébile* (#07, **S**), *Salle d'étude 🪄* (#20, **S**).

### 5.2 Plan d'implémentation

| Étape | Modules | Ajouts au moteur | Coût |
|---|---|---|---|
| **1. Détecteur pur** | `src/secrets.rs` (nouveau), `src/lib.rs` | `SecretId`, `PlayTrace` (`elapsed_ds`, `pending_cross`), `detect_on_win(&PlayTrace, &Puzzle, &WinCtx) -> Vec<SecretId>`. Identifiants `"secret:..."` dans `SaveData::owned`. | **S** |
| **2. Modificateurs** | `src/game.rs` | `RulesMod { direct_place, unchecked, row_order, sculpt, indelible }` + `Board::with_mods`. En `unchecked` : retoucher une pièce la retire, victoire par `g.is_solution(stars)`. En `row_order` : `Tap::LockedRow`. | **S** |
| **3. Traçage & save** | `src/play.rs`, `src/save.rs` | Alimenter `PlayTrace` sur `self.elapsed` ; persister dans `Resume` (`#[nserde(default)]`) + `gravure_count` dans `SaveData`. Pour `ACOTON`, appliquer `daily::symmetry(&level.p, 4)` dans `Play::new`. | **S** |
| **4. Logo & Gravure** | `src/main.rs`, `src/univers.rs` | Détecter les deux poussées extrêmes dans `LogoPlay` (`src/main.rs:435`) → `"secret:acoton"` + `Sfx::Secret`. Ajouter `Universe::monochrome(self)`. | **S** |
| **5. UI, son, `✦`** | `collection.rs`, `sfx.rs`, `i18n.rs`, `daily.rs` | `Sfx::Secret` ; `"secret:"` dans `collection::parse` ; clé dorée masquée à 0 secret ; cérémonie « cachet » ; `secret_mod` dans `daily::Shared` (`· ✦`) ; 6 libellés courts × 6 langues. | **M** |
| **6. Tore (Lot 2)** | `puzzle.rs`, `exact.rs`, `gen.rs` | `#[nserde(default)] pub torus: bool` ; `touching_torus` dans `Geom::with_rules` ; 4 lignes dans `exact.rs::Search::go` (ligne `n-1` exclut le voisinage de la ligne `0`) ; curer 15 grilles 7×7–9×9 où le tore est nécessaire. | **L** |

### 5.3 Tests

- **Unitaires `secrets.rs` :** double-toucher sur *Mains nues*, rejet si croix effacée ou `auto_used`, pause neutre, aller-retour `Resume` JSON, détection de *Cascade*, *Sculpteur* et *Sans filet*.
- **Anti-faux-positifs :** rejouer `human::grade` sur les 230 grilles de campagne et 200 grilles de `daily.json` ; vérifier un taux fortuit < 0,5 % sur le Lot 1.
- **`Board::with_mods` :** retrait sans fuite en `unchecked`, aucune validation anticipée en `sculpt`, zéro erreur sur `Tap::LockedRow`, aucun blocage en `indelible`.
- **Non-régression :** garder verts `share_matches_the_verdict`, `embedded_list_is_frozen`, `seeded_generation_is_pinned` (`GEN_PIN`), `v011_expert_unlock_survives` et `backup_code_round_trip`.

---

## 6. Questions ouvertes pour le propriétaire

1. **Modificateurs secrets et scores standards :** un modificateur durcissant (*Mains nues*, *Cascade*, *Sans filet*, *ACOTON*) peut-il compter pour les étoiles de campagne et les médailles du Défi du jour (avec `✦`), ou reste-t-il hors records standards ?
2. **Brouillon bicolore :** outil de pensée neutre (permis à la main comme le Brouillon actuel) ou rangé côté 🪄 par prudence ?
3. **Indices discrets :** petits pictogrammes-rébus dans la Vitrine/Carnet après la 1re découverte, ou découverte 100 % organique (frissons en jeu + `✦` partagé) ?
4. **Rythme des lots :** valider un Lot 1 rapide (6 secrets coût S, zéro changement au générateur) avant le Monde rond (Lot 2, coût L) ?
5. **Partage d'accès façon `ZELDA` :** chaque secret s'ouvre-t-il uniquement par son exploit, ou autorise-t-on un court geste/code transmis par un proche pour faire essayer un mode sans prérequis ?
6. **Mode *Sans filet* :** validation 100 % silencieuse jusqu'à la solution exacte, ou bouton « Vérifier » qui dit seulement « pas encore » sans indiquer où ?

---

## Bilan d'honnêteté

### Vérifié

- **Précédents (§1) :** tous vérifiés par recherche web avec liens directs.
- **Code du dépôt :** audit de `daily.rs`, `game.rs`, `play.rs`, `puzzle.rs`, `exact.rs`, `gen.rs`, `human.rs`, `save.rs`, `main.rs`, `collection.rs`, `sfx.rs`, `calendrier.rs` (écart de `PlaceLog`, `self.t` vs `self.elapsed`, double-toucher de `Board::tap`).
- **Calculs exacts :** analyse des 1 470 défis et 230 grilles de campagne (`assets/*.json`) ; comptages par retour arrière pour **Tore**, **Anti-Alfil**, **Tchebychev ≤ 2** (0 en 5×5–8×8, 2 en 9×9, 40 en 10×10, 792 en 11×11), **Tore + Piquants longs** (0 en 7×7, 16 en 8×8, **0 en 9×9**, ≥ 200 en 10×10), et **Deux par ligne + Piquants longs** (**0 placement** jusqu'en 11×11 ; premier placement en 12×12).

### Supposé (à calibrer en famille)

- Les seuils de faux positifs humains (20 s pour *Coup d'œil*, 15 % pour *Métronome*, N ≥ 8 pour *Mains nues*), à recalibrer après deux semaines de jeu réel.
- Le confort de **Girouette** sur téléphone et l'attrait ludique de **Sans filet**.

### Mauvaises idées écartées

- **Cumul « Deux par ligne » + « Piquants longs » :** mathématiquement impossible jusqu'en 11×11 (`MAX_N = 11`, limite `u128`).
- **Carré 5×5 interdit (Tchebychev ≤ 2) :** espace quasi vide jusqu'en 10×10.
- **« Coins d'abord » (4 ou 2 coins) :** impossible à 4 coins (k=1), quasi inexistant à 2 coins (2,6 % des défis, 0 % Moyen/Difficile/Lucifer).
- **Détecteur naïf `croix_posées == 0` :** impossible sous le double-toucher de `Board::tap`.
- **Brouillard sur les régions (grilles existantes) ou « Sans régions visibles » :** brise la déduction unique ou fuit la solution (14 à 5 296 790 placements sans régions).
- **Déclencheurs liés à l'échec** (erreurs volontaires, défaites Lucifer) : pollue les stats et le Livre des aurores.
- **Secrets clavier-seul**, **compteurs `3/12`**, **délais datés** ou **avantages de score** : contraires aux principes de Notoca.
