# Rythme des déblocages et musiques d'ambiance génératives pour Notoca

Proposition fondée sur le code v1.1 (`src/progress.rs`, `src/collection.rs`, `src/sfx.rs`, `src/univers.rs`, `src/effects.rs`, `src/save.rs`, `src/play.rs`, `src/main.rs`, `src/i18n.rs`, `src/cartes.rs`) et les décisions arrêtées (`docs/idees/verdict.md`, `docs/plan_v1.md`, `docs/idees/oeufs_de_paques.md`, `docs/idees/modes_secrets/verdict.md`).

Conventions : **[vérifié]** lu dans le code ou à la source citée ; **[calculé]** compté depuis le code ; **[supposé]** estimation non mesurée sur cible ; **[à vérifier]** point technique à tester avant de s'engager.

---

## Synthèse

- **Diagnostic :** en v1.1, on obtient sa première variante à 5 grilles (`piece:pre:1`), **Flotte** à 20 ★ (~8 grilles Facile) et **Jardin** à 60 ★ (~24 grilles), tandis qu'**Atelier** est offert sans jamais être annoncé **[vérifié]**. Tous les univers v1 sont donc épuisés avant la moitié de Facile ; puis le Sentier s'arrête à 600 ★, la patine à 80 grilles par univers et les Colliers à 3 mois, laissant un quasi-désert entre 300 et 1 000 grilles et du 4e au 12e mois.
- **Courbe :** aucun acquis existant n'est retiré (`save.owned` ne fait qu'ajouter **[vérifié]**). Pour les nouveaux joueurs, on étale les gros paliers (Flotte à 45 ★, Jardin à 125 ★, 1re patine à 10 grilles), on place tôt deux petites surprises (15 ★, 30 ★) et l'on prolonge toutes les pistes jusqu'à **1 500 ★**, **250 grilles de patine**, **12 Colliers**, **500 grilles** et **9 ambiances musicales** : **88 déblocages actifs** (108 avec Faïence et Lanternes) contre 54 aujourd'hui **[calculé]**.
- **Présentation :** deux lignes courtes sur la cérémonie (**catégorie** + **nom**) et un bandeau dans la Vitrine ; **Atelier** reste ouvert dès le début mais signalé sur l'accueil et présenté une fois après la 2e grille.
- **Musiques :** silence par défaut ; activation volontaire ; architecture hybride **Eno + séquenceur clairsemé** en chargement paresseux (0 ms et 0 octet en silence ; ~1,5 Mo de WAV une fois activée **[calculé]**), riche en silences et accordée sur `u.timbre.base`, y compris les **225 Hz** de Jardin **[vérifié]**.

---

## 1. Précédents et théorie

### 1.1 Rythme des déblocages et boucles de récompense

Trois mécanismes expliquent précisément l'impression de « tout au début puis plus rien » :

