# Musique évolutive pour Notoca : du presque-silence à l'éclosion

Proposition de recherche et de conception pour `docs/idees/musique_evolutive/brief.md`.

**Conventions :** **[vérifié]** lu à une source citée ou dans le code du dépôt ; **[calcul]** déduit par calcul exact ; **[supposé]** hypothèse de conception, observation d'analyses de parties sans documentation interne officielle, ou estimation à tester à l'écoute et sur appareil.

## En bref

*Tetris Effect* ne monte pas seulement en volume. Il part du presque-silence, ajoute des couches par paliers, cale les gestes du joueur sur une gamme sûre, et ménage des respirations avant le sommet.

Dans Notoca, rien ne tombe et aucun chrono ne presse. La musique ne doit jamais fuiter la solution. Je propose une **intensité `I` à deux composantes** : un **socle** acquis par les pièces posées (qui ne baisse jamais avec le temps) et un **élan** nourri par les poses rapprochées (qui retombe doucement quand on réfléchit). La grille s'ouvre dans le calme. Cinq étages s'empilent : silence, bourdon, voix 1, voix 2 et pulsation organique, puis halo aigu (voix 3).

Les notes de pose restent **immédiates** (`0 ms`). Seule la réponse de l'ambiance se cale sur un temps doux. Pour éviter la gigue d'image de macroquad 0.4 (`16,7 ms`), la pulsation est pré-synthétisée en courtes **vagues d'une mesure** (`0,045 ms` de précision), sans aucun son bouclé. À la victoire, une **éclosion harmonique** porte la mélodie de la grille, alignée sur la vague visuelle recalée à `90 ms/colonne`, puis s'efface avant les étoiles. Le tout tient sous **30 secondes** par univers (`≤ 10,5 Mo` sur Android).

---

## 1. Comment fait *Tetris Effect*

### 1.1 L'intention : « zen Tetris » et synesthésie

*Tetris Effect* (2018) est produit par Tetsuya Mizuguchi (Enhance), dirigé par Takashi Ishihara et développé par Monstars et Resonair ([Wikipédia](https://en.wikipedia.org/wiki/Tetris_Effect)) **[vérifié]**. Il réalise un rêve né dès *Rez* (2001) : un *Tetris* musical fondé sur la synesthésie, où le son, l'image et le geste ne font qu'un ([entretien Unreal Engine](https://www.unrealengine.com/en-US/developer-interviews/how-enhance-used-unreal-engine-4-to-turn-tetris-effect-into-a-journey-of-the-senses)) **[vérifié]**.

La musique et le design sonore viennent du collectif **Hydelic**, mené par Noboru Mutoh ([page officielle *Tetris Effect*](https://www.tetriseffect.game/2019/02/01/hydelic-interview/) ; [entretien Splice](https://splice.com/blog/tetris-effect-hydelic-interview/)) **[vérifié]**. Le brief de Mizuguchi et Ishihara était limpide : concevoir un *« zen Tetris »*, voyage émotionnel visant l'« intemporalité » (*timelessness*) plutôt que les modes passagères ([PlayStation.Blog, 28 mai 2020](https://blog.playstation.com/2020/05/28/inside-the-creation-of-tetris-effects-original-soundtrack-out-today/)) **[vérifié]**. Les maquettes sonores ont intégré le moteur très tôt pour synchroniser particules et transitions visuelles sur la musique ([PlayStation.Blog](https://blog.playstation.com/2020/05/28/inside-the-creation-of-tetris-effects-original-soundtrack-out-today/)) **[vérifié]**.

### 1.2 Architecture d'un niveau et d'un voyage

Le mode Voyage (*Journey Mode*) compte **27 niveaux** groupés en **7 zones** ([Hard Drop Tetris Wiki](https://harddrop.com/wiki/Tetris_Effect)) **[vérifié]**. Chaque niveau ordinaire demande **30 lignes** en Débutant, **36** en Normal et **48** en Expert ([Hard Drop](https://harddrop.com/wiki/Tetris_Effect)) **[vérifié]**. Le dernier niveau, *Metamorphosis*, exige toujours **90 lignes** (hors lignes effacées dans la « Zone ») ([Hard Drop](https://harddrop.com/wiki/Tetris_Effect)) **[vérifié]**.

Chaque niveau se divise en **trois phases** aux seuils `0`, `1/3` et `2/3` des lignes ([Hard Drop](https://harddrop.com/wiki/Tetris_Effect)) **[vérifié]**. Fait majeur : la vitesse ne grimpe pas toujours de façon linéaire. Sur *Metamorphosis*, la gravité redescend en phase 2 avant le final : `4 → 2 → 10` en Débutant, `6 → 3 → 13` en Normal et `11 → 8 → 20G` en Expert ([Hard Drop](https://harddrop.com/wiki/Tetris_Effect) ; guides de joueurs) **[vérifié / recoupé]**. Ce creux volontaire redonne du souffle avant le sommet.

Dans une même zone (3 à 5 niveaux), la partie enchaîne les thèmes sans coupure ni écran de chargement. Le décor, les pièces et la musique glissent d'un niveau au suivant pour préserver l'état de flux **[vérifié en jeu et analyses]**.

### 1.3 La montée par couches : *The Deep*

Le niveau d'ouverture, *The Deep* (chanson *Connected (Yours Forever)*, chantée par Kate Brady), a demandé plus de dix prototypes à Hydelic ([entretien Splice](https://splice.com/blog/tetris-effect-hydelic-interview/)) **[vérifié]**. Il résume la formule en trois actes nets ([Wiki Tetris, *The Deep*](https://tetris.fandom.com/wiki/The_Deep)) **[vérifié]** :

1. **Phase 1 (0 à 1/3)** : silence aquatique, basse lente et minimale, coraux qui pulsent doucement. Pas de batterie ni de voix principale. Seuls les gestes du joueur posent des notes claires.
2. **Phase 2 (1/3 à 2/3)** : la basse pleine et le rythme entrent au franchissement du seuil. Un rayon de soleil perce l'eau ; des raies manta glissent devant l'écran.
3. **Phase 3 (2/3 à la fin)** : le chant complet et tous les synthés s'ouvrent. La caméra sort de l'océan pour montrer la Terre depuis l'espace, entourée d'un anneau de poissons lumineux et d'une baleine bleue.

Quatre déclencheurs pilotent ainsi la musique :
- **Les lignes effacées** : changent de phase (`1 → 2 → 3`) et de niveau **[vérifié]** ;
- **Les gestes** : déplacements, rotations, chutes et effacements ajoutent notes et accords **[vérifié]** ;
- **Le temps** : fait respirer les nappes à l'intérieur d'une phase **[supposé / observé]** ;
- **La « Zone »** : déclenchée par le joueur quand sa jauge est pleine **[vérifié]**.

### 1.4 Tempo, quantification et sécurité harmonique

Hydelic règle la métrique selon l'humeur : **4/4 autour de 135 BPM** pour l'énergie, et **6/4 entre 100 et 120 BPM** pour les passages calmes et fluides ([entretien Splice](https://splice.com/blog/tetris-effect-hydelic-interview/)) **[vérifié]**.

Chaque geste du joueur déclenche un son musical accordé sur la gamme et l'harmonie en cours (mode phrygien en si bémol dans *The Deep*, selon les analyses musicales) **[observé en analyses]**. Les actions sont **quantifiées** sur la grille rythmique du morceau (croches ou doubles-croches) **[vérifié par la lignée Mizuguchi ; subdivisions exactes non publiées : supposé]**. Le joueur ne peut jouer aucune fausse note. Il se sent musicien en direct.

### 1.5 La « Zone » et la fin de niveau

Quand la jauge de **Zone** est pleine, le joueur peut geler le temps : les lignes effacées s'empilent en bas du plateau puis explosent ensemble à la fin du décompte ([Wikipédia](https://en.wikipedia.org/wiki/Tetris_Effect)) **[vérifié]**.

Sur le plan sonore, la Zone procède **par soustraction** : un filtre passe-bas étouffe batterie et aigus, le chant s'efface, et un piano ou maillet clair passe devant **[observé en partie et analyses]**. Chaque ligne empilée ajoute un accord plus riche. À la sortie, tout le spectre revient d'un coup. En fin de niveau, la tension s'apaise sur une résolution lumineuse ou fond dans le début calme du niveau suivant.

### 1.6 Ce qui est vérifié et ce qui est supposé

Les intentions d'Hydelic, les signatures `4/4` et `6/4`, les 27 niveaux, les 3 phases, les quotas `30/36/48/90` et les trois tableaux de *The Deep* sont **[vérifiés]**. L'emploi du middleware Wwise apparaît dans les métadonnées des versions PC **[vérifié indirectement]**. En revanche, Enhance n'a pas publié le code audio : la durée précise des fenêtres de quantification, les courbes exactes de volume des sous-couches et les règles internes des filtres restent **[supposés]**.

---

## 2. Les précédents et la théorie

### 2.1 La lignée Mizuguchi : *Rez*, *Lumines*, *Child of Eden*

Tetsuya Mizuguchi a forgé cette approche sur ***Rez*** (2001). Il refusait un jeu de rythme exigeant une précision d'horloge :

> *« La magie, c'est la quantification. Même si un joueur ne calait pas ses gestes sur le temps, la quantification synchronisait son jeu et le faisait se sentir bien. Quand cela a marché, c'était magique. »* ([Game Developer](https://www.gamedeveloper.com/design/oral-history-of-rez-recounts-a-marriage-of-game-and-music)) **[vérifié]**.

Dans ***Lumines*** (2004), né du projet d'un *Tetris* musical, une barre (*Time Line*) balaie le plateau au tempo exact du morceau. Cela a imposé une règle quasi générale en `4/4` pour aligner les colonnes sur les croches ([Wikipédia, *Lumines*](https://en.wikipedia.org/wiki/Lumines)) **[vérifié]**. Dans ***Child of Eden*** (2011), la musique a subi un long travail de quantification pour que des tirs aléatoires restent mélodiques ([Wikipédia, *Child of Eden*](https://en.wikipedia.org/wiki/Child_of_Eden)) **[vérifié]**.

### 2.2 Neuf autres précédents : retenir ou écarter

| Jeu (créateurs) | Mécanisme musical | Ce qui enchante | Pour Notoca |
|---|---|---|---|
| ***Journey*** (Austin Wintory, 2012) | Violoncelle solo qui s'élargit en orchestre au fil du parcours et au contact d'un compagnon ([Wikipédia](https://en.wikipedia.org/wiki/Journey_(2012_video_game))) **[vérifié]**. | Passer d'une voix intime à une vraie ampleur. | **Retenu** : arc « solo discret → ensemble riche ». |
| ***Mini Metro*** (Disasterpeace / Rich Vreeland, 2015) | Musique procédurale pilotée par le réseau ; bruitages et musique fusionnent ([Designing Sound](https://designingsound.org/2016/02/18/the-programmed-music-of-mini-metro-interview-with-rich-vreeland-disasterpeace/)) **[vérifié]**. | Reste apaisant même quand le réseau s'affole. | **Retenu** : plafond strict de densité et timbres doux. |
| ***Proteus*** (Ed Key & David Kanaga, 2013) | Île générative où faune, flore et météo réagissent aux pas ([Wikipédia](https://en.wikipedia.org/wiki/Proteus_(video_game))) **[vérifié]**. | Habiter un lieu vivant, sans chrono. | **Retenu** : textures d'univers dans les silences. |
| ***Ape Out*** (Gabe Cuzzillo & Matt Boch, 2019) | Batterie jazz en coups unitaires ; *« la musique écoute le joueur »* ([Rock Paper Shotgun](https://www.rockpapershotgun.com/how-the-frenetic-jazz-of-ape-out-elevates-its-violence) ; [MusicTech](https://www.musictech.com/features/algorithms-apes-and-improv-the-new-world-of-reactive-game-music)) **[vérifié]**. | Zéro boucle figée ; suit l'élan à la seconde. | **Retenu** : la musique suit le joueur, jamais l'inverse. |
| ***Sound Shapes*** (Shaw-Han Liem, 2012) | Plateforme-séquenceur où chaque note prise ajoute une boucle ([Wikipédia](https://en.wikipedia.org/wiki/Sound_Shapes)) **[vérifié]**. | Chaque pièce « allume » la musique. | **Partiel** : enrichir à chaque pose, sans boucle fixe. |
| ***Electroplankton*** (Toshio Iwai, 2005) | Dix jouets sonores sans score ni défaite ([Wikipédia](https://en.wikipedia.org/wiki/Electroplankton)) **[vérifié]**. | Joie d'un petit instrument bienveillant. | **Retenu** : le plateau reste un instrument doux. |
| ***Thumper*** (Marc Flury & Brian Gibson, 2016) | « *Rhythm violence* » : chocs percussifs industriels très serrés ([Game Developer](https://www.gamedeveloper.com/audio/q-a-the-rhythm-violence-of-thumper)) **[vérifié]**. | Puissance viscérale. | **Écarté** : trop brutal et oppressant. |
| ***Hi-Fi Rush*** (Tango Gameworks, 2023) | Tout le monde visuel et les combats suivent un tempo rock fixe ([Wikipédia](https://en.wikipedia.org/wiki/Hi-Fi_Rush)) **[vérifié]**. | Fusion totale monde/rythme. | **Écarté** : battement constant et animations au rythme. |
| ***Sayonara Wild Hearts*** (Simogo, 2019) | « Album pop jouable » de 23 niveaux enchaînés ([Wikipédia](https://en.wikipedia.org/wiki/Sayonara_Wild_Hearts) ; [Game Developer](https://www.gamedeveloper.com/design/paring-down-the-elegant-control-scheme-of-sayonara-wild-hearts)) **[vérifié]**. | Libération du refrain final. | **Écarté sur la forme** : piste fixe incompatible avec un puzzle. |

### 2.3 Théorie : vertical, horizontal et anti-fatigue

Les ouvrages de référence — Karen Collins (*Game Sound*, 2008 ; *Playing with Sound*, 2013), Winifred Phillips (*A Composer's Guide to Game Music*, 2014) et Michael Sweet (*Writing Interactive Music for Video Games*, 2015) — distinguent deux piliers ([Wikipédia, *Adaptive music*](https://en.wikipedia.org/wiki/Adaptive_music)) **[vérifié]** :

- **Les couches verticales (*vertical layering*)** : des voix synchronisées entrent et sortent selon un paramètre d'intensité.
- **L'enchaînement horizontal (*horizontal re-sequencing*)** : le moteur passe d'une section à une autre (jeu → éclosion de victoire) sur une frontière propre.

Quatre règles séparent une montée qui enchante d'une montée qui fatigue **[vérifié / synthétisé]** :

1. **Éviter le « piège du crescendo ».** Si la musique reste bloquée à 80 % pendant qu'un joueur réfléchit dix minutes sur un obstacle, elle épuise. Il faut une **respiration** automatique quand l'action s'arrête.
2. **Garder du contraste.** Le presque-silence initial et les pauses donnent toute sa force à l'éclosion finale.
3. **Séparer les registres.** Ajouter une couche **grave** (assise) et une couche **aiguë** (lumière) évite le brouhaha dans le médium où sonnent les poses.
4. **Ne jamais répéter à l'identique.** Le séquenceur stochastique déjà écrit dans `src/ambiance.rs` (> 85 % de suites de 5 notes uniques) résout ce point **[vérifié]**.

---

## 3. La proposition pour Notoca

### 3.1 Le défi : monter sans gravité ni fuite

Dans *Tetris*, la chute des pièces impose le tempo. Dans Notoca, rien ne tombe. Une grille dure une minute ou une heure. De longs silences précèdent souvent un déclic où l'on pose quatre pièces de suite.

Deux garde-fous dominent tout :
- **Zéro fuite.** La musique ne voit ni `Board`, ni `Puzzle`, ni `solution`. Elle ignore ce qui reste à trouver. En futur mode **Papier**, une pièce fausse mais conforme aux règles reste posée : la musique doit la traiter exactement comme une pièce juste.
- **Zéro pression.** Le temps qui passe ne crée aucune urgence. Une erreur ne punit jamais.

### 3.2 Le paramètre d'intensité `I` : Socle + Élan

Je propose une intensité continue `I ∈ [0,0 ; 1,0]`, somme d'un **Socle** et d'un **Élan** :

$$I_{\text{cible}} = \min\!\Big(I_{\text{max}},\; P + E\Big)$$

**1. Le Socle `P` (`0,00` à `0,66`) : le chemin déjà parcouru.**
- Soit `r = pieces_posees / pieces_cible`, où `pieces_cible = n × k` (5 à 28).
- `pieces_posees` compte **toutes les pièces visibles sur la grille**, vraies ou fausses en mode Papier. Zéro fuite par construction.
- Formule : `P(r) = 0,66 × r^p`. L'exposant `p` s'adapte à la taille : `0,95` en 5×5–6×6 (éveil rapide), `1,20` en 7×7–10×10, `1,45` à partir de 11×11 (début longuement calme).
- Le socle ne baisse **jamais** avec le temps. Il recule seulement si le joueur annule une pièce.
- **Pourquoi ignorer les croix ?** Un joueur *Sans croix* n'en pose aucune ; les croix automatiques (🪄) en ajoutent quinze d'un coup **[vérifié dans `src/game.rs`]**. Ignorer les croix traite tous les styles à égalité et empêche de gonfler la musique en barrant des cases au hasard.
- **Pourquoi ignorer le solveur (`human.rs`) ?** Mesurer la difficulté d'un pas (`Paire`, `Impasse`) ou la proximité de la solution serait une fuite.

**2. L'Élan `E` (`0,00` à `0,34`) : le flux des poses rapprochées.**
- Chaque pose ajoute `+ΔE = clamp(1,1 / pieces_cible, 0,07, 0,18)`.
- En variante **Deux par ligne** (`k = 2`), clore une ligne, colonne ou région (`k` pièces visibles, pure géométrie) ajoute `+0,03`.
- Si les poses s'enchaînent vite (déclic logique), `E` grimpe jusqu'à `0,34` : la musique s'ouvre aussitôt avec la série.
- **Respiration anti-fatigue :** sans pose, `E` décroît doucement selon `E × exp(-dt / τ)`, avec `τ = 12 s` (petite grille), `18 s` (moyenne) et `26 s` (grande grille). Si le joueur bloque trois minutes à 7/11 pièces, l'élan redescend vers zéro : les couches vives se posent et laissent un socle harmonique calme pour penser.

**3. Lissage.** `I` rejoint `I_cible` en douceur (`~1,5 s` à la montée, `~4,5 s` à la descente). Aucun saut brusque.

### 3.3 Cinq étages verticaux et lien avec les voix déjà prévues

Dans `docs/idees/progression_musiques/verdict.md` §4.3 **[vérifié]**, la patine ouvre l'ambiance à **10 grilles**, la 2e voix à **40**, la 3e voix à **120** et le soir à **320**.

Principe clé : **les voix 2 et 3 n'alourdissent jamais le début de la grille. Elles élargissent le sommet du crescendo.** Et dès le palier 10, la montée existe déjà grâce au silence, au volume des vagues, à la densité de la 1re voix, aux accords et à une fine vague pulsée.

| Étage | Plage `I` | Couches actives | Palier | Ressenti |
|---|---|---|---|---|
| **0. Presque-silence** | `0,00 – 0,07` | Silence pur à l'ouverture ; une texture lointaine après `12 s` sans pose. | 10 | Calme pur pour lire la grille. |
| **1. Éveil** | `0,07 – 0,32` | **Bourdon en vagues** très doux (`0,40 → 0,72×`), espacé ; bribes de **1re voix** (2–3 notes, 55–70 % silence). | 10 | L'univers s'éveille sans distraire. |
| **2. Présence** | `0,32 – 0,58` | **1re voix** complète (4–6 notes, citations d'airs gagnés) ; **2e voix** grave sous les poses ; accords `I ↔ vi` plus vivants (`40–65 s`). | 10 / 40 | Chaleur harmonique pendant le jeu. |
| **3. Élan** | `0,58 – 0,90` | **Vagues pulsées douces** (1 mesure) ; réponses de pose **calées sur le temps** ; **3e voix** aiguë (`I ≥ 0,68`) ; 20–30 % de silence. | 10 (ou 40) / 120 | Flux à la *Tetris Effect* : grave + aigu ouverts. |
| **4. Éclosion** | `Tap::Won` | **Accord de tonique** + halo sur la mélodie de victoire (`0,09 s/colonne`), puis fondu propre avant les étoiles. | 10 (enrichi à 40/120) | Sommet lumineux puis retour au calme. |

**Les quatre univers déjà aimés**, tous accordés sur `timbre.base` (Jardin à `225 Hz` compris) :

| Univers (base) | 1re voix (acquise) | 2e voix (40, grave) | Vague pulsée (1 mesure, `1,9 s`) | 3e voix (120, aigu) |
|---|---|---|---|---|
| **Le Pré** (`220 Hz`) | Ocarina | Basse pincée boisée (`La2–Fa♯3`) | Balancement pastoral en 6/8 (basse ronde + brise cadencée, zéro batterie) | Clochettes / harpe douce (`La5–Fa♯6`) |
| **Atelier** (`523,25 Hz`) | Orgue bois-verre | Vibraphone très grave (`Do3–La3`) | Arpège vitreux à 4 temps (attaque `35 ms`, zéro tic sec) | Halo de verre tenu (`Do6–La6`) |
| **Flotte** (`523,25 Hz`, La m) | Onde FM spatiale | Basse synthé FM ronde (`55–98 Hz`) | Arpège spatial lent en 8 croches feutrées | « Poussière d'étoiles » FM |
| **Jardin** (`225 Hz`) | Bols chantants | Koto grave feutré (`112,5–189 Hz`) | Balancement ternaire organique (bambou doux + remous d'eau) | Souffle de bambou et reflets d'eau |

Faute de filtre passe-bas temps réel dans macroquad 0.4, **l'empilement des registres (grave → médium → aigu) recrée l'effet d'un filtre qui s'ouvre** **[supposé, à valider à l'écoute]**.

### 3.4 Tempo et quantification : poses libres, réponses calées

Faut-il retarder la note de pose (`Audio::place`) pour la quantifier sur le tempo ? **Non.** À `95 BPM`, attendre la prochaine croche retarderait le son de `150 à 315 ms` en moyenne **[calcul]**. Sur écran tactile, au-delà de `40–50 ms`, le joueur ressent un décalage désagréable **[supposé]**. De plus, la boucle d'affichage à `60 Hz` ajoute jusqu'à `16,7 ms` de gigue, ce qui rendrait une batterie sèche bancale **[vérifié `verdict.md` §6.1]**.

Je propose une **approche hybride** :
1. **La pose reste libre et instantanée (`0 ms`).** Elle est déjà harmoniquement sûre grâce à la gamme pentatonique (`src/sfx.rs`) **[vérifié]**.
2. **La pulsation est pré-synthétisée par mesures entières.** À partir de `I ≥ 0,55`, le séquenceur déclenche deux **vagues pulsées** d'une mesure (`1,90 s` pour `I` et pour `vi`, fondu cosinus `120 ms` aux bords, zéro boucle). À l'intérieur de la mesure, chaque note de l'arpège est placée à `22 050 Hz` (**précision `0,045 ms`**) **[calcul]**. La gigue d'image entre deux vagues disparaît dans le fondu doux **[supposé, à écouter]**.
3. **La réponse aux poses est quantifiée.** Sous `I = 0,55`, la courtoisie repousse la voix 1 de `2,0 s` et l'écho rare reste libre (`+1,5 s`). Au-dessus de `0,55`, la courtoisie passe à `0,4 s` et la pose reçoit souvent (probabilité `0,35 → 0,75`, une fois par temps au plus) une **réponse à la quinte ou à l'octave** calée sur le prochain temps doux (`0,18 à 0,65 s` plus tard). Le doigt répond tout de suite ; l'univers prolonge le geste en rythme.

### 3.5 La victoire : éclosion coordonnée avec la mélodie

Dans `src/play.rs` **[vérifié]** :
- La mélodie joue colonne par colonne toutes les **`0,09 s`** (lignes 714–717), soit `0,45 s` en 5×5 et `0,99 s` en 11×11.
- La vague visuelle de saut des pièces avance aujourd'hui à **`0,06 s` par colonne** (ligne 1742) : elle finit `300 ms` trop tôt sur une 10×10 !
- `Sfx::Star` sonne à **`1,7 s`** (ligne 1257) en **Do majeur fixe (`1 046,5 Hz`)**, qui frotte sur Le Pré (`220 Hz`) et le Jardin (`225 Hz`) **[vérifié dans `src/sfx.rs` ligne 451]**.
- La cérémonie arrive à **`2,7 s`** (ligne 811).

Aujourd'hui, `on_victoire()` coupe l'ambiance en `0,5 s` dès `t = 0` (`src/ambiance.rs` ligne 2145) **[vérifié]**. À la place :
1. **À `t = 0`**, le séquenceur entre en phase `Eclosion` : il lance le bourdon lumineux de tonique `I` (`0,85×`, toujours sous la mélodie) et la fondamentale grave (voix 2 si débloquée).
2. **Pendant la mélodie (`0` à `n × 0,09 s`)**, une colonne sur deux (plus les deux dernières) reçoit un **halo doux à l'octave ou à la quinte** (`−8 dB` sous la pose) en 3e voix (ou haut de 1re voix).
3. **Synesthésie en une ligne (`play.rs` ligne 1742)** : caler le saut des pièces de `0.06` à `0.09` (toujours coupé si `self.calm`). Chaque pièce saute en chantant sa note.
4. **Extinction propre** : fondu de `0,55 s` dès `n × 0,09 + 0,25 s`, achevé **avant `1,7 s`** jusqu'en 10×10. En **Mode vitesse** (`self.speed`), coupure rapide en `0,3 s`.

### 3.6 Tailles, modes, soir, reprise et cas limites

- **5×5 (1 min) vs 11×11 ou futur 14×14 (1 h).** Le code limite aujourd'hui les grilles à `MAX_N = 11` (`src/puzzle.rs` ligne 8), même si `src/sfx.rs` synthétise déjà 15 degrés **[vérifié]**. Le séquenceur lit simplement `pieces_cible = n × k`, prêt pour 14×14.
  - En **5×5** : plafond `I_max = 0,72` (on garde la grande ampleur pour les grandes grilles), éveil dès la 1re pose, éclosion brève.
  - En **8×8–10×10** : arc complet `0,0 → 0,92 → éclosion`.
  - En **11×11–14×14** : premier quart très calme (`p = 1,45`), `τ = 26 s`, et **grandes pauses maintenues** (`18–32 s`) dès que `E < 0,06`, afin de jouer une heure sans jamais fatiguer l'oreille.
- **Défi du jour.** **Silence total tant que le Rideau est baissé** (`curtain == Some(None)`). Graine du séquenceur tirée de `daily::number(day)` (comme les moments rares en ligne 849 de `play.rs`) : toute la famille partage la même couleur musicale du jour.
- **Chrono et Lucifer (honnêteté).** Le propriétaire a déjà choisi le silence dans ces deux modes (`verdict.md` §6.5 et §10 ; `v1 §7.3`) **[vérifié]**. Je conseille de **garder ce silence par défaut**. Si le propriétaire veut réévaluer ce choix (question §6) :
  - *Lucifer* : profil *Veille* sans pulsation ni réaction aux flammes, silence jusqu'à 35 %, puis grande aube harmonique sur les `2,5 s` de `draw_night` ;
  - *Chrono* : **jamais** lié au compte à rebours ; uniquement une montée par grille franchie (`idx / grids.len()`), à la manière du *Journey Mode*, coupée en douceur sur `TimeUp`.
- **Version du soir (21 h à 9 h).** Plafond abaissé à `I_max = 0,72`. **Aucune vague pulsée rapide** la nuit. L'élan enrichit seulement les nappes nocturnes et le dialogue des grillons ; l'éclosion reste veloutée.
- **Erreurs, indices, Annuler, Brouillon.** Une erreur (`Tap::Wrong`) ne touche pas à la musique (zéro culpabilité, zéro fuite en mode Papier). Un indice baisse l'ambiance de `−6 dB` pendant `2 s` **[vérifié]**. *Annuler / Refaire* ajuste le socle `P` sans jamais donner d'élan. Le *Brouillon* est ignoré.
- **Pause et reprise.** Pause : fondu `0,3 s`, gel de l'horloge ; retour en `1,2 s` avec `E` divisé par deux. À la **reprise d'une grille sauvegardée (`Play::restore`)**, la musique repart de `I = 0,0` et rejoint lentement le socle acquis en `15 s` (rien à sauver dans `Resume`).
- **Animations réduites (`self.calm`).** Rien ne clignote jamais au rythme sur la grille ni sur le cadre. En Animations réduites, la vague de victoire et toute variation visuelle restent coupées.

---

## 4. Impacts sur `ambiance.rs`, `sfx.rs` et `play.rs`

### 4.1 `src/ambiance.rs` (toujours pur)

Aucun import de `macroquad`, `Board`, `Level` ou `solution`. Hasard déterministe en `u32`.

API ajoutée (rétrocompatible) :
- `pub struct ContexteGrille { pub pieces_cible: u16, pub k: u8, pub plafond: f32 }` ;
- `nouvelle_grille_evolutive(&mut self, id: Option<u64>, ctx: ContexteGrille)` ;
- `on_etat_plateau(&mut self, pieces_posees: u16, unites_closes: u16)` ;
- `on_pose_evolutive(&mut self, degre: usize, clore_unite: bool)` ;
- `on_reprise(&mut self, pieces_posees: u16)` ;
- `on_victoire_melodie(&mut self, degres_colonnes: &[usize], mode_vitesse: bool)` ;
- `intensite(&self) -> f32`.

### 4.2 Budget mémoire, calcul et chargement

Les 5 banques actuelles pèsent `26,92 s` à `28,26 s` (`15 s` de bourdons + `11,2 s` de voix 1) **[vérifié dans `notes_etape4_gemini.md`]**. En resserrant les queues sous `−21 dB` (`1,00 s` pour la voix 1, `5,3 + 5,6 s` pour les bourdons) et en synthétisant les voix 2 et 3 sur **5 degrés** (une octave pentatonique), **toutes les couches tiennent sous `30,0 s`** (`352,8 Ko/s` sur Android, `~192 Ko/s` sur le web) **[calcul]** :

| Groupe | Sons | Durée / son | Sous-total | Palier |
|---|---|---|---|---|
| Bourdons en vagues (`I`, `vi`) | 2 | `5,3` et `5,6 s` | `10,9 s` | 10 |
| 1re voix (8 degrés) | 8 | `1,00 s` (`1,05 s` Flotte) | `8,0 – 8,4 s` | 10 |
| Vagues pulsées (`I`, `vi`, 1 mesure) | 2 | `1,90 s` | `3,8 s` | 10 (`0 s` soir) |
| Textures d'univers | 3 | `0,24 – 1,15 s` | `0,7 – 1,8 s` | 10 |
| **Palier 10 (15 sons)** | **15** | — | **`23,4 – 24,9 s`** | **`8,3 – 8,8 Mo` Android** |
| + 2e voix grave (5 degrés) | 5 | `0,52 s` | `+2,6 s` | 40 |
| + 3e voix aiguë (5 degrés) | 5 | `0,54 s` | `+2,7 s` | 120 |
| **Complet (25 sons)** | **25** | — | **`28,7 – 29,9 s`** | **`10,1 – 10,5 Mo` Android / `~5,7 Mo` web** |

- **RAM totale Android** : `sfx.rs` (`8,0 Mo`, vérifié `verdict.md` §6.6) + une seule ambiance en mémoire (`≤ 10,5 Mo`, libérée par `Drop` au changement d'univers) = **`≤ 18,5 Mo`** **[calcul]**, et **`0 Mo` en silence** (défaut).
- **Synthèse et CPU** : `sfx.rs` (`22,8 s`) se synthétise en `7,0 ms` en natif **[mesuré `verdict.md` §2.2]**. Une banque évolutive complète demandera environ `15–25 ms` en natif et `70–200 ms` sur téléphone/wasm **[supposé]**. Chargée en **coroutine (1 son par image ≈ `0,4 s`)**, elle ne fige jamais l'interface. `avancer(dt)` coûte `< 5 µs/image` **[supposé]**.
- **Six langues** : **0 nouvelle chaîne de texte** (les trois clés du `verdict.md` §5 suffisent).

### 4.3 `src/sfx.rs` et `src/play.rs`

- **`src/sfx.rs`** : `Audio::place()` reste intact. Un `AmbientPlayer` charge la banque en coroutine, lance chaque `NoteJouee` (`looped: false`) en respectant le volume « Ambiance » (caché avant le 1er déblocage), et gère les fondus de pause/sortie via `set_sound_volume` puis `stop_sound`. Accorder `Sfx::Hint` (`0,38 Mo`, déjà prévu) et idéalement `Sfx::Star` (`0,30 Mo`) par univers évite tout frottement harmonique à la victoire **[calcul]**.
- **`src/play.rs`** : appels minces sur ouverture, `restore`, `update` (quand non en pause et Rideau levé), `handle_tap` (`Tap::Placed` seul, rien sur `Tap::Wrong`), `undo`/`redo`, `take_hint`, `finish(true)` et pause/sortie. Recaler le saut de victoire de `0.06` à `0.09` (ligne 1742).

### 4.4 Tests et audition hors jeu

1. **Tests unitaires purs (`src/ambiance.rs`)** :
   - *Zéro fuite / Papier* : aucun import de `game`/`puzzle` ; même suite de poses (juste ou fausse) → sortie identique bit à bit.
   - *Courbe et anti-fatigue* : à `t = 0` sans pose, `I == 0` et silence `> 90 %` ; en rafale, `I > 0,85` ; après `60 s` d'arrêt à 60 %, `E < 0,04` et silence `> 35 %`.
   - *Anti-triche* : 20 *Annuler/Refaire* ne font pas monter `E`.
   - *Acoustique et budget* : `duree_totale() <= 30.0` sur les 5 banques complètes, aucun son bouclé, `crete <= SEUIL_CRETE_AMBIANCE` en jeu, `crete < 0,95` à la victoire (zéro saturation), DC `< 1e-3`, zéro `NaN`, justesse pentatonique (`220`, `523,25`, `225 Hz`).
   - *Soir et reprise* : `I <= 0,72` et zéro vague pulsée la nuit ; reprise à 70 % démarre à `I == 0`.
2. **Audition WAV hors jeu (`examples/audition.rs`, étape 0)** : quatre rendus avec poses, victoire et `Sfx::Star` à `+1,7 s` :
   - `pre_5x5_rapide.wav` (50 s, 5 poses) ;
   - `pre_9x9_blocage_declic.wav` (3 min 30 : 4 poses, **55 s de blocage muet**, puis **5 poses en rafale** et **éclosion**) ;
   - `pre_soir_9x9.wav` (3 min, plafond nocturne) ;
   - `flotte_9x9_declic.wav` (3 min, arpège spatial).
   Écoute au casque et sur haut-parleur de téléphone par le propriétaire avant tout branchement.
3. **Sur appareil** (vieux téléphone Android + web) : `dumpsys meminfo`, fluidité pendant la coroutine, pause, onglet web caché et mise en arrière-plan.

---

## 5. Plan en étapes et ce qu'il ne faut pas faire

### 5.1 Étapes

| Étape | Contenu | Coût | Validation / arrêt |
|---|---|---|---|
| **0. Audition WAV évolutive** | `ambiance.rs` pur : `I = P + E`, 2 vagues pulsées + voix 2/3 sur Le Pré (jour/soir) et Flotte, réponse quantifiée, éclosion. Quatre WAV dans `examples/audition.rs`. Zéro touche à `play.rs`. | **S** | Tests verts (`≤ 30 s`, zéro fuite). Le propriétaire valide à l'oreille la montée, la respiration de 55 s et la victoire ; sinon on ajuste ou on garde l'ambiance plate. |
| **1. Quatre univers évolutifs** | Ajouter vagues pulsées et voix 2/3 pour Atelier et Jardin (`225 Hz`) ; contrôle spectral et budget `≤ 30 s`. | **M** | Écoute WAV des 4 univers, identités bien distinctes. |
| **2. Branchement en jeu (palier 10)** | `AmbientPlayer` en coroutine, volume caché, accordage `Hint`/`Star`, branchements `play.rs` + vague visuelle à `0,09 s`. | **M** | RAM `≤ 19 Mo` et 60 fps sur vieux téléphone et web ; silence par défaut intact. Essai deux semaines en famille. |
| **3. Voix 2, voix 3 et soir** | Relier `VoixActives` aux paliers 40, 120 et 320 (21 h–9 h). | **S** | Chaque palier enrichit la fin de grille sans charger le début. |
| **4. Soirs restants et micro-synesthésie** | Versions du soir d'Atelier, Flotte et Jardin ; très légère ouverture lumineuse du fond selon `I` (coupée si `reduce_motion`). | **M** | Contraste/daltonisme intacts ; zéro gêne en Animations réduites. |

### 5.2 Ce qu'il ne faut surtout pas faire

1. **Retarder la note de pose (`Audio::place`) pour la quantifier** : `100–300 ms` de latence tactile gâchent le toucher.
2. **Déclencher une batterie sèche note par note à 60 Hz** : gigue de `16,7 ms` audible et stress en logique.
3. **Lier l'intensité aux croix ou aux pas du solveur** : pénalise *Sans croix*, avantage 🪄, fuit en mode Papier.
4. **Laisser la musique bloquée au sommet lors d'un blocage** : fatigue garantie sur les grandes grilles.
5. **Faire chuter ou grincer la musique sur une erreur** : culpabilise un débutant et trahit le mode Papier.
6. **Faire clignoter le plateau ou le cadre au rythme** : nuit à la lisibilité et contredit *Animations réduites*.
7. **Coupler la musique du Chrono au compte à rebours** : double inutilement la pression temporelle.
8. **Utiliser des pistes pré-rendues ou des sons bouclés** : `~21 Mo/min` sur Android et son coincé dans un onglet caché.

---

## 6. Questions pour le propriétaire

1. **La vague pulsée : dès le palier 10, ou au palier 40 ?** Dès 10, la montée *Tetris Effect* existe aussitôt (`+3,8 s` / `+1,3 Mo`), puis les voix 2 (40) et 3 (120) l'amplifient. Préfères-tu l'ouvrir à 10 ou à 40 ?
2. **Lucifer et Chrono : toujours muets ?** Par défaut, ils restent silencieux (`verdict.md` §10). Gardes-tu ce silence absolu, ou veux-tu tester plus tard une *Veille* très sobre en Lucifer (aube musicale à la victoire) et/ou une montée par grille franchie au Chrono ?
3. **L'ampleur de l'éclosion de victoire :** préfères-tu un **halo lumineux discret** (`−8 dB` sous la mélodie) qui s'éteint avant les étoiles, ou une **apothéose plus ample** quitte à retarder de `0,5 s` la carte de fin ?
4. **Accorder `Sfx::Star` par univers ?** Aujourd'hui en Do majeur fixe (`sfx.rs`), ce son peut frotter légèrement après l'éclosion du Pré ou du Jardin. Veux-tu l'accorder (`+0,3 Mo`), comme pour `Sfx::Hint` ?
5. **Micro-synesthésie du décor (étape 4) :** au-delà du saut de victoire aligné à `0,09 s`, souhaites-tu que le fond (étoiles, lumière du Pré) s'illumine très doucement avec `I` (jamais sur le plateau, coupé en Animations réduites), ou rester 100 % sonore ?