- **La pause post-renforcement.** John Hopson (*Behavioral Game Design*, [Game Developer, 2001](https://www.gamedeveloper.com/design/behavioral-game-design)) **[vérifié]** montre que sur un programme à ratio fixe (*Fixed Ratio*, comme le Sentier et la patine), chaque récompense est suivie d'une chute d'élan avant la remontée vers le jalon suivant. Quand l'écart exigé enfle brutalement — de 20 ★ à 90 ★ puis l'infini après 600 ★, et 700 grilles vides entre 300 et 1 000 **[vérifié]** — cette pause devient décrochage. Notoca refusant le hasard manipulateur (*Variable Ratio*), la réponse saine consiste à **entrelacer plusieurs pistes lisibles** à paliers progressifs mais plafonnés.
- **Le gradient de but (*Goal-Gradient*).** Ran Kivetz, Oleg Urminsky et Yuhuang Zheng ([*Journal of Marketing Research*, 2006](https://doi.org/10.1509/jmkr.43.1.39)) **[vérifié]** ont démontré que la motivation accélère à mesure que diminue la **distance relative** au prochain but, et qu'un départ déjà amorcé (*endowed progress*) engage davantage qu'un compteur vide. La barre du Sentier (`src/collection.rs:493`) fonctionne bien sur des pas courts, mais perd cet effet quand l'écart s'allonge trop ou disparaît à 600 ★.
- **Érosion de l'enchantement et motivation intrinsèque.** Le modèle de Noriaki Kano (1984), repris dans *A Theory of User Delight* ([Nielsen Norman Group](https://www.nngroup.com/articles/theory-user-delight/)) **[vérifié]**, montre que les enchantements (*Delighters*) ne valent que posés sur une ergonomie solide et **s'érodent vite** s'ils arrivent tous d'un coup. La théorie de l'autodétermination de Richard Ryan et Edward Deci ([*American Psychologist*, 2000](https://doi.org/10.1037/0003-066X.55.1.68)) **[vérifié]** ajoute que des récompenses contrôlantes sapent la motivation intrinsèque, alors que des retours informationnels sans monnaie (patine, Carnet, cadeaux cosmétiques) soutiennent compétence et autonomie.

Trois précédents de jeux de réflexion confirment ces principes :

- ***Threes!*** (Asher Vollmer et Greg Wohlwend, [The Threes Emails](https://asherv.com/threes/threemails/)) **[vérifié]** : chaque palier de tuile révèle un **personnage nommé** et expressif, sans aucun avantage mécanique. Nommer la surprise crée son souvenir.
- ***Dorfromantik*** ([Dorfromantik Wiki — Biomes](https://dorfromantik.fandom.com/wiki/Biomes)) **[vérifié]** : sans chronomètre ni punition, les biomes et tuiles spéciales s'étalent sur plusieurs axes cumulatifs, offrant des jalons réguliers tout en espaçant les grands thèmes visuels.
- ***Tetris Effect*** **[vérifié en résumé]** associe chaque étape débloquée à un couple thème visuel + paysage sonore, faisant de chaque univers un événement durable.

### 1.2 Musiques d'ambiance génératives

- **Brian Eno — *Ambient 1: Music for Airports* (1978/1979) et *Generative Music* (1996)** ([Wikipédia](https://en.wikipedia.org/wiki/Ambient_1:_Music_for_Airports) ; [Reverb Machine](https://reverbmachine.com/blog/deconstructing-brian-eno-music-for-airports/) ; [In Motion Magazine](https://www.inmotionmagazine.com/eno1.html)) **[vérifié]**. Une musique ambiante doit être **« aussi facile à ignorer qu'intéressante à écouter »** (*as ignorable as it is interesting*). Sur *2/1*, sept boucles de bande de **longueurs incommensurables** (~16 à 33 s) se déphasent continuellement pour engendrer des heures d'harmonies renouvelées avec très peu de matière audio.
- ***Mini Metro*** — **Rich Vreeland / Disasterpeace** ([Designing Sound, 2016](https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace)) **[vérifié]**. La boucle de jeu sert de séquenceur, encadrée par des suites harmoniques et des **plafonds stricts de densité/polyphonie** qui amincissent les déclenchements simultanés. *(Précision déjà relevée dans `verdict.md` §1 : cet entretien ne mentionne pas de gamme pentatonique.)*
- ***Spore*** — **Kent Jolly, Aaron McLeran et Brian Eno** ([GDC Vault, 2008](https://www.gdcvault.com/play/323/Procedural-Music-in)) **[vérifié]**. Pour les éditeurs, la musique vise à rester **non fredonnable (*unhummable*)** : micro-échantillons assemblés à la volée (*The Shuffler*), chaînes de Markov, règles de contrepoint et **rappel de graines** (*seed recall*) donnant une cohérence sans boucle plate.
- ***Proteus*** — **Ed Key et David Kanaga** ([Entretien avec Jesper Juul, 2019](https://www.jesperjuul.net/ludologist/2019/09/19/handmade-pixels-interview-with-david-kanaga)) **[vérifié]**. Kanaga distingue algorithme autonome et **performance interactive** guidée par le jeu. Dans Notoca, la pose des pièces fournit déjà la voix mélodique : l'ambiance doit rester un écrin harmonique.
- ***Monument Valley*** — **Stafford Bawler et Todd Baker** ([The Sound Architect](https://www.thesoundarchitect.co.uk/interview-with-monument-valley-sound-designer-stafford-bawler/) ; [A Sound Effect — MV1](https://www.asoundeffect.com/sound-of-monument-valley/) ; [MV2](https://www.asoundeffect.com/monument-valley-2-sound/)) **[vérifié]**. Chaque geste de puzzle joue une note accordée à la tonalité ambiante, faisant du plateau un instrument vivant.
- ***Alto's Odyssey*** ([iMore Q&A](https://www.imore.com/evolution-altos-odyssey-qa-team-alto) ; [Wikipédia](https://en.wikipedia.org/wiki/Alto%27s_Odyssey)) **[vérifié]** et ***Minecraft*** — **C418** ([PCGamesN](https://www.pcgamesn.com/minecraft/sssssss-boom-meet-c418-gleeful-childlike-personality-behind-every-noise-minecraft)) **[vérifié]**. *Alto* réserve à son Mode Zen une piste contemplative à part (Torin Borrowdale, *A Moment of Tranquility*). *Minecraft* sépare ses morceaux par de **longues plages de silence total** (jusqu'à ~15 min), évitant toute fatigue auditive.

---

## 2. Nouvelle courbe des déblocages

### 2.1 Audit v1.1 et garde-fous

La v1.1 (`src/progress.rs`, `src/collection.rs`) compte **54 déblocages à cérémonie actifs** : 12 sur le Sentier (20–600 ★), 20 de patine (5–80 grilles × 4 univers), 7 en Chrono, 4 récompenses de mode actives (`porcepic`, `doree`, `lanterne`, `fx:aube`) et 11 autres insignes **[calculé]**. À ~2,4 ★/grille en Facile **[supposé]**, on débloque `piece:pre:1` à la 5e grille, `uni:flotte` à la 8e et `uni:jardin` à la 24e **[calculé]**, puis presque plus rien après 300 grilles ou 3 mois de défis.

Quatre règles encadrent la nouvelle courbe :
1. **Zéro perte de sauvegarde.** `SaveData::give` (`src/save.rs:650-656`) ajoute dans `save.owned` sans jamais rien retirer **[vérifié]** : les joueurs v1.0/v1.1 gardent tous leurs acquis, et `next_ceremony` (`src/collection.rs:160`) égrène les nouveaux objets intercalés à raison d'un seul par écran de fin **[vérifié]**.
2. **Tout le catalogue v1.1 reste sous 600 ★** (plafond des 4 campagnes **[calculé]**) ; seul du contenu neuf peuple le **Sentier lointain** (690–1 500 ★), nourri par les défis du jour.
3. **Séparation « à la main » / 🪄 respectée (`docs/plan_v1.md`) **[vérifié]**.** Étoiles, médailles d'or, Chrono, Carnet et Lucifer restent exclusivement « à la main » ; patine, Colliers, volume total et double clé des musiques d'univers (35 grilles) restent ouverts à tous.
4. **Nouvelles familles à coût maîtrisé :** **9 ambiances musicales actives** (+2 plus tard avec Faïence et Lanternes), **4 cadres** (sur `spine`/`band` d'`effects.rs` **[vérifié]**), **3 effets de victoire**, **2 effets de pose et 1 traînée**, **3 timbres universels** (`sfx.rs`, ~15 lignes chacun ; `timbre:carillon` reste le secret de *La Gamme* dans `modes_secrets/verdict.md` **[vérifié]**), **4 troisièmes saisons**, **4 variantes de fidélité** et **4 insignes long cours** → **88 déblocages distincts actifs** (**108** avec Faïence et Lanternes) **[calculé]**.

### 2.2 Tableaux complets des seuils

#### Piste A — Le Sentier (étoiles « à la main », 24 bornes, 26 objets)

*Les bornes > 600 ★ n'apparaissent qu'à partir de 510 ★. `sentier()` (`src/collection.rs:527`) passe au défilement vertical centré sur la borne en cours.*

| Seuil | Δ★ | Identifiant | Catégorie | Nom | Note / 2e clé |
|---:|---:|---|---|---|---|
| **15** | +15 | `pose:goutte` | Effet de pose | Ondes d'eau | *Nouveau* (~6–7 grilles) |
| **30** | +15 | `cadre:papier` | Cadre | Papier washi | *Nouveau* (~13 grilles) |
| **45** | +15 | `uni:flotte` | Univers | **Flotte** | *Décalé* (20→45 ★ ; ou Épreuve) |
| **70** | +25 | `mus:pre` | Ambiance | **Matin sur le Pré** | *Nouveau* (ou 35 grilles Pré) |
| **95** | +25 | `fx:kintsugi` | Effet de victoire | Kintsugi | *Décalé* (40→95 ★) |
| **125** | +30 | `uni:jardin` | Univers | **Jardin** | *Décalé* (60→125 ★ ; ou 15 or) |
| **160** | +35 | `cadre:bois` | Cadre | Bois | *Décalé* (90→160 ★) |
| **195** | +35 | `mus:geo` | Ambiance | **L'Établi** | *Nouveau* (ou 35 grilles Atelier) |
| **230** | +35 | `fx:feu` | Effet de victoire | Feu d'artifice | *Décalé* (120→230 ★) |
| **270** | +40 | `fx:constellation` | Effet de victoire | Constellation | *Décalé* (150→270 ★ ; + Faïence*, ou 21 défis) |
| **315** | +45 | `fx:etincelles` | Effet de pose | Étincelles | *Décalé* (200→315 ★) |
| **360** | +45 | `cadre:ardoise` | Cadre | Ardoise | *Décalé* (270→360 ★) |
| **410** | +50 | `mus:flotte` | Ambiance | **Orbite lente** | *Nouveau* (ou 35 Flotte ; + Lanternes*, ou E1) |
| **460** | +50 | `cadre:laiton` | Cadre | Laiton | *Décalé* (340→460 ★) |
| **510** | +50 | `fx:pluie` | Effet de victoire | Pluie d'étoiles | *Décalé* (420→510 ★) |
| **555** | +45 | `cadre:neon` | Cadre | Néon | *Décalé* (510→555 ★) |
| **600** | +45 | `insigne:0` + `mus:jardin` | Insigne + Ambiance | **Ciel plein** & **Pluie de sable** | *600 ★ gardé* (`mus:jardin` aussi à 35 Jardin) |
| **690** | +90 | `timbre:kalimba` | Timbre | Kalimba | *Nouveau* (Sentier lointain) |
| **790** | +100 | `cadre:cuivre` | Cadre | Cuivre patiné | *Nouveau* |
| **900** | +110 | `fx:onde` | Effet de victoire | Onde d'aquarelle | *Nouveau* |
| **1 020** | +120 | `pose:petales` | Effet de pose | Souffle de pétales | *Nouveau* |
| **1 150** | +130 | `timbre:celesta` | Timbre | Célesta | *Nouveau* |
| **1 300** | +150 | `cadre:marbre` | Cadre | Marbre d'or | *Nouveau* |
| **1 500** | +200 | `mus:voute` + `insigne:12` | Ambiance + Insigne | **Voûte céleste** & **Ciel d'or** | *Nouveau* (`mus:voute` aussi à 500 grilles) |

*\* À leur sortie, Faïence et Lanternes s'ajoutent à leur borne sans rien retirer.*

#### Piste B — Patine par univers (tous modes, 🪄 compris : 7 objets propres × 4 univers = 28)

| Grilles | Identifiant | Catégorie | Pré / Atelier / Flotte / Jardin | Statut |
|---:|---|---|---|---|
| **10** | `piece:<u>:1` | Pièce | Albinos / Disque / Soucoupe / Galet moussu | *Décalé* (5→10) |
| **25** | `saison:<u>:1` | Saison | Hiver / Nuit / Aurore / Automne | *Décalé* (15→25) |
| **35** | `mus:<u>` | Ambiance | Matin sur le Pré / L'Établi / Orbite lente / Pluie de sable | *2e clé* (comptée au Sentier) |
| **45** | `piece:<u>:2` | Pièce | Pomme / Losange / Sonde / Pierre fendue | *Décalé* (30→45) |
| **75** | `saison:<u>:2` | Saison | Printemps / Kraft / Éclipse / Neige | *Décalé* (50→75) |
| **115** | `piece:<u>:3` | Pièce | Bonnet / Anneau / Cargo / Galet blanc | *Décalé* (80→115) |
| **175** | `saison:<u>:3` | Saison | Crépuscule / Plan bleu / Nébuleuse d'or / Cerisiers | *Nouveau* |
| **250** | `piece:<u>:maitre` | Pièce | Hérisson d'automne / Prisme / Voile solaire / Bonsaï | *Nouveau* |

#### Piste C — Modes, Colliers, Insignes et Easter egg (34 objets actifs hors Sentier)

| Seuil | Identifiant | Catégorie | Nom | Voie | Statut |
|---|---|---|---|---|---|
| Chrono 2 / 4 | `chrono:sablier`, `chrono:fantome` | Outils Chrono | Sablier, Le Fantôme | Main | Existants |
| Chrono 5 / 6 | `piece:pre:aviateur`, `chrono:comete` | Pièce / Glissé | Hérisson aviateur, Comète | Main | Existants |
| **Chrono 7** | **`mus:chrono`** | **Ambiance** | **Horlogerie** | **Main** | **Nouveau** |
| Chrono 8 | `piece:flotte:intercepteur` | Pièce (Flotte) | Intercepteur | Main | Existant |
| **Chrono 9** | **`trainee:poussiere`** | **Effet de glissé** | **Poussière d'étoiles** | **Main** | **Nouveau** |
| Chrono 10 / 12 | `fx:photo`, `chrono:dore`, `insigne:4` | Effet / Chrono / Insigne | Photo-finish, Chrono doré, Éclair | Main | Existants |
| 12 paliers or | `insigne:5` | Insigne | Éclair d'or | Main | Existant |
| E4 / 30 or | `piece:pre:porcepic`, `piece:geo:doree` | Pièces | Porc-épic, Gemme dorée | Main | Existants |
| 11 Carnet | `piece:jardin:lanterne`, `insigne:8` | Pièce + Insigne | Lanterne de pierre, Carnet | Main | Existants |
| 30 défis or / 1re aube or | `piece:faience:lustre`, `piece:lanternes:aube` | Pièces *(futures)* | Médaillon lustré, Lanterne de l'aube | Main | En attente |
| Lucifer 1 / **6** / 12 / 30 | `fx:aube`, **`mus:aube`**, `insigne:6` (br/ar/or) | Effet / **Ambiance** / Insigne | Aube, **Étoile du matin**, Aube | Main | **`mus:aube` nouveau** |
| 10 aubes or / 50 parfaits | `insigne:7`, `insigne:11` | Insignes | Aube dorée, Sans faute « 50 » | Main | Existants |
| **Collier 1 / 2** | **`fx:origami`**, **`mus:saisons`** | **Effet / Ambiance** | **Envol d'origamis**, **Rêve d'hiver** | **Tous** | **Nouveaux** |
| Collier 3 / Série 30 j | `insigne:9`, `insigne:10` | Insignes | Collier « 3 », Série « 30 » | Tous | Existants |
| **Collier 6** | **`fx:aurore_boreale`**, **`insigne:13`** | **Effet + Insigne** | **Voile d'aurore**, **Demi-année** | **Tous** | **Nouveaux** |
| **Collier 9** | **`timbre:harpe`** | **Timbre** | **Harpe** | **Tous** | **Nouveau** |
| **Collier 12** | **`cadre:solstice`**, **`insigne:14`** | **Cadre + Insigne** | **Solstice**, **Tour de l'année** | **Tous** | **Nouveaux** |
| 100 / 300 / **500** / 1 000 | `insigne:1`, `2`, **`15`**, `3` | Insignes | Hérisson 100 / 300 / **500** / 1 000 | Tous | **500 nouveau** (+ `mus:voute`) |
| **Easter egg** | **`mus:secret`** | **Ambiance secrète** | **Boîte à musique** | **Tous** | **Nouveau** *(5 cartes N-O-T-C-A)* |

#### Piste D — Calendrier vivant (sans condition)

Les **13 cartes postales** (`src/cartes.rs` **[vérifié]**), **~20 fêtes** (`docs/idees/oeufs_de_paques.md`) et **moments rares** (~1/40 victoires) créent un pouls mensuel gratuit et rejouable.

### 2.3 Bilan sur 10, 100, 300, 1 000 grilles et 1 an de défis

*Joueur « à la main » moyen (~2,3 ★/grille, 2–3 univers, Chrono et Défi du jour) **[supposé : calculé d'après §2.2]** :*

| Horizon | v1.1 actuelle | Nouvelle courbe (progression) | + Carnet / Almanach | Rythme |
|---|---|---|---|---|
| **10 grilles** | 2 gros objets (**Flotte** grille 8) | **2 surprises calibrées** (`pose:goutte`, `piece:pre:1`) + Atelier | + 3 cartes Carnet | 1 / 5 grilles |
| **100 grilles** (~230 ★) | ~22 objets (4/4 univers à la 24e) | **24–26 déblocages** (Flotte, Jardin, 2 musiques, patines, Chrono, Collier 1, 100) | + ~7 tampons, 1–2 cartes | **~1 / 4 grilles** |
| **101–300 grilles** (~600 ★) | ~16 objets (trous de 40 grilles) | **25–28 de plus** (Sentier 270→600 ★, 2 musiques, patines 45–115, Lucifer) | + fin Carnet, 3–4 cartes | **~1 / 7–8 grilles** (cumul ~52) |
| **301–1 000 grilles** | **1–3 objets** sur 700 grilles | **24–28 de plus** (Sentier lointain, patines 175/250, Colliers 6/9/12, 500 & 1 000) | + cartes & fêtes | **~1 / 25–30 grilles** (cumul ~80) |
| **1 an de défis** (mois 4–12) | **0 déblocage** | **14–17 déblocages** (Colliers 6/9/12, ~6 bornes Sentier lointain, patines, insignes) | + ~10 cartes, ~16 fêtes | **2–4 surprises / mois** |

L'**experte** garde ses raccourcis (Épreuve → Expert + Flotte, Chrono 7 → *Horlogerie*, 15 or → Jardin, Lucifer → *Étoile du matin*). Un **joueur 100 % 🪄** débloque tout de même **47 récompenses** (28 patines, 4 musiques d'univers, `mus:voute`, 5 Colliers, 8 insignes, `mus:secret`) **[calculé]**, sans toucher aux étoiles.

---

## 3. Présentation d'un déblocage et cas d'Atelier

### 3.1 Nommer en deux lignes courtes (six langues)

`draw_ceremony` (`src/collection.rs:425-459`) n'affiche aujourd'hui aucun mot : seulement une vignette de 160 px sur une étagère, « Essayer » et « ✓ » **[vérifié]**. Les tiroirs de la Vitrine restent également anonymes **[vérifié]**.

On conserve la cérémonie courte (≤ 1,5 s, coupable au toucher) et l'on ajoute **deux lignes au-dessus** (carte portée de 520 à ~590 px) :

```
┌──────────────────────────────────┐
│        EFFET DE VICTOIRE         │  ← Catégorie : 22 px, u.accent
│            Kintsugi              │  ← Nom court : 38 px, u.ink
│            [ vignette ]          │  ← 160 px (+ mini-icône d'univers si pièce/saison)
│     ═══════════════════════      │
│   [  Essayer  ]     [  ✓  ]      │  ← Musique : [ ▶ ] [ Activer ] [ ✓ ]
└──────────────────────────────────┘
```

- **Coût de traduction minimal :** seulement **11 clés de catégorie** (*Nouvel univers* / *New world* / *Nuovo mondo* / *Nuevo mundo* / *Nou món* / *Domhan nua* ; *Nouvelle pièce* ; *Nouvelle saison* ; *Effet de victoire* ; *Effet de pose* ; *Effet de glissé* ; *Nouveau cadre* ; *Ambiance musicale* ; *Nouveau timbre* ; *Outil Chrono* ; *Insigne*) + ~70 noms de 1 à 3 mots (souvent quasi identiques dans les 6 langues : *Kintsugi*, *Néon*, *Kalimba*, *Célesta*, *Origami*, *Solstice*). Zéro phrase longue, hors `T::GhostDesc` déjà traduite **[vérifié]**.
- **Repère visuel :** une pièce ou une saison porte en coin d'étagère la miniature (28 px) de son univers.
- **Vitrine et Sentier :** en bas de la Vitrine, une ligne discrète affiche `Catégorie · Nom` de l'objet touché (`???` si verrouillé). Sur l'écran du Sentier, toucher une borne future montre seulement sa **catégorie** (*Nouvel univers · 45 ★*, *Ambiance musicale · 70 ★*).

### 3.2 Révéler Atelier sans le verrouiller

`earned()` accorde `uni:geo` dès le début (`src/progress.rs:91`), mais `presentable()` le cache (`src/collection.rs:146`) **[vérifié]**. On le garde ouvert dès la première seconde (lisibilité géométrique pour la joueuse rapide, verdict §3.0 **[vérifié]**), avec trois petits ajouts (coût **S**) :
1. **Point d'accent sur « Univers »** dès la sortie du tutoriel tant que `vitrine_seen == 0` **[vérifié : `SaveData`]**.
2. **Carte unique après la 2e grille** si le joueur n'a pas encore ouvert la Vitrine ni essayé Atelier : *Déjà ouvert · Univers — Atelier*, diorama 4×4, boutons « Essayer » / « ✓ », aussitôt noté dans `save.seen`.
3. **Migration douce** (`SaveData::upgrade`) : si `solved_total >= 5` ou `vitrine_seen > 0`, `"uni:geo"` est marqué vu d'office.

---

## 4. Les musiques d'ambiance génératives

### 4.1 Contraintes de `macroquad 0.4.16` / `quad-snd 0.2.8`

`macroquad::audio` ([docs.rs macroquad 0.4.16](https://docs.rs/macroquad/0.4.16/macroquad/audio/index.html) ; [docs.rs quad-snd](https://docs.rs/quad-snd/latest/quad_snd/)) **[vérifié]** fournit `load_sound_from_bytes`, `play_sound` (`looped`, `volume`), `stop_sound` et `set_sound_volume`, mais **aucun flux PCM temps réel**, aucun changement de hauteur, aucun panoramique, ni `Sound::delete` explicite **[vérifié]**. Plutôt qu'une boucle WAV fixe de 60 s (lourde et répétitive), on bâtit un **séquenceur hybride à deux étages** (`src/ambient.rs`) sur **8 à 10 micro-tampons WAV synthétisés à la demande**.

### 4.2 Conception sonore et anti-lassitude

1. **Étage A — Lit en vagues (2 tampons de 7 à 11 s, −18 à −24 dB sous les poses).**
   - Un **bourdon harmonique** (fondamentale + quinte juste, passe-bas < 900 Hz) et une **texture d'univers** (brise filtrée, résonance boisée, souffle FM, vent sur le sable).
   - **Vagues plutôt que `looped: true` :** chaque tampon porte une attaque de 2 s et une extinction de 3 s, relancé à des périodes premières entre elles (ex. 13 s et 19 s) avec léger décalage aléatoire — zéro risque de clic de boucle entre WebAudio et OpenSL ES.
2. **Étage B — Phrases clairsemées (6 à 8 tampons de 1,8 à 3 s).**
   - Notes pré-synthétisées passées une fois dans une **réverbération de Schroeder** (4 peignes + 2 passe-tout, ~35 lignes de Rust pur).
   - **Quatre règles :** *silence majoritaire* (phrases de 2 à 4 notes suivies de **6 à 18 s de silence**, soit 45–65 % sans nouvelle note — C418/Eno) ; *chaîne de Markov douce* sur `{0, 7, 9, 12, 4}` sans répétition immédiate ; *rappel de motif* (1 phrase sur 4 rappelle un motif de 3 notes tiré en début de séance — *Spore*) ; *plafond et courtoisie* (≤ 2 voix d'ambiance simultanées, et chaque `audio.place` repousse la prochaine note de 1,8 à 2,8 s — *Mini Metro* / *Monument Valley*).

### 4.3 Accordage exact et lien avec la mélodie de victoire

Les poses jouent la **pentatonique majeure** `[0, 2, 4, 7, 9, 12…]` depuis `u.timbre.base` (`src/sfx.rs:79`, `src/univers.rs`) **[vérifié]** : **Le Pré** `220,0 Hz` (La), **Atelier** et **Flotte** `523,25 Hz` (Do), **Jardin** **`225,0 Hz`** (+39 cents au-dessus de La3, calé pour le filtre 900 Hz du bloc de bois **[vérifié]**).

**Règle impérative :** chaque ambiance dérive toutes ses fréquences de `u.timbre.base`. Jardin reçoit un bourdon à `112,5 Hz` / `168,75 Hz` parfaitement juste avec ses galets ; Atelier et Flotte descendent d'une à deux octaves (`130,81` / `261,63 Hz`) pour ne pas masquer les poses aiguës. La même pentatonique `{0, 2, 4, 7, 9}` offre trois couleurs **100 % consonantes** selon la basse : majeure (`0` — Pré), relative mineure (`9` — Flotte, Lucifer) et suspendue (`7` — Jardin).

**Lien avec la mélodie de victoire (`src/play.rs:653-659`) :** à `finish(true)`, le séquenceur suspend les phrases pendant 4 s et baisse le lit (`set_sound_volume`, ~−8 dB **[à vérifier sur mobile]**) pour laisser résonner l'arpège colonne par colonne dans la même tonalité ; 1,2 s après la fin, l'ambiance répond par un unique accord doux de résolution (tonique + quinte + octave, 2,5 s).

### 4.4 Catalogue synthétisé

| Id | Nom | Clé | Mode | Synthèse (Rust pur) |
|---|---|---|---|---|
| `mus:pre` | **Matin sur le Pré** | 70 ★ / 35 Pré | Majeur (`0`) | Nappe sinus/triangle passe-bas + brise LFO + Karplus-Strong amorti réverbéré |
| `mus:geo` | **L'Établi** | 195 ★ / 35 Atelier | Quinte (`0`, `7`) | Zéro bruit ; marimba feutré et triangle grave (~54 BPM implicite) |
| `mus:flotte` | **Orbite lente** | 410 ★ / 35 Flotte | Mineur (`9`) | Nappes FM douces (2:1, indice 0,3→0,7) + harmoniques aiguës lentes |
| `mus:jardin` | **Pluie de sable** | 600 ★ / 35 Jardin | Suspendu (`7`, 225 Hz) | Bol chantant (`1.000` / `1.003` + `2.76` doux) + souffle discret + gouttes bois |
| `mus:chrono` | **Horlogerie** | Chrono 7 | Quintes (`0`, `7`) | Vibraphone doux (trémolo 4 Hz) sur pas réguliers feutrés |
| `mus:aube` | **Étoile du matin** | 6 Lucifer | Mineur grave (`9`) | Basse profonde en quinte vide + rares harmoniques ascendantes |
| `mus:saisons` | **Rêve d'hiver** | 2e Collier | Majeur doux (`0`, `9`) | Piano feutré / célesta (attaque 35 ms), silences de 12 à 22 s |
| `mus:voute` | **Voûte céleste** | 1 500 ★ / 500 grilles | Ouvert (`0`, `4`, `7`) | Synthèse additive lente à 5 partiels sur cycles premiers entre eux |
| `mus:secret` | **Boîte à musique** | 5 cartes N-O-T-C-A | Majeur (`0`) | Cloches FM fragiles citant parfois au ralenti (×4) la dernière victoire |

*(Plus tard : `mus:faience` — *Patio* ; `mus:lanternes` — *Nuit sur le lac*, gong 98 Hz.)*

### 4.5 Activation, coûts et tests

**Activation :** `save.ambient` vide par défaut ; aucun déblocage n'allume la musique de force. Cérémonie : extrait de 4 s (« ▶ »), « Essayer » ou « ✓ ». Vitrine : musiques d'univers dans leur tiroir, autres en bas de l'onglet Effets (pas de 7e onglet sur `V_W = 720` **[vérifié]**) ; un second toucher coupe ; bouton « lien » (*Suivre l'univers*) dès 2 musiques d'univers. Le volume `VolAmbient` (`verdict.md` §9.6 **[vérifié]**) n'apparaît dans les Réglages qu'après le 1er déblocage musical. Pause et arrière-plan appellent `stop_sound`.

**Budget mémoire et CPU** (`RATE = 22 050 Hz`, 16 bits mono = `44 100 o/s` WAV) :

| Charge audio | Durée | WAV 22,05 kHz | RAM décodée (pire cas WebAudio f32 48 kHz) | Chargement |
|---|---:|---:|---:|---|
| Sons v1.1 (78 sons) **[calculé]** | ~20,1 s | ~885 Ko | ~3,8 Mo | Démarrage |
| **1 ambiance active** (2 nappes 7+9 s ; 8 voix × 2,2 s) **[calculé]** | ~33,6 s | ~1,48 Mo | ~6,4 Mo *(~4,6 Mo à 16 kHz)* | **Paresseux** |
| Mode silence (défaut) | **0 s** | **0 Ko** | **0 Mo** | Jamais |
| Précharger 8 ambiances *(à proscrire)* | ~270 s | ~12 Mo | ~51 Mo | Trop lourd |

- **CPU :** ~740 000 échantillons ≈ 35–50 M d'opérations **[calculé]** → **~15–40 ms** sur ARM64, **~80–250 ms** en WebAssembly **[supposé, à mesurer]**. En synthétisant **1 tampon par frame** (`next_frame().await` dans une coroutine), l'UI reste à 60 FPS ; en jeu, le séquenceur coûte < 0,1 ms/frame.
- **Vigilance mémoire **[à vérifier]** :** sans `Sound::delete`, vérifier en étape 0 si `Drop` libère les tampons dans `quad-snd 0.2.8` (WASM/Android) ; le chargement paresseux limite de toute façon la RAM aux seules ambiances activées dans la séance.

**Tests :** (1) `cargo test` sans matériel audio : `max(|s|) ≤ 0.85`, `|moyenne| < 0.005`, bords < `0.001` sur 5 ms, accordage exact sur `u.timbre.base` (test 225 Hz), simulation sur 600 s (silence 45–65 %, polyphonie ≤ 3, report après `on_place()`) ; (2) binaire `examples/audition.rs` (~50 lignes) exportant un WAV de 90 s avec poses simulées et mélodie de victoire à `t = 60 s` pour réglage à l'oreille ; (3) test sur téléphone Android et navigateur mobile (geste *autoplay*, `stop_sound`, `set_sound_volume`, arrière-plan, temps WASM).

---

## 5. Plan en étapes et pièges à éviter

| Étape | Contenu | Coût | Critère de feu vert / arrêt |
|---|---|---|---|
| **0. Essai audio** | Vérifier `stop_sound`, `set_sound_volume`, `Drop` mémoire et temps WASM/Android (`quad-snd 0.2.8`) ; `examples/audition.rs` pour *Matin sur le Pré*. | **S** | Zéro clic, synthèse < 400 ms en WASM, extrait de 90 s jugé apaisant à l'oreille. |
| **1. Nommer & Atelier** | Catégorie + nom sur cérémonie, bandeau Vitrine, 6 langues, signalement et carte unique d'Atelier (migration `upgrade()`). | **S** | Zéro débordement dans les 6 langues (dont irlandais) ; livrable dès v1.1.x. |
| **2. Courbe v1** | Sentier 15→600 ★ (défilement vertical), patine 10→115, `pose:goutte` et `cadre:papier`. | **S-M** | Sauvegarde v1.1 sans aucune perte ; 2 surprises en 10 grilles, Flotte vers la 18–20e. |
| **3. Moteur + 4 musiques** | `src/ambient.rs`, branchement `sfx.rs`/`main.rs`, 4 ambiances d'univers (double clé), `VolAmbient` conditionnel, pause arrière-plan, lien victoire. | **M** | Tests DSP/séquenceur verts ; 0 ms en silence ; validé à l'oreille sur Android et web mobile. |
| **4. Long cours** | Lot 4a : Colliers 1/2/6/9/12, Chrono 7 & 9, Lucifer 6, insigne 500. Lot 4b : Sentier lointain 690→1 500 ★, patines 175/250, cadres/effets/timbres, *Voûte céleste*. | **M-L** *(M/lot)* | Contraste des 3es saisons validé par test unitaire `univers.rs` ; code de secours compatible. |
| **5. Easter egg** | *Boîte à musique* (`mus:secret`), invisible avant découverte (5 cartes N-O-T-C-A ou `modes_secrets`). | **S** | Absente de la Vitrine avant déblocage ; zéro fuite. |

### À ne pas faire

1. **Ne jamais activer la musique par défaut** ni automatiquement au déblocage.
2. **Ne jamais retirer un acquis de `save.owned`** ni repousser au-delà de 600 ★ un objet déjà accessible dans la campagne v1.1.
3. **Ne jamais introduire de monnaie, tirage aléatoire ou obligation datée.**
4. **Ne pas précharger toutes les ambiances au démarrage** ni employer une boucle unique de 60 s.
5. **Ne pas écrire de mélodie fredonnable ou rapide** en fond, ni oublier l'accordage **225 Hz** de Jardin.
6. **Ne pas ajouter un 7e onglet dans la Vitrine** ni des descriptions longues en six langues.

---

## 6. Questions pour le propriétaire

1. **Seuils existants :** d'accord pour décaler **Flotte** (20 → 45 ★), **Jardin** (60 → 125 ★) et la 1re patine (5 → 10 grilles) pour les nouveaux joueurs — tout en conservant intacts les acquis des sauvegardes existantes —, ou préfères-tu ne rien décaler ?
2. **Atelier dès le début :** le garder **ouvert dès la première seconde** avec une carte de présentation après la 2e grille, ou en faire un premier déblocage rapide (ex. à 10 grilles) ?
3. **Silence en Lucifer :** quand une ambiance est activée, doit-elle **se taire en Lucifer** (v1 §7.3), ou autoriser *Étoile du matin* si le joueur la choisit ?
4. **Visibilité des musiques :** ambiances d'univers **visibles en silhouette** (seul l'easter egg caché), ou **toutes** les musiques en surprises cachées sans silhouette ?
5. **Accordage croisé :** si l'on écoute l'ambiance de Flotte dans Le Pré, doit-elle **s'accorder automatiquement** à la tonalité du Pré (harmonie garantie avec les poses) ou garder sa tonalité fixe ?
